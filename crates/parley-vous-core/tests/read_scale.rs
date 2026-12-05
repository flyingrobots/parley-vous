//! How the core reader behaves on histories much larger than the fifty-receipt default retention
//! (flyingrobots/parley-vous#140): load, query and drill-down time, and peak memory, on synthetic
//! histories in the in-memory filesystem.
//!
//! The receipts are written as protocol lines by the query tests' builders (head, step, a
//! warning or an error, a result, end), five records each, not through the writer: generating
//! 100,000 records through the writer is much slower and measures the writer, not the reader.
//!
//! `measures_one_thousand_records` runs in every `cargo test` (the smallest size, as a smoke
//! test). The larger sizes are opt-in, and their numbers are only meaningful in a release build:
//!
//! ```sh
//! cargo test --release -p parley-vous-core --test read_scale -- --ignored --nocapture
//! ```

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::print_stdout,
    reason = "a measurement harness: it fails loudly and prints what it measured"
)]

mod read_query_common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use parley_vous_core::read::{
    LoadOptions, OpenRequest, QueryOptions, RecordRequest, load_receipts, open_records,
    query_receipts,
};
use read_query_common::{
    DAY, Kind, T0, WIDE, World, end, head, request, result, rich, run_id, step,
};
use serde_json::json;

struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn grew(by: usize) {
    let now = LIVE.fetch_add(by, Ordering::Relaxed) + by;
    PEAK.fetch_max(now, Ordering::Relaxed);
}

#[allow(
    unsafe_code,
    reason = "a global allocator is an unsafe trait; this one only forwards to the system allocator and counts"
)]
// SAFETY: every call is forwarded to the system allocator unchanged; only counters are kept.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        grew(layout.size());
        // SAFETY: as the caller's contract for `alloc`.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        // SAFETY: as the caller's contract for `dealloc`.
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if new_size > layout.size() {
            grew(new_size - layout.size());
        } else {
            LIVE.fetch_sub(layout.size() - new_size, Ordering::Relaxed);
        }
        // SAFETY: as the caller's contract for `realloc`.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// Peak bytes allocated above what was live when `f` started, and how long it took.
fn measure<T>(f: impl FnOnce() -> T) -> (T, Duration, usize) {
    let base = LIVE.load(Ordering::Relaxed);
    PEAK.store(base, Ordering::Relaxed);
    let started = Instant::now();
    let out = f();
    let took = started.elapsed();
    (out, took, PEAK.load(Ordering::Relaxed) - base)
}

/// `records` records in receipts of five, a fifth of them failed and a fifth warned.
fn spread(records: u32) -> World {
    let mut w = World::new();
    for i in 0..records / 5 {
        let kind = match i % 5 {
            0 => Kind::Failed,
            1 => Kind::Warned,
            _ => Kind::Ok,
        };
        rich(&mut w, &run_id(i), T0 - DAY + u64::from(i), kind);
    }
    w
}

/// One receipt of `records` records: a head, results, an end.
fn one_receipt(records: u32) -> World {
    let mut w = World::new();
    let run = run_id(0);
    let mut lines = vec![head(&run, 1, T0 - DAY), step(&run, 2, T0 - DAY + 1)];
    for seq in 3..records {
        lines.push(result(&run, u64::from(seq), T0 - DAY + u64::from(seq)));
    }
    lines.push(end(
        &run,
        u64::from(records),
        T0 - DAY + u64::from(records),
        0,
    ));
    w.receipt(&run, &lines);
    w
}

/// `records` receipts of one record each: a head alone.
fn tiny(records: u32) -> World {
    let mut w = World::new();
    for i in 0..records {
        let run = run_id(i);
        w.receipt(&run, &[head(&run, 1, T0 - DAY + u64::from(i))]);
    }
    w
}

/// One row of the table: the shape, the records, and each phase's time and peak memory.
fn row(shape: &str, records: u32, w: &mut World) {
    let opts = QueryOptions::default();
    let (load, load_time, load_peak) =
        measure(|| load_receipts(&w.fs, &w.env, &LoadOptions::default()).unwrap());
    let loaded: usize = load.bundles.iter().map(|b| b.records.len()).sum();
    assert!(loaded >= usize::try_from(records).unwrap() / 2, "{loaded}");
    drop(load);
    let ask = request("everything", WIDE);
    let (answer, query_time, query_peak) = measure(|| {
        query_receipts(
            &mut w.fs,
            &w.env,
            &mut w.clock,
            &mut w.random,
            &mut w.streams,
            &ask,
            &opts,
        )
        .unwrap()
    });
    drop(answer);
    let open = OpenRequest {
        records: Some(
            (0..20)
                .map(|i| RecordRequest {
                    run: Some(run_id(i)),
                    seq: Some(json!(1)),
                })
                .collect(),
        ),
        asker: ask.asker.clone(),
        view: ask.view.clone(),
        window: ask.window.clone(),
        ..OpenRequest::default()
    };
    let (opened, open_time, open_peak) = measure(|| {
        open_records(
            &mut w.fs,
            &w.env,
            &mut w.clock,
            &mut w.random,
            &mut w.streams,
            &open,
            &opts,
        )
        .unwrap()
    });
    drop(opened);
    println!(
        "| {shape} | {records} | {} | {} | {} | {} | {} | {} |",
        load_time.as_millis(),
        load_peak / 1024 / 1024,
        query_time.as_millis(),
        query_peak / 1024 / 1024,
        open_time.as_millis(),
        open_peak / 1024 / 1024,
    );
}

#[test]
fn measures_one_thousand_records() {
    row("receipts of five", 1_000, &mut spread(1_000));
}

#[test]
#[ignore = "a measurement: run with --release --ignored --nocapture"]
fn measures_large_histories() {
    println!(
        "| shape | records | load ms | load peak MiB | query ms | query peak MiB | drill-down ms | drill-down peak MiB |"
    );
    println!("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    for records in [1_000, 10_000, 100_000] {
        row("receipts of five", records, &mut spread(records));
    }
    row("one receipt", 100_000, &mut one_receipt(100_000));
    row("one record per receipt", 100_000, &mut tiny(100_000));
}
