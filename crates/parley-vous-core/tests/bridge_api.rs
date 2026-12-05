//! The bridge API (flyingrobots/parley-vous#311, ADR 0001): `identity`, `start`, `emit`, `end`,
//! `abort`, `close` and `read`, each taking and returning bridge JSON, natively, through the host
//! of `bridge_world`.
//!
//! The transcript test holds the core to `fixtures/bridge/`: the exact bytes of each result, the
//! streams and the files, which the stub hosts of `crates/parley-vous-wasm/test` get through the
//! module too. Those fixtures are change detection (`TESTING_STANDARDS.md`, oracle 5): written by this
//! test under `PARLEY_VOUS_BLESS=1` and read by people. The other tests state each promise from
//! ADR 0001 and the WIT, with their oracle.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod bridge_world;

use bridge_world::{FIXTURES, World, run_transcript};
use parley_vous_core::bridge::{
    AbortOutcome, Bridge, CloseOutcome, EmitOutcome, EndOutcome, Identity, ReadAnswer, StartOutcome,
};
use parley_vous_core::format;
use parley_vous_core::messages::from_line;
use parley_vous_core::port::Filesystem;
use serde_json::{Value, json};

const COUNT: &str = r#"{"tool":"count","version":"0.1.0","commands":[{"name":"count","intent":"count what it is given","effects":{"reads":["<cwd>/**"],"writes":[],"network":false,"idempotent":true},"secrets":["--token"],"emits":[{"id":"count.result","version":"1.0.0","schema":{"type":"object"}}]}]}"#;
const PAIR: &str = r#"{"tool":"pair","version":"2.0.0","commands":[{"name":"plan","intent":"plan","effects":{"reads":[],"writes":[],"network":false,"idempotent":true},"secrets":[],"emits":[{"id":"pair.plan","version":"1.0.0","schema":{"type":"object"}}]},{"name":"apply","intent":"apply","effects":{"reads":[],"writes":[],"network":false,"idempotent":false},"secrets":[],"emits":[{"id":"pair.applied","version":"1.0.0","schema":{"type":"object"}}]}]}"#;
const QUERY: &str = r#"{"query":{"event":"query","asker":{"tool":"agent"},"view":"what-ran","window":{"from":0,"to":9007199254740991},"_schema":{"id":"parley-vous.query","version":"1.0.0"}}}"#;

fn text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).expect("a result is UTF-8")
}

fn value(bytes: Vec<u8>) -> Value {
    serde_json::from_str(&text(bytes)).expect("a result is JSON")
}

fn code(result: &Value) -> &str {
    result["outcome"]["code"].as_str().unwrap()
}

fn pointers(result: &Value) -> Vec<&str> {
    result["outcome"]["pointers"]
        .as_array()
        .map_or_else(Vec::new, |p| {
            p.iter().map(|v| v.as_str().unwrap()).collect()
        })
}

fn start(bridge: &mut Bridge, world: &mut World, declaration: &str, configuration: &str) -> Value {
    value(bridge.start(
        &mut world.host(),
        declaration.as_bytes(),
        configuration.as_bytes(),
    ))
}

fn started(bridge: &mut Bridge, world: &mut World) -> u32 {
    let outcome = start(bridge, world, COUNT, r#"{"argv":["count"]}"#);
    assert_eq!(code(&outcome), "run.started", "{outcome}");
    u32::try_from(outcome["run"].as_u64().unwrap()).unwrap()
}

fn emit(bridge: &mut Bridge, world: &mut World, run: u32, request: &str) -> Value {
    value(bridge.emit(&mut world.host(), run, request.as_bytes()))
}

fn result_record(body: &str) -> String {
    format!(
        r#"{{"record":{{"event":"result",{body}"_schema":{{"id":"count.result","version":"1.0.0"}}}},"route":"stdout"}}"#
    )
}

// ---------------------------------------------------------------------------------------------
// The transcript
// ---------------------------------------------------------------------------------------------

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!("{FIXTURES}/{name}")).unwrap_or_default()
}

#[test]
fn the_transcript_gives_the_fixture_bytes() {
    let transcript = run_transcript();
    let results: String = transcript
        .results
        .iter()
        .flat_map(|r| [r.as_str(), "\n"])
        .collect();
    let actual = [
        ("results.jsonl", results),
        ("stdout.jsonl", transcript.world.stdout()),
        ("stderr.jsonl", transcript.world.stderr()),
        ("files.jsonl", transcript.world.files()),
    ];
    if std::env::var("PARLEY_VOUS_BLESS").as_deref() == Ok("1") {
        for (name, bytes) in &actual {
            std::fs::write(format!("{FIXTURES}/{name}"), bytes).unwrap();
        }
    }
    for (name, bytes) in &actual {
        assert_eq!(*bytes, fixture(name), "{name} differs from the fixture");
    }
}

