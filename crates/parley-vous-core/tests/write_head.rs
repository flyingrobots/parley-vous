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
    Supplied, build_head, check_line, collect_secret_values, redact_argv,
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
    let supplied = collect_secret_values(&c.argv, declared, e)
        .unwrap()
        .with_credentials(sources.iter().map(|name| (*name, "")));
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
    )
    .unwrap()
}

/// What `head` collects, without sources.
fn state(c: &Case<'_>, declared: &DeclaredSecrets, e: &MemoryEnvironment) -> Supplied {
    collect_secret_values(&c.argv, declared, e).unwrap()
}

/// The head as written, as the line the receipt's first line would be.
fn written(h: &Head, supplied: &Supplied) -> Value {
    let secrets = supplied.values();
    let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
    let run = RunId::generate(&mut clock, &mut MemoryRandomness::from_seed(1));
    let mut w = LineWriter::new(run, secrets.clone());
    let first =
        Record::parse(r#"{"event":"run","_schema":{"id":"x.start","version":"1.0.0"}}"#).unwrap();
    w.line(&mut clock, &first, &Scrub::Writer { verbatim: &[] })
        .unwrap();
    let line = h.line(&mut w, &mut clock, supplied).unwrap();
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
    let problem = collect_secret_values(&strings(&["t"]), &names(&["TOKEN"]), &e).unwrap_err();
    assert_eq!(problem.name(), "TOKEN");
    assert_eq!(
        problem.to_string(),
        "the declared secret variable TOKEN cannot be read as text"
    );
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
        &collect_secret_values(&c.argv, &declared, &e)
            .unwrap()
            .with_credentials([("netrc", "")]),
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
    let declared = names(&["--token", "T_TOKEN"]);
    let h = head(&c, &declared, &env(&[]), &[]);
    let line = written(&h, &state(&c, &declared, &env(&[])));
    assert!(line.get("redacted").is_none(), "{line}");
    assert!(!h.redacted_any());
}

#[test]
fn a_secret_that_is_present_but_empty_still_makes_the_head_say_so() {
    // §5.3: `redacted` is present, and non-empty, whenever any declared secret was supplied.
    let c = case(&["t", "count"]);
    let declared = names(&["T_TOKEN"]);
    let e = env(&[("T_TOKEN", "")]);
    let h = head(&c, &declared, &e, &[]);
    let line = written(&h, &state(&c, &declared, &e));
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
        &collect_secret_values(&c.argv, &declared, &e)
            .unwrap()
            .with_credentials([("alpha", "")]),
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
    let declared = names(&["--key"]);
    let h = head(&c, &declared, &env(&[]), &[]);
    let line = written(&h, &state(&c, &declared, &env(&[])));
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
    let line = written(&h, &collect_secret_values(&c.argv, &declared, &e).unwrap());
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
    let line = written(&h, &collect_secret_values(&c2.argv, &declared, &e).unwrap());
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
    let line = written(&h, &collect_secret_values(&c.argv, &declared, &e).unwrap());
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
            sha256: None,
        },
        InputDecl {
            path: "keys/hunter2.pem",
            role: Some("cfg"),
            sha256: None,
        },
        InputDecl {
            path: "-",
            role: Some("stdin"),
            sha256: None,
        },
    ];
    let declared = names(&["T"]);
    let e = env(&[("T", "hunter2")]);
    let h = head(&c, &declared, &e, &[]);
    let line = written(&h, &collect_secret_values(&c.argv, &declared, &e).unwrap());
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
    let line = written(&h, &state(&c, &declared, &env(&[])));
    assert_eq!(line["resolved"]["[redacted]"], true);
    assert_eq!(line["redacted"]["resolved"], json!(["/[redacted]"]));
}

