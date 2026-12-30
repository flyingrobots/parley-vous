//! Discovery and command selection (spec §4.1 to §4.3), through the in-memory ports. Oracle: the
//! spec and the TypeScript writer's rows PE-10a to PE-10d, PE-15c, PE-27a to PE-27d and PE-28a to
//! PE-28e (`docs/topics/parley-emit/test-plan.md`).

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

use parley_vous_core::memory::{
    MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams,
};
use parley_vous_core::port::{
    Access, Filesystem, MonotonicNanos, StreamName, UnixMillis, UnixNanos,
};
use parley_vous_core::read::{Validation, Validator};
use parley_vous_core::write::{
    Bookkeeping, CommandSpec, Discovery, DiscoveryError, Effects, EmittedType, LineWriter, Refusal,
    RunId, Scrub, SecretSet, StartConfig, StartError, StartupFailure, ToolSpec, discovery_records,
    parse_invocation, reserve_run,
};
use serde_json::{Value, json};

fn strings(args: &[&str]) -> Vec<String> {
    args.iter().map(|a| (*a).to_owned()).collect()
}

fn effects() -> Effects {
    Effects {
        reads: vec!["<cwd>/**".to_owned()],
        writes: vec![],
        network: false,
        idempotent: true,
    }
}

fn typed(id: &str, doc: bool) -> EmittedType {
    EmittedType {
        id: id.to_owned(),
        version: "1.0.0".to_owned(),
        schema: doc.then(
            || json!({"$schema": "https://json-schema.org/draft/2020-12/schema", "type": "object"}),
        ),
    }
}

fn repo(id: &str) -> EmittedType {
    EmittedType {
        id: id.to_owned(),
        version: "1.0.0".to_owned(),
        schema: None,
    }
}

fn command(intent: &str, emits: Vec<EmittedType>, errors: Option<Vec<EmittedType>>) -> CommandSpec {
    CommandSpec {
        intent: intent.to_owned(),
        effects: effects(),
        secrets: vec!["--token".to_owned(), "APP_TOKEN".to_owned()],
        emits,
        errors,
    }
}

/// `plan` declares no errors; `edit` names its own and the writer's two.
fn tool() -> ToolSpec {
    ToolSpec {
        commands: vec![
            (
                "plan".to_owned(),
                command("Plan the change", vec![typed("count.plan", true)], None),
            ),
            (
                "edit".to_owned(),
                command(
                    "Edit the files",
                    vec![typed("count.edit", true)],
                    Some(vec![
                        typed("count.error", true),
                        repo("parley-vous.error"),
                        repo("parley-vous.startup.failed"),
                    ]),
                ),
            ),
        ],
    }
}

fn bookkeeping() -> Vec<Bookkeeping> {
    vec![
        Bookkeeping {
            op: "create".to_owned(),
            scope: ".parley-vous/receipts/".to_owned(),
        },
        Bookkeeping {
            op: "delete".to_owned(),
            scope: ".parley-vous/receipts/".to_owned(),
        },
    ]
}

/// The lines a discovery run writes after its bootstrap line, as parsed JSON.
fn written(secrets: &[&str], lines: &[parley_vous_core::write::DiscoveryLine]) -> Vec<Value> {
    let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
    let run = RunId::generate(&mut clock, &mut MemoryRandomness::from_seed(5));
    let mut w = LineWriter::new(run, SecretSet::new(secrets.iter().copied()));
    // The bootstrap line takes seq 0.
    let boot = parley_vous_core::write::Record::parse(
        r#"{"event":"run","tool":"count","v":"0.1.0","receipt":"/r","_schema":{"id":"parley-vous.run.bootstrap","version":"1.0.0"}}"#,
    )
    .unwrap();
    w.line(&mut clock, &boot, &Scrub::Writer { verbatim: &[] })
        .unwrap();
    lines
        .iter()
        .map(|l| {
            let line = w
                .line(
                    &mut clock,
                    &l.record,
                    &Scrub::Writer {
                        verbatim: l.verbatim,
                    },
                )
                .unwrap();
            serde_json::from_str(line.text()).unwrap()
        })
        .collect()
}

fn events(lines: &[Value]) -> Vec<&str> {
    lines.iter().map(|l| l["event"].as_str().unwrap()).collect()
}

fn ids(lines: &[Value]) -> Vec<String> {
    lines
        .iter()
        .filter(|l| l["event"] == "schema")
        .map(|l| {
            format!(
                "{}@{}",
                l["id"].as_str().unwrap(),
                l["version"].as_str().unwrap()
            )
        })
        .collect()
}

fn all_validate(lines: &[Value]) {
    let v = Validator::shipped();
    for l in lines {
        assert!(
            matches!(v.validate(l), Validation::Validated { .. }),
            "{l}: {:?}",
            v.validate(l)
        );
    }
}

// ---- PE-10: discovery is a run ------------------------------------------------------------------

#[test]
fn pe_10a_schema_is_a_run_one_command_line_per_command_and_one_schema_line_per_type() {
    let lines = discovery_records(&tool(), Discovery::Schema, None, &bookkeeping()).unwrap();
    let out = written(&[], &lines);
    // Both commands first, then a schema line for each type: the commands' own, then the writer's.
    assert_eq!(&events(&out)[..2], ["command", "command"]);
    assert!(events(&out)[2..].iter().all(|e| *e == "schema"));
    assert_eq!(out[0]["name"], "plan");
    assert_eq!(out[1]["name"], "edit");
    let types = ids(&out);
    assert_eq!(
        &types[..5],
        [
            "count.plan@1.0.0",
            "parley-vous.error@1.0.0",
            "parley-vous.startup.failed@1.0.0",
            "count.edit@1.0.0",
            "count.error@1.0.0"
        ]
    );
    // Then the writer's own messages, each once at its shipped schema version.
    for (own, version) in [
        ("parley-vous.run.bootstrap", "1.0.0"),
        ("parley-vous.receipt.head", "1.0.0"),
        ("parley-vous.receipt.step", "1.0.0"),
        ("parley-vous.receipt.inputs", "1.0.0"),
        ("parley-vous.warning", "1.0.0"),
        ("parley-vous.end", "2.0.0"),
        ("parley-vous.sidecar", "1.0.0"),
        ("parley-vous.redaction", "2.0.0"),
        ("parley-vous.command", "1.0.0"),
        ("parley-vous.schema", "1.0.0"),
        ("parley-vous.page", "1.0.0"),
        ("parley-vous.history.transform", "2.0.0"),
    ] {
        let at = format!("{own}@{version}");
        assert_eq!(types.iter().filter(|t| **t == at).count(), 1, "{at}");
    }
    let mut unique = types.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), types.len(), "no type is described twice");
    // The `seq`s follow the bootstrap line's, one each.
    let seqs: Vec<u64> = out.iter().map(|l| l["seq"].as_u64().unwrap()).collect();
    let want: Vec<u64> = (1..).take(out.len()).collect();
    assert_eq!(seqs, want);
    // Every line that is the protocol's validates against its schema.
    let protocol: Vec<Value> = out.clone();
    all_validate(&protocol);
}

