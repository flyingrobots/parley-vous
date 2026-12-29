#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]
//! Conformance tests for RFC 0001 coverage, validation, and loss accounting
//! (contracts Tables 2, 3, 3a-i to 3a-v, and the drill-down rule after Table 3a-iv).
//!
//! Directly consumes the hand-written OG-58 decision-table corpus from `conformance/og/OG-58/tables/`.

mod read_query_common;

use std::collections::BTreeMap;
use std::path::PathBuf;

mod read_local_user;
use parley_vous_core::memory::MemoryFilesystem;
use parley_vous_core::messages::{
    Lens, LensAsker, LensBudget, LensCoverage, LensCoverageExamined, LensCoverageInventory,
    LensEvidence, LensEvidenceIdentity, LensEvidenceStable, LensLoss, LensLossBound, LensQueryRef,
    LensValidation, LensView, LensWindow, LossEntry, PolicyRef, Producer, SchemaRef,
};
use parley_vous_core::port::{
    Access, ByteWindow, Filesystem, FsError, FsErrorKind, IfAbsent, Metadata,
};
use parley_vous_core::read::{
    DefectCode, DefectDisposition, OpenOutcomeKind, QueryOptions, QueryOutcome, compute_examined,
    compute_loss_bound, consumer_reading, defect_disposition, drilldown_ledger,
};
use read_local_user::query_receipts;
use read_query_common::{DAY, RECEIPTS, T0, World, budgeted, end, head, request};
use serde_json::{Map, Value, json};

const PAST: (u64, u64) = (0, T0 + DAY);

fn og58_table(name: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/og/OG-58/tables")
        .join(name);
    let text = std::fs::read_to_string(&path).unwrap();
    serde_json::from_str(&text).unwrap()
}

fn parse_inventory(s: &str) -> LensCoverageInventory {
    match s {
        "established" => LensCoverageInventory::Established,
        "unknown" => LensCoverageInventory::Unknown,
        other => panic!("unexpected inventory {other}"),
    }
}

fn parse_examined(s: &str) -> LensCoverageExamined {
    match s {
        "whole" => LensCoverageExamined::Whole,
        "partial" => LensCoverageExamined::Partial,
        "unknown" => LensCoverageExamined::Unknown,
        other => panic!("unexpected examined {other}"),
    }
}

fn parse_bound(s: &str) -> LensLossBound {
    match s {
        "none_in_scope" => LensLossBound::NoneInScope,
        "count_only" => LensLossBound::CountOnly,
        "unknown" => LensLossBound::Unknown,
        other => panic!("unexpected bound {other}"),
    }
}

fn loss_entry(kind: &str, unit: &str, quantity: &str, count: Option<i64>) -> LossEntry {
    LossEntry {
        kind: kind.to_owned(),
        unit: unit.to_owned(),
        quantity: quantity.to_owned(),
        count,
        extra: Map::new(),
    }
}

fn parse_loss_entries(val: &Value) -> Vec<LossEntry> {
    val.as_array()
        .unwrap()
        .iter()
        .map(|item| {
            loss_entry(
                item["kind"].as_str().unwrap(),
                item["unit"].as_str().unwrap(),
                item["quantity"].as_str().unwrap(),
                item.get("count").and_then(Value::as_i64),
            )
        })
        .collect()
}

// ---- OG-58 decision-table corpus: Tables 3a-i to 3a-iii (all 30 producer combinations) --------

