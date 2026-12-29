//! A reader's retention of its own receipts (flyingrobots/parley-vous#435): reads stay recorded
//! acts, but observing the history does not grow it without bound. Every recorded read and
//! drill-down keeps the newest receipts of its reader's reads by the core's own retention, never
//! touches a tool's receipts, defers while another read is in flight, gives back what it set
//! aside when a read starts under it, and leaves evidence that what it deleted expired. Reference:
//! `docs/topics/parley-read/core-retention.md`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_query_common;

use std::cell::{Cell, RefCell};
use std::num::NonZeroU64;

mod read_local_user;
use parley_vous_core::memory::{
    MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams,
};
use parley_vous_core::port::{
    Access, ByteWindow, DirHandle, Filesystem, FsError, IfAbsent, Metadata, MonotonicNanos,
    UnixMillis, UnixNanos,
};
use parley_vous_core::read::{
    AskerRequest, DefectCode, OpenAnswer, OpenOutcome, OpenOutcomeKind, OpenRequest, Opened,
    QueryAnswer, QueryOptions, ReaderIdentity, ReaderRetention, RecordRequest, WindowRequest,
};
use read_local_user::{open_records, query_receipts};
use read_query_common::{RECEIPTS, T0, WIDE, World, answered, end, head, receipt_path, request};
use serde_json::{Value, json};

// ---- the world and its clocks ---------------------------------------------------------------------

const WALL: i64 = 1_796_181_228_333;

/// The reader the core records its reads as.
fn reader() -> String {
    ReaderIdentity::core().name
}

/// Read options keeping the newest `n` read receipts.
fn keep(n: u64) -> QueryOptions {
    QueryOptions {
        retention: ReaderRetention::KeepLast(NonZeroU64::new(n).unwrap()),
        ..QueryOptions::default()
    }
}

fn keep_all() -> QueryOptions {
    QueryOptions {
        retention: ReaderRetention::KeepAll,
        ..QueryOptions::default()
    }
}

/// Moves both clocks on to step `i`, so what is written next is newer than all before it: the
/// filesystem's (modification times, which retention orders by) and the wall clock (run ids).
fn tick(fs: &mut MemoryFilesystem, clock: &mut MemoryClock, i: i64) {
    fs.set_time(UnixNanos::new(i * 1_000_000_000));
    clock.set_wall(UnixMillis::new(WALL + i * 1_000));
}

fn ask(w: &mut World, i: i64, opts: &QueryOptions) -> QueryAnswer {
    tick(&mut w.fs, &mut w.clock, i);
    let answer = answered(w.ask_with(&request("what-ran", WIDE), opts));
    assert_eq!(answer.status, 0, "read {i}");
    answer
}

fn name_of(path: &str) -> String {
    path.rsplit('/').next().unwrap().to_owned()
}

fn dir_of(path: &str) -> String {
    path.rsplit_once('/').unwrap().0.to_owned()
}

