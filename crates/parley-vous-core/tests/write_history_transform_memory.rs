//! The history transform holds no copy of a subtree per level of nesting (Codex round 2 on
//! flyingrobots/parley-vous#391): matching array elements once keyed each nested array's elements
//! by their whole written text, and every enclosing array kept its keys alive while the walk
//! descended, so a large string inside many nested single-element arrays was held once per level.
//! The memory is measured by a counting allocator (the pattern of `read_open_memory.rs`,
//! flyingrobots/parley-vous#390), so the bound does not depend on the machine. It is alone in its
//! binary so that no other test allocates while it measures.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod history_common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use history_common::{SEGMENT, emit, end, host, how, proc, record, start_with, text};
use parley_vous_core::write::{HistoryTransform, Route, Run, TransformFailed, TransformIdentity};
use serde_json::{Value, json};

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

/// The string's length: the line stays under the sidecar threshold, so the stream copy is the
/// record itself and the transform is handed it.
const STRING: usize = 60_000;
/// How many single-element arrays enclose it, within the writer's depth.
const LEVELS: usize = 100;
/// The most the projection of the line may hold live at once, in copies of the string: a fixed
/// number of whole copies (the line, its readings, the transform's copy, the text written), never
/// one per level.
const COPIES: usize = 30;

#[test]
fn a_large_string_in_many_nested_arrays_is_not_held_once_per_level() {
    let mut nested = json!("s".repeat(STRING));
    for _ in 0..LEVELS {
        nested = Value::Array(vec![nested]);
    }
    let result = record(
        &json!({"event": "result", "deep": nested, "_schema": {"id": "x.result", "version": "1.0.0"}})
            .to_string(),
    );
    drop(nested);
    let mut h = host();
    let mut p = proc();
    let mut how = how("count");
    // A secret, so the projection matches array elements.
    how.secrets = &["zq7kx9"];
    let identity: Box<dyn HistoryTransform> =
        Box::new(|r: Value| -> Result<Option<Value>, TransformFailed> { Ok(Some(r)) });
    let mut run: Run = start_with(&mut h, &mut p, how, |run| {
        run.hold_schema("x.result", "1.0.0", json!({"type": "object"}));
        run.project_history(TransformIdentity::new("identity", "fn identity"), identity)
            .unwrap();
    });
    let before = LIVE.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    emit(&mut h, &mut p, &mut run, Route::Stdout, &result);
    let peak = PEAK.load(Ordering::SeqCst) - before;
    assert!(
        peak <= COPIES * STRING,
        "{peak} bytes live at once: {} copies of the string",
        peak / STRING
    );
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
    assert!(
        text(&h, SEGMENT).contains(&"s".repeat(STRING)),
        "the line is on the stream"
    );
}
