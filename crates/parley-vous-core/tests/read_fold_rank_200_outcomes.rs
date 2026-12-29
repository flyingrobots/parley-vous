//! Regression tests for Table 3b-i–iii and Table 1a alignment in `fold.rs`, `bundle.rs`, and
//! `rank.rs` (flyingrobots/parley-vous#826).
//!
//! Oracle: RFC 0001 `docs/rfc/0001-contracts.md` Table 1a (partial protocol records are never
//! folded), Tables 3b-i to 3b-iii (record states, reported terminal, and outcome assessment), and
//! the fold/ranking contract after Table 3c.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_common;
mod read_local_user;
mod read_query_common;

use std::collections::{BTreeMap, BTreeSet};

use parley_vous_core::memory::{MemoryEnvironment, MemoryFilesystem};
use parley_vous_core::messages::OutcomeAssessmentStatus;
use parley_vous_core::read::{
    Bundle, LoadOptions, LoadedRecord, Outcome, PairStatus, SchemaRef, Tier, UnvalidatedWhy,
    Validation, View, fold_bundles, fold_runs, rank_records, run_outcomes,
};
use read_common::{RECEIPTS, lines, put, world};
use read_local_user::load_receipts;
use read_query_common::{T0, WIDE, World, end, error, head, placed, request, result, warning};
use serde_json::{Value, json};

fn world_with_home() -> (MemoryFilesystem, MemoryEnvironment) {
    let (fs, mut env) = world();
    env.set_home_dir(Some("/home/u"));
    (fs, env)
}

fn run_id(n: u32) -> String {
    format!("01M826NYC9E28S3315{n:08}")
}

fn validated(id: &str, version: &str) -> Validation {
    Validation::Validated {
        schema: SchemaRef {
            id: id.to_owned(),
            version: version.to_owned(),
        },
    }
}

fn invalid(id: &str, version: &str) -> Validation {
    Validation::Invalid {
        schema: SchemaRef {
            id: id.to_owned(),
            version: version.to_owned(),
        },
        errors: vec!["/ invalid".to_owned()],
    }
}

fn partial(id: &str, version: &str) -> Validation {
    Validation::Partial {
        schema: SchemaRef {
            id: id.to_owned(),
            version: version.to_owned(),
        },
        missing: Vec::new(),
        undecided: Vec::new(),
    }
}

fn unvalidated(id: Option<(&str, &str)>, why: UnvalidatedWhy) -> Validation {
    Validation::Unvalidated {
        schema: id.map(|(i, v)| SchemaRef {
            id: i.to_owned(),
            version: v.to_owned(),
        }),
        why,
    }
}

fn synth(
    run: &str,
    seq: u64,
    t: u64,
    value: Value,
    validation: Validation,
    copies_disagree: bool,
) -> LoadedRecord {
    LoadedRecord {
        run: run.to_owned(),
        seq,
        event: value
            .get("event")
            .and_then(Value::as_str)
            .map(str::to_owned),
        t: Some(t),
        file: format!("{RECEIPTS}/{run}.jsonl"),
        line: usize::try_from(seq).unwrap_or(usize::MAX),
        copies: if copies_disagree { 2 } else { 1 },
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
        copies_disagree,
    }
}

fn valid_head_rec(run: &str, seq: u64, t: u64, inv: &str) -> LoadedRecord {
    let mut v = head(run, seq, t);
    v["inv"] = json!(inv);
    v["inv_derivation"] = json!("core/1");
    synth(
        run,
        seq,
        t,
        v,
        validated("parley-vous.receipt.head", "1.0.0"),
        false,
    )
}

fn valid_result_rec(run: &str, seq: u64, t: u64) -> LoadedRecord {
    synth(
        run,
        seq,
        t,
        result(run, seq, t),
        unvalidated(Some(("t.count", "1.0.0")), UnvalidatedWhy::ToolOwned),
        false,
    )
}

fn end_rec_with(
    run: &str,
    seq: u64,
    t: u64,
    status: u64,
    validation: Validation,
    copies_disagree: bool,
) -> LoadedRecord {
    synth(
        run,
        seq,
        t,
        end(run, seq, t, status),
        validation,
        copies_disagree,
    )
}