#[test]
fn og58_all_30_producer_combinations_match_contracts_tables_3a() {
    let table = og58_table("producer-combinations.json");
    let cases = table["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 30);
    for case in cases {
        let id = case["id"].as_str().unwrap();
        let input = &case["input"];
        let inventory = parse_inventory(input["coverage_inventory"].as_str().unwrap());
        let entries = parse_loss_entries(&input["loss_by"]);
        let expected = &case["expected"];
        assert_eq!(
            compute_examined(inventory, &entries),
            parse_examined(expected["coverage_examined"].as_str().unwrap()),
            "case {id}: examined mismatch"
        );
        assert_eq!(
            compute_loss_bound(inventory, &entries),
            parse_bound(expected["loss_bound"].as_str().unwrap()),
            "case {id}: loss.bound mismatch"
        );
    }
}

// ---- OG-58 policy Table 3a-iv (all 6 rows including POL04 noninterference pair) ---------------

#[test]
fn og58_policy_table_3a_iv_matches_all_six_rows() {
    let table = og58_table("policy-table-3a-iv.json");
    let cases = table["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 6);
    for case in cases {
        let id = case["id"].as_str().unwrap();
        let expected = &case["expected"];
        let inventory = parse_inventory(expected["coverage_inventory"].as_str().unwrap());
        let entries = parse_loss_entries(&expected["loss_by"]);
        assert_eq!(
            compute_examined(inventory, &entries),
            parse_examined(expected["coverage_examined"].as_str().unwrap()),
            "case {id}: examined mismatch"
        );
        assert_eq!(
            compute_loss_bound(inventory, &entries),
            parse_bound(expected["loss_bound"].as_str().unwrap()),
            "case {id}: loss.bound mismatch"
        );
        if id == "POL04" {
            let pair = &case["noninterference_pair"];
            let with_exp = &pair["store_with_affected_unit"]["expected_lens"];
            let without_exp = &pair["store_without_affected_unit"]["expected_lens"];
            assert_eq!(
                with_exp, without_exp,
                "POL04 noninterference pair must match"
            );
        }
    }
}

// ---- OG-58 drill-down records (DD01-DD05) -----------------------------------------------------

#[test]
fn og58_drilldown_outcomes_match_records_scope_table() {
    let table = og58_table("drilldown-records.json");
    let cases = table["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 5);
    for case in cases {
        let id = case["id"].as_str().unwrap();
        let outcome = match case["drilldown_outcome"].as_str().unwrap() {
            "opened" => OpenOutcomeKind::Opened,
            "over_budget" => OpenOutcomeKind::OverBudget,
            "sidecar_unavailable" => OpenOutcomeKind::SidecarUnavailable,
            "run_not_found" => OpenOutcomeKind::RunNotFound,
            "seq_not_found" => OpenOutcomeKind::SeqNotFound,
            other => panic!("unexpected drilldown outcome {other}"),
        };
        let ledger = drilldown_ledger(LensCoverageInventory::Established, &[outcome]);
        let expected = &case["expected"];
        assert_eq!(ledger.coverage.scope, "records", "case {id}");
        assert_eq!(ledger.coverage.basis, "listing", "case {id}");
        assert_eq!(
            ledger.coverage.inventory,
            parse_inventory(expected["coverage_inventory"].as_str().unwrap()),
            "case {id}"
        );
        assert_eq!(
            ledger.coverage.examined,
            parse_examined(expected["coverage_examined"].as_str().unwrap()),
            "case {id}"
        );
        assert_eq!(
            ledger.bound,
            parse_bound(expected["loss_bound"].as_str().unwrap()),
            "case {id}"
        );
        assert_eq!(
            ledger.by,
            parse_loss_entries(&expected["loss_by"]),
            "case {id}"
        );
    }
}

// ---- OG-58 consumer fallbacks (Table 3a-v, CON01-CON06) ---------------------------------------

fn synthetic_lens(scope: &str, basis: &str, axis: &str, by: Vec<LossEntry>) -> Lens {
    Lens {
        event: "lens".to_owned(),
        t: i64::try_from(T0).unwrap(),
        seq: 1,
        run: "reader-run".to_owned(),
        producer: Producer {
            tool: "parley-vous-core".to_owned(),
            v: "0.0.0".to_owned(),
            hostname: "localhost".to_owned(),
            pid: None,
            instance: None,
        },
        session: None,
        query: LensQueryRef {
            run: "reader-run".to_owned(),
            seq: 0,
            extra: Map::new(),
        },
        asker: LensAsker {
            tool: "asker".to_owned(),
            cwd: Some("/work".to_owned()),
            task: None,
            on_behalf_of: None,
            extra: Map::new(),
        },
        authority: parley_vous_core::messages::Authority {
            policy: PolicyRef {
                id: "local-user".to_owned(),
                version: "1.0.0".to_owned(),
                extra: Map::new(),
            },
            disclosure: "authorized_scope".to_owned(),
            narrowing: "none".to_owned(),
            extra: Map::new(),
        },
        evidence: LensEvidence {
            identity: LensEvidenceIdentity::Unidentified,
            id: None,
            stable: LensEvidenceStable::Unknown,
            sources: Vec::new(),
            extra: Map::new(),
        },
        coverage: LensCoverage {
            scope: scope.to_owned(),
            basis: basis.to_owned(),
            inventory: LensCoverageInventory::Established,
            examined: LensCoverageExamined::Whole,
            extra: Map::new(),
        },
        validation: LensValidation {
            unvalidated: 0,
            extra: Map::new(),
        },
        view: LensView::Everything,
        budget: LensBudget {
            records: 100,
            bytes: None,
            ms: None,
            extra: Map::new(),
        },
        window: LensWindow {
            axis: axis.to_owned(),
            from: Some(0),
            to: Some(i64::try_from(T0 + 1000).unwrap()),
            extra: Map::new(),
        },
        fold: None,
        loss: LensLoss {
            bound: LensLossBound::NoneInScope,
            by,
            excluded: 0,
            folded: Some(0),
            extra: Map::new(),
        },
        runs: Some(Vec::new()),
        records: Vec::new(),
        schema: SchemaRef {
            id: Lens::SCHEMA_ID.to_owned(),
            version: Lens::SCHEMA_VERSION.to_owned(),
        },
        extra: Map::new(),
    }
}

#[test]
fn og58_consumer_fallbacks_match_table_3a_v() {
    let table = og58_table("consumer-table-3a-v.json");
    let cases = table["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 6);
    for case in cases {
        let id = case["id"].as_str().unwrap();
        let input = &case["lens_input"];
        let lens = synthetic_lens(
            input["coverage"]["scope"].as_str().unwrap(),
            input["coverage"]["basis"].as_str().unwrap(),
            input["window"]["axis"].as_str().unwrap(),
            parse_loss_entries(&input["loss"]["by"]),
        );
        let reading = consumer_reading(&lens);
        let exp = &case["expected_consumer"];
        assert_eq!(
            reading.inventory,
            parse_inventory(exp["coverage_inventory"].as_str().unwrap()),
            "case {id}: consumer inventory"
        );
        assert_eq!(
            reading.examined,
            parse_examined(exp["coverage_examined"].as_str().unwrap()),
            "case {id}: consumer examined"
        );
        assert_eq!(
            reading.bound,
            parse_bound(exp["loss_bound"].as_str().unwrap()),
            "case {id}: consumer bound"
        );
    }
}

// ---- Table 3 exhaustive defect dispositions ---------------------------------------------------

#[test]
fn table_3_maps_every_defect_code_to_its_contract_disposition() {
    assert_eq!(
        defect_disposition(DefectCode::ReceiptUnreadable),
        DefectDisposition::Loss {
            kind: "unavailable",
            unit: "receipt"
        }
    );
    assert_eq!(
        defect_disposition(DefectCode::HistoryUnreadable),
        DefectDisposition::Loss {
            kind: "unavailable",
            unit: "segment"
        }
    );
    assert_eq!(
        defect_disposition(DefectCode::LocationUnreadable),
        DefectDisposition::InventoryUnknown
    );
    assert_eq!(
        defect_disposition(DefectCode::StateBaseUnavailable),
        DefectDisposition::InventoryUnknown
    );
    assert_eq!(
        defect_disposition(DefectCode::RecordUnknownPair),
        DefectDisposition::ValidationUnvalidated
    );
    assert_eq!(
        defect_disposition(DefectCode::RecordUndecided),
        DefectDisposition::ValidationUnvalidated
    );
    assert_eq!(
        defect_disposition(DefectCode::CopiesDisagree),
        DefectDisposition::Loss {
            kind: "conflicting",
            unit: "record"
        }
    );
    assert_eq!(
        defect_disposition(DefectCode::CopiesProjectedDisagree),
        DefectDisposition::Loss {
            kind: "conflicting",
            unit: "record"
        }
    );
    assert_eq!(
        defect_disposition(DefectCode::BeyondReaderLimit),
        DefectDisposition::Loss {
            kind: "unavailable",
            unit: "line"
        }
    );
    assert_eq!(
        defect_disposition(DefectCode::NumberUnrepresentable),
        DefectDisposition::Loss {
            kind: "unavailable",
            unit: "line"
        }
    );
}

// ---- End-to-end query_receipts tests ----------------------------------------------------------

struct FaultyFs {
    inner: MemoryFilesystem,
    unreadable_files: BTreeMap<String, FsError>,
    unreadable_dirs: BTreeMap<String, FsError>,
}

impl Filesystem for FaultyFs {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        if let Some(err) = self.unreadable_files.get(path) {
            return Err(err.clone());
        }
        self.inner.read(path)
    }
    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        if let Some(err) = self.unreadable_files.get(path) {
            return Err(err.clone());
        }
        self.inner.read_at(path, window)
    }
    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        self.inner.metadata(path)
    }
    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        if let Some(err) = self.unreadable_dirs.get(path) {
            return Err(err.clone());
        }
        self.inner.list_dir(path)
    }
    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        self.inner.canonicalize(path)
    }
    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        self.inner.create_dir_all(path, access)
    }
    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        self.inner.create_new(path, bytes, access)
    }
    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        self.inner.append(path, bytes, if_absent)
    }
    fn hard_link(&mut self, from: &str, to: &str) -> Result<(), FsError> {
        self.inner.hard_link(from, to)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        self.inner.remove_file(path)
    }
    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        self.inner.remove_dir_all(path)
    }
}

