//! The generated bridge payload types (`parley_vous_core::bridge`, flyingrobots/parley-vous#330):
//! an embedded protocol message is a JSON object the payload carries as it is (owner decision of
//! 2026-12-04, ADR 0001 Decision 2 and Table 7). Read through `from_line`, the one entry point the
//! core reads JSON text with, and written back, the message keeps its fields, the exact text of
//! its numbers, an omitted member apart from a `null` one, and its `_schema` pair; what the entry
//! point refuses in a line it refuses inside a message too, and nothing is refused for what the
//! message holds.
//!
//! The expected value is read by `common`, a JSON reader that shares no code with `serde_json`.

#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly"
)]

mod common;

use common::canon;
use parley_vous_core::bridge::{EmitOutcome, EmitRequest, ReadAnswer, Route};
use parley_vous_core::messages::{LineError, from_line};

/// A tool's record no double states exactly and no schema here describes: a wide integer, a
/// decimal of 40 digits, a number past the double range, a fraction with a trailing zero, a
/// `null` member, a nested object and array, and a `_schema` pair the core ships no schema for.
/// Spellings are lowercase and need no respelling, so the canonical texts compare them exactly.
const RECORD: &str = r#"{"event":"result","count":123456789012345678901234567890,"ratio":0.1000000000000000000000000000000000000001,"huge":1e400,"price":1.10,"note":null,"nested":{"list":[1,-0.5,"x",null,{"deep":true}]},"_schema":{"id":"count.result","version":"1.0.0"}}"#;

/// The member `name` of the JSON text `payload`, as text; the oracle then reads that text.
fn member(payload: &str, name: &str) -> String {
    let value: serde_json::Value = from_line(payload).expect("a payload the test wrote");
    let member = value
        .get(name)
        .unwrap_or_else(|| panic!("{name} missing from {payload}"));
    serde_json::to_string(member).expect("a value serde_json read")
}

#[test]
fn an_embedded_record_survives_a_round_trip_with_its_fields_numbers_nulls_and_schema_pair() {
    let text = format!(r#"{{"record":{RECORD},"route":"stdout"}}"#);
    let request: EmitRequest = from_line(&text).expect("a well-formed emit request");
    assert_eq!(request.route, Route::Stdout);
    let written = serde_json::to_string(&request).expect("the request writes");
    // Oracle: the record as the test wrote it, read by `common`, which keeps a number as its text.
    assert_eq!(
        canon(&member(&written, "record")).expect("the oracle reads the written record"),
        canon(RECORD).expect("the oracle reads the record")
    );
}

#[test]
fn an_omitted_member_and_a_null_member_stay_apart_inside_an_embedded_message() {
    let text = r#"{"outcome":{"code":"write.written"},"line":{"event":"result","t":1,"seq":2,"run":"r","note":null,"_schema":{"id":"count.result","version":"1.0.0"}}}"#;
    let outcome: EmitOutcome = from_line(text).expect("a well-formed emit outcome");
    let line = outcome.line.expect("the line is present");
    assert_eq!(line.get("note"), Some(&serde_json::Value::Null));
    assert_eq!(line.get("remedy"), None);
    assert_eq!(outcome.sidecar, None);
}

#[test]
fn a_null_where_the_payload_forbids_it_is_refused() {
    let text = r#"{"outcome":{"code":"write.written"},"line":null}"#;
    let refused = from_line::<EmitOutcome>(text);
    assert!(
        matches!(&refused, Err(LineError::Json(e)) if e.to_string().contains("`line`")),
        "{refused:?}"
    );
}

#[test]
fn a_repeated_member_inside_an_embedded_message_is_refused_as_in_a_line() {
    let text = r#"{"record":{"event":"result","n":1,"n":2,"_schema":{"id":"count.result","version":"1.0.0"}},"route":"stdout"}"#;
    let refused = from_line::<EmitRequest>(text);
    assert!(
        matches!(&refused, Err(LineError::DuplicateKey(k)) if k == "n"),
        "{refused:?}"
    );
}

#[test]
fn an_embedded_message_is_not_checked_against_any_schema_by_its_payload_type() {
    // A lens line its own schema refuses (no t, seq, run or any lens field, an unknown version):
    // the payload type takes it as the object it is, and the core's validation is what decides it.
    let text = r#"{"outcome":{"code":"read.answered"},"answer":{"event":"lens","_schema":{"id":"parley-vous.lens","version":"9.9.9"}}}"#;
    let answer: ReadAnswer = from_line(text).expect("the payload carries the message as it is");
    let message = answer.answer.expect("the answer is present");
    assert_eq!(
        canon(&serde_json::to_string(&message).expect("the message writes"))
            .expect("the oracle reads it"),
        canon(r#"{"event":"lens","_schema":{"id":"parley-vous.lens","version":"9.9.9"}}"#)
            .expect("the oracle reads it")
    );
}
