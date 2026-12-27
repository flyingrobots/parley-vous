//! Six-step witnessed retention pass (RFC 0001 C8, contracts A2, Tables 5b, 5b-i, 5c, 5d, 5e,
//! invariant 1, flyingrobots/parley-vous#576).
//!
//! This module implements the core's witnessed retention pass over a receipt custody in the
//! contract's exact six steps:
//!
//! 1. Take `.retention.lock` by exclusive create, writing the version-1 [`RecoveryAnchor`] whole
//!    before the intent and before any change (invariant 1).
//! 2. Append the `intended` [`ReceiptRetention`] record to the acting run's receipt.
//! 3. Perform the transition (sidecars aside, receipt aside, receipt deleted, sidecars deleted).
//! 4. Look up every subject part by Table 5b and Table 5b-i using a single directory listing.
//! 5. Append the `observed` [`ReceiptRetention`] record before releasing the lock.
//! 6. Remove `.retention.lock`; a removal that fails leaves the anchor and reports it.
//!
//! Production activation of destructive managed retention is gated on T11f establishing
//! eligibility per custody (`DESTRUCTIVE_MANAGED_RETENTION_ELIGIBLE`). There is no fallback from
//! the witnessed pass to the legacy destructive path.

#![cfg_attr(
    not(test),
    allow(
        dead_code,
        reason = "wired into production entry points when T11f enables eligibility per custody"
    )
)]

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use serde_json::Map;
use sha2::{Digest, Sha256};

use super::LOCK_NAME;
use super::anchor::{AnchorFault, ReceiptCustody, RecoveryAnchor};
use super::delete;
use crate::messages::{
    Commitment, ReceiptRetention, ReceiptRetentionPhase, RecordId, RetentionOutcome,
    RetentionOutcomeOutcome, RetentionPartOutcome, RetentionPartOutcomeOutcome, RetentionPolicy,
    RetentionSubject, SchemaRef,
};
use crate::port::{Access, DirHandle, Filesystem, FsErrorKind};
use crate::write::RunId;

/// Per-custody eligibility gate for destructive managed retention (T11f).
///
/// Remains `false` until T11f establishes eligibility per custody.
pub(crate) const DESTRUCTIVE_MANAGED_RETENTION_ELIGIBLE: bool = false;

/// The known value of `persisted` in `parley-vous.receipt.retention` 1.0.0 draft (Table 5c).
pub(crate) const PERSISTED_WRITTEN: &str = "written";

/// Prefix for history segment quarantine names (Table 5b).
const HISTORY_QUARANTINE_PREFIX: &str = ".history-";

/// Suffix for quarantined history segments (Table 5b).
const HISTORY_QUARANTINE_SUFFIX: &str = ".held";

/// Hexadecimal digits used in quarantine tokens.
const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

/// Length of a quarantine token in lowercase hex characters (128 bits).
const TOKEN_DIGITS: usize = 32;

/// The six ordered steps of a witnessed retention pass (RFC 0001 contracts A2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PassStep {
    /// Step 1: `.retention.lock` created exclusively with the version-1 recovery anchor.
    AnchorCreated,
    /// Step 2: `intended` record appended to the acting run's receipt.
    IntendedAppended,
    /// Step 3: transition executed (sidecars aside, receipt aside, receipt deleted, sidecars deleted).
    TransitionMade,
    /// Step 4: custody directory listed once and each part evaluated by Table 5b-i.
    LookedByPart,
    /// Step 5: `observed` record appended before releasing `.retention.lock`.
    ObservedAppended,
    /// Step 6: `.retention.lock` removed.
    AnchorRemoved,
}

/// Stop points corresponding to Table 5c of RFC 0001 contracts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StopPoint {
    /// Stop before the anchor is written whole (row 1).
    BeforeAnchorComplete,
    /// Stop after the anchor is complete, before a complete `intended` record (row 2).
    AfterAnchorBeforeIntended,
    /// Stop after a complete `intended` record, before any transition (row 3).
    AfterIntendedBeforeTransition,
    /// Stop after the transition, before looking (row 3).
    AfterTransitionBeforeLook,
    /// Stop after looking, before a complete `observed` record (row 3).
    AfterLookBeforeObserved,
    /// Stop after a complete `observed` record, before removing the anchor (row 4).
    AfterObservedBeforeAnchorRemoval,
}

/// Outcome of a write or append operation for failure injection (OG-64, Table 5c).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WriteDisposition {
    /// The write reported success and all bytes landed.
    Succeeded,
    /// The write failed before leaving bytes.
    FailedBeforeBytes,
    /// The write left a partial / torn line (no complete record per spec §5.4).
    Partial,
    /// The write reported failure, yet a complete valid framed line landed (counts per Table 5c).
    UncertainWithCompleteLine,
    /// The write reported failure and no complete line landed.
    UncertainWithoutLine,
}

