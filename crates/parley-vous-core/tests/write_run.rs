//! A run after its bootstrap line (spec §3.3, §3.4, §5, §5.3, §5.4): the head and the lines after
//! it, the sinks, sidecars, `redaction` events, `end` and the exit status. Through the in-memory
//! ports.
//!
//! The TypeScript writer's rows PE-1a, 4a, 4b, 9a, 9b, 11a, 17a, 17b, 17c, 20b, 21e and 35d, the
//! carried cases of a receipt removed while its run writes and of a failed receipt write, and the
//! relocation warning after the head. PE-17e and PE-19c's `receiptExtra` half are in
//! `write_receipt_extra.rs`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly"
)]

use parley_vous_core::digest::sha256_hex;
use parley_vous_core::memory::{
    MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams,
};
use parley_vous_core::messages::ReceiptInputs;
use parley_vous_core::messages::{End, HeadEffects, Sidecar, from_line};
use parley_vous_core::port::{
    Access, Filesystem, MonotonicNanos, StreamName, UnixMillis, UnixNanos,
};
use parley_vous_core::write::{
    DeclaredInput, DeclaredSecrets, HeadInput, Inputs, Question, Record, Refusal, Route, Run,
    Scrub, SecretSet, StartConfig, build_head, check_line, collect_secret_values, reserve_run,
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

fn config<'a>(secrets: &[&str]) -> StartConfig<'a> {
    StartConfig {
        tool: "count",
        version: "0.1.0",
        session: None,
        inv: None,
        dry_run: false,
        secrets: SecretSet::new(secrets.iter().copied()),
        early_failure: None,
    }
}

fn effects() -> HeadEffects {
    HeadEffects {
        reads: Some(vec!["<cwd>/**".into()]),
        writes: Some(vec![]),
        network: Some(false),
        idempotent: Some(true),
        extra: Map::new(),
    }
}

/// A started run, its head written, ready for lines.
fn started(w: &mut World, secrets: &[&str], resolved: &Map<String, Value>) -> Run {
    started_with_output(
        w,
        secrets,
        resolved,
        parley_vous_core::write::OutputMode::default(),
    )
}

fn started_with_output(
    w: &mut World,
    secrets: &[&str],
    resolved: &Map<String, Value>,
    output: parley_vous_core::write::OutputMode,
) -> Run {
    let cfg = config(secrets);
    let reserved = parley_vous_core::write::reserve_run_with_output(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut MemoryRandomness::from_seed(11),
        &mut w.streams,
        &cfg,
        output,
    )
    .unwrap();
    let began = reserved
        .bootstrap(&mut w.fs, &mut w.clock, &mut w.streams, &cfg)
        .unwrap();
    let mut run = Run::new(began);
    let argv = vec!["count".to_owned()];
    // The head is built from the very secrets the run's writer holds.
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
            resolved,
            inputs: &[],
            effects: effects(),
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

fn result(n: u32) -> Record {
    record(&format!(
        r#"{{"event":"result","n":{n},"_schema":{{"id":"x.result","version":"1.0.0"}}}}"#
    ))
}

fn emit(w: &mut World, run: &mut Run, route: Route, r: &Record) {
    run.emit(
        &mut w.fs,
        &mut w.clock,
        &mut w.streams,
        route,
        r,
        &Scrub::Tool,
    )
    .unwrap();
}

fn receipt(w: &World, run: &Run) -> Vec<Value> {
    let text = String::from_utf8(w.fs.read(&run.started().place.path).unwrap()).unwrap();
    text.lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn lines(w: &World, stream: StreamName) -> Vec<Value> {
    String::from_utf8(w.streams.written(stream).to_vec())
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn events(v: &[Value]) -> Vec<&str> {
    v.iter().map(|l| l["event"].as_str().unwrap()).collect()
}

fn end(w: &mut World, run: &mut Run, status: u8) -> u8 {
    run.end(&mut w.fs, &mut w.clock, &mut w.streams, status)
        .unwrap()
        .status
}

#[test]
fn a_golden_run_conforms_line_by_line() {
    // PE-1a.
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    emit(
        &mut w,
        &mut run,
        Route::Receipt,
        &record(
            r#"{"event":"receipt.step","decision":"read","because":"asked","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}"#,
        ),
    );
    emit(&mut w, &mut run, Route::Stdout, &result(1));
    emit(
        &mut w,
        &mut run,
        Route::Stderr,
        &record(
            r#"{"event":"warning","code":"input.guessed","problem":"guessed","_schema":{"id":"parley-vous.warning","version":"1.0.0"}}"#,
        ),
    );
    assert_eq!(end(&mut w, &mut run, 0), 0);
    let stdout = lines(&w, StreamName::Stdout);
    let stderr = lines(&w, StreamName::Stderr);
    let receipt = receipt(&w, &run);
    assert_eq!(events(&stdout), ["run", "result", "end"]);
    assert_eq!(events(&stderr), ["warning"]);
    assert_eq!(
        events(&receipt),
        ["receipt.head", "receipt.step", "result", "warning", "end"]
    );
    assert_eq!(stdout[0]["seq"], 0);
    assert_eq!(receipt[0]["seq"], 1, "the head is the receipt's first line");
    let seqs: Vec<i64> = receipt.iter().map(|l| l["seq"].as_i64().unwrap()).collect();
    assert_eq!(seqs, [1, 2, 3, 4, 5]);
    // The stream copy and the receipt copy are one event.
    assert_eq!(stdout[1], receipt[2]);
    assert_eq!(stderr[0], receipt[3]);
    let last = stdout.last().unwrap();
    assert_eq!(last, receipt.last().unwrap());
    let end: End = from_line(&last.to_string()).unwrap();
    assert!(!end.redacted && end.status == 0);
    assert_eq!(end.receipt, run.started().place.path);
    for text in String::from_utf8(w.fs.read(&run.started().place.path).unwrap())
        .unwrap()
        .lines()
    {
        assert_eq!(check_line(text), Ok(()));
    }
}

#[test]
fn an_uncaught_failure_is_an_error_line_and_a_complete_failed_receipt() {
    // PE-4a.
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    run.uncaught(&mut w.fs, &mut w.clock, &mut w.streams, "boom")
        .unwrap();
    assert_eq!(run.status_now(), 2);
    assert_eq!(end(&mut w, &mut run, 2), 2);
    let stderr = lines(&w, StreamName::Stderr);
    assert_eq!(stderr[0]["code"], "uncaught.exception");
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "error", "end"]);
    assert_eq!(r[2]["status"], 2);
}

#[test]
fn a_reported_error_closes_with_two_and_end_zero_after_it_is_refused() {
    // PE-4b and PE-20b.
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    emit(
        &mut w,
        &mut run,
        Route::Stderr,
        &record(
            r#"{"event":"error","code":"a.b","problem":"p","_schema":{"id":"parley-vous.error","version":"1.0.0"}}"#,
        ),
    );
    assert_eq!(
        run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0)
            .unwrap_err(),
        Refusal::StatusContradictsError
    );
    assert!(!run.has_ended(), "a refused end ends nothing");
    assert_eq!(end(&mut w, &mut run, 2), 2);
}

#[test]
fn nothing_follows_end() {
    // PE-9b.
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    assert_eq!(end(&mut w, &mut run, 0), 0);
    let before = (
        w.streams.written(StreamName::Stdout).len(),
        w.streams.written(StreamName::Stderr).len(),
        w.fs.read(&run.started().place.path).unwrap().len(),
    );
    assert_eq!(
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &result(1),
            &Scrub::Tool
        )
        .unwrap_err(),
        Refusal::AfterEnd
    );
    assert_eq!(
        run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0)
            .unwrap_err(),
        Refusal::AfterEnd
    );
    assert!(
        run.uncaught(&mut w.fs, &mut w.clock, &mut w.streams, "x")
            .is_err()
    );
    let after = (
        w.streams.written(StreamName::Stdout).len(),
        w.streams.written(StreamName::Stderr).len(),
        w.fs.read(&run.started().place.path).unwrap().len(),
    );
    assert_eq!(before, after);
}

#[test]
fn a_sink_failure_before_end_is_reported_and_the_run_ends_four() {
    // PE-9a.
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    w.streams.refuse(StreamName::Stdout);
    emit(&mut w, &mut run, Route::Stdout, &result(1));
    assert_eq!(run.status_now(), 4);
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let stderr = lines(&w, StreamName::Stderr);
    assert_eq!(stderr[0]["code"], "sink.stdout_failed");
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "result", "error", "end"]);
    assert_eq!(r.last().unwrap()["status"], 4);
    // Reported once, however many lines follow.
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    w.streams.refuse(StreamName::Stdout);
    emit(&mut w, &mut run, Route::Stdout, &result(1));
    emit(&mut w, &mut run, Route::Stdout, &result(2));
    assert_eq!(lines(&w, StreamName::Stderr).len(), 1);
}

#[test]
fn a_stdout_that_refused_the_bootstrap_line_still_has_the_head_first() {
    // PE-17b.
    let mut w = world();
    w.streams.refuse(StreamName::Stdout);
    let mut run = started(&mut w, &[], &Map::new());
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "error", "end"]);
    assert_eq!(r[1]["code"], "sink.stdout_failed");
    assert_eq!(r[2]["status"], 4);
}

#[test]
fn a_head_over_the_sidecar_threshold_is_still_the_receipts_first_line() {
    // PE-17a.
    let mut w = world();
    let mut resolved = Map::new();
    resolved.insert("blob".into(), json!("x".repeat(70_000)));
    let mut run = started(&mut w, &[], &resolved);
    assert_eq!(end(&mut w, &mut run, 0), 0);
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "end"]);
    assert!(r[0]["resolved"]["blob"].as_str().unwrap().len() > 65_536);
}

fn big(n: u32) -> Record {
    record(&format!(
        r#"{{"event":"result","n":{n},"blob":"{}","_schema":{{"id":"x.result","version":"1.0.0"}}}}"#,
        "x".repeat(70_000)
    ))
}

#[test]
fn a_large_record_is_stored_beside_the_receipt_and_the_receipt_describes_the_stored_bytes() {
    // PE-11a and PE-35d.
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    let emitted = run
        .emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &big(7),
            &Scrub::Tool,
        )
        .unwrap();
    assert_eq!(end(&mut w, &mut run, 0), 0);
    let stdout = lines(&w, StreamName::Stdout);
    assert_eq!(stdout[1]["n"], 7, "the stream copy is intact");
    assert_eq!(stdout[1]["blob"].as_str().unwrap().len(), 70_000);
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "sidecar", "end"]);
    let event: Sidecar = from_line(&r[1].to_string()).unwrap();
    assert_eq!(event.source, i64::try_from(emitted.line.seq()).unwrap());
    assert_eq!(r[1]["seq"].as_u64().unwrap(), emitted.line.seq() + 1);
    let stored =
        w.fs.read(&format!("{}/{}", run.started().place.dir, event.path))
            .unwrap();
    assert_eq!(stored, emitted.line.text().as_bytes());
    assert_eq!(event.bytes, i64::try_from(stored.len()).unwrap());
    assert_eq!(event.sha256, sha256_hex(&stored));
    assert!(!event.path.starts_with('/') && !event.path.contains(".."));
    // The directory the core made for the run, and the sidecar in it, are the owner's alone.
    let run_dir = format!("{}/{}", run.started().place.dir, run.started().writer.id());
    assert_eq!(w.fs.access(&run_dir), Some(Access::OwnerOnly));
    assert_eq!(
        w.fs.access(&format!("{}/{}", run.started().place.dir, event.path)),
        Some(Access::OwnerOnly)
    );
}

#[test]
fn a_sidecar_that_cannot_be_written_leaves_the_record_inline_and_the_run_ends_four() {
    // PE-17c and PE-21e: a file where the sidecar directory should go.
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    let blocked = format!("{}/{}", run.started().place.dir, run.started().writer.id());
    w.fs.create_new(&blocked, b"in the way", Access::Default)
        .unwrap();
    emit(&mut w, &mut run, Route::Stdout, &big(1));
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "result", "error", "end"]);
    assert_eq!(r[1]["blob"].as_str().unwrap().len(), 70_000);
    assert_eq!(r[2]["code"], "sink.sidecar_failed");
    assert_eq!(r[3]["status"], 4);
    assert_eq!(
        lines(&w, StreamName::Stderr)[0]["code"],
        "sink.sidecar_failed"
    );
    // The report does not claim the fallback succeeded: the receipt had not taken it yet.
    assert!(!r[2]["problem"].as_str().unwrap().contains("inline"));
}

#[test]
fn a_secret_replaced_in_a_line_is_recorded_in_a_redaction_event_and_end_says_so() {
    let mut w = world();
    let mut run = started(&mut w, &["hunter2"], &Map::new());
    emit(
        &mut w,
        &mut run,
        Route::Stdout,
        &record(
            r#"{"event":"result","note":"hunter2","_schema":{"id":"x.result","version":"1.0.0"}}"#,
        ),
    );
    assert_eq!(end(&mut w, &mut run, 0), 0);
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "result", "redaction", "end"]);
    assert_eq!(r[1]["note"], "[redacted]");
    assert_eq!(
        (r[2]["in"].as_i64(), r[2]["at"].as_str()),
        (r[1]["seq"].as_i64(), Some("/note"))
    );
    assert_eq!(r[3]["redacted"], true);
    assert!(
        !String::from_utf8(w.streams.written(StreamName::Stdout).to_vec())
            .unwrap()
            .contains("hunter2")
    );
}

#[test]
fn the_relocation_warning_is_seq_two_after_the_head() {
    let mut w = world();
    w.fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    w.fs.create_new("/work/.parley-vous/.gitignore", b"*.log\n", Access::Default)
        .unwrap();
    let mut run = started(&mut w, &[], &Map::new());
    assert_eq!(end(&mut w, &mut run, 0), 0);
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "warning", "end"]);
    assert_eq!(
        (r[0]["seq"].as_i64(), r[1]["seq"].as_i64()),
        (Some(1), Some(2))
    );
    assert_eq!(r[1]["code"], "receipt.relocated");
    assert_eq!(
        lines(&w, StreamName::Stderr)[0],
        r[1],
        "one event on both sinks"
    );
}

