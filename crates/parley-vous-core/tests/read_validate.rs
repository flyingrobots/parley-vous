//! Validating records against the schemas for their exact pairs, exactly (spec §4.5, §4.6, §1.5),
//! through the in-memory ports. Oracle: the schemas under `schemas/` and the TypeScript reader's
//! rows RD-7, RD-10, RD-12, RD-120, RD-121 and RD-124 (`docs/topics/parley-read/test-plan.md`), and
//! the carried cases flyingrobots/parley-vous#172, #200 and #204.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::unreadable_literal,
    reason = "test code fails loudly"
)]

mod read_common;

mod read_local_user;
use parley_vous_core::read::{
    Bundle, DefectCode, Load, LoadOptions, PairStatus, SUPPORTED_KEYWORDS, Shape, Treatment,
    UnvalidatedWhy, Validation, Validator, Verdict, positions, validate_against,
};
use read_common::{RECEIPTS, RUN, end, lines, ok_end, put, result, world};
use read_local_user::load_receipts;
use serde_json::{Value, json};

fn load_lines(ls: &[String]) -> Load {
    let (mut fs, mut env) = world();
    env.set_home_dir(Some("/home/u"));
    put(&mut fs, &format!("{RECEIPTS}/{RUN}.jsonl"), &lines(ls));
    load_receipts(&fs, &env, &LoadOptions::default()).unwrap()
}

fn only(l: &Load) -> &Bundle {
    &l.bundles[0]
}

fn validation(line: &str) -> Validation {
    let l = load_lines(&[line.to_owned()]);
    only(&l).records[0].validation.clone()
}

fn value(line: &str) -> Value {
    serde_json::from_str(line).unwrap()
}

fn errors(v: &Validation) -> Vec<String> {
    match v {
        Validation::Invalid { errors, .. } => errors.clone(),
        other => panic!("not invalid: {other:?}"),
    }
}

const REPO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

// ---- RD-7: the states ----------------------------------------------------------------------------------

#[test]
fn rd_7a_a_line_is_validated_against_the_schema_for_its_exact_pair() {
    let l = load_lines(&[ok_end(RUN, 1)]);
    assert!(
        matches!(&only(&l).records[0].validation, Validation::Validated { schema } if schema.id == "parley-vous.end" && schema.version == "1.0.0")
    );
    assert_eq!(
        (
            l.counts.validated,
            l.counts.invalid,
            l.counts.partial,
            l.counts.unvalidated
        ),
        (1, 0, 0, 0)
    );
}

#[test]
fn rd_7b_a_parley_line_of_a_version_the_core_does_not_ship_is_partial_never_validated() {
    let line = ok_end(RUN, 1).replace("\"1.0.0\"", "\"9.9.9\"");
    let l = load_lines(&[line]);
    assert!(
        matches!(&only(&l).records[0].validation, Validation::Partial { undecided, .. } if undecided.is_empty())
    );
    assert_eq!(
        only(&l).defects.iter().map(|d| d.code).collect::<Vec<_>>(),
        vec![DefectCode::RecordUnknownPair]
    );
    assert_eq!(l.counts.partial, 1);
}

#[test]
fn rd_7c_a_tool_owned_line_is_passed_through_as_unvalidated() {
    let l = load_lines(&[result(RUN, 1, "1")]);
    assert!(matches!(
        &only(&l).records[0].validation,
        Validation::Unvalidated {
            why: UnvalidatedWhy::ToolOwned,
            ..
        }
    ));
    assert_eq!(only(&l).records.len(), 1);
    assert_eq!(l.counts.unvalidated, 1);
}

#[test]
fn rd_7d_a_line_that_breaks_its_schema_is_invalid_with_the_validators_message() {
    let v = validation(&end(RUN, "1", "4", "\"x\""));
    assert_eq!(errors(&v), vec!["/status must be integer".to_owned()]);
    let l = load_lines(&[end(RUN, "1", "4", "\"x\"")]);
    assert_eq!(
        only(&l).defects.iter().map(|d| d.code).collect::<Vec<_>>(),
        vec![DefectCode::RecordInvalid]
    );
    assert_eq!(l.counts.invalid, 1);
}

#[test]
fn rd_7e_a_line_with_no_schema_is_unvalidated() {
    let l = load_lines(&[format!("{{\"run\":\"{RUN}\",\"seq\":1,\"t\":1}}")]);
    assert!(matches!(
        &only(&l).records[0].validation,
        Validation::Unvalidated {
            schema: None,
            why: UnvalidatedWhy::NoSchemaRef
        }
    ));
}

// ---- RD-10, RD-12: the shipped schemas ----------------------------------------------------------------

#[test]
fn rd_10a_the_shipped_schemas_are_the_repositorys() {
    fn collect_dir(dir: &std::path::Path, out: &mut std::collections::BTreeSet<(String, String)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                collect_dir(&path, out);
                continue;
            }
            if !path.to_string_lossy().ends_with(".schema.json") {
                continue;
            }
            let schema: Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            let Some(id) = schema.get("$id").and_then(Value::as_str) else {
                // Non-message payload schemas (`@parley_vous_payload`, e.g. EvidenceManifest.schema.json)
                // carry no `$id` and are not shipped as message schemas.
                continue;
            };
            let (rest, version) = id.rsplit_once('/').unwrap();
            out.insert((
                rest.rsplit('/').next().unwrap().to_owned(),
                version.to_owned(),
            ));
        }
    }

    let mut on_disk_set = std::collections::BTreeSet::new();
    collect_dir(
        std::path::Path::new(&format!("{REPO}/schemas")),
        &mut on_disk_set,
    );
    let on_disk: Vec<(String, String)> = on_disk_set.into_iter().collect();

    let mut shipped = Validator::shipped().pairs();
    shipped.sort();
    assert_eq!(shipped, on_disk);
}

#[test]
fn rd_10b_every_shipped_schema_is_a_protocol_message() {
    for (id, _) in Validator::shipped().pairs() {
        assert!(id.starts_with("parley-vous."), "{id}");
    }
}

