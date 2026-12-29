//! `--human` and `--humanize` prose rendering for the `parley-vous` CLI (`query` and `open`,
//! flyingrobots/parley-vous#138).
//!
//! Spec §1.2, §1.6, §3.2, §3.4 and Open Question 4 (RFC 0001 C11): `--human` / `--humanize`
//! post-composes human prose onto the authoritative records without changing the receipt, which
//! remains canonical JSON Lines valid against shipped schemas.
#![cfg(unix)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

use nix::unistd::{Uid, User};
use parley_vous::bridge::{
    AuthoritySelectionInput, AuthoritySelectionKind, EmitRequest, HostAuthorityInput,
    HostAuthorityKind, ReadAuthority, SourceSelectionInput, StartConfiguration, ToolDeclaration,
};
use parley_vous::host_context::HOST_CONFIG_RELATIVE_PATH;
use parley_vous::messages::from_line;
use parley_vous::port::{StreamError, StreamName, Streams};
use parley_vous::read::{Validation, Validator};
use parley_vous::{Adapter, AdapterError};
use serde_json::Value;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const SEED: &str = "PARLEY_VOUS_CLI_HUMAN_TEST_SEED";
const AUTH_ARGS: &str = "PARLEY_VOUS_CLI_HUMAN_TEST_AUTH_ARGS";
const AUTH_STDOUT: &str = "PARLEY_VOUS_CLI_HUMAN_TEST_AUTH_STDOUT";
const AUTH_STDERR: &str = "PARLEY_VOUS_CLI_HUMAN_TEST_AUTH_STDERR";
const AUTH_STATUS: &str = "PARLEY_VOUS_CLI_HUMAN_TEST_AUTH_STATUS";
const AUTH_BROKEN_STDOUT: &str = "PARLEY_VOUS_CLI_HUMAN_TEST_BROKEN_STDOUT";
const AUTH_BROKEN_STDERR: &str = "PARLEY_VOUS_CLI_HUMAN_TEST_BROKEN_STDERR";

#[derive(Debug)]
struct RawOutput {
    status: Option<i32>,
    stdout: String,
    stderr: String,
}

struct Scene {
    root: tempfile::TempDir,
}

impl Scene {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        for dir in ["work", "home", "state"] {
            std::fs::create_dir(root.path().join(dir)).unwrap();
        }
        Self { root }
    }

    fn dir(&self, name: &str) -> PathBuf {
        std::fs::canonicalize(self.root.path().join(name)).unwrap()
    }

    fn command(&self, program: &Path) -> Command {
        let mut command = Command::new(program);
        command
            .current_dir(self.dir("work"))
            .env_clear()
            .env("HOME", self.dir("home"))
            .env("XDG_STATE_HOME", self.dir("state"));
        command
    }

    fn cli_binary_raw(&self, args: &[&str]) -> RawOutput {
        let output = self
            .command(Path::new(env!("CARGO_BIN_EXE_parley-vous")))
            .args(args)
            .output()
            .unwrap();
        RawOutput {
            status: output.status.code(),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        }
    }

    fn cli_raw_with_pipes(
        &self,
        args: &[&str],
        broken_stdout: bool,
        broken_stderr: bool,
    ) -> RawOutput {
        let capture = tempfile::tempdir().unwrap();
        let out_path = capture.path().join("stdout");
        let err_path = capture.path().join("stderr");
        let status_path = capture.path().join("status");
        let mut command = self.command(&std::env::current_exe().unwrap());
        command
            .args(["--exact", "the_authorized_cli_human_child"])
            .env(AUTH_ARGS, serde_json::to_string(args).unwrap())
            .env(AUTH_STDOUT, &out_path)
            .env(AUTH_STDERR, &err_path)
            .env(AUTH_STATUS, &status_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if broken_stdout {
            command.env(AUTH_BROKEN_STDOUT, "1");
        }
        if broken_stderr {
            command.env(AUTH_BROKEN_STDERR, "1");
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "authorized cli human child failed");
        let stdout_bytes = std::fs::read(&out_path).unwrap_or_default();
        let stderr_bytes = std::fs::read(&err_path).unwrap_or_default();
        let status_text = std::fs::read_to_string(&status_path).unwrap();
        RawOutput {
            status: Some(status_text.trim().parse::<i32>().unwrap()),
            stdout: String::from_utf8(stdout_bytes).unwrap(),
            stderr: String::from_utf8(stderr_bytes).unwrap(),
        }
    }

    fn cli_raw(&self, args: &[&str]) -> RawOutput {
        self.cli_raw_with_pipes(args, false, false)
    }

    fn seed(&self) -> String {
        let output = self
            .command(&std::env::current_exe().unwrap())
            .args(["--exact", "the_seed_child_writes_one_sample_run"])
            .env(SEED, "1")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
        let heads: Vec<Value> = self
            .receipts()
            .iter()
            .map(|receipt| receipt[0].clone())
            .filter(|head| head["tool"] == "sample")
            .collect();
        assert_eq!(heads.len(), 1, "{heads:?}");
        heads[0]["run"].as_str().unwrap().to_owned()
    }

    fn receipts(&self) -> Vec<Vec<Value>> {
        let dir = self.dir("work").join(".parley-vous/receipts");
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Vec::new();
        };
        entries
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|e| e == "jsonl"))
            .map(|path| {
                std::fs::read_to_string(path)
                    .unwrap()
                    .lines()
                    .map(|line| from_line::<Value>(line).unwrap())
                    .collect()
            })
            .collect()
    }
}

