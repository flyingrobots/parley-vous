//! Focused hardening tests for reader receipt retention follow-ups (#727 from #447).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_query_common;

use std::cell::Cell;
use std::num::NonZeroU64;

mod read_local_user;
use parley_vous_core::digest::sha256_hex;
use parley_vous_core::location::state_receipt_dir;
use parley_vous_core::memory::{
    MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams,
};
use parley_vous_core::port::{
    Access, ByteWindow, DirHandle, Filesystem, FsError, IfAbsent, Metadata, MonotonicNanos,
    UnixMillis, UnixNanos,
};
use parley_vous_core::read::{
    AskerRequest, LoadOptions, LocateOptions, OpenAnswer, OpenOutcome, OpenOutcomeKind,
    OpenRequest, Opened, QueryAnswer, QueryOptions, ReaderIdentity, ReaderRetention, RecordRequest,
    SidecarState, WindowRequest,
};
use read_local_user::{load_receipts, locate_receipt_files, open_records, query_receipts};
use read_query_common::{RECEIPTS, T0, WIDE, World, answered, end, receipt_path, request};
use serde_json::{Value, json};

const WALL: i64 = 1_796_181_228_333;

fn reader() -> String {
    ReaderIdentity::core().name
}

fn keep(n: u64) -> QueryOptions {
    QueryOptions {
        retention: ReaderRetention::KeepLast(NonZeroU64::new(n).unwrap()),
        ..QueryOptions::default()
    }
}

fn tick(fs: &mut MemoryFilesystem, clock: &mut MemoryClock, i: i64) {
    fs.set_time(UnixNanos::new(i * 1_000_000_000));
    clock.set_wall(UnixMillis::new(WALL + i * 1_000));
}

fn old_run(n: u32) -> String {
    format!("01M81NYC9E28S33150VJB{n:05}")
}

fn stamp(id: &str) -> Value {
    json!({"id": id, "version": "1.0.0"})
}

fn read_head(run: &str, tool: &str, command: &str) -> Value {
    json!({
        "event": "receipt.head",
        "t": T0,
        "seq": 1,
        "run": run,
        "tool": tool,
        "v": "0.1.0",
        "argv": [tool, command],
        "resolved": {"command": command},
        "inputs": [],
        "_schema": stamp("parley-vous.receipt.head"),
    })
}

fn text(lines: &[Value]) -> Vec<u8> {
    let mut out = String::new();
    for line in lines {
        out.push_str(&line.to_string());
        out.push('\n');
    }
    out.into_bytes()
}

fn token(n: u8) -> String {
    format!("{n:02x}").repeat(16)
}

fn digest_prefix(line_without_nl: &[u8]) -> String {
    sha256_hex(line_without_nl).chars().take(16).collect()
}

/// Item 1: directory enumeration recovers quarantined `.held` receipts when `<stem>.jsonl` is absent.
#[test]
fn locate_and_load_recover_quarantined_receipt_during_enumeration() {
    let mut w = World::new();
    let run = old_run(1);
    let held_name = format!(".retention-{}-{run}.held", token(0xab));
    let bytes = text(&[read_head(&run, &reader(), "read"), end(&run, 2, T0, 0)]);
    w.fs.create_dir_all(RECEIPTS, Access::Default).unwrap();
    w.fs.create_new(&format!("{RECEIPTS}/{held_name}"), &bytes, Access::Default)
        .unwrap();

    let located = locate_receipt_files(&w.fs, &w.env, &LocateOptions::default()).unwrap();
    assert!(
        located.files.iter().any(|f| f.path == receipt_path(&run)),
        "expected logical receipt path {} in {:?}",
        receipt_path(&run),
        located.files
    );

    let load = load_receipts(&w.fs, &w.env, &LoadOptions::default()).unwrap();
    let bundle = load.bundles.iter().find(|b| b.run == run);
    assert!(
        bundle.is_some_and(|b| b.records.len() == 2),
        "expected recovered bundle with 2 records, got {:?}",
        load.bundles.iter().map(|b| &b.run).collect::<Vec<_>>()
    );
}

