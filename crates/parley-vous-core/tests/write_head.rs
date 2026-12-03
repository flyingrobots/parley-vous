//! The secrets of a run and the receipt head (spec §5, §5.3): which values a run was handed, how
//! `argv` is redacted, what the head records of it in `redacted`, and what the head leaves alone.
//!
//! The TypeScript writer's rows PE-7a, 7c, 7d, 14a, 14b, 21g, 21h, 32b, 32c and 32e. Writing the
//! head to the receipt is the sinks part; here the head is built, read back from its line, and held
//! to the schema table.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly"
)]

use parley_vous_core::memory::{MemoryClock, MemoryEnvironment, MemoryRandomness};
use parley_vous_core::messages::{HeadEffects, ReceiptHead, from_line};
use parley_vous_core::port::{MonotonicNanos, UnixMillis};
use parley_vous_core::write::{
    DeclaredSecrets, Head, HeadInput, InputDecl, LineWriter, Record, RunId, Scrub, SecretSet,
    build_head, check_line, collect_secret_values, redact_argv,
};
use serde_json::{Map, Value, json};

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

fn names(items: &[&str]) -> DeclaredSecrets {
    DeclaredSecrets::classify(items.iter().copied())
}

fn env(vars: &[(&str, &str)]) -> MemoryEnvironment {
    let mut e = MemoryEnvironment::new("/work");
    for (k, v) in vars {
        e.set_var(k, v);
    }
    e
}

fn effects() -> HeadEffects {
    let mut extra = Map::new();
    extra.insert(
        "bookkeeping".into(),
        json!([
            {"op": "create", "scope": "/work/.parley-vous/receipts/"},
            {"op": "create", "scope": "/work/.parley-vous/.gitignore"},
            {"op": "delete", "scope": "/work/.parley-vous/receipts/"},
            {"op": "create", "scope": "/state/parley-vous/ab/receipts/"},
            {"op": "delete", "scope": "/state/parley-vous/ab/receipts/"}
        ]),
    );
    HeadEffects {
        reads: Some(strings(&["<cwd>/**"])),
        writes: Some(vec![]),
        network: Some(false),
        idempotent: Some(true),
        extra,
    }
}

struct Case<'a> {
    argv: Vec<String>,
    resolved: Map<String, Value>,
    inputs: Vec<InputDecl<'a>>,
    dry_run: bool,
    effects: HeadEffects,
}

fn case<'a>(argv: &[&str]) -> Case<'a> {
    let mut resolved = Map::new();
    resolved.insert("command".into(), json!("count"));
    resolved.insert(
        "args".into(),
        json!(argv.iter().skip(1).collect::<Vec<_>>()),
    );
    Case {
        argv: strings(argv),
        resolved,
        inputs: vec![],
        dry_run: false,
        effects: effects(),
    }
}

fn head(c: &Case<'_>, declared: &DeclaredSecrets, e: &MemoryEnvironment, sources: &[&str]) -> Head {
    let supplied = collect_secret_values(&c.argv, declared, e).unwrap();
    build_head(
        &HeadInput {
            tool: "t",
            version: "0.0.1",
            inv: None,
            session: None,
            argv: &c.argv,
            resolved: &c.resolved,
            inputs: &c.inputs,
            effects: c.effects.clone(),
            dry_run: c.dry_run,
        },
        declared,
        &supplied,
        &strings(sources),
    )
    .unwrap()
}