#[test]
fn a_secret_that_is_the_name_of_an_end_field_leaves_the_writers_end_alone() {
    // PE-32e, the half in a writer-built line: the secret `status` renames nothing of `end`.
    use parley_vous_core::messages::{End, Producer, SchemaRef};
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
        producer: Producer {
            tool: "test".into(),
            v: "0.0.0".into(),
            hostname: "localhost".into(),
            pid: None,
            instance: None,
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

// --- repairs after review ---

fn head_with(
    c: &Case<'_>,
    declared: &DeclaredSecrets,
    supplied: &parley_vous_core::write::Supplied,
) -> Result<Head, parley_vous_core::write::Refusal> {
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
        supplied,
    )
}

#[test]
fn a_credential_resolved_from_a_declared_source_is_replaced_in_the_head_and_every_line() {
    let mut c = case(&["t", "count"]);
    c.resolved
        .insert("auth".into(), json!("Bearer netrc-s3cret-token"));
    let declared = names(&["netrc"]);
    let supplied = collect_secret_values(&c.argv, &declared, &env(&[]))
        .unwrap()
        .with_credentials([("netrc", "netrc-s3cret-token")]);
    let h = head_with(&c, &declared, &supplied).unwrap();
    // One writer: the head, then a later record that carries the credential.
    let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
    let run = RunId::generate(&mut clock, &mut MemoryRandomness::from_seed(1));
    let mut w = LineWriter::new(run, supplied.values().clone());
    let first =
        Record::parse(r#"{"event":"run","_schema":{"id":"x.start","version":"1.0.0"}}"#).unwrap();
    w.line(&mut clock, &first, &Scrub::Writer { verbatim: &[] })
        .unwrap();
    let head_line = h.line(&mut w, &mut clock, &supplied).unwrap();
    assert!(!head_line.text().contains("netrc-s3cret-token"));
    let line: Value = serde_json::from_str(head_line.text()).unwrap();
    assert_eq!(line["resolved"]["auth"], json!("Bearer [redacted]"));
    assert_eq!(line["redacted"]["sources"], json!(["netrc"]));
    let later = Record::parse(
        r#"{"event":"result","note":"token netrc-s3cret-token","_schema":{"id":"x.r","version":"1.0.0"}}"#,
    )
    .unwrap();
    let later_line = w.line(&mut clock, &later, &Scrub::Tool).unwrap();
    assert!(
        later_line.text().contains("token [redacted]"),
        "{}",
        later_line.text()
    );
    assert!(!later_line.text().contains("netrc-s3cret-token"));
}

#[test]
fn a_source_that_supplied_a_credential_is_listed_though_the_credential_appears_nowhere_else() {
    let c = case(&["t", "count"]);
    let declared = names(&["netrc"]);
    let supplied = collect_secret_values(&c.argv, &declared, &env(&[]))
        .unwrap()
        .with_credentials([("netrc", "never-written")]);
    let h = head_with(&c, &declared, &supplied).unwrap();
    assert!(h.redacted_any());
    assert_eq!(h.redacted().unwrap().sources, Some(strings(&["netrc"])));
}

#[test]
fn a_positional_element_equal_to_a_declared_flag_is_redacted_when_it_is_a_secret() {
    let c = case(&["t", "count", "--", "--token"]);
    let declared = names(&["--token", "KEY"]);
    let e = env(&[("KEY", "--token")]);
    let supplied = collect_secret_values(&c.argv, &declared, &e).unwrap();
    let line = written(&head_with(&c, &declared, &supplied).unwrap(), &supplied);
    assert_eq!(line["argv"][3], json!("[redacted]"));
    assert_eq!(line["redacted"]["argv"], json!([3]));
    // A real flag occurrence keeps its spelling even when a secret would match it.
    let c = case(&["t", "--token", "v"]);
    let supplied = collect_secret_values(&c.argv, &declared, &e).unwrap();
    let line = written(&head_with(&c, &declared, &supplied).unwrap(), &supplied);
    assert_eq!(line["argv"], json!(["t", "--token", "[redacted]"]));
}
#[test]
fn a_declared_variable_is_collected_whatever_its_spelling() {
    let mut c = case(&["t", "count"]);
    c.resolved
        .insert("auth".into(), json!("SEKRET one SEKRET2 two SEKRET3"));
    let declared = names(&["github_token", "Token", "9lives"]);
    let e = env(&[
        ("github_token", "SEKRET"),
        ("Token", "SEKRET2"),
        ("9lives", "SEKRET3"),
    ]);
    let supplied = collect_secret_values(&c.argv, &declared, &e).unwrap();
    assert_eq!(supplied.present_env().len(), 3);
    let line = written(&head_with(&c, &declared, &supplied).unwrap(), &supplied);
    assert_eq!(
        line["resolved"]["auth"],
        json!("[redacted] one [redacted] two [redacted]")
    );
    assert_eq!(line["redacted"]["env"].as_array().unwrap().len(), 3);
}

#[test]
fn a_secret_that_is_a_piece_of_the_marker_never_damages_a_marker_or_a_flag_name() {
    // `e` and `t` occur in the writer's own pointer text (`/effects/bookkeeping/0/scope`): that is
    // never a reason to refuse, so the head is written and the marker is not damaged.
    for secret in ["red", "e", "]", "acted", "t", "ed"] {
        let mut c = case(&["t", "count", "--token", secret, "--other", "plain"]);
        c.inputs = vec![InputDecl {
            path: "dir/in.txt",
            role: Some("stdin"),
            sha256: None,
        }];
        let declared = names(&["--token", "--other"]);
        let supplied = collect_secret_values(&c.argv, &declared, &env(&[])).unwrap();
        let h = head_with(&c, &declared, &supplied).unwrap();
        let line = written(&h, &supplied);
        let argv = line["argv"].as_array().unwrap();
        assert_eq!(argv[2], json!("--token"), "{secret}");
        assert_eq!(argv[3], json!("[redacted]"), "{secret}");
        assert_eq!(argv[4], json!("--other"), "{secret}");
        assert_eq!(argv[5], json!("[redacted]"), "{secret}");
        // The input path holds the secret: it is replaced once.
        let path = line["inputs"][0]["path"].as_str().unwrap();
        assert!(
            !path.contains("[[redacted]") && !path.contains("[redacted]]"),
            "{secret}: {path}"
        );
    }
}

#[test]
fn an_input_digest_the_program_has_is_in_the_head_and_one_it_lacks_is_absent() {
    let mut c = case(&["t", "count"]);
    let digest = "ab".repeat(32);
    c.inputs = vec![
        InputDecl {
            path: "a.txt",
            role: None,
            sha256: Some(&digest),
        },
        InputDecl {
            path: "b.txt",
            role: None,
            sha256: None,
        },
    ];
    let declared = names(&["T"]);
    let e = env(&[("T", "ab")]);
    let supplied = collect_secret_values(&c.argv, &declared, &e).unwrap();
    let line = written(&head_with(&c, &declared, &supplied).unwrap(), &supplied);
    assert_eq!(line["inputs"][0]["sha256"], json!(digest));
    assert!(line["inputs"][1].get("sha256").is_none());
}

#[test]
fn debug_output_never_prints_a_secret_value() {
    let declared = names(&["TOKEN", "--key"]);
    let supplied = collect_secret_values(
        &strings(&["t", "--key", "argv-s3cret"]),
        &declared,
        &env(&[("TOKEN", "env-s3cret")]),
    )
    .unwrap()
    .with_credentials([("netrc", "cred-s3cret")]);
    for text in [
        format!("{supplied:?}"),
        format!("{:?}", supplied.values()),
        format!("{supplied:#?}"),
    ] {
        assert!(!text.contains("s3cret"), "{text}");
    }
    assert!(!format!("{supplied:?}").contains("TOKEN"));
}

#[test]
fn a_head_whose_names_collide_once_a_secret_is_replaced_is_refused() {
    let mut c = case(&["t", "count"]);
    c.resolved.insert("k\u{3a9}1".into(), json!("first"));
    c.resolved.insert("k\u{3a9}2".into(), json!("second"));
    let declared = names(&["A", "B"]);
    let e = env(&[("A", "\u{3a9}1"), ("B", "\u{3a9}2")]);
    let supplied = collect_secret_values(&c.argv, &declared, &e).unwrap();
    let refused = head_with(&c, &declared, &supplied).unwrap_err();
    assert_eq!(
        refused,
        parley_vous_core::write::Refusal::Invalid(parley_vous_core::write::Violation::RepeatedName)
    );
}

#[test]
fn an_input_descriptors_keys_are_never_renamed_by_a_secret_equal_to_them() {
    let mut c = case(&["t", "count"]);
    c.inputs = vec![InputDecl {
        path: "path",
        role: Some("role"),
        sha256: None,
    }];
    let declared = names(&["A", "B"]);
    let e = env(&[("A", "path"), ("B", "role")]);
    let supplied = collect_secret_values(&c.argv, &declared, &e).unwrap();
    let line = written(&head_with(&c, &declared, &supplied).unwrap(), &supplied);
    assert_eq!(
        line["inputs"][0],
        json!({"path": "[redacted]", "role": "[redacted]"})
    );
    assert_eq!(line["redacted"]["inputs"], json!([0]));
}

#[test]
fn a_single_dash_flag_is_a_flag_and_a_second_declared_flag_is_collected() {
    let declared = names(&["-n", "--token", "--key"]);
    assert_eq!(declared.flags(), ["-n", "--token", "--key"]);
    assert_eq!(declared.sources().len(), 0);
    let supplied = collect_secret_values(
        &strings(&[
            "t",
            "-n",
            "short-s3cret",
            "--token",
            "first",
            "--key=second",
        ]),
        &declared,
        &env(&[]),
    )
    .unwrap();
    for v in ["short-s3cret", "first", "second"] {
        assert!(supplied.values().occurs_in(v), "{v}");
    }
}

#[test]
fn what_is_a_flag_is_decided_once_for_every_pass() {
    let declared = names(&["--token", "KEY"]);
    // A secret equal to the flag's spelling makes the first scrub touch positional text.
    let e = env(&[("KEY", "--token")]);
    // Positional `--token=example` after `--` stays text, whatever the secret.
    let c = case(&["t", "--", "--token=example"]);
    let supplied = collect_secret_values(&c.argv, &declared, &e).unwrap();
    assert!(supplied.values().occurs_in("--token"));
    let (out, changed) = redact_argv(&c.argv, supplied.values(), declared.flags());
    assert_eq!(out, strings(&["t", "--", "[redacted]=example"]));
    assert_eq!(changed, vec![2]);
    // Positional standalone `--token` followed by a plain argument: the plain one is not a value.
    let c = case(&["t", "--", "--token", "plain"]);
    let supplied = collect_secret_values(&c.argv, &declared, &e).unwrap();
    let (out, changed) = redact_argv(&c.argv, supplied.values(), declared.flags());
    assert_eq!(out, strings(&["t", "--", "[redacted]", "plain"]));
    assert_eq!(changed, vec![2]);
    // As another flag's value, `--token=x` is that value, redacted whole, and collects nothing.
    let none = env(&[]);
    let c = case(&["t", "--token", "--token=x", "y"]);
    let supplied = collect_secret_values(&c.argv, &declared, &none).unwrap();
    assert!(supplied.values().occurs_in("--token=x"));
    // `occurs_in` looks for each stored secret inside the text: only a stored `x` (the suffix
    // the old collector also took) occurs in "x", and only a stored `y` occurs in "y".
    assert!(!supplied.values().occurs_in("x"));
    assert!(!supplied.values().occurs_in("y"));
    let (out, _) = redact_argv(&c.argv, supplied.values(), declared.flags());
    assert_eq!(out, strings(&["t", "--token", "[redacted]", "y"]));
}

#[test]
fn debug_prints_neither_values_nor_names_so_a_credential_equal_to_a_name_is_safe() {
    let declared = names(&["netrc"]);
    let supplied = collect_secret_values(&strings(&["t"]), &declared, &env(&[]))
        .unwrap()
        .with_credentials([("netrc", "netrc")]);
    assert!(!format!("{supplied:?}").contains("netrc"));
    assert!(!format!("{supplied:#?}").contains("netrc"));
}

/// The head object and its `resolved` or `effects` object are two levels, so a value of
/// `MAX_DEPTH - 2` nested arrays makes a line exactly `MAX_DEPTH` deep and is built, and one more
/// level is refused. Pins the boundary: a guard tightened by one would refuse a valid head here.
#[test]
fn a_resolved_or_effects_value_at_the_limit_is_built_and_one_level_more_is_refused() {
    use parley_vous_core::write::{MAX_DEPTH, Refusal};
    let declared = names(&["T"]);
    let supplied = collect_secret_values(&strings(&["t"]), &declared, &env(&[("T", "x")])).unwrap();
    for (levels, built) in [(MAX_DEPTH - 2, true), (MAX_DEPTH - 1, false)] {
        for in_effects in [false, true] {
            let mut deep = Value::String("x".into());
            for _ in 0..levels {
                deep = Value::Array(vec![deep]);
            }
            let c = case(&["t"]);
            let mut resolved = c.resolved;
            let mut effects = effects();
            if in_effects {
                effects.extra.insert("deep".into(), deep);
            } else {
                resolved.insert("deep".into(), deep);
            }
            let input = HeadInput {
                tool: "t",
                version: "0.0.1",
                inv: None,
                session: None,
                argv: &c.argv,
                resolved: &resolved,
                inputs: &[],
                effects,
                dry_run: false,
            };
            let result = build_head(&input, &declared, &supplied);
            if built {
                assert!(
                    result.is_ok(),
                    "{levels} levels, effects: {in_effects}: {result:?}"
                );
            } else {
                assert_eq!(
                    result.unwrap_err(),
                    Refusal::TooDeep,
                    "{levels} levels, effects: {in_effects}"
                );
            }
        }
    }
}

#[test]
#[allow(
    clippy::mem_forget,
    reason = "serde_json drops a value by recursing: dropping the deep value would overflow the test"
)]
fn a_resolved_or_effects_value_nested_beyond_the_limit_is_refused_not_a_stack_overflow() {
    let declared = names(&["T"]);
    let supplied = collect_secret_values(&strings(&["t"]), &declared, &env(&[("T", "x")])).unwrap();
    for levels in [126, 1_000, 100_000] {
        for in_effects in [false, true] {
            let mut deep = Value::String("x".into());
            for _ in 0..levels {
                deep = Value::Array(vec![deep]);
            }
            let c = case(&["t"]);
            let mut resolved = c.resolved;
            let mut effects = effects();
            if in_effects {
                effects.extra.insert("deep".into(), deep);
            } else {
                resolved.insert("deep".into(), deep);
            }
            let input = HeadInput {
                tool: "t",
                version: "0.0.1",
                inv: None,
                session: None,
                argv: &c.argv,
                resolved: &resolved,
                inputs: &[],
                effects,
                dry_run: false,
            };
            let refused = build_head(&input, &declared, &supplied);
            assert_eq!(
                refused.unwrap_err(),
                parley_vous_core::write::Refusal::TooDeep,
                "{levels} levels, effects: {in_effects}"
            );
            // Dropping the deep value would itself recurse: the test leaves it be.
            std::mem::forget(input);
            std::mem::forget(resolved);
        }
    }
}