fn error_rec_with(
    run: &str,
    seq: u64,
    t: u64,
    validation: Validation,
    copies_disagree: bool,
) -> LoadedRecord {
    synth(run, seq, t, error(run, seq, t), validation, copies_disagree)
}

fn sf_rec_with(
    run: &str,
    seq: u64,
    t: u64,
    validation: Validation,
    copies_disagree: bool,
) -> LoadedRecord {
    let val = json!({
        "event": "startup.failed",
        "t": t,
        "seq": seq,
        "run": run,
        "code": "startup.boom",
        "problem": "boom",
        "producer": {"tool": "count", "v": "0.1.0", "hostname": "localhost"},
        "_schema": {"id": "parley-vous.startup.failed", "version": "1.0.0"}
    });
    synth(run, seq, t, val, validation, copies_disagree)
}

fn both_succeeded(a: &str, b: &str) -> BTreeMap<String, Outcome> {
    BTreeMap::from([
        (a.to_owned(), Outcome::Succeeded),
        (b.to_owned(), Outcome::Succeeded),
    ])
}

fn inv_head(run: &str, t: u64) -> Value {
    let mut value = head(run, 1, t);
    value["inv"] = json!("sha256:aa");
    value["inv_derivation"] = json!("core/1");
    value
}

// ---- Bundle::foldable() (Table 1a) --------------------------------------------------------------

#[test]
fn bundle_foldable_rejects_partial_protocol_record() {
    let (a, b) = (run_id(1), run_id(2));
    let partial_warn = |run: &str, t: u64| {
        json!({
            "event": "warning",
            "t": t,
            "seq": 2,
            "run": run,
            "producer": {"tool": "count", "v": "0.1.0", "hostname": "localhost"},
            "code": "tool.future",
            "problem": "future protocol warning",
            "_schema": {"id": "parley-vous.warning", "version": "99.0.0"}
        })
    };
    let (mut fs, env) = world_with_home();
    for (run, base_t) in [(&a, 100_u64), (&b, 200)] {
        put(
            &mut fs,
            &format!("{RECEIPTS}/{run}.jsonl"),
            &lines(&[
                inv_head(run, base_t).to_string(),
                partial_warn(run, base_t + 1).to_string(),
                end(run, 3, base_t + 2, 0).to_string(),
            ]),
        );
    }
    let load = load_receipts(&fs, &env, &LoadOptions::default()).unwrap();
    assert_eq!(load.bundles.len(), 2);
    for bundle in &load.bundles {
        assert!(
            bundle
                .records
                .iter()
                .any(|r| matches!(r.validation, Validation::Partial { .. })),
            "expected a Partial protocol record in {}",
            bundle.run
        );
        assert!(
            !bundle.foldable(),
            "Table 1a: bundle {} with Partial protocol record must not be foldable",
            bundle.run
        );
    }
    let ptrs: Vec<&LoadedRecord> = load.bundles.iter().flat_map(|b| b.records.iter()).collect();
    let outcomes = run_outcomes(&ptrs);
    let folded = fold_bundles(
        &load.bundles,
        &ptrs,
        Some(&outcomes),
        Some(View::Everything),
    );
    assert!(folded.folds.is_empty(), "{:?}", folded.folds);
    assert_eq!(folded.folded, 0);
}

