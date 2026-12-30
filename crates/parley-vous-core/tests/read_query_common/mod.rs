//! Helpers shared by the query and ranking tests: a world in memory that a read can be made in,
//! receipts seeded line by line, and the ways the tests look at an answer.

#![allow(
    unreachable_pub,
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test helper, shared by several test files, that fails loudly"
)]

use parley_vous_core::memory::{
    MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams,
};
use parley_vous_core::messages::HeadEffects;
use parley_vous_core::port::{
    Access, Clock, Filesystem, MonotonicNanos, StreamName, UnixMillis, UnixNanos,
};
use parley_vous_core::read::{
    AskerRequest, AuthoritySelection, BudgetRequest, HostAuthorityState, HostPolicyConfig, Load,
    LoadOptions, LoadedRecord, QueryAnswer, QueryDeclined, QueryOptions, QueryOutcome,
    QueryRefusal, QueryRequest, Ranked, SourceSelection, WindowRequest, load_receipts_authorized,
    query_receipts_authorized,
};
use parley_vous_core::write::{
    DeclaredSecrets, HeadInput, Question, Record, Route, Run, Scrub, SecretSet, StartConfig,
    build_head, collect_secret_values, reserve_run,
};
use serde_json::{Map, Value, json};

pub const DAY: u64 = 86_400_000;
pub const T0: u64 = 1_795_326_412_346;
/// The window every case that does not care about the window reads.
pub const WIDE: (u64, u64) = (0, T0 + 365 * DAY);
pub const RECEIPTS: &str = "/work/.parley-vous/receipts";

pub fn run_id(n: u32) -> String {
    format!("01M81NYC9E28S33150VJB{n:05}")
}

/// A working directory, a state base, a clock past every seeded record, and streams.
pub struct World {
    pub fs: MemoryFilesystem,
    pub env: MemoryEnvironment,
    pub clock: MemoryClock,
    pub random: MemoryRandomness,
    pub streams: MemoryStreams,
}

fn local_user_host() -> HostAuthorityState {
    HostAuthorityState::Established(HostPolicyConfig {
        allow_builtin_discovery: true,
        ..HostPolicyConfig::default()
    })
}

