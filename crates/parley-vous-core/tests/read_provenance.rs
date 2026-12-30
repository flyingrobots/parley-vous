//! Conformance tests for RFC 0001 T12 (`flyingrobots/parley-vous#591`):
//! resolving `from` (Table 1b) and `triggered_by` (Table 1c) by occurrence coordinates.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_common;
mod read_local_user;

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use parley_vous_core::memory::{MemoryEnvironment, MemoryFilesystem};
use parley_vous_core::read::{
    Bundle, DefectCode, FromInvalidReason, FromStatus, Load, LoadOptions, LoadedRecord, PairStatus,
    TriggeredByStatus, Validator, resolve_provenance,
};
use read_common::{RECEIPTS, lines, put, transform, world};
use read_local_user::load_receipts;
use serde_json::{Value, json};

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

// ---- #820 regressions: slot-level copy disagreement, CopiesProjectedDisagree,
//      cross-event CopiesDisagree, conflicting_runs -> triggered_by, Partial heads,
//      Table 5a (all 8 negative rules), and O(V+E) edge-level cycle reachability --------

const SHA_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const SHA_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const SHA_C: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
const SHA_D: &str = "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";

const HISTORY: &str = "/work/.parley-vous/history";

fn world_with_history() -> (MemoryFilesystem, MemoryEnvironment, LoadOptions) {
    let (fs, mut env) = world();
    env.set_home_dir(Some("/home/u"));
    (fs, env, LoadOptions::default())
}

fn put_history(fs: &mut MemoryFilesystem, opts: &mut LoadOptions, name: &str, bytes: &[u8]) {
    put(fs, &format!("{HISTORY}/{name}"), bytes);
    opts.locate.history.push(format!("{HISTORY}/{name}"));
}

fn head_record(
    run: &str,
    seq: u64,
    t: u64,
    tool: &str,
    inputs: &Value,
    triggered_by: Option<(&str, u64)>,
    schema_version: &str,
) -> Value {
    let mut obj = json!({
        "event": "receipt.head",
        "t": t,
        "seq": seq,
        "run": run,
        "tool": tool,
        "v": "1.0.0",
        "session": "s",
        "argv": [tool],
        "resolved": {},
        "inputs": inputs,
        "effects": {"reads": [], "writes": [], "network": false, "idempotent": false},
        "_schema": {"id": "parley-vous.receipt.head", "version": schema_version},
        "producer": {"tool": tool, "v": "1.0.0", "hostname": "h"}
    });
    if let Some((tb_run, tb_seq)) = triggered_by {
        obj.as_object_mut().unwrap().insert(
            "triggered_by".to_owned(),
            json!({"run": tb_run, "seq": tb_seq}),
        );
    }
    obj
}

fn outputs_record(run: &str, seq: u64, t: u64, outputs: &Value) -> Value {
    json!({
        "event": "receipt.outputs",
        "t": t,
        "seq": seq,
        "run": run,
        "outputs": outputs,
        "_schema": {"id": "parley-vous.receipt.outputs", "version": "1.0.0"},
        "producer": {"tool": "prod", "v": "1.0.0", "hostname": "h"}
    })
}

fn step_record(run: &str, seq: u64, t: u64) -> Value {
    json!({
        "event": "receipt.step",
        "t": t,
        "seq": seq,
        "run": run,
        "decision": "step",
        "because": "test",
        "_schema": {"id": "parley-vous.receipt.step", "version": "1.0.0"},
        "producer": {"tool": "prod", "v": "1.0.0", "hostname": "h"}
    })
}

fn inputs_record(run: &str, seq: u64, t: u64, inputs: &Value) -> Value {
    json!({
        "event": "receipt.inputs",
        "t": t,
        "seq": seq,
        "run": run,
        "inputs": inputs,
        "_schema": {"id": "parley-vous.receipt.inputs", "version": "1.0.0"},
        "producer": {"tool": "cons", "v": "1.0.0", "hostname": "h"}
    })
}

fn from_input(path: &str, sha256: &str, target_run: &str, target_slot: &str) -> Value {
    json!({
        "path": path,
        "role": "data",
        "sha256": sha256,
        "from": {"run": target_run, "slot": target_slot}
    })
}

fn out_produce(slot: &str, path: &str, sha256: &str) -> Value {
    json!({
        "slot": slot,
        "path": path,
        "op": "produce",
        "sha256": sha256,
        "bytes": 10
    })
}

fn jsonl(records: &[Value]) -> Vec<u8> {
    let encoded: Vec<String> = records.iter().map(Value::to_string).collect();
    lines(&encoded)
}

fn find_from<'a>(
    report: &'a parley_vous_core::read::ProvenanceReport,
    consumer_run: &str,
    consumer_seq: u64,
    input_index: usize,
) -> &'a parley_vous_core::read::FromResolution {
    report
        .from
        .iter()
        .find(|f| {
            f.consumer_run == consumer_run
                && f.consumer_seq == consumer_seq
                && f.input_index == input_index
        })
        .unwrap_or_else(|| {
            panic!(
                "missing from ({consumer_run}, {consumer_seq}, {input_index}) in {:?}",
                report.from
            )
        })
}

fn find_tb<'a>(
    report: &'a parley_vous_core::read::ProvenanceReport,
    run: &str,
) -> &'a parley_vous_core::read::TriggeredByResolution {
    report
        .triggered_by
        .iter()
        .find(|t| t.run == run)
        .unwrap_or_else(|| {
            panic!(
                "missing triggered_by for {run} in {:?}",
                report.triggered_by
            )
        })
}

#[test]
fn agreeing_slot_stays_matched_when_sibling_slot_disagrees_across_copies() {
    // Oracle: RFC 0001 Table 1b & C7 — slot-level copy comparison marks only disagreeing slots conflicting.
    let (mut fs, env, mut opts) = world_with_history();
    let copy1 = outputs_record(
        "p1",
        2,
        100,
        &json!([
            out_produce("s1", "a.txt", SHA_A),
            out_produce("s2", "b.txt", SHA_B)
        ]),
    );
    let copy2 = outputs_record(
        "p1",
        2,
        100,
        &json!([
            out_produce("s1", "a.txt", SHA_A),
            out_produce("s2", "b.txt", SHA_C)
        ]),
    );
    let consumer = head_record(
        "c1",
        1,
        101,
        "cons",
        &json!([
            from_input("a.txt", SHA_A, "p1", "s1"),
            from_input("b.txt", SHA_B, "p1", "s2")
        ]),
        None,
        "1.0.0",
    );
    put(&mut fs, &format!("{RECEIPTS}/p1.jsonl"), &jsonl(&[copy1]));
    put_history(&mut fs, &mut opts, "seg.jsonl", &jsonl(&[copy2]));
    put(
        &mut fs,
        &format!("{RECEIPTS}/c1.jsonl"),
        &jsonl(&[consumer]),
    );

    let load = load_receipts(&fs, &env, &opts).unwrap();
    let p1 = load.bundles.iter().find(|b| b.run == "p1").unwrap();
    assert!(
        p1.defects
            .iter()
            .any(|d| d.code == DefectCode::CopiesDisagree)
    );

    let report = resolve_provenance(&load);
    assert_eq!(find_from(&report, "c1", 1, 0).status, FromStatus::Matched);
    assert_eq!(
        find_from(&report, "c1", 1, 1).status,
        FromStatus::Conflicting
    );
}

#[test]
fn slot_only_in_discarded_copy_resolves_conflicting() {
    // Oracle: RFC 0001 Table 1b & C7 — a slot bound only in a discarded copy conflicts with the copy omitting it.
    let (mut fs, env, mut opts) = world_with_history();
    let copy1 = outputs_record("p1", 2, 100, &json!([out_produce("s1", "a.txt", SHA_A)]));
    let copy2 = outputs_record(
        "p1",
        2,
        100,
        &json!([
            out_produce("s1", "a.txt", SHA_A),
            out_produce("s3", "d.txt", SHA_D)
        ]),
    );
    let consumer = head_record(
        "c1",
        1,
        101,
        "cons",
        &json!([
            from_input("a.txt", SHA_A, "p1", "s1"),
            from_input("d.txt", SHA_D, "p1", "s3")
        ]),
        None,
        "1.0.0",
    );
    put(&mut fs, &format!("{RECEIPTS}/p1.jsonl"), &jsonl(&[copy1]));
    put_history(&mut fs, &mut opts, "seg.jsonl", &jsonl(&[copy2]));
    put(
        &mut fs,
        &format!("{RECEIPTS}/c1.jsonl"),
        &jsonl(&[consumer]),
    );

    let load = load_receipts(&fs, &env, &opts).unwrap();
    let report = resolve_provenance(&load);
    assert_eq!(find_from(&report, "c1", 1, 0).status, FromStatus::Matched);
    assert_eq!(
        find_from(&report, "c1", 1, 1).status,
        FromStatus::Conflicting
    );
}

