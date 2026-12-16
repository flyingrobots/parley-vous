//! Protocol-owned booleans and declared secrets (spec §5.3; flyingrobots/parley-vous#387, owner's
//! ruling of 2026-12-05). Oracle: the ruling's table, row by row. A declared secret whose whole
//! value is `true` (or `false`) does not touch the two effects flags at their exact protocol
//! positions, on the receipt head and on the discovery `command` line; the same spelling anywhere
//! a tool chose the value is replaced under the existing rules, whatever the member is called. A
//! secret that short gets one `secret.short` warning, which says nothing of which secret or what
//! value, and is not written at all when writing it would replace text in it.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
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
    Bookkeeping, CommandSpec, DeclaredSecrets, Discovery, Effects, HeadInput, LineWriter, Record,
    Route, Run, RunId, Scrub, SecretSet, StartConfig, ToolSpec, build_head, check_line,
    collect_secret_values, discovery_records,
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

/// The effects of a command that uses the network and is idempotent: both flags `true`.
fn effects_both_true() -> HeadEffects {
    HeadEffects {
        reads: Some(vec!["<cwd>/**".into()]),
        writes: Some(vec![]),
        network: Some(true),
        idempotent: Some(true),
        extra: Map::new(),
    }
}

/// A run started with one declared secret per value (`SECRET_0`, ...), its head written from
/// `resolved` and `effects`.
fn started(
    w: &mut World,
    secrets: &[&str],
    resolved: &Map<String, Value>,
    effects: HeadEffects,
) -> Run {
    let cfg = StartConfig {
        tool: "count",
        version: "0.1.0",
        session: None,
        inv: None,
        dry_run: false,
        secrets: SecretSet::new(secrets.iter().copied()),
        early_failure: None,
    };
    let reserved = parley_vous_core::write::reserve_run(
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
            resolved,
            inputs: &[],
            effects,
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

fn emit(w: &mut World, run: &mut Run, text: &str) {
    run.emit(
        &mut w.fs,
        &mut w.clock,
        &mut w.streams,
        Route::Stdout,
        &Record::parse(text).unwrap(),
        &Scrub::Tool,
    )
    .unwrap();
}

fn end(w: &mut World, run: &mut Run) -> u8 {
    run.end(&mut w.fs, &mut w.clock, &mut w.streams, 0)
        .unwrap()
        .status
}

/// The receipt's lines, each checked by the writer's own line check first.
fn receipt(w: &World, run: &Run) -> Vec<Value> {
    let text = String::from_utf8(w.fs.read(&run.started().place.path).unwrap()).unwrap();
    text.lines()
        .map(|l| {
            assert_eq!(check_line(l), Ok(()), "{l}");
            serde_json::from_str(l).unwrap()
        })
        .collect()
}

fn events(v: &[Value]) -> Vec<&str> {
    v.iter().map(|l| l["event"].as_str().unwrap()).collect()
}

/// The `(in, at)` of every `redaction` event in the receipt.
fn redactions(r: &[Value]) -> Vec<(i64, String)> {
    r.iter()
        .filter(|l| l["event"] == "redaction")
        .map(|l| (l["in"].as_i64().unwrap(), l["at"].as_str().unwrap().into()))
        .collect()
}

fn warnings<'a>(r: &'a [Value], code: &str) -> Vec<&'a Value> {
    r.iter()
        .filter(|l| l["event"] == "warning" && l["code"] == code)
        .collect()
}

// --- the ruling's table: `effects.network` and `effects.idempotent`, preserved ---

#[test]
fn the_heads_network_flag_stays_true_when_a_secret_is_true() {
    let mut w = world();
    let mut run = started(&mut w, &["true"], &Map::new(), effects_both_true());
    assert_eq!(
        end(&mut w, &mut run),
        0,
        "the head is written, not withheld"
    );
    let r = receipt(&w, &run);
    assert_eq!(r[0]["event"], "receipt.head");
    assert_eq!(r[0]["effects"]["network"], json!(true));
    assert!(
        !redactions(&r)
            .iter()
            .any(|(_, at)| at == "/effects/network"),
        "{r:?}"
    );
}

