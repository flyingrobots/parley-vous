//! Redaction against the declared schema (spec §5.3, "Redaction and the declared schema"): a
//! tool's record the scrub changed is held to the schema document the writer holds for its pair,
//! and is withheld, with a structured error and status 4, when redaction made it invalid or the
//! document cannot be evaluated. Oracle: the TypeScript writer's rows PE-29a-k, PE-30a-i and
//! PE-33abc (`docs/topics/parley-emit/test-plan.md`), where the specification does not differ: the
//! core has no regular expression, so a `pattern` is "cannot evaluate" (withheld as unchecked, never
//! passed), whatever the TypeScript engine could read. Every test runs through the in-memory ports.

#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::string_slice,
    clippy::unreadable_literal,
    clippy::needless_pass_by_value,
    reason = "test code fails loudly, and the helpers it shares are not themselves tests"
)]

use parley_vous_core::memory::{MemoryClock, MemoryRandomness};
use parley_vous_core::port::{MonotonicNanos, UnixMillis};
use parley_vous_core::read::{Validation, Validator};
use parley_vous_core::write::{
    Check, Line, LineWriter, REDACTION_CONFLICT_CODE, REDACTION_UNCHECKED_CODE, Record, Refusal,
    RunId, Scrub, SecretSet, WITHHELD_STATUS, Withheld, check_line,
};
use serde_json::{Value, json};

const ERROR_SCHEMA: &str = include_str!("../../../schemas/parley-vous.error.schema.json");

struct World {
    writer: LineWriter,
    clock: MemoryClock,
}

fn world(secrets: &[&str]) -> World {
    let mut clock = MemoryClock::new(UnixMillis::new(1_700_000_000_000), MonotonicNanos::new(0));
    let run = RunId::generate(&mut clock, &mut MemoryRandomness::from_seed(5));
    let mut writer = LineWriter::new(run, SecretSet::new(secrets.iter().copied()));
    let first = r#"{"event":"run","_schema":{"id":"x.start","version":"1.0.0"}}"#;
    writer
        .line(
            &mut clock,
            &Record::parse(first).expect("record"),
            &Scrub::Writer { verbatim: &[] },
        )
        .expect("the first line");
    World { writer, clock }
}

fn doc(text: &str) -> Value {
    serde_json::from_str(text).expect("a schema")
}

fn result(body: Value) -> Record {
    let mut members = body.as_object().expect("an object").clone();
    members.insert("event".into(), json!("result"));
    members.insert(
        "_schema".into(),
        json!({"id": "count.result", "version": "1.0.0"}),
    );
    Record::from_map(members).expect("a record")
}

fn write(
    w: &mut World,
    record: &Record,
    document: Option<&Value>,
    receipt_only: &[&str],
) -> Result<Line, Refusal> {
    let check = Check {
        document,
        receipt_only,
    };
    w.writer
        .line_checked(&mut w.clock, record, &Scrub::Tool, &check)
}

fn withheld(outcome: Result<Line, Refusal>) -> Withheld {
    match outcome {
        Err(Refusal::Withheld(w)) => *w,
        other => panic!("expected a withheld record, got {other:?}"),
    }
}

/// The structured error, written as the writer writes any line of its own, to see that it is a
/// line a reader accepts and that it names nothing of the value.
fn error_line(w: &mut World, withheld: &Withheld) -> String {
    let line = w
        .writer
        .line(
            &mut w.clock,
            &withheld.to_record(&w.writer).expect("the error"),
            &Scrub::Writer { verbatim: &[] },
        )
        .expect("the error is writable");
    check_line(line.text()).expect("a valid line");
    line.text().to_owned()
}

fn validates(text: &str) -> bool {
    let value: Value = serde_json::from_str(text).expect("json");
    matches!(
        Validator::shipped().validate(&value),
        Validation::Validated { .. }
    )
}

const VALUE_INTEGER: &str =
    r#"{"type":"object","required":["value"],"properties":{"value":{"type":"integer"}}}"#;

// PE-29a, 29b