#[test]
fn a_receipt_removed_while_its_run_writes_ends_the_run_four_and_is_not_created_again() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    let path = run.started().place.path.clone();
    w.fs.remove_file(&path).unwrap();
    emit(&mut w, &mut run, Route::Stdout, &result(1));
    assert_eq!(end(&mut w, &mut run, 0), 4);
    assert!(w.fs.metadata(&path).is_err(), "not created again");
    let stderr = lines(&w, StreamName::Stderr);
    assert_eq!(stderr[0]["code"], "sink.receipt_failed");
    let stdout = lines(&w, StreamName::Stdout);
    assert_eq!(stdout.last().unwrap()["status"], 4);
}

// --- after the first review ---

/// A started run whose head is not yet written, with the head to write.
fn prepared(
    w: &mut World,
    secrets: &[&str],
) -> (
    Run,
    parley_vous_core::write::Head,
    parley_vous_core::write::Supplied,
) {
    let cfg = config(secrets);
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
            effects: effects(),
            dry_run: false,
        },
        &declared,
        &supplied,
    )
    .unwrap();
    (Run::new(began), head, supplied)
}

fn snapshot(w: &World, run: &Run) -> (usize, usize, Vec<u8>, u64) {
    (
        w.streams.written(StreamName::Stdout).len(),
        w.streams.written(StreamName::Stderr).len(),
        w.fs.read(&run.started().place.path).unwrap(),
        run.started().writer.next_seq(),
    )
}

#[test]
fn the_events_the_writer_owns_are_refused_before_a_seq_or_a_byte() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    for event in [
        "end",
        "run",
        "receipt.head",
        "sidecar",
        "redaction",
        "startup.failed",
    ] {
        let before = snapshot(&w, &run);
        let r = record(&format!(
            r#"{{"event":"{event}","_schema":{{"id":"x.y","version":"1.0.0"}}}}"#
        ));
        for route in [Route::Stdout, Route::Stderr, Route::Receipt] {
            assert_eq!(
                run.emit(
                    &mut w.fs,
                    &mut w.clock,
                    &mut w.streams,
                    route,
                    &r,
                    &Scrub::Tool
                )
                .unwrap_err(),
                Refusal::ReservedEvent,
                "{event}"
            );
        }
        assert_eq!(before, snapshot(&w, &run), "{event}");
        assert!(!run.has_ended());
    }
    assert_eq!(end(&mut w, &mut run, 0), 0);
}

#[test]
fn the_head_is_written_once_and_first() {
    let mut w = world();
    let (mut run, head, supplied) = prepared(&mut w, &[]);
    let before = snapshot(&w, &run);
    assert_eq!(
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &result(1),
            &Scrub::Tool
        )
        .unwrap_err(),
        Refusal::OutOfOrder
    );
    assert_eq!(
        run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0)
            .unwrap_err(),
        Refusal::OutOfOrder
    );
    assert!(
        run.uncaught(&mut w.fs, &mut w.clock, &mut w.streams, "x")
            .is_err()
    );
    assert_eq!(before, snapshot(&w, &run));
    run.write_head(&mut w.fs, &mut w.clock, &mut w.streams, &head, &supplied)
        .unwrap();
    let once = snapshot(&w, &run);
    assert_eq!(
        run.write_head(&mut w.fs, &mut w.clock, &mut w.streams, &head, &supplied)
            .unwrap_err(),
        Refusal::OutOfOrder
    );
    assert_eq!(once, snapshot(&w, &run));
    assert_eq!(end(&mut w, &mut run, 0), 0);
    assert_eq!(events(&receipt(&w, &run)), ["receipt.head", "end"]);
}

#[test]
fn a_secret_that_overlaps_the_sidecar_reference_keeps_the_record_inline() {
    // The record is `seq` 3, after the head and the `secret.short` warning the short secret gets
    // (#387), so the path `<run>/3.json` would be scrubbed to `<run>[redacted]json`, which names
    // no file; the receipt's own path (`<run>.jsonl`) does not hold the secret.
    let mut w = world();
    let mut run = started(&mut w, &["/3."], &Map::new());
    let emitted = run
        .emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &big(1),
            &Scrub::Tool,
        )
        .unwrap();
    assert!(emitted.sidecar.is_none());
    assert_eq!(end(&mut w, &mut run, 0), 0);
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "warning", "result", "end"]);
    assert_eq!(r[2]["blob"].as_str().unwrap().len(), 70_000);
    let dir = format!("{}/{}", run.started().place.dir, run.started().writer.id());
    assert!(w.fs.metadata(&dir).is_err(), "nothing was stored");
}

/// Reads fine, then not at all: a clock that fails at one point of a run.
struct Flaky {
    good: u32,
}

impl parley_vous_core::port::Clock for Flaky {
    fn wall(&mut self) -> UnixMillis {
        if self.good == 0 {
            return UnixMillis::new(-1);
        }
        self.good -= 1;
        UnixMillis::new(1_796_181_228_333)
    }

    fn monotonic(&mut self) -> MonotonicNanos {
        MonotonicNanos::new(0)
    }
}

#[test]
fn a_relocation_warning_that_cannot_be_written_is_a_protocol_output_failure() {
    let mut w = world();
    w.fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    w.fs.create_new("/work/.parley-vous/.gitignore", b"*.log\n", Access::Default)
        .unwrap();
    let (mut run, head, supplied) = prepared(&mut w, &[]);
    // The head's line reads the clock once; the warning's reading is the one that fails.
    run.write_head(
        &mut w.fs,
        &mut Flaky { good: 1 },
        &mut w.streams,
        &head,
        &supplied,
    )
    .unwrap();
    assert_eq!(run.status_now(), 4);
    assert_eq!(end(&mut w, &mut run, 0), 4);
    // The diagnostic could not be built with the clock that just refused: it waits, and the next
    // valid reading before `end` writes it, ahead of `end`.
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "error", "end"]);
    assert_eq!(r[1]["code"], "sink.warning_failed");
    assert_eq!(r[2]["status"], 4);
    assert_eq!(
        lines(&w, StreamName::Stderr)[0]["code"],
        "sink.warning_failed"
    );
}

#[test]
fn end_waits_for_a_diagnostic_a_sink_can_take_and_a_clock_that_never_recovers_cannot_end() {
    let mut w = world();
    w.fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    w.fs.create_new("/work/.parley-vous/.gitignore", b"*.log\n", Access::Default)
        .unwrap();
    let (mut run, head, supplied) = prepared(&mut w, &[]);
    run.write_head(
        &mut w.fs,
        &mut Flaky { good: 1 },
        &mut w.streams,
        &head,
        &supplied,
    )
    .unwrap();
    let before = snapshot(&w, &run);
    // The clock is still bad: the diagnostic cannot be written, so `end` is not written either.
    assert!(matches!(
        run.end(&mut w.fs, &mut Flaky { good: 0 }, &mut w.streams, 0),
        Err(Refusal::ClockOutOfRange { .. })
    ));
    assert!(!run.has_ended());
    assert_eq!(before, snapshot(&w, &run));
    // Once the clock recovers the run can still close its receipt.
    assert_eq!(end(&mut w, &mut run, 0), 4);
    assert_eq!(events(&receipt(&w, &run)), ["receipt.head", "error", "end"]);
}

#[test]
fn only_a_run_that_earned_a_reserved_status_ends_with_it() {
    // §3.4: 3 is a startup failure, 2 a reported structured error, 4 a failed sink.
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    for status in [3, 2] {
        assert_eq!(
            run.end(&mut w.fs, &mut w.clock, &mut w.streams, status)
                .unwrap_err(),
            Refusal::ReservedStatus,
            "{status}"
        );
    }
    assert!(!run.has_ended());
    assert_eq!(end(&mut w, &mut run, 1), 1, "a tool's own status");
    // A recorded sink failure takes precedence over a status the run could not earn.
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    w.streams.refuse(StreamName::Stdout);
    emit(&mut w, &mut run, Route::Stdout, &result(1));
    assert_eq!(end(&mut w, &mut run, 2), 4);
}

#[test]
fn a_second_sink_failure_found_while_reporting_the_first_is_reported_too() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    w.streams.refuse(StreamName::Stdout);
    w.streams.refuse(StreamName::Stderr);
    emit(&mut w, &mut run, Route::Stdout, &result(1));
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    assert_eq!(
        events(&r),
        ["receipt.head", "result", "error", "error", "end"]
    );
    assert_eq!(r[2]["code"], "sink.stdout_failed");
    assert_eq!(r[3]["code"], "sink.stderr_failed");
}

// --- after the third review ---

/// Refuses its first reading, then reads fine: a clock that hiccups once.
struct Hiccup {
    refused: bool,
}

impl parley_vous_core::port::Clock for Hiccup {
    fn wall(&mut self) -> UnixMillis {
        if self.refused {
            return UnixMillis::new(1_796_181_228_333);
        }
        self.refused = true;
        UnixMillis::new(-1)
    }

    fn monotonic(&mut self) -> MonotonicNanos {
        MonotonicNanos::new(0)
    }
}

/// A run with a diagnostic waiting: the relocation warning could not be written.
fn run_with_a_waiting_diagnostic(w: &mut World) -> Run {
    w.fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    w.fs.create_new("/work/.parley-vous/.gitignore", b"*.log\n", Access::Default)
        .unwrap();
    let (mut run, head, supplied) = prepared(w, &[]);
    run.write_head(
        &mut w.fs,
        &mut Flaky { good: 1 },
        &mut w.streams,
        &head,
        &supplied,
    )
    .unwrap();
    run
}

#[test]
fn a_line_is_not_written_ahead_of_a_diagnostic_the_clock_would_not_build() {
    let mut w = world();
    let mut run = run_with_a_waiting_diagnostic(&mut w);
    let before = snapshot(&w, &run);
    assert!(matches!(
        run.emit(
            &mut w.fs,
            &mut Hiccup { refused: false },
            &mut w.streams,
            Route::Stdout,
            &result(1),
            &Scrub::Tool
        ),
        Err(Refusal::ClockOutOfRange { .. })
    ));
    assert_eq!(before, snapshot(&w, &run), "the record was not written");
    // The same call again, with the clock recovered: the diagnostic first, then the record.
    emit(&mut w, &mut run, Route::Stdout, &result(1));
    assert_eq!(end(&mut w, &mut run, 0), 4);
    assert_eq!(
        events(&receipt(&w, &run)),
        ["receipt.head", "error", "result", "end"]
    );
    // `uncaught` is the same call.
    let mut w = world();
    let mut run = run_with_a_waiting_diagnostic(&mut w);
    let before = snapshot(&w, &run);
    assert!(
        run.uncaught(
            &mut w.fs,
            &mut Hiccup { refused: false },
            &mut w.streams,
            "boom"
        )
        .is_err()
    );
    assert_eq!(before, snapshot(&w, &run));
}

#[test]
fn end_that_is_refused_by_the_clock_after_some_diagnostics_leaves_that_progress_and_can_be_retried()
{
    let mut w = world();
    w.streams.refuse(StreamName::Stdout);
    let mut run = run_with_a_waiting_diagnostic(&mut w);
    // Two diagnostics wait: the warning that could not be written, the stdout that refused.
    assert!(matches!(
        run.end(&mut w.fs, &mut Flaky { good: 1 }, &mut w.streams, 0),
        Err(Refusal::ClockOutOfRange { .. })
    ));
    assert!(!run.has_ended());
    let r = receipt(&w, &run);
    assert_eq!(
        events(&r),
        ["receipt.head", "error"],
        "the first diagnostic was written"
    );
    assert_eq!(r[1]["code"], "sink.warning_failed");
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "error", "error", "end"]);
    assert_eq!(r[2]["code"], "sink.stdout_failed");
}

#[test]
fn a_record_refused_after_a_successful_drain_leaves_the_diagnostics_written_and_not_the_record() {
    let mut w = world();
    let mut run = run_with_a_waiting_diagnostic(&mut w);
    let seq_before = run.started().writer.next_seq();
    // A number the writer cannot hold exactly: refused when the record's line is built, which is
    // after the queued diagnostic was written.
    let unwritable = record(
        r#"{"event":"result","n":0.10000000000000001,"_schema":{"id":"x.result","version":"1.0.0"}}"#,
    );
    assert!(matches!(
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &unwritable,
            &Scrub::Tool
        ),
        Err(Refusal::Unrepresentable { .. })
    ));
    let r = receipt(&w, &run);
    assert_eq!(
        events(&r),
        ["receipt.head", "error"],
        "the diagnostic stays written"
    );
    assert_eq!(
        run.started().writer.next_seq(),
        seq_before + 1,
        "and took its seq"
    );
    assert_eq!(
        lines(&w, StreamName::Stdout).len(),
        1,
        "the record was not written (only the bootstrap)"
    );
    // Not written again, and the run can go on. The withheld record is told of with the next
    // call, and the run ends with status 4.
    emit(&mut w, &mut run, Route::Stdout, &result(1));
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    assert_eq!(
        events(&r),
        ["receipt.head", "error", "error", "result", "end"]
    );
    assert_eq!(r[2]["code"], "output.record_withheld");
}

// --- after the bot's threads ---