#[test]
fn slot_only_in_stood_copy_resolves_conflicting() {
    // Oracle: RFC 0001 C7 — copy order never picks a winner; symmetric to discarded-copy-only.
    let (mut fs, env, mut opts) = world_with_history();
    let copy1 = outputs_record(
        "p1",
        2,
        100,
        &json!([
            out_produce("s1", "a.txt", SHA_A),
            out_produce("s3", "d.txt", SHA_D)
        ]),
    );
    let copy2 = outputs_record("p1", 2, 100, &json!([out_produce("s1", "a.txt", SHA_A)]));
    let consumer = head_record(
        "c1",
        1,
        101,
        "cons",
        &json!([
            from_input("a.txt", SHA_A, "p1", "s1"),
            from_input("d.txt", SHA_D, "p1", "s3")
        ]),
        None,
        "1.0.0",
    );
    put(&mut fs, &format!("{RECEIPTS}/p1.jsonl"), &jsonl(&[copy1]));
    put_history(&mut fs, &mut opts, "seg.jsonl", &jsonl(&[copy2]));
    put(
        &mut fs,
        &format!("{RECEIPTS}/c1.jsonl"),
        &jsonl(&[consumer]),
    );

    let load = load_receipts(&fs, &env, &opts).unwrap();
    let report = resolve_provenance(&load);
    assert_eq!(find_from(&report, "c1", 1, 0).status, FromStatus::Matched);
    assert_eq!(
        find_from(&report, "c1", 1, 1).status,
        FromStatus::Conflicting
    );
}

#[test]
fn superseded_projection_does_not_conflict_with_unprojected_outputs() {
    // Oracle: spec §8 — an unprojected receipt copy supersedes a projected history copy.
    let (mut fs, env, mut opts) = world_with_history();
    let receipt = outputs_record(
        "p1",
        2,
        100,
        &json!([
            out_produce("s1", "a.txt", SHA_A),
            out_produce("s2", "b.txt", SHA_B)
        ]),
    );
    let proj_outputs = outputs_record("p1", 2, 100, &json!([out_produce("s1", "a.txt", SHA_A)]));
    let consumer = head_record(
        "c1",
        1,
        101,
        "cons",
        &json!([
            from_input("a.txt", SHA_A, "p1", "s1"),
            from_input("b.txt", SHA_B, "p1", "s2")
        ]),
        None,
        "1.0.0",
    );
    put(&mut fs, &format!("{RECEIPTS}/p1.jsonl"), &jsonl(&[receipt]));
    put_history(
        &mut fs,
        &mut opts,
        "proj.jsonl",
        &lines(&[
            transform("p1", 9, "narrow", SHA_A),
            proj_outputs.to_string(),
        ]),
    );
    put(
        &mut fs,
        &format!("{RECEIPTS}/c1.jsonl"),
        &jsonl(&[consumer]),
    );

    let load = load_receipts(&fs, &env, &opts).unwrap();
    let report = resolve_provenance(&load);
    assert_eq!(find_from(&report, "c1", 1, 0).status, FromStatus::Matched);
    assert_eq!(find_from(&report, "c1", 1, 1).status, FromStatus::Matched);
}

#[test]
fn copies_projected_disagree_on_outputs_resolves_slot_level_conflicting_and_matched() {
    // Oracle: RFC 0001 Table 1b & C7 — two sole projections disagreeing on outputs produce
    // CopiesProjectedDisagree: agreeing slots stay Matched, disagreeing/one-sided slots are Conflicting.
    let (mut fs, env, mut opts) = world_with_history();
    let proj_a = outputs_record(
        "p1",
        2,
        100,
        &json!([
            out_produce("s1", "a.txt", SHA_A),
            out_produce("s2", "b.txt", SHA_B)
        ]),
    );
    let proj_b = outputs_record(
        "p1",
        2,
        100,
        &json!([
            out_produce("s1", "a.txt", SHA_A),
            out_produce("s2", "b.txt", SHA_C),
            out_produce("s3", "d.txt", SHA_D)
        ]),
    );
    let consumer = head_record(
        "c1",
        1,
        101,
        "cons",
        &json!([
            from_input("a.txt", SHA_A, "p1", "s1"),
            from_input("b.txt", SHA_B, "p1", "s2"),
            from_input("d.txt", SHA_D, "p1", "s3")
        ]),
        None,
        "1.0.0",
    );
    put_history(
        &mut fs,
        &mut opts,
        "a.jsonl",
        &lines(&[transform("p1", 9, "proj-a", SHA_A), proj_a.to_string()]),
    );
    put_history(
        &mut fs,
        &mut opts,
        "b.jsonl",
        &lines(&[transform("p1", 9, "proj-b", SHA_B), proj_b.to_string()]),
    );
    put(
        &mut fs,
        &format!("{RECEIPTS}/c1.jsonl"),
        &jsonl(&[consumer]),
    );

    let load = load_receipts(&fs, &env, &opts).unwrap();
    let p1 = load.bundles.iter().find(|b| b.run == "p1").unwrap();
    assert!(
        p1.defects
            .iter()
            .any(|d| d.code == DefectCode::CopiesProjectedDisagree)
    );

    let report = resolve_provenance(&load);
    assert_eq!(find_from(&report, "c1", 1, 0).status, FromStatus::Matched);
    assert_eq!(
        find_from(&report, "c1", 1, 1).status,
        FromStatus::Conflicting
    );
    assert_eq!(
        find_from(&report, "c1", 1, 2).status,
        FromStatus::Conflicting
    );
}

#[test]
fn copies_projected_disagree_on_triggered_by_resolves_conflicting() {
    // Oracle: RFC 0001 Table 1c — two sole projections disagreeing on triggered_by resolve Conflicting.
    let (mut fs, env, mut opts) = world_with_history();
    let parent1 = head_record("parent-1", 1, 90, "p", &json!([]), None, "1.0.0");
    let parent2 = head_record("parent-2", 1, 91, "p", &json!([]), None, "1.0.0");
    let child_a = head_record(
        "child",
        1,
        100,
        "c",
        &json!([]),
        Some(("parent-1", 1)),
        "1.0.0",
    );
    let child_b = head_record(
        "child",
        1,
        100,
        "c",
        &json!([]),
        Some(("parent-2", 1)),
        "1.0.0",
    );
    put(
        &mut fs,
        &format!("{RECEIPTS}/parents.jsonl"),
        &jsonl(&[parent1, parent2]),
    );
    put_history(
        &mut fs,
        &mut opts,
        "a.jsonl",
        &lines(&[transform("child", 9, "proj-a", SHA_A), child_a.to_string()]),
    );
    put_history(
        &mut fs,
        &mut opts,
        "b.jsonl",
        &lines(&[transform("child", 9, "proj-b", SHA_B), child_b.to_string()]),
    );

    let load = load_receipts(&fs, &env, &opts).unwrap();
    let report = resolve_provenance(&load);
    assert_eq!(
        find_tb(&report, "child").status,
        TriggeredByStatus::Conflicting
    );
}

#[test]
fn copies_projected_disagree_on_head_tool_marks_target_run_conflicting() {
    // Oracle: RFC 0001 contracts (run-id collision) — two sole projections of a head with different
    // tool mark the run conflicting for both `from` and `triggered_by`.
    let (mut fs, env, mut opts) = world_with_history();
    let head_a = head_record("p1", 1, 100, "tool-a", &json!([]), None, "1.0.0");
    let head_b = head_record("p1", 1, 100, "tool-b", &json!([]), None, "1.0.0");
    let out = outputs_record("p1", 2, 101, &json!([out_produce("s1", "a.txt", SHA_A)]));
    let consumer = head_record(
        "c1",
        1,
        102,
        "cons",
        &json!([from_input("a.txt", SHA_A, "p1", "s1")]),
        Some(("p1", 1)),
        "1.0.0",
    );
    put_history(
        &mut fs,
        &mut opts,
        "a.jsonl",
        &lines(&[
            transform("p1", 9, "proj-a", SHA_A),
            head_a.to_string(),
            out.to_string(),
        ]),
    );
    put_history(
        &mut fs,
        &mut opts,
        "b.jsonl",
        &lines(&[
            transform("p1", 9, "proj-b", SHA_B),
            head_b.to_string(),
            out.to_string(),
        ]),
    );
    put(
        &mut fs,
        &format!("{RECEIPTS}/c1.jsonl"),
        &jsonl(&[consumer]),
    );

    let load = load_receipts(&fs, &env, &opts).unwrap();
    let report = resolve_provenance(&load);
    assert_eq!(
        find_from(&report, "c1", 1, 0).status,
        FromStatus::Conflicting
    );
    assert_eq!(
        find_tb(&report, "c1").status,
        TriggeredByStatus::Conflicting
    );
}

