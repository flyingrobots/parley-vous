//! Tests for #588: the reader folds and rules on the `(inv_derivation, inv)` pair (OG-13, OG-37)
//! and never treats a producer's completeness claim as verified or reuse authority (OG-33).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_common;

use std::collections::{BTreeMap, BTreeSet};

mod read_local_user;
use parley_vous_core::memory::{MemoryEnvironment, MemoryFilesystem};
use parley_vous_core::read::{
    Load, LoadOptions, LoadedRecord, Outcome, ReuseReason, View, fold_runs,
};
use read_common::{RECEIPTS, lines, put, world};
use read_local_user::load_receipts;

fn world_with_home() -> (MemoryFilesystem, MemoryEnvironment) {
    let (fs, mut env) = world();
    env.set_home_dir(Some("/home/u"));
    (fs, env)
}

fn run_id(n: u32) -> String {
    format!("01M81NYC9E28S33150{n:08}")
}

fn line(run: &str, seq: u32, t: u32, event: &str, schema_id: &str, extra: &str) -> String {
    format!(
        "{{\"event\":\"{event}\",\"t\":{t},\"seq\":{seq},\"run\":\"{run}\",\"producer\":{{\"tool\":\"count\",\"v\":\"0.1.0\",\"hostname\":\"localhost\"}}{extra},\"_schema\":{{\"id\":\"{schema_id}\",\"version\":\"1.0.0\"}}}}"
    )
}

fn load_runs(runs: &[(String, Vec<String>)]) -> Load {
    let (mut fs, env) = world_with_home();
    for (run, ls) in runs {
        put(&mut fs, &format!("{RECEIPTS}/{run}.jsonl"), &lines(ls));
    }
    load_receipts(&fs, &env, &LoadOptions::default()).unwrap()
}

fn outcomes_of(records: &[&LoadedRecord]) -> BTreeMap<String, Outcome> {
    let mut out = BTreeMap::new();
    for r in records {
        let o = out.entry(r.run.clone()).or_insert(Outcome::Undetermined);
        if r.event.as_deref() == Some("end")
            && r.value.get("status").and_then(serde_json::Value::as_u64) == Some(0)
            && *o == Outcome::Undetermined
        {
            *o = Outcome::Succeeded;
        }
    }
    out
}

fn simple_run(run: &str, t0: u32, head_extra: &str) -> Vec<String> {
    vec![
        line(
            run,
            1,
            t0,
            "receipt.head",
            "parley-vous.receipt.head",
            &format!(
                ",\"tool\":\"count\",\"v\":\"0.1.0\",\"resolved\":{{\"cmd\":\"c\"}}{head_extra}"
            ),
        ),
        line(
            run,
            2,
            t0 + 1,
            "receipt.step",
            "parley-vous.receipt.step",
            ",\"step\":{\"id\":\"a\"}",
        ),
        line(run, 3, t0 + 2, "result", "t.result", ",\"value\":1"),
        line(
            run,
            4,
            t0 + 3,
            "end",
            "parley-vous.end",
            ",\"status\":0,\"redacted\":false",
        ),
    ]
}

fn runs_in_fold(records: &[LoadedRecord]) -> BTreeSet<String> {
    let refs: Vec<&LoadedRecord> = records.iter().collect();
    let outcomes = outcomes_of(&refs);
    let folding = fold_runs(
        &refs,
        Some(&outcomes),
        Some(View::Everything),
        &BTreeSet::new(),
    );
    folding.records.iter().map(|r| r.run.clone()).collect()
}

// ---- OG-37: equal inv under different derivations --------------------------------------------

#[test]
fn og_37_equal_inv_different_derivations_do_not_fold() {
    let r1 = run_id(1);
    let r2 = run_id(2);
    let load = load_runs(&[
        (
            r1.clone(),
            simple_run(
                &r1,
                100,
                ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\"",
            ),
        ),
        (
            r2.clone(),
            simple_run(
                &r2,
                200,
                ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"ts/1\"",
            ),
        ),
    ]);
    let records: Vec<LoadedRecord> = load.bundles.into_iter().flat_map(|b| b.records).collect();
    let refs: Vec<&LoadedRecord> = records.iter().collect();
    let outcomes = outcomes_of(&refs);
    let folding = fold_runs(
        &refs,
        Some(&outcomes),
        Some(View::Everything),
        &BTreeSet::new(),
    );
    assert_eq!(folding.folded, 0);
    assert!(folding.folds.is_empty());
    let kept: BTreeSet<String> = folding.records.iter().map(|r| r.run.clone()).collect();
    assert_eq!(kept, BTreeSet::from([r1, r2]));
}