#[test]
fn a_pointer_that_is_itself_a_secret_refuses_the_record_and_a_marker_in_one_is_left_alone() {
    // The assembled pointer `/note` equals the secret `/note`: the receipt cannot record the place
    // without writing the secret, so the record is refused before a seq.
    let mut w = world();
    let mut run = started(&mut w, &["/note"], &Map::new());
    let before = snapshot(&w, &run);
    let r = record(
        r#"{"event":"result","note":"/note","_schema":{"id":"x.result","version":"1.0.0"}}"#,
    );
    assert_eq!(
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &r,
            &Scrub::Tool
        )
        .unwrap_err(),
        Refusal::PointerCarriesSecret
    );
    assert_eq!(before, snapshot(&w, &run));
    // A secret that spans the separator and a tool's key is refused too.
    let mut w = world();
    let mut run = started(&mut w, &["r/inn"], &Map::new());
    let spanning = record(
        r#"{"event":"result","outer":{"inner":"r/inn"},"_schema":{"id":"x.result","version":"1.0.0"}}"#,
    );
    assert_eq!(
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &spanning,
            &Scrub::Tool
        )
        .unwrap_err(),
        Refusal::PointerCarriesSecret
    );
    // A pointer that holds the marker is written as the scrub found it, though `red` is a piece of
    // the marker.
    let mut w = world();
    let mut run = started(&mut w, &["hunter2", "red"], &Map::new());
    emit(
        &mut w,
        &mut run,
        Route::Stdout,
        &record(
            r#"{"event":"result","pw-hunter2-x":"v","_schema":{"id":"x.result","version":"1.0.0"}}"#,
        ),
    );
    assert_eq!(end(&mut w, &mut run, 0), 0);
    let r = receipt(&w, &run);
    let event = r.iter().find(|l| l["event"] == "redaction").unwrap();
    assert_eq!(event["at"], "/pw-[redacted]-x");
}

#[test]
fn a_secret_key_name_never_appears_in_a_redaction_pointer() {
    let mut w = world();
    let mut run = started(&mut w, &["hunter2"], &Map::new());
    emit(
        &mut w,
        &mut run,
        Route::Stdout,
        &record(
            r#"{"event":"result","pw-hunter2":{"hunter2":1},"_schema":{"id":"x.result","version":"1.0.0"}}"#,
        ),
    );
    assert_eq!(end(&mut w, &mut run, 0), 0);
    let r = receipt(&w, &run);
    let ats: Vec<&str> = r
        .iter()
        .filter(|l| l["event"] == "redaction")
        .map(|l| l["at"].as_str().unwrap())
        .collect();
    assert_ne!(ats.len(), 0);
    for at in ats {
        assert!(at.starts_with("/pw-[redacted]"), "{at}");
    }
    let everything = String::from_utf8(w.fs.read(&run.started().place.path).unwrap()).unwrap();
    assert!(!everything.contains("hunter2"));
}

#[test]
fn a_clock_that_refuses_a_redaction_event_does_not_kill_the_receipt() {
    let mut w = world();
    let mut run = started(&mut w, &["hunter2"], &Map::new());
    let secret = record(
        r#"{"event":"result","note":"hunter2","_schema":{"id":"x.result","version":"1.0.0"}}"#,
    );
    // One good reading: the record's line; the redaction event's reading is refused.
    run.emit(
        &mut w.fs,
        &mut Flaky { good: 1 },
        &mut w.streams,
        Route::Stdout,
        &secret,
        &Scrub::Tool,
    )
    .unwrap();
    assert_eq!(
        run.status_now(),
        4,
        "a clock that cannot give a time is a failed port"
    );
    emit(&mut w, &mut run, Route::Stdout, &result(2));
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    assert_eq!(
        events(&r),
        ["receipt.head", "result", "redaction", "result", "end"],
        "the event waited and was written in order"
    );
    assert_eq!(r[2]["in"], r[1]["seq"]);
    assert_eq!(r[4]["redacted"], true);
    assert_eq!(r[4]["status"], 4);
    assert_eq!(lines(&w, StreamName::Stderr).len(), 0, "no sink failed");
}

#[test]
fn a_sidecar_directory_that_is_a_link_out_of_the_bundle_is_not_written_through() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    w.fs.create_dir_all("/elsewhere", Access::Default).unwrap();
    let link = format!("{}/{}", run.started().place.dir, run.started().writer.id());
    w.fs.symlink(&link, "/elsewhere").unwrap();
    emit(&mut w, &mut run, Route::Stdout, &big(1));
    assert_eq!(end(&mut w, &mut run, 0), 4);
    assert!(
        w.fs.list_dir("/elsewhere").unwrap().is_empty(),
        "nothing was written outside"
    );
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "result", "error", "end"]);
    assert_eq!(
        r[1]["blob"].as_str().unwrap().len(),
        70_000,
        "the record stays inline"
    );
    assert_eq!(r[2]["code"], "sink.sidecar_failed");
}

// --- after the eleventh review: what the writer publishes about redactions ---

use parley_vous_core::port::{ByteWindow, DirHandle, FsError, IfAbsent, Metadata};

/// A filesystem that logs every write it is asked for, can swap one directory for a link when a
/// file is created in it, and says whether it can create inside a directory it holds open.
struct Swapping {
    inner: MemoryFilesystem,
    swap: String,
    to: String,
    anchored: bool,
    writes: Vec<String>,
    /// A path prefix under which `open_dir` fails.
    fail_open: String,
    /// `create_new_in` refuses, having created nothing, with a kind that is not `AlreadyExists`.
    refuse_create: bool,
}

impl Swapping {
    fn swap_now(&mut self, path: &str) {
        if !self.swap.is_empty()
            && path.starts_with(&self.swap)
            && self.inner.metadata(&self.swap).is_ok()
        {
            self.inner.remove_dir_all(&self.swap).unwrap();
            self.inner.symlink(&self.swap, &self.to).unwrap();
        }
    }
}

impl Filesystem for Swapping {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        self.inner.read(path)
    }
    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        self.inner.read_at(path, window)
    }
    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        self.inner.metadata(path)
    }
    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        self.inner.list_dir(path)
    }
    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        self.inner.canonicalize(path)
    }
    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        self.writes.push(format!("create_dir_all {path}"));
        self.inner.create_dir_all(path, access)
    }
    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        self.writes.push(format!("create_new {path}"));
        self.swap_now(path);
        self.inner.create_new(path, bytes, access)
    }
    fn creates_anchored(&self) -> bool {
        self.anchored
    }
    fn open_dir(&mut self, path: &str) -> Result<DirHandle, FsError> {
        self.writes.push(format!("open_dir {path}"));
        if !self.fail_open.is_empty() && path.starts_with(&self.fail_open) {
            return Err(FsError::new(
                parley_vous_core::port::FsErrorKind::Other,
                "no".into(),
            ));
        }
        self.inner.open_dir(path)
    }
    fn close_dir(&mut self, dir: DirHandle) {
        self.inner.close_dir(dir);
    }
    fn create_new_in(
        &mut self,
        dir: DirHandle,
        relative: &str,
        bytes: &[u8],
        access: Access,
    ) -> Result<(), FsError> {
        self.writes.push(format!("create_new_in {relative}"));
        if self.refuse_create {
            // A host that maps a refused link to `Other`, having created nothing.
            return Err(FsError::new(
                parley_vous_core::port::FsErrorKind::Other,
                "refused".into(),
            ));
        }
        // The swap happens after the core's check and before the host walks the components: a
        // directory beneath the handle, an ancestor of the file, becomes a link.
        let swap = self.swap.clone();
        self.swap_now(&swap);
        self.inner.create_new_in(dir, relative, bytes, access)
    }
    fn append_in(&mut self, dir: DirHandle, relative: &str, bytes: &[u8]) -> Result<(), FsError> {
        self.inner.append_in(dir, relative, bytes)
    }
    fn remove_in(&mut self, dir: DirHandle, relative: &str) -> Result<(), FsError> {
        self.inner.remove_in(dir, relative)
    }
    // Placement lists the held directory once the receipt is created (flyingrobots/parley-vous#362),
    // and a host that holds directories open must answer it.
    fn list_dir_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<String>, FsError> {
        self.inner.list_dir_in(dir, relative)
    }
    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        self.inner.append(path, bytes, if_absent)
    }
    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        self.inner.hard_link(existing, new)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        self.inner.remove_file(path)
    }
    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        self.inner.remove_dir_all(path)
    }
}

/// A run driven through `fs`, its head written, and the directory a sidecar would go in.
fn run_through(fs: &mut Swapping) -> (Run, MemoryClock, MemoryStreams, String) {
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("XDG_STATE_HOME", "/state");
    let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
    let mut streams = MemoryStreams::new();
    let cfg = config(&[]);
    let reserved = reserve_run(
        fs,
        &env,
        &mut clock,
        &mut MemoryRandomness::from_seed(11),
        &mut streams,
        &cfg,
    )
    .unwrap();
    let began = reserved
        .bootstrap(fs, &mut clock, &mut streams, &cfg)
        .unwrap();
    let mut run = Run::new(began);
    let argv = vec!["count".to_owned()];
    let declared = DeclaredSecrets::classify([]);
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
            effects: effects(),
            dry_run: false,
        },
        &declared,
        &supplied,
    )
    .unwrap();
    run.write_head(fs, &mut clock, &mut streams, &head, &supplied)
        .unwrap();
    let dir = format!("{}/{}", run.started().place.dir, run.started().writer.id());
    (run, clock, streams, dir)
}

fn swapping(anchored: bool) -> Swapping {
    let mut inner = MemoryFilesystem::new(UnixNanos::new(0));
    inner.create_dir_all("/work", Access::Default).unwrap();
    inner.create_dir_all("/elsewhere", Access::Default).unwrap();
    Swapping {
        inner,
        swap: String::new(),
        to: "/elsewhere".into(),
        anchored,
        writes: Vec::new(),
        fail_open: String::new(),
        refuse_create: false,
    }
}

#[test]
fn a_filesystem_that_cannot_create_in_a_held_directory_gets_no_sidecar_and_nothing_is_written() {
    let mut fs = swapping(false);
    let (mut run, mut clock, mut streams, dir) = run_through(&mut fs);
    fs.writes.clear();
    let emitted = run
        .emit(
            &mut fs,
            &mut clock,
            &mut streams,
            Route::Stdout,
            &big(1),
            &Scrub::Tool,
        )
        .unwrap();
    assert!(emitted.sidecar.is_none(), "the record stays inline");
    assert_eq!(
        fs.writes.len(),
        0,
        "no create of any kind was asked for: {:?}",
        fs.writes
    );
    assert!(fs.inner.metadata(&dir).is_err());
    assert_eq!(run.status_now(), 0, "an inline record is not a failure");
}

#[test]
fn a_directory_swapped_before_an_anchored_create_is_never_written_through() {
    let mut fs = swapping(true);
    let (mut run, mut clock, mut streams, dir) = run_through(&mut fs);
    // The directory is a real one when the core checks it, a link when the host opens it.
    fs.inner.create_dir_all(&dir, Access::Default).unwrap();
    fs.swap = dir.clone();
    fs.writes.clear();
    run.emit(
        &mut fs,
        &mut clock,
        &mut streams,
        Route::Stdout,
        &big(1),
        &Scrub::Tool,
    )
    .unwrap();
    assert!(
        fs.inner.list_dir("/elsewhere").unwrap().is_empty(),
        "nothing landed outside"
    );
    assert!(
        fs.writes
            .iter()
            .all(|w| !w.starts_with("create_new /") && !w.contains("/elsewhere")),
        "no create by path, none aimed outside: {:?}",
        fs.writes
    );
    assert_eq!(run.status_now(), 4, "the failed sidecar is reported");
}

#[test]
fn a_pointer_that_escaping_would_make_a_secret_refuses_the_record_before_a_seq() {
    let mut w = world();
    let mut run = started(&mut w, &["token~1suffix"], &Map::new());
    let before = snapshot(&w, &run);
    let r = record(
        r#"{"event":"result","token/suffix":"token~1suffix","_schema":{"id":"x.result","version":"1.0.0"}}"#,
    );
    assert_eq!(
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &r,
            &Scrub::Tool
        )
        .unwrap_err(),
        Refusal::PointerCarriesSecret
    );
    assert_eq!(before, snapshot(&w, &run), "nothing written, no seq");
    // The record was withheld: the run says so and ends with status 4.
    assert_eq!(end(&mut w, &mut run, 0), 4);
}

#[test]
fn end_says_redacted_only_when_a_redaction_event_or_the_heads_field_may_have_been_written() {
    // Fail closed: once a line that carries `redacted` (or a redaction event) was handed to the
    // receipt and the append failed in a way that may have left bytes (anything but "the file is
    // not there"), `end.redacted` is true. A false claim hides a redaction; a true one only says a
    // reader should treat the receipt as redacted.
    for (fault, expected) in [
        (
            parley_vous_core::memory::Fault::Refuse(
                parley_vous_core::port::FsErrorKind::Other,
                "no".into(),
            ),
            true,
        ),
        (
            parley_vous_core::memory::Fault::FailAfterEffect("closed badly".into()),
            true,
        ),
        (
            parley_vous_core::memory::Fault::PartialWrite {
                written: 5,
                message: "disk full".into(),
            },
            true,
        ),
        (
            parley_vous_core::memory::Fault::ShortWrite { written: 5 },
            true,
        ),
        // Stopped before its first byte: the receipt cannot hold the head, so nothing is claimed
        // (owner's ruling on flyingrobots/parley-vous#329).
        (
            parley_vous_core::memory::Fault::ShortWrite { written: 0 },
            false,
        ),
    ] {
        let mut w = world();
        let (mut run, head, supplied) = prepared(&mut w, &["hunter2"]);
        let path = run.started().place.path.clone();
        w.fs.inject(
            parley_vous_core::memory::Op::Append,
            parley_vous_core::memory::Paths::Exactly(&path),
            fault,
            0,
            None,
        )
        .unwrap();
        run.write_head(&mut w.fs, &mut w.clock, &mut w.streams, &head, &supplied)
            .unwrap();
        assert_eq!(end(&mut w, &mut run, 0), 4);
        let last = lines(&w, StreamName::Stdout).pop().unwrap();
        assert_eq!(last["event"], "end");
        assert_eq!(last["redacted"], expected);
    }
    // The receipt is not there at all: nothing can have been written, so nothing is claimed.
    let mut w = world();
    let (mut run, head, supplied) = prepared(&mut w, &["hunter2"]);
    w.fs.remove_file(&run.started().place.path).unwrap();
    run.write_head(&mut w.fs, &mut w.clock, &mut w.streams, &head, &supplied)
        .unwrap();
    emit(
        &mut w,
        &mut run,
        Route::Stdout,
        &record(
            r#"{"event":"result","note":"hunter2","_schema":{"id":"x.result","version":"1.0.0"}}"#,
        ),
    );
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let last = lines(&w, StreamName::Stdout).pop().unwrap();
    assert_eq!(last["redacted"], false, "the receipt held nothing");
}

