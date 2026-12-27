//! History-segment witnessed retention and cross-custody invariants (RFC 0001 C4, C8, Tables 5b,
//! 5b-i, 5c, 5d, 5e; invariants 2, 7, and 10; OG-48 and OG-56 history half;
//! flyingrobots/parley-vous#578).
//!
//! # Cross-custody discovery decision (invariant 10 bound)
//!
//! How does a pass in one custody learn of an anchor in another without scanning receipts or
//! history?
//!
//! Each pass is given the explicit set of managed custody directories (`repository-receipts`,
//! `state-receipts`, `history`). Before any destructive change — and again immediately before
//! deleting a receipt — the pass calls `list_dir_in` **once** per custody directory solely to
//! locate anchor files (`.retention.lock` and abandoned anchors). It decodes each anchor found
//! and opens **only** the single receipt file that each decoded anchor explicitly names
//! (`receipt.custody` + `receipt.file`).
//!
//! - It opens no unanchored receipt.
//! - It scans no history segment contents.
//! - An unreadable, undecodable, or unknown-version anchor in any custody is an obstruction
//!   (invariant 2) that stops destructive change in **every** managed custody, because it could
//!   name an unknown receipt.
//! - A readable anchor in one custody whose named receipt in another custody is missing,
//!   unreadable, or malformed is an obstruction (invariant 2) that stops destructive change in
//!   **every** managed custody.
//! - A readable anchor in one custody naming a readable receipt in another protects that receipt
//!   under invariant 7.
//!
//! Production destructive execution remains gated on
//! [`DESTRUCTIVE_MANAGED_RETENTION_ELIGIBLE`] until T11f establishes eligibility per custody, with
//! no fallback to the legacy destructive path.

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
use alloc::vec::Vec;

use serde_json::Map;

use super::LOCK_NAME;
use super::anchor::{AnchorFault, DecodedAnchor, ReceiptCustody, RecoveryAnchor, decode_anchor};
use super::witnessed::{
    DESTRUCTIVE_MANAGED_RETENTION_ELIGIBLE, FaultPlan, PERSISTED_WRITTEN, PassStep, StopPoint,
    Table5dError, WriteDisposition, lookup_subjects, validate_table5d,
};
use crate::messages::{
    ReceiptRetention, ReceiptRetentionPhase, RecordId, RetentionPolicy, RetentionSubject,
    SchemaRef, from_line,
};
use crate::port::{Access, DirHandle, Filesystem, FsErrorKind};
use crate::write::RunId;

/// Prefix for abandoned anchors moved aside by operator procedure (invariant 3).
const ABANDONED_ANCHOR_PREFIX: &str = ".retention.lock.";

/// Exclusive barrier lock coordinating anchor creation and receipt deletion across managed
/// custodies (invariant 7). Acquired in canonical [`ManagedCustody`] order and released in
/// reverse order; deliberately distinct from `.retention.lock` and `.retention.lock.*` so
/// [`is_anchor_name`] never treats it as a recovery anchor.
pub(crate) const CROSS_CUSTODY_LOCK_NAME: &str = ".retention.cross-custody.lock";

/// The three managed custodies participating in cross-custody invariants 2, 7, and 10.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum ManagedCustody {
    /// Repository-local receipts (`repository-receipts`).
    RepositoryReceipts,
    /// State-location receipts (`state-receipts`).
    StateReceipts,
    /// Shared history segments (`history`).
    History,
}

impl ManagedCustody {
    /// Returns the Table 5d custody token.
    pub(crate) const fn token(self) -> &'static str {
        match self {
            Self::RepositoryReceipts => "repository-receipts",
            Self::StateReceipts => "state-receipts",
            Self::History => "history",
        }
    }

    /// Converts a [`ReceiptCustody`] into its corresponding [`ManagedCustody`].
    pub(crate) const fn from_receipt_custody(custody: ReceiptCustody) -> Self {
        match custody {
            ReceiptCustody::Repository => Self::RepositoryReceipts,
            ReceiptCustody::State => Self::StateReceipts,
        }
    }
}

/// An open handle to one managed custody directory.
#[derive(Debug, Clone)]
pub(crate) struct CustodyDir {
    /// Which managed custody this directory holds.
    pub(crate) custody: ManagedCustody,
    /// Held directory handle.
    pub(crate) dir: DirHandle,
    /// Absolute directory path (for reporting `lock_left`).
    pub(crate) path: String,
}

