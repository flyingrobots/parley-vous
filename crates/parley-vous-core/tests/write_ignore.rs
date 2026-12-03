//! The ignore-file rule (spec §5.2): which `.gitignore` lines can re-include the directory
//! `receipts`, and so which files are a user's, run against the vectors in `conformance/ignore`
//! that the TypeScript writer's verdicts and real git's behaviour fixed.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly"
)]

use parley_vous_core::write::{IgnoreVerdict, ignore_verdict, negation_reaches_receipts};
use serde_json::Value;

fn rows(name: &str) -> Vec<Value> {
    let path = format!(
        "{}/../../conformance/ignore/{name}.jsonl",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(path)
        .expect("the vectors file")
        .lines()
        .map(|l| serde_json::from_str(l).expect("a row"))
        .collect()
}

#[test]
fn every_line_is_judged_as_the_vectors_say() {
    let all = rows("negations");
    assert!(all.len() > 150);
    let mut matched = 0;
    for row in &all {
        let line = row["line"].as_str().unwrap();
        let want = row["matches"].as_bool().unwrap();
        assert_eq!(
            negation_reaches_receipts(line),
            want,
            "{}: {line:?}",
            row["name"]
        );
        matched += usize::from(want);
    }
    assert!(
        matched > 50 && matched < all.len() - 10,
        "{matched} of {}",
        all.len()
    );
}

#[test]
fn every_file_is_used_or_relocated_as_the_vectors_say() {
    let all = rows("contents");
    assert!(all.len() >= 40);
    for row in &all {
        let content = row["content"].as_str().unwrap();
        let got = ignore_verdict(content.as_bytes());
        let name = &row["name"];
        match (
            row["verdict"].as_str().unwrap(),
            row.get("reason").and_then(Value::as_str),
        ) {
            ("use", None) => assert_eq!(got, IgnoreVerdict::Ours, "{name}"),
            ("relocate", Some("no-star")) => assert_eq!(got, IgnoreVerdict::NoStar, "{name}"),
            ("relocate", Some("negation")) => assert!(
                matches!(got, IgnoreVerdict::Negation(_) | IgnoreVerdict::Nul),
                "{name}: {got:?}"
            ),
            other => panic!("{name}: {other:?}"),
        }
    }
}

#[test]
fn a_negation_names_the_line_that_could_not_be_ruled_out() {
    assert_eq!(
        ignore_verdict(b"*\n!keep\n!rec*\n"),
        IgnoreVerdict::Negation(String::from("!rec*"))
    );
    // A NUL is not evaluated: git reads a pattern as a C string, so the writer does not guess. A
    // line that begins `!` is a negation it cannot rule out; one that does not is only named as
    // holding a NUL.
    assert_eq!(
        ignore_verdict(b"*\n!receipts\0\n"),
        IgnoreVerdict::Negation(String::from("!receipts\0"))
    );
    assert_eq!(ignore_verdict(b"*\nkeep\0\n"), IgnoreVerdict::Nul);
    // Bytes that are not UTF-8 are not an ASCII pattern either, so a negation holding them matches.
    assert!(matches!(
        ignore_verdict(b"*\n!rec\xffeipts\n"),
        IgnoreVerdict::Negation(_)
    ));
}

#[test]
fn a_very_long_line_is_judged_without_trouble() {
    let line = format!("!{}", "[a-z]".repeat(200_000));
    assert!(!negation_reaches_receipts(&line));
    assert!(!negation_reaches_receipts(&format!(
        "!{}",
        "*a".repeat(50_000)
    )));
    assert!(negation_reaches_receipts(&format!(
        "!{}[",
        "x".repeat(200_000)
    )));
}