#[test]
fn every_copy_of_end_carries_one_frozen_redacted_flag() {
    // Owner's ruling on flyingrobots/parley-vous#329: the final logical `end` is one event, and
    // its `redacted` is fixed when it is built: stdout, the receipt and the line `end` returns
    // all carry the same value.
    let mut w = world();
    let mut run = started(&mut w, &["hunter2"], &Map::new());
    emit(
        &mut w,
        &mut run,
        Route::Stdout,
        &record(
            r#"{"event":"result","note":"hunter2","_schema":{"id":"x.result","version":"1.0.0"}}"#,
        ),
    );
    let ended = run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0).unwrap();
    let returned: Value = serde_json::from_str(ended.line.as_ref().unwrap().text()).unwrap();
    let stdout = lines(&w, StreamName::Stdout).pop().unwrap();
    let receipt = receipt(&w, &run).pop().unwrap();
    assert_eq!(returned["event"], "end");
    assert_eq!(returned["redacted"], true);
    assert_eq!(stdout, returned);
    assert_eq!(receipt, returned);

    // Fail closed: the receipt took the head uncertainly and died, so stdout's copy is the one
    // written, and it carries what the returned line does.
    let mut w = world();
    let (mut run, head, supplied) = prepared(&mut w, &["hunter2"]);
    let path = run.started().place.path.clone();
    w.fs.inject(
        parley_vous_core::memory::Op::Append,
        parley_vous_core::memory::Paths::Exactly(&path),
        parley_vous_core::memory::Fault::Refuse(
            parley_vous_core::port::FsErrorKind::Other,
            "unknown".into(),
        ),
        0,
        None,
    )
    .unwrap();
    run.write_head(&mut w.fs, &mut w.clock, &mut w.streams, &head, &supplied)
        .unwrap();
    emit(&mut w, &mut run, Route::Stdout, &result(1));
    let ended = run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0).unwrap();
    let returned: Value = serde_json::from_str(ended.line.as_ref().unwrap().text()).unwrap();
    assert_eq!(returned["redacted"], true);
    assert_eq!(lines(&w, StreamName::Stdout).pop().unwrap(), returned);
    assert_eq!(ended.status, 4);
}

#[test]
fn a_sink_diagnostic_that_had_a_secret_replaced_is_recorded_as_a_redaction() {
    // The secret `writing` is in the fixed text of the stdout diagnostic.
    let mut w = world();
    let mut run = started(&mut w, &["writing"], &Map::new());
    w.streams.refuse(StreamName::Stdout);
    emit(&mut w, &mut run, Route::Stdout, &result(1));
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    let error = r.iter().find(|l| l["event"] == "error").unwrap();
    assert!(error["problem"].as_str().unwrap().contains("[redacted]"));
    let event = r
        .iter()
        .find(|l| l["event"] == "redaction")
        .expect("recorded");
    assert_eq!(
        (event["in"].as_i64(), event["at"].as_str()),
        (error["seq"].as_i64(), Some("/problem"))
    );
    assert_eq!(r.last().unwrap()["redacted"], true);
}

#[test]
fn the_relocation_warning_is_not_appended_to_a_receipt_whose_head_failed() {
    let mut w = world();
    w.fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    w.fs.create_new("/work/.parley-vous/.gitignore", b"*.log\n", Access::Default)
        .unwrap();
    let (mut run, head, supplied) = prepared(&mut w, &[]);
    // The head's append fails once; the receipt exists and could take a later append.
    let path = run.started().place.path.clone();
    w.fs.inject(
        parley_vous_core::memory::Op::Append,
        parley_vous_core::memory::Paths::Exactly(&path),
        parley_vous_core::memory::Fault::Refuse(
            parley_vous_core::port::FsErrorKind::Other,
            "no".into(),
        ),
        0,
        Some(1),
    )
    .unwrap();
    run.write_head(&mut w.fs, &mut w.clock, &mut w.streams, &head, &supplied)
        .unwrap();
    assert_eq!(
        w.fs.read(&path).unwrap().len(),
        0,
        "the receipt does not start with the warning"
    );
    assert_eq!(
        lines(&w, StreamName::Stderr)[0]["code"],
        "receipt.relocated"
    );
}

#[test]
fn a_clock_refusal_of_a_record_is_a_failed_port_even_when_the_run_goes_on() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    assert!(
        run.emit(
            &mut w.fs,
            &mut Hiccup { refused: false },
            &mut w.streams,
            Route::Stdout,
            &result(1),
            &Scrub::Tool
        )
        .is_err()
    );
    emit(&mut w, &mut run, Route::Stdout, &result(2));
    assert_eq!(run.status_now(), 4);
    assert_eq!(end(&mut w, &mut run, 0), 4);
    // The refusal is told of once the clock has recovered: a failed run says why.
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "error", "result", "end"]);
    assert_eq!(r[1]["code"], "port.clock_refused");
    assert_eq!(
        lines(&w, StreamName::Stderr)[0]["code"],
        "port.clock_refused"
    );
}

// --- the directory held open since placement ---

#[test]
fn an_ancestor_above_the_root_swapped_after_placement_redirects_nothing() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    assert!(
        run.started().place.handle.is_some(),
        "the directory was opened at placement"
    );
    // Another entry is put where the repository's `.parley-vous` was; the directory itself, held
    // open, is the same directory under its new name.
    w.fs.create_dir_all("/hidden", Access::Default).unwrap();
    w.fs.create_dir_all("/elsewhere", Access::Default).unwrap();
    w.fs.move_dir("/work/.parley-vous", "/hidden/pv").unwrap();
    w.fs.symlink("/work/.parley-vous", "/elsewhere").unwrap();
    emit(&mut w, &mut run, Route::Stdout, &big(1));
    assert_eq!(end(&mut w, &mut run, 0), 0);
    assert_eq!(
        w.fs.list_dir("/elsewhere").unwrap().len(),
        0,
        "nothing landed outside"
    );
    let run_id = run.started().writer.id().to_owned();
    let moved = "/hidden/pv/receipts";
    let stored = w.fs.read(&format!("{moved}/{run_id}/2.json")).unwrap();
    assert!(
        stored.len() > 65_536,
        "the sidecar is in the directory that was placed"
    );
    let receipt =
        String::from_utf8(w.fs.read(&format!("{moved}/{run_id}.jsonl")).unwrap()).unwrap();
    let events: Vec<String> = receipt
        .lines()
        .map(|l| {
            serde_json::from_str::<Value>(l).unwrap()["event"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(events, ["receipt.head", "sidecar", "end"]);
}

#[test]
fn a_symlinked_receipts_directory_accepted_at_placement_gets_its_sidecar_where_it_resolves() {
    let mut w = world();
    w.fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    w.fs.create_new("/work/.parley-vous/.gitignore", b"*\n", Access::Default)
        .unwrap();
    w.fs.create_dir_all("/work/real-receipts", Access::Default)
        .unwrap();
    w.fs.symlink("/work/.parley-vous/receipts", "/work/real-receipts")
        .unwrap();
    let mut run = started(&mut w, &[], &Map::new());
    assert_eq!(
        run.started().place.kind,
        parley_vous_core::location::Where::Repo
    );
    emit(&mut w, &mut run, Route::Stdout, &big(1));
    assert_eq!(end(&mut w, &mut run, 0), 0);
    let run_id = run.started().writer.id().to_owned();
    assert!(
        w.fs.read(&format!("/work/real-receipts/{run_id}/2.json"))
            .unwrap()
            .len()
            > 65_536
    );
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "sidecar", "end"]);
}

// --- one handle, opened first ---

#[test]
fn the_receipt_is_created_through_the_handle_opened_before_it() {
    let mut fs = swapping(true);
    let (run, _clock, _streams, _dir) = run_through(&mut fs);
    let name = run
        .started()
        .place
        .path
        .rsplit('/')
        .next()
        .unwrap()
        .to_owned();
    let log = fs.writes.join("\n");
    let opened = log.find("open_dir").expect("the directory was opened");
    let created = log
        .find(&format!("create_new_in {name}"))
        .expect("the receipt was created in it");
    assert!(opened < created, "{log}");
    assert!(
        !log.contains(&format!("create_new /work/.parley-vous/receipts/{name}")),
        "{log}"
    );
}

#[test]
fn a_host_that_can_hold_directories_but_not_this_one_falls_back_with_the_warning() {
    let mut fs = swapping(true);
    fs.fail_open = "/work/.parley-vous".into();
    let (run, _clock, _streams, _dir) = run_through(&mut fs);
    let place = &run.started().place;
    assert_eq!(place.kind, parley_vous_core::location::Where::State);
    assert!(place.relocated.is_some());
    assert!(
        fs.inner
            .list_dir("/work/.parley-vous/receipts")
            .map_or(true, |names| names.is_empty()),
        "no receipt was left in the repository by a path create"
    );
}

#[test]
fn abandoning_after_the_directory_moved_removes_the_reservation_from_that_directory() {
    let mut w = world();
    let cfg = config(&[]);
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut MemoryRandomness::from_seed(11),
        &mut w.streams,
        &cfg,
    )
    .unwrap();
    let path = reserved.place().path.clone();
    let name = path.rsplit('/').next().unwrap().to_owned();
    w.fs.create_dir_all("/hidden", Access::Default).unwrap();
    w.fs.create_dir_all("/elsewhere", Access::Default).unwrap();
    // Where the old pathname resolves once `.parley-vous` is a link to `/elsewhere`.
    w.fs.create_dir_all("/elsewhere/receipts", Access::Default)
        .unwrap();
    w.fs.create_new(
        &format!("/elsewhere/receipts/{name}"),
        b"someone else's",
        Access::Default,
    )
    .unwrap();
    w.fs.move_dir("/work/.parley-vous", "/hidden/pv").unwrap();
    w.fs.symlink("/work/.parley-vous", "/elsewhere").unwrap();
    let failed = reserved.abandon(
        &mut w.fs,
        &mut w.clock,
        &mut w.streams,
        &cfg,
        parley_vous_core::write::StartupFailure {
            code: parley_vous_core::write::StartupCode::ReceiptUnwritable,
            problem: "x".into(),
            remedy: "y".into(),
        },
    );
    assert_eq!(failed.receipt_left, Vec::<String>::new());
    assert!(
        w.fs.metadata(&format!("/hidden/pv/receipts/{name}"))
            .is_err(),
        "removed where it was"
    );
    assert_eq!(
        w.fs.read(&format!("/elsewhere/receipts/{name}")).unwrap(),
        b"someone else's",
        "nothing outside was touched"
    );
}

#[test]
fn a_create_that_made_nothing_never_removes_what_was_already_at_the_name() {
    // A dangling link sits at the receipt's name; the host refuses the create (reporting `Other`)
    // having made nothing. The link is not the core's to remove.
    let mut fs = swapping(true);
    fs.inner
        .create_dir_all("/work/.parley-vous/receipts", Access::Default)
        .unwrap();
    fs.inner
        .create_new("/work/.parley-vous/.gitignore", b"*\n", Access::Default)
        .unwrap();
    // The run id the clock and the seed will give.
    let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
    let id =
        parley_vous_core::write::RunId::generate(&mut clock, &mut MemoryRandomness::from_seed(11));
    let name = format!("{}.jsonl", id.as_str());
    fs.inner
        .symlink(&format!("/work/.parley-vous/receipts/{name}"), "/nowhere")
        .unwrap();
    fs.refuse_create = true;
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("XDG_STATE_HOME", "/state");
    let mut streams = MemoryStreams::new();
    let reserved = reserve_run(
        &mut fs,
        &env,
        &mut clock,
        &mut MemoryRandomness::from_seed(11),
        &mut streams,
        &config(&[]),
    );
    let _ = reserved;
    // Placement did attempt the refused create in the repository's directory, opened first.
    let opened = fs
        .writes
        .iter()
        .position(|w| w == "open_dir /work/.parley-vous/receipts");
    let attempted = fs
        .writes
        .iter()
        .position(|w| w == &format!("create_new_in {name}"));
    assert!(
        matches!((opened, attempted), (Some(o), Some(a)) if o < a),
        "{:?}",
        fs.writes
    );
    let names = fs.inner.list_dir("/work/.parley-vous/receipts").unwrap();
    assert!(
        names.contains(&name),
        "the link that was there is still there: {names:?}"
    );
}

#[test]
fn a_sidecar_whose_write_fails_partway_leaves_no_partial_file_and_the_record_inline() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    let path = format!(
        "{}/{}/2.json",
        run.started().place.dir,
        run.started().writer.id()
    );
    w.fs.inject(
        parley_vous_core::memory::Op::CreateNew,
        parley_vous_core::memory::Paths::Exactly(&path),
        parley_vous_core::memory::Fault::PartialWrite {
            written: 100,
            message: "disk full".into(),
        },
        0,
        None,
    )
    .unwrap();
    emit(&mut w, &mut run, Route::Stdout, &big(1));
    assert_eq!(end(&mut w, &mut run, 0), 4);
    assert!(w.fs.metadata(&path).is_err(), "no partial sidecar remains");
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "result", "error", "end"]);
    assert_eq!(
        r[1]["blob"].as_str().unwrap().len(),
        70_000,
        "the record stays inline"
    );
    assert_eq!(r[2]["code"], "sink.sidecar_failed");
}

#[test]
fn a_receipt_whose_create_fails_partway_leaves_no_partial_file_and_placement_falls_back() {
    let mut w = world();
    let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
    let id =
        parley_vous_core::write::RunId::generate(&mut clock, &mut MemoryRandomness::from_seed(11));
    let repo = format!("/work/.parley-vous/receipts/{}.jsonl", id.as_str());
    w.fs.inject(
        parley_vous_core::memory::Op::CreateNew,
        parley_vous_core::memory::Paths::Exactly(&repo),
        parley_vous_core::memory::Fault::PartialWrite {
            written: 0,
            message: "disk full".into(),
        },
        0,
        None,
    )
    .unwrap();
    let cfg = config(&[]);
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut MemoryRandomness::from_seed(11),
        &mut w.streams,
        &cfg,
    )
    .unwrap();
    assert_eq!(
        reserved.place().kind,
        parley_vous_core::location::Where::State
    );
    assert!(
        w.fs.metadata(&repo).is_err(),
        "no partial receipt remains in the repository"
    );
}

