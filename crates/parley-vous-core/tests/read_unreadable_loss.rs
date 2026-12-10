//! A read over a history that holds a receipt the reader cannot open (flyingrobots/parley-vous#532):
//! the lens must not say nothing was left out, and the read warns on its own run.
//!
//! Oracle: the lens schema's `LensLoss.bound` description (`spec/parley-vous.graphql`), where
//! `none` means nothing in the window was left out. An unreadable receipt has no readable `t`, so
//! the reader cannot show its records fall outside the window (RFC 0001, Δ8).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_query_common;

use parley_vous_core::memory::{Fault, Op, Paths};
use parley_vous_core::messages::LensLossBound;
use parley_vous_core::port::{FsErrorKind, StreamName};
use parley_vous_core::read::{DefectCode, QueryAnswer, Validation, Validator};
use read_query_common::{DAY, T0, World, answered, budgeted, dated, receipt_path, run_id};
use serde_json::{Value, json};

const PAST: (u64, u64) = (0, T0 + DAY);

/// A read over the whole of `w`, under a budget that holds every record.
fn answer(w: &mut World) -> QueryAnswer {
    answered(w.ask(&budgeted("everything", PAST, 1000, None, None)))
}

/// Two dated receipts, the second refusing every read.
fn one_unreadable() -> (World, String) {
    let mut w = World::new();
    dated(&mut w, &run_id(1), T0 - 2000);
    let bad = run_id(2);
    dated(&mut w, &bad, T0 - 1000);
    w.fs.inject(
        Op::ReadAt,
        Paths::Exactly(&receipt_path(&bad)),
        Fault::Refuse(FsErrorKind::Other, "denied".to_owned()),
        0,
        None,
    )
    .unwrap();
    (w, bad)
}

#[test]
fn an_unreadable_receipt_in_scope_makes_the_lens_count_only() {
    let (mut w, _) = one_unreadable();
    let answer = answer(&mut w);
    let codes: Vec<DefectCode> = answer.load.defects.iter().map(|d| d.code).collect();
    assert_eq!(codes, vec![DefectCode::ReceiptUnreadable]);
    // Every record the reader saw is named, so the budget cut nothing; the loss still may not say
    // none.
    assert_eq!(answer.counts.excluded, 0);
    assert_eq!(answer.digest.loss.bound, LensLossBound::CountOnly);
    assert_eq!(answer.digest.loss.excluded, 0);
    assert_eq!(answer.status, 0);
}

#[test]
fn an_unreadable_receipt_in_scope_is_warned_of_on_the_reads_own_run() {
    let (mut w, bad) = one_unreadable();
    let answer = answer(&mut w);
    let warnings: Vec<Value> = w
        .stream_lines(StreamName::Stderr)
        .iter()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .filter(|v| v["event"] == json!("warning"))
        .collect();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    let warning = &warnings[0];
    assert_eq!(warning["run"], json!(answer.run));
    assert_eq!(warning["code"], json!("read.source_unreadable"));
    assert_eq!(
        warning["detail"],
        json!({"sources": 1, "codes": ["receipt.unreadable"], "runs": [bad], "runs_total": 1})
    );
    assert!(matches!(
        Validator::shipped().validate(warning),
        Validation::Validated { .. }
    ));
}
