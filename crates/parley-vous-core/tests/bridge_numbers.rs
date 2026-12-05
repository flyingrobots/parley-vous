//! The bridge carries the numeric corpus's original texts as bytes. Expected spellings and
//! refused tokens come directly from the corpus; the other bytes describe the deterministic
//! first result of the shared call script's first start. Bun and Python use the same templates.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test code fails loudly on a malformed fixture"
)]

mod bridge_world;

use bridge_world::World;
use parley_vous_core::bridge::Bridge;
use serde_json::Value;

#[test]
fn emits_the_numeric_corpus_and_the_ties_exactly_or_refuses_the_original_tokens() {
    let cases = include_str!("../../../conformance/numbers/cases.jsonl");
    let ties = include_str!("../../../conformance/numbers/ties.jsonl");
    let templates = include_str!("fixtures/bridge/number-templates.jsonl");
    let templates: Vec<_> = templates.lines().collect();
    let start: Value = serde_json::from_str(
        include_str!("fixtures/bridge/calls.jsonl")
            .lines()
            .nth(1)
            .unwrap(),
    )
    .unwrap();
    assert_eq!((cases.lines().count(), ties.lines().count()), (50, 14));

    for row in cases.lines().chain(ties.lines()) {
        let case: Value = serde_json::from_str(row).unwrap();
        let id = case["id"].as_str().unwrap();
        let mut bridge = Bridge::new();
        let mut world = World::new();
        let started = bridge.start(
            &mut world.host(),
            start["declaration"].as_str().unwrap().as_bytes(),
            start["configuration"].as_str().unwrap().as_bytes(),
        );
        let start_outcome: Value = serde_json::from_slice(&started).expect(id);
        let run = u32::try_from(start_outcome["run"].as_u64().expect(id)).unwrap();
        let before = world.stdout();
        let request = templates[0].replace(r#""<value>""#, case["text"].as_str().unwrap());
        let actual = bridge.emit(&mut world.host(), run, request.as_bytes());
        let (expected, output) = if case["outcome"] == "exact" {
            let line = templates[1].replace(r#""<value>""#, case["emit"].as_str().unwrap());
            (
                format!(r#"{{"outcome":{{"code":"write.written"}},"line":{line}}}"#),
                format!("{line}\n"),
            )
        } else {
            assert_eq!(case["outcome"], "unrepresentable", "{id}");
            (
                templates[2].replace(r#""<tokens>""#, &case["tokens"].to_string()),
                String::new(),
            )
        };
        assert_eq!(String::from_utf8(actual).unwrap(), expected, "{id}");
        assert_eq!(world.stdout(), before + &output, "{id}");
    }
}