impl World {
    pub fn new() -> Self {
        let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
        fs.create_dir_all("/work", Access::Default).unwrap();
        let mut env = MemoryEnvironment::new("/work");
        env.set_var("XDG_STATE_HOME", "/state");
        Self {
            fs,
            env,
            clock: MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0)),
            random: MemoryRandomness::from_seed(7),
            streams: MemoryStreams::new(),
        }
    }

    /// Makes a read with `opts`.
    pub fn ask_with(&mut self, request: &QueryRequest, opts: &QueryOptions) -> QueryOutcome {
        query_receipts_authorized(
            &mut self.fs,
            &self.env,
            &mut self.clock,
            &mut self.random,
            &mut self.streams,
            request,
            opts,
            &AuthoritySelection::local_user(),
            &local_user_host(),
            &SourceSelection::builtin_discovery(),
        )
        .unwrap()
        .unwrap()
    }

    /// Makes a read whose time is read off `clock`, not the world's.
    pub fn ask_on<C: Clock>(&mut self, clock: &mut C, request: &QueryRequest) -> QueryOutcome {
        query_receipts_authorized(
            &mut self.fs,
            &self.env,
            clock,
            &mut self.random,
            &mut self.streams,
            request,
            &QueryOptions::default(),
            &AuthoritySelection::local_user(),
            &local_user_host(),
            &SourceSelection::builtin_discovery(),
        )
        .unwrap()
        .unwrap()
    }

    /// The lines `run`'s receipt holds, as text, each without its newline.
    pub fn receipt_lines(&self, path: &str) -> Vec<String> {
        String::from_utf8(self.fs.read(path).unwrap())
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    /// The lines a stream took, as text, each without its newline.
    pub fn stream_lines(&self, name: StreamName) -> Vec<String> {
        String::from_utf8(self.streams.written(name).to_vec())
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    /// The records of `run` in a fresh load, in `seq` order.
    pub fn records_of(&self, run: &str) -> Vec<LoadedRecord> {
        self.load()
            .bundles
            .into_iter()
            .find(|b| b.run == run)
            .map_or_else(Vec::new, |b| b.records)
    }

    /// Makes a read with the default options.
    pub fn ask(&mut self, request: &QueryRequest) -> QueryOutcome {
        self.ask_with(request, &QueryOptions::default())
    }

    /// Makes a read that must be answered.
    pub fn answer(&mut self, request: &QueryRequest) -> QueryAnswer {
        answered(self.ask(request))
    }

    /// Everything in both receipt locations now.
    pub fn load(&self) -> Load {
        load_receipts_authorized(
            &self.fs,
            &self.env,
            &AuthoritySelection::local_user(),
            &local_user_host(),
            &SourceSelection::builtin_discovery(),
            &LoadOptions::default(),
        )
        .unwrap()
        .unwrap()
    }

    /// Writes `run`'s receipt, one line per value, in the order given.
    pub fn receipt(&mut self, run: &str, lines: &[Value]) {
        let mut text = String::new();
        for l in lines {
            text.push_str(&l.to_string());
            text.push('\n');
        }
        self.fs.create_dir_all(RECEIPTS, Access::Default).unwrap();
        self.fs
            .create_new(&receipt_path(run), text.as_bytes(), Access::Default)
            .unwrap();
    }

    pub fn exists(&self, path: &str) -> bool {
        self.fs.metadata(path).is_ok()
    }
}

pub fn receipt_path(run: &str) -> String {
    format!("{RECEIPTS}/{run}.jsonl")
}

/// A complete request: asker `t`, `view`, `window`.
pub fn request(view: &str, window: (u64, u64)) -> QueryRequest {
    QueryRequest {
        asker: Some(AskerRequest {
            tool: Some("t".to_owned()),
            ..AskerRequest::default()
        }),
        view: Some(view.to_owned()),
        window: Some(WindowRequest {
            from: Some(json!(window.0)),
            to: Some(json!(window.1)),
            ..WindowRequest::default()
        }),
        ..QueryRequest::default()
    }
}

/// `request` with a budget of `records`, and `bytes` and `ms` when given.
pub fn budgeted(
    view: &str,
    window: (u64, u64),
    records: u64,
    bytes: Option<u64>,
    ms: Option<u64>,
) -> QueryRequest {
    QueryRequest {
        budget: Some(BudgetRequest {
            records: Some(json!(records)),
            bytes: bytes.map(|b| json!(b)),
            ms: ms.map(|m| json!(m)),
        }),
        ..request(view, window)
    }
}

pub fn answered(outcome: QueryOutcome) -> QueryAnswer {
    match outcome {
        QueryOutcome::Answered(answer) => *answer,
        QueryOutcome::Declined(d) => panic!("declined: {:?}", d.decline),
        QueryOutcome::Refused(r) => panic!("refused: {r:?}"),
    }
}

pub fn declined(outcome: QueryOutcome) -> QueryDeclined {
    match outcome {
        QueryOutcome::Declined(declined) => *declined,
        QueryOutcome::Answered(_) => panic!("the read answered; it should have declined"),
        QueryOutcome::Refused(r) => panic!("refused: {r:?}"),
    }
}

pub fn refused(outcome: QueryOutcome) -> Vec<QueryRefusal> {
    match outcome {
        QueryOutcome::Refused(r) => r,
        QueryOutcome::Answered(_) | QueryOutcome::Declined(_) => {
            panic!("the query was accepted; it should have been refused")
        }
    }
}

pub fn codes(outcome: QueryOutcome) -> Vec<&'static str> {
    refused(outcome).iter().map(|r| r.code.as_str()).collect()
}

// ---- lines ----------------------------------------------------------------------------------------

fn stamp(id: &str) -> Value {
    json!({"id": id, "version": "1.0.0"})
}

pub fn head(run: &str, seq: u64, t: u64) -> Value {
    json!({"event": "receipt.head", "t": t, "seq": seq, "run": run, "producer": {"tool": "count", "v": "0.1.0", "hostname": "localhost"}, "tool": "count", "v": "0.1.0",
        "argv": ["count"], "resolved": {}, "inputs": [], "_schema": stamp("parley-vous.receipt.head")})
}

pub fn step(run: &str, seq: u64, t: u64) -> Value {
    json!({"event": "receipt.step", "t": t, "seq": seq, "run": run, "producer": {"tool": "count", "v": "0.1.0", "hostname": "localhost"}, "decision": "counted the files",
        "because": "it was asked to", "_schema": stamp("parley-vous.receipt.step")})
}

pub fn end(run: &str, seq: u64, t: u64, status: u64) -> Value {
    json!({"event": "end", "t": t, "seq": seq, "run": run, "producer": {"tool": "count", "v": "0.1.0", "hostname": "localhost"}, "status": status,
        "receipt": receipt_path(run), "redacted": false, "_schema": stamp("parley-vous.end")})
}

