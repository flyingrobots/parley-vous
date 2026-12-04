//! `receiptExtra` (spec §1.3, §5, §5.3): one event written as two copies, the stream's and the
//! receipt's, with the same `seq`, `t` and `event` and different bytes. The receipt's copy carries
//! members the stream's omits, and the copies agree on every member they share. Through the
//! in-memory ports.
//!
//! The TypeScript writer's rows PE-17e and the `receiptExtra` half of PE-19c
//! (`docs/topics/parley-emit/test-plan.md`), with the `receiptExtra` halves of PE-17d (an envelope
//! member in the extra), PE-29e (either copy made invalid by redaction) and spec §5's page whose
//! receipt copy is the large one.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly"
)]

use parley_vous_core::memory::{
    MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams,
};
use parley_vous_core::messages::HeadEffects;
use parley_vous_core::port::{
    Access, Filesystem, MonotonicNanos, StreamName, UnixMillis, UnixNanos,
};
use parley_vous_core::write::{
    DeclaredSecrets, HeadInput, LineWriter, Record, Refusal, Route, Run, RunId, Scrub, SecretSet,
    StartConfig, build_head, check_line, collect_secret_values, reserve_run,
};
use serde_json::{Map, Value, json};

struct World {
    fs: MemoryFilesystem,
    env: MemoryEnvironment,
    clock: MemoryClock,
    streams: MemoryStreams,
}

fn world() -> World {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/work", Access::Default).unwrap();
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("XDG_STATE_HOME", "/state");
    World {
        fs,
        env,
        clock: MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0)),
        streams: MemoryStreams::new(),
    }
}

/// A started run holding `secrets`, its head written, ready for lines.
fn started(w: &mut World, secrets: &[&str]) -> Run {
    let cfg = StartConfig {
        tool: "count",
        version: "0.1.0",
        session: None,
        inv: None,
        dry_run: false,
        secrets: SecretSet::new(secrets.iter().copied()),
        early_failure: None,
    };
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut MemoryRandomness::from_seed(11),
        &mut w.streams,
        &cfg,
    )
    .unwrap();
    let began = reserved
        .bootstrap(&mut w.fs, &mut w.clock, &mut w.streams, &cfg)
        .unwrap();
    let mut run = Run::new(began);
    let argv = vec!["count".to_owned()];
    let mut env = w.env.clone();
    let vars: Vec<String> = (0..secrets.len()).map(|i| format!("SECRET_{i}")).collect();
    for (name, value) in vars.iter().zip(secrets) {
        env.set_var(name, value);
    }
    let declared = DeclaredSecrets::classify(vars.iter().map(String::as_str));
    let supplied = collect_secret_values(&argv, &declared, &env).unwrap();
    let head = build_head(
        &HeadInput {
            tool: "count",
            version: "0.1.0",
            inv: None,
            session: None,
            argv: &argv,
            resolved: &Map::new(),
            inputs: &[],
            effects: HeadEffects {
                reads: None,
                writes: None,
                network: None,
                idempotent: None,
                extra: Map::new(),
            },
            dry_run: false,
        },
        &declared,
        &supplied,
    )
    .unwrap();
    run.write_head(&mut w.fs, &mut w.clock, &mut w.streams, &head, &supplied)
        .unwrap();
    run
}

fn record(text: &str) -> Record {
    Record::parse(text).unwrap()
}

/// `members` as the receipt's extra members.
fn extra(members: Value) -> Map<String, Value> {
    let Value::Object(map) = members else {
        panic!("an object");
    };
    map
}

fn emit_extra(
    w: &mut World,
    run: &mut Run,
    route: Route,
    r: &Record,
    receipt_extra: &Map<String, Value>,
) -> Result<(), Refusal> {
    run.emit_with_receipt_extra(
        &mut w.fs,
        &mut w.clock,
        &mut w.streams,
        route,
        r,
        receipt_extra,
        &Scrub::Tool,
    )
    .map(|_| ())
}

