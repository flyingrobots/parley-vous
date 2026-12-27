//! Conformance tests for contracts Tables 1a, 1d, and the line-level invocation-pair rule
//! (OG-28, OG-59/table-1d, flyingrobots/parley-vous#587).

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "integration test assertions on static conformance fixtures"
)]

use std::path::PathBuf;

use parley_vous_core::read::{UnvalidatedWhy, Validation, Validator};
use serde_json::Value;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn load_jsonl(relative: &str) -> Vec<Value> {
    let path = repo_root().join(relative);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str::<Value>(l).expect("valid JSONL line"))
        .collect()
}

fn state_name(validation: &Validation) -> &'static str {
    match validation {
        Validation::Validated { .. } => "validated",
        Validation::Invalid { .. } => "invalid",
        Validation::Partial { .. } => "partial",
        Validation::Unvalidated { .. } => "unvalidated",
    }
}

#[test]
fn og28_table_1a_and_invocation_pair_scenarios() {
    let validator = Validator::shipped();
    let scenarios = load_jsonl("conformance/og/OG-28/scenarios.jsonl");
    assert_ne!(scenarios.len(), 0);

    let mut inv_pair_neg_count = 0;
    let mut table_1a_count = 0;

    for scenario in &scenarios {
        let name = scenario["name"].as_str().unwrap();
        let group = scenario["group"].as_str().unwrap();
        let expected_state = scenario["expected_state"].as_str().unwrap();
        let record = &scenario["record"];

        let verdict = validator.validate(record);
        let actual_state = state_name(&verdict);

        assert_eq!(
            actual_state, expected_state,
            "scenario {name} ({group}): expected {expected_state}, got {actual_state} ({verdict:?})"
        );

        if let Some(expected_why) = scenario.get("expected_why").and_then(Value::as_str) {
            let actual_why = match &verdict {
                Validation::Unvalidated {
                    why: UnvalidatedWhy::ToolOwned,
                    ..
                } => "tool_owned",
                Validation::Unvalidated {
                    why: UnvalidatedWhy::NoSchemaRef,
                    ..
                } => "no_schema_ref",
                other => {
                    panic!("scenario {name}: expected unvalidated({expected_why}), got {other:?}")
                }
            };
            assert_eq!(actual_why, expected_why, "scenario {name}");
        }

        if group == "table_1a" {
            table_1a_count += 1;
        }
        if group == "inv_pair_negative" {
            inv_pair_neg_count += 1;
            let enforced_by = scenario["enforced_by"].as_str().unwrap();
            let errors = match &verdict {
                Validation::Invalid { errors, .. } => errors,
                other => panic!("scenario {name}: expected invalid, got {other:?}"),
            };
            assert!(
                errors
                    .iter()
                    .any(|e| e.contains("inv_derivation") || e.contains("inv")),
                "scenario {name} ({enforced_by}): expected error naming inv or inv_derivation, got {errors:?}"
            );
            if enforced_by == "schema" {
                assert!(
                    errors.iter().any(|e| e.contains("required")),
                    "scenario {name}: expected schema required-property refusal, got {errors:?}"
                );
            }
        }
    }

    assert_eq!(table_1a_count, 5, "all 5 rows of Table 1a must be covered");
    assert_eq!(
        inv_pair_neg_count, 10,
        "all 5 carriers x 2 directions must be covered"
    );
}

#[test]
fn og59_table_1d_keeps_known_not_interpreted_and_absent_apart() {
    let validator = Validator::shipped();
    let scenarios = load_jsonl("conformance/og/OG-59/table-1d/scenarios.jsonl");
    assert_eq!(scenarios.len(), 3);

    for scenario in &scenarios {
        let name = scenario["name"].as_str().unwrap();
        let expected_state = scenario["expected_state"].as_str().unwrap();
        let record = &scenario["record"];

        let verdict = validator.validate(record);
        assert_eq!(
            state_name(&verdict),
            expected_state,
            "scenario {name}: got {verdict:?}"
        );

        let descriptor = &record["inputs"][0];
        let origin = descriptor.get("origin");
        match scenario.get("expected_origin") {
            Some(Value::String(expected)) => {
                assert_eq!(
                    origin.and_then(Value::as_str),
                    Some(expected.as_str()),
                    "scenario {name}: origin must be preserved verbatim"
                );
            }
            Some(Value::Null) => {
                assert!(
                    origin.is_none(),
                    "scenario {name}: absent origin must remain absent"
                );
            }
            other => panic!("scenario {name}: unexpected expected_origin {other:?}"),
        }
    }
}