/// Fault-injection hooks for exercising Table 5c and OG-64.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct FaultPlan {
    /// Stop immediately at this point, if set.
    pub(crate) stop_at: Option<StopPoint>,
    /// Disposition of the step-1 anchor write.
    pub(crate) anchor_write: Option<WriteDisposition>,
    /// Disposition of the step-2 `intended` append.
    pub(crate) intent_append: Option<WriteDisposition>,
    /// Disposition of the step-5 `observed` append.
    pub(crate) observed_append: Option<WriteDisposition>,
    /// Simulate a failure when removing `.retention.lock` at step 6.
    pub(crate) fail_anchor_remove: bool,
}

/// Terminal status of a witnessed retention pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PassStatus {
    /// All six steps completed (step 6 may still report `lock_left`).
    Completed,
    /// Another pass holds `.retention.lock`; no change made and anchor not replaced.
    Locked,
    /// The `pass` token was already used by this run (Table 5e).
    DuplicatePass,
    /// Invalid anchor construction (e.g. bad `pass` token).
    InvalidAnchor(AnchorFault),
    /// Invalid `intended` or `observed` record by Table 5d.
    Table5dInvalid(Table5dError),
    /// Stopped at an injected Table 5c stop point.
    Stopped(StopPoint),
    /// Anchor write failed, was partial, or was uncertain (stops before steps 2 and 3).
    AnchorWriteFailed(WriteDisposition),
    /// Intent append failed, was partial, or was uncertain without a complete line (stops before step 3).
    IntentAppendFailed(WriteDisposition),
    /// Observed append failed, was partial, or was uncertain (anchor stays, exit status 4).
    ObservedAppendFailed {
        disposition: WriteDisposition,
        settled: bool,
    },
    /// Host error creating `.retention.lock`.
    LockCreateFailed(FsErrorKind),
}

/// Detailed report produced by [`run_witnessed_pass`].
#[derive(Debug, Clone, PartialEq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "flat report of independent Table 5c held-state flags"
)]
pub(crate) struct WitnessedPassReport {
    /// Exact sequence of steps executed.
    pub(crate) steps: Vec<PassStep>,
    /// Final pass status.
    pub(crate) status: PassStatus,
    /// The version-1 anchor constructed for this pass, if valid.
    pub(crate) anchor: Option<RecoveryAnchor>,
    /// The `intended` record constructed at step 2, if reached.
    pub(crate) intended: Option<ReceiptRetention>,
    /// The `observed` record constructed at step 5, if reached.
    pub(crate) observed: Option<ReceiptRetention>,
    /// Whether `.retention.lock` remains on disk after the pass.
    pub(crate) anchor_left: bool,
    /// Whether a partial/undecodable anchor was left on disk (obstruction, invariant 2).
    pub(crate) anchor_obstructed: bool,
    /// Whether a complete `intended` record is held after the pass.
    pub(crate) intent_held: bool,
    /// Whether step 3 (transition) ran.
    pub(crate) transition_ran: bool,
    /// Whether a complete `observed` record is held after the pass (settled).
    pub(crate) settled: bool,
    /// Path of `.retention.lock` when step 6 could not remove it.
    pub(crate) lock_left: Option<String>,
    /// Exit status implied by Table 5c / §5.4 (`Some(4)` on write/append failures).
    pub(crate) exit_status: Option<u8>,
    /// Number of directory listings performed during step 4 (at most 1 per Table 5b).
    pub(crate) step4_listings: usize,
}