pub fn error(run: &str, seq: u64, t: u64) -> Value {
    json!({"event": "error", "t": t, "seq": seq, "run": run, "producer": {"tool": "count", "v": "0.1.0", "hostname": "localhost"}, "code": "count.unreadable",
        "problem": "it failed", "_schema": stamp("parley-vous.error")})
}

pub fn warning(run: &str, seq: u64, t: u64) -> Value {
    json!({"event": "warning", "t": t, "seq": seq, "run": run, "code": "input.encoding_guessed",
        "problem": "no BOM; read as UTF-8", "_schema": stamp("parley-vous.warning")})
}

/// A record of the tool's own.
pub fn result(run: &str, seq: u64, t: u64) -> Value {
    json!({"event": "result", "t": t, "seq": seq, "run": run, "value": 1, "_schema": stamp("t.count")})
}

/// A head, a step and an end, stamped from `at`.
pub fn dated(w: &mut World, run: &str, at: u64) {
    w.receipt(
        run,
        &[
            head(run, 1, at),
            step(run, 2, at + 1),
            end(run, 3, at + 2, 0),
        ],
    );
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Ok,
    Failed,
    Warned,
}

/// Head, step, a warning or an error by `kind`, the tool's result unless it failed, and an end.
pub fn rich(w: &mut World, run: &str, at: u64, kind: Kind) {
    let mut lines = vec![head(run, 1, at), step(run, 2, at + 1)];
    if kind == Kind::Warned {
        lines.push(warning(run, 3, at + 2));
    }
    if kind == Kind::Failed {
        lines.push(error(run, 3, at + 2));
    } else {
        lines.push(result(run, 4, at + 3));
    }
    lines.push(end(
        run,
        5,
        at + 4,
        if kind == Kind::Failed { 2 } else { 0 },
    ));
    w.receipt(run, &lines);
}

/// A head, a result and an end: a run that recorded no decision.
pub fn silent(w: &mut World, run: &str, at: u64) {
    w.receipt(
        run,
        &[
            head(run, 1, at),
            result(run, 2, at + 1),
            end(run, 3, at + 2, 0),
        ],
    );
}

// ---- looking at an answer -------------------------------------------------------------------------

pub fn id_of(r: &LoadedRecord) -> String {
    format!("{}:{}", r.run, r.seq)
}

pub fn ids(records: &[&LoadedRecord]) -> Vec<String> {
    records.iter().map(|r| id_of(r)).collect()
}

/// The records in `(t, run, seq)` order.
pub fn time_order(records: &[&LoadedRecord]) -> Vec<String> {
    let mut sorted = records.to_vec();
    sorted.sort_by(|a, b| (a.t, &a.run, a.seq).cmp(&(b.t, &b.run, b.seq)));
    ids(&sorted)
}

pub fn events(records: &[&LoadedRecord]) -> Vec<String> {
    records
        .iter()
        .map(|r| r.event.clone().unwrap_or_default())
        .collect()
}

/// Where a record landed in the answer, from 0.
pub fn at(answer: &QueryAnswer, run: &str, seq: u64) -> usize {
    answer
        .ranking
        .ranked
        .iter()
        .position(|r| r.record.run == run && r.record.seq == seq)
        .unwrap()
}

pub fn placed<'a>(answer: &'a QueryAnswer, run: &str, seq: u64) -> &'a Ranked {
    &answer.ranking.ranked[at(answer, run, seq)]
}

// ---- runs the core's writer wrote ---------------------------------------------------------------

pub fn millis(t: u64) -> i64 {
    i64::try_from(t).unwrap()
}

/// One run of a `count` tool written by the core's writer: a head, a step, then its result, or an
/// error and status 2, then `end`. Returns the run id.
pub fn writer_run(w: &mut World, at: u64, fails: bool) -> String {
    writer_run_with(w, at, fails, None)
}

