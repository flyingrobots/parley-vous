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
    AbortOutcome, Bridge, CloseOutcome, EmitOutcome, EndOutcome, Identity, InputOutcome,
    ReadAnswer, StartOutcome,
};
use parley_vous_core::format;
use parley_vous_core::messages::from_line;
use parley_vous_core::port::Filesystem;
use serde_json::{Value, json};

const COUNT: &str = r#"{"tool":"count","version":"0.1.0","commands":[{"name":"count","intent":"count what it is given","effects":{"reads":["<cwd>/**"],"writes":[],"network":false,"idempotent":true},"secrets":["--token"],"emits":[{"id":"count.result","version":"1.0.0","schema":{"type":"object"}}]}]}"#;
const PAIR: &str = r#"{"tool":"pair","version":"2.0.0","commands":[{"name":"plan","intent":"plan","effects":{"reads":[],"writes":[],"network":false,"idempotent":true},"secrets":[],"emits":[{"id":"pair.plan","version":"1.0.0","schema":{"type":"object"}}]},{"name":"apply","intent":"apply","effects":{"reads":[],"writes":[],"network":false,"idempotent":false},"secrets":[],"emits":[{"id":"pair.applied","version":"1.0.0","schema":{"type":"object"}}]}]}"#;
const QUERY: &str = r#"{"query":{"event":"query","asker":{"tool":"agent"},"view":"what-ran","window":{"axis":"writer_t","from":0,"to":9007199254740991},"_schema":{"id":"parley-vous.query","version":"2.0.0"}},"authority":{"selection":{"kind":"named","id":"local-user","version":"1.0.0"},"host":{"kind":"established","allowBuiltinDiscovery":true},"sources":{"builtinDiscovery":true}}}"#;

fn text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).expect("a result is UTF-8")
}

fn value(bytes: Vec<u8>) -> Value {
    serde_json::from_str(&text(bytes)).expect("a result is JSON")
}

fn code(result: &Value) -> &str {
    result["outcome"]["code"].as_str().unwrap()
}