#[test]
fn the_authorized_cli_human_child() -> Result<(), Box<dyn std::error::Error>> {
    struct CaptureStreams {
        stdout: Vec<u8>,
        stderr: Vec<u8>,
        broken_stdout: bool,
        broken_stderr: bool,
    }
    impl Streams for CaptureStreams {
        fn write(&mut self, stream: StreamName, bytes: &[u8]) -> Result<(), StreamError> {
            let broken = match stream {
                StreamName::Stdout => self.broken_stdout,
                StreamName::Stderr => self.broken_stderr,
            };
            if broken {
                let (reader, mut writer) =
                    std::io::pipe().map_err(|e| StreamError::new(stream, e.to_string()))?;
                drop(reader);
                return writer
                    .write_all(bytes)
                    .map_err(|e| StreamError::new(stream, e.to_string()));
            }
            match stream {
                StreamName::Stdout => self.stdout.extend_from_slice(bytes),
                StreamName::Stderr => self.stderr.extend_from_slice(bytes),
            }
            Ok(())
        }
    }

    let Some(raw_args) = std::env::var_os(AUTH_ARGS) else {
        return Ok(());
    };
    let args: Vec<String> = serde_json::from_str(&raw_args.to_string_lossy())?;
    let authority = ReadAuthority {
        selection: AuthoritySelectionInput {
            kind: AuthoritySelectionKind::Named,
            id: Some("local-user".to_owned()),
            version: Some("1.0.0".to_owned()),
        },
        host: HostAuthorityInput {
            kind: HostAuthorityKind::Established,
            sources: None,
            allow_env_vars: None,
            allow_builtin_discovery: Some(true),
            reason: None,
        },
        sources: SourceSelectionInput {
            explicit_sources: None,
            env_var: None,
            builtin_discovery: Some(true),
        },
    };
    let mut streams = CaptureStreams {
        stdout: Vec::new(),
        stderr: Vec::new(),
        broken_stdout: std::env::var_os(AUTH_BROKEN_STDOUT).is_some(),
        broken_stderr: std::env::var_os(AUTH_BROKEN_STDERR).is_some(),
    };
    let status =
        parley_vous::cli::run_argv_with_authority_and_streams(args, &authority, &mut streams);
    std::fs::write(std::env::var_os(AUTH_STDOUT).unwrap(), &streams.stdout)?;
    std::fs::write(std::env::var_os(AUTH_STDERR).unwrap(), &streams.stderr)?;
    std::fs::write(std::env::var_os(AUTH_STATUS).unwrap(), status.to_string())?;
    Ok(())
}

