//! The generated message types (`parley_vous_core::messages`, flyingrobots/parley-vous#123):
//! real Parley-vous lines each parse into their type and serialise back to the same JSON value, a
//! free JSON value keeps a number a double cannot hold, and the integer fields' limits are pinned.
//!
//! The lines come from this repository's writer (`tests/fixtures/writer/`, see its README), from the
//! doctor's conforming fixtures, and from the complete examples (`json` and `jsonl` fences) of the
//! specification and of the pages that quote lines the writer and the reader produce. The
//! checker (`bun run check`) validates those examples against the schemas the types are
//! generated from.

#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly, and the helpers it shares are not themselves tests"
)]

use parley_vous_core::messages::{
    CacheHit, Command, End, Error, HistoryTransform, Lens, MessageSchema, Page, ReadQuery,
    ReceiptHead, ReceiptInputs, ReceiptStep, Redaction, RunBootstrap, Sidecar, StartupFailed,
    Warning,
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

const WRITER_FILES: [(&str, &str); 5] = [
    (
        "files.stdout",
        include_str!("fixtures/writer/files.stdout.jsonl"),
    ),
    (
        "files.receipt",
        include_str!("fixtures/writer/files.receipt.jsonl"),
    ),
    (
        "startup-failed",
        include_str!("fixtures/writer/startup-failed.jsonl"),
    ),
    ("schema", include_str!("fixtures/writer/schema.jsonl")),
    ("help", include_str!("fixtures/writer/help.jsonl")),
];
const DOCTOR_FILES: [(&str, &str); 5] = [
    (
        "doctor receipt",
        include_str!("../../../scripts/fixtures/doctor/conforming/receipt.jsonl"),
    ),
    (
        "doctor stdout",
        include_str!("../../../scripts/fixtures/doctor/conforming/stdout.jsonl"),
    ),
    (
        "doctor stderr",
        include_str!("../../../scripts/fixtures/doctor/conforming/stderr.jsonl"),
    ),
    (
        "doctor startup stdout",
        include_str!("../../../scripts/fixtures/doctor/startup-failed/stdout.jsonl"),
    ),
    (
        "doctor startup stderr",
        include_str!("../../../scripts/fixtures/doctor/startup-failed/stderr.jsonl"),
    ),
];
const DOCUMENTS: [(&str, &str); 4] = [
    ("spec", include_str!("../../../spec/parley-vous-v0.3.md")),
    (
        "reader page",
        include_str!("../../../docs/topics/reader/README.md"),
    ),
    (
        "writer page",
        include_str!("../../../docs/topics/parley-emit/README.md"),
    ),
    (
        "package README",
        include_str!("../../../packages/parley-vous/README.md"),
    ),
];

/// Parses `line` into `T`, serialises it back, and requires the same JSON value.
fn round_trip<T: DeserializeOwned + Serialize>(line: &str) -> T {
    let parsed: T = serde_json::from_str(line).unwrap_or_else(|e| panic!("{e}: {line}"));
    let back = serde_json::to_value(&parsed).expect("serialises");
    let original: Value = serde_json::from_str(line).expect("json");
    assert_eq!(back, original, "{line}");
    parsed
}

/// Round-trips `line` through the type its `_schema.id` names; false for a message that is not
/// Parley-vous's (a tool's own `count.result`). A Parley-vous id with no type here is a failure.
fn typed(line: &str) -> Option<&'static str> {
    let value: Value = serde_json::from_str(line).expect("json");
    let id = value.get("_schema")?.get("id")?.as_str()?.to_owned();
    macro_rules! by_id {
        ($($ty:ty),* $(,)?) => {
            $(if id == <$ty>::SCHEMA_ID { round_trip::<$ty>(line); return Some(<$ty>::SCHEMA_ID); })*
        };
    }
    by_id!(
        CacheHit,
        Command,
        End,
        Error,
        HistoryTransform,
        Lens,
        MessageSchema,
        Page,
        ReadQuery,
        ReceiptHead,
        ReceiptInputs,
        ReceiptStep,
        Redaction,
        RunBootstrap,
        Sidecar,
        StartupFailed,
        Warning
    );
    assert!(
        !id.starts_with("parley-vous."),
        "{id} has no generated type: {line}"
    );
    None
}