#[test]
fn pe_10b_help_describes_one_command_with_a_schema_for_its_result_and_each_error_type() {
    let lines = discovery_records(&tool(), Discovery::Help, Some("edit"), &bookkeeping()).unwrap();
    let out = written(&[], &lines);
    assert_eq!(
        events(&out),
        ["command", "schema", "schema", "schema", "schema"]
    );
    assert_eq!(out[0]["name"], "edit");
    assert_eq!(
        ids(&out),
        [
            "count.edit@1.0.0",
            "count.error@1.0.0",
            "parley-vous.error@1.0.0",
            "parley-vous.startup.failed@1.0.0"
        ]
    );
    assert!(ids(&out).contains(&"parley-vous.startup.failed@1.0.0".to_owned()));
    all_validate(&out);
}

#[test]
fn pe_10c_a_command_that_declares_no_errors_names_the_writers_two_after_its_result_type() {
    let lines = discovery_records(&tool(), Discovery::Help, Some("plan"), &bookkeeping()).unwrap();
    let out = written(&[], &lines);
    let emits: Vec<String> = out[0]["emits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            format!(
                "{}@{}",
                e["id"].as_str().unwrap(),
                e["version"].as_str().unwrap()
            )
        })
        .collect();
    let want = [
        "count.plan@1.0.0",
        "parley-vous.error@1.0.0",
        "parley-vous.startup.failed@1.0.0",
    ];
    assert_eq!(emits, want);
    assert_eq!(ids(&out), want);
    all_validate(&out);
}

#[test]
fn pe_10d_a_schema_document_is_published_as_declared_even_when_a_secret_value_occurs_in_it() {
    // The secret `object` occurs in the declared document (`"type":"object"`). The `command` line
    // is still scrubbed; the document is not.
    let lines = discovery_records(&tool(), Discovery::Help, Some("plan"), &bookkeeping()).unwrap();
    let out = written(&["object", "Plan"], &lines);
    let schema = out.iter().find(|l| l["event"] == "schema").unwrap();
    assert_eq!(schema["schema"]["type"], "object");
    assert_eq!(out[0]["intent"], "[redacted] the change");
    all_validate(&out);
}

/// A document that pins the pair it is declared for, as the repository's own schemas do.
fn pinned(id: &str, version: &str, extra: &str) -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "type": "object",
        "properties": {"_schema": {"properties": {"id": {"const": id}, "version": {"const": version}}}},
        "description": extra,
    })
}

fn with_emits(emits: Vec<EmittedType>) -> ToolSpec {
    let mut spec = tool();
    spec.commands[0].1.emits = emits;
    spec
}

fn refusal(spec: &ToolSpec, discovery: Discovery, command: Option<&str>) -> String {
    let error = discovery_records(spec, discovery, command, &bookkeeping()).unwrap_err();
    let failure = error.startup_failure();
    assert_eq!(failure.code.as_str(), "startup.declaration_invalid");
    failure.problem
}

#[test]
fn a_tool_owned_type_with_no_document_is_a_startup_refusal_naming_the_pair() {
    let spec = with_emits(vec![repo("count.nodoc")]);
    for (discovery, command) in [(Discovery::Help, Some("plan")), (Discovery::Schema, None)] {
        let problem = refusal(&spec, discovery, command);
        assert!(problem.contains("count.nodoc@1.0.0"), "{problem}");
    }
    // Its errors, too.
    let mut spec = tool();
    spec.commands[1].1.errors = Some(vec![repo("count.noerr")]);
    let problem = refusal(&spec, Discovery::Schema, None);
    assert!(problem.contains("count.noerr@1.0.0"), "{problem}");
    // A document supplied by another command's declaration of the same pair is a document.
    let mut spec = tool();
    spec.commands[0].1.emits = vec![repo("count.edit")];
    discovery_records(&spec, Discovery::Help, Some("plan"), &bookkeeping()).unwrap();
}

#[test]
fn a_document_pinning_another_pair_is_a_startup_refusal_naming_both() {
    let wrong_id = EmittedType {
        schema: Some(pinned("count.other", "1.0.0", "")),
        ..typed("count.plan", false)
    };
    let problem = refusal(&with_emits(vec![wrong_id]), Discovery::Help, Some("plan"));
    assert!(
        problem.contains("count.plan@1.0.0") && problem.contains("count.other"),
        "{problem}"
    );
    let wrong_version = EmittedType {
        schema: Some(pinned("count.plan", "2.0.0", "")),
        ..typed("count.plan", false)
    };
    let problem = refusal(&with_emits(vec![wrong_version]), Discovery::Schema, None);
    assert!(
        problem.contains("count.plan@1.0.0") && problem.contains("2.0.0"),
        "{problem}"
    );
    // The pair it pins is accepted; a document that pins nothing is accepted.
    let right = EmittedType {
        schema: Some(pinned("count.plan", "1.0.0", "")),
        ..typed("count.plan", false)
    };
    discovery_records(
        &with_emits(vec![right]),
        Discovery::Help,
        Some("plan"),
        &bookkeeping(),
    )
    .unwrap();
}

#[test]
fn two_different_documents_for_one_pair_are_refused_and_identical_ones_are_not() {
    let first = EmittedType {
        schema: Some(pinned("count.plan", "1.0.0", "a")),
        ..typed("count.plan", false)
    };
    let other = EmittedType {
        schema: Some(pinned("count.plan", "1.0.0", "b")),
        ..typed("count.plan", false)
    };
    let mut spec = tool();
    spec.commands[0].1.emits = vec![first.clone()];
    spec.commands[1].1.emits = vec![other];
    // Whichever command is described: the declarations conflict, not the selection.
    for (discovery, command) in [(Discovery::Help, Some("plan")), (Discovery::Schema, None)] {
        let problem = refusal(&spec, discovery, command);
        assert!(problem.contains("count.plan@1.0.0"), "{problem}");
    }
    // Identical documents are allowed, and the pair is described once.
    spec.commands[1].1.emits = vec![first];
    let lines = discovery_records(&spec, Discovery::Schema, None, &bookkeeping()).unwrap();
    let out = written(&[], &lines);
    assert_eq!(
        ids(&out)
            .iter()
            .filter(|i| *i == "count.plan@1.0.0")
            .count(),
        1
    );
}

// ---- PE-27, PE-28: the command is chosen by position -----------------------------------------------

fn invoke(args: &[&str]) -> Result<parley_vous_core::write::Invocation, StartupFailure> {
    parse_invocation(&strings(args), &["plan", "edit"])
}

fn invoke_one(args: &[&str]) -> Result<parley_vous_core::write::Invocation, StartupFailure> {
    parse_invocation(&strings(args), &["count"])
}

