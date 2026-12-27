//! Redaction of declared secrets in a line (spec §5.3): the value of each is replaced with the
//! literal `[redacted]` before any copy leaves the process, wherever the record carries it, and
//! the places are reported as JSON Pointers so the writer can record each in a `redaction` event.
//!
//! What this part does not do, and where it goes: collecting the secret values from `argv`, the
//! environment and credential sources, and the head's `redacted` field (the bootstrap part);
//! checking the redacted record against the schema it declares (the schema check); emitting the
//! `redaction` events and comparing a history transform's body (the sinks and the history
//! stream). Every test runs through the in-memory ports.

#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::string_slice,
    reason = "test code fails loudly, and the helpers it shares are not themselves tests"
)]

use parley_vous_core::memory::{MemoryClock, MemoryRandomness};
use parley_vous_core::messages::{Error, Producer, SchemaRef};
use parley_vous_core::port::{MonotonicNanos, UnixMillis};
use parley_vous_core::write::{
    IntegerFault, Line, LineWriter, Record, Refusal, RunId, Scrub, SecretSet, Violation, check_line,
};
use serde_json::{Value, json};

fn clock() -> MemoryClock {
    MemoryClock::new(UnixMillis::new(1_700_000_000_000), MonotonicNanos::new(0))
}

fn writer(secrets: &[&str]) -> (LineWriter, MemoryClock) {
    let mut now = clock();
    let run = RunId::generate(&mut now, &mut MemoryRandomness::from_seed(5));
    (
        LineWriter::new(run, SecretSet::new(secrets.iter().copied())),
        now,
    )
}

/// A writer whose seq 0, the bootstrap line's, is taken: every other message's `seq` is at least 1.
fn bootstrapped(secrets: &[&str]) -> (LineWriter, MemoryClock) {
    let (mut w, mut now) = writer(secrets);
    let first = r#"{"event":"run","_schema":{"id":"x.start","version":"1.0.0"}}"#;
    w.line(
        &mut now,
        &Record::parse(first).expect("record"),
        &Scrub::Writer { verbatim: &[] },
    )
    .expect("the first line");
    (w, now)
}

fn tool(secrets: &[&str], body: &Value) -> Result<Line, Refusal> {
    let (mut w, mut now) = writer(secrets);
    let mut body = body.clone();
    body["event"] = json!("result");
    body["_schema"] = json!({"id": "x.y", "version": "1.0.0"});
    w.line(
        &mut now,
        &Record::parse(&body.to_string()).expect("record"),
        &Scrub::Tool,
    )
}

fn written(line: &Line) -> Value {
    serde_json::from_str(line.text()).expect("JSON")
}

#[test]
fn a_secret_in_a_string_is_replaced_within_it() {
    let line = tool(
        &["abc123"],
        &json!({"detail": "token=abc123 and abc123", "n": 1}),
    )
    .expect("ok");
    assert_eq!(written(&line)["detail"], "token=[redacted] and [redacted]");
    assert_eq!(line.redacted_at(), ["/detail"]);
    assert!(!line.text().contains("abc123"));
}

#[test]
fn nothing_is_reported_when_nothing_was_replaced() {
    let line = tool(&["abc123"], &json!({"detail": "nothing here"})).expect("ok");
    assert_eq!(line.redacted_at().len(), 0);
    let line = tool(&[], &json!({"detail": "abc123"})).expect("ok");
    assert_eq!(line.redacted_at().len(), 0);
}

#[test]
fn a_secret_that_contains_another_is_replaced_whole_and_leaves_no_tail() {
    // PE-21c: the secrets abc and abcdef.
    let line = tool(&["abc", "abcdef"], &json!({"a": "x abcdef y", "b": "abc"})).expect("ok");
    assert_eq!(written(&line)["a"], "x [redacted] y");
    assert_eq!(written(&line)["b"], "[redacted]");
}

#[test]
fn secrets_that_overlap_are_replaced_as_one_span() {
    let line = tool(&["abc", "cdef"], &json!({"a": "xabcdefy"})).expect("ok");
    assert_eq!(
        written(&line)["a"],
        "x[redacted]y",
        "no tail of either is left"
    );
}

