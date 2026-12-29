//! End-to-end noninterference tests for contracts Table 3d (RFC 0001 ruling V2;
//! flyingrobots/parley-vous#590).
//!
//! Runs paired stores differing only in a policy-withheld run (`run-secret`) through the real
//! reader implementation (`query_with_profile`, `open_records_with_profile`,
//! `account_load_admitted`, `build_load_evidence`) using the `#[cfg(test)]`-only boundary
//! [`AdmittedSources::for_test_with_withheld_runs`].

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "unit tests assert loudly"
)]

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use serde_json::{Value, json};

use super::accounting::drilldown_ledger_admitted;
use super::answer::{QueryAnswer, QueryOptions, QueryOutcome, query_with_profile};
use super::authority::{
    AdmittedSources, AuthoritySelection, HostAuthorityState, HostPolicyConfig, SourceSelection,
    fix_sources,
};
use super::evidence::IdentityMode;
use super::open::{
    OpenBudgetRequest, OpenOutcome, OpenOutcomeKind, OpenRequest, RecordRequest,
    open_records_with_profile,
};
use super::query::{AskerRequest, BudgetRequest, QueryRequest, WindowRequest};
use super::respond::{BEYOND_LIMIT_WARNING, SOURCE_UNREADABLE_WARNING};
use super::{NumberProfile, READER_DEPTH_LIMIT};
use crate::memory::{
    MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams,
};
use crate::messages::{
    LensCoverageExamined, LensCoverageInventory, LensEvidenceIdentity, LensLossBound,
};
use crate::port::{Access, Filesystem, MonotonicNanos, StreamName, UnixMillis, UnixNanos};

const CWD: &str = "/work";
const RECEIPTS: &str = "/work/.parley-vous/receipts";
const VISIBLE_RUN: &str = "run-visible";
const SECRET_RUN: &str = "run-secret";

fn base_fs() -> MemoryFilesystem {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all(RECEIPTS, Access::Default)
        .expect("create receipts dir");
    fs
}

fn write_file(fs: &mut MemoryFilesystem, name: &str, bytes: &[u8]) {
    let path = format!("{RECEIPTS}/{name}");
    fs.create_new(&path, bytes, Access::Default)
        .expect("write receipt");
}

fn env() -> MemoryEnvironment {
    let mut env = MemoryEnvironment::new(CWD);
    env.set_var("XDG_STATE_HOME", "/state");
    env
}

fn jsonl(lines: &[Value]) -> Vec<u8> {
    let mut out = String::new();
    for line in lines {
        out.push_str(&serde_json::to_string(line).expect("serialize json line"));
        out.push('\n');
    }
    out.into_bytes()
}

fn head_line(run: &str, seq: u64, t: u64, tool: &str, inv: &str) -> Value {
    json!({
        "event": "receipt.head",
        "run": run,
        "seq": seq,
        "t": t,
        "tool": tool,
        "v": "1.0.0",
        "argv": [tool],
        "inv": inv,
        "inv_derivation": "declared",
        "_schema": {"id": "parley-vous.receipt.head", "version": "0.3.0"}
    })
}

fn step_line(run: &str, seq: u64, t: u64, _tool: &str, decision: &str) -> Value {
    json!({
        "event": "step",
        "run": run,
        "seq": seq,
        "t": t,
        "decision": decision,
        "why": "test step",
        "_schema": {"id": "parley-vous.step", "version": "1.0.0"}
    })
}

fn end_line(run: &str, seq: u64, t: u64, _tool: &str, status: u64) -> Value {
    json!({
        "event": "end",
        "run": run,
        "seq": seq,
        "t": t,
        "status": status,
        "_schema": {"id": "parley-vous.end", "version": "0.3.0"}
    })
}

fn unvalidated_protocol_line(run: &str, seq: u64, t: u64, _tool: &str) -> Value {
    json!({
        "event": "step",
        "run": run,
        "seq": seq,
        "t": t,
        "decision": "secret-unvalidated",
        "why": "unknown protocol version",
        "_schema": {"id": "parley-vous.step", "version": "99.0.0"}
    })
}

fn visible_receipt() -> Vec<u8> {
    jsonl(&[
        head_line(VISIBLE_RUN, 0, 100, "visible-tool", "inv-visible-0001"),
        step_line(VISIBLE_RUN, 1, 110, "visible-tool", "visible step"),
        end_line(VISIBLE_RUN, 2, 120, "visible-tool", 0),
    ])
}

fn secret_terminal_receipt() -> Vec<u8> {
    jsonl(&[
        head_line(SECRET_RUN, 0, 105, "secret-tool", "inv-secret-0001"),
        step_line(SECRET_RUN, 1, 115, "secret-tool", "secret step"),
        end_line(SECRET_RUN, 2, 125, "secret-tool", 2),
    ])
}