// --- the effects' tool-controlled members, and Debug of the head's input ---

#[test]
fn the_effects_members_a_tool_chose_are_scrubbed_in_full_and_the_protocols_own_are_not() {
    let mut c = case(&["t", "count"]);
    c.effects.extra.insert("pin".into(), json!(123_456));
    c.effects.extra.insert("flag".into(), json!(false));
    c.effects.extra.insert("key123456".into(), json!("x"));
    c.effects
        .extra
        .insert("note".into(), json!(["see 123456", {"123456": 1}]));
    let declared = names(&["T_A", "T_B"]);
    let e = env(&[("T_A", "123456"), ("T_B", "false")]);
    let supplied = collect_secret_values(&c.argv, &declared, &e).unwrap();
    let line = written(&head_with(&c, &declared, &supplied).unwrap(), &supplied);
    let effects = &line["effects"];
    assert_eq!(effects["pin"], "[redacted]");
    assert_eq!(effects["flag"], "[redacted]");
    assert_eq!(effects["key[redacted]"], "x");
    assert_eq!(
        effects["note"],
        json!(["see [redacted]", {"[redacted]": 1}])
    );
    // The protocol's own members: the flags stay booleans, the bookkeeping keeps its tokens.
    assert_eq!(effects["network"], false);
    assert_eq!(effects["idempotent"], true);
    assert_eq!(effects["bookkeeping"][0]["op"], "create");
    assert!(!line.to_string().contains("123456"));
}