#[test]
fn an_integer_field_equal_to_a_secret_withholds_the_result_with_one_structured_error() {
    let mut w = world(&["42"]);
    let next = w.writer.next_seq();
    let schema = doc(VALUE_INTEGER);
    let held = withheld(write(
        &mut w,
        &result(json!({"value": 42})),
        Some(&schema),
        &[],
    ));
    assert_eq!(held.pointers(), ["/value"]);
    assert_eq!(held.redacted(), ["/value"]);
    assert!(
        matches!(&held, Withheld::Conflict { event, id, version, .. }
        if event == "result" && id == "count.result" && version == "1.0.0")
    );
    assert_eq!(held.code(), REDACTION_CONFLICT_CODE);
    assert_eq!(WITHHELD_STATUS, 4);
    assert_eq!(w.writer.next_seq(), next, "no seq was taken: no gap");
    let line = error_line(&mut w, &held);
    assert!(validates(&line), "{line}");
    assert!(!line.contains("42"), "{line}");
    for wording in ["must be", "required", "integer", "type"] {
        assert!(!line.contains(wording), "{wording}: {line}");
    }
    let shown = held.to_string();
    assert!(
        !shown.contains("42") && shown.contains(REDACTION_CONFLICT_CODE),
        "{shown}"
    );
    let after = write(&mut w, &result(json!({"value": 1})), Some(&schema), &[]).expect("later");
    assert_eq!(
        after.seq(),
        next + 1,
        "the error took the one seq after the gap-free run"
    );
}

#[test]
fn a_distinctive_numeric_secret_is_in_nothing_the_refusal_says() {
    let mut w = world(&["8675309"]);
    let schema = doc(VALUE_INTEGER);
    let held = withheld(write(
        &mut w,
        &result(json!({"value": 8675309})),
        Some(&schema),
        &[],
    ));
    let record = held.to_record(&w.writer).expect("the error");
    assert!(!format!("{record:?} {held} {held:?}").contains("8675309"));
}

// PE-29c

#[test]
fn a_string_whose_enum_or_format_the_marker_breaks_names_each_field() {
    let digest = "a".repeat(64);
    let mut w = world(&[digest.as_str(), "fast"]);
    let schema = doc(
        r#"{"properties":{"ref":{"format":"parley-vous-sha256"},"mode":{"enum":["fast","slow"]}}}"#,
    );
    let held = withheld(write(
        &mut w,
        &result(json!({"ref": digest, "mode": "fast"})),
        Some(&schema),
        &[],
    ));
    assert_eq!(held.pointers(), ["/mode", "/ref"]);
    let line = error_line(&mut w, &held);
    for fragment in ["slow", "sha256", "must match", "allowed"] {
        assert!(!line.contains(fragment), "{fragment}: {line}");
    }
}

// PE-29d

