//! This module owns how retention deletes a bundle it has chosen, bound to the very files whose
//! owner it checked, and how a later pass recovers what an interrupted one left aside (spec §5.1).
//!
//! # Quarantine names
//!
//! Checking a file by name and then deleting it by name leaves a window in which another file
//! can take the name. So retention first moves the bundle aside, each part in one atomic
//! no-replace rename beneath the held directory ([`Filesystem::rename_in`]), to a name no other
//! program can know or plant: `.retention-<token>-<stem>.held` for the receipt `<stem>.jsonl`,
//! and `.retention-<token>-<stem>-<owner>.sidecars` for its sidecar directory `<stem>`, where
//! `<token>` is 128 bits from the randomness port as 32 lowercase hexadecimal digits, shared by
//! the two parts of one bundle, and `<owner>` is the first 16 lowercase hexadecimal digits of
//! the SHA-256 of the exact bytes of the receipt's first line, taken when it is moved aside.
//! Once the receipt is deleted nothing else records whose the sidecars were, and run ids are
//! unique only with high probability, so the name carries a digest of that very receipt's head:
//! another receipt, of another tool or of the same tool and run id, has another head. A quarantine name never ends in
//! `.jsonl`, so no retention and no reader takes it for a receipt, and it names the original,
//! so the original name can always be given back. Recovery admits only a name of exactly this
//! shape whose stem is a run id ([`RunId::parse`](crate::write::RunId::parse)): any other
//! `.retention-*` entry is not this module's, and is never renamed.
//!
//! # Deleting one bundle
//!
//! A pass deletes only while it holds the retention lock (the parent module's rule 4), so no
//! other pass moves, restores or deletes beneath the directory at the same time.
//!
//! 1. What is at the stem is looked at: nothing there is no sidecars, a directory (not a link)
//!    is the sidecar directory, and anything else spares the whole bundle, with neither name
//!    touched. The sidecar directory is moved to its `.sidecars` name, and what moved is looked
//!    at again: anything but a directory goes back, and the bundle is spared. On an error nothing
//!    moved and nothing is deleted. Then the receipt is moved to its `.held` name; if it cannot
//!    be, the sidecars go back to the stem behind the receipt still at its name, by the ownership
//!    rule below. Sidecars first: while they sit at the stem the receipt holds its name, so a
//!    new receipt cannot take the name and find old sidecars there.
//! 2. The file under the `.held` name is checked: this tool's head, the length and time of the
//!    decision, still eligible. A file that fails goes back under its name, and its sidecars
//!    behind it by the ownership rule, never replacing anything; a part that cannot go back, or
//!    sidecars whose receipt is not their run's, is left under its quarantine name and reported
//!    with both names ([`Stranded`]), never deleted.
//! 3. The receipt is deleted under its `.held` name; one that cannot be is moved back, then its
//!    sidecars by the ownership rule, and kept whole. Then the sidecar directory is deleted under
//!    its `.sidecars` name, **never by the original stem**, which a new receipt may own by then.
//!    What cannot be deleted of it stays under that name and is reported.
//!
//! **The ownership rule.** Sidecars ever return to the stem only alongside the very receipt
//! they were moved aside with: in a rollback here, behind the receipt this pass moved; in
//! recovery below, only behind the `.held` receipt quarantined with them under the same token,
//! given back first. In both cases the receipt's first line must have the digest their
//! quarantine name records, whatever tool runs the pass. Sidecars whose receipt is not
//! quarantined with them are never restored automatically (recovery below).
//!
//! **The final check.** Just before the deletion, under the quarantine names, the receipt must
//! be the one decided on (its first line's digest the one taken before the move, its length and
//! time those of the decision, still eligible) and nothing may be back at its stem. Its writer
//! may have resumed: a writer makes a new sidecar at the stem first and appends to its receipt
//! after, so the stem reoccupied is the first sign. On any disagreement the receipt goes back,
//! nothing is deleted, and the old sidecars, which cannot return to a stem their own run has
//! reoccupied, stay under their quarantine name, stranded as `WriterResumed`, reported in the
//! step, and never deleted: both directories are the run's evidence, and merging them is an
//! operator's task, a known case.
//!
//! # Recovery
//!
//! Before it scans, every pass that holds the lock gives back what an earlier one left under
//! quarantine names, in the reverse of the order they were moved aside, without replacing
//! anything, and **never deletes any of it**. After a stop at any step the state is one of:
//!
//! | Left | Means | Recovery |
//! | --- | --- | --- |
//! | `.sidecars` only, the receipt still at `<stem>.jsonl` | stopped between the two moves | nothing: stranded as `ReceiptNotQuarantined`, for an operator |
//! | `.sidecars` and `.held` | stopped after both moves, before the receipt was deleted | the receipt to `<stem>.jsonl` if free, then the sidecars to `<stem>` if free and the restored receipt's first line has their digest; else they stay stranded |
//! | `.held` only | the bundle had no sidecars | the receipt to `<stem>.jsonl` if free |
//! | `.sidecars` only, and no receipt at `<stem>.jsonl` | the receipt was deleted, or the name is another's | nothing: stranded as `ReceiptNotQuarantined` |
//!
//! The receipt goes back before its sidecars, so its name is held while they return to the
//! stem, and sidecars go back only alongside their own `.held` receipt, by one rule: the
//! restored receipt's first line is the protocol's `receipt.head` and its exact bytes have the
//! digest their quarantine name records. Sidecars alone under their token are never restored:
//! once their receipt is not quarantined with them, no receipt at the name can prove they are
//! its own, since two invocations can write byte-identical heads with the same run id (run ids
//! are unique only with high probability). They are stranded as `ReceiptNotQuarantined`, kept,
//! and left for an operator to merge. flyingrobots/parley-vous#362, refusing run-id reuse,
//! would let this case be resolved automatically.
//! A stem where recovery leaves
//! anything stranded is a conflict: the decision spares every bundle there (`conflicted`),
//! since what is at the stem may not be its sidecars.
//! (A run id is unique with high probability, not by enforcement: the parent module's "Threat
//! model".) Whatever cannot go back stays
//! under its quarantine name and is reported as stranded. Entries are grouped by token and
//! stem, so each bundle has its own decision. A dry run runs this same recovery on an overlay
//! (the parent module's rule 11), so it moves nothing on the host.

