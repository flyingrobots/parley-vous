//! Tests for contracts Tables 3b-i to 3b-iii, `support` disclosure, and cases OG-15, OG-36,
//! OG-59, OG-63 (flyingrobots/parley-vous#584).

#![allow(
    clippy::panic,
    clippy::unwrap_used,
    reason = "integration test assertions"
)]

mod read_common;

use parley_vous_core::messages::{OutcomeAssessmentStatus, ReportedOutcomeTerminal};
use parley_vous_core::read::{
    LoadedRecord, Outcome, PairStatus, UnvalidatedWhy, Validation, apply_support_disclosure,
    run_section,
};
use serde_json::{Value, json};

const RUN: &str = "01M81NYC9E28S33150VJB00001";

fn make_record(
    seq: u64,
    event: &str,
    value: Value,
    validation: Validation,
    copies_disagree: bool,
) -> LoadedRecord {
    LoadedRecord {
        run: RUN.to_owned(),
        seq,
        event: Some(event.to_owned()),
        t: Some(1_000 + seq),
        file: "r.jsonl".to_owned(),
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

fn validated(id: &str, version: &str) -> Validation {
    Validation::Validated {
        schema: parley_vous_core::read::SchemaRef {
            id: id.to_owned(),
            version: version.to_owned(),
        },
    }
}

fn invalid(id: &str, version: &str) -> Validation {
    Validation::Invalid {
        schema: parley_vous_core::read::SchemaRef {
            id: id.to_owned(),
            version: version.to_owned(),
        },
        errors: vec!["/ invalid".to_owned()],
    }
}

fn partial(id: &str, version: &str) -> Validation {
    Validation::Partial {
        schema: parley_vous_core::read::SchemaRef {
            id: id.to_owned(),
            version: version.to_owned(),
        },
        missing: Vec::new(),
        undecided: Vec::new(),
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "test helper mirrors json!(...) literals at every call site"
)]
fn end_rec(seq: u64, status: Value, validation: Validation, disagree: bool) -> LoadedRecord {
    let val = json!({
        "event": "end",
        "t": 1_000 + seq,
        "seq": seq,
        "run": RUN,
        "status": status,
        "receipt": "/p",
        "redacted": false,
        "producer": {"tool": "t", "v": "0.1.0", "hostname": "localhost"},
        "_schema": {"id": "parley-vous.end", "version": "1.0.0"}
    });
    make_record(seq, "end", val, validation, disagree)
}

fn sf_rec(seq: u64, validation: Validation, disagree: bool) -> LoadedRecord {
    let val = json!({
        "event": "startup.failed",
        "t": 1_000 + seq,
        "seq": seq,
        "run": RUN,
        "code": "startup.boom",
        "problem": "boom",
        "producer": {"tool": "t", "v": "0.1.0", "hostname": "localhost"},
        "_schema": {"id": "parley-vous.startup.failed", "version": "1.0.0"}
    });
    make_record(seq, "startup.failed", val, validation, disagree)
}

fn err_rec(seq: u64, validation: Validation, disagree: bool) -> LoadedRecord {
    let val = json!({
        "event": "error",
        "t": 1_000 + seq,
        "seq": seq,
        "run": RUN,
        "code": "x.y",
        "problem": "failed",
        "producer": {"tool": "t", "v": "0.1.0", "hostname": "localhost"},
        "_schema": {"id": "parley-vous.error", "version": "1.0.0"}
    });
    make_record(seq, "error", val, validation, disagree)
}

fn warn_rec(seq: u64) -> LoadedRecord {
    let val = json!({
        "event": "warning",
        "t": 1_000 + seq,
        "seq": seq,
        "run": RUN,
        "code": "x.warn",
        "message": "recovered",
        "producer": {"tool": "t", "v": "0.1.0", "hostname": "localhost"},
        "_schema": {"id": "parley-vous.warning", "version": "1.0.0"}
    });
    make_record(
        seq,
        "warning",
        val,
        validated("parley-vous.warning", "1.0.0"),
        false,
    )
}

fn section_for(recs: &[LoadedRecord]) -> parley_vous_core::messages::RunSection {
    let ptrs: Vec<&LoadedRecord> = recs.iter().collect();
    match run_section(RUN, &ptrs, Some(Outcome::Undetermined), None) {
        Ok(section) => section,
        Err(err) => panic!("run_section failed: {err:?}"),
    }
}

fn seqs(refs: Option<&[parley_vous_core::messages::RecordRef]>) -> Vec<i64> {
    refs.unwrap_or(&[]).iter().map(|r| r.seq).collect()
}

// ---- Table 3b-iii row-by-row and OG-59 mixed cases ----------------------------------------------

#[test]
fn table_3b_row_6_usable_end_0_is_succeeded() {
    let recs = [end_rec(
        2,
        json!(0),
        validated("parley-vous.end", "1.0.0"),
        false,
    )];
    let s = section_for(&recs);
    assert_eq!(s.reported.terminal, ReportedOutcomeTerminal::End);
    assert_eq!(s.reported.code, Some(0));
    assert_eq!(s.reported.source.as_ref().map(|r| r.seq), Some(2));
    assert_eq!(s.reported.unread, None);
    assert_eq!(s.assessment.status, OutcomeAssessmentStatus::Succeeded);
    assert_eq!(s.assessment.reason, None);
    assert_eq!(s.assessment.support, None);
}

#[test]
fn table_3b_warning_changes_no_row() {
    let recs = [
        warn_rec(1),
        end_rec(2, json!(0), validated("parley-vous.end", "1.0.0"), false),
    ];
    let s = section_for(&recs);
    assert_eq!(s.reported.terminal, ReportedOutcomeTerminal::End);
    assert_eq!(s.reported.code, Some(0));
    assert_eq!(s.assessment.status, OutcomeAssessmentStatus::Succeeded);
    assert_eq!(s.assessment.support, None);
}

#[test]
fn table_3b_row_4_and_og_15_end_0_with_error_keeps_reported_unchanged() {
    let recs = [
        err_rec(1, validated("parley-vous.error", "1.0.0"), false),
        err_rec(2, validated("parley-vous.error", "1.0.0"), false),
        end_rec(3, json!(0), validated("parley-vous.end", "1.0.0"), false),
    ];
    let s = section_for(&recs);
    // OG-15: `reported` is unchanged by the error records.
    assert_eq!(s.reported.terminal, ReportedOutcomeTerminal::End);
    assert_eq!(s.reported.code, Some(0));
    assert_eq!(s.reported.source.as_ref().map(|r| r.seq), Some(3));
    // Table 3b-iii row 4: conflict, support is ONE error (lowest seq).
    assert_eq!(s.assessment.status, OutcomeAssessmentStatus::NotEstablished);
    assert_eq!(s.assessment.reason.as_deref(), Some("records_conflict"));
    assert_eq!(seqs(s.assessment.support.as_deref()), vec![1]);
}

#[test]
fn table_3b_row_5_og_59_end_0_with_unsupported_error() {
    let recs = [
        err_rec(1, partial("parley-vous.error", "9.9.9"), false),
        end_rec(2, json!(0), validated("parley-vous.end", "1.0.0"), false),
    ];
    let s = section_for(&recs);
    assert_eq!(s.reported.terminal, ReportedOutcomeTerminal::End);
    assert_eq!(s.reported.code, Some(0));
    assert_eq!(s.assessment.status, OutcomeAssessmentStatus::NotEstablished);
    assert_eq!(
        s.assessment.reason.as_deref(),
        Some("records_not_interpreted")
    );
    assert_eq!(seqs(s.assessment.support.as_deref()), vec![1]);
}

#[test]
fn table_3b_row_7_og_59_end_2_and_4_with_unsupported_error_remain_failed() {
    for status in [2, 4] {
        let recs = [
            err_rec(1, partial("parley-vous.error", "9.9.9"), false),
            end_rec(
                2,
                json!(status),
                validated("parley-vous.end", "1.0.0"),
                false,
            ),
        ];
        let s = section_for(&recs);
        assert_eq!(s.reported.terminal, ReportedOutcomeTerminal::End);
        assert_eq!(s.reported.code, Some(status));
        assert_eq!(s.assessment.status, OutcomeAssessmentStatus::Failed);
        assert_eq!(s.assessment.reason, None);
        assert_eq!(s.assessment.support, None);
    }
}

#[test]
fn table_3b_row_8_og_59_tool_status_1_with_usable_and_unread_error() {
    let recs = [
        err_rec(1, validated("parley-vous.error", "1.0.0"), false),
        err_rec(2, partial("parley-vous.error", "9.9.9"), false),
        end_rec(3, json!(1), validated("parley-vous.end", "1.0.0"), false),
    ];
    let s = section_for(&recs);
    assert_eq!(s.reported.terminal, ReportedOutcomeTerminal::End);
    assert_eq!(s.reported.code, Some(1));
    assert_eq!(s.assessment.status, OutcomeAssessmentStatus::NotEstablished);
    assert_eq!(s.assessment.reason.as_deref(), Some("records_conflict"));
    assert_eq!(seqs(s.assessment.support.as_deref()), vec![1]);
}

#[test]
fn table_3b_row_8a_og_59_tool_status_1_with_only_unread_error() {
    let recs = [
        err_rec(1, partial("parley-vous.error", "9.9.9"), false),
        end_rec(2, json!(1), validated("parley-vous.end", "1.0.0"), false),
    ];
    let s = section_for(&recs);
    assert_eq!(s.reported.terminal, ReportedOutcomeTerminal::End);
    assert_eq!(s.reported.code, Some(1));
    assert_eq!(s.assessment.status, OutcomeAssessmentStatus::NotEstablished);
    assert_eq!(
        s.assessment.reason.as_deref(),
        Some("records_not_interpreted")
    );
    assert_eq!(seqs(s.assessment.support.as_deref()), vec![1]);
}

#[test]
fn table_3b_row_9_og_59_tool_status_1_with_no_error() {
    let recs = [end_rec(
        2,
        json!(1),
        validated("parley-vous.end", "1.0.0"),
        false,
    )];
    let s = section_for(&recs);
    assert_eq!(s.reported.terminal, ReportedOutcomeTerminal::End);
    assert_eq!(s.reported.code, Some(1));
    assert_eq!(s.assessment.status, OutcomeAssessmentStatus::NotEstablished);
    assert_eq!(s.assessment.reason.as_deref(), Some("tool_defined_status"));
    assert_eq!(s.assessment.support, None);
}

#[test]
fn table_3b_row_10_startup_failed() {
    let recs = [sf_rec(
        1,
        validated("parley-vous.startup.failed", "1.0.0"),
        false,
    )];
    let s = section_for(&recs);
    assert_eq!(s.reported.terminal, ReportedOutcomeTerminal::StartupFailed);
    assert_eq!(s.reported.source.as_ref().map(|r| r.seq), Some(1));
    assert_eq!(s.reported.code, None);
    assert_eq!(s.assessment.status, OutcomeAssessmentStatus::Failed);
    assert_eq!(s.assessment.reason, None);
    assert_eq!(s.assessment.support, None);
}

#[test]
fn table_3b_row_11_og_63_og_59_error_without_terminal() {
    let recs = [
        err_rec(2, validated("parley-vous.error", "1.0.0"), false),
        err_rec(3, partial("parley-vous.error", "9.9.9"), false),
        err_rec(4, validated("parley-vous.error", "1.0.0"), false),
    ];
    let s = section_for(&recs);
    // OG-63: reported says none_in_window, assessment says failed with lowest-seq error in support.
    assert_eq!(s.reported.terminal, ReportedOutcomeTerminal::NoneInWindow);
    assert_eq!(s.reported.source, None);
    assert_eq!(s.reported.code, None);
    assert_eq!(s.reported.codes, None);
    assert_eq!(s.assessment.status, OutcomeAssessmentStatus::Failed);
    assert_eq!(s.assessment.reason, None);
    assert_eq!(seqs(s.assessment.support.as_deref()), vec![2]);
}

#[test]
fn table_3b_row_12_og_59_disagreeing_error_and_no_terminal() {
    let recs = [err_rec(2, validated("parley-vous.error", "1.0.0"), true)];
    let s = section_for(&recs);
    assert_eq!(s.reported.terminal, ReportedOutcomeTerminal::NoneInWindow);
    assert_eq!(s.assessment.status, OutcomeAssessmentStatus::NotEstablished);
    assert_eq!(
        s.assessment.reason.as_deref(),
        Some("records_not_interpreted")
    );
    assert_eq!(seqs(s.assessment.support.as_deref()), vec![2]);
}

#[test]
fn table_3b_row_13_nothing_in_window() {
    let recs = [warn_rec(1)];
    let s = section_for(&recs);
    assert_eq!(s.reported.terminal, ReportedOutcomeTerminal::NoneInWindow);
    assert_eq!(s.assessment.status, OutcomeAssessmentStatus::NotEstablished);
    assert_eq!(
        s.assessment.reason.as_deref(),
        Some("no_terminal_in_window")
    );
    assert_eq!(s.assessment.support, None);
}

#[test]
fn table_3b_row_1_og_59_conflicting_terminals_with_and_without_unread() {
    // Two ends (0 and 2) in conflict with an unsupported terminal beside them.
    let recs = [
        end_rec(1, json!(2), validated("parley-vous.end", "1.0.0"), false),
        end_rec(2, json!(0), validated("parley-vous.end", "1.0.0"), false),
        end_rec(3, json!(0), partial("parley-vous.end", "9.9.9"), false),
    ];
    let s = section_for(&recs);
    assert_eq!(s.reported.terminal, ReportedOutcomeTerminal::Conflicting);
    assert_eq!(s.reported.codes, Some(vec![0, 2]));
    assert_eq!(s.reported.source, None);
    assert_eq!(seqs(s.reported.unread.as_deref()), vec![3]);
    assert_eq!(s.assessment.status, OutcomeAssessmentStatus::NotEstablished);
    assert_eq!(s.assessment.reason.as_deref(), Some("records_conflict"));
    assert_eq!(seqs(s.assessment.support.as_deref()), vec![1, 2]);

    // Two startup.failed records: conflicting, codes empty.
    let sfs = [
        sf_rec(1, validated("parley-vous.startup.failed", "1.0.0"), false),
        sf_rec(2, validated("parley-vous.startup.failed", "1.0.0"), false),
    ];
    let s2 = section_for(&sfs);
    assert_eq!(s2.reported.terminal, ReportedOutcomeTerminal::Conflicting);
    assert_eq!(s2.reported.codes, Some(vec![]));
    assert_eq!(s2.reported.unread, None);
    assert_eq!(
        s2.assessment.status,
        OutcomeAssessmentStatus::NotEstablished
    );
    assert_eq!(s2.assessment.reason.as_deref(), Some("records_conflict"));
    assert_eq!(seqs(s2.assessment.support.as_deref()), vec![1, 2]);
}

#[test]
fn table_3b_row_2_og_59_end_unusable_bad_status_and_other_member() {
    // Status 3 is never valid per spec §3.4 even if marked Validated.
    let s1 = section_for(&[end_rec(
        2,
        json!(3),
        validated("parley-vous.end", "1.0.0"),
        false,
    )]);
    assert_eq!(s1.reported.terminal, ReportedOutcomeTerminal::EndUnusable);
    assert_eq!(s1.reported.source.as_ref().map(|r| r.seq), Some(2));
    assert_eq!(
        s1.assessment.status,
        OutcomeAssessmentStatus::NotEstablished
    );
    assert_eq!(s1.assessment.reason.as_deref(), Some("terminal_unusable"));
    assert_eq!(s1.assessment.support, None);

    // Invalid in another member (schema rejected it).
    let s2 = section_for(&[end_rec(
        3,
        json!(0),
        invalid("parley-vous.end", "1.0.0"),
        false,
    )]);
    assert_eq!(s2.reported.terminal, ReportedOutcomeTerminal::EndUnusable);
    assert_eq!(s2.reported.source.as_ref().map(|r| r.seq), Some(3));
    assert_eq!(
        s2.assessment.status,
        OutcomeAssessmentStatus::NotEstablished
    );
    assert_eq!(s2.assessment.reason.as_deref(), Some("terminal_unusable"));
}

#[test]
fn table_3b_row_3_og_59_unsupported_terminal_alone_and_beside_usable_end() {
    let s1 = section_for(&[end_rec(
        2,
        json!(0),
        partial("parley-vous.end", "9.9.9"),
        false,
    )]);
    assert_eq!(
        s1.reported.terminal,
        ReportedOutcomeTerminal::NotInterpreted
    );
    assert_eq!(s1.reported.source, None);
    assert_eq!(seqs(s1.reported.unread.as_deref()), vec![2]);
    assert_eq!(
        s1.assessment.status,
        OutcomeAssessmentStatus::NotEstablished
    );
    assert_eq!(
        s1.assessment.reason.as_deref(),
        Some("records_not_interpreted")
    );
    assert_eq!(s1.assessment.support, None);

    // Usable end of 0 beside an unsupported terminal: row 3 wins over row 6!
    let s2 = section_for(&[
        end_rec(1, json!(0), validated("parley-vous.end", "1.0.0"), false),
        end_rec(2, json!(0), partial("parley-vous.end", "9.9.9"), false),
    ]);
    assert_eq!(s2.reported.terminal, ReportedOutcomeTerminal::End);
    assert_eq!(s2.reported.code, Some(0));
    assert_eq!(seqs(s2.reported.unread.as_deref()), vec![2]);
    assert_eq!(
        s2.assessment.status,
        OutcomeAssessmentStatus::NotEstablished
    );
    assert_eq!(
        s2.assessment.reason.as_deref(),
        Some("records_not_interpreted")
    );
}

#[test]
fn not_assessed_still_transcribes_reported() {
    let recs = [end_rec(
        2,
        json!(0),
        validated("parley-vous.end", "1.0.0"),
        false,
    )];
    let ptrs: Vec<&LoadedRecord> = recs.iter().collect();
    let Ok(s) = run_section(RUN, &ptrs, None, None) else {
        panic!("run_section failed");
    };
    assert_eq!(s.reported.terminal, ReportedOutcomeTerminal::End);
    assert_eq!(s.reported.code, Some(0));
    assert_eq!(s.reported.source.as_ref().map(|r| r.seq), Some(2));
    assert_eq!(s.assessment.status, OutcomeAssessmentStatus::NotAssessed);
    assert_eq!(s.assessment.reason, None);
    assert_eq!(s.assessment.support, None);
}

#[test]
fn records_without_protocol_id_are_ignored() {
    let no_id_end = make_record(
        1,
        "end",
        json!({"event": "end", "t": 1001, "seq": 1, "run": RUN, "status": 0}),
        Validation::Unvalidated {
            schema: None,
            why: UnvalidatedWhy::NoSchemaRef,
        },
        false,
    );
    let tool_err = make_record(
        2,
        "error",
        json!({"event": "error", "t": 1002, "seq": 2, "run": RUN, "_schema": {"id": "tool.error", "version": "1.0.0"}}),
        Validation::Unvalidated {
            schema: None,
            why: UnvalidatedWhy::ToolOwned,
        },
        false,
    );
    let s = section_for(&[no_id_end, tool_err]);
    assert_eq!(s.reported.terminal, ReportedOutcomeTerminal::NoneInWindow);
    assert_eq!(s.assessment.status, OutcomeAssessmentStatus::NotEstablished);
    assert_eq!(
        s.assessment.reason.as_deref(),
        Some("no_terminal_in_window")
    );
}

#[test]
fn support_disclosure_weakens_established_and_keeps_not_established_reason() {
    // Disclosed: row 11 stays failed with witness.
    let s11 = section_for(&[err_rec(2, validated("parley-vous.error", "1.0.0"), false)]);
    let disclosed = apply_support_disclosure(s11.assessment.clone(), |_| true);
    assert_eq!(disclosed.status, OutcomeAssessmentStatus::Failed);
    assert_eq!(disclosed.reason, None);
    assert_eq!(seqs(disclosed.support.as_deref()), vec![2]);

    // Withheld on failed (row 11): becomes not_established / support_withheld, support dropped.
    let withheld_failed = apply_support_disclosure(s11.assessment, |_| false);
    assert_eq!(
        withheld_failed.status,
        OutcomeAssessmentStatus::NotEstablished
    );
    assert_eq!(withheld_failed.reason.as_deref(), Some("support_withheld"));
    assert_eq!(withheld_failed.support, None);

    // Withheld on already not_established (row 1): keeps records_conflict, drops only forbidden witness.
    let s1 = section_for(&[
        end_rec(1, json!(0), validated("parley-vous.end", "1.0.0"), false),
        end_rec(2, json!(2), validated("parley-vous.end", "1.0.0"), false),
    ]);
    let partial_withhold = apply_support_disclosure(s1.assessment, |r| r.seq != 2);
    assert_eq!(
        partial_withhold.status,
        OutcomeAssessmentStatus::NotEstablished
    );
    assert_eq!(partial_withhold.reason.as_deref(), Some("records_conflict"));
    assert_eq!(seqs(partial_withhold.support.as_deref()), vec![1]);
}