#[test]
fn pe_27a_a_flag_value_equal_to_the_commands_name_reaches_the_tool() {
    let i = invoke(&["edit", "--reason", "edit"]).unwrap();
    assert_eq!(i.command.as_deref(), Some("edit"));
    assert_eq!(i.rest, strings(&["--reason", "edit"]));
    assert_eq!(i.discovery, None);
}

#[test]
fn pe_27b_a_flag_value_naming_another_command_does_not_select_it() {
    let i = invoke(&["edit", "--reason", "plan"]).unwrap();
    assert_eq!(i.command.as_deref(), Some("edit"));
    assert_eq!(i.rest, strings(&["--reason", "plan"]));
}

#[test]
fn pe_27c_the_command_is_the_first_argument_once_the_writers_flags_are_set_aside() {
    let f = invoke(&["--reason", "plan", "edit"]).unwrap_err();
    assert_eq!(f.code.as_str(), "startup.unknown_command");
    let i = invoke(&["--dry-run", "edit", "--reason", "edit"]).unwrap();
    assert_eq!(i.command.as_deref(), Some("edit"));
    assert_eq!(i.rest, strings(&["--reason", "edit"]));
    assert!(i.dry_run);
}

#[test]
fn pe_27d_a_one_command_tool_removes_its_name_only_from_the_first_position() {
    for args in [
        &["count", "--label", "count"][..],
        &["--label", "count"][..],
    ] {
        let i = invoke_one(args).unwrap();
        assert_eq!(i.command.as_deref(), Some("count"));
        assert_eq!(i.rest, strings(&["--label", "count"]), "{args:?}");
    }
}

#[test]
fn pe_28a_a_writer_flag_before_the_double_dash_is_the_writers_even_as_a_tool_flags_value() {
    let i = invoke(&["edit", "--note", "-h"]).unwrap();
    assert_eq!(i.discovery, Some(Discovery::Help));
    assert_eq!(i.command.as_deref(), Some("edit"));
}

#[test]
fn pe_28b_after_the_double_dash_a_writer_flags_text_reaches_the_tool() {
    let i = invoke(&["edit", "--", "--note", "-h"]).unwrap();
    assert_eq!(i.command.as_deref(), Some("edit"));
    assert_eq!(i.rest, strings(&["--note", "-h"]));
    assert_eq!(i.discovery, None);
}

#[test]
fn pe_28c_a_double_dash_with_nothing_after_it_gives_the_tool_nothing_and_only_the_first_is_removed()
{
    assert_eq!(invoke(&["edit", "--"]).unwrap().rest, Vec::<String>::new());
    assert_eq!(
        invoke(&["edit", "--", "a", "--", "b"]).unwrap().rest,
        strings(&["a", "--", "b"])
    );
}

#[test]
fn pe_28d_writer_flags_after_the_double_dash_are_not_the_writers() {
    let i = invoke(&["edit", "--", "--dry-run", "--human"]).unwrap();
    assert!(!i.dry_run && !i.human);
    assert_eq!(i.rest, strings(&["--dry-run", "--human"]));
}

#[test]
fn pe_28e_the_command_is_never_taken_from_after_the_double_dash() {
    let f = invoke(&["--", "edit"]).unwrap_err();
    assert_eq!(f.code.as_str(), "startup.unknown_command");
    assert_eq!(f.problem, "no command named; commands are plan, edit");
    assert_eq!(f.remedy, "name one of: plan, edit");
    let i = invoke_one(&["--", "count"]).unwrap();
    assert_eq!(i.rest, strings(&["count"]));
    assert_eq!(i.command.as_deref(), Some("count"));
}

#[test]
fn the_writers_flags_are_recognised_anywhere_before_the_double_dash_and_schema_wins() {
    let i = invoke(&["edit", "--human", "x", "--humanize"]).unwrap();
    assert!(i.human);
    assert_eq!(i.rest, strings(&["x"]));
    let i = invoke(&["--help", "--schema"]).unwrap();
    assert_eq!(i.discovery, Some(Discovery::Schema));
    assert_eq!(i.command, None);
    // Discovery with no command is allowed on a tool with several.
    assert!(invoke(&["-h"]).is_ok());
    // A command name is an exact name: a prefix, a case difference and a path are not it.
    for odd in [
        "ed",
        "Edit",
        "edit ",
        "constructor",
        "__proto__",
        "toString",
    ] {
        assert!(invoke(&[odd]).is_err(), "{odd}");
    }
}

// ---- PE-15c and the unknown command at startup ---------------------------------------------------------

struct World {
    fs: MemoryFilesystem,
    env: MemoryEnvironment,
    clock: MemoryClock,
    rng: MemoryRandomness,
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
        rng: MemoryRandomness::from_seed(11),
        streams: MemoryStreams::new(),
    }
}

fn config<'a>(early: Option<StartupFailure>) -> StartConfig<'a> {
    StartConfig {
        tool: "count",
        version: "0.1.0",
        session: None,
        inv: None,
        dry_run: false,
        secrets: SecretSet::none(),
        early_failure: early,
    }
}

fn stderr_lines(w: &World) -> Vec<Value> {
    String::from_utf8(w.streams.written(StreamName::Stderr).to_vec())
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

#[test]
fn pe_15c_arguments_the_tool_does_not_take_are_a_startup_failure_before_the_bootstrap_line() {
    // The tool checks its arguments in `resolved`, which runs after the receipt is reserved and
    // before the bootstrap line: the receipt is removed and one `startup.failed` line says why.
    let mut w = world();
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &config(None),
    )
    .unwrap();
    let path = reserved.place().path.clone();
    let failed = reserved.abandon(
        &mut w.fs,
        &mut w.clock,
        &mut w.streams,
        &config(None),
        StartupFailure::arguments_invalid("unexpected argument: extra"),
    );
    assert_eq!(failed.status, 3);
    assert_eq!(failed.receipt_left, Vec::<String>::new());
    assert!(w.fs.metadata(&path).is_err(), "no receipt left");
    assert_eq!(w.streams.written(StreamName::Stdout), b"");
    let lines = stderr_lines(&w);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["event"], "startup.failed");
    assert_eq!(lines[0]["code"], "startup.arguments_invalid");
    assert_eq!(lines[0]["seq"], 0);
    assert_eq!(
        lines[0]["problem"],
        "the arguments could not be interpreted: unexpected argument: extra"
    );
    assert_eq!(
        lines[0]["remedy"],
        "fix the arguments; see the command's --help"
    );
    all_validate(&lines);
}

#[test]
fn an_unknown_command_is_a_startup_failure_before_any_receipt_exists() {
    let mut w = world();
    let failure = parse_invocation(&strings(&["nope"]), &["plan", "edit"]).unwrap_err();
    let err = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        &config(Some(failure)),
    )
    .unwrap_err();
    let StartError::Failed(failed) = err else {
        panic!("{err:?}")
    };
    assert_eq!(failed.status, 3);
    assert_eq!(w.streams.written(StreamName::Stdout), b"");
    // No receipt was created in either location.
    assert!(w.fs.metadata("/work/.parley-vous").is_err());
    assert!(w.fs.metadata("/state").is_err());
    let lines = stderr_lines(&w);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["code"], "startup.unknown_command");
    assert_eq!(
        lines[0]["problem"],
        "no command named; commands are plan, edit"
    );
    all_validate(&lines);
}

