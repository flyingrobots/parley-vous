//! Regression tests for flyingrobots/parley-vous#815:
//! 1. `lens.rs::outcome_protocol_id` keeps outcome-id records in accounting so malformed protocol
//!    records are never mistaken for absence, while `lens.rs::record_state` requires full
//!    validated `(_schema.id, _schema.version, event)` identity against a shipped pair.
//! 2. `lens.rs::record_state` never classifies `Validation::Unvalidated` (or unshipped versions)
//!    as `RecordState::Usable` (RFC 0001 Table 3b-i).
//! 3. A recorded read with `QueryOptions::validate == false` does not emit a `parley-vous.lens`
//!    claiming `validation.unvalidated: 0` (RFC 0001 Table 2).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_query_common;

use parley_vous_core::bridge::{Bridge, Host};
use parley_vous_core::messages::{OutcomeAssessmentStatus, ReportedOutcomeTerminal};
use parley_vous_core::port::StreamName;
use parley_vous_core::read::{
    AuthoritySelection, HostAuthorityState, HostPolicyConfig, LoadedRecord, Outcome, PairStatus,
    QueryError, QueryOptions, SchemaRef, SourceSelection, UnvalidatedWhy, Validation,
    query_receipts_authorized, run_section,
};
use read_query_common::{DAY, T0, World, dated, end, head, request, run_id};
use serde_json::{Value, json};

const RUN: &str = "01M81NYC9E28S33150VJB08150";
const PAST: (u64, u64) = (0, T0 + DAY);