fn lines_of(fs: &MemoryFilesystem, path: &str) -> Vec<Value> {
    String::from_utf8(fs.read(path).unwrap())
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

/// The `receipt.step` lines of the receipt at `path` that record retention.
fn retention_steps(fs: &MemoryFilesystem, path: &str) -> Vec<Value> {
    lines_of(fs, path)
        .into_iter()
        .filter(|l| {
            l["event"] == "receipt.step"
                && l["decision"]
                    .as_str()
                    .is_some_and(|d| d.starts_with("retention"))
        })
        .collect()
}

/// The names beneath `dir`, sorted.
fn names(fs: &MemoryFilesystem, dir: &str) -> Vec<String> {
    let mut names = fs.list_dir(dir).unwrap();
    names.sort();
    names
}

// ---- seeded receipts ------------------------------------------------------------------------------

fn stamp(id: &str) -> Value {
    json!({"id": id, "version": "1.0.0"})
}

/// The head of a run of `tool` under `argv`, its `resolved` as given.
fn head_of(run: &str, tool: &str, argv: &[&str], resolved: &Value) -> Value {
    json!({"event": "receipt.head", "t": T0, "seq": 1, "run": run, "tool": tool, "v": "0.1.0",
        "argv": argv, "resolved": resolved, "inputs": [],
        "_schema": stamp("parley-vous.receipt.head")})
}

/// The head of a recorded read of `tool`: `argv` the program and the command, `resolved` naming
/// the command, as the core records a read (`read`) or a drill-down (`open`).
fn read_head(run: &str, tool: &str, command: &str) -> Value {
    head_of(run, tool, &[tool, command], &json!({"command": command}))
}

/// The bytes of a receipt of `lines`.
fn text(lines: &[Value]) -> Vec<u8> {
    let mut text = String::new();
    for l in lines {
        text.push_str(&l.to_string());
        text.push('\n');
    }
    text.into_bytes()
}

/// A recorded read of `tool`, ended unless `in_flight`.
fn read_receipt(run: &str, tool: &str, in_flight: bool) -> Vec<u8> {
    let mut lines = vec![read_head(run, tool, "read")];
    if !in_flight {
        lines.push(end(run, 2, T0, 0));
    }
    text(&lines)
}

fn seed(fs: &mut MemoryFilesystem, run: &str, bytes: &[u8]) -> String {
    fs.create_dir_all(RECEIPTS, Access::Default).unwrap();
    let path = receipt_path(run);
    fs.create_new(&path, bytes, Access::Default).unwrap();
    path
}

/// A run id older than any a read makes here, `n` apart.
fn old_run(n: u32) -> String {
    format!("01M81NYC9E28S33150VJB{n:05}")
}

// ---- the policy -----------------------------------------------------------------------------------

/// Golden: many reads, and retention keeps the newest N of them. Each deletion is recorded by the
/// read that made it, naming the receipt, so no read receipt goes without a trace.
#[test]
fn reads_keep_the_newest_n_of_their_own_receipts_and_record_each_deletion() {
    let mut w = World::new();
    let opts = keep(3);
    let mut receipts = Vec::new();
    for (i, tick) in (1..=6).enumerate() {
        let receipt = ask(&mut w, tick, &opts).receipt;
        // Inspect the retention trace while this read's receipt still exists.
        let steps = retention_steps(&w.fs, &receipt);
        receipts.push(receipt);
        if i < 3 {
            // Within the count: nothing to record.
            assert!(steps.is_empty(), "read {}: {steps:?}", i + 1);
            continue;
        }
        assert_eq!(steps.len(), 1, "read {}: {steps:?}", i + 1);
        let step = &steps[0];
        assert_eq!(step["decision"], "retention: deleted 1 receipt bundle(s)");
        assert_eq!(step["detail"]["scope"], "reads");
        assert_eq!(step["detail"]["count"], 3);
        assert_eq!(
            step["detail"]["receipts"],
            json!([name_of(&receipts[i - 3])]),
            "read {} deletes the oldest read receipt",
            i + 1
        );
    }
    for (i, receipt) in receipts.iter().enumerate() {
        assert_eq!(w.exists(receipt), i >= 3, "read {} at {receipt}", i + 1);
    }
}

/// The default keeps a hundred, and a read that may delete says so in its head: a `delete`
/// bookkeeping effect over the receipt directory (spec §4.3). One that keeps all declares none
/// and deletes nothing.
#[test]
fn the_default_keeps_a_hundred_and_a_read_declares_the_deletion_it_may_make() {
    assert_eq!(
        QueryOptions::default().retention,
        ReaderRetention::KeepLast(NonZeroU64::new(100).unwrap())
    );
    let mut w = World::new();
    let answer = ask(&mut w, 1, &QueryOptions::default());
    let head = &lines_of(&w.fs, &answer.receipt)[0];
    let bookkeeping = head["effects"]["bookkeeping"].as_array().unwrap();
    let scope = format!("{}/", dir_of(&answer.receipt));
    assert!(
        bookkeeping.contains(&json!({"op": "delete", "scope": scope})),
        "{bookkeeping:?}"
    );

    let mut w = World::new();
    let receipts: Vec<String> = (1..=3)
        .map(|i| ask(&mut w, i, &keep_all()).receipt)
        .collect();
    for receipt in &receipts {
        assert!(w.exists(receipt), "{receipt}");
        let head = &lines_of(&w.fs, receipt)[0];
        let bookkeeping = head["effects"]["bookkeeping"].as_array().unwrap();
        assert!(
            bookkeeping.iter().all(|entry| entry["op"] != "delete"),
            "{bookkeeping:?}"
        );
    }
}

/// Known failure mode: deleting a tool's receipt. Reader retention counts and deletes only this
/// reader's recorded reads: never a tool's receipt, never another reader's reads, and never a run
/// of the reader's own program that is not a read (a discovery run, say), however old.
#[test]
fn reader_retention_never_touches_a_receipt_that_is_not_one_of_its_own_reads() {
    let mut w = World::new();
    tick(&mut w.fs, &mut w.clock, 0);
    let mut kept = Vec::new();
    for n in 1..=3 {
        let run = old_run(n);
        kept.push(seed(
            &mut w.fs,
            &run,
            &text(&[head(&run, 1, T0), end(&run, 2, T0, 0)]),
        ));
    }
    let run = old_run(4);
    kept.push(seed(
        &mut w.fs,
        &run,
        &text(&[
            head_of(&run, &reader(), &[&reader(), "--help"], &json!({})),
            end(&run, 2, T0, 0),
        ]),
    ));
    let run = old_run(5);
    kept.push(seed(
        &mut w.fs,
        &run,
        &read_receipt(&run, "another-reader", false),
    ));
    let receipts: Vec<String> = (1..=3).map(|i| ask(&mut w, i, &keep(1)).receipt).collect();
    assert_eq!(
        dir_of(&receipts[0]),
        RECEIPTS,
        "the reads share the directory"
    );
    for receipt in &kept {
        assert!(w.exists(receipt), "{receipt} was deleted");
    }
    assert!(!w.exists(&receipts[0]) && !w.exists(&receipts[1]));
    assert!(w.exists(&receipts[2]));
}

// ---- the consistency boundary ---------------------------------------------------------------------

/// A pass never deletes while another read is in flight in the directory (its receipt has no
/// `end` yet), whichever reader made it: that read may have listed what the pass would delete.
/// It defers, deletes nothing, and records why, naming the read in flight.
#[test]
fn a_pass_defers_while_any_read_is_in_flight_and_says_so() {
    for tool in [reader(), String::from("another-reader")] {
        let mut w = World::new();
        tick(&mut w.fs, &mut w.clock, 0);
        let complete: Vec<String> = (1..=2)
            .map(|n| {
                let run = old_run(n);
                seed(&mut w.fs, &run, &read_receipt(&run, &reader(), false))
            })
            .collect();
        let active = old_run(9);
        seed(&mut w.fs, &active, &read_receipt(&active, &tool, true));
        let answer = ask(&mut w, 1, &keep(1));
        for receipt in &complete {
            assert!(
                w.exists(receipt),
                "{tool}: {receipt} deleted under a read in flight"
            );
        }
        let steps = retention_steps(&w.fs, &answer.receipt);
        assert_eq!(steps.len(), 1, "{tool}: {steps:?}");
        assert_eq!(steps[0]["decision"], "retention: deferred");
        assert_eq!(
            steps[0]["detail"]["active"],
            json!([format!("{active}.jsonl")]),
            "{tool}"
        );
    }
}

/// A tool's run in flight is not a read: it lists nothing, so the pass goes ahead.
#[test]
fn a_tools_run_in_flight_does_not_defer_the_pass() {
    let mut w = World::new();
    tick(&mut w.fs, &mut w.clock, 0);
    let complete: Vec<String> = (1..=2)
        .map(|n| {
            let run = old_run(n);
            seed(&mut w.fs, &run, &read_receipt(&run, &reader(), false))
        })
        .collect();
    let running = old_run(9);
    let tool_run = seed(&mut w.fs, &running, &text(&[head(&running, 1, T0)]));
    ask(&mut w, 1, &keep(1));
    for receipt in &complete {
        assert!(!w.exists(receipt), "{receipt} kept");
    }
    assert!(w.exists(&tool_run));
}

/// The memory filesystem, with another program acting between the core's calls:
///
/// - `set_aside`: the first read of `victim` finds it moved to `held`, as a retention pass moves
///   a receipt aside before it checks it;
/// - `give_back`: the first read of `held` finds it moved back to `victim`, as a pass that found a
///   read in flight gives it back;
/// - `read_starts`: just after a receipt named `.0` is moved aside, a read's receipt (`.2`) is
///   created at `.1`, as a read that starts while a pass is deciding.
struct Hooked {
    fs: RefCell<MemoryFilesystem>,
    set_aside: Option<(String, String)>,
    set_aside_done: Cell<bool>,
    give_back: bool,
    give_back_done: Cell<bool>,
    read_starts: Option<(String, String, Vec<u8>)>,
}

impl Hooked {
    fn new(fs: MemoryFilesystem) -> Self {
        Self {
            fs: RefCell::new(fs),
            set_aside: None,
            set_aside_done: Cell::new(false),
            give_back: false,
            give_back_done: Cell::new(false),
            read_starts: None,
        }
    }

    fn shift(&self, from: &str, to: &str) {
        let mut fs = self.fs.borrow_mut();
        let bytes = fs.read(from).unwrap();
        fs.remove_file(from).unwrap();
        fs.create_new(to, &bytes, Access::Default).unwrap();
    }

    fn before_read(&self, path: &str) {
        let Some((victim, held)) = &self.set_aside else {
            return;
        };
        if path == victim && !self.set_aside_done.replace(true) {
            self.shift(victim, held);
        } else if self.give_back && path == held && !self.give_back_done.replace(true) {
            self.shift(held, victim);
        }
    }
}

impl Filesystem for Hooked {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        self.before_read(path);
        self.fs.borrow().read(path)
    }
    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        self.before_read(path);
        self.fs.borrow().read_at(path, window)
    }
    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        self.fs.borrow().metadata(path)
    }
    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        self.fs.borrow().list_dir(path)
    }
    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        self.fs.borrow().canonicalize(path)
    }
    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        self.fs.get_mut().create_dir_all(path, access)
    }
    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        self.fs.get_mut().create_new(path, bytes, access)
    }
    fn creates_anchored(&self) -> bool {
        true
    }
    fn open_dir(&mut self, path: &str) -> Result<DirHandle, FsError> {
        self.fs.get_mut().open_dir(path)
    }
    fn close_dir(&mut self, dir: DirHandle) {
        self.fs.get_mut().close_dir(dir);
    }
    fn create_new_in(
        &mut self,
        dir: DirHandle,
        relative: &str,
        bytes: &[u8],
        access: Access,
    ) -> Result<(), FsError> {
        self.fs
            .get_mut()
            .create_new_in(dir, relative, bytes, access)
    }
    fn remove_in(&mut self, dir: DirHandle, relative: &str) -> Result<(), FsError> {
        self.fs.get_mut().remove_in(dir, relative)
    }
    fn metadata_in(&self, dir: DirHandle, relative: &str) -> Result<Metadata, FsError> {
        self.fs.borrow().metadata_in(dir, relative)
    }
    fn open_dir_to_read(&mut self, path: &str) -> Result<DirHandle, FsError> {
        self.fs.get_mut().open_dir_to_read(path)
    }
    fn list_dir_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<String>, FsError> {
        self.fs.borrow().list_dir_in(dir, relative)
    }
    fn read_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<u8>, FsError> {
        self.fs.borrow().read_in(dir, relative)
    }
    fn read_at_in(
        &self,
        dir: DirHandle,
        relative: &str,
        window: ByteWindow,
    ) -> Result<Vec<u8>, FsError> {
        self.fs.borrow().read_at_in(dir, relative, window)
    }
    fn remove_dir_all_in(&mut self, dir: DirHandle, relative: &str) -> Result<(), FsError> {
        self.fs.get_mut().remove_dir_all_in(dir, relative)
    }
    fn rename_in(&mut self, dir: DirHandle, from: &str, to: &str) -> Result<(), FsError> {
        self.fs.get_mut().rename_in(dir, from, to)?;
        if self
            .read_starts
            .as_ref()
            .is_some_and(|(name, ..)| name == from)
        {
            let (_, path, bytes) = self.read_starts.take().unwrap();
            self.fs
                .get_mut()
                .create_new(&path, &bytes, Access::Default)
                .unwrap();
        }
        Ok(())
    }
    fn supports_rename_in(&self) -> bool {
        true
    }
    fn supports_remove_dir_all_in(&self) -> bool {
        true
    }
    fn append_in(&mut self, dir: DirHandle, relative: &str, bytes: &[u8]) -> Result<(), FsError> {
        self.fs.get_mut().append_in(dir, relative, bytes)
    }
    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        self.fs.get_mut().append(path, bytes, if_absent)
    }
    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        self.fs.get_mut().hard_link(existing, new)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        self.fs.get_mut().remove_file(path)
    }
    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        self.fs.get_mut().remove_dir_all(path)
    }
}