#[test]
fn two_occurrences_side_by_side_are_two_replacements() {
    let line = tool(&["ab"], &json!({"a": "abab"})).expect("ok");
    assert_eq!(written(&line)["a"], "[redacted][redacted]");
}

#[test]
fn what_a_replacement_wrote_is_never_scrubbed_again() {
    // A secret that is a piece of the marker itself must not eat the marker.
    let line = tool(&["abcdef", "red", "["], &json!({"a": "abcdef"})).expect("ok");
    assert_eq!(written(&line)["a"], "[redacted]");
}

#[test]
fn an_empty_secret_replaces_nothing() {
    // PE-20c: supplied, and carrying nothing to replace.
    let line = tool(&[""], &json!({"a": "text", "b": ""})).expect("ok");
    assert_eq!(written(&line)["a"], "text");
    assert!(SecretSet::new([""]).is_empty());
}

#[test]
fn a_number_or_boolean_whose_text_is_a_secret_becomes_the_marker() {
    // PE-21b/21g: a PIN parsed to a number is still the PIN.
    let line = tool(
        &["4321", "true"],
        &json!({"pin": 4321, "again": 4321.0, "flag": true, "other": false, "n": 4322}),
    )
    .expect("ok");
    let back = written(&line);
    assert_eq!(back["pin"], "[redacted]");
    assert_eq!(back["again"], "[redacted]");
    assert_eq!(back["flag"], "[redacted]");
    assert_eq!(back["other"], false);
    assert_eq!(back["n"], 4322);
    assert_eq!(line.redacted_at(), ["/again", "/flag", "/pin"]);
}

#[test]
fn an_integer_beyond_a_double_whose_text_is_a_secret_is_replaced_too() {
    // PE-35g: the secret is 900719925474099312, which no double holds; it is found by its digits.
    let (mut w, mut now) = writer(&["900719925474099312"]);
    let body = r#"{"event":"result","value":900719925474099312,"near":900719925474099313,"_schema":{"id":"x.y","version":"1"}}"#;
    let line = w
        .line(
            &mut now,
            &Record::parse(body).expect("record"),
            &Scrub::Tool,
        )
        .expect("ok");
    let back = written(&line);
    assert_eq!(back["value"], "[redacted]");
    assert_eq!(back["near"].to_string(), "900719925474099313");
}

#[test]
fn a_member_name_that_carries_a_secret_is_renamed() {
    let line = tool(&["zq7"], &json!({"a-zq7-b": {"zq7": [{"zq7": "v"}]}})).expect("ok");
    assert_eq!(
        written(&line)["a-[redacted]-b"]["[redacted]"][0]["[redacted]"],
        "v"
    );
    assert_eq!(
        line.redacted_at(),
        [
            "/a-[redacted]-b/[redacted]/0/[redacted]",
            "/a-[redacted]-b/[redacted]",
            "/a-[redacted]-b"
        ]
    );
}

#[test]
fn a_pointer_escapes_slash_and_tilde_in_the_key_it_names() {
    let line = tool(&["s3"], &json!({"a/b~c": "s3"})).expect("ok");
    assert_eq!(line.redacted_at(), ["/a~1b~0c"]);
}

#[test]
fn two_names_that_come_out_as_one_refuse_the_record_and_take_no_seq() {
    // §1.5 rule 2 holds after redaction: the record is not mended by dropping one of the two.
    let (mut w, mut now) = writer(&["ka7", "kb7"]);
    let body = r#"{"event":"result","ka7":1,"kb7":2,"_schema":{"id":"x.y","version":"1"}}"#;
    let refused = w
        .line(
            &mut now,
            &Record::parse(body).expect("record"),
            &Scrub::Tool,
        )
        .unwrap_err();
    assert_eq!(refused, Refusal::Invalid(Violation::RepeatedName));
    assert_eq!(w.next_seq(), 0);
    assert!(!format!("{refused} {refused:?}").contains("k7"));
}