#[test]
fn bundle_foldable_allows_tool_owned_record_with_unshipped_version() {
    let (a, b) = (run_id(3), run_id(4));
    let tool_notice = |run: &str, t: u64| {
        json!({
            "event": "notice",
            "t": t,
            "seq": 2,
            "run": run,
            "producer": {"tool": "count", "v": "0.1.0", "hostname": "localhost"},
            "value": 1,
            "_schema": {"id": "tool.notice", "version": "99.0.0"}
        })
    };
    let (mut fs, env) = world_with_home();
    for (run, base_t) in [(&a, 100_u64), (&b, 200)] {
        put(
            &mut fs,
            &format!("{RECEIPTS}/{run}.jsonl"),
            &lines(&[
                inv_head(run, base_t).to_string(),
                tool_notice(run, base_t + 1).to_string(),
                end(run, 3, base_t + 2, 0).to_string(),
            ]),
        );
    }
    let load = load_receipts(&fs, &env, &LoadOptions::default()).unwrap();
    assert!(load.bundles.iter().all(Bundle::foldable));
    let ptrs: Vec<&LoadedRecord> = load.bundles.iter().flat_map(|b| b.records.iter()).collect();
    let outcomes = run_outcomes(&ptrs);
    let folded = fold_bundles(
        &load.bundles,
        &ptrs,
        Some(&outcomes),
        Some(View::Everything),
    );
    assert_eq!(folded.folds.len(), 1);
    assert_eq!(folded.folded, 3);
}

// ---- fold.rs Table 3b fold_key (Acceptance #1) --------------------------------------------------

#[test]
fn fold_runs_does_not_fold_valid_end_0_with_invalid_end_0() {
    let (a, b) = (run_id(10), run_id(11));
    let items = [
        valid_head_rec(&a, 1, 100, "sha256:inv"),
        valid_result_rec(&a, 2, 101),
        end_rec_with(&a, 3, 102, 0, validated("parley-vous.end", "1.0.0"), false),
        valid_head_rec(&b, 1, 200, "sha256:inv"),
        valid_result_rec(&b, 2, 201),
        end_rec_with(&b, 3, 202, 0, invalid("parley-vous.end", "1.0.0"), false),
    ];
    let ptrs: Vec<&LoadedRecord> = items.iter().collect();
    let outcomes = both_succeeded(&a, &b);
    let folded = fold_runs(
        &ptrs,
        Some(&outcomes),
        Some(View::Everything),
        &BTreeSet::new(),
    );
    assert!(
        folded.folds.is_empty(),
        "valid end(0) must not fold with invalid end(0): {:?}",
        folded.folds
    );
    assert_eq!(folded.folded, 0);
}

#[test]
fn fold_runs_does_not_fold_valid_end_0_with_partial_unvalidated_disagreeing_or_mismatched_end_0() {
    let a = run_id(20);
    let b = run_id(21);
    let mut wrong_event = end(&b, 3, 202, 0);
    wrong_event["event"] = json!("not_end");
    let mut wrong_ver = end(&b, 3, 202, 0);
    wrong_ver["_schema"]["version"] = json!("9.9.9");

    let cases: [(&str, LoadedRecord); 6] = [
        (
            "partial end(0)",
            end_rec_with(&b, 3, 202, 0, partial("parley-vous.end", "9.9.9"), false),
        ),
        (
            "unvalidated end(0)",
            end_rec_with(
                &b,
                3,
                202,
                0,
                unvalidated(
                    Some(("parley-vous.end", "1.0.0")),
                    UnvalidatedWhy::NoSchemaRef,
                ),
                false,
            ),
        ),
        (
            "disagreeing copies end(0)",
            end_rec_with(&b, 3, 202, 0, validated("parley-vous.end", "1.0.0"), true),
        ),
        (
            "mismatched validation schema id",
            end_rec_with(
                &b,
                3,
                202,
                0,
                validated("parley-vous.receipt.head", "1.0.0"),
                false,
            ),
        ),
        (
            "mismatched _schema.version vs validation schema",
            synth(
                &b,
                3,
                202,
                wrong_ver,
                validated("parley-vous.end", "1.0.0"),
                false,
            ),
        ),
        (
            "mismatched event token vs _schema.id",
            synth(
                &b,
                3,
                202,
                wrong_event,
                validated("parley-vous.end", "1.0.0"),
                false,
            ),
        ),
    ];

    for (label, bad_end) in cases {
        let items = [
            valid_head_rec(&a, 1, 100, "sha256:inv"),
            valid_result_rec(&a, 2, 101),
            end_rec_with(&a, 3, 102, 0, validated("parley-vous.end", "1.0.0"), false),
            valid_head_rec(&b, 1, 200, "sha256:inv"),
            valid_result_rec(&b, 2, 201),
            bad_end,
        ];
        let ptrs: Vec<&LoadedRecord> = items.iter().collect();
        let outcomes = both_succeeded(&a, &b);
        let folded = fold_runs(
            &ptrs,
            Some(&outcomes),
            Some(View::Everything),
            &BTreeSet::new(),
        );
        assert!(
            folded.folds.is_empty(),
            "{label}: must not fold with valid end(0), got {:?}",
            folded.folds
        );
        assert_eq!(folded.folded, 0, "{label}");
    }
}