#[test]
fn a_redaction_that_leaves_the_record_valid_is_written_with_its_redaction_places() {
    let mut w = world(&["zq7kx9secret"]);
    let schema = doc(r#"{"properties":{"value":{"type":"integer"},"note":{"type":"string"}}}"#);
    let line = write(
        &mut w,
        &result(json!({"value": 1, "note": "see zq7kx9secret"})),
        Some(&schema),
        &[],
    )
    .expect("written");
    assert!(line.text().contains(r#""note":"see [redacted]""#));
    assert_eq!(line.redacted_at(), ["/note"]);
}

// PE-29e, 30e

#[test]
fn with_a_receipt_only_member_neither_copy_is_written_when_either_would_be_invalid() {
    let schema = doc(r#"{"properties":{"value":{"type":"integer"},"extra":{"type":"integer"}}}"#);
    // The typed member is receipt-only: the stream copy is valid, the receipt's is not.
    let mut w = world(&["42"]);
    let next = w.writer.next_seq();
    let held = withheld(write(
        &mut w,
        &result(json!({"value": 1, "extra": 42})),
        Some(&schema),
        &["extra"],
    ));
    assert_eq!(held.pointers(), ["/extra"]);
    // The typed member is in both copies: the stream copy is invalid as well.
    let held = withheld(write(
        &mut w,
        &result(json!({"value": 42, "extra": 1})),
        Some(&schema),
        &["extra"],
    ));
    assert_eq!(held.pointers(), ["/value"]);
    assert_eq!(w.writer.next_seq(), next, "no gap");
}

#[test]
fn with_a_receipt_only_member_a_secret_in_either_copy_withholds_an_unevaluable_record() {
    let schema = doc(r#"{"multipleOf":1}"#);
    let secret = "zq7kx9secret";
    for body in [
        json!({"note": secret, "extra": "clean"}),
        json!({"note": "clean", "extra": secret}),
    ] {
        let mut w = world(&[secret]);
        let next = w.writer.next_seq();
        let held = withheld(write(&mut w, &result(body), Some(&schema), &["extra"]));
        assert_eq!(held.code(), REDACTION_UNCHECKED_CODE);
        assert_eq!(w.writer.next_seq(), next);
    }
}

// PE-29f, 30f

#[test]
fn a_handler_that_carries_on_writes_later_records_with_no_gap() {
    let mut w = world(&["42"]);
    let schema = doc(VALUE_INTEGER);
    let first = w.writer.next_seq();
    let _ = withheld(write(
        &mut w,
        &result(json!({"value": 42})),
        Some(&schema),
        &[],
    ));
    let later = write(&mut w, &result(json!({"value": 7})), Some(&schema), &[]).expect("later");
    assert_eq!(later.seq(), first);
    // The status stays 4: it is one constant the end of the run takes, not a value a later
    // successful write can lower (the run's `end` is the sinks' part).
    assert_eq!(WITHHELD_STATUS, 4);
}

// PE-29g

#[test]
fn a_tools_own_error_whose_code_or_typed_field_the_secret_lands_in_is_refused() {
    let mut w = world(&["bad_code", "true"]);
    let schema = doc(ERROR_SCHEMA);
    let mut members =
        json!({"event": "error", "code": "x.bad_code", "problem": "boom", "retryable": true})
            .as_object()
            .expect("object")
            .clone();
    members.insert(
        "_schema".into(),
        json!({"id": "parley-vous.error", "version": "1.0.0"}),
    );
    let record = Record::from_map(members).expect("record");
    let held = withheld(write(&mut w, &record, Some(&schema), &[]));
    assert_eq!(held.pointers(), ["/code", "/retryable"]);
    let line = error_line(&mut w, &held);
    assert!(validates(&line), "{line}");
}

// PE-29h, 33a

#[test]
fn a_conflict_at_a_property_named_by_the_secret_is_scrubbed() {
    for secret in ["zq7kx9secret", "zq7/kx9~secret"] {
        let mut w = world(&[secret]);
        let schema = json!({"required": [secret], "properties": {secret: {"type": "integer"}}});
        let held = withheld(write(
            &mut w,
            &result(json!({secret: 1})),
            Some(&schema),
            &[],
        ));
        // The member was renamed `[redacted]`, so the required name is missing: named by the secret.
        assert_eq!(held.pointers(), ["/[redacted]"], "{secret}");
        let line = error_line(&mut w, &held);
        assert!(validates(&line), "{line}");
        let escaped = secret.replace('~', "~0").replace('/', "~1");
        for text in [line, held.to_string(), format!("{held:?}")] {
            assert!(
                !text.contains(secret) && !text.contains(&escaped),
                "{secret}: {text}"
            );
        }
    }
}

#[test]
fn the_secret_may_be_the_name_of_the_required_field() {
    let mut w = world(&["value"]);
    let schema = doc(VALUE_INTEGER);
    let held = withheld(write(
        &mut w,
        &result(json!({"value": 42})),
        Some(&schema),
        &[],
    ));
    assert_eq!(held.pointers(), ["/[redacted]"]);
    assert_eq!(held.redacted(), ["/[redacted]"]);
    let record = held.to_record(&w.writer).expect("the error");
    assert!(!format!("{record:?}").contains("value"));
    let line = error_line(&mut w, &held);
    assert!(validates(&line), "{line}");
}

// PE-29i, 30c, 30i

#[test]
fn only_a_record_redaction_made_invalid_is_refused() {
    let schema = doc(VALUE_INTEGER);
    // Invalid before redaction (a string `value`), the secret redacted elsewhere: written as before.
    let mut w = world(&["zq7kx9secret"]);
    let line = write(
        &mut w,
        &result(json!({"value": "text", "note": "zq7kx9secret"})),
        Some(&schema),
        &[],
    )
    .expect("written as before");
    assert!(line.text().contains("[redacted]"));
    // A type declared with no schema document, and a changed record: written.
    let line =
        write(&mut w, &result(json!({"value": "zq7kx9secret"})), None, &[]).expect("written");
    assert!(line.text().contains("[redacted]"));
}

#[test]
fn a_record_the_scrub_did_not_change_is_written_under_a_schema_it_cannot_evaluate() {
    let mut w = world(&["zq7kx9secret"]);
    for schema in [
        r#"{"multipleOf":1}"#,
        r#"{"pattern":"^a"}"#,
        r##"{"$ref":"#/$defs/x"}"##,
    ] {
        let schema = doc(schema);
        write(&mut w, &result(json!({"value": 7})), Some(&schema), &[]).expect("nothing replaced");
    }
}

// PE-30a, 30b, 30d

#[test]
fn the_control_inside_the_subset_is_a_conflict() {
    let mut w = world(&["8675309"]);
    let schema = doc(VALUE_INTEGER);
    let held = withheld(write(
        &mut w,
        &result(json!({"value": 8675309})),
        Some(&schema),
        &[],
    ));
    assert_eq!(held.code(), REDACTION_CONFLICT_CODE);
}

#[test]
fn a_construct_outside_the_subset_withholds_the_record_as_unchecked() {
    let rest = r#""type":"object","properties":{"value":{"type":"integer"}}"#;
    let variants = [
        format!(r#"{{{rest},"format":"date-time"}}"#),
        format!(r#"{{{rest},"multipleOf":2}}"#),
        format!(r#"{{{rest},"uniqueItems":true}}"#),
        format!(r##"{{{rest},"$ref":"#/$defs/x","$defs":{{"x":{{}}}}}}"##),
        format!(r#"{{{rest},"$defs":{{}}}}"#),
        format!(r#"{{{rest},"pattern":"^a"}}"#),
    ];
    for schema in variants {
        let mut w = world(&["8675309"]);
        let next = w.writer.next_seq();
        let schema = doc(&schema);
        let held = withheld(write(
            &mut w,
            &result(json!({"value": 8675309})),
            Some(&schema),
            &[],
        ));
        assert_eq!(held.code(), REDACTION_UNCHECKED_CODE, "{schema}");
        assert_eq!(held.redacted(), ["/value"]);
        assert!(held.pointers().is_empty(), "no field was shown invalid");
        assert_eq!(w.writer.next_seq(), next);
        let line = error_line(&mut w, &held);
        assert!(validates(&line), "{line}");
        for fragment in [
            "8675309",
            "multipleOf",
            "uniqueItems",
            "date-time",
            "$ref",
            "$defs",
            "pattern",
        ] {
            assert!(
                !line.contains(fragment) && !held.to_string().contains(fragment),
                "{fragment}"
            );
        }
        assert!(line.contains("could not be checked"), "{line}");
    }
}

#[test]
fn a_secret_inside_an_unconstrained_string_is_withheld_under_an_unevaluable_schema() {
    // The redacted record would still be valid; "cannot evaluate" is not a pass.
    let mut w = world(&["zq7kx9secret"]);
    let schema = doc(r#"{"properties":{"note":{"type":"string"}},"uniqueItems":true}"#);
    let held = withheld(write(
        &mut w,
        &result(json!({"note": "zq7kx9secret"})),
        Some(&schema),
        &[],
    ));
    assert_eq!(held.code(), REDACTION_UNCHECKED_CODE);
    assert_eq!(held.redacted(), ["/note"]);
    assert!(!held.to_string().contains("conflict"));
}

// PE-33b, 33c

#[test]
fn an_unchecked_refusal_at_a_name_that_is_the_secret_carries_no_secret() {
    for secret in ["zq7kx9secret", "zq7/kx9~secret"] {
        let escaped = secret.replace('~', "~0").replace('/', "~1");
        // As an unsupported keyword of the schema, and as the record's key.
        for (schema, body) in [
            (
                json!({"properties": {"a": {secret: 1}}}),
                json!({"a": secret}),
            ),
            (json!({"uniqueItems": true}), json!({secret: 1})),
        ] {
            let mut w = world(&[secret]);
            let held = withheld(write(&mut w, &result(body), Some(&schema), &[]));
            assert_eq!(held.code(), REDACTION_UNCHECKED_CODE);
            let Withheld::Unchecked { construct, .. } = &held else {
                panic!()
            };
            let shown = format!(
                "{held} {held:?} {construct} {:?}",
                held.to_record(&w.writer)
            );
            assert!(
                !shown.contains(secret) && !shown.contains(&escaped),
                "{secret}: {shown}"
            );
        }
    }
}

#[test]
fn an_ordinary_conflict_is_the_problem_and_the_code() {
    let mut w = world(&["42"]);
    let schema = doc(VALUE_INTEGER);
    let held = withheld(write(
        &mut w,
        &result(json!({"value": 42})),
        Some(&schema),
        &[],
    ));
    assert_eq!(held.pointers(), ["/value"]);
    // The Display names no string of the record or its schema: only the code.
    assert_eq!(
        held.to_string(),
        "a record was withheld; reported as redaction.schema_conflict"
    );
}

#[test]
fn a_writer_built_record_is_not_held_to_a_tool_schema() {
    let mut w = world(&["42"]);
    let schema = doc(r#"{"multipleOf":1}"#);
    let check = Check {
        document: Some(&schema),
        receipt_only: &[],
    };
    let record = result(json!({"value": 42}));
    w.writer
        .line_checked(
            &mut w.clock,
            &record,
            &Scrub::Writer { verbatim: &[] },
            &check,
        )
        .expect("the writer's own record is not checked");
}

// Codex round 1

#[test]
fn a_new_failure_does_not_hide_behind_an_old_one_with_the_same_words() {
    // The original already breaks the first branch at `/value` ("must be equal to constant");
    // redaction makes it break the second, at the same pointer and in the same words. They are two
    // failures of two keywords, and the second is redaction's.
    let schema = doc(
        r#"{"allOf":[{"properties":{"value":{"const":"a"}}},{"properties":{"value":{"const":"zz"}}}]}"#,
    );
    let mut w = world(&["zz"]);
    let held = withheld(write(
        &mut w,
        &result(json!({"value": "zz"})),
        Some(&schema),
        &[],
    ));
    assert_eq!(held.pointers(), ["/value"]);
    // And a failure the original had, in the same place, is still not redaction's.
    let only_old = doc(r#"{"allOf":[{"properties":{"value":{"const":"a"}}}]}"#);
    let mut w = world(&["zq7kx9secret"]);
    write(
        &mut w,
        &result(json!({"value": "zz", "note": "zq7kx9secret"})),
        Some(&only_old),
        &[],
    )
    .expect("already invalid in the same way: written as before");
}

#[test]
fn the_receipt_only_projection_drops_only_members_the_record_has() {
    // `s1` is named receipt-only and the record has no such member; it scrubs to `[redacted]`,
    // which is what the record's real member `s2` was renamed to. The stream copy must keep it.
    let schema = doc(r#"{"minProperties":6}"#);
    let mut w = world(&["s1", "s2"]);
    write(&mut w, &result(json!({"s2": "v"})), Some(&schema), &["s1"])
        .expect("the stream copy still holds the renamed member");
}

// Codex review thread on withhold.rs (P1)

#[test]
fn the_error_line_carries_the_places_a_pointer_was_scrubbed_before_it_was_built() {
    for secret in ["zq7kx9secret", "zq7/kx9~secret"] {
        let mut w = world(&[secret]);
        let schema = json!({"required": [secret], "properties": {secret: {"type": "integer"}}});
        let held = withheld(write(
            &mut w,
            &result(json!({secret: 1})),
            Some(&schema),
            &[],
        ));
        assert_eq!(
            held.replaced_at(&w.writer),
            ["/detail/at/0", "/detail/redacted/0"],
            "{secret}"
        );
        let line = w
            .writer
            .line(
                &mut w.clock,
                &held.to_record(&w.writer).expect("the error"),
                &Scrub::Writer { verbatim: &[] },
            )
            .expect("writable");
        // The scrub of the error line finds nothing left to replace: the replacements were made
        // first, so the places are the withheld record's to name, for the `redaction` events.
        assert_eq!(line.redacted_at(), Vec::<String>::new());
        let line = line.with_redacted_at(&held.replaced_at(&w.writer));
        assert_eq!(line.redacted_at(), ["/detail/at/0", "/detail/redacted/0"]);
    }
    // No pointer was changed: nothing to name.
    let mut w = world(&["42"]);
    let held = withheld(write(
        &mut w,
        &result(json!({"value": 42})),
        Some(&doc(VALUE_INTEGER)),
        &[],
    ));
    assert_eq!(held.replaced_at(&w.writer), Vec::<String>::new());
}

// Codex round 33: a pointer is one type, scrubbed whole, and `replaced` is a fact

#[test]
fn a_member_literally_named_like_the_marker_is_not_a_replacement() {
    // Only the value was scrubbed: the pointer names a member that was never replaced, so the
    // error line has nothing to record at its pointers.
    let mut w = world(&["42"]);
    let schema = json!({"properties": {"[redacted]": {"type": "integer"}}});
    let held = withheld(write(
        &mut w,
        &result(json!({"[redacted]": 42})),
        Some(&schema),
        &[],
    ));
    assert_eq!(held.pointers(), ["/[redacted]"]);
    assert_eq!(held.replaced_at(&w.writer), Vec::<String>::new());
}

#[test]
fn a_secret_that_spans_a_slash_and_a_key_withholds_the_whole_pointer() {
    // The schema requires `note`; the record lacks it. No token holds the secret `/note`, the
    // assembled pointer is it.
    let mut w = world(&["/note", "42"]);
    let schema = json!({"required": ["note"], "properties": {"value": {"type": "integer"}}});
    let held = withheld(write(
        &mut w,
        &result(json!({"value": 42})),
        Some(&schema),
        &[],
    ));
    let line = error_line(&mut w, &held);
    assert!(!line.contains("/note"), "{line}");
    assert!(
        held.replaced_at(&w.writer)
            .iter()
            .all(|place| !place.is_empty())
    );
}

// Codex round 34: the contract for a pointer, enforced where it is rendered

#[test]
fn redaction_that_introduces_a_violation_at_a_secret_pointer_replaces_that_pointer() {
    // Redaction makes `/list/0` invalid (the marker is not an integer), and `/0`, a secret, is
    // in the pointer through the array index, which the tool did not choose as a name.
    let mut w = world(&["42", "/0"]);
    let schema = json!({"properties": {"list": {"items": {"type": "integer"}}}});
    let held = withheld(write(
        &mut w,
        &result(json!({"list": [42]})),
        Some(&schema),
        &[],
    ));
    assert_eq!(held.pointers(), ["/[redacted]"]);
    assert_eq!(
        held.replaced_at(&w.writer),
        ["/detail/at/0", "/detail/redacted/0"],
        "the replacements are recorded"
    );
    let line = error_line(&mut w, &held);
    assert!(!line.contains("/0"), "{line}");
}

#[test]
fn a_pointer_whose_placeholder_carries_a_secret_is_omitted_and_counted() {
    // `/0` and `/[redacted]` are both secrets: the pointer cannot be written, not even as the
    // placeholder.
    let mut w = world(&["42", "/0", "/[redacted]"]);
    let schema = json!({"properties": {"list": {"items": {"type": "integer"}}}});
    let held = withheld(write(
        &mut w,
        &result(json!({"list": [42]})),
        Some(&schema),
        &[],
    ));
    assert!(held.pointers().is_empty() && held.redacted().is_empty());
    let line = error_line(&mut w, &held);
    assert!(!line.contains("/0"), "{line}");
    assert!(line.contains("\"withheld_pointers\":2"), "{line}");
    assert_eq!(held.replaced_at(&w.writer), Vec::<String>::new());
}

#[test]
fn a_withheld_moved_to_another_writer_is_checked_against_that_writers_secrets() {
    let mut first = world(&["42"]);
    let schema = doc(VALUE_INTEGER);
    let held = withheld(write(
        &mut first,
        &result(json!({"value": 42})),
        Some(&schema),
        &[],
    ));
    // The receiving writer declares `/value` a secret: the pointer is not verbatim there.
    let mut second = world(&["/value"]);
    let line = error_line(&mut second, &held);
    assert!(!line.contains("\"/value\""), "{line}");
    assert!(line.contains("\"withheld_pointers\":2"), "{line}");
}

// Codex round 35: a record's verbatim positions are honoured only by a writer that checks them

#[test]
fn a_record_built_for_one_writer_cannot_leak_through_another() {
    let mut a = world(&["42"]);
    let schema = doc(VALUE_INTEGER);
    let held = withheld(write(
        &mut a,
        &result(json!({"value": 42})),
        Some(&schema),
        &[],
    ));
    let record = held.to_record(&a.writer).expect("the error");
    // `b` declares `/value`, which the record's verbatim pointers carry as `a` wrote them.
    let mut b = world(&["/value"]);
    let line = b
        .writer
        .line(&mut b.clock, &record, &Scrub::Writer { verbatim: &[] })
        .expect("writable");
    assert!(!line.text().contains("/value"), "{}", line.text());
}

// flyingrobots/parley-vous#817: redaction under a schema with uniqueItems is evaluated, not unchecked.

#[test]
#[ignore = "RED: #817 uniqueItems not yet in writer declared-schema subset"]
fn redaction_under_unique_items_schema_checks_instead_of_withholding_unchecked() {
    let lens_schema = doc(include_str!(
        "../../../schemas/parley-vous.lens.schema.json"
    ));
    let lens_record = Record::parse(
        &json!({
            "event": "lens",
            "query": {"run": "01M81NYC9E28S33150VJB09002", "seq": 1},
            "asker": {"tool": "check-zq7kx9secret"},
            "authority": {
                "policy": {"id": "local-user", "version": "1.0.0"},
                "disclosure": "authorized_scope",
                "narrowing": "none"
            },
            "evidence": {
                "identity": "unidentified",
                "stable": "unknown",
                "sources": [{"key": "repository", "kind": "receipts", "location": "repository"}]
            },
            "coverage": {
                "scope": "window",
                "basis": "listing",
                "inventory": "established",
                "examined": "whole"
            },
            "validation": {"unvalidated": 0},
            "view": "everything",
            "budget": {"records": 100},
            "window": {"axis": "writer_t", "from": 0, "to": 1_767_312_000_000_i64},
            "loss": {"bound": "none_in_scope", "by": [], "excluded": 0, "folded": 0},
            "runs": [{
                "run": "01M81NYC9E28S33150VJB09001",
                "reported": {
                    "terminal": "end",
                    "code": 0,
                    "source": {"run": "01M81NYC9E28S33150VJB09001", "seq": 2}
                },
                "assessment": {"status": "succeeded"},
                "dropped": ["resolved", "argv"]
            }],
            "records": [],
            "_schema": {"id": "parley-vous.lens", "version": "2.0.0"}
        })
        .to_string(),
    )
    .expect("lens record");
    let mut w = world(&["zq7kx9secret"]);
    let line = write(&mut w, &lens_record, Some(&lens_schema), &[])
        .expect("redacted lens@2.0.0 must validate and not withhold as redaction.schema_unchecked");
    assert!(line.text().contains("check-[redacted]"), "{}", line.text());
    assert!(!line.text().contains("zq7kx9secret"), "{}", line.text());

    // When redaction turns two distinct secrets into identical "[redacted]" entries inside a
    // uniqueItems: true array, the refusal is a conflict (not unchecked).
    let mut w = world(&["alpha9secret", "beta9secret"]);
    let unique_tags = doc(
        r#"{"type":"object","required":["tags"],"properties":{"tags":{"type":"array","items":{"type":"string"},"uniqueItems":true}}}"#,
    );
    let held = withheld(write(
        &mut w,
        &result(json!({"tags": ["alpha9secret", "beta9secret"]})),
        Some(&unique_tags),
        &[],
    ));
    assert_eq!(held.code(), REDACTION_CONFLICT_CODE);
    assert_eq!(held.pointers(), ["/tags"]);
}
