//! Single-custody recovery for witnessed retention passes (RFC 0001 C8, contracts A2, Table 5c,
//! Table 5e, invariants 1 to 6 and 8 to 11, flyingrobots/parley-vous#577).
//!
//! Recovery runs under `.retention.lock` (invariant 4) before a pass makes any new intent or
//! change. It:
//!
//! - Refuses to act when `.retention.lock` is already held, whatever its age (invariant 3).
//! - Decodes every abandoned anchor in the custody directory and reads only the receipts those
//!   anchors name (invariant 10). Any unreadable, undecodable, unknown-version, missing, or
//!   malformed evidence is an obstruction and halts recovery without changing anything
//!   (invariant 2).
//! - Recognizes existing complete `observed` settlements in the intent's own receipt or in any
//!   receipt named by an anchor present in the directory, writing at most one settlement per
//!   intent (invariant 5).
//! - Appends new settlements only to the recovering pass's own receipt (the receipt named by its
//!   own anchor), looking only by Table 5b without modifying or restoring any subject
//!   (invariants 8 and 9).
//! - Settles counts-only intents with every subject `unknown` (`unknown_count == subject_count`)
//!   unless a complete settlement is already held (invariant 11).
//! - Retires anchors only when their own pass's intent is settled or was never written, and when
//!   removing them leaves every still-present anchor's settled intent locatable (invariant 6).
//!
//! Like `witnessed.rs`, this module is crate-private and gated on T11f establishing per-custody
//! eligibility (`DESTRUCTIVE_MANAGED_RETENTION_ELIGIBLE`). There is no fallback to the legacy
//! destructive path.

#![cfg_attr(
    not(test),
    allow(
        dead_code,
        reason = "wired into production entry points when T11f enables eligibility per custody"
    )
)]

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use super::LOCK_NAME;
use super::anchor::{
    AnchorFault, DecodedAnchor, LegacyLock, ReceiptCustody, RecoveryAnchor, decode_anchor,
};
use super::witnessed::{Table5dError, WriteDisposition, lookup_subjects, validate_table5d};
use crate::digest::sha256_hex;
use crate::messages::{ReceiptRetention, ReceiptRetentionPhase, RecordId, SchemaRef, from_line};
use crate::port::{Access, DirHandle, Filesystem, FsErrorKind};
use crate::read::MAX_INTEGER;
use crate::write::RunId;

/// Prefix for abandoned anchor files moved aside by the operator procedure (invariant 3).
pub(crate) const ABANDONED_PREFIX: &str = ".retention.abandoned-";

/// Suffix for abandoned anchor files moved aside by the operator procedure (invariant 3).
pub(crate) const ABANDONED_SUFFIX: &str = ".lock";

/// Returns the deterministic abandoned anchor filename for `anchor`.
///
/// The `pass` token is hashed with SHA-256 (lowercase hex, 64 bytes) so any valid `pass` token up
/// to `MAX_PASS_BYTES` (128 bytes) produces a unique, case-insensitive-safe, single-component
/// filename well within the 255-byte filesystem component limit (invariant 1 and invariant 3).
pub(crate) fn abandoned_anchor_name(anchor: &RecoveryAnchor) -> String {
    let pass_digest = sha256_hex(anchor.pass().as_bytes());
    format!(
        "{ABANDONED_PREFIX}{}-{pass_digest}{ABANDONED_SUFFIX}",
        anchor.run().as_str()
    )
}

/// Returns `true` when `name` is a single filename component with the shape of an abandoned
/// anchor file.
pub(crate) fn is_abandoned_anchor_name(name: &str) -> bool {
    if name.contains('/')
        || name.contains('\\')
        || name.contains('\0')
        || name == "."
        || name == ".."
    {
        return false;
    }
    let Some(rest) = name.strip_prefix(ABANDONED_PREFIX) else {
        return false;
    };
    let Some(middle) = rest.strip_suffix(ABANDONED_SUFFIX) else {
        return false;
    };
    !middle.is_empty() && middle != "." && middle != ".."
}

/// Errors returned by [`move_abandoned_anchor`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AbandonError {
    /// `.retention.lock` is not present.
    LockNotFound,
    /// `target_name` already exists; refused to preserve no-replace semantics (invariant 1).
    TargetExists,
    /// `target_name` does not match [`is_abandoned_anchor_name`].
    InvalidTargetName,
    /// Host filesystem error during rename.
    Fs(FsErrorKind),
}

/// Operator procedure to move a confirmed-abandoned `.retention.lock` aside without replacing
/// anything (invariant 1 and invariant 3).
pub(crate) fn move_abandoned_anchor<F: Filesystem>(
    fs: &mut F,
    dir: DirHandle,
    target_name: &str,
) -> Result<(), AbandonError> {
    if !is_abandoned_anchor_name(target_name) {
        return Err(AbandonError::InvalidTargetName);
    }
    match fs.rename_in(dir, LOCK_NAME, target_name) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == FsErrorKind::NotFound => Err(AbandonError::LockNotFound),
        Err(e) if e.kind() == FsErrorKind::AlreadyExists => Err(AbandonError::TargetExists),
        Err(e) => Err(AbandonError::Fs(e.kind())),
    }
}