/// Item 2: sidecars quarantined under the same token are recovered alongside a quarantined receipt.
#[test]
fn load_recovers_sidecars_alongside_quarantined_receipt() {
    let mut w = World::new();
    let run = old_run(2);
    let tok = token(0xcd);
    let head = read_head(&run, &reader(), "read");
    let head_line = head.to_string();
    let owner = digest_prefix(head_line.as_bytes());
    let stored = json!({
        "event": "tool.detail",
        "t": T0,
        "seq": 2,
        "run": run,
        "note": "recovered from quarantined sidecar",
    });
    let stored_bytes = format!("{stored}\n").into_bytes();
    let sidecar_rel = format!("{run}/0002.json");
    let sidecar_event = json!({
        "event": "sidecar",
        "t": T0,
        "seq": 3,
        "run": run,
        "source": 2,
        "path": sidecar_rel,
        "bytes": stored_bytes.len(),
        "sha256": sha256_hex(&stored_bytes),
        "_schema": stamp("parley-vous.sidecar"),
    });
    let receipt_bytes = text(&[head, sidecar_event, end(&run, 4, T0, 0)]);

    let held_name = format!(".retention-{tok}-{run}.held");
    let sidecars_dir = format!(".retention-{tok}-{run}-{owner}.sidecars");
    w.fs.create_dir_all(&format!("{RECEIPTS}/{sidecars_dir}"), Access::Default)
        .unwrap();
    w.fs.create_new(
        &format!("{RECEIPTS}/{sidecars_dir}/0002.json"),
        &stored_bytes,
        Access::Default,
    )
    .unwrap();
    w.fs.create_new(
        &format!("{RECEIPTS}/{held_name}"),
        &receipt_bytes,
        Access::Default,
    )
    .unwrap();

    let load = load_receipts(&w.fs, &w.env, &LoadOptions::default()).unwrap();
    let bundle = load
        .bundles
        .iter()
        .find(|b| b.run == run)
        .expect("bundle recovered");
    assert_eq!(bundle.sidecars.len(), 1);
    assert_eq!(
        bundle.sidecars[0].state,
        SidecarState::Intact,
        "sidecar should be recovered as Intact: {:?}",
        bundle.sidecars[0]
    );
    assert!(
        bundle.records.iter().any(|r| r.seq == 2 && r.from_sidecar),
        "record seq 2 should be restored from sidecar"
    );
}

/// Item 3: an active receipt whose head is >64 KiB (so `long_line_fields` cannot prove it is not
/// a recorded read) must still protect against reader retention deletion while in flight.
#[test]
fn oversized_active_head_defers_reader_retention() {
    let mut w = World::new();
    tick(&mut w.fs, &mut w.clock, 1);
    let old = old_run(3);
    w.fs.create_dir_all(RECEIPTS, Access::Default).unwrap();
    w.fs.create_new(
        &receipt_path(&old),
        &text(&[read_head(&old, &reader(), "read"), end(&old, 2, T0, 0)]),
        Access::Default,
    )
    .unwrap();

    tick(&mut w.fs, &mut w.clock, 2);
    let active = old_run(4);
    let pad = "x".repeat(70 * 1024);
    let big_head = json!({
        "event": "receipt.head",
        "t": T0,
        "seq": 1,
        "run": active,
        "tool": reader(),
        "v": "0.1.0",
        "argv": [reader(), "read"],
        "resolved": {"command": "read", "pad": pad},
        "inputs": [],
        "_schema": stamp("parley-vous.receipt.head"),
    });
    assert!(big_head.to_string().len() > 64 * 1024);
    w.fs.create_new(&receipt_path(&active), &text(&[big_head]), Access::Default)
        .unwrap();

    tick(&mut w.fs, &mut w.clock, 3);
    let answer = answered(w.ask_with(&request("what-ran", WIDE), &keep(1)));
    assert!(
        w.exists(&receipt_path(&old)),
        "old receipt must NOT be deleted while an oversized active head is in flight"
    );
    let lines: Vec<Value> = String::from_utf8(w.fs.read(&answer.receipt).unwrap())
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let step = lines
        .iter()
        .find(|l| l["event"] == "receipt.step" && l["decision"] == "retention: deferred");
    assert!(
        step.is_some(),
        "expected retention: deferred step: {lines:?}"
    );
    assert_eq!(
        step.unwrap()["detail"]["active"],
        json!([format!("{active}.jsonl")])
    );
}

