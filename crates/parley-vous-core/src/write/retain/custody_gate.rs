//! Per-custody destructive-retention gate and evidence table (RFC 0001 C8, gate row F15,
//! conform-or-disable rule A2, flyingrobots/parley-vous#579).
//!
//! Each custody managed by the core's retention pass (`repository-receipts`, `state-receipts`,
//! and `history`, Table 5d) is enabled for destructive retention **only** when every one of the
//! eleven release-critical invariants applying to that custody—and every applicable cross-custody
//! case from T11e—has a recorded passing named test at the same commit.
//!
//! At this base commit (`feat/576-core-retention-pass`, before `#577` and `#578` merge), none of
//! the eleven invariants or cross-custody cases has recorded passing evidence. Every custody is
//! therefore **disabled**, and [`check_destructive_retention`] / [`run_gated_destructive`] refuse
//! before any destructive filesystem call is made.
//!
//! Re-enabling a custody requires filling its [`CORE_INVARIANT_EVIDENCE`] and
//! [`CORE_CROSS_CUSTODY_EVIDENCE`] rows from passing test runs (never skipped, failing, or
//! missing tests).

#![cfg_attr(
    not(test),
    allow(
        dead_code,
        reason = "wired into production retention entry points once #577 and #578 supply evidence"
    )
)]

use alloc::vec::Vec;
use core::fmt;

use super::anchor::ReceiptCustody;

/// The custodies managed by the core's retention pass (RFC 0001 contracts, Table 5d).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum ManagedCustody {
    /// Repository receipts directory (`repository-receipts`, `receipt` subjects).
    RepositoryReceipts,
    /// State receipts directory (`state-receipts`, `receipt` subjects).
    StateReceipts,
    /// Shared history directory (`history`, `segment` subjects).
    History,
}

impl ManagedCustody {
    /// Every custody managed by the core's retention pass, in canonical order.
    pub(crate) const ALL: [Self; 3] =
        [Self::RepositoryReceipts, Self::StateReceipts, Self::History];

    /// The custody token used in `parley-vous.receipt.retention` and recovery anchors (Table 5d).
    pub(crate) const fn token(self) -> &'static str {
        match self {
            Self::RepositoryReceipts => "repository-receipts",
            Self::StateReceipts => "state-receipts",
            Self::History => "history",
        }
    }

    /// The subject `kind` held in this custody (Table 5d).
    pub(crate) const fn subject_kind(self) -> &'static str {
        match self {
            Self::RepositoryReceipts | Self::StateReceipts => "receipt",
            Self::History => "segment",
        }
    }

    /// Convert a receipt custody from [`super::anchor::ReceiptCustody`] to [`ManagedCustody`].
    pub(crate) const fn from_receipt_custody(custody: ReceiptCustody) -> Self {
        match custody {
            ReceiptCustody::Repository => Self::RepositoryReceipts,
            ReceiptCustody::State => Self::StateReceipts,
        }
    }
}

/// The eleven release-critical invariants of retention (RFC 0001 contracts, U5; round 3.5, 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum RetentionInvariant {
    /// Invariant 1: The anchor comes first and is never replaced.
    AnchorFirstNoReplace,
    /// Invariant 2: Not finding an intent is different from not being able to look.
    ObstructionNotAbsence,
    /// Invariant 3: Abandonment is established by procedure.
    AbandonmentByProcedure,
    /// Invariant 4: Recovery holds the lock.
    RecoveryHoldsLock,
    /// Invariant 5: A settlement that exists is recognized, and no intent is settled twice.
    SettlementRecognizedOnce,
    /// Invariant 6: A locator outlives what it locates.
    LocatorOutlivesLocated,
    /// Invariant 7: Recovery evidence is not retained away.
    RecoveryEvidenceNotRetainedAway,
    /// Invariant 8: Recovery only looks.
    RecoveryOnlyLooks,
    /// Invariant 9: A settlement says what was observed when it was written.
    SettlementStatesObservation,
    /// Invariant 10: The search is bounded by the anchors, and so is the protection.
    BoundedByAnchors,
    /// Invariant 11: A count cannot be recovered into subjects.
    CountCannotRecoverSubjects,
}