/// A receipt uniquely identified by its custody and file name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct ReceiptRef {
    /// Custody containing the receipt.
    pub(crate) custody: ManagedCustody,
    /// File name beneath the custody directory (`<run>.jsonl`).
    pub(crate) file: String,
}

/// A cross-custody obstruction stopping destructive change in every custody (invariant 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CrossCustodyObstruction {
    /// An anchor could not be read, decoded, or validated, or has an unknown version.
    UnreadableAnchor {
        /// Custody holding the anchor.
        anchor_custody: ManagedCustody,
        /// Anchor file name.
        anchor_file: String,
        /// Typed reason the anchor could not be used.
        reason: AnchorObstructionReason,
    },
    /// A readable anchor names a receipt that is missing, unreadable, or malformed.
    UnreadableNamedReceipt {
        /// Custody holding the anchor.
        anchor_custody: ManagedCustody,
        /// Anchor file name.
        anchor_file: String,
        /// Custody of the receipt named by the anchor.
        receipt_custody: ManagedCustody,
        /// File name of the receipt named by the anchor.
        receipt_file: String,
        /// Typed reason the named receipt failed to validate as readable.
        reason: ReceiptObstructionReason,
    },
    /// A managed custody directory could not be listed to look for anchors.
    CustodyUnlistable {
        /// Custody whose directory listing failed.
        custody: ManagedCustody,
        /// Filesystem error kind.
        kind: FsErrorKind,
    },
    /// The cross-custody barrier lock could not be acquired in a managed custody.
    BarrierLockUnavailable {
        /// Custody whose barrier lock failed to acquire.
        custody: ManagedCustody,
        /// Filesystem error kind (e.g. `AlreadyExists` while another pass holds the barrier).
        kind: FsErrorKind,
    },
}

/// Why an anchor obstructed destructive retention.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AnchorObstructionReason {
    /// Host error reading the anchor file.
    ReadError(FsErrorKind),
    /// Anchor version is not known to this program.
    UnknownVersion(String),
    /// Anchor failed decoding or version-1 validation.
    Undecodable(AnchorFault),
    /// Legacy lock format has no custody token in history custody.
    LegacyLockInHistory,
}

/// Why a receipt named by a readable anchor obstructed destructive retention.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ReceiptObstructionReason {
    /// Host error reading the receipt file (including `NotFound`).
    ReadError(FsErrorKind),
    /// The receipt is not valid UTF-8, is empty, has a non-object or malformed JSON line, or has
    /// an uninterpretable `receipt.retention` record.
    Malformed,
    /// A `receipt.retention` record in the receipt failed Table 5d validation.
    InvalidRetentionRecord(Table5dError),
}

/// Result of a bounded cross-custody anchor check (invariants 2, 7, and 10).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct CrossCustodyCheck {
    /// Receipts protected by anchors present in any managed custody (invariant 7).
    pub(crate) protected_receipts: BTreeSet<ReceiptRef>,
    /// Obstructions discovered across any managed custody (invariant 2).
    pub(crate) obstructions: Vec<CrossCustodyObstruction>,
    /// Number of custody directory listings performed (at most one per custody).
    pub(crate) listings_performed: usize,
    /// Receipts actually opened during the check (strictly those named by decoded anchors).
    pub(crate) receipts_opened: Vec<ReceiptRef>,
    /// Whether any history segment file was opened or scanned (always `false` per invariant 10).
    pub(crate) history_scanned: bool,
}

impl CrossCustodyCheck {
    /// Returns `true` when destructive change is allowed across managed custodies.
    pub(crate) fn destructive_allowed(&self) -> bool {
        self.obstructions.is_empty()
    }

    /// Returns `true` when `(custody, file)` is protected by an anchor in any managed custody.
    pub(crate) fn is_receipt_protected(&self, custody: ManagedCustody, file: &str) -> bool {
        self.protected_receipts.contains(&ReceiptRef {
            custody,
            file: String::from(file),
        })
    }
}

/// Returns `true` when `name` is a held or abandoned anchor file (never a receipt or quarantine
/// entry).
pub(crate) fn is_anchor_name(name: &str) -> bool {
    name == LOCK_NAME || name.starts_with(ABANDONED_ANCHOR_PREFIX)
}

/// Custody handles passed to a history-segment retention pass.
#[derive(Debug, Clone, Copy)]
pub(crate) struct HistoryCustodies<'a> {
    /// The history custody directory receiving `.retention.lock`.
    pub(crate) history: &'a CustodyDir,
    /// All managed custody directories checked under invariants 2, 7, and 10.
    pub(crate) managed: &'a [CustodyDir],
}