/// The complete examples of a Markdown page: a `json` fence is one document, a `jsonl` fence one
/// per line. A fence with a label after `json` (an incomplete example) is not one.
fn examples(markdown: &str) -> Vec<String> {
    let (mut out, mut open, mut block) = (Vec::new(), None::<&str>, String::new());
    for line in markdown.lines() {
        match (open, line.strip_prefix("```")) {
            (None, Some(info)) if info == "json" || info == "jsonl" => {
                open = Some(if info == "json" { "json" } else { "jsonl" });
                block.clear();
            }
            (None, _) => {}
            (Some(kind), Some("")) => {
                if kind == "json" {
                    out.push(block.clone());
                } else {
                    out.extend(block.lines().map(str::to_owned));
                }
                open = None;
            }
            (Some(_), _) => {
                block.push_str(line);
                block.push('\n');
            }
        }
    }
    out
}

fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|l| !l.trim().is_empty())
}

#[test]
fn every_line_the_writer_wrote_round_trips_to_the_same_json_value() {
    let mut typed_lines = 0;
    for (name, text) in WRITER_FILES.iter().chain(&DOCTOR_FILES) {
        for line in lines(text) {
            if typed(line).is_some() {
                typed_lines += 1;
            } else {
                // A tool's own message (`count.result`, `theme-book.count`): no generated type.
                assert!(
                    line.contains(r#""event":"result""#),
                    "{name}: an untyped line: {line}"
                );
            }
        }
    }
    assert_eq!(
        typed_lines, 39,
        "the fixtures hold 39 lines with a generated type"
    );
}

#[test]
fn every_complete_example_of_the_spec_and_the_pages_round_trips() {
    let mut seen = 0;
    for (name, text) in DOCUMENTS {
        for doc in examples(text) {
            let Ok(value) = serde_json::from_str::<Value>(&doc) else {
                panic!("{name}: a complete example that is not JSON: {doc}");
            };
            if value.get("_schema").is_none() {
                continue; // a schema document or a configuration, not a message
            }
            if typed(&doc).is_some() {
                seen += 1;
            }
        }
    }
    assert!(seen >= 10, "only {seen} examples were typed");
}

#[test]
fn every_message_type_is_met_in_a_real_line_or_an_example() {
    let mut met = std::collections::BTreeSet::new();
    let mut all: Vec<String> = Vec::new();
    for (_, text) in WRITER_FILES.iter().chain(&DOCTOR_FILES) {
        all.extend(lines(text).map(str::to_owned));
    }
    for (_, text) in DOCUMENTS {
        all.extend(examples(text));
    }
    for line in &all {
        if let Some(id) = typed(line) {
            met.insert(id);
        }
    }
    let expected = [
        CacheHit::SCHEMA_ID,
        Command::SCHEMA_ID,
        End::SCHEMA_ID,
        Error::SCHEMA_ID,
        HistoryTransform::SCHEMA_ID,
        Lens::SCHEMA_ID,
        MessageSchema::SCHEMA_ID,
        Page::SCHEMA_ID,
        ReadQuery::SCHEMA_ID,
        ReceiptHead::SCHEMA_ID,
        ReceiptInputs::SCHEMA_ID,
        ReceiptStep::SCHEMA_ID,
        Redaction::SCHEMA_ID,
        RunBootstrap::SCHEMA_ID,
        Sidecar::SCHEMA_ID,
        StartupFailed::SCHEMA_ID,
        Warning::SCHEMA_ID,
    ];
    let missing: Vec<_> = expected.iter().filter(|id| !met.contains(**id)).collect();
    assert!(
        missing.is_empty(),
        "no line or example exercises {missing:?}"
    );
}

#[test]
fn a_field_the_type_does_not_name_survives_the_round_trip() {
    let mut line: Value =
        serde_json::from_str(lines(WRITER_FILES[0].1).last().expect("an end line")).expect("json");
    line["tool_field"] = serde_json::json!({"kept": [1, 2]});
    let end: End = serde_json::from_value(line.clone()).expect("parses");
    assert_eq!(serde_json::to_value(&end).expect("serialises"), line);
}

// Numbers. The spec states numbers by mathematical value (rule (A), conformance/numbers). A free
// JSON value (`Value`, an `extra` map, a message's `schema` document) holds a number as it was
// written, so a value a double cannot hold is kept whole.

fn error_line(extra: &str) -> String {
    format!(
        r#"{{"event":"error","t":1,"seq":3,"run":"r","code":"x.y","problem":"p",{extra},"_schema":{{"id":"parley-vous.error","version":"1.0.0"}}}}"#
    )
}

#[test]
fn a_free_value_keeps_a_number_a_double_cannot_hold() {
    let numbers = [
        "9007199254740993",     // 2^53 + 1
        "18446744073709551615", // 2^64 - 1
        "-9223372036854775809", // below i64::MIN
        "12345678901234567890123456789",
        "0.10000000000000001", // a double rounds this to 0.1
        "1.50",                // trailing zero
    ];
    for n in numbers {
        let line = error_line(&format!(
            r#""measured":{n},"limit":[{n},{{"a":{n}}}],"extra_field":{n}"#
        ));
        let parsed: Error = round_trip(&line);
        let text = serde_json::to_string(&parsed).expect("serialises");
        assert_eq!(
            text.matches(n).count(),
            4,
            "{n} was not written back as written: {text}"
        );
    }
}

#[test]
fn a_number_beyond_a_double_s_range_keeps_its_value() {
    // The exponent is written back as `e+400`: the same value, a different spelling.
    let line = error_line(r#""measured":1e400,"limit":1E-400,"extra_field":1e400"#);
    let parsed: Error = serde_json::from_str(&line).expect("parses");
    let text = serde_json::to_string(&parsed).expect("serialises");
    assert!(
        text.contains(r#""measured":1e+400"#) && text.contains(r#""limit":1e-400"#),
        "{text}"
    );
    assert!(text.contains(r#""extra_field":1e+400"#), "{text}");
    let again: Error = serde_json::from_str(&text).expect("parses");
    assert_eq!(again, parsed, "the written text states the same values");
}

#[test]
fn a_null_in_an_optional_free_value_is_kept_and_an_absent_one_stays_absent() {
    let parsed: Error = round_trip(&error_line(r#""measured":null"#));
    assert_eq!(parsed.measured, Some(Value::Null));
    let absent: Error = round_trip(&error_line(r#""retryable":true"#));
    assert_eq!(absent.measured, None);
}

#[test]
fn a_schema_document_a_message_carries_keeps_its_numbers() {
    let line = r#"{"event":"schema","t":1,"seq":3,"run":"r","id":"count.result","version":"1.0.0","schema":{"type":"object","maximum":18446744073709551615,"multipleOf":0.10000000000000001},"_schema":{"id":"parley-vous.schema","version":"1.0.0"}}"#;
    let parsed: MessageSchema = round_trip(line);
    let text = serde_json::to_string(&parsed).expect("serialises");
    assert!(
        text.contains("18446744073709551615") && text.contains("0.10000000000000001"),
        "{text}"
    );
}

// The integer fields are `i64`. The schemas bound them below (`minimum`), and above only `status`
// (255); the schema allows an integer of any size, and spelt `1.0` or `1e2`. The type holds less.
// These tests pin what it holds, so a change in the generator or the schemas shows here. The
// differences are findings for the generator and the spec, not patched here.

fn end_line(t: &str, status: &str) -> String {
    format!(
        r#"{{"event":"end","t":{t},"seq":4,"run":"r","status":{status},"receipt":"p","redacted":false,"_schema":{{"id":"parley-vous.end","version":"1.0.0"}}}}"#
    )
}

#[test]
fn an_integer_field_holds_what_the_schema_allows_up_to_i64_max() {
    for (t, want) in [
        ("0", 0),
        ("1795352899887", 1_795_352_899_887),
        ("9223372036854775807", i64::MAX),
    ] {
        let end: End = round_trip(&end_line(t, "255"));
        assert_eq!((end.t, end.status), (want, 255));
    }
}

#[test]
fn an_integer_the_schema_allows_but_i64_cannot_hold_is_refused() {
    // `t` has `minimum: 0` and no maximum, so 2^63 is a valid timestamp to the schema.
    for t in [
        "9223372036854775808",
        "18446744073709551615",
        "100000000000000000000",
    ] {
        assert!(
            serde_json::from_str::<End>(&end_line(t, "0")).is_err(),
            "{t}"
        );
    }
    // 2020-12 `integer` accepts any number with no fractional part; the type reads digits only.
    for t in ["1.0", "1e2", "5E0"] {
        assert!(
            serde_json::from_str::<End>(&end_line(t, "0")).is_err(),
            "{t}"
        );
    }
}

#[test]
fn the_type_does_not_enforce_a_schema_bound() {
    // `minimum: 0` on `t` and `maximum: 255` on `status` are the schema's; validating is the
    // reader's separate step, and the type reads what fits an i64.
    let end: End = round_trip(&end_line("-1", "256"));
    assert_eq!((end.t, end.status), (-1, 256));
}