fn withholding_admitted() -> AdmittedSources {
    let mut withheld = BTreeSet::new();
    withheld.insert(String::from(SECRET_RUN));
    AdmittedSources::for_test_with_withheld_runs(vec![String::from(RECEIPTS)], withheld)
}

fn query_request(records: i64) -> QueryRequest {
    QueryRequest {
        asker: Some(AskerRequest {
            tool: Some(String::from("test-asker")),
            cwd: Some(String::from(CWD)),
            task: None,
            ..AskerRequest::default()
        }),
        view: Some(String::from("what-ran")),
        window: Some(WindowRequest {
            from: Some(json!(0)),
            to: Some(json!(10_000)),
            ..WindowRequest::default()
        }),
        budget: Some(BudgetRequest {
            records: Some(json!(records)),
            bytes: None,
            ms: None,
        }),
        fold: None,
        note: None,
    }
}

fn run_query(
    mut fs: MemoryFilesystem,
    admitted: &AdmittedSources,
    records_budget: i64,
) -> (QueryAnswer, String) {
    let env = env();
    let mut clock = MemoryClock::new(UnixMillis::new(1_000_000), MonotonicNanos::new(0));
    let mut rng = MemoryRandomness::from_seed(42);
    let mut streams = MemoryStreams::new();
    let outcome = query_with_profile(
        &mut fs,
        &env,
        &mut clock,
        &mut rng,
        &mut streams,
        &query_request(records_budget),
        (&QueryOptions::default(), NumberProfile::Exact, false),
        Some(admitted),
    )
    .expect("query succeeds");
    let stderr = String::from_utf8(streams.written(StreamName::Stderr).to_vec()).expect("utf8");
    match outcome {
        QueryOutcome::Answered(answer) => (*answer, stderr),
        other => panic!("expected Answered, got {other:?}"),
    }
}

/// Normalizes only the read's own envelope (`run`, `query`, `seq`, `t`) so two lenses from paired
/// stores can be compared byte for byte.
fn normalized_lens_json(answer: &QueryAnswer) -> String {
    let mut value: Value = serde_json::from_str(&answer.digest_line).expect("valid lens json");
    let obj = value.as_object_mut().expect("lens is object");
    obj.insert(String::from("run"), json!("<own-run>"));
    obj.insert(String::from("t"), json!(0));
    obj.insert(String::from("seq"), json!(0));
    obj.insert(String::from("query"), json!({"run": "<own-run>", "seq": 0}));
    serde_json::to_string(&value).expect("serialize normalized lens")
}

fn assert_withholding_marker_and_invariants(answer: &QueryAnswer) {
    let lens = &answer.digest;
    // Row 5: identity is always withheld with no id.
    assert_eq!(lens.evidence.identity, LensEvidenceIdentity::Withheld);
    assert!(lens.evidence.id.is_none());
    // Row 6: fixed Table 3a-iv row 4 marker with unit `run`, no count.
    let marker = lens
        .loss
        .by
        .iter()
        .find(|e| e.kind == "unknown" && e.unit == "run")
        .expect("fixed Table 3d row 6 marker must be present");
    assert_eq!(marker.quantity, "unknown");
    assert!(marker.count.is_none());
    // Consequence of row 6 + Tables 3a-ii and 3a-iii: never `whole` or `none_in_scope`.
    assert_ne!(lens.coverage.examined, LensCoverageExamined::Whole);
    assert_ne!(lens.loss.bound, LensLossBound::NoneInScope);
    // Table 3a-iv row 1: policy may narrow.
    assert_eq!(lens.authority.narrowing, "possible");
    // Row 2: withheld run never appears in `runs[]` or `records[]`.
    if let Some(runs) = &lens.runs {
        assert!(
            runs.iter().all(|r| r.run != SECRET_RUN),
            "withheld run leaked into runs[]: {runs:?}"
        );
    }
    assert!(
        lens.records.iter().all(|r| r.run != SECRET_RUN),
        "withheld run leaked into records[]"
    );
}

#[test]
fn table_3d_rows_1_2_6_7_with_and_without_withheld_terminal() {
    let mut fs_without = base_fs();
    write_file(&mut fs_without, "run-visible.jsonl", &visible_receipt());

    let mut fs_with = base_fs();
    write_file(&mut fs_with, "run-visible.jsonl", &visible_receipt());
    write_file(&mut fs_with, "run-secret.jsonl", &secret_terminal_receipt());

    let admitted = withholding_admitted();
    let (a, err_a) = run_query(fs_without, &admitted, 50);
    let (b, err_b) = run_query(fs_with, &admitted, 50);

    assert_withholding_marker_and_invariants(&a);
    assert_withholding_marker_and_invariants(&b);
    assert_eq!(a.digest.coverage.examined, LensCoverageExamined::Unknown);
    assert_eq!(a.digest.loss.bound, LensLossBound::Unknown);
    assert_eq!(normalized_lens_json(&a), normalized_lens_json(&b));
    assert_eq!(a.counts, b.counts);
    assert_eq!(a.ranking.counts, b.ranking.counts);
    assert_eq!(a.ranking.outcomes, b.ranking.outcomes);
    assert_eq!(err_a, err_b);
}

