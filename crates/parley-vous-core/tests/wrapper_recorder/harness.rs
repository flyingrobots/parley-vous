//! Simulated outer wrapper for the wrapper-to-recorder fixture.
//!
//! Phase 0 does not spawn a child or open a PTY. The harness owns the child's stdout and
//! stderr buffers separately from the recorder's dedicated [`MemoryStreams`] sinks, and drives
//! the core bridge the same way existing writer tests do.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test helpers fail loudly"
)]

use parley_vous_core::bridge::{Bridge, Host};
use parley_vous_core::memory::{
    Fault, MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams, Op,
    Paths,
};
use parley_vous_core::port::{
    Access, Filesystem, MonotonicNanos, StreamName, UnixMillis, UnixNanos,
};
use serde_json::{Value, json};

/// Child console markers the simulated wrapper forwards. They are not protocol bytes.
pub(crate) const CHILD_STDOUT: &[u8] = b"child-stdout-marker\n";
/// Distinct child stderr so isolation can tell the two child streams apart.
pub(crate) const CHILD_STDERR: &[u8] = b"child-stderr-marker\n";
/// Declared secret used in runner args and metadata. Long enough not to be `secret.short`.
pub(crate) const SECRET: &str = "fixture_declared_secret_value";

const STARTED_SCHEMA: &str =
    include_str!("../../../../runner/schemas/parley_runner.started.schema.json");
const ARTIFACT_SCHEMA: &str =
    include_str!("../../../../runner/schemas/parley_runner.artifact.schema.json");
const COMPLETED_SCHEMA: &str =
    include_str!("../../../../runner/schemas/parley_runner.completed.schema.json");

/// One simulated wrapper run: child buffers, dedicated recorder sinks, receipt, and exits.
#[derive(Debug, Default)]
pub(crate) struct Outcome {
    /// Bytes the simulated child wrote, as the wrapper would forward them.
    pub(crate) child_stdout: Vec<u8>,
    /// Bytes the simulated child wrote on stderr.
    pub(crate) child_stderr: Vec<u8>,
    /// Recorder protocol stdout, a dedicated sink, never the child's.
    pub(crate) recorder_stdout: String,
    /// Recorder protocol stderr, a dedicated sink, never the child's.
    pub(crate) recorder_stderr: String,
    /// Receipt file bytes, empty when startup never placed one.
    pub(crate) receipt: String,
    /// What the outer wrapper returns to its caller.
    pub(crate) outer_exit: Option<u8>,
    /// Protocol status: startup 3, or the status `end` / a sink failure reports.
    pub(crate) recorder_status: Option<u8>,
    /// Bridge or writer start code, when the call finished without an open handle.
    pub(crate) start_code: Option<String>,
    /// Whether `end(3)` was refused as a reserved status and the run stayed open.
    pub(crate) reserved_status_3_refused: bool,
    /// Whether a later emit or second end after `end` was refused.
    pub(crate) after_end_write_refused: bool,
}

impl Outcome {
    /// Parsed JSON Lines from the recorder's dedicated stdout.
    pub(crate) fn stdout_lines(&self) -> Vec<Value> {
        parse_lines(&self.recorder_stdout)
    }

    /// Parsed JSON Lines from the recorder's dedicated stderr.
    pub(crate) fn stderr_lines(&self) -> Vec<Value> {
        parse_lines(&self.recorder_stderr)
    }

    /// Parsed JSON Lines from the receipt, when one exists.
    pub(crate) fn receipt_lines(&self) -> Vec<Value> {
        parse_lines(&self.receipt)
    }
}

struct World {
    fs: MemoryFilesystem,
    env: MemoryEnvironment,
    clock: MemoryClock,
    randomness: MemoryRandomness,
    streams: MemoryStreams,
}

struct Open {
    handle: u32,
    receipt_path: String,
}

impl World {
    fn new(secret: Option<&str>) -> Self {
        let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
        fs.create_dir_all("/work", Access::Default).unwrap();
        let mut env = MemoryEnvironment::new("/work");
        env.set_var("XDG_STATE_HOME", "/state");
        if let Some(secret) = secret {
            env.set_var("DEMO_API_TOKEN", secret);
        }
        Self {
            fs,
            env,
            clock: MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0)),
            randomness: MemoryRandomness::from_seed(11),
            streams: MemoryStreams::new(),
        }
    }

    fn host(
        &mut self,
    ) -> Host<'_, MemoryFilesystem, MemoryEnvironment, MemoryClock, MemoryRandomness, MemoryStreams>
    {
        Host {
            fs: &mut self.fs,
            env: &self.env,
            clock: &mut self.clock,
            randomness: &mut self.randomness,
            streams: &mut self.streams,
        }
    }
}