fn passwd_home_config_path() -> PathBuf {
    let euid = rustix::process::geteuid().as_raw();
    let entry = User::from_uid(Uid::from_raw(euid))
        .expect("getpwuid_r")
        .expect("current euid has passwd entry");
    entry.dir.join(HOST_CONFIG_RELATIVE_PATH)
}

#[test]
fn query_human_without_host_config_renders_authority_refusal_on_stderr_and_exits_3() {
    if passwd_home_config_path().exists() {
        return;
    }
    let scene = Scene::new();
    let out = scene.cli_binary_raw(&[
        "query",
        "--human",
        "--asker",
        "cli-test",
        "--view",
        "everything",
    ]);
    assert_eq!(out.status, Some(3), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert!(!out.stderr.trim_start().starts_with('{'), "{}", out.stderr);
    assert!(
        out.stderr.contains("authority.policy_not_applicable"),
        "{}",
        out.stderr
    );
    assert!(out.stderr.contains("host.json"), "{}", out.stderr);
    assert!(scene.receipts().is_empty(), "refusal must leave no receipt");
}

#[test]
fn the_seed_child_writes_one_sample_run() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::var_os(SEED).is_none() {
        return Ok(());
    }
    let tool: ToolDeclaration = from_line(
        r#"{"tool":"sample","version":"1.0.0","commands":[{"name":"count","intent":"count one value","effects":{"reads":[],"writes":[],"network":false,"idempotent":true},"secrets":[],"emits":[{"id":"sample.result","version":"1.0.0","schema":{"type":"object"}}]}]}"#,
    )?;
    let config: StartConfiguration = from_line(r#"{"argv":["count"]}"#)?;
    let result: EmitRequest = from_line(
        r#"{"record":{"event":"result","value":7,"_schema":{"id":"sample.result","version":"1.0.0"}},"route":"stdout"}"#,
    )?;
    let mut adapter = Adapter::new()?;
    let handled = adapter.run(&tool, &config, |api, run| -> Result<u8, AdapterError> {
        api.emit(run, &result)?;
        Ok(0)
    })?;
    assert_eq!(handled.end.and_then(|end| end.status), Some(0));
    Ok(())
}

#[test]
fn query_human_renders_prose_and_keeps_canonical_json_receipt() {
    let scene = Scene::new();
    let sample = scene.seed();
    let out = scene.cli_raw(&[
        "query",
        "--human",
        "--asker",
        "cli-test",
        "--task",
        "audit-1",
        "--view",
        "everything",
    ]);
    assert_eq!(out.status, Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    // Prose, not raw JSON Lines.
    assert!(
        !out.stdout.trim_start().starts_with('{'),
        "expected prose, got: {}",
        out.stdout
    );
    assert!(out.stdout.contains("everything"), "{}", out.stdout);
    assert!(out.stdout.contains("cli-test"), "{}", out.stdout);
    assert!(out.stdout.contains("audit-1"), "{}", out.stdout);
    assert!(out.stdout.contains(&sample), "{}", out.stdout);
    assert!(out.stdout.contains("sample"), "{}", out.stdout);

    // The read's own receipt stays canonical JSON Lines and every line validates.
    let read_receipts: Vec<Vec<Value>> = scene
        .receipts()
        .into_iter()
        .filter(|r| r[0]["tool"] == "parley-vous")
        .collect();
    assert_eq!(read_receipts.len(), 1, "{read_receipts:?}");
    let validator = Validator::shipped();
    for line in &read_receipts[0] {
        let verdict = validator.validate(line);
        assert!(
            matches!(verdict, Validation::Validated { .. }),
            "{verdict:?}: {line}"
        );
    }
}

#[test]
fn query_humanize_alias_renders_identical_prose_shape() {
    let scene = Scene::new();
    let sample = scene.seed();
    let out = scene.cli_raw(&[
        "query",
        "--humanize",
        "--asker",
        "cli-test",
        "--view",
        "what-ran",
    ]);
    assert_eq!(out.status, Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    assert!(!out.stdout.trim_start().starts_with('{'), "{}", out.stdout);
    assert!(out.stdout.contains("what-ran"), "{}", out.stdout);
    assert!(out.stdout.contains(&sample), "{}", out.stdout);
}

#[test]
fn open_human_renders_opened_and_missing_records_as_prose_with_canonical_receipt() {
    let scene = Scene::new();
    let sample = scene.seed();
    let existing = format!("{sample}:1");
    let missing = format!("{sample}:999");
    let out = scene.cli_raw(&[
        "open",
        "--human",
        &existing,
        &missing,
        "--asker",
        "cli-test",
        "--view",
        "everything",
    ]);
    assert_eq!(out.status, Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    assert!(!out.stdout.trim_start().starts_with('{'), "{}", out.stdout);
    assert!(out.stdout.contains(&existing), "{}", out.stdout);
    assert!(out.stdout.contains("opened"), "{}", out.stdout);
    assert!(out.stdout.contains(&missing), "{}", out.stdout);
    assert!(out.stdout.contains("seq_not_found"), "{}", out.stdout);

    // Receipt stays canonical JSON Lines.
    let read_receipts: Vec<Vec<Value>> = scene
        .receipts()
        .into_iter()
        .filter(|r| r[0]["tool"] == "parley-vous")
        .collect();
    assert_eq!(read_receipts.len(), 1, "{read_receipts:?}");
    let validator = Validator::shipped();
    for line in &read_receipts[0] {
        let verdict = validator.validate(line);
        assert!(
            matches!(verdict, Validation::Validated { .. }),
            "{verdict:?}: {line}"
        );
    }
}

#[test]
fn query_human_declined_on_budget_renders_prose_error_and_exits_2() {
    let scene = Scene::new();
    scene.seed();
    let out = scene.cli_raw(&[
        "query",
        "--human",
        "--asker",
        "cli-test",
        "--view",
        "everything",
        "--bytes",
        "1",
    ]);
    assert_eq!(out.status, Some(2), "{out:?}");
    assert!(!out.stderr.trim_start().starts_with('{'), "{}", out.stderr);
    assert!(out.stderr.contains("query.over_budget"), "{}", out.stderr);
    assert!(out.stdout.contains("status 2"), "{}", out.stdout);
}

#[test]
fn query_human_startup_refusal_renders_prose_on_stderr_and_exits_3_or_4_on_broken_pipe() {
    let scene = Scene::new();
    let out = scene.cli_raw(&[
        "query",
        "--human",
        "--asker",
        "cli-test",
        "--view",
        "no-such-view",
    ]);
    assert_eq!(out.status, Some(3), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert!(!out.stderr.trim_start().starts_with('{'), "{}", out.stderr);
    assert!(
        out.stderr.contains("startup.query_refused"),
        "{}",
        out.stderr
    );
    assert!(out.stderr.contains("query.view_unknown"), "{}", out.stderr);
    assert!(out.stderr.contains("what-ran"), "{}", out.stderr);
    assert!(scene.receipts().is_empty(), "refusal must leave no receipt");

    let broken = scene.cli_raw_with_pipes(
        &[
            "query",
            "--human",
            "--asker",
            "cli-test",
            "--view",
            "no-such-view",
        ],
        false,
        true,
    );
    assert_eq!(broken.status, Some(4));
}

#[test]
fn query_human_broken_stdout_pipe_exits_with_sink_failure_status_4() {
    let scene = Scene::new();
    scene.seed();
    let output = scene.cli_raw_with_pipes(
        &[
            "query",
            "--human",
            "--asker",
            "cli-test",
            "--view",
            "everything",
        ],
        true,
        false,
    );
    assert_eq!(output.status, Some(4));
    let stderr = output.stderr;
    assert!(!stderr.trim_start().starts_with('{'), "{stderr}");
    assert!(stderr.contains("sink.stdout_failed"), "{stderr}");
}

#[test]
fn open_human_broken_stdout_pipe_exits_with_sink_failure_status_4() {
    let scene = Scene::new();
    let sample = scene.seed();
    let existing = format!("{sample}:1");
    let output = scene.cli_raw_with_pipes(
        &[
            "open",
            "--human",
            &existing,
            "--asker",
            "cli-test",
            "--view",
            "everything",
        ],
        true,
        false,
    );
    assert_eq!(output.status, Some(4));
}

#[test]
fn query_human_with_dry_run_refuses_in_prose_and_exits_3() {
    let scene = Scene::new();
    let out = scene.cli_raw(&[
        "query",
        "--human",
        "--dry-run",
        "--asker",
        "cli-test",
        "--view",
        "everything",
    ]);
    assert_eq!(out.status, Some(3), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert!(!out.stderr.trim_start().starts_with('{'), "{}", out.stderr);
    assert!(out.stderr.contains("--dry-run"), "{}", out.stderr);
    assert!(scene.receipts().is_empty(), "refusal must leave no receipt");
}

#[test]
fn open_human_over_budget_renders_over_budget_outcome_in_prose() {
    let scene = Scene::new();
    let sample = scene.seed();
    let existing = format!("{sample}:1");
    let out = scene.cli_raw(&[
        "open",
        "--human",
        &existing,
        "--asker",
        "cli-test",
        "--view",
        "everything",
        "--bytes",
        "1",
    ]);
    assert_eq!(out.status, Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    assert!(!out.stdout.trim_start().starts_with('{'), "{}", out.stdout);
    assert!(out.stdout.contains(&existing), "{}", out.stdout);
    assert!(out.stdout.contains("over_budget"), "{}", out.stdout);
}

#[test]
fn discovery_help_with_human_renders_prose_and_exits_0() {
    let scene = Scene::new();
    let out = scene.cli_raw(&["query", "--help", "--human"]);
    assert_eq!(out.status, Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    assert!(!out.stdout.trim_start().starts_with('{'), "{}", out.stdout);
    assert!(out.stdout.contains("query"), "{}", out.stdout);
}

fn find_tally_step(receipts: &[Vec<Value>]) -> Value {
    let read_receipt = receipts
        .iter()
        .find(|r| r[0]["tool"] == "parley-vous")
        .expect("read receipt");
    read_receipt
        .iter()
        .find(|line| line["event"] == "receipt.step" && line["detail"].get("loss_bound").is_some())
        .cloned()
        .expect("tally receipt.step carrying loss_bound")
}

#[test]
fn query_human_states_coverage_coordinates_and_snapshot_limitation() {
    let scene = Scene::new();
    scene.seed();
    let out = scene.cli_raw(&[
        "query",
        "--human",
        "--asker",
        "cli-test",
        "--view",
        "everything",
    ]);
    assert_eq!(out.status, Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let text = &out.stdout;
    assert!(text.contains("window: writer_t "), "{text}");
    assert!(text.contains("coverage: whole "), "{text}");
    assert!(text.contains("scope=window"), "{text}");
    assert!(text.contains("basis=listing"), "{text}");
    assert!(text.contains("inventory=established"), "{text}");
    assert!(text.contains("stable=unknown"), "{text}");
    assert!(text.contains("sources="), "{text}");
    assert!(
        text.contains("every enumerated record was examined"),
        "{text}"
    );
    assert!(
        text.contains("stable snapshot was not established"),
        "{text}"
    );
    assert!(text.contains("authority:"), "{text}");
    assert!(text.contains("disclosure=authorized_scope"), "{text}");
    assert!(
        text.contains("loss: none_in_scope (scope=window, basis=listing)"),
        "{text}"
    );
    assert!(
        !text.to_ascii_lowercase().contains("complete history"),
        "{text}"
    );
    assert!(
        !text.to_ascii_lowercase().contains("nothing lost"),
        "{text}"
    );
    assert!(!text.contains("not validated"), "{text}");

    let step = find_tally_step(&scene.receipts());
    let detail = &step["detail"];
    assert_eq!(detail["loss_bound"], "none_in_scope");
    assert_eq!(detail["coverage"]["scope"], "window");
    assert_eq!(detail["coverage"]["basis"], "listing");
    assert_eq!(detail["coverage"]["inventory"], "established");
    assert_eq!(detail["coverage"]["examined"], "whole");
    assert_eq!(detail["evidence"]["stable"], "unknown");
    assert!(detail["evidence"]["sources"].is_array(), "{detail}");
    assert_eq!(detail["window"]["axis"], "writer_t");
    assert!(detail["window"]["from"].is_number(), "{detail}");
    assert!(detail["window"]["to"].is_number(), "{detail}");
    assert_eq!(detail["authority"]["disclosure"], "authorized_scope");
    assert!(
        detail.get("validation").is_none(),
        "validation should be omitted when unvalidated == 0: {detail}"
    );
}

#[test]
fn query_human_states_unvalidated_count_when_nonzero() {
    let scene = Scene::new();
    let receipts_dir = scene.dir("work").join(".parley-vous/receipts");
    std::fs::create_dir_all(&receipts_dir).unwrap();
    let run = "01M81NYC9E28S33150VJB61002";
    let receipt = format!(
        concat!(
            "{{\"event\":\"receipt.head\",\"t\":1767225600000,\"seq\":1,\"run\":\"{run}\",\"producer\":{{\"tool\":\"t\",\"v\":\"0.0.1\",\"hostname\":\"localhost\"}},\"tool\":\"t\",\"v\":\"0.0.1\",\"inv\":\"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\",\"inv_derivation\":\"parley-vous/1\",\"argv\":[\"t\",\"count\"],\"resolved\":{{\"command\":\"count\"}},\"inputs\":[],\"effects\":{{\"reads\":[],\"writes\":[],\"network\":false,\"idempotent\":true}},\"_schema\":{{\"id\":\"parley-vous.receipt.head\",\"version\":\"1.0.0\"}}}}\n",
            "{{\"event\":\"warning\",\"t\":1767225600005,\"seq\":2,\"run\":\"{run}\",\"producer\":{{\"tool\":\"t\",\"v\":\"0.0.1\",\"hostname\":\"localhost\"}},\"code\":\"tool.notice\",\"problem\":\"future schema version warning\",\"_schema\":{{\"id\":\"parley-vous.warning\",\"version\":\"99.0.0\"}}}}\n",
            "{{\"event\":\"end\",\"t\":1767225600010,\"seq\":3,\"run\":\"{run}\",\"producer\":{{\"tool\":\"t\",\"v\":\"0.0.1\",\"hostname\":\"localhost\"}},\"status\":0,\"receipt\":\"/work/site/.parley-vous/receipts/{run}.jsonl\",\"redacted\":false,\"_schema\":{{\"id\":\"parley-vous.end\",\"version\":\"1.0.0\"}}}}\n"
        ),
        run = run
    );
    std::fs::write(receipts_dir.join(format!("{run}.jsonl")), receipt).unwrap();

    let out = scene.cli_raw(&[
        "query",
        "--human",
        "--asker",
        "cli-test",
        "--view",
        "everything",
    ]);
    assert_eq!(out.status, Some(0), "{out:?}");
    let text = &out.stdout;
    assert!(text.contains("coverage: whole "), "{text}");
    assert!(
        text.contains("every enumerated record was examined"),
        "{text}"
    );
    assert!(
        text.contains("stable snapshot was not established"),
        "{text}"
    );
    assert!(
        text.contains("validation: 1 record(s) not validated"),
        "{text}"
    );
    assert!(
        text.contains("loss: none_in_scope (scope=window, basis=listing)"),
        "{text}"
    );
    assert!(
        !text.to_ascii_lowercase().contains("complete history"),
        "{text}"
    );
    assert!(
        !text.to_ascii_lowercase().contains("nothing lost"),
        "{text}"
    );

    let step = find_tally_step(&scene.receipts());
    assert_eq!(step["detail"]["validation"]["unvalidated"], 1);
}

fn seed_outcome_receipt(
    dir: &Path,
    run: &str,
    base_t: u64,
    with_error: bool,
    end_status: u64,
    end_version: &str,
) {
    let head = format!(
        "{{\"event\":\"receipt.head\",\"t\":{base_t},\"seq\":1,\"run\":\"{run}\",\"producer\":{{\"tool\":\"t\",\"v\":\"0.0.1\",\"hostname\":\"localhost\"}},\"tool\":\"t\",\"v\":\"0.0.1\",\"argv\":[\"t\",\"run\"],\"resolved\":{{\"command\":\"run\"}},\"inputs\":[],\"effects\":{{\"reads\":[],\"writes\":[],\"network\":false,\"idempotent\":true}},\"_schema\":{{\"id\":\"parley-vous.receipt.head\",\"version\":\"1.0.0\"}}}}"
    );
    let mut lines = vec![head];
    let mut seq = 2_u64;
    if with_error {
        lines.push(format!(
            "{{\"event\":\"error\",\"t\":{},\"seq\":{seq},\"run\":\"{run}\",\"producer\":{{\"tool\":\"t\",\"v\":\"0.0.1\",\"hostname\":\"localhost\"}},\"code\":\"tool.boom\",\"problem\":\"failed\",\"_schema\":{{\"id\":\"parley-vous.error\",\"version\":\"1.0.0\"}}}}",
            base_t + 1
        ));
        seq += 1;
    }
    lines.push(format!(
        "{{\"event\":\"end\",\"t\":{},\"seq\":{seq},\"run\":\"{run}\",\"producer\":{{\"tool\":\"t\",\"v\":\"0.0.1\",\"hostname\":\"localhost\"}},\"status\":{end_status},\"receipt\":\"/work/.parley-vous/receipts/{run}.jsonl\",\"redacted\":false,\"_schema\":{{\"id\":\"parley-vous.end\",\"version\":\"{end_version}\"}}}}",
        base_t + seq
    ));
    std::fs::write(
        dir.join(format!("{run}.jsonl")),
        format!("{}\n", lines.join("\n")),
    )
    .unwrap();
}

#[test]
#[ignore = "red before #826 fix"]
fn query_human_renders_200_reported_and_assessment_outcomes_on_every_run_line() {
    let scene = Scene::new();
    let receipts_dir = scene.dir("work").join(".parley-vous/receipts");
    std::fs::create_dir_all(&receipts_dir).unwrap();

    let runs = [
        (
            "01M826NYC9E28S33150VJB0001",
            1_767_225_600_000_u64,
            false,
            0_u64,
            "1.0.0",
            &["reported=end(0)", "assessment=succeeded"][..],
        ),
        (
            "01M826NYC9E28S33150VJB0002",
            1_767_225_600_010,
            false,
            1,
            "1.0.0",
            &[
                "reported=end(1)",
                "assessment=not_established",
                "tool_defined_status",
            ],
        ),
        (
            "01M826NYC9E28S33150VJB0003",
            1_767_225_600_020,
            true,
            0,
            "1.0.0",
            &[
                "reported=end(0)",
                "assessment=not_established",
                "records_conflict",
            ],
        ),
        (
            "01M826NYC9E28S33150VJB0004",
            1_767_225_600_030,
            true,
            2,
            "1.0.0",
            &["reported=end(2)", "assessment=failed"],
        ),
        (
            "01M826NYC9E28S33150VJB0005",
            1_767_225_600_040,
            false,
            0,
            "99.0.0",
            &[
                "reported=not_interpreted",
                "unread",
                "assessment=not_established",
                "records_not_interpreted",
            ],
        ),
    ];
    for (run, t, with_err, status, ver, _) in runs {
        seed_outcome_receipt(&receipts_dir, run, t, with_err, status, ver);
    }

    let out = scene.cli_raw(&[
        "query",
        "--human",
        "--asker",
        "cli-test",
        "--view",
        "everything",
    ]);
    assert_eq!(out.status, Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");

    for (run, _, _, _, _, expected) in runs {
        let line = out
            .stdout
            .lines()
            .find(|l| l.starts_with(&format!("  {run} ")))
            .unwrap_or_else(|| panic!("missing run line for {run} in:\n{}", out.stdout));
        for needle in expected {
            assert!(
                line.contains(needle),
                "expected {needle:?} on run line for {run}: {line}"
            );
        }
    }
}