use alloc::string::String;
use alloc::vec::Vec;

use super::candidates::{
    Judgement, ReadScanCache, Seen, SidecarName, eligible, head_digest, judge, observe,
    reads_in_flight_in_dirs, sidecar_name,
};
use super::head::{HeadRead, read_head, read_identity};
use super::{EligibleBy, Owner, RetentionOutcome, Stop, StopAt, StrandCause, Stranded};
use crate::port::{DirHandle, EntryKind, Filesystem, FsErrorKind, Randomness, UnixNanos};

mod names;
mod recover;

use names::{Bundle, Part, parse, token};

pub(crate) use names::{
    quarantined_receipt_parts, quarantined_receipt_stem, quarantined_sidecars_matches,
    quarantined_stem,
};
pub(super) use recover::recover;

/// What deleting needs to know of the run: where, whose receipts, the run's own receipt name,
/// and the filesystem's time to judge a receipt's age by.
pub(super) struct Deleting<'a> {
    pub(super) dir: DirHandle,
    pub(super) dir_path: &'a str,
    pub(super) owner: Owner<'a>,
    /// The run's own receipt file name: never a read in flight to defer to.
    pub(super) own: &'a str,
    /// The other receipt directory for this working directory, when present.
    pub(super) peer: Option<DirHandle>,
    pub(super) reference: Option<UnixNanos>,
    /// The stems where recovery left something stranded: no bundle there is deleted.
    pub(super) conflicts: &'a [String],
}

