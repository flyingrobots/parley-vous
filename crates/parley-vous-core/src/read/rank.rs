//! This module owns the order a read answers in: the view ranks the records of a window (spec §9,
//! informative; flyingrobots/parley#49).
//!
//! §9 says the purpose *shapes* the result: it is the ranking function, not a filter applied
//! afterwards. [`rank_records`] reorders the records it is given and returns every one of them, so
//! over-filtering, the failure §9 names, cannot happen here even in principle. The budget and what
//! it cuts are the digest's ([`digest_for`](super::digest_for)), which cuts the tail of the order made here.
//!
//! The order is one total order on a key per record, compared left to right:
//!
//! 1. **The failure surface of the runs that failed, when the view implies a change**
//!    ([`View::implies_change`]): an `error`, a `startup.failed`, a `warning` or an `end` that did
//!    not succeed, of a run the records establish as failed. A `warning` of a run the records do
//!    not establish as failed is not a failure (§6.1): the view's own surface rule places it.
//! 2. **The view's own surface** ([`on_view_surface`]) above the records off it.
//! 3. Under a view that implies a change, **the run's outcome**: failed, then undetermined, then
//!    succeeded.
//! 4. **`(t, run, seq)` ascending**, a record with no usable `t` last; `run` compared by its bytes.
//!
//! A run's outcome ([`run_outcomes`]) is what the records being ranked establish, never the whole
//! history: a window that holds neither failure evidence for a run nor its `end` of zero leaves it
//! [`Outcome::Undetermined`] (§1.2a); an `error` makes it failed with no `end` in the window.
//!
//! Evidence is the protocol's only ([`LoadedRecord::is_protocol`]): a tool's own record named
//! `end`, `error` or `receipt.step` makes no run failed or succeeded and is on no protocol surface;
//! it is the tool's result. The reference is `docs/topics/parley-read/core-query.md`.

use alloc::borrow::ToOwned;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::Value;

use super::bundle::LoadedRecord;
use super::fold::{Outcome, PROTOCOL_EVENTS, View};
use super::lens::reported_and_assessment;
use crate::messages::OutcomeAssessmentStatus;
use crate::number::value_key;

/// Where a record ranks, best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    /// The failure surface of a run that failed, under a view that implies a change.
    Failure,
    /// On the view's surface.
    Surface,
    /// Off it.
    Other,
}

impl Tier {
    /// The tier's name: `failure`, `surface` or `other`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Failure => "failure",
            Self::Surface => "surface",
            Self::Other => "other",
        }
    }
}

impl View {
    /// The five views, in the order the vocabulary lists them (flyingrobots/parley#46). Adding one
    /// moves the `parley-vous.query` and `parley-vous.lens` schema versions.
    pub const ALL: [Self; 5] = [
        Self::WhatRan,
        Self::WhatFailed,
        Self::WhatChanged,
        Self::HowItDecided,
        Self::Everything,
    ];

    /// The view's token, as `parley-vous.query` and `parley-vous.lens` carry it.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WhatRan => "what-ran",
            Self::WhatFailed => "what-failed",
            Self::WhatChanged => "what-changed",
            Self::HowItDecided => "how-it-decided",
            Self::Everything => "everything",
        }
    }

    /// The view a token names, or `None` for a token outside the five.
    pub fn parse(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.as_str() == token)
    }

    /// Whether the view is an answer about a change, so a failed run's failure surface ranks first.
    /// Of the five tokens only `what-changed` is: `what-failed`'s whole surface is already the
    /// failures, and the other three describe history without proposing to change it.
    pub const fn implies_change(self) -> bool {
        matches!(self, Self::WhatChanged)
    }
}

/// One record, where it ranks and why.
#[derive(Debug, Clone, PartialEq)]
pub struct Ranked {
    /// The record.
    pub record: LoadedRecord,
    /// Its place in the order, from 1.
    pub rank: usize,
    /// Its tier.
    pub tier: Tier,
    /// What the ranked records establish about its run.
    pub outcome: Outcome,
    /// Why it is where it is, in the order the key was compared: stated, not left to a caller.
    pub why: Vec<String>,
}

/// How many records each tier holds, and how many runs each outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TierCounts {
    /// Records in the failure tier.
    pub failure: usize,
    /// Records on the view's surface.
    pub surface: usize,
    /// Records off it.
    pub other: usize,
    /// Runs established as failed.
    pub failed_runs: usize,
    /// Runs whose outcome the records do not establish.
    pub undetermined_runs: usize,
    /// Runs established as succeeded.
    pub succeeded_runs: usize,
}

/// Every record given, in rank order.
#[derive(Debug, Clone, PartialEq)]
pub struct Ranking {
    /// The view ranked by.
    pub view: View,
    /// Whether it implies a change ([`View::implies_change`]).
    pub implies_change: bool,
    /// Every record given, reordered: never a subset.
    pub ranked: Vec<Ranked>,
    /// The outcome each run's records establish, by run id.
    pub outcomes: BTreeMap<String, Outcome>,
    /// The tiers and outcomes, counted.
    pub counts: TierCounts,
}