#[test]
fn fold_runs_separates_records_conflict_from_records_not_interpreted_and_folds_equal_conflicts_across_seqs()
 {
    let (a, b, c) = (run_id(30), run_id(31), run_id(32));
    let conflict_vs_unread = [
        valid_head_rec(&a, 1, 100, "sha256:inv"),
        error_rec_with(&a, 2, 101, validated("parley-vous.error", "1.0.0"), false),
        end_rec_with(&a, 3, 102, 0, validated("parley-vous.end", "1.0.0"), false),
        valid_head_rec(&b, 1, 200, "sha256:inv"),
        error_rec_with(&b, 2, 201, invalid("parley-vous.error", "1.0.0"), false),
        end_rec_with(&b, 3, 202, 0, validated("parley-vous.end", "1.0.0"), false),
    ];
    let first_ptrs: Vec<&LoadedRecord> = conflict_vs_unread.iter().collect();
    let forced_outcomes = BTreeMap::from([(a.clone(), Outcome::Failed), (b, Outcome::Failed)]);
    let first_fold = fold_runs(
        &first_ptrs,
        Some(&forced_outcomes),
        Some(View::Everything),
        &BTreeSet::new(),
    );
    assert!(
        first_fold.folds.is_empty(),
        "records_conflict must not fold with records_not_interpreted: {:?}",
        first_fold.folds
    );

    // Equal Table 3b testimony with different seqs (different source/support) MUST still fold.
    let equal_conflicts = [
        valid_head_rec(&a, 1, 100, "sha256:inv"),
        error_rec_with(&a, 2, 101, validated("parley-vous.error", "1.0.0"), false),
        end_rec_with(&a, 3, 102, 0, validated("parley-vous.end", "1.0.0"), false),
        valid_head_rec(&c, 1, 200, "sha256:inv"),
        error_rec_with(&c, 5, 201, validated("parley-vous.error", "1.0.0"), false),
        end_rec_with(&c, 6, 202, 0, validated("parley-vous.end", "1.0.0"), false),
    ];
    let second_ptrs: Vec<&LoadedRecord> = equal_conflicts.iter().collect();
    let computed_outcomes = run_outcomes(&second_ptrs);
    let second_fold = fold_runs(
        &second_ptrs,
        Some(&computed_outcomes),
        Some(View::Everything),
        &BTreeSet::new(),
    );
    assert_eq!(second_fold.folds.len(), 1);
    assert_eq!(second_fold.folded, 3);
}

// ---- rank.rs Table 3b outcomes and what-changed ranking (Acceptance #2) -------------------------

#[test]
fn run_outcomes_and_what_changed_do_not_promote_tool_owned_exit_statuses() {
    for status in [1_u64, 5, 42, 255] {
        let run = run_id(40);
        let items = [
            valid_head_rec(&run, 1, 100, "sha256:inv"),
            valid_result_rec(&run, 2, 101),
            end_rec_with(
                &run,
                3,
                102,
                status,
                validated("parley-vous.end", "1.0.0"),
                false,
            ),
        ];
        let ptrs: Vec<&LoadedRecord> = items.iter().collect();
        let outcomes = run_outcomes(&ptrs);
        assert_eq!(
            outcomes[&run],
            Outcome::Undetermined,
            "tool-owned status {status} must yield Outcome::Undetermined, not Failed"
        );

        let ranking = rank_records(View::WhatChanged, &ptrs);
        assert_eq!(ranking.counts.failed_runs, 0, "status {status}");
        assert_eq!(ranking.counts.undetermined_runs, 1, "status {status}");
        assert_eq!(ranking.counts.failure, 0, "status {status}");
        assert_eq!(
            ranking.ranked[0].record.event.as_deref(),
            Some("result"),
            "status {status}: result on what-changed surface must rank above tool-owned end"
        );
        assert_eq!(ranking.ranked[0].tier, Tier::Surface, "status {status}");
        let end_ranked = ranking
            .ranked
            .iter()
            .find(|r| r.record.event.as_deref() == Some("end"))
            .unwrap();
        assert_eq!(end_ranked.tier, Tier::Other, "status {status}");
        assert!(
            !end_ranked.why.iter().any(|w| w.contains("a warning")),
            "end record must not be described as a warning in why: {:?}",
            end_ranked.why
        );
    }
}