fn synthetic(seq: u64, event: &str, value: Value, validation: Validation) -> LoadedRecord {
    LoadedRecord {
        run: RUN.to_owned(),
        seq,
        event: Some(event.to_owned()),
        t: Some(T0 + seq),
        file: "r.jsonl".to_owned(),
        line: usize::try_from(seq).unwrap_or(usize::MAX),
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
}

fn validated(id: &str, version: &str) -> Validation {
    Validation::Validated {
        schema: SchemaRef {
            id: id.to_owned(),
            version: version.to_owned(),
        },
    }
}

fn seqs(refs: Option<&[parley_vous_core::messages::RecordRef]>) -> Vec<i64> {
    refs.unwrap_or(&[]).iter().map(|r| r.seq).collect()
}

fn local_user_host() -> HostAuthorityState {
    HostAuthorityState::Established(HostPolicyConfig {
        allow_builtin_discovery: true,
        ..HostPolicyConfig::default()
    })
}

/// Oracle: RFC 0001 Table 3b-i — a malformed record advertising `_schema.id: "parley-vous.end"`
/// with `event: "result"` and missing `_schema.version` stays in outcome accounting as
/// `NotInterpreted` (never absent, never `Usable`) and must never establish
/// `assessment.status == "succeeded"`.
#[test]
fn malformed_end_missing_version_and_wrong_event_does_not_establish_succeeded() {
    let malformed = json!({
        "event": "result",
        "t": T0 + 2,
        "seq": 2,
        "run": RUN,
        "status": 0,
        "producer": {"tool": "count", "v": "0.1.0", "hostname": "localhost"},
        "_schema": {"id": "parley-vous.end"}
    });

    // Direct `run_section` check under both Unvalidated (what Validator::shipped produces) and a
    // synthetic Validated claim: neither may establish `succeeded`, and both classify as
    // `NotInterpreted` rather than absent (`NoneInWindow`).
    for validation in [
        Validation::Unvalidated {
            schema: None,
            why: UnvalidatedWhy::NoSchemaRef,
        },
        validated("parley-vous.end", "1.0.0"),
    ] {
        let rec = synthetic(2, "result", malformed.clone(), validation);
        let section = run_section(RUN, &[&rec], Some(Outcome::Undetermined), None).unwrap();
        assert_ne!(
            section.assessment.status,
            OutcomeAssessmentStatus::Succeeded,
            "malformed record must not establish succeeded: {section:?}"
        );
        assert_eq!(
            section.reported.terminal,
            ReportedOutcomeTerminal::NotInterpreted
        );
        assert_eq!(seqs(section.reported.unread.as_deref()), vec![2]);
        assert_eq!(
            section.assessment.status,
            OutcomeAssessmentStatus::NotEstablished
        );
        assert_eq!(
            section.assessment.reason.as_deref(),
            Some("records_not_interpreted")
        );
    }

    // End-to-end recorded read over a receipt containing the exact malformed record.
    let mut w = World::new();
    w.receipt(RUN, &[head(RUN, 1, T0), malformed]);
    let answer = w.answer(&request("everything", PAST));
    let section = answer
        .digest
        .runs
        .as_deref()
        .unwrap()
        .iter()
        .find(|s| s.run == RUN)
        .unwrap();
    assert_ne!(
        section.assessment.status,
        OutcomeAssessmentStatus::Succeeded,
        "malformed record in receipt must not establish succeeded: {section:?}"
    );
    assert_eq!(
        section.reported.terminal,
        ReportedOutcomeTerminal::NotInterpreted
    );
    assert_eq!(seqs(section.reported.unread.as_deref()), vec![2]);
    assert_eq!(
        section.assessment.status,
        OutcomeAssessmentStatus::NotEstablished
    );
    assert_eq!(
        section.assessment.reason.as_deref(),
        Some("records_not_interpreted")
    );
}

/// Oracle: RFC 0001 Table 3b-i and spec §4.6 — outcome records require full
/// `(_schema.id, _schema.version, event)` identity; shipped versions (including 2.0.0) succeed
/// when validated, while missing/empty versions or mismatched events do not.
#[test]
fn malformed_outcome_identity_boundaries_do_not_establish_succeeded() {
    let cases = [
        (
            "missing _schema.version with matching event",
            "end",
            json!({
                "event": "end",
                "t": T0 + 2,
                "seq": 2,
                "run": RUN,
                "status": 0,
                "receipt": "/work/.parley-vous/receipts/r.jsonl",
                "redacted": false,
                "producer": {"tool": "count", "v": "0.1.0", "hostname": "localhost"},
                "_schema": {"id": "parley-vous.end"}
            }),
        ),
        (
            "empty _schema.version with matching event",
            "end",
            json!({
                "event": "end",
                "t": T0 + 2,
                "seq": 2,
                "run": RUN,
                "status": 0,
                "receipt": "/work/.parley-vous/receipts/r.jsonl",
                "redacted": false,
                "producer": {"tool": "count", "v": "0.1.0", "hostname": "localhost"},
                "_schema": {"id": "parley-vous.end", "version": ""}
            }),
        ),
        (
            "wrong event with shipped _schema.version",
            "result",
            json!({
                "event": "result",
                "t": T0 + 2,
                "seq": 2,
                "run": RUN,
                "status": 0,
                "receipt": "/work/.parley-vous/receipts/r.jsonl",
                "redacted": false,
                "producer": {"tool": "count", "v": "0.1.0", "hostname": "localhost"},
                "_schema": {"id": "parley-vous.end", "version": "1.0.0"}
            }),
        ),
    ];

    for (label, event, value) in cases {
        let rec = synthetic(2, event, value, validated("parley-vous.end", "1.0.0"));
        let section = run_section(RUN, &[&rec], Some(Outcome::Undetermined), None).unwrap();
        assert_ne!(
            section.assessment.status,
            OutcomeAssessmentStatus::Succeeded,
            "{label}: must not establish succeeded: {section:?}"
        );
        assert_eq!(
            section.reported.terminal,
            ReportedOutcomeTerminal::NotInterpreted,
            "{label}"
        );
        assert_eq!(seqs(section.reported.unread.as_deref()), vec![2], "{label}");
        assert_eq!(
            section.assessment.reason.as_deref(),
            Some("records_not_interpreted"),
            "{label}"
        );
    }

    // Positive witness: shipped parley-vous.end@2.0.0 with matching event and Validated state.
    let end_v2 = synthetic(
        2,
        "end",
        json!({
            "event": "end",
            "t": T0 + 2,
            "seq": 2,
            "run": RUN,
            "status": 0,
            "receipt": "/work/.parley-vous/receipts/r.jsonl",
            "redacted": false,
            "producer": {"tool": "count", "v": "0.1.0", "hostname": "localhost"},
            "_schema": {"id": "parley-vous.end", "version": "2.0.0"}
        }),
        validated("parley-vous.end", "2.0.0"),
    );
    let ok = run_section(RUN, &[&end_v2], Some(Outcome::Succeeded), None).unwrap();
    assert_eq!(ok.reported.terminal, ReportedOutcomeTerminal::End);
    assert_eq!(ok.reported.code, Some(0));
    assert_eq!(ok.assessment.status, OutcomeAssessmentStatus::Succeeded);
}

fn unvalidated_variants() -> [Validation; 2] {
    [
        Validation::Unvalidated {
            schema: None,
            why: UnvalidatedWhy::NoSchemaRef,
        },
        Validation::Unvalidated {
            schema: Some(SchemaRef {
                id: "parley-vous.end".to_owned(),
                version: "1.0.0".to_owned(),
            }),
            why: UnvalidatedWhy::ToolOwned,
        },
    ]
}

fn end_payload(seq: u64, version: &str) -> Value {
    json!({
        "event": "end",
        "t": T0 + seq,
        "seq": seq,
        "run": RUN,
        "status": 0,
        "receipt": "/p",
        "redacted": false,
        "producer": {"tool": "t", "v": "0.1.0", "hostname": "localhost"},
        "_schema": {"id": "parley-vous.end", "version": version}
    })
}

/// Oracle: RFC 0001 Table 3b-i — `Validation::Unvalidated` terminal records (`end`,
/// `startup.failed`) are never classified as `RecordState::Usable` (distinct from
/// `Validation::Validated`).
#[test]
fn unvalidated_terminals_are_never_classified_as_usable() {
    for unvalidated in unvalidated_variants() {
        let end_rec = synthetic(2, "end", end_payload(2, "1.0.0"), unvalidated.clone());
        let s_end = run_section(RUN, &[&end_rec], Some(Outcome::Succeeded), None).unwrap();
        assert_eq!(
            s_end.reported.terminal,
            ReportedOutcomeTerminal::NotInterpreted
        );
        assert_eq!(seqs(s_end.reported.unread.as_deref()), vec![2]);
        assert_eq!(
            s_end.assessment.status,
            OutcomeAssessmentStatus::NotEstablished
        );
        assert_eq!(
            s_end.assessment.reason.as_deref(),
            Some("records_not_interpreted")
        );

        let sf_rec = synthetic(
            1,
            "startup.failed",
            json!({
                "event": "startup.failed",
                "t": T0 + 1,
                "seq": 1,
                "run": RUN,
                "code": "startup.boom",
                "problem": "boom",
                "producer": {"tool": "t", "v": "0.1.0", "hostname": "localhost"},
                "_schema": {"id": "parley-vous.startup.failed", "version": "1.0.0"}
            }),
            unvalidated,
        );
        let s_sf = run_section(RUN, &[&sf_rec], Some(Outcome::Failed), None).unwrap();
        assert_eq!(
            s_sf.reported.terminal,
            ReportedOutcomeTerminal::NotInterpreted
        );
        assert_eq!(seqs(s_sf.reported.unread.as_deref()), vec![1]);
        assert_eq!(
            s_sf.assessment.status,
            OutcomeAssessmentStatus::NotEstablished
        );
        assert_eq!(
            s_sf.assessment.reason.as_deref(),
            Some("records_not_interpreted")
        );
    }
}

/// Oracle: RFC 0001 Table 3b-i & Table 3b-iii row 5 — a `Validation::Unvalidated` error record
/// beside a validated `end(0)` is treated as an unread error (`records_not_interpreted`), never
/// as a usable error (`records_conflict`).
#[test]
fn unvalidated_error_beside_validated_end_is_unread_error() {
    for unvalidated in unvalidated_variants() {
        let err_rec = synthetic(
            1,
            "error",
            json!({
                "event": "error",
                "t": T0 + 1,
                "seq": 1,
                "run": RUN,
                "code": "x.y",
                "problem": "failed",
                "producer": {"tool": "t", "v": "0.1.0", "hostname": "localhost"},
                "_schema": {"id": "parley-vous.error", "version": "1.0.0"}
            }),
            unvalidated,
        );
        let valid_end = synthetic(
            2,
            "end",
            end_payload(2, "1.0.0"),
            validated("parley-vous.end", "1.0.0"),
        );
        let s_err = run_section(RUN, &[&err_rec, &valid_end], Some(Outcome::Failed), None).unwrap();
        assert_eq!(s_err.reported.terminal, ReportedOutcomeTerminal::End);
        assert_eq!(s_err.reported.code, Some(0));
        assert_eq!(
            s_err.assessment.status,
            OutcomeAssessmentStatus::NotEstablished
        );
        assert_eq!(
            s_err.assessment.reason.as_deref(),
            Some("records_not_interpreted")
        );
        assert_eq!(seqs(s_err.assessment.support.as_deref()), vec![1]);
    }
}

/// Oracle: RFC 0001 Table 3b-i & OG-59 — an unshipped future version (e.g. `9.9.9`) must remain
/// `NotInterpreted` (`unread`), never silently dropped as `NoneInWindow` and never promoted to
/// `Usable` even under a synthetic `Validation::Validated` wrapper.
#[test]
fn unshipped_outcome_version_remains_not_interpreted_and_cannot_become_usable() {
    let future_end = json!({
        "event": "end",
        "t": T0 + 2,
        "seq": 2,
        "run": RUN,
        "status": 0,
        "receipt": "/work/.parley-vous/receipts/r.jsonl",
        "redacted": false,
        "producer": {"tool": "count", "v": "0.1.0", "hostname": "localhost"},
        "_schema": {"id": "parley-vous.end", "version": "9.9.9"}
    });

    // End-to-end through `query_receipts_authorized`: `parley-vous.end@9.9.9` is Partial ->
    // `reported.terminal == not_interpreted`, `unread` carries seq 2, `validation.unvalidated == 1`.
    let mut w = World::new();
    w.receipt(RUN, &[head(RUN, 1, T0), future_end.clone()]);
    let answer = w.answer(&request("everything", PAST));
    assert_eq!(answer.digest.validation.unvalidated, 1);
    let section = answer
        .digest
        .runs
        .as_deref()
        .unwrap()
        .iter()
        .find(|s| s.run == RUN)
        .unwrap();
    assert_eq!(
        section.reported.terminal,
        ReportedOutcomeTerminal::NotInterpreted
    );
    assert_eq!(seqs(section.reported.unread.as_deref()), vec![2]);
    assert_eq!(
        section.assessment.status,
        OutcomeAssessmentStatus::NotEstablished
    );
    assert_eq!(
        section.assessment.reason.as_deref(),
        Some("records_not_interpreted")
    );

    // Even if a caller passes a synthetic `Validation::Validated` for an unshipped version,
    // `record_state` must not classify it as `Usable`.
    let synthetic_future = synthetic(2, "end", future_end, validated("parley-vous.end", "9.9.9"));
    let s = run_section(RUN, &[&synthetic_future], Some(Outcome::Succeeded), None).unwrap();
    assert_eq!(s.reported.terminal, ReportedOutcomeTerminal::NotInterpreted);
    assert_eq!(seqs(s.reported.unread.as_deref()), vec![2]);
    assert_eq!(s.assessment.status, OutcomeAssessmentStatus::NotEstablished);
    assert_eq!(
        s.assessment.reason.as_deref(),
        Some("records_not_interpreted")
    );
}

/// Oracle: RFC 0001 Table 3b-i & Table 3b-iii row 5 — a malformed record advertising
/// `parley-vous.error` beside a valid `end(0)` must NOT be dropped as absent; it prevents
/// `assessment: succeeded` and yields `not_established / records_not_interpreted`.
#[test]
fn malformed_error_beside_valid_end_prevents_succeeded() {
    let cases = [
        (
            "wrong event with shipped version 1.0.0 (Validation::Invalid -> Unusable unread error)",
            json!({
                "event": "result",
                "t": T0 + 2,
                "seq": 2,
                "run": RUN,
                "code": "x.y",
                "problem": "failed",
                "producer": {"tool": "count", "v": "0.1.0", "hostname": "localhost"},
                "_schema": {"id": "parley-vous.error", "version": "1.0.0"}
            }),
        ),
        (
            "wrong event with missing _schema.version (Validation::Unvalidated -> NotInterpreted unread error)",
            json!({
                "event": "result",
                "t": T0 + 2,
                "seq": 2,
                "run": RUN,
                "code": "x.y",
                "problem": "failed",
                "producer": {"tool": "count", "v": "0.1.0", "hostname": "localhost"},
                "_schema": {"id": "parley-vous.error"}
            }),
        ),
    ];

    for (label, malformed_error) in cases {
        let mut w = World::new();
        w.receipt(
            RUN,
            &[head(RUN, 1, T0), malformed_error, end(RUN, 3, T0 + 3, 0)],
        );
        let answer = w.answer(&request("everything", PAST));
        let section = answer
            .digest
            .runs
            .as_deref()
            .unwrap()
            .iter()
            .find(|s| s.run == RUN)
            .unwrap();
        assert_eq!(
            section.reported.terminal,
            ReportedOutcomeTerminal::End,
            "{label}"
        );
        assert_eq!(section.reported.code, Some(0), "{label}");
        assert_eq!(
            section.assessment.status,
            OutcomeAssessmentStatus::NotEstablished,
            "{label}: malformed error must prevent succeeded: {section:?}"
        );
        assert_eq!(
            section.assessment.reason.as_deref(),
            Some("records_not_interpreted"),
            "{label}"
        );
        assert_eq!(
            seqs(section.assessment.support.as_deref()),
            vec![2],
            "{label}"
        );
    }
}

/// Oracle: RFC 0001 Table 3b-i, 3b-ii, 3b-iii — a malformed terminal record advertising
/// `parley-vous.end` beside a valid `end(0)` must NOT be dropped as absent; it prevents
/// `assessment: succeeded`.
#[test]
fn malformed_terminal_beside_valid_end_prevents_succeeded() {
    // End-to-end (a): wrong event with shipped version 2.0.0 -> Validation::Invalid ->
    // Recognized unusable terminal beside usable end(0) -> Conflicting / records_conflict.
    let malformed_v2 = json!({
        "event": "result",
        "t": T0 + 2,
        "seq": 2,
        "run": RUN,
        "status": 0,
        "receipt": "/work/.parley-vous/receipts/r.jsonl",
        "redacted": false,
        "producer": {"tool": "count", "v": "0.1.0", "hostname": "localhost"},
        "_schema": {"id": "parley-vous.end", "version": "2.0.0"}
    });
    let mut w1 = World::new();
    w1.receipt(
        RUN,
        &[
            head(RUN, 1, T0),
            malformed_v2.clone(),
            end(RUN, 3, T0 + 3, 0),
        ],
    );
    let a1 = w1.answer(&request("everything", PAST));
    let s1 = a1
        .digest
        .runs
        .as_deref()
        .unwrap()
        .iter()
        .find(|s| s.run == RUN)
        .unwrap();
    assert_eq!(s1.reported.terminal, ReportedOutcomeTerminal::Conflicting);
    assert_eq!(
        s1.assessment.status,
        OutcomeAssessmentStatus::NotEstablished
    );
    assert_eq!(s1.assessment.reason.as_deref(), Some("records_conflict"));
    assert_eq!(seqs(s1.assessment.support.as_deref()), vec![2, 3]);

    // End-to-end (b): wrong event with missing _schema.version -> Validation::Unvalidated ->
    // NotInterpreted terminal beside usable end(0) -> unread / records_not_interpreted.
    let malformed_no_ver = json!({
        "event": "result",
        "t": T0 + 2,
        "seq": 2,
        "run": RUN,
        "status": 0,
        "producer": {"tool": "count", "v": "0.1.0", "hostname": "localhost"},
        "_schema": {"id": "parley-vous.end"}
    });
    let mut w2 = World::new();
    w2.receipt(
        RUN,
        &[head(RUN, 1, T0), malformed_no_ver, end(RUN, 3, T0 + 3, 0)],
    );
    let a2 = w2.answer(&request("everything", PAST));
    let s2 = a2
        .digest
        .runs
        .as_deref()
        .unwrap()
        .iter()
        .find(|s| s.run == RUN)
        .unwrap();
    assert_eq!(s2.reported.terminal, ReportedOutcomeTerminal::End);
    assert_eq!(seqs(s2.reported.unread.as_deref()), vec![2]);
    assert_eq!(
        s2.assessment.status,
        OutcomeAssessmentStatus::NotEstablished
    );
    assert_eq!(
        s2.assessment.reason.as_deref(),
        Some("records_not_interpreted")
    );

    // Direct `run_section` (c): even if synthetically marked Validated, wrong event on
    // parley-vous.end@2.0.0 beside valid end(0) yields NotInterpreted / records_not_interpreted.
    let synth_malformed = synthetic(
        2,
        "result",
        malformed_v2,
        validated("parley-vous.end", "2.0.0"),
    );
    let valid_end = synthetic(
        3,
        "end",
        end_payload(3, "1.0.0"),
        validated("parley-vous.end", "1.0.0"),
    );
    let s3 = run_section(
        RUN,
        &[&synth_malformed, &valid_end],
        Some(Outcome::Succeeded),
        None,
    )
    .unwrap();
    assert_eq!(s3.reported.terminal, ReportedOutcomeTerminal::End);
    assert_eq!(seqs(s3.reported.unread.as_deref()), vec![2]);
    assert_eq!(
        s3.assessment.status,
        OutcomeAssessmentStatus::NotEstablished
    );
    assert_eq!(
        s3.assessment.reason.as_deref(),
        Some("records_not_interpreted")
    );
}

/// Oracle: RFC 0001 Table 2 ("A lens is written only by a read that validates: a read with
/// validation switched off writes no lens") — `query_receipts_authorized` with
/// `QueryOptions::validate == false` must not emit a `parley-vous.lens` (and must never emit one
/// claiming `validation.unvalidated: 0`).
#[test]
fn recorded_read_with_validate_false_emits_no_lens() {
    let mut w = World::new();
    let run = run_id(1);
    dated(&mut w, &run, T0);

    let opts = QueryOptions {
        validate: false,
        ..QueryOptions::default()
    };
    let result = query_receipts_authorized(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.random,
        &mut w.streams,
        &request("everything", PAST),
        &opts,
        &AuthoritySelection::local_user(),
        &local_user_host(),
        &SourceSelection::builtin_discovery(),
    )
    .unwrap();

    assert!(
        matches!(result, Err(QueryError::ValidationRequired)),
        "validate: false read must refuse with QueryError::ValidationRequired: {result:?}"
    );
    let stdout_lines = w.stream_lines(StreamName::Stdout);
    assert!(
        !stdout_lines.iter().any(|l| l.contains("parley-vous.lens")),
        "validate: false read must not write any parley-vous.lens to stdout: {stdout_lines:?}"
    );
    // No receipt on disk may contain a `parley-vous.lens` record either.
    let load = w.load();
    let lens_records: Vec<_> = load
        .bundles
        .iter()
        .flat_map(|b| b.records.iter())
        .filter(|r| r.is_protocol("lens"))
        .collect();
    assert!(
        lens_records.is_empty(),
        "validate: false read must not write any parley-vous.lens to receipts: {lens_records:?}"
    );
}

/// Oracle: RFC 0001 Table 2 — `Bridge::read` with `load.validate: false` must refuse to emit a
/// `parley-vous.lens` and return outcome `read.validation_required` with no `answer`.
#[test]
fn bridge_read_with_validate_false_emits_no_lens() {
    let mut w = World::new();
    let run = run_id(1);
    dated(&mut w, &run, T0);

    let req = json!({
        "query": {
            "event": "query",
            "asker": {"tool": "agent"},
            "view": "everything",
            "window": {"axis": "writer_t", "from": 0, "to": T0 + DAY},
            "_schema": {"id": "parley-vous.query", "version": "2.0.0"}
        },
        "load": {
            "validate": false
        },
        "authority": {
            "selection": {"kind": "named", "id": "local-user", "version": "1.0.0"},
            "host": {"kind": "established", "allowBuiltinDiscovery": true},
            "sources": {"builtinDiscovery": true}
        }
    });
    let mut host = Host {
        fs: &mut w.fs,
        env: &w.env,
        clock: &mut w.clock,
        randomness: &mut w.random,
        streams: &mut w.streams,
    };
    let reply_bytes = Bridge::read(&mut host, req.to_string().as_bytes());
    let reply: Value = serde_json::from_slice(&reply_bytes).unwrap();
    assert_eq!(
        reply["outcome"]["code"].as_str(),
        Some("read.validation_required"),
        "expected read.validation_required, got: {reply}"
    );
    assert!(
        reply.get("answer").is_none() || reply["answer"].is_null(),
        "validate: false bridge read must not return an answer lens: {reply}"
    );
    let stdout_lines = w.stream_lines(StreamName::Stdout);
    assert!(
        !stdout_lines.iter().any(|l| l.contains("parley-vous.lens")),
        "validate: false bridge read must not write any parley-vous.lens to stdout: {stdout_lines:?}"
    );
}