/// Checks anchors across all `custodies` within the bound of invariant 10.
///
/// For each custody, lists the directory once, inspects only anchor files, and opens only the
/// receipts explicitly named by decoded anchors.
pub(crate) fn check_cross_custody<F: Filesystem>(
    fs: &F,
    custodies: &[CustodyDir],
) -> CrossCustodyCheck {
    let mut check = CrossCustodyCheck::default();
    let mut anchors_to_verify: Vec<(ManagedCustody, String, ReceiptRef)> = Vec::new();

    for custody_dir in custodies {
        let entries = match fs.list_dir_in(custody_dir.dir, "") {
            Ok(entries) => {
                check.listings_performed = check.listings_performed.saturating_add(1);
                entries
            }
            Err(e) => {
                check.listings_performed = check.listings_performed.saturating_add(1);
                check
                    .obstructions
                    .push(CrossCustodyObstruction::CustodyUnlistable {
                        custody: custody_dir.custody,
                        kind: e.kind(),
                    });
                continue;
            }
        };

        for name in entries.into_iter().filter(|n| is_anchor_name(n)) {
            inspect_anchor_file(fs, custody_dir, name, &mut check, &mut anchors_to_verify);
        }
    }

    for (anchor_custody, anchor_file, target) in anchors_to_verify {
        let Some(target_dir) = custodies.iter().find(|c| c.custody == target.custody) else {
            continue;
        };
        check.receipts_opened.push(target.clone());
        if let Err(reason) = verify_receipt_readable(fs, target_dir.dir, &target.file) {
            check
                .obstructions
                .push(CrossCustodyObstruction::UnreadableNamedReceipt {
                    anchor_custody,
                    anchor_file,
                    receipt_custody: target.custody,
                    receipt_file: target.file,
                    reason,
                });
        }
    }

    check
}

fn inspect_anchor_file<F: Filesystem>(
    fs: &F,
    custody_dir: &CustodyDir,
    name: String,
    check: &mut CrossCustodyCheck,
    anchors_to_verify: &mut Vec<(ManagedCustody, String, ReceiptRef)>,
) {
    let bytes = match fs.read_in(custody_dir.dir, &name) {
        Ok(bytes) => bytes,
        Err(e) => {
            check
                .obstructions
                .push(CrossCustodyObstruction::UnreadableAnchor {
                    anchor_custody: custody_dir.custody,
                    anchor_file: name,
                    reason: AnchorObstructionReason::ReadError(e.kind()),
                });
            return;
        }
    };

    match decode_anchor(&bytes) {
        DecodedAnchor::Anchor(anchor) => {
            let target = ReceiptRef {
                custody: ManagedCustody::from_receipt_custody(anchor.receipt_custody()),
                file: anchor.receipt_file(),
            };
            check.protected_receipts.insert(target.clone());
            anchors_to_verify.push((custody_dir.custody, name, target));
        }
        DecodedAnchor::Legacy(legacy) => {
            if custody_dir.custody == ManagedCustody::History {
                check
                    .obstructions
                    .push(CrossCustodyObstruction::UnreadableAnchor {
                        anchor_custody: custody_dir.custody,
                        anchor_file: name,
                        reason: AnchorObstructionReason::LegacyLockInHistory,
                    });
            } else {
                let target = ReceiptRef {
                    custody: custody_dir.custody,
                    file: legacy.receipt_file(),
                };
                check.protected_receipts.insert(target.clone());
                anchors_to_verify.push((custody_dir.custody, name, target));
            }
        }
        DecodedAnchor::UnknownVersion { version } => {
            check
                .obstructions
                .push(CrossCustodyObstruction::UnreadableAnchor {
                    anchor_custody: custody_dir.custody,
                    anchor_file: name,
                    reason: AnchorObstructionReason::UnknownVersion(version),
                });
        }
        DecodedAnchor::Undecodable(fault) => {
            check
                .obstructions
                .push(CrossCustodyObstruction::UnreadableAnchor {
                    anchor_custody: custody_dir.custody,
                    anchor_file: name,
                    reason: AnchorObstructionReason::Undecodable(fault),
                });
        }
    }
}

