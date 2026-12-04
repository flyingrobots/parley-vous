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
use parley_vous_core::port::{Access, Filesystem, MonotonicNanos, UnixMillis, UnixNanos};
use parley_vous_core::read::{
    AskerRequest, Load, LoadOptions, LoadedRecord, QueryAnswer, QueryOptions, QueryOutcome,
    QueryRefusal, QueryRequest, Ranked, WindowRequest, load_receipts, query_receipts,
};
use serde_json::{Value, json};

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
        query_receipts(
            &mut self.fs,
            &self.env,
            &mut self.clock,
            &mut self.random,
            &mut self.streams,
            request,
            opts,
        )
        .unwrap()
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
        load_receipts(&self.fs, &self.env, &LoadOptions::default()).unwrap()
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
        }),
        ..QueryRequest::default()
    }
}

pub fn answered(outcome: QueryOutcome) -> QueryAnswer {
    match outcome {
        QueryOutcome::Answered(answer) => *answer,
        QueryOutcome::Refused(r) => panic!("refused: {r:?}"),
    }
}

pub fn refused(outcome: QueryOutcome) -> Vec<QueryRefusal> {
    match outcome {
        QueryOutcome::Refused(r) => r,
        QueryOutcome::Answered(_) => panic!("the query was accepted; it should have been refused"),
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
    json!({"event": "receipt.head", "t": t, "seq": seq, "run": run, "tool": "count", "v": "0.1.0",
        "argv": ["count"], "resolved": {}, "inputs": [], "_schema": stamp("parley-vous.receipt.head")})
}

pub fn step(run: &str, seq: u64, t: u64) -> Value {
    json!({"event": "receipt.step", "t": t, "seq": seq, "run": run, "decision": "counted the files",
        "because": "it was asked to", "_schema": stamp("parley-vous.receipt.step")})
}

pub fn end(run: &str, seq: u64, t: u64, status: u64) -> Value {
    json!({"event": "end", "t": t, "seq": seq, "run": run, "status": status,
        "receipt": receipt_path(run), "redacted": false, "_schema": stamp("parley-vous.end")})
}

pub fn error(run: &str, seq: u64, t: u64) -> Value {
    json!({"event": "error", "t": t, "seq": seq, "run": run, "code": "count.unreadable",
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