#[test]
fn run_outcomes_and_what_changed_do_not_promote_end_0_plus_error_or_tool_status_plus_error() {
    for status in [0_u64, 1] {
        let run = run_id(50);
        let items = [
            valid_head_rec(&run, 1, 100, "sha256:inv"),
            error_rec_with(&run, 2, 101, validated("parley-vous.error", "1.0.0"), false),
            valid_result_rec(&run, 3, 102),
            end_rec_with(
                &run,
                4,
                103,
                status,
                validated("parley-vous.end", "1.0.0"),
                false,
            ),
        ];
        let ptrs: Vec<&LoadedRecord> = items.iter().collect();
        let outcomes = run_outcomes(&ptrs);
        assert_eq!(
            outcomes[&run],
            Outcome::Undetermined,
            "end({status})+error conflict must be Undetermined (Table 3b-iii records_conflict)"
        );

        let ranking = rank_records(View::WhatChanged, &ptrs);
        assert_eq!(ranking.counts.failed_runs, 0, "status {status}");
        assert_eq!(ranking.counts.failure, 0, "status {status}");
        assert_eq!(ranking.ranked[0].record.event.as_deref(), Some("result"));
        let err_ranked = ranking
            .ranked
            .iter()
            .find(|r| r.record.event.as_deref() == Some("error"))
            .unwrap();
        assert_eq!(err_ranked.tier, Tier::Other, "status {status}");
        assert!(
            !err_ranked.why.iter().any(|w| w.contains("a warning")),
            "error record must not be described as a warning in why: {:?}",
            err_ranked.why
        );
    }
}

#[test]
fn run_outcomes_rejects_unvalidated_invalid_partial_disagreeing_and_mismatched_records() {
    let run = run_id(60);
    let mut wrong_event_end = end(&run, 2, 101, 2);
    wrong_event_end["event"] = json!("wrong");
    let mut wrong_ver_error = error(&run, 2, 101);
    wrong_ver_error["_schema"]["version"] = json!("9.9.9");
    let v_end = validated("parley-vous.end", "1.0.0");
    let v_err = validated("parley-vous.error", "1.0.0");
    let v_sf = validated("parley-vous.startup.failed", "1.0.0");
    let u_end = unvalidated(
        Some(("parley-vous.end", "1.0.0")),
        UnvalidatedWhy::NoSchemaRef,
    );
    let u_err = unvalidated(
        Some(("parley-vous.error", "1.0.0")),
        UnvalidatedWhy::NoSchemaRef,
    );

    let cases: [(&str, LoadedRecord); 13] = [
        (
            "invalid end(2)",
            end_rec_with(&run, 2, 101, 2, invalid("parley-vous.end", "1.0.0"), false),
        ),
        (
            "invalid end(0)",
            end_rec_with(&run, 2, 101, 0, invalid("parley-vous.end", "1.0.0"), false),
        ),
        (
            "partial end(2)",
            end_rec_with(&run, 2, 101, 2, partial("parley-vous.end", "9.9.9"), false),
        ),
        (
            "unvalidated end(2)",
            end_rec_with(&run, 2, 101, 2, u_end.clone(), false),
        ),
        (
            "unvalidated end(0)",
            end_rec_with(&run, 2, 101, 0, u_end, false),
        ),
        (
            "unvalidated error",
            error_rec_with(&run, 2, 101, u_err, false),
        ),
        (
            "disagreeing end(2)",
            end_rec_with(&run, 2, 101, 2, v_end.clone(), true),
        ),
        (
            "disagreeing end(0)",
            end_rec_with(&run, 2, 101, 0, v_end.clone(), true),
        ),
        (
            "disagreeing error",
            error_rec_with(&run, 2, 101, v_err.clone(), true),
        ),
        (
            "disagreeing startup.failed",
            sf_rec_with(&run, 2, 101, v_sf, true),
        ),
        (
            "spec §3.4 forbidden status 3",
            end_rec_with(&run, 2, 101, 3, v_end.clone(), false),
        ),
        (
            "mismatched event on validated end(2)",
            synth(&run, 2, 101, wrong_event_end, v_end, false),
        ),
        (
            "mismatched version on validated error",
            synth(&run, 2, 101, wrong_ver_error, v_err, false),
        ),
    ];

    for (label, record) in cases {
        assert_eq!(
            run_outcomes(&[&record])[&run],
            Outcome::Undetermined,
            "{label}: expected Undetermined"
        );
    }
}

