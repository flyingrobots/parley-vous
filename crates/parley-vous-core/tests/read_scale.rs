//! How the core reader behaves on histories much larger than the fifty-receipt default retention
//! (flyingrobots/parley-vous#140): load, query and drill-down time, and peak memory, on synthetic
//! histories in the in-memory filesystem.
//!
//! The receipts are written as protocol lines by the query tests' builders (head, step, a
//! warning, a result or an error, end), exactly five records each, not through the writer: generating
//! 100,000 records through the writer is much slower and measures the writer, not the reader.
//!
//! `measures_one_thousand_records` runs in every `cargo test` (the smallest size, as a smoke
//! test). The larger sizes are opt-in, and their numbers are only meaningful in a release build.
//! `measures_the_direct_drill_down` sets the drill-down's direct path (`load_runs`, which parses
//! only the receipts the ids name, and searches every other receipt's bytes for their ids) beside
//! the full load it replaced, counting the files and bytes each reads (flyingrobots/parley-vous#432,
//! #529):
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

mod read_direct_common;
mod read_query_common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

mod read_local_user;
use parley_vous_core::read::{
    LoadOptions, OpenOutcome, OpenOutcomeKind, OpenRequest, QueryOptions, RecordRequest, Resolution,
};
use read_direct_common::Counted;
use read_local_user::{load_receipts, load_runs, open_records, query_receipts};
use read_query_common::{
    DAY, T0, WIDE, World, end, error, head, request, result, run_id, step, warning,
};
use serde_json::json;

struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
/// Allocator calls (`alloc` and growing `realloc`): a count of work that does not depend on how
/// loaded the machine is.
static CALLS: AtomicUsize = AtomicUsize::new(0);