impl RetentionInvariant {
    /// All eleven invariants, in numbered order.
    pub(crate) const ALL: [Self; 11] = [
        Self::AnchorFirstNoReplace,
        Self::ObstructionNotAbsence,
        Self::AbandonmentByProcedure,
        Self::RecoveryHoldsLock,
        Self::SettlementRecognizedOnce,
        Self::LocatorOutlivesLocated,
        Self::RecoveryEvidenceNotRetainedAway,
        Self::RecoveryOnlyLooks,
        Self::SettlementStatesObservation,
        Self::BoundedByAnchors,
        Self::CountCannotRecoverSubjects,
    ];

    /// The invariant number from `docs/rfc/0001-contracts.md` (`1..=11`).
    pub(crate) const fn number(self) -> u8 {
        match self {
            Self::AnchorFirstNoReplace => 1,
            Self::ObstructionNotAbsence => 2,
            Self::AbandonmentByProcedure => 3,
            Self::RecoveryHoldsLock => 4,
            Self::SettlementRecognizedOnce => 5,
            Self::LocatorOutlivesLocated => 6,
            Self::RecoveryEvidenceNotRetainedAway => 7,
            Self::RecoveryOnlyLooks => 8,
            Self::SettlementStatesObservation => 9,
            Self::BoundedByAnchors => 10,
            Self::CountCannotRecoverSubjects => 11,
        }
    }

    /// Short title from `docs/rfc/0001-contracts.md`.
    pub(crate) const fn title(self) -> &'static str {
        match self {
            Self::AnchorFirstNoReplace => "the anchor comes first and is never replaced",
            Self::ObstructionNotAbsence => {
                "not finding an intent is different from not being able to look"
            }
            Self::AbandonmentByProcedure => "abandonment is established by procedure",
            Self::RecoveryHoldsLock => "recovery holds the lock",
            Self::SettlementRecognizedOnce => {
                "a settlement that exists is recognized, and no intent is settled twice"
            }
            Self::LocatorOutlivesLocated => "a locator outlives what it locates",
            Self::RecoveryEvidenceNotRetainedAway => "recovery evidence is not retained away",
            Self::RecoveryOnlyLooks => "recovery only looks",
            Self::SettlementStatesObservation => {
                "a settlement says what was observed when it was written"
            }
            Self::BoundedByAnchors => {
                "the search is bounded by the anchors, and so is the protection"
            }
            Self::CountCannotRecoverSubjects => "a count cannot be recovered into subjects",
        }
    }

    /// The issue that owns the test evidence for this invariant (`577` or `578`).
    pub(crate) const fn evidence_issue(self) -> u32 {
        match self {
            Self::RecoveryEvidenceNotRetainedAway => 578,
            Self::AnchorFirstNoReplace
            | Self::ObstructionNotAbsence
            | Self::AbandonmentByProcedure
            | Self::RecoveryHoldsLock
            | Self::SettlementRecognizedOnce
            | Self::LocatorOutlivesLocated
            | Self::RecoveryOnlyLooks
            | Self::SettlementStatesObservation
            | Self::BoundedByAnchors
            | Self::CountCannotRecoverSubjects => 577,
        }
    }

    /// Whether this invariant applies to `custody`. All eleven invariants apply to every custody
    /// managed by the core's retention pass (RFC 0001 contracts, A2).
    pub(crate) const fn applies_to(self, custody: ManagedCustody) -> bool {
        let _ = custody;
        matches!(
            self,
            Self::AnchorFirstNoReplace
                | Self::ObstructionNotAbsence
                | Self::AbandonmentByProcedure
                | Self::RecoveryHoldsLock
                | Self::SettlementRecognizedOnce
                | Self::LocatorOutlivesLocated
                | Self::RecoveryEvidenceNotRetainedAway
                | Self::RecoveryOnlyLooks
                | Self::SettlementStatesObservation
                | Self::BoundedByAnchors
                | Self::CountCannotRecoverSubjects
        )
    }
}

/// Recorded test evidence status for a single invariant or cross-custody case.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EvidenceStatus {
    /// A named test ran and passed at `commit`.
    Passing {
        /// Fully qualified or module-relative test name.
        test_name: &'static str,
        /// Commit SHA (short or full) where the test passed.
        commit: &'static str,
    },
    /// A named test exists but was skipped; never enables a custody.
    Skipped {
        /// Fully qualified or module-relative test name.
        test_name: &'static str,
    },
    /// A named test failed; never enables a custody.
    Failing {
        /// Fully qualified or module-relative test name.
        test_name: &'static str,
    },
    /// No passing test has been recorded yet.
    Missing,
}