#[test]
fn a_secret_that_is_a_piece_of_the_marker_does_not_damage_the_effects() {
    let mut c = case(&["t", "count"]);
    c.effects.extra.insert("note".into(), json!("a red b"));
    let declared = names(&["T"]);
    let e = env(&[("T", "red")]);
    let supplied = collect_secret_values(&c.argv, &declared, &e).unwrap();
    let line = written(&head_with(&c, &declared, &supplied).unwrap(), &supplied);
    assert_eq!(line["effects"]["note"], "a [redacted] b");
}

#[test]
fn debug_of_the_head_input_the_head_and_a_record_prints_no_caller_value() {
    let mut c = case(&["t", "count", "--token=SECRET-ARGV"]);
    c.resolved.insert("k".into(), json!("SECRET-RESOLVED"));
    c.effects.extra.insert("x".into(), json!("SECRET-EFFECT"));
    c.inputs = vec![InputDecl {
        path: "SECRET-PATH",
        role: Some("SECRET-ROLE"),
        sha256: None,
    }];
    let input = HeadInput {
        tool: "t",
        version: "0.0.1",
        inv: None,
        session: None,
        argv: &c.argv,
        resolved: &c.resolved,
        inputs: &c.inputs,
        effects: c.effects.clone(),
        dry_run: false,
    };
    let declared = names(&["--token"]);
    let supplied = collect_secret_values(&c.argv, &declared, &env(&[])).unwrap();
    let h = build_head(&input, &declared, &supplied).unwrap();
    let record = Record::parse(
        r#"{"event":"SECRET-EVENT","k":"SECRET-RECORD","_schema":{"id":"x.y","version":"1"}}"#,
    )
    .unwrap();
    for text in [
        format!("{input:?}"),
        format!("{input:#?}"),
        format!("{h:?}"),
        format!("{h:#?}"),
        format!("{record:?}"),
        format!("{record:#?}"),
    ] {
        assert!(!text.contains("SECRET"), "{text}");
    }
}