#[test]
fn every_result_reads_as_the_payload_its_operation_returns() {
    // Oracle: the WIT's `bridge` interface, which names the payload each export returns, and the
    // generated types, which refuse an unknown member, a null optional member and a wrong shape.
    let transcript = run_transcript();
    let mut seen = 0;
    for (op, result) in transcript.ops.iter().zip(&transcript.results) {
        let outcome = match op.as_str() {
            "identity" => {
                from_line::<Identity>(result).unwrap();
                seen += 1;
                continue;
            }
            "start" => from_line::<StartOutcome>(result).map(|r| r.outcome),
            "emit" => from_line::<EmitOutcome>(result).map(|r| r.outcome),
            "end" => from_line::<EndOutcome>(result).map(|r| r.outcome),
            "abort" => from_line::<AbortOutcome>(result).map(|r| r.outcome),
            "close" => from_line::<CloseOutcome>(result).map(|r| r.outcome),
            "read" => from_line::<ReadAnswer>(result).map(|r| r.outcome),
            other => panic!("no op {other}"),
        }
        .unwrap_or_else(|e| panic!("{op}: {e}: {result}"));
        assert!(format::code(&outcome.code), "{op}: {}", outcome.code);
        // Only bridge.unknown_schema names the type expected and the pair given, and it always does.
        let unknown = outcome.code == "bridge.unknown_schema";
        assert_eq!(outcome.expected.is_some(), unknown, "{op}: {result}");
        assert_eq!(outcome.given.is_some(), unknown, "{op}: {result}");
        for pointer in outcome.pointers.iter().flatten() {
            assert!(format::json_pointer(pointer), "{op}: {pointer}");
        }
        seen += 1;
    }
    assert_eq!(seen, 35, "every call of calls.jsonl is checked");
}

// ---------------------------------------------------------------------------------------------
// identity
// ---------------------------------------------------------------------------------------------

#[test]
fn identity_reports_the_core_version_and_the_manifests_two_digests() {
    // Oracle: generated/manifest.json, read here with serde_json, and the crate's own manifest.
    let manifest: Value = serde_json::from_str(include_str!("../../../generated/manifest.json"))
        .expect("the manifest");
    let identity = value(Bridge::identity());
    assert_eq!(
        identity,
        json!({
            "core": env!("CARGO_PKG_VERSION"),
            "schemaSetDigest": manifest["bundle"]["schemaSetDigest"],
            "bridgeSetDigest": manifest["bridge"]["bridgeSetDigest"],
        })
    );
}

// ---------------------------------------------------------------------------------------------
// start
// ---------------------------------------------------------------------------------------------

