//! What a read's own run records about it (spec §2.1, §5.4, §9): the query record when the receipt
//! refuses it, the session on both copies of the query, and the history segments the head declares
//! it reads. Codex round 1 of flyingrobots/parley-vous#357; `docs/topics/parley-read/core-query.md`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_query_common;

use parley_vous_core::memory::{Fault, Op, Paths};
use parley_vous_core::port::{Access, Filesystem, FsErrorKind, StreamName};
use parley_vous_core::read::{QueryOptions, QueryRequest};
use parley_vous_core::write::SIDECAR_THRESHOLD;
use read_query_common::{RECEIPTS, WIDE, World, answered, request};
use serde_json::{Value, json};

fn stdout(w: &World) -> Vec<Value> {
    String::from_utf8(w.streams.written(StreamName::Stdout).to_vec())
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

#[test]
fn a_query_the_receipt_did_not_take_is_answered_as_not_recorded_with_status_4() {
    let mut w = World::new();
    // The head is the receipt's first append; the query record is the second, and it fails.
    w.fs.inject(
        Op::Append,
        Paths::Under(RECEIPTS),
        Fault::Refuse(FsErrorKind::Other, "disk full".to_owned()),
        1,
        Some(1),
    )
    .unwrap();
    let answer = w.answer(&request("everything", WIDE));
    assert_eq!(answer.status, 4);
    assert!(!answer.recorded, "the receipt holds no query record");
    let load = w.load();
    let own = load.bundles.iter().find(|b| b.run == answer.run).unwrap();
    assert!(
        own.records
            .iter()
            .all(|r| r.event.as_deref() != Some("query"))
    );
    // A read whose receipt took the query says it was recorded.
    let mut fine = World::new();
    let ok = fine.answer(&request("everything", WIDE));
    assert_eq!((ok.status, ok.recorded), (0, true));
}

#[test]
fn the_callers_session_is_carried_on_both_copies_of_the_query() {
    let mut w = World::new();
    let opts = QueryOptions {
        session: Some("sess-1".to_owned()),
        ..QueryOptions::default()
    };
    let answer = answered(w.ask_with(&request("everything", WIDE), &opts));
    let streamed = stdout(&w);
    let line = streamed
        .iter()
        .find(|l| l["event"] == json!("query"))
        .unwrap();
    assert_eq!(line["session"], json!("sess-1"));
    let load = w.load();
    let kept = load
        .bundles
        .iter()
        .find(|b| b.run == answer.run)
        .unwrap()
        .records
        .iter()
        .find(|r| r.event.as_deref() == Some("query"))
        .unwrap();
    assert_eq!(kept.value["session"], json!("sess-1"));
}

#[test]
fn the_head_declares_reads_of_every_history_segment_named() {
    let mut w = World::new();
    w.fs.create_dir_all("/work/h", Access::Default).unwrap();
    w.fs.create_new("/work/h/a.jsonl", b"", Access::Default)
        .unwrap();
    w.fs.create_dir_all("/elsewhere", Access::Default).unwrap();
    w.fs.create_new("/elsewhere/b.jsonl", b"", Access::Default)
        .unwrap();
    let opts = QueryOptions {
        history: vec!["h/../h/a.jsonl".to_owned(), "/elsewhere/b.jsonl".to_owned()],
        ..QueryOptions::default()
    };
    let answer = answered(w.ask_with(&request("everything", WIDE), &opts));
    let load = w.load();
    let head = &load
        .bundles
        .iter()
        .find(|b| b.run == answer.run)
        .unwrap()
        .records
        .iter()
        .find(|r| r.event.as_deref() == Some("receipt.head"))
        .unwrap()
        .value;
    let reads: Vec<&str> = head["effects"]["reads"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert!(reads.contains(&"/work/h/a.jsonl"), "{reads:?}");
    assert!(reads.contains(&"/elsewhere/b.jsonl"), "{reads:?}");
    assert!(
        reads.contains(&format!("{RECEIPTS}/**").as_str()),
        "{reads:?}"
    );
    // Both receipt locations, each with what lies beneath it: a sidecar is under a run's
    // directory inside the receipt directory (spec §5).
    assert!(
        reads
            .iter()
            .any(|r| r.starts_with("/state/parley-vous/") && r.ends_with("/receipts/**")),
        "{reads:?}"
    );
}

#[test]
fn a_query_stored_beside_the_receipt_is_recorded_whatever_the_load_restores() {
    let mut w = World::new();
    let opts = QueryOptions {
        sidecars: false,
        ..QueryOptions::default()
    };
    // A note past the inline threshold: the writer stores the query record beside the receipt and
    // puts a `sidecar` reference in the receipt (spec §5).
    let r = QueryRequest {
        note: Some("n".repeat(SIDECAR_THRESHOLD + 1)),
        ..request("everything", WIDE)
    };
    let answer = answered(w.ask_with(&r, &opts));
    let load = w.load();
    let own = load.bundles.iter().find(|b| b.run == answer.run).unwrap();
    assert!(
        own.records
            .iter()
            .any(|r| r.event.as_deref() == Some("sidecar")
                && r.value["source"] == json!(answer.query.seq)),
        "the receipt holds a reference to the stored query"
    );
    assert_eq!(answer.status, 0);
    assert!(
        answer.recorded,
        "the receipt took the query, as a reference to its stored record"
    );
    // A default read restores it.
    assert!(
        own.records
            .iter()
            .any(|r| r.seq == answer.query.seq && r.event.as_deref() == Some("query"))
    );
}