/// Typed obstruction reported when recovery cannot establish evidence by reading (invariant 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ObstructionKind {
    /// An anchor file could not be read.
    AnchorUnreadable { file: String, kind: FsErrorKind },
    /// An anchor file did not decode or validate.
    AnchorUndecodable { file: String, fault: AnchorFault },
    /// An anchor file carried a version this program does not know.
    AnchorUnknownVersion { file: String, version: String },
    /// The receipt named by an anchor is missing.
    ReceiptMissing {
        anchor_file: String,
        receipt_file: String,
    },
    /// The receipt named by an anchor could not be read.
    ReceiptUnreadable {
        anchor_file: String,
        receipt_file: String,
        kind: FsErrorKind,
    },
    /// A complete framed line in a receipt named by an anchor could not be parsed.
    ReceiptMalformed {
        anchor_file: String,
        receipt_file: String,
        reason: String,
    },
    /// An `intended` record matching an anchor's `pass` token failed Table 5d validation.
    IntentUninterpretable {
        anchor_file: String,
        receipt_file: String,
        error: Table5dError,
    },
    /// An `observed` record settling a tracked intent failed Table 5d validation.
    ObservedUninterpretable {
        anchor_file: String,
        receipt_file: String,
        error: Table5dError,
    },
    /// More than one `intended` record in the anchor's receipt matched its `pass` token.
    DuplicateIntent {
        anchor_file: String,
        receipt_file: String,
        pass: String,
    },
}

/// Why an anchor was kept rather than retired during recovery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RetainReason {
    /// Removing it would leave another still-present anchor's settled intent without a locator
    /// (invariant 6).
    SettlementLocator,
    /// Its own intent is not settled.
    Unsettled,
    /// Removing the anchor file failed without a crash.
    RemoveFailed,
}

/// Stop points injectable into [`recover_custody`].
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum RecoveryStopPoint {
    /// After acquiring `.retention.lock`, before listing the custody directory.
    AfterLockAcquired,
    /// After listing the custody directory, before reading abandoned anchors.
    AfterListing,
    /// After reading and decoding anchors and their named receipts, before settling any intent.
    AfterReadingAnchors,
    /// After appending an `observed` settlement for `intent`.
    AfterObservedAppend { intent: RecordId },
    /// Immediately before attempting to remove `anchor_file`.
    BeforeAnchorRetire { anchor_file: String },
    /// Immediately after removing `anchor_file`.
    AfterAnchorRetire { anchor_file: String },
}

/// Fault-injection plan for [`recover_custody`].
#[derive(Debug, Clone, Default)]
pub(crate) struct RecoveryFaultPlan {
    /// Stop immediately at this point, if set.
    pub(crate) stop_at: Option<RecoveryStopPoint>,
    /// Override disposition for every `observed` append performed by recovery.
    pub(crate) observed_append: Option<WriteDisposition>,
    /// Anchor filenames whose removal fails without crashing.
    pub(crate) fail_retire: BTreeSet<String>,
    /// Simulate failure removing the recovering pass's own `.retention.lock`.
    pub(crate) fail_own_anchor_remove: bool,
    /// Explicit order in which to visit abandoned anchors (testing every permutation).
    pub(crate) anchor_order: Option<Vec<String>>,
}

/// Ordered trace step recorded by [`recover_custody`].
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum RecoveryStep {
    /// `.retention.lock` acquired exclusively with the recovering pass's anchor (invariant 4).
    LockAcquired,
    /// Custody directory listed once to discover abandoned anchors.
    DirectoryListed,
    /// An abandoned anchor file was decoded.
    AnchorDecoded { file: String },
    /// A receipt named by an anchor was read (invariant 10).
    ReceiptRead { file: String },
    /// The `intended` record for an anchor's pass token was found.
    IntentFound {
        anchor_file: String,
        intent: RecordId,
        pass: String,
    },
    /// No `intended` record for the anchor's pass token was present.
    NoIntentFound { anchor_file: String, pass: String },
    /// A complete `observed` settlement for `intent` was already held (invariant 5).
    ExistingSettlementRecognized {
        intent: RecordId,
        settlement_receipt: String,
    },
    /// A new `observed` settlement was appended to the recovering pass's own receipt.
    SettlementAppended {
        intent: RecordId,
        settlement_seq: i64,
        counts_only: bool,
    },
    /// An abandoned anchor was removed.
    AnchorRetired { file: String },
    /// An anchor was retained on disk.
    AnchorRetained { file: String, reason: RetainReason },
    /// The recovering pass's own `.retention.lock` was removed.
    OwnAnchorRemoved,
}

