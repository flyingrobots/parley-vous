//! The schema evaluator the writer holds a tool's declared pair to (spec §4.2, §4.5), which is the
//! reader's evaluator in `schema/`, plus the subset a declared schema may use. Oracle: the
//! TypeScript writer's rows PE-1b, PE-31a-d and PE-35h (`docs/topics/parley-emit/test-plan.md`),
//! where the specification does not differ: there is no regular expression in the core (owner
//! ruling of 2026-12-02), so a `pattern` is "cannot evaluate" however the TypeScript engine reads
//! it, and a schema document keeps every number as written, so a bound beyond 2^53 is decided
//! exactly and not "unchecked".

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

use parley_vous_core::read::{Verdict, validate_against};
use parley_vous_core::schema::{Declared, WRITER_KEYWORDS, evaluate_declared, subset_gap};
use serde_json::Value;

fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

fn declared(schema: &str, record: &str) -> Declared {
    evaluate_declared(&json(schema), &json(record))
}

fn invalid(schema: &str, record: &str) -> (Vec<String>, Vec<String>) {
    match declared(schema, record) {
        Declared::Invalid {
            errors, pointers, ..
        } => (errors, pointers),
        other => panic!("expected Invalid, got {other:?}"),
    }
}

fn gaps(schema: &str, record: &str) -> Vec<String> {
    match declared(schema, record) {
        Declared::Undecided { gaps } => gaps,
        other => panic!("expected Undecided, got {other:?}"),
    }
}

// PE-1b

const COUNT: &str = r#"{"type":"object","required":["event","count"],
    "properties":{"event":{"const":"result"},"count":{"type":"integer","minimum":0},
    "note":{"type":["string","null"],"maxLength":8}},"additionalProperties":false}"#;