#[test]
fn the_heads_idempotent_flag_stays_true_when_a_secret_is_true() {
    let mut w = world();
    let mut run = started(&mut w, &["true"], &Map::new(), effects_both_true());
    assert_eq!(
        end(&mut w, &mut run),
        0,
        "the head is written, not withheld"
    );
    let r = receipt(&w, &run);
    assert_eq!(r[0]["effects"]["idempotent"], json!(true));
    assert!(
        !redactions(&r)
            .iter()
            .any(|(_, at)| at == "/effects/idempotent"),
        "{r:?}"
    );
}

#[test]
fn the_heads_flags_stay_false_when_a_secret_is_false() {
    let mut w = world();
    let mut effects = effects_both_true();
    effects.network = Some(false);
    effects.idempotent = Some(false);
    let mut run = started(&mut w, &["false"], &Map::new(), effects);
    assert_eq!(end(&mut w, &mut run), 0);
    let r = receipt(&w, &run);
    assert_eq!(
        (&r[0]["effects"]["network"], &r[0]["effects"]["idempotent"]),
        (&json!(false), &json!(false))
    );
    assert_eq!(redactions(&r), vec![], "no redaction of a protocol flag");
}

fn discovery_tool(network: bool, idempotent: bool) -> ToolSpec {
    ToolSpec {
        commands: vec![(
            "sync".to_owned(),
            CommandSpec {
                intent: "Sync the mirror".to_owned(),
                effects: Effects {
                    reads: vec![],
                    writes: vec![],
                    network,
                    idempotent,
                },
                secrets: vec!["API_TOKEN".to_owned()],
                emits: vec![],
                errors: None,
            },
        )],
    }
}

/// The discovery lines for `--help sync`, written by a writer that scrubs with `secrets`, as the
/// bridge writes them: each through the writer's own line check.
fn discovery_written(secrets: &[&str], network: bool, idempotent: bool) -> Vec<Value> {
    let lines = discovery_records(
        &discovery_tool(network, idempotent),
        Discovery::Help,
        Some("sync"),
        &[Bookkeeping {
            op: "create".to_owned(),
            scope: ".parley-vous/receipts/".to_owned(),
        }],
    )
    .unwrap();
    let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
    let run = RunId::generate(&mut clock, &mut MemoryRandomness::from_seed(5));
    let mut writer = LineWriter::new(run, SecretSet::new(secrets.iter().copied()));
    let boot = Record::parse(
        r#"{"event":"run","tool":"count","v":"0.1.0","receipt":"/r","_schema":{"id":"parley-vous.run.bootstrap","version":"1.0.0"}}"#,
    )
    .unwrap();
    writer
        .line(&mut clock, &boot, &Scrub::Writer { verbatim: &[] })
        .unwrap();
    lines
        .iter()
        .map(|l| {
            let line = writer
                .line(
                    &mut clock,
                    &l.record,
                    &Scrub::Writer {
                        verbatim: l.verbatim,
                    },
                )
                .expect("the writer's line check takes the command line");
            assert!(line.redacted_at().is_empty(), "{}", line.text());
            serde_json::from_str(line.text()).unwrap()
        })
        .collect()
}

#[test]
fn the_discovery_commands_network_flag_stays_true_when_a_secret_is_true() {
    let out = discovery_written(&["true"], true, false);
    assert_eq!(out[0]["event"], "command");
    assert_eq!(out[0]["effects"]["network"], json!(true));
}

#[test]
fn the_discovery_commands_idempotent_flag_stays_true_when_a_secret_is_true() {
    let out = discovery_written(&["true"], false, true);
    assert_eq!(out[0]["event"], "command");
    assert_eq!(out[0]["effects"]["idempotent"], json!(true));
}

#[test]
fn the_discovery_commands_flags_stay_false_when_a_secret_is_false() {
    let out = discovery_written(&["false"], false, false);
    assert_eq!(
        (
            &out[0]["effects"]["network"],
            &out[0]["effects"]["idempotent"]
        ),
        (&json!(false), &json!(false))
    );
}

// --- the ruling's table: what a tool chose, scrubbed under the existing rules ---