fn parse_lines(text: &str) -> Vec<Value> {
    text.lines()
        .filter(|line| !line.is_empty())
        .map(|line| serde_json::from_str(line).unwrap_or(Value::Null))
        .collect()
}

fn schema(text: &str) -> Value {
    serde_json::from_str(text).expect("runner schema JSON")
}

fn declaration() -> String {
    json!({
        "tool": "parley-vous",
        "version": "0.0.0",
        "commands": [{
            "name": "run",
            "intent": "Record an ordinary command",
            "effects": {
                "reads": [],
                "writes": [],
                "network": false,
                "idempotent": false
            },
            "secrets": ["DEMO_API_TOKEN"],
            "emits": [
                {
                    "id": "parley_runner.started",
                    "version": "1.0.0",
                    "schema": schema(STARTED_SCHEMA)
                },
                {
                    "id": "parley_runner.artifact",
                    "version": "1.0.0",
                    "schema": schema(ARTIFACT_SCHEMA)
                },
                {
                    "id": "parley_runner.completed",
                    "version": "1.0.0",
                    "schema": schema(COMPLETED_SCHEMA)
                }
            ]
        }]
    })
    .to_string()
}

fn start(bridge: &mut Bridge, world: &mut World, argv: &Value) -> Value {
    let config = json!({ "argv": argv }).to_string();
    serde_json::from_slice(&bridge.start(
        &mut world.host(),
        declaration().as_bytes(),
        config.as_bytes(),
    ))
    .expect("start outcome JSON")
}

fn opened(start: &Value) -> Open {
    Open {
        handle: u32::try_from(start["run"].as_u64().expect("run handle")).unwrap(),
        receipt_path: start["receiptPath"]
            .as_str()
            .expect("receipt path")
            .to_owned(),
    }
}

fn emit(bridge: &mut Bridge, world: &mut World, handle: u32, record: &Value, route: &str) -> Value {
    let request = json!({ "record": record, "route": route }).to_string();
    serde_json::from_slice(&bridge.emit(&mut world.host(), handle, request.as_bytes()))
        .expect("emit outcome JSON")
}

fn end(bridge: &mut Bridge, world: &mut World, handle: u32, status: u8) -> Value {
    serde_json::from_slice(&bridge.end(&mut world.host(), handle, status))
        .expect("end outcome JSON")
}

fn capture(world: &World, receipt_path: Option<&str>) -> (String, String, String) {
    let stdout = String::from_utf8(world.streams.written(StreamName::Stdout).to_vec()).unwrap();
    let stderr = String::from_utf8(world.streams.written(StreamName::Stderr).to_vec()).unwrap();
    let receipt = receipt_path
        .and_then(|path| world.fs.read(path).ok())
        .map_or_else(String::new, |bytes| String::from_utf8(bytes).unwrap());
    (stdout, stderr, receipt)
}

fn finish(
    world: &World,
    receipt_path: Option<&str>,
    child: bool,
    outer_exit: Option<u8>,
    recorder_status: Option<u8>,
    start_code: Option<String>,
) -> Outcome {
    let (recorder_stdout, recorder_stderr, receipt) = capture(world, receipt_path);
    Outcome {
        child_stdout: if child {
            CHILD_STDOUT.to_vec()
        } else {
            Vec::new()
        },
        child_stderr: if child {
            CHILD_STDERR.to_vec()
        } else {
            Vec::new()
        },
        recorder_stdout,
        recorder_stderr,
        receipt,
        outer_exit,
        recorder_status,
        start_code,
        reserved_status_3_refused: false,
        after_end_write_refused: false,
    }
}

fn started_record(secret: Option<&str>) -> Value {
    let arg = secret.unwrap_or("check.sh");
    let mut record = json!({
        "event": "runner.started",
        "request": {
            "executable": { "state": "literal", "value": "./check.sh" },
            "args": [{ "state": "literal", "value": arg }]
        },
        "cwd": "/work",
        "project": {
            "key": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "scope": "cwd_fallback"
        },
        "capture_policy": {
            "mode": "pipes",
            "stdout": "on_failure",
            "stderr": "on_failure",
            "max_bytes": 16_777_216,
            "heuristics": "enabled"
        },
        "_schema": { "id": "parley_runner.started", "version": "1.0.0" }
    });
    if let Some(secret) = secret {
        record["note"] = json!(secret);
    }
    record
}