#[test]
fn every_keyword_of_the_shipped_schemas_is_one_the_evaluator_decides_and_none_is_a_pattern() {
    fn walk(
        node: &Value,
        keywords: &mut std::collections::BTreeSet<String>,
        patterns: &mut std::collections::BTreeSet<String>,
        in_properties: bool,
    ) {
        match node {
            Value::Object(map) => {
                for (key, child) in map {
                    if !in_properties {
                        keywords.insert(key.clone());
                    }
                    if key == "pattern" {
                        patterns.insert(child.as_str().unwrap().to_owned());
                    }
                    // The members of `properties` are names, not keywords.
                    walk(
                        child,
                        keywords,
                        patterns,
                        key == "properties" && !in_properties,
                    );
                }
            }
            Value::Array(items) => items
                .iter()
                .for_each(|c| walk(c, keywords, patterns, false)),
            _ => {}
        }
    }
    let (mut keywords, mut patterns) = (
        std::collections::BTreeSet::new(),
        std::collections::BTreeSet::new(),
    );
    for entry in std::fs::read_dir(format!("{REPO}/schemas")).unwrap() {
        let path = entry.unwrap().path();
        if path.to_string_lossy().ends_with(".schema.json") {
            let schema: Value =
                serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
            if schema.get("$id").and_then(Value::as_str).is_none() {
                // Non-message payload schemas (`@parley_vous_payload`, e.g. EvidenceManifest.schema.json)
                // carry no `$id` and are not evaluated by the reader's message validator.
                continue;
            }
            walk(&schema, &mut keywords, &mut patterns, false);
        }
    }
    let known: std::collections::BTreeSet<String> =
        SUPPORTED_KEYWORDS.iter().map(|s| (*s).to_owned()).collect();
    let missing: Vec<_> = keywords.difference(&known).collect();
    assert_eq!(missing, Vec::<&String>::new());
    assert!(
        !keywords.contains("pattern"),
        "the protocol has no regular expressions"
    );
    assert!(patterns.is_empty(), "{patterns:?}");
}

#[test]
fn rd_12a_the_lines_a_writer_leaves_behind_validate() {
    let dir = format!("{}/tests/fixtures/writer", env!("CARGO_MANIFEST_DIR"));
    let validator = Validator::shipped();
    let mut checked = 0;
    for name in [
        "help.jsonl",
        "startup-failed.stderr.jsonl",
        "files.stdout.jsonl",
        "files.receipt.jsonl",
        "schema.jsonl",
    ] {
        for line in std::fs::read_to_string(format!("{dir}/{name}"))
            .unwrap()
            .lines()
        {
            let v = value(line);
            let id = v["_schema"]["id"].as_str().unwrap();
            let got = validator.validate(&v);
            if id.starts_with("parley-vous.") {
                assert!(
                    matches!(got, Validation::Validated { .. }),
                    "{name}: {line}: {got:?}"
                );
                checked += 1;
            } else {
                assert!(
                    matches!(
                        got,
                        Validation::Unvalidated {
                            why: UnvalidatedWhy::ToolOwned,
                            ..
                        }
                    ),
                    "{name}"
                );
            }
        }
    }
    assert!(checked >= 8, "{checked}");
}

#[test]
fn rd_12b_a_record_restored_from_a_sidecar_is_validated_as_its_own_pair() {
    use parley_vous_core::digest::sha256_hex;
    let stored = format!(
        "{{\"event\":\"error\",\"t\":2,\"seq\":2,\"run\":\"{RUN}\",\"producer\":{{\"tool\":\"x\",\"v\":\"1\",\"hostname\":\"h\"}},\"code\":\"x.y\",\"problem\":\"p\",\"_schema\":{{\"id\":\"parley-vous.error\",\"version\":\"1.0.0\"}}}}"
    );
    let event = format!(
        "{{\"event\":\"sidecar\",\"t\":1,\"seq\":3,\"run\":\"{RUN}\",\"producer\":{{\"tool\":\"x\",\"v\":\"1\",\"hostname\":\"h\"}},\"source\":2,\"path\":\"r/2.json\",\"bytes\":{},\"sha256\":\"{}\",\"_schema\":{{\"id\":\"parley-vous.sidecar\",\"version\":\"1.0.0\"}}}}",
        stored.len(),
        sha256_hex(stored.as_bytes())
    );
    let (mut fs, mut env) = world();
    env.set_home_dir(Some("/home/u"));
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[event]),
    );
    put(&mut fs, &format!("{RECEIPTS}/r/2.json"), stored.as_bytes());
    let l = load_receipts(&fs, &env, &LoadOptions::default()).unwrap();
    let b = only(&l);
    assert_eq!(
        b.records
            .iter()
            .map(|r| matches!(r.validation, Validation::Validated { .. }))
            .collect::<Vec<_>>(),
        vec![true, true]
    );
}

// ---- RD-121: exactness, the bounds, what binds -------------------------------------------------------------

#[test]
fn rd_121a_an_end_whose_status_is_beyond_the_range_is_invalid_not_undecided() {
    let line = end(RUN, "1", "4", "9007199254740993");
    let l = load_lines(&[line]);
    let b = only(&l);
    assert_eq!(
        errors(&b.records[0].validation),
        vec!["/status must be <= 255".to_owned()]
    );
    assert_eq!(
        b.defects.iter().map(|d| d.code).collect::<Vec<_>>(),
        vec![DefectCode::RecordInvalid]
    );
    assert_eq!((l.counts.invalid, l.counts.partial), (1, 0));
    assert_eq!(b.records[0].value["status"].to_string(), "9007199254740993");
}

#[test]
fn rd_121b_an_unrelated_integer_beyond_the_range_never_erases_an_ordinary_failure() {
    let base = end(RUN, "1", "4", "0").replace(
        "\"redacted\":false",
        "\"redacted\":false,\"free\":{\"id\":9007199254740993}",
    );
    assert!(matches!(validation(&base), Validation::Validated { .. }));
    assert_eq!(
        errors(&validation(&base.replace("\"status\":0", "\"status\":256"))),
        vec!["/status must be <= 255".to_owned()]
    );
    assert_eq!(
        errors(&validation(&base.replace(",\"receipt\":\"/p\"", ""))),
        vec!["/ must have required property 'receipt'".to_owned()]
    );
    assert_eq!(
        errors(&validation(
            &base.replace("\"status\":0", "\"status\":\"x\"")
        )),
        vec!["/status must be integer".to_owned()]
    );
    assert_eq!(
        errors(&validation(&base.replace("\"status\":0", "\"status\":3"))),
        vec!["/status must NOT be valid".to_owned()]
    );
    let both = base
        .replace("\"status\":0", "\"status\":256")
        .replace(",\"receipt\":\"/p\"", "");
    assert_eq!(errors(&validation(&both)).len(), 2);
}

#[test]
fn rd_121c_t_beyond_the_range_or_below_zero_is_invalid_on_every_pair() {
    let head = |t: &str| {
        format!(
            "{{\"event\":\"receipt.head\",\"t\":{t},\"seq\":1,\"run\":\"{RUN}\",\"producer\":{{\"tool\":\"x\",\"v\":\"1\",\"hostname\":\"h\"}},\"tool\":\"x\",\"v\":\"1\",\"argv\":[],\"resolved\":{{}},\"inputs\":[],\"_schema\":{{\"id\":\"parley-vous.receipt.head\",\"version\":\"1.0.0\"}}}}"
        )
    };
    assert_eq!(
        errors(&validation(&head("9007199254740993"))),
        vec!["/t must be <= 9007199254740991".to_owned()]
    );
    assert_eq!(
        errors(&validation(&head("-1"))),
        vec!["/t must be >= 0".to_owned()]
    );
    // A pair the core ships no schema for, and a tool's own: the envelope's bound still binds.
    let unknown = ok_end(RUN, 1)
        .replace("\"1.0.0\"", "\"9.9.9\"")
        .replace("\"t\":1", "\"t\":9007199254740993");
    assert_eq!(
        errors(&validation(&unknown)),
        vec!["/t must be <= 9007199254740991".to_owned()]
    );
    let tool = result(RUN, 1, "1").replace("\"t\":1", "\"t\":9007199254740993");
    assert_eq!(
        errors(&validation(&tool)),
        vec!["/t must be <= 9007199254740991".to_owned()]
    );
    assert_eq!(
        load_lines(&[head("9007199254740993")]).bundles[0].records[0].t,
        None
    );
}