/// Validation errors for `parley-vous.receipt.retention` records (RFC 0001 Table 5d).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Table5dError {
    /// An `intended` record is missing a required member (`pass`, `policy`, `custody`, or `persisted`).
    IntendedMissingRequired(&'static str),
    /// An `intended` record carries a member forbidden for its phase.
    IntendedHasForbiddenMember(&'static str),
    /// An `intended` record must carry exactly one of `subjects` or `subject_count`.
    IntendedSubjectsXorCount,
    /// An `intended` record carries an empty `subjects` array (`minItems: 1`).
    EmptySubjects,
    /// An `observed` record carries an empty `outcomes` array (`minItems: 1`).
    EmptyOutcomes,
    /// Duplicate `slot` inside `intended.subjects`.
    DuplicateSlot,
    /// A `receipt` subject is missing `run` or `tool`, or a `segment` subject is missing `unit`.
    SubjectMissingKindMember(&'static str),
    /// `custody` does not agree with a subject's `kind` (`history` <-> `segment`, receipt custodies <-> `receipt`).
    CustodyKindMismatch,
    /// An `observed` record is missing a required member (`of`, `outcomes`, or outcome counts).
    ObservedMissingRequired(&'static str),
    /// An `observed` record carries a member forbidden for its phase.
    ObservedHasForbiddenMember(&'static str),
    /// An `observed` record settling a naming intent must carry `outcomes` and no counts;
    /// settling a counts-only intent must carry the three counts and no `outcomes`.
    ObservedShapeMismatch,
    /// Counts-only `observed` counts do not sum to the intent's `subject_count`.
    ObservedCountSumMismatch,
    /// Naming `observed` outcomes do not match the intent's slots 1:1.
    ObservedSlotMismatch,
    /// A subject outcome's `parts` do not match Table 5b for its subject kind.
    ObservedPartsMismatch,
    /// A subject outcome's `outcome` does not match the derivation rule of Table 5b-i.
    ObservedDerivedOutcomeMismatch,
}

/// Validates a `ReceiptRetention` record against RFC 0001 Table 5d.
///
/// When `record.phase` is `Observed` and `prior_intent` is supplied, also checks slot parity,
/// part completeness (Table 5b), derived outcome consistency (Table 5b-i), and count sums.
pub(crate) fn validate_table5d(
    record: &ReceiptRetention,
    prior_intent: Option<&ReceiptRetention>,
) -> Result<(), Table5dError> {
    match record.phase {
        ReceiptRetentionPhase::Intended => validate_intended(record),
        ReceiptRetentionPhase::Observed => validate_observed(record, prior_intent),
    }
}

fn validate_intended(record: &ReceiptRetention) -> Result<(), Table5dError> {
    if record.pass.is_none() {
        return Err(Table5dError::IntendedMissingRequired("pass"));
    }
    if record.policy.is_none() {
        return Err(Table5dError::IntendedMissingRequired("policy"));
    }
    let Some(custody) = record.custody.as_deref() else {
        return Err(Table5dError::IntendedMissingRequired("custody"));
    };
    if record.persisted.is_none() {
        return Err(Table5dError::IntendedMissingRequired("persisted"));
    }
    if record.of.is_some() {
        return Err(Table5dError::IntendedHasForbiddenMember("of"));
    }
    if record.outcomes.is_some() {
        return Err(Table5dError::IntendedHasForbiddenMember("outcomes"));
    }
    if record.absent_count.is_some() {
        return Err(Table5dError::IntendedHasForbiddenMember("absent_count"));
    }
    if record.present_count.is_some() {
        return Err(Table5dError::IntendedHasForbiddenMember("present_count"));
    }
    if record.unknown_count.is_some() {
        return Err(Table5dError::IntendedHasForbiddenMember("unknown_count"));
    }
    match (&record.subjects, record.subject_count) {
        (Some(subjects), None) => {
            if subjects.is_empty() {
                return Err(Table5dError::EmptySubjects);
            }
            let mut seen_slots = BTreeSet::new();
            for subject in subjects {
                if !seen_slots.insert(subject.slot.as_str()) {
                    return Err(Table5dError::DuplicateSlot);
                }
                validate_subject_for_custody(custody, subject)?;
            }
            Ok(())
        }
        (None, Some(_)) => Ok(()),
        _ => Err(Table5dError::IntendedSubjectsXorCount),
    }
}

fn validate_subject_for_custody(
    custody: &str,
    subject: &RetentionSubject,
) -> Result<(), Table5dError> {
    match subject.kind.as_str() {
        "receipt" => {
            if subject.run.is_none() {
                return Err(Table5dError::SubjectMissingKindMember("run"));
            }
            if subject.tool.is_none() {
                return Err(Table5dError::SubjectMissingKindMember("tool"));
            }
            if custody == "history" {
                return Err(Table5dError::CustodyKindMismatch);
            }
            Ok(())
        }
        "segment" => {
            if subject.unit.is_none() {
                return Err(Table5dError::SubjectMissingKindMember("unit"));
            }
            if matches!(custody, "repository-receipts" | "state-receipts") {
                return Err(Table5dError::CustodyKindMismatch);
            }
            Ok(())
        }
        // Reserved-open: unknown subject kinds stay valid per Table 5d.
        _ => Ok(()),
    }
}

fn validate_observed(
    record: &ReceiptRetention,
    prior_intent: Option<&ReceiptRetention>,
) -> Result<(), Table5dError> {
    if record.of.is_none() {
        return Err(Table5dError::ObservedMissingRequired("of"));
    }
    if record.pass.is_some() {
        return Err(Table5dError::ObservedHasForbiddenMember("pass"));
    }
    if record.policy.is_some() {
        return Err(Table5dError::ObservedHasForbiddenMember("policy"));
    }
    if record.custody.is_some() {
        return Err(Table5dError::ObservedHasForbiddenMember("custody"));
    }
    if record.subjects.is_some() {
        return Err(Table5dError::ObservedHasForbiddenMember("subjects"));
    }
    if record.subject_count.is_some() {
        return Err(Table5dError::ObservedHasForbiddenMember("subject_count"));
    }
    if record.persisted.is_some() {
        return Err(Table5dError::ObservedHasForbiddenMember("persisted"));
    }
    let has_counts = record.absent_count.is_some()
        || record.present_count.is_some()
        || record.unknown_count.is_some();
    match (&record.outcomes, has_counts) {
        (Some(outcomes), false) => {
            if outcomes.is_empty() {
                return Err(Table5dError::EmptyOutcomes);
            }
            for outcome in outcomes {
                if derive_subject_outcome(&outcome.parts) != outcome.outcome {
                    return Err(Table5dError::ObservedDerivedOutcomeMismatch);
                }
            }
            if let Some(intent) = prior_intent {
                let Some(subjects) = intent.subjects.as_ref() else {
                    return Err(Table5dError::ObservedShapeMismatch);
                };
                if outcomes.len() != subjects.len() {
                    return Err(Table5dError::ObservedSlotMismatch);
                }
                for subject in subjects {
                    let Some(found) = outcomes.iter().find(|o| o.slot == subject.slot) else {
                        return Err(Table5dError::ObservedSlotMismatch);
                    };
                    if !parts_match_subject_kind(&subject.kind, &found.parts) {
                        return Err(Table5dError::ObservedPartsMismatch);
                    }
                }
            }
            Ok(())
        }
        (None, true) => {
            let (Some(absent), Some(present), Some(unknown)) = (
                record.absent_count,
                record.present_count,
                record.unknown_count,
            ) else {
                return Err(Table5dError::ObservedMissingRequired("outcome_counts"));
            };
            if let Some(intent) = prior_intent {
                let Some(expected_total) = intent.subject_count else {
                    return Err(Table5dError::ObservedShapeMismatch);
                };
                let sum = absent
                    .checked_add(present)
                    .and_then(|s| s.checked_add(unknown));
                if sum != Some(expected_total) {
                    return Err(Table5dError::ObservedCountSumMismatch);
                }
            }
            Ok(())
        }
        _ => Err(Table5dError::ObservedShapeMismatch),
    }
}

fn parts_match_subject_kind(kind: &str, parts: &[RetentionPartOutcome]) -> bool {
    match kind {
        "receipt" => {
            parts.len() == 2
                && parts.iter().any(|p| p.part == "receipt")
                && parts.iter().any(|p| p.part == "sidecars")
        }
        "segment" => parts.len() == 1 && parts.iter().any(|p| p.part == "segment"),
        _ => !parts.is_empty(),
    }
}

/// Derives a subject's outcome from its parts per Table 5b-i (never chosen):
/// - `observed_present` when any part is `observed_present`
/// - `observed_absent` when every part is `observed_absent`
/// - `unknown` otherwise
pub(crate) fn derive_subject_outcome(parts: &[RetentionPartOutcome]) -> RetentionOutcomeOutcome {
    if parts
        .iter()
        .any(|p| p.outcome == RetentionPartOutcomeOutcome::ObservedPresent)
    {
        RetentionOutcomeOutcome::ObservedPresent
    } else if !parts.is_empty()
        && parts
            .iter()
            .all(|p| p.outcome == RetentionPartOutcomeOutcome::ObservedAbsent)
    {
        RetentionOutcomeOutcome::ObservedAbsent
    } else {
        RetentionOutcomeOutcome::Unknown
    }
}

/// Returns `true` when `records` holds an `observed` retention record whose `of` resolves to a
/// held `intended` record with a matching receipt subject and receipt custody, and whose `receipt`
/// part for `slot` is `observed_absent` (RFC 0001 C8, Table 5d, OG-10).
pub(crate) fn is_not_retained(slot: &str, records: &[ReceiptRetention]) -> bool {
    records.iter().any(|record| {
        if record.phase != ReceiptRetentionPhase::Observed {
            return false;
        }
        let Some(of) = record.of.as_ref() else {
            return false;
        };
        let Some(intent) = records.iter().find(|candidate| {
            candidate.phase == ReceiptRetentionPhase::Intended
                && candidate.run == of.run
                && candidate.seq == of.seq
        }) else {
            return false;
        };
        let Some(custody) = intent.custody.as_deref() else {
            return false;
        };
        if !matches!(custody, "repository-receipts" | "state-receipts") {
            return false;
        }
        let Some(subjects) = intent.subjects.as_ref() else {
            return false;
        };
        if !subjects.iter().any(|subject| {
            subject.slot == slot
                && subject.kind == "receipt"
                && validate_subject_for_custody(custody, subject).is_ok()
        }) {
            return false;
        }
        if validate_table5d(intent, None).is_err()
            || validate_table5d(record, Some(intent)).is_err()
        {
            return false;
        }
        record.outcomes.as_ref().is_some_and(|outcomes| {
            outcomes.iter().any(|outcome| {
                outcome.slot == slot
                    && outcome.parts.iter().any(|part| {
                        part.part == "receipt"
                            && part.outcome == RetentionPartOutcomeOutcome::ObservedAbsent
                    })
            })
        })
    })
}

/// Looks up all `subjects` in `dir` with **exactly one** directory listing (Table 5b, OG-62).
///
/// Returns `(outcomes, listing_count)`. On a listing failure, every part is `unknown`
/// (Table 5b-i row 1).
pub(crate) fn lookup_subjects<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    subjects: &[RetentionSubject],
) -> (Vec<RetentionOutcome>, usize) {
    let listing = fs.list_dir_in(dir, "");
    let listing_count = 1;
    let Ok(entries) = listing else {
        let outcomes = subjects.iter().map(unknown_outcome_for_subject).collect();
        return (outcomes, listing_count);
    };
    let outcomes = subjects
        .iter()
        .map(|subject| lookup_subject_from_listing(fs, dir, &entries, subject))
        .collect();
    (outcomes, listing_count)
}

fn unknown_outcome_for_subject(subject: &RetentionSubject) -> RetentionOutcome {
    let parts = match subject.kind.as_str() {
        "receipt" => vec![
            RetentionPartOutcome {
                part: String::from("receipt"),
                outcome: RetentionPartOutcomeOutcome::Unknown,
                extra: Map::default(),
            },
            RetentionPartOutcome {
                part: String::from("sidecars"),
                outcome: RetentionPartOutcomeOutcome::Unknown,
                extra: Map::default(),
            },
        ],
        "segment" => vec![RetentionPartOutcome {
            part: String::from("segment"),
            outcome: RetentionPartOutcomeOutcome::Unknown,
            extra: Map::default(),
        }],
        _ => vec![RetentionPartOutcome {
            part: subject.kind.clone(),
            outcome: RetentionPartOutcomeOutcome::Unknown,
            extra: Map::default(),
        }],
    };
    let outcome = derive_subject_outcome(&parts);
    RetentionOutcome {
        slot: subject.slot.clone(),
        outcome,
        parts,
        extra: Map::default(),
    }
}

fn lookup_subject_from_listing<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    entries: &[String],
    subject: &RetentionSubject,
) -> RetentionOutcome {
    let parts = match subject.kind.as_str() {
        "receipt" => {
            let stem = subject.run.as_deref().unwrap_or("");
            let receipt_names: Vec<&str> = entries
                .iter()
                .map(String::as_str)
                .filter(|name| is_receipt_part_name(name, stem))
                .collect();
            let sidecar_names: Vec<&str> = entries
                .iter()
                .map(String::as_str)
                .filter(|name| is_sidecar_part_name(name, stem))
                .collect();
            vec![
                RetentionPartOutcome {
                    part: String::from("receipt"),
                    outcome: evaluate_part(fs, dir, &receipt_names, subject.id.as_ref()),
                    extra: Map::default(),
                },
                RetentionPartOutcome {
                    part: String::from("sidecars"),
                    outcome: evaluate_part(fs, dir, &sidecar_names, None),
                    extra: Map::default(),
                },
            ]
        }
        "segment" => {
            let unit = subject.unit.as_deref().unwrap_or("");
            let segment_names: Vec<&str> = entries
                .iter()
                .map(String::as_str)
                .filter(|name| is_segment_part_name(name, unit))
                .collect();
            vec![RetentionPartOutcome {
                part: String::from("segment"),
                outcome: evaluate_part(fs, dir, &segment_names, subject.id.as_ref()),
                extra: Map::default(),
            }]
        }
        _ => vec![RetentionPartOutcome {
            part: subject.kind.clone(),
            outcome: RetentionPartOutcomeOutcome::Unknown,
            extra: Map::default(),
        }],
    };
    let outcome = derive_subject_outcome(&parts);
    RetentionOutcome {
        slot: subject.slot.clone(),
        outcome,
        parts,
        extra: Map::default(),
    }
}

fn is_receipt_part_name(name: &str, stem: &str) -> bool {
    if name.strip_suffix(".jsonl") == Some(stem) {
        return true;
    }
    delete::quarantined_receipt_stem(name) == Some(stem)
}

fn is_sidecar_part_name(name: &str, stem: &str) -> bool {
    if name == stem {
        return true;
    }
    delete::quarantined_stem(name) == Some(stem) && delete::quarantined_receipt_stem(name).is_none()
}

fn is_segment_part_name(name: &str, unit: &str) -> bool {
    if name == unit {
        return true;
    }
    let Some(rest) = name.strip_prefix(HISTORY_QUARANTINE_PREFIX) else {
        return false;
    };
    let Some(token) = rest.get(..TOKEN_DIGITS) else {
        return false;
    };
    if !token.bytes().all(|b| HEX_DIGITS.contains(&b)) {
        return false;
    }
    let Some(after_token) = rest.get(TOKEN_DIGITS..).and_then(|s| s.strip_prefix('-')) else {
        return false;
    };
    after_token.strip_suffix(HISTORY_QUARANTINE_SUFFIX) == Some(unit)
}

/// Evaluates one part per Table 5b-i in strict precedence order.
fn evaluate_part<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    names: &[&str],
    commitment: Option<&Commitment>,
) -> RetentionPartOutcomeOutcome {
    // Row 2a: a commitment the program cannot check yields unknown whether or not anything is found.
    if let Some(id) = commitment
        && !is_supported_commitment(id)
    {
        return RetentionPartOutcomeOutcome::Unknown;
    }
    // Row 3: nothing under any of the part's names.
    if names.is_empty() {
        return RetentionPartOutcomeOutcome::ObservedAbsent;
    }
    let mut saw_match = false;
    for name in names {
        if let Some(id) = commitment {
            match read_all_in(fs, dir, name) {
                Ok(bytes) => {
                    let digest = commitment_sha256_hex(&id.over, &bytes);
                    if digest != id.hex {
                        // Row 2b: one differing copy decides, whatever the other copies are.
                        return RetentionPartOutcomeOutcome::Unknown;
                    }
                    saw_match = true;
                }
                // Row 1: read needed to compare failed (including NotFound after listing).
                Err(_) => return RetentionPartOutcomeOutcome::Unknown,
            }
        } else {
            // Row 4: any file or directory under a part name with no commitment is observed_present.
            match fs.metadata_in(dir, name) {
                Ok(_) => saw_match = true,
                Err(e) if e.kind() == FsErrorKind::NotFound => {}
                Err(_) => return RetentionPartOutcomeOutcome::Unknown,
            }
        }
    }
    if saw_match {
        RetentionPartOutcomeOutcome::ObservedPresent
    } else {
        RetentionPartOutcomeOutcome::ObservedAbsent
    }
}

fn is_supported_commitment(id: &Commitment) -> bool {
    id.alg == "sha256" && matches!(id.over.as_str(), "receipt-bytes/1" | "artifact-bytes/1")
}

/// Computes `lowercase_hex(SHA-256(ASCII("parley-vous:" + over) || 0x00 || bytes))` per spec §2.1 / Table 7.
fn commitment_sha256_hex(over: &str, bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"parley-vous:");
    hasher.update(over.as_bytes());
    hasher.update([0u8]);
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        let hi = usize::from(byte >> 4);
        let lo = usize::from(byte & 0x0f);
        if let (Some(&h), Some(&l)) = (HEX_DIGITS.get(hi), HEX_DIGITS.get(lo)) {
            hex.push(char::from(h));
            hex.push(char::from(l));
        }
    }
    hex
}

