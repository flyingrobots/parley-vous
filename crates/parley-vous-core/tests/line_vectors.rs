//! The line vectors, `conformance/lines/cases.jsonl` (spec §1.5), through the reader's own path:
//! `read::scan_line`, which applies rules 1 and 2 and the reader's limit, and then, for the pair
//! the core ships a type for, `messages::from_line` as `End` or `Error`, which stands in for the
//! schema validation of the reader's later pull request (flyingrobots/parley-vous#223).
//!
//! Each case holds a whole line. A case is accepted when the line is a record with no violation
//! and the type reads it, and its `value`, when it has one, is what the record states for `field`.
//! One gap remains, pinned by name below: a `null` in an optional field that the generated types
//! read as absent, which belongs to wesley-parley-vous#19 and to the schema validation that follows
//! it. A case the spec calls valid that is refused must never happen. With `PARLEY_VECTORS_REPORT`
//! set, each case run is appended to that file for `scripts/line-vectors.test.ts`.

#![allow(clippy::expect_used, clippy::panic, reason = "test code fails loudly")]

use parley_vous_core::messages::{End, Error, from_line};
use parley_vous_core::read::{LineOutcome, scan_line};
use serde_json::Value;

/// Invalid cases the core still reads: a `null` in an optional field, which the generated types
/// read as absent until wesley-parley-vous#19 lands (the schema validator then refuses it).
const READ_THOUGH_INVALID: &[&str] = &["null-in-an-optional-string", "null-in-an-optional-boolean"];

/// Invalid cases `scan_line` alone still reads as a clean record: a `null` where only the field's
/// type forbids it, which the reader has no type for until its schema validation (slice 4 of
/// flyingrobots/parley-vous#223). The generated types refuse the two required-field cases today; the
/// two optional-field cases are pinned above for wesley-parley-vous#19, which they also wait on.
/// The `null` in an integer field of a shipped pair is not here: the reader refuses it itself.
const SCAN_READS_THOUGH_INVALID: &[(&str, &str)] = &[
    (
        "null-in-a-required-boolean",
        "slice 4: needs the field's type",
    ),
    (
        "null-in-a-required-string",
        "slice 4: needs the field's type",
    ),
    (
        "null-in-an-optional-string",
        "slice 4 and wesley-parley-vous#19",
    ),
    (
        "null-in-an-optional-boolean",
        "slice 4 and wesley-parley-vous#19",
    ),
];

/// Whether `scan_line` alone accepts the line: a record with no violation.
fn scan_accepts(line: &str) -> bool {
    matches!(
        scan_line("/vectors.jsonl", 1, line.as_bytes()),
        LineOutcome::Record(r) if r.violations.is_empty()
    )
}

fn cases() -> Vec<Value> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../conformance/lines/cases.jsonl"
    );
    std::fs::read_to_string(path)
        .expect("the vectors file")
        .lines()
        .map(|l| serde_json::from_str(l).expect("a case"))
        .collect()
}

/// The value of the case's `field`, as a decimal string, when the line was accepted.
fn read(line: &str, field: Option<&str>) -> Option<String> {
    let LineOutcome::Record(record) = scan_line("/vectors.jsonl", 1, line.as_bytes()) else {
        return None;
    };
    if !record.violations.is_empty() {
        return None;
    }
    match record.value.get("event").and_then(Value::as_str) {
        Some("end") => {
            from_line::<End>(line).ok()?;
        }
        Some("error") => {
            from_line::<Error>(line).ok()?;
        }
        other => panic!("no type for {other:?}"),
    }
    Some(
        field
            .and_then(|f| record.value.get(f))
            .map_or_else(String::new, Value::to_string),
    )
}

#[test]
fn every_vector_is_read_or_refused_as_the_spec_says() {
    let cases = cases();
    assert!(cases.len() >= 90);
    let mut run = 0;
    let mut read_though_invalid = Vec::new();
    for case in &cases {
        let s = |k: &str| case[k].as_str().expect(k);
        let name = s("name");
        let valid = case["valid"].as_bool().expect("valid");
        let got = read(s("line"), case.get("field").and_then(Value::as_str));
        // The reader's own verdict, without the generated types behind it: rules 1 and 2 and the
        // limits are the reader's, so it must refuse every invalid case of them by itself, and
        // accept every valid case. Rule 3 is the reader's for an integer field only.
        let by_scan = scan_accepts(s("line"));
        match SCAN_READS_THOUGH_INVALID.iter().any(|(n, _)| *n == name) {
            true => assert!(
                !valid && by_scan,
                "{name} is pinned for the reader but is not read"
            ),
            false => assert_eq!(by_scan, valid, "{name}: the reader's own verdict"),
        }
        run += 1;
        if let Ok(report) = std::env::var("PARLEY_VECTORS_REPORT") {
            use std::io::Write;
            let pinned = !valid && got.is_some();
            let mut out = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(report)
                .expect("the report file");
            writeln!(out, "rust\t{name}\t{}\t{pinned}", got.is_some()).expect("the report");
        }
        if valid {
            let got = got.unwrap_or_else(|| panic!("{name}: a valid line was refused"));
            if let Some(value) = case.get("value").and_then(Value::as_str) {
                assert_eq!(got, value, "{name}");
            }
        } else if got.is_some() {
            read_though_invalid.push(name.to_owned());
        }
    }
    assert_eq!(run, cases.len(), "every case is run");
    let mut want: Vec<String> = READ_THOUGH_INVALID
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    want.sort();
    read_though_invalid.sort();
    assert_eq!(read_though_invalid, want);
}
