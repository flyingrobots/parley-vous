//! The integer spelling vectors, `conformance/integers/cases.jsonl` (spec §1.5), read through
//! `messages::from_line` in a real `end` line.
//!
//! The core's types hold an integer as an `i64` and check no bound (`messages_limits.rs`), so a
//! case that is invalid only because it is out of the field's range is read here. What the types
//! must do is accept every valid case with its exact value, and refuse every case whose spelling
//! is wrong (a fraction, an exponent, `-0`, a leading zero, a sign, a text beyond `i64`). The cases
//! read although invalid are pinned by name below, so the core's range rules know what they own.

#![allow(clippy::expect_used, clippy::panic, reason = "test code fails loudly")]

use parley_vous_core::messages::{End, from_line};
use serde_json::Value;

/// Invalid cases the type reads: the spelling is right and the integer fits an `i64`, so only the
/// field's `minimum` or `maximum` refuses them, which `from_line` does not check.
const READ_THOUGH_OUT_OF_RANGE: &[&str] = &[
    "two-to-the-53",
    "two-to-the-53-plus-1",
    "two-to-the-63-minus-1",
    "minus-one-below-the-minimum",
    "sixteen-digits-above-the-maximum",
    "status-over",
    "status-two-to-the-53-minus-1",
    "status-negative",
];

fn cases() -> Vec<Value> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../conformance/integers/cases.jsonl"
    );
    std::fs::read_to_string(path)
        .expect("the vectors file")
        .lines()
        .map(|l| serde_json::from_str(l).expect("a case"))
        .collect()
}

fn line(field: &str, text: &str) -> String {
    let (t, status) = if field == "end.t" {
        (text, "0")
    } else {
        ("1", text)
    };
    format!(
        r#"{{"event":"end","t":{t},"seq":4,"run":"r","status":{status},"receipt":"/p","redacted":false,"_schema":{{"id":"parley-vous.end","version":"1.0.0"}}}}"#
    )
}

fn spelt_as_the_spec_says(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let plain = !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
        && (digits == "0" || !digits.starts_with('0'));
    plain && text != "-0"
}

#[test]
fn every_vector_is_read_or_refused_as_the_spec_says() {
    let cases = cases();
    assert!(cases.len() >= 40);
    let mut read_though_invalid = Vec::new();
    for case in &cases {
        let s = |k: &str| case[k].as_str().expect(k);
        let (name, field, text) = (s("name"), s("field"), s("text"));
        let valid = case["valid"].as_bool().expect("valid");
        let read: Result<End, _> = from_line(&line(field, text));
        if valid {
            let end = read.unwrap_or_else(|e| panic!("{name}: {e:?}"));
            let got = if field == "end.t" {
                i128::from(end.t)
            } else {
                i128::from(end.status)
            };
            assert_eq!(got.to_string(), s("value"), "{name}");
        } else if read.is_ok() {
            read_though_invalid.push(name.to_owned());
            assert!(
                spelt_as_the_spec_says(text),
                "{name}: a wrongly spelt integer was read"
            );
        }
    }
    let mut want: Vec<String> = READ_THOUGH_OUT_OF_RANGE
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    want.sort();
    read_though_invalid.sort();
    assert_eq!(read_though_invalid, want);
}