impl EvidenceStatus {
    /// Returns the commit SHA when the test actually ran and passed (non-empty name and commit).
    pub(crate) const fn passing_commit(self) -> Option<&'static str> {
        match self {
            Self::Passing { test_name, commit } if !test_name.is_empty() && !commit.is_empty() => {
                Some(commit)
            }
            Self::Passing { .. } | Self::Skipped { .. } | Self::Failing { .. } | Self::Missing => {
                None
            }
        }
    }

    /// Returns `true` only when the test actually ran and passed (non-empty name and commit).
    pub(crate) const fn is_passing(self) -> bool {
        self.passing_commit().is_some()
    }
}

/// Recorded evidence entry for one of the eleven retention invariants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct InvariantEvidence {
    /// The invariant this record covers.
    pub(crate) invariant: RetentionInvariant,
    /// Its current evidence status.
    pub(crate) status: EvidenceStatus,
}

/// Recorded evidence entry for a cross-custody safety case owned by T11e (`#578`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CrossCustodyEvidence {
    /// Stable identifier for the cross-custody case.
    pub(crate) case_id: &'static str,
    /// Short description of what the case verifies.
    pub(crate) description: &'static str,
    /// Custodies that require this case to pass before destructive retention is enabled.
    pub(crate) custodies: &'static [ManagedCustody],
    /// Its current evidence status.
    pub(crate) status: EvidenceStatus,
}

/// Current evidence table for the core's eleven invariants at this commit.
///
/// Stacked on `feat/576-core-retention-pass` before `#577` (invariants 1–6, 8–11) and `#578`
/// (invariant 7 and cross-custody cases) merge: every entry is [`EvidenceStatus::Missing`].
pub(crate) const CORE_INVARIANT_EVIDENCE: [InvariantEvidence; 11] = [
    InvariantEvidence {
        invariant: RetentionInvariant::AnchorFirstNoReplace,
        status: EvidenceStatus::Missing,
    },
    InvariantEvidence {
        invariant: RetentionInvariant::ObstructionNotAbsence,
        status: EvidenceStatus::Missing,
    },
    InvariantEvidence {
        invariant: RetentionInvariant::AbandonmentByProcedure,
        status: EvidenceStatus::Missing,
    },
    InvariantEvidence {
        invariant: RetentionInvariant::RecoveryHoldsLock,
        status: EvidenceStatus::Missing,
    },
    InvariantEvidence {
        invariant: RetentionInvariant::SettlementRecognizedOnce,
        status: EvidenceStatus::Missing,
    },
    InvariantEvidence {
        invariant: RetentionInvariant::LocatorOutlivesLocated,
        status: EvidenceStatus::Missing,
    },
    InvariantEvidence {
        invariant: RetentionInvariant::RecoveryEvidenceNotRetainedAway,
        status: EvidenceStatus::Missing,
    },
    InvariantEvidence {
        invariant: RetentionInvariant::RecoveryOnlyLooks,
        status: EvidenceStatus::Missing,
    },
    InvariantEvidence {
        invariant: RetentionInvariant::SettlementStatesObservation,
        status: EvidenceStatus::Missing,
    },
    InvariantEvidence {
        invariant: RetentionInvariant::BoundedByAnchors,
        status: EvidenceStatus::Missing,
    },
    InvariantEvidence {
        invariant: RetentionInvariant::CountCannotRecoverSubjects,
        status: EvidenceStatus::Missing,
    },
];

/// Current cross-custody evidence table (T11e, `#578`).
pub(crate) const CORE_CROSS_CUSTODY_EVIDENCE: [CrossCustodyEvidence; 2] = [
    CrossCustodyEvidence {
        case_id: "history-anchor-protects-receipt",
        description: "a history pass anchor protects the receipt holding its intent from ordinary receipt retention",
        custodies: &[
            ManagedCustody::RepositoryReceipts,
            ManagedCustody::StateReceipts,
            ManagedCustody::History,
        ],
        status: EvidenceStatus::Missing,
    },
    CrossCustodyEvidence {
        case_id: "cross-custody-obstruction-blocks-destructive-retention",
        description: "an unreadable or corrupt anchor blocks destructive retention in every custody whose receipts it could name",
        custodies: &[
            ManagedCustody::RepositoryReceipts,
            ManagedCustody::StateReceipts,
            ManagedCustody::History,
        ],
        status: EvidenceStatus::Missing,
    },
];

