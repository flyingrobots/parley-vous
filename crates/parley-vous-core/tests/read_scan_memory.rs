//! Bounded heap allocation and linear work during strict receipt scanning
//! (flyingrobots/parley-vous#819).
//!
//! A ~168 KiB depth-126 line with 125 1-KiB keys and 10,000 leaf fractions previously cloned
//! the full path vector on every hit (~1.28 GB heap, OOM-trapping Wasm). An 8,000-level nested
//! fraction line previously re-walked the deep prefix tree from the root on every hit and kept
//! asking `integer_places` batches past the 3-pointer diagnostic cap (~35 s).
//!
//! Memory is measured by a counting global allocator in its own test binary so no other test
//! allocates while it measures.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use parley_vous_core::bridge::Bridge;
use parley_vous_core::memory::{MemoryEnvironment, MemoryFilesystem};
use parley_vous_core::port::{Access, Filesystem, UnixNanos};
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

const RUN: &str = "01M81NYC9E28S33150VJB00001";
/// A 32 MiB ceiling catches the ~1.28 GB amplification while staying generous for bridge JSON.
const MEMORY_BOUND: usize = 32 * 1024 * 1024;

fn local_user_authority(file: &str) -> Value {
    json!({
        "selection": {"kind": "named", "id": "local-user", "version": "1.0.0"},
        "host": {
            "kind": "established",
            "allowBuiltinDiscovery": true,
            "sources": [file]
        },
        "sources": {
            "builtinDiscovery": true,
            "explicitSources": [file]
        }
    })
}

/// Line with `key_depth` nested 1-KiB object keys holding an array of `leaves` fractional numbers
/// (`0.5`). `key_depth = 125` gives depth 126 (root + 124 inner objects + array); total size for
/// 10,000 leaves is ~168 KiB.
fn large_keys_line(key_depth: usize, leaves: usize) -> (String, Vec<String>) {
    let mut keys = Vec::with_capacity(key_depth);
    for i in 0..key_depth {
        let prefix = format!("k{i:03}_");
        let pad = "a".repeat(1024 - prefix.len());
        keys.push(format!("{prefix}{pad}"));
    }
    let mut line = String::with_capacity(key_depth * 1030 + leaves * 4 + 256);
    let _ = std::fmt::Write::write_fmt(
        &mut line,
        format_args!(
            r#"{{"event":"end","t":1,"seq":4,"run":"{RUN}","status":0,"receipt":"/p","redacted":false,"_schema":{{"id":"parley-vous.end","version":"1.0.0"}},"#
        ),
    );
    for (idx, key) in keys.iter().enumerate() {
        line.push('"');
        line.push_str(key);
        line.push_str("\":");
        if idx + 1 < keys.len() {
            line.push('{');
        }
    }
    line.push('[');
    for i in 0..leaves {
        if i > 0 {
            line.push(',');
        }
        line.push_str("0.5");
    }
    line.push(']');
    for _ in 0..keys.len() {
        line.push('}');
    }
    (line, keys)
}