#[test]
fn a_renamed_name_colliding_with_an_existing_literal_public_key_refuses_the_record() {
    let cases = [
        (
            &["ka7"][..],
            r#"{"event":"result","ka7":1,"[redacted]":2,"_schema":{"id":"x.y","version":"1"}}"#,
        ),
        (
            &["ka7"][..],
            r#"{"event":"result","[redacted]":2,"ka7":1,"_schema":{"id":"x.y","version":"1"}}"#,
        ),
        (
            &["ka7"][..],
            r#"{"event":"result","pre-ka7-post":1,"pre-[redacted]-post":2,"_schema":{"id":"x.y","version":"1"}}"#,
        ),
        (
            &["ka7"][..],
            r#"{"event":"result","nested":{"[redacted]":"ok","ka7":"ka7"},"_schema":{"id":"x.y","version":"1"}}"#,
        ),
    ];
    for (secrets, body) in cases {
        let (mut w, mut now) = writer(secrets);
        let refused = w
            .line(
                &mut now,
                &Record::parse(body).expect("record"),
                &Scrub::Tool,
            )
            .unwrap_err();
        assert_eq!(refused, Refusal::Invalid(Violation::RepeatedName), "{body}");
        assert_eq!(w.next_seq(), 0, "{body}");
        assert!(!format!("{refused} {refused:?}").contains("ka7"), "{body}");
    }
}

#[test]
fn a_secret_in_a_free_number_is_replaced_but_a_null_is_not_a_value() {
    let line = tool(&["null"], &json!({"a": null, "b": "null"})).expect("ok");
    let back = written(&line);
    assert!(back["a"].is_null());
    assert_eq!(back["b"], "[redacted]");
}

#[test]
fn a_secret_with_a_quote_is_also_found_as_json_spells_it() {
    // The writer sometimes encodes a value as text before it is scrubbed as text (captured console
    // output of an object): there the secret has the spelling it takes inside JSON.
    let line = tool(
        &["a\"b"],
        &json!({"raw": "x a\"b y", "encoded": "{\"k\":\"a\\\"b\"}"}),
    )
    .expect("ok");
    let back = written(&line);
    assert_eq!(back["raw"], "x [redacted] y");
    assert_eq!(back["encoded"], "{\"k\":\"[redacted]\"}");
}

#[test]
fn the_envelope_is_never_scrubbed() {
    // PE-14e/24d: a secret equal to an envelope word leaves the envelope alone; the writer refuses
    // at startup to choose a run id that carries one (the bootstrap part).
    let (mut w, mut now) = writer(&["seq", "run", "_schema", "version"]);
    let line = w
        .line(
            &mut now,
            &Record::parse(
                r#"{"event":"result","note":"seq","_schema":{"id":"x.y","version":"alpha"}}"#,
            )
            .expect("record"),
            &Scrub::Tool,
        )
        .expect("ok");
    let back = written(&line);
    assert_eq!(back["event"], "result");
    assert_eq!(back["_schema"], json!({"id": "x.y", "version": "alpha"}));
    assert!(back["t"].is_number() && back["seq"].is_number());
    assert_eq!(back["run"], w.id());
    assert_eq!(back["note"], "[redacted]");
    assert_eq!(line.redacted_at(), ["/note"]);
}

#[test]
fn a_schema_pair_is_the_tools_public_identity_and_is_never_redacted_or_refused() {
    // Owner ruling 2026-12-02: a tool record's `_schema` id and version are its declared public
    // identity, not run data. A secret that occurs in them (`1` in `1.0.0`, or the whole id) leaves
    // the record written with the pair exactly as declared, and every other occurrence scrubbed.
    let record = r#"{"event":"x","note":"id tool.SECRETID v 1.0.0 one 1 zero 0","_schema":{"id":"tool.SECRETID","version":"1.0.0"}}"#;
    for secret in ["SECRETID", "tool.SECRETID", "1", "1.0.0", "0"] {
        for how in [Scrub::Tool, Scrub::Writer { verbatim: &[] }] {
            let (mut w, mut now) = writer(&[secret]);
            let line = w
                .line(&mut now, &Record::parse(record).expect("record"), &how)
                .unwrap_or_else(|e| panic!("{secret}: {e}"));
            let back = written(&line);
            assert_eq!(
                back["_schema"],
                json!({"id": "tool.SECRETID", "version": "1.0.0"}),
                "{secret}"
            );
            assert!(
                !back["note"].as_str().expect("note").contains(secret),
                "{secret}"
            );
            assert_eq!(line.redacted_at(), ["/note"], "{secret}");
        }
    }
}