#[test]
fn a_command_line_that_cannot_be_built_is_a_refusal_not_a_panic() {
    // A tool schema nested past what the core writes is refused when the line is built.
    let mut deep = json!(1);
    for _ in 0..200 {
        deep = json!({ "x": deep });
    }
    let mut spec = tool();
    spec.commands[0].1.emits[0].schema = Some(deep);
    let r = discovery_records(&spec, Discovery::Help, Some("plan"), &bookkeeping());
    assert!(
        matches!(r, Err(DiscoveryError::Refusal(Refusal::TooDeep))),
        "{r:?}"
    );
}

/// Drops a value without recursion, which `serde_json` does not.
fn dismantle(value: Value) {
    let mut stack = vec![value];
    while let Some(value) = stack.pop() {
        match value {
            Value::Array(items) => stack.extend(items),
            Value::Object(children) => stack.extend(children.into_iter().map(|(_, v)| v)),
            _ => {}
        }
    }
}

// ---- Codex round 1 ------------------------------------------------------------------------------------

fn emitted(lines: &[parley_vous_core::write::DiscoveryLine]) -> Vec<String> {
    let out = written(&[], lines);
    out[0]["emits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            format!(
                "{}@{}",
                e["id"].as_str().unwrap(),
                e["version"].as_str().unwrap()
            )
        })
        .collect()
}

#[test]
fn every_command_names_the_writers_two_error_types_whatever_errors_it_declares() {
    // Spec §4.2: every command can produce a startup failure, so its list includes
    // `parley-vous.startup.failed` beside its own error types. A declared list never removes it.
    for errors in [
        Some(vec![typed("count.error", true)]),
        Some(vec![]),
        Some(vec![repo("parley-vous.error")]),
        Some(vec![
            repo("parley-vous.startup.failed"),
            typed("count.error", true),
        ]),
    ] {
        let mut spec = tool();
        spec.commands[0].1.errors = errors.clone();
        let lines =
            discovery_records(&spec, Discovery::Help, Some("plan"), &bookkeeping()).unwrap();
        let emits = emitted(&lines);
        for required in [
            "parley-vous.error@1.0.0",
            "parley-vous.startup.failed@1.0.0",
        ] {
            assert_eq!(
                emits.iter().filter(|e| *e == required).count(),
                1,
                "{errors:?}: {emits:?}"
            );
        }
        let out = written(&[], &lines);
        let described = ids(&out);
        assert!(
            described.contains(&"parley-vous.startup.failed@1.0.0".to_owned()),
            "{errors:?}"
        );
        assert_eq!(described.len(), emits.len(), "{errors:?}");
        // The command's own come first, in the order declared.
        assert_eq!(emits[0], "count.plan@1.0.0");
    }
}

#[test]
fn a_repository_pair_is_always_the_cores_shipped_definition() {
    // A tool cannot redefine `parley-vous.error`: the document published is the shipped one, and
    // a pair the repository does not ship is not described, whatever the tool declares.
    let mut spec = tool();
    spec.commands[0].1.errors = Some(vec![
        EmittedType {
            id: "parley-vous.error".to_owned(),
            version: "1.0.0".to_owned(),
            schema: Some(json!({"type": "string"})),
        },
        EmittedType {
            id: "parley-vous.not-ours".to_owned(),
            version: "1.0.0".to_owned(),
            schema: Some(json!({"type": "string"})),
        },
    ]);
    let lines = discovery_records(&spec, Discovery::Help, Some("plan"), &bookkeeping()).unwrap();
    let out = written(&[], &lines);
    let doc = |id: &str| {
        out.iter()
            .find(|l| l["event"] == "schema" && l["id"] == id)
            .cloned()
    };
    let error = doc("parley-vous.error").expect("described");
    assert_ne!(error["schema"], json!({"type": "string"}));
    assert!(
        error["schema"]["$id"]
            .as_str()
            .unwrap()
            .contains("parley-vous.error")
    );
    assert!(
        doc("parley-vous.not-ours").is_none(),
        "a pair the repository does not ship"
    );
    let warning = out
        .iter()
        .find(|l| l["event"] == "warning")
        .expect("a warning instead");
    assert!(
        warning["problem"]
            .as_str()
            .unwrap()
            .contains("parley-vous.not-ours@1.0.0")
    );
}

#[test]
fn a_document_nested_far_past_the_limit_is_refused_before_anything_clones_it() {
    // Built in a loop, and leaked: dropping a value this deep recurses too.
    // (`json!` serialises what it is given, recursively, so the nesting is built by hand.)
    let mut deep = json!(1);
    for _ in 0..100_000 {
        let mut level = serde_json::Map::new();
        level.insert("x".to_owned(), deep);
        deep = Value::Object(level);
    }
    let mut spec = tool();
    spec.commands[0].1.emits[0].schema = Some(deep);
    let r = discovery_records(&spec, Discovery::Schema, None, &bookkeeping());
    assert!(
        matches!(r, Err(DiscoveryError::Refusal(Refusal::TooDeep))),
        "refused"
    );
    // Dropping a value this deep recurses too: take it apart by hand.
    let deep = spec.commands.swap_remove(0).1.emits.swap_remove(0).schema;
    dismantle(deep.unwrap());
}

#[test]
fn a_declaration_that_breaks_its_own_schema_is_refused_naming_the_field() {
    let bad = |bk: Vec<Bookkeeping>, spec: ToolSpec| {
        discovery_records(&spec, Discovery::Help, Some("plan"), &bk)
    };
    // A bookkeeping operation outside the protocol's three.
    let rename = vec![Bookkeeping {
        op: "rename".to_owned(),
        scope: ".parley-vous/".to_owned(),
    }];
    let Err(DiscoveryError::Invalid { event, errors }) = bad(rename, tool()) else {
        panic!("rename is not an operation")
    };
    assert_eq!(event, "command");
    assert!(
        errors
            .iter()
            .any(|e| e.contains("/effects/bookkeeping/0/op")),
        "{errors:?}"
    );
    // A version that is not SemVer, on an emitted type.
    let mut spec = tool();
    spec.commands[0].1.emits[0].version = "1.0".to_owned();
    let Err(DiscoveryError::Invalid { errors, .. }) = bad(bookkeeping(), spec) else {
        panic!("1.0 is not a version")
    };
    assert!(errors.iter().any(|e| e.contains("version")), "{errors:?}");
    // An empty intent is no intent.
    let mut spec = tool();
    spec.commands[0].1.intent = String::new();
    assert!(matches!(
        bad(bookkeeping(), spec),
        Err(DiscoveryError::Invalid { .. })
    ));
    // The failure is a startup failure that names the field and not a value.
    let Err(e) = bad(
        vec![Bookkeeping {
            op: "rename".to_owned(),
            scope: "x".to_owned(),
        }],
        tool(),
    ) else {
        panic!()
    };
    let failure = e.startup_failure();
    assert_eq!(failure.code.as_str(), "startup.declaration_invalid");
    assert!(
        failure.problem.contains("/effects/bookkeeping/0/op"),
        "{}",
        failure.problem
    );
}