#[test]
fn run_outcomes_matches_table_3b_iii_multi_record_rows() {
    let run = run_id(61);

    // Row 5: end(0) + unread error -> Undetermined (not Succeeded).
    let row5 = [
        error_rec_with(&run, 2, 101, partial("parley-vous.error", "9.9.9"), false),
        end_rec_with(
            &run,
            3,
            102,
            0,
            validated("parley-vous.end", "1.0.0"),
            false,
        ),
    ];
    assert_eq!(
        run_outcomes(&row5.iter().collect::<Vec<_>>())[&run],
        Outcome::Undetermined
    );

    // Row 1: conflicting terminals end(0) + end(2) -> Undetermined (not Failed).
    let row1 = [
        end_rec_with(
            &run,
            2,
            101,
            0,
            validated("parley-vous.end", "1.0.0"),
            false,
        ),
        end_rec_with(
            &run,
            3,
            102,
            2,
            validated("parley-vous.end", "1.0.0"),
            false,
        ),
    ];
    assert_eq!(
        run_outcomes(&row1.iter().collect::<Vec<_>>())[&run],
        Outcome::Undetermined
    );

    // Row 7: end(2) beside unread error -> Failed; end(4) -> Failed.
    let row7_2 = [
        error_rec_with(&run, 2, 101, partial("parley-vous.error", "9.9.9"), false),
        end_rec_with(
            &run,
            3,
            102,
            2,
            validated("parley-vous.end", "1.0.0"),
            false,
        ),
    ];
    assert_eq!(
        run_outcomes(&row7_2.iter().collect::<Vec<_>>())[&run],
        Outcome::Failed
    );
    let row7_4 = end_rec_with(
        &run,
        2,
        101,
        4,
        validated("parley-vous.end", "1.0.0"),
        false,
    );
    assert_eq!(run_outcomes(&[&row7_4])[&run], Outcome::Failed);

    // Row 10: startup.failed -> Failed.
    let row10 = sf_rec_with(
        &run,
        2,
        101,
        validated("parley-vous.startup.failed", "1.0.0"),
        false,
    );
    assert_eq!(run_outcomes(&[&row10])[&run], Outcome::Failed);

    // Row 11: error without terminal -> Failed.
    let row11 = error_rec_with(&run, 2, 101, validated("parley-vous.error", "1.0.0"), false);
    assert_eq!(run_outcomes(&[&row11])[&run], Outcome::Failed);

    // Row 6: validated end(0) alone -> Succeeded.
    let row6 = end_rec_with(
        &run,
        2,
        101,
        0,
        validated("parley-vous.end", "1.0.0"),
        false,
    );
    assert_eq!(run_outcomes(&[&row6])[&run], Outcome::Succeeded);
}