/// Terminal status of [`recover_custody`].
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum RecoveryStatus {
    /// Recovery finished cleanly.
    Completed,
    /// `.retention.lock` is held (any age); recovery did nothing (invariant 3).
    Locked,
    /// An abandoned lock has the legacy format (handled by `write/retain.rs` as it stands).
    LegacyLock(LegacyLock),
    /// Evidence could not be read, decoded, or validated; nothing was modified (invariant 2).
    Obstructed(ObstructionKind),
    /// Stopped at an injected [`RecoveryStopPoint`].
    Stopped(RecoveryStopPoint),
    /// Appending an `observed` settlement failed, was partial, or was uncertain.
    ObservedAppendFailed {
        intent: RecordId,
        disposition: WriteDisposition,
        settled: bool,
    },
    /// Invalid anchor construction for the recovering pass.
    InvalidAnchor(AnchorFault),
    /// Host error creating `.retention.lock`.
    LockCreateFailed(FsErrorKind),
}

/// Detailed report produced by [`recover_custody`].
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RecoveryReport {
    /// Terminal recovery status.
    pub(crate) status: RecoveryStatus,
    /// Ordered trace of recovery actions.
    pub(crate) steps: Vec<RecoveryStep>,
    /// Abandoned anchor filenames discovered in the directory listing.
    pub(crate) abandoned_anchors_found: Vec<String>,
    /// Distinct receipt files opened by recovery (invariant 10).
    pub(crate) receipts_opened: Vec<String>,
    /// Intents newly settled during this recovery call.
    pub(crate) settled_intents: Vec<RecordId>,
    /// Intents whose existing complete settlement was recognized (invariant 5).
    pub(crate) recognized_settlements: Vec<RecordId>,
    /// Abandoned anchors removed during this recovery call.
    pub(crate) retired_anchors: Vec<String>,
    /// Anchors kept on disk after this recovery call, with their reason.
    pub(crate) retained_anchors: Vec<(String, RetainReason)>,
    /// Legacy locks discovered (not anchors; Table 5e).
    pub(crate) legacy_locks: Vec<LegacyLock>,
    /// Path to `.retention.lock` if it remains on disk when recovery exits.
    pub(crate) lock_left: Option<String>,
    /// Number of subject mutations made by recovery (always `0`, invariant 8).
    pub(crate) subject_mutations: usize,
    /// Implied exit status (`Some(4)` on write/append/obstruction failures).
    pub(crate) exit_status: Option<u8>,
}

/// Parameters for one invocation of [`recover_custody`].
pub(crate) struct RecoveryInput<'a> {
    /// Acting recovery run identifier.
    pub(crate) run: RunId,
    /// Receipt custody of the acting recovery run's receipt.
    pub(crate) custody: ReceiptCustody,
    /// Custody directory absolute path (used for `lock_left` reporting).
    pub(crate) dir_path: &'a str,
    /// Unique pass token for this recovery pass within the run (Table 5e).
    pub(crate) pass_token: &'a str,
    /// Timestamp in POSIX millis for any emitted `observed` records.
    pub(crate) t: i64,
    /// First sequence number allocated to emitted `observed` records.
    pub(crate) first_seq: i64,
    /// Optional fault injection plan.
    pub(crate) faults: RecoveryFaultPlan,
}

/// Decoded retention records read from a single receipt file.
struct ParsedReceipt {
    intended: Vec<ReceiptRetention>,
    observed: Vec<ReceiptRetention>,
}

/// Resolved state of one decoded abandoned anchor.
struct AnchorState {
    file: String,
    receipt_file: String,
    intent: Option<(RecordId, ReceiptRetention)>,
    /// Receipt file holding the complete `observed` settlement for `intent`, if any.
    settlement_receipt: Option<String>,
}