#[test]
fn an_event_name_that_is_a_secret_refuses_the_tools_record() {
    // The event name is envelope and never redacted, so a record named by a secret is refused.
    let (mut w, mut now) = writer(&["hunter2"]);
    let body = r#"{"event":"x-hunter2","_schema":{"id":"x.y","version":"1"}}"#;
    let refused = w
        .line(
            &mut now,
            &Record::parse(body).expect("record"),
            &Scrub::Tool,
        )
        .unwrap_err();
    assert_eq!(refused, Refusal::EventCarriesSecret);
    assert_eq!(w.next_seq(), 0);
}

// --- a record the writer builds itself (flyingrobots/parley-vous#161) ---

fn step_error(code: &str, problem: &str) -> Error {
    Error {
        event: "error".into(),
        t: 0,
        seq: 0,
        run: String::new(),
        code: code.into(),
        problem: problem.into(),
        measured: None,
        limit: None,
        remedy: Some("fix it".into()),
        remedy_target: None,
        retryable: Some(false),
        schema: SchemaRef {
            id: "parley-vous.error".into(),
            version: "1.0.0".into(),
        },
        producer: Producer {
            tool: "test".into(),
            v: "0.0.0".into(),
            hostname: "localhost".into(),
            pid: None,
            instance: None,
        },
        extra: serde_json::Map::new(),
    }
}

#[test]
fn a_writer_built_record_keeps_its_field_names_whatever_the_secret_is() {
    // #161: a declared secret equal to a field name of the writer's own error must not rename the
    // field, or the writer's own report of a failure is withheld and the run loses its end.
    let names = [
        "event",
        "t",
        "seq",
        "run",
        "code",
        "problem",
        "measured",
        "limit",
        "remedy",
        "remedy_target",
        "retryable",
        "_schema",
        "id",
        "version",
    ];
    for secret in names {
        let (mut w, mut now) = bootstrapped(&[secret]);
        let record = Record::from_message(&step_error("uncaught.exception", "the code is code"))
            .expect("record");
        let line = w
            .line(&mut now, &record, &Scrub::Writer { verbatim: &[] })
            .unwrap_or_else(|e| panic!("{secret}: {e}"));
        let back = written(&line);
        for field in ["code", "problem", "remedy", "retryable"] {
            assert!(
                back.get(field).is_some(),
                "{secret}: the field {field} is kept: {}",
                line.text()
            );
        }
        assert_eq!(back["code"], "uncaught.exception", "{secret}");
        assert_eq!(check_line(line.text()), Ok(()), "{secret}");
    }
}

#[test]
fn the_same_secret_renames_the_field_of_a_tools_own_record() {
    // What the writer-built mode is for: a tool's record is scrubbed in full, names included.
    let line = tool(
        &["code"],
        &json!({"code": "x.y", "problem": "the code is code"}),
    )
    .expect("ok");
    let back = written(&line);
    assert!(back.get("code").is_none());
    assert_eq!(back["[redacted]"], "x.y");
    assert_eq!(back["problem"], "the [redacted] is [redacted]");
}

#[test]
fn a_writer_built_record_still_scrubs_the_strings_a_tool_supplied() {
    let (mut w, mut now) = bootstrapped(&["hunter2"]);
    let record = Record::from_message(&step_error("uncaught.exception", "boom: password hunter2"))
        .expect("record");
    let line = w
        .line(&mut now, &record, &Scrub::Writer { verbatim: &[] })
        .expect("ok");
    assert_eq!(written(&line)["problem"], "boom: password [redacted]");
    assert_eq!(line.redacted_at(), ["/problem"]);
}

