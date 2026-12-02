//! The writer's table of integer fields and members that may not be `null` (`write/shape.rs`),
//! held to the schema files it describes. The core holds no schema document, so a schema that
//! changes under it fails here and not silently in a line.
//!
//! For each message the table covers, every property its schema names is tried through
//! `check_line`: an integer property at, and one either side of, its bounds; every other property
//! as `null`, which must be refused exactly when the schema's type excludes it.

#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly, and the helpers it shares are not themselves tests"
)]

use parley_vous_core::write::{Refusal, Violation, check_line};
use serde_json::{Map, Value, json};

const END: &str = include_str!("../../../schemas/parley-vous.end.schema.json");
const ERROR: &str = include_str!("../../../schemas/parley-vous.error.schema.json");

fn base(pair: &str) -> Map<String, Value> {
    let text = match pair {
        "end" => {
            r#"{"event":"end","t":1,"seq":4,"run":"R","status":0,"receipt":"/p","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}"#
        }
        _ => {
            r#"{"event":"error","t":1,"seq":3,"run":"R","code":"x.y","problem":"p","_schema":{"id":"parley-vous.error","version":"1.0.0"}}"#
        }
    };
    serde_json::from_str(text).expect("a template")
}

fn with(pair: &str, member: &str, value: Value) -> String {
    let mut line = base(pair);
    line.insert(member.into(), value);
    Value::Object(line).to_string()
}

fn held(pair: &str, schema: &str) {
    let schema: Value = serde_json::from_str(schema).expect("a schema");
    let properties = schema["properties"].as_object().expect("properties");
    assert_eq!(check_line(&Value::Object(base(pair)).to_string()), Ok(()));
    for (name, property) in properties {
        if name == "_schema" {
            continue;
        }
        if property["type"] == "integer" {
            let min = property["minimum"].as_i64().expect("minimum");
            let max = property["maximum"].as_i64().expect("maximum");
            for ok in [min, max] {
                assert_eq!(
                    check_line(&with(pair, name, json!(ok))),
                    Ok(()),
                    "{pair} {name}={ok}"
                );
            }
            for bad in [min - 1, max + 1] {
                assert!(
                    matches!(
                        check_line(&with(pair, name, json!(bad))),
                        Err(Refusal::Invalid(Violation::Integer { .. }))
                    ),
                    "{pair} {name}={bad}"
                );
            }
        }
        // `null` is refused where the schema names a type or a constant, and kept where it names
        // neither: a free value.
        let free = property.get("type").is_none() && property.get("const").is_none();
        let verdict = check_line(&with(pair, name, Value::Null));
        if free {
            assert_eq!(verdict, Ok(()), "{pair} {name}: a free value may be null");
        } else {
            assert!(
                matches!(verdict, Err(Refusal::Invalid(Violation::Null { .. }))),
                "{pair} {name}: {verdict:?}"
            );
        }
    }
}

#[test]
fn the_end_shape_is_the_end_schema() {
    held("end", END);
}

#[test]
fn the_error_shape_is_the_error_schema() {
    held("error", ERROR);
}

#[test]
fn a_pair_the_table_has_no_shape_for_is_held_to_what_binds_without_a_schema() {
    // An `end` of a version the core ships no schema for (spec §4.5): `t` and `seq` are integers,
    // and the rest is not the core's to judge.
    let line = |t: &str, status: &str| {
        format!(
            r#"{{"event":"end","t":{t},"seq":4,"run":"r","status":{status},"receipt":"/p","redacted":false,"_schema":{{"id":"parley-vous.end","version":"9.9.9"}}}}"#
        )
    };
    assert_eq!(check_line(&line("1", "256")), Ok(()));
    assert!(check_line(&line("1.0", "0")).is_err());
    assert!(check_line(&line("9007199254740992", "0")).is_err());
}