#[test]
fn cross_event_copies_disagree_outputs_stood_step_discarded_resolves_conflicting() {
    // Oracle: RFC 0001 Table 1b & C7 — cross-event CopiesDisagree at the outputs seq conflicts.
    let (mut fs, env, mut opts) = world_with_history();
    let out = outputs_record("p1", 2, 100, &json!([out_produce("s1", "a.txt", SHA_A)]));
    let step = step_record("p1", 2, 100);
    let consumer = head_record(
        "c1",
        1,
        101,
        "cons",
        &json!([from_input("a.txt", SHA_A, "p1", "s1")]),
        None,
        "1.0.0",
    );
    put(&mut fs, &format!("{RECEIPTS}/p1.jsonl"), &jsonl(&[out]));
    put_history(&mut fs, &mut opts, "seg.jsonl", &jsonl(&[step]));
    put(
        &mut fs,
        &format!("{RECEIPTS}/c1.jsonl"),
        &jsonl(&[consumer]),
    );

    let load = load_receipts(&fs, &env, &opts).unwrap();
    let report = resolve_provenance(&load);
    assert_eq!(
        find_from(&report, "c1", 1, 0).status,
        FromStatus::Conflicting
    );
}

#[test]
fn cross_event_copies_disagree_step_stood_outputs_discarded_resolves_conflicting() {
    // Oracle: RFC 0001 Table 1b & C7 — reversed order (step stood, outputs discarded) still conflicts.
    let (mut fs, env, mut opts) = world_with_history();
    let step = step_record("p1", 2, 100);
    let out = outputs_record("p1", 2, 100, &json!([out_produce("s1", "a.txt", SHA_A)]));
    let consumer = head_record(
        "c1",
        1,
        101,
        "cons",
        &json!([from_input("a.txt", SHA_A, "p1", "s1")]),
        None,
        "1.0.0",
    );
    put(&mut fs, &format!("{RECEIPTS}/p1.jsonl"), &jsonl(&[step]));
    put_history(&mut fs, &mut opts, "seg.jsonl", &jsonl(&[out]));
    put(
        &mut fs,
        &format!("{RECEIPTS}/c1.jsonl"),
        &jsonl(&[consumer]),
    );

    let load = load_receipts(&fs, &env, &opts).unwrap();
    let report = resolve_provenance(&load);
    assert_eq!(
        find_from(&report, "c1", 1, 0).status,
        FromStatus::Conflicting
    );
}

#[test]
fn cross_event_copies_disagree_on_triggered_by_carrier_resolves_conflicting() {
    // Oracle: RFC 0001 Table 1c — cross-event CopiesDisagree on a triggered_by carrier conflicts in both orders.
    let parent = head_record("parent", 1, 90, "p", &json!([]), None, "1.0.0");
    let head = head_record(
        "child",
        1,
        100,
        "c",
        &json!([]),
        Some(("parent", 1)),
        "1.0.0",
    );
    let step = step_record("child", 1, 100);

    // Order 1: head stood, step discarded.
    {
        let (mut fs, env, mut opts) = world_with_history();
        put(
            &mut fs,
            &format!("{RECEIPTS}/parent.jsonl"),
            &jsonl(std::slice::from_ref(&parent)),
        );
        put(
            &mut fs,
            &format!("{RECEIPTS}/child.jsonl"),
            &jsonl(std::slice::from_ref(&head)),
        );
        put_history(
            &mut fs,
            &mut opts,
            "seg.jsonl",
            &jsonl(std::slice::from_ref(&step)),
        );
        let load = load_receipts(&fs, &env, &opts).unwrap();
        let report = resolve_provenance(&load);
        assert_eq!(
            find_tb(&report, "child").status,
            TriggeredByStatus::Conflicting
        );
    }

    // Order 2: step stood, head discarded.
    {
        let (mut fs, env, mut opts) = world_with_history();
        put(
            &mut fs,
            &format!("{RECEIPTS}/parent.jsonl"),
            &jsonl(&[parent]),
        );
        put(&mut fs, &format!("{RECEIPTS}/child.jsonl"), &jsonl(&[step]));
        put_history(&mut fs, &mut opts, "seg.jsonl", &jsonl(&[head]));
        let load = load_receipts(&fs, &env, &opts).unwrap();
        let report = resolve_provenance(&load);
        assert_eq!(
            find_tb(&report, "child").status,
            TriggeredByStatus::Conflicting
        );
    }
}

#[test]
fn triggered_by_into_run_with_conflicting_heads_resolves_conflicting() {
    // Oracle: RFC 0001 contracts — two heads with one run and different tool/t make EVERY reference
    // into that run (both `from` and `triggered_by`) resolve `conflicting`.
    let records = vec![
        head_record("parent", 1, 100, "tool-a", &json!([]), None, "1.0.0"),
        head_record("parent", 2, 100, "tool-b", &json!([]), None, "1.0.0"),
        head_record(
            "child",
            1,
            101,
            "c",
            &json!([]),
            Some(("parent", 1)),
            "1.0.0",
        ),
    ];
    let load = load_from_records(&records);
    let report = resolve_provenance(&load);
    let tb = find_tb(&report, "child");
    assert_eq!(tb.status, TriggeredByStatus::Conflicting);
    assert_eq!(tb.target_run.as_deref(), Some("parent"));
    assert_eq!(tb.target_seq, Some(1));
}

#[test]
fn same_seq_head_copies_disagree_on_tool_marks_run_conflicting_for_from_and_triggered_by() {
    // Oracle: RFC 0001 contracts — two unprojected copies of one head seq with different tool
    // mark the run conflicting for both `from` and `triggered_by`.
    let (mut fs, env, mut opts) = world_with_history();
    let head1 = head_record("p1", 1, 100, "tool-a", &json!([]), None, "1.0.0");
    let head2 = head_record("p1", 1, 100, "tool-b", &json!([]), None, "1.0.0");
    let out = outputs_record("p1", 2, 101, &json!([out_produce("s1", "a.txt", SHA_A)]));
    let consumer = head_record(
        "c1",
        1,
        102,
        "cons",
        &json!([from_input("a.txt", SHA_A, "p1", "s1")]),
        Some(("p1", 1)),
        "1.0.0",
    );
    put(
        &mut fs,
        &format!("{RECEIPTS}/p1.jsonl"),
        &jsonl(&[head1, out]),
    );
    put_history(&mut fs, &mut opts, "seg.jsonl", &jsonl(&[head2]));
    put(
        &mut fs,
        &format!("{RECEIPTS}/c1.jsonl"),
        &jsonl(&[consumer]),
    );

    let load = load_receipts(&fs, &env, &opts).unwrap();
    let report = resolve_provenance(&load);
    assert_eq!(
        find_from(&report, "c1", 1, 0).status,
        FromStatus::Conflicting
    );
    assert_eq!(
        find_tb(&report, "c1").status,
        TriggeredByStatus::Conflicting
    );
}

#[test]
fn partial_future_version_head_does_not_poison_conflicting_runs() {
    // Oracle: RFC 0001 Table 1a & spec §4.5 — a Validation::Partial future-version receipt.head
    // is not interpreted and must not poison conflicting_runs.
    let records = vec![
        head_record("p1", 1, 100, "tool-a", &json!([]), None, "1.0.0"),
        head_record("p1", 2, 200, "tool-b", &json!([]), None, "99.0.0"),
        outputs_record("p1", 3, 101, &json!([out_produce("s1", "a.txt", SHA_A)])),
        head_record(
            "c1",
            1,
            102,
            "cons",
            &json!([from_input("a.txt", SHA_A, "p1", "s1")]),
            Some(("p1", 1)),
            "1.0.0",
        ),
    ];
    let load = load_from_records(&records);
    let report = resolve_provenance(&load);
    assert_eq!(find_from(&report, "c1", 1, 0).status, FromStatus::Matched);
    assert_eq!(find_tb(&report, "c1").status, TriggeredByStatus::Held);
}