#[test]
fn planning_selects_only_user_arguments_and_sources_without_a_host() {
    let declaration = COUNT.replace(
        r#"["--token"]"#,
        r#"["--token","wallet","TOKEN","keychain","wallet"]"#,
    );
    let plan = value(Bridge::plan_invocation(
        declaration.as_bytes(),
        br#"{"argv":["--dry-run","count","value","--","--help"]}"#,
    ));
    assert_eq!(code(&plan), "invocation.planned");
    assert_eq!(
        plan["selection"],
        json!({"command":"count","args":["value","--help"],"sources":["wallet","keychain"],"dryRun":true,"human":false})
    );
    let unknown = value(Bridge::plan_invocation(
        PAIR.as_bytes(),
        br#"{"argv":["--human","unknown"]}"#,
    ));
    assert_eq!(code(&unknown), "startup.unknown_command");
    assert_eq!(unknown["humanOnFailure"], true);
    assert!(unknown.get("selection").is_none());
    let malformed = value(Bridge::plan_invocation(PAIR.as_bytes(), b"{}"));
    assert_eq!(code(&malformed), "bridge.payload_invalid");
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
            "input" => from_line::<InputOutcome>(result).map(|r| r.outcome),
            "capture" | "uncaught" => from_line::<EmitOutcome>(result).map(|r| r.outcome),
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
    assert_eq!(seen, 62, "every call of calls.jsonl is checked");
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
fn pending_start_owns_one_reservation_and_rejects_out_of_order_calls() {
    let (mut bridge, mut world) = (Bridge::new(), World::new());
    let ident = value(bridge.identify_start(
        &mut world.host(),
        COUNT.as_bytes(),
        br#"{"argv":["count"]}"#,
    ));
    assert_eq!(code(&ident), "run.identified");
    let handle = u32::try_from(ident["run"].as_u64().unwrap()).unwrap();
    assert_eq!(
        code(&value(bridge.complete_start(
            &mut world.host(),
            handle,
            b"{}"
        ))),
        "bridge.start_phase"
    );
    assert_eq!(
        code(&value(bridge.reserve_start(&mut world.host(), handle))),
        "run.reserved"
    );
    assert_eq!(
        code(&value(bridge.reserve_start(&mut world.host(), handle))),
        "bridge.start_phase"
    );
    assert_eq!(world.stdout(), "");
    assert_eq!(
        code(&value(bridge.complete_start(
            &mut world.host(),
            handle,
            br#"{"presentSources":["unknown"]}"#
        ))),
        "bridge.payload_invalid"
    );
    let opened = value(bridge.complete_start(&mut world.host(), handle, b"{}"));
    assert_eq!(code(&opened), "run.started");
    assert_eq!(opened["run"], ident["run"]);
    assert_eq!(
        code(&value(bridge.abort(&mut world.fs, handle))),
        "run.aborted"
    );
    assert_eq!(
        code(&value(bridge.reserve_start(&mut world.host(), handle))),
        "bridge.unknown_handle"
    );
}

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
fn discovery_schema_versions_match_emitted_end_record_version() {
    // Oracle: spec §4.2 — `--schema` discovery must advertise every writer schema at its exact
    // runtime version, including `end`, `redaction`, and `history.transform` at `2.0.0`.
    use std::collections::BTreeMap;

    let (mut bridge, mut world) = (Bridge::new(), World::new());
    let outcome = start(&mut bridge, &mut world, COUNT, r#"{"argv":["--schema"]}"#);
    assert_eq!(code(&outcome), "run.discovered");
    assert_eq!(outcome["status"], json!(0));

    let lines: Vec<Value> = world
        .stdout()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .collect();
    let end_line = lines.last().expect("discovery run emits end");
    assert_eq!(end_line["event"], "end");
    let runtime_end_version = end_line["_schema"]["version"].as_str().unwrap();
    assert_eq!(runtime_end_version, "2.0.0");

    let mut writer_schemas: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in lines.iter().filter(|l| l["event"] == "schema") {
        let id = line["id"].as_str().unwrap().to_owned();
        if id.starts_with("parley-vous.") {
            writer_schemas
                .entry(id)
                .or_default()
                .push(line["version"].as_str().unwrap().to_owned());
        }
    }
    assert_eq!(writer_schemas.len(), 14, "{writer_schemas:?}");
    assert_eq!(
        writer_schemas.get("parley-vous.end").map(Vec::as_slice),
        Some(&[runtime_end_version.to_owned()][..]),
        "discovered parley-vous.end schema must match emitted end record version"
    );
    assert_eq!(
        writer_schemas
            .get("parley-vous.redaction")
            .map(Vec::as_slice),
        Some(&["2.0.0".to_owned()][..]),
        "discovered parley-vous.redaction schema must be 2.0.0"
    );
    assert_eq!(
        writer_schemas
            .get("parley-vous.history.transform")
            .map(Vec::as_slice),
        Some(&["2.0.0".to_owned()][..]),
        "discovered parley-vous.history.transform schema must be 2.0.0"
    );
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
        json!({"id": "parley-vous.lens", "version": "2.0.0"})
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
    let query = QUERY.replace(r#""version":"2.0.0""#, r#""version":"9.9.9""#);
    let answer = value(Bridge::read(&mut world.host(), query.as_bytes()));
    assert_eq!(
        (code(&answer), pointers(&answer)),
        ("bridge.unknown_schema", vec!["/query/_schema"])
    );
    assert_eq!(answer["outcome"]["expected"], "parley-vous.query@2.0.0");
    assert_eq!(
        answer["outcome"]["given"],
        json!({"id": "parley-vous.query", "version": "9.9.9"})
    );
}

#[test]
fn ranked_and_open_reads_need_a_dispatcher_for_a_validator_slot() {
    let mut world = World::new();
    let mut request: Value = serde_json::from_str(QUERY).unwrap();
    request["load"] = json!({"validatorSlot":1});
    let ranked = value(Bridge::read(
        &mut world.host(),
        request.to_string().as_bytes(),
    ));
    assert_eq!(
        (code(&ranked), pointers(&ranked)),
        ("bridge.callback_unavailable", vec!["/load/validatorSlot"])
    );
    request["query"]["records"] = json!([{"run":"other","seq":0}]);
    let missing = value(Bridge::read(
        &mut world.host(),
        request.to_string().as_bytes(),
    ));
    assert_eq!(
        (code(&missing), pointers(&missing)),
        ("bridge.callback_unavailable", vec!["/load/validatorSlot"])
    );
    assert_eq!(world.stdout(), "");
    let bridge = Bridge::with_callbacks(|_, _| b"{}".to_vec());
    let malformed =
        value(bridge.read_with_callbacks(&mut world.host(), request.to_string().as_bytes()));
    assert_eq!(code(&malformed), "read.validator_failed");
    assert_eq!(malformed["status"], 2);
    assert_eq!(malformed["recorded"], true);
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
    assert_eq!(seen, 48, "all bridge payload schemas");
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
fn read_classifies_the_original_receipt_bytes() {
    use parley_vous_core::port::Access;
    const SOURCE: &[u8] = include_bytes!("fixtures/bridge/boundary-receipt.jsonl");
    const RUN: &str = "01M8TBWYSD0000000000000000";
    for malformed in [false, true] {
        let mut world = World::new();
        let mut bytes = SOURCE.to_vec();
        if malformed {
            let at = bytes.windows(2).position(|w| w == "é".as_bytes()).unwrap();
            bytes[at] = 0xff;
        }
        let dir = "/work/.parley-vous/receipts";
        let path = format!("{dir}/{RUN}.jsonl");
        world.fs.create_dir_all(dir, Access::Default).unwrap();
        world.fs.create_new(&path, &bytes, Access::Default).unwrap();
        let bytes_out = Bridge::read(
            &mut world.host(),
            include_bytes!("fixtures/bridge/boundary-query.json"),
        );
        let fixture = if malformed {
            "read-malformed.json"
        } else {
            "read-valid.json"
        };
        bridge_world::assert_read_response(fixture, &bytes_out);
        let answer = value(bytes_out);
        assert_eq!(code(&answer), "read.recorded");
        assert_eq!(answer["status"], json!(0));
        assert_eq!(answer["recorded"], json!(true));
        let sample_run = answer["answer"]["runs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["run"] == RUN)
            .unwrap();
        assert_eq!(sample_run["argv"], json!(["sample", "東京🚀"]));
        let events: Vec<_> = answer["answer"]["records"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["run"] == RUN)
            .map(|r| r["event"].as_str().unwrap())
            .collect();
        assert!(events.contains(&"receipt.head"), "{answer}");
        assert!(events.contains(&"end"));
        assert_eq!(events.contains(&"result"), !malformed);
        assert_eq!(world.fs.read(&path).unwrap(), bytes);
    }
}

#[test]
fn transcript_keeps_omission_distinct_from_explicit_null() {
    let transcript = run_transcript();
    let [invalid, started, omitted, explicit, ended] =
        transcript.results.last_chunk::<5>().unwrap();
    assert_eq!(
        invalid,
        r#"{"outcome":{"code":"bridge.payload_invalid","pointers":["/session"]}}"#
    );
    let started: Value = serde_json::from_str(started).unwrap();
    assert_eq!(code(&started), "run.started");
    assert!(started["line"].get("session").is_none());
    let path = started["line"]["paths"]["receipt"].as_str().unwrap();
    let receipt = transcript.world.fs.read(path).unwrap();
    let head =
        serde_json::from_slice::<Value>(receipt.split(|b| *b == b'\n').next().unwrap()).unwrap();
    assert_eq!(head["argv"], json!(["count", "count", "--", "café🚀"]));

    let omitted: Value = serde_json::from_str(omitted).unwrap();
    let explicit: Value = serde_json::from_str(explicit).unwrap();
    assert_eq!(code(&omitted), "write.written");
    assert_eq!(code(&explicit), "write.written");
    assert!(omitted["line"].get("note").is_none());
    assert_eq!(explicit["line"].get("note"), Some(&Value::Null));
    let ended: Value = serde_json::from_str(ended).unwrap();
    assert_eq!(ended["status"], 0);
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

struct NoFs<'a>(&'a core::cell::Cell<usize>);
macro_rules! forbid_fs {
    ($self:expr) => {{
        $self.0.set($self.0.get() + 1);
        panic!("fs called before authority check");
    }};
}
impl parley_vous_core::port::Filesystem for NoFs<'_> {
    fn read(&self, _: &str) -> Result<Vec<u8>, parley_vous_core::port::FsError> {
        forbid_fs!(self)
    }
    fn read_at(
        &self,
        _: &str,
        _: parley_vous_core::port::ByteWindow,
    ) -> Result<Vec<u8>, parley_vous_core::port::FsError> {
        forbid_fs!(self)
    }
    fn metadata(
        &self,
        _: &str,
    ) -> Result<parley_vous_core::port::Metadata, parley_vous_core::port::FsError> {
        forbid_fs!(self)
    }
    fn list_dir(&self, _: &str) -> Result<Vec<String>, parley_vous_core::port::FsError> {
        forbid_fs!(self)
    }
    fn canonicalize(&self, _: &str) -> Result<String, parley_vous_core::port::FsError> {
        forbid_fs!(self)
    }
    fn create_dir_all(
        &mut self,
        _: &str,
        _: parley_vous_core::port::Access,
    ) -> Result<(), parley_vous_core::port::FsError> {
        forbid_fs!(self)
    }
    fn create_new(
        &mut self,
        _: &str,
        _: &[u8],
        _: parley_vous_core::port::Access,
    ) -> Result<(), parley_vous_core::port::FsError> {
        forbid_fs!(self)
    }
    fn creates_anchored(&self) -> bool {
        false
    }
    fn append(
        &mut self,
        _: &str,
        _: &[u8],
        _: parley_vous_core::port::IfAbsent,
    ) -> Result<(), parley_vous_core::port::FsError> {
        forbid_fs!(self)
    }
    fn hard_link(&mut self, _: &str, _: &str) -> Result<(), parley_vous_core::port::FsError> {
        forbid_fs!(self)
    }
    fn remove_file(&mut self, _: &str) -> Result<(), parley_vous_core::port::FsError> {
        forbid_fs!(self)
    }
    fn remove_dir_all(&mut self, _: &str) -> Result<(), parley_vous_core::port::FsError> {
        forbid_fs!(self)
    }
}

#[test]
fn a_read_without_authority_or_with_unestablished_host_refuses_without_fs_or_output() {
    let query = json!({
        "event": "query",
        "asker": { "tool": "agent" },
        "view": "what-ran",
        "window": { "axis": "writer_t", "from": 0, "to": 9_007_199_254_740_991_i64 },
        "_schema": { "id": "parley-vous.query", "version": "2.0.0" }
    });
    let cases = [
        ("omitted authority", None, "authority.policy_required"),
        (
            "explicit selection none",
            Some(json!({
                "selection": { "kind": "none" },
                "host": { "kind": "established", "allowBuiltinDiscovery": true },
                "sources": { "builtinDiscovery": true }
            })),
            "authority.policy_required",
        ),
        (
            "unestablished host context",
            Some(json!({
                "selection": { "kind": "named", "id": "local-user", "version": "1.0.0" },
                "host": { "kind": "not_established", "reason": "config_absent" },
                "sources": { "builtinDiscovery": true }
            })),
            "authority.policy_not_applicable",
        ),
        (
            "unsupported policy",
            Some(json!({
                "selection": { "kind": "named", "id": "other-policy", "version": "1.0.0" },
                "host": { "kind": "established", "allowBuiltinDiscovery": true },
                "sources": { "builtinDiscovery": true }
            })),
            "authority.policy_unsupported",
        ),
    ];

    for (label, authority, expected_code) in cases {
        let mut request = json!({ "query": query });
        if let Some(auth) = authority {
            request["authority"] = auth;
        }
        let mut world = World::new();
        let calls = core::cell::Cell::new(0);
        let mut fs = NoFs(&calls);
        let mut host = parley_vous_core::bridge::Host {
            fs: &mut fs,
            env: &world.env,
            clock: &mut world.clock,
            randomness: &mut world.randomness,
            streams: &mut world.streams,
        };
        let answer = value(Bridge::read(
            &mut host,
            &serde_json::to_vec(&request).unwrap(),
        ));
        assert_eq!(code(&answer), expected_code, "{label}: {answer}");
        assert_eq!(answer.get("answer"), None, "{label}: {answer}");
        assert_structured_authority_refusal(&answer, expected_code, label);
        assert_eq!(calls.get(), 0, "{label}: expected zero fs calls");

        let mut open_request = request.clone();
        open_request["query"]["records"] = json!([{"run": "01JTEST", "seq": 1}]);
        let open_answer = value(Bridge::read(
            &mut host,
            &serde_json::to_vec(&open_request).unwrap(),
        ));
        assert_eq!(code(&open_answer), expected_code, "{label}: {open_answer}");
        assert_structured_authority_refusal(&open_answer, expected_code, label);
        assert_eq!(calls.get(), 0, "{label}: expected zero fs calls on open");
        assert_eq!(world.stdout(), "", "{label}: expected empty stdout");
        assert_eq!(world.stderr(), "", "{label}: expected empty stderr");

        let mut load_request = json!({});
        if let Some(auth) = request.get("authority") {
            load_request["authority"] = auth.clone();
        }
        let load_answer = value(Bridge::new().load_receipts(
            &fs,
            &world.env,
            &serde_json::to_vec(&load_request).unwrap(),
        ));
        assert_eq!(code(&load_answer), expected_code, "{label}: {load_answer}");
        assert_eq!(load_answer.get("load"), None, "{label}: {load_answer}");
        assert_structured_authority_refusal(&load_answer, expected_code, label);
        assert_eq!(calls.get(), 0, "{label}: expected zero fs calls on load");
    }
}

fn assert_structured_authority_refusal(answer: &Value, expected_code: &str, label: &str) {
    assert_eq!(
        answer["outcome"]["pointers"],
        json!(["/authority"]),
        "{label}: {answer}"
    );
    let refusals = answer["refusals"]
        .as_array()
        .expect("authority refusal carries structured refusals");
    assert_eq!(refusals.len(), 1, "{label}: {answer}");
    assert_eq!(refusals[0]["code"], expected_code, "{label}: {answer}");
    assert_eq!(refusals[0]["field"], "authority", "{label}: {answer}");
    assert!(
        refusals[0]["problem"]
            .as_str()
            .is_some_and(|s| !s.is_empty()),
        "{label}: {answer}"
    );
    assert!(
        refusals[0]["remedy"]
            .as_str()
            .is_some_and(|s| !s.is_empty()),
        "{label}: {answer}"
    );
}

#[test]
fn load_receipts_resolves_relative_file_before_admission() {
    use parley_vous_core::port::Access;
    let mut world = World::new();
    world
        .fs
        .create_dir_all("/work/receipts", Access::Default)
        .unwrap();
    let file_abs = "/work/receipts/run.jsonl";
    let receipt_line = r#"{"event":"receipt.head","t":1,"seq":1,"run":"01JTEST","tool":"t","v":"1.0.0","argv":[],"resolved":{},"inputs":[],"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"},"producer":{"tool":"t","v":"1.0.0","hostname":"h"}}"#;
    world
        .fs
        .create_new(
            file_abs,
            format!("{receipt_line}\n").as_bytes(),
            Access::Default,
        )
        .unwrap();
    let request = json!({
        "file": "receipts/run.jsonl",
        "authority": {
            "selection": { "kind": "named", "id": "local-user", "version": "1.0.0" },
            "host": {
                "kind": "established",
                "sources": ["/work/receipts"],
                "allowBuiltinDiscovery": false
            },
            "sources": {
                "explicitSources": ["/work/receipts"],
                "builtinDiscovery": false
            }
        }
    });
    let answer = value(Bridge::new().load_receipts(
        &world.fs,
        &world.env,
        &serde_json::to_vec(&request).unwrap(),
    ));
    assert_eq!(code(&answer), "read.loaded", "{answer}");

    let mut outside_request = request;
    outside_request["file"] = json!("/elsewhere/run.jsonl");
    let refused = value(Bridge::new().load_receipts(
        &world.fs,
        &world.env,
        &serde_json::to_vec(&outside_request).unwrap(),
    ));
    assert_eq!(
        code(&refused),
        "authority.policy_not_applicable",
        "{refused}"
    );
    assert_structured_authority_refusal(
        &refused,
        "authority.policy_not_applicable",
        "outside file",
    );
}

#[test]
fn read_preserves_explicit_sources_when_builtin_discovery_enabled() {
    use parley_vous_core::port::Access;
    let mut world = World::new();
    let explicit_dir = "/external/receipts";
    world
        .fs
        .create_dir_all(explicit_dir, Access::Default)
        .unwrap();
    let file_abs = "/external/receipts/run.jsonl";
    let receipt_line = r#"{"event":"receipt.head","t":1,"seq":1,"run":"01JEXT","tool":"ext","v":"1.0.0","argv":[],"resolved":{},"inputs":[],"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"},"producer":{"tool":"ext","v":"1.0.0","hostname":"h"}}"#;
    world
        .fs
        .create_new(
            file_abs,
            format!("{receipt_line}\n").as_bytes(),
            Access::Default,
        )
        .unwrap();
    let request = json!({
        "authority": {
            "selection": { "kind": "named", "id": "local-user", "version": "1.0.0" },
            "host": {
                "kind": "established",
                "sources": [explicit_dir],
                "allowBuiltinDiscovery": true
            },
            "sources": {
                "explicitSources": [explicit_dir],
                "builtinDiscovery": true
            }
        }
    });
    let answer = value(Bridge::new().load_receipts(
        &world.fs,
        &world.env,
        &serde_json::to_vec(&request).unwrap(),
    ));
    assert_eq!(code(&answer), "read.loaded", "{answer}");
    let serialized = serde_json::to_string(&answer).unwrap();
    assert!(
        serialized.contains("01JEXT"),
        "expected explicit source receipt in load: {serialized}"
    );
}

#[test]
fn direct_bootstrap_with_inv_emits_inv_derivation_in_canonical_order_and_matches_receipt_inputs() {
    // Oracle: RFC 0001 Table 5 (`parley-vous.run.bootstrap` carries `inv_derivation: "core/1"`
    // whenever `inv` is present, in canonical key order, passing `Validator::shipped()` and
    // agreeing with `receipt.inputs` in the same direct run).
    use parley_vous_core::digest::sha256_hex;
    use parley_vous_core::messages::InputDescriptor;
    use parley_vous_core::port::Access;
    use parley_vous_core::read::{SchemaRef as ReadSchemaRef, Validation, Validator};
    use parley_vous_core::write::{INV_DERIVATION, Question, SecretSet};

    let mut w = World::new();
    let input_bytes = b"hello direct bootstrap\n";
    w.fs.create_new("/work/data.txt", input_bytes, Access::Default)
        .unwrap();
    let receipt_path = "/work/receipt.jsonl";
    w.fs.create_new(receipt_path, b"", Access::OwnerOnly)
        .unwrap();

    let resolved = json!({"command": "count", "file": "data.txt"})
        .as_object()
        .unwrap()
        .clone();
    let expected_inv = Question {
        tool: "count",
        version: "0.1.0",
        command: "count",
        resolved: &resolved,
    }
    .inv(
        &SecretSet::none(),
        &[InputDescriptor {
            path: "data.txt".to_owned(),
            role: Some("file".to_owned()),
            sha256: Some(sha256_hex(input_bytes)),
            error: None,
            from: None,
            origin: None,
            extra: serde_json::Map::new(),
        }],
    )
    .unwrap()
    .expect("bound input produces inv");

    let mut b = Bridge::new();
    let direct_req = json!({
        "tool": "count",
        "version": "0.1.0",
        "runId": "01M81NYC9E28S33150VJB8ZP7E",
        "session": "ses-direct",
        "dryRun": true,
        "cwd": "/work",
        "receiptPath": receipt_path,
        "receiptDir": "/work",
        "command": "count",
        "resolvedJson": "{\"command\":\"count\",\"file\":\"data.txt\"}",
        "inputs": [{"path": "data.txt", "role": "file"}],
        "secretValues": [],
        "headRedacted": false,
        "schemas": []
    });
    let begun = value(b.direct_run(&mut w.host(), &serde_json::to_vec(&direct_req).unwrap()));
    assert_eq!(code(&begun), "run.started", "{begun}");
    let run = u32::try_from(begun["run"].as_u64().unwrap()).unwrap();

    let boot = value(b.writer_operation(
        &mut w.host(),
        run,
        &serde_json::to_vec(&json!({"operation": "bootstrap", "inv": expected_inv})).unwrap(),
    ));
    assert_eq!(code(&boot), "write.written", "{boot}");

    let head = value(
        b.writer_operation(
            &mut w.host(),
            run,
            &serde_json::to_vec(&json!({
                "operation": "head",
                "record": {
                    "event": "receipt.head",
                    "tool": "count",
                    "v": "0.1.0",
                    "inv": expected_inv,
                    "inv_derivation": INV_DERIVATION,
                    "session": "ses-direct",
                    "argv": ["count", "data.txt"],
                    "resolved": {"command": "count", "file": "data.txt"},
                    "inputs": [{"path": "data.txt", "role": "file"}],
                    "effects": {
                        "reads": ["<cwd>/**"],
                        "writes": [],
                        "network": false,
                        "idempotent": true
                    },
                    "dry_run": true,
                    "_schema": {"id": "parley-vous.receipt.head", "version": "1.0.0"}
                }
            }))
            .unwrap(),
        ),
    );
    assert_eq!(code(&head), "write.written", "{head}");

    let read_in = value(b.input(
        &mut w.host(),
        run,
        &serde_json::to_vec(&json!({"action": "read", "path": "data.txt"})).unwrap(),
    ));
    assert_eq!(code(&read_in), "input.read", "{read_in}");

    let finalised = value(b.input(
        &mut w.host(),
        run,
        &serde_json::to_vec(&json!({"action": "finalise"})).unwrap(),
    ));
    assert_eq!(code(&finalised), "input.finalised", "{finalised}");

    let ended = value(b.end(&mut w.host(), run, 0));
    assert_eq!(code(&ended), "run.ended", "{ended}");

    let stdout = w.stdout();
    let bootstrap_raw = stdout.lines().next().expect("bootstrap line on stdout");
    let bootstrap: Value = serde_json::from_str(bootstrap_raw).unwrap();
    assert_eq!(bootstrap["event"], "run");
    assert_eq!(bootstrap["inv"].as_str(), Some(expected_inv.as_str()));
    assert_eq!(bootstrap["inv_derivation"].as_str(), Some(INV_DERIVATION));

    let top_level_keys: Vec<&str> = bootstrap
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        top_level_keys,
        [
            "event",
            "t",
            "seq",
            "run",
            "producer",
            "tool",
            "v",
            "inv",
            "inv_derivation",
            "session",
            "paths",
            "dry_run",
            "_schema",
        ],
        "bootstrap top-level keys out of canonical order: {bootstrap_raw}"
    );

    let validator = Validator::shipped();
    assert_eq!(
        validator.validate(&bootstrap),
        Validation::Validated {
            schema: ReadSchemaRef {
                id: "parley-vous.run.bootstrap".to_owned(),
                version: "1.0.0".to_owned(),
            },
        }
    );

    let receipt_text = String::from_utf8(w.fs.read(receipt_path).unwrap()).unwrap();
    let receipt_inputs = receipt_text
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .find(|line| line["event"] == "receipt.inputs")
        .expect("receipt.inputs emitted in direct run");
    assert_eq!(
        validator.validate(&receipt_inputs),
        Validation::Validated {
            schema: ReadSchemaRef {
                id: "parley-vous.receipt.inputs".to_owned(),
                version: "1.0.0".to_owned(),
            },
        }
    );
    assert_eq!(bootstrap["inv"], receipt_inputs["inv"]);
    assert_eq!(
        bootstrap["inv_derivation"],
        receipt_inputs["inv_derivation"]
    );
}

#[test]
fn direct_bootstrap_without_inv_omits_inv_and_inv_derivation_and_validates() {
    // Oracle: RFC 0001 Table 5: omitting `inv` omits both `inv` and `inv_derivation` and passes
    // `Validator::shipped()`.
    use parley_vous_core::port::Access;
    use parley_vous_core::read::{SchemaRef as ReadSchemaRef, Validation, Validator};

    let mut w = World::new();
    let receipt_path = "/work/receipt.jsonl";
    w.fs.create_new(receipt_path, b"", Access::OwnerOnly)
        .unwrap();

    let mut b = Bridge::new();
    let direct_req = json!({
        "tool": "count",
        "version": "0.1.0",
        "runId": "01M81NYC9E28S33150VJB8ZP7F",
        "session": "ses-direct",
        "dryRun": false,
        "cwd": "/work",
        "receiptPath": receipt_path,
        "receiptDir": "/work",
        "command": "count",
        "resolvedJson": "{\"command\":\"count\"}",
        "inputs": [],
        "secretValues": [],
        "headRedacted": false,
        "schemas": []
    });
    let begun = value(b.direct_run(&mut w.host(), &serde_json::to_vec(&direct_req).unwrap()));
    assert_eq!(code(&begun), "run.started", "{begun}");
    let run = u32::try_from(begun["run"].as_u64().unwrap()).unwrap();

    let boot = value(b.writer_operation(
        &mut w.host(),
        run,
        &serde_json::to_vec(&json!({"operation": "bootstrap"})).unwrap(),
    ));
    assert_eq!(code(&boot), "write.written", "{boot}");

    let stdout = w.stdout();
    let bootstrap_raw = stdout.lines().next().expect("bootstrap line on stdout");
    let bootstrap: Value = serde_json::from_str(bootstrap_raw).unwrap();
    assert_eq!(bootstrap["event"], "run");
    assert!(bootstrap.get("inv").is_none(), "{bootstrap_raw}");
    assert!(bootstrap.get("inv_derivation").is_none(), "{bootstrap_raw}");
    assert_eq!(
        Validator::shipped().validate(&bootstrap),
        Validation::Validated {
            schema: ReadSchemaRef {
                id: "parley-vous.run.bootstrap".to_owned(),
                version: "1.0.0".to_owned(),
            },
        }
    );
}

#[test]
fn a_read_accepts_schema_valid_query_200_with_asker_on_behalf_of_and_matching_authority() {
    use parley_vous_core::read::{Validation, Validator};

    let mut world = World::new();
    let request = json!({
        "query": {
            "event": "query",
            "asker": {
                "tool": "agent",
                "task": "flyingrobots/parley-vous#814",
                "on_behalf_of": "alice"
            },
            "authority": {
                "source": "named",
                "policy": { "id": "local-user", "version": "1.0.0" }
            },
            "view": "what-ran",
            "window": {
                "axis": "writer_t",
                "from": 0,
                "to": 9_007_199_254_740_991_i64
            },
            "_schema": { "id": "parley-vous.query", "version": "2.0.0" }
        },
        "authority": {
            "selection": { "kind": "named", "id": "local-user", "version": "1.0.0" },
            "host": { "kind": "established", "allowBuiltinDiscovery": true },
            "sources": { "builtinDiscovery": true }
        }
    });
    let answer = value(Bridge::read(
        &mut world.host(),
        &serde_json::to_vec(&request).unwrap(),
    ));
    assert_eq!(code(&answer), "read.recorded", "{answer}");

    let stdout = world.stdout();
    let lines: Vec<Value> = stdout
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .collect();
    let query_line = lines.iter().find(|l| l["event"] == "query").unwrap();
    let lens_line = lines.iter().find(|l| l["event"] == "lens").unwrap();

    assert_eq!(query_line["asker"]["on_behalf_of"], "alice");
    assert_eq!(
        query_line["authority"],
        json!({"source": "named", "policy": {"id": "local-user", "version": "1.0.0"}})
    );
    assert_eq!(query_line["window"]["axis"], "writer_t");
    assert!(
        matches!(
            Validator::shipped().validate(query_line),
            Validation::Validated { .. }
        ),
        "emitted query must validate against parley-vous.query@2.0.0: {query_line}"
    );

    assert_eq!(lens_line["asker"]["on_behalf_of"], "alice");
    assert_eq!(
        lens_line["authority"]["policy"],
        json!({"id": "local-user", "version": "1.0.0"})
    );
    assert!(
        lens_line["authority"].get("on_behalf_of").is_none(),
        "asker.on_behalf_of must never be copied into authority: {lens_line}"
    );
    assert!(
        matches!(
            Validator::shipped().validate(lens_line),
            Validation::Validated { .. }
        ),
        "emitted lens must validate against parley-vous.lens@2.0.0: {lens_line}"
    );
}

#[test]
fn a_read_refuses_empty_or_non_string_asker_on_behalf_of() {
    let mut base: Value = serde_json::from_str(QUERY).unwrap();

    // Empty string violates minLength: 1 on parley-vous.query@2.0.0.
    let mut empty_req = base.clone();
    empty_req["query"]["asker"]["on_behalf_of"] = json!("");
    let mut world = World::new();
    let empty_ans = value(Bridge::read(
        &mut world.host(),
        &serde_json::to_vec(&empty_req).unwrap(),
    ));
    assert_eq!(
        (code(&empty_ans), pointers(&empty_ans)),
        ("query.asker_invalid", vec!["/query/asker"]),
        "{empty_ans}"
    );
    assert_eq!(world.stdout(), "");

    for bad in [json!(123), json!(null), json!(true), json!([])] {
        base["query"]["asker"]["on_behalf_of"] = bad.clone();
        let mut world = World::new();
        let ans = value(Bridge::read(
            &mut world.host(),
            &serde_json::to_vec(&base).unwrap(),
        ));
        assert_eq!(
            (code(&ans), pointers(&ans)),
            ("bridge.payload_invalid", vec!["/query/asker/on_behalf_of"]),
            "bad={bad}: {ans}"
        );
        assert_eq!(world.stdout(), "");
    }
}

#[test]
fn a_read_refuses_unsupported_or_non_string_window_axis_without_coercing() {
    let cases = [
        (
            "unsupported string with bounds",
            json!({"axis": "bogus", "from": 0, "to": 10}),
        ),
        (
            "unsupported string without bounds",
            json!({"axis": "bogus"}),
        ),
        (
            "empty string axis",
            json!({"axis": "", "from": 0, "to": 10}),
        ),
        ("integer axis", json!({"axis": 123, "from": 0, "to": 10})),
        ("null axis", json!({"axis": null, "from": 0, "to": 10})),
        ("boolean axis", json!({"axis": true, "from": 0, "to": 10})),
        (
            "array axis",
            json!({"axis": ["writer_t"], "from": 0, "to": 10}),
        ),
        ("object axis", json!({"axis": {}, "from": 0, "to": 10})),
    ];

    for (label, window) in cases {
        let mut req: Value = serde_json::from_str(QUERY).unwrap();
        req["query"]["window"] = window.clone();
        let mut world = World::new();
        let ans = value(Bridge::read(
            &mut world.host(),
            &serde_json::to_vec(&req).unwrap(),
        ));
        assert_eq!(
            (code(&ans), pointers(&ans)),
            ("query.window_invalid", vec!["/query/window"]),
            "{label}: {ans}"
        );
        let refusals = ans["refusals"].as_array().expect("structured refusals");
        assert_eq!(refusals.len(), 1, "{label}: {ans}");
        assert_eq!(refusals[0]["code"], "query.window_invalid", "{label}");
        assert_eq!(refusals[0]["field"], "window", "{label}");
        assert_eq!(world.stdout(), "", "{label}: must write nothing");

        let plan_req = json!({
            "request": {
                "asker": {"tool": "agent"},
                "view": "what-ran",
                "window": window
            }
        });
        let plan_ans = value(Bridge::plan_query(&serde_json::to_vec(&plan_req).unwrap()));
        assert_eq!(code(&plan_ans), "query.refused", "{label}: {plan_ans}");
        assert_eq!(
            plan_ans["refusals"][0]["code"], "query.window_invalid",
            "{label}: {plan_ans}"
        );
    }
}

fn query_with_authority(query_authority: &Value) -> Value {
    json!({
        "event": "query",
        "asker": { "tool": "agent" },
        "authority": query_authority,
        "view": "what-ran",
        "window": { "axis": "writer_t", "from": 0, "to": 9_007_199_254_740_991_i64 },
        "_schema": { "id": "parley-vous.query", "version": "2.0.0" }
    })
}

fn established_local_authority() -> Value {
    json!({
        "selection": { "kind": "named", "id": "local-user", "version": "1.0.0" },
        "host": { "kind": "established", "allowBuiltinDiscovery": true },
        "sources": { "builtinDiscovery": true }
    })
}

fn read_without_fs(request: &Value) -> Value {
    let mut world = World::new();
    let calls = core::cell::Cell::new(0);
    let mut fs = NoFs(&calls);
    let mut host = parley_vous_core::bridge::Host {
        fs: &mut fs,
        env: &world.env,
        clock: &mut world.clock,
        randomness: &mut world.randomness,
        streams: &mut world.streams,
    };
    let ans = value(Bridge::read(
        &mut host,
        &serde_json::to_vec(request).unwrap(),
    ));
    assert_eq!(calls.get(), 0, "expected zero fs calls: {ans}");
    assert_eq!(world.stdout(), "", "expected empty stdout: {ans}");
    assert_eq!(world.stderr(), "", "expected empty stderr: {ans}");
    ans
}

#[test]
fn query_authority_cannot_override_missing_or_unestablished_read_request_authority() {
    let named_local = json!({
        "source": "named",
        "policy": { "id": "local-user", "version": "1.0.0" }
    });
    let override_cases = [
        (
            "omitted ReadRequest.authority",
            None,
            "authority.policy_required",
        ),
        (
            "ReadRequest.authority selection none",
            Some(json!({
                "selection": { "kind": "none" },
                "host": { "kind": "established", "allowBuiltinDiscovery": true },
                "sources": { "builtinDiscovery": true }
            })),
            "authority.policy_required",
        ),
        (
            "ReadRequest.authority host not_established",
            Some(json!({
                "selection": { "kind": "named", "id": "local-user", "version": "1.0.0" },
                "host": { "kind": "not_established", "reason": "config_absent" },
                "sources": { "builtinDiscovery": true }
            })),
            "authority.policy_not_applicable",
        ),
    ];
    for (label, top_auth, expected_code) in override_cases {
        for is_open in [false, true] {
            let mut req = json!({ "query": query_with_authority(&named_local) });
            if is_open {
                req["query"]["records"] = json!([{"run": "01JTEST", "seq": 1}]);
            }
            if let Some(auth) = &top_auth {
                req["authority"] = auth.clone();
            }
            let ans = read_without_fs(&req);
            assert_eq!(code(&ans), expected_code, "{label} (open={is_open}): {ans}");
            assert_structured_authority_refusal(&ans, expected_code, label);
        }
    }
}

#[test]
fn query_authority_contradicting_read_request_authority_is_refused_without_fs() {
    let mismatch_cases = [
        ("query.authority source none", json!({"source": "none"})),
        (
            "query.authority different policy",
            json!({"source": "named", "policy": {"id": "other", "version": "1.0.0"}}),
        ),
        (
            "query.authority unknown source",
            json!({"source": "configured"}),
        ),
    ];
    for (label, query_auth) in mismatch_cases {
        for is_open in [false, true] {
            let mut req = json!({
                "query": query_with_authority(&query_auth),
                "authority": established_local_authority()
            });
            if is_open {
                req["query"]["records"] = json!([{"run": "01JTEST", "seq": 1}]);
            }
            let ans = read_without_fs(&req);
            assert_eq!(
                (code(&ans), pointers(&ans)),
                ("bridge.payload_invalid", vec!["/query/authority"]),
                "{label} (open={is_open}): {ans}"
            );
        }
    }
}

#[test]
fn malformed_query_authority_is_refused_with_payload_invalid_without_fs() {
    let malformed_cases = [
        ("non-object", json!("named"), "/query/authority"),
        ("missing source", json!({}), "/query/authority/source"),
        (
            "empty source",
            json!({"source": ""}),
            "/query/authority/source",
        ),
        (
            "named without policy",
            json!({"source": "named"}),
            "/query/authority/policy",
        ),
        (
            "none with policy",
            json!({"source": "none", "policy": {"id": "local-user", "version": "1.0.0"}}),
            "/query/authority/policy",
        ),
        (
            "policy missing version",
            json!({"source": "named", "policy": {"id": "local-user"}}),
            "/query/authority/policy/version",
        ),
    ];
    for (label, bad_auth, expected_ptr) in malformed_cases {
        let req = json!({
            "query": query_with_authority(&bad_auth),
            "authority": established_local_authority()
        });
        let ans = read_without_fs(&req);
        assert_eq!(
            (code(&ans), pointers(&ans)),
            ("bridge.payload_invalid", vec![expected_ptr]),
            "{label}: {ans}"
        );
    }
}

#[path = "bridge_api/drilldown.rs"]
mod drilldown;

#[path = "bridge_api/receipt_extra.rs"]
mod receipt_extra;

#[path = "bridge_api/start_inputs.rs"]
mod start_inputs;

#[path = "bridge_api/history.rs"]
mod history;

#[path = "bridge_api/callbacks.rs"]
mod callbacks;