/// A world whose filesystem is [`Hooked`].
struct HookedWorld {
    fs: Hooked,
    env: MemoryEnvironment,
    clock: MemoryClock,
    random: MemoryRandomness,
    streams: MemoryStreams,
}

impl HookedWorld {
    fn new() -> Self {
        let w = World::new();
        Self {
            fs: Hooked::new(w.fs),
            env: w.env,
            clock: MemoryClock::new(UnixMillis::new(WALL), MonotonicNanos::new(0)),
            random: MemoryRandomness::from_seed(11),
            streams: MemoryStreams::new(),
        }
    }

    fn ask(&mut self, i: i64, opts: &QueryOptions) -> QueryAnswer {
        tick(self.fs.fs.get_mut(), &mut self.clock, i);
        answered(
            query_receipts(
                &mut self.fs,
                &self.env,
                &mut self.clock,
                &mut self.random,
                &mut self.streams,
                &request("what-ran", WIDE),
                opts,
            )
            .unwrap(),
        )
    }
}

/// The quarantine name a pass gives a receipt it sets aside.
fn held_name(run: &str) -> String {
    format!(".retention-{}-{run}.held", "0".repeat(32))
}

/// The other half of the boundary: a read lists a receipt, and before it reads it a pass sets it
/// aside to check it. The pass will give it back, since the read is in flight; the read finds it
/// under its quarantine name meanwhile, or back under its own, and loses nothing.
#[test]
fn a_read_loses_nothing_a_pass_set_aside_after_the_read_listed_it() {
    for give_back in [false, true] {
        let mut w = HookedWorld::new();
        let run = old_run(1);
        let victim = seed(
            w.fs.fs.get_mut(),
            &run,
            &read_receipt(&run, &reader(), false),
        );
        let held = format!("{RECEIPTS}/{}", held_name(&run));
        w.fs.set_aside = Some((victim.clone(), held));
        w.fs.give_back = give_back;
        let answer = w.ask(1, &keep_all());
        assert!(w.fs.set_aside_done.get(), "the receipt was set aside");
        let bundle = answer.load.bundles.iter().find(|b| b.run == run);
        assert!(
            bundle.is_some_and(|b| b.records.len() == 2),
            "give_back {give_back}: {:?}",
            answer
                .load
                .bundles
                .iter()
                .map(|b| &b.run)
                .collect::<Vec<_>>()
        );
        assert!(
            answer
                .load
                .defects
                .iter()
                .all(|d| d.code != DefectCode::ReceiptUnreadable),
            "give_back {give_back}: {:?}",
            answer.load.defects
        );
    }
}