#[test]
fn partial_future_version_head_copy_at_same_seq_does_not_poison_conflicting_runs() {
    // Oracle: RFC 0001 Table 1a & spec §4.5 — a Partial future-version copy of a head at the same
    // seq must not poison conflicting_runs.
    let (mut fs, env, mut opts) = world_with_history();
    let head_v1 = head_record("p1", 1, 100, "tool-a", &json!([]), None, "1.0.0");
    let head_v99 = head_record("p1", 1, 200, "tool-b", &json!([]), None, "99.0.0");
    let out = outputs_record("p1", 2, 101, &json!([out_produce("s1", "a.txt", SHA_A)]));
    let consumer = head_record(
        "c1",
        1,
        102,
        "cons",
        &json!([from_input("a.txt", SHA_A, "p1", "s1")]),
        Some(("p1", 1)),
        "1.0.0",
    );
    put(
        &mut fs,
        &format!("{RECEIPTS}/p1.jsonl"),
        &jsonl(&[head_v1, out]),
    );
    put_history(&mut fs, &mut opts, "seg.jsonl", &jsonl(&[head_v99]));
    put(
        &mut fs,
        &format!("{RECEIPTS}/c1.jsonl"),
        &jsonl(&[consumer]),
    );

    let load = load_receipts(&fs, &env, &opts).unwrap();
    let report = resolve_provenance(&load);
    assert_eq!(find_from(&report, "c1", 1, 0).status, FromStatus::Matched);
    assert_eq!(find_tb(&report, "c1").status, TriggeredByStatus::Held);
}

#[test]
fn mixed_cyclic_and_acyclic_from_on_same_consumer_marks_only_cyclic_edge_invalid() {
    // Oracle: OG-30 — cycle detection is edge-level; an independent acyclic `from` on a consumer
    // that also has a cyclic `from` resolves Matched, not Invalid(Cycle).
    let records = vec![
        outputs_record("p0", 2, 90, &json!([out_produce("s0", "base.txt", SHA_B)])),
        head_record(
            "r1",
            1,
            100,
            "tool-a",
            &json!([
                from_input("self.txt", SHA_A, "r1", "s1"),
                from_input("base.txt", SHA_B, "p0", "s0")
            ]),
            None,
            "1.0.0",
        ),
        outputs_record("r1", 2, 101, &json!([out_produce("s1", "self.txt", SHA_A)])),
    ];
    let load = load_from_records(&records);
    let report = resolve_provenance(&load);

    let cyclic = find_from(&report, "r1", 1, 0);
    assert_eq!(cyclic.status, FromStatus::Invalid);
    assert_eq!(cyclic.invalid_reason, Some(FromInvalidReason::Cycle));
    assert!(cyclic.cycle);

    let acyclic = find_from(&report, "r1", 1, 1);
    assert_eq!(acyclic.status, FromStatus::Matched);
    assert_eq!(acyclic.invalid_reason, None);
    assert!(!acyclic.cycle);
}

#[test]
fn later_receipt_inputs_referencing_earlier_same_run_output_resolves_matched() {
    // Oracle: OG-30 — a later `receipt.inputs` referencing an earlier `receipt.outputs` in the
    // same run is acyclic and must resolve Matched, not Invalid(Cycle).
    let records = vec![
        head_record("r1", 1, 100, "tool-a", &json!([]), None, "1.0.0"),
        outputs_record("r1", 2, 101, &json!([out_produce("s1", "a.txt", SHA_A)])),
        inputs_record(
            "r1",
            3,
            102,
            &json!([from_input("a.txt", SHA_A, "r1", "s1")]),
        ),
    ];
    let load = load_from_records(&records);
    let report = resolve_provenance(&load);
    let res = find_from(&report, "r1", 3, 0);
    assert_eq!(res.status, FromStatus::Matched);
    assert_eq!(res.invalid_reason, None);
    assert!(!res.cycle);
}

#[test]
fn downstream_consumer_of_cyclic_producer_is_not_marked_cyclic() {
    // Oracle: OG-30 — edge-level cycle membership marks only edges on a cycle, never downstream edges.
    let records = vec![
        head_record(
            "r1",
            1,
            100,
            "tool-a",
            &json!([from_input("self.txt", SHA_A, "r1", "s1")]),
            None,
            "1.0.0",
        ),
        outputs_record("r1", 2, 101, &json!([out_produce("s1", "self.txt", SHA_A)])),
        head_record(
            "c2",
            1,
            102,
            "cons",
            &json!([from_input("self.txt", SHA_A, "r1", "s1")]),
            None,
            "1.0.0",
        ),
    ];
    let load = load_from_records(&records);
    let report = resolve_provenance(&load);

    let cyclic = find_from(&report, "r1", 1, 0);
    assert_eq!(cyclic.status, FromStatus::Invalid);
    assert_eq!(cyclic.invalid_reason, Some(FromInvalidReason::Cycle));
    assert!(cyclic.cycle);

    let downstream = find_from(&report, "c2", 1, 0);
    assert_eq!(downstream.status, FromStatus::Matched);
    assert_eq!(downstream.invalid_reason, None);
    assert!(!downstream.cycle);
}

#[test]
fn deep_linear_provenance_chain_stays_linear_time_and_stack_safe() {
    // Oracle: #820 risk guard — O(V+E) iterative SCC handles deep chains without quadratic blowup
    // or stack overflow.
    const N: usize = 2_000;
    let validator = Validator::shipped();
    let sample_head = head_record(
        "r1",
        1,
        101,
        "t",
        &json!([from_input("f.txt", SHA_A, "r0", "s")]),
        None,
        "1.0.0",
    );
    let head_validation = validator.validate(&sample_head);
    assert!(matches!(
        head_validation,
        parley_vous_core::read::Validation::Validated { .. }
    ));
    let sample_out = outputs_record("r0", 2, 101, &json!([out_produce("s", "f.txt", SHA_A)]));
    let out_validation = validator.validate(&sample_out);
    assert!(matches!(
        out_validation,
        parley_vous_core::read::Validation::Validated { .. }
    ));

    let make_loaded = |run: String,
                       seq: u64,
                       t: u64,
                       event: &str,
                       value: Value,
                       validation: parley_vous_core::read::Validation| {
        LoadedRecord {
            run,
            seq,
            event: Some(event.to_owned()),
            t: Some(t),
            file: "fixture.jsonl".to_owned(),
            line: usize::try_from(seq).unwrap(),
            copies: 1,
            from_sidecar: false,
            restored_by: Vec::new(),
            projected: false,
            projected_by: Vec::new(),
            value,
            violations: Vec::new(),
            pair: PairStatus::Shipped,
            run_held_back: false,
            opener_only: false,
            validation,
            copies_disagree: false,
        }
    };

    let mut bundles = Vec::with_capacity(N);
    for i in 0..N {
        let run = format!("r{i}");
        let t = 100 + u64::try_from(i).unwrap();
        let inputs = if i == 0 {
            json!([])
        } else {
            let prev = format!("r{}", i - 1);
            json!([from_input("f.txt", SHA_A, &prev, "s")])
        };
        let head = head_record(&run, 1, t, "t", &inputs, None, "1.0.0");
        let out = outputs_record(&run, 2, t, &json!([out_produce("s", "f.txt", SHA_A)]));
        bundles.push(Bundle {
            run: run.clone(),
            records: vec![
                make_loaded(
                    run.clone(),
                    1,
                    t,
                    "receipt.head",
                    head,
                    head_validation.clone(),
                ),
                make_loaded(run, 2, t, "receipt.outputs", out, out_validation.clone()),
            ],
            ..Bundle::default()
        });
    }

    let mut load = Load::default();
    load.bundles = bundles;
    let report = resolve_provenance(&load);
    assert_eq!(report.from.len(), N - 1);
    assert!(
        report
            .from
            .iter()
            .all(|f| f.status == FromStatus::Matched && !f.cycle)
    );
}

fn expected_og47_golden_status(name: &str, slot: &str) -> FromStatus {
    match (name, slot) {
        ("og47-produce-digested-with-bytes", "out-1")
        | ("og47-modify-digested-without-bytes", "out-2")
        | ("og47-unknown-op-validates-as-reserved-open", "ext-2")
        | ("og47-open-world-extra-fields", "out-open") => FromStatus::Matched,
        ("og47-produce-withheld-and-unknown-distinct", "secret-out")
        | ("og47-unknown-op-validates-as-reserved-open", "ext-3") => FromStatus::Withheld,
        ("og47-produce-withheld-and-unknown-distinct", "uncertain-out")
        | ("og47-delete-observed-absent", "del-1")
        | ("og47-delete-attempted-unknown", "del-2")
        | ("og47-unknown-op-validates-as-reserved-open", "ext-1") => FromStatus::MatchedUnchecked,
        other => panic!("unexpected OG-47 golden slot {other:?}"),
    }
}

