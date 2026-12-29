//! The `parley-vous` command, run as a built binary in a fresh directory whose receipts the
//! crate's own writer made. The oracle for every line is its published schema (spec §1.3, §4.5);
//! for the lines themselves, the core's documented read (`docs/topics/parley-read/core-query.md`,
//! `core-drilldown.md`) and discovery (spec §4.1, §4.2); for refusals and statuses, spec §3.2 and
//! §3.4.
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
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Set by a parent test to make `the_seed_child_writes_one_sample_run` write its run.
const SEED: &str = "PARLEY_VOUS_CLI_TEST_SEED";
/// Set by a parent test to invoke `the_authorized_cli_child` with explicit test authority.
const AUTH_ARGS: &str = "PARLEY_VOUS_CLI_TEST_AUTH_ARGS";
const AUTH_STDOUT: &str = "PARLEY_VOUS_CLI_TEST_AUTH_STDOUT";
const AUTH_STDERR: &str = "PARLEY_VOUS_CLI_TEST_AUTH_STDERR";
const AUTH_STATUS: &str = "PARLEY_VOUS_CLI_TEST_AUTH_STATUS";
const AUTH_BROKEN_STDERR: &str = "PARLEY_VOUS_CLI_TEST_BROKEN_STDERR";

/// What one invocation printed and how it exited.
#[derive(Debug)]
struct Printed {
    status: Option<i32>,
    stdout: Vec<Value>,
    stderr: Vec<Value>,
}

impl Printed {
    fn events(&self) -> Vec<&str> {
        self.stdout
            .iter()
            .map(|line| line["event"].as_str().unwrap())
            .collect()
    }

    fn all(&self) -> impl Iterator<Item = &Value> {
        self.stdout.iter().chain(&self.stderr)
    }
}

/// A fresh working directory with its own home and state directory.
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

    /// Runs the built `parley-vous` binary directly with `args` (real OS host-context check).
    fn cli_binary(&self, args: &[&str]) -> Printed {
        let output = self
            .command(Path::new(env!("CARGO_BIN_EXE_parley-vous")))
            .args(args)
            .output()
            .unwrap();
        Printed {
            status: output.status.code(),
            stdout: lines(&output.stdout),
            stderr: lines(&output.stderr),
        }
    }

    /// Runs the CLI command in an isolated subprocess with an established test host authority.
    fn cli(&self, args: &[&str]) -> Printed {
        let capture = tempfile::tempdir().unwrap();
        let out_path = capture.path().join("stdout");
        let err_path = capture.path().join("stderr");
        let status_path = capture.path().join("status");
        let output = self
            .command(&std::env::current_exe().unwrap())
            .args(["--exact", "the_authorized_cli_child"])
            .env(AUTH_ARGS, serde_json::to_string(args).unwrap())
            .env(AUTH_STDOUT, &out_path)
            .env(AUTH_STDERR, &err_path)
            .env(AUTH_STATUS, &status_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .unwrap();
        assert!(output.status.success(), "authorized cli child failed");
        let stdout_bytes = std::fs::read(&out_path).unwrap_or_default();
        let stderr_bytes = std::fs::read(&err_path).unwrap_or_default();
        let status_text = std::fs::read_to_string(&status_path).unwrap();
        Printed {
            status: Some(status_text.trim().parse::<i32>().unwrap()),
            stdout: lines(&stdout_bytes),
            stderr: lines(&stderr_bytes),
        }
    }

    /// Runs the CLI command with an established test host authority and a closed stderr pipe.
    fn cli_broken_stderr(&self, args: &[&str]) -> i32 {
        let capture = tempfile::tempdir().unwrap();
        let out_path = capture.path().join("stdout");
        let err_path = capture.path().join("stderr");
        let status_path = capture.path().join("status");
        let output = self
            .command(&std::env::current_exe().unwrap())
            .args(["--exact", "the_authorized_cli_child"])
            .env(AUTH_ARGS, serde_json::to_string(args).unwrap())
            .env(AUTH_STDOUT, &out_path)
            .env(AUTH_STDERR, &err_path)
            .env(AUTH_STATUS, &status_path)
            .env(AUTH_BROKEN_STDERR, "1")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .unwrap();
        assert!(output.status.success(), "authorized cli child failed");
        let status_text = std::fs::read_to_string(&status_path).unwrap();
        status_text.trim().parse::<i32>().unwrap()
    }

    /// Has the crate's writer record one run of a sample tool here, and returns its run id.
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

    /// Every receipt in the working directory's receipt directory, each as its lines.
    fn receipts(&self) -> Vec<Vec<Value>> {
        let dir = self.dir("work").join(".parley-vous/receipts");
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Vec::new();
        };
        entries
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|e| e == "jsonl"))
            .map(|path| lines(&std::fs::read(path).unwrap()))
            .collect()
    }
}

fn lines(bytes: &[u8]) -> Vec<Value> {
    std::str::from_utf8(bytes)
        .unwrap()
        .lines()
        .map(|line| from_line::<Value>(line).unwrap_or_else(|e| panic!("{e}: {line:?}")))
        .collect()
}

fn pair(line: &Value) -> (String, String) {
    let schema = &line["_schema"];
    (
        schema["id"].as_str().unwrap().to_owned(),
        schema["version"].as_str().unwrap().to_owned(),
    )
}