fn grew(by: usize) {
    CALLS.fetch_add(1, Ordering::Relaxed);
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

/// Held by every test in this binary: the allocator's counters are process-wide, so the tests run
/// one at a time whatever the harness's thread count.
static ALONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn alone() -> std::sync::MutexGuard<'static, ()> {
    ALONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Peak bytes allocated above what was live when `f` started, and how long it took.
fn measure<T>(f: impl FnOnce() -> T) -> (T, Duration, usize) {
    let base = LIVE.load(Ordering::Relaxed);
    PEAK.store(base, Ordering::Relaxed);
    let started = Instant::now();
    let out = f();
    let took = started.elapsed();
    (out, took, PEAK.load(Ordering::Relaxed) - base)
}

/// `records` records in receipts of exactly five (head, step, a warning, a result or an error,
/// end): a fifth of the runs failed.
fn spread(records: u32) -> World {
    let mut w = World::new();
    for i in 0..records / 5 {
        let run = run_id(i);
        let at = T0 - DAY + u64::from(i) * 10;
        let failed = i % 5 == 0;
        let fourth = if failed {
            error(&run, 4, at + 3)
        } else {
            result(&run, 4, at + 3)
        };
        w.receipt(
            &run,
            &[
                head(&run, 1, at),
                step(&run, 2, at + 1),
                warning(&run, 3, at + 2),
                fourth,
                end(&run, 5, at + 4, if failed { 2 } else { 0 }),
            ],
        );
    }
    w
}

/// Twenty ids that exist in `w`: seq 1 of twenty runs, or twenty seqs of one run.
fn ids(shape: Shape) -> Vec<RecordRequest> {
    (0..20)
        .map(|i| match shape {
            Shape::OneReceipt => RecordRequest {
                run: Some(run_id(0)),
                seq: Some(json!(i + 1)),
            },
            Shape::Spread | Shape::Tiny => RecordRequest {
                run: Some(run_id(i)),
                seq: Some(json!(1)),
            },
        })
        .collect()
}

#[derive(Clone, Copy)]
enum Shape {
    Spread,
    OneReceipt,
    Tiny,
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
fn row(label: &str, shape: Shape, records: u32, w: &mut World) {
    let opts = QueryOptions::default();
    let (load, load_time, load_peak) =
        measure(|| load_receipts(&w.fs, &w.env, &LoadOptions::default()).unwrap());
    let loaded: usize = load.bundles.iter().map(|b| b.records.len()).sum();
    assert_eq!(loaded, usize::try_from(records).unwrap(), "{label}");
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
        records: Some(ids(shape)),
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
    let OpenOutcome::Answered(answer) = opened else {
        panic!("{label}: the drill-down did not answer");
    };
    assert_eq!(answer.opened.len(), 20, "{label}");
    assert!(
        answer
            .opened
            .iter()
            .all(|o| o.outcome == OpenOutcomeKind::Opened),
        "{label}: every id opens"
    );
    println!(
        "| {label} | {records} | {} | {} | {} | {} | {} | {} |",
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
    let _alone = alone();
    row("receipts of five", Shape::Spread, 1_000, &mut spread(1_000));
    direct_row("receipts of five", Shape::Spread, 1_000, &mut spread(1_000));
}

/// The full load and the direct path for the runs `ids(shape)` names, side by side: time, peak
/// memory above what was live, and the files and bytes each read; then the drill-down itself,
/// which takes the direct path.
fn direct_row(label: &str, shape: Shape, records: u32, w: &mut World) {
    let opts = LoadOptions::default();
    let asked = ids(shape);
    let runs: BTreeSet<String> = asked.iter().filter_map(|id| id.run.clone()).collect();
    let full_fs = Counted::new(&w.fs);
    let (full, full_time, full_peak) = measure(|| load_receipts(&full_fs, &w.env, &opts).unwrap());
    let full_read = full_fs.tally();
    let loaded: usize = full.bundles.iter().map(|b| b.records.len()).sum();
    assert_eq!(loaded, usize::try_from(records).unwrap(), "{label}");
    drop(full);
    let direct_fs = Counted::new(&w.fs);
    let (direct, direct_time, direct_peak) =
        measure(|| load_runs(&direct_fs, &w.env, &opts, &runs).unwrap());
    let direct_read = direct_fs.tally();
    assert_eq!(direct.resolution, Resolution::Direct, "{label}");
    assert_eq!(direct.load.bundles.len(), runs.len(), "{label}");
    let direct_parsed = direct.load.files.len();
    assert_eq!(
        direct_parsed,
        runs.len(),
        "{label}: one receipt parsed per run named"
    );
    assert_eq!(
        direct_read.files, full_read.files,
        "{label}: every other receipt's bytes are searched for the ids"
    );
    drop(direct);
    let ask = request("everything", WIDE);
    let open = OpenRequest {
        records: Some(asked),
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
            &QueryOptions::default(),
        )
        .unwrap()
    });
    let OpenOutcome::Answered(answer) = opened else {
        panic!("{label}: the drill-down did not answer");
    };
    assert_eq!(answer.resolution, Resolution::Direct, "{label}");
    assert!(
        answer
            .opened
            .iter()
            .all(|o| o.outcome == OpenOutcomeKind::Opened),
        "{label}: every id opens"
    );
    println!(
        "| {label} | {records} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
        full_time.as_millis(),
        full_peak / 1024,
        full_read.files.len(),
        full_read.bytes / 1024,
        direct_time.as_micros(),
        direct_peak / 1024,
        direct_parsed,
        direct_read.files.len(),
        direct_read.bytes / 1024,
        open_time.as_micros(),
        open_peak / 1024,
    );
}

#[test]
#[ignore = "a measurement: run with --release --ignored --nocapture"]
fn measures_the_direct_drill_down() {
    let _alone = alone();
    println!(
        "| shape | records | full load ms | full load peak KiB | full load files read | full load KiB read | direct µs | direct peak KiB | direct files parsed | direct files read | direct KiB read | drill-down µs | drill-down peak KiB |"
    );
    println!(
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    );
    for records in [1_000, 10_000, 100_000] {
        direct_row(
            "receipts of five",
            Shape::Spread,
            records,
            &mut spread(records),
        );
    }
    for records in [10_000, 100_000] {
        direct_row(
            "one receipt",
            Shape::OneReceipt,
            records,
            &mut one_receipt(records),
        );
    }
    for records in [10_000, 100_000] {
        direct_row(
            "one record per receipt",
            Shape::Tiny,
            records,
            &mut tiny(records),
        );
    }
}

#[test]
#[ignore = "a measurement: run with --release --ignored --nocapture"]
fn measures_large_histories() {
    let _alone = alone();
    println!(
        "| shape | records | load ms | load peak MiB | query ms | query peak MiB | drill-down ms | drill-down peak MiB |"
    );
    println!("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    // Each shape at more than one size, so its growth is measured against itself.
    for records in [1_000, 10_000, 100_000] {
        row(
            "receipts of five",
            Shape::Spread,
            records,
            &mut spread(records),
        );
    }
    for records in [10_000, 100_000] {
        row(
            "one receipt",
            Shape::OneReceipt,
            records,
            &mut one_receipt(records),
        );
    }
    for records in [10_000, 100_000] {
        row(
            "one record per receipt",
            Shape::Tiny,
            records,
            &mut tiny(records),
        );
    }
}

/// Allocator calls for one load of `w`, per receipt in it, in thousandths.
fn calls_per_receipt(w: &World, receipts: usize) -> usize {
    let before = CALLS.load(Ordering::Relaxed);
    let load = load_receipts(&w.fs, &w.env, &LoadOptions::default()).unwrap();
    let calls = CALLS.load(Ordering::Relaxed) - before;
    drop(load);
    calls * 1000 / receipts
}

#[test]
fn a_loads_allocations_per_receipt_do_not_grow_with_the_number_of_receipts() {
    // flyingrobots/parley-vous#409: the allocator calls a load makes, per receipt, at 1,000 and
    // 10,000 receipts of each shape. A step that allocates per receipt for every receipt would
    // multiply the ratio by about ten. It does not see work that allocates nothing, such as the
    // comparisons of the `BTreeMap` that groups records by run (n log n by design).
    let _alone = alone();
    for (shape, small, large) in [
        ("receipts of five", spread(5_000), spread(50_000)),
        ("one record per receipt", tiny(1_000), tiny(10_000)),
    ] {
        let a = calls_per_receipt(&small, 1_000);
        let b = calls_per_receipt(&large, 10_000);
        println!("{shape}: {a} then {b} thousandths of a call per receipt at 1,000 and 10,000");
        assert!(b * 4 < a * 5, "{shape}: {a} then {b}");
    }
}