#[test]
fn a_run_directory_another_user_could_write_gets_no_sidecar_and_the_record_stays_inline() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    let dir = format!("{}/{}", run.started().place.dir, run.started().writer.id());
    w.fs.create_dir_all(&dir, Access::Default).unwrap();
    w.fs.make_untrusted(&dir).unwrap();
    emit(&mut w, &mut run, Route::Stdout, &big(1));
    assert_eq!(end(&mut w, &mut run, 0), 4);
    assert_eq!(
        w.fs.list_dir(&dir).unwrap().len(),
        0,
        "nothing was stored there"
    );
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "result", "error", "end"]);
    assert_eq!(r[1]["blob"].as_str().unwrap().len(), 70_000);
    assert_eq!(r[2]["code"], "sink.sidecar_failed");
}

#[test]
fn a_receipt_directory_another_user_could_write_fails_the_location() {
    let mut w = world();
    w.fs.create_dir_all("/work/.parley-vous/receipts", Access::Default)
        .unwrap();
    w.fs.create_new("/work/.parley-vous/.gitignore", b"*\n", Access::Default)
        .unwrap();
    w.fs.make_untrusted("/work/.parley-vous/receipts").unwrap();
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut MemoryRandomness::from_seed(11),
        &mut w.streams,
        &config(&[]),
    )
    .unwrap();
    assert_eq!(
        reserved.place().kind,
        parley_vous_core::location::Where::State
    );
}

// --- the in-scope threads of the sinks review ---

#[test]
fn a_declared_slash_problem_secret_does_not_keep_the_stdout_diagnostic_from_the_receipt() {
    // The stdout diagnostic says `writing`, a secret, and `/problem` is a secret too: neither
    // keeps the writer's own diagnostic from being written, and the run goes on to a complete
    // receipt. (The branch that drops an internal record that can never be built is unit-tested
    // in `write/run.rs`: no secret can reach it through the public calls.)
    let mut w = world();
    let mut run = started(&mut w, &["writing", "/problem"], &Map::new());
    w.streams.refuse(StreamName::Stdout);
    emit(&mut w, &mut run, Route::Stdout, &result(1));
    emit(&mut w, &mut run, Route::Stdout, &result(2));
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    let kinds = events(&r);
    assert_eq!(
        kinds.iter().filter(|e| **e == "result").count(),
        2,
        "{kinds:?}"
    );
    assert_eq!(r.last().unwrap()["status"], 4);
    // The diagnostic itself reached the receipt, scrubbed.
    let diagnostic = r
        .iter()
        .find(|l| l["code"] == "sink.stdout_failed")
        .expect("the stdout diagnostic is in the receipt");
    assert!(
        diagnostic["problem"]
            .as_str()
            .unwrap()
            .contains("[redacted]")
    );
}

#[test]
fn status_now_observes_and_end_zero_after_a_delivered_error_is_refused() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    run.uncaught(&mut w.fs, &mut w.clock, &mut w.streams, "boom")
        .unwrap();
    assert_eq!(run.status_now(), 2);
    assert_eq!(
        run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0)
            .unwrap_err(),
        Refusal::StatusContradictsError
    );
    let observed = run.status_now();
    assert_eq!(end(&mut w, &mut run, observed), 2);
}

#[test]
fn a_run_given_up_after_a_refused_head_releases_its_directory_and_removes_its_receipt() {
    let mut w = world();
    let (run, head, _supplied) = prepared(&mut w, &["hunter2"]);
    let mut run = run;
    // A head built from another supplied-secret state than the run's writer holds.
    let other = collect_secret_values(
        &["count".to_owned()],
        &DeclaredSecrets::classify([]),
        &w.env,
    )
    .unwrap();
    assert_eq!(
        run.write_head(&mut w.fs, &mut w.clock, &mut w.streams, &head, &other)
            .unwrap_err(),
        Refusal::SecretsDiffer
    );
    let path = run.started().place.path.clone();
    let directory = run.started().place.handle.unwrap();
    assert_eq!(run.abort(&mut w.fs), Vec::<String>::new());
    assert!(w.fs.metadata(&path).is_err(), "the receipt is removed");
    assert!(
        w.fs.create_new_in(directory, "x", b"x", Access::Default)
            .is_err(),
        "the directory is released"
    );
    assert_eq!(
        w.streams.written(StreamName::Stderr).len(),
        0,
        "no startup line is written"
    );
}

#[test]
fn a_record_refused_for_a_pointer_leaves_the_diagnostics_drained_before_it_written_in_order() {
    let mut w = world();
    w.fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    w.fs.create_new("/work/.parley-vous/.gitignore", b"*.log\n", Access::Default)
        .unwrap();
    let (mut run, head, supplied) = prepared(&mut w, &["token~1suffix"]);
    run.write_head(
        &mut w.fs,
        &mut Flaky { good: 1 },
        &mut w.streams,
        &head,
        &supplied,
    )
    .unwrap();
    let r = record(
        r#"{"event":"result","token/suffix":"token~1suffix","_schema":{"id":"x.result","version":"1.0.0"}}"#,
    );
    assert_eq!(
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &r,
            &Scrub::Tool
        )
        .unwrap_err(),
        Refusal::PointerCarriesSecret
    );
    // The waiting diagnostic was drained first, and stays written: only the record was withheld.
    let events_now = events(&receipt(&w, &run))
        .iter()
        .map(|e| (*e).to_owned())
        .collect::<Vec<_>>();
    assert_eq!(events_now, ["receipt.head", "error"]);
}

#[test]
fn an_error_or_warning_goes_to_stderr_whatever_route_it_was_given() {
    for route in [Route::Stdout, Route::Receipt] {
        for event in ["error", "warning"] {
            let mut w = world();
            let mut run = started(&mut w, &[], &Map::new());
            let schema = format!("parley-vous.{event}");
            let r = record(&format!(
                r#"{{"event":"{event}","code":"a.b","problem":"p","_schema":{{"id":"{schema}","version":"1.0.0"}}}}"#
            ));
            emit(&mut w, &mut run, route, &r);
            let stderr = lines(&w, StreamName::Stderr);
            assert_eq!(stderr.len(), 1, "{event} on {route:?}");
            assert_eq!(stderr[0]["event"], event);
            let stdout = lines(&w, StreamName::Stdout);
            assert_eq!(stdout.len(), 1, "only the bootstrap line");
        }
    }
}

#[test]
fn a_sidecar_reference_the_receipt_did_not_take_is_not_returned() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    w.fs.remove_file(&run.started().place.path).unwrap();
    let emitted = run
        .emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &big(1),
            &Scrub::Tool,
        )
        .unwrap();
    assert!(emitted.sidecar.is_none(), "the receipt refused it");
    assert_eq!(run.status_now(), 4);
}

#[test]
fn four_is_not_a_status_a_healthy_run_can_claim() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    assert_eq!(
        run.end(&mut w.fs, &mut w.clock, &mut w.streams, 4)
            .unwrap_err(),
        Refusal::ReservedStatus
    );
    assert!(!run.has_ended());
    // A run that did fail may end with it.
    w.streams.refuse(StreamName::Stdout);
    emit(&mut w, &mut run, Route::Stdout, &result(1));
    assert_eq!(end(&mut w, &mut run, 4), 4);
}

#[test]
fn a_sidecar_file_whose_reference_could_not_be_built_is_removed_and_the_record_stays_inline() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    let path = format!(
        "{}/{}/2.json",
        run.started().place.dir,
        run.started().writer.id()
    );
    // One good reading: the record's line; the sidecar event's reading is refused.
    run.emit(
        &mut w.fs,
        &mut Flaky { good: 1 },
        &mut w.streams,
        Route::Stdout,
        &big(1),
        &Scrub::Tool,
    )
    .unwrap();
    assert!(
        w.fs.metadata(&path).is_err(),
        "no sidecar file without its reference"
    );
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    assert_eq!(
        r[1]["blob"].as_str().unwrap().len(),
        70_000,
        "the record is inline"
    );
}

#[test]
fn a_record_the_writer_could_not_write_is_withheld_and_the_run_cannot_end_zero() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    let unwritable = record(
        r#"{"event":"result","n":0.10000000000000001,"_schema":{"id":"x.result","version":"1.0.0"}}"#,
    );
    assert!(matches!(
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &unwritable,
            &Scrub::Tool
        ),
        Err(Refusal::Unrepresentable { .. })
    ));
    assert_eq!(run.status_now(), 4);
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "error", "end"]);
    assert_eq!(r[1]["code"], "output.record_withheld");
}

#[test]
fn a_hundred_redactions_are_drained_in_order() {
    let mut w = world();
    let mut run = started(&mut w, &["hunter2"], &Map::new());
    let fields: Vec<String> = (0..100)
        .map(|i| format!(r#""f{i:03}":"hunter2""#))
        .collect();
    let body = format!(
        r#"{{"event":"result",{},"_schema":{{"id":"x.result","version":"1.0.0"}}}}"#,
        fields.join(",")
    );
    emit(&mut w, &mut run, Route::Stdout, &record(&body));
    assert_eq!(end(&mut w, &mut run, 0), 0);
    let r = receipt(&w, &run);
    let result_seq = r.iter().find(|l| l["event"] == "result").unwrap()["seq"].clone();
    let events: Vec<&Value> = r.iter().filter(|l| l["event"] == "redaction").collect();
    let ats: Vec<&str> = events.iter().map(|l| l["at"].as_str().unwrap()).collect();
    let expected: Vec<String> = (0..100).map(|i| format!("/f{i:03}")).collect();
    assert_eq!(
        ats, expected,
        "each once, in the order the scrub found them"
    );
    assert!(events.iter().all(|l| l["in"] == result_seq));
}

// --- round 24 ---

#[test]
fn abort_after_end_leaves_the_completed_receipt_alone() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    assert_eq!(end(&mut w, &mut run, 0), 0);
    let path = run.started().place.path.clone();
    let before = w.fs.read(&path).unwrap();
    assert_eq!(run.abort(&mut w.fs), Vec::<String>::new());
    assert_eq!(
        w.fs.read(&path).unwrap(),
        before,
        "the receipt is still there, byte for byte"
    );
}

#[test]
fn a_sidecar_whose_reference_definitely_did_not_land_is_removed_and_one_that_may_have_is_kept() {
    // The receipt is gone: the append cannot have written anything, so the file is an orphan.
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    let sidecar = format!(
        "{}/{}/2.json",
        run.started().place.dir,
        run.started().writer.id()
    );
    w.fs.remove_file(&run.started().place.path).unwrap();
    let emitted = run
        .emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &big(1),
            &Scrub::Tool,
        )
        .unwrap();
    assert!(emitted.sidecar.is_none());
    assert!(w.fs.metadata(&sidecar).is_err(), "no orphaned sidecar file");
    assert_eq!(run.status_now(), 4);

    // The append wrote the reference and then reported a failure: it may be in the receipt, and
    // the file it names stays.
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    let sidecar = format!(
        "{}/{}/2.json",
        run.started().place.dir,
        run.started().writer.id()
    );
    let path = run.started().place.path.clone();
    w.fs.inject(
        parley_vous_core::memory::Op::Append,
        parley_vous_core::memory::Paths::Exactly(&path),
        parley_vous_core::memory::Fault::FailAfterEffect("closed badly".into()),
        0,
        None,
    )
    .unwrap();
    let emitted = run
        .emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &big(1),
            &Scrub::Tool,
        )
        .unwrap();
    assert!(emitted.sidecar.is_none(), "the receipt did not confirm it");
    assert!(
        w.fs.metadata(&sidecar).is_ok(),
        "the reference may be there, so its file stays"
    );
    assert_eq!(run.status_now(), 4);
}

#[test]
fn a_withheld_record_names_its_fields_and_its_schema() {
    // `true` is a declared secret, so the page's typed `has_more: true` becomes `[redacted]`,
    // which its schema refuses: the record is withheld, and the error says where and which.
    let mut w = world();
    let mut run = started(&mut w, &["true"], &Map::new());
    let page = record(
        r#"{"event":"page","cursor":"c1","has_more":true,"_schema":{"id":"parley-vous.page","version":"1.0.0"}}"#,
    );
    assert!(matches!(
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &page,
            &Scrub::Tool
        ),
        Err(Refusal::Invalid(_))
    ));
    emit(&mut w, &mut run, Route::Stdout, &result(1));
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    let error = r
        .iter()
        .find(|l| l["code"] == "output.record_withheld")
        .expect("told of");
    assert_eq!(error["fields"], json!(["/has_more"]));
    assert_eq!(
        error["record_schema"],
        json!({"id": "parley-vous.page", "version": "1.0.0"})
    );
    assert!(
        !r.iter().any(|l| l["event"] == "page"),
        "the record itself is nowhere"
    );
}

// --- round 26 ---

#[test]
fn a_run_that_withheld_a_record_never_prints_the_tools_strings_in_debug() {
    // The secret is the record's event and part of its schema id: the record is refused, and what
    // the run keeps of it (scrubbed) is not printed either.
    let mut w = world();
    let mut run = started(&mut w, &["hunter2"], &Map::new());
    let refused =
        record(r#"{"event":"hunter2","_schema":{"id":"x.hunter2-visible","version":"1.0.0"}}"#);
    assert_eq!(
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &refused,
            &Scrub::Tool
        )
        .unwrap_err(),
        Refusal::EventCarriesSecret
    );
    // Not even the scrubbed form of the schema id (`x.[redacted]-visible`) is printed.
    for text in [format!("{run:?}"), format!("{run:#?}")] {
        assert!(
            !text.contains("hunter2") && !text.contains("visible"),
            "{text}"
        );
    }
    // What is written of it is scrubbed too, and the scrubbed id did reach the queue.
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    let error = r
        .iter()
        .find(|l| l["code"] == "output.record_withheld")
        .unwrap();
    assert!(!error.to_string().contains("hunter2"), "{error}");
    assert_eq!(error["record_schema"]["id"], "x.[redacted]-visible");
}