fn verify_receipt_readable<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    file: &str,
) -> Result<(), ReceiptObstructionReason> {
    let bytes = fs
        .read_in(dir, file)
        .map_err(|e| ReceiptObstructionReason::ReadError(e.kind()))?;
    let text = core::str::from_utf8(&bytes).map_err(|_| ReceiptObstructionReason::Malformed)?;
    let mut lines = text.lines();
    let Some(first_line) = lines.next() else {
        return Err(ReceiptObstructionReason::Malformed);
    };
    if first_line.is_empty() {
        return Err(ReceiptObstructionReason::Malformed);
    }
    let first_value = from_line::<serde_json::Value>(first_line)
        .map_err(|_| ReceiptObstructionReason::Malformed)?;
    validate_receipt_record(first_line, &first_value)?;
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let value = from_line::<serde_json::Value>(line)
            .map_err(|_| ReceiptObstructionReason::Malformed)?;
        validate_receipt_record(line, &value)?;
    }
    Ok(())
}

fn validate_receipt_record(
    line: &str,
    value: &serde_json::Value,
) -> Result<(), ReceiptObstructionReason> {
    let Some(obj) = value.as_object() else {
        return Err(ReceiptObstructionReason::Malformed);
    };
    if obj.get("event").and_then(serde_json::Value::as_str) != Some("receipt.retention") {
        return Ok(());
    }
    let record =
        from_line::<ReceiptRetention>(line).map_err(|_| ReceiptObstructionReason::Malformed)?;
    validate_table5d(&record, None).map_err(ReceiptObstructionReason::InvalidRetentionRecord)
}

/// Held cross-custody barrier locks acquired in canonical [`ManagedCustody`] order.
struct CrossCustodyBarrier {
    held: Vec<DirHandle>,
}

impl CrossCustodyBarrier {
    fn acquire<F: Filesystem>(
        fs: &mut F,
        custodies: &[CustodyDir],
    ) -> Result<Self, CrossCustodyObstruction> {
        let mut ordered: Vec<(ManagedCustody, DirHandle)> =
            custodies.iter().map(|c| (c.custody, c.dir)).collect();
        ordered.sort_by_key(|(custody, _)| *custody);
        ordered.dedup_by_key(|(custody, _)| *custody);

        let mut held = Vec::with_capacity(ordered.len());
        for (custody, dir) in ordered {
            match fs.create_new_in(dir, CROSS_CUSTODY_LOCK_NAME, b"", Access::OwnerOnly) {
                Ok(()) => held.push(dir),
                Err(e) => {
                    Self { held }.release(fs);
                    return Err(CrossCustodyObstruction::BarrierLockUnavailable {
                        custody,
                        kind: e.kind(),
                    });
                }
            }
        }
        Ok(Self { held })
    }

    fn release<F: Filesystem>(self, fs: &mut F) {
        for dir in self.held.into_iter().rev() {
            let _ = fs.remove_in(dir, CROSS_CUSTODY_LOCK_NAME);
        }
    }
}

/// Output channel for a retention record (RFC 0001 C4, B9, OG-48).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Channel {
    /// The acting run's own receipt.
    ActingReceipt,
    /// The shared history stream.
    SharedStream,
}

/// Form of a retention record (Table 5d, B9, OG-48).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RecordForm {
    /// Records exact subject identifiers (`subjects`).
    Naming,
    /// Records only aggregate counts (`subject_count`, outcome counts).
    CountsOnly,
}

/// Result of enforcing OG-48 on a writer channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ChannelDecision {
    /// Every subject may be disclosed on the target channel; record may be written.
    Allowed,
    /// At least one subject may not be disclosed on the target channel; no record (names or
    /// counts) may be written to this channel.
    Denied {
        /// Blocked channel.
        channel: Channel,
        /// Attempted record form.
        record_form: RecordForm,
        /// Labels of subjects that cannot be disclosed on `channel`.
        disallowed_subjects: Vec<String>,
    },
}

/// Enforces the OG-48 / B9 channel disclosure rule.
///
/// A retention record — **including counts-only records** — may be written to `channel` only when
/// every subject in `subjects` may itself be disclosed on `channel`.
pub(crate) fn check_channel_disclosure(
    channel: Channel,
    record_form: RecordForm,
    subjects: &[(&str, bool)],
) -> ChannelDecision {
    let disallowed_subjects: Vec<String> = subjects
        .iter()
        .filter(|(_, disclosable)| !*disclosable)
        .map(|(label, _)| String::from(*label))
        .collect();
    if disallowed_subjects.is_empty() {
        ChannelDecision::Allowed
    } else {
        ChannelDecision::Denied {
            channel,
            record_form,
            disallowed_subjects,
        }
    }
}