/// Outcome of evaluating destructive-retention eligibility for one custody.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CustodyOutcome {
    /// Every applicable invariant and cross-custody case has a passing named test.
    Enabled,
    /// At least one applicable invariant or cross-custody case lacks passing evidence.
    Disabled {
        /// The custody that remains disabled.
        custody: ManagedCustody,
        /// Applicable invariants without a passing named test.
        missing_invariants: Vec<RetentionInvariant>,
        /// Applicable cross-custody case IDs without a passing named test.
        missing_cross_custody: Vec<&'static str>,
        /// True when applicable passing evidence spans more than one commit.
        commit_mismatch: bool,
    },
}

impl CustodyOutcome {
    /// Returns `true` only when destructive retention is enabled for this custody.
    pub(crate) fn is_enabled(&self) -> bool {
        matches!(self, Self::Enabled)
    }
}

/// Typed refusal returned when a disabled custody is asked to perform destructive retention.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CustodyRefusal {
    /// The disabled custody.
    pub(crate) custody: ManagedCustody,
    /// Applicable invariants lacking passing test evidence.
    pub(crate) missing_invariants: Vec<RetentionInvariant>,
    /// Applicable cross-custody cases lacking passing test evidence.
    pub(crate) missing_cross_custody: Vec<&'static str>,
    /// True when applicable passing evidence spans more than one commit.
    pub(crate) commit_mismatch: bool,
}

impl fmt::Display for CustodyRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "destructive retention disabled for custody {}",
            self.custody.token()
        )?;
        if !self.missing_invariants.is_empty() {
            write!(f, "; missing invariants: ")?;
            for (index, inv) in self.missing_invariants.iter().enumerate() {
                if index > 0 {
                    write!(f, ", ")?;
                }
                write!(f, "{}", inv.number())?;
            }
        }
        if !self.missing_cross_custody.is_empty() {
            write!(f, "; missing cross-custody cases: ")?;
            for (index, case_id) in self.missing_cross_custody.iter().enumerate() {
                if index > 0 {
                    write!(f, ", ")?;
                }
                write!(f, "{case_id}")?;
            }
        }
        if self.commit_mismatch {
            write!(f, "; passing evidence spans multiple commits")?;
        }
        Ok(())
    }
}

/// Evaluate whether `custody` may perform destructive retention under the supplied evidence tables.
///
/// Strict deny-by-default:
/// - Every invariant in [`RetentionInvariant::ALL`] that applies to `custody` must have at least
///   one [`EvidenceStatus::Passing`] entry and **no** non-passing entry (skipped, failing, or
///   missing).
/// - Every required cross-custody case in [`CORE_CROSS_CUSTODY_EVIDENCE`] applying to `custody`
///   (and any additional supplied cross-custody case applying to `custody`) must have at least one
///   [`EvidenceStatus::Passing`] entry and **no** non-passing entry.
/// - All applicable passing evidence entries must refer to the same commit.
#[must_use]
pub(crate) fn evaluate_custody(
    custody: ManagedCustody,
    invariants: &[InvariantEvidence],
    cross_custody: &[CrossCustodyEvidence],
) -> CustodyOutcome {
    let mut expected_commit: Option<&'static str> = None;
    let mut commit_mismatch = false;
    let mut record_commit = |commit: &'static str| match expected_commit {
        None => expected_commit = Some(commit),
        Some(expected) if expected != commit => commit_mismatch = true,
        Some(_) => {}
    };

    let mut missing_invariants = Vec::new();
    for inv in RetentionInvariant::ALL {
        if !inv.applies_to(custody) {
            continue;
        }
        let mut saw_passing = false;
        let mut saw_non_passing = false;
        for entry in invariants {
            if entry.invariant == inv {
                if let Some(commit) = entry.status.passing_commit() {
                    saw_passing = true;
                    record_commit(commit);
                } else {
                    saw_non_passing = true;
                }
            }
        }
        if !saw_passing || saw_non_passing {
            missing_invariants.push(inv);
        }
    }

    let mut missing_cross_custody = Vec::new();
    for required in CORE_CROSS_CUSTODY_EVIDENCE {
        if !required.custodies.contains(&custody) {
            continue;
        }
        let mut saw_passing = false;
        let mut saw_non_passing = false;
        for case in cross_custody {
            if case.case_id == required.case_id && case.custodies.contains(&custody) {
                if let Some(commit) = case.status.passing_commit() {
                    saw_passing = true;
                    record_commit(commit);
                } else {
                    saw_non_passing = true;
                }
            }
        }
        if !saw_passing || saw_non_passing {
            missing_cross_custody.push(required.case_id);
        }
    }

    for case in cross_custody {
        if !case.custodies.contains(&custody)
            || CORE_CROSS_CUSTODY_EVIDENCE
                .iter()
                .any(|required| required.case_id == case.case_id)
        {
            continue;
        }
        if let Some(commit) = case.status.passing_commit() {
            record_commit(commit);
        } else if !missing_cross_custody.contains(&case.case_id) {
            missing_cross_custody.push(case.case_id);
        }
    }

    if missing_invariants.is_empty() && missing_cross_custody.is_empty() && !commit_mismatch {
        CustodyOutcome::Enabled
    } else {
        CustodyOutcome::Disabled {
            custody,
            missing_invariants,
            missing_cross_custody,
            commit_mismatch,
        }
    }
}