#[test]
fn all_eight_og47_table5a_negative_fixtures_do_not_bind_slots() {
    // Oracle: RFC 0001 Table 5a & conformance/og/OG-47/records.jsonl — all 8 `table5a_negative`
    // records must be rejected (never bind a slot), while all 7 `golden` records bind normally.
    let path = corpus_path("OG-47/records.jsonl");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let mut negative_checked = 0usize;
    let mut golden_checked = 0usize;

    for (line_no, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let fx: Value = serde_json::from_str(line)
            .unwrap_or_else(|e| panic!("OG-47:{}: invalid json: {e}", line_no + 1));
        let name = fx["name"].as_str().unwrap();
        let group = fx["group"].as_str().unwrap();
        if !matches!(group, "table5a_negative" | "golden") {
            continue;
        }
        let run = fx["record"]["run"].as_str().unwrap().to_owned();
        let expected_seq = fx["record"]["seq"].as_u64().unwrap();
        let outputs = fx["record"]["outputs"].as_array().unwrap();
        let slots: Vec<String> = outputs
            .iter()
            .map(|e| e["slot"].as_str().unwrap().to_owned())
            .collect();
        let inputs: Vec<Value> = outputs
            .iter()
            .map(|e| {
                let slot = e["slot"].as_str().unwrap();
                let sha = e.get("sha256").and_then(Value::as_str).unwrap_or(SHA_A);
                from_input("x.bin", sha, &run, slot)
            })
            .collect();
        let record = fx["record"].clone();
        let consumer = head_record(
            "consumer",
            1,
            1_766_091_699_999,
            "cons",
            &Value::Array(inputs),
            None,
            "1.0.0",
        );

        match group {
            "table5a_negative" => {
                let expected = if name == "neg-table5a-duplicate-slot-in-record" {
                    FromStatus::Conflicting
                } else {
                    FromStatus::Unresolved
                };
                let load = load_from_records(&[record, consumer]);
                let report = resolve_provenance(&load);
                for (idx, slot) in slots.iter().enumerate() {
                    let got = find_from(&report, "consumer", 1, idx);
                    assert_eq!(
                        got.status, expected,
                        "OG-47 table5a_negative fixture {name} slot {slot} mismatch, got {got:?}"
                    );
                }
                negative_checked += 1;
            }
            "golden" => {
                let load = load_from_records(&[record, consumer]);
                let report = resolve_provenance(&load);
                for (idx, slot) in slots.iter().enumerate() {
                    let got = find_from(&report, "consumer", 1, idx);
                    let expected_status = expected_og47_golden_status(name, slot);
                    assert_eq!(
                        got.binding_seq,
                        Some(expected_seq),
                        "OG-47 golden fixture {name} slot {slot} must record binding_seq, got {got:?}"
                    );
                    assert_eq!(
                        got.status, expected_status,
                        "OG-47 golden fixture {name} slot {slot} status mismatch, got {got:?}"
                    );
                }
                golden_checked += 1;
            }
            _ => {}
        }
    }

    assert_eq!(
        negative_checked, 8,
        "expected all 8 OG-47 table5a_negative fixtures"
    );
    assert_eq!(golden_checked, 7, "expected all 7 OG-47 golden fixtures");
}

#[test]
fn partial_future_version_outputs_copy_keeps_validated_slots_matched_and_marks_unbound_not_interpreted()
 {
    // Oracle: RFC 0001 Table 1a & Table 1b — an uninterpreted future-version copy (`Validation::Partial`)
    // must not fabricate `Conflicting` on validated slots, while unbound slots still resolve
    // `BindingNotInterpreted`.
    let (mut fs, env, mut opts) = world_with_history();
    let copy_v1 = outputs_record("p1", 2, 100, &json!([out_produce("s1", "a.txt", SHA_A)]));
    let mut copy_v99 = copy_v1.clone();
    copy_v99["_schema"]["version"] = json!("99.0.0");
    let consumer = head_record(
        "c1",
        1,
        101,
        "cons",
        &json!([
            from_input("a.txt", SHA_A, "p1", "s1"),
            from_input("b.txt", SHA_B, "p1", "s_other")
        ]),
        None,
        "1.0.0",
    );
    put(&mut fs, &format!("{RECEIPTS}/p1.jsonl"), &jsonl(&[copy_v1]));
    put_history(&mut fs, &mut opts, "seg.jsonl", &jsonl(&[copy_v99]));
    put(
        &mut fs,
        &format!("{RECEIPTS}/c1.jsonl"),
        &jsonl(&[consumer]),
    );

    let load = load_receipts(&fs, &env, &opts).unwrap();
    let report = resolve_provenance(&load);
    assert_eq!(find_from(&report, "c1", 1, 0).status, FromStatus::Matched);
    assert_eq!(
        find_from(&report, "c1", 1, 1).status,
        FromStatus::BindingNotInterpreted
    );
}

#[test]
fn invalid_outputs_copy_alongside_validated_copy_resolves_conflicting() {
    // Oracle: RFC 0001 Table 1b & C7 — a genuinely invalid copy (schema-invalid or Table 5a failure)
    // competing at the same seq still marks the slot Conflicting.
    let (mut fs, env, mut opts) = world_with_history();
    let valid_copy = outputs_record("p1", 2, 100, &json!([out_produce("s1", "a.txt", SHA_A)]));
    let bad_copy = outputs_record(
        "p1",
        2,
        100,
        &json!([{
            "slot": "s1",
            "path": "a.txt",
            "op": "delete",
            "sha256": SHA_A
        }]),
    );
    let consumer = head_record(
        "c1",
        1,
        101,
        "cons",
        &json!([from_input("a.txt", SHA_A, "p1", "s1")]),
        None,
        "1.0.0",
    );
    put(
        &mut fs,
        &format!("{RECEIPTS}/p1.jsonl"),
        &jsonl(&[valid_copy]),
    );
    put_history(&mut fs, &mut opts, "seg.jsonl", &jsonl(&[bad_copy]));
    put(
        &mut fs,
        &format!("{RECEIPTS}/c1.jsonl"),
        &jsonl(&[consumer]),
    );

    let load = load_receipts(&fs, &env, &opts).unwrap();
    let report = resolve_provenance(&load);
    assert_eq!(
        find_from(&report, "c1", 1, 0).status,
        FromStatus::Conflicting
    );
}

#[test]
fn partial_future_version_triggered_by_copy_does_not_fabricate_conflict() {
    // Oracle: RFC 0001 Table 1a & Table 1c — an uninterpreted future-version head copy
    // (`Validation::Partial`) must not fabricate `TriggeredByStatus::Conflicting`.
    let (mut fs, env, mut opts) = world_with_history();
    let parent = head_record("parent", 1, 90, "p", &json!([]), None, "1.0.0");
    let child_v1 = head_record(
        "child",
        1,
        100,
        "c",
        &json!([]),
        Some(("parent", 1)),
        "1.0.0",
    );
    let child_v99 = head_record(
        "child",
        1,
        100,
        "c",
        &json!([]),
        Some(("other", 1)),
        "99.0.0",
    );
    put(
        &mut fs,
        &format!("{RECEIPTS}/parent.jsonl"),
        &jsonl(&[parent]),
    );
    put(
        &mut fs,
        &format!("{RECEIPTS}/child.jsonl"),
        &jsonl(&[child_v1]),
    );
    put_history(&mut fs, &mut opts, "seg.jsonl", &jsonl(&[child_v99]));

    let load = load_receipts(&fs, &env, &opts).unwrap();
    let report = resolve_provenance(&load);
    assert_eq!(find_tb(&report, "child").status, TriggeredByStatus::Held);
}

#[test]
fn reserved_open_op_with_sha256_and_state_does_not_reject_record_or_sibling_binding() {
    // Oracle: RFC 0001 Table 5a row 6 — an unknown reserved-open `op` permits any combination of
    // `sha256`, `bytes`, and `state`, and must not reject the record or drop sibling bindings.
    let records = vec![
        outputs_record(
            "p1",
            2,
            100,
            &json!([
                {
                    "slot": "ext-1",
                    "path": "bin/tool",
                    "op": "chmod",
                    "sha256": SHA_B,
                    "state": "unknown"
                },
                out_produce("s1", "a.txt", SHA_A)
            ]),
        ),
        head_record(
            "c1",
            1,
            101,
            "cons",
            &json!([
                from_input("a.txt", SHA_A, "p1", "s1"),
                from_input("bin/tool", SHA_B, "p1", "ext-1")
            ]),
            None,
            "1.0.0",
        ),
    ];
    let load = load_from_records(&records);
    let report = resolve_provenance(&load);
    assert_eq!(find_from(&report, "c1", 1, 0).status, FromStatus::Matched);
    assert_eq!(
        find_from(&report, "c1", 1, 1).status,
        FromStatus::MatchedUnchecked
    );
}