/// What became of the bundles chosen for deletion.
#[derive(Default)]
struct Tally {
    receipts: Vec<String>,
    unfinished: Vec<String>,
    left: Vec<String>,
    spared: Vec<String>,
    conflicted: Vec<String>,
    stranded: Vec<Stranded>,
    /// Why each in `receipts` could be deleted.
    routes: Vec<EligibleBy>,
    /// The receipts whose head could no longer be judged at the decision or the check: kept,
    /// still counted, and reported.
    unjudged: Vec<String>,
}

/// What the check under the quarantine name found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Held {
    /// The receipt decided on, still eligible: it may be deleted.
    Decided,
    /// Not it, or no longer eligible; `ours` when it is still this tool's receipt.
    Other { ours: bool },
    /// Its head can no longer be judged: it may still be this tool's.
    Unjudged,
}

/// What a rollback gave back: whether the receipt went back under its name, whether its
/// sidecars went back to the stem, and the first host error met, if any.
#[derive(Debug, Default, Clone, Copy)]
struct GivenBack {
    receipt: bool,
    sidecars: bool,
    error: Option<FsErrorKind>,
}

/// What became of one bundle the pass tried to delete.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Fate {
    /// Its receipt was removed.
    Removed,
    /// It is confirmed still this tool's receipt, kept: spared, changed, or put back after its
    /// check.
    Kept,
    /// It is confirmed gone, or confirmed no longer this tool's: it no longer counts.
    Lost,
    /// A host error stopped the pass. The bundle's receipt may already be gone (the outcome
    /// lists it as unfinished).
    Stopped(Stop),
    /// A reader's pass found these reads in flight under the quarantine name (the parent
    /// module's rule 15): the bundle went back, and the pass deletes nothing more.
    Deferred(Vec<String>),
}

/// A stop at `at` on a host error of `kind`.
const fn stop(at: StopAt, kind: FsErrorKind) -> Stop {
    Stop { at, kind }
}