#[test]
fn table_3d_row_3_unreadable_withheld_receipt_is_invisible() {
    let mut fs_without = base_fs();
    write_file(&mut fs_without, "run-visible.jsonl", &visible_receipt());

    let mut fs_with = base_fs();
    write_file(&mut fs_with, "run-visible.jsonl", &visible_receipt());
    // Unreadable receipt: replace with a directory so `fs.read` fails with an I/O error.
    fs_with
        .create_dir_all(&format!("{RECEIPTS}/run-secret.jsonl"), Access::Default)
        .expect("create dir in place of receipt");

    let admitted = withholding_admitted();
    let (a, err_a) = run_query(fs_without, &admitted, 50);
    let (b, err_b) = run_query(fs_with, &admitted, 50);

    assert_withholding_marker_and_invariants(&a);
    assert_withholding_marker_and_invariants(&b);
    assert!(!err_b.contains(SOURCE_UNREADABLE_WARNING));
    assert_eq!(err_a, err_b);
    assert_eq!(normalized_lens_json(&a), normalized_lens_json(&b));
}

#[test]
fn table_3d_row_3_beyond_limit_line_for_withheld_run_is_invisible() {
    let mut fs_without = base_fs();
    write_file(&mut fs_without, "run-visible.jsonl", &visible_receipt());

    let mut fs_with = base_fs();
    write_file(&mut fs_with, "run-visible.jsonl", &visible_receipt());
    let depth = READER_DEPTH_LIMIT + 10;
    let nested = format!("{}{}", "[".repeat(depth), "]".repeat(depth));
    let raw = format!(
        "{{\"event\":\"step\",\"run\":\"{SECRET_RUN}\",\"seq\":1,\"t\":105,\"deep\":{nested}}}\n"
    );
    write_file(&mut fs_with, "run-secret.jsonl", raw.as_bytes());

    let admitted = withholding_admitted();
    let (a, err_a) = run_query(fs_without, &admitted, 50);
    let (b, err_b) = run_query(fs_with, &admitted, 50);

    assert_withholding_marker_and_invariants(&a);
    assert_withholding_marker_and_invariants(&b);
    assert!(!err_b.contains(BEYOND_LIMIT_WARNING));
    assert_eq!(err_a, err_b);
    assert_eq!(normalized_lens_json(&a), normalized_lens_json(&b));
}

#[test]
fn table_3d_row_4_unvalidated_and_budget_cut_exclude_withheld_run() {
    let mut fs_without = base_fs();
    write_file(&mut fs_without, "run-visible.jsonl", &visible_receipt());

    let mut fs_with = base_fs();
    write_file(&mut fs_with, "run-visible.jsonl", &visible_receipt());
    let mut secret_lines = vec![head_line(SECRET_RUN, 1, 101, "secret-tool", "inv-s-1")];
    for seq in 2..=6 {
        secret_lines.push(unvalidated_protocol_line(
            SECRET_RUN,
            seq,
            100 + seq,
            "secret-tool",
        ));
    }
    write_file(&mut fs_with, "run-secret.jsonl", &jsonl(&secret_lines));

    let admitted = withholding_admitted();
    // Budget of 1 record would be cut by withheld records if they entered ranking/budget.
    let (a, _) = run_query(fs_without, &admitted, 1);
    let (b, _) = run_query(fs_with, &admitted, 1);

    assert_withholding_marker_and_invariants(&a);
    assert_withholding_marker_and_invariants(&b);
    // The 5 unvalidated protocol records of `run-secret` must add 0 to `validation.unvalidated`.
    assert_eq!(
        a.digest.validation.unvalidated,
        b.digest.validation.unvalidated
    );
    assert_eq!(a.digest.loss.excluded, b.digest.loss.excluded);
    assert_eq!(a.digest.loss.folded, b.digest.loss.folded);
    assert_eq!(normalized_lens_json(&a), normalized_lens_json(&b));
}