#[test]
fn later_duplicate_slot_record_marks_earlier_bound_slot_conflicting() {
    // Oracle: RFC 0001 "A binding" + OG-50 + Table 5a — a later duplicate-slot record is rejected
    // for non-duplicated siblings, while preserving `Conflicting` on the duplicated slot even when
    // an earlier valid record already bound it.
    let records = vec![
        outputs_record("p1", 2, 100, &json!([out_produce("s1", "a.txt", SHA_A)])),
        outputs_record(
            "p1",
            3,
            101,
            &json!([
                out_produce("s1", "a.txt", SHA_A),
                out_produce("s1", "a.txt", SHA_B),
                out_produce("s2", "b.txt", SHA_C)
            ]),
        ),
        head_record(
            "c1",
            1,
            102,
            "cons",
            &json!([
                from_input("a.txt", SHA_A, "p1", "s1"),
                from_input("b.txt", SHA_C, "p1", "s2")
            ]),
            None,
            "1.0.0",
        ),
    ];
    let load = load_from_records(&records);
    let report = resolve_provenance(&load);
    assert_eq!(
        find_from(&report, "c1", 1, 0).status,
        FromStatus::Conflicting
    );
    assert_eq!(
        find_from(&report, "c1", 1, 1).status,
        FromStatus::Unresolved
    );
}

#[test]
fn same_record_identical_duplicate_slot_resolves_conflicting_not_matched() {
    // Oracle: RFC 0001 "A binding" + Table 5a — restatement applies only to a *later* record;
    // duplicating a slot within the same record is a Table 5a violation and marks the slot Conflicting.
    let records = vec![
        outputs_record(
            "p1",
            2,
            100,
            &json!([
                out_produce("s1", "a.txt", SHA_A),
                out_produce("s1", "a.txt", SHA_A)
            ]),
        ),
        head_record(
            "c1",
            1,
            101,
            "cons",
            &json!([from_input("a.txt", SHA_A, "p1", "s1")]),
            None,
            "1.0.0",
        ),
    ];
    let load = load_from_records(&records);
    let report = resolve_provenance(&load);
    assert_eq!(
        find_from(&report, "c1", 1, 0).status,
        FromStatus::Conflicting
    );
}

#[test]
fn partial_future_version_step_at_same_seq_does_not_conflict_with_outputs_or_triggered_by() {
    // Oracle: RFC 0001 Table 1a & 1b/1c — a Validation::Partial future-version record of another
    // event (`receipt.step@99.0.0`) is uninterpreted and must not turn validated outputs or
    // `triggered_by` carriers at the same seq into `Conflicting`.
    let (mut fs, env, mut opts) = world_with_history();
    let parent = head_record("parent", 1, 90, "p", &json!([]), None, "1.0.0");
    let out = outputs_record("p1", 2, 100, &json!([out_produce("s1", "a.txt", SHA_A)]));
    let mut future_step_p1 = step_record("p1", 2, 100);
    future_step_p1["_schema"]["version"] = json!("99.0.0");

    let child_head = head_record(
        "child",
        1,
        101,
        "cons",
        &json!([from_input("a.txt", SHA_A, "p1", "s1")]),
        Some(("parent", 1)),
        "1.0.0",
    );
    let mut future_step_child = step_record("child", 1, 101);
    future_step_child["_schema"]["version"] = json!("99.0.0");

    put(
        &mut fs,
        &format!("{RECEIPTS}/parent.jsonl"),
        &jsonl(&[parent]),
    );
    put(&mut fs, &format!("{RECEIPTS}/p1.jsonl"), &jsonl(&[out]));
    put(
        &mut fs,
        &format!("{RECEIPTS}/child.jsonl"),
        &jsonl(&[child_head]),
    );
    put_history(
        &mut fs,
        &mut opts,
        "seg.jsonl",
        &jsonl(&[future_step_p1, future_step_child]),
    );

    let load = load_receipts(&fs, &env, &opts).unwrap();
    let report = resolve_provenance(&load);
    assert_eq!(
        find_from(&report, "child", 1, 0).status,
        FromStatus::Matched
    );
    assert_eq!(find_tb(&report, "child").status, TriggeredByStatus::Held);
}

#[test]
fn competing_table5a_rejected_copy_marks_its_unique_slot_binding_not_interpreted() {
    // Oracle: RFC 0001 Table 1b & Table 3b-i — when competing copies disagree and one fails Table
    // 5a, a slot named only by the rejected copy resolves `BindingNotInterpreted` (both when the
    // valid copy has other slots and when it has no slots).
    let bad_copy = outputs_record(
        "p1",
        2,
        100,
        &json!([
            out_produce("s2", "b.txt", SHA_B),
            {
                "slot": "bad",
                "path": "gone.txt",
                "op": "delete",
                "sha256": SHA_C
            }
        ]),
    );

    // Case 1: valid copy A binds s1 (lacks s2); competing copy B names s2 and fails Table 5a.
    {
        let (mut fs, env, mut opts) = world_with_history();
        let copy_a = outputs_record("p1", 2, 100, &json!([out_produce("s1", "a.txt", SHA_A)]));
        let consumer = head_record(
            "c1",
            1,
            101,
            "cons",
            &json!([
                from_input("a.txt", SHA_A, "p1", "s1"),
                from_input("b.txt", SHA_B, "p1", "s2")
            ]),
            None,
            "1.0.0",
        );
        put(&mut fs, &format!("{RECEIPTS}/p1.jsonl"), &jsonl(&[copy_a]));
        put_history(
            &mut fs,
            &mut opts,
            "seg.jsonl",
            &jsonl(std::slice::from_ref(&bad_copy)),
        );
        put(
            &mut fs,
            &format!("{RECEIPTS}/c1.jsonl"),
            &jsonl(&[consumer]),
        );

        let load = load_receipts(&fs, &env, &opts).unwrap();
        let report = resolve_provenance(&load);
        assert_eq!(
            find_from(&report, "c1", 1, 0).status,
            FromStatus::Conflicting
        );
        assert_eq!(
            find_from(&report, "c1", 1, 1).status,
            FromStatus::BindingNotInterpreted
        );
    }

    // Case 2: valid copy A has no slots; competing copy B names s2 and fails Table 5a.
    {
        let (mut fs, env, mut opts) = world_with_history();
        let empty_a = outputs_record("p1", 2, 100, &json!([]));
        let consumer = head_record(
            "c1",
            1,
            101,
            "cons",
            &json!([from_input("b.txt", SHA_B, "p1", "s2")]),
            None,
            "1.0.0",
        );
        put(&mut fs, &format!("{RECEIPTS}/p1.jsonl"), &jsonl(&[empty_a]));
        put_history(&mut fs, &mut opts, "seg.jsonl", &jsonl(&[bad_copy]));
        put(
            &mut fs,
            &format!("{RECEIPTS}/c1.jsonl"),
            &jsonl(&[consumer]),
        );

        let load = load_receipts(&fs, &env, &opts).unwrap();
        let report = resolve_provenance(&load);
        assert_eq!(
            find_from(&report, "c1", 1, 0).status,
            FromStatus::BindingNotInterpreted
        );
    }
}

