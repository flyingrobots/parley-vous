//! The drill-down holds no record it does not return (Codex round 1 on flyingrobots/parley-vous#390):
//! one large record named many times under a byte bound that fits none of them must not be copied
//! once per id before the bound refuses it. The memory is measured by a counting allocator, so the
//! test does not depend on how much memory the machine has. It is alone in its binary so that no
//! other test allocates while it measures.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_query_common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

mod read_local_user;
use parley_vous_core::digest::sha256_hex;
use parley_vous_core::port::{Access, Filesystem};
use parley_vous_core::read::{
    AskerRequest, OpenAnswer, OpenBudgetRequest, OpenOutcome, OpenOutcomeKind, OpenRequest,
    QueryOptions, RecordRequest, WindowRequest,
};
use read_local_user::open_records;
use read_query_common::{RECEIPTS, T0, WIDE, World, end, head, run_id};
use serde_json::json;

/// The system allocator, counting the bytes live and the most live at once.
struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn grew(by: usize) {
    let now = LIVE.fetch_add(by, Ordering::SeqCst) + by;
    PEAK.fetch_max(now, Ordering::SeqCst);
}

#[allow(
    unsafe_code,
    reason = "a global allocator is an unsafe trait; this one only forwards to the system allocator and counts"
)]
// SAFETY: every method forwards to `System` with the caller's own arguments, so `System`'s
// guarantees are this allocator's; the counters do not touch the memory.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        grew(layout.size());
        // SAFETY: forwarded unchanged; the caller upholds `alloc`'s contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Ordering::SeqCst);
        // SAFETY: forwarded unchanged; `ptr` came from this allocator, so from `System`.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        grew(new_size);
        LIVE.fetch_sub(layout.size(), Ordering::SeqCst);
        // SAFETY: forwarded unchanged; the caller upholds `realloc`'s contract.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

const RECORD: usize = 512 * 1024;
const REPEATS: usize = 400;
/// Each sidecar event's file is read and checked, so fewer of them, which still hold 50 MiB if
/// one copy of the record is kept per event.
const EVENTS: usize = 100;

/// One test, so that nothing else in this binary allocates while either case measures.
#[test]
fn a_large_record_is_held_a_bounded_number_of_times_however_often_it_is_named() {
    a_large_record_named_many_times_under_a_tiny_bound_is_never_copied_per_id();
    a_large_record_behind_many_sidecar_events_is_not_held_once_per_event();
}

fn big_record(run: &str) -> serde_json::Value {
    json!({"event": "result", "t": T0 + 50, "seq": 2, "run": run, "report": "r".repeat(RECORD),
        "_schema": {"id": "t.count", "version": "1.0.0"}})
}

fn ask(run: &str, repeats: usize, bytes: Option<u64>) -> OpenRequest {
    OpenRequest {
        asker: Some(AskerRequest {
            tool: Some("t".to_owned()),
            ..AskerRequest::default()
        }),
        view: Some("everything".to_owned()),
        window: Some(WindowRequest {
            from: Some(json!(WIDE.0)),
            to: Some(json!(WIDE.1)),
            ..WindowRequest::default()
        }),
        records: Some(
            (0..repeats)
                .map(|_| RecordRequest {
                    run: Some(run.to_owned()),
                    seq: Some(json!(2)),
                })
                .collect(),
        ),
        budget: bytes.map(|b| OpenBudgetRequest {
            bytes: Some(json!(b)),
            ms: None,
        }),
        ..OpenRequest::default()
    }
}

/// Opens `request` and returns the answer and the most memory held at once beyond what was
/// already live.
fn measured(w: &mut World, request: &OpenRequest) -> (OpenAnswer, usize) {
    let before = LIVE.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    let outcome = open_records(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.random,
        &mut w.streams,
        request,
        &QueryOptions::default(),
    )
    .unwrap();
    let grown = PEAK.load(Ordering::SeqCst) - before;
    let OpenOutcome::Answered(answer) = outcome else {
        panic!("refused")
    };
    (*answer, grown)
}

/// Copying the record once per id would hold REPEATS * RECORD (200 MiB) at once, and keeping it
/// once per sidecar event EVENTS * RECORD (50 MiB). The load, the receipt's text and a rendering of
/// the record are a few copies of it.
const BOUND: usize = 32 * RECORD;

fn a_large_record_named_many_times_under_a_tiny_bound_is_never_copied_per_id() {
    let mut w = World::new();
    let a = run_id(1);
    w.receipt(
        &a,
        &[head(&a, 1, T0), big_record(&a), end(&a, 3, T0 + 100, 0)],
    );
    let (answer, grown) = measured(&mut w, &ask(&a, REPEATS, Some(1)));
    assert_eq!(answer.opened.len(), REPEATS);
    assert!(
        answer
            .opened
            .iter()
            .all(|o| o.outcome == OpenOutcomeKind::OverBudget && o.record.is_none())
    );
    assert!(
        grown < BOUND,
        "the drill-down held {grown} bytes at its peak; at most {BOUND} expected"
    );
}

fn a_large_record_behind_many_sidecar_events_is_not_held_once_per_event() {
    let mut w = World::new();
    let a = run_id(2);
    let stored = big_record(&a).to_string();
    let dir = format!("{RECEIPTS}/{a}");
    w.fs.create_dir_all(&dir, Access::Default).unwrap();
    w.fs.create_new(&format!("{dir}/2.json"), stored.as_bytes(), Access::Default)
        .unwrap();
    let sha = sha256_hex(stored.as_bytes());
    let mut lines = vec![head(&a, 1, T0)];
    let mut seq = 3;
    for _ in 0..EVENTS {
        lines.push(
            json!({"event": "sidecar", "t": T0 + 60, "seq": seq, "run": a, "source": 2,
            "path": format!("{a}/2.json"), "bytes": stored.len(), "sha256": sha,
            "_schema": {"id": "parley-vous.sidecar", "version": "1.0.0"}}),
        );
        seq += 1;
    }
    lines.push(end(&a, seq, T0 + 100, 0));
    w.receipt(&a, &lines);
    let (answer, grown) = measured(&mut w, &ask(&a, 1, None));
    assert_eq!(answer.opened[0].outcome, OpenOutcomeKind::Opened);
    assert!(answer.opened[0].record.as_ref().unwrap().from_sidecar);
    assert!(
        grown < BOUND,
        "the load held {grown} bytes at its peak; at most {BOUND} expected"
    );
}