/// Item 4 (dry-run exclusion): a dry-run retention step (`retention: would delete ...`) must NOT
/// cause `open_records` to claim a missing run was deleted by reader retention.
#[test]
fn dry_run_retention_step_does_not_claim_run_expired() {
    let mut w = World::new();
    tick(&mut w.fs, &mut w.clock, 1);
    let missing_run = old_run(10);
    let reader_run = old_run(11);
    let dry_step = json!({
        "event": "receipt.step",
        "t": T0,
        "seq": 2,
        "run": reader_run,
        "decision": "retention: would delete 1 receipt bundle(s)",
        "because": "dry run",
        "detail": {
            "scope": "reads",
            "count": 1,
            "counted": 2,
            "receipts": [format!("{missing_run}.jsonl")],
        },
        "_schema": stamp("parley-vous.receipt.step"),
    });
    w.fs.create_dir_all(RECEIPTS, Access::Default).unwrap();
    w.fs.create_new(
        &receipt_path(&reader_run),
        &text(&[
            read_head(&reader_run, &reader(), "read"),
            dry_step,
            end(&reader_run, 3, T0, 0),
        ]),
        Access::Default,
    )
    .unwrap();

    tick(&mut w.fs, &mut w.clock, 2);
    let req = OpenRequest {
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
            run: Some(missing_run),
            seq: Some(json!(1)),
        }]),
        ..OpenRequest::default()
    };
    let outcome = open_records(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.random,
        &mut w.streams,
        &req,
        &keep(10),
    )
    .unwrap();
    let answer: OpenAnswer = match outcome {
        OpenOutcome::Answered(a) => *a,
        other => panic!("unexpected outcome: {other:?}"),
    };
    let opened: Opened = answer.opened.into_iter().next().unwrap();
    assert_eq!(opened.outcome, OpenOutcomeKind::RunNotFound);
    let problem = opened.problem.unwrap();
    assert!(
        !problem.contains("expired"),
        "dry-run step must not report expiry: {problem}"
    );
}

/// Counting wrapper over `MemoryFilesystem` to measure repeated head reads during catch-up.
struct CountingFs {
    inner: MemoryFilesystem,
    read_at_calls: Cell<usize>,
}

impl CountingFs {
    fn new(inner: MemoryFilesystem) -> Self {
        Self {
            inner,
            read_at_calls: Cell::new(0),
        }
    }
}

impl Filesystem for CountingFs {
    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        self.inner.metadata(path)
    }
    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        self.inner.canonicalize(path)
    }
    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        self.inner.list_dir(path)
    }
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        self.inner.read(path)
    }
    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        self.inner.read_at(path, window)
    }
    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        self.inner.create_dir_all(path, access)
    }
    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        self.inner.create_new(path, bytes, access)
    }
    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        self.inner.append(path, bytes, if_absent)
    }
    fn hard_link(&mut self, src: &str, dst: &str) -> Result<(), FsError> {
        self.inner.hard_link(src, dst)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        self.inner.remove_file(path)
    }
    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        self.inner.remove_dir_all(path)
    }
    fn creates_anchored(&self) -> bool {
        self.inner.creates_anchored()
    }
    fn open_dir(&mut self, path: &str) -> Result<DirHandle, FsError> {
        self.inner.open_dir(path)
    }
    fn close_dir(&mut self, dir: DirHandle) {
        self.inner.close_dir(dir);
    }
    fn create_new_in(
        &mut self,
        dir: DirHandle,
        name: &str,
        bytes: &[u8],
        access: Access,
    ) -> Result<(), FsError> {
        self.inner.create_new_in(dir, name, bytes, access)
    }
    fn append_in(&mut self, dir: DirHandle, name: &str, bytes: &[u8]) -> Result<(), FsError> {
        self.inner.append_in(dir, name, bytes)
    }
    fn metadata_in(&self, dir: DirHandle, name: &str) -> Result<Metadata, FsError> {
        self.inner.metadata_in(dir, name)
    }
    fn list_dir_in(&self, dir: DirHandle, sub: &str) -> Result<Vec<String>, FsError> {
        self.inner.list_dir_in(dir, sub)
    }
    fn read_at_in(
        &self,
        dir: DirHandle,
        name: &str,
        window: ByteWindow,
    ) -> Result<Vec<u8>, FsError> {
        self.read_at_calls.set(self.read_at_calls.get() + 1);
        self.inner.read_at_in(dir, name, window)
    }
    fn supports_rename_in(&self) -> bool {
        self.inner.supports_rename_in()
    }
    fn rename_in(&mut self, dir: DirHandle, from: &str, to: &str) -> Result<(), FsError> {
        self.inner.rename_in(dir, from, to)
    }
    fn supports_remove_dir_all_in(&self) -> bool {
        self.inner.supports_remove_dir_all_in()
    }
    fn remove_in(&mut self, dir: DirHandle, name: &str) -> Result<(), FsError> {
        self.inner.remove_in(dir, name)
    }
    fn remove_dir_all_in(&mut self, dir: DirHandle, name: &str) -> Result<(), FsError> {
        self.inner.remove_dir_all_in(dir, name)
    }
}