/// Runs single-custody recovery under `.retention.lock` (RFC 0001 invariants 1–6 and 8–11).
///
/// `append_observed` appends a recovery-emitted `observed` record to the recovering pass's own
/// receipt (the receipt named by its own anchor).
#[allow(
    clippy::too_many_lines,
    reason = "linear recovery state machine matching RFC 0001 Figure 1"
)]
pub(crate) fn recover_custody<F, AO>(
    fs: &mut F,
    dir: DirHandle,
    input: &RecoveryInput<'_>,
    mut append_observed: AO,
) -> RecoveryReport
where
    F: Filesystem,
    AO: FnMut(&ReceiptRetention) -> WriteDisposition,
{
    let mut report = RecoveryReport {
        status: RecoveryStatus::Completed,
        steps: Vec::new(),
        abandoned_anchors_found: Vec::new(),
        receipts_opened: Vec::new(),
        settled_intents: Vec::new(),
        recognized_settlements: Vec::new(),
        retired_anchors: Vec::new(),
        retained_anchors: Vec::new(),
        legacy_locks: Vec::new(),
        lock_left: None,
        subject_mutations: 0,
        exit_status: None,
    };

    let own_anchor = match RecoveryAnchor::new(input.run.clone(), input.custody, input.pass_token) {
        Ok(anchor) => anchor,
        Err(fault) => {
            report.status = RecoveryStatus::InvalidAnchor(fault);
            report.exit_status = Some(4);
            return report;
        }
    };
    let own_receipt_file = own_anchor.receipt_file();
    let own_anchor_bytes = own_anchor.encode();

    // Invariant 4 & Invariant 3: Take .retention.lock exclusively before reading any abandoned
    // anchor. If already held (any age), do nothing.
    match fs.create_new_in(dir, LOCK_NAME, &own_anchor_bytes, Access::OwnerOnly) {
        Ok(()) => {
            report.steps.push(RecoveryStep::LockAcquired);
        }
        Err(e) if e.kind() == FsErrorKind::AlreadyExists => {
            report.status = RecoveryStatus::Locked;
            report.lock_left = Some(format!("{}/{LOCK_NAME}", input.dir_path));
            return report;
        }
        Err(e) => {
            report.status = RecoveryStatus::LockCreateFailed(e.kind());
            report.exit_status = Some(4);
            return report;
        }
    }

    if input.faults.stop_at == Some(RecoveryStopPoint::AfterLockAcquired) {
        report.status = RecoveryStatus::Stopped(RecoveryStopPoint::AfterLockAcquired);
        report.lock_left = Some(format!("{}/{LOCK_NAME}", input.dir_path));
        return report;
    }

    // List the custody directory once to discover abandoned anchors (invariant 10).
    let entries = match fs.list_dir_in(dir, "") {
        Ok(entries) => {
            report.steps.push(RecoveryStep::DirectoryListed);
            entries
        }
        Err(e) => {
            report.status = RecoveryStatus::Obstructed(ObstructionKind::AnchorUnreadable {
                file: String::from("."),
                kind: e.kind(),
            });
            report.exit_status = Some(4);
            release_own_anchor_if_unused(fs, dir, input, &mut report);
            return report;
        }
    };

    let mut abandoned: Vec<String> = entries
        .into_iter()
        .filter(|name| is_abandoned_anchor_name(name))
        .collect();
    abandoned.sort();
    if let Some(ref custom_order) = input.faults.anchor_order {
        let mut ordered = Vec::with_capacity(abandoned.len());
        for name in custom_order {
            if abandoned.iter().any(|a| a == name) && !ordered.contains(name) {
                ordered.push(name.clone());
            }
        }
        for name in &abandoned {
            if !ordered.contains(name) {
                ordered.push(name.clone());
            }
        }
        abandoned = ordered;
    }
    report.abandoned_anchors_found.clone_from(&abandoned);

    if input.faults.stop_at == Some(RecoveryStopPoint::AfterListing) {
        report.status = RecoveryStatus::Stopped(RecoveryStopPoint::AfterListing);
        report.lock_left = Some(format!("{}/{LOCK_NAME}", input.dir_path));
        return report;
    }

    // Step 1 (reference procedure): Decode every abandoned anchor and read only the receipts
    // those anchors name (invariants 2 and 10).
    let mut parsed_receipts: BTreeMap<String, ParsedReceipt> = BTreeMap::new();
    let mut anchor_states: Vec<AnchorState> = Vec::with_capacity(abandoned.len());

    for anchor_file in &abandoned {
        let bytes = match fs.read_in(dir, anchor_file) {
            Ok(bytes) => bytes,
            Err(e) => {
                report.status = RecoveryStatus::Obstructed(ObstructionKind::AnchorUnreadable {
                    file: anchor_file.clone(),
                    kind: e.kind(),
                });
                report.exit_status = Some(4);
                release_own_anchor_if_unused(fs, dir, input, &mut report);
                return report;
            }
        };
        let decoded = decode_anchor(&bytes);
        report.steps.push(RecoveryStep::AnchorDecoded {
            file: anchor_file.clone(),
        });
        let anchor = match decoded {
            DecodedAnchor::Anchor(anchor) => anchor,
            DecodedAnchor::Legacy(legacy) => {
                report.legacy_locks.push(legacy.clone());
                report.status = RecoveryStatus::LegacyLock(legacy);
                release_own_anchor_if_unused(fs, dir, input, &mut report);
                return report;
            }
            DecodedAnchor::UnknownVersion { version } => {
                report.status = RecoveryStatus::Obstructed(ObstructionKind::AnchorUnknownVersion {
                    file: anchor_file.clone(),
                    version,
                });
                report.exit_status = Some(4);
                release_own_anchor_if_unused(fs, dir, input, &mut report);
                return report;
            }
            DecodedAnchor::Undecodable(fault) => {
                report.status = RecoveryStatus::Obstructed(ObstructionKind::AnchorUndecodable {
                    file: anchor_file.clone(),
                    fault,
                });
                report.exit_status = Some(4);
                release_own_anchor_if_unused(fs, dir, input, &mut report);
                return report;
            }
        };

        let receipt_file = anchor.receipt_file();
        if !parsed_receipts.contains_key(&receipt_file) {
            let parsed = match read_and_parse_receipt(fs, dir, anchor_file, &receipt_file) {
                Ok(parsed) => parsed,
                Err(obstruction) => {
                    report.status = RecoveryStatus::Obstructed(obstruction);
                    report.exit_status = Some(4);
                    release_own_anchor_if_unused(fs, dir, input, &mut report);
                    return report;
                }
            };
            report.receipts_opened.push(receipt_file.clone());
            report.steps.push(RecoveryStep::ReceiptRead {
                file: receipt_file.clone(),
            });
            parsed_receipts.insert(receipt_file.clone(), parsed);
        }

        // Step 2: Find the anchor pass's intent inside the anchor's own receipt.
        let matching_intents: Vec<&ReceiptRetention> =
            parsed_receipts.get(&receipt_file).map_or_default(|p| {
                p.intended
                    .iter()
                    .filter(|r| r.pass.as_deref() == Some(anchor.pass()))
                    .collect()
            });
        if matching_intents.len() > 1 {
            report.status = RecoveryStatus::Obstructed(ObstructionKind::DuplicateIntent {
                anchor_file: anchor_file.clone(),
                receipt_file,
                pass: String::from(anchor.pass()),
            });
            report.exit_status = Some(4);
            release_own_anchor_if_unused(fs, dir, input, &mut report);
            return report;
        }
        let intent = if let Some(found) = matching_intents.first() {
            if let Err(error) = validate_table5d(found, None) {
                report.status =
                    RecoveryStatus::Obstructed(ObstructionKind::IntentUninterpretable {
                        anchor_file: anchor_file.clone(),
                        receipt_file,
                        error,
                    });
                report.exit_status = Some(4);
                release_own_anchor_if_unused(fs, dir, input, &mut report);
                return report;
            }
            let id = record_id_of(found);
            report.steps.push(RecoveryStep::IntentFound {
                anchor_file: anchor_file.clone(),
                intent: id.clone(),
                pass: String::from(anchor.pass()),
            });
            Some((id, (*found).clone()))
        } else {
            report.steps.push(RecoveryStep::NoIntentFound {
                anchor_file: anchor_file.clone(),
                pass: String::from(anchor.pass()),
            });
            None
        };

        anchor_states.push(AnchorState {
            file: anchor_file.clone(),
            receipt_file,
            intent,
            settlement_receipt: None,
        });
    }

    if input.faults.stop_at == Some(RecoveryStopPoint::AfterReadingAnchors) {
        report.status = RecoveryStatus::Stopped(RecoveryStopPoint::AfterReadingAnchors);
        report.lock_left = Some(format!("{}/{LOCK_NAME}", input.dir_path));
        return report;
    }

    // Step 3 (invariant 5): For each intent found, look for a complete `observed` record whose
    // `of` names it, across every receipt read in step 1.
    for state in &mut anchor_states {
        let Some((ref intent_id, ref intent_rec)) = state.intent else {
            continue;
        };
        for (rcpt_file, parsed) in &parsed_receipts {
            if let Some(obs) = parsed.observed.iter().find(|o| {
                o.of.as_ref()
                    .is_some_and(|of| of.run == intent_id.run && of.seq == intent_id.seq)
            }) {
                if let Err(error) = validate_table5d(obs, Some(intent_rec)) {
                    report.status =
                        RecoveryStatus::Obstructed(ObstructionKind::ObservedUninterpretable {
                            anchor_file: state.file.clone(),
                            receipt_file: rcpt_file.clone(),
                            error,
                        });
                    report.exit_status = Some(4);
                    release_own_anchor_if_unused(fs, dir, input, &mut report);
                    return report;
                }
                state.settlement_receipt = Some(rcpt_file.clone());
                report.recognized_settlements.push(intent_id.clone());
                report
                    .steps
                    .push(RecoveryStep::ExistingSettlementRecognized {
                        intent: intent_id.clone(),
                        settlement_receipt: rcpt_file.clone(),
                    });
                break;
            }
        }
    }

    // Step 4 (invariants 8, 9, 11): For each unsettled intent, look only (or settle counts-only
    // as all unknown) and append an `observed` record to the recovering pass's own receipt.
    let mut next_seq = input.first_seq;
    let mut wrote_own_settlement = false;
    for state in &mut anchor_states {
        let Some((ref intent_id, ref intent_rec)) = state.intent else {
            continue;
        };
        if state.settlement_receipt.is_some() {
            continue;
        }
        let seq = next_seq;
        next_seq = next_seq.saturating_add(1);
        let (observed, counts_only) =
            build_recovery_observed(fs, dir, &input.run, input.t, seq, intent_id, intent_rec);
        if let Err(error) = validate_table5d(&observed, Some(intent_rec)) {
            report.status = RecoveryStatus::Obstructed(ObstructionKind::ObservedUninterpretable {
                anchor_file: state.file.clone(),
                receipt_file: own_receipt_file.clone(),
                error,
            });
            report.exit_status = Some(4);
            if wrote_own_settlement {
                report.lock_left = Some(format!("{}/{LOCK_NAME}", input.dir_path));
            } else {
                release_own_anchor_if_unused(fs, dir, input, &mut report);
            }
            return report;
        }
        let disp = input
            .faults
            .observed_append
            .unwrap_or_else(|| append_observed(&observed));
        if input.faults.observed_append.is_some() {
            let _ = append_observed(&observed);
        }
        match disp {
            WriteDisposition::Succeeded => {
                wrote_own_settlement = true;
                state.settlement_receipt = Some(own_receipt_file.clone());
                report.settled_intents.push(intent_id.clone());
                report.steps.push(RecoveryStep::SettlementAppended {
                    intent: intent_id.clone(),
                    settlement_seq: seq,
                    counts_only,
                });
            }
            WriteDisposition::UncertainWithCompleteLine => {
                state.settlement_receipt = Some(own_receipt_file.clone());
                report.settled_intents.push(intent_id.clone());
                report.status = RecoveryStatus::ObservedAppendFailed {
                    intent: intent_id.clone(),
                    disposition: disp,
                    settled: true,
                };
                report.lock_left = Some(format!("{}/{LOCK_NAME}", input.dir_path));
                report.exit_status = Some(4);
                return report;
            }
            WriteDisposition::FailedBeforeBytes
            | WriteDisposition::Partial
            | WriteDisposition::UncertainWithoutLine => {
                report.status = RecoveryStatus::ObservedAppendFailed {
                    intent: intent_id.clone(),
                    disposition: disp,
                    settled: false,
                };
                report.lock_left = Some(format!("{}/{LOCK_NAME}", input.dir_path));
                report.exit_status = Some(4);
                return report;
            }
        }

        if input.faults.stop_at.as_ref().is_some_and(|s| {
            *s == RecoveryStopPoint::AfterObservedAppend {
                intent: intent_id.clone(),
            }
        }) {
            report.status = RecoveryStatus::Stopped(RecoveryStopPoint::AfterObservedAppend {
                intent: intent_id.clone(),
            });
            report.lock_left = Some(format!("{}/{LOCK_NAME}", input.dir_path));
            return report;
        }
    }

    // Step 5 (invariant 6): Retire anchors whose intent is settled or never written AND whose
    // removal leaves every still-present anchor's settled intent locatable.
    let mut present: BTreeSet<String> = anchor_states.iter().map(|s| s.file.clone()).collect();
    present.insert(String::from(LOCK_NAME));

    for state in &anchor_states {
        let anchor_file = state.file.clone();
        let own_settled_or_none = state
            .intent
            .as_ref()
            .is_none_or(|_| state.settlement_receipt.is_some());
        if !own_settled_or_none {
            report
                .retained_anchors
                .push((anchor_file.clone(), RetainReason::Unsettled));
            report.steps.push(RecoveryStep::AnchorRetained {
                file: anchor_file,
                reason: RetainReason::Unsettled,
            });
            continue;
        }
        if !can_retire_anchor(&anchor_file, &anchor_states, &present, &own_receipt_file) {
            report
                .retained_anchors
                .push((anchor_file.clone(), RetainReason::SettlementLocator));
            report.steps.push(RecoveryStep::AnchorRetained {
                file: anchor_file,
                reason: RetainReason::SettlementLocator,
            });
            continue;
        }

        if input.faults.stop_at.as_ref().is_some_and(|s| {
            *s == RecoveryStopPoint::BeforeAnchorRetire {
                anchor_file: anchor_file.clone(),
            }
        }) {
            report.status =
                RecoveryStatus::Stopped(RecoveryStopPoint::BeforeAnchorRetire { anchor_file });
            report.lock_left = Some(format!("{}/{LOCK_NAME}", input.dir_path));
            return report;
        }

        if input.faults.fail_retire.contains(&anchor_file) {
            report
                .retained_anchors
                .push((anchor_file.clone(), RetainReason::RemoveFailed));
            report.steps.push(RecoveryStep::AnchorRetained {
                file: anchor_file,
                reason: RetainReason::RemoveFailed,
            });
            continue;
        }

        match fs.remove_in(dir, &anchor_file) {
            Ok(()) => {
                present.remove(&anchor_file);
                report.retired_anchors.push(anchor_file.clone());
                report.steps.push(RecoveryStep::AnchorRetired {
                    file: anchor_file.clone(),
                });
            }
            Err(e) if e.kind() == FsErrorKind::NotFound => {
                present.remove(&anchor_file);
                report.retired_anchors.push(anchor_file.clone());
                report.steps.push(RecoveryStep::AnchorRetired {
                    file: anchor_file.clone(),
                });
            }
            Err(_) => {
                report
                    .retained_anchors
                    .push((anchor_file.clone(), RetainReason::RemoveFailed));
                report.steps.push(RecoveryStep::AnchorRetained {
                    file: anchor_file.clone(),
                    reason: RetainReason::RemoveFailed,
                });
            }
        }

        if input.faults.stop_at.as_ref().is_some_and(|s| {
            *s == RecoveryStopPoint::AfterAnchorRetire {
                anchor_file: anchor_file.clone(),
            }
        }) {
            report.status =
                RecoveryStatus::Stopped(RecoveryStopPoint::AfterAnchorRetire { anchor_file });
            report.lock_left = Some(format!("{}/{LOCK_NAME}", input.dir_path));
            return report;
        }
    }

    // Finally, retire the recovering pass's own .retention.lock if invariant 6 allows.
    if !can_retire_anchor(LOCK_NAME, &anchor_states, &present, &own_receipt_file) {
        report
            .retained_anchors
            .push((String::from(LOCK_NAME), RetainReason::SettlementLocator));
        report.steps.push(RecoveryStep::AnchorRetained {
            file: String::from(LOCK_NAME),
            reason: RetainReason::SettlementLocator,
        });
        report.lock_left = Some(format!("{}/{LOCK_NAME}", input.dir_path));
        report.status = RecoveryStatus::Completed;
        report.exit_status = Some(0);
        return report;
    }

    if input.faults.fail_own_anchor_remove {
        report
            .retained_anchors
            .push((String::from(LOCK_NAME), RetainReason::RemoveFailed));
        report.steps.push(RecoveryStep::AnchorRetained {
            file: String::from(LOCK_NAME),
            reason: RetainReason::RemoveFailed,
        });
        report.lock_left = Some(format!("{}/{LOCK_NAME}", input.dir_path));
        report.status = RecoveryStatus::Completed;
        report.exit_status = Some(0);
        return report;
    }

    match fs.remove_in(dir, LOCK_NAME) {
        Ok(()) => {
            report.steps.push(RecoveryStep::OwnAnchorRemoved);
        }
        Err(e) if e.kind() == FsErrorKind::NotFound => {
            report.steps.push(RecoveryStep::OwnAnchorRemoved);
        }
        Err(_) => {
            report
                .retained_anchors
                .push((String::from(LOCK_NAME), RetainReason::RemoveFailed));
            report.steps.push(RecoveryStep::AnchorRetained {
                file: String::from(LOCK_NAME),
                reason: RetainReason::RemoveFailed,
            });
            report.lock_left = Some(format!("{}/{LOCK_NAME}", input.dir_path));
        }
    }

    report.status = RecoveryStatus::Completed;
    report.exit_status = Some(0);
    report
}

