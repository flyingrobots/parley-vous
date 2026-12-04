//! The run a read is recorded as, against what it does to the filesystem (spec §4.3, §5, §5.2,
//! §5.4): the head declares its bookkeeping, and no failed read leaves the receipt directory held
//! open. Review threads on flyingrobots/parley-vous#357; `docs/topics/parley-read/core-query.md`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_query_common;

use parley_vous_core::memory::MemoryRandomness;
use parley_vous_core::port::{Access, Clock, DirHandle, Filesystem, MonotonicNanos, UnixMillis};
use parley_vous_core::read::{QueryOptions, query_receipts};
use read_query_common::{WIDE, World, request};
use serde_json::{Value, json};

fn head_effects(w: &World, run: &str) -> Value {
    let load = w.load();
    load.bundles
        .iter()
        .find(|b| b.run == run)
        .unwrap()
        .records
        .iter()
        .find(|r| r.event.as_deref() == Some("receipt.head"))
        .unwrap()
        .value["effects"]
        .clone()
}

fn entry(op: &str, scope: &str) -> Value {
    json!({"op": op, "scope": scope})
}

#[test]
fn the_head_declares_the_receipt_and_the_ignore_file_it_made_in_the_repository() {
    let mut w = World::new();
    let answer = w.answer(&request("everything", WIDE));
    let dir = "/work/.parley-vous/receipts/";
    assert!(answer.receipt.starts_with(dir), "{}", answer.receipt);
    assert!(w.exists("/work/.parley-vous/.gitignore"));
    let effects = head_effects(&w, &answer.run);
    assert_eq!(effects["writes"], json!([]));
    let bookkeeping = effects["bookkeeping"].as_array().unwrap();
    for want in [
        entry("create", dir),
        entry("append", dir),
        entry("create", "/work/.parley-vous/.gitignore"),
    ] {
        assert!(bookkeeping.contains(&want), "{want} in {bookkeeping:?}");
    }
    assert_eq!(bookkeeping.len(), 3, "{bookkeeping:?}");
}

#[test]
fn the_head_declares_the_state_directory_when_placement_falls_back_to_it() {
    let mut w = World::new();
    w.fs.make_read_only("/work").unwrap();
    let answer = w.answer(&request("everything", WIDE));
    assert!(
        answer.receipt.starts_with("/state/parley-vous/"),
        "{}",
        answer.receipt
    );
    let dir = format!("{}/", answer.receipt.rsplit_once('/').unwrap().0);
    let effects = head_effects(&w, &answer.run);
    let bookkeeping = effects["bookkeeping"].as_array().unwrap();
    assert_eq!(
        bookkeeping,
        &vec![entry("create", &dir), entry("append", &dir)],
        "no ignore file is made in the state directory"
    );
}

/// A wall clock that reads a time a line can hold for its first `good` readings, then one it
/// cannot (spec §5.4: a failed port).
struct FailingClock {
    good: u32,
    read: u32,
}

impl Clock for FailingClock {
    fn wall(&mut self) -> UnixMillis {
        self.read += 1;
        if self.read <= self.good {
            UnixMillis::new(1_796_181_228_333)
        } else {
            UnixMillis::new(-1)
        }
    }

    fn monotonic(&mut self) -> MonotonicNanos {
        MonotonicNanos::new(0)
    }
}

#[test]
fn no_read_leaves_a_directory_held_open_whichever_line_the_clock_refuses() {
    let mut failed = 0;
    for good in 0..40 {
        let mut w = World::new();
        let mut clock = FailingClock { good, read: 0 };
        let outcome = query_receipts(
            &mut w.fs,
            &w.env,
            &mut clock,
            &mut MemoryRandomness::from_seed(3),
            &mut w.streams,
            &request("everything", WIDE),
            &QueryOptions::default(),
        );
        failed += usize::from(outcome.is_err());
        for id in 0..64 {
            assert!(
                w.fs.create_new_in(DirHandle::new(id), "probe", b"", Access::Default)
                    .is_err(),
                "handle {id} is still open after a read whose clock refused after {good} readings: {outcome:?}"
            );
        }
    }
    assert!(failed > 0, "some reads failed on the clock");
}