#[test]
fn the_exact_value_of_an_integer_decides_a_bound_whatever_its_spelling_or_size() {
    let max255 = json!({"type": "integer", "maximum": 255});
    for (text, valid) in [
        ("255", true),
        ("256", false),
        ("2.55e2", true),
        ("2.56e2", false),
        ("1e400", false),
        ("-1e400", true),
        ("9007199254740993", false),
        ("0e999", true),
    ] {
        let v: Value = serde_json::from_str(text).unwrap();
        assert_eq!(
            validate_against(&max255, &v) == Verdict::Valid,
            valid,
            "{text}"
        );
    }
    // `integer` is about the value, not the spelling: `5.0` and `1e3` are integers, `0.5` is not.
    let int = json!({"type": "integer"});
    for (text, valid) in [
        ("5.0", true),
        ("1e3", true),
        ("1e400", true),
        ("0.5", false),
        ("1e-400", false),
        ("-0", true),
    ] {
        let v: Value = serde_json::from_str(text).unwrap();
        assert_eq!(
            validate_against(&int, &v) == Verdict::Valid,
            valid,
            "{text}"
        );
    }
}

#[test]
fn rd_121d_a_callers_schema_is_decided_exactly_with_the_validators_messages() {
    let cases: Vec<(Value, &str, Verdict)> = vec![
        (
            json!({"type": "integer", "minimum": 0}),
            "-9007199254740993",
            Verdict::Invalid(vec!["/ must be >= 0".into()]),
        ),
        (
            json!({"exclusiveMaximum": 9007199254740993_u64}),
            "9007199254740993",
            Verdict::Invalid(vec!["/ must be < 9007199254740993".into()]),
        ),
        (
            json!({"exclusiveMinimum": 9007199254740992_u64}),
            "9007199254740993",
            Verdict::Valid,
        ),
        (
            json!({"multipleOf": 2}),
            "9007199254740993",
            Verdict::Invalid(vec!["/ must be multiple of 2".into()]),
        ),
        (json!({"multipleOf": 2}), "9007199254740994", Verdict::Valid),
        (
            json!({"multipleOf": 0.5}),
            "9007199254740993",
            Verdict::Valid,
        ),
        (
            json!({"const": 9007199254740993_u64}),
            "9007199254740993.0",
            Verdict::Valid,
        ),
        (
            json!({"const": 9007199254740993_u64}),
            "9007199254740992",
            Verdict::Invalid(vec!["/ must be equal to constant".into()]),
        ),
        (
            json!({"enum": [1, 9007199254740993_u64]}),
            "9007199254740993",
            Verdict::Valid,
        ),
        (
            json!({"enum": [1, 9007199254740993_u64]}),
            "9007199254740994",
            Verdict::Invalid(vec!["/ must be equal to one of the allowed values".into()]),
        ),
        (
            json!({"type": ["string", "null"]}),
            "9007199254740993",
            Verdict::Invalid(vec!["/ must be string,null".into()]),
        ),
        (
            json!({"type": ["integer", "string"]}),
            "9007199254740993",
            Verdict::Valid,
        ),
        (
            json!({"type": "string"}),
            "9007199254740993",
            Verdict::Invalid(vec!["/ must be string".into()]),
        ),
    ];
    for (schema, text, want) in cases {
        let v: Value = serde_json::from_str(text).unwrap();
        assert_eq!(validate_against(&schema, &v), want, "{schema} {text}");
    }
    // Objects and arrays holding the integer.
    let schema = json!({"type": "object", "required": ["n"], "additionalProperties": false, "properties": {"n": {"type": "array", "minItems": 2, "maxItems": 2, "uniqueItems": true, "items": {"type": "integer", "maximum": 9007199254740993_u64}}}, "minProperties": 1});
    let ok: Value = serde_json::from_str("{\"n\":[9007199254740993,9007199254740992]}").unwrap();
    assert_eq!(validate_against(&schema, &ok), Verdict::Valid);
    let bad: Value =
        serde_json::from_str("{\"n\":[9007199254740993,9007199254740993],\"x\":1}").unwrap();
    let Verdict::Invalid(e) = validate_against(&schema, &bad) else {
        panic!()
    };
    assert!(
        e.iter().any(|m| m.contains("additional properties"))
            && e.iter()
                .any(|m| m.contains("duplicate") || m.contains("unique")),
        "{e:?}"
    );
}

#[test]
fn rd_121e_anyof_not_oneof_if_and_allof_over_an_integer_with_branches_that_pass_fail_or_are_undecided()
 {
    let v: Value = serde_json::from_str("9007199254740993").unwrap();
    let pass = json!({"maximum": 9007199254740993_u64});
    let fail = json!({"maximum": 255});
    let undecided = json!({"$ref": "#/$defs/x"});
    let verdict = |schema: Value| validate_against(&schema, &v);
    assert_eq!(verdict(json!({"anyOf": [fail, pass]})), Verdict::Valid);
    assert!(matches!(
        verdict(json!({"anyOf": [fail, fail]})),
        Verdict::Invalid(_)
    ));
    assert!(matches!(
        verdict(json!({"anyOf": [fail, undecided]})),
        Verdict::Undecided(_)
    ));
    assert_eq!(verdict(json!({"not": fail})), Verdict::Valid);
    assert!(matches!(verdict(json!({"not": pass})), Verdict::Invalid(_)));
    assert!(matches!(
        verdict(json!({"not": undecided})),
        Verdict::Undecided(_)
    ));
    assert_eq!(verdict(json!({"oneOf": [fail, pass]})), Verdict::Valid);
    assert!(matches!(
        verdict(json!({"oneOf": [pass, pass]})),
        Verdict::Invalid(_)
    ));
    assert!(matches!(
        verdict(json!({"oneOf": [fail, fail]})),
        Verdict::Invalid(_)
    ));
    assert!(matches!(
        verdict(json!({"oneOf": [pass, undecided]})),
        Verdict::Undecided(_)
    ));
    assert_eq!(
        verdict(json!({"if": pass, "then": pass, "else": fail})),
        Verdict::Valid
    );
    assert!(matches!(
        verdict(json!({"if": fail, "then": pass, "else": fail})),
        Verdict::Invalid(_)
    ));
    assert!(matches!(
        verdict(json!({"if": undecided, "then": fail, "else": fail})),
        Verdict::Invalid(_)
    ));
    assert!(matches!(
        verdict(json!({"if": undecided, "then": pass, "else": fail})),
        Verdict::Undecided(_)
    ));
    assert_eq!(
        verdict(json!({"if": undecided, "then": pass, "else": pass})),
        Verdict::Valid
    );
    assert!(matches!(
        verdict(json!({"allOf": [pass, fail, undecided]})),
        Verdict::Invalid(_)
    ));
    assert!(matches!(
        verdict(json!({"allOf": [pass, undecided]})),
        Verdict::Undecided(_)
    ));
}

