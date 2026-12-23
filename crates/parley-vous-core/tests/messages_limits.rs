//! What the generated message types do not guarantee, one test per behaviour.
//!
//! The types are what `wesley-parley-vous rust` makes of the schemas: a shape to read a line into
//! and write it from. They are not a validator, and they are not the schemas. Each test below pins
//! one place where a type refuses, accepts or reshapes a line differently from its schema, so a
//! change in the generator, the schemas or `serde_json` shows here, and so the core's rules know
//! what they must enforce themselves. `messages/mod.rs` and the CHANGELOG list the same behaviours
//! under "what these types do not guarantee"; this file is the evidence for that list. Nothing
//! here is a decision. The owner has ruled (2026-12-02), and spec §1.5 states, that a repeated member name is invalid, which `from_line` enforces, that an integer is at most 2^53-1 and written without a fraction or an exponent, so a spelling is refused by the `i64` fields, and a bound is not (the range rules are flyingrobots/parley-vous#223's, and `tests/line_vectors.rs` pins each case by name), and that null is refused where the schema forbids it, which the generated types do since wesley-parley-vous 0.1.0-alpha.2 (wesley-parley-vous#19), so the null tests below assert refusal.
//!
//! Every line is read through `from_line`, the core's entry point, unless the test says it is
//! showing why that entry point exists.

#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly, and the helpers it shares are not themselves tests"
)]

use parley_vous_core::messages::{
    End, Error, InputDescriptor, LineError, Page, ReceiptHead, ReceiptStep, from_line,
};
use serde_json::{Value, json};

fn error_line(extra: &str) -> String {
    format!(
        r#"{{"event":"error","t":1,"seq":3,"run":"r","producer":{{"tool":"t","v":"0.1.0","hostname":"localhost"}},"code":"x.y","problem":"p",{extra},"_schema":{{"id":"parley-vous.error","version":"1.0.0"}}}}"#
    )
}

fn end_line(t: &str, status: &str) -> String {
    format!(
        r#"{{"event":"end","t":{t},"seq":4,"run":"r","producer":{{"tool":"t","v":"0.1.0","hostname":"localhost"}},"status":{status},"receipt":"/p","redacted":false,"_schema":{{"id":"parley-vous.end","version":"1.0.0"}}}}"#
    )
}

fn written<T: serde::Serialize>(value: &T) -> Value {
    serde_json::to_value(value).expect("serialises")
}

// Integers. Every integer field is an `i64`, which is the protocol's range: spec §1.5 gives every
// integer field a `maximum` of 2^53-1 (`status` has 255), and writes it without a fraction or an
// exponent.

#[test]
fn an_integer_field_holds_every_valid_integer_and_more_up_to_i64_max() {
    for (t, want) in [
        ("0", 0),
        ("1795352899887", 1_795_352_899_887),
        ("9007199254740991", 9_007_199_254_740_991),
        // Above the spec's maximum, so invalid on a line, but the type does not check bounds.
        ("9223372036854775807", i64::MAX),
    ] {
        let end: End = from_line(&end_line(t, "255")).expect("parses");
        assert_eq!((end.t, end.status), (want, 255));
    }
}

#[test]
fn an_integer_beyond_i64_is_refused() {
    // `t` has `maximum: 2^53-1` (spec §1.5), so these are invalid on a line; the type refuses what
    // `i64` cannot hold and does not check the maximum below that.
    for t in [
        "9223372036854775808",
        "18446744073709551615",
        "100000000000000000000",
    ] {
        assert!(from_line::<End>(&end_line(t, "0")).is_err(), "{t}");
    }
    // The same in the other integer fields, and inside an array of them.
    assert!(from_line::<End>(&end_line("1", "9223372036854775808")).is_err());
    let head = r#""redacted":{"argv":[18446744073709551615]}"#;
    assert!(from_line::<ReceiptHead>(&head_line(head)).is_err());
}

