//! The numeric corpus (`conformance/numbers/cases.jsonl`) held against the core's renderer: every
//! case gives the exact text the corpus pins, and every unrepresentable case is refused with the
//! tokens it names.
//!
//! The corpus is data, never edited to fit an implementation (its README). The cases are read
//! with `serde_json`, which holds the corpus's own values (all strings) without loss; the texts
//! under test are read with `from_line`, the core's entry point, which keeps every number as it
//! was written, and handed to `write::render_value`, the renderer every line goes through.

#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::string_slice,
    reason = "test code fails loudly, and the helpers it shares are not themselves tests"
)]

use parley_vous_core::messages::from_line;
use parley_vous_core::write::number::unrepresentable_in;
use parley_vous_core::write::{Refusal, render_value};
use serde_json::Value;

const CORPUS: &str = include_str!("../../../conformance/numbers/cases.jsonl");

fn cases() -> Vec<Value> {
    CORPUS
        .lines()
        .map(|l| serde_json::from_str(l).expect("the corpus is JSON Lines"))
        .collect()
}

fn text<'a>(case: &'a Value, field: &str) -> &'a str {
    case[field].as_str().expect("a string field")
}

#[test]
fn the_corpus_is_the_fifty_cases_the_readme_counts() {
    let all = cases();
    assert_eq!(all.len(), 50);
    let exact = all.iter().filter(|c| text(c, "outcome") == "exact").count();
    assert_eq!((exact, all.len() - exact), (39, 11));
}

#[test]
fn every_exact_case_is_written_as_the_text_the_corpus_pins() {
    let mut checked = 0;
    for case in cases().iter().filter(|c| text(c, "outcome") == "exact") {
        let id = text(case, "id");
        let value: Value = from_line(text(case, "text")).expect(id);
        let written = render_value(&value).unwrap_or_else(|e| panic!("{id}: refused: {e}"));
        assert_eq!(written, text(case, "emit"), "{id}");
        checked += 1;
    }
    assert_eq!(checked, 39);
}

#[test]
fn every_unrepresentable_case_is_refused_naming_each_number_it_cannot_hold() {
    let mut checked = 0;
    for case in cases()
        .iter()
        .filter(|c| text(c, "outcome") == "unrepresentable")
    {
        let id = text(case, "id");
        let value: Value = from_line(text(case, "text")).expect(id);
        let tokens: Vec<&str> = case["tokens"]
            .as_array()
            .expect("tokens")
            .iter()
            .map(|t| t.as_str().expect("a token"))
            .collect();
        // From the text, each number is named exactly as it was written.
        assert_eq!(unrepresentable_in(text(case, "text")), tokens, "{id}");
        // From the value `from_line` holds, the same numbers, with the exponent as `serde_json`
        // respells it (`1E5` is `1e+5`): the value is the same, the spelling is not the text's.
        match render_value(&value) {
            Err(Refusal::Unrepresentable { tokens: named, .. }) => {
                let respelt = |t: &str| t.replace('E', "e").replace("e+", "e");
                let want: Vec<String> = tokens.iter().map(|t| respelt(t)).collect();
                let got: Vec<String> = named.iter().map(|t| respelt(t)).collect();
                assert_eq!(got, want, "{id}");
            }
            other => panic!("{id}: expected a refusal, got {other:?}"),
        }
        checked += 1;
    }
    assert_eq!(checked, 11);
}

#[test]
fn a_written_text_reads_back_to_the_value_it_was_written_from() {
    for case in cases().iter().filter(|c| text(c, "outcome") == "exact") {
        let id = text(case, "id");
        let written = text(case, "emit");
        let again: Value = from_line(written).expect(id);
        assert_eq!(
            render_value(&again).expect(id),
            written,
            "{id}: a fixed point"
        );
    }
}

#[test]
fn a_number_is_decided_on_its_own_not_by_the_size_of_the_text_around_it() {
    // Beyond the corpus: a text of a million digits is counted, never built.
    let huge = format!("{}1", "9".repeat(1_000_000));
    let value: Value = from_line(&huge).expect("a number");
    let Err(Refusal::Unrepresentable { tokens, .. }) = render_value(&value) else {
        panic!("refused");
    };
    assert_eq!(tokens, vec![huge]);
    // An exponent too large to hold in any integer type is past the cap, not a crash.
    let value: Value = from_line("1e99999999999999999999999999").expect("a number");
    assert!(matches!(
        render_value(&value),
        Err(Refusal::Unrepresentable { .. })
    ));
    let value: Value = from_line("0e99999999999999999999999999").expect("a number");
    assert_eq!(render_value(&value).expect("zero"), "0");
}

#[test]
fn a_decimal_is_written_as_json_stringify_writes_it() {
    for (token, want) in [
        ("1.5e-300", "1.5e-300"),
        ("0.000001", "0.000001"),
        ("0.0000001", "1e-7"),
        ("123456789.125", "123456789.125"),
        ("2.2250738585072014e-308", "2.2250738585072014e-308"),
        ("2.5E-5", "0.000025"),
        ("-1.25e-7", "-1.25e-7"),
        ("1e21", "1000000000000000000000"),
    ] {
        let value: Value = from_line(token).expect(token);
        assert_eq!(render_value(&value).expect(token), want, "{token}");
    }
}

const TIES: &str = include_str!("../../../conformance/numbers/ties.jsonl");

#[test]
fn a_decimal_tie_is_decided_as_ecmascript_prints_it() {
    // A double exactly halfway between two decimals of its shortest length is printed with the even
    // one (`JSON.stringify(1000000000000000.2)` is `1000000000000000.2`, and `.3` is no double's
    // own digits), whatever the shortest-digits routine of the language does with a tie.
    let all: Vec<Value> = TIES
        .lines()
        .map(|l| serde_json::from_str(l).expect("JSON Lines"))
        .collect();
    assert_eq!(all.len(), 14);
    for case in &all {
        let id = text(case, "id");
        let value: Value = from_line(text(case, "text")).expect(id);
        match text(case, "outcome") {
            "exact" => assert_eq!(render_value(&value).expect(id), text(case, "emit"), "{id}"),
            _ => assert_eq!(
                unrepresentable_in(text(case, "text")),
                [text(case, "text")],
                "{id}"
            ),
        }
    }
}
