//! The replay ruling of a bundle (spec §2.3, §5.3, §5.4) and the opening of one record with it.

use alloc::vec::Vec;

use super::bundle::{Bundle, LoadedRecord, SidecarResolution, SidecarState};
use super::defect::{Defect, DefectCode};
use super::load::Load;

/// Why a bundle is unavailable for replay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplayReason {
    /// A sidecar is not intact (its state).
    Sidecar(SidecarState),
    /// No newline-terminated `end`: nothing establishes termination.
    NoEnd,
    /// The `end` states a status other than exactly zero.
    StatusNonzero,
    /// The receipt carries `redacted` (§5.3).
    Redacted,
    /// A line or a file of the run is missing from what was read: the defect's code.
    Missing(DefectCode),
}

impl ReplayReason {
    /// The reason as the reader's answers state it.
    pub const fn as_str(self) -> &'static str {
        ""
    }
}

/// Whether anything rules replay out.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Replay {
    /// Something rules replay out.
    pub unavailable: bool,
    /// What, once each, in the order found.
    pub reasons: Vec<ReplayReason>,
}

/// What a bundle says about its run as a whole.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Ruling {
    /// A newline-terminated `end` was read.
    pub terminated: bool,
    /// `end.status` when a plain integer in range.
    pub status: Option<u64>,
    /// The receipt is partial (§3.3, §5.3).
    pub redacted: bool,
    /// The replay ruling.
    pub replay: Replay,
}

/// The answer to asking a load for one `(run, seq)`.
#[derive(Debug, Clone, PartialEq)]
pub enum Lookup<'a> {
    /// The record, whole, with its bundle's ruling.
    Opened {
        /// The record.
        record: &'a LoadedRecord,
        /// The ruling of its bundle.
        ruling: Ruling,
    },
    /// No bundle of that run.
    RunNotFound,
    /// The run has no such record.
    SeqNotFound {
        /// The line this reader held back at that `seq`, when there is one.
        held_back: Option<&'a Defect>,
    },
    /// The record is stored in a sidecar that cannot be used.
    SidecarUnavailable {
        /// What was found of it.
        sidecar: &'a SidecarResolution,
        /// The ruling of its bundle.
        ruling: Ruling,
    },
}

impl Bundle {
    /// What this bundle says about its run as a whole.
    pub fn ruling(&self) -> Ruling {
        Ruling {
            terminated: self.terminated,
            status: self.status,
            redacted: self.redacted,
            replay: self.replay.clone(),
        }
    }
}

impl Load {
    /// One record by `(run, seq)`, with its bundle's ruling.
    pub fn lookup(&self, _run: &str, _seq: u64) -> Lookup<'_> {
        Lookup::RunNotFound
    }
}

pub(super) fn rule(_bundle: &Bundle) -> (Option<u64>, bool, Replay) {
    (None, false, Replay::default())
}