#[test]
fn an_integer_spelt_with_a_fraction_or_an_exponent_is_refused() {
    // 2020-12 `integer` accepts any number with no fractional part; spec §1.5 does not, and the
    // type reads digits only. Schema validation alone does not see this: the rule is spec text.
    for t in ["1.0", "1e2", "5E0", "0.0", "-0.0"] {
        assert!(from_line::<End>(&end_line(t, "0")).is_err(), "{t}");
    }
}

#[test]
fn a_negative_zero_is_refused_as_the_spec_forbids_it() {
    // `-0` is an integer to JSON Schema 2020-12 and the owner's wording admits it, but spec §1.5
    // forbids it in an integer field (written `0`), as the owner confirmed on 2026-12-02
    // (flyingrobots/parley-vous#256), so the `i64` refusal matches the protocol, and `-0e0` has
    // an exponent.
    for t in ["-0", "-0e0"] {
        assert!(from_line::<End>(&end_line(t, "0")).is_err(), "t = {t}");
        assert!(from_line::<End>(&end_line("1", t)).is_err(), "status = {t}");
    }
    // `0` is read, so only the sign of zero is refused.
    assert_eq!(from_line::<End>(&end_line("0", "0")).expect("parses").t, 0);
}

#[test]
fn a_bound_the_schema_states_is_not_enforced() {
    // `minimum: 0` on `t`, `minimum: 1` on `seq` and `maximum: 255` on `status`.
    let end: End = from_line(&end_line("-1", "256")).expect("parses");
    assert_eq!((end.t, end.status), (-1, 256));
    // The same for the maximum of 2^53-1 on `t`: 2^53 is invalid on a line and read here.
    let end: End = from_line(&end_line("9007199254740992", "0")).expect("parses");
    assert_eq!(end.t, 9_007_199_254_740_992);
    let seq0 = end_line("1", "0").replace(r#""seq":4"#, r#""seq":0"#);
    assert_eq!(from_line::<End>(&seq0).expect("parses").seq, 0);
}

#[test]
fn a_bound_is_not_enforced_in_any_integer_field_either() {
    // Bound enforcement is flyingrobots/parley-vous#223's. Each of these breaks a `maximum` or a
    // `minimum` of its schema (spec 1.5) and is read, in the envelope, in an array of integers and
    // in the other message types. A change in what is refused shows here.
    let seq = end_line("1", "0").replace(r#""seq":4"#, r#""seq":4294967296"#);
    assert_eq!(from_line::<End>(&seq).expect("parses").seq, 4_294_967_296);
    let seq = end_line("1", "0").replace(r#""seq":4"#, r#""seq":9007199254740992"#);
    assert_eq!(
        from_line::<End>(&seq).expect("parses").seq,
        9_007_199_254_740_992
    );
    let seq = end_line("1", "0").replace(r#""seq":4"#, r#""seq":-1"#);
    assert_eq!(from_line::<End>(&seq).expect("parses").seq, -1);
    for item in [
        "9007199254740992",
        "9007199254740993",
        "9223372036854775807",
        "-1",
    ] {
        let head: ReceiptHead =
            from_line(&head_line(&format!(r#""redacted":{{"argv":[{item}]}}"#))).expect("parses");
        assert_eq!(
            head.redacted.expect("redacted").argv.expect("argv")[0].to_string(),
            item,
            "argv item {item}"
        );
    }
    // Beyond `i64` it is the type that refuses, not a rule (see `an_integer_beyond_i64_is_refused`).
    assert!(
        from_line::<End>(&end_line("1", "0").replace(r#""seq":4"#, r#""seq":9223372036854775808"#))
            .is_err()
    );
}

fn head_line(extra: &str) -> String {
    format!(
        r#"{{"event":"receipt.head","t":1,"seq":1,"run":"r","producer":{{"tool":"t","v":"0.1.0","hostname":"localhost"}},"tool":"t","v":"1","argv":["t"],"resolved":{{}},"inputs":[],{extra},"_schema":{{"id":"parley-vous.receipt.head","version":"1.0.0"}}}}"#
    )
}

// Null and absent.

#[test]
fn a_null_in_an_optional_field_the_schema_does_not_allow_is_refused() {
    // The schemas say `type: string` (and so on) and refuse null (spec §1.5 rule 3): the type
    // refuses the line, as wesley-parley-vous 0.1.0-alpha.2 generates it, instead of reading it as
    // absent. Each field alone is enough.
    for member in [
        r#""remedy":null"#,
        r#""remedy_target":null"#,
        r#""retryable":null"#,
    ] {
        let line = error_line(member);
        assert!(from_line::<Error>(&line).is_err(), "{member} was read");
    }
}

#[test]
fn a_null_in_a_nested_optional_field_is_refused_the_same_way() {
    for member in [
        r#""inv":null"#,
        r#""effects":{"network":null}"#,
        r#""effects":{"reads":null}"#,
        r#""effects":{"writes":null}"#,
        r#""effects":{"idempotent":null}"#,
        r#""redacted":null"#,
    ] {
        let line = head_line(member);
        assert!(
            from_line::<ReceiptHead>(&line).is_err(),
            "{member} was read"
        );
    }
}

#[test]
fn an_absent_optional_field_is_still_absent() {
    let error: Error = from_line(&error_line(r#""detail":1"#)).expect("parses");
    assert_eq!(
        (error.remedy, error.remedy_target, error.retryable),
        (None, None, None)
    );
}

#[test]
fn a_null_in_a_free_json_field_is_kept() {
    let error: Error = from_line(&error_line(r#""measured":null,"limit":null"#)).expect("parses");
    assert_eq!(
        (error.measured, error.limit),
        (Some(Value::Null), Some(Value::Null))
    );
}

// Duplicate keys. JSON text may repeat a key; the schemas do not speak of it.

#[test]
fn a_repeated_key_of_a_named_field_is_refused() {
    let line = end_line("1", "0").replace(r#""t":1,"#, r#""t":1,"t":2,"#);
    assert!(from_line::<End>(&line).is_err());
}

#[test]
fn a_repeated_key_anywhere_else_is_refused_by_from_line() {
    // Owner ruling, 2026-12-02: a line with any repeated member name is invalid, at any depth.
    for line in [
        error_line(r#""zz":1,"zz":2"#),
        error_line(r#""measured":{"a":1,"a":2}"#),
        head_line(r#""resolved":{"a":1,"a":2}"#).replace(r#""resolved":{},"#, ""),
    ] {
        assert!(
            matches!(from_line::<Value>(&line), Err(LineError::DuplicateKey(_))),
            "{line}"
        );
    }
    assert!(from_line::<Error>(&error_line(r#""zz":1,"zz":2"#)).is_err());
    assert!(from_line::<Error>(&error_line(r#""measured":{"a":1,"a":2}"#)).is_err());
    let head = head_line(r#""resolved":{"a":1,"a":2}"#).replace(r#""resolved":{},"#, "");
    assert!(from_line::<ReceiptHead>(&head).is_err());
}

#[test]
fn plain_serde_json_keeps_the_last_of_a_repeated_key_which_is_why_from_line_exists() {
    let error: Error =
        serde_json::from_str(&error_line(r#""zz":1,"zz":2"#)).expect("serde_json reads it");
    assert_eq!(error.extra.get("zz"), Some(&json!(2)));
    let error: Error = serde_json::from_str(&error_line(r#""measured":{"a":1,"a":2}"#))
        .expect("serde_json reads it");
    assert_eq!(error.measured, Some(json!({"a": 2})));
    let head = head_line(r#""resolved":{"a":1,"a":2}"#).replace(r#""resolved":{},"#, "");
    let head: ReceiptHead = serde_json::from_str(&head).expect("serde_json reads it");
    assert_eq!(head.resolved.get("a"), Some(&json!(2)));
}

// Text the parser refuses though JSON allows it.

#[test]
fn a_lone_surrogate_escape_is_refused_in_a_value_and_in_a_key() {
    assert!(from_line::<Error>(&error_line(r#""measured":"\ud800""#)).is_err());
    assert!(from_line::<Error>(&error_line(r#""problem2":"\udc00""#)).is_err());
    assert!(from_line::<Error>(&error_line(r#""\ud800":1"#)).is_err());
}

#[test]
fn a_free_value_nested_127_deep_is_refused_and_one_126_deep_is_read() {
    let nested = |depth: usize| format!("{}{}", "[".repeat(depth), "]".repeat(depth));
    assert!(from_line::<Error>(&error_line(&format!(r#""measured":{}"#, nested(126)))).is_ok());
    assert!(from_line::<Error>(&error_line(&format!(r#""measured":{}"#, nested(127)))).is_err());
}

#[test]
fn a_line_nested_beyond_the_limit_is_a_json_error_not_an_invalid_line() {
    // Spec 1.5: depth is no rule of the line. The core reads 127 levels (the spec asks 64) and, past
    // that, `serde_json` reports a JSON error: unreadable by this reader, not a refusal of the line.
    let at = |n: usize| {
        end_line("1", "0").replace(
            r#""redacted":false"#,
            &format!(r#""redacted":false,"x":{}{}"#, "[".repeat(n), "]".repeat(n)),
        )
    };
    for n in [63, 126] {
        assert!(from_line::<End>(&at(n)).is_ok(), "{n}");
    }
    for n in [127, 5_000] {
        assert!(
            matches!(from_line::<End>(&at(n)), Err(LineError::Json(_))),
            "{n}"
        );
    }
}

// What a write changes. The line is written back with the same JSON value, not the same bytes.

#[test]
fn an_object_is_written_with_its_keys_sorted_and_the_line_in_field_order() {
    let error: Error =
        from_line(&error_line(r#""measured":{"b":1,"a":2},"zz":1,"aa":2"#)).expect("parses");
    let text = serde_json::to_string(&error).expect("serialises");
    assert!(text.contains(r#""measured":{"a":2,"b":1}"#), "{text}");
    assert!(
        text.starts_with(
            r#"{"event":"error","t":1,"seq":3,"run":"r","code":"x.y","problem":"p","measured""#
        ),
        "{text}"
    );
    assert!(
        text.ends_with(r#""_schema":{"id":"parley-vous.error","version":"1.0.0"},"producer":{"tool":"t","v":"0.1.0","hostname":"localhost"},"aa":2,"zz":1}"#),
        "{text}"
    );
}

#[test]
fn an_escape_is_written_as_the_character_and_an_exponent_is_respelt() {
    let error: Error = from_line(&error_line(
        r#""problem2":"é😀","measured":[1E5,0.1e1,1e2]"#,
    ))
    .expect("parses");
    let text = serde_json::to_string(&error).expect("serialises");
    assert!(text.contains(r#""problem2":"é😀""#), "{text}");
    assert!(text.contains("[1e+5,0.1e+1,1e+2]"), "{text}");
}

// Equality. `PartialEq` of a type is by what is held: a number is its text.

#[test]
fn two_spellings_of_one_number_are_not_equal_values() {
    let read =
        |n: &str| from_line::<Error>(&error_line(&format!(r#""measured":{n}"#))).expect("parses");
    for (a, b) in [
        ("0.1", "0.10"),
        ("1", "1.0"),
        ("100", "1e2"),
        ("0", "-0"),
        ("0.1", "1e-1"),
    ] {
        assert_ne!(read(a), read(b), "{a} and {b}");
    }
    assert_eq!(
        read("1e2"),
        read("1E2"),
        "the exponent letter is not part of the value"
    );
    assert_eq!(read("1e2"), read("1e+2"));
}

// The extra map is a public field, and a write does not check it against the fields.

#[test]
fn an_extra_entry_that_names_a_field_is_written_as_a_repeated_key_the_type_refuses() {
    let mut error: Error = from_line(&error_line(r#""zz":1"#)).expect("parses");
    error.extra.insert("t".to_owned(), json!(99));
    let text = serde_json::to_string(&error).expect("serialises");
    assert_eq!(text.matches(r#""t":"#).count(), 2, "{text}");
    assert!(from_line::<Error>(&text).is_err());
}

// Constraints the types do not enforce. Each line below is refused by its schema and read by the type.

#[test]
fn a_constant_is_not_enforced() {
    // `event` is a `const` and `_schema` a `const` of the message's id and version.
    let wrong_event = end_line("1", "0").replace(r#""event":"end""#, r#""event":"zzz""#);
    assert_eq!(from_line::<End>(&wrong_event).expect("parses").event, "zzz");
    let wrong_id =
        end_line("1", "0").replace(r#""id":"parley-vous.end""#, r#""id":"parley-vous.error""#);
    assert_eq!(
        from_line::<End>(&wrong_id).expect("parses").schema.id,
        "parley-vous.error"
    );
    let wrong_version = end_line("1", "0").replace(r#""version":"1.0.0""#, r#""version":"9.9.9""#);
    assert_eq!(
        from_line::<End>(&wrong_version)
            .expect("parses")
            .schema
            .version,
        "9.9.9"
    );
}

#[test]
fn a_format_and_a_minimum_length_are_not_enforced() {
    // `code` has a `format`, `run` has `minLength` and `receipt` an absolute-path `format`.
    let error: Error = from_line(
        &error_line(r#""x":1"#)
            .replace(r#""code":"x.y""#, r#""code":"BAD CODE""#)
            .replace(r#""run":"r""#, r#""run":"""#),
    )
    .expect("parses");
    assert_eq!((error.code.as_str(), error.run.as_str()), ("BAD CODE", ""));
    let relative = end_line("1", "0").replace(r#""receipt":"/p""#, r#""receipt":"relative""#);
    assert_eq!(
        from_line::<End>(&relative).expect("parses").receipt,
        "relative"
    );
}

#[test]
fn a_conditional_requirement_is_not_enforced() {
    // A page that says more follows must carry a cursor (`if`/`then`).
    let line = r#"{"event":"page","t":1,"seq":2,"run":"r","producer":{"tool":"t","v":"0.1.0","hostname":"localhost"},"has_more":true,"_schema":{"id":"parley-vous.page","version":"1.0.0"}}"#;
    let page: Result<Page, _> = from_line(line);
    assert!(page.is_ok(), "{page:?}");
}

#[test]
fn a_forbidden_combination_is_not_enforced() {
    // An input carries `sha256` or `error`, never both (`not`).
    let input = r#"{"path":"a","sha256":"zz","error":"input.unreadable"}"#;
    let parsed: InputDescriptor = serde_json::from_str(input).expect("parses");
    assert_eq!(
        (parsed.sha256.is_some(), parsed.error.is_some()),
        (true, true)
    );
}

#[test]
fn a_required_field_is_enforced_and_so_is_a_closed_schema_reference() {
    assert!(from_line::<End>(&end_line("1", "0").replace(r#""receipt":"/p","#, "")).is_err());
    let closed = end_line("1", "0").replace(r#""version":"1.0.0""#, r#""version":"1.0.0","zz":1"#);
    assert!(from_line::<End>(&closed).is_err());
}

// Why `from_line` exists.

#[test]
fn serde_json_reads_its_private_number_object_as_a_number_so_from_line_refuses_it() {
    let line = error_line(r#""measured":{"$serde_json::private::Number":"12"}"#);
    let silently: Error = serde_json::from_str(&line).expect("serde_json reads it");
    assert_eq!(
        written(&silently)["measured"],
        json!(12),
        "the object became the number 12"
    );
    assert!(from_line::<Error>(&line).is_err());
}

#[test]
fn a_step_detail_is_a_free_value_and_is_kept_as_written() {
    let line = r#"{"event":"receipt.step","t":1,"seq":2,"run":"r","producer":{"tool":"t","v":"0.1.0","hostname":"localhost"},"decision":"d","because":"b","detail":{"n":9007199254740993},"_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}"#;
    let step: ReceiptStep = from_line(line).expect("parses");
    assert!(
        serde_json::to_string(&step)
            .expect("serialises")
            .contains("9007199254740993")
    );
}