fn completed_record(code: u64) -> Value {
    json!({
        "event": "runner.completed",
        "duration_ms": 12,
        "termination": { "kind": "exit_code", "code": code },
        "_schema": { "id": "parley_runner.completed", "version": "1.0.0" }
    })
}

fn child_error(code: u8) -> Value {
    json!({
        "event": "error",
        "code": "runner.child_failed",
        "problem": format!("the child exited {code}"),
        "_schema": { "id": "parley-vous.error", "version": "1.0.0" }
    })
}

fn warning_record() -> Value {
    json!({
        "event": "warning",
        "code": "input.guessed",
        "problem": "guessed",
        "_schema": { "id": "parley-vous.warning", "version": "1.0.0" }
    })
}

fn start_open(secret: Option<&str>) -> (Bridge, World, Open) {
    let mut world = World::new(secret);
    let mut bridge = Bridge::new();
    let started = start(&mut bridge, &mut world, &json!(["run"]));
    assert_eq!(started["outcome"]["code"], "run.started", "{started}");
    let open = opened(&started);
    (bridge, world, open)
}

/// Healthy simulated child exit 0, recorder ends 0, outer wrapper returns 0.
pub(crate) fn healthy_child_exit_0() -> Outcome {
    let (mut bridge, mut world, open) = start_open(None);
    emit(
        &mut bridge,
        &mut world,
        open.handle,
        &started_record(None),
        "stdout",
    );
    emit(
        &mut bridge,
        &mut world,
        open.handle,
        &completed_record(0),
        "stdout",
    );
    let ended = end(&mut bridge, &mut world, open.handle, 0);
    let status = u8::try_from(ended["status"].as_u64().unwrap()).unwrap();
    finish(
        &world,
        Some(&open.receipt_path),
        true,
        Some(0),
        Some(status),
        None,
    )
}

/// Simulated child exit 3: recorded child code 3, protocol error, end 2, outer 3.
pub(crate) fn child_exit_3() -> Outcome {
    let (mut bridge, mut world, open) = start_open(None);
    emit(
        &mut bridge,
        &mut world,
        open.handle,
        &started_record(None),
        "stdout",
    );
    emit(
        &mut bridge,
        &mut world,
        open.handle,
        &completed_record(3),
        "stdout",
    );
    emit(
        &mut bridge,
        &mut world,
        open.handle,
        &child_error(3),
        "stderr",
    );
    let ended = end(&mut bridge, &mut world, open.handle, 2);
    let status = u8::try_from(ended["status"].as_u64().unwrap()).unwrap();
    finish(
        &world,
        Some(&open.receipt_path),
        true,
        Some(3),
        Some(status),
        None,
    )
}

/// Start, emit, warning, error and end, with the child writing its own markers.
pub(crate) fn lifecycle_with_warning_and_error() -> Outcome {
    let (mut bridge, mut world, open) = start_open(None);
    emit(
        &mut bridge,
        &mut world,
        open.handle,
        &started_record(None),
        "stdout",
    );
    emit(
        &mut bridge,
        &mut world,
        open.handle,
        &warning_record(),
        "stderr",
    );
    emit(
        &mut bridge,
        &mut world,
        open.handle,
        &child_error(3),
        "stderr",
    );
    let ended = end(&mut bridge, &mut world, open.handle, 2);
    let status = u8::try_from(ended["status"].as_u64().unwrap()).unwrap();
    finish(
        &world,
        Some(&open.receipt_path),
        true,
        Some(3),
        Some(status),
        None,
    )
}

/// Discovery (`--schema`) on dedicated recorder sinks.
pub(crate) fn discovery_run() -> Outcome {
    let mut world = World::new(None);
    let mut bridge = Bridge::new();
    let started = start(&mut bridge, &mut world, &json!(["--schema"]));
    let status = started["status"]
        .as_u64()
        .map(|value| u8::try_from(value).unwrap());
    let code = started["outcome"]["code"].as_str().map(str::to_owned);
    let receipt_path = started["receiptPath"].as_str();
    finish(&world, receipt_path, false, status, status, code)
}