#[test]
fn a_withheld_record_names_every_field_redaction_broke_not_the_first() {
    let mut w = world();
    let mut run = started(&mut w, &["true"], &Map::new());
    let command = record(
        r#"{"event":"command","name":"n","intent":"i","effects":{"reads":[],"writes":[],"network":true,"idempotent":true,"bookkeeping":[]},"secrets":[],"emits":[],"_schema":{"id":"parley-vous.command","version":"1.0.0"}}"#,
    );
    assert!(matches!(
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &command,
            &Scrub::Tool
        ),
        Err(Refusal::Invalid(_))
    ));
    emit(&mut w, &mut run, Route::Stdout, &result(1));
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    let error = r
        .iter()
        .find(|l| l["code"] == "output.record_withheld")
        .unwrap();
    let mut fields: Vec<&str> = error["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f.as_str().unwrap())
        .collect();
    fields.sort_unstable();
    assert_eq!(fields, ["/effects/idempotent", "/effects/network"]);
}

// --- round: the open threads on the sinks ---

fn warning_schema() -> Value {
    serde_json::from_str(include_str!(
        "../../../schemas/parley-vous.warning.schema.json"
    ))
    .unwrap()
}

#[test]
fn a_redacted_record_the_declared_schema_cannot_hold_is_withheld_before_any_copy() {
    // `input.guessed` becomes `input.[redacted]`, still a string, and no longer a code (§5.3).
    let mut w = world();
    let mut run = started(&mut w, &["guessed"], &Map::new());
    run.hold_schema("parley-vous.warning", "1.0.0", warning_schema());
    let before = snapshot(&w, &run);
    let warning = record(
        r#"{"event":"warning","code":"input.guessed","problem":"p","_schema":{"id":"parley-vous.warning","version":"1.0.0"}}"#,
    );
    assert!(matches!(
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stderr,
            &warning,
            &Scrub::Tool
        ),
        Err(Refusal::Withheld(_))
    ));
    assert_eq!(before, snapshot(&w, &run), "no copy written, no seq");
    emit(&mut w, &mut run, Route::Stdout, &result(1));
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    let error = r
        .iter()
        .find(|l| l["code"] == "redaction.schema_conflict")
        .expect("the structured error stands in");
    assert_eq!(error["detail"]["schema"]["id"], "parley-vous.warning");
    assert_eq!(error["detail"]["at"], json!(["/code"]));
    assert!(!r.iter().any(|l| l["event"] == "warning"));
    assert_eq!(
        lines(&w, StreamName::Stderr)
            .iter()
            .filter(|l| l["event"] == "warning")
            .count(),
        0
    );
    // A run that holds no document for a pair, and a record nothing was replaced in, are as before.
    let mut w = world();
    let mut run = started(&mut w, &["guessed"], &Map::new());
    emit(&mut w, &mut run, Route::Stderr, &warning);
    assert_eq!(end(&mut w, &mut run, 0), 0);
}

#[test]
fn a_scrubbed_schema_identity_in_a_withheld_error_is_recorded_as_a_redaction() {
    let mut w = world();
    let mut run = started(&mut w, &["hunter2"], &Map::new());
    let refused = record(r#"{"event":"hunter2","_schema":{"id":"x.hunter2","version":"1.0.0"}}"#);
    assert!(
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &refused,
            &Scrub::Tool
        )
        .is_err()
    );
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    let error = r
        .iter()
        .find(|l| l["code"] == "output.record_withheld")
        .unwrap();
    assert_eq!(error["record_schema"]["id"], "x.[redacted]");
    let event = r
        .iter()
        .find(|l| l["event"] == "redaction" && l["at"] == "/record_schema/id")
        .expect("the replacement is discoverable");
    assert_eq!(event["in"], error["seq"]);
}

#[test]
fn abort_after_a_sidecar_landed_removes_the_sidecar_with_the_receipt() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    let sidecar = format!(
        "{}/{}/2.json",
        run.started().place.dir,
        run.started().writer.id()
    );
    emit(&mut w, &mut run, Route::Stdout, &big(1));
    assert!(w.fs.metadata(&sidecar).is_ok());
    let receipt_path = run.started().place.path.clone();
    assert_eq!(run.abort(&mut w.fs), Vec::<String>::new());
    assert!(w.fs.metadata(&receipt_path).is_err());
    assert!(
        w.fs.metadata(&sidecar).is_err(),
        "the receipt and its sidecars are one unit"
    );
}

#[test]
fn a_result_is_not_routed_to_standard_error() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    let before = snapshot(&w, &run);
    assert_eq!(
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stderr,
            &result(1),
            &Scrub::Tool
        )
        .unwrap_err(),
        Refusal::WrongRoute
    );
    assert_eq!(before, snapshot(&w, &run));
}

#[test]
fn a_failed_sidecar_sink_is_reported_once_and_later_records_go_inline() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    let blocked = format!("{}/{}", run.started().place.dir, run.started().writer.id());
    w.fs.create_new(&blocked, b"in the way", Access::Default)
        .unwrap();
    emit(&mut w, &mut run, Route::Stdout, &big(1));
    // The way is clear now: a second attempt at a sidecar would succeed, and so be seen.
    w.fs.remove_file(&blocked).unwrap();
    emit(&mut w, &mut run, Route::Stdout, &big(2));
    assert!(
        w.fs.metadata(&blocked).is_err(),
        "no sidecar was attempted again"
    );
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    assert_eq!(
        r.iter()
            .filter(|l| l["code"] == "sink.sidecar_failed")
            .count(),
        1
    );
    assert_eq!(
        r.iter().filter(|l| l["event"] == "result").count(),
        2,
        "both inline"
    );
}

#[test]
fn an_uncaught_failure_with_no_message_still_has_a_problem() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    run.uncaught(&mut w.fs, &mut w.clock, &mut w.streams, "")
        .unwrap();
    let stderr = lines(&w, StreamName::Stderr);
    assert_eq!(stderr[0]["code"], "uncaught.exception");
    assert_ne!(stderr[0]["problem"].as_str().unwrap(), "");
}

#[test]
fn abandoning_when_the_held_directory_is_gone_reports_no_leftover() {
    let mut w = world();
    let cfg = config(&[]);
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut MemoryRandomness::from_seed(11),
        &mut w.streams,
        &cfg,
    )
    .unwrap();
    let dir = reserved.place().dir.clone();
    w.fs.remove_dir_all(&dir).unwrap();
    let failed = reserved.abandon(
        &mut w.fs,
        &mut w.clock,
        &mut w.streams,
        &cfg,
        parley_vous_core::write::StartupFailure {
            code: parley_vous_core::write::StartupCode::ReceiptUnwritable,
            problem: "x".into(),
            remedy: "y".into(),
        },
    );
    assert_eq!(failed.receipt_left, Vec::<String>::new());
}

#[test]
fn a_placement_with_no_run_releases_its_directory_when_asked() {
    let mut w = world();
    let mut place = parley_vous_core::write::place_receipt(
        &mut w.fs,
        &w.env,
        &parley_vous_core::write::RunId::parse("01M8TBWYSDXG03X4NG1KBTJWA3").unwrap(),
        &SecretSet::none(),
    )
    .unwrap();
    let held = place.handle.expect("held at placement");
    place.release(&mut w.fs);
    assert!(place.handle.is_none());
    assert!(
        w.fs.create_new_in(held, "x", b"x", Access::Default)
            .is_err()
    );
    assert!(w.fs.metadata(&place.path).is_ok(), "the receipt stays");
}

// --- the withheld record's own text, and the bundle's ledger ---

#[test]
fn a_withheld_value_prints_no_tool_string_and_leaves_the_run_scrubbed() {
    // The secret is in the schema id of a pair whose document the run holds.
    let mut w = world();
    let mut run = started(&mut w, &["hunter2"], &Map::new());
    run.hold_schema("x.hunter2", "1.0.0", warning_schema());
    let warning = record(
        r#"{"event":"warning","code":"input.hunter2","problem":"p","_schema":{"id":"x.hunter2","version":"1.0.0"}}"#,
    );
    let refusal = run
        .emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stderr,
            &warning,
            &Scrub::Tool,
        )
        .unwrap_err();
    for text in [
        format!("{refusal}"),
        format!("{refusal:?}"),
        format!("{refusal:#?}"),
    ] {
        assert!(!text.contains("hunter2"), "{text}");
    }
    let Refusal::Withheld(held) = refusal else {
        panic!("not withheld");
    };
    for text in [format!("{held}"), format!("{held:?}"), format!("{held:#?}")] {
        assert!(!text.contains("hunter2"), "{text}");
    }
    // The copy that leaves the run holds the scrubbed identity.
    let parley_vous_core::write::Withheld::Conflict { id, .. } = *held else {
        panic!("a conflict");
    };
    assert_eq!(id, "x.[redacted]");
    // And the error that stands in for it is scrubbed, with the replacement recorded.
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    let error = r
        .iter()
        .find(|l| l["code"] == "redaction.schema_conflict")
        .unwrap();
    assert!(!error.to_string().contains("hunter2"), "{error}");
    // The diagnostic carries the scrubbed id, and the replacement is discoverable: a `redaction`
    // event names where in the diagnostic and which line it is.
    assert_eq!(error["detail"]["schema"]["id"], "x.[redacted]");
    let places: Vec<&str> = r
        .iter()
        .filter(|l| l["event"] == "redaction" && l["in"] == error["seq"])
        .map(|l| l["at"].as_str().unwrap())
        .collect();
    assert!(places.contains(&"/detail/schema/id"), "{places:?}");
}

fn blocked_sidecar_removal(w: &mut World, run: &Run) -> String {
    let path = format!(
        "{}/{}/2.json",
        run.started().place.dir,
        run.started().writer.id()
    );
    w.fs.inject(
        parley_vous_core::memory::Op::RemoveFile,
        parley_vous_core::memory::Paths::Exactly(&path),
        parley_vous_core::memory::Fault::Refuse(
            parley_vous_core::port::FsErrorKind::Other,
            "no".into(),
        ),
        0,
        None,
    )
    .unwrap();
    path
}

#[test]
fn abort_reports_every_part_of_the_bundle_that_remains() {
    // The receipt goes first: a receipt that cannot be removed keeps its bundle whole, and the
    // sidecars are left with it, all reported.
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    emit(&mut w, &mut run, Route::Stdout, &big(1));
    let receipt_path = run.started().place.path.clone();
    w.fs.inject(
        parley_vous_core::memory::Op::RemoveFile,
        parley_vous_core::memory::Paths::Exactly(&receipt_path),
        parley_vous_core::memory::Fault::Refuse(
            parley_vous_core::port::FsErrorKind::Other,
            "no".into(),
        ),
        0,
        None,
    )
    .unwrap();
    let sidecar = format!(
        "{}/{}/2.json",
        run.started().place.dir,
        run.started().writer.id()
    );
    let left = run.abort(&mut w.fs);
    assert_eq!(left, [receipt_path.clone(), sidecar.clone()]);
    assert!(w.fs.metadata(&receipt_path).is_ok() && w.fs.metadata(&sidecar).is_ok());

    // A sidecar that was already gone is not a survivor: only what remains is reported.
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    emit(&mut w, &mut run, Route::Stdout, &big(1));
    emit(&mut w, &mut run, Route::Stdout, &big(2));
    let receipt_path = run.started().place.path.clone();
    let run_dir = format!("{}/{}", run.started().place.dir, run.started().writer.id());
    let gone = format!("{run_dir}/2.json");
    let stays = format!("{run_dir}/4.json");
    w.fs.remove_file(&gone).unwrap();
    w.fs.inject(
        parley_vous_core::memory::Op::RemoveFile,
        parley_vous_core::memory::Paths::Exactly(&receipt_path),
        parley_vous_core::memory::Fault::Refuse(
            parley_vous_core::port::FsErrorKind::Other,
            "no".into(),
        ),
        0,
        None,
    )
    .unwrap();
    assert_eq!(run.abort(&mut w.fs), [receipt_path, stays]);

    // A sidecar that cannot be removed after the receipt went is reported alone.
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    emit(&mut w, &mut run, Route::Stdout, &big(1));
    let sidecar = blocked_sidecar_removal(&mut w, &run);
    let receipt_path = run.started().place.path.clone();
    assert_eq!(run.abort(&mut w.fs), [sidecar]);
    assert!(w.fs.metadata(&receipt_path).is_err());
}

#[test]
fn a_sidecar_whose_removal_failed_stays_on_the_ledger_for_the_abort() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    let sidecar = blocked_sidecar_removal(&mut w, &run);
    // The receipt is gone: the reference definitely did not land, and the orphan cannot be removed
    // just now.
    w.fs.remove_file(&run.started().place.path).unwrap();
    emit(&mut w, &mut run, Route::Stdout, &big(1));
    assert!(w.fs.metadata(&sidecar).is_ok(), "the removal failed");
    // The filesystem recovers; the abort retries it.
    w.fs.clear_faults();
    assert_eq!(run.abort(&mut w.fs), Vec::<String>::new());
    assert!(w.fs.metadata(&sidecar).is_err(), "the abort took it back");
}

#[test]
fn abort_looks_for_survivors_through_the_held_directory_not_the_old_pathname() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    emit(&mut w, &mut run, Route::Stdout, &big(1));
    let name = run
        .started()
        .place
        .path
        .rsplit('/')
        .next()
        .unwrap()
        .to_owned();
    // The directory is renamed after placement, and the receipt in it cannot be removed.
    w.fs.create_dir_all("/hidden", Access::Default).unwrap();
    w.fs.move_dir("/work/.parley-vous", "/hidden/pv").unwrap();
    w.fs.inject(
        parley_vous_core::memory::Op::RemoveFile,
        parley_vous_core::memory::Paths::Exactly(&format!("/hidden/pv/receipts/{name}")),
        parley_vous_core::memory::Fault::Refuse(
            parley_vous_core::port::FsErrorKind::Other,
            "no".into(),
        ),
        0,
        None,
    )
    .unwrap();
    let left = run.abort(&mut w.fs);
    // Both remain, and both are reported: the old pathname says NotFound for the sidecar.
    assert_eq!(left.len(), 2, "{left:?}");
}