/// [`writer_run`], with `secret` declared as the variable `TOKEN` and carried in the head's
/// `resolved` as `token`, so the writer redacts it there.
pub fn writer_run_with(w: &mut World, at: u64, fails: bool, secret: Option<&str>) -> String {
    w.clock.set_wall(UnixMillis::new(millis(at)));
    let mut resolved = Map::new();
    resolved.insert("path".to_owned(), json!("/work"));
    if let Some(secret) = secret {
        w.env.set_var("TOKEN", secret);
        resolved.insert("token".to_owned(), json!(secret));
    }
    let secrets = SecretSet::new(secret);
    let question = Question {
        tool: "count",
        version: "0.1.0",
        command: "count",
        resolved: &resolved,
    };
    let inv = question.inv(&secrets, &[]).unwrap().unwrap();
    let cfg = StartConfig {
        tool: "count",
        version: "0.1.0",
        session: None,
        inv: Some(&inv),
        dry_run: false,
        secrets,
        early_failure: None,
    };
    let mut random = MemoryRandomness::from_seed(at);
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut random,
        &mut w.streams,
        &cfg,
    )
    .unwrap();
    let began = reserved
        .bootstrap(&mut w.fs, &mut w.clock, &mut w.streams, &cfg)
        .unwrap();
    let mut run = Run::new(began);
    let argv = vec!["count".to_owned()];
    let declared = DeclaredSecrets::classify(secret.map(|_| "TOKEN"));
    let supplied = collect_secret_values(&argv, &declared, &w.env).unwrap();
    let effects = HeadEffects {
        reads: Some(vec!["<cwd>/**".into()]),
        writes: Some(vec![]),
        network: Some(false),
        idempotent: Some(true),
        extra: Map::new(),
    };
    let head = build_head(
        &HeadInput {
            tool: "count",
            version: "0.1.0",
            inv: Some(&inv),
            session: None,
            argv: &argv,
            resolved: &resolved,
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
    let mut emit = |w: &mut World, route: Route, text: &str| {
        w.clock.set_wall(UnixMillis::new(millis(at + 1)));
        run.emit(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            route,
            &Record::parse(text).unwrap(),
            &Scrub::Tool,
        )
        .unwrap();
    };
    emit(
        w,
        Route::Receipt,
        r#"{"event":"receipt.step","decision":"walked the tree","because":"counting needs every file","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}"#,
    );
    if fails {
        emit(
            w,
            Route::Stderr,
            r#"{"event":"error","code":"count.unreadable","problem":"a dangling symlink","_schema":{"id":"parley-vous.error","version":"1.0.0"}}"#,
        );
    } else {
        emit(
            w,
            Route::Stdout,
            r#"{"event":"result","files":1,"_schema":{"id":"count.result","version":"1.0.0"}}"#,
        );
    }
    let id = run.started().writer.id().to_owned();
    w.clock.set_wall(UnixMillis::new(millis(at + 2)));
    let ended = run
        .end(
            &mut w.fs,
            &mut w.clock,
            &mut w.streams,
            if fails { 2 } else { 0 },
        )
        .unwrap();
    assert_eq!(ended.status, if fails { 2 } else { 0 });
    id
}

// ---- clocks ----------------------------------------------------------------------------------------

/// A clock whose wall reading is fixed and whose monotonic readings follow a script, in
/// milliseconds: each reading takes the next, and the last repeats. `taken` counts the readings.
pub struct Scripted {
    pub wall: UnixMillis,
    pub script: Vec<u64>,
    pub taken: usize,
}

impl Scripted {
    pub fn new(script: &[u64]) -> Self {
        Self {
            wall: UnixMillis::new(1_796_181_228_333),
            script: script.to_vec(),
            taken: 0,
        }
    }
}

impl Clock for Scripted {
    fn wall(&mut self) -> UnixMillis {
        self.wall
    }

    fn monotonic(&mut self) -> MonotonicNanos {
        let at = self.taken.min(self.script.len() - 1);
        self.taken += 1;
        MonotonicNanos::new(self.script[at] * 1_000_000)
    }
}

/// The process's own clocks: the wall clock and `Instant`, for the one case that runs on real time.
pub struct RealClock {
    origin: std::time::Instant,
}

impl RealClock {
    pub fn new() -> Self {
        Self {
            origin: std::time::Instant::now(),
        }
    }
}

impl Clock for RealClock {
    fn wall(&mut self) -> UnixMillis {
        let since = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap();
        UnixMillis::new(i64::try_from(since.as_millis()).unwrap())
    }

    fn monotonic(&mut self) -> MonotonicNanos {
        MonotonicNanos::new(u64::try_from(self.origin.elapsed().as_nanos()).unwrap())
    }
}

/// A clock whose wall reading moves on by one millisecond at every reading, from `base`, and whose
/// monotonic clock stands still. `taken` counts the wall readings.
pub struct Ticking {
    pub base: i64,
    pub taken: i64,
}

impl Clock for Ticking {
    fn wall(&mut self) -> UnixMillis {
        let at = self.base + self.taken;
        self.taken += 1;
        UnixMillis::new(at)
    }

    fn monotonic(&mut self) -> MonotonicNanos {
        MonotonicNanos::new(0)
    }
}
