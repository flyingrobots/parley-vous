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
    Access, ByteWindow, DirHandle, Filesystem, FsError, IfAbsent, Metadata, MonotonicNanos,
    StreamName, UnixMillis, UnixNanos,
};
use parley_vous_core::write::{
    DeclaredSecrets, Head, HeadInput, Record, Route, Run, Scrub, SecretSet, StartConfig, Supplied,
    build_head, check_line, collect_secret_values, reserve_run,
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
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is one independent choice a test overrides by name"
)]
pub struct How<'a> {
    pub tool: &'a str,
    /// An additional argument to include in the receipt head.
    pub argument: Option<&'a str>,
    pub session: Option<&'a str>,
    pub seed: u64,
    pub secrets: &'a [&'a str],
    pub dry_run: bool,
    /// Whether the head declares the stream's bookkeeping.
    pub declare: bool,
    /// Whether that bookkeeping includes its `delete`.
    pub delete: bool,
    /// Whether that bookkeeping includes its `create`.
    pub create: bool,
    /// Whether that bookkeeping includes its `append`.
    pub append: bool,
    /// The `append` scope declared in place of the one the run asks for, when one is given.
    pub append_scope: Option<&'a str>,
    /// The head's `resolved` holds one value this many bytes long.
    pub resolved_bytes: usize,
}

pub fn how(tool: &str) -> How<'_> {
    How {
        tool,
        argument: None,
        session: None,
        seed: 7,
        secrets: &[],
        dry_run: false,
        declare: true,
        delete: true,
        create: true,
        append: true,
        append_scope: None,
        resolved_bytes: 0,
    }
}

/// A started run, its head written, its stream's bookkeeping declared as `how` says.
pub fn start(h: &mut Host, p: &mut Proc, how: How<'_>) -> Run {
    start_with(h, p, how, |_| {})
}

/// As [`start`], with `configure` called on the run before its head is written: where a
/// history transform is set.
pub fn start_with(
    h: &mut Host,
    p: &mut Proc,
    how: How<'_>,
    configure: impl FnOnce(&mut Run),
) -> Run {
    let (mut run, head, supplied) = prepare(h, p, how, configure);
    run.write_head(&mut h.fs, &mut h.clock, &mut p.streams, &head, &supplied)
        .unwrap();
    run
}

/// As [`start_with`], short of writing the head: the run, its head and the supplied secrets the
/// head was built from.
pub fn prepare(
    h: &mut Host,
    p: &mut Proc,
    how: How<'_>,
    configure: impl FnOnce(&mut Run),
) -> (Run, Head, Supplied) {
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
    configure(&mut run);
    let mut argv = vec![how.tool.to_owned()];
    argv.extend(how.argument.map(str::to_owned));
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
            let kept = match entry.op.as_str() {
                "delete" => how.delete,
                "create" => how.create,
                "append" => how.append,
                _ => true,
            };
            let scope = match (entry.op.as_str(), how.append_scope) {
                ("append", Some(scope)) => scope.to_owned(),
                _ => entry.scope,
            };
            if kept {
                bookkeeping.push(json!({"op": entry.op, "scope": scope}));
            }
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
    (run, head, supplied)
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

/// What another, cooperating run does at a chosen moment, written into the memory filesystem.
pub const OTHER_LINE: &[u8] = b"{\"from\":\"another run\"}\n";

/// The memory filesystem, with another run acting between the core's calls:
///
/// - `create_meanwhile`: it creates the segment just before the core's creation of it;
/// - `append_before_move`: it appends to that segment just before retention moves it aside;
/// - `recreate_after_move`: it creates that segment again just after retention moves it aside.
pub struct Hooked {
    pub fs: MemoryFilesystem,
    pub create_meanwhile: bool,
    pub append_before_move: Option<String>,
    pub recreate_after_move: Option<String>,
}

impl Hooked {
    pub fn new(fs: MemoryFilesystem) -> Self {
        Self {
            fs,
            create_meanwhile: false,
            append_before_move: None,
            recreate_after_move: None,
        }
    }
}

impl Filesystem for Hooked {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        self.fs.read(path)
    }
    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        self.fs.read_at(path, window)
    }
    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        self.fs.metadata(path)
    }
    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        self.fs.list_dir(path)
    }
    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        self.fs.canonicalize(path)
    }
    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        self.fs.create_dir_all(path, access)
    }
    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        self.fs.create_new(path, bytes, access)
    }
    fn creates_anchored(&self) -> bool {
        true
    }
    fn open_dir(&mut self, path: &str) -> Result<DirHandle, FsError> {
        self.fs.open_dir(path)
    }
    fn close_dir(&mut self, dir: DirHandle) {
        self.fs.close_dir(dir);
    }
    fn create_new_in(
        &mut self,
        dir: DirHandle,
        relative: &str,
        bytes: &[u8],
        access: Access,
    ) -> Result<(), FsError> {
        if std::mem::take(&mut self.create_meanwhile) {
            self.fs.create_new_in(dir, relative, OTHER_LINE, access)?;
        }
        self.fs.create_new_in(dir, relative, bytes, access)
    }
    fn remove_in(&mut self, dir: DirHandle, relative: &str) -> Result<(), FsError> {
        self.fs.remove_in(dir, relative)
    }
    fn metadata_in(&self, dir: DirHandle, relative: &str) -> Result<Metadata, FsError> {
        self.fs.metadata_in(dir, relative)
    }
    fn list_dir_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<String>, FsError> {
        self.fs.list_dir_in(dir, relative)
    }
    fn supports_rename_in(&self) -> bool {
        self.fs.supports_rename_in()
    }
    fn rename_in(&mut self, dir: DirHandle, from: &str, to: &str) -> Result<(), FsError> {
        if self.append_before_move.as_deref() == Some(from) {
            self.append_before_move = None;
            self.fs.append_in(dir, from, OTHER_LINE)?;
        }
        self.fs.rename_in(dir, from, to)?;
        if self.recreate_after_move.as_deref() == Some(from) {
            self.recreate_after_move = None;
            self.fs
                .create_new_in(dir, from, OTHER_LINE, Access::OwnerOnly)?;
        }
        Ok(())
    }
    fn append_in(&mut self, dir: DirHandle, relative: &str, bytes: &[u8]) -> Result<(), FsError> {
        self.fs.append_in(dir, relative, bytes)
    }
    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        self.fs.append(path, bytes, if_absent)
    }
    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        self.fs.hard_link(existing, new)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        self.fs.remove_file(path)
    }
    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        self.fs.remove_dir_all(path)
    }
}