/// Checks invariant 6: removing `candidate` must leave every still-present anchor's settled
/// intent locatable either in its own receipt or in a receipt named by another still-present
/// anchor in the directory.
fn can_retire_anchor(
    candidate: &str,
    states: &[AnchorState],
    present: &BTreeSet<String>,
    own_receipt_file: &str,
) -> bool {
    for other in states {
        if other.file == candidate || !present.contains(&other.file) {
            continue;
        }
        let Some(ref settlement_rcpt) = other.settlement_receipt else {
            continue;
        };
        if settlement_rcpt == &other.receipt_file {
            // Settlement lies in the intent's own receipt.
            continue;
        }
        let still_located = states.iter().any(|s| {
            s.file != candidate && present.contains(&s.file) && s.receipt_file == *settlement_rcpt
        }) || (candidate != LOCK_NAME
            && present.contains(LOCK_NAME)
            && own_receipt_file == *settlement_rcpt);
        if !still_located {
            return false;
        }
    }
    true
}

fn release_own_anchor_if_unused<F: Filesystem>(
    fs: &mut F,
    dir: DirHandle,
    input: &RecoveryInput<'_>,
    report: &mut RecoveryReport,
) {
    if input.faults.fail_own_anchor_remove {
        report.lock_left = Some(format!("{}/{LOCK_NAME}", input.dir_path));
        return;
    }
    match fs.remove_in(dir, LOCK_NAME) {
        Ok(()) => report.steps.push(RecoveryStep::OwnAnchorRemoved),
        Err(e) if e.kind() == FsErrorKind::NotFound => {
            report.steps.push(RecoveryStep::OwnAnchorRemoved);
        }
        Err(_) => {
            report.lock_left = Some(format!("{}/{LOCK_NAME}", input.dir_path));
        }
    }
}