fn query_on_fs(
    fs: &mut impl Filesystem,
    w: &mut World,
    req: &parley_vous_core::read::QueryRequest,
) -> Lens {
    let outcome = query_receipts(
        fs,
        &w.env,
        &mut w.clock,
        &mut w.random,
        &mut w.streams,
        req,
        &QueryOptions::default(),
    )
    .unwrap();
    match outcome {
        QueryOutcome::Answered(answer) => answer.digest,
        other => panic!("expected Answered, got {other:?}"),
    }
}

#[test]
fn golden_clean_receipt_states_listing_unknown_whole_none_in_scope() {
    let mut w = World::new();
    let run = "01M81NYC9E28S33150VJB58001";
    w.receipt(run, &[head(run, 1, T0), end(run, 2, T0 + 10, 0)]);
    let answer = w.answer(&request("everything", PAST));
    let lens = answer.digest;
    assert_eq!(lens.evidence.stable, LensEvidenceStable::Unknown);
    assert_eq!(lens.coverage.scope, "window");
    assert_eq!(lens.coverage.basis, "listing");
    assert_eq!(lens.coverage.inventory, LensCoverageInventory::Established);
    assert_eq!(lens.coverage.examined, LensCoverageExamined::Whole);
    assert_eq!(lens.loss.bound, LensLossBound::NoneInScope);
    assert_eq!(lens.loss.by, []);
    assert_eq!(lens.validation.unvalidated, 0);
}