#[test]
fn a_writer_built_record_leaves_the_writers_own_scalars_and_identifiers_alone() {
    // Its numbers and booleans are the writer's (`status`, `retryable`), and a digest or
    // identifier key's string is not a value a secret can have been put in.
    let (mut w, mut now) = writer(&["0", "false", "uncaught.exception"]);
    let body = r#"{"event":"x","status":0,"retryable":false,"code":"uncaught.exception","sha256":"0","note":"0 false","_schema":{"id":"x.y","version":"1"}}"#;
    let line = w
        .line(
            &mut now,
            &Record::parse(body).expect("record"),
            &Scrub::Writer { verbatim: &[] },
        )
        .expect("ok");
    let back = written(&line);
    assert_eq!(back["status"], 0);
    assert_eq!(back["retryable"], false);
    assert_eq!(back["code"], "uncaught.exception");
    assert_eq!(back["sha256"], "0");
    assert_eq!(back["note"], "[redacted] [redacted]");
}

#[test]
fn a_member_named_verbatim_is_left_exactly_as_given() {
    // A schema line's document and the head's `redacted` field: static, or scrubbed already.
    let (mut w, mut now) = writer(&["object", "name"]);
    let body = r#"{"event":"schema","document":{"type":"object","properties":{"name":{}}},"other":"object","_schema":{"id":"x.y","version":"1"}}"#;
    let line = w
        .line(
            &mut now,
            &Record::parse(body).expect("record"),
            &Scrub::Writer {
                verbatim: &["document"],
            },
        )
        .expect("ok");
    let back = written(&line);
    assert_eq!(
        back["document"],
        json!({"type": "object", "properties": {"name": {}}})
    );
    assert_eq!(back["other"], "[redacted]");
}

// --- where a writer-built record leaves a string alone ---

#[test]
fn a_writer_built_record_exempts_only_the_writers_own_positions_never_a_free_value() {
    // The exemption is for the protocol's own digests and tokens at the places the schemas put
    // them. A free value (`measured`, an unnamed member) or a tool's object (`resolved`) can hold
    // a tool's string under any name, and it is scrubbed, `name`, `id`, `error`, `op`, `tool`,
    // `v`, `version`, `code`, `sha256` and `inv` included.
    let (mut w, mut now) = bootstrapped(&["hunter2"]);
    let body = r#"{"event":"error","code":"hunter2","problem":"p",
        "measured":{"id":"hunter2","list":[{"error":"hunter2","op":"hunter2","tool":"hunter2"}],"name":"hunter2"},
        "limit":{"sha256":"hunter2","inv":"hunter2","v":"hunter2","version":"hunter2","code":"hunter2"},
        "extra":{"sha256":"hunter2"},
        "_schema":{"id":"parley-vous.error","version":"1.0.0"}}"#;
    let line = w
        .line(
            &mut now,
            &Record::parse(body).expect("record"),
            &Scrub::Writer { verbatim: &[] },
        )
        .expect("ok");
    let back = written(&line);
    assert_eq!(
        back["code"], "hunter2",
        "the writer's own `code` is the writer's"
    );
    let rest = serde_json::to_string(&json!([back["measured"], back["limit"], back["extra"]]))
        .expect("json");
    assert!(!rest.contains("hunter2"), "{rest}");
    assert_eq!(back["measured"]["list"][0]["op"], "[redacted]");
    assert_eq!(
        line.redacted_at().len(),
        11,
        "each place, once: {:?}",
        line.redacted_at()
    );
}

