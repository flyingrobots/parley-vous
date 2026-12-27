//! The writer's table of integer fields and members that may not be `null` (`write/shape_table.rs`,
//! written by `scripts/shape-table.ts` from `schemas/`) held to the schema files, behaviourally:
//! for every message schema, every integer field is tried through `check_line` at and either side
//! of its bounds, spelt as a float and as a string, and every other property as `null`, which must
//! be refused exactly when the schema's type excludes it. The script's own test holds the file to
//! the script; this holds the writer to the schemas, with a walk of its own.

#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly, and the helpers it shares are not themselves tests"
)]

use parley_vous_core::write::{IntegerFault, Refusal, Violation, check_line};
use serde_json::{Map, Value, json};

fn schemas() -> Vec<(String, Value)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schemas");
    let mut found: Vec<(String, Value)> = std::fs::read_dir(dir)
        .expect("schemas/")
        .filter_map(Result::ok)
        .filter(|e| e.file_name().to_string_lossy().ends_with(".schema.json"))
        .filter_map(|e| {
            let text = std::fs::read_to_string(e.path()).expect("a schema");
            let schema: Value = serde_json::from_str(&text).expect("JSON");
            // Non-message payload schemas (`@parley_vous_payload`, e.g. EvidenceManifest.schema.json)
            // carry no `$id` and are not message schemas checked by `check_line`.
            schema.get("$id").and_then(Value::as_str)?;
            Some((e.file_name().to_string_lossy().into_owned(), schema))
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// What a schema says of one place, found by a walk of `properties` and `items`.
struct Place {
    path: Vec<String>,
    schema: Value,
}

fn places(node: &Value, path: &mut Vec<String>, out: &mut Vec<Place>) {
    if !path.is_empty() {
        out.push(Place {
            path: path.clone(),
            schema: node.clone(),
        });
        let typed =
            node.get("type").is_some() || node.get("const").is_some() || node.get("enum").is_some();
        if !typed {
            return;
        }
    }
    if let Some(props) = node.get("properties").and_then(Value::as_object) {
        for (name, child) in props {
            path.push(name.clone());
            places(child, path, out);
            path.pop();
        }
    }
    if let Some(items) = node.get("items") {
        path.push("*".into());
        places(items, path, out);
        path.pop();
    }
}

/// The line holding `value` at `path`, where `*` is an array of one.
fn line_with(pair: (&str, &str), path: &[String], value: Value) -> String {
    let mut inner = value;
    for token in path.iter().skip(1).rev() {
        inner = if token == "*" {
            Value::Array(vec![inner])
        } else {
            let mut m = Map::new();
            m.insert(token.clone(), inner);
            Value::Object(m)
        };
    }
    let mut line = Map::new();
    line.insert("event".into(), json!("x"));
    line.insert("t".into(), json!(1));
    line.insert("seq".into(), json!(5));
    line.insert("run".into(), json!("r"));
    line.insert("_schema".into(), json!({"id": pair.0, "version": pair.1}));
    line.insert(path[0].clone(), inner);
    Value::Object(line).to_string()
}

fn raw_line(pair: (&str, &str), path: &[String], token: &str) -> String {
    // A number spelt as the test says, which `Value` would respell: build with a stand-in and swap.
    line_with(pair, path, json!("@@")).replace("\"@@\"", token)
}

/// A member the schema gives one kind (other than an integer) is refused holding another kind of
/// value, whatever put it there: a declared secret replaced by `[redacted]` in a boolean field is
/// the case that matters. Returns 1 when the place has such a kind, else 0.
fn check_kind(file: &str, pair: (&str, &str), place: &Place) -> usize {
    let at = place.path.join("/");
    let Some(kind) = place.schema.get("type").and_then(Value::as_str) else {
        return 0;
    };
    if kind == "integer" {
        return 0;
    }
    let wrong = match kind {
        "string" => json!(true),
        "boolean" | "number" | "object" | "array" => json!("[redacted]"),
        other => panic!("{file} {at}: a type the table does not know, {other}"),
    };
    let verdict = check_line(&line_with(pair, &place.path, wrong));
    assert!(
        matches!(verdict, Err(Refusal::Invalid(Violation::Type { .. }))),
        "{file} {at} ({kind}): {verdict:?}"
    );
    let right = match kind {
        "string" => json!("s"),
        "boolean" => json!(true),
        "number" => json!(1.5),
        "object" => json!({}),
        _ => json!([]),
    };
    if place.schema.get("enum").is_none() {
        let verdict = check_line(&line_with(pair, &place.path, right));
        assert_eq!(verdict, Ok(()), "{file} {at} ({kind}) as itself");
    }
    1
}

#[test]
fn every_schema_is_held_to_its_integer_fields_and_its_non_null_members() {
    let all = schemas();
    assert_eq!(all.len(), 20);
    let mut integers = 0;
    let mut nulls = 0;
    let mut typed = 0;
    for (file, schema) in &all {
        let stamp = &schema["properties"]["_schema"]["properties"];
        let id = stamp["id"]["const"].as_str().expect("id");
        let version = stamp["version"]["const"].as_str().expect("version");
        let pair = (id, version);
        let mut found = Vec::new();
        places(schema, &mut Vec::new(), &mut found);
        for place in found {
            let at = place.path.join("/");
            // The stamp names the pair under test, and `Record` holds it to a string id and version.
            if place.path.first().is_some_and(|f| f == "_schema") {
                continue;
            }
            if place.schema["type"] == "integer" {
                integers += 1;
                let min = place.schema["minimum"].as_i64().expect("minimum");
                let max = place.schema["maximum"].as_i64().expect("maximum");
                for ok in [min, max] {
                    let verdict = check_line(&raw_line(pair, &place.path, &ok.to_string()));
                    assert_eq!(verdict, Ok(()), "{file} {at}={ok}");
                }
                for bad in [min - 1, max + 1] {
                    let verdict = check_line(&raw_line(pair, &place.path, &bad.to_string()));
                    assert!(
                        matches!(
                            verdict,
                            Err(Refusal::Invalid(Violation::Integer {
                                fault: IntegerFault::OutOfRange,
                                ..
                            }))
                        ),
                        "{file} {at}={bad}: {verdict:?}"
                    );
                }
                for (token, fault) in [
                    (format!("{min}.0"), IntegerFault::Fraction),
                    (format!("{max}e0"), IntegerFault::Exponent),
                ] {
                    let verdict = check_line(&raw_line(pair, &place.path, &token));
                    assert!(
                        matches!(&verdict, Err(Refusal::Invalid(Violation::Integer { fault: f, .. })) if *f == fault),
                        "{file} {at}={token}: {verdict:?}"
                    );
                }
                let verdict = check_line(&line_with(pair, &place.path, json!("[redacted]")));
                assert!(
                    matches!(
                        verdict,
                        Err(Refusal::Invalid(Violation::Integer {
                            fault: IntegerFault::NotAnInteger,
                            ..
                        }))
                    ),
                    "{file} {at} as a string: {verdict:?}"
                );
            }
            typed += check_kind(file, pair, &place);
            let free = place.schema.get("type").is_none()
                && place.schema.get("const").is_none()
                && place.schema.get("enum").is_none();
            let verdict = check_line(&line_with(pair, &place.path, Value::Null));
            if free {
                assert_eq!(verdict, Ok(()), "{file} {at}: a free value may be null");
            } else {
                nulls += 1;
                assert!(
                    matches!(verdict, Err(Refusal::Invalid(Violation::Null { .. }))),
                    "{file} {at}: {verdict:?}"
                );
            }
        }
    }
    assert!(
        integers >= 50 && nulls >= 200 && typed >= 150,
        "{integers} integer fields, {nulls} non-null members, {typed} typed"
    );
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

#[test]
fn the_repository_pairs_other_than_end_and_error_are_held_too() {
    // H-F-3: a `redaction` line with `in` 0, above 2^53-1, a float, and null.
    let line = |member: &str| {
        format!(
            r#"{{"event":"redaction","t":1,"seq":5,"run":"r",{member},"at":"/a","_schema":{{"id":"parley-vous.redaction","version":"1.0.0"}}}}"#
        )
    };
    assert_eq!(check_line(&line(r#""in":1"#)), Ok(()));
    for bad in [
        r#""in":0"#,
        r#""in":9007199254740993"#,
        r#""in":1.0"#,
        r#""in":-0"#,
        r#""in":null"#,
        r#""in":"[redacted]""#,
    ] {
        assert!(check_line(&line(bad)).is_err(), "{bad}");
    }
}