#[test]
fn table_3d_row_3_drilldown_held_vs_missing_withheld_run() {
    let make_req = || OpenRequest {
        asker: Some(AskerRequest {
            tool: Some(String::from("test-asker")),
            cwd: Some(String::from(CWD)),
            task: None,
            ..AskerRequest::default()
        }),
        view: Some(String::from("what-ran")),
        window: Some(WindowRequest {
            from: Some(json!(0)),
            to: Some(json!(10_000)),
            ..WindowRequest::default()
        }),
        budget: Some(OpenBudgetRequest {
            bytes: None,
            ms: None,
        }),
        records: Some(vec![
            RecordRequest {
                run: Some(String::from(VISIBLE_RUN)),
                seq: Some(json!(2)),
            },
            RecordRequest {
                run: Some(String::from(SECRET_RUN)),
                seq: Some(json!(1)),
            },
        ]),
        note: None,
    };

    let run_open = |mut fs: MemoryFilesystem| {
        let env = env();
        let mut clock = MemoryClock::new(UnixMillis::new(1_000_000), MonotonicNanos::new(0));
        let mut rng = MemoryRandomness::from_seed(99);
        let mut streams = MemoryStreams::new();
        let admitted = withholding_admitted();
        match open_records_with_profile(
            &mut fs,
            &env,
            &mut clock,
            &mut rng,
            &mut streams,
            &make_req(),
            (&QueryOptions::default(), NumberProfile::Exact),
            Some(&admitted),
        )
        .expect("open succeeds")
        {
            OpenOutcome::Answered(ans) => *ans,
            other => panic!("expected Answered, got {other:?}"),
        }
    };

    let mut fs_missing = base_fs();
    write_file(&mut fs_missing, "run-visible.jsonl", &visible_receipt());

    let mut fs_held = base_fs();
    write_file(&mut fs_held, "run-visible.jsonl", &visible_receipt());
    write_file(&mut fs_held, "run-secret.jsonl", &secret_terminal_receipt());

    let a = run_open(fs_missing);
    let b = run_open(fs_held);

    assert_eq!(a.counts, b.counts);
    assert_eq!(a.opened.len(), 1);
    assert_eq!(a.opened[0].id.run, VISIBLE_RUN);
    assert_eq!(a.opened[0].outcome, OpenOutcomeKind::Opened);
    assert_eq!(a.opened, b.opened);

    // Drill-down ledger carries Table 3d row 6 marker.
    let ledger = drilldown_ledger_admitted(
        LensCoverageInventory::Established,
        &[OpenOutcomeKind::Opened],
        Some(&withholding_admitted()),
    );
    assert_eq!(ledger.coverage.examined, LensCoverageExamined::Unknown);
    assert_eq!(ledger.bound, LensLossBound::Unknown);
    assert!(ledger.by.iter().any(|e| e.kind == "unknown"
        && e.unit == "run"
        && e.quantity == "unknown"
        && e.count.is_none()));
}

#[test]
fn table_3d_row_5_og60_both_stores_withheld() {
    let buildable = include_bytes!("fixtures/og60-buildable-run-a.jsonl");
    let unbuildable = include_bytes!("fixtures/og60-unbuildable-run-a.jsonl");

    for (label, bytes) in [
        ("buildable", buildable.as_slice()),
        ("unbuildable", unbuildable.as_slice()),
    ] {
        let mut fs = base_fs();
        write_file(&mut fs, "run-a.jsonl", bytes);
        let admitted = withholding_admitted();
        let (answer, _) = run_query(fs, &admitted, 50);
        assert_eq!(
            answer.digest.evidence.identity,
            LensEvidenceIdentity::Withheld,
            "OG-60 {label} must be withheld under withholding policy"
        );
        assert!(
            answer.digest.evidence.id.is_none(),
            "OG-60 {label} must carry no manifest id under withholding policy"
        );
    }
}

#[test]
fn local_user_policy_withholds_nothing_and_discloses_identity() {
    let env = env();
    let host = HostAuthorityState::Established(HostPolicyConfig {
        sources: vec![String::from(RECEIPTS)],
        allow_env_vars: Vec::new(),
        allow_builtin_discovery: false,
    });
    let admitted = fix_sources(
        &env,
        &AuthoritySelection::local_user(),
        &host,
        &SourceSelection::none(),
    )
    .expect("local-user admitted");
    assert!(!admitted.withholds_runs());
    assert!(!admitted.is_run_withheld(SECRET_RUN));
    assert_eq!(admitted.identity_mode(), IdentityMode::Disclose);
    assert_eq!(admitted.narrowing(), "none");

    let mut fs = base_fs();
    write_file(&mut fs, "run-visible.jsonl", &visible_receipt());
    let (answer, _) = run_query(fs, &admitted, 50);
    assert_eq!(
        answer.digest.evidence.identity,
        LensEvidenceIdentity::Identified
    );
    assert!(answer.digest.evidence.id.is_some());
    assert_eq!(answer.digest.coverage.examined, LensCoverageExamined::Whole);
    assert_eq!(answer.digest.loss.bound, LensLossBound::NoneInScope);
    assert!(
        answer
            .digest
            .loss
            .by
            .iter()
            .all(|e| !(e.kind == "unknown" && e.unit == "run"))
    );
}