#[test]
fn rd_121f_what_cannot_be_decided_stays_undecided_and_never_hides_a_failure() {
    let v: Value = serde_json::from_str("9007199254740993").unwrap();
    for keyword in [
        json!({"$ref": "other.json"}),
        json!({"$dynamicRef": "#x"}),
        json!({"contains": {"type": "string"}}),
        json!({"patternProperties": {"a": {}}}),
        json!({"unevaluatedProperties": false}),
    ] {
        assert!(
            matches!(validate_against(&keyword, &v), Verdict::Undecided(_)),
            "{keyword}"
        );
        // Beside a conclusive failure the verdict is invalid.
        let mut both = keyword.clone();
        both["type"] = json!("string");
        assert!(
            matches!(validate_against(&both, &v), Verdict::Invalid(_)),
            "{both}"
        );
    }
    // An unknown keyword is an annotation, as JSON Schema says, and does not make it undecided.
    assert_eq!(
        validate_against(&json!({"x-note": 1, "type": "integer"}), &v),
        Verdict::Valid
    );
}

#[test]
fn rd_121g_a_value_with_no_such_integer_is_decided_as_before() {
    assert_eq!(
        validate_against(&json!({"type": "integer", "maximum": 10}), &json!(5)),
        Verdict::Valid
    );
    assert_eq!(
        validate_against(&json!({"type": "integer"}), &json!(5.0)),
        Verdict::Valid
    );
    assert!(matches!(
        validate_against(&json!({"type": "integer"}), &json!("9007199254740993")),
        Verdict::Invalid(_)
    ));
}

#[test]
fn flyingrobots_parley_vous_200_an_inherited_name_is_not_a_present_member() {
    // A name every object inherits in some languages is not present unless the object has it.
    for name in [
        "toString",
        "constructor",
        "__proto__",
        "hasOwnProperty",
        "valueOf",
    ] {
        let schema = json!({"type": "object", "required": [name]});
        let absent: Value = serde_json::from_str("{\"a\":9007199254740993}").unwrap();
        assert_eq!(
            validate_against(&schema, &absent),
            Verdict::Invalid(vec![format!("/ must have required property '{name}'")]),
            "{name}"
        );
        let present: Value =
            serde_json::from_str(&format!("{{\"{name}\":9007199254740993}}")).unwrap();
        assert_eq!(
            validate_against(&schema, &present),
            Verdict::Valid,
            "{name} present"
        );
    }
    // And a `properties` entry for such a name applies only to a member that has it.
    let schema = json!({"properties": {"toString": {"type": "integer"}}});
    assert_eq!(
        validate_against(&schema, &json!({"a": "x"})),
        Verdict::Valid
    );
    assert!(matches!(
        validate_against(&schema, &json!({"toString": "x"})),
        Verdict::Invalid(_)
    ));
}

#[test]
fn flyingrobots_parley_vous_204_two_subschemas_with_one_relative_id_do_not_make_a_failure_undecidable()
 {
    let schema = json!({"properties": {"a": {"$id": "x", "type": "string"}, "b": {"$id": "x", "type": "integer"}}});
    let v: Value = serde_json::from_str("{\"a\":9007199254740993,\"b\":\"s\"}").unwrap();
    let Verdict::Invalid(e) = validate_against(&schema, &v) else {
        panic!()
    };
    assert_eq!(
        e,
        vec![
            "/a must be string".to_owned(),
            "/b must be integer".to_owned()
        ]
    );
}

#[test]
fn flyingrobots_parley_vous_172_a_record_holding_an_integer_beyond_the_range_is_evaluated_not_set_aside()
 {
    // The shipped schema for an `end`, a status past the range: decided, never "not evaluated".
    let v = validation(&end(RUN, "1", "4", "18446744073709551615"));
    assert_eq!(errors(&v), vec!["/status must be <= 255".to_owned()]);
    let l = load_lines(&[end(RUN, "1", "4", "18446744073709551615")]);
    assert!(
        !only(&l)
            .defects
            .iter()
            .any(|d| d.code == DefectCode::RecordUndecided)
    );
}

const FORMATS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../conformance/formats/cases.jsonl"
);

/// A record of a shipped pair whose one field has the format `format`, holding `text`.
fn record_with(format: &str, text: &str) -> Value {
    let sha = "0".repeat(64);
    match format {
        "parley-vous-sha256" => {
            json!({"event":"history.transform","t":1,"seq":1,"run":RUN,"name":"n","sha256":text,"_schema":{"id":"parley-vous.history.transform","version":"1.0.0"}})
        }
        "parley-vous-code" => {
            json!({"event":"error","t":1,"seq":1,"run":RUN,"code":text,"problem":"p","_schema":{"id":"parley-vous.error","version":"1.0.0"}})
        }
        "parley-vous-startup-code" => {
            json!({"event":"startup.failed","t":1,"seq":0,"run":RUN,"tool":"t","v":"1","code":text,"problem":"p","_schema":{"id":"parley-vous.startup.failed","version":"1.0.0"}})
        }
        "parley-vous-semver" => {
            json!({"event":"schema","t":1,"seq":1,"run":RUN,"id":"x","version":text,"schema":{},"_schema":{"id":"parley-vous.schema","version":"1.0.0"}})
        }
        "parley-vous-absolute-path" => {
            json!({"event":"run","t":1,"seq":0,"tool":"t","v":"1","run":RUN,"paths":{"receipt":text},"_schema":{"id":"parley-vous.run.bootstrap","version":"1.0.0"}})
        }
        "parley-vous-relative-path" => {
            json!({"event":"sidecar","t":1,"seq":2,"run":RUN,"source":1,"path":text,"bytes":1,"sha256":sha,"_schema":{"id":"parley-vous.sidecar","version":"1.0.0"}})
        }
        "json-pointer" => {
            json!({"event":"redaction","t":1,"seq":2,"run":RUN,"in":1,"at":text,"_schema":{"id":"parley-vous.redaction","version":"1.0.0"}})
        }
        other => panic!("no record for {other}"),
    }
}