/// A read that starts after a pass decided, and before the pass deletes what it set aside, is in
/// flight when the pass checks what it set aside: the pass gives the receipt back under its own
/// name, deletes nothing, and records that it deferred to the read.
#[test]
fn a_pass_gives_back_what_it_set_aside_when_a_read_starts_meanwhile() {
    let mut w = HookedWorld::new();
    let run = old_run(1);
    let bytes = read_receipt(&run, &reader(), false);
    let victim = seed(w.fs.fs.get_mut(), &run, &bytes);
    let starting = old_run(9);
    w.fs.read_starts = Some((
        format!("{run}.jsonl"),
        receipt_path(&starting),
        read_receipt(&starting, &reader(), true),
    ));
    let answer = w.ask(1, &keep(1));
    assert!(w.fs.read_starts.is_none(), "the pass set the receipt aside");
    assert_eq!(
        w.fs.fs.borrow().read(&victim).unwrap(),
        bytes,
        "given back whole"
    );
    let fs = w.fs.fs.borrow();
    assert!(
        names(&fs, RECEIPTS)
            .iter()
            .all(|name| !name.starts_with(".retention")),
        "{:?}",
        names(&fs, RECEIPTS)
    );
    let steps = retention_steps(&fs, &answer.receipt);
    assert_eq!(steps.len(), 1, "{steps:?}");
    assert_eq!(steps[0]["decision"], "retention: deferred");
    assert_eq!(
        steps[0]["detail"]["active"],
        json!([format!("{starting}.jsonl")])
    );
}

