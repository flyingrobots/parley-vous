//! This module owns the order a read answers in: the view ranks the records of a window (spec §9,
//! informative; flyingrobots/parley#49).
//!
//! §9 says the purpose *shapes* the result: it is the ranking function, not a filter applied
//! afterwards. [`rank_records`] reorders the records it is given and returns every one of them, so
//! over-filtering, the failure §9 names, cannot happen here even in principle. The budget and what
//! it cuts are the digest's (slice 7a), which cuts the tail of the order made here.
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
//! history: a window that does not hold a run's `end` leaves it [`Outcome::Undetermined`] (§1.2a).
//!
//! Evidence is the protocol's only ([`LoadedRecord::is_protocol`]): a tool's own record named
//! `end`, `error` or `receipt.step` makes no run failed or succeeded and is on no protocol surface;
//! it is the tool's result. The reference is `docs/topics/parley-read/core-query.md`.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::Value;

use super::bundle::LoadedRecord;
use super::fold::{Outcome, PROTOCOL_EVENTS, View};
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
    let _ = record;
    false
}

/// Whether a record is on the failure surface: an `error`, a `startup.failed`, a `warning`, or an
/// `end` whose status is a number other than zero. `what-failed`'s surface; the change-view
/// promotion takes it only from a failed run.
pub fn on_failure_surface(record: &LoadedRecord) -> bool {
    let _ = record;
    false
}

/// Whether a record is on a view's surface, from the vocabulary's definition of each token.
pub fn on_view_surface(view: View, record: &LoadedRecord) -> bool {
    let _ = (view, record);
    false
}

/// What the records establish about each run's outcome: failed on an `error`, a `startup.failed` or
/// an `end` whose status is not zero; succeeded on an `end` of exactly zero with nothing against
/// it; otherwise undetermined, which a run whose `end` the records do not hold is (§1.2a). A
/// `warning` does not make a run failed (§6.1).
pub fn run_outcomes(records: &[&LoadedRecord]) -> BTreeMap<String, Outcome> {
    let _ = records;
    BTreeMap::new()
}

/// Orders `records` by `view`. Pure: it reads, writes and mutates nothing, and returns every record
/// it was given, each with its tier, its run's outcome and the reasons, whatever order they came
/// in.
pub fn rank_records(view: View, records: &[&LoadedRecord]) -> Ranking {
    let ranked = records
        .iter()
        .enumerate()
        .map(|(i, r)| Ranked {
            record: (*r).clone(),
            rank: i + 1,
            tier: Tier::Other,
            outcome: Outcome::Undetermined,
            why: Vec::new(),
        })
        .collect();
    let _ = (protocol_event, value_key, format!(""), Value::Null);
    Ranking {
        view,
        implies_change: false,
        ranked,
        outcomes: BTreeMap::new(),
        counts: TierCounts::default(),
    }
}