#[test]
fn query_ranking_outcomes_agree_with_lens_assessment_across_table_3b_cases() {
    let mut w = World::new();
    let r_ok = run_id(70);
    let r_tool1 = run_id(71);
    let r_conflict = run_id(72);
    let r_failed = run_id(73);
    let r_err_only = run_id(74);

    w.receipt(
        &r_ok,
        &[
            head(&r_ok, 1, T0),
            result(&r_ok, 2, T0 + 1),
            end(&r_ok, 3, T0 + 2, 0),
        ],
    );
    w.receipt(
        &r_tool1,
        &[
            head(&r_tool1, 1, T0 + 10),
            warning(&r_tool1, 2, T0 + 11),
            result(&r_tool1, 3, T0 + 12),
            end(&r_tool1, 4, T0 + 13, 1),
        ],
    );
    w.receipt(
        &r_conflict,
        &[
            head(&r_conflict, 1, T0 + 20),
            error(&r_conflict, 2, T0 + 21),
            result(&r_conflict, 3, T0 + 22),
            end(&r_conflict, 4, T0 + 23, 0),
        ],
    );
    w.receipt(
        &r_failed,
        &[
            head(&r_failed, 1, T0 + 30),
            error(&r_failed, 2, T0 + 31),
            end(&r_failed, 3, T0 + 32, 2),
        ],
    );
    w.receipt(
        &r_err_only,
        &[
            head(&r_err_only, 1, T0 + 40),
            error(&r_err_only, 2, T0 + 41),
        ],
    );

    let answer = w.answer(&request("what-changed", WIDE));
    for section in answer.digest.runs.as_deref().unwrap() {
        let expected = match section.assessment.status {
            OutcomeAssessmentStatus::Succeeded => Outcome::Succeeded,
            OutcomeAssessmentStatus::Failed => Outcome::Failed,
            OutcomeAssessmentStatus::NotEstablished | OutcomeAssessmentStatus::NotAssessed => {
                Outcome::Undetermined
            }
        };
        assert_eq!(
            answer.ranking.outcomes[&section.run], expected,
            "run {} ranking outcome disagrees with lens assessment {:?}",
            section.run, section.assessment
        );
    }

    assert_eq!(answer.ranking.outcomes[&r_ok], Outcome::Succeeded);
    assert_eq!(answer.ranking.outcomes[&r_tool1], Outcome::Undetermined);
    assert_eq!(answer.ranking.outcomes[&r_conflict], Outcome::Undetermined);
    assert_eq!(answer.ranking.outcomes[&r_failed], Outcome::Failed);
    assert_eq!(answer.ranking.outcomes[&r_err_only], Outcome::Failed);

    assert_eq!(placed(&answer, &r_tool1, 4).tier, Tier::Other);
    assert_eq!(placed(&answer, &r_tool1, 2).tier, Tier::Other);
    assert_eq!(placed(&answer, &r_conflict, 2).tier, Tier::Other);
    assert_eq!(placed(&answer, &r_conflict, 4).tier, Tier::Other);
    assert_eq!(placed(&answer, &r_failed, 2).tier, Tier::Failure);
    assert_eq!(placed(&answer, &r_failed, 3).tier, Tier::Failure);
    assert_eq!(placed(&answer, &r_err_only, 2).tier, Tier::Failure);
}