/// Every line validates, in full, against the published schema for its exact pair.
fn assert_every_line_validates<'a>(lines: impl IntoIterator<Item = &'a Value>) -> usize {
    let validator = Validator::shipped();
    let mut count = 0;
    for line in lines {
        let verdict = validator.validate(line);
        assert!(
            matches!(verdict, Validation::Validated { .. }),
            "{verdict:?}: {line}"
        );
        count += 1;
    }
    count
}

#[test]
fn the_authorized_cli_child() -> Result<(), Box<dyn std::error::Error>> {
    struct CaptureStreams {
        stdout: Vec<u8>,
        stderr: Vec<u8>,
        broken_stderr: bool,
    }
    impl Streams for CaptureStreams {
        fn write(&mut self, stream: StreamName, bytes: &[u8]) -> Result<(), StreamError> {
            match stream {
                StreamName::Stdout => {
                    self.stdout.extend_from_slice(bytes);
                    Ok(())
                }
                StreamName::Stderr => {
                    if self.broken_stderr {
                        let (reader, mut writer) =
                            std::io::pipe().map_err(|e| StreamError::new(stream, e.to_string()))?;
                        drop(reader);
                        writer
                            .write_all(bytes)
                            .map_err(|e| StreamError::new(stream, e.to_string()))
                    } else {
                        self.stderr.extend_from_slice(bytes);
                        Ok(())
                    }
                }
            }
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
fn query_and_open_without_host_config_refuse_through_startup_failure_lifecycle() {
    if passwd_home_config_path().exists() {
        return;
    }
    let scene = Scene::new();
    for args in [
        &["query", "--asker", "cli-test", "--view", "everything"][..],
        &[
            "open",
            "01M81NYC9E28S33150VJB00001:1",
            "--asker",
            "cli-test",
            "--view",
            "everything",
        ][..],
    ] {
        let printed = scene.cli_binary(args);
        assert_startup_failure(&scene, &printed, "startup.query_refused");
        assert_eq!(assert_every_line_validates(printed.all()), 1);
        let line = &printed.stderr[0];
        let problem = line["problem"].as_str().unwrap();
        let remedy = line["remedy"].as_str().unwrap();
        assert!(
            problem.contains("authority.policy_not_applicable"),
            "{args:?}: {line}"
        );
        assert!(remedy.contains("host.json"), "{args:?}: {line}");
    }
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let status = scene
        .command(Path::new(env!("CARGO_BIN_EXE_parley-vous")))
        .args(["query", "--asker", "cli-test", "--view", "everything"])
        .stderr(writer)
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(4));
}

#[test]
fn the_seed_child_writes_one_sample_run() -> Result<(), Box<dyn std::error::Error>> {
    // A child of `Scene::seed`, in the scene's directory; nothing to do in an ordinary run.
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
fn query_prints_the_reads_lines_under_its_own_name_and_exits_with_the_reads_status() {
    let scene = Scene::new();
    let sample = scene.seed();
    let printed = scene.cli(&["query", "--asker", "cli-test", "--view", "everything"]);
    assert_eq!(printed.status, Some(0), "{printed:?}");
    // core-query.md step 3 and core-digest.md step 8: what a read writes to stdout.
    assert_eq!(
        printed.events(),
        ["run", "query", "lens", "end"],
        "{printed:?}"
    );
    assert!(printed.stderr.is_empty(), "{printed:?}");
    let bootstrap = &printed.stdout[0];
    assert_eq!(bootstrap["tool"], "parley-vous");
    assert_eq!(bootstrap["v"], env!("CARGO_PKG_VERSION"));
    let query = &printed.stdout[1];
    assert_eq!(query["asker"]["tool"], "cli-test");
    assert_eq!(query["view"], "everything");
    // The default window is the whole history: every time a line can carry (spec §1.5).
    assert_eq!(
        query["window"],
        json!({"axis": "writer_t", "from": 0, "to": 9_007_199_254_740_991_u64})
    );
    let lens = &printed.stdout[2];
    let named: BTreeSet<&str> = lens["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["run"].as_str().unwrap())
        .collect();
    assert_eq!(named, BTreeSet::from([sample.as_str()]), "{lens}");
    assert_eq!(printed.stdout[3]["status"], 0);
}

#[test]
fn query_passes_the_window_budget_fold_note_and_task_to_the_read() {
    let scene = Scene::new();
    scene.seed();
    let printed = scene.cli(&[
        "query",
        "--asker",
        "cli-test",
        "--task",
        "t-1",
        "--view",
        "what-ran",
        "--from",
        "5",
        "--to",
        "9",
        "--records",
        "3",
        "--bytes",
        "4096",
        "--ms",
        "60000",
        "--fold",
        "false",
        "--note",
        "why it ran",
    ]);
    assert_eq!(printed.status, Some(0), "{printed:?}");
    let query = &printed.stdout[1];
    assert_eq!(query["event"], "query");
    assert_eq!(query["asker"]["task"], "t-1");
    assert_eq!(query["view"], "what-ran");
    assert_eq!(
        query["window"],
        json!({"axis": "writer_t", "from": 5, "to": 9})
    );
    assert_eq!(
        query["budget"],
        json!({"records": 3, "bytes": 4096, "ms": 60000})
    );
    assert_eq!(query["fold"], false);
    assert_eq!(query["note"], "why it ran");
}

#[test]
fn open_opens_the_named_ids_through_the_drill_down() {
    let scene = Scene::new();
    let sample = scene.seed();
    let first = format!("{sample}:1");
    let second = format!("{sample}:2");
    let printed = scene.cli(&[
        "open",
        &first,
        &second,
        "--asker",
        "cli-test",
        "--view",
        "everything",
    ]);
    assert_eq!(printed.status, Some(0), "{printed:?}");
    // core-drilldown.md step 3: what a drill-down writes to stdout, including one page per id.
    assert_eq!(
        printed.events(),
        ["run", "query", "page", "page", "end"],
        "{printed:?}"
    );
    assert_eq!(printed.stdout[0]["tool"], "parley-vous");
    assert_eq!(
        printed.stdout[1]["records"],
        json!([{"run": sample, "seq": 1}, {"run": sample, "seq": 2}])
    );
    let own = printed.stdout[0]["run"].as_str().unwrap();
    let first_page = &printed.stdout[2];
    let second_page = &printed.stdout[3];
    assert_eq!(first_page["run"], own);
    assert_eq!(first_page["id"], json!({"run": sample, "seq": 1}));
    assert_eq!(first_page["outcome"], "opened");
    assert_eq!(first_page["record"]["run"], sample);
    assert_eq!(first_page["record"]["seq"], 1);
    assert_eq!(first_page["has_more"], true);
    assert!(first_page["cursor"].as_str().is_some_and(|c| !c.is_empty()));
    assert_eq!(second_page["run"], own);
    assert_eq!(second_page["id"], json!({"run": sample, "seq": 2}));
    assert_eq!(second_page["outcome"], "opened");
    assert_eq!(second_page["record"]["run"], sample);
    assert_eq!(second_page["record"]["seq"], 2);
    assert_eq!(second_page["has_more"], false);
    assert!(second_page.get("cursor").is_none());
    // The outcome of each id is recorded in the drill-down's receipt, in its counts step.
    let receipt = scene
        .receipts()
        .into_iter()
        .find(|receipt| receipt[0]["run"] == own)
        .unwrap();
    let counts = receipt
        .iter()
        .find(|line| line["event"] == "receipt.step" && line["detail"].get("opened").is_some())
        .unwrap();
    assert_eq!(counts["detail"]["asked"], 2, "{counts}");
    assert_eq!(counts["detail"]["opened"], 2, "{counts}");
}

#[test]
fn schema_declares_every_line_query_and_open_print() {
    let scene = Scene::new();
    let sample = scene.seed();
    let id = format!("{sample}:1");
    let query = scene.cli(&["query", "--asker", "cli-test", "--view", "everything"]);
    let open = scene.cli(&["open", &id, "--asker", "cli-test", "--view", "everything"]);
    let schema = scene.cli(&["--schema"]);
    assert_eq!(schema.status, Some(0), "{schema:?}");
    let commands: Vec<&Value> = schema
        .stdout
        .iter()
        .filter(|line| line["event"] == "command")
        .collect();
    let names: Vec<&str> = commands
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["query", "open", "doctor"]);
    let described: BTreeSet<(String, String)> = schema
        .stdout
        .iter()
        .filter(|line| line["event"] == "schema")
        .map(|line| {
            (
                line["id"].as_str().unwrap().to_owned(),
                line["version"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    for (command, printed) in [(commands[0], &query), (commands[1], &open)] {
        assert_eq!(printed.status, Some(0), "{printed:?}");
        let emits: BTreeSet<(String, String)> = command["emits"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                (
                    p["id"].as_str().unwrap().to_owned(),
                    p["version"].as_str().unwrap().to_owned(),
                )
            })
            .collect();
        for line in printed.all() {
            assert!(
                emits.contains(&pair(line)),
                "{} emits {emits:?}, printed {line}",
                command["name"]
            );
        }
        // Spec §4.2: a schema line for every type a command can emit.
        assert!(
            emits.is_subset(&described),
            "{emits:?} beside {described:?}"
        );
    }
}

#[test]
fn help_describes_each_command_through_the_cores_discovery() {
    let scene = Scene::new();
    let all = scene.cli(&["--help"]);
    assert_eq!(all.status, Some(0), "{all:?}");
    let names: Vec<&str> = all
        .stdout
        .iter()
        .filter(|line| line["event"] == "command")
        .map(|line| line["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["query", "open", "doctor"]);
    let one = scene.cli(&["open", "--help"]);
    assert_eq!(one.status, Some(0), "{one:?}");
    let names: Vec<&str> = one
        .stdout
        .iter()
        .filter(|line| line["event"] == "command")
        .map(|line| line["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["open"]);
    assert_eq!(one.stdout[0]["tool"], "parley-vous");
}

#[test]
fn every_line_the_command_prints_validates_against_its_published_schema() {
    let scene = Scene::new();
    let sample = scene.seed();
    let id = format!("{sample}:1");
    let invocations: [&[&str]; 7] = [
        &["query", "--asker", "cli-test", "--view", "what-failed"],
        &["open", &id, "--asker", "cli-test", "--view", "everything"],
        &["--schema"],
        &["--help"],
        &["query", "--help"],
        &["query", "--asker", "cli-test", "--view", "no-such-view"],
        &["query", "--no-such-flag"],
    ];
    let mut count = 0;
    for args in invocations {
        let printed = scene.cli(args);
        assert!(printed.all().next().is_some(), "{args:?} printed nothing");
        count += assert_every_line_validates(printed.all());
    }
    assert!(count > 20, "validated {count} lines");
}

/// A refusal before the bootstrap line: one core-built `startup.failed` on stderr, nothing on
/// stdout, no receipt, and status 3 (spec §3.2, §3.4).
fn assert_startup_failure(scene: &Scene, printed: &Printed, code: &str) {
    assert_eq!(printed.status, Some(3), "{printed:?}");
    assert!(printed.stdout.is_empty(), "{printed:?}");
    assert_eq!(printed.stderr.len(), 1, "{printed:?}");
    let line = &printed.stderr[0];
    assert_eq!(line["event"], "startup.failed");
    assert_eq!(line["tool"], "parley-vous");
    assert_eq!(line["code"], code, "{line}");
    assert!(scene.receipts().is_empty(), "a refusal left a receipt");
}

#[test]
fn an_unknown_flag_is_the_cores_arguments_invalid_startup_failure() {
    let scene = Scene::new();
    let printed = scene.cli(&[
        "query",
        "--asker",
        "cli-test",
        "--view",
        "everything",
        "--bogus",
    ]);
    assert_startup_failure(&scene, &printed, "startup.arguments_invalid");
    assert!(
        printed.stderr[0]["problem"]
            .as_str()
            .unwrap()
            .contains("--bogus"),
        "{printed:?}"
    );
}

#[test]
fn a_flag_without_its_value_is_the_cores_arguments_invalid_startup_failure() {
    let scene = Scene::new();
    let printed = scene.cli(&["query", "--asker", "cli-test", "--view"]);
    assert_startup_failure(&scene, &printed, "startup.arguments_invalid");
}

#[test]
fn a_query_the_core_refuses_is_a_startup_failure_with_the_cores_diagnostic() {
    let scene = Scene::new();
    let printed = scene.cli(&["query", "--asker", "cli-test", "--view", "no-such-view"]);
    assert_startup_failure(&scene, &printed, "startup.query_refused");
    let line = &printed.stderr[0];
    let problem = line["problem"].as_str().unwrap();
    let remedy = line["remedy"].as_str().unwrap();
    assert!(problem.contains("query.view_unknown"), "{line}");
    assert!(problem.contains("no-such-view"), "{line}");
    assert!(
        !problem.contains("the arguments could not be interpreted"),
        "{line}"
    );
    assert!(
        remedy.contains("what-ran") && remedy.contains("everything"),
        "{line}"
    );
}

#[test]
fn a_window_the_core_refuses_prints_the_cores_code_problem_and_remedy() {
    let scene = Scene::new();
    let printed = scene.cli(&[
        "query",
        "--asker",
        "cli-test",
        "--view",
        "everything",
        "--from",
        "10",
        "--to",
        "5",
    ]);
    assert_startup_failure(&scene, &printed, "startup.query_refused");
    let line = &printed.stderr[0];
    let problem = line["problem"].as_str().unwrap();
    let remedy = line["remedy"].as_str().unwrap();
    assert!(problem.contains("query.window_inverted"), "{line}");
    assert!(
        problem.contains("to 5") && problem.contains("from 10"),
        "{line}"
    );
    assert!(
        !problem.contains("the arguments could not be interpreted"),
        "{line}"
    );
    assert!(remedy.contains("to"), "{line}");
}

#[test]
fn a_budget_that_is_not_a_number_is_refused_by_the_core_not_the_parser() {
    let scene = Scene::new();
    let printed = scene.cli(&[
        "query",
        "--asker",
        "cli-test",
        "--view",
        "everything",
        "--records",
        "many",
    ]);
    assert_startup_failure(&scene, &printed, "startup.query_refused");
    let line = &printed.stderr[0];
    let problem = line["problem"].as_str().unwrap();
    let remedy = line["remedy"].as_str().unwrap();
    assert!(problem.contains("query.budget_invalid"), "{line}");
    assert!(problem.contains("budget bound"), "{line}");
    assert!(
        !problem.contains("the arguments could not be interpreted"),
        "{line}"
    );
    assert!(remedy.contains("integer of 1 or more"), "{line}");
}

#[test]
fn several_refusals_at_once_each_print_the_cores_code_problem_and_remedy() {
    let scene = Scene::new();
    let printed = scene.cli(&[
        "query",
        "--view",
        "no-such-view",
        "--from",
        "10",
        "--to",
        "5",
        "--records",
        "many",
    ]);
    assert_startup_failure(&scene, &printed, "startup.query_refused");
    let line = &printed.stderr[0];
    let problem = line["problem"].as_str().unwrap();
    let remedy = line["remedy"].as_str().unwrap();
    for code in [
        "query.asker_unnamed",
        "query.view_unknown",
        "query.window_inverted",
        "query.budget_invalid",
    ] {
        assert!(problem.contains(code), "missing {code} in {line}");
    }
    assert!(remedy.contains("asker.tool"), "{line}");
    assert!(remedy.contains("what-ran"), "{line}");
    assert!(remedy.contains("integer of 1 or more"), "{line}");
}

#[test]
fn an_id_without_a_seq_is_refused_before_the_bootstrap_line() {
    let scene = Scene::new();
    let printed = scene.cli(&[
        "open",
        "01JD3KQ8Z6V9X2M4N7P1R3T5W8",
        "--asker",
        "cli-test",
        "--view",
        "everything",
    ]);
    assert_startup_failure(&scene, &printed, "startup.arguments_invalid");
}

#[test]
fn open_with_no_ids_is_the_drill_downs_refusal() {
    let scene = Scene::new();
    let printed = scene.cli(&["open", "--asker", "cli-test", "--view", "everything"]);
    assert_startup_failure(&scene, &printed, "startup.query_refused");
    let line = &printed.stderr[0];
    let problem = line["problem"].as_str().unwrap();
    let remedy = line["remedy"].as_str().unwrap();
    assert!(problem.contains("open.records_missing"), "{line}");
    assert!(
        !problem.contains("the arguments could not be interpreted"),
        "{line}"
    );
    assert!(!remedy.is_empty(), "{line}");
}

#[test]
fn no_command_is_the_cores_unknown_command_startup_failure() {
    let scene = Scene::new();
    let printed = scene.cli(&[]);
    assert_startup_failure(&scene, &printed, "startup.unknown_command");
}

#[test]
fn a_read_declined_on_its_budget_exits_with_the_reads_status() {
    let scene = Scene::new();
    scene.seed();
    // A digest cannot fit in one byte (core-digest.md, the decline): the read runs, is
    // recorded, and ends 2 with one `query.over_budget` error.
    let printed = scene.cli(&[
        "query",
        "--asker",
        "cli-test",
        "--view",
        "everything",
        "--bytes",
        "1",
    ]);
    assert_eq!(printed.status, Some(2), "{printed:?}");
    assert_eq!(printed.events(), ["run", "query", "end"], "{printed:?}");
    assert_eq!(printed.stdout[2]["status"], 2);
    let codes: Vec<&str> = printed
        .stderr
        .iter()
        .map(|line| line["code"].as_str().unwrap())
        .collect();
    assert_eq!(codes, ["query.over_budget"]);
}

#[test]
fn a_refusal_that_cannot_reach_stderr_exits_with_the_sink_failure_status() {
    // Codex on #425: spec §3.4, a protocol stream that fails (4) outranks the startup failure it
    // would have reported (3). stderr is a pipe whose reading end is closed, for an argument the
    // command refuses, a question the core refuses, and no command at all (the core's discovery
    // start, whose outcome says `stderrRefused` apart from its status).
    let scene = Scene::new();
    let cases: [&[&str]; 3] = [
        &[
            "query",
            "--asker",
            "cli-test",
            "--view",
            "everything",
            "--bogus",
        ],
        &["query", "--asker", "cli-test", "--view", "nope"],
        &[],
    ];
    for args in cases {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let status = scene
            .command(Path::new(env!("CARGO_BIN_EXE_parley-vous")))
            .args(args)
            .stderr(writer)
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(4), "{args:?}");
    }
}

#[test]
fn a_read_that_cannot_start_exits_3_with_its_line_or_4_when_stderr_refused_it() {
    // Codex and CodeRabbit on #425: the read's own startup failure (spec §3.2), and §3.4's
    // precedence of a failed stderr over it. Neither receipt location is writable.
    use std::os::unix::fs::PermissionsExt;
    let scene = Scene::new();
    for dir in ["work", "state"] {
        std::fs::set_permissions(scene.dir(dir), std::fs::Permissions::from_mode(0o500)).unwrap();
    }
    let args = ["query", "--asker", "cli-test", "--view", "everything"];
    let printed = scene.cli(&args);
    assert_eq!(printed.status, Some(3), "{printed:?}");
    assert_eq!(printed.stderr.len(), 1, "{printed:?}");
    assert_eq!(printed.stderr[0]["event"], "startup.failed", "{printed:?}");
    assert!(printed.stdout.is_empty(), "{printed:?}");
    assert_eq!(scene.cli_broken_stderr(&args), 4);
    for dir in ["work", "state"] {
        std::fs::set_permissions(scene.dir(dir), std::fs::Permissions::from_mode(0o700)).unwrap();
    }
}

/// The core doctor's captured runs, the migration oracle of flyingrobots/parley-vous#436.
fn doctor_cases() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../parley-vous-core/tests/fixtures/doctor")
}

fn doctor_case(name: &str) -> PathBuf {
    doctor_cases().join(name)
}

/// Arguments that name every capture file the case holds. A `receipt.absent` marker names a
/// receipt path that is not there, which the doctor reports rather than refusing to run.
fn doctor_args(dir: &Path) -> Vec<String> {
    let mut args = vec!["doctor".to_owned()];
    for (flag, file) in [
        ("--stdout", "stdout.jsonl"),
        ("--stderr", "stderr.jsonl"),
        ("--receipt", "receipt.jsonl"),
    ] {
        let path = dir.join(file);
        if path.exists() || (file == "receipt.jsonl" && dir.join("receipt.absent").exists()) {
            args.push(flag.to_owned());
            args.push(path.to_string_lossy().into_owned());
        }
    }
    args
}

fn doctor_cli(scene: &Scene, dir: &Path) -> Printed {
    let args = doctor_args(dir);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    scene.cli_binary(&refs)
}

fn json_file(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// The verdict a doctor run printed: each violation's place, and the summary.
fn printed_verdict(printed: &Printed) -> Value {
    let findings: Vec<Value> = printed
        .stdout
        .iter()
        .filter(|line| line["event"] == "doctor.violation")
        .map(|line| {
            json!({
                "rule": line["rule"],
                "section": line["section"],
                "stream": line["stream"],
                "line": line["line"],
            })
        })
        .collect();
    let summary = printed
        .stdout
        .iter()
        .find(|line| line["event"] == "doctor.summary")
        .unwrap_or_else(|| panic!("no doctor.summary: {printed:?}"));
    json!({
        "findings": findings,
        "summary": {
            "passed": summary["passed"],
            "violations": summary["violations"],
            "lines": summary["lines"],
            "run": summary.get("capture").cloned().unwrap_or(Value::Null),
            "status": summary["status"],
            "partial": summary["partial"],
        },
    })
}

#[test]
fn doctor_on_a_clean_capture_prints_a_summary_with_zero_violations() {
    let scene = Scene::new();
    let printed = doctor_cli(&scene, &doctor_case("conforming"));
    assert_eq!(printed.status, Some(1), "{printed:?}");
    let summary = printed
        .stdout
        .iter()
        .find(|line| line["event"] == "doctor.summary")
        .unwrap_or_else(|| panic!("no doctor.summary: {printed:?}"));
    assert_eq!(summary["passed"], true, "{summary}");
    assert_eq!(summary["verdict"], "PARTIAL", "{summary}");
    assert_eq!(summary["violations"], 0, "{summary}");
    assert!(
        printed
            .stdout
            .iter()
            .all(|line| line["event"] != "doctor.violation"),
        "{printed:?}"
    );
    assert_every_line_validates(printed.all());
}

#[test]
fn doctor_on_a_capture_with_several_violations_prints_each_and_a_matching_summary() {
    let scene = Scene::new();
    let dir = doctor_case("envelope-missing");
    let printed = doctor_cli(&scene, &dir);
    assert_eq!(printed.status, Some(1), "{printed:?}");
    let oracle = json_file(&dir.join("oracle.json"));
    let verdict = printed_verdict(&printed);
    assert_eq!(verdict, oracle, "{printed:?}");
    assert_eq!(
        verdict["findings"].as_array().unwrap().len(),
        usize::try_from(verdict["summary"]["violations"].as_u64().unwrap()).unwrap()
    );
    assert_every_line_validates(printed.all());
}

#[test]
fn discovery_declares_doctor_and_both_message_identities() {
    let scene = Scene::new();
    let schema = scene.cli(&["--schema"]);
    assert_eq!(schema.status, Some(0), "{schema:?}");
    let doctor = schema
        .stdout
        .iter()
        .find(|line| line["event"] == "command" && line["name"] == "doctor")
        .unwrap_or_else(|| panic!("discovery has no doctor command: {schema:?}"));
    let emits: BTreeSet<(String, String)> = doctor["emits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|pair| {
            (
                pair["id"].as_str().unwrap().to_owned(),
                pair["version"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    for (id, version) in [
        ("parley-vous.doctor.violation", "1.0.0"),
        ("parley-vous.doctor.summary", "2.0.0"),
    ] {
        assert!(
            emits.contains(&(id.to_owned(), version.to_owned())),
            "doctor emits {emits:?}, missing {id}@{version}"
        );
    }
    let described: BTreeSet<(String, String)> = schema
        .stdout
        .iter()
        .filter(|line| line["event"] == "schema")
        .map(|line| {
            (
                line["id"].as_str().unwrap().to_owned(),
                line["version"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    for (id, version) in [
        ("parley-vous.doctor.violation", "1.0.0"),
        ("parley-vous.doctor.summary", "2.0.0"),
    ] {
        assert!(
            described.contains(&(id.to_owned(), version.to_owned())),
            "discovery schemas {described:?}, missing {id}@{version}"
        );
    }
}

#[test]
fn doctor_verdicts_on_every_fixture_match_the_oracle_or_a_listed_divergence() {
    let scene = Scene::new();
    let mut names: Vec<PathBuf> = std::fs::read_dir(doctor_cases())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir())
        .collect();
    names.sort();
    assert!(names.len() > 40, "the cases are missing");
    let mut wrong = Vec::new();
    for dir in &names {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let printed = doctor_cli(&scene, dir);
        let oracle = json_file(&dir.join("oracle.json"));
        let divergence = dir.join("divergence.json");
        let expected = if divergence.exists() {
            json_file(&divergence)["expected"].clone()
        } else {
            oracle
        };
        let verdict = printed
            .stdout
            .iter()
            .find(|line| line["event"] == "doctor.summary")
            .and_then(|line| line["verdict"].as_str());
        // Issue #592: doctor exits 0 only on CONFORMS; PARTIAL and NON_CONFORMING exit 1.
        let want_status =
            i32::from(expected["summary"]["passed"] != true || verdict != Some("CONFORMS"));
        if printed.status != Some(want_status) {
            wrong.push(format!(
                "{name}: status {:?}, want {want_status}: {printed:?}",
                printed.status
            ));
            continue;
        }
        if printed
            .stdout
            .iter()
            .all(|line| line["event"] != "doctor.summary")
        {
            wrong.push(format!("{name}: no doctor.summary: {printed:?}"));
            continue;
        }
        let got = printed_verdict(&printed);
        if got != expected {
            wrong.push(format!("{name}\n  want {expected}\n  got  {got}"));
        }
        let validator_failed = printed.all().any(|line| {
            !matches!(
                Validator::shipped().validate(line),
                Validation::Validated { .. }
            )
        });
        if validator_failed {
            wrong.push(format!("{name}: a printed line does not validate"));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} case(s) differ:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn doctor_routes_output_and_refusals_through_supplied_streams() {
    let scene = Scene::new();
    let sample_dir = std::fs::read_dir(doctor_cases())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir())
        .min()
        .expect("at least one doctor fixture");
    let args = doctor_args(&sample_dir);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let captured = scene.cli(&refs);
    assert!(
        matches!(captured.status, Some(0 | 1)),
        "expected doctor exit 0 or 1, got {captured:?}"
    );
    assert!(
        captured
            .stdout
            .iter()
            .any(|line| line["event"] == "doctor.summary"),
        "expected doctor.summary on supplied stdout sink: {captured:?}"
    );

    let refused = scene.cli(&["doctor", "--no-such-flag"]);
    assert_eq!(refused.status, Some(3), "{refused:?}");
    assert!(refused.stdout.is_empty(), "{refused:?}");
    assert_eq!(refused.stderr.len(), 1, "{refused:?}");
    assert_eq!(refused.stderr[0]["event"], "startup.failed");
    assert_eq!(refused.stderr[0]["code"], "startup.arguments_invalid");

    let broken_status = scene.cli_broken_stderr(&["doctor", "--no-such-flag"]);
    assert_eq!(
        broken_status, 4,
        "doctor startup refusal must return 4 when the caller stderr sink fails"
    );
}

#[test]
fn cli_schema_discovery_publishes_exact_writer_versions_without_duplicate_end() {
    // Oracle: spec §4.2 — `parley-vous --schema` must publish each writer schema once at its
    // shipped version (`2.0.0` for `end`, `redaction`, `history.transform`; `1.0.0` for unchanged
    // writer schemas), with zero duplicate `parley-vous.end` 1.0.0/2.0.0 conflicts.
    use std::collections::BTreeMap;

    let scene = Scene::new();
    let schema = scene.cli(&["--schema"]);
    assert_eq!(schema.status, Some(0), "{schema:?}");
    let end_line = schema.stdout.last().expect("discovery emits end");
    assert_eq!(end_line["event"], "end");
    let runtime_end_version = end_line["_schema"]["version"].as_str().unwrap();
    assert_eq!(runtime_end_version, "2.0.0");

    let mut versions_by_id: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in schema.stdout.iter().filter(|l| l["event"] == "schema") {
        let id = line["id"].as_str().unwrap().to_owned();
        let version = line["version"].as_str().unwrap().to_owned();
        let embedded = line["schema"]["properties"]["_schema"]["properties"]["version"]["const"]
            .as_str()
            .unwrap();
        assert_eq!(
            embedded, version,
            "schema line {id}@{version} must match embedded schema version"
        );
        versions_by_id.entry(id).or_default().push(version);
    }
    assert!(
        versions_by_id.len() >= 14,
        "expected all writer schemas plus CLI schemas: {versions_by_id:?}"
    );
    for (id, versions) in &versions_by_id {
        assert_eq!(
            versions.len(),
            1,
            "schema {id} must be published exactly once, got {versions:?}"
        );
    }
    for (id, want) in [
        ("parley-vous.end", "2.0.0"),
        ("parley-vous.redaction", "2.0.0"),
        ("parley-vous.history.transform", "2.0.0"),
        ("parley-vous.run.bootstrap", "1.0.0"),
        ("parley-vous.receipt.head", "1.0.0"),
        ("parley-vous.receipt.step", "1.0.0"),
        ("parley-vous.receipt.inputs", "1.0.0"),
        ("parley-vous.error", "1.0.0"),
        ("parley-vous.warning", "1.0.0"),
        ("parley-vous.startup.failed", "1.0.0"),
        ("parley-vous.sidecar", "1.0.0"),
        ("parley-vous.command", "1.0.0"),
        ("parley-vous.schema", "1.0.0"),
        ("parley-vous.page", "1.0.0"),
    ] {
        assert_eq!(
            versions_by_id.get(id).map(Vec::as_slice),
            Some(&[want.to_owned()][..]),
            "schema {id} must be published at {want}"
        );
    }
}

#[test]
fn doctor_cli_emits_summary_2_0_0_matching_discovery_and_validates_against_2_0_0_schema() {
    // Oracle: spec §4.1–§4.5, declaration.rs, and schemas/parley-vous.doctor.summary.schema.json
    // (2.0.0) (#810).
    let scene = Scene::new();
    let schema = scene.cli(&["--schema"]);
    assert_eq!(schema.status, Some(0), "{schema:?}");
    let doctor_cmd = schema
        .stdout
        .iter()
        .find(|line| line["event"] == "command" && line["name"] == "doctor")
        .unwrap_or_else(|| panic!("discovery has no doctor command: {schema:?}"));
    let declared_summary_version = doctor_cmd["emits"]
        .as_array()
        .unwrap()
        .iter()
        .find(|pair| pair["id"] == "parley-vous.doctor.summary")
        .expect("discovery emits parley-vous.doctor.summary")["version"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(declared_summary_version, "2.0.0");

    let validator = Validator::shipped();
    let mut summary_count = 0usize;
    let mut violation_count = 0usize;

    for case_name in ["conforming", "envelope-missing"] {
        let printed = doctor_cli(&scene, &doctor_case(case_name));
        for line in &printed.stdout {
            match line["event"].as_str() {
                Some("doctor.summary") => {
                    assert_eq!(
                        line["_schema"],
                        json!({
                            "id": "parley-vous.doctor.summary",
                            "version": declared_summary_version,
                        }),
                        "{case_name}: unexpected doctor.summary _schema: {line}"
                    );
                    match validator.validate(line) {
                        Validation::Validated { schema } => {
                            assert_eq!(schema.id, "parley-vous.doctor.summary");
                            assert_eq!(schema.version, "2.0.0");
                        }
                        other => {
                            panic!("{case_name}: doctor.summary failed 2.0.0 validation: {other:?}")
                        }
                    }
                    summary_count += 1;
                }
                Some("doctor.violation") => {
                    assert_eq!(
                        line["_schema"],
                        json!({
                            "id": "parley-vous.doctor.violation",
                            "version": "1.0.0",
                        }),
                        "{case_name}: unexpected doctor.violation _schema: {line}"
                    );
                    match validator.validate(line) {
                        Validation::Validated { schema } => {
                            assert_eq!(schema.id, "parley-vous.doctor.violation");
                            assert_eq!(schema.version, "1.0.0");
                        }
                        other => panic!(
                            "{case_name}: doctor.violation failed 1.0.0 validation: {other:?}"
                        ),
                    }
                    violation_count += 1;
                }
                _ => {}
            }
        }
    }

    assert_eq!(summary_count, 2);
    assert!(
        violation_count > 0,
        "envelope-missing must emit at least one doctor.violation"
    );
}

#[test]
fn doctor_cli_normalizes_negative_zero_and_fractional_exponent_end_status_without_sink_failure() {
    // Oracle: issue #818, spec §1.5 (writer rejects -0/fraction/exponent on integer fields),
    // and schemas/parley-vous.doctor.summary.schema.json (2.0.0).
    let bootstrap = r#"{"event":"run","t":1795326412345,"seq":0,"tool":"theme-book","v":"0.2.1","inv":"inv_7f3a9c1e","inv_derivation":"parley-vous/1","run":"01JD3KN8A3B6C1D4E9F2G7H5J8","session":"ses_9c4f","paths":{"receipt":"/work/site/.parley-vous/receipts/01JD3KN8A3B6C1D4E9F2G7H5J8.jsonl"},"_schema":{"id":"parley-vous.run.bootstrap","version":"1.0.0"},"producer":{"tool":"theme-book","v":"0.2.1","hostname":"unknown"}}"#;

    for (raw_status, expected) in [
        ("-0", Some(0_i64)),
        ("-0.0", Some(0)),
        ("0.0", Some(0)),
        ("1.0", Some(1)),
        ("1e2", Some(100)),
        ("99999999999999999999999999999", None),
        ("1e30", None),
    ] {
        let scene = Scene::new();
        let capture_path = scene.dir("work").join("stdout.jsonl");
        let capture_text = format!(
            "{bootstrap}\n{{\"event\":\"end\",\"t\":1795326412401,\"seq\":7,\"run\":\"01JD3KN8A3B6C1D4E9F2G7H5J8\",\"status\":{raw_status},\"receipt\":\"/work/site/.parley-vous/receipts/01JD3KN8A3B6C1D4E9F2G7H5J8.jsonl\",\"redacted\":false,\"producer\":{{\"tool\":\"count\",\"v\":\"0.1.0\",\"hostname\":\"unknown\"}}}}\n"
        );
        std::fs::write(&capture_path, capture_text).unwrap();

        let output = scene
            .command(Path::new(env!("CARGO_BIN_EXE_parley-vous")))
            .args(["doctor", "--stdout", capture_path.to_str().unwrap()])
            .output()
            .unwrap();
        let raw_stdout = String::from_utf8(output.stdout.clone()).unwrap();
        let printed = Printed {
            status: output.status.code(),
            stdout: lines(&output.stdout),
            stderr: lines(&output.stderr),
        };

        assert_eq!(
            printed.status,
            Some(1),
            "raw {raw_status}: expected exit 1 (NON_CONFORMING), got {printed:?}"
        );
        assert!(
            printed.stderr.is_empty(),
            "raw {raw_status}: unexpected stderr: {printed:?}"
        );
        assert!(
            printed
                .stdout
                .iter()
                .any(|line| line["event"] == "doctor.violation"),
            "raw {raw_status}: expected doctor.violation line: {printed:?}"
        );
        let summary = printed
            .stdout
            .iter()
            .find(|line| line["event"] == "doctor.summary")
            .unwrap_or_else(|| panic!("raw {raw_status}: missing doctor.summary: {printed:?}"));
        assert_eq!(summary["verdict"], "NON_CONFORMING", "{summary}");
        assert!(
            !raw_stdout.contains("\"status\":-0"),
            "raw {raw_status}: wire stdout emitted -0: {raw_stdout}"
        );
        match expected {
            Some(value) => {
                assert_eq!(
                    summary.get("status").and_then(Value::as_i64),
                    Some(value),
                    "raw {raw_status}: expected status {value}, got {summary}"
                );
                assert!(
                    raw_stdout.contains(&format!("\"status\":{value}")),
                    "raw {raw_status}: wire stdout missing canonical status {value}: {raw_stdout}"
                );
            }
            None => {
                assert!(
                    summary.get("status").is_none(),
                    "raw {raw_status}: out-of-range status should be omitted: {summary}"
                );
            }
        }
        assert!(assert_every_line_validates(printed.all()) >= 4);
    }
}