#[test]
fn a_resolved_boolean_true_is_replaced_when_a_secret_is_true() {
    let mut w = world();
    let mut resolved = Map::new();
    resolved.insert("authenticated".into(), json!(true));
    let mut run = started(&mut w, &["true"], &resolved, effects_both_true());
    assert_eq!(end(&mut w, &mut run), 0);
    let r = receipt(&w, &run);
    assert_eq!(r[0]["resolved"]["authenticated"], "[redacted]");
    assert_eq!(r[0]["redacted"]["resolved"], json!(["/authenticated"]));
}

#[test]
fn a_results_boolean_true_is_replaced_when_a_secret_is_true() {
    let mut w = world();
    let mut run = started(&mut w, &["true"], &Map::new(), effects_both_true());
    emit(
        &mut w,
        &mut run,
        r#"{"event":"result","ok":true,"_schema":{"id":"x.result","version":"1.0.0"}}"#,
    );
    assert_eq!(end(&mut w, &mut run), 0);
    let r = receipt(&w, &run);
    let result = r.iter().find(|l| l["event"] == "result").unwrap();
    assert_eq!(result["ok"], "[redacted]");
    assert!(
        redactions(&r).contains(&(result["seq"].as_i64().unwrap(), "/ok".into())),
        "{r:?}"
    );
}

#[test]
fn a_results_string_true_is_replaced_when_a_secret_is_true() {
    let mut w = world();
    let mut run = started(&mut w, &["true"], &Map::new(), effects_both_true());
    emit(
        &mut w,
        &mut run,
        r#"{"event":"result","note":"true","_schema":{"id":"x.result","version":"1.0.0"}}"#,
    );
    assert_eq!(end(&mut w, &mut run), 0);
    let r = receipt(&w, &run);
    let result = r.iter().find(|l| l["event"] == "result").unwrap();
    assert_eq!(result["note"], "[redacted]");
    assert!(
        redactions(&r).contains(&(result["seq"].as_i64().unwrap(), "/note".into())),
        "{r:?}"
    );
}

// --- the exemption is the exact position, never the member's name ---

#[test]
fn a_results_own_effects_network_is_replaced_when_a_secret_is_true() {
    let mut w = world();
    let mut run = started(&mut w, &["true"], &Map::new(), effects_both_true());
    emit(
        &mut w,
        &mut run,
        r#"{"event":"result","effects":{"network":true,"idempotent":true},"_schema":{"id":"x.result","version":"1.0.0"}}"#,
    );
    assert_eq!(end(&mut w, &mut run), 0);
    let r = receipt(&w, &run);
    let result = r.iter().find(|l| l["event"] == "result").unwrap();
    assert_eq!(
        result["effects"],
        json!({"network": "[redacted]", "idempotent": "[redacted]"})
    );
}

#[test]
fn a_flag_named_network_that_the_tool_added_to_the_heads_effects_is_replaced() {
    let mut w = world();
    let mut effects = effects_both_true();
    effects
        .extra
        .insert("probe".into(), json!({"network": true, "idempotent": true}));
    let mut run = started(&mut w, &["true"], &Map::new(), effects);
    assert_eq!(end(&mut w, &mut run), 0);
    let r = receipt(&w, &run);
    assert_eq!(
        r[0]["effects"]["probe"],
        json!({"network": "[redacted]", "idempotent": "[redacted]"})
    );
    assert_eq!(
        (&r[0]["effects"]["network"], &r[0]["effects"]["idempotent"]),
        (&json!(true), &json!(true)),
        "the protocol's own flags beside it are kept"
    );
    let mut at: Vec<String> = redactions(&r)
        .into_iter()
        .filter(|(seq, _)| *seq == 1)
        .map(|(_, at)| at)
        .collect();
    at.sort();
    assert_eq!(
        at,
        ["/effects/probe/idempotent", "/effects/probe/network"],
        "{r:?}"
    );
}

#[test]
fn a_resolved_member_named_network_is_replaced_when_a_secret_is_true() {
    let mut w = world();
    let mut resolved = Map::new();
    resolved.insert("network".into(), json!(true));
    let mut run = started(&mut w, &["true"], &resolved, effects_both_true());
    assert_eq!(end(&mut w, &mut run), 0);
    let r = receipt(&w, &run);
    assert_eq!(r[0]["resolved"]["network"], "[redacted]");
    assert_eq!(r[0]["effects"]["network"], json!(true));
}

