//! This module owns a read's budget beyond the digest's bound (spec §9; flyingrobots/parley#71):
//! `budget.ms`, a deadline for the whole read, and the decline a read gives when it cannot answer
//! within its budget.
//!
//! The deadline is measured on the clock port's monotonic reading, from the reading taken when the
//! read was accepted, and checked between phases: after the load, after the ranking, and before the
//! digest is written. It is inclusive: an elapsed time equal to `ms` is within it. With no `ms`
//! nothing passes it. A read past it at a check stops there, so no read answers from a partial
//! load. A `bytes` bound too small even for a digest naming no records cannot be met either, and is
//! declined at the last check, beside the deadline when both fail, so one decline names every bound
//! the caller has to move.
//!
//! A decline is not a refusal: a refusal is about a question nobody could state, and touches no
//! port; a decline is a verdict about real history, made by a read that ran and was recorded. The
//! read reports it as a `receipt.step` and one `parley-vous.error` with code [`OVER_BUDGET`], and
//! ends with status 2.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value, json};

use crate::messages::QueryBudget;
use crate::port::{Clock, MonotonicNanos};

/// The one code a read declines with.
pub const OVER_BUDGET: &str = "query.over_budget";

/// The check a deadline was read at: the phase it follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BudgetPhase {
    /// After the load.
    Load,
    /// After the ranking.
    Rank,
    /// Before the digest is written: the last check.
    Digest,
    /// After a drill-down opened its ids: its last check.
    Open,
}

impl BudgetPhase {
    /// The phase as the decline's `detail.phase` names it.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Load => "load",
            Self::Rank => "rank",
            Self::Digest => "digest",
            Self::Open => "open",
        }
    }

    /// What was done by the end of the phase, for the decline's prose.
    const fn after(self) -> &'static str {
        match self {
            Self::Load => "the load",
            Self::Rank => "the ranking",
            Self::Digest => "the ranking, before the digest was written",
            Self::Open => "opening the ids, before the answer was written",
        }
    }
}

/// The bound a read declined on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BudgetBound {
    /// The deadline passed.
    Ms,
    /// `bytes` cannot hold a digest naming no records, and the deadline did not pass.
    Bytes,
}

impl BudgetBound {
    /// The bound as the decline's `detail.bound` names it.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ms => "ms",
            Self::Bytes => "bytes",
        }
    }
}

/// Figures for each bound, each present only when it is known.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BudgetFigures {
    /// Milliseconds.
    pub ms: Option<u64>,
    /// Bytes of line, its newline included.
    pub bytes: Option<u64>,
}

impl BudgetFigures {
    fn to_value(self) -> Value {
        let mut map = Map::new();
        if let Some(ms) = self.ms {
            map.insert(String::from("ms"), json!(ms));
        }
        if let Some(bytes) = self.bytes {
            map.insert(String::from("bytes"), json!(bytes));
        }
        Value::Object(map)
    }
}

/// Why a read that ran could not answer within its budget, as its `parley-vous.error` states it.
#[derive(Debug, Clone, PartialEq)]
pub struct BudgetDecline {
    /// The bound that declined: `ms` when the deadline passed, else `bytes`.
    pub bound: BudgetBound,
    /// The check it declined at.
    pub phase: BudgetPhase,
    /// What is wrong, naming every bound that could not be met.
    pub problem: String,
    /// The lever to pull for each of them.
    pub remedy: String,
    /// The budget the read was given, as recorded.
    pub given: QueryBudget,
    /// What was measured against each bound that could not be met: the elapsed milliseconds,
    /// rounded up, and the size of the smallest digest under the budget as the read stated it.
    pub measured: BudgetFigures,
    /// A budget that would have been enough for this read over this history: the elapsed time when
    /// the check that failed was the last (only writing was left), and the smallest digest's size
    /// with that budget stated in its line, which is exact. `bytes` is present when the stated
    /// `bytes` cannot hold an empty digest, or when the `ms` named here would put it over them.
    pub sufficient: BudgetFigures,
    /// A budget known to be needed but not known to be enough: the elapsed time when the read
    /// stopped with phases still to run.
    pub at_least: BudgetFigures,
}

impl BudgetDecline {
    /// The decline's `detail`, on its step and its error: `bound`, `phase`, `given`, `measured`,
    /// `sufficient` and `at_least`.
    pub fn detail(&self) -> Map<String, Value> {
        let mut map = Map::new();
        map.insert(String::from("bound"), json!(self.bound.as_str()));
        map.insert(String::from("phase"), json!(self.phase.as_str()));
        map.insert(
            String::from("given"),
            serde_json::to_value(&self.given).unwrap_or(Value::Null),
        );
        map.insert(String::from("measured"), self.measured.to_value());
        map.insert(String::from("sufficient"), self.sufficient.to_value());
        map.insert(String::from("at_least"), self.at_least.to_value());
        map
    }