impl Deleting<'_> {
    /// Walks `candidates`, oldest first, judging each at its decision and deleting each that
    /// may be, until as many receipts are removed as the count is still exceeded by, or the
    /// candidates run out. Only a confirmed state changes the excess: a candidate confirmed gone
    /// or no longer this tool's no longer counts, so the excess shrinks with it, and the pass
    /// never deletes below the count; one spared, changed or put back still counts, and the next
    /// eligible one takes its place. A host error, at the judgment or while quarantining or
    /// deleting a bundle, stops the pass (after the rollback its step needs): no later bundle is
    /// touched, so a live pass never deletes one a dry run did not list. With nothing eligible
    /// and no stop, it says whether every candidate was in flight.
    pub(super) fn delete<F: Filesystem, R: Randomness>(
        &self,
        fs: &mut F,
        randomness: &mut R,
        candidates: &[Seen],
        excess: u64,
        counted: u64,
        read_cache: &mut ReadScanCache,
    ) -> (RetentionOutcome, Vec<String>) {
        let mut tally = Tally::default();
        let mut excess = excess;
        let (mut removed, mut eligible, mut in_flight, mut unconfirmed) =
            (0_u64, 0_u64, 0_u64, 0_u64);
        let mut stopped = None;
        let mut deferred = None;
        for candidate in candidates {
            if removed >= excess {
                break;
            }
            let judgement = match judge(fs, self.dir, self.owner, candidate, self.reference) {
                Ok(judgement) => judgement,
                Err(kind) => {
                    stopped = Some(stop(StopAt::Judgment, kind));
                    break;
                }
            };
            match judgement {
                Judgement::Eligible(route) => {
                    eligible = eligible.saturating_add(1);
                    let stem = candidate
                        .name
                        .strip_suffix(".jsonl")
                        .unwrap_or(&candidate.name);
                    if self.conflicts.iter().any(|conflict| conflict == stem) {
                        // Still this tool's, so it still counts; the next one takes its place.
                        tally.conflicted.push(candidate.name.clone());
                        continue;
                    }
                    match self.delete_one(fs, randomness, candidate, &mut tally, read_cache) {
                        Fate::Removed => {
                            removed = removed.saturating_add(1);
                            tally.routes.push(route);
                        }
                        Fate::Kept => {}
                        Fate::Lost => excess = excess.saturating_sub(1),
                        Fate::Stopped(at) => {
                            stopped = Some(at);
                            break;
                        }
                        Fate::Deferred(active) => {
                            deferred = Some(active);
                            break;
                        }
                    }
                }
                Judgement::InFlight => in_flight = in_flight.saturating_add(1),
                Judgement::Changed => unconfirmed = unconfirmed.saturating_add(1),
                Judgement::Gone => {
                    unconfirmed = unconfirmed.saturating_add(1);
                    excess = excess.saturating_sub(1);
                }
                // It may still be this tool's: it still counts, and the next one takes its
                // place.
                Judgement::Unjudged => {
                    unconfirmed = unconfirmed.saturating_add(1);
                    tally.unjudged.push(candidate.name.clone());
                }
            }
        }
        let unjudged = core::mem::take(&mut tally.unjudged);
        if let Some(active) = deferred {
            let outcome = RetentionOutcome::Deferred {
                counted,
                active,
                receipts: tally.receipts,
            };
            return (outcome, unjudged);
        }
        if eligible == 0 && stopped.is_none() {
            let outcome = if unconfirmed == 0 {
                RetentionOutcome::InFlight { counted }
            } else {
                RetentionOutcome::NoneConfirmed {
                    counted,
                    in_flight,
                    unconfirmed,
                }
            };
            return (outcome, unjudged);
        }
        let outcome = RetentionOutcome::Deleted {
            counted,
            routes: tally.routes,
            receipts: tally.receipts,
            unfinished: tally.unfinished,
            left: tally.left,
            spared: tally.spared,
            conflicted: tally.conflicted,
            stopped,
            stranded: tally.stranded,
        };
        (outcome, unjudged)
    }

    fn delete_one<F: Filesystem, R: Randomness>(
        &self,
        fs: &mut F,
        randomness: &mut R,
        decided: &Seen,
        tally: &mut Tally,
        read_cache: &mut ReadScanCache,
    ) -> Fate {
        let quarantine = |kind| Fate::Stopped(stop(StopAt::Quarantine, kind));
        // It moved since the decision, or another tool's file is at the name: not ours to touch.
        // This is only a filter; the check that binds is the one under the quarantine name.
        match observe(fs, self.dir, &decided.name) {
            Err(kind) => return quarantine(kind),
            Ok(None) => return Fate::Lost,
            Ok(Some(now)) if now != *decided => return Fate::Kept,
            Ok(Some(_)) => {}
        }
        // Its first line's digest, taken here, ties its sidecars to this very receipt.
        let digest = match read_identity(fs, self.dir, &decided.name) {
            Err(kind) => return quarantine(kind),
            Ok(Some(identity)) if self.owner.owns(&identity) => identity.digest,
            Ok(_) => return Fate::Lost,
        };
        let bundle = Bundle::new(&decided.name, &token(randomness), &digest);
        // Only a directory at the stem is the bundle's sidecar directory. A file, a link or
        // anything else there spares the whole bundle, and neither name is touched.
        let has_sidecars = match sidecar_name(fs, self.dir, &bundle.stem) {
            Err(kind) => return quarantine(kind),
            Ok(SidecarName::Absent) => false,
            Ok(SidecarName::Directory) => true,
            Ok(SidecarName::Stranger) => {
                tally.spared.push(bundle.receipt);
                return Fate::Kept;
            }
        };
        // The sidecars first: while they still sit at the stem the receipt holds its name, so no
        // new receipt can take the name and find them there. On an error nothing moved.
        if has_sidecars {
            if let Err(e) = fs.rename_in(self.dir, &bundle.stem, &bundle.sidecars) {
                return quarantine(e.kind());
            }
            if let Some(fate) = self.check_moved_sidecars(fs, &bundle, tally) {
                return fate;
            }
        }
        if let Err(e) = fs.rename_in(self.dir, &bundle.receipt, &bundle.held) {
            // The receipt never moved: its sidecars go back to the stem it still holds, by the
            // ownership rule. A receipt confirmed gone is lost; anything else stops the pass.
            let rollback = if has_sidecars {
                self.return_sidecars(fs, &bundle, &bundle.receipt, &mut tally.stranded)
            } else {
                Ok(true)
            };
            return match (e.kind(), rollback) {
                (FsErrorKind::NotFound, Ok(_)) => Fate::Lost,
                // The rollback's error, else the rename's.
                (_, Err(kind)) | (kind, Ok(_)) => quarantine(kind),
            };
        }
        match self.check_held(fs, decided, &bundle) {
            Err(kind) => {
                // Not a confirmed state: put it back, by the ownership rule, and stop.
                let _ = self.give_back(fs, &bundle, has_sidecars, &mut tally.stranded);
                return quarantine(kind);
            }
            Ok(Held::Other { ours }) => {
                let back = self.give_back(fs, &bundle, has_sidecars, &mut tally.stranded);
                return match back.error {
                    Some(kind) => quarantine(kind),
                    None if ours => Fate::Kept,
                    None => Fate::Lost,
                };
            }
            Ok(Held::Unjudged) => {
                // It may still be this tool's: put back, still counted, and reported.
                let back = self.give_back(fs, &bundle, has_sidecars, &mut tally.stranded);
                tally.unjudged.push(decided.name.clone());
                return match back.error {
                    Some(kind) => quarantine(kind),
                    None => Fate::Kept,
                };
            }
            Ok(Held::Decided) => {}
        }
        // Rule 15: a read that started since the decision may have listed this receipt. Under
        // the quarantine name, just before the deletion, a reader's pass looks again, and gives
        // the bundle back if one is in flight.
        if self.owner.reads {
            let active = match reads_in_flight_in_dirs(
                fs,
                self.dir,
                self.own,
                self.peer,
                self.reference,
                read_cache,
            ) {
                Ok(active) => active,
                Err(kind) => {
                    let _ = self.give_back(fs, &bundle, has_sidecars, &mut tally.stranded);
                    return quarantine(kind);
                }
            };
            if !active.is_empty() {
                let back = self.give_back(fs, &bundle, has_sidecars, &mut tally.stranded);
                return match back.error {
                    Some(kind) => quarantine(kind),
                    None => Fate::Deferred(active),
                };
            }
        }
        self.remove_bundle(fs, &bundle, has_sidecars, tally)
    }

    /// Looks again at what moved to the sidecars' quarantine name: `None` when it is the
    /// directory looked at, else the bundle's fate. A confirmed stranger goes back where it was
    /// and spares the bundle; an entry that cannot be looked at stays quarantined, reported,
    /// and stops the pass.
    fn check_moved_sidecars<F: Filesystem>(
        &self,
        fs: &mut F,
        bundle: &Bundle,
        tally: &mut Tally,
    ) -> Option<Fate> {
        match fs.metadata_in(self.dir, &bundle.sidecars) {
            Ok(meta) if !meta.is_link() && meta.kind() == EntryKind::Directory => None,
            Ok(_) => Some(
                match give_name_back(
                    fs,
                    self.dir,
                    &bundle.sidecars,
                    &bundle.stem,
                    &mut tally.stranded,
                ) {
                    Ok(_) => {
                        tally.spared.push(bundle.receipt.clone());
                        Fate::Kept
                    }
                    Err(kind) => Fate::Stopped(stop(StopAt::Quarantine, kind)),
                },
            ),
            Err(e) => {
                tally.stranded.push(Stranded {
                    receipt: bundle.stem.clone(),
                    quarantined_as: bundle.sidecars.clone(),
                    cause: StrandCause::InspectionFailed,
                });
                Some(Fate::Stopped(stop(StopAt::Quarantine, e.kind())))
            }
        }
    }

    /// Deletes the receipt under its quarantine name, then its sidecars under theirs. A receipt
    /// that cannot be removed goes back with its sidecars (by the ownership rule) and stops the
    /// pass; sidecars that cannot be wholly removed stay under their quarantine name and stop it.
    fn remove_bundle<F: Filesystem>(
        &self,
        fs: &mut F,
        bundle: &Bundle,
        has_sidecars: bool,
        tally: &mut Tally,
    ) -> Fate {
        // `NotFound` is a confirmed state: it is gone already.
        if let Err(e) = fs.remove_in(self.dir, &bundle.held)
            && e.kind() != FsErrorKind::NotFound
        {
            // Kept whole, under its own names again where they are free; each part is reported
            // where it is now.
            let back = self.give_back(fs, bundle, has_sidecars, &mut tally.stranded);
            let receipt_at = if back.receipt {
                &bundle.receipt
            } else {
                &bundle.held
            };
            tally
                .left
                .push(alloc::format!("{}/{receipt_at}", self.dir_path));
            if has_sidecars {
                let sidecars_at = if back.sidecars {
                    &bundle.stem
                } else {
                    &bundle.sidecars
                };
                tally
                    .left
                    .push(alloc::format!("{}/{sidecars_at}", self.dir_path));
            }
            tally.unfinished.push(bundle.receipt.clone());
            return Fate::Stopped(stop(StopAt::Deletion, e.kind()));
        }
        if has_sidecars
            && let Err(e) = fs.remove_dir_all_in(self.dir, &bundle.sidecars)
            && e.kind() != FsErrorKind::NotFound
        {
            // Never moved back to the stem, which a new receipt may own by now.
            tally
                .left
                .push(alloc::format!("{}/{}", self.dir_path, bundle.sidecars));
            tally.unfinished.push(bundle.receipt.clone());
            return Fate::Stopped(stop(StopAt::Deletion, e.kind()));
        }
        tally.receipts.push(bundle.receipt.clone());
        Fate::Removed
    }

    /// Moves the bundle's parts back under their own names, the receipt first and its sidecars
    /// only behind it, if it went back and is the run's own; each part that cannot go back is
    /// stranded with its cause. Says whether the receipt went back, or the kind of the host
    /// error that refused a rename or an inspection.
    fn give_back<F: Filesystem>(
        &self,
        fs: &mut F,
        bundle: &Bundle,
        has_sidecars: bool,
        stranded: &mut Vec<Stranded>,
    ) -> GivenBack {
        let mut back = GivenBack::default();
        match give_name_back(fs, self.dir, &bundle.held, &bundle.receipt, stranded) {
            Ok(receipt) => back.receipt = receipt,
            Err(kind) => back.error = Some(kind),
        }
        if !has_sidecars {
            return back;
        }
        if back.receipt {
            match self.return_sidecars(fs, bundle, &bundle.receipt, stranded) {
                Ok(sidecars) => back.sidecars = sidecars,
                Err(kind) => back.error = back.error.or(Some(kind)),
            }
        } else {
            stranded.push(Stranded {
                receipt: bundle.stem.clone(),
                quarantined_as: bundle.sidecars.clone(),
                cause: StrandCause::OwnershipUnconfirmed,
            });
        }
        back
    }

    /// Puts the bundle's sidecars back at its stem behind the receipt now at `receipt_at`, by
    /// the one ownership rule recovery uses: only when that receipt's first line has the digest
    /// taken when the bundle was moved aside. Otherwise they stay under their quarantine name,
    /// reported with the cause: ownership unconfirmed, the receipt could not be inspected (a host
    /// error, returned), or the stem was reoccupied by its resumed writer.
    fn return_sidecars<F: Filesystem>(
        &self,
        fs: &mut F,
        bundle: &Bundle,
        receipt_at: &str,
        stranded: &mut Vec<Stranded>,
    ) -> Result<bool, FsErrorKind> {
        let strand = |cause| Stranded {
            receipt: bundle.stem.clone(),
            quarantined_as: bundle.sidecars.clone(),
            cause,
        };
        match head_digest(fs, self.dir, receipt_at) {
            Ok(Some(digest)) if digest == bundle.owner => give_name_back_or(
                fs,
                self.dir,
                &bundle.sidecars,
                &bundle.stem,
                stranded,
                StrandCause::WriterResumed,
            ),
            Ok(_) => {
                stranded.push(strand(StrandCause::OwnershipUnconfirmed));
                Ok(false)
            }
            Err(kind) => {
                stranded.push(strand(StrandCause::InspectionFailed));
                Err(kind)
            }
        }
    }

    /// Checks the file under `.held` against the decision ([`Held`]): it is the receipt decided
    /// on when its first line's digest is the one taken before the move, its length and time are
    /// the same, it is still eligible (an `end` of its own run, or idle), and nothing is back at
    /// its stem. A host error's kind is returned.
    fn check_held<F: Filesystem>(
        &self,
        fs: &F,
        decided: &Seen,
        bundle: &Bundle,
    ) -> Result<Held, FsErrorKind> {
        let Some(now) = observe(fs, self.dir, &bundle.held)? else {
            return Ok(Held::Other { ours: false });
        };
        let identity = match read_head(fs, self.dir, &bundle.held)? {
            HeadRead::Head(identity) => identity,
            HeadRead::NotHead => return Ok(Held::Other { ours: false }),
            HeadRead::Unjudged => return Ok(Held::Unjudged),
        };
        // The very receipt decided on: its first line's digest is the one taken before the
        // move. Another head under the name, of this tool or another, is not it.
        if identity.digest != bundle.owner {
            return Ok(Held::Other {
                ours: self.owner.owns(&identity),
            });
        }
        let same = now.len == decided.len && now.modified == decided.modified;
        if !same || eligible(fs, self.dir, &now, &identity.run, self.reference)?.is_none() {
            return Ok(Held::Other { ours: true });
        }
        // Its writer may have resumed: it makes a new sidecar at the stem before it appends, so
        // anything now at the stem means the run is alive, and nothing is deleted.
        if sidecar_name(fs, self.dir, &bundle.stem)? != SidecarName::Absent {
            return Ok(Held::Other { ours: true });
        }
        Ok(Held::Decided)
    }
}

