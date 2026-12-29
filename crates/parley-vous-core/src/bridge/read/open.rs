//! Translates a drill-down between the bridge contract and the core reader (spec §9).
//! The core owns selection, byte budgets, sidecar verification and reuse rulings.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::{Map, Value};

use super::{DecodedAuthority, answer, failure, field, members, optional_string};
use crate::bridge::generated::{
    OpenedBundle, OpenedId, OpenedKind, OpenedRecord, OpenedReuseEligibility, OpenedSidecar,
    OpenedSidecarState, ReadAnswer,
};
use crate::bridge::outcome;
use crate::bridge::session::Host;
use crate::port::{Clock, Environment, Filesystem, Randomness, Streams};
use crate::read::{
    LoadedRecord, NumberProfile, OVER_BUDGET, OpenBudgetRequest, OpenOutcome, OpenOutcomeKind,
    OpenRefusalField, OpenRequest, Opened, QueryOptions, QueryRequest, RecordRequest, Ruling,
    SidecarResolution, SidecarState, fix_sources, open_records_with_profile,
};

pub(super) fn request(
    common: QueryRequest,
    records: &Value,
    wrong: &mut Vec<String>,
) -> OpenRequest {
    let records = if let Some(list) = records.as_array() {
        Some(
            list.iter()
                .enumerate()
                .map(|(index, id)| {
                    let at = format!("/query/records/{index}");
                    let Some(object) = members(id, &at, &["run", "seq"], wrong) else {
                        return RecordRequest::default();
                    };
                    RecordRequest {
                        run: optional_string(object, "run", &at, wrong),
                        seq: object.get("seq").cloned(),
                    }
                })
                .collect(),
        )
    } else {
        wrong.push("/query/records".to_owned());
        None
    };
    let budget = common.budget.map(|budget| {
        if budget.records.is_some() {
            wrong.push("/query/budget/records".to_owned());
        }
        OpenBudgetRequest {
            bytes: budget.bytes,
            ms: budget.ms,
        }
    });
    OpenRequest {
        asker: common.asker,
        view: common.view,
        window: common.window,
        note: common.note,
        budget,
        records,
    }
}

pub(super) fn run<F, E, C, R, S>(
    host: &mut Host<'_, F, E, C, R, S>,
    request: &OpenRequest,
    options: &QueryOptions,
    authority: &DecodedAuthority,
    complete: bool,
    numbers: NumberProfile<'_>,
) -> ReadAnswer
where
    F: Filesystem,
    E: Environment,
    C: Clock,
    R: Randomness,
    S: Streams,
{
    let admitted = match fix_sources(
        host.env,
        &authority.selection,
        &authority.host,
        &authority.sources,
    ) {
        Ok(admitted) => admitted,
        Err(refusal) => {
            let code = refusal.code.as_str();
            return ReadAnswer {
                refusals: Some(alloc::vec![super::plan::authority_refusal(refusal)]),
                ..answer(outcome::pointing(
                    code,
                    alloc::vec![alloc::string::String::from("/authority")],
                ))
            };
        }
    };
    match open_records_with_profile(
        host.fs,
        host.env,
        host.clock,
        host.randomness,
        host.streams,
        request,
        (options, numbers),
        Some(&admitted),
    ) {
        Ok(OpenOutcome::Answered(open)) if complete => super::complete::answered(*open),
        Ok(OpenOutcome::Declined(open)) if complete => super::complete::declined(*open),
        Ok(OpenOutcome::Answered(open)) => ReadAnswer {
            opened: Some(open.opened.into_iter().map(opened).collect()),
            status: Some(i64::from(open.status)),
            recorded: Some(open.recorded),
            ..answer(outcome::code(if open.recorded {
                outcome::READ_RECORDED
            } else {
                outcome::READ_UNRECORDED
            }))
        },
        Ok(OpenOutcome::Declined(decline)) => ReadAnswer {
            status: Some(i64::from(decline.status)),
            recorded: Some(decline.recorded),
            ..answer(outcome::code(OVER_BUDGET))
        },
        Ok(OpenOutcome::Refused(refusals)) => {
            let code = refusals.first().map_or("open.refused", |r| r.code.as_str());
            let pointers = refusals
                .iter()
                .map(|r| {
                    let name = match r.field {
                        OpenRefusalField::Query(f) => field(f),
                        OpenRefusalField::Records => "records",
                    };
                    format!("/query/{name}")
                })
                .collect();
            let structured = refusals
                .into_iter()
                .map(super::plan::open_refusal)
                .collect();
            ReadAnswer {
                refusals: Some(structured),
                ..answer(outcome::pointing(code, pointers))
            }
        }
        Err(error) => failure(error),
    }
}