    /// The error's `measured` and `limit`: those of the bound that declined.
    pub fn threshold(&self) -> (Option<u64>, Option<u64>) {
        let stated = |n: Option<i64>| n.and_then(|n| u64::try_from(n).ok());
        match self.bound {
            BudgetBound::Ms => (self.measured.ms, stated(self.given.ms)),
            BudgetBound::Bytes => (self.measured.bytes, stated(self.given.bytes)),
        }
    }
}

/// A read's deadline: `budget.ms` from the monotonic reading taken when the read was accepted.
#[derive(Debug, Clone, Copy)]
pub(super) struct Deadline {
    ms: Option<u64>,
    start: MonotonicNanos,
}

/// One reading of a deadline at a check.
#[derive(Debug, Clone, Copy)]
pub(super) struct Reading {
    /// The time spent, in whole milliseconds rounded up and at least 1, so the figure stated is
    /// never less than the time spent and is a `budget.ms` a caller can state.
    pub(super) elapsed: u64,
    /// Whether the time spent is past `ms`.
    pub(super) passed: bool,
}

const NANOS_PER_MS: u128 = 1_000_000;

impl Deadline {
    /// Starts the deadline: reads the monotonic clock once.
    pub(super) fn start<C: Clock>(ms: Option<i64>, clock: &mut C) -> Self {
        Self {
            ms: ms.and_then(|ms| u64::try_from(ms).ok()),
            start: clock.monotonic(),
        }
    }

    /// Reads the monotonic clock once and measures the time spent against `ms`.
    pub(super) fn check<C: Clock>(&self, clock: &mut C) -> Reading {
        let raw = u128::from(clock.monotonic().get().saturating_sub(self.start.get()));
        let elapsed = u64::try_from(raw.div_ceil(NANOS_PER_MS))
            .unwrap_or(u64::MAX)
            .max(1);
        let passed = self
            .ms
            .is_some_and(|ms| raw > u128::from(ms) * NANOS_PER_MS);
        Reading { elapsed, passed }
    }
}

/// What could not be met, and what a retry needs.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Over {
    /// The time spent, when the deadline passed.
    pub(super) elapsed: Option<u64>,
    /// The size of a digest naming no records, under the budget as the read stated it, when that
    /// is over the stated `bytes`.
    pub(super) measured_bytes: Option<u64>,
    /// The smallest `bytes` a retry needs, under the budget the decline names: its `ms` stated in
    /// the line. Present when the stated `bytes` cannot hold a digest naming no records, or when
    /// the `ms` the decline names would put it over the stated `bytes`.
    pub(super) sufficient_bytes: Option<u64>,
}

/// The decline for what could not be met at `phase`; `last` is whether that was the read's last
/// check, which makes the time spent sufficient rather than a lower bound.
pub(super) fn decline(
    given: &QueryBudget,
    phase: BudgetPhase,
    last: bool,
    over: Over,
) -> BudgetDecline {
    let bound = if over.elapsed.is_some() {
        BudgetBound::Ms
    } else {
        BudgetBound::Bytes
    };
    let mut problems: Vec<String> = Vec::new();
    let mut remedies: Vec<String> = Vec::new();
    if let Some(elapsed) = over.elapsed {
        let ms = given.ms.unwrap_or_default();
        problems.push(format!(
            "the read passed its {ms} ms deadline: {elapsed} ms had elapsed by the end of {}",
            phase.after()
        ));
        remedies.push(if last {
            format!(
                "state budget.ms of {elapsed} or more: by then everything but writing the answer was done"
            )
        } else {
            format!(
                "state budget.ms above {elapsed}: the read stopped with work still to do, so it needs more than that; the load reads every receipt in both locations whatever the window, so a narrower window does not shorten it"
            )
        });
    }
    let stated = given.bytes.unwrap_or_default();
    if let Some(bytes) = over.measured_bytes {
        problems.push(format!(
            "budget.bytes of {stated} cannot hold even a digest naming no records, whose line is {bytes} bytes"
        ));
    }
    if let Some(bytes) = over.sufficient_bytes {
        remedies.push(if over.measured_bytes.is_some() {
            format!(
                "state budget.bytes of {bytes} or more for a digest naming no records; each record it names adds its entry, and its run's section the first time that run is named"
            )
        } else {
            format!(
                "state budget.bytes of {bytes} or more as well: the digest states its budget, and with that ms its line naming no records is {bytes} bytes, over the {stated} stated"
            )
        });
    }
    BudgetDecline {
        bound,
        phase,
        problem: problems.join("; and "),
        remedy: remedies.join("; and "),
        given: given.clone(),
        measured: BudgetFigures {
            ms: over.elapsed,
            bytes: over.measured_bytes,
        },
        sufficient: BudgetFigures {
            ms: over.elapsed.filter(|_| last),
            bytes: over.sufficient_bytes,
        },
        at_least: BudgetFigures {
            ms: over.elapsed.filter(|_| !last),
            bytes: None,
        },
    }
}