#[test]
fn a_pair_keeps_its_first_position_and_takes_its_document_from_a_later_declaration() {
    // `plan` mentions `count.shared` with no document; `edit`, later, declares it.
    let mut spec = tool();
    spec.commands[0].1.emits.push(repo("count.shared"));
    spec.commands[1].1.emits.push(typed("count.shared", true));
    let lines = discovery_records(&spec, Discovery::Schema, None, &bookkeeping()).unwrap();
    let out = written(&[], &lines);
    assert!(
        out.iter().all(|l| l["event"] != "warning"),
        "no schema.unavailable"
    );
    let types = ids(&out);
    let at = types
        .iter()
        .position(|t| t == "count.shared@1.0.0")
        .expect("described");
    // Its place is where `plan` first named it: after `count.plan`, before the errors.
    assert_eq!(types[0], "count.plan@1.0.0");
    assert_eq!(types[1], "count.shared@1.0.0");
    assert_eq!(at, 1);
    assert_eq!(
        types.iter().filter(|t| *t == "count.shared@1.0.0").count(),
        1
    );
}

#[test]
fn help_for_one_command_takes_a_documents_from_every_commands_declarations() {
    // `plan` names `count.shared` with no document; `edit` declares it. `plan --help` describes
    // only `plan`'s pairs, with the document `edit` supplied, and no warning; `edit`'s own pair
    // is not described.
    let mut spec = tool();
    spec.commands[0].1.emits.push(repo("count.shared"));
    spec.commands[1].1.emits.push(typed("count.shared", true));
    let lines = discovery_records(&spec, Discovery::Help, Some("plan"), &bookkeeping()).unwrap();
    let out = written(&[], &lines);
    assert!(
        out.iter().all(|l| l["event"] != "warning"),
        "no schema.unavailable"
    );
    let types = ids(&out);
    assert!(
        types.contains(&"count.shared@1.0.0".to_owned()),
        "{types:?}"
    );
    assert!(
        !types.contains(&"count.edit@1.0.0".to_owned()),
        "only plan's pairs: {types:?}"
    );
    let shared = out.iter().find(|l| l["id"] == "count.shared").unwrap();
    assert_eq!(shared["schema"]["type"], "object");
    // And `plan`'s command line names only its own pairs.
    assert!(!emitted(&lines).contains(&"count.edit@1.0.0".to_owned()));
}

// Codex round 1

/// A document nested `depth` levels deep, built without recursion.
fn deep(depth: usize) -> Value {
    // Built by moving each level into the next: `json!` would serialise it by recursion.
    let mut value = Value::from(1);
    for _ in 0..depth {
        let mut level = serde_json::Map::new();
        level.insert("a".to_owned(), value);
        value = Value::Object(level);
    }
    value
}

#[test]
fn two_identical_deep_documents_for_one_pair_are_refused_not_a_stack_overflow() {
    let doc = |_: usize| EmittedType {
        schema: Some(deep(100_000)),
        ..typed("count.plan", false)
    };
    let mut spec = tool();
    spec.commands[0].1.emits = vec![doc(0)];
    spec.commands[1].1.emits = vec![doc(1)];
    for (discovery, command) in [(Discovery::Help, Some("plan")), (Discovery::Schema, None)] {
        let error = discovery_records(&spec, discovery, command, &bookkeeping()).unwrap_err();
        assert_eq!(error, DiscoveryError::Refusal(Refusal::TooDeep));
    }
    // A value this deep drops by recursion, which would overflow: leak it.
    #[allow(
        clippy::mem_forget,
        reason = "dropping a value this deep overflows the stack"
    )]
    std::mem::forget(spec);
}

/// Each way a document can fix the pair it is for, as the `_schema` member's subschema.
fn spellings(id: &str, version: &str) -> Vec<(&'static str, Value)> {
    vec![
        (
            "const on the member",
            json!({"const": {"id": id, "version": version}}),
        ),
        (
            "enum of one on the member",
            json!({"enum": [{"id": id, "version": version}]}),
        ),
        (
            "const on id and version",
            json!({"properties": {"id": {"const": id}, "version": {"const": version}}}),
        ),
        (
            "enum of one on id and version",
            json!({"properties": {"id": {"enum": [id]}, "version": {"enum": [version]}}}),
        ),
    ]
}

fn document_pinning(stamp: &Value) -> Value {
    json!({"type": "object", "properties": {"_schema": stamp}})
}

#[test]
fn every_way_a_document_can_pin_a_pair_is_held_to_the_pair_it_is_declared_for() {
    for (how, stamp) in spellings("count.other", "1.0.0") {
        let wrong = EmittedType {
            schema: Some(document_pinning(&stamp)),
            ..typed("count.plan", false)
        };
        let problem = refusal(&with_emits(vec![wrong]), Discovery::Help, Some("plan"));
        assert!(
            problem.contains("count.plan@1.0.0") && problem.contains("count.other"),
            "{how}: {problem}"
        );
    }
    for (how, stamp) in spellings("count.plan", "2.0.0") {
        let wrong = EmittedType {
            schema: Some(document_pinning(&stamp)),
            ..typed("count.plan", false)
        };
        let problem = refusal(&with_emits(vec![wrong]), Discovery::Schema, None);
        assert!(
            problem.contains("count.plan@1.0.0") && problem.contains("2.0.0"),
            "{how}: {problem}"
        );
    }
    // The pair it is declared for is accepted, in each spelling; so is a document pinning one half.
    for (how, stamp) in spellings("count.plan", "1.0.0") {
        let right = EmittedType {
            schema: Some(document_pinning(&stamp)),
            ..typed("count.plan", false)
        };
        discovery_records(
            &with_emits(vec![right]),
            Discovery::Help,
            Some("plan"),
            &bookkeeping(),
        )
        .unwrap_or_else(|e| panic!("{how}: {e:?}"));
    }
    let half = EmittedType {
        schema: Some(document_pinning(
            &json!({"properties": {"id": {"const": "count.plan"}}}),
        )),
        ..typed("count.plan", false)
    };
    discovery_records(
        &with_emits(vec![half]),
        Discovery::Help,
        Some("plan"),
        &bookkeeping(),
    )
    .unwrap();
}

// Codex round 2: identity is decided by evaluating the document, not by reading its spellings.

// Round 3: one bounded contract. The supported form is the root's `properties._schema`, read
// directly; anything else that could constrain `_schema` is refused as unverifiable, naming the
// pair; a document that merely says nothing about it, or says it elsewhere harmlessly, verifies.

