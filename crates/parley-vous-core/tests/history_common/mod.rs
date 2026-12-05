//! Helpers shared by the history stream's tests (spec §8): a host in memory, runs started on it
//! with the stream's bookkeeping declared or not, and what each sink holds.
//!
//! The test's "now" falls on 2026-12-02 (UTC), so the run's segment is `2026-12-02.jsonl`.
//! Times on the filesystem are the test's: the in-memory filesystem stamps each change with the
//! time set, which is how a test says how old a segment is.

#![allow(
    unreachable_pub,
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "a test helper, shared by several test files, that fails loudly"
)]

use parley_vous_core::memory::{
    MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams,
};
use parley_vous_core::messages::HeadEffects;
use parley_vous_core::port::{
    Access, Filesystem, MonotonicNanos, StreamName, UnixMillis, UnixNanos,
};
use parley_vous_core::write::{
    DeclaredSecrets, HeadInput, Record, Route, Run, Scrub, SecretSet, StartConfig, build_head,
    check_line, collect_secret_values, reserve_run,
};
use serde_json::{Map, Value, json};

/// The test's "now", in milliseconds since the epoch: 2026-12-02.
pub const NOW_MS: i64 = 1_796_181_228_333;
pub const DAY_MS: i64 = 86_400_000;
pub const HOUR_MS: i64 = 3_600_000;
const NS_PER_MS: i64 = 1_000_000;
/// The stream's directory most tests name.
pub const HIST: &str = "/hist";
/// The run's segment there.
pub const SEGMENT: &str = "/hist/2026-12-02.jsonl";
pub const TODAY: &str = "2026-12-02.jsonl";

/// The filesystem's time `ms` milliseconds after the test's "now" (negative: before it).
pub fn at(ms: i64) -> UnixNanos {
    UnixNanos::new((NOW_MS + ms) * NS_PER_MS)
}

/// A host: one filesystem and one clock, shared by every run on it.
pub struct Host {
    pub fs: MemoryFilesystem,
    pub clock: MemoryClock,
}

/// One process: its environment and its two streams.
pub struct Proc {
    pub env: MemoryEnvironment,
    pub streams: MemoryStreams,
}

pub fn host() -> Host {
    let mut fs = MemoryFilesystem::new(at(-30 * DAY_MS));
    fs.create_dir_all("/work", Access::Default).unwrap();
    fs.set_time(at(0));
    Host {
        fs,
        clock: MemoryClock::new(UnixMillis::new(NOW_MS), MonotonicNanos::new(0)),
    }
}

/// A process working in `cwd`, with `XDG_STATE_HOME=/state` and no history variable.
pub fn proc_in(cwd: &str) -> Proc {
    let mut env = MemoryEnvironment::new(cwd);
    env.set_var("XDG_STATE_HOME", "/state");
    Proc {
        env,
        streams: MemoryStreams::new(),
    }
}

/// A process in `/work` whose stream is [`HIST`].
pub fn proc() -> Proc {
    let mut p = proc_in("/work");
    p.env.set_var("PARLEY_VOUS_HISTORY", HIST);
    p
}

/// How a run is started.
#[derive(Clone, Copy)]
pub struct How<'a> {
    pub tool: &'a str,
    pub session: Option<&'a str>,
    pub seed: u64,
    pub secrets: &'a [&'a str],
    pub dry_run: bool,
    /// Whether the head declares the stream's bookkeeping (its `delete` among them).
    pub declare: bool,
    /// The head's `resolved` holds one value this many bytes long.
    pub resolved_bytes: usize,
}

pub fn how(tool: &str) -> How<'_> {
    How {
        tool,
        session: None,
        seed: 7,
        secrets: &[],
        dry_run: false,
        declare: true,
        resolved_bytes: 0,
    }
}

