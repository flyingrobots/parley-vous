//! Reader-side legal-combinations checks for `parley-vous.lens` (issue #566, OG-46).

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
        let case: Value = match serde_json::from_str(raw) {
            Ok(v) => v,
            Err(e) => {
                failures.push(format!("{name}: invalid fixture JSON: {e}"));
                continue;
            }
        };
        let Some(id) = case.get("id").and_then(Value::as_str) else {
            failures.push(format!("{name}: missing fixture id"));
            continue;
        };
        let Some(expect) = case.get("expect").and_then(Value::as_str) else {
            failures.push(format!("{name}/{id}: missing fixture expect"));
            continue;
        };
        let Some(line) = case.get("line") else {
            failures.push(format!("{name}/{id}: missing fixture line"));
            continue;
        };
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