#[test]
fn a_scrubbed_schema_identity_is_scrubbed_once() {
    // `red` is a piece of the marker: scrubbing `x.red` twice would give `x.[[redacted]acted]`.
    let mut w = world();
    let mut run = started(&mut w, &["red"], &Map::new());
    let refused = record(r#"{"event":"red","_schema":{"id":"x.red","version":"1.0.0"}}"#);
    assert!(
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &refused,
            &Scrub::Tool
        )
        .is_err()
    );
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    let error = r
        .iter()
        .find(|l| l["code"] == "output.record_withheld")
        .unwrap();
    assert_eq!(error["record_schema"]["id"], "x.[redacted]");
    assert!(r.iter().any(|l| l["event"] == "redaction"
        && l["at"] == "/record_schema/id"
        && l["in"] == error["seq"]));
}

#[test]
fn a_link_where_a_sidecar_was_is_reported_as_surviving_not_as_gone() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    emit(&mut w, &mut run, Route::Stdout, &big(1));
    let sidecar = format!(
        "{}/{}/2.json",
        run.started().place.dir,
        run.started().writer.id()
    );
    // The file is replaced by a link that points nowhere; the name still exists.
    w.fs.remove_file(&sidecar).unwrap();
    w.fs.symlink(&sidecar, "/nowhere").unwrap();
    let receipt_path = run.started().place.path.clone();
    w.fs.inject(
        parley_vous_core::memory::Op::RemoveFile,
        parley_vous_core::memory::Paths::Exactly(&receipt_path),
        parley_vous_core::memory::Fault::Refuse(
            parley_vous_core::port::FsErrorKind::Other,
            "no".into(),
        ),
        0,
        None,
    )
    .unwrap();
    assert_eq!(run.abort(&mut w.fs), [receipt_path, sidecar]);
}

// --- what the writer builds from data it already scrubbed is written once ---

/// Every `redaction` event of `error`'s line names a place that holds a replacement.
fn redaction_events_are_right(r: &[Value], error: &Value) -> Vec<String> {
    let places: Vec<String> = r
        .iter()
        .filter(|l| l["event"] == "redaction" && l["in"] == error["seq"])
        .map(|l| l["at"].as_str().unwrap().to_owned())
        .collect();
    for at in &places {
        let text = error
            .pointer(at)
            .unwrap_or_else(|| panic!("{at} resolves"))
            .to_string();
        assert!(text.contains("[redacted]"), "{at}: {text}");
    }
    places
}

#[test]
fn a_pointer_scrubbed_before_the_error_was_built_survives_the_conflict_error_and_is_recorded() {
    // `red` is a piece of the marker: a pointer already `/[redacted]` must not become
    // `/[[redacted]acted]` when the error that carries it is written.
    let mut w = world();
    let mut run = started(&mut w, &["red"], &Map::new());
    run.hold_schema(
        "count.result",
        "1.0.0",
        json!({"required": ["red"], "properties": {"red": {"type": "integer"}}}),
    );
    let refused =
        record(r#"{"event":"result","red":1,"_schema":{"id":"count.result","version":"1.0.0"}}"#);
    assert!(matches!(
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &refused,
            &Scrub::Tool
        ),
        Err(Refusal::Withheld(_))
    ));
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    let error = r
        .iter()
        .find(|l| l["code"] == "redaction.schema_conflict")
        .expect("the conflict error");
    assert_eq!(error["detail"]["at"], json!(["/[redacted]"]));
    assert_eq!(error["detail"]["redacted"], json!(["/[redacted]"]));
    assert!(!error.to_string().contains("[[redacted]"), "{error}");
    let places = redaction_events_are_right(&r, error);
    for want in ["/detail/at/0", "/detail/redacted/0"] {
        assert!(places.iter().any(|p| p == want), "{want} in {places:?}");
    }
}

#[test]
fn a_pointer_scrubbed_before_the_error_was_built_survives_the_unchecked_error_and_is_recorded() {
    let mut w = world();
    let mut run = started(&mut w, &["red"], &Map::new());
    // A keyword the writer cannot evaluate: the record is withheld as unchecked.
    run.hold_schema(
        "count.result",
        "1.0.0",
        json!({"properties": {"red": {"pattern": "^x$"}}}),
    );
    let refused =
        record(r#"{"event":"result","red":"x","_schema":{"id":"count.result","version":"1.0.0"}}"#);
    assert!(matches!(
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &refused,
            &Scrub::Tool
        ),
        Err(Refusal::Withheld(_))
    ));
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    let error = r
        .iter()
        .find(|l| l["code"] == "redaction.schema_unchecked")
        .expect("the unchecked error");
    assert_eq!(error["detail"]["redacted"], json!(["/[redacted]"]));
    assert!(!error.to_string().contains("[[redacted]"), "{error}");
    let places = redaction_events_are_right(&r, error);
    assert!(
        places.iter().any(|p| p == "/detail/redacted/0"),
        "{places:?}"
    );
}

#[test]
fn a_pointer_that_would_carry_a_slash_secret_is_nowhere_in_the_receipt() {
    // `/note` is a secret, and the record's `note` member held another secret value.
    let mut w = world();
    let mut run = started(&mut w, &["/note", "42"], &Map::new());
    let refused =
        record(r#"{"event":"result","note":42,"_schema":{"id":"x.result","version":"1.0.0"}}"#);
    assert!(
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &refused,
            &Scrub::Tool
        )
        .is_err()
    );
    emit(&mut w, &mut run, Route::Stdout, &result(1));
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let text = String::from_utf8(w.fs.read(&run.started().place.path).unwrap()).unwrap();
    assert!(!text.contains("/note"), "{text}");
}

// --- round 34: the field pointer a refusal supplies to the queued diagnostic ---

fn page_refused_with(secrets: &[&str]) -> (World, Vec<serde_json::Value>) {
    // The page's `has_more` is not a boolean: the record is refused, with the field `/has_more`.
    let mut w = world();
    let mut run = started(&mut w, secrets, &Map::new());
    let page = record(
        r#"{"event":"page","cursor":"c1","has_more":"yes","_schema":{"id":"parley-vous.page","version":"1.0.0"}}"#,
    );
    assert!(matches!(
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stdout,
            &page,
            &Scrub::Tool
        ),
        Err(Refusal::Invalid(_))
    ));
    emit(&mut w, &mut run, Route::Stdout, &result(1));
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    (w, r)
}

#[test]
fn a_field_pointer_that_carries_a_secret_is_the_placeholder_and_recorded() {
    let (_w, r) = page_refused_with(&["/has_more"]);
    let error = r
        .iter()
        .find(|l| l["code"] == "output.record_withheld")
        .expect("told of");
    assert_eq!(error["fields"], json!(["/[redacted]"]));
    assert!(!error.to_string().contains("has_more"), "{error}");
    let places = redaction_events_are_right(&r, error);
    assert!(places.iter().any(|p| p == "/fields/0"), "{places:?}");
}

#[test]
fn a_field_pointer_whose_placeholder_carries_a_secret_is_omitted_and_counted() {
    let (_w, r) = page_refused_with(&["/has_more", "/[redacted]"]);
    let error = r
        .iter()
        .find(|l| l["code"] == "output.record_withheld")
        .expect("told of");
    assert_eq!(error["fields"], json!([]));
    assert_eq!(error["withheld_pointers"], json!(1));
    assert!(!error.to_string().contains("has_more"), "{error}");
}

// --- round 35 ---

#[test]
fn a_result_routed_to_the_receipt_alone_is_refused_and_writes_nothing() {
    // Results go to standard output and the receipt (spec §1.2).
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    let before = snapshot(&w, &run);
    assert_eq!(
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Receipt,
            &result(1),
            &Scrub::Tool
        )
        .unwrap_err(),
        Refusal::WrongRoute
    );
    assert_eq!(before, snapshot(&w, &run));
    assert_eq!(end(&mut w, &mut run, 0), 0);
}

#[test]
fn end_zero_after_an_error_and_a_sink_failure_ends_four_and_is_not_refused() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    emit(
        &mut w,
        &mut run,
        Route::Stderr,
        &record(
            r#"{"event":"error","code":"a.b","problem":"p","_schema":{"id":"parley-vous.error","version":"1.0.0"}}"#,
        ),
    );
    w.streams.refuse(StreamName::Stdout);
    emit(&mut w, &mut run, Route::Stdout, &result(1));
    assert_eq!(end(&mut w, &mut run, 0), 4);
    assert!(run.has_ended());
}

#[test]
fn a_head_the_clock_refused_is_followed_by_the_failed_port_error_once_the_head_is_written() {
    let mut w = world();
    let (mut run, head, supplied) = prepared(&mut w, &[]);
    assert!(matches!(
        run.write_head(
            &mut w.fs,
            &mut Hiccup { refused: false },
            &mut w.streams,
            &head,
            &supplied
        ),
        Err(Refusal::ClockOutOfRange { .. })
    ));
    run.write_head(&mut w.fs, &mut w.clock, &mut w.streams, &head, &supplied)
        .unwrap();
    assert_eq!(end(&mut w, &mut run, 0), 4);
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "error", "end"]);
    assert_eq!(r[1]["code"], "port.clock_refused");
}

#[test]
fn an_ancestor_another_user_could_write_fails_the_location_on_a_host_that_creates_by_path() {
    // Round 35: the receipt is created and appended to by path here, so the host's rule for every
    // directory on the path is all that keeps another user from replacing it.
    let mut fs = swapping(false);
    fs.inner
        .create_dir_all("/work/.parley-vous/receipts", Access::Default)
        .unwrap();
    fs.inner
        .create_new("/work/.parley-vous/.gitignore", b"*\n", Access::Default)
        .unwrap();
    fs.inner
        .make_untrusted("/work/.parley-vous/receipts")
        .unwrap();
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("XDG_STATE_HOME", "/state");
    let reserved = reserve_run(
        &mut fs,
        &env,
        &mut MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0)),
        &mut MemoryRandomness::from_seed(11),
        &mut MemoryStreams::new(),
        &config(&[]),
    )
    .unwrap();
    assert_eq!(
        reserved.place().kind,
        parley_vous_core::location::Where::State
    );
}

// Codex review of flyingrobots/parley-vous#293, round 7: the settled descriptors are written as
// settled, and the places settlement redacted are still recorded (spec §5.3).

#[test]
fn a_receipt_inputs_record_written_as_settled_still_records_its_redactions() {
    let mut w = world();
    w.fs.create_new("/work/red.txt", b"hello", Access::Default)
        .unwrap();
    let mut run = started(&mut w, &["red"], &Map::new());
    let resolved = Map::new();
    let question = Question {
        tool: "count",
        version: "0.1.0",
        command: "count",
        resolved: &resolved,
    };
    let declared = vec![DeclaredInput {
        path: "red.txt".into(),
        role: Some("red".into()),
        exclude: vec![],
        digest_at_end: false,
    }];
    let mut inputs = Inputs::new("/work", declared, SecretSet::new(["red"])).unwrap();
    let settled = inputs.settle(&mut w.fs, &question).unwrap().unwrap();
    run.emit(
        &mut w.fs,
        &mut w.clock,
        &mut w.streams,
        Route::Receipt,
        &settled.record().unwrap(),
        &Scrub::Writer { verbatim: &[] },
    )
    .unwrap();
    assert_eq!(end(&mut w, &mut run, 0), 0);
    let r = receipt(&w, &run);
    assert_eq!(
        events(&r),
        [
            "receipt.head",
            "receipt.inputs",
            "redaction",
            "redaction",
            "end"
        ]
    );
    // Written as settled, and so as `inv` was computed over them.
    let message: ReceiptInputs = from_line(&serde_json::to_string(&r[1]).unwrap()).unwrap();
    assert_eq!(message.inputs, settled.inputs());
    assert_eq!(message.inputs[0].path, "[redacted].txt");
    assert_eq!(
        question
            .inv(&SecretSet::none(), &message.inputs)
            .unwrap()
            .as_deref(),
        settled.inv()
    );
    assert_eq!(message.inv.as_deref(), settled.inv());
    // Each place settlement replaced a secret is named by a `redaction` event for that line.
    let mut at: Vec<&str> = r[2..4].iter().map(|e| e["at"].as_str().unwrap()).collect();
    at.sort_unstable();
    assert_eq!(at, ["/inputs/0/path", "/inputs/0/role"]);
    for event in &r[2..4] {
        assert_eq!(event["in"].as_i64(), r[1]["seq"].as_i64());
    }
    assert_eq!(r[4]["redacted"], true);
}

#[path = "write_run/human.rs"]
mod human;

// --- flyingrobots/parley-vous#328 (ADR 0002, option E): a tool record whose pair has a document
// is validated as written; an invalid one is written unchanged and warned about. ---

fn count_schema() -> Value {
    json!({
        "type": "object",
        "required": ["event", "n"],
        "properties": {"n": {"type": "integer"}}
    })
}

fn count(n: &str) -> Record {
    record(&format!(
        r#"{{"event":"result","n":{n},"_schema":{{"id":"x.count","version":"1.0.0"}}}}"#
    ))
}

fn warnings(w: &World, run: &Run, code: &str) -> (usize, usize) {
    let in_receipt = receipt(w, run).iter().filter(|l| l["code"] == code).count();
    let on_stderr = lines(w, StreamName::Stderr)
        .iter()
        .filter(|l| l["code"] == code)
        .count();
    (in_receipt, on_stderr)
}

#[test]
fn a_valid_tool_record_is_written_with_no_warning() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    run.hold_schema("x.count", "1.0.0", count_schema());
    emit(&mut w, &mut run, Route::Stdout, &count("1"));
    assert_eq!(end(&mut w, &mut run, 0), 0);
    assert_eq!(warnings(&w, &run, "output.record_invalid"), (0, 0));
    assert_eq!(warnings(&w, &run, "output.record_unchecked"), (0, 0));
}