/// Evaluate `custody` against the compiled core evidence tables.
#[must_use]
pub(crate) fn core_custody_outcome(custody: ManagedCustody) -> CustodyOutcome {
    evaluate_custody(
        custody,
        &CORE_INVARIANT_EVIDENCE,
        &CORE_CROSS_CUSTODY_EVIDENCE,
    )
}

/// Check whether destructive retention is allowed for `custody` under the compiled core evidence.
///
/// # Errors
///
/// Returns [`CustodyRefusal`] naming the disabled custody and every missing invariant or
/// cross-custody case.
pub(crate) fn check_destructive_retention(custody: ManagedCustody) -> Result<(), CustodyRefusal> {
    check_destructive_retention_with_table(
        custody,
        &CORE_INVARIANT_EVIDENCE,
        &CORE_CROSS_CUSTODY_EVIDENCE,
    )
}

/// Check whether destructive retention is allowed for `custody` under explicit evidence tables.
///
/// # Errors
///
/// Returns [`CustodyRefusal`] when `custody` is disabled.
pub(crate) fn check_destructive_retention_with_table(
    custody: ManagedCustody,
    invariants: &[InvariantEvidence],
    cross_custody: &[CrossCustodyEvidence],
) -> Result<(), CustodyRefusal> {
    match evaluate_custody(custody, invariants, cross_custody) {
        CustodyOutcome::Enabled => Ok(()),
        CustodyOutcome::Disabled {
            custody,
            missing_invariants,
            missing_cross_custody,
            commit_mismatch,
        } => Err(CustodyRefusal {
            custody,
            missing_invariants,
            missing_cross_custody,
            commit_mismatch,
        }),
    }
}

/// Execute `op` only if `custody` is enabled under the compiled core evidence tables.
///
/// When `custody` is disabled, `op` is never invoked, ensuring zero destructive filesystem calls.
///
/// # Errors
///
/// Returns [`CustodyRefusal`] without calling `op` when `custody` is disabled.
pub(crate) fn run_gated_destructive<T, F>(
    custody: ManagedCustody,
    op: F,
) -> Result<T, CustodyRefusal>
where
    F: FnOnce() -> T,
{
    check_destructive_retention(custody)?;
    Ok(op())
}

/// Execute `op` only if `custody` is enabled under the supplied evidence tables.
///
/// # Errors
///
/// Returns [`CustodyRefusal`] without calling `op` when `custody` is disabled.
pub(crate) fn run_gated_destructive_with_table<T, F>(
    custody: ManagedCustody,
    invariants: &[InvariantEvidence],
    cross_custody: &[CrossCustodyEvidence],
    op: F,
) -> Result<T, CustodyRefusal>
where
    F: FnOnce() -> T,
{
    check_destructive_retention_with_table(custody, invariants, cross_custody)?;
    Ok(op())
}

#[cfg(test)]
mod tests;