/// Terminal status of a history-segment retention pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum HistoryPassStatus {
    /// All six steps completed (step 6 may still report `lock_left`).
    Completed,
    /// Blocked by the T11f per-custody eligibility gate (no destructive call made).
    BlockedByEligibilityGate,
    /// Blocked by OG-48 channel disclosure rule (no lock, anchor, or transition made).
    BlockedByChannelDisclosure(ChannelDecision),
    /// Blocked by cross-custody obstruction (invariant 2).
    BlockedByObstruction(Vec<CrossCustodyObstruction>),
    /// Another pass holds `.retention.lock` in the history directory.
    Locked,
    /// The `pass` token was already used by this run.
    DuplicatePass,
    /// Anchor construction failed.
    InvalidAnchor(AnchorFault),
    /// Record failed Table 5d validation (e.g. `custody` != `"history"` or `kind` != `"segment"`).
    Table5dInvalid(Table5dError),
    /// Stopped at an injected Table 5c / OG-56 interruption point.
    Stopped(StopPoint),
    /// Anchor write failed, was partial, or was uncertain.
    AnchorWriteFailed(WriteDisposition),
    /// Intent append failed, was partial, or was uncertain.
    IntentAppendFailed(WriteDisposition),
    /// Observed append failed, was partial, or was uncertain.
    ObservedAppendFailed {
        /// Write outcome.
        disposition: WriteDisposition,
        /// Whether a complete `observed` record is held.
        settled: bool,
    },
    /// Host error creating `.retention.lock`.
    LockCreateFailed(FsErrorKind),
    /// History pass requires `history_dir.custody == ManagedCustody::History`.
    WrongCustody,
}

/// Report produced by [`run_history_pass`] and [`run_history_pass_production`].
#[derive(Debug, Clone, PartialEq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "flat report mirroring WitnessedPassReport held-state flags"
)]
pub(crate) struct HistoryPassReport {
    /// Steps executed in order.
    pub(crate) steps: Vec<PassStep>,
    /// Final status.
    pub(crate) status: HistoryPassStatus,
    /// Version-1 anchor placed in `.retention.lock` beneath the history directory.
    pub(crate) anchor: Option<RecoveryAnchor>,
    /// `intended` record with `custody: "history"` and `kind: "segment"`.
    pub(crate) intended: Option<ReceiptRetention>,
    /// `observed` record settling the intent.
    pub(crate) observed: Option<ReceiptRetention>,
    /// Whether `.retention.lock` remains in the history directory.
    pub(crate) anchor_left: bool,
    /// Whether a complete `intended` record is held.
    pub(crate) intent_held: bool,
    /// Whether step 3 transition ran.
    pub(crate) transition_ran: bool,
    /// Whether a complete `observed` record is held.
    pub(crate) settled: bool,
    /// Path of `.retention.lock` if step 6 could not remove it.
    pub(crate) lock_left: Option<String>,
    /// Exit status implied by Table 5c.
    pub(crate) exit_status: Option<u8>,
    /// Number of directory listings performed in step 4 (at most 1).
    pub(crate) step4_listings: usize,
    /// Cross-custody check captured before taking the lock.
    pub(crate) cross_custody: Option<CrossCustodyCheck>,
}

/// Parameters for one history-segment witnessed retention pass.
pub(crate) struct HistoryPassInput<'a> {
    /// Acting run identifier.
    pub(crate) run: RunId,
    /// Custody holding the acting run's receipt (`repository-receipts` or `state-receipts`).
    pub(crate) acting_receipt_custody: ReceiptCustody,
    /// Unique pass token within the run (Table 5e).
    pub(crate) pass_token: &'a str,
    /// Retention policy recorded on `intended`.
    pub(crate) policy: RetentionPolicy,
    /// Segment subjects named by `intended` (`kind: "segment"`).
    pub(crate) subjects: Vec<RetentionSubject>,
    /// Whether each subject is disclosable on `channel` (OG-48).
    pub(crate) channel: Channel,
    /// Disclosability flag aligned with `subjects` (defaults to all disclosable if empty).
    pub(crate) subject_disclosable: Vec<bool>,
    /// Timestamp in POSIX millis for emitted records.
    pub(crate) t: i64,
    /// Sequence number allocated to `intended`.
    pub(crate) intended_seq: i64,
    /// Sequence number allocated to `observed`.
    pub(crate) observed_seq: i64,
    /// Optional fault injection plan (OG-56 history half).
    pub(crate) faults: FaultPlan,
}