#[test]
fn og_37_equal_inv_equal_derivation_fold() {
    let r1 = run_id(1);
    let r2 = run_id(2);
    let load = load_runs(&[
        (
            r1.clone(),
            simple_run(
                &r1,
                100,
                ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\"",
            ),
        ),
        (
            r2.clone(),
            simple_run(
                &r2,
                200,
                ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\"",
            ),
        ),
    ]);
    let records: Vec<LoadedRecord> = load.bundles.into_iter().flat_map(|b| b.records).collect();
    let refs: Vec<&LoadedRecord> = records.iter().collect();
    let outcomes = outcomes_of(&refs);
    let folding = fold_runs(
        &refs,
        Some(&outcomes),
        Some(View::Everything),
        &BTreeSet::new(),
    );
    assert_eq!(folding.folded, 4);
    let kept: BTreeSet<String> = folding.records.iter().map(|r| r.run.clone()).collect();
    assert_eq!(kept, BTreeSet::from([r2]));
}

#[test]
fn og_37_equal_pair_different_triggered_by_fold() {
    let r1 = run_id(1);
    let r2 = run_id(2);
    let load = load_runs(&[
        (
            r1.clone(),
            simple_run(
                &r1,
                100,
                ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\",\"triggered_by\":{\"run\":\"01M81NYC9E28S3315000000090\",\"seq\":1}",
            ),
        ),
        (
            r2.clone(),
            simple_run(
                &r2,
                200,
                ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\",\"triggered_by\":{\"run\":\"01M81NYC9E28S3315000000091\",\"seq\":2}",
            ),
        ),
    ]);
    let records: Vec<LoadedRecord> = load.bundles.into_iter().flat_map(|b| b.records).collect();
    let refs: Vec<&LoadedRecord> = records.iter().collect();
    let outcomes = outcomes_of(&refs);
    let folding = fold_runs(
        &refs,
        Some(&outcomes),
        Some(View::Everything),
        &BTreeSet::new(),
    );
    assert_eq!(folding.folded, 4);
    let kept: BTreeSet<String> = folding.records.iter().map(|r| r.run.clone()).collect();
    assert_eq!(kept, BTreeSet::from([r2]));
}

// ---- OG-13: missing or conflicting derivation fails closed -----------------------------------

#[test]
fn og_13_missing_derivation_does_not_fold_and_blocks_reuse() {
    let r1 = run_id(1);
    let r2 = run_id(2);
    let load = load_runs(&[
        (r1.clone(), simple_run(&r1, 100, ",\"inv\":\"sha256:aa\"")),
        (r2.clone(), simple_run(&r2, 200, ",\"inv\":\"sha256:aa\"")),
    ]);
    for b in &load.bundles {
        assert!(b.reuse.unavailable, "run {} must be unavailable", b.run);
        assert!(
            b.reuse.reasons.contains(&ReuseReason::InvPairUnestablished),
            "expected inv.unestablished, got {:?}",
            b.reuse.reasons
        );
    }
    let records: Vec<LoadedRecord> = load.bundles.into_iter().flat_map(|b| b.records).collect();
    assert_eq!(runs_in_fold(&records), BTreeSet::from([r1, r2]));
}

#[test]
fn og_13_conflicting_derivation_across_carriers_fails_closed() {
    let r1 = run_id(1);
    let r2 = run_id(2);
    let mut r1_lines = simple_run(
        &r1,
        100,
        ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\"",
    );
    r1_lines.insert(
        1,
        line(
            &r1,
            5,
            101,
            "receipt.inputs",
            "parley-vous.receipt.inputs",
            ",\"inputs\":[],\"inv\":\"sha256:aa\",\"inv_derivation\":\"ts/1\"",
        ),
    );
    let load = load_runs(&[
        (r1.clone(), r1_lines),
        (
            r2.clone(),
            simple_run(
                &r2,
                200,
                ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\"",
            ),
        ),
    ]);
    let b1 = load.bundles.iter().find(|b| b.run == r1).unwrap();
    assert!(b1.reuse.unavailable);
    assert!(b1.reuse.reasons.contains(&ReuseReason::InvPairConflict));
    let records: Vec<LoadedRecord> = load.bundles.into_iter().flat_map(|b| b.records).collect();
    assert_eq!(runs_in_fold(&records), BTreeSet::from([r1, r2]));
}

