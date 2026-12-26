//! The eight formats of spec §4.7, run against `conformance/formats/cases.jsonl`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly"
)]

use parley_vous_core::format;
use serde_json::Value;

const NAMES: [&str; 8] = [
    "parley-vous-sha256",
    "parley-vous-hex",
    "parley-vous-code",
    "parley-vous-startup-code",
    "parley-vous-semver",
    "parley-vous-absolute-path",
    "parley-vous-relative-path",
    "json-pointer",
];

type Decide = fn(&str) -> bool;

fn rows() -> Vec<Value> {
    let path = format!(
        "{}/../../conformance/formats/cases.jsonl",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(path)
        .expect("the cases file")
        .lines()
        .map(|l| serde_json::from_str(l).expect("a row"))
        .collect()
}

#[test]
fn every_case_is_decided_as_the_file_says() {
    let all = rows();
    assert!(all.len() >= 100, "{} cases", all.len());
    for row in &all {
        let name = row["format"].as_str().unwrap();
        let value = row["value"].as_str().unwrap();
        let want = row["valid"].as_bool().unwrap();
        assert_eq!(
            format::check(name, value),
            Some(want),
            "{}: {value:?}",
            row["name"]
        );
    }
}

#[test]
fn every_name_has_cases_of_both_verdicts() {
    let all = rows();
    for name in NAMES {
        for verdict in [true, false] {
            let n = all
                .iter()
                .filter(|r| r["format"] == name && r["valid"] == verdict)
                .count();
            assert!(n >= 3, "{name} has {n} cases with verdict {verdict}");
        }
    }
    assert!(
        all.iter()
            .all(|r| NAMES.contains(&r["format"].as_str().unwrap()))
    );
}

#[test]
fn names_are_unique_and_a_name_outside_the_seven_is_unknown() {
    let all = rows();
    let mut seen = std::collections::BTreeSet::new();
    for r in &all {
        assert!(
            seen.insert(r["name"].as_str().unwrap().to_owned()),
            "{}",
            r["name"]
        );
    }
    assert_eq!(format::check("date-time", "2026-12-02T00:00:00Z"), None);
    assert_eq!(format::check("", ""), None);
    assert_eq!(format::check("PARLEY-VOUS-SHA256", ""), None);
}

#[test]
fn each_function_agrees_with_check() {
    let funcs: [(&str, Decide); 8] = [
        ("parley-vous-sha256", format::sha256),
        ("parley-vous-hex", format::hex),
        ("parley-vous-code", format::code),
        ("parley-vous-startup-code", format::startup_code),
        ("parley-vous-semver", format::semver),
        ("parley-vous-absolute-path", format::absolute_path),
        ("parley-vous-relative-path", format::relative_path),
        ("json-pointer", format::json_pointer),
    ];
    for row in rows() {
        let name = row["format"].as_str().unwrap();
        let value = row["value"].as_str().unwrap();
        let f = funcs.iter().find(|(n, _)| *n == name).unwrap().1;
        assert_eq!(
            Some(f(value)),
            format::check(name, value),
            "{}",
            row["name"]
        );
    }
}