// ---- expired evidence -----------------------------------------------------------------------------

fn open_request(run: &str, seq: u64) -> OpenRequest {
    OpenRequest {
        asker: Some(AskerRequest {
            tool: Some("t".to_owned()),
            ..AskerRequest::default()
        }),
        view: Some("what-ran".to_owned()),
        window: Some(WindowRequest {
            from: Some(json!(WIDE.0)),
            to: Some(json!(WIDE.1)),
            ..WindowRequest::default()
        }),
        records: Some(vec![RecordRequest {
            run: Some(run.to_owned()),
            seq: Some(json!(seq)),
        }]),
        ..OpenRequest::default()
    }
}

fn open_one(w: &mut World, i: i64, run: &str, seq: u64) -> Opened {
    tick(&mut w.fs, &mut w.clock, i);
    let outcome = open_records(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.random,
        &mut w.streams,
        &open_request(run, seq),
        &keep_all(),
    )
    .unwrap();
    let answer: OpenAnswer = match outcome {
        OpenOutcome::Answered(answer) => *answer,
        other => panic!("not answered: {other:?}"),
    };
    answer.opened.into_iter().next().unwrap()
}

/// A lens names a read by `(run, seq)`; once retention has expired that read, opening it says the
/// evidence expired and which read's retention deleted it: unavailable, never silently missing.
/// When the receipt of the read that deleted it has expired too, the newest record of reader
/// retention still says that reads up to a later run have expired here, so a missing read is
/// reported as possibly expired. A run newer than anything expired is plainly not found.
#[test]
fn an_expired_read_is_reported_as_unavailable_not_silently_missing() {
    let mut w = World::new();
    let opts = keep(2);
    let first = ask(&mut w, 1, &opts);
    ask(&mut w, 2, &opts);
    let third = ask(&mut w, 3, &opts);
    assert!(!w.exists(&first.receipt));

    let opened = open_one(&mut w, 4, &first.query.run, first.query.seq);
    assert_eq!(opened.outcome, OpenOutcomeKind::RunNotFound);
    let problem = opened.problem.unwrap();
    assert!(problem.contains("expired"), "{problem}");
    assert!(
        problem.contains(&third.run),
        "names the read that deleted it: {problem}"
    );
    assert!(opened.remedy.is_some_and(|r| !r.is_empty()));

    // The read that deleted it expires in its turn.
    ask(&mut w, 5, &opts);
    ask(&mut w, 6, &opts);
    assert!(!w.exists(&third.receipt));
    let opened = open_one(&mut w, 7, &first.query.run, first.query.seq);
    assert_eq!(opened.outcome, OpenOutcomeKind::RunNotFound);
    let problem = opened.problem.unwrap();
    assert!(problem.contains("may have expired"), "{problem}");

    let opened = open_one(&mut w, 8, "7ZZZZZZZZZZZZZZZZZZZZZZZZZ", 1);
    assert_eq!(opened.outcome, OpenOutcomeKind::RunNotFound);
    let problem = opened.problem.unwrap();
    assert!(!problem.contains("expired"), "{problem}");
}
