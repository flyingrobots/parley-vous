//! The conformance lines (`conformance/lines/cases.jsonl`, spec §1.5) held against the writer's
//! last gate, `check_line`: every case gives the verdict the corpus pins, and the writer refuses
//! each line the corpus calls invalid, since a writer must not write one.
//!
//! The corpus is data and is not edited to fit. A case is `valid` or not; a line is accepted when
//! `check_line` returns `Ok`.

#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::string_slice,
    reason = "test code fails loudly, and the helpers it shares are not themselves tests"
)]

use parley_vous_core::write::{IntegerFault, Refusal, Violation, check_line};
use serde_json::Value;

const CASES: &str = include_str!("../../../conformance/lines/cases.jsonl");

fn cases() -> Vec<Value> {
    CASES
        .lines()
        .map(|l| serde_json::from_str(l).expect("the corpus is JSON Lines"))
        .collect()
}

#[test]
fn every_case_gets_the_verdict_the_corpus_pins() {
    let all = cases();
    assert!(all.len() >= 100, "the corpus holds {} cases", all.len());
    for case in &all {
        let name = case["name"].as_str().expect("name");
        let line = case["line"].as_str().expect("line");
        let valid = case["valid"].as_bool().expect("valid");
        let verdict = check_line(line);
        assert_eq!(verdict.is_ok(), valid, "{name}: {verdict:?}");
    }
}

#[test]
fn a_rule_one_case_is_refused_for_rule_one_and_a_rule_two_case_for_rule_two() {
    for case in cases() {
        let name = case["name"].as_str().expect("name");
        if case["valid"].as_bool() == Some(true) {
            continue;
        }
        let line = case["line"].as_str().expect("line");
        let refusal = check_line(line).expect_err(name);
        match case["rule"].as_str().expect("rule") {
            "2" => assert_eq!(refusal, Refusal::Invalid(Violation::RepeatedName), "{name}"),
            "3" => assert!(
                matches!(refusal, Refusal::Invalid(Violation::Null { .. })),
                "{name}: {refusal:?}"
            ),
            // A number that is not JSON at all (`01`, `+1`, `NaN`) is no line (§1.4), not an
            // invalid integer; every other rule 1 case is an integer fault at the field.
            _ => assert!(
                matches!(
                    refusal,
                    Refusal::Invalid(Violation::Integer { .. }) | Refusal::Unreadable(_)
                ),
                "{name}: {refusal:?}"
            ),
        }
    }
}

#[test]
fn an_integer_fault_names_the_field_and_what_is_wrong_with_it() {
    let line = |t: &str| {
        format!(
            r#"{{"event":"end","t":{t},"seq":4,"run":"r","status":0,"receipt":"/p","redacted":false,"_schema":{{"id":"parley-vous.end","version":"1.0.0"}}}}"#
        )
    };
    for (token, fault) in [
        ("1.0", IntegerFault::Fraction),
        ("1e2", IntegerFault::Exponent),
        ("-0", IntegerFault::NegativeZero),
        ("-0.0", IntegerFault::Fraction),
        ("-0e0", IntegerFault::Exponent),
        ("9007199254740992", IntegerFault::OutOfRange),
        ("-1", IntegerFault::OutOfRange),
        ("99999999999999999999", IntegerFault::OutOfRange),
    ] {
        assert_eq!(
            check_line(&line(token)),
            Err(Refusal::Invalid(Violation::Integer {
                at: "/t".into(),
                fault
            })),
            "{token}"
        );
    }
}

#[test]
fn a_refusal_never_carries_a_value_of_the_line() {
    // A repeated name that is a secret, an integer that is a secret: the refusal says where, and
    // what kind, and nothing else (spec §5.3).
    let line = r#"{"event":"end","t":1,"seq":4,"run":"r","status":0,"receipt":"/p","redacted":false,"hunter2":1,"hunter2":2,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}"#;
    let shown = format!("{:?} {}", check_line(line), check_line(line).unwrap_err());
    assert!(!shown.contains("hunter2"), "{shown}");
}

#[test]
fn a_line_that_nests_sixty_four_levels_is_written_and_read_whole() {
    // The depth every reader must read (§1.5), with the line's own object the first level.
    let inner = "[".repeat(63) + &"]".repeat(63);
    let line = format!(
        r#"{{"event":"x","t":1,"seq":2,"run":"r","x":{inner},"_schema":{{"id":"a.b","version":"1"}}}}"#
    );
    assert_eq!(check_line(&line), Ok(()));
}

#[test]
fn text_that_is_not_json_is_unreadable_not_invalid() {
    for text in [
        "",
        "{",
        "{\"a\":01}",
        "NaN",
        "{\"a\":Infinity}",
        "{\"a\":-Infinity}",
        "{\"a\":\"\\ud800\"}",
    ] {
        assert!(
            matches!(check_line(text), Err(Refusal::Unreadable(_))),
            "{text:?}"
        );
    }
}