/// Production entry point for history-segment retention.
///
/// While [`DESTRUCTIVE_MANAGED_RETENTION_ELIGIBLE`] is `false` (until T11f establishes eligibility
/// per custody), this performs **zero** destructive filesystem calls and never falls back to the
/// legacy destructive path.
pub(crate) fn run_history_pass_production<F, T, AI, AO>(
    _fs: &mut F,
    _custodies: HistoryCustodies<'_>,
    _used_passes: &mut BTreeSet<String>,
    _input: HistoryPassInput<'_>,
    _transition: T,
    _append_intent: AI,
    _append_observed: AO,
) -> HistoryPassReport
where
    F: Filesystem,
    T: FnMut(&mut F, DirHandle),
    AI: FnMut(&ReceiptRetention) -> WriteDisposition,
    AO: FnMut(&ReceiptRetention) -> WriteDisposition,
{
    if !DESTRUCTIVE_MANAGED_RETENTION_ELIGIBLE {
        return empty_history_report(HistoryPassStatus::BlockedByEligibilityGate);
    }
    // Unreachable while T11f keeps DESTRUCTIVE_MANAGED_RETENTION_ELIGIBLE == false.
    empty_history_report(HistoryPassStatus::BlockedByEligibilityGate)
}

/// Runs a six-step witnessed history-segment retention pass (for conformance/core testing before
/// T11f enables production execution).
#[allow(
    clippy::too_many_lines,
    reason = "linear six-step history retention pass matching RFC 0001 A2"
)]
pub(crate) fn run_history_pass<F, T, AI, AO>(
    fs: &mut F,
    custodies: HistoryCustodies<'_>,
    used_passes: &mut BTreeSet<String>,
    input: HistoryPassInput<'_>,
    mut transition: T,
    mut append_intent: AI,
    mut append_observed: AO,
) -> HistoryPassReport
where
    F: Filesystem,
    T: FnMut(&mut F, DirHandle),
    AI: FnMut(&ReceiptRetention) -> WriteDisposition,
    AO: FnMut(&ReceiptRetention) -> WriteDisposition,
{
    let history_dir = custodies.history;
    let managed_custodies = custodies.managed;
    if history_dir.custody != ManagedCustody::History {
        return empty_history_report(HistoryPassStatus::WrongCustody);
    }

    // OG-48: enforce channel disclosure before taking any lock or writing any record.
    let disclosability: Vec<(&str, bool)> = input
        .subjects
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let allowed = input.subject_disclosable.get(i).copied().unwrap_or(true);
            (s.slot.as_str(), allowed)
        })
        .collect();
    let channel_decision =
        check_channel_disclosure(input.channel, RecordForm::Naming, &disclosability);
    if channel_decision != ChannelDecision::Allowed {
        return empty_history_report(HistoryPassStatus::BlockedByChannelDisclosure(
            channel_decision,
        ));
    }

    // Invariant 7: serialize cross-custody inspection and anchor creation with receipt deletion
    // by holding the canonical barrier lock until step 1 finishes (or fails).
    let barrier = match CrossCustodyBarrier::acquire(fs, managed_custodies) {
        Ok(barrier) => barrier,
        Err(obstruction) => {
            return empty_history_report(HistoryPassStatus::BlockedByObstruction(alloc::vec![
                obstruction
            ]));
        }
    };

    // Invariant 2 + Invariant 10: bounded cross-custody check before any destructive action.
    let cross_custody = check_cross_custody(fs, managed_custodies);
    if !cross_custody.destructive_allowed() {
        barrier.release(fs);
        let mut report = empty_history_report(HistoryPassStatus::BlockedByObstruction(
            cross_custody.obstructions.clone(),
        ));
        report.cross_custody = Some(cross_custody);
        return report;
    }

    let mut report = empty_history_report(HistoryPassStatus::Completed);
    report.cross_custody = Some(cross_custody);

    if used_passes.contains(input.pass_token) {
        barrier.release(fs);
        report.status = HistoryPassStatus::DuplicatePass;
        return report;
    }

    let anchor = match RecoveryAnchor::new(
        input.run.clone(),
        input.acting_receipt_custody,
        input.pass_token,
    ) {
        Ok(anchor) => anchor,
        Err(fault) => {
            barrier.release(fs);
            report.status = HistoryPassStatus::InvalidAnchor(fault);
            return report;
        }
    };
    report.anchor = Some(anchor.clone());

    // Step 1: Exclusive create of .retention.lock in the history directory with v1 anchor.
    if input.faults.stop_at == Some(StopPoint::BeforeAnchorComplete) {
        barrier.release(fs);
        report.status = HistoryPassStatus::Stopped(StopPoint::BeforeAnchorComplete);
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
            match fs.create_new_in(history_dir.dir, LOCK_NAME, &anchor_bytes, Access::OwnerOnly) {
                Ok(()) => {
                    report.steps.push(PassStep::AnchorCreated);
                    report.anchor_left = true;
                }
                Err(e) if e.kind() == FsErrorKind::AlreadyExists => {
                    barrier.release(fs);
                    report.status = HistoryPassStatus::Locked;
                    report.anchor_left = true;
                    return report;
                }
                Err(e) => {
                    barrier.release(fs);
                    report.status = HistoryPassStatus::LockCreateFailed(e.kind());
                    report.exit_status = Some(4);
                    return report;
                }
            }
        }
        WriteDisposition::Partial => {
            let half = anchor_bytes.len() / 2;
            let partial = anchor_bytes.get(..half).unwrap_or(&anchor_bytes);
            if fs
                .create_new_in(history_dir.dir, LOCK_NAME, partial, Access::OwnerOnly)
                .is_ok()
            {
                report.anchor_left = true;
            }
            barrier.release(fs);
            report.status = HistoryPassStatus::AnchorWriteFailed(WriteDisposition::Partial);
            report.exit_status = Some(4);
            return report;
        }
        WriteDisposition::FailedBeforeBytes | WriteDisposition::UncertainWithoutLine => {
            barrier.release(fs);
            report.status = HistoryPassStatus::AnchorWriteFailed(anchor_disp);
            report.exit_status = Some(4);
            return report;
        }
        WriteDisposition::UncertainWithCompleteLine => {
            if fs
                .create_new_in(history_dir.dir, LOCK_NAME, &anchor_bytes, Access::OwnerOnly)
                .is_ok()
            {
                report.anchor_left = true;
            }
            barrier.release(fs);
            report.status =
                HistoryPassStatus::AnchorWriteFailed(WriteDisposition::UncertainWithCompleteLine);
            report.exit_status = Some(4);
            return report;
        }
    }
    // Anchor is now durably visible in history custody; release the barrier.
    barrier.release(fs);

    used_passes.insert(String::from(input.pass_token));

    if input.faults.stop_at == Some(StopPoint::AfterAnchorBeforeIntended) {
        report.status = HistoryPassStatus::Stopped(StopPoint::AfterAnchorBeforeIntended);
        report.exit_status = Some(4);
        return report;
    }

    // Step 2: Build, validate (Table 5d: custody="history", kind="segment"), and append intended.
    let intended = ReceiptRetention {
        event: String::from("receipt.retention"),
        t: input.t,
        seq: input.intended_seq,
        run: String::from(input.run.as_str()),
        phase: ReceiptRetentionPhase::Intended,
        pass: Some(String::from(input.pass_token)),
        policy: Some(input.policy),
        custody: Some(String::from(ManagedCustody::History.token())),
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
        report.status = HistoryPassStatus::Table5dInvalid(err);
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
            report.intended = Some(intended);
            report.intent_held = true;
            report.status = HistoryPassStatus::IntentAppendFailed(intent_disp);
            report.exit_status = Some(4);
            return report;
        }
        WriteDisposition::FailedBeforeBytes
        | WriteDisposition::Partial
        | WriteDisposition::UncertainWithoutLine => {
            report.status = HistoryPassStatus::IntentAppendFailed(intent_disp);
            report.exit_status = Some(4);
            return report;
        }
    }

    if input.faults.stop_at == Some(StopPoint::AfterIntendedBeforeTransition) {
        report.status = HistoryPassStatus::Stopped(StopPoint::AfterIntendedBeforeTransition);
        return report;
    }

    // Step 3: Make the history segment transition.
    transition(fs, history_dir.dir);
    report.steps.push(PassStep::TransitionMade);
    report.transition_ran = true;

    if input.faults.stop_at == Some(StopPoint::AfterTransitionBeforeLook) {
        report.status = HistoryPassStatus::Stopped(StopPoint::AfterTransitionBeforeLook);
        return report;
    }

    // Step 4: Look up segment parts using a single directory listing (Table 5b).
    let (outcomes, listing_count) = lookup_subjects(fs, history_dir.dir, &input.subjects);
    report.step4_listings = listing_count;
    report.steps.push(PassStep::LookedByPart);

    if input.faults.stop_at == Some(StopPoint::AfterLookBeforeObserved) {
        report.status = HistoryPassStatus::Stopped(StopPoint::AfterLookBeforeObserved);
        report.exit_status = Some(4);
        return report;
    }

    // Step 5: Append observed record before releasing .retention.lock.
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
        report.status = HistoryPassStatus::Table5dInvalid(err);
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
            report.observed = Some(observed);
            report.settled = true;
            report.status = HistoryPassStatus::ObservedAppendFailed {
                disposition: observed_disp,
                settled: true,
            };
            report.exit_status = Some(4);
            return report;
        }
        WriteDisposition::FailedBeforeBytes
        | WriteDisposition::Partial
        | WriteDisposition::UncertainWithoutLine => {
            report.status = HistoryPassStatus::ObservedAppendFailed {
                disposition: observed_disp,
                settled: false,
            };
            report.exit_status = Some(4);
            return report;
        }
    }

    if input.faults.stop_at == Some(StopPoint::AfterObservedBeforeAnchorRemoval) {
        report.status = HistoryPassStatus::Stopped(StopPoint::AfterObservedBeforeAnchorRemoval);
        report.exit_status = Some(0);
        return report;
    }

    // Step 6: Remove .retention.lock from the history directory.
    if input.faults.fail_anchor_remove {
        report.lock_left = Some(format!("{}/{LOCK_NAME}", history_dir.path));
        report.anchor_left = true;
        report.status = HistoryPassStatus::Completed;
        report.exit_status = Some(0);
        return report;
    }
    match fs.remove_in(history_dir.dir, LOCK_NAME) {
        Ok(()) => {
            report.steps.push(PassStep::AnchorRemoved);
            report.anchor_left = false;
        }
        Err(e) if e.kind() == FsErrorKind::NotFound => {
            report.steps.push(PassStep::AnchorRemoved);
            report.anchor_left = false;
        }
        Err(_) => {
            report.lock_left = Some(format!("{}/{LOCK_NAME}", history_dir.path));
            report.anchor_left = true;
        }
    }
    report.status = HistoryPassStatus::Completed;
    report.exit_status = Some(0);
    report
}

