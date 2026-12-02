//! The line vectors, `conformance/lines/cases.jsonl` (spec §1.5), read through `messages::from_line`.
//!
//! Each case holds a whole line. The core reads an `end` line as `End` and an `error` line as
//! `Error`, and a case is valid when `from_line` returns a value. The core's types check no
//! bound and read a `null` in an optional field as absent (`messages/mod.rs`), so some cases the
//! spec calls invalid are read here. They are pinned by name below, as the range rules belong to
//! flyingrobots/parley-vous#223 and the null rule to wesley-parley-vous#19. A case the spec calls
//! valid that `from_line` refuses must never happen. With `PARLEY_VECTORS_REPORT` set, each case
//! run is appended to that file for `scripts/line-vectors.test.ts`.

#![allow(clippy::expect_used, clippy::panic, reason = "test code fails loudly")]

use parley_vous_core::messages::{End, Error, from_line};
use serde_json::Value;

/// Invalid cases the core reads: the spelling is right and the integer fits an `i64`, so only a
/// bound refuses them, or a null the types read as absent.
const READ_THOUGH_INVALID: &[&str] = &[
    "two-to-the-53",
    "two-to-the-53-plus-1",
    "two-to-the-63-minus-1",
    "minus-one-below-the-minimum",
    "sixteen-digits-above-the-maximum",
    "status-over",
    "status-two-to-the-53-minus-1",
    "status-negative",
    "seq-two-to-the-53",
    "seq-minus-one",
    "no-schema-t-two-to-the-53",
    "no-schema-seq-two-to-the-53",
    "null-in-an-optional-string",
    "null-in-an-optional-boolean",
];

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

/// The value of the case's `field`, as a decimal string, when `from_line` read the line.
fn read(line: &str, field: Option<&str>) -> Option<String> {
    let event: Value = serde_json::from_str(line).ok()?;
    match event.get("event").and_then(Value::as_str) {
        Some("end") => {
            let end: End = from_line(line).ok()?;
            Some(match field {
                Some("t") => end.t.to_string(),
                Some("status") => end.status.to_string(),
                Some("seq") => end.seq.to_string(),
                _ => String::new(),
            })
        }
        Some("error") => {
            let _: Error = from_line(line).ok()?;
            Some(String::new())
        }
        other => panic!("no type for {other:?}"),
    }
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
        // `from_line` refuses a line that is not JSON, which `read` reports as `None` too.
        let got = {
            let line = s("line");
            match serde_json::from_str::<Value>(line) {
                Err(_) => None,
                Ok(_) => read(line, case.get("field").and_then(Value::as_str)),
            }
        };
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