/// A started run, its head written, its stream's bookkeeping declared as `how` says.
pub fn start(h: &mut Host, p: &mut Proc, how: How<'_>) -> Run {
    let cfg = StartConfig {
        tool: how.tool,
        version: "0.1.0",
        session: how.session,
        inv: None,
        dry_run: how.dry_run,
        secrets: SecretSet::new(how.secrets.iter().copied()),
        early_failure: None,
    };
    let reserved = reserve_run(
        &mut h.fs,
        &p.env,
        &mut h.clock,
        &mut MemoryRandomness::from_seed(how.seed),
        &mut p.streams,
        &cfg,
    )
    .unwrap();
    let began = reserved
        .bootstrap(&mut h.fs, &mut h.clock, &mut p.streams, &cfg)
        .unwrap();
    let mut run = Run::new(began);
    let argv = vec![how.tool.to_owned()];
    let mut env = p.env.clone();
    let vars: Vec<String> = (0..how.secrets.len())
        .map(|i| format!("SECRET_{i}"))
        .collect();
    for (name, value) in vars.iter().zip(how.secrets) {
        env.set_var(name, value);
    }
    let declared = DeclaredSecrets::classify(vars.iter().map(String::as_str));
    let supplied = collect_secret_values(&argv, &declared, &env).unwrap();
    let mut resolved = Map::new();
    if how.resolved_bytes > 0 {
        resolved.insert("big".into(), Value::String("y".repeat(how.resolved_bytes)));
    }
    let receipts = format!("{}/", run.started().place.dir);
    let mut bookkeeping = vec![json!({"op": "create", "scope": receipts})];
    if how.declare {
        for entry in run.started().history_bookkeeping() {
            bookkeeping.push(json!({"op": entry.op, "scope": entry.scope}));
        }
    }
    let mut extra = Map::new();
    extra.insert("bookkeeping".into(), Value::Array(bookkeeping));
    let head = build_head(
        &HeadInput {
            tool: how.tool,
            version: "0.1.0",
            inv: None,
            session: how.session,
            argv: &argv,
            resolved: &resolved,
            inputs: &[],
            effects: HeadEffects {
                reads: Some(vec![]),
                writes: Some(vec![]),
                network: Some(false),
                idempotent: Some(true),
                extra,
            },
            dry_run: how.dry_run,
        },
        &declared,
        &supplied,
    )
    .unwrap();
    run.write_head(&mut h.fs, &mut h.clock, &mut p.streams, &head, &supplied)
        .unwrap();
    run
}

pub fn record(text: &str) -> Record {
    Record::parse(text).unwrap()
}

pub fn result(n: u32) -> Record {
    record(&format!(
        r#"{{"event":"result","n":{n},"_schema":{{"id":"x.result","version":"1.0.0"}}}}"#
    ))
}

pub fn step(note: &str) -> Record {
    record(&format!(
        r#"{{"event":"receipt.step","decision":"read","because":"{note}","_schema":{{"id":"parley-vous.receipt.step","version":"1.0.0"}}}}"#
    ))
}

pub fn emit(h: &mut Host, p: &mut Proc, run: &mut Run, route: Route, r: &Record) {
    run.emit(
        &mut h.fs,
        &mut h.clock,
        &mut p.streams,
        route,
        r,
        &Scrub::Tool,
    )
    .unwrap();
}

pub fn end(h: &mut Host, p: &mut Proc, run: &mut Run) -> u8 {
    run.end(&mut h.fs, &mut h.clock, &mut p.streams, 0)
        .unwrap()
        .status
}

/// The text of the file at `path`.
pub fn text(h: &Host, path: &str) -> String {
    String::from_utf8(h.fs.read(path).unwrap()).unwrap()
}

pub fn receipt_text(h: &Host, run: &Run) -> String {
    text(h, &run.started().place.path)
}

pub fn parsed(text: &str) -> Vec<Value> {
    text.lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

pub fn stream(p: &Proc, name: StreamName) -> String {
    String::from_utf8(p.streams.written(name).to_vec()).unwrap()
}

/// The bootstrap line, as stdout received it.
pub fn bootstrap(p: &Proc) -> Value {
    parsed(&stream(p, StreamName::Stdout))[0].clone()
}

/// The warnings of `code` in `text`, one per line.
pub fn warnings(text: &str, code: &str) -> usize {
    parsed(text)
        .iter()
        .filter(|l| l["event"] == "warning" && l["code"] == code)
        .count()
}

/// Every line of `text` passes the writer's §1.5 check (the doctor's question); the count of
/// lines checked, which a caller requires to be more than zero.
pub fn all_valid(text: &str) -> usize {
    let mut count = 0;
    for line in text.lines() {
        assert_eq!(check_line(line), Ok(()), "{line}");
        count += 1;
    }
    count
}

/// Puts a file at `path` holding `bytes`, last written `ms` milliseconds from now.
pub fn plant(h: &mut Host, path: &str, bytes: &[u8], ms: i64) {
    let dir = path.rsplit_once('/').map_or("/", |(d, _)| d);
    h.fs.create_dir_all(dir, Access::Default).unwrap();
    h.fs.set_time(at(ms));
    h.fs.create_new(path, bytes, Access::Default).unwrap();
    h.fs.set_time(at(0));
}

/// The names in the directory at `path`, sorted.
pub fn names(h: &Host, path: &str) -> Vec<String> {
    let mut names = h.fs.list_dir(path).unwrap();
    names.sort();
    names
}