fn empty_history_report(status: HistoryPassStatus) -> HistoryPassReport {
    HistoryPassReport {
        steps: Vec::new(),
        status,
        anchor: None,
        intended: None,
        observed: None,
        anchor_left: false,
        intent_held: false,
        transition_ran: false,
        settled: false,
        lock_left: None,
        exit_status: None,
        step4_listings: 0,
        cross_custody: None,
    }
}

/// Outcome of attempting a receipt deletion guarded by cross-custody invariants 2 and 7.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum GuardedDeleteOutcome {
    /// Receipt was not protected and no custody was obstructed; deletion proceeded.
    Deleted,
    /// Receipt is protected by an anchor present in a managed custody (invariant 7).
    SparedProtected,
    /// An obstruction in a managed custody blocked destructive change (invariant 2).
    BlockedByObstruction(Vec<CrossCustodyObstruction>),
}

/// Guards deletion of `target` by acquiring the cross-custody barrier lock in canonical
/// [`ManagedCustody`] order, checking cross-custody anchors **before** the selection check and
/// **again** immediately before executing `delete`, and holding the barrier until `delete`
/// returns so cooperating anchor creation in other custodies cannot interleave between the final
/// inspection and removal (invariant 7).
pub(crate) fn guarded_delete_receipt<F, B, D>(
    fs: &mut F,
    custodies: &[CustodyDir],
    target: &ReceiptRef,
    mut between_check_and_delete: B,
    mut delete: D,
) -> GuardedDeleteOutcome
where
    F: Filesystem,
    B: FnMut(&mut F),
    D: FnMut(&mut F),
{
    let barrier = match CrossCustodyBarrier::acquire(fs, custodies) {
        Ok(barrier) => barrier,
        Err(obstruction) => {
            return GuardedDeleteOutcome::BlockedByObstruction(alloc::vec![obstruction]);
        }
    };

    let initial = check_cross_custody(fs, custodies);
    if !initial.destructive_allowed() {
        barrier.release(fs);
        return GuardedDeleteOutcome::BlockedByObstruction(initial.obstructions);
    }
    if initial.is_receipt_protected(target.custody, &target.file) {
        barrier.release(fs);
        return GuardedDeleteOutcome::SparedProtected;
    }

    between_check_and_delete(fs);

    let recheck = check_cross_custody(fs, custodies);
    if !recheck.destructive_allowed() {
        barrier.release(fs);
        return GuardedDeleteOutcome::BlockedByObstruction(recheck.obstructions);
    }
    if recheck.is_receipt_protected(target.custody, &target.file) {
        barrier.release(fs);
        return GuardedDeleteOutcome::SparedProtected;
    }

    delete(fs);
    barrier.release(fs);
    GuardedDeleteOutcome::Deleted
}

#[cfg(test)]
mod tests;