#[test]
fn an_invalid_tool_record_is_written_unchanged_with_one_warning_and_the_status_unchanged() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    run.hold_schema("x.count", "1.0.0", count_schema());
    emit(&mut w, &mut run, Route::Stdout, &count(r#""many""#));
    assert_eq!(
        end(&mut w, &mut run, 0),
        0,
        "a warning alone changes no status"
    );
    let out = lines(&w, StreamName::Stdout);
    let written = out
        .iter()
        .find(|l| l["event"] == "result")
        .expect("written");
    assert_eq!(written["n"], "many", "written as it was");
    assert_eq!(warnings(&w, &run, "output.record_invalid"), (1, 1));
    let warning = receipt(&w, &run)
        .into_iter()
        .find(|l| l["code"] == "output.record_invalid")
        .unwrap();
    assert_eq!(warning["event"], "warning");
    let problem = warning["problem"].as_str().unwrap();
    assert!(problem.contains("x.count@1.0.0"), "{problem}");
    assert!(problem.contains("/n"), "{problem}");
    assert!(!problem.contains("many"), "no value: {problem}");
}

#[test]
fn a_document_that_cannot_be_evaluated_is_one_unchecked_warning_per_pair_per_run() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    run.hold_schema(
        "x.count",
        "1.0.0",
        json!({"type": "object", "properties": {"n": {"type": "integer"}}, "patternProperties": {"^a": {}}}),
    );
    for n in ["1", "2", "3"] {
        emit(&mut w, &mut run, Route::Stdout, &count(n));
    }
    assert_eq!(end(&mut w, &mut run, 0), 0);
    assert_eq!(warnings(&w, &run, "output.record_unchecked"), (1, 1));
    assert_eq!(warnings(&w, &run, "output.record_invalid"), (0, 0));
}

#[test]
fn a_tool_record_whose_pair_has_no_document_is_written_with_no_warning() {
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    emit(&mut w, &mut run, Route::Stdout, &count(r#""many""#));
    assert_eq!(end(&mut w, &mut run, 0), 0);
    assert_eq!(warnings(&w, &run, "output.record_invalid"), (0, 0));
    assert_eq!(warnings(&w, &run, "output.record_unchecked"), (0, 0));
}

#[test]
fn a_redacted_record_that_failed_before_redaction_is_written_and_warned_as_merged() {
    // Redaction replaced `s3cret` in `note`, which the schema leaves free, and `n` was already
    // invalid: the merged rule does not withhold it, so it is written and warned about.
    let mut w = world();
    let mut run = started(&mut w, &["s3cret"], &Map::new());
    run.hold_schema("x.count", "1.0.0", count_schema());
    let r = record(
        r#"{"event":"result","n":"many","note":"s3cret","_schema":{"id":"x.count","version":"1.0.0"}}"#,
    );
    emit(&mut w, &mut run, Route::Stdout, &r);
    assert_eq!(end(&mut w, &mut run, 0), 0);
    assert_eq!(warnings(&w, &run, "output.record_invalid"), (1, 1));
}

#[test]
fn a_declared_secret_that_is_a_field_name_appears_in_no_warning() {
    // The schema requires a member named by the secret, which the record lacks: the pointer to it
    // is scrubbed, decoded or encoded.
    let mut w = world();
    let mut run = started(&mut w, &["hunter2"], &Map::new());
    run.hold_schema(
        "x.count",
        "1.0.0",
        json!({"type": "object", "required": ["event", "hunter2"]}),
    );
    emit(&mut w, &mut run, Route::Stdout, &count("1"));
    assert_eq!(end(&mut w, &mut run, 0), 0);
    assert_eq!(warnings(&w, &run, "output.record_invalid"), (1, 1));
    let everywhere = format!(
        "{}{}",
        String::from_utf8(w.streams.written(StreamName::Stderr).to_vec()).unwrap(),
        String::from_utf8(w.fs.read(&run.started().place.path).unwrap()).unwrap()
    );
    assert!(!everywhere.contains("hunter2"), "{everywhere}");
}

#[test]
fn a_writer_warning_never_raises_a_validation_warning() {
    // The run holds a document its own warnings fail: they are writer-built, so not evaluated,
    // and the one validation warning raises no other.
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    run.hold_schema("x.count", "1.0.0", count_schema());
    run.hold_schema(
        "parley-vous.warning",
        "1.0.0",
        json!({"type": "object", "required": ["never-present"]}),
    );
    emit(&mut w, &mut run, Route::Stdout, &count(r#""many""#));
    assert_eq!(end(&mut w, &mut run, 0), 0);
    assert_eq!(warnings(&w, &run, "output.record_invalid"), (1, 1));
    let warning_lines = receipt(&w, &run)
        .iter()
        .filter(|l| l["event"] == "warning")
        .count();
    assert_eq!(warning_lines, 1, "no warning about the warning");
}

#[test]
fn a_secret_in_the_schema_pair_is_scrubbed_in_the_warning_and_its_redaction_recorded() {
    // Codex on #400: the pair is scrubbed by the line writer, so the replacement in the warning's
    // `problem` is recorded in a `redaction` event (§5.3).
    let mut w = world();
    let mut run = started(&mut w, &["hunter2"], &Map::new());
    run.hold_schema("x.hunter2", "1.0.0", count_schema());
    let r =
        record(r#"{"event":"result","n":"many","_schema":{"id":"x.hunter2","version":"1.0.0"}}"#);
    emit(&mut w, &mut run, Route::Stdout, &r);
    assert_eq!(end(&mut w, &mut run, 0), 0);
    let lines_ = receipt(&w, &run);
    let warning = lines_
        .iter()
        .find(|l| l["code"] == "output.record_invalid")
        .unwrap();
    let seq = warning["seq"].clone();
    assert!(!warning["problem"].as_str().unwrap().contains("hunter2"));
    assert!(
        lines_.iter().any(|l| l["event"] == "redaction"
            && l["seq"] != seq
            && l.to_string().contains("/problem")),
        "the replacement in the warning's problem is recorded"
    );
}

#[test]
fn a_copy_no_sink_took_is_not_evaluated() {
    // Codex on #400: with standard output refused, only the receipt's copy is published; a
    // receipt-only member the schema requires makes that copy valid, so there is no warning.
    let schema = json!({"type": "object", "required": ["event", "n", "extra"]});
    let extra: Map<String, Value> = json!({"extra": 1}).as_object().unwrap().clone();
    let r = count("1");
    // Both sinks alive: the stream copy lacks `extra`, so it is invalid and warned about.
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    run.hold_schema("x.count", "1.0.0", schema.clone());
    run.emit_with_receipt_extra(
        &mut w.fs,
        &mut w.clock,
        &mut w.streams,
        Route::Stdout,
        &r,
        &extra,
        &Scrub::Tool,
    )
    .unwrap();
    end(&mut w, &mut run, 0);
    assert_eq!(warnings(&w, &run, "output.record_invalid").0, 1);
    // Standard output refused: the only copy published is the receipt's, which is valid.
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    run.hold_schema("x.count", "1.0.0", schema);
    w.streams.refuse(StreamName::Stdout);
    run.emit_with_receipt_extra(
        &mut w.fs,
        &mut w.clock,
        &mut w.streams,
        Route::Stdout,
        &r,
        &extra,
        &Scrub::Tool,
    )
    .unwrap();
    end(&mut w, &mut run, 0);
    assert_eq!(warnings(&w, &run, "output.record_invalid").0, 0);
}

#[test]
fn a_secret_that_is_part_of_the_marker_leaves_the_warnings_pointer_intact() {
    // Codex and CodeRabbit on #400: a pointer already written `/[redacted]` is not scrubbed again
    // into `/[[redacted]acted]` when the warning is written.
    let mut w = world();
    let mut run = started(&mut w, &["red"], &Map::new());
    run.hold_schema(
        "x.count",
        "1.0.0",
        json!({"type": "object", "required": ["event", "red"]}),
    );
    emit(&mut w, &mut run, Route::Stdout, &count("1"));
    assert_eq!(end(&mut w, &mut run, 0), 0);
    let problem = receipt(&w, &run)
        .into_iter()
        .find(|l| l["code"] == "output.record_invalid")
        .unwrap()["problem"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(problem.contains("/[redacted]"), "{problem}");
    assert!(!problem.contains("[[redacted]"), "{problem}");
}

#[test]
fn a_runs_debug_never_prints_an_unchecked_schema_pair() {
    // CodeRabbit on #400: the run remembers the pairs it warned as unchecked; its Debug shows how
    // many, never a pair, which can hold a declared secret.
    let mut w = world();
    let mut run = started(&mut w, &["hunter2"], &Map::new());
    run.hold_schema(
        "x.hunter2",
        "1.0.0",
        json!({"type": "object", "patternProperties": {"^a": {}}}),
    );
    let r = record(r#"{"event":"result","n":1,"_schema":{"id":"x.hunter2","version":"1.0.0"}}"#);
    emit(&mut w, &mut run, Route::Stdout, &r);
    assert!(!format!("{run:?}").contains("hunter2"));
}

#[test]
fn a_receipt_warning_goes_to_the_receipt_and_not_to_standard_error() {
    // flyingrobots/parley-vous#333: the warning for an input the program opted out at run time
    // stays in the receipt only (spec §1.2's exception).
    let mut w = world();
    let mut run = started(&mut w, &[], &Map::new());
    let warning = record(
        r#"{"event":"warning","code":"input.digested_at_end","problem":"p","_schema":{"id":"parley-vous.warning","version":"1.0.0"}}"#,
    );
    run.emit_receipt_warning(
        &mut w.fs,
        &mut w.clock,
        &mut w.streams,
        &warning,
        &Scrub::Writer { verbatim: &[] },
    )
    .unwrap();
    assert!(
        run.emit_receipt_warning(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            &result(1),
            &Scrub::Writer { verbatim: &[] },
        )
        .is_err(),
        "only a warning"
    );
    assert_eq!(end(&mut w, &mut run, 0), 0);
    assert_eq!(
        receipt(&w, &run)
            .iter()
            .filter(|l| l["code"] == "input.digested_at_end")
            .count(),
        1
    );
    assert!(
        lines(&w, StreamName::Stderr)
            .iter()
            .all(|l| l["code"] != "input.digested_at_end")
    );
}

#[test]
fn an_input_warning_whose_path_was_redacted_has_its_redaction_recorded() {
    // Codex on #401: the settlement warning carries the already-redacted path; the replacement in
    // its `problem` is recorded in a `redaction` event naming that warning (§5.3).
    let mut w = world();
    w.fs.create_new("/work/hunter2.txt", b"a", Access::Default)
        .unwrap();
    let mut run = started(&mut w, &["hunter2"], &Map::new());
    let resolved = Map::new();
    let question = Question {
        tool: "count",
        version: "0.1.0",
        command: "count",
        resolved: &resolved,
    };
    let declared = vec![DeclaredInput {
        path: "hunter2.txt".into(),
        role: None,
        exclude: vec![],
        digest_at_end: false,
    }];
    let mut inputs = Inputs::new("/work", declared, SecretSet::new(["hunter2"])).unwrap();
    let settled = inputs.settle(&mut w.fs, &question).unwrap().unwrap();
    let warning = settled.warnings().first().unwrap();
    let emitted = run
        .emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            Route::Stderr,
            warning.record(),
            &Scrub::Writer { verbatim: &[] },
        )
        .unwrap();
    assert_eq!(end(&mut w, &mut run, 0), 0);
    let seq = emitted.line.seq();
    let r = receipt(&w, &run);
    assert!(
        r.iter()
            .any(|l| l["event"] == "redaction" && l["in"] == json!(seq) && l["at"] == "/problem"),
        "{r:?}"
    );
}

#[test]
fn an_input_warning_keeps_the_marker_settlement_wrote() {
    // Codex on #401: a secret that is part of the marker (`red`) is not scrubbed again into
    // `[[redacted]acted]`; the warning names the path as the descriptor does.
    let mut w = world();
    w.fs.create_new("/work/red.txt", b"a", Access::Default)
        .unwrap();
    let mut run = started(&mut w, &["red"], &Map::new());
    let resolved = Map::new();
    let question = Question {
        tool: "count",
        version: "0.1.0",
        command: "count",
        resolved: &resolved,
    };
    let declared = vec![DeclaredInput {
        path: "red.txt".into(),
        role: None,
        exclude: vec![],
        digest_at_end: false,
    }];
    let mut inputs = Inputs::new("/work", declared, SecretSet::new(["red"])).unwrap();
    let settled = inputs.settle(&mut w.fs, &question).unwrap().unwrap();
    run.emit(
        &mut w.fs,
        &mut w.clock,
        &mut w.streams,
        Route::Stderr,
        settled.warnings().first().unwrap().record(),
        &Scrub::Writer { verbatim: &[] },
    )
    .unwrap();
    assert_eq!(end(&mut w, &mut run, 0), 0);
    let r = receipt(&w, &run);
    let problem = r
        .iter()
        .find(|l| l["code"] == "input.digested_at_end")
        .unwrap()["problem"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(problem.contains("[redacted].txt"), "{problem}");
    assert!(!problem.contains("[[redacted]"), "{problem}");
}

#[test]
fn a_secret_spanning_a_marker_in_the_schema_pair_never_reaches_the_warning() {
    // Codex on #400: the pair is raw when the warning is built; a secret that itself contains a
    // literal marker is still replaced in it.
    let secret = "token[redacted]suffix";
    let mut w = world();
    let mut run = started(&mut w, &[secret], &Map::new());
    let id = format!("x.{secret}");
    run.hold_schema(&id, "1.0.0", count_schema());
    let r = record(&format!(
        r#"{{"event":"result","n":"many","_schema":{{"id":"{id}","version":"1.0.0"}}}}"#
    ));
    emit(&mut w, &mut run, Route::Stdout, &r);
    end(&mut w, &mut run, 0);
    let stderr = String::from_utf8(w.streams.written(StreamName::Stderr).to_vec()).unwrap();
    let warning = stderr
        .lines()
        .find(|l| l.contains("output.record_invalid"))
        .expect("the warning is written");
    assert!(!warning.contains(secret), "{warning}");
}