/// Object nested `levels` deep with a fractional number at every level.
fn nested_fractions_line(levels: usize) -> String {
    let mut inner = String::from("0.5");
    for _ in 0..levels {
        inner = format!(r#"{{"a":0.5,"k":{inner}}}"#);
    }
    format!(
        r#"{{"event":"end","t":1,"seq":4,"run":"{RUN}","status":0,"receipt":"/p","redacted":false,"x":{inner},"_schema":{{"id":"parley-vous.end","version":"1.0.0"}}}}"#
    )
}

fn load_with_validator(
    line: &str,
    validator: impl Fn(&Value) -> Value + Send + Sync + 'static,
) -> (Value, usize, usize) {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    let env = MemoryEnvironment::new("/work");
    fs.create_dir_all("/work", Access::Default).unwrap();
    let file = "/work/receipt.jsonl";
    let mut bytes = line.as_bytes().to_vec();
    bytes.push(b'\n');
    fs.create_new(file, &bytes, Access::Default).unwrap();

    let request = json!({
        "file": file,
        "where": "other",
        "authority": local_user_authority(file),
        "load": {
            "validate": true,
            "validatorSlot": 1,
            "javascriptNumbers": true
        }
    })
    .to_string();

    let calls = Arc::new(AtomicUsize::new(0));
    let calls_cb = Arc::clone(&calls);
    let bridge = Bridge::with_callbacks(move |slot, req_bytes| {
        assert_eq!(slot, 1);
        let req: Value = serde_json::from_slice(req_bytes).unwrap();
        if req["contract"] == "integer_places_v1" {
            calls_cb.fetch_add(1, Ordering::SeqCst);
            validator(&req).to_string().into_bytes()
        } else {
            json!({
                "contract": "validate_v1",
                "validation": {
                    "state": "unvalidated",
                    "schema": null,
                    "why": "no_schema_ref"
                }
            })
            .to_string()
            .into_bytes()
        }
    });

    let before = LIVE.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    let raw = bridge.load_receipts(&fs, &env, request.as_bytes());
    let grown = PEAK.load(Ordering::SeqCst).saturating_sub(before);
    let parsed: Value = serde_json::from_slice(&raw).unwrap();
    (parsed, grown, calls.load(Ordering::SeqCst))
}

/// One test entry point so nothing else in this binary allocates while peak heap is measured.
#[test]
fn strict_receipt_scanning_bounds_heap_and_batches_on_adversarial_lines() {
    depth_126_large_keys_ten_thousand_leaves_stays_within_bounded_heap();
    depth_126_large_keys_non_matching_validator_stays_within_bounded_heap();
    depth_8000_nested_fractions_stops_once_three_pointers_collected();
}

fn depth_126_large_keys_ten_thousand_leaves_stays_within_bounded_heap() {
    let (line, keys) = large_keys_line(125, 10_000);
    assert!(
        line.len() < 200 * 1024,
        "expected ~168 KiB input, got {} bytes",
        line.len()
    );
    let (outcome, grown, calls) = load_with_validator(&line, |req| {
        let places = req["places"].as_array().unwrap().clone();
        json!({
            "contract": "integer_places_v1",
            "places": places
        })
    });
    assert_eq!(outcome["outcome"]["code"], "read.loaded");
    assert_eq!(outcome["load"]["counts"]["records"], 0);
    assert_eq!(outcome["load"]["counts"]["quarantined"], 1);
    let quarantined = outcome["load"]["files"][0]["quarantined"]
        .as_array()
        .unwrap();
    assert_eq!(quarantined.len(), 1);
    assert_eq!(quarantined[0]["code"], "line.quarantined");
    let prefix = format!("/{}", keys.join("/"));
    let problem = quarantined[0]["problem"].as_str().unwrap();
    assert!(
        problem.contains(&format!("{prefix}/0, {prefix}/1, {prefix}/2")),
        "expected first three pointers in document order"
    );
    assert!(
        grown < MEMORY_BOUND,
        "scanning ~168 KiB depth-126 line peaked at {grown} bytes; expected < {MEMORY_BOUND}"
    );
    assert!(
        calls <= 3,
        "expected callback to stop once 3 diagnostic pointers were collected; got {calls} calls"
    );
}

fn depth_126_large_keys_non_matching_validator_stays_within_bounded_heap() {
    // 400 leaves x 115 1-KiB keys would allocate ~46 MiB (> MEMORY_BOUND) if paths were cloned per
    // hit; depth 116 leaves room for `ReadLoadOutcome`'s outer JSON wrapper within serde_json's 128
    // recursion limit when parsing the response.
    let (line, _keys) = large_keys_line(115, 400);
    let (outcome, grown, calls) = load_with_validator(&line, |_req| {
        json!({
            "contract": "integer_places_v1",
            "places": []
        })
    });
    assert_eq!(outcome["outcome"]["code"], "read.loaded");
    assert_eq!(outcome["load"]["counts"]["records"], 1);
    assert_eq!(outcome["load"]["counts"]["quarantined"], 0);
    let bundles = outcome["load"]["bundles"].as_array().unwrap();
    assert_eq!(bundles.len(), 1);
    assert_eq!(bundles[0]["records"].as_array().unwrap().len(), 1);
    assert!(
        calls > 1,
        "non-matching validator must be asked in multiple bounded batches; got {calls}"
    );
    assert!(
        grown < MEMORY_BOUND,
        "scanning non-matching depth-126 line peaked at {grown} bytes; expected < {MEMORY_BOUND}"
    );
}

fn depth_8000_nested_fractions_stops_once_three_pointers_collected() {
    let line = nested_fractions_line(8_000);
    let (outcome, grown, calls) = load_with_validator(&line, |req| {
        let matched: Vec<Value> = req["places"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|place| {
                place["steps"]
                    .as_array()
                    .and_then(|steps| steps.last())
                    .and_then(|last| last.get("member"))
                    .and_then(Value::as_str)
                    == Some("a")
            })
            .cloned()
            .collect();
        json!({
            "contract": "integer_places_v1",
            "places": matched
        })
    });
    assert_eq!(outcome["outcome"]["code"], "read.loaded");
    assert_eq!(outcome["load"]["counts"]["records"], 0);
    assert_eq!(outcome["load"]["counts"]["quarantined"], 1);
    let quarantined = outcome["load"]["files"][0]["quarantined"]
        .as_array()
        .unwrap();
    assert_eq!(quarantined.len(), 1);
    assert_eq!(quarantined[0]["code"], "line.quarantined");
    let problem = quarantined[0]["problem"].as_str().unwrap();
    assert!(
        problem.contains("/x/a, /x/k/a, /x/k/k/a"),
        "expected first three nested pointers in document order; got {problem}"
    );
    assert_eq!(
        calls, 1,
        "expected 8,000-level nested line to stop after first batch filled 3 pointers; got {calls}"
    );
    assert!(
        grown < MEMORY_BOUND,
        "scanning 8,000-level nested line peaked at {grown} bytes; expected < {MEMORY_BOUND}"
    );
}