// The loader constructs each LoadedRecord.value from its merged object, preserving
// arbitrary-precision JSON numbers and all members, including explicit null.
fn body(record: LoadedRecord) -> Option<Map<String, Value>> {
    match record.value {
        Value::Object(object) => Some(object),
        _ => None,
    }
}

pub(crate) fn opened(entry: Opened) -> OpenedRecord {
    let outcome = match entry.outcome {
        OpenOutcomeKind::Opened => OpenedKind::Opened,
        OpenOutcomeKind::OverBudget => OpenedKind::OverBudget,
        OpenOutcomeKind::SidecarUnavailable => OpenedKind::SidecarUnavailable,
        OpenOutcomeKind::RunNotFound => OpenedKind::RunNotFound,
        OpenOutcomeKind::SeqNotFound => OpenedKind::SeqNotFound,
    };
    OpenedRecord {
        id: OpenedId {
            run: entry.id.run,
            seq: integer(entry.id.seq),
        },
        outcome,
        record: entry.record.and_then(body),
        held: entry.held.and_then(body),
        bytes: entry.bytes.map(integer),
        sidecar: entry.sidecar.map(sidecar),
        bundle: entry.bundle.map(bundle),
        problem: entry.problem,
        remedy: entry.remedy,
    }
}

// Record identifiers and declared counts are bounded by 2^53−1. Actual byte lengths are
// bounded by the host's maximum allocation (isize::MAX).
pub(super) fn integer(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

fn sidecar(found: SidecarResolution) -> OpenedSidecar {
    let state = match found.state {
        SidecarState::Intact => OpenedSidecarState::Intact,
        SidecarState::Missing => OpenedSidecarState::Missing,
        SidecarState::Unreadable => OpenedSidecarState::Unreadable,
        SidecarState::DigestMismatch => OpenedSidecarState::DigestMismatch,
        SidecarState::BytesMismatch => OpenedSidecarState::BytesMismatch,
        SidecarState::EscapesBundle => OpenedSidecarState::EscapesBundle,
        SidecarState::NumberUnrepresentable => OpenedSidecarState::NumberUnrepresentable,
        SidecarState::Unparseable => OpenedSidecarState::Unparseable,
        SidecarState::WrongRecord => OpenedSidecarState::WrongRecord,
        SidecarState::Unchecked => OpenedSidecarState::Unchecked,
    };
    let (actual_bytes, actual_sha256) = found.actual.map_or((None, None), |(bytes, sha256)| {
        (Some(integer(bytes)), Some(sha256))
    });
    OpenedSidecar {
        source: found.source.map(integer),
        seq: integer(found.seq),
        path: found.path,
        resolved: found.resolved,
        state,
        declared_bytes: found.declared_bytes.map(integer),
        declared_sha256: found.declared_sha256,
        actual_bytes,
        actual_sha256,
        matches_record: found.matches_record,
        disagrees: found.disagrees,
    }
}

fn bundle(found: Ruling) -> OpenedBundle {
    OpenedBundle {
        terminated: found.terminated,
        status: found.status.map(integer),
        redacted: found.redacted,
        reuse: OpenedReuseEligibility {
            unavailable: found.reuse.unavailable,
            reasons: found
                .reuse
                .reasons
                .into_iter()
                .map(|r| r.as_str().to_owned())
                .collect(),
        },
    }
}