#[test]
fn every_conformance_format_case_is_decided_by_the_validation_of_a_real_record_field() {
    let validator = Validator::shipped();
    let cases = std::fs::read_to_string(FORMATS).unwrap();
    let mut seen = std::collections::BTreeSet::new();
    let mut n = 0;
    for case in cases.lines() {
        let case: Value = serde_json::from_str(case).unwrap();
        let (format, text, valid) = (
            case["format"].as_str().unwrap(),
            case["value"].as_str().unwrap(),
            case["valid"].as_bool().unwrap(),
        );
        seen.insert(format.to_owned());
        let marker = format!("must match format \"{format}\"");
        let found = if format == "parley-vous-hex" {
            // No shipped message schema uses `parley-vous-hex` yet (RFC 0001 T15b / #562).
            let schema = json!({"type": "string", "format": "parley-vous-hex"});
            match validate_against(&schema, &json!(text)) {
                Verdict::Valid => Vec::new(),
                Verdict::Invalid(errors) => errors,
                other @ Verdict::Undecided(_) => panic!("{}: {other:?}", case["name"]),
            }
        } else {
            match validator.validate(&record_with(format, text)) {
                Validation::Validated { .. } => Vec::new(),
                Validation::Invalid { errors, .. } => errors,
                other => panic!("{}: {other:?}", case["name"]),
            }
        };
        let refused = found.iter().any(|e| e.contains(&marker));
        // The field's other constraints (a `minLength`) may refuse a valid string; its format never does.
        assert_eq!(refused, !valid, "{}: {found:?}", case["name"]);
        n += 1;
    }
    assert_eq!(seen.len(), 8);
    assert!(n >= 100, "{n}");
}

#[test]
fn an_unknown_format_is_a_named_error_never_silently_accepted() {
    let schema = json!({"type": "string", "format": "email"});
    assert_eq!(
        validate_against(&schema, &json!("a@b")),
        Verdict::Invalid(vec!["/ uses the unknown format \"email\"".to_owned()])
    );
    // It is the schema's fault, so it is found whatever the value is, and no combinator hides it.
    assert!(matches!(
        validate_against(&json!({"format": "email"}), &json!(1)),
        Verdict::Invalid(_)
    ));
}

#[test]
fn a_schema_with_pattern_is_refused_as_unsupported_whatever_the_value() {
    let schema = json!({"type": "string", "pattern": "^a"});
    for value in [json!("abc"), json!("b"), json!(1)] {
        let Verdict::Invalid(errors) = validate_against(&schema, &value) else {
            panic!("{value}")
        };
        assert!(
            errors
                .iter()
                .any(|e| e.contains("pattern") && e.contains("not supported")),
            "{errors:?}"
        );
    }
}

#[test]
fn a_run_with_a_record_that_failed_validation_still_folds_and_carries_the_defect() {
    // Owner's ruling (2026-12-02): an invalid record is a verdict on its contract, not a line missing.
    let l = load_lines(&[end(RUN, "1", "4", "\"x\"")]);
    let b = only(&l);
    assert!(b.foldable());
    assert_eq!(
        b.defects.iter().map(|d| d.code).collect::<Vec<_>>(),
        vec![DefectCode::RecordInvalid]
    );
}

// ---- RD-120, RD-124: numbers kept as written -----------------------------------------------------------

#[test]
fn rd_120h_the_digits_that_went_in_come_out_unquoted() {
    let digits = [
        "9007199254740992",
        "9007199254740993",
        "-9007199254740993",
        "18446744073709551615",
        "170141183460469231731687303715884105727",
        "-1",
        "0",
        "9007199254740991",
    ];
    let big = format!("1{}", "0".repeat(400));
    for d in digits.iter().copied().chain(std::iter::once(big.as_str())) {
        let l = load_lines(&[result(RUN, 1, &format!("[{d},{{\"v\":{d}}}]"))]);
        let v = &only(&l).records[0].value["value"];
        assert_eq!(v.to_string(), format!("[{d},{{\"v\":{d}}}]"));
    }
}

#[test]
fn rd_124_the_numeric_corpus_is_held_as_the_corpus_pins() {
    let text = std::fs::read_to_string(format!("{REPO}/conformance/numbers/cases.jsonl")).unwrap();
    let (mut exact, mut unrepresentable) = (0, 0);
    for case in text.lines() {
        let case: Value = serde_json::from_str(case).unwrap();
        let token = case["text"].as_str().unwrap();
        let l = load_lines(&[result(RUN, 1, token)]);
        let b = only(&l);
        assert_eq!(b.records.len(), 1, "{}", case["id"]);
        assert_eq!(b.defects.len(), 0, "{}", case["id"]);
        let got = &b.records[0].value["value"];
        if case["outcome"] == "exact" {
            exact += 1;
            // The loaded value states the same value as the corpus's `emit`.
            let emit: Value = serde_json::from_str(case["emit"].as_str().unwrap()).unwrap();
            assert!(
                parley_vous_core::read::values_agree(got, &emit),
                "{}: {got} against {emit}",
                case["id"]
            );
        } else {
            unrepresentable += 1;
            // The core holds numbers as text: what a double cannot hold is held as it was written.
            let tokens: Vec<_> = case["tokens"]
                .as_array()
                .unwrap()
                .iter()
                .map(|t| t.as_str().unwrap().to_owned())
                .collect();
            assert_ne!(tokens.len(), 0);
            for t in &tokens {
                assert!(
                    parley_vous_core::number::value_key(t).is_some(),
                    "{}: {t}",
                    case["id"]
                );
            }
            let written: Value = serde_json::from_str(token).unwrap();
            assert!(
                parley_vous_core::read::values_agree(got, &written),
                "{}",
                case["id"]
            );
        }
    }
    assert_eq!((exact, unrepresentable), (39, 11));
}

/// The time one linear pass over `tokens` takes on this machine, now: parsing each as JSON. The
/// bounded-time tests below compare their work with it instead of with a clock on the wall, so a
/// loaded machine slows the measure and the baseline alike, and only an algorithm whose cost
/// grows with the value of an exponent (a billion zeros written out) fails: that costs thousands
/// of times a parse, and the budget is [`LINEAR_BUDGET`] times it.
fn linear_baseline(tokens: &[&str]) -> std::time::Duration {
    let started = std::time::Instant::now();
    for token in tokens {
        let _ = serde_json::from_str::<Value>(token);
    }
    started.elapsed().max(std::time::Duration::from_millis(1))
}

/// How many times a linear pass the exact decisions may cost: a handful of passes over the digits
/// and the evaluation of a few keywords, with a wide margin for noise. An expansion of
/// `1e1000000000` is a thousand times past it.
const LINEAR_BUDGET: u32 = 500;

#[test]
fn rd_120i_a_number_of_any_size_is_judged_in_bounded_time() {
    let tokens = [
        "1e1000000000",
        "-1e1000000000",
        "1e-1000000000",
        &"1".repeat(2_000_000),
        &format!("{}.5", "1".repeat(2_000_000)),
        &format!("1e{}", "9".repeat(400)),
    ];
    let baseline = linear_baseline(&tokens);
    let started = std::time::Instant::now();
    for token in tokens {
        assert!(parley_vous_core::number::value_key(token).is_some());
    }
    let took = started.elapsed();
    assert!(
        took < baseline * LINEAR_BUDGET,
        "{took:?} against {baseline:?}"
    );
}