/// The head as written, as the line the receipt's first line would be.
fn written(h: &Head, secrets: &SecretSet) -> Value {
    let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
    let run = RunId::generate(&mut clock, &mut MemoryRandomness::from_seed(1));
    let mut w = LineWriter::new(run, secrets.clone());
    let first =
        Record::parse(r#"{"event":"run","_schema":{"id":"x.start","version":"1.0.0"}}"#).unwrap();
    w.line(&mut clock, &first, &Scrub::Writer { verbatim: &[] })
        .unwrap();
    let line = h.line(&mut w, &mut clock).unwrap();
    assert_eq!(check_line(line.text()), Ok(()), "{}", line.text());
    assert_eq!(line.seq(), 1, "the head takes seq 1");
    serde_json::from_str(line.text()).unwrap()
}

// --- what a run was handed ---

#[test]
fn declared_names_are_flags_variables_or_sources_by_their_spelling() {
    let d = names(&[
        "--token",
        "TOKEN",
        "netrc",
        "--token",
        "A_B1",
        "mixedCase",
        "--x",
    ]);
    assert_eq!(d.flags(), ["--token", "--x"]);
    assert_eq!(d.env(), ["TOKEN", "A_B1"]);
    assert_eq!(d.sources(), ["netrc", "mixedCase"]);
}

#[test]
fn a_flags_value_is_a_secret_in_either_spelling_and_a_variables_value_too() {
    // PE-7a.
    let argv = strings(&[
        "t",
        "count",
        "--token",
        "abc",
        "--other=abc-tail",
        "--token=def",
        "--token",
    ]);
    let supplied = collect_secret_values(
        &argv,
        &names(&["--token", "TOKEN"]),
        &env(&[("TOKEN", "ghi")]),
    )
    .unwrap();
    assert_eq!(supplied.present_env(), ["TOKEN"]);
    for secret in ["abc", "def", "ghi"] {
        assert!(supplied.values().occurs_in(secret), "{secret}");
    }
    // `--other=abc-tail` is no declared flag's value; it holds `abc` only because `abc` is a secret.
    assert!(!supplied.values().occurs_in("zzz"));
}

#[test]
fn an_empty_value_is_supplied_and_carries_nothing_to_replace() {
    // PE-20c, PE-21's empty case: the variable is present, and listed, and replaces nothing.
    let argv = strings(&["t", "count", "--token", ""]);
    let supplied =
        collect_secret_values(&argv, &names(&["--token", "TOKEN"]), &env(&[("TOKEN", "")]))
            .unwrap();
    assert_eq!(supplied.present_env(), ["TOKEN"]);
    assert!(supplied.values().is_empty());
    let (out, indexes) = redact_argv(&argv, supplied.values(), names(&["--token"]).flags());
    assert_eq!(
        out,
        strings(&["t", "count", "--token", "[redacted]"]),
        "it was supplied, so it is marked"
    );
    assert_eq!(
        indexes,
        [3],
        "but it was supplied, so its place is recorded"
    );
}

#[test]
fn a_variable_that_is_not_set_is_not_present_and_one_that_is_not_utf8_is_an_error() {
    let supplied = collect_secret_values(&strings(&["t"]), &names(&["TOKEN"]), &env(&[])).unwrap();
    assert!(supplied.present_env().is_empty() && supplied.values().is_empty());
    let mut e = env(&[]);
    e.set_var_not_unicode("TOKEN");
    assert!(collect_secret_values(&strings(&["t"]), &names(&["TOKEN"]), &e).is_err());
}

#[test]
fn argv_is_redacted_as_the_specification_says() {
    // §5.3: an argument given as its own element becomes `[redacted]`; `--name=value` becomes
    // `--name=[redacted]`; a secret inside a longer value is replaced within it.
    let argv = strings(&[
        "t",
        "count",
        "--token",
        "abc",
        "--token=abc",
        "path/abc/x",
        "--other",
    ]);
    let declared = names(&["--token"]);
    let supplied = collect_secret_values(&argv, &declared, &env(&[])).unwrap();
    let (out, indexes) = redact_argv(&argv, supplied.values(), declared.flags());
    assert_eq!(
        out,
        [
            "t",
            "count",
            "--token",
            "[redacted]",
            "--token=[redacted]",
            "path/[redacted]/x",
            "--other"
        ]
    );
    assert_eq!(indexes, [3, 4, 5]);
    // A declared flag that ends the line has no value to redact, and nothing is recorded.
    let (out, indexes) = redact_argv(
        &strings(&["t", "--token"]),
        supplied.values(),
        declared.flags(),
    );
    assert_eq!((out, indexes), (strings(&["t", "--token"]), vec![]));
}

// --- the head ---

#[test]
fn the_head_redacts_what_was_declared_and_records_every_place() {
    // PE-7a.
    let c = case(&[
        "t",
        "count",
        "--token",
        "abc",
        "--other=abc-tail",
        "--token=abc",
    ]);
    let declared = names(&["--token", "T_TOKEN", "netrc"]);
    let e = env(&[("T_TOKEN", "abc")]);
    let h = head(&c, &declared, &e, &["netrc"]);
    let line = written(
        &h,
        collect_secret_values(&c.argv, &declared, &e)
            .unwrap()
            .values(),
    );
    let back: ReceiptHead = from_line(&line.to_string()).unwrap();
    assert_eq!(
        back.argv,
        [
            "t",
            "count",
            "--token",
            "[redacted]",
            "--other=[redacted]-tail",
            "--token=[redacted]"
        ]
    );
    let redacted = back.redacted.expect("the head says it is redacted");
    assert_eq!(redacted.argv, Some(vec![3, 4, 5]));
    assert_eq!(redacted.env, Some(strings(&["T_TOKEN"])));
    assert_eq!(redacted.sources, Some(strings(&["netrc"])));
    assert_eq!(
        redacted.resolved,
        Some(strings(&["/args/2", "/args/3", "/args/4"]))
    );
    assert!(!line.to_string().contains("abc"), "{line}");
}

#[test]
fn nothing_supplied_means_no_redacted_field() {
    // PE-7c.
    let c = case(&["t", "count"]);
    let h = head(&c, &names(&["--token", "T_TOKEN"]), &env(&[]), &[]);
    let line = written(&h, &SecretSet::none());
    assert!(line.get("redacted").is_none(), "{line}");
    assert!(!h.redacted_any());
}

#[test]
fn a_secret_that_is_present_but_empty_still_makes_the_head_say_so() {
    // §5.3: `redacted` is present, and non-empty, whenever any declared secret was supplied.
    let c = case(&["t", "count"]);
    let h = head(&c, &names(&["T_TOKEN"]), &env(&[("T_TOKEN", "")]), &[]);
    let line = written(&h, &SecretSet::none());
    assert_eq!(line["redacted"], json!({"env": ["T_TOKEN"]}));
    assert!(h.redacted_any());
}

#[test]
fn scrub_widely_resolve_narrowly() {
    // PE-7d: `a` declares `--token`, `A_TOKEN` and the source `alpha`; `b` declares `B_TOKEN` and
    // `beta`. `a` runs with `B_TOKEN` set and its value in an argument. The names come from every
    // command, so `B_TOKEN`'s value is replaced and listed; only the running command's source is
    // present, because the adapter resolves only that one.
    let c = case(&["t", "a", "--note", "bval"]);
    let declared = names(&["--token", "A_TOKEN", "alpha", "B_TOKEN", "beta"]);
    let e = env(&[("B_TOKEN", "bval")]);
    let h = head(&c, &declared, &e, &["alpha"]);
    let line = written(
        &h,
        collect_secret_values(&c.argv, &declared, &e)
            .unwrap()
            .values(),
    );
    assert_eq!(line["argv"], json!(["t", "a", "--note", "[redacted]"]));
    assert_eq!(line["redacted"]["env"], json!(["B_TOKEN"]));
    assert_eq!(line["redacted"]["sources"], json!(["alpha"]));
    assert!(!line.to_string().contains("bval"));
}

#[test]
fn a_discovery_head_redacts_the_command_line_too() {
    // PE-14b: `--schema --key <value>`: the head's `argv` is redacted at the value's index.
    let mut c = case(&["t", "--schema", "--key", "kval"]);
    c.resolved = serde_json::from_str(r#"{"discovery":"schema","command":null}"#).unwrap();
    let h = head(&c, &names(&["--key"]), &env(&[]), &[]);
    let line = written(&h, &SecretSet::new(["kval"]));
    assert_eq!(
        line["argv"],
        json!(["t", "--schema", "--key", "[redacted]"])
    );
    assert_eq!(line["redacted"]["argv"], json!([3]));
}

#[test]
fn a_no_command_run_still_collects_the_value_from_every_commands_names() {
    // PE-14a, the half that is this part's: with two commands' names and no command chosen, the
    // value is a secret, so the one startup line the run writes can be scrubbed of it.
    let argv = strings(&["t", "--token", "sekrit"]);
    let supplied = collect_secret_values(&argv, &names(&["--token", "--key"]), &env(&[])).unwrap();
    assert!(supplied.values().occurs_in("no command named: sekrit"));
}

#[test]
fn a_secret_equal_to_a_writers_own_scalar_leaves_it_alone_and_the_tools_own_is_replaced() {
    // PE-21g: `false` and `4729` under --dry-run.
    let mut c = case(&["t", "count", "--dry-run"]);
    c.dry_run = true;
    c.resolved = serde_json::from_str(r#"{"command":"count","flag":false,"n":4729}"#).unwrap();
    let declared = names(&["T_A", "T_B"]);
    let e = env(&[("T_A", "false"), ("T_B", "4729")]);
    let h = head(&c, &declared, &e, &[]);
    let line = written(
        &h,
        collect_secret_values(&c.argv, &declared, &e)
            .unwrap()
            .values(),
    );
    assert_eq!(line["dry_run"], true);
    assert_eq!(line["effects"]["network"], false);
    assert_eq!(line["effects"]["idempotent"], true);
    assert_eq!(line["resolved"]["flag"], "[redacted]");
    assert_eq!(line["resolved"]["n"], "[redacted]");
    assert_eq!(line["redacted"]["resolved"], json!(["/flag", "/n"]));
}

#[test]
fn a_secret_equal_to_the_tools_version_or_the_commands_name_does_not_corrupt_the_head() {
    // PE-21h: `v` is public identity and is printed as it is; the secret is replaced where it is
    // the tool's data.
    let c2 = case(&["t", "count", "--token", "0.0.1"]);
    let declared = names(&["--token"]);
    let e = env(&[]);
    let h = head(&c2, &declared, &e, &[]);
    let line = written(
        &h,
        collect_secret_values(&c2.argv, &declared, &e)
            .unwrap()
            .values(),
    );
    assert_eq!(
        (line["tool"].as_str(), line["v"].as_str()),
        (Some("t"), Some("0.0.1"))
    );
    assert_eq!(line["_schema"]["version"], "1.0.0");
    assert_eq!(line["argv"][3], "[redacted]");
}

#[test]
fn the_bookkeeping_ops_keep_their_tokens_and_the_tools_strings_are_replaced() {
    // PE-32b: the secrets `create`, `delete`, `append` and `reat`. PE-32c: a secret inside the
    // head's own `effects.reads` is replaced.
    let mut c = case(&["t", "count", "--token", "create"]);
    c.effects.reads = Some(strings(&["src/delete/**"]));
    let declared = names(&["--token", "A", "B", "C"]);
    let e = env(&[("A", "delete"), ("B", "append"), ("C", "reat")]);
    let h = head(&c, &declared, &e, &[]);
    let line = written(
        &h,
        collect_secret_values(&c.argv, &declared, &e)
            .unwrap()
            .values(),
    );
    let ops: Vec<&str> = line["effects"]["bookkeeping"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["op"].as_str().unwrap())
        .collect();
    assert_eq!(ops, ["create", "create", "delete", "create", "delete"]);
    assert_eq!(line["effects"]["reads"], json!(["src/[redacted]/**"]));
}

#[test]
fn an_input_descriptor_names_what_was_replaced_by_index() {
    let mut c = case(&["t", "count"]);
    let mut resolved = Map::new();
    resolved.insert("command".into(), json!("count"));
    c.resolved = resolved;
    c.inputs = vec![
        InputDecl {
            path: "a.txt",
            role: None,
        },
        InputDecl {
            path: "keys/hunter2.pem",
            role: Some("cfg"),
        },
        InputDecl {
            path: "-",
            role: Some("stdin"),
        },
    ];
    let declared = names(&["T"]);
    let e = env(&[("T", "hunter2")]);
    let h = head(&c, &declared, &e, &[]);
    let line = written(
        &h,
        collect_secret_values(&c.argv, &declared, &e)
            .unwrap()
            .values(),
    );
    assert_eq!(
        line["inputs"][1],
        json!({"path": "keys/[redacted].pem", "role": "cfg"})
    );
    assert_eq!(line["redacted"]["inputs"], json!([1]));
}

#[test]
fn a_field_of_the_tools_resolved_is_renamed_when_its_name_is_the_secret_and_the_head_stays_valid() {
    let mut c = case(&["t", "count", "--token", "zq7"]);
    c.resolved = serde_json::from_str(r#"{"command":"count","zq7":true}"#).unwrap();
    let declared = names(&["--token"]);
    let h = head(&c, &declared, &env(&[]), &[]);
    let line = written(&h, &SecretSet::new(["zq7"]));
    assert_eq!(line["resolved"]["[redacted]"], true);
    assert_eq!(line["redacted"]["resolved"], json!(["/[redacted]"]));
}

#[test]
fn a_secret_that_is_the_name_of_an_end_field_leaves_the_writers_end_alone() {
    // PE-32e, the half in a writer-built line: the secret `status` renames nothing of `end`.
    use parley_vous_core::messages::{End, SchemaRef};
    let end = End {
        event: "end".into(),
        t: 0,
        seq: 0,
        run: String::new(),
        status: 0,
        receipt: "/r/x.jsonl".into(),
        redacted: true,
        schema: SchemaRef {
            id: "parley-vous.end".into(),
            version: "1.0.0".into(),
        },
        extra: Map::new(),
    };
    let mut clock = MemoryClock::new(UnixMillis::new(5), MonotonicNanos::new(0));
    let run = RunId::generate(&mut clock, &mut MemoryRandomness::from_seed(1));
    let mut w = LineWriter::new(run, SecretSet::new(["status"]));
    let first =
        Record::parse(r#"{"event":"run","_schema":{"id":"x.start","version":"1.0.0"}}"#).unwrap();
    w.line(&mut clock, &first, &Scrub::Writer { verbatim: &[] })
        .unwrap();
    let line = w
        .line(
            &mut clock,
            &Record::from_message(&end).unwrap(),
            &Scrub::Writer { verbatim: &[] },
        )
        .unwrap();
    assert!(line.text().contains(r#""status":0"#), "{}", line.text());
}