/// Item 5: retention catch-up must not re-read unchanged receipt heads on every deletion.
#[test]
fn retention_catch_up_bounds_repeated_head_reads() {
    let mut base = MemoryFilesystem::new(UnixNanos::new(0));
    base.create_dir_all(RECEIPTS, Access::Default).unwrap();
    let total = 20_u32;
    for i in 1..=total {
        base.set_time(UnixNanos::new(i64::from(i) * 1_000_000_000));
        let run = old_run(i);
        base.create_new(
            &receipt_path(&run),
            &text(&[read_head(&run, &reader(), "read"), end(&run, 2, T0, 0)]),
            Access::Default,
        )
        .unwrap();
    }
    base.set_time(UnixNanos::new(100 * 1_000_000_000));
    let mut fs = CountingFs::new(base);
    let env = MemoryEnvironment::new("/work");
    let mut clock = MemoryClock::new(UnixMillis::new(WALL + 100_000), MonotonicNanos::new(0));
    let mut random = MemoryRandomness::from_seed(7);
    let mut streams = MemoryStreams::new();

    let answer: QueryAnswer = answered(
        query_receipts(
            &mut fs,
            &env,
            &mut clock,
            &mut random,
            &mut streams,
            &request("what-ran", WIDE),
            &keep(1),
        )
        .unwrap(),
    );
    assert_eq!(answer.status, 0);
    // Without caching, deleting 20 receipts out of 21 re-reads all remaining receipts on each of
    // the 20 deletions: ~20*20/2*2 = ~400+ read_at_in calls on top of scan/judge/check (~120).
    // With caching, each unchanged receipt's head & tail are read once by reads_in_flight.
    let calls = fs.read_at_calls.get();
    assert!(
        calls < 200,
        "catch-up should not re-read unchanged receipt heads on every deletion; got {calls} read_at_in calls"
    );
}

/// Item 6: an active read recorded in the OTHER receipt location (state vs repo) must defer
/// reader retention in the current location.
#[test]
fn active_read_in_other_receipt_location_defers_retention() {
    let mut w = World::new();
    w.env.set_var("XDG_STATE_HOME", "/state");
    let state_dir = state_receipt_dir(&w.fs, &w.env, Some("/work"))
        .unwrap()
        .unwrap();

    tick(&mut w.fs, &mut w.clock, 1);
    let old = old_run(50);
    w.fs.create_dir_all(RECEIPTS, Access::Default).unwrap();
    w.fs.create_new(
        &receipt_path(&old),
        &text(&[read_head(&old, &reader(), "read"), end(&old, 2, T0, 0)]),
        Access::Default,
    )
    .unwrap();

    tick(&mut w.fs, &mut w.clock, 2);
    let active_in_state = old_run(51);
    w.fs.create_dir_all(&state_dir, Access::Default).unwrap();
    w.fs.create_new(
        &format!("{state_dir}/{active_in_state}.jsonl"),
        &text(&[read_head(&active_in_state, &reader(), "read")]),
        Access::Default,
    )
    .unwrap();

    tick(&mut w.fs, &mut w.clock, 3);
    let answer = answered(w.ask_with(&request("what-ran", WIDE), &keep(1)));
    assert!(
        w.exists(&receipt_path(&old)),
        "old repo receipt must NOT be deleted while an active read is in flight in the state receipt dir"
    );
    let lines: Vec<Value> = String::from_utf8(w.fs.read(&answer.receipt).unwrap())
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let step = lines
        .iter()
        .find(|l| l["event"] == "receipt.step" && l["decision"] == "retention: deferred");
    assert!(
        step.is_some(),
        "expected retention: deferred step: {lines:?}"
    );
}