fn receipt_text(w: &World, run: &Run) -> String {
    String::from_utf8(w.fs.read(&run.started().place.path).unwrap()).unwrap()
}

fn parsed(text: &str) -> Vec<Value> {
    text.lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn stream_text(w: &World, stream: StreamName) -> String {
    String::from_utf8(w.streams.written(stream).to_vec()).unwrap()
}

fn end(w: &mut World, run: &mut Run, status: u8) -> u8 {
    run.end(&mut w.fs, &mut w.clock, &mut w.streams, status)
        .unwrap()
        .status
}

fn the_event<'a>(lines: &'a [Value], event: &str) -> &'a Value {
    let found: Vec<&Value> = lines.iter().filter(|l| l["event"] == event).collect();
    assert_eq!(found.len(), 1, "one {event}: {lines:?}");
    found.first().copied().unwrap()
}

/// What every sink holds and the next `seq`: a refused call changes none of it.
fn snapshot(w: &World, run: &Run) -> (String, String, String, u64) {
    (
        receipt_text(w, run),
        stream_text(w, StreamName::Stdout),
        stream_text(w, StreamName::Stderr),
        run.started().writer.next_seq(),
    )
}

#[test]
fn a_receipt_extra_member_that_contradicts_the_record_is_refused_before_either_copy_is_written() {
    // PE-17e, the first three cases: another value, another `event`, an object that differs (an
    // array's order is its value, so `[2, 1]` is not `[1, 2]`). Oracle: spec §1.3, "copies MUST
    // agree on every field they share".
    let mut w = world();
    let mut run = started(&mut w, &[]);
    let one =
        record(r#"{"event":"result","value":1,"_schema":{"id":"t.count","version":"1.0.0"}}"#);
    let nested = record(
        r#"{"event":"result","value":1,"at":{"a":1,"b":[1,2]},"_schema":{"id":"t.count","version":"1.0.0"}}"#,
    );
    let before = snapshot(&w, &run);
    for (r, contradiction, member) in [
        (&one, json!({"value": 2}), "/value"),
        (&one, json!({"event": "other"}), "/event"),
        (&nested, json!({"at": {"b": [2, 1], "a": 1}}), "/at"),
    ] {
        let refusal = emit_extra(&mut w, &mut run, Route::Stdout, r, &extra(contradiction))
            .expect_err("refused");
        let Refusal::CopiesDisagree { at } = &refusal else {
            panic!("{member}: {refusal:?}");
        };
        assert_eq!(at.text(), Some(member));
        assert_eq!(
            snapshot(&w, &run),
            before,
            "{member}: nothing written, no seq taken"
        );
    }
    // A caller's defect, not a failed output: the run is as healthy as it was.
    assert_eq!(run.status_now(), 0);
}

#[test]
fn equal_shared_members_in_another_key_order_are_accepted_and_the_receipt_carries_its_own() {
    // PE-17e, the last case: the shared members agree (key order aside) and `rows` is the
    // receipt's alone.
    let mut w = world();
    let mut run = started(&mut w, &[]);
    let r = record(
        r#"{"event":"result","value":3,"at":{"a":1,"b":[1,2]},"_schema":{"id":"t.count","version":"1.0.0"}}"#,
    );
    emit_extra(
        &mut w,
        &mut run,
        Route::Stdout,
        &r,
        &extra(json!({"value": 3, "at": {"b": [1, 2], "a": 1}, "rows": ["x"]})),
    )
    .unwrap();
    assert_eq!(end(&mut w, &mut run, 0), 0);
    let stdout = parsed(&stream_text(&w, StreamName::Stdout));
    let receipt = parsed(&receipt_text(&w, &run));
    let (stream_copy, receipt_copy) = (the_event(&stdout, "result"), the_event(&receipt, "result"));
    // One event: the same `seq`, `t`, `event`, `run` and `_schema`, and equal shared members.
    for shared in ["event", "t", "seq", "run", "_schema", "value", "at"] {
        assert_eq!(stream_copy[shared], receipt_copy[shared], "{shared}");
    }
    assert_eq!(receipt_copy["rows"], json!(["x"]));
    assert!(stream_copy.get("rows").is_none(), "{stream_copy}");
    // The refusal-free sequence has no gap, and every receipt line is one a reader accepts.
    let seqs: Vec<i64> = receipt.iter().map(|l| l["seq"].as_i64().unwrap()).collect();
    assert_eq!(seqs, (1..=3).collect::<Vec<i64>>());
    for text in receipt_text(&w, &run).lines() {
        assert_eq!(check_line(text), Ok(()), "{text}");
    }
}

#[test]
fn one_event_is_rendered_twice_with_one_seq_and_one_t_and_different_bytes() {
    // The line writer's half: the copies are one event (spec §1.3), and the next line takes the
    // next `seq`, so the two copies took one.
    let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
    let run = RunId::generate(&mut clock, &mut MemoryRandomness::from_seed(1));
    let mut writer = LineWriter::new(run, SecretSet::new(["hunter2"]));
    let r = record(r#"{"event":"page","n":1,"_schema":{"id":"t.page","version":"1.0.0"}}"#);
    let copies = writer
        .copies(
            &mut clock,
            &r,
            &extra(json!({"rows": ["a", "hunter2"]})),
            &Scrub::Tool,
            None,
        )
        .unwrap();
    let (stream, receipt) = (copies.stream(), copies.receipt());
    assert_eq!((stream.seq(), stream.t()), (receipt.seq(), receipt.t()));
    assert_eq!(stream.seq(), 0);
    assert_ne!(stream.text(), receipt.text());
    let (s, r): (Value, Value) = (
        serde_json::from_str(stream.text()).unwrap(),
        serde_json::from_str(receipt.text()).unwrap(),
    );
    assert_eq!(s.get("rows"), None);
    assert_eq!(r["rows"], json!(["a", "[redacted]"]));
    // Each copy names the replacements it holds: the stream's holds none.
    assert!(
        stream.redacted_at().is_empty(),
        "{:?}",
        stream.redacted_at()
    );
    assert_eq!(receipt.redacted_at(), ["/rows/1".to_owned()]);
    assert_eq!(writer.next_seq(), 1, "the two copies took one seq");
}

#[test]
fn a_secret_in_receipt_extra_is_replaced_and_recorded() {
    // PE-19c, the `receiptExtra` half: replaced in the receipt's copy, a `redaction` event at
    // `/note` naming the record's `seq`, and `end.redacted` true (spec §5.3).
    let mut w = world();
    let mut run = started(&mut w, &["hunter2"]);
    let r = record(r#"{"event":"result","value":1,"_schema":{"id":"t.count","version":"1.0.0"}}"#);
    emit_extra(
        &mut w,
        &mut run,
        Route::Stdout,
        &r,
        &extra(json!({"note": "token=hunter2"})),
    )
    .unwrap();
    assert_eq!(end(&mut w, &mut run, 0), 0);
    let text = receipt_text(&w, &run);
    assert!(!text.contains("hunter2"), "{text}");
    let receipt = parsed(&text);
    let result = the_event(&receipt, "result");
    assert_eq!(result["note"], "token=[redacted]");
    let redaction = the_event(&receipt, "redaction");
    assert_eq!(
        (redaction["in"].as_i64(), redaction["at"].as_str()),
        (result["seq"].as_i64(), Some("/note"))
    );
    assert_eq!(the_event(&receipt, "end")["redacted"], true);
    let stdout = stream_text(&w, StreamName::Stdout);
    assert!(!stdout.contains("hunter2"), "{stdout}");
    assert!(
        the_event(&parsed(&stdout), "result").get("note").is_none(),
        "the note is the receipt's alone: {stdout}"
    );
}

#[test]
fn an_envelope_member_in_receipt_extra_is_refused() {
    // PE-17d, the `receiptExtra` half: the writer owns `t`, `seq`, `run` and the stamp.
    let mut w = world();
    let mut run = started(&mut w, &[]);
    let r = record(r#"{"event":"result","value":1,"_schema":{"id":"t.count","version":"1.0.0"}}"#);
    let before = snapshot(&w, &run);
    for owned in ["t", "seq", "run", "_schema"] {
        let mut members = Map::new();
        members.insert(owned.to_owned(), json!("other"));
        assert_eq!(
            emit_extra(&mut w, &mut run, Route::Stdout, &r, &members),
            Err(Refusal::OwnedMember {
                name: owned.to_owned()
            })
        );
        assert_eq!(snapshot(&w, &run), before, "{owned}");
    }
}

#[test]
fn a_receipt_copy_over_the_threshold_is_stored_beside_the_receipt_and_the_stream_copy_is_whole() {
    // Spec §5's page: the stream copy is small, the receipt copy carries the rows and is the one
    // stored beside the receipt.
    let mut w = world();
    let mut run = started(&mut w, &[]);
    let r = record(r#"{"event":"page","n":1,"_schema":{"id":"t.page","version":"1.0.0"}}"#);
    let rows: Vec<String> = (0..2_000).map(|i| format!("row {i:0>40}")).collect();
    emit_extra(
        &mut w,
        &mut run,
        Route::Stdout,
        &r,
        &extra(json!({ "rows": rows })),
    )
    .unwrap();
    let stdout = parsed(&stream_text(&w, StreamName::Stdout));
    let page = the_event(&stdout, "page");
    assert!(page.get("rows").is_none(), "{page}");
    let receipt = parsed(&receipt_text(&w, &run));
    assert!(
        receipt.iter().all(|l| l["event"] != "page"),
        "stored, not inline"
    );
    let sidecar = the_event(&receipt, "sidecar");
    assert_eq!(sidecar["source"], page["seq"]);
    let stored =
        w.fs.read(&format!(
            "{}/{}",
            run.started().place.dir,
            sidecar["path"].as_str().unwrap()
        ))
        .unwrap();
    let stored: Value = serde_json::from_slice(&stored).unwrap();
    assert_eq!(stored["rows"].as_array().map(Vec::len), Some(2_000));
    assert_eq!(
        (stored["seq"].clone(), stored["t"].clone()),
        (page["seq"].clone(), page["t"].clone())
    );
}

/// A document that holds `n` to an integer, for a tool's own pair.
fn integer_n() -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "type": "object",
        "properties": {"n": {"type": "integer"}}
    })
}

#[test]
fn with_receipt_extra_neither_copy_is_written_when_redaction_makes_either_invalid() {
    // PE-29e: the typed field in the receipt's extra while the stream copy is valid, then the
    // reverse. The secret `4242` becomes `[redacted]`, which `n`'s schema refuses (spec §5.3).
    for (body, more) in [
        (r#""value":1"#, json!({"n": 4242})),
        (r#""n":4242"#, json!({"value": 1})),
    ] {
        let mut w = world();
        let mut run = started(&mut w, &["4242"]);
        run.hold_schema("t.count", "1.0.0", integer_n());
        let before = snapshot(&w, &run);
        let r = record(&format!(
            r#"{{"event":"result",{body},"_schema":{{"id":"t.count","version":"1.0.0"}}}}"#
        ));
        let refusal = emit_extra(&mut w, &mut run, Route::Stdout, &r, &extra(more.clone()))
            .expect_err("withheld");
        assert!(
            matches!(refusal, Refusal::Withheld(_)),
            "{more}: {refusal:?}"
        );
        assert_eq!(snapshot(&w, &run), before, "{more}: no copy, no seq");
        assert_eq!(end(&mut w, &mut run, 0), 4);
        let receipt = parsed(&receipt_text(&w, &run));
        assert!(
            receipt.iter().all(|l| l["event"] != "result"),
            "{receipt:?}"
        );
        assert_eq!(
            the_event(&receipt, "error")["code"],
            "redaction.schema_conflict"
        );
    }
}

#[test]
fn a_receipt_member_of_a_writer_built_record_is_scrubbed_even_under_a_verbatim_name() {
    // `verbatim` names members of the record the writer built; a receipt's own member of the same
    // name is not one of them, and a secret in it is replaced and recorded (spec §5.3).
    let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
    let run = RunId::generate(&mut clock, &mut MemoryRandomness::from_seed(1));
    let mut writer = LineWriter::new(run, SecretSet::new(["hunter2"]));
    let r =
        record(r#"{"event":"progress","done":1,"_schema":{"id":"t.progress","version":"1.0.0"}}"#);
    let copies = writer
        .copies(
            &mut clock,
            &r,
            &extra(json!({"note": "token hunter2"})),
            &Scrub::Writer {
                verbatim: &["note"],
            },
            None,
        )
        .unwrap();
    let receipt = copies.receipt();
    assert!(!receipt.text().contains("hunter2"), "{}", receipt.text());
    assert_eq!(receipt.redacted_at(), ["/note".to_owned()]);
}

#[test]
fn a_receipt_member_under_a_verbatim_name_is_scrubbed_on_the_receipt_route_too() {
    // With no stream copy the receipt's members join the record's, and are still not the
    // builder's: a secret in one is replaced and recorded (spec §5.3).
    let mut w = world();
    let mut run = started(&mut w, &["hunter2"]);
    let step = record(
        r#"{"event":"receipt.step","decision":"read","because":"asked","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}"#,
    );
    run.emit_with_receipt_extra(
        &mut w.fs,
        &mut w.clock,
        &mut w.streams,
        Route::Receipt,
        &step,
        &extra(json!({"note": "token hunter2"})),
        &Scrub::Writer {
            verbatim: &["note"],
        },
    )
    .unwrap();
    assert_eq!(end(&mut w, &mut run, 0), 0);
    let text = receipt_text(&w, &run);
    assert!(!text.contains("hunter2"), "{text}");
    let receipt = parsed(&text);
    let redaction = the_event(&receipt, "redaction");
    assert_eq!(
        (redaction["in"].clone(), redaction["at"].as_str()),
        (
            the_event(&receipt, "receipt.step")["seq"].clone(),
            Some("/note")
        )
    );
}

/// A writer-built `progress` record of a tool's own pair.
fn progress() -> Record {
    record(r#"{"event":"progress","done":1,"_schema":{"id":"t.progress","version":"1.0.0"}}"#)
}

#[test]
fn a_receipt_member_at_a_writer_exempt_path_is_scrubbed_as_tool_text() {
    // `/name` is a writer-built record's own position, never scrubbed when the builder supplied
    // it. A receipt-only `name` is the extra's, not the builder's: it is scrubbed as a tool's text
    // and recorded (spec §5.3; coordinator's ruling on flyingrobots/parley-vous#349, option B).
    for route in [Route::Stdout, Route::Receipt] {
        let mut w = world();
        let mut run = started(&mut w, &["hunter2"]);
        run.emit_with_receipt_extra(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            route,
            &progress(),
            &extra(json!({"name": "hunter2"})),
            &Scrub::Writer { verbatim: &[] },
        )
        .unwrap();
        assert_eq!(end(&mut w, &mut run, 0), 0);
        let text = receipt_text(&w, &run);
        assert!(!text.contains("hunter2"), "{route:?}: {text}");
        let stdout = stream_text(&w, StreamName::Stdout);
        assert!(!stdout.contains("hunter2"), "{route:?}: {stdout}");
        let receipt = parsed(&text);
        let line = the_event(&receipt, "progress");
        assert_eq!(line["name"], "[redacted]", "{route:?}");
        let redaction = the_event(&receipt, "redaction");
        assert_eq!(
            (redaction["in"].clone(), redaction["at"].as_str()),
            (line["seq"].clone(), Some("/name")),
            "{route:?}"
        );
        assert_eq!(the_event(&receipt, "end")["redacted"], true, "{route:?}");
    }
}

#[test]
fn a_writer_built_record_whose_receipt_member_redaction_breaks_its_schema_is_withheld() {
    // The held schema wants a five-character `note` when present. The receipt-only `note` is a
    // five-character declared secret: valid as handed over, `[redacted]` (ten) once scrubbed.
    // Spec §5.3: neither copy is written, no `seq` is taken, and the run ends 4 with the error
    // that stands in for the record.
    let five = json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "type": "object",
        "properties": {"note": {"type": "string", "minLength": 5, "maxLength": 5}}
    });
    for route in [Route::Stdout, Route::Receipt] {
        let mut w = world();
        let mut run = started(&mut w, &["abcde"]);
        run.hold_schema("t.progress", "1.0.0", five.clone());
        let before = snapshot(&w, &run);
        let refusal = run
            .emit_with_receipt_extra(
                &mut w.fs,
                &mut w.clock,
                &mut w.streams,
                route,
                &progress(),
                &extra(json!({"note": "abcde"})),
                &Scrub::Writer { verbatim: &[] },
            )
            .expect_err("withheld");
        assert!(
            matches!(refusal, Refusal::Withheld(_)),
            "{route:?}: {refusal:?}"
        );
        assert_eq!(snapshot(&w, &run), before, "{route:?}: no copy, no seq");
        assert_eq!(end(&mut w, &mut run, 0), 4, "{route:?}");
        let text = receipt_text(&w, &run);
        assert!(!text.contains("abcde"), "{route:?}: {text}");
        let receipt = parsed(&text);
        assert!(
            receipt.iter().all(|l| l["event"] != "progress"),
            "{route:?}: {receipt:?}"
        );
        assert_eq!(
            the_event(&receipt, "error")["code"],
            "redaction.schema_conflict",
            "{route:?}"
        );
    }
}

#[test]
fn a_receipt_member_whose_name_is_renamed_stays_off_the_stream() {
    // The receipt-only key itself holds a declared secret. The receipt copy carries it under its
    // scrubbed name, a `redaction` event points at that member, and stdout carries the member
    // under neither name (spec §1.3, §5.3).
    let tool = record(r#"{"event":"result","n":1,"_schema":{"id":"t.count","version":"1.0.0"}}"#);
    for (r, scrub) in [
        (&tool, Scrub::Tool),
        (&progress(), Scrub::Writer { verbatim: &[] }),
    ] {
        let mut w = world();
        let mut run = started(&mut w, &["hunter2"]);
        run.emit_with_receipt_extra(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            r,
            &extra(json!({"my hunter2": "kept"})),
            &scrub,
        )
        .unwrap();
        assert_eq!(end(&mut w, &mut run, 0), 0);
        let receipt = parsed(&receipt_text(&w, &run));
        let event = r.event();
        let line = the_event(&receipt, event);
        assert_eq!(line["my [redacted]"], "kept", "{scrub:?}: {line}");
        assert!(line.get("my hunter2").is_none(), "{scrub:?}: {line}");
        let redaction = the_event(&receipt, "redaction");
        let at = redaction["at"].as_str().unwrap();
        assert_eq!(at, "/my [redacted]", "{scrub:?}");
        assert_eq!(redaction["in"], line["seq"], "{scrub:?}");
        assert_eq!(line.pointer(at), Some(&json!("kept")), "{scrub:?}");
        let stdout = stream_text(&w, StreamName::Stdout);
        let copy = the_event(&parsed(&stdout), event).clone();
        assert!(copy.get("my [redacted]").is_none(), "{scrub:?}: {copy}");
        assert!(copy.get("my hunter2").is_none(), "{scrub:?}: {copy}");
        assert!(
            !stdout.contains("hunter2") && !stdout.contains("kept"),
            "{scrub:?}: {stdout}"
        );
    }
}