// --- the secret-safe warning ---

/// What the core writer says, word for word: no name, no value, no length, no `true` or `false`.
const SHORT_PROBLEM: &str = "a declared secret supplied to this run is shorter than 6 characters, so it can coincide with protocol text";
const SHORT_REMEDY: &str = "supply a longer secret";

#[test]
fn a_secret_whose_value_is_true_gets_one_short_secret_warning_after_the_head() {
    let mut w = world();
    let mut run = started(&mut w, &["true"], &Map::new(), effects_both_true());
    assert_eq!(
        end(&mut w, &mut run),
        0,
        "a warning never changes the status"
    );
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "warning", "end"], "{r:?}");
    assert_eq!(
        (&r[1]["code"], &r[1]["problem"], &r[1]["remedy"]),
        (
            &json!("secret.short"),
            &json!(SHORT_PROBLEM),
            &json!(SHORT_REMEDY)
        )
    );
    let stderr = String::from_utf8(w.streams.written(StreamName::Stderr).to_vec()).unwrap();
    assert!(stderr.contains("\"secret.short\""), "{stderr}");
}

#[test]
fn the_short_secret_warning_never_names_the_secret_or_carries_its_value() {
    let mut w = world();
    let mut run = started(&mut w, &["false"], &Map::new(), effects_both_true());
    assert_eq!(end(&mut w, &mut run), 0);
    let r = receipt(&w, &run);
    let found = warnings(&r, "secret.short");
    assert_eq!(found.len(), 1, "{r:?}");
    let text = found[0].to_string();
    assert!(
        !text.contains("false") && !text.contains("SECRET_0"),
        "{text}"
    );
    assert_eq!(redactions(&r), vec![], "the warning replaced nothing");
}

#[test]
fn a_secret_of_six_characters_gets_no_short_secret_warning() {
    let mut w = world();
    let mut run = started(&mut w, &["hunter"], &Map::new(), effects_both_true());
    assert_eq!(end(&mut w, &mut run), 0);
    let r = receipt(&w, &run);
    assert_eq!(warnings(&r, "secret.short").len(), 0, "{r:?}");
}

#[test]
fn a_short_secret_that_occurs_in_the_warnings_text_gets_no_warning_at_all() {
    // `text` is in the problem's text: written, it would be replaced there, and the known text
    // around the marker would spell the secret. Nothing is written instead.
    let mut w = world();
    let mut run = started(&mut w, &["text"], &Map::new(), effects_both_true());
    assert_eq!(end(&mut w, &mut run), 0);
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "end"], "{r:?}");
}

#[test]
fn a_short_secret_that_occurs_only_in_the_warnings_code_gets_no_warning_at_all() {
    // `t.sh` is in the code `secret.short`, which the writer's scrub leaves alone: written, the
    // warning would carry the secret verbatim, unredacted. Nothing is written instead.
    let mut w = world();
    let mut run = started(&mut w, &["t.sh"], &Map::new(), effects_both_true());
    assert_eq!(end(&mut w, &mut run), 0);
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "end"], "{r:?}");
}

#[test]
fn a_short_secret_that_occurs_in_the_warnings_event_or_schema_id_gets_no_warning_at_all() {
    // `warn` is in the event `warning` and the id `parley-vous.warning`, which the warning adds.
    let mut w = world();
    let mut run = started(&mut w, &["warn"], &Map::new(), effects_both_true());
    assert_eq!(end(&mut w, &mut run), 0);
    let r = receipt(&w, &run);
    assert_eq!(events(&r), ["receipt.head", "end"], "{r:?}");
}

#[test]
fn one_warning_for_several_short_secrets() {
    let mut w = world();
    let mut run = started(&mut w, &["true", "1234"], &Map::new(), effects_both_true());
    assert_eq!(end(&mut w, &mut run), 0);
    let r = receipt(&w, &run);
    assert_eq!(warnings(&r, "secret.short").len(), 1, "{r:?}");
}