#[test]
fn validated_triggered_by_copies_conflict_on_extension_members_and_allow_omission() {
    // Case 1: Two schema-valid competing copies share triggered_by.(run, seq) but differ in
    // open RecordId extension members -> Conflicting (spec §1.3, contracts Table 1c).
    {
        let (mut fs, env, mut opts) = world_with_history();
        let parent = head_record("p1", 1, 90, "prod", &json!([]), None, "1.0.0");
        let mut copy_a = head_record("c1", 1, 100, "cons", &json!([]), Some(("p1", 1)), "1.0.0");
        copy_a["triggered_by"]["note"] = json!("a");
        let mut copy_b = head_record("c1", 1, 100, "cons", &json!([]), Some(("p1", 1)), "1.0.0");
        copy_b["triggered_by"]["note"] = json!("b");
        put(&mut fs, &format!("{RECEIPTS}/p1.jsonl"), &jsonl(&[parent]));
        put(&mut fs, &format!("{RECEIPTS}/c1.jsonl"), &jsonl(&[copy_a]));
        put_history(&mut fs, &mut opts, "seg.jsonl", &jsonl(&[copy_b]));

        let load = load_receipts(&fs, &env, &opts).unwrap();
        let report = resolve_provenance(&load);
        let tb = find_tb(&report, "c1");
        assert_eq!(tb.status, TriggeredByStatus::Conflicting);
        assert_eq!(tb.target_run, None);
        assert_eq!(tb.target_seq, None);
    }

    // Case 2: Under spec §1.3, omitting an optional field in one copy is not a shared-field
    // disagreement. Trigger a real CopiesDisagree on an unrelated field (`resolved`) so
    // `collect_competing_triggered_by` actually executes, and verify the carried edge stays Held.
    {
        let (mut fs, env, mut opts) = world_with_history();
        let parent = head_record("p1", 1, 90, "prod", &json!([]), None, "1.0.0");
        let mut copy_with = head_record("c1", 1, 100, "cons", &json!([]), Some(("p1", 1)), "1.0.0");
        copy_with["resolved"] = json!({"k": "a"});
        let mut copy_without = head_record("c1", 1, 100, "cons", &json!([]), None, "1.0.0");
        copy_without["resolved"] = json!({"k": "b"});
        put(&mut fs, &format!("{RECEIPTS}/p1.jsonl"), &jsonl(&[parent]));
        put(
            &mut fs,
            &format!("{RECEIPTS}/c1.jsonl"),
            &jsonl(&[copy_with]),
        );
        put_history(&mut fs, &mut opts, "seg.jsonl", &jsonl(&[copy_without]));

        let load = load_receipts(&fs, &env, &opts).unwrap();
        let c1_bundle = load.bundles.iter().find(|b| b.run == "c1").unwrap();
        assert!(
            c1_bundle
                .defects
                .iter()
                .any(|d| d.code == DefectCode::CopiesDisagree && d.seq == Some(1)),
            "expected CopiesDisagree defect on seq 1 to exercise collect_competing_triggered_by"
        );
        let report = resolve_provenance(&load);
        let tb = find_tb(&report, "c1");
        assert_eq!(tb.status, TriggeredByStatus::Held);
        assert_eq!(tb.target_run.as_deref(), Some("p1"));
        assert_eq!(tb.target_seq, Some(1));
    }
}

#[test]
fn foreign_protocol_records_cannot_spoof_provenance_predicates() {
    // Foreign unshipped protocol schema carrying event: "receipt.outputs" must NOT mark
    // uninterpreted_outputs_runs or turn Unresolved into BindingNotInterpreted.
    let (mut fs, env, opts) = world_with_history();
    let foreign = json!({
        "event": "receipt.outputs",
        "t": 100,
        "seq": 2,
        "run": "p1",
        "_schema": {"id": "parley-vous.other_future", "version": "99.0.0"},
        "producer": {"tool": "prod", "v": "1.0.0", "hostname": "h"}
    });
    let consumer = head_record(
        "c1",
        1,
        101,
        "cons",
        &json!([from_input("a.txt", SHA_A, "p1", "s1")]),
        None,
        "1.0.0",
    );
    put(&mut fs, &format!("{RECEIPTS}/p1.jsonl"), &jsonl(&[foreign]));
    put(
        &mut fs,
        &format!("{RECEIPTS}/c1.jsonl"),
        &jsonl(&[consumer]),
    );

    let load = load_receipts(&fs, &env, &opts).unwrap();
    let report = resolve_provenance(&load);
    assert_eq!(
        find_from(&report, "c1", 1, 0).status,
        FromStatus::Unresolved
    );
}

#[test]
fn three_copy_partial_triggered_by_does_not_leak_conflict_alongside_invalid_carrier() {
    let (mut fs, env, mut opts) = world_with_history();
    let parent = head_record("p1", 1, 90, "prod", &json!([]), None, "1.0.0");
    let valid_copy = head_record("c1", 1, 100, "cons", &json!([]), Some(("p1", 1)), "1.0.0");
    let partial_copy = head_record("c1", 1, 100, "cons", &json!([]), Some(("p2", 1)), "99.0.0");
    let mut invalid_copy = head_record("c1", 1, 100, "cons", &json!([]), Some(("p1", 1)), "1.0.0");
    invalid_copy.as_object_mut().unwrap().remove("producer");

    put(&mut fs, &format!("{RECEIPTS}/p1.jsonl"), &jsonl(&[parent]));
    put(
        &mut fs,
        &format!("{RECEIPTS}/c1.jsonl"),
        &jsonl(&[valid_copy]),
    );
    put_history(&mut fs, &mut opts, "seg1.jsonl", &jsonl(&[partial_copy]));
    put_history(&mut fs, &mut opts, "seg2.jsonl", &jsonl(&[invalid_copy]));

    let load = load_receipts(&fs, &env, &opts).unwrap();
    let report = resolve_provenance(&load);
    let tb = find_tb(&report, "c1");
    assert_eq!(tb.status, TriggeredByStatus::Held);
    assert_eq!(tb.target_run.as_deref(), Some("p1"));
    assert_eq!(tb.target_seq, Some(1));
}

#[test]
fn cross_seq_triggered_by_carriers_conflict_on_differing_extension_members() {
    let (mut fs, env, opts) = world_with_history();
    let parent = head_record("p1", 1, 90, "prod", &json!([]), None, "1.0.0");
    let bootstrap = json!({
        "event": "run",
        "t": 99,
        "seq": 0,
        "run": "c1",
        "tool": "cons",
        "v": "1.0.0",
        "session": "s",
        "paths": {"receipt": "/tmp/receipts/c1.jsonl"},
        "triggered_by": {"run": "p1", "seq": 1, "note": "a"},
        "_schema": {"id": "parley-vous.run.bootstrap", "version": "1.0.0"},
        "producer": {"tool": "cons", "v": "1.0.0", "hostname": "h"}
    });
    let mut head = head_record("c1", 1, 100, "cons", &json!([]), Some(("p1", 1)), "1.0.0");
    head["triggered_by"]["note"] = json!("b");

    put(&mut fs, &format!("{RECEIPTS}/p1.jsonl"), &jsonl(&[parent]));
    put(
        &mut fs,
        &format!("{RECEIPTS}/c1.jsonl"),
        &jsonl(&[bootstrap, head]),
    );

    let load = load_receipts(&fs, &env, &opts).unwrap();
    let c1_bundle = load.bundles.iter().find(|b| b.run == "c1").unwrap();
    assert!(
        c1_bundle.records.iter().all(|r| matches!(
            r.validation,
            parley_vous_core::read::Validation::Validated { .. }
        )),
        "both bootstrap and head carriers must validate cleanly"
    );
    let report = resolve_provenance(&load);
    let tb = find_tb(&report, "c1");
    assert_eq!(tb.status, TriggeredByStatus::Conflicting);
    assert_eq!(tb.target_run, None);
    assert_eq!(tb.target_seq, None);
}

#[test]
fn competing_consumer_inputs_and_retention_are_copy_order_independent() {
    // Subcase 1: Validated receipt.head@1.0.0 vs Partial receipt.head@99.0.0 must resolve
    // identically (1 Matched from) regardless of which copy arrives in receipts vs history.
    let producer_out = outputs_record("p1", 2, 90, &json!([out_produce("s1", "a.txt", SHA_A)]));
    let head_v1 = head_record(
        "c1",
        1,
        100,
        "cons",
        &json!([from_input("a.txt", SHA_A, "p1", "s1")]),
        None,
        "1.0.0",
    );
    let head_v99 = head_record(
        "c1",
        1,
        100,
        "cons",
        &json!([from_input("a.txt", SHA_A, "p1", "s1")]),
        None,
        "99.0.0",
    );
    for (receipt_copy, history_copy) in [(&head_v1, &head_v99), (&head_v99, &head_v1)] {
        let (mut fs, env, mut opts) = world_with_history();
        put(
            &mut fs,
            &format!("{RECEIPTS}/p1.jsonl"),
            &jsonl(std::slice::from_ref(&producer_out)),
        );
        put(
            &mut fs,
            &format!("{RECEIPTS}/c1.jsonl"),
            &jsonl(std::slice::from_ref(receipt_copy)),
        );
        put_history(
            &mut fs,
            &mut opts,
            "seg.jsonl",
            &jsonl(std::slice::from_ref(history_copy)),
        );
        let load = load_receipts(&fs, &env, &opts).unwrap();
        let report = resolve_provenance(&load);
        assert_eq!(report.from.len(), 1);
        assert_eq!(find_from(&report, "c1", 1, 0).status, FromStatus::Matched);
    }

    // Subcase 2: Cross-event competing copies (receipt.head vs receipt.step) at seq 1 must
    // yield identical results (0 from) in both receipt/history orders.
    let step_c1 = step_record("c1", 1, 100);
    for (receipt_copy, history_copy) in [(&head_v1, &step_c1), (&step_c1, &head_v1)] {
        let (mut fs, env, mut opts) = world_with_history();
        put(
            &mut fs,
            &format!("{RECEIPTS}/p1.jsonl"),
            &jsonl(std::slice::from_ref(&producer_out)),
        );
        put(
            &mut fs,
            &format!("{RECEIPTS}/c1.jsonl"),
            &jsonl(std::slice::from_ref(receipt_copy)),
        );
        put_history(
            &mut fs,
            &mut opts,
            "seg.jsonl",
            &jsonl(std::slice::from_ref(history_copy)),
        );
        let load = load_receipts(&fs, &env, &opts).unwrap();
        let report = resolve_provenance(&load);
        assert!(
            report.from.is_empty(),
            "cross-event competing consumer copies must not depend on copy order"
        );
    }
}