#[test]
fn og_13_conflicting_inv_across_carriers_fails_closed() {
    let r1 = run_id(1);
    let r2 = run_id(2);
    let mut r1_lines = simple_run(
        &r1,
        100,
        ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\"",
    );
    r1_lines.insert(
        1,
        line(
            &r1,
            5,
            101,
            "receipt.inputs",
            "parley-vous.receipt.inputs",
            ",\"inputs\":[],\"inv\":\"sha256:bb\",\"inv_derivation\":\"core/1\"",
        ),
    );
    let load = load_runs(&[
        (r1.clone(), r1_lines),
        (
            r2.clone(),
            simple_run(
                &r2,
                200,
                ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\"",
            ),
        ),
    ]);
    let b1 = load.bundles.iter().find(|b| b.run == r1).unwrap();
    assert!(b1.reuse.unavailable);
    assert!(b1.reuse.reasons.contains(&ReuseReason::InvPairConflict));
    let records: Vec<LoadedRecord> = load.bundles.into_iter().flat_map(|b| b.records).collect();
    assert_eq!(runs_in_fold(&records), BTreeSet::from([r1, r2]));
}

#[test]
fn og_13_derivation_without_inv_on_bootstrap_fails_closed() {
    let r1 = run_id(1);
    let r2 = run_id(2);
    let mut r1_lines = simple_run(
        &r1,
        100,
        ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\"",
    );
    r1_lines.insert(
        0,
        line(
            &r1,
            0,
            99,
            "run",
            "parley-vous.run.bootstrap",
            ",\"tool\":\"count\",\"v\":\"0.1.0\",\"inv_derivation\":\"core/1\"",
        ),
    );
    let load = load_runs(&[
        (r1.clone(), r1_lines),
        (
            r2.clone(),
            simple_run(
                &r2,
                200,
                ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\"",
            ),
        ),
    ]);
    let b1 = load.bundles.iter().find(|b| b.run == r1).unwrap();
    assert!(b1.reuse.unavailable);
    assert!(
        b1.reuse
            .reasons
            .contains(&ReuseReason::InvPairUnestablished)
    );
    let records: Vec<LoadedRecord> = load.bundles.into_iter().flat_map(|b| b.records).collect();
    assert_eq!(runs_in_fold(&records), BTreeSet::from([r1, r2]));
}

#[test]
fn og_13_matching_carriers_with_absent_optional_carrier_fold() {
    let r1 = run_id(1);
    let r2 = run_id(2);
    let mut r1_lines = simple_run(
        &r1,
        100,
        ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\"",
    );
    r1_lines.insert(
        1,
        line(
            &r1,
            5,
            101,
            "receipt.inputs",
            "parley-vous.receipt.inputs",
            ",\"inputs\":[]",
        ),
    );
    let load = load_runs(&[
        (r1.clone(), r1_lines),
        (
            r2.clone(),
            simple_run(
                &r2,
                200,
                ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\"",
            ),
        ),
    ]);
    let b1 = load.bundles.iter().find(|b| b.run == r1).unwrap();
    assert!(
        !b1.reuse
            .reasons
            .contains(&ReuseReason::InvPairUnestablished)
            && !b1.reuse.reasons.contains(&ReuseReason::InvPairConflict)
    );
    let records: Vec<LoadedRecord> = load.bundles.into_iter().flat_map(|b| b.records).collect();
    let refs: Vec<&LoadedRecord> = records.iter().collect();
    let outcomes = outcomes_of(&refs);
    let folding = fold_runs(
        &refs,
        Some(&outcomes),
        Some(View::Everything),
        &BTreeSet::new(),
    );
    // r1 has 5 records and r2 has 4; r2 is more recent so r1's 5 records fold into r2.
    assert_eq!(folding.folded, 5);
    assert_eq!(
        folding
            .records
            .iter()
            .map(|r| r.run.clone())
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([r2])
    );
}

// ---- OG-33 (reader's portion): completeness claims are testimony only ------------------------

#[test]
fn og_33_reader_claimed_complete_does_not_override_nonzero_end() {
    let r1 = run_id(1);
    let load = load_runs(&[(
        r1.clone(),
        vec![
            line(
                &r1,
                1,
                100,
                "receipt.head",
                "parley-vous.receipt.head",
                ",\"tool\":\"count\",\"v\":\"0.1.0\",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\"",
            ),
            line(
                &r1,
                2,
                101,
                "receipt.outputs",
                "parley-vous.receipt.outputs",
                ",\"outputs\":[{\"slot\":\"out-1\",\"path\":\"out/a.txt\",\"effect\":\"produce\",\"sha256\":\"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\",\"bytes\":1}],\"complete\":\"claimed_complete\"",
            ),
            line(
                &r1,
                3,
                102,
                "end",
                "parley-vous.end",
                ",\"status\":1,\"redacted\":false",
            ),
        ],
    )]);
    let b = &load.bundles[0];
    assert!(b.reuse.unavailable);
    assert!(b.reuse.reasons.contains(&ReuseReason::StatusNonzero));
}