#[test]
fn og58_p02_budget_cut_records_budget_entry_and_keeps_examined_whole() {
    let mut w = World::new();
    let run = "01M81NYC9E28S33150VJB58001";
    w.receipt(run, &[head(run, 1, T0), end(run, 2, T0 + 10, 0)]);
    let answer = w.answer(&budgeted("everything", PAST, 1, None, None));
    let lens = answer.digest;
    assert_eq!(lens.coverage.inventory, LensCoverageInventory::Established);
    assert_eq!(lens.coverage.examined, LensCoverageExamined::Whole);
    assert_eq!(lens.loss.bound, LensLossBound::CountOnly);
    assert_eq!(
        lens.loss.by,
        vec![loss_entry("budget", "record", "exact", Some(1))]
    );
}

#[test]
fn og06_unreadable_receipt_gives_established_partial_count_only() {
    let mut w = World::new();
    let good = "01M81NYC9E28S33150VJB10001";
    let bad = "01M81NYC9E28S33150VJB10002";
    w.receipt(good, &[head(good, 1, T0), end(good, 2, T0 + 10, 0)]);
    w.receipt(bad, &[head(bad, 1, T0), end(bad, 2, T0 + 10, 0)]);
    let bad_path = format!("{RECEIPTS}/{bad}.jsonl");
    let mut fs = FaultyFs {
        inner: w.fs.clone(),
        unreadable_files: BTreeMap::from([(
            bad_path.clone(),
            FsError::new(FsErrorKind::Other, format!("denied: {bad_path}")),
        )]),
        unreadable_dirs: BTreeMap::new(),
    };
    let lens = query_on_fs(&mut fs, &mut w, &request("everything", PAST));
    assert_eq!(lens.coverage.scope, "window");
    assert_eq!(lens.coverage.basis, "listing");
    assert_eq!(lens.coverage.inventory, LensCoverageInventory::Established);
    assert_eq!(lens.coverage.examined, LensCoverageExamined::Partial);
    assert_eq!(lens.loss.bound, LensLossBound::CountOnly);
    assert_eq!(
        lens.loss.by,
        vec![loss_entry("unavailable", "receipt", "exact", Some(1))]
    );
}