#[test]
fn a_prohibited_keyword_is_a_schema_error_no_combinator_can_invert_or_hide() {
    let value = json!("abc");
    let cases = [
        json!({"pattern": "^a"}),
        json!({"not": {"pattern": "^zzz"}}),
        json!({"anyOf": [{"pattern": "^a"}, {"type": "string"}]}),
        json!({"oneOf": [{"type": "string"}, {"properties": {"x": {"pattern": "^a"}}}]}),
        json!({"if": {"pattern": "^a"}, "then": {}, "else": {}}),
        json!({"allOf": [{"items": {"pattern": "a"}}]}),
        json!({"properties": {"a": {"not": {"pattern": "^q"}}}}),
    ];
    for schema in cases {
        for v in [&value, &json!(1), &json!({"a": "x"})] {
            let Verdict::Invalid(errors) = validate_against(&schema, v) else {
                panic!("{schema} {v}")
            };
            assert!(
                errors
                    .iter()
                    .any(|e| e.contains("pattern") && e.contains("not supported")),
                "{schema}: {errors:?}"
            );
        }
    }
    // A property named `pattern`, and a constant that holds the word, are data and not the keyword.
    assert_eq!(
        validate_against(
            &json!({"properties": {"pattern": {"type": "string"}}}),
            &json!({"pattern": "x"})
        ),
        Verdict::Valid
    );
    assert_eq!(
        validate_against(&json!({"const": {"pattern": 1}}), &json!({"pattern": 1})),
        Verdict::Valid
    );
    // An unknown format is a schema error the same way.
    for schema in [
        json!({"not": {"format": "email"}}),
        json!({"anyOf": [{"format": "email"}, true]}),
    ] {
        assert!(
            matches!(
                validate_against(&schema, &json!("a@b")),
                Verdict::Invalid(_)
            ),
            "{schema}"
        );
        assert!(
            matches!(validate_against(&schema, &json!(1)), Verdict::Invalid(_)),
            "{schema}"
        );
    }
}

#[test]
fn additional_properties_stays_undecided_when_a_pattern_properties_decides_coverage() {
    let schema = json!({"patternProperties": {"^x": {}}, "additionalProperties": false});
    assert!(matches!(
        validate_against(&schema, &json!({"x": 1})),
        Verdict::Undecided(_)
    ));
    assert!(matches!(
        validate_against(&schema, &json!({"y": 1})),
        Verdict::Undecided(_)
    ));
    let schema =
        json!({"patternProperties": {"^x": {}}, "additionalProperties": {"type": "string"}});
    assert!(matches!(
        validate_against(&schema, &json!({"x": 1})),
        Verdict::Undecided(_)
    ));
    // With nothing extra, and with no patternProperties, it is decided as before.
    assert!(matches!(
        validate_against(&json!({"additionalProperties": false}), &json!({"x": 1})),
        Verdict::Invalid(_)
    ));
    assert_eq!(
        validate_against(
            &json!({"additionalProperties": false, "properties": {"x": {}}}),
            &json!({"x": 1})
        ),
        Verdict::Valid
    );
}

/// The exact variant of a verdict, so a test says which, not only whether it is valid.
fn variant(v: &Verdict) -> &'static str {
    match v {
        Verdict::Valid => "valid",
        Verdict::Invalid(_) => "invalid",
        Verdict::Undecided(_) => "undecided",
    }
}

#[test]
fn large_numbers_are_decided_by_numeric_constraints_in_bounded_time() {
    let huge_digits = "1".repeat(2_000_000);
    let huge_fraction = format!("{}.5", "1".repeat(2_000_000));
    let long_exponent = format!("1e{}", "9".repeat(400));
    let negative_long_exponent = format!("-{long_exponent}");
    let at_most_five = json!({"type": "integer", "maximum": 5});
    let multiple_of_three = json!({"multipleOf": 3});
    let multiple_of_ten = json!({"multipleOf": 10});
    let multiple_of_one = json!({"multipleOf": 1});
    let forty_nines = format!("1e-{}", "9".repeat(40));
    let cases: Vec<(&Value, &str, &str)> = vec![
        (&at_most_five, "1e1000000000", "invalid"),
        (&at_most_five, "-1e1000000000", "valid"),
        (&at_most_five, "1e-1000000000", "invalid"),
        (&at_most_five, &huge_digits, "invalid"),
        (&at_most_five, &huge_fraction, "invalid"),
        (&at_most_five, &long_exponent, "invalid"),
        (&at_most_five, &negative_long_exponent, "valid"),
        // The positive shift limit: a million places is decided, a million and one is not.
        (&multiple_of_ten, "1e1000000", "valid"),
        (&multiple_of_three, "1e1000000", "invalid"),
        (&multiple_of_three, "1e1000001", "undecided"),
        (&multiple_of_three, "1e1000000000", "undecided"),
        // A negative shift is decided whatever its size, up to 36 digits of exponent: a number with
        // a fraction is no multiple of 1.
        (&multiple_of_one, "1e-1000001", "invalid"),
        (&multiple_of_one, "1e-1000000000", "invalid"),
        (&multiple_of_one, "0e-1000001", "valid"),
        (
            &multiple_of_one,
            "-1e-9999999999999999999999999999999999",
            "invalid",
        ),
        // Past 36 digits of exponent it is not decided.
        (&multiple_of_one, &forty_nines, "undecided"),
    ];
    let tokens: Vec<&str> = cases.iter().map(|(_, token, _)| *token).collect();
    let baseline = linear_baseline(&tokens);
    let parsed: Vec<Value> = tokens
        .iter()
        .map(|t| serde_json::from_str(t).unwrap())
        .collect();
    let started = std::time::Instant::now();
    for ((schema, token, want), v) in cases.into_iter().zip(&parsed) {
        let verdict = validate_against(schema, v);
        assert_eq!(
            variant(&verdict),
            want,
            "{schema} {}: {verdict:?}",
            token.chars().take(30).collect::<String>()
        );
    }
    let took = started.elapsed();
    assert!(
        took < baseline * LINEAR_BUDGET,
        "{took:?} against {baseline:?}"
    );
}

#[test]
fn a_format_or_pattern_inside_an_annotation_is_data_not_a_keyword() {
    let value = json!("a");
    for schema in [
        json!({"type": "string", "x-display": {"format": "email"}}),
        json!({"type": "string", "x-display": {"pattern": "^a"}}),
        json!({"type": "string", "x-list": [{"format": "email"}, {"pattern": "a"}]}),
        json!({"properties": {"p": {"type": "string", "x-note": {"format": "email"}}}}),
        json!({"anyOf": [{"type": "string", "title": {"format": "email"}}]}),
        json!({"type": "string", "description": "format", "default": {"pattern": "x"}, "examples": [{"format": "z"}]}),
        json!({"$comment": {"format": "email"}, "type": "string"}),
    ] {
        assert_eq!(
            validate_against(&schema, &value),
            Verdict::Valid,
            "{schema}"
        );
    }
    // The positions that are subschemas are still searched.
    for schema in [
        json!({"properties": {"p": {"format": "email"}}}),
        json!({"items": {"format": "email"}}),
        json!({"allOf": [{"anyOf": [{"not": {"if": {"then": {"format": "email"}}}}]}]}),
        json!({"$defs": {"d": {"pattern": "a"}}}),
        json!({"dependentSchemas": {"a": {"pattern": "a"}}}),
        json!({"propertyNames": {"format": "email"}}),
    ] {
        assert!(
            matches!(validate_against(&schema, &value), Verdict::Invalid(_)),
            "{schema}"
        );
    }
}