#[test]
fn og_33_reader_claimed_complete_does_not_override_unverified_end() {
    let r1 = run_id(1);
    let load = load_runs(&[(
        r1.clone(),
        vec![
            line(
                &r1,
                1,
                100,
                "receipt.outputs",
                "parley-vous.receipt.outputs",
                ",\"outputs\":[{\"slot\":\"out-1\",\"path\":\"out/a.txt\",\"effect\":\"produce\",\"sha256\":\"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\",\"bytes\":1}],\"complete\":\"claimed_complete\"",
            ),
            line(
                &r1,
                2,
                101,
                "end",
                "parley-vous.end",
                ",\"status\":0,\"redacted\":false",
            ),
        ],
    )]);
    // Run with an unvalidated/unverified end: verify reuse never treats claimed_complete as override.
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{r1}.jsonl"),
        &lines(&[
            line(
                &r1,
                1,
                100,
                "receipt.outputs",
                "parley-vous.receipt.outputs",
                ",\"outputs\":[{\"slot\":\"out-1\",\"path\":\"out/a.txt\",\"effect\":\"produce\",\"sha256\":\"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\",\"bytes\":1}],\"complete\":\"claimed_complete\"",
            ),
            line(
                &r1,
                2,
                101,
                "end",
                "parley-vous.end",
                ",\"status\":0,\"redacted\":false",
            ),
        ]),
    );
    let unvalidated_load = load_receipts(
        &fs,
        &env,
        &LoadOptions {
            validate: false,
            ..LoadOptions::default()
        },
    )
    .unwrap();
    let b = &unvalidated_load.bundles[0];
    assert!(b.reuse.unavailable);
    assert!(b.reuse.reasons.contains(&ReuseReason::EndUnverified));
    let _ = load;
}

#[test]
fn og_33_reader_unknown_distinct_from_absent_and_earlier_claim_not_extended() {
    let r1 = run_id(1);
    let load = load_runs(&[(
        r1.clone(),
        vec![
            line(
                &r1,
                1,
                100,
                "receipt.outputs",
                "parley-vous.receipt.outputs",
                ",\"outputs\":[{\"slot\":\"out-1\",\"path\":\"out/a.txt\",\"effect\":\"produce\",\"sha256\":\"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\",\"bytes\":1}],\"complete\":\"unknown\"",
            ),
            line(
                &r1,
                2,
                101,
                "receipt.outputs",
                "parley-vous.receipt.outputs",
                ",\"outputs\":[{\"slot\":\"out-2\",\"path\":\"out/b.txt\",\"effect\":\"produce\",\"sha256\":\"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\",\"bytes\":1}]",
            ),
            line(
                &r1,
                3,
                102,
                "receipt.outputs",
                "parley-vous.receipt.outputs",
                ",\"outputs\":[{\"slot\":\"out-3\",\"path\":\"out/c.txt\",\"effect\":\"produce\",\"sha256\":\"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\",\"bytes\":1}],\"complete\":\"claimed_complete\"",
            ),
            line(
                &r1,
                4,
                103,
                "receipt.outputs",
                "parley-vous.receipt.outputs",
                ",\"outputs\":[{\"slot\":\"out-4\",\"path\":\"out/d.txt\",\"effect\":\"produce\",\"sha256\":\"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\",\"bytes\":1}]",
            ),
            line(
                &r1,
                5,
                104,
                "end",
                "parley-vous.end",
                ",\"status\":0,\"redacted\":false",
            ),
        ],
    )]);
    let outs: Vec<&LoadedRecord> = load.bundles[0]
        .records
        .iter()
        .filter(|r| r.event.as_deref() == Some("receipt.outputs"))
        .collect();
    assert_eq!(outs.len(), 4);
    assert_eq!(
        outs[0]
            .value
            .get("complete")
            .and_then(serde_json::Value::as_str),
        Some("unknown")
    );
    assert!(outs[1].value.get("complete").is_none());
    assert_eq!(
        outs[2]
            .value
            .get("complete")
            .and_then(serde_json::Value::as_str),
        Some("claimed_complete")
    );
    assert!(outs[3].value.get("complete").is_none());
}
