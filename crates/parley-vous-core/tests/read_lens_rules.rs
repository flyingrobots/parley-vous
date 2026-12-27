//! Reader-side legal-combinations checks for `parley-vous.lens` (issue #566, OG-46).

#![allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

use parley_vous_core::read::{Validation, Validator};
use serde_json::Value;

const OG09_LINES: &str = include_str!("../../../conformance/og/OG-09/validation-lines.jsonl");
const OG46_LINES: &str = include_str!("../../../conformance/og/OG-46/validation-lines.jsonl");

fn check_corpus(name: &str, text: &str) {
    let validator = Validator::shipped();
    let mut failures = Vec::new();
    for raw in text.lines() {
        if raw.trim().is_empty() {
            continue;
        }
        let case: Value = serde_json::from_str(raw).expect("valid fixture JSON");
        let id = case["id"].as_str().expect("fixture id");
        let expect = case["expect"].as_str().expect("fixture expect");
        let line = &case["line"];
        let verdict = validator.validate(line);
        match (expect, &verdict) {
            ("valid", Validation::Validated { .. })
            | ("invalid" | "invalid_reader_check", Validation::Invalid { .. }) => {}
            _ => failures.push(format!("{name}/{id}: expected {expect}, got {verdict:?}")),
        }
    }
    assert!(
        failures.is_empty(),
        "corpus check failed ({} cases):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn og09_validation_lines_match_reader_verdicts() {
    check_corpus("OG-09", OG09_LINES);
}

#[test]
fn og46_validation_lines_match_reader_verdicts() {
    check_corpus("OG-46", OG46_LINES);
}