/// Renames `quarantine` back to `name`, never replacing anything. `Ok(true)` when it went back;
/// `Ok(false)` when its name is taken (stranded, `NameTaken`) or it is confirmed gone; a host
/// error strands it (`HostError`) and is returned.
fn give_name_back<F: Filesystem>(
    fs: &mut F,
    dir: DirHandle,
    quarantine: &str,
    name: &str,
    stranded: &mut Vec<Stranded>,
) -> Result<bool, FsErrorKind> {
    give_name_back_or(fs, dir, quarantine, name, stranded, StrandCause::NameTaken)
}

/// [`give_name_back`], with `taken` the cause recorded when the name is taken.
fn give_name_back_or<F: Filesystem>(
    fs: &mut F,
    dir: DirHandle,
    quarantine: &str,
    name: &str,
    stranded: &mut Vec<Stranded>,
    taken: StrandCause,
) -> Result<bool, FsErrorKind> {
    let strand = |cause| Stranded {
        receipt: String::from(name),
        quarantined_as: String::from(quarantine),
        cause,
    };
    match fs.rename_in(dir, quarantine, name) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == FsErrorKind::AlreadyExists => {
            stranded.push(strand(taken));
            Ok(false)
        }
        Err(e) if e.kind() == FsErrorKind::NotFound => Ok(false),
        Err(e) => {
            stranded.push(strand(StrandCause::HostError));
            Err(e.kind())
        }
    }
}