#[test]
fn a_tool_owned_result_that_satisfies_its_declared_schema_is_valid() {
    assert_eq!(
        declared(COUNT, r#"{"event":"result","count":3,"note":null}"#),
        Declared::Valid
    );
}

#[test]
fn a_tool_owned_result_that_breaks_its_declared_schema_is_invalid_and_says_where() {
    let (errors, pointers) = invalid(COUNT, r#"{"event":"result","count":-1,"note":"too long!"}"#);
    assert_eq!(errors.len(), 2);
    assert_eq!(pointers, ["/count", "/note"]);
    let (_, pointers) = invalid(COUNT, r#"{"event":"result"}"#);
    assert_eq!(
        pointers,
        ["/count"],
        "a missing member is named by the member"
    );
    let (_, pointers) = invalid(COUNT, r#"{"event":"result","count":1,"x":1,"y":2}"#);
    assert_eq!(pointers, ["/x", "/y"], "each disallowed member");
    let (_, pointers) = invalid(COUNT, r#"{"event":"result","count":"1"}"#);
    assert_eq!(pointers, ["/count"]);
}

#[test]
fn null_is_a_type_and_is_not_an_integer() {
    let (_, pointers) = invalid(COUNT, r#"{"event":"result","count":null}"#);
    assert_eq!(pointers, ["/count"]);
    assert_eq!(declared(r#"{"type":"null"}"#, "null"), Declared::Valid);
    assert_eq!(
        declared(r#"{"type":["integer","null"]}"#, "null"),
        Declared::Valid
    );
}

#[test]
fn a_pointer_escapes_the_two_characters_a_name_can_hold() {
    let schema = r#"{"properties":{"a/b":{"properties":{"c~d":{"type":"string"}}}}}"#;
    let (_, pointers) = invalid(schema, r#"{"a/b":{"c~d":1}}"#);
    assert_eq!(pointers, ["/a~1b/c~0d"]);
}

#[test]
fn the_root_is_the_empty_pointer() {
    let (_, pointers) = invalid(r#"{"type":"object"}"#, "[]");
    assert_eq!(pointers, [""]);
}

#[test]
fn the_writer_asks_the_readers_evaluator_and_gets_its_answer() {
    // One evaluator: inside the subset the two entry points cannot disagree.
    let cases = [
        (COUNT, r#"{"event":"result","count":3}"#),
        (COUNT, r#"{"event":"result","count":-3}"#),
        (r#"{"anyOf":[{"type":"string"},{"minimum":3}]}"#, "2"),
        (r#"{"not":{"type":"null"}}"#, "null"),
        (
            r#"{"if":{"type":"string"},"then":{"minLength":2},"else":true}"#,
            r#""a""#,
        ),
        (r#"{"oneOf":[true,true]}"#, "1"),
        (r#"{"uniqueItems":true}"#, "[1,1.0]"),
        (r#"{"uniqueItems":true}"#, "[1,2]"),
    ];
    for (schema, record) in cases {
        assert_eq!(
            declared(schema, record).verdict(),
            validate_against(&json(schema), &json(record)),
            "{schema} {record}"
        );
    }
}

// PE-31a, 31b, 31c, 31d

/// The 22 schemas of PE-31a: the reviewed table, then a pattern no engine compiles, then keywords
/// whose value has the wrong shape. In the core none is evaluable, the first three included.
const TWENTY_TWO: [&str; 22] = [
    r#"{"properties":{"name":{"type":"string","pattern":"^\\p{Lu}"}}}"#,
    r#"{"properties":{"name":{"type":"string","pattern":"(?<=Z.*)d"}}}"#,
    r#"{"properties":{"name":{"type":"string","pattern":"(?i)^zed"}}}"#,
    r#"{"properties":{"name":{"enum":5}}}"#,
    r#"{"properties":{"name":{"pattern":"^(?i:zed)"}}}"#,
    r#"{"properties":{"name":{"pattern":"("}}}"#,
    r#"{"properties":{"name":{"pattern":5}}}"#,
    r#"{"required":5}"#,
    r#"{"properties":5}"#,
    r#"{"properties":{"name":{"type":5}}}"#,
    r#"{"properties":{"name":{"minLength":"x"}}}"#,
    r#"{"properties":{"name":{"maxLength":-1}}}"#,
    r#"{"properties":{"name":{"minimum":"x"}}}"#,
    r#"{"properties":{"name":{"anyOf":5}}}"#,
    r#"{"allOf":5}"#,
    r#"{"properties":{"name":{"items":5}}}"#,
    r#"{"properties":{"name":{"not":5}}}"#,
    r#"{"properties":{"name":{"format":5}}}"#,
    r#"{"properties":{"name":{"format":"email"}}}"#,
    r#"{"additionalProperties":5}"#,
    r#"{"properties":{"name":{"items":[{"type":"string"}]}}}"#,
    r#"{"required":[1]}"#,
];

const SECRET_RECORD: &str = r#"{"name":"Zed [redacted]"}"#;

#[test]
fn every_one_of_the_22_schemas_is_cannot_evaluate_and_none_panics() {
    for schema in TWENTY_TWO {
        let found = subset_gap(&json(schema));
        assert!(found.is_some(), "{schema}");
        for record in [SECRET_RECORD, "{}", "[]", "null", "5"] {
            let got = gaps(schema, record);
            assert_eq!(got.len(), 1, "{schema} {record}");
            assert_eq!(Some(&got[0]), found.as_ref(), "{schema}");
        }
    }
}

#[test]
fn a_gap_names_no_part_of_a_pattern_and_no_value_of_the_record() {
    for schema in TWENTY_TWO {
        for gap in gaps(schema, r#"{"name":"zq7kx9secret"}"#) {
            for fragment in ["zq7kx9secret", "p{Lu}", "(?i", "Z.*", "zed", "x\""] {
                assert!(!gap.contains(fragment), "{schema}: {gap}");
            }
        }
    }
}

#[test]
fn a_schema_outside_the_subset_is_undecided_even_when_the_record_would_fail() {
    let schema = r#"{"type":"string","pattern":"^a"}"#;
    assert_eq!(
        gaps(schema, "5").len(),
        1,
        "never Invalid on a schema the writer cannot read"
    );
}

#[test]
fn a_record_the_scrub_did_not_change_is_decided_the_same_way() {
    // 31b: the answer does not depend on whether the record was changed.
    for schema in TWENTY_TWO {
        assert_eq!(
            declared(schema, r#"{"name":"Zed"}"#),
            declared(schema, SECRET_RECORD)
        );
    }
}

#[test]
fn a_replacement_that_breaks_a_pattern_is_not_called_a_conflict() {
    // 31d: the engine of the TypeScript writer evaluates `^\p{Lu}` and so finds a conflict. The
    // core has no regular expression and says it cannot evaluate: it does not claim valid or invalid.
    let schema = r#"{"properties":{"name":{"pattern":"^\\p{Lu}"}}}"#;
    for record in [r#"{"name":"Zed"}"#, r#"{"name":"[redacted]"}"#] {
        assert!(matches!(
            declared(schema, record),
            Declared::Undecided { .. }
        ));
    }
}

#[test]
fn the_schema_of_a_declared_pair_may_use_every_keyword_of_the_subset() {
    let schema = r#"{"$schema":"https://json-schema.org/draft/2020-12/schema","$id":"x","$comment":"c",
        "title":"t","description":"d","examples":[1],"default":1,"deprecated":false,
        "type":"object","minProperties":0,"maxProperties":9,"required":[],
        "properties":{"a":{"allOf":[{"type":"integer"}],"oneOf":[{"minimum":0},{"maximum":-1}],
        "exclusiveMinimum":-5,"exclusiveMaximum":5,"enum":[1,2],"const":1}},
        "additionalProperties":{"type":"string","format":"json-pointer","maxLength":9,"minLength":0},
        "items":true,"minItems":0,"maxItems":1,"uniqueItems":true,"not":false,"anyOf":[true],
        "if":true,"then":true,"else":true}"#;
    assert_eq!(subset_gap(&json(schema)), None);
    assert_eq!(declared(schema, r#"{"a":1,"b":"/x"}"#), Declared::Valid);
}

#[test]
fn a_keyword_outside_the_subset_is_named_wherever_it_sits() {
    for keyword in [
        "$ref",
        "$defs",
        "contains",
        "multipleOf",
        "patternProperties",
        "dependentRequired",
        "prefixItems",
        "propertyNames",
        "unevaluatedProperties",
    ] {
        assert!(!WRITER_KEYWORDS.contains(&keyword), "{keyword}");
        let deep =
            format!(r#"{{"properties":{{"never":{{"anyOf":[{{"not":{{"{keyword}":1}}}}]}}}}}}"#);
        assert_eq!(subset_gap(&json(&deep)).as_deref(), Some(OUTSIDE), "{deep}");
        // The record does not carry `never`: it is still found.
        assert_eq!(gaps(&deep, "{}"), [OUTSIDE]);
    }
}

#[test]
fn the_format_names_are_the_seven_of_the_specification_and_are_decided() {
    let schema = r#"{"properties":{"d":{"format":"parley-vous-sha256"}}}"#;
    let ok = format!(r#"{{"d":"{}"}}"#, "a".repeat(64));
    assert_eq!(declared(schema, &ok), Declared::Valid);
    let (_, pointers) = invalid(schema, r#"{"d":"abc"}"#);
    assert_eq!(pointers, ["/d"]);
}

// PE-35h

#[test]
fn an_integer_beyond_the_safe_range_is_an_integer_and_a_number() {
    for kind in ["integer", "number"] {
        let schema = format!(r#"{{"type":"{kind}"}}"#);
        assert_eq!(declared(&schema, "9007199254740993"), Declared::Valid);
        assert_eq!(declared(&schema, "-18446744073709551616"), Declared::Valid);
    }
}

#[test]
fn bounds_are_decided_by_exact_comparison() {
    // A double reads 9007199254740993 as 9007199254740992.
    let max = r#"{"maximum":9007199254740992}"#;
    assert_eq!(declared(max, "9007199254740992"), Declared::Valid);
    assert!(matches!(
        declared(max, "9007199254740993"),
        Declared::Invalid { .. }
    ));
    let min = r#"{"exclusiveMinimum":9007199254740992}"#;
    assert!(matches!(
        declared(min, "9007199254740992"),
        Declared::Invalid { .. }
    ));
    assert_eq!(declared(min, "9007199254740993"), Declared::Valid);
    let below = r#"{"minimum":-9007199254740993}"#;
    assert!(matches!(
        declared(below, "-9007199254740994"),
        Declared::Invalid { .. }
    ));
    assert_eq!(declared(below, "-9007199254740993"), Declared::Valid);
    assert_eq!(declared(r#"{"exclusiveMaximum":10}"#, "9"), Declared::Valid);
    assert!(matches!(
        declared(r#"{"exclusiveMaximum":10}"#, "10"),
        Declared::Invalid { .. }
    ));
}

#[test]
fn a_bound_beyond_the_safe_range_is_decided_where_the_schema_states_it_exactly() {
    // The TypeScript writer holds a schema in doubles and says "unchecked"; the core holds the
    // number as written, so it need not.
    let max = r#"{"maximum":18446744073709551615}"#;
    assert_eq!(declared(max, "18446744073709551615"), Declared::Valid);
    assert!(matches!(
        declared(max, "18446744073709551616"),
        Declared::Invalid { .. }
    ));
    assert_eq!(declared(max, "9007199254740993"), Declared::Valid);
}

#[test]
fn const_and_enum_compare_an_integer_by_value() {
    assert_eq!(
        declared(r#"{"const":9007199254740993}"#, "9007199254740993"),
        Declared::Valid
    );
    assert!(matches!(
        declared(r#"{"const":9007199254740992}"#, "9007199254740993"),
        Declared::Invalid { .. }
    ));
    assert_eq!(declared(r#"{"const":5}"#, "5.0"), Declared::Valid);
    let schema = r#"{"enum":[1,18446744073709551615]}"#;
    assert_eq!(declared(schema, "18446744073709551615"), Declared::Valid);
    assert!(matches!(
        declared(schema, "18446744073709551614"),
        Declared::Invalid { .. }
    ));
}

#[test]
fn the_keywords_work_inside_any_of_not_items_and_properties() {
    let schema = r#"{"properties":{"p":{"items":{"anyOf":[{"maximum":9007199254740992},{"not":{"minimum":9007199254740994}}]}}}}"#;
    assert_eq!(
        declared(schema, r#"{"p":[9007199254740992,1]}"#),
        Declared::Valid
    );
    // 9007199254740993 is above the first branch and not below the second's complement.
    let (_, pointers) = invalid(schema, r#"{"p":[1,9007199254740995]}"#);
    assert_eq!(pointers, ["/p/1"]);
}

#[test]
fn cannot_evaluate_reaches_the_top_from_any_depth() {
    for schema in [
        r##"{"properties":{"a":{"items":{"anyOf":[{"$ref":"#/x"}]}}}}"##,
        r#"{"not":{"not":{"contains":{}}}}"#,
        r#"{"allOf":[{"properties":{"a":{"oneOf":[{"if":{"multipleOf":2}}]}}}]}"#,
    ] {
        assert!(
            matches!(declared(schema, r#"{"a":[1]}"#), Declared::Undecided { .. }),
            "{schema}"
        );
    }
}

#[test]
fn a_failed_const_does_not_name_the_values() {
    let (errors, _) = invalid(r#"{"const":9007199254740993}"#, "9007199254740995");
    assert!(
        errors.iter().all(|e| !e.contains("9007199254740")),
        "{errors:?}"
    );
}

#[test]
fn a_keyword_about_another_kind_of_value_says_nothing_about_an_integer() {
    let schema = r#"{"minLength":5,"maxLength":1,"minItems":9,"maxItems":0,"minProperties":3,
        "maxProperties":0,"format":"parley-vous-sha256","required":["a"],"items":false}"#;
    assert_eq!(declared(schema, "9007199254740993"), Declared::Valid);
}

#[test]
fn a_boolean_false_schema_rejects_and_true_accepts() {
    assert!(matches!(declared("false", "1"), Declared::Invalid { .. }));
    assert_eq!(declared("true", "1"), Declared::Valid);
    assert!(matches!(declared("5", "1"), Declared::Undecided { .. }));
    assert!(matches!(
        declared(r#"{"properties":{"a":false}}"#, r#"{"a":null}"#),
        Declared::Invalid { .. }
    ));
}

#[test]
fn the_reader_still_calls_a_pattern_a_fault_of_the_schema() {
    // The same evaluator, two policies: a shipped schema with a pattern is invalid, a declared one cannot be evaluated.
    let schema = json(r#"{"pattern":"^a"}"#);
    assert!(matches!(
        validate_against(&schema, &json(r#""a""#)),
        Verdict::Invalid(_)
    ));
    assert!(matches!(
        evaluate_declared(&schema, &json(r#""a""#)),
        Declared::Undecided { .. }
    ));
}

const OUTSIDE: &str = "a keyword outside the subset";
const DIALECT: &str = "a dialect this writer does not support";
const SENTINEL: &str = "zq7kx9sentinel";

#[test]
fn only_the_2020_12_dialect_is_evaluated() {
    let ok = r#"{"$schema":"https://json-schema.org/draft/2020-12/schema","type":"integer"}"#;
    assert_eq!(declared(ok, "1"), Declared::Valid);
    // Draft 6 gives `if` and `then` no assertion: the core would reject every instance.
    let draft6 = r#"{"$schema":"http://json-schema.org/draft-06/schema#","if":true,"then":false}"#;
    assert_eq!(gaps(draft6, "1"), [DIALECT]);
    for bad in [
        r#"{"$schema":"http://json-schema.org/draft-07/schema#"}"#,
        r#"{"$schema":5}"#,
        r#"{"$schema":null}"#,
        r#"{"$schema":"https://json-schema.org/draft/2020-12/schema#"}"#,
        r#"{"properties":{"a":{"$schema":"http://json-schema.org/draft-04/schema#"}}}"#,
        r#"{"anyOf":[{"not":{"$schema":["x"]}}]}"#,
    ] {
        assert_eq!(gaps(bad, "{}"), [DIALECT], "{bad}");
    }
    assert_eq!(
        declared(r#"{"type":"string"}"#, r#""a""#),
        Declared::Valid,
        "no $schema is the default"
    );
}

#[test]
fn a_gap_never_quotes_the_schema() {
    let named =
        |keyword: &str, value: &str| format!(r#"{{"properties":{{"a":{{"{keyword}":{value}}}}}}}"#);
    let schemas = [
        named("format", &format!(r#""{SENTINEL}""#)),
        named(SENTINEL, "1"),
        named("$schema", &format!(r#""{SENTINEL}""#)),
        named("type", &format!(r#"["{SENTINEL}"]"#)),
        format!(r#"{{"properties":{{"{SENTINEL}":{{"enum":5}}}}}}"#),
        format!(r#"{{"properties":{{"{SENTINEL}":{{"format":"{SENTINEL}"}}}}}}"#),
        format!(r#"{{"required":["{SENTINEL}",1]}}"#),
    ];
    for schema in schemas {
        let found = subset_gap(&json(&schema)).unwrap();
        assert!(!found.contains(SENTINEL), "{schema}: {found}");
        for gap in gaps(&schema, &format!(r#"{{"a":1,"{SENTINEL}":1}}"#)) {
            assert!(!gap.contains(SENTINEL), "{schema}: {gap}");
        }
    }
}

#[test]
fn an_unknown_format_is_a_fixed_diagnostic() {
    let gap = subset_gap(&json(r#"{"format":"email"}"#)).unwrap();
    assert!(!gap.contains("email"), "{gap}");
}

#[test]
fn the_reader_has_one_violation_per_failing_object_and_the_writer_one_pointer_per_member() {
    let schema = json(r#"{"properties":{"a":{}},"additionalProperties":false}"#);
    let record = json(r#"{"a":1,"x":1,"y":2,"z":3}"#);
    let Verdict::Invalid(sentences) = validate_against(&schema, &record) else {
        panic!()
    };
    assert_eq!(sentences, ["/ must NOT have additional properties"]);
    let Declared::Invalid { pointers, .. } = evaluate_declared(&schema, &record) else {
        panic!()
    };
    assert_eq!(pointers, ["/x", "/y", "/z"]);
}

fn locations(schema: &str, record: &str) -> Vec<String> {
    match declared(schema, record) {
        Declared::Invalid { locations, .. } => locations,
        other => panic!("expected Invalid, got {other:?}"),
    }
}

#[test]
fn a_schema_location_escapes_a_property_name_as_a_pointer_token() {
    let found = locations(r#"{"properties":{"a/b~c":{"const":1}}}"#, r#"{"a/b~c":2}"#);
    assert_eq!(found, ["/properties/a~1b~0c"]);
}

#[test]
fn a_property_named_like_a_path_cannot_take_the_location_of_a_real_branch() {
    let named = locations(
        r#"{"properties":{"x/allOf/0":{"const":1}}}"#,
        r#"{"x/allOf/0":2}"#,
    );
    let real = locations(
        r#"{"properties":{"x":{"allOf":[{"const":1}]}}}"#,
        r#"{"x":2}"#,
    );
    assert_eq!(real, ["/properties/x/allOf/0"]);
    assert_ne!(named, real);
}

#[test]
fn an_empty_applicator_is_malformed_and_never_valid() {
    // JSON Schema 2020-12 requires allOf, anyOf and oneOf to hold at least one schema.
    for keyword in ["allOf", "anyOf", "oneOf"] {
        let schema = format!(r#"{{"{keyword}":[]}}"#);
        for record in ["{}", "1", "null", r#"{"a":[1]}"#] {
            assert_eq!(
                gaps(&schema, record),
                [format!("{keyword} that is an empty list")],
                "{schema} {record}"
            );
        }
        // At any depth.
        let nested = format!(r#"{{"properties":{{"a":{{"not":{{"{keyword}":[]}}}}}}}}"#);
        assert!(subset_gap(&json(&nested)).is_some(), "{nested}");
    }
    // A non-empty one is still decided.
    assert_eq!(declared(r#"{"allOf":[true]}"#, "1"), Declared::Valid);
}

// flyingrobots/parley-vous#817: uniqueItems in the writer declared-schema evaluator subset
// Oracle: JSON Schema Draft 2020-12 §6.4.3 (uniqueItems) and §4.2.2 (mathematical equality).

#[test]
fn unique_items_true_accepts_distinct_values_and_ignores_non_arrays() {
    let schema = r#"{"uniqueItems":true}"#;
    assert_eq!(subset_gap(&json(schema)), None);
    for record in [
        "[]",
        "[1]",
        r#"[1,"1",true,false,null,"null","",0]"#,
        "[9007199254740992,9007199254740993]",
        "[[1,2],[2,1]]",
        r#"[{"a":1},{"a":1,"b":2},{"b":1}]"#,
        r#"{"not":"an array"}"#,
        "42",
        r#""scalar""#,
        "null",
        "true",
    ] {
        assert_eq!(declared(schema, record), Declared::Valid, "{record}");
        assert_eq!(
            declared(schema, record).verdict(),
            validate_against(&json(schema), &json(record)),
            "{record}"
        );
    }
}

#[test]
fn unique_items_true_rejects_duplicates_under_json_schema_equality() {
    let root_schema = r#"{"uniqueItems":true}"#;
    let nested_schema =
        r#"{"type":"object","properties":{"tags":{"type":"array","uniqueItems":true}}}"#;
    let duplicate_arrays = [
        "[1,1]",
        "[1,1.0]",
        "[-0,0]",
        "[-0.0,0e5]",
        "[1e2,100]",
        "[9007199254740993,9007199254740993.0]",
        r#"[{"a":1,"b":2},{"b":2,"a":1.0}]"#,
        "[[1,2],[1.0,2]]",
        r#"["zq7kx9dup","zq7kx9dup"]"#,
        "[null,null]",
        "[true,true]",
    ];
    for array in duplicate_arrays {
        let (errors, pointers) = invalid(root_schema, array);
        assert_eq!(pointers, [""], "{array}");
        assert_eq!(errors.len(), 1, "{array}: {errors:?}");
        assert!(
            errors[0].contains("must NOT have duplicate items"),
            "{array}: {errors:?}"
        );
        assert!(
            !errors[0].contains("zq7kx9dup"),
            "duplicate values must not be quoted: {errors:?}"
        );
        assert_eq!(
            declared(root_schema, array).verdict(),
            validate_against(&json(root_schema), &json(array)),
            "{array}"
        );

        let wrapped = format!(r#"{{"tags":{array}}}"#);
        let (_, nested_pointers) = invalid(nested_schema, &wrapped);
        assert_eq!(nested_pointers, ["/tags"], "{wrapped}");
    }
}

#[test]
fn unique_items_false_allows_duplicate_items() {
    let schema = r#"{"uniqueItems":false}"#;
    assert_eq!(subset_gap(&json(schema)), None);
    for record in [
        "[1,1]",
        "[1,1.0]",
        r#"[{"a":1},{"a":1}]"#,
        r#"["dup","dup"]"#,
    ] {
        assert_eq!(declared(schema, record), Declared::Valid, "{record}");
        assert_eq!(
            declared(schema, record).verdict(),
            validate_against(&json(schema), &json(record)),
            "{record}"
        );
    }
}

#[test]
fn unique_items_non_boolean_is_undecided_without_quoting_schema() {
    let want = "uniqueItems that is not a boolean";
    for bad in [
        "1",
        r#""true""#,
        "null",
        "[]",
        "{}",
        &format!(r#""{SENTINEL}""#),
    ] {
        let schema = format!(r#"{{"uniqueItems":{bad}}}"#);
        assert_eq!(
            subset_gap(&json(&schema)).as_deref(),
            Some(want),
            "{schema}"
        );
        let found = gaps(&schema, "[1,2]");
        assert_eq!(found, [want], "{schema}");
        assert!(!found[0].contains(SENTINEL), "{schema}: {found:?}");

        let nested = format!(
            r#"{{"properties":{{"never":{{"anyOf":[{{"not":{{"uniqueItems":{bad}}}}}]}}}}}}"#
        );
        assert_eq!(
            subset_gap(&json(&nested)).as_deref(),
            Some(want),
            "{nested}"
        );
        assert_eq!(gaps(&nested, "{}"), [want], "{nested}");
    }
}

#[test]
fn unique_items_exact_number_object_and_combinator_vectors() {
    // Decimals colliding in IEEE-754 f64 remain distinct; mathematically equal spellings collide.
    assert_eq!(
        evaluate_declared(
            &json(r#"{"uniqueItems":true}"#),
            &json("[9007199254740992, 9007199254740993, 1e-400, 1e-401]")
        ),
        Declared::Valid
    );
    assert!(matches!(
        evaluate_declared(&json(r#"{"uniqueItems":true}"#), &json("[-0, 0.0e10]")),
        Declared::Invalid { .. }
    ));
    assert!(matches!(
        evaluate_declared(
            &json(r#"{"uniqueItems":true}"#),
            &json(r#"[{"a":1,"b":[1,2]}, {"b":[1.0,2.0],"a":1e0}]"#)
        ),
        Declared::Invalid { .. }
    ));
    // Distinct types (1 vs true, 0 vs false, "1" vs 1) are unique.
    assert_eq!(
        evaluate_declared(
            &json(r#"{"uniqueItems":true}"#),
            &json(r#"[1, true, 0, false, "1", null]"#)
        ),
        Declared::Valid
    );
    // Combinators (`not`, `anyOf`, `oneOf`, `if`/`then`/`else`) evaluate uniqueItems cleanly.
    assert_eq!(
        evaluate_declared(&json(r#"{"not":{"uniqueItems":true}}"#), &json("[1, 1.0]")),
        Declared::Valid
    );
    assert!(matches!(
        evaluate_declared(&json(r#"{"not":{"uniqueItems":true}}"#), &json("[1, 2]")),
        Declared::Invalid { .. }
    ));
    // Multi-error: maxItems failure does not short-circuit uniqueItems duplicate reporting.
    let multi = evaluate_declared(
        &json(r#"{"maxItems":2,"uniqueItems":true}"#),
        &json("[1, 2, 1]"),
    );
    match multi {
        Declared::Invalid { errors: errs, .. } => {
            assert!(
                errs.iter().any(|e| e.contains("more than 2 items")),
                "{errs:?}"
            );
            assert!(
                errs.iter()
                    .any(|e| e.contains("items ## 2 and 0 are identical")),
                "{errs:?}"
            );
        }
        other => panic!("expected Invalid with both maxItems and uniqueItems, got {other:?}"),
    }
}