fn build_recovery_observed<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    run: &RunId,
    t: i64,
    seq: i64,
    intent_id: &RecordId,
    intent: &ReceiptRetention,
) -> (ReceiptRetention, bool) {
    if let Some(ref subjects) = intent.subjects {
        let (outcomes, _listings) = lookup_subjects(fs, dir, subjects);
        (
            ReceiptRetention {
                event: String::from("receipt.retention"),
                t,
                seq,
                run: String::from(run.as_str()),
                phase: ReceiptRetentionPhase::Observed,
                pass: None,
                policy: None,
                custody: None,
                subjects: None,
                subject_count: None,
                persisted: None,
                of: Some(intent_id.clone()),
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
            },
            false,
        )
    } else {
        // Invariant 11: a counts-only intent cannot be recovered into subjects; every subject is
        // settled as `unknown`.
        let count = intent.subject_count.unwrap_or(0);
        (
            ReceiptRetention {
                event: String::from("receipt.retention"),
                t,
                seq,
                run: String::from(run.as_str()),
                phase: ReceiptRetentionPhase::Observed,
                pass: None,
                policy: None,
                custody: None,
                subjects: None,
                subject_count: None,
                persisted: None,
                of: Some(intent_id.clone()),
                outcomes: None,
                absent_count: Some(0),
                present_count: Some(0),
                unknown_count: Some(count),
                schema: SchemaRef {
                    id: String::from(ReceiptRetention::SCHEMA_ID),
                    version: String::from(ReceiptRetention::SCHEMA_VERSION),
                },
                producer: crate::write::placeholder_producer(),
                extra: Map::default(),
            },
            true,
        )
    }
}