fn plan(document: Value) -> EmittedType {
    EmittedType {
        schema: Some(document),
        ..typed("count.plan", false)
    }
}

fn accepts(document: Value) {
    discovery_records(
        &with_emits(vec![plan(document)]),
        Discovery::Help,
        Some("plan"),
        &bookkeeping(),
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
}

fn unverifiable(document: &Value) {
    let error = discovery_records(
        &with_emits(vec![plan(document.clone())]),
        Discovery::Help,
        Some("plan"),
        &bookkeeping(),
    )
    .unwrap_err();
    assert_eq!(
        error,
        DiscoveryError::PairUnverifiable {
            declared: "count.plan@1.0.0".to_owned()
        },
        "{document}"
    );
    let problem = error.startup_failure().problem;
    assert!(
        problem.contains("count.plan@1.0.0") && problem.contains("cannot be shown"),
        "{problem}"
    );
    // It names the pair and nothing of the document.
    assert!(!problem.contains("count.other"), "{problem}");
}

fn mismatch(document: Value) -> String {
    let error = discovery_records(
        &with_emits(vec![plan(document)]),
        Discovery::Help,
        Some("plan"),
        &bookkeeping(),
    )
    .unwrap_err();
    assert!(
        matches!(error, DiscoveryError::PairMismatch { .. }),
        "{error:?}"
    );
    error.startup_failure().problem
}

const OTHER: &str =
    r#"{"properties": {"_schema": {"const": {"id": "count.other", "version": "1.0.0"}}}}"#;

#[test]
fn a_pin_anywhere_but_the_roots_stamp_property_is_refused_as_unverifiable_naming_only_the_pair() {
    let other: Value = serde_json::from_str(OTHER).unwrap();
    let ok_stamp = json!({"_schema": {"const": {"id": "count.plan", "version": "1.0.0"}}});
    for document in [
        // A pin in a root applicator: reported at the root, so it is not followed.
        json!({"allOf": [other.clone()]}),
        json!({"anyOf": [other.clone()]}),
        json!({"oneOf": [other.clone(), {"properties": ok_stamp}]}),
        json!({"not": other.clone()}),
        json!({"if": other.clone(), "then": {"type": "object"}}),
        json!({"if": {"properties": {"kind": {"const": "a"}}}, "then": other.clone()}),
        json!({"if": {"properties": {"kind": {"const": "a"}}}, "else": other.clone()}),
        // A key that applies to member names, however the stamp is spelled.
        json!({"propertyNames": {"not": {"const": "_schema"}}}),
        json!({"patternProperties": {"^_s": {"const": 1}}}),
        json!({"unevaluatedProperties": false}),
        json!({"dependentSchemas": {"kind": other.clone()}}),
        json!({"$ref": "#/$defs/stamp", "$defs": {"stamp": other.clone()}}),
        json!({"allOf": [{"$ref": "#/$defs/stamp"}]}),
        json!({"$dynamicRef": "#x"}),
        // `_schema` named as a string in a root applicator: required, a dependency, a name.
        json!({"not": {"required": ["_schema"]}}),
        json!({"anyOf": [{"required": ["_schema"]}, {"required": ["event"]}]}),
        json!({"allOf": [{"dependentRequired": {"kind": ["_schema"]}}]}),
        json!({"if": {"dependentRequired": {"_schema": ["id"]}}, "then": {"type": "object"}}),
        json!({"propertyNames": {"const": "_schema"}}),
        // A bound on the member count can forbid the stamp the writer adds.
        json!({"required": ["event", "t", "seq", "run"], "maxProperties": 4}),
        json!({"anyOf": [{"maxProperties": 4}]}),
        json!({"not": {"minProperties": 1}}),
        json!({"minProperties": 1}),
        json!({"if": {"type": "object"}, "then": {"not": {"minProperties": 2}}}),
        // An embedded resource may switch dialect, whose keywords this check does not read.
        json!({"allOf": [{"$schema": "http://json-schema.org/draft-07/schema#", "dependencies": {"kind": {"required": ["_schema"]}}}]}),
        json!({"anyOf": [{"$id": "https://example.invalid/embedded", "type": "object"}]}),
        json!({"not": {"$schema": "https://json-schema.org/draft/2020-12/schema"}}),
        json!({"anyOf": [{"properties": {"_schema": {"const": 1}}}]}),
        json!({"anyOf": [{"propertyNames": {"pattern": "^[a-z]"}}]}),
        json!({"allOf": [{"dependentSchemas": {"kind": {"$ref": "#/$defs/x"}}}]}),
        json!({"allOf": [{"dependentSchemas": {"kind": {"required": ["_schema"]}}}]}),
        json!({"allOf": [{"dependentSchemas": {"_schema": {"type": "object"}}}]}),
        json!({"oneOf": [{"patternProperties": {"x": {"type": "string"}}}]}),
        // The stamp named in a definition, a root `const` or `enum` that fixes the whole object,
        // a branch whose `additionalProperties` could forbid it.
        json!({"const": {"_schema": {"id": "count.other", "version": "1.0.0"}}}),
        json!({"enum": [{"_schema": {"id": "count.other", "version": "1.0.0"}}]}),
        json!({"allOf": [{"additionalProperties": false}]}),
        json!({"additionalProperties": {"type": "string"}}),
        // The stamp subschema itself uses a keyword outside the supported form.
        json!({"properties": {"_schema": {"properties": {"id": {"pattern": "^count"}}}}}),
        json!({"properties": {"_schema": {"allOf": [{"const": {"id": "count.plan", "version": "1.0.0"}}]}}}),
        json!({"properties": {"_schema": {"$ref": "#/$defs/s"}}}),
        // Another dialect.
        json!({"$schema": "http://json-schema.org/draft-07/schema#"}),
    ] {
        unverifiable(&document);
    }
}

#[test]
fn a_document_that_forbids_the_stamp_or_pins_another_pair_in_the_supported_form_is_a_mismatch() {
    let problem = mismatch(
        json!({"type": "object", "additionalProperties": false, "properties": {"a": {"type": "string"}}}),
    );
    assert!(problem.contains("count.plan@1.0.0"), "{problem}");
    // Stamp subschemas that do not allow the declared pair, in the supported form.
    for stamp in [
        json!({"const": {"id": "count.other", "version": "1.0.0"}}),
        json!({"enum": [{"id": "count.other", "version": "1.0.0"}, {"id": "count.plan", "version": "2.0.0"}]}),
        json!({"properties": {"id": {"const": "count.other"}, "version": {"const": "1.0.0"}}}),
        json!({"properties": {"id": {"enum": ["count.plan"]}, "version": {"enum": ["2.0.0"]}}}),
        json!({"type": "string"}),
        json!({"additionalProperties": false, "properties": {"id": {"const": "count.plan"}}}),
    ] {
        mismatch(json!({"properties": {"_schema": stamp}}));
    }
    let named = mismatch(
        json!({"properties": {"_schema": {"const": {"id": "count.other", "version": "1.0.0"}}}}),
    );
    assert!(
        named.contains("count.plan@1.0.0") && named.contains("count.other@1.0.0"),
        "{named}"
    );
}

#[test]
fn a_stamp_the_writer_cannot_satisfy_says_what_is_wrong_not_that_it_pins_the_declared_pair() {
    let first = |stamp: Value| {
        let error = discovery_records(
            &with_emits(vec![plan(json!({"properties": {"_schema": stamp}}))]),
            Discovery::Help,
            Some("plan"),
            &bookkeeping(),
        )
        .unwrap_err();
        error.startup_failure().problem
    };
    let extra_const =
        first(json!({"const": {"id": "count.plan", "version": "1.0.0", "build": "x"}}));
    assert!(
        extra_const.contains("member other than id and version"),
        "{extra_const}"
    );
    assert!(!extra_const.contains("pins"), "{extra_const}");
    let extra_enum =
        first(json!({"enum": [{"id": "count.plan", "version": "1.0.0", "build": "x"}]}));
    assert!(
        extra_enum.contains("member other than id and version"),
        "{extra_enum}"
    );
    let required = first(json!({"required": ["id", "version", "build"]}));
    assert!(
        required.contains("requires a member the writer does not emit")
            && !required.contains("pins"),
        "{required}"
    );
    // A wrong pair still says what it pins.
    let wrong = first(json!({"const": {"id": "count.other", "version": "1.0.0"}}));
    assert!(wrong.contains("pins count.other@1.0.0"), "{wrong}");
}

#[test]
fn a_stamp_half_names_what_fails_not_a_pair_the_document_rejects() {
    let problem = |stamp: Value| {
        let error = discovery_records(
            &with_emits(vec![plan(json!({"properties": {"_schema": stamp}}))]),
            Discovery::Help,
            Some("plan"),
            &bookkeeping(),
        )
        .unwrap_err();
        (error.clone(), error.startup_failure().problem)
    };
    // The id is the declared one but another constraint on it cannot be met by a string: not a pin of the declared pair.
    let (error, text) =
        problem(json!({"properties": {"id": {"const": "count.plan", "type": "integer"}}}));
    assert!(
        matches!(error, DiscoveryError::StampNotSatisfiable { .. }),
        "{error:?}"
    );
    assert!(
        text.contains("id") && !text.contains("pins count.plan@1.0.0"),
        "{text}"
    );
    // Only the id fails: the diagnostic names the id, not a pair assembled from the declared version.
    let (error, text) = problem(
        json!({"properties": {"id": {"const": "count.other"}, "version": {"const": "1.0.0"}}}),
    );
    assert!(
        matches!(error, DiscoveryError::PairMismatch { .. }),
        "{error:?}"
    );
    assert!(
        text.contains("an id of count.other") && !text.contains("count.other@1.0.0"),
        "{text}"
    );
    // Only the version fails.
    let (_, text) = problem(
        json!({"properties": {"id": {"const": "count.plan"}, "version": {"enum": ["2.0.0"]}}}),
    );
    assert!(
        text.contains("a version of 2.0.0") && !text.contains("count.plan@2.0.0"),
        "{text}"
    );
    // One half pins another value and the other cannot be satisfied: the unsatisfiable half
    // makes every emitted stamp impossible, and both are reported.
    let (error, text) = problem(
        json!({"properties": {"id": {"const": "count.other"}, "version": {"const": "1.0.0", "type": "integer"}}}),
    );
    assert!(
        matches!(error, DiscoveryError::StampNotSatisfiable { .. }),
        "{error:?}"
    );
    assert!(
        text.contains("version cannot be satisfied") && text.contains("an id of count.other"),
        "{text}"
    );
    // A half pinned by `const` must itself be satisfiable by the value it pins: a const that its own
    // `type` rejects is unsatisfiable, not a pin of that value; a valid string keeps the named mismatch.
    let (error, text) =
        problem(json!({"properties": {"id": {"const": "count.other", "type": "integer"}}}));
    assert!(
        matches!(error, DiscoveryError::StampNotSatisfiable { .. }),
        "{error:?}"
    );
    assert!(
        text.contains("id cannot be satisfied") && !text.contains("count.other"),
        "{text}"
    );
    let (error, text) =
        problem(json!({"properties": {"version": {"enum": ["9.9.9"], "type": "string"}}}));
    assert!(
        matches!(error, DiscoveryError::PairMismatch { .. }) && text.contains("a version of 9.9.9"),
        "{error:?} {text}"
    );
    // Both fail: both are named.
    let (_, text) = problem(
        json!({"properties": {"id": {"const": "count.other"}, "version": {"const": "9.9.9"}}}),
    );
    assert!(
        text.contains("an id of count.other") && text.contains("a version of 9.9.9"),
        "{text}"
    );
}

#[test]
fn documents_that_say_nothing_harmful_about_the_stamp_verify() {
    let stamp = json!({"_schema": {"type": "object", "required": ["id", "version"], "additionalProperties": false,
        "properties": {"id": {"const": "count.plan"}, "version": {"const": "1.0.0", "description": "the exact version"}}}});
    // The shape wesley-parley-vous renders for a tool message: closed or open, with a stamp
    // property, and cross-field rules (`if`/`then`) that never mention `_schema`.
    accepts(
        json!({"$schema": "https://json-schema.org/draft/2020-12/schema", "type": "object", "required": ["event", "_schema"],
        "properties": {"event": {"const": "plan"}, "_schema": stamp["_schema"].clone(), "mode": {"enum": ["a", "b"]}},
        "if": {"properties": {"mode": {"const": "a"}}, "required": ["mode"]}, "then": {"required": ["extra"], "properties": {"extra": {"type": "string"}}}}),
    );
    // Closed root with the stamp listed: `additionalProperties` never applies to it.
    accepts(json!({"type": "object", "additionalProperties": false, "properties": stamp.clone()}));
    accepts(
        json!({"type": "object", "additionalProperties": false, "properties": {"_schema": {"enum": [{"id": "count.plan", "version": "1.0.0"}]}}}),
    );
    // A construct the writer cannot evaluate on any other member, or an applicator that never mentions `_schema`.
    accepts(
        json!({"type": "object", "properties": {"name": {"type": "string", "pattern": "^a"}, "when": {"format": "date-time"}}}),
    );
    accepts(json!({"type": "object", "pattern": "^a", "properties": {"n": {"multipleOf": 2}}}));
    accepts(
        json!({"allOf": [{"properties": {"name": {"maxLength": 3}}}, {"required": ["name"]}], "properties": stamp}),
    );
    // A `$ref` on another member never reaches the stamp.
    accepts(json!({"type": "object", "properties": {"a": {"$ref": "#/$defs/d"}}}));
    // Every annotation of 2020-12 is data, on the stamp and on its halves.
    accepts(
        json!({"properties": {"_schema": {"title": "t", "description": "d", "default": {}, "examples": [{}], "deprecated": false,
        "readOnly": false, "writeOnly": false, "$comment": "c", "const": {"id": "count.plan", "version": "1.0.0"}}}}),
    );
    accepts(json!({"properties": {"_schema": {"properties": {
        "id": {"const": "count.plan", "writeOnly": false, "readOnly": false, "deprecated": false, "title": "t", "examples": ["x"], "default": "y", "$comment": "c", "description": "d"},
        "version": {"const": "1.0.0", "writeOnly": false}}}}}));
    // `_schema` as DATA is not a member name: a description, a title, an example, a default, or a
    // `const` on another property's value, in a branch or in a property.
    accepts(
        json!({"type": "object", "description": "the _schema is the stamp", "title": "_schema",
        "examples": [{"x": "_schema"}], "default": {"y": "_schema"}, "properties": {"kind": {"const": "_schema", "description": "_schema"}}}),
    );
    accepts(
        json!({"oneOf": [{"properties": {"kind": {"const": "_schema"}}}, {"properties": {"kind": {"enum": ["_schema", "x"]}}}]}),
    );
    accepts(
        json!({"anyOf": [{"description": "_schema", "required": ["event"]}], "not": {"properties": {"note": {"default": "_schema"}}}}),
    );
    accepts(
        json!({"required": ["event", "_schema"], "properties": {"event": {"const": "plan"}, "_schema": stamp["_schema"].clone()}}),
    );
    // Only schemas that apply to the ROOT OBJECT can constrain its `_schema`: what other instances
    // are held to, or what is only reachable through a `$ref` (refused at the root), is not scanned.
    accepts(
        json!({"type": "object", "properties": {"details": {"type": "object", "propertyNames": {"description": "_schema", "pattern": "^[a-z]"},
        "required": ["_schema"], "patternProperties": {"^_": {"const": 1}}, "$ref": "#/$defs/x"}}}),
    );
    accepts(
        json!({"type": "object", "$defs": {"stamp": {"required": ["_schema"], "properties": {"_schema": {"const": 1}}}},
        "unevaluatedItems": {"required": ["_schema"]}, "items": {"required": ["_schema"]}, "contains": {"required": ["_schema"]},
        "prefixItems": [{"required": ["_schema"]}], "properties": {"list": {"items": {"propertyNames": {"const": "_schema"}}}}}),
    );
    accepts(
        json!({"type": "object", "additionalProperties": {"required": ["_schema"]}, "properties": stamp}),
    );
    // No stamp property and no restriction: it pins nothing.
    accepts(json!({"type": "object"}));
}

#[test]
fn schema_discovery_publishes_generated_writer_versions_without_duplicate_end() {
    // Oracle: spec §4.2 + `crate::messages::generated::*::SCHEMA_VERSION` — discovery must publish
    // every writer message at the exact version the writer emits at runtime, with zero duplicate
    // schema ids when a command declares `parley-vous.end@2.0.0`.
    use parley_vous_core::messages::{
        Command, End, Error, HistoryTransform, MessageSchema, Page, ReceiptHead, ReceiptInputs,
        ReceiptStep, Redaction, RunBootstrap, Sidecar, StartupFailed, Warning,
    };
    use std::collections::BTreeMap;

    let expected_writer: BTreeMap<&str, &str> = BTreeMap::from([
        (RunBootstrap::SCHEMA_ID, RunBootstrap::SCHEMA_VERSION),
        (ReceiptHead::SCHEMA_ID, ReceiptHead::SCHEMA_VERSION),
        (ReceiptStep::SCHEMA_ID, ReceiptStep::SCHEMA_VERSION),
        (ReceiptInputs::SCHEMA_ID, ReceiptInputs::SCHEMA_VERSION),
        (Error::SCHEMA_ID, Error::SCHEMA_VERSION),
        (Warning::SCHEMA_ID, Warning::SCHEMA_VERSION),
        (End::SCHEMA_ID, End::SCHEMA_VERSION),
        (StartupFailed::SCHEMA_ID, StartupFailed::SCHEMA_VERSION),
        (Sidecar::SCHEMA_ID, Sidecar::SCHEMA_VERSION),
        (Redaction::SCHEMA_ID, Redaction::SCHEMA_VERSION),
        (Command::SCHEMA_ID, Command::SCHEMA_VERSION),
        (MessageSchema::SCHEMA_ID, MessageSchema::SCHEMA_VERSION),
        (Page::SCHEMA_ID, Page::SCHEMA_VERSION),
        (
            HistoryTransform::SCHEMA_ID,
            HistoryTransform::SCHEMA_VERSION,
        ),
    ]);
    assert_eq!(expected_writer.len(), 14);

    // Case 1: standard tool declaration (does not declare `parley-vous.end`).
    let lines = discovery_records(&tool(), Discovery::Schema, None, &bookkeeping()).unwrap();
    let out = written(&[], &lines);
    let mut published: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in out.iter().filter(|l| l["event"] == "schema") {
        let id = line["id"].as_str().unwrap().to_owned();
        let version = line["version"].as_str().unwrap().to_owned();
        if id.starts_with("parley-vous.") {
            let embedded_version = line["schema"]["properties"]["_schema"]["properties"]["version"]
                ["const"]
                .as_str()
                .unwrap();
            assert_eq!(
                embedded_version, version,
                "schema line {id}@{version} must embed matching schema version"
            );
            published.entry(id).or_default().push(version);
        }
    }
    assert_eq!(
        published.len(),
        expected_writer.len(),
        "must harvest all 14 writer schemas: {published:?}"
    );
    for (id, want_version) in &expected_writer {
        assert_eq!(
            published.get(*id).map(Vec::as_slice),
            Some(&[(*want_version).to_owned()][..]),
            "writer schema {id} must be published once at {want_version}"
        );
    }

    // Case 2: command explicitly declares `parley-vous.end@2.0.0` (matching `parley-vous` CLI).
    let cli_like = ToolSpec {
        commands: vec![(
            "query".to_owned(),
            command(
                "Query receipts",
                vec![
                    EmittedType {
                        id: RunBootstrap::SCHEMA_ID.to_owned(),
                        version: RunBootstrap::SCHEMA_VERSION.to_owned(),
                        schema: None,
                    },
                    EmittedType {
                        id: End::SCHEMA_ID.to_owned(),
                        version: End::SCHEMA_VERSION.to_owned(),
                        schema: None,
                    },
                ],
                None,
            ),
        )],
    };
    let cli_lines = discovery_records(&cli_like, Discovery::Schema, None, &bookkeeping()).unwrap();
    let cli_out = written(&[], &cli_lines);
    let end_versions: Vec<&str> = cli_out
        .iter()
        .filter(|l| l["event"] == "schema" && l["id"] == End::SCHEMA_ID)
        .map(|l| l["version"].as_str().unwrap())
        .collect();
    assert_eq!(
        end_versions,
        vec![End::SCHEMA_VERSION],
        "must publish parley-vous.end once at 2.0.0 without a duplicate 1.0.0 entry"
    );
}