#[test]
fn competing_retention_merges_complementary_optional_fields_order_independently() {
    // Competing validated `receipt.retention` copies carrying complementary optional fields
    // (e.g. one carries `custody` and `subjects`, the other omits `custody`) merge under spec
    // §1.3 in both copy orders so `observed_absent` marks the producer NotRetained rather than
    // Unresolved.
    let head_v1 = head_record(
        "c1",
        1,
        100,
        "cons",
        &json!([from_input("a.txt", SHA_A, "p1", "s1")]),
        None,
        "1.0.0",
    );
    let intended_with_custody = json!({
        "event": "receipt.retention",
        "t": 100,
        "seq": 1,
        "run": "ret1",
        "phase": "intended",
        "pass": "pass-1",
        "custody": "repository-receipts",
        "policy": {"policy": {"id": "test-policy", "version": "1.0.0"}, "parameters": {}},
        "subjects": [{"slot": "sub-1", "kind": "receipt", "run": "p1", "tool": "prod"}],
        "persisted": "written",
        "_schema": {"id": "parley-vous.receipt.retention", "version": "1.0.0"},
        "producer": {"tool": "ret", "v": "1.0.0", "hostname": "h"}
    });
    let mut intended_without_custody = intended_with_custody.clone();
    intended_without_custody
        .as_object_mut()
        .unwrap()
        .remove("custody");
    let observed_ret = json!({
        "event": "receipt.retention",
        "t": 101,
        "seq": 2,
        "run": "ret1",
        "phase": "observed",
        "of": {"run": "ret1", "seq": 1},
        "outcomes": [{"slot": "sub-1", "outcome": "observed_absent", "parts": [{"part": "receipt", "outcome": "observed_absent"}]}],
        "_schema": {"id": "parley-vous.receipt.retention", "version": "1.0.0"},
        "producer": {"tool": "ret", "v": "1.0.0", "hostname": "h"}
    });
    for (receipt_copy, history_copy) in [
        (&intended_with_custody, &intended_without_custody),
        (&intended_without_custody, &intended_with_custody),
    ] {
        let (mut fs, env, mut opts) = world_with_history();
        put(
            &mut fs,
            &format!("{RECEIPTS}/ret1.jsonl"),
            &jsonl(&[receipt_copy.clone(), observed_ret.clone()]),
        );
        put_history(
            &mut fs,
            &mut opts,
            "seg.jsonl",
            &jsonl(std::slice::from_ref(history_copy)),
        );
        put(
            &mut fs,
            &format!("{RECEIPTS}/c1.jsonl"),
            &jsonl(std::slice::from_ref(&head_v1)),
        );
        let load = load_receipts(&fs, &env, &opts).unwrap();
        let report = resolve_provenance(&load);
        assert_eq!(
            find_from(&report, "c1", 1, 0).status,
            FromStatus::NotRetained
        );
    }
}

#[test]
fn multi_head_single_run_causal_graph_uses_linear_suffix_chain() {
    // 50 identical-(tool, t) heads + 50 outputs in one run:
    // - head at seq 25 references output at seq 40 -> cyclic (head 25 -> OutChain -> out 40 -> head 25)
    // - head at seq 30 references output at seq 10 -> acyclic (streaming earlier output)
    let (mut fs, env, opts) = world_with_history();
    let mut recs = Vec::new();
    for i in 1..=50_u64 {
        let inputs = if i == 25 {
            json!([from_input("f40.txt", SHA_A, "r1", "s40")])
        } else if i == 30 {
            json!([from_input("f10.txt", SHA_B, "r1", "s10")])
        } else {
            json!([])
        };
        recs.push(head_record("r1", i, 100, "t", &inputs, None, "1.0.0"));
    }
    for j in 1..=50_u64 {
        let slot = if j == 10 {
            String::from("s110")
        } else {
            format!("s{j}")
        };
        let sha = if j == 40 { SHA_A } else { SHA_B };
        recs.push(outputs_record(
            "r1",
            100 + j,
            101,
            &json!([out_produce(&slot, "f.txt", sha)]),
        ));
    }
    // Place s10 at seq 10 (before head 30) by replacing head 10 with output s10.
    recs[9] = outputs_record(
        "r1",
        10,
        100,
        &json!([out_produce("s10", "f10.txt", SHA_B)]),
    );
    // And place s40 at seq 140 (after head 25) — already at index 50 + 39 with seq 140.

    put(&mut fs, &format!("{RECEIPTS}/r1.jsonl"), &jsonl(&recs));
    let load = load_receipts(&fs, &env, &opts).unwrap();
    let report = resolve_provenance(&load);

    let cyclic = find_from(&report, "r1", 25, 0);
    assert_eq!(cyclic.status, FromStatus::Invalid);
    assert_eq!(cyclic.invalid_reason, Some(FromInvalidReason::Cycle));
    assert!(cyclic.cycle);

    let acyclic = find_from(&report, "r1", 30, 0);
    assert_eq!(acyclic.status, FromStatus::Matched);
    assert!(!acyclic.cycle);
}

#[test]
fn schema_invalid_competing_outputs_copy_marks_missing_slot_binding_not_interpreted() {
    // Schema-invalid outputs copy (missing required `producer` -> Validation::Invalid) that
    // names slot `s2` alongside a valid copy at the same `(run, seq)` that omits `s2`.
    let mut invalid_copy =
        outputs_record("p1", 2, 100, &json!([out_produce("s2", "b.txt", SHA_B)]));
    invalid_copy.as_object_mut().unwrap().remove("producer");

    // Case 1: valid copy A has slot s1 (lacks s2); invalid copy B names s2.
    {
        let (mut fs, env, mut opts) = world_with_history();
        let valid_a = outputs_record("p1", 2, 100, &json!([out_produce("s1", "a.txt", SHA_A)]));
        let consumer = head_record(
            "c1",
            1,
            101,
            "cons",
            &json!([
                from_input("a.txt", SHA_A, "p1", "s1"),
                from_input("b.txt", SHA_B, "p1", "s2")
            ]),
            None,
            "1.0.0",
        );
        put(&mut fs, &format!("{RECEIPTS}/p1.jsonl"), &jsonl(&[valid_a]));
        put_history(
            &mut fs,
            &mut opts,
            "seg.jsonl",
            &jsonl(std::slice::from_ref(&invalid_copy)),
        );
        put(
            &mut fs,
            &format!("{RECEIPTS}/c1.jsonl"),
            &jsonl(&[consumer]),
        );

        let load = load_receipts(&fs, &env, &opts).unwrap();
        let report = resolve_provenance(&load);
        assert_eq!(
            find_from(&report, "c1", 1, 0).status,
            FromStatus::Conflicting
        );
        assert_eq!(
            find_from(&report, "c1", 1, 1).status,
            FromStatus::BindingNotInterpreted
        );
    }

    // Case 2: valid copy A has no valid slots (empty outputs array); invalid copy B names s2.
    {
        let (mut fs, env, mut opts) = world_with_history();
        let empty_a = outputs_record("p1", 2, 100, &json!([]));
        let consumer = head_record(
            "c1",
            1,
            101,
            "cons",
            &json!([from_input("b.txt", SHA_B, "p1", "s2")]),
            None,
            "1.0.0",
        );
        put(&mut fs, &format!("{RECEIPTS}/p1.jsonl"), &jsonl(&[empty_a]));
        put_history(&mut fs, &mut opts, "seg.jsonl", &jsonl(&[invalid_copy]));
        put(
            &mut fs,
            &format!("{RECEIPTS}/c1.jsonl"),
            &jsonl(&[consumer]),
        );

        let load = load_receipts(&fs, &env, &opts).unwrap();
        let report = resolve_provenance(&load);
        assert_eq!(
            find_from(&report, "c1", 1, 0).status,
            FromStatus::BindingNotInterpreted
        );
    }
}