fn written_line(h: &Head, supplied: &Supplied) -> parley_vous_core::write::Line {
    let secrets = supplied.values();
    let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
    let run = RunId::generate(&mut clock, &mut MemoryRandomness::from_seed(1));
    let mut w = LineWriter::new(run, secrets.clone());
    let first =
        Record::parse(r#"{"event":"run","_schema":{"id":"x.start","version":"1.0.0"}}"#).unwrap();
    w.line(&mut clock, &first, &Scrub::Writer { verbatim: &[] })
        .unwrap();
    h.line(&mut w, &mut clock, supplied).unwrap()
}

#[test]
fn a_bookkeeping_entrys_extension_members_are_the_tools_and_scrubbed_in_full() {
    let mut c = case(&["t", "count"]);
    c.effects.extra.insert(
        "bookkeeping".into(),
        json!([
            {"op": "create", "scope": "/work/123456", "note": 123_456, "k123456": true, "ok": false},
            {"op": "delete", "scope": "/s"}
        ]),
    );
    let declared = names(&["T_A", "T_B"]);
    let e = env(&[("T_A", "123456"), ("T_B", "false")]);
    let supplied = collect_secret_values(&c.argv, &declared, &e).unwrap();
    let line = written(&head_with(&c, &declared, &supplied).unwrap(), &supplied);
    let first = &line["effects"]["bookkeeping"][0];
    assert_eq!(first["op"], "create");
    assert_eq!(first["scope"], "/work/[redacted]");
    assert_eq!(first["note"], "[redacted]");
    assert_eq!(first["k[redacted]"], true);
    assert_eq!(first["ok"], "[redacted]");
    assert_eq!(
        line["effects"]["bookkeeping"][1],
        json!({"op": "delete", "scope": "/s"})
    );
    assert!(!line.to_string().contains("123456"));
}

#[test]
fn the_places_the_effects_were_redacted_are_on_the_line_for_redaction_events() {
    let mut c = case(&["t", "count"]);
    c.effects.reads = Some(strings(&["<cwd>/123456"]));
    c.effects.extra.insert("pin".into(), json!(123_456));
    c.effects.extra.insert(
        "bookkeeping".into(),
        json!([{"op": "create", "scope": "/s", "note": 123_456}]),
    );
    let declared = names(&["T"]);
    let e = env(&[("T", "123456")]);
    let supplied = collect_secret_values(&c.argv, &declared, &e).unwrap();
    let line = written_line(&head_with(&c, &declared, &supplied).unwrap(), &supplied);
    let at = line.redacted_at();
    for pointer in [
        "/effects/reads/0",
        "/effects/pin",
        "/effects/bookkeeping/0/note",
    ] {
        assert!(at.iter().any(|p| p == pointer), "{pointer} in {at:?}");
    }
}

#[test]
fn an_extra_member_under_a_typed_effects_name_is_refused_before_the_two_are_merged() {
    for name in ["network", "reads", "writes", "idempotent"] {
        let mut c = case(&["t", "count"]);
        c.effects.extra.insert(name.into(), json!("x"));
        let declared = names(&["T"]);
        let supplied = collect_secret_values(&c.argv, &declared, &env(&[("T", "zzz")])).unwrap();
        assert_eq!(
            head_with(&c, &declared, &supplied).unwrap_err(),
            parley_vous_core::write::Refusal::Invalid(
                parley_vous_core::write::Violation::RepeatedName
            ),
            "{name}"
        );
    }
}

#[test]
fn a_bookkeeping_value_that_is_not_the_protocols_shape_is_scrubbed_in_full_not_refused() {
    let declared = names(&["T"]);
    let e = env(&[("T", "audit")]);
    let cases = [
        (json!(["audit", 1]), json!(["[redacted]", 1])),
        (json!("audit"), json!("[redacted]")),
        (
            json!([{"op": "audit", "scope": "/s"}, {"op": "create", "scope": "/s"}]),
            json!([{"op": "[redacted]", "scope": "/s"}, {"op": "create", "scope": "/s"}]),
        ),
    ];
    for (given, expected) in cases {
        let mut c = case(&["t", "count"]);
        c.effects.extra.insert("bookkeeping".into(), given);
        let supplied = collect_secret_values(&c.argv, &declared, &e).unwrap();
        let line = written(&head_with(&c, &declared, &supplied).unwrap(), &supplied);
        assert_eq!(line["effects"]["bookkeeping"], expected);
    }
    // And with nothing to replace, the value is carried as given.
    let mut c = case(&["t", "count"]);
    c.effects.extra.insert("bookkeeping".into(), json!(["x"]));
    let supplied = collect_secret_values(&c.argv, &declared, &env(&[])).unwrap();
    let line = written(&head_with(&c, &declared, &supplied).unwrap(), &supplied);
    assert_eq!(line["effects"]["bookkeeping"], json!(["x"]));
}

#[test]
fn a_bare_bookkeeping_entry_is_scrubbed_without_a_member_name_to_rename() {
    // A secret equal to a name the scrub might have made up must change nothing.
    for secret in ["v", "effects", "inputs"] {
        let mut c = case(&["t", "count"]);
        c.effects
            .extra
            .insert("bookkeeping".into(), json!(["keep"]));
        let declared = names(&["T"]);
        let e = env(&[("T", secret)]);
        let supplied = collect_secret_values(&c.argv, &declared, &e).unwrap();
        let line = written_line(&head_with(&c, &declared, &supplied).unwrap(), &supplied);
        let json: Value = serde_json::from_str(line.text()).unwrap();
        assert_eq!(json["effects"]["bookkeeping"], json!(["keep"]), "{secret}");
        assert!(
            !line
                .redacted_at()
                .iter()
                .any(|p| p.starts_with("/effects/bookkeeping")),
            "{secret}: {:?}",
            line.redacted_at()
        );
    }
    let mut c = case(&["t", "count"]);
    c.effects
        .extra
        .insert("bookkeeping".into(), json!(["stay", {"a": "stay"}]));
    let declared = names(&["T"]);
    let supplied = collect_secret_values(&c.argv, &declared, &env(&[("T", "stay")])).unwrap();
    let line = written_line(&head_with(&c, &declared, &supplied).unwrap(), &supplied);
    let json: Value = serde_json::from_str(line.text()).unwrap();
    assert_eq!(
        json["effects"]["bookkeeping"],
        json!(["[redacted]", {"a": "[redacted]"}])
    );
    for pointer in ["/effects/bookkeeping/0", "/effects/bookkeeping/1/a"] {
        assert!(line.redacted_at().iter().any(|p| p == pointer), "{pointer}");
    }
}

#[test]
fn a_head_is_written_only_against_the_state_it_was_built_from() {
    let mut c = case(&["t", "count"]);
    c.effects.reads = Some(strings(&["src/netrc-s3cret-token"]));
    let declared = names(&["netrc"]);
    // The head is built before the credential joins the set.
    let before = collect_secret_values(&c.argv, &declared, &env(&[])).unwrap();
    let h = head_with(&c, &declared, &before).unwrap();
    let after = before
        .clone()
        .with_credentials([("netrc", "netrc-s3cret-token")]);
    let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
    let run = RunId::generate(&mut clock, &mut MemoryRandomness::from_seed(1));
    let mut w = LineWriter::new(run, after.values().clone());
    let first =
        Record::parse(r#"{"event":"run","_schema":{"id":"x.start","version":"1.0.0"}}"#).unwrap();
    w.line(&mut clock, &first, &Scrub::Writer { verbatim: &[] })
        .unwrap();
    // Refused, and no `seq` was taken: the next line is still seq 1.
    assert_eq!(
        h.line(&mut w, &mut clock, &after).unwrap_err(),
        parley_vous_core::write::Refusal::SecretsDiffer
    );
    // The same head with the state it was built from is refused too, because the writer scrubs
    // with other values: the writer's own values are checked, not only the state passed in.
    assert_eq!(
        h.line(&mut w, &mut clock, &before).unwrap_err(),
        parley_vous_core::write::Refusal::SecretsDiffer
    );
    // Rebuilt with the writer's set, it is written, scrubbed, as seq 1.
    let h = head_with(&c, &declared, &after).unwrap();
    let line = h.line(&mut w, &mut clock, &after).unwrap();
    assert_eq!(line.seq(), 1);
    assert!(
        !line.text().contains("netrc-s3cret-token"),
        "{}",
        line.text()
    );
    assert!(line.redacted_at().iter().any(|p| p == "/effects/reads/0"));
}

#[test]
fn a_source_that_supplies_a_value_already_known_still_makes_a_stale_head_refused() {
    let c = case(&["t", "count"]);
    let declared = names(&["TOKEN", "netrc"]);
    let e = env(&[("TOKEN", "same-s3cret")]);
    // The head is built before netrc supplies the value TOKEN already carries: the set of values
    // does not change, `redacted.sources` would.
    let before = collect_secret_values(&c.argv, &declared, &e).unwrap();
    let h = head_with(&c, &declared, &before).unwrap();
    let after = before.clone().with_credentials([("netrc", "same-s3cret")]);
    assert_eq!(before.values(), after.values());
    let mut clock = MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
    let run = RunId::generate(&mut clock, &mut MemoryRandomness::from_seed(1));
    let mut w = LineWriter::new(run, after.values().clone());
    let first =
        Record::parse(r#"{"event":"run","_schema":{"id":"x.start","version":"1.0.0"}}"#).unwrap();
    w.line(&mut clock, &first, &Scrub::Writer { verbatim: &[] })
        .unwrap();
    assert_eq!(
        h.line(&mut w, &mut clock, &after).unwrap_err(),
        parley_vous_core::write::Refusal::SecretsDiffer
    );
    let h = head_with(&c, &declared, &after).unwrap();
    let line = h.line(&mut w, &mut clock, &after).unwrap();
    assert_eq!(line.seq(), 1);
    let json: Value = serde_json::from_str(line.text()).unwrap();
    assert_eq!(json["redacted"]["sources"], json!(["netrc"]));
    assert_eq!(json["redacted"]["env"], json!(["TOKEN"]));
}

#[test]
fn a_redaction_pointer_that_escaping_would_make_a_secret_refuses_the_head() {
    let mut c = case(&["t", "count"]);
    c.resolved
        .insert("token/suffix".into(), json!("token~1suffix"));
    let declared = names(&["T"]);
    let e = env(&[("T", "token~1suffix")]);
    let supplied = collect_secret_values(&c.argv, &declared, &e).unwrap();
    assert_eq!(
        head_with(&c, &declared, &supplied).unwrap_err(),
        parley_vous_core::write::Refusal::PointerCarriesSecret
    );
}

#[test]
fn a_secret_that_is_a_letter_of_a_flag_name_leaves_the_flag_name_alone() {
    let argv = strings(&["t", "--token", "e", "x"]);
    let (out, indexes) = redact_argv(&argv, &SecretSet::new(["e"]), names(&["--token"]).flags());
    assert_eq!(out, strings(&["t", "--token", "[redacted]", "x"]));
    assert_eq!(indexes, vec![2]);
}

#[test]
fn a_secret_inside_the_writers_own_pointer_text_beside_a_tool_key_is_allowed() {
    // `ects` is in `effects`, next to the tool's key `pin` and not over it.
    let mut c = case(&["t", "count"]);
    c.effects.extra.insert("pin".into(), json!("hunter2"));
    let declared = names(&["T_A", "T_B"]);
    let e = env(&[("T_A", "hunter2"), ("T_B", "ects")]);
    let supplied = collect_secret_values(&c.argv, &declared, &e).unwrap();
    let line = written_line(&head_with(&c, &declared, &supplied).unwrap(), &supplied);
    let json: Value = serde_json::from_str(line.text()).unwrap();
    assert_eq!(json["effects"]["pin"], "[redacted]");
    assert!(line.redacted_at().iter().any(|p| p == "/effects/pin"));
}

#[test]
fn a_secret_that_overlaps_a_tool_key_in_a_pointer_refuses_the_head() {
    // `s/pin` spans the writer's `/` and the tool's key.
    let mut c = case(&["t", "count"]);
    c.effects.extra.insert("pin".into(), json!("hunter2"));
    let declared = names(&["T_A", "T_B"]);
    let e = env(&[("T_A", "hunter2"), ("T_B", "s/pin")]);
    let supplied = collect_secret_values(&c.argv, &declared, &e).unwrap();
    assert_eq!(
        head_with(&c, &declared, &supplied).unwrap_err(),
        parley_vous_core::write::Refusal::PointerCarriesSecret
    );
}

#[test]
fn a_secret_that_crosses_the_markers_edge_in_a_pointer_refuses_the_head() {
    // The key `xTOKEN` is scrubbed to `x[redacted]` and the pointer is `/x[redacted]`: the second
    // declared value, `x[redacted]`, is that text, and it is the tool's key.
    let mut c = case(&["t", "count"]);
    c.resolved.insert("xTOKEN".into(), json!("v"));
    let declared = names(&["T_A", "T_B"]);
    let e = env(&[("T_A", "TOKEN"), ("T_B", "x[redacted]")]);
    let supplied = collect_secret_values(&c.argv, &declared, &e).unwrap();
    assert_eq!(
        head_with(&c, &declared, &supplied).unwrap_err(),
        parley_vous_core::write::Refusal::PointerCarriesSecret
    );
    // A secret wholly inside the marker, `red`, is no leak.
    let e = env(&[("T_A", "TOKEN"), ("T_B", "red")]);
    let supplied = collect_secret_values(&c.argv, &declared, &e).unwrap();
    assert!(head_with(&c, &declared, &supplied).is_ok());
}