#[test]
fn start_returns_the_open_runs_handle_and_the_bootstrap_line_it_wrote() {
    let (mut bridge, mut world) = (Bridge::new(), World::new());
    let outcome = start(&mut bridge, &mut world, COUNT, r#"{"argv":["count"]}"#);
    assert_eq!(code(&outcome), "run.started");
    assert_eq!(outcome["run"], 1);
    assert_eq!(outcome.get("status"), None, "an open run has no status yet");
    // Oracle: the stream the core wrote through the host: the payload's line is its first line.
    let stdout = world.stdout();
    let bootstrap = stdout.lines().next().unwrap();
    assert_eq!(
        outcome["line"],
        serde_json::from_str::<Value>(bootstrap).unwrap()
    );
    assert_eq!(outcome["line"]["event"], "run");
}

#[test]
fn handles_are_never_issued_twice_in_one_bridge() {
    // Oracle: ADR 0001 Decision 3: a u32 the core never reuses, so a stale one cannot name a newer run.
    let (mut bridge, mut world) = (Bridge::new(), World::new());
    let first = started(&mut bridge, &mut world);
    assert_eq!(
        code(&value(bridge.abort(&mut world.fs, first))),
        "run.aborted"
    );
    let second = started(&mut bridge, &mut world);
    assert_eq!((first, second), (1, 2));
    let stale = emit(&mut bridge, &mut world, first, &result_record(""));
    assert_eq!(code(&stale), "bridge.unknown_handle");
}

#[test]
fn a_discovery_run_is_written_and_ended_within_start_and_has_no_handle() {
    let (mut bridge, mut world) = (Bridge::new(), World::new());
    let outcome = start(&mut bridge, &mut world, COUNT, r#"{"argv":["--schema"]}"#);
    assert_eq!(code(&outcome), "run.discovered");
    assert_eq!((outcome.get("run"), &outcome["status"]), (None, &json!(0)));
    // Oracle: spec §4.1, §4.2: bootstrap, command and schema lines, then end, on stdout.
    let events: Vec<String> = world
        .stdout()
        .lines()
        .map(|l| {
            serde_json::from_str::<Value>(l).unwrap()["event"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(events.first().map(String::as_str), Some("run"));
    assert_eq!(events.get(1).map(String::as_str), Some("command"));
    assert!(events.contains(&"schema".to_owned()), "{events:?}");
    assert_eq!(events.last().map(String::as_str), Some("end"));
}

#[test]
fn a_run_that_cannot_start_returns_its_startup_code_status_three_and_its_stderr_line() {
    // Oracle: spec §3.2: no command named of a tool with several is startup.unknown_command, status 3.
    let (mut bridge, mut world) = (Bridge::new(), World::new());
    let outcome = start(&mut bridge, &mut world, PAIR, r#"{"argv":[]}"#);
    assert_eq!(code(&outcome), "startup.unknown_command");
    assert_eq!((outcome.get("run"), &outcome["status"]), (None, &json!(3)));
    let stderr = world.stderr();
    assert_eq!(
        outcome["line"],
        serde_json::from_str::<Value>(stderr.lines().next().unwrap()).unwrap()
    );
    assert_eq!(world.stdout(), "", "nothing reaches stdout");
}

// ---------------------------------------------------------------------------------------------
// Payloads the core cannot read or does not take
// ---------------------------------------------------------------------------------------------

#[test]
fn a_payload_that_is_not_bridge_json_is_unreadable_and_starts_nothing() {
    // Oracle: ADR 0001 Decision 2: UTF-8 with no byte-order mark, one JSON value, no repeated name.
    let cases: [&[u8]; 5] = [
        b"{\"argv\":[\xff]}",
        "\u{feff}{\"argv\":[]}".as_bytes(),
        br#"{"argv":[],"argv":["count"]}"#,
        br#"{"argv":["#,
        br#"{"argv":[]} {}"#,
    ];
    for case in cases {
        let (mut bridge, mut world) = (Bridge::new(), World::new());
        let outcome = value(bridge.start(&mut world.host(), COUNT.as_bytes(), case));
        assert_eq!(code(&outcome), "bridge.payload_unreadable", "{case:?}");
        assert_eq!(
            (world.stdout(), world.stderr()),
            (String::new(), String::new())
        );
        assert!(
            world.fs.metadata("/work/.parley-vous").is_err(),
            "no receipt"
        );
    }
}

#[test]
fn a_payload_of_the_wrong_shape_names_the_members_that_do_not_match() {
    let (mut bridge, mut world) = (Bridge::new(), World::new());
    let shape = start(
        &mut bridge,
        &mut world,
        COUNT,
        r#"{"argv":"count","extra":1}"#,
    );
    assert_eq!(code(&shape), "bridge.payload_invalid");
    assert_eq!(pointers(&shape), ["/argv", "/extra"]);
    let root = start(&mut bridge, &mut world, COUNT, "[]");
    assert_eq!(
        (code(&root), pointers(&root)),
        ("bridge.payload_invalid", vec![""])
    );
    let declaration = start(
        &mut bridge,
        &mut world,
        r#"{"tool":"count"}"#,
        r#"{"argv":[]}"#,
    );
    assert_eq!(code(&declaration), "bridge.payload_invalid");
    // Pointers are sorted, each once.
    assert_eq!(pointers(&declaration), ["/commands", "/version"]);
}

#[test]
fn a_complete_schema_pair_on_a_payload_is_unknown_schema_and_an_incomplete_one_is_invalid() {
    // Oracle: ADR 0001 Table 7, schema identity.
    let (mut bridge, mut world) = (Bridge::new(), World::new());
    let pair = r#"{"argv":[],"_schema":{"id":"x.config","version":"1.0.0"}}"#;
    let unknown = start(&mut bridge, &mut world, COUNT, pair);
    assert_eq!(
        (code(&unknown), pointers(&unknown)),
        ("bridge.unknown_schema", vec!["/_schema"])
    );
    // Table 7: the refusal names the type the operation takes and the pair given.
    assert_eq!(unknown["outcome"]["expected"], "StartConfiguration");
    assert_eq!(
        unknown["outcome"]["given"],
        json!({"id": "x.config", "version": "1.0.0"})
    );
    let declared = start(
        &mut bridge,
        &mut world,
        &COUNT.replacen('{', r#"{"_schema":{"id":"x.tool","version":"2"},"#, 1),
        r#"{"argv":[]}"#,
    );
    assert_eq!(declared["outcome"]["expected"], "ToolDeclaration");
    assert_eq!(
        declared["outcome"]["given"],
        json!({"id": "x.tool", "version": "2"})
    );
    let half = r#"{"argv":[],"_schema":{"id":"x.config"}}"#;
    let invalid = start(&mut bridge, &mut world, COUNT, half);
    assert_eq!(
        (code(&invalid), pointers(&invalid)),
        ("bridge.payload_invalid", vec!["/_schema/version"])
    );
    let null = start(
        &mut bridge,
        &mut world,
        COUNT,
        r#"{"argv":[],"_schema":null}"#,
    );
    assert_eq!(
        (code(&null), pointers(&null)),
        ("bridge.payload_invalid", vec!["/_schema"])
    );
}

// ---------------------------------------------------------------------------------------------
// emit
// ---------------------------------------------------------------------------------------------

#[test]
fn an_emitted_line_keeps_wide_numbers_a_null_and_the_schema_pair_exactly() {
    // Oracle: ADR 0001 Table 7: an integer beyond 2^53-1 crosses as its digits, a non-integral
    // number as its exact decimal; null stays null; the _schema pair is kept as written.
    let (mut bridge, mut world) = (Bridge::new(), World::new());
    let run = started(&mut bridge, &mut world);
    let body = r#""n":123456789012345678901234567890,"ratio":0.1,"note":null,"#;
    let bytes = bridge.emit(&mut world.host(), run, result_record(body).as_bytes());
    let outcome = text(bytes);
    assert_eq!(
        code(&serde_json::from_str(&outcome).unwrap()),
        "write.written"
    );
    let stdout = world.stdout();
    let written = stdout.lines().nth(1).unwrap();
    assert!(
        written.contains(r#""n":123456789012345678901234567890"#),
        "{written}"
    );
    assert!(written.contains(r#""ratio":0.1"#));
    assert!(written.contains(r#""note":null"#));
    assert!(written.contains(r#""_schema":{"id":"count.result","version":"1.0.0"}"#));
    // The payload carries the line's own text, not a re-rendering of it.
    assert!(
        outcome.contains(&format!(r#""line":{written}"#)),
        "{outcome}"
    );
}

#[test]
fn a_decimal_no_double_states_reaches_the_writer_exactly_and_is_its_refusal() {
    // Oracle: ADR 0001 Decision 2: the bridge refuses no decimal; the writer refuses a number no
    // double states when it renders a line, as `Refusal::Unrepresentable` (write.unrepresentable).
    let (mut bridge, mut world) = (Bridge::new(), World::new());
    let run = started(&mut bridge, &mut world);
    let before = world.stdout();
    let body = r#""ratio":0.1000000000000000000000000000000000000001,"#;
    let refused = emit(&mut bridge, &mut world, run, &result_record(body));
    assert_eq!(code(&refused), "write.unrepresentable");
    assert_eq!(world.stdout(), before, "nothing of the record is written");
}

#[test]
fn a_declared_secret_is_redacted_in_the_line_an_emit_returns() {
    let (mut bridge, mut world) = (Bridge::new(), World::new());
    let outcome = start(
        &mut bridge,
        &mut world,
        COUNT,
        r#"{"argv":["count","--token","hunter2"]}"#,
    );
    let run = u32::try_from(outcome["run"].as_u64().unwrap()).unwrap();
    let emitted = emit(
        &mut bridge,
        &mut world,
        run,
        &result_record(r#""note":"token hunter2","#),
    );
    assert_eq!(code(&emitted), "write.written");
    assert_eq!(emitted["line"]["note"], "token [redacted]");
    assert!(!world.stdout().contains("hunter2"));
}

#[test]
fn a_record_without_a_complete_schema_pair_is_invalid_at_its_schema() {
    // Oracle: ADR 0001 Table 7: an operation that expects a protocol message names /_schema.
    let (mut bridge, mut world) = (Bridge::new(), World::new());
    let run = started(&mut bridge, &mut world);
    let missing = emit(
        &mut bridge,
        &mut world,
        run,
        r#"{"record":{"event":"progress"},"route":"receipt"}"#,
    );
    assert_eq!(
        (code(&missing), pointers(&missing)),
        ("bridge.payload_invalid", vec!["/record/_schema"])
    );
    let half = r#"{"record":{"event":"progress","_schema":{"id":"count.progress","version":1}},"route":"receipt"}"#;
    let invalid = emit(&mut bridge, &mut world, run, half);
    assert_eq!(pointers(&invalid), ["/record/_schema/version"]);
}

#[test]
fn a_record_the_writer_refuses_is_the_refusals_code_and_writes_nothing() {
    let (mut bridge, mut world) = (Bridge::new(), World::new());
    let run = started(&mut bridge, &mut world);
    let before = world.stdout();
    let reserved = r#"{"record":{"event":"end","_schema":{"id":"count.result","version":"1.0.0"}},"route":"stdout"}"#;
    assert_eq!(
        code(&emit(&mut bridge, &mut world, run, reserved)),
        "write.reserved_event"
    );
    let owned = r#"{"record":{"event":"result","seq":4,"_schema":{"id":"count.result","version":"1.0.0"}},"route":"stdout"}"#;
    let refused = emit(&mut bridge, &mut world, run, owned);
    assert_eq!(
        (code(&refused), pointers(&refused)),
        ("write.owned_member", vec!["/record/seq"])
    );
    assert_eq!(world.stdout(), before);
}

// ---------------------------------------------------------------------------------------------
// end, close and abort
// ---------------------------------------------------------------------------------------------

#[test]
fn end_returns_the_exit_status_and_the_end_line() {
    let (mut bridge, mut world) = (Bridge::new(), World::new());
    let run = started(&mut bridge, &mut world);
    let ended = value(bridge.end(&mut world.host(), run, 0));
    assert_eq!((code(&ended), &ended["status"]), ("run.ended", &json!(0)));
    let stdout = world.stdout();
    assert_eq!(
        ended["line"],
        serde_json::from_str::<Value>(stdout.lines().last().unwrap()).unwrap()
    );
    assert_eq!(ended["line"]["event"], "end");
}

#[test]
fn a_reserved_status_is_refused_and_the_run_stays_open() {
    // Oracle: spec §3.4: 3 is a startup failure, which no run that bootstrapped has.
    let (mut bridge, mut world) = (Bridge::new(), World::new());
    let run = started(&mut bridge, &mut world);
    let refused = value(bridge.end(&mut world.host(), run, 3));
    assert_eq!(code(&refused), "write.reserved_status");
    assert_eq!(refused.get("status"), None);
    assert_eq!(
        code(&value(bridge.end(&mut world.host(), run, 0))),
        "run.ended"
    );
}

#[test]
fn close_refuses_an_open_run_and_frees_an_ended_one_once() {
    // Oracle: ADR 0001 Decision 3, ownership and cleanup.
    let (mut bridge, mut world) = (Bridge::new(), World::new());
    let run = started(&mut bridge, &mut world);
    assert_eq!(code(&value(bridge.close(run))), "bridge.run_open");
    bridge.end(&mut world.host(), run, 0);
    let after_end = emit(&mut bridge, &mut world, run, &result_record(""));
    assert_eq!(code(&after_end), "write.after_end");
    assert_eq!(code(&value(bridge.close(run))), "run.closed");
    assert_eq!(code(&value(bridge.close(run))), "bridge.unknown_handle");
}

#[test]
fn abort_takes_the_receipt_back_and_closes_the_handle() {
    let (mut bridge, mut world) = (Bridge::new(), World::new());
    let outcome = start(&mut bridge, &mut world, COUNT, r#"{"argv":["count"]}"#);
    let run = u32::try_from(outcome["run"].as_u64().unwrap()).unwrap();
    let receipt = outcome["line"]["paths"]["receipt"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(world.fs.metadata(&receipt).is_ok());
    let aborted = value(bridge.abort(&mut world.fs, run));
    assert_eq!(
        (code(&aborted), &aborted["left"]),
        ("run.aborted", &json!([]))
    );
    assert!(world.fs.metadata(&receipt).is_err(), "the receipt is gone");
    assert_eq!(code(&value(bridge.close(run))), "bridge.unknown_handle");
}

#[test]
fn a_handle_the_bridge_does_not_hold_is_an_outcome_for_every_operation() {
    let (mut bridge, mut world) = (Bridge::new(), World::new());
    for run in [0, 1, u32::MAX] {
        assert_eq!(
            code(&emit(&mut bridge, &mut world, run, &result_record(""))),
            "bridge.unknown_handle"
        );
        assert_eq!(
            code(&value(bridge.end(&mut world.host(), run, 0))),
            "bridge.unknown_handle"
        );
        let aborted = value(bridge.abort(&mut world.fs, run));
        assert_eq!(
            (code(&aborted), &aborted["left"]),
            ("bridge.unknown_handle", &json!([]))
        );
        assert_eq!(code(&value(bridge.close(run))), "bridge.unknown_handle");
    }
}

// ---------------------------------------------------------------------------------------------
// read
// ---------------------------------------------------------------------------------------------

#[test]
fn a_read_records_its_query_and_ends_its_run() {
    // Oracle: spec §9: a query is itself an event, written to stdout and the read's receipt.
    let mut world = World::new();
    let result = text(Bridge::read(&mut world.host(), QUERY.as_bytes()));
    let answer: Value = serde_json::from_str(&result).unwrap();
    assert_eq!(code(&answer), "read.recorded");
    // The answer is spliced in as the exact text the read wrote: its bytes are the stdout line's,
    // member order and every number as written (ADR 0001, "Writing a result").
    let written = world
        .stdout()
        .lines()
        .find(|l| l.contains(r#""event":"lens""#))
        .unwrap()
        .to_owned();
    assert!(
        result.contains(&format!(r#""answer":{written}"#)),
        "{result}"
    );
    let lines: Vec<Value> = world
        .stdout()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .collect();
    let events: Vec<Value> = lines.iter().map(|l| l["event"].clone()).collect();
    // The answer is the lens the read wrote, whole: its envelope and `_schema` included (the
    // bridge SDL's `ReadAnswer.answer`, ADR 0001).
    let lens = lines.iter().find(|l| l["event"] == json!("lens")).unwrap();
    assert_eq!(answer.get("answer"), Some(lens));
    assert_eq!(
        lens["_schema"],
        json!({"id": "parley-vous.lens", "version": "1.0.0"})
    );
    // The read answers with its digest, the last line before `end` (spec §9, RD-20c).
    assert_eq!(
        events,
        [json!("run"), json!("query"), json!("lens"), json!("end")]
    );
}

#[test]
fn a_refused_read_names_its_code_and_field_and_writes_nothing() {
    // Oracle: spec §9 and read::plan_query: a view is never inferred.
    let mut world = World::new();
    let query = QUERY.replace(r#""view":"what-ran","#, "");
    let answer = value(Bridge::read(&mut world.host(), query.as_bytes()));
    assert_eq!(
        (code(&answer), pointers(&answer)),
        ("query.view_missing", vec!["/query/view"])
    );
    assert_eq!(world.stdout(), "");
}

#[test]
fn a_query_of_another_schema_pair_is_unknown_schema() {
    let mut world = World::new();
    let query = QUERY.replace(r#""version":"1.0.0""#, r#""version":"9.9.9""#);
    let answer = value(Bridge::read(&mut world.host(), query.as_bytes()));
    assert_eq!(
        (code(&answer), pointers(&answer)),
        ("bridge.unknown_schema", vec!["/query/_schema"])
    );
    assert_eq!(answer["outcome"]["expected"], "parley-vous.query@1.0.0");
    assert_eq!(
        answer["outcome"]["given"],
        json!({"id": "parley-vous.query", "version": "9.9.9"})
    );
}

#[test]
fn every_payload_schema_is_inside_the_evaluators_subset() {
    // The core holds a payload to its generated schema with its own evaluator, which leaves a
    // construct outside its subset undecided; a payload schema with one would refuse every payload.
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../generated/bridge");
    let mut seen = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let schema: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(
            parley_vous_core::schema::subset_gap(&schema),
            None,
            "{}",
            path.display()
        );
        seen += 1;
    }
    assert_eq!(seen, 11, "the eleven payload schemas");
}

#[test]
fn every_code_the_transcript_returns_is_in_the_architectures_table_of_codes() {
    // Oracle: docs/ARCHITECTURE.md Table 1l, which documents every outcome code by name, or a
    // protocol family (`startup.`, `query.`) as "a `<family>` code".
    let architecture = include_str!("../../../docs/ARCHITECTURE.md");
    let (_, after) = architecture
        .split_once("| Code | From | Meaning |")
        .expect("Table 1l");
    let (table, _) = after.split_once("_Table 1l.").expect("its caption");
    let transcript = run_transcript();
    let mut codes: Vec<String> = transcript
        .results
        .iter()
        .filter_map(|r| {
            serde_json::from_str::<Value>(r).ok()?["outcome"]["code"]
                .as_str()
                .map(str::to_owned)
        })
        .collect();
    codes.sort();
    codes.dedup();
    for code in &codes {
        let (family, _) = code.split_once('.').unwrap();
        assert!(
            table.contains(&format!("`{code}`")) || table.contains(&format!("a `{family}.` code")),
            "{code} is not in Table 1l"
        );
    }
    assert!(codes.len() >= 18, "{codes:?}");
}

#[test]
fn a_read_over_its_byte_budget_declines_through_the_bridge() {
    // Oracle: spec §9 and flyingrobots/parley#71: a read whose `budget.bytes` cannot hold a digest
    // naming no records is a recorded run that declines with `query.over_budget` and status 2.
    let mut world = World::new();
    let query = QUERY.replace(
        r#""view":"what-ran","#,
        r#""view":"what-ran","budget":{"records":20,"bytes":1},"#,
    );
    let answer = value(Bridge::read(&mut world.host(), query.as_bytes()));
    assert_eq!(code(&answer), "query.over_budget", "{answer}");
    assert_eq!(answer["status"], json!(2));
    assert_eq!(answer["recorded"], json!(true));
    assert_eq!(answer.get("answer"), None);
}

#[test]
fn human_flags_select_default_prose_through_the_bridge() {
    for flag in ["--human", "--humanize"] {
        let mut world = World::new();
        let mut bridge = Bridge::new();
        let started = start(
            &mut bridge,
            &mut world,
            COUNT,
            &json!({"argv": ["count", flag]}).to_string(),
        );
        let run = u32::try_from(started["run"].as_u64().unwrap()).unwrap();
        emit(&mut bridge, &mut world, run, &result_record(r#""n":42,"#));
        assert_eq!(
            code(&value(bridge.end(&mut world.host(), run, 0))),
            "run.ended"
        );
        assert!(world.stdout().starts_with("result: {"));
        assert_eq!(world.stdout().lines().count(), 1);
        assert!(world.stdout().contains(r#""n":42"#));
        assert_eq!(started.get("line"), None, "human bootstrap wrote no JSON");
    }
}

#[test]
fn missing_command_still_respects_human_and_the_end_of_options() {
    for (argv, prose) in [
        (json!(["--human"]), true),
        (json!(["--", "--human"]), false),
    ] {
        let mut world = World::new();
        let mut bridge = Bridge::new();
        let response = start(
            &mut bridge,
            &mut world,
            PAIR,
            &json!({"argv":argv}).to_string(),
        );
        assert_eq!(response["status"], 3);
        assert_eq!(
            world
                .stderr()
                .starts_with("startup failed startup.unknown_command: "),
            prose
        );
        if prose {
            assert_eq!(response.get("line"), None);
        } else {
            assert_eq!(response["line"]["event"], "startup.failed");
        }
    }
}

#[test]
fn human_discovery_returns_no_bootstrap_object_and_still_writes_prose() {
    let (mut bridge, mut world) = (Bridge::new(), World::new());
    let response = start(
        &mut bridge,
        &mut world,
        COUNT,
        r#"{"argv":["--help","--human"]}"#,
    );
    assert_eq!(code(&response), "run.discovered");
    assert!(world.stdout().starts_with("command: "));
    assert_eq!(response.get("line"), None);
}

#[test]
fn a_refused_json_bootstrap_is_absent_from_both_start_outcomes() {
    for (argv, expected) in [
        (json!(["count"]), "run.started"),
        (json!(["--help"]), "run.discovered"),
    ] {
        let (mut bridge, mut world) = (Bridge::new(), World::new());
        world
            .streams
            .refuse(parley_vous_core::port::StreamName::Stdout);
        let response = start(
            &mut bridge,
            &mut world,
            COUNT,
            &json!({"argv":argv}).to_string(),
        );
        assert_eq!(code(&response), expected);
        assert_eq!(world.stdout(), "");
        assert_eq!(response.get("line"), None);
    }
}

#[test]
fn a_read_records_the_embedding_package_separately_from_the_asker() {
    let mut world = World::new();
    let mut request: Value = serde_json::from_str(QUERY).unwrap();
    request["reader"] = json!({"name": "parley-vous", "version": "0.1.0"});
    let result = value(Bridge::read(
        &mut world.host(),
        &serde_json::to_vec(&request).unwrap(),
    ));
    assert_eq!(code(&result), "read.recorded", "{result}");
    let stdout = world.stdout();
    let bootstrap: Value = serde_json::from_str(stdout.lines().next().unwrap()).unwrap();
    assert_eq!(bootstrap["tool"], "parley-vous");
    assert_eq!(bootstrap["v"], "0.1.0");
    let query = stdout
        .lines()
        .map(|s| serde_json::from_str::<Value>(s).unwrap())
        .find(|line| line["event"] == "query")
        .unwrap();
    assert_eq!(query["asker"]["tool"], "agent");
}

mod drilldown {
    use super::*;
    use parley_vous_core::digest::sha256_hex;
    use parley_vous_core::port::Access;

    const RUN: &str = "01M81NYC9E28S33150VJB00001";
    const RECEIPTS: &str = "/work/.parley-vous/receipts";

    fn request(records: Value) -> Value {
        let mut request: Value = serde_json::from_str(QUERY).unwrap();
        request["query"]["records"] = records;
        request
    }

    fn read(world: &mut World, request: &Value) -> Value {
        value(Bridge::read(
            &mut world.host(),
            &serde_json::to_vec(request).unwrap(),
        ))
    }

    fn seed(world: &mut World, intact: bool) -> (Value, Value) {
        world.fs.create_dir_all(RECEIPTS, Access::Default).unwrap();
        let held: Value = serde_json::from_str(&format!(
            r#"{{"run":"{RUN}","t":1,"seq":2,"event":"result","n":900719925474099312345,"text":"café","absent_value":null,"_schema":{{"id":"probe.result","version":"1.0.0"}}}}"#
        )).unwrap();
        let stored = serde_json::to_vec(&held).unwrap();
        let sidecar = json!({"run":RUN,"t":2,"seq":3,"event":"sidecar","source":2,
            "path":"held.json","bytes":stored.len(),"sha256":sha256_hex(&stored),
            "_schema":{"id":"parley-vous.sidecar","version":"1.0.0"}});
        let end = json!({"run":RUN,"t":3,"seq":4,"event":"end","status":0,"redacted":false,
            "_schema":{"id":"parley-vous.end","version":"1.0.0"}});
        world
            .fs
            .create_new(
                &format!("{RECEIPTS}/{RUN}.jsonl"),
                format!("{sidecar}\n{end}\n").as_bytes(),
                Access::Default,
            )
            .unwrap();
        if intact {
            world
                .fs
                .create_new(&format!("{RECEIPTS}/held.json"), &stored, Access::Default)
                .unwrap();
        }
        (sidecar, held)
    }

    #[test]
    fn opens_in_order_and_returns_exact_values_sidecar_and_bundle_evidence() {
        let mut world = World::new();
        let (sidecar, held) = seed(&mut world, true);
        let ids = json!([{"run":RUN,"seq":3},{"run":"absent","seq":1},{"run":RUN,"seq":99},{"run":RUN,"seq":2},{"run":RUN,"seq":3}]);
        let mut req = request(ids.clone());
        req["reader"] = json!({"name":"reader-app","version":"2.1.0"});
        req["query"]["session"] = json!("reading");
        let answer = read(&mut world, &req);
        assert_eq!(code(&answer), "read.recorded", "{answer}");
        assert_eq!(answer["status"], 0);
        assert_eq!(answer["recorded"], true);
        assert!(answer.get("answer").is_none());
        let opened = answer["opened"].as_array().unwrap();
        assert_eq!(
            opened.iter().map(|o| &o["id"]).collect::<Vec<_>>(),
            ids.as_array().unwrap().iter().collect::<Vec<_>>()
        );
        assert_eq!(
            opened
                .iter()
                .map(|o| o["outcome"].as_str().unwrap())
                .collect::<Vec<_>>(),
            [
                "opened",
                "run_not_found",
                "seq_not_found",
                "opened",
                "opened"
            ]
        );
        assert_eq!(opened[0]["record"], sidecar);
        assert_eq!(opened[0]["held"], held);
        assert_eq!(opened[3]["record"], held);
        assert_eq!(opened[0], opened[4]);
        assert_eq!(opened[0]["sidecar"]["actualSha256"], sidecar["sha256"]);
        assert_eq!(opened[0]["sidecar"]["actualBytes"], sidecar["bytes"]);
        assert_eq!(opened[0]["sidecar"]["state"], "intact");
        assert_eq!(opened[0]["bundle"]["terminated"], true);
        assert_eq!(opened[0]["bundle"]["status"], 0);
        assert!(opened[1].get("bundle").is_none());
        assert!(opened[2]["remedy"].is_string());
        let lines: Vec<Value> = world
            .stdout()
            .lines()
            .map(|s| serde_json::from_str(s).unwrap())
            .collect();
        assert_eq!(lines[0]["tool"], "reader-app");
        assert_eq!(lines[0]["v"], "2.1.0");
        assert_eq!(lines[1]["records"], ids);
        assert_eq!(lines[1]["session"], "reading");
    }

    #[test]
    fn missing_sidecars_return_the_pointer_and_the_replay_reason() {
        let mut world = World::new();
        let (pointer, _) = seed(&mut world, false);
        let answer = read(&mut world, &request(json!([{"run":RUN,"seq":2}])));
        assert_eq!(code(&answer), "read.recorded", "{answer}");
        let opened = &answer["opened"][0];
        assert_eq!(opened["outcome"], "sidecar_unavailable");
        assert_eq!(opened["record"], pointer);
        assert!(opened.get("held").is_none());
        assert_eq!(opened["bundle"]["replay"]["unavailable"], true);
        assert!(
            opened["bundle"]["replay"]["reasons"]
                .as_array()
                .unwrap()
                .contains(&json!("sidecar.missing"))
        );
    }

    #[test]
    fn over_budget_returns_cost_and_keeps_resolving_later_ids() {
        let mut world = World::new();
        let (_, held) = seed(&mut world, true);
        let mut req = request(json!([{"run":RUN,"seq":2},{"run":"gone","seq":0}]));
        req["query"]["budget"] = json!({"bytes":1});
        let answer = read(&mut world, &req);
        assert_eq!(code(&answer), "read.recorded", "{answer}");
        assert_eq!(answer["opened"][0]["outcome"], "over_budget");
        assert_eq!(answer["opened"][0]["bytes"], held.to_string().len());
        assert!(answer["opened"][0].get("record").is_none());
        assert_eq!(answer["opened"][1]["outcome"], "run_not_found");
    }

    #[test]
    fn explicit_empty_or_invalid_ids_are_refused_before_startup() {
        for (records, expected, pointer) in [
            (json!([]), "open.records_missing", "/query/records"),
            (
                json!([{"run":"a","seq":-1}]),
                "open.records_invalid",
                "/query/records",
            ),
            (json!(null), "bridge.payload_invalid", "/query/records"),
            (
                json!([{"run":"a","seq":1,"bad/~":true}]),
                "bridge.payload_invalid",
                "/query/records/0/bad~1~0",
            ),
        ] {
            let mut world = World::new();
            let answer = read(&mut world, &request(records));
            assert_eq!(code(&answer), expected, "{answer}");
            assert_eq!(pointers(&answer), [pointer]);
            assert!(world.stdout().is_empty());
        }
    }
}