/// For each subschema keyword the table says the evaluator descends into: a schema and a value that
/// fail only if it does.
fn descent_case(keyword: &str) -> (Value, Value) {
    let strings = json!({"type": "string"});
    match keyword {
        "properties" => (json!({"properties": {"a": strings}}), json!({"a": 1})),
        "additionalProperties" => (json!({"additionalProperties": strings}), json!({"a": 1})),
        "items" => (json!({"items": strings}), json!([1])),
        "prefixItems" => (json!({"prefixItems": [strings]}), json!([1])),
        "not" => (json!({"not": strings}), json!("x")),
        // `then` is evaluated with the `if` that selects it.
        "if" | "then" => (json!({"if": true, "then": strings}), json!(1)),
        "else" => (json!({"if": false, "else": strings}), json!(1)),
        "allOf" => (json!({"allOf": [strings]}), json!(1)),
        "anyOf" => (json!({"anyOf": [strings]}), json!(1)),
        "oneOf" => (json!({"oneOf": [strings]}), json!(1)),
        other => panic!(
            "the table says the evaluator descends into {other}, and this test has no case for it"
        ),
    }
}

/// A schema holding `sub` at the table position `keyword`, in the shape the table says.
fn schema_at(keyword: &str, shape: Shape, sub: &Value) -> Value {
    let held = match shape {
        Shape::Named => json!({"a": sub}),
        Shape::Single | Shape::SingleOrListed => sub.clone(),
        Shape::Listed => json!([sub]),
    };
    json!({ keyword: held })
}

#[test]
fn a_pattern_at_every_table_position_is_refused_through_validate_against() {
    let bad = json!({"pattern": "^a"});
    let mut n = 0;
    for (keyword, shape, _) in positions() {
        for value in [json!("abc"), json!(1), json!({"a": [1]})] {
            let verdict = validate_against(&schema_at(keyword, shape, &bad), &value);
            let Verdict::Invalid(errors) = verdict else {
                panic!("{keyword}: {verdict:?}")
            };
            assert!(
                errors
                    .iter()
                    .any(|e| e.contains("pattern") && e.contains("not supported")),
                "{keyword}: {errors:?}"
            );
        }
        n += 1;
    }
    assert!(n >= 20, "{n}");
}

#[test]
fn the_table_says_exactly_what_the_evaluator_does_with_each_position() {
    for (keyword, shape, treatment) in positions() {
        match treatment {
            Treatment::Descends => {
                let (schema, value) = descent_case(keyword);
                assert!(
                    matches!(validate_against(&schema, &value), Verdict::Invalid(_)),
                    "{keyword}: a failing subschema is not reached"
                );
            }
            Treatment::Undecided => {
                // A subschema that would refuse the value, at a position the evaluator does not
                // evaluate: the verdict is undecided, never valid and never invalid.
                let schema = schema_at(keyword, shape, &json!({"type": "string"}));
                let verdict = validate_against(&schema, &json!(1));
                assert!(
                    matches!(verdict, Verdict::Undecided(_)),
                    "{keyword}: {verdict:?}"
                );
            }
            Treatment::DefinitionsOnly => {
                let schema = schema_at(keyword, shape, &json!({"type": "string"}));
                assert_eq!(
                    validate_against(&schema, &json!(1)),
                    Verdict::Valid,
                    "{keyword}"
                );
            }
        }
    }
    // The three treatments are all in use.
    let treatments: std::collections::BTreeSet<String> =
        positions().map(|(_, _, t)| format!("{t:?}")).collect();
    assert_eq!(treatments.len(), 3, "{treatments:?}");
}

#[test]
fn then_and_else_are_rows_of_the_table_that_descend() {
    for keyword in ["then", "else"] {
        assert!(
            positions().any(|(k, _, t)| k == keyword && t == Treatment::Descends),
            "{keyword}"
        );
    }
}

#[test]
fn the_bots_exact_examples_at_the_current_head() {
    // number.rs: rest * 10 overflow (fixed in the round-1 commit; the exact example).
    let divisor = "99999999999999999999999999999999999999";
    assert_eq!(
        parley_vous_core::number::is_multiple_of(
            "499999999999999999999999999999999999995",
            divisor
        ),
        Some(true)
    );
    let schema: Value = serde_json::from_str(&format!("{{\"multipleOf\":{divisor}}}")).unwrap();
    let value: Value = serde_json::from_str("499999999999999999999999999999999999995").unwrap();
    assert_eq!(validate_against(&schema, &value), Verdict::Valid);
    // patternProperties beside additionalProperties: undecided, not invalid.
    assert!(matches!(
        validate_against(
            &json!({"patternProperties": {"^x": {}}, "additionalProperties": false}),
            &json!({"x": 1})
        ),
        Verdict::Undecided(_)
    ));
    // An annotation holding a `format` at the top of the schema is data.
    assert_eq!(
        validate_against(
            &json!({"type": "string", "x-note": {"format": "email"}}),
            &json!("hello")
        ),
        Verdict::Valid
    );
    assert_eq!(
        validate_against(
            &json!({"type": "string", "x-note": {"pattern": "^a"}}),
            &json!("hello")
        ),
        Verdict::Valid
    );
}