#[test]
fn the_writers_own_positions_stay_exempt_where_the_schemas_put_them() {
    let (mut w, mut now) = bootstrapped(&["hunter2"]);
    let body = r#"{"event":"receipt.inputs","inv":"hunter2",
        "inputs":[{"path":"a","sha256":"hunter2"},{"path":"b","error":"hunter2"}],
        "resolved":{"name":"hunter2","inputs":[{"sha256":"hunter2"}]},
        "effects":{"bookkeeping":[{"op":"hunter2","scope":"/x/hunter2"}]},
        "emits":[{"id":"hunter2","version":"hunter2"}],
        "_schema":{"id":"x.inputs","version":"1.0.0"}}"#;
    let line = w
        .line(
            &mut now,
            &Record::parse(body).expect("record"),
            &Scrub::Writer { verbatim: &[] },
        )
        .expect("ok");
    let back = written(&line);
    assert_eq!(back["inv"], "hunter2");
    assert_eq!(back["inputs"][0]["sha256"], "hunter2");
    assert_eq!(back["inputs"][1]["error"], "hunter2");
    assert_eq!(back["effects"]["bookkeeping"][0]["op"], "hunter2");
    assert_eq!(
        back["emits"][0],
        json!({"id": "hunter2", "version": "hunter2"})
    );
    // A tool's `resolved` is the tool's, whatever its members are called.
    assert_eq!(
        back["resolved"],
        json!({"name": "[redacted]", "inputs": [{"sha256": "[redacted]"}]})
    );
    assert_eq!(back["effects"]["bookkeeping"][0]["scope"], "/x/[redacted]");
}

#[test]
fn each_place_a_secret_was_replaced_is_reported_once() {
    // The same pointer is never listed twice, however it came to be found.
    let line = tool(
        &["ab"],
        &json!({"a": "ab ab ab", "b": ["ab", "xab"], "ab": {"ab": "ab"}}),
    )
    .expect("ok");
    let mut sorted = line.redacted_at().to_vec();
    sorted.sort();
    let before = sorted.len();
    sorted.dedup();
    assert_eq!(before, sorted.len(), "{:?}", line.redacted_at());
    assert_eq!(
        line.redacted_at(),
        [
            "/a",
            "/[redacted]/[redacted]",
            "/[redacted]",
            "/b/0",
            "/b/1"
        ]
    );
}

#[test]
fn a_secret_that_equals_an_integer_field_refuses_the_line_and_never_writes_a_string_there() {
    // §5.3: a program must not publish a record that redaction made invalid under its declared
    // schema; it reports a structured error and the run ends with status 4. That error, and the
    // check against the whole schema, are a later part (the schema check). Here the line is
    // refused, naming the field and the kind of fault and nothing of the value, and no seq is taken.
    for secret in ["200", "255"] {
        let (mut w, mut now) = bootstrapped(&[secret]);
        let body = format!(
            r#"{{"event":"end","status":{secret},"receipt":"/p","redacted":false,"_schema":{{"id":"parley-vous.end","version":"2.0.0"}}}}"#
        );
        let refused = w
            .line(
                &mut now,
                &Record::parse(&body).expect("record"),
                &Scrub::Tool,
            )
            .unwrap_err();
        assert_eq!(
            refused,
            Refusal::Invalid(Violation::Integer {
                at: "/status".into(),
                fault: IntegerFault::NotAnInteger
            }),
            "{secret}"
        );
        assert_eq!(w.next_seq(), 1);
    }
}

#[test]
fn a_secret_that_equals_a_boolean_or_any_typed_field_refuses_the_line() {
    // C-F-4: `redacted: false` with the secret `false` came out as the string "[redacted]", a
    // line the schema forbids. Every typed field is checked, so it is refused, naming the field.
    let (mut w, mut now) = bootstrapped(&["false"]);
    let body = r#"{"event":"end","status":0,"receipt":"/p","redacted":false,"_schema":{"id":"parley-vous.end","version":"2.0.0"}}"#;
    let refused = w
        .line(
            &mut now,
            &Record::parse(body).expect("record"),
            &Scrub::Tool,
        )
        .unwrap_err();
    assert_eq!(
        refused,
        Refusal::Invalid(Violation::Type {
            at: "/redacted".into()
        })
    );
    assert_eq!(w.next_seq(), 1);
    // A writer-built `end` leaves its scalars alone, so the same secret does not refuse it.
    let line = w
        .line(
            &mut now,
            &Record::parse(body).expect("record"),
            &Scrub::Writer { verbatim: &[] },
        )
        .expect("a writer's own scalars are not scrubbed");
    assert!(line.text().contains(r#""redacted":false"#));
}
