//! The opt-in drill-down response. The load carries each merged record once and outcomes refer
//! to that load by identity, including when many requested ids name the same large record.
pub(super) mod load;

use super::{answer, open, plan};
use crate::bridge::{
    generated::{CompleteOpenRead, CompleteOpenedRecord, OpenedId, ReadAnswer},
    outcome,
};
use crate::read::{AcceptedOpen, Load, OVER_BUDGET, OpenAnswer, OpenDeclined, Opened, QueryId};
use alloc::borrow::ToOwned;
use alloc::string::String;
use serde_json::{Map, Value, json};

fn detail(
    run: String,
    receipt: String,
    query: QueryId,
    accepted: &AcceptedOpen,
    loaded: Load,
) -> CompleteOpenRead {
    let mut question = plan::query(accepted.query());
    question.remove("budgetDefaulted");
    CompleteOpenRead {
        run,
        receipt,
        query: OpenedId {
            run: query.run,
            seq: open::integer(query.seq),
        },
        question,
        load: load::encode(loaded),
        records: accepted
            .records()
            .iter()
            .map(|r| OpenedId {
                run: r.run.clone(),
                seq: open::integer(r.seq),
            })
            .collect(),
        opened: None,
        counts: None,
        decline: None,
    }
}

fn reference(mut entry: Opened) -> CompleteOpenedRecord {
    let record_seq = entry.record.take().map(|r| open::integer(r.seq));
    let held_seq = entry.held.take().map(|r| open::integer(r.seq));
    let entry = open::opened(entry);
    CompleteOpenedRecord {
        id: entry.id,
        outcome: entry.outcome,
        record_seq,
        held_seq,
        sidecar: entry.sidecar,
        bytes: entry.bytes,
        bundle: entry.bundle,
        problem: entry.problem,
        remedy: entry.remedy,
    }
}

pub(super) fn answered(opened: OpenAnswer) -> ReadAnswer {
    let c = opened.counts;
    let mut d = detail(
        opened.run,
        opened.receipt,
        opened.query,
        &opened.accepted,
        opened.load,
    );
    d.opened = Some(opened.opened.into_iter().map(reference).collect());
    d.counts = Some(Map::from_iter([
        ("asked".to_owned(), json!(c.asked)),
        ("opened".to_owned(), json!(c.opened)),
        ("overBudget".to_owned(), json!(c.over_budget)),
        (
            "sidecarUnavailable".to_owned(),
            json!(c.sidecar_unavailable),
        ),
        ("runNotFound".to_owned(), json!(c.run_not_found)),
        ("seqNotFound".to_owned(), json!(c.seq_not_found)),
    ]));
    ReadAnswer {
        status: Some(i64::from(opened.status)),
        recorded: Some(opened.recorded),
        complete: Some(d),
        ..answer(outcome::code(if opened.recorded {
            outcome::READ_RECORDED
        } else {
            outcome::READ_UNRECORDED
        }))
    }
}

pub(super) fn declined(opened: OpenDeclined) -> ReadAnswer {
    let mut d = detail(
        opened.run,
        opened.receipt,
        opened.query,
        &opened.accepted,
        opened.load,
    );
    d.decline = Some(decline_details(opened.decline));
    ReadAnswer {
        status: Some(i64::from(opened.status)),
        recorded: Some(opened.recorded),
        complete: Some(d),
        ..answer(outcome::code(OVER_BUDGET))
    }
}

pub(super) fn decline_details(reason: crate::read::BudgetDecline) -> Map<String, Value> {
    let mut decline = reason.detail();
    if let Some(at_least) = decline.remove("at_least") {
        decline.insert("atLeast".to_owned(), at_least);
    }
    decline.insert("code".to_owned(), json!(OVER_BUDGET));
    decline.insert("problem".to_owned(), Value::String(reason.problem));
    decline.insert("remedy".to_owned(), Value::String(reason.remedy));
    decline
}