fn num(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

#[test]
fn a_size_bound_is_decided_by_its_exact_value_whatever_its_spelling() {
    let beyond = "18446744073709551616";
    // (keyword, an instance of the right type, empty or short)
    let instances = [
        ("minLength", json!("")),
        ("maxLength", json!("abc")),
        ("minItems", json!([])),
        ("maxItems", json!([1, 2, 3])),
        ("minProperties", json!({})),
        ("maxProperties", json!({"a": 1})),
    ];
    for (keyword, instance) in &instances {
        let min = keyword.starts_with("min");
        for spelling in [beyond, "1e30", "100000000000000000000.0"] {
            let schema = json!({ *keyword: num(spelling) });
            let verdict = validate_against(&schema, instance);
            if min {
                assert!(
                    matches!(verdict, Verdict::Invalid(_)),
                    "{keyword} {spelling}"
                );
            } else {
                assert_eq!(verdict, Verdict::Valid, "{keyword} {spelling}");
            }
        }
        // A whole number written with a fraction or an exponent is the same bound.
        for spelling in ["1.0", "1e0", "0.1e1", "10e-1"] {
            let schema = json!({ *keyword: num(spelling) });
            let verdict = validate_against(&schema, instance);
            let expect_invalid = *keyword != "maxProperties";
            assert_eq!(
                matches!(verdict, Verdict::Invalid(_)),
                expect_invalid,
                "{keyword} {spelling}: {verdict:?}"
            );
        }
        // A bound that is not a non-negative whole number is a fault in the schema.
        for spelling in ["-1", "1.5", "1e-1", "\"3\"", "null"] {
            let schema = json!({ *keyword: num(spelling) });
            let verdict = validate_against(&schema, instance);
            let Verdict::Invalid(errors) = verdict else {
                panic!("{keyword} {spelling}: {verdict:?}")
            };
            assert!(
                errors
                    .iter()
                    .any(|e| e.contains(keyword) && e.contains("non-negative integer")),
                "{keyword} {spelling}: {errors:?}"
            );
        }
    }
}

#[test]
fn a_size_bound_fault_is_found_inside_a_combinator_too() {
    let schema = json!({"anyOf": [{"minLength": 1.5}, {}]});
    assert!(matches!(
        validate_against(&schema, &json!("a")),
        Verdict::Invalid(_)
    ));
}

#[test]
fn items_applies_only_after_the_prefix() {
    let schema = json!({"prefixItems": [{}], "items": false});
    assert_eq!(validate_against(&schema, &json!([1])), Verdict::Valid);
    assert_eq!(validate_against(&schema, &json!([])), Verdict::Valid);
    assert!(matches!(
        validate_against(&schema, &json!([1, 2])),
        Verdict::Invalid(_)
    ));
    let schema = json!({"prefixItems": [{"type": "string"}, {"type": "integer"}], "items": {"type": "boolean"}});
    assert_eq!(
        validate_against(&schema, &json!(["a", 1, true])),
        Verdict::Valid
    );
    assert!(matches!(
        validate_against(&schema, &json!([1, 1, true])),
        Verdict::Invalid(_)
    ));
    assert!(matches!(
        validate_against(&schema, &json!(["a", 1, 2])),
        Verdict::Invalid(_)
    ));
    // Without items, the prefix alone; a short array is fine.
    let schema = json!({"prefixItems": [{"type": "string"}, {"type": "integer"}]});
    assert_eq!(validate_against(&schema, &json!(["a"])), Verdict::Valid);
    assert!(matches!(
        validate_against(&schema, &json!(["a", "b"])),
        Verdict::Invalid(_)
    ));
}

#[test]
fn a_malformed_prefix_items_is_a_schema_fault_whatever_wraps_it() {
    for held in [
        json!([null]),
        json!("x"),
        json!({}),
        json!([1]),
        json!(null),
    ] {
        for wrap in 0..3 {
            let inner = json!({"prefixItems": held, "items": false});
            let schema = match wrap {
                0 => inner,
                1 => json!({"anyOf": [inner, {}]}),
                _ => json!({"not": {"not": inner}}),
            };
            let verdict = validate_against(&schema, &json!([1]));
            let Verdict::Invalid(errors) = verdict else {
                panic!("{schema}: {verdict:?}")
            };
            assert!(
                errors
                    .iter()
                    .any(|e| e.contains("prefixItems") && e.contains("schema")),
                "{schema}: {errors:?}"
            );
        }
    }
}

#[test]
fn every_table_position_must_hold_the_shape_the_table_declares() {
    for (keyword, shape, _) in positions() {
        let malformed: Vec<Value> = match shape {
            Shape::Named => vec![json!([]), json!("x"), json!({"a": 1}), json!({"a": null})],
            Shape::Single => vec![json!(1), json!("x"), json!(null), json!([{}])],
            Shape::Listed => vec![json!({}), json!("x"), json!([1]), json!([null])],
            Shape::SingleOrListed => vec![json!(1), json!("x"), json!(null), json!([1])],
        };
        for held in malformed {
            let schema = json!({ keyword: held });
            let verdict = validate_against(&schema, &json!(1));
            let Verdict::Invalid(errors) = verdict else {
                panic!("{schema}: {verdict:?}")
            };
            assert!(
                errors.iter().any(|e| e.contains(keyword)),
                "{schema}: {errors:?}"
            );
        }
        // And the right shape is accepted.
        let good = schema_at(keyword, shape, &json!({}));
        if let Verdict::Invalid(errors) = validate_against(&good, &json!(1)) {
            assert!(
                !errors.iter().any(|e| e.contains("that is not")),
                "{good}: {errors:?}"
            );
        }
    }
    let schema = json!({"allOf": [1]});
    assert!(matches!(
        validate_against(&schema, &json!(1)),
        Verdict::Invalid(_)
    ));
}

#[test]
fn items_as_a_tuple_is_undecided_and_as_one_schema_is_decided() {
    // Independent of the table's entry: the tuple form is well formed and not decided here.
    assert!(matches!(
        validate_against(&json!({"items": [{}]}), &json!([1])),
        Verdict::Undecided(_)
    ));
    assert_eq!(
        validate_against(&json!({"items": {}}), &json!([1])),
        Verdict::Valid
    );
    assert!(matches!(
        validate_against(&json!({"items": {"type": "string"}}), &json!([1])),
        Verdict::Invalid(_)
    ));
    assert!(
        positions().any(|(k, s, _)| k == "items" && s == Shape::SingleOrListed),
        "items holds a schema or a tuple"
    );
}

#[test]
fn folded_record_derives_pair_from_retained_schema() {
    let without_schema = format!(
        "{{\"event\":\"end\",\"t\":1,\"seq\":1,\"run\":\"{RUN}\",\"producer\":{{\"tool\":\"t\",\"v\":\"0.1.0\",\"hostname\":\"localhost\"}},\"status\":0,\"receipt\":\"/p\",\"redacted\":false}}"
    );
    let with_schema = ok_end(RUN, 1);

    let l = load_lines(&[without_schema, with_schema]);
    let rec = &only(&l).records[0];
    assert_eq!(rec.copies, 2);
    assert_eq!(rec.pair, PairStatus::Shipped);
    assert!(
        matches!(&rec.validation, Validation::Validated { schema } if schema.id == "parley-vous.end" && schema.version == "1.0.0"),
        "expected Validated(parley-vous.end@1.0.0), got {:?}",
        rec.validation
    );
}

#[test]
fn folded_record_preserves_first_copy_schema_pair_precedence() {
    let first = ok_end(RUN, 1);
    let conflicting = first.replace("\"1.0.0\"", "\"9.9.9\"");

    let l = load_lines(&[first, conflicting]);
    let bundle = only(&l);
    let rec = &bundle.records[0];
    assert_eq!(rec.copies, 2);
    assert_eq!(rec.pair, PairStatus::Shipped);
    assert!(
        matches!(&rec.validation, Validation::Validated { schema } if schema.id == "parley-vous.end" && schema.version == "1.0.0"),
        "expected first-copy Validated(parley-vous.end@1.0.0), got {:?}",
        rec.validation
    );
    assert!(
        bundle
            .defects
            .iter()
            .any(|d| d.code == DefectCode::CopiesDisagree),
        "expected CopiesDisagree defect, got {:?}",
        bundle.defects
    );
}
