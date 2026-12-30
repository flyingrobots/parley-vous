//! The table of the shipped schemas' integer fields (`src/read/bounds.rs`) is the schemas', and
//! the number corpus's text survives a line. Oracle: `schemas/*.schema.json`, read here by a walk
//! that shares no code with the table; `conformance/numbers/cases.jsonl`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

use std::collections::BTreeSet;

use parley_vous_core::read::{MAX_INTEGER, READER_DEPTH_LIMIT, integer_places};
use serde_json::Value;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `"type": "integer"`, and a type given as an array that holds `"integer"` (`["integer","null"]`):
/// the second is an integer field too, and one the table must say.
fn is_integer_type(ty: Option<&Value>) -> bool {
    match ty {
        Some(Value::String(name)) => name == "integer",
        Some(Value::Array(names)) => names.iter().any(|n| n == "integer"),
        _ => false,
    }
}

fn walk(node: &Value, path: &mut Vec<String>, out: &mut BTreeSet<String>) {
    match node {
        Value::Object(map) => {
            if is_integer_type(map.get("type")) {
                let min = map
                    .get("minimum")
                    .and_then(Value::as_i64)
                    .expect("a minimum");
                let max = map
                    .get("maximum")
                    .and_then(Value::as_i64)
                    .expect("a maximum");
                out.insert(format!("{} [{min}, {max}]", path.join("/")));
            }
            for (key, child) in map {
                if matches!(key.as_str(), "if" | "then" | "else") {
                    continue;
                }
                path.push(key.clone());
                walk(child, path, out);
                path.pop();
            }
        }
        Value::Array(items) => {
            for (i, child) in items.iter().enumerate() {
                path.push(i.to_string());
                walk(child, path, out);
                path.pop();
            }
        }
        _ => {}
    }
}

/// `properties/a/properties/b/items` as `/a/b/*`, the table's notation; any other keyword on the
/// way to an integer is a shape the table cannot say, and fails here.
fn pointer(path: &str) -> String {
    let (path, bounds) = path.split_once(" [").expect("bounds");
    let mut out = String::new();
    let mut parts = path.split('/').peekable();
    while let Some(part) = parts.next() {
        match part {
            "properties" => {
                out.push('/');
                out.push_str(parts.next().expect("a name"));
            }
            "items" => out.push_str("/*"),
            "" => {}
            other => panic!("an integer at `{other}` in {path}: the table cannot say it"),
        }
    }
    format!("{out} [{bounds}")
}

#[test]
fn the_table_holds_every_integer_field_of_every_shipped_schema_and_nothing_else() {
    let mut want = BTreeSet::new();
    let mut files = 0;
    let mut paths = Vec::new();
    for entry in std::fs::read_dir(root().join("schemas")).unwrap() {
        paths.push(entry.unwrap().path());
    }
    let released_dir = root().join("schemas/released");
    if released_dir.is_dir() {
        for sub in std::fs::read_dir(released_dir).unwrap() {
            let sub = sub.unwrap().path();
            if sub.is_dir() {
                for entry in std::fs::read_dir(sub).unwrap() {
                    paths.push(entry.unwrap().path());
                }
            }
        }
    }
    for path in paths {
        if !path.to_string_lossy().ends_with(".schema.json") {
            continue;
        }
        let schema: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let Some(id) = schema.get("$id").and_then(Value::as_str) else {
            // Non-message payload schemas (`@parley_vous_payload`, e.g. EvidenceManifest.schema.json)
            // carry no `$id` and are not message schemas scanned by the line reader.
            continue;
        };
        files += 1;
        let (name, version) = id
            .rsplit_once('/')
            .map(|(rest, v)| (rest.rsplit('/').next().unwrap(), v))
            .unwrap();
        let mut found = BTreeSet::new();
        walk(&schema, &mut Vec::new(), &mut found);
        for place in found {
            want.insert(format!("{name}@{version} {}", pointer(&place)));
        }
    }
    assert_eq!(files, 49);
    let have: BTreeSet<String> = integer_places()
        .map(|(id, version, pointer, min, max)| format!("{id}@{version} {pointer} [{min}, {max}]"))
        .collect();
    assert_eq!(have, want);
}

#[test]
fn the_reader_states_its_limits() {
    assert_eq!(READER_DEPTH_LIMIT, 127);
    assert_eq!(MAX_INTEGER, 9_007_199_254_740_991);
}

#[test]
fn every_text_of_the_number_corpus_survives_a_line_as_written() {
    use parley_vous_core::read::{LineOutcome, scan_line};
    let text = std::fs::read_to_string(root().join("conformance/numbers/cases.jsonl")).unwrap();
    let mut n = 0;
    for case in text.lines() {
        let case: Value = serde_json::from_str(case).unwrap();
        let number = case["text"].as_str().unwrap();
        let line =
            format!("{{\"event\":\"x\",\"t\":1,\"seq\":1,\"run\":\"r\",\"value\":{number}}}");
        let LineOutcome::Record(record) = scan_line("/f", 1, line.as_bytes()) else {
            panic!("{}: not a record", case["id"]);
        };
        assert!(record.violations.is_empty(), "{}", case["id"]);
        assert_eq!(record.raw, line, "{}", case["id"]);
        n += 1;
    }
    assert_eq!(n, 50);
}

#[test]
fn the_walk_sees_an_integer_declared_with_an_array_type() {
    let schema: Value = serde_json::json!({
        "properties": {
            "a": { "type": "integer", "minimum": 0, "maximum": 5 },
            "b": { "type": ["integer", "null"], "minimum": 0, "maximum": 6 },
            "c": { "type": ["string", "null"] },
            "d": { "type": "array", "items": { "type": ["null", "integer"], "minimum": 1, "maximum": 7 } }
        }
    });
    let mut found = BTreeSet::new();
    walk(&schema, &mut Vec::new(), &mut found);
    assert_eq!(
        found.into_iter().collect::<Vec<_>>(),
        vec![
            "properties/a [0, 5]".to_owned(),
            "properties/b [0, 6]".to_owned(),
            "properties/d/items [1, 7]".to_owned(),
        ]
    );
}
