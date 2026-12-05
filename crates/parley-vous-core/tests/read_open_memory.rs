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

use parley_vous_core::read::{
    AskerRequest, OpenBudgetRequest, OpenOutcome, OpenOutcomeKind, OpenRequest, QueryOptions,
    RecordRequest, WindowRequest, open_records,
};
use read_query_common::{T0, WIDE, World, end, head, run_id};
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

#[test]
fn a_large_record_named_many_times_under_a_tiny_bound_is_never_copied_per_id() {
    let mut w = World::new();
    let a = run_id(1);
    let big = json!({"event": "result", "t": T0 + 50, "seq": 2, "run": a, "report": "r".repeat(RECORD),
        "_schema": {"id": "t.count", "version": "1.0.0"}});
    w.receipt(&a, &[head(&a, 1, T0), big, end(&a, 3, T0 + 100, 0)]);
    let request = OpenRequest {
        asker: Some(AskerRequest {
            tool: Some("t".to_owned()),
            ..AskerRequest::default()
        }),
        view: Some("everything".to_owned()),
        window: Some(WindowRequest {
            from: Some(json!(WIDE.0)),
            to: Some(json!(WIDE.1)),
        }),
        records: Some(
            (0..REPEATS)
                .map(|_| RecordRequest {
                    run: Some(a.clone()),
                    seq: Some(json!(2)),
                })
                .collect(),
        ),
        budget: Some(OpenBudgetRequest {
            bytes: Some(json!(1)),
            ms: None,
        }),
        ..OpenRequest::default()
    };
    let before = LIVE.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    let outcome = open_records(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.random,
        &mut w.streams,
        &request,
        &QueryOptions::default(),
    )
    .unwrap();
    let grown = PEAK.load(Ordering::SeqCst) - before;
    let OpenOutcome::Answered(answer) = outcome else {
        panic!("refused")
    };
    assert_eq!(answer.opened.len(), REPEATS);
    assert!(
        answer
            .opened
            .iter()
            .all(|o| o.outcome == OpenOutcomeKind::OverBudget && o.record.is_none())
    );
    // Copying the record once per id would hold REPEATS * RECORD (200 MiB) at once. The load, the
    // receipt's text and one rendering of the record are a few copies of it.
    let bound = 32 * RECORD;
    assert!(
        grown < bound,
        "the drill-down held {grown} bytes at its peak; at most {bound} expected"
    );
}
