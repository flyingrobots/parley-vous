//! Conformance tests for RFC 0001 T12 (`flyingrobots/parley-vous#591`):
//! resolving `from` (Table 1b) and `triggered_by` (Table 1c) by occurrence coordinates.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use parley_vous_core::read::{
    Bundle, Load, LoadedRecord, PairStatus, Validator, resolve_provenance,
};
use serde_json::Value;

fn corpus_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/og")
        .join(rel)
}

fn load_from_records(records: &[Value]) -> Load {
    let validator = Validator::shipped();
    let mut by_run: BTreeMap<String, Vec<LoadedRecord>> = BTreeMap::new();

    for (idx, value) in records.iter().enumerate() {
        let run = value
            .get("run")
            .and_then(Value::as_str)
            .expect("record has run")
            .to_owned();
        let seq = value
            .get("seq")
            .and_then(Value::as_u64)
            .expect("record has seq");
        let event = value.get("event").and_then(Value::as_str).map(String::from);
        let t = value.get("t").and_then(Value::as_u64);
        let validation = validator.validate(value);
        let pair = match &validation {
            parley_vous_core::read::Validation::Validated { .. }
            | parley_vous_core::read::Validation::Invalid { .. } => PairStatus::Shipped,
            parley_vous_core::read::Validation::Partial { .. } => PairStatus::Unshipped,
            parley_vous_core::read::Validation::Unvalidated {
                why: parley_vous_core::read::UnvalidatedWhy::ToolOwned,
                ..
            } => PairStatus::ToolOwned,
            parley_vous_core::read::Validation::Unvalidated { .. } => PairStatus::NoSchemaRef,
        };

        by_run.entry(run.clone()).or_default().push(LoadedRecord {
            run,
            seq,
            event,
            t,
            file: "fixture.jsonl".to_owned(),
            line: idx + 1,
            copies: 1,
            from_sidecar: false,
            restored_by: Vec::new(),
            projected: false,
            projected_by: Vec::new(),
            value: value.clone(),
            violations: Vec::new(),
            pair,
            run_held_back: false,
            opener_only: false,
            validation,
            copies_disagree: false,
        });
    }

    let bundles = by_run
        .into_iter()
        .map(|(run, mut recs)| {
            recs.sort_by_key(|r| r.seq);
            Bundle {
                run,
                records: recs,
                ..Bundle::default()
            }
        })
        .collect();

    let mut load = Load::default();
    load.bundles = bundles;
    load
}

fn assert_scenarios(rel_path: &str) {
    let path = corpus_path(rel_path);
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let mut ran = 0usize;

    for (line_no, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let scenario: Value = serde_json::from_str(line)
            .unwrap_or_else(|e| panic!("{rel_path}:{}: invalid json: {e}", line_no + 1));
        let id = scenario["id"].as_str().unwrap_or("?");
        let records = scenario["records"]
            .as_array()
            .expect("scenario.records array");
        let load = load_from_records(records);
        let report = resolve_provenance(&load);
        let expected = &scenario["expected"];

        if let Some(count) = expected.get("from_count").and_then(Value::as_u64) {
            assert_eq!(
                u64::try_from(report.from.len()).unwrap(),
                count,
                "{rel_path}::{id}: from_count mismatch: got {:?}",
                report.from
            );
        }

        if let Some(exp_froms) = expected.get("from").and_then(Value::as_array) {
            for exp in exp_froms {
                let consumer_run = exp["consumer_run"].as_str().unwrap();
                let consumer_seq = exp["consumer_seq"].as_u64().unwrap();
                let input_index = usize::try_from(exp["input_index"].as_u64().unwrap()).unwrap();
                let got = report
                    .from
                    .iter()
                    .find(|f| {
                        f.consumer_run == consumer_run
                            && f.consumer_seq == consumer_seq
                            && f.input_index == input_index
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "{rel_path}::{id}: missing from resolution for ({consumer_run}, {consumer_seq}, {input_index}); got {:?}",
                            report.from
                        )
                    });
                assert_eq!(
                    got.status.as_str(),
                    exp["status"].as_str().unwrap(),
                    "{rel_path}::{id}: status mismatch for ({consumer_run}, {consumer_seq}, {input_index})"
                );
                if let Some(reason) = exp.get("reason").and_then(Value::as_str) {
                    assert_eq!(
                        got.invalid_reason
                            .map(parley_vous_core::read::FromInvalidReason::as_str),
                        Some(reason),
                        "{rel_path}::{id}: invalid_reason mismatch"
                    );
                }
                if let Some(cycle) = exp.get("cycle").and_then(Value::as_bool) {
                    assert_eq!(got.cycle, cycle, "{rel_path}::{id}: cycle flag mismatch");
                }
                if let Some(tr) = exp.get("target_run").and_then(Value::as_str) {
                    assert_eq!(got.target_run, tr, "{rel_path}::{id}: target_run mismatch");
                }
                if let Some(ts) = exp.get("target_slot").and_then(Value::as_str) {
                    assert_eq!(
                        got.target_slot, ts,
                        "{rel_path}::{id}: target_slot mismatch"
                    );
                }
            }
        }

        if let Some(exp_tbs) = expected.get("triggered_by").and_then(Value::as_array) {
            for exp in exp_tbs {
                let run = exp["run"].as_str().unwrap();
                let got = report
                    .triggered_by
                    .iter()
                    .find(|t| t.run == run)
                    .unwrap_or_else(|| {
                        panic!(
                            "{rel_path}::{id}: missing triggered_by resolution for {run}; got {:?}",
                            report.triggered_by
                        )
                    });
                assert_eq!(
                    got.status.as_str(),
                    exp["status"].as_str().unwrap(),
                    "{rel_path}::{id}: triggered_by status mismatch for {run}"
                );
            }
        }

        ran += 1;
    }

    assert!(ran > 0, "{rel_path}: no scenarios executed");
}

#[test]
fn og_01_identical_bytes_different_origins() {
    assert_scenarios("OG-01/reader-resolve.jsonl");
}

#[test]
fn og_02_missing_producer_and_external() {
    assert_scenarios("OG-02/reader-resolve.jsonl");
}

#[test]
fn og_18_mismatches_withheld_partial_and_conflicts() {
    assert_scenarios("OG-18/reader-resolve.jsonl");
}

#[test]
fn og_30_occurrence_cycles_vs_streaming_runs() {
    assert_scenarios("OG-30/scenarios.jsonl");
}

#[test]
fn og_50_reader_half_slot_uniqueness() {
    assert_scenarios("OG-50/reader/scenarios.jsonl");
}

#[test]
fn og_55_triggered_by_carriers() {
    assert_scenarios("OG-55/reader-resolve.jsonl");
}

#[test]
fn no_reference_emits_nothing() {
    let records: Vec<Value> = vec![serde_json::json!({
        "event": "receipt.head",
        "t": 100,
        "seq": 1,
        "run": "lonely",
        "tool": "t",
        "v": "1.0.0",
        "session": "s",
        "argv": ["t"],
        "resolved": {},
        "inputs": [{"path": "x.txt", "role": "data", "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}],
        "effects": {"reads": [], "writes": [], "network": false, "idempotent": false},
        "_schema": {"id": "parley-vous.receipt.head", "version": "1.0.0"},
        "producer": {"tool": "t", "v": "1.0.0", "hostname": "h"}
    })];
    let load = load_from_records(&records);
    let report = resolve_provenance(&load);
    assert_eq!(report.from, []);
    assert_eq!(report.triggered_by, []);
}