/// Valid runner records, with a declared secret in args and metadata.
pub(crate) fn redacted_runner_records() -> Outcome {
    let (mut bridge, mut world, open) = start_open(Some(SECRET));
    emit(
        &mut bridge,
        &mut world,
        open.handle,
        &started_record(Some(SECRET)),
        "stdout",
    );
    emit(
        &mut bridge,
        &mut world,
        open.handle,
        &completed_record(0),
        "stdout",
    );
    let ended = end(&mut bridge, &mut world, open.handle, 0);
    let status = u8::try_from(ended["status"].as_u64().unwrap()).unwrap();
    finish(
        &world,
        Some(&open.receipt_path),
        true,
        Some(0),
        Some(status),
        None,
    )
}

/// Invalid `parley_runner.started` after the schema is held: post-redaction warning.
pub(crate) fn invalid_tool_record() -> Outcome {
    let (mut bridge, mut world, open) = start_open(None);
    let mut record = started_record(None);
    record.as_object_mut().unwrap().remove("request");
    emit(&mut bridge, &mut world, open.handle, &record, "stdout");
    let ended = end(&mut bridge, &mut world, open.handle, 0);
    let status = u8::try_from(ended["status"].as_u64().unwrap()).unwrap();
    finish(
        &world,
        Some(&open.receipt_path),
        true,
        Some(0),
        Some(status),
        None,
    )
}

/// Receipt cannot be placed: startup path, status 3, no `end`.
pub(crate) fn pre_bootstrap_receipt_failure() -> Outcome {
    let mut world = World::new(None);
    world.fs.make_read_only("/work").unwrap();
    world.fs.make_read_only("/state").unwrap();
    let mut bridge = Bridge::new();
    let started = start(&mut bridge, &mut world, &json!(["run"]));
    let status = started["status"]
        .as_u64()
        .map(|value| u8::try_from(value).unwrap());
    let code = started["outcome"]["code"].as_str().map(str::to_owned);
    finish(&world, None, false, status, status, code)
}

/// Required recorder stdout fails after bootstrap: status 4.
pub(crate) fn mid_run_sink_failure() -> Outcome {
    let (mut bridge, mut world, open) = start_open(None);
    world.streams.refuse(StreamName::Stdout);
    emit(
        &mut bridge,
        &mut world,
        open.handle,
        &started_record(None),
        "stdout",
    );
    let ended = end(&mut bridge, &mut world, open.handle, 0);
    let status = u8::try_from(ended["status"].as_u64().unwrap()).unwrap();
    finish(
        &world,
        Some(&open.receipt_path),
        true,
        Some(status),
        Some(status),
        None,
    )
}

/// Close/flush failure after `end` began: `end` stays as written.
pub(crate) fn post_end_close_failure() -> Outcome {
    let (mut bridge, mut world, open) = start_open(None);
    emit(
        &mut bridge,
        &mut world,
        open.handle,
        &started_record(None),
        "stdout",
    );
    world
        .fs
        .inject(
            Op::Append,
            Paths::Exactly(&open.receipt_path),
            Fault::FailAfterEffect("close failed".into()),
            0,
            None,
        )
        .unwrap();
    let ended = end(&mut bridge, &mut world, open.handle, 0);
    let status = ended["status"]
        .as_u64()
        .map(|value| u8::try_from(value).unwrap());
    let after = emit(
        &mut bridge,
        &mut world,
        open.handle,
        &completed_record(0),
        "stdout",
    );
    let mut outcome = finish(
        &world,
        Some(&open.receipt_path),
        true,
        Some(0),
        status,
        None,
    );
    outcome.after_end_write_refused = after["outcome"]["code"] == "write.after_end";
    outcome
}

/// Attempt to close a healthy run with protocol status 3.
pub(crate) fn protocol_end_status_3() -> Outcome {
    let (mut bridge, mut world, open) = start_open(None);
    let refused = end(&mut bridge, &mut world, open.handle, 3);
    let reserved = refused["outcome"]["code"] == "write.reserved_status";
    let ended = end(&mut bridge, &mut world, open.handle, 0);
    let status = u8::try_from(ended["status"].as_u64().unwrap()).unwrap();
    let mut outcome = finish(
        &world,
        Some(&open.receipt_path),
        true,
        Some(0),
        Some(status),
        None,
    );
    outcome.reserved_status_3_refused = reserved;
    outcome
}
