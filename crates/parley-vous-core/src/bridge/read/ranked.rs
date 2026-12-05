//! Complete ranked answers reuse the full load and refer to selected records by identity.
use super::{answer, complete, open, plan};
use crate::bridge::{
    generated::{CompleteRankedRead, OpenedId, ReadAnswer},
    outcome,
};
use crate::read::{
    AcceptedQuery, DefectCode, Load, OVER_BUDGET, QueryAnswer, QueryDeclined, QueryId,
};
use alloc::{string::String, vec::Vec};
use serde_json::{Map, Value, json};

fn detail(
    run: String,
    receipt: String,
    query: QueryId,
    accepted: &AcceptedQuery,
    load: Load,
) -> CompleteRankedRead {
    CompleteRankedRead {
        run,
        receipt,
        query: OpenedId {
            run: query.run,
            seq: open::integer(query.seq),
        },
        question: plan::query(accepted),
        load: complete::load::encode(load),
        counts: None,
        ranking: None,
        digest_bytes: None,
        decline: None,
    }
}
pub(super) fn answered(read: QueryAnswer) -> (ReadAnswer, Option<String>) {
    let unrepresentable = read
        .load
        .quarantined
        .iter()
        .filter(|d| d.code == DefectCode::NumberUnrepresentable)
        .count();
    let mut result = detail(
        read.run,
        read.receipt,
        read.query,
        &read.accepted,
        read.load,
    );
    let c = read.counts;
    result.counts = Some(crate::read::object(json!({
        "scanned": c.scanned, "inWindow": c.in_window, "answered": c.answered,
        "excluded": c.excluded, "folded": c.folded, "undated": c.undated,
        "own": c.own, "unrepresentable": unrepresentable
    })));
    let r = read.ranking;
    let t = r.counts;
    let ranked = r
        .ranked
        .into_iter()
        .map(|entry| {
            json!({
                "run": entry.record.run, "seq": entry.record.seq, "rank": entry.rank,
                "tier": entry.tier.as_str(), "outcome": entry.outcome.as_str(), "why": entry.why
            })
        })
        .collect::<Vec<_>>();
    let outcomes = r
        .outcomes
        .into_iter()
        .map(|(k, v)| (k, json!(v.as_str())))
        .collect::<Map<String, Value>>();
    result.ranking = Some(crate::read::object(json!({
        "view": r.view.as_str(), "impliesChange": r.implies_change, "outcomes": outcomes,
        "ranked": ranked,
        "counts": {
            "failure": t.failure, "surface": t.surface, "other": t.other,
            "failedRuns": t.failed_runs, "undeterminedRuns": t.undetermined_runs,
            "succeededRuns": t.succeeded_runs
        }
    })));
    result.digest_bytes = i64::try_from(read.digest_bytes).ok();
    (
        ReadAnswer {
            ranked: Some(result),
            status: Some(i64::from(read.status)),
            recorded: Some(read.recorded),
            ..answer(outcome::code(if read.recorded {
                outcome::READ_RECORDED
            } else {
                outcome::READ_UNRECORDED
            }))
        },
        Some(read.digest_line),
    )
}
pub(super) fn declined(read: QueryDeclined) -> ReadAnswer {
    let mut result = detail(
        read.run,
        read.receipt,
        read.query,
        &read.accepted,
        read.load,
    );
    result.decline = Some(complete::decline_details(read.decline));
    ReadAnswer {
        ranked: Some(result),
        status: Some(i64::from(read.status)),
        recorded: Some(read.recorded),
        ..answer(outcome::code(OVER_BUDGET))
    }
}