#[test]
fn og58_p10_unreadable_receipt_and_budget_cut_both_appear_in_loss_by() {
    let mut w = World::new();
    let good = "01M81NYC9E28S33150VJB58001";
    let bad = "01M81NYC9E28S33150VJB58002";
    w.receipt(good, &[head(good, 1, T0), end(good, 2, T0 + 10, 0)]);
    w.receipt(bad, &[head(bad, 1, T0), end(bad, 2, T0 + 10, 0)]);
    let bad_path = format!("{RECEIPTS}/{bad}.jsonl");
    let mut fs = FaultyFs {
        inner: w.fs.clone(),
        unreadable_files: BTreeMap::from([(
            bad_path.clone(),
            FsError::new(FsErrorKind::Other, format!("denied: {bad_path}")),
        )]),
        unreadable_dirs: BTreeMap::new(),
    };
    let lens = query_on_fs(
        &mut fs,
        &mut w,
        &budgeted("everything", PAST, 1, None, None),
    );
    assert_eq!(lens.coverage.inventory, LensCoverageInventory::Established);
    assert_eq!(lens.coverage.examined, LensCoverageExamined::Partial);
    assert_eq!(lens.loss.bound, LensLossBound::CountOnly);
    assert_eq!(
        lens.loss.by,
        vec![
            loss_entry("budget", "record", "exact", Some(1)),
            loss_entry("unavailable", "receipt", "exact", Some(1)),
        ]
    );
}

#[test]
fn og19_empty_authorized_scope_differs_from_unlistable_scope() {
    let mut w_empty = World::new();
    let empty_lens = w_empty.answer(&request("everything", PAST)).digest;
    assert_eq!(
        empty_lens.coverage.inventory,
        LensCoverageInventory::Established
    );
    assert_eq!(empty_lens.coverage.examined, LensCoverageExamined::Whole);
    assert_eq!(empty_lens.loss.bound, LensLossBound::NoneInScope);
    assert_eq!(empty_lens.loss.by, []);

    let mut w_bad = World::new();
    w_bad.fs.create_dir_all(RECEIPTS, Access::Default).unwrap();
    let mut fs = FaultyFs {
        inner: w_bad.fs.clone(),
        unreadable_files: BTreeMap::new(),
        unreadable_dirs: BTreeMap::from([(
            RECEIPTS.to_owned(),
            FsError::new(FsErrorKind::Other, format!("denied: {RECEIPTS}")),
        )]),
    };
    let unlistable_lens = query_on_fs(&mut fs, &mut w_bad, &request("everything", PAST));
    assert_eq!(
        unlistable_lens.coverage.inventory,
        LensCoverageInventory::Unknown
    );
    assert_eq!(
        unlistable_lens.coverage.examined,
        LensCoverageExamined::Unknown
    );
    assert_eq!(unlistable_lens.loss.bound, LensLossBound::Unknown);
    assert_eq!(unlistable_lens.loss.by, []);
}

#[test]
fn validation_unvalidated_counts_unknown_pair_once_across_two_copies_with_no_loss_entry() {
    let mut w = World::new();
    let run = "01M81NYC9E28S33150VJB90001";
    let unknown_pair = json!({
        "event": "step",
        "t": T0 + 5,
        "seq": 2,
        "run": run,
        "producer": {"tool": "t", "v": "0.0.1", "hostname": "localhost"},
        "decision": "future",
        "why": "unknown schema version",
        "_schema": {"id": "parley-vous.step", "version": "9.9.9"}
    });
    w.receipt(run, &[head(run, 1, T0), unknown_pair.clone(), unknown_pair]);
    let lens = w.answer(&request("everything", PAST)).digest;
    assert_eq!(lens.validation.unvalidated, 1);
    assert_eq!(lens.loss.by, []);
    assert_eq!(lens.coverage.inventory, LensCoverageInventory::Established);
    assert_eq!(lens.coverage.examined, LensCoverageExamined::Whole);
    assert_eq!(lens.loss.bound, LensLossBound::NoneInScope);
}

#[test]
fn og61_consumer_reading_carries_claim_coordinates() {
    let mut w = World::new();
    let run = "01M81NYC9E28S33150VJB61001";
    w.receipt(run, &[head(run, 1, T0), end(run, 2, T0 + 10, 0)]);
    let lens = w.answer(&request("everything", PAST)).digest;
    let reading = consumer_reading(&lens);
    assert_eq!(reading.scope, "window");
    assert_eq!(reading.basis, "listing");
    assert_eq!(reading.inventory, LensCoverageInventory::Established);
    assert_eq!(reading.examined, LensCoverageExamined::Whole);
    assert_eq!(reading.bound, LensLossBound::NoneInScope);
    assert_eq!(reading.stable, LensEvidenceStable::Unknown);
    assert_eq!(reading.sources, lens.evidence.sources);
    assert_eq!(reading.window, lens.window);
    assert_eq!(reading.authority, lens.authority);
    assert_eq!(reading.unvalidated, None);

    let mut nonzero = lens.clone();
    nonzero.validation.unvalidated = 2;
    let reading_nonzero = consumer_reading(&nonzero);
    assert_eq!(reading_nonzero.unvalidated, Some(2));
}