#[test]
fn standalone_rank_bridge_validates_protocol_records_instead_of_trusting_schema_id() {
    use parley_vous_core::bridge::{Bridge, StandaloneRankOutcome};

    let bridge = Bridge::new();
    let call = |payload: Value| -> StandaloneRankOutcome {
        let bytes = serde_json::to_vec(&payload).unwrap();
        let raw = bridge.rank_standalone(&bytes);
        serde_json::from_slice(&raw).unwrap()
    };

    let valid_end = end("r_ok", 2, 102, 0);
    // Missing required `redacted` on parley-vous.end -> Validation::Invalid -> Undetermined.
    let mut missing_redacted = end("r_invalid", 2, 102, 0);
    missing_redacted.as_object_mut().unwrap().remove("redacted");
    // Unknown schema version -> Validation::Partial -> Undetermined.
    let mut partial_end = end("r_partial", 2, 102, 0);
    partial_end["_schema"]["version"] = json!("9.9.9");
    // Invalid error missing `problem` -> Validation::Invalid -> Undetermined.
    let mut invalid_err = error("r_bad_err", 2, 102);
    invalid_err.as_object_mut().unwrap().remove("problem");
    let valid_err = error("r_err", 2, 102);

    let out = call(json!({
        "operation": "outcomes",
        "records": [
            {"run": "r_ok", "seq": 2, "event": "end", "t": 102, "record": valid_end},
            {"run": "r_invalid", "seq": 2, "event": "end", "t": 102, "record": missing_redacted},
            {"run": "r_partial", "seq": 2, "event": "end", "t": 102, "record": partial_end},
            {"run": "r_bad_err", "seq": 2, "event": "error", "t": 102, "record": invalid_err},
            {"run": "r_err", "seq": 2, "event": "error", "t": 102, "record": valid_err}
        ]
    }));
    assert_eq!(out.outcome.code, "read.rule_applied");
    let outcomes = out.outcomes.unwrap();
    assert_eq!(outcomes["r_ok"], json!("succeeded"));
    assert_eq!(outcomes["r_invalid"], json!("undetermined"));
    assert_eq!(outcomes["r_partial"], json!("undetermined"));
    assert_eq!(outcomes["r_bad_err"], json!("undetermined"));
    assert_eq!(outcomes["r_err"], json!("failed"));

    // Valid end(0) must NOT fold with invalid end(0) (missing `redacted`) across standalone fold.
    let mut invalid_end_same_inv = end("r_b", 2, 202, 0);
    invalid_end_same_inv
        .as_object_mut()
        .unwrap()
        .remove("redacted");
    let mut head_a = head("r_a", 1, 100);
    head_a["inv"] = json!("sha256:same");
    head_a["inv_derivation"] = json!("core/1");
    let mut head_b = head("r_b", 1, 200);
    head_b["inv"] = json!("sha256:same");
    head_b["inv_derivation"] = json!("core/1");

    let fold_out = call(json!({
        "operation": "fold",
        "view": "everything",
        "outcomes": {"r_a": "succeeded", "r_b": "undetermined"},
        "records": [
            {"run": "r_a", "seq": 1, "event": "receipt.head", "t": 100, "record": head_a},
            {"run": "r_a", "seq": 2, "event": "end", "t": 101, "record": end("r_a", 2, 101, 0)},
            {"run": "r_b", "seq": 1, "event": "receipt.head", "t": 200, "record": head_b},
            {"run": "r_b", "seq": 2, "event": "end", "t": 201, "record": invalid_end_same_inv}
        ]
    }));
    assert_eq!(fold_out.outcome.code, "read.rule_applied");
    assert_eq!(fold_out.folding.unwrap()["folded"], json!(0));

    // Non-outcome protocol records (receipt.head, receipt.step, warning) are NOT schema-validated
    // by rank_standalone, while outcome records (end, startup.failed, error) still are (#849).
    let minimal_head = json!({
        "event": "receipt.head",
        "run": "r_non_outcome",
        "seq": 1,
        "t": 100,
        "_schema": {"id": "parley-vous.receipt.head", "version": "2.0.0"}
    });
    let rank_out = call(json!({
        "operation": "rank",
        "view": "what-changed",
        "records": [
            {"run": "r_non_outcome", "seq": 1, "event": "receipt.head", "t": 100, "record": minimal_head},
            {"run": "r_non_outcome", "seq": 2, "event": "end", "t": 101, "record": end("r_non_outcome", 2, 101, 0)},
            {"run": "r_bad_startup", "seq": 1, "event": "startup.failed", "t": 102, "record": {
                "event": "startup.failed",
                "run": "r_bad_startup",
                "seq": 1,
                "t": 102,
                "_schema": {"id": "parley-vous.startup.failed", "version": "2.0.0"}
            }}
        ]
    }));
    assert_eq!(rank_out.outcome.code, "read.rule_applied");
    let ranking = rank_out.ranking.unwrap();
    assert_eq!(ranking["outcomes"]["r_non_outcome"], json!("succeeded"));
    assert_eq!(ranking["outcomes"]["r_bad_startup"], json!("undetermined"));
}