fn record_id_of(record: &ReceiptRetention) -> RecordId {
    RecordId {
        run: record.run.clone(),
        seq: record.seq,
        extra: Map::default(),
    }
}

fn read_and_parse_receipt<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    anchor_file: &str,
    receipt_file: &str,
) -> Result<ParsedReceipt, ObstructionKind> {
    let bytes = match fs.read_in(dir, receipt_file) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == FsErrorKind::NotFound => {
            return Err(ObstructionKind::ReceiptMissing {
                anchor_file: String::from(anchor_file),
                receipt_file: String::from(receipt_file),
            });
        }
        Err(e) => {
            return Err(ObstructionKind::ReceiptUnreadable {
                anchor_file: String::from(anchor_file),
                receipt_file: String::from(receipt_file),
                kind: e.kind(),
            });
        }
    };
    parse_receipt_bytes(anchor_file, receipt_file, &bytes)
}

/// Parses complete, newline-terminated JSONL lines of a receipt file.
///
/// A torn final line (without a trailing `\n`) is ignored as no record per spec §5.4 and Table 5c.
fn parse_receipt_bytes(
    anchor_file: &str,
    receipt_file: &str,
    bytes: &[u8],
) -> Result<ParsedReceipt, ObstructionKind> {
    let mut intended = Vec::new();
    let mut observed = Vec::new();

    // Only consider bytes up to and including the last '\n'; any trailing partial line is ignored.
    let Some(last_nl) = bytes.iter().rposition(|&b| b == b'\n') else {
        return Ok(ParsedReceipt { intended, observed });
    };
    let complete = bytes.get(..=last_nl).unwrap_or(&[]);
    let text = core::str::from_utf8(complete).map_err(|_| ObstructionKind::ReceiptMalformed {
        anchor_file: String::from(anchor_file),
        receipt_file: String::from(receipt_file),
        reason: String::from("not valid UTF-8"),
    })?;

    for raw_line in text.split('\n') {
        if raw_line.is_empty() {
            continue;
        }
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        let value: Value = from_line(line).map_err(|e| ObstructionKind::ReceiptMalformed {
            anchor_file: String::from(anchor_file),
            receipt_file: String::from(receipt_file),
            reason: format!("invalid JSON line: {e:?}"),
        })?;
        let is_retention = value
            .get("event")
            .and_then(Value::as_str)
            .is_some_and(|ev| ev == "receipt.retention");
        if !is_retention {
            continue;
        }
        let record: ReceiptRetention =
            from_line(line).map_err(|e| ObstructionKind::ReceiptMalformed {
                anchor_file: String::from(anchor_file),
                receipt_file: String::from(receipt_file),
                reason: format!("invalid receipt.retention record: {e:?}"),
            })?;
        if record.schema.id != ReceiptRetention::SCHEMA_ID
            || record.schema.version != ReceiptRetention::SCHEMA_VERSION
        {
            return Err(ObstructionKind::ReceiptMalformed {
                anchor_file: String::from(anchor_file),
                receipt_file: String::from(receipt_file),
                reason: format!(
                    "unsupported receipt.retention schema: id={:?}, version={:?}",
                    record.schema.id, record.schema.version
                ),
            });
        }
        if let Err(reason) = validate_retention_bounds(&record) {
            return Err(ObstructionKind::ReceiptMalformed {
                anchor_file: String::from(anchor_file),
                receipt_file: String::from(receipt_file),
                reason,
            });
        }
        match record.phase {
            ReceiptRetentionPhase::Intended => intended.push(record),
            ReceiptRetentionPhase::Observed => observed.push(record),
        }
    }

    Ok(ParsedReceipt { intended, observed })
}

/// Validates integer bounds of a `parley-vous.receipt.retention` 1.0.0 record against the schema
/// (matching `read::bounds`).
fn validate_retention_bounds(record: &ReceiptRetention) -> Result<(), String> {
    let check = |field: &str, value: i64, min: i64| -> Result<(), String> {
        if !(min..=MAX_INTEGER).contains(&value) {
            return Err(format!(
                "receipt.retention field {field} out of bounds: {value} (expected {min}..={MAX_INTEGER})"
            ));
        }
        Ok(())
    };
    check("t", record.t, 0)?;
    check("seq", record.seq, 1)?;
    if let Some(pid) = record.producer.pid {
        check("producer.pid", pid, 0)?;
    }
    if let Some(subject_count) = record.subject_count {
        check("subject_count", subject_count, 1)?;
    }
    if let Some(ref of) = record.of {
        check("of.seq", of.seq, 0)?;
    }
    if let Some(absent_count) = record.absent_count {
        check("absent_count", absent_count, 0)?;
    }
    if let Some(present_count) = record.present_count {
        check("present_count", present_count, 0)?;
    }
    if let Some(unknown_count) = record.unknown_count {
        check("unknown_count", unknown_count, 0)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