fn read_all_in<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    name: &str,
) -> Result<Vec<u8>, crate::port::FsError> {
    fs.read_in(dir, name)
}

/// Parameters for one invocation of [`run_witnessed_pass`].
pub(crate) struct WitnessedPassInput<'a> {
    /// Acting run identifier.
    pub(crate) run: RunId,
    /// Receipt custody of the acting run's receipt.
    pub(crate) custody: ReceiptCustody,
    /// Custody directory absolute path (used for `lock_left` reporting).
    pub(crate) dir_path: &'a str,
    /// Unique pass token within the run (Table 5e).
    pub(crate) pass_token: &'a str,
    /// Retention policy recorded on `intended`.
    pub(crate) policy: RetentionPolicy,
    /// Subjects named by `intended`.
    pub(crate) subjects: Vec<RetentionSubject>,
    /// Timestamp in POSIX millis for emitted records.
    pub(crate) t: i64,
    /// Sequence number allocated to the `intended` record.
    pub(crate) intended_seq: i64,
    /// Sequence number allocated to the `observed` record.
    pub(crate) observed_seq: i64,
    /// Optional fault injection plan (Table 5c / OG-64).
    pub(crate) faults: FaultPlan,
}

/// Executes one witnessed retention pass over `dir` in the six steps of RFC 0001 contracts A2.
///
/// `used_passes` tracks pass tokens already used by this run (Table 5e).
/// `transition` performs step 3 only after step 2 completes.
#[allow(
    clippy::too_many_lines,
    reason = "linear six-step retention pass matching RFC 0001 A2"
)]
pub(crate) fn run_witnessed_pass<F, T, AI, AO>(
    fs: &mut F,
    dir: DirHandle,
    used_passes: &mut BTreeSet<String>,
    input: WitnessedPassInput<'_>,
    mut transition: T,
    mut append_intent: AI,
    mut append_observed: AO,
) -> WitnessedPassReport
where
    F: Filesystem,
    T: FnMut(&mut F, DirHandle),
    AI: FnMut(&ReceiptRetention) -> WriteDisposition,
    AO: FnMut(&ReceiptRetention) -> WriteDisposition,
{
    let mut report = WitnessedPassReport {
        steps: Vec::new(),
        status: PassStatus::Completed,
        anchor: None,
        intended: None,
        observed: None,
        anchor_left: false,
        anchor_obstructed: false,
        intent_held: false,
        transition_ran: false,
        settled: false,
        lock_left: None,
        exit_status: None,
        step4_listings: 0,
    };

    // Table 5e: pass token must be unique within the run.
    if used_passes.contains(input.pass_token) {
        report.status = PassStatus::DuplicatePass;
        return report;
    }

    // Schema minItems: 1 for `subjects` / `outcomes`; refuse before creating the anchor.
    if input.subjects.is_empty() {
        report.status = PassStatus::Table5dInvalid(Table5dError::EmptySubjects);
        return report;
    }

    let anchor = match RecoveryAnchor::new(input.run.clone(), input.custody, input.pass_token) {
        Ok(anchor) => anchor,
        Err(fault) => {
            report.status = PassStatus::InvalidAnchor(fault);
            return report;
        }
    };
    report.anchor = Some(anchor.clone());

    // Step 1: Exclusive create of .retention.lock with the version-1 anchor (invariant 1).
    if input.faults.stop_at == Some(StopPoint::BeforeAnchorComplete) {
        report.status = PassStatus::Stopped(StopPoint::BeforeAnchorComplete);
        report.exit_status = Some(4);
        return report;
    }
    let anchor_bytes = anchor.encode();
    let anchor_disp = input
        .faults
        .anchor_write
        .unwrap_or(WriteDisposition::Succeeded);
    match anchor_disp {
        WriteDisposition::Succeeded => {
            match fs.create_new_in(dir, LOCK_NAME, &anchor_bytes, Access::OwnerOnly) {
                Ok(()) => {
                    report.steps.push(PassStep::AnchorCreated);
                    report.anchor_left = true;
                }
                Err(e) if e.kind() == FsErrorKind::AlreadyExists => {
                    report.status = PassStatus::Locked;
                    report.anchor_left = true;
                    return report;
                }
                Err(e) => {
                    report.status = PassStatus::LockCreateFailed(e.kind());
                    report.exit_status = Some(4);
                    return report;
                }
            }
        }
        WriteDisposition::Partial => {
            let half = anchor_bytes.len() / 2;
            let partial = anchor_bytes.get(..half).unwrap_or(&anchor_bytes);
            if fs
                .create_new_in(dir, LOCK_NAME, partial, Access::OwnerOnly)
                .is_ok()
            {
                report.anchor_left = true;
                report.anchor_obstructed = true;
            }
            report.status = PassStatus::AnchorWriteFailed(WriteDisposition::Partial);
            report.exit_status = Some(4);
            return report;
        }
        WriteDisposition::FailedBeforeBytes | WriteDisposition::UncertainWithoutLine => {
            report.status = PassStatus::AnchorWriteFailed(anchor_disp);
            report.exit_status = Some(4);
            return report;
        }
        WriteDisposition::UncertainWithCompleteLine => {
            if fs
                .create_new_in(dir, LOCK_NAME, &anchor_bytes, Access::OwnerOnly)
                .is_ok()
            {
                report.anchor_left = true;
            }
            report.status =
                PassStatus::AnchorWriteFailed(WriteDisposition::UncertainWithCompleteLine);
            report.exit_status = Some(4);
            return report;
        }
    }

    // Reserve pass token once anchor is created.
    used_passes.insert(String::from(input.pass_token));

    if input.faults.stop_at == Some(StopPoint::AfterAnchorBeforeIntended) {
        report.status = PassStatus::Stopped(StopPoint::AfterAnchorBeforeIntended);
        report.exit_status = Some(4);
        return report;
    }

    // Step 2: Build, validate (Table 5d), and append the `intended` record.
    let intended = ReceiptRetention {
        event: String::from("receipt.retention"),
        t: input.t,
        seq: input.intended_seq,
        run: String::from(input.run.as_str()),
        phase: ReceiptRetentionPhase::Intended,
        pass: Some(String::from(input.pass_token)),
        policy: Some(input.policy),
        custody: Some(String::from(input.custody.token())),
        subjects: Some(input.subjects.clone()),
        subject_count: None,
        persisted: Some(String::from(PERSISTED_WRITTEN)),
        of: None,
        outcomes: None,
        absent_count: None,
        present_count: None,
        unknown_count: None,
        schema: SchemaRef {
            id: String::from(ReceiptRetention::SCHEMA_ID),
            version: String::from(ReceiptRetention::SCHEMA_VERSION),
        },
        producer: crate::write::placeholder_producer(),
        extra: Map::default(),
    };
    if let Err(err) = validate_table5d(&intended, None) {
        report.status = PassStatus::Table5dInvalid(err);
        report.exit_status = Some(4);
        return report;
    }
    let intent_disp = input
        .faults
        .intent_append
        .unwrap_or_else(|| append_intent(&intended));
    if input.faults.intent_append.is_some() {
        let _ = append_intent(&intended);
    }
    match intent_disp {
        WriteDisposition::Succeeded => {
            report.steps.push(PassStep::IntendedAppended);
            report.intended = Some(intended.clone());
            report.intent_held = true;
        }
        WriteDisposition::UncertainWithCompleteLine => {
            // Table 5c: complete line that landed counts; report write failure (exit status 4)
            // and stop before step 3 (no change made on uncertain append).
            report.intended = Some(intended);
            report.intent_held = true;
            report.status = PassStatus::IntentAppendFailed(intent_disp);
            report.exit_status = Some(4);
            return report;
        }
        WriteDisposition::FailedBeforeBytes
        | WriteDisposition::Partial
        | WriteDisposition::UncertainWithoutLine => {
            report.status = PassStatus::IntentAppendFailed(intent_disp);
            report.exit_status = Some(4);
            return report;
        }
    }

    if input.faults.stop_at == Some(StopPoint::AfterIntendedBeforeTransition) {
        report.status = PassStatus::Stopped(StopPoint::AfterIntendedBeforeTransition);
        return report;
    }

    // Step 3: Make the transition.
    transition(fs, dir);
    report.steps.push(PassStep::TransitionMade);
    report.transition_ran = true;

    if input.faults.stop_at == Some(StopPoint::AfterTransitionBeforeLook) {
        report.status = PassStatus::Stopped(StopPoint::AfterTransitionBeforeLook);
        return report;
    }

    // Step 4: Look by Table 5b and Table 5b-i using a single directory listing.
    let (outcomes, listing_count) = lookup_subjects(fs, dir, &input.subjects);
    report.step4_listings = listing_count;
    report.steps.push(PassStep::LookedByPart);

    if input.faults.stop_at == Some(StopPoint::AfterLookBeforeObserved) {
        report.status = PassStatus::Stopped(StopPoint::AfterLookBeforeObserved);
        report.exit_status = Some(4);
        return report;
    }

    // Step 5: Build, validate (Table 5d), and append `observed` BEFORE removing the anchor.
    let observed = ReceiptRetention {
        event: String::from("receipt.retention"),
        t: input.t,
        seq: input.observed_seq,
        run: String::from(input.run.as_str()),
        phase: ReceiptRetentionPhase::Observed,
        pass: None,
        policy: None,
        custody: None,
        subjects: None,
        subject_count: None,
        persisted: None,
        of: Some(RecordId {
            run: String::from(input.run.as_str()),
            seq: input.intended_seq,
            extra: Map::default(),
        }),
        outcomes: Some(outcomes),
        absent_count: None,
        present_count: None,
        unknown_count: None,
        schema: SchemaRef {
            id: String::from(ReceiptRetention::SCHEMA_ID),
            version: String::from(ReceiptRetention::SCHEMA_VERSION),
        },
        producer: crate::write::placeholder_producer(),
        extra: Map::default(),
    };
    if let Err(err) = validate_table5d(&observed, Some(&intended)) {
        report.status = PassStatus::Table5dInvalid(err);
        report.exit_status = Some(4);
        return report;
    }
    let observed_disp = input
        .faults
        .observed_append
        .unwrap_or_else(|| append_observed(&observed));
    if input.faults.observed_append.is_some() {
        let _ = append_observed(&observed);
    }
    match observed_disp {
        WriteDisposition::Succeeded => {
            report.steps.push(PassStep::ObservedAppended);
            report.observed = Some(observed);
            report.settled = true;
        }
        WriteDisposition::UncertainWithCompleteLine => {
            // Table 5c: failed/uncertain append at step 5 leaves anchor and closes with 4;
            // a complete held observed line settles custody.
            report.observed = Some(observed);
            report.settled = true;
            report.status = PassStatus::ObservedAppendFailed {
                disposition: observed_disp,
                settled: true,
            };
            report.exit_status = Some(4);
            return report;
        }
        WriteDisposition::FailedBeforeBytes
        | WriteDisposition::Partial
        | WriteDisposition::UncertainWithoutLine => {
            report.status = PassStatus::ObservedAppendFailed {
                disposition: observed_disp,
                settled: false,
            };
            report.exit_status = Some(4);
            return report;
        }
    }

    if input.faults.stop_at == Some(StopPoint::AfterObservedBeforeAnchorRemoval) {
        report.status = PassStatus::Stopped(StopPoint::AfterObservedBeforeAnchorRemoval);
        report.exit_status = Some(0);
        return report;
    }

    // Step 6: Release the lock by removing the anchor; failure leaves and reports it.
    if input.faults.fail_anchor_remove {
        report.lock_left = Some(format!("{}/{LOCK_NAME}", input.dir_path));
        report.anchor_left = true;
        report.status = PassStatus::Completed;
        report.exit_status = Some(0);
        return report;
    }
    match fs.remove_in(dir, LOCK_NAME) {
        Ok(()) => {
            report.steps.push(PassStep::AnchorRemoved);
            report.anchor_left = false;
        }
        Err(e) if e.kind() == FsErrorKind::NotFound => {
            report.steps.push(PassStep::AnchorRemoved);
            report.anchor_left = false;
        }
        Err(_) => {
            report.lock_left = Some(format!("{}/{LOCK_NAME}", input.dir_path));
            report.anchor_left = true;
        }
    }
    report.status = PassStatus::Completed;
    report.exit_status = Some(0);
    report
}

#[cfg(test)]
mod tests;