impl Ranking {
    /// The records in rank order.
    pub fn records(&self) -> Vec<&LoadedRecord> {
        self.ranked.iter().map(|r| &r.record).collect()
    }
}

/// The protocol event a record is, when it is the protocol's own record of an event the protocol
/// defines; `None` for a tool's record, whatever its event is named.
fn protocol_event(record: &LoadedRecord) -> Option<&str> {
    let event = record.event.as_deref()?;
    (PROTOCOL_EVENTS.contains(&event) && record.is_protocol(event)).then_some(event)
}

/// Whether a record is a tool's own rather than the protocol's: §7's results, the subject matter a
/// command exists to produce. A record under a `parley-vous.*` id that is not the protocol's record
/// of its event (`parley-vous.future-result`) is the repository's, not the tool's.
pub fn tool_owned(record: &LoadedRecord) -> bool {
    if protocol_event(record).is_some() {
        return false;
    }
    match record.value.get("_schema").and_then(|s| s.get("id")) {
        Some(Value::String(id)) => !id.starts_with("parley-vous."),
        _ => true,
    }
}

/// Whether a record is the protocol's `end` with a status that is a number other than zero: a
/// run that did not succeed (§3.3, §3.4). The status is decided by its exact value, so `0.0` is
/// zero and an integer past 2^53-1 is not.
fn ended_badly(record: &LoadedRecord) -> bool {
    protocol_event(record) == Some("end") && end_status(record) == Some(false)
}

/// For an `end`: `Some(true)` when its status is a number exactly zero, `Some(false)` when it is
/// any other number, `None` when it is not a number.
fn end_status(record: &LoadedRecord) -> Option<bool> {
    match record.value.get("status") {
        Some(Value::Number(n)) => Some(value_key(&n.to_string()).as_deref() == Some("0")),
        _ => None,
    }
}

/// Whether a record is on the failure surface: an `error`, a `startup.failed`, a `warning`, or an
/// `end` whose status is a number other than zero. `what-failed`'s surface; the change-view
/// promotion takes it only from a failed run.
pub fn on_failure_surface(record: &LoadedRecord) -> bool {
    matches!(
        protocol_event(record),
        Some("error" | "startup.failed" | "warning")
    ) || ended_badly(record)
}

/// Whether a `receipt.head` or `command` declares a subject-matter write (§4.3).
fn declares_write(record: &LoadedRecord) -> bool {
    record
        .value
        .get("effects")
        .and_then(|e| e.get("writes"))
        .and_then(Value::as_array)
        .is_some_and(|w| !w.is_empty())
}

/// Whether a record is on a view's surface, from the vocabulary's definition of each token:
/// `everything` holds every record; `what-ran` the bootstrap line, heads, cache hits, ends and
/// startup failures; `what-failed` the failure surface; `how-it-decided` steps and cache hits;
/// `what-changed` a tool's own records, sidecars, inputs, and a head or command that declares a
/// write.
pub fn on_view_surface(view: View, record: &LoadedRecord) -> bool {
    let event = protocol_event(record);
    match view {
        View::Everything => true,
        View::WhatRan => matches!(
            event,
            Some("run" | "receipt.head" | "cache.hit" | "end" | "startup.failed")
        ),
        View::WhatFailed => on_failure_surface(record),
        View::HowItDecided => matches!(event, Some("receipt.step" | "cache.hit")),
        View::WhatChanged => match event {
            Some("sidecar" | "receipt.inputs") => true,
            Some("receipt.head" | "command") => declares_write(record),
            Some(_) => false,
            None => tool_owned(record),
        },
    }
}

/// What the records establish about each run's outcome under contracts Table 3b-i to 3b-iii:
/// respects `record.validation`, `record.copies_disagree`, and validated
/// `(_schema.id, _schema.version, event)` checks via [`reported_and_assessment`].
///
/// `assessment.status == Failed` (usable `end(2)`/`end(4)`, usable `startup.failed`, or usable
/// `error` with no terminal) yields [`Outcome::Failed`]; `assessment.status == Succeeded` (usable
/// `end(0)` with no error) yields [`Outcome::Succeeded`]; every `NotEstablished` or `NotAssessed`
/// row (including tool-owned statuses `1`, `5..=255`, `end(0)+error` conflicts, and invalid/partial/
/// unvalidated/disagreeing records) yields [`Outcome::Undetermined`].
pub fn run_outcomes(records: &[&LoadedRecord]) -> BTreeMap<String, Outcome> {
    let mut by_run: BTreeMap<&str, Vec<&LoadedRecord>> = BTreeMap::new();
    for &record in records {
        by_run.entry(record.run.as_str()).or_default().push(record);
    }
    let mut outcomes: BTreeMap<String, Outcome> = BTreeMap::new();
    for (run, mut own) in by_run {
        own.sort_by_key(|r| r.seq);
        let (_, assessment) = reported_and_assessment(&own, true);
        let outcome = match assessment.status {
            OutcomeAssessmentStatus::Failed => Outcome::Failed,
            OutcomeAssessmentStatus::Succeeded => Outcome::Succeeded,
            OutcomeAssessmentStatus::NotEstablished | OutcomeAssessmentStatus::NotAssessed => {
                Outcome::Undetermined
            }
        };
        outcomes.insert(run.to_owned(), outcome);
    }
    outcomes
}

/// One record's key, compared left to right: the tier, the outcome when the view implies a change,
/// `t` with an undated record last, then `run` and `seq`.
struct Key<'a> {
    tier: Tier,
    outcome: Outcome,
    /// On the failure surface under a change view and still not promoted: a warning of a run that
    /// is not established as failed.
    demoted: bool,
    record: &'a LoadedRecord,
}

impl Key<'_> {
    fn order(&self, other: &Self, promotes: bool) -> core::cmp::Ordering {
        let outcome = |k: &Self| if promotes { Some(k.outcome) } else { None };
        let t = |k: &Self| (k.record.t.is_none(), k.record.t);
        self.tier
            .cmp(&other.tier)
            .then_with(|| outcome(self).cmp(&outcome(other)))
            .then_with(|| t(self).cmp(&t(other)))
            .then_with(|| self.record.run.as_bytes().cmp(other.record.run.as_bytes()))
            .then_with(|| self.record.seq.cmp(&other.record.seq))
    }
}

/// Orders `records` by `view`. Pure: it reads, writes and mutates nothing, and returns every record
/// it was given, each with its tier, its run's outcome and the reasons, whatever order they came
/// in. The order is one sort of the keys after one pass for the outcomes.
pub fn rank_records(view: View, records: &[&LoadedRecord]) -> Ranking {
    let promotes = view.implies_change();
    let outcomes = run_outcomes(records);
    let mut keys: Vec<Key<'_>> = records
        .iter()
        .map(|record| {
            let outcome = outcomes
                .get(&record.run)
                .copied()
                .unwrap_or(Outcome::Undetermined);
            // Only runs whose Table 3b assessment establishes `Failed` promote their failure
            // surface to `Tier::Failure`; warnings and non-established runs (e.g., tool-owned exit
            // status or `end(0)+error` conflict) stay on the view's own surface.
            let failure = promotes && on_failure_surface(record);
            let tier = if failure && outcome == Outcome::Failed {
                Tier::Failure
            } else if on_view_surface(view, record) {
                Tier::Surface
            } else {
                Tier::Other
            };
            Key {
                tier,
                outcome,
                demoted: failure && tier != Tier::Failure,
                record,
            }
        })
        .collect();
    keys.sort_by(|a, b| a.order(b, promotes));
    let mut counts = TierCounts::default();
    for outcome in outcomes.values() {
        match outcome {
            Outcome::Failed => counts.failed_runs += 1,
            Outcome::Undetermined => counts.undetermined_runs += 1,
            Outcome::Succeeded => counts.succeeded_runs += 1,
        }
    }
    let ranked = keys
        .iter()
        .enumerate()
        .map(|(i, key)| {
            match key.tier {
                Tier::Failure => counts.failure += 1,
                Tier::Surface => counts.surface += 1,
                Tier::Other => counts.other += 1,
            }
            Ranked {
                record: key.record.clone(),
                rank: i + 1,
                tier: key.tier,
                outcome: key.outcome,
                why: why(view, key),
            }
        })
        .collect();
    Ranking {
        view,
        implies_change: promotes,
        ranked,
        outcomes,
        counts,
    }
}

/// The reasons for a record's place, in the order its key was compared.
fn why(view: View, key: &Key<'_>) -> Vec<String> {
    let name = view.as_str();
    let mut reasons = Vec::new();
    match key.tier {
        Tier::Failure => {
            reasons.push(format!(
                "on the failure surface, and {name} is an answer about a change"
            ));
        }
        tier => {
            if key.demoted {
                reasons.push(String::from(
                    if protocol_event(key.record) == Some("warning") {
                        "a warning, and its run is not established as failed, so it is placed by the view's surface (§6.1)"
                    } else {
                        "on the failure surface, but its run is not established as failed, so it is placed by the view's surface"
                    },
                ));
            }
            reasons.push(if tier == Tier::Surface {
                format!("touches the {name} surface")
            } else {
                format!("off the {name} surface")
            });
        }
    }
    if view.implies_change() {
        reasons.push(String::from(match key.outcome {
            Outcome::Failed => "its run failed",
            Outcome::Succeeded => "its run succeeded",
            Outcome::Undetermined => "its run's outcome is not established by the records ranked",
        }));
    }
    reasons.push(String::from(if key.record.t.is_none() {
        if view.implies_change() {
            "no usable t, so it sorts last in its tier and outcome group"
        } else {
            "no usable t, so it sorts last in its tier"
        }
    } else {
        "then t, run and seq ascending"
    }));
    reasons
}
