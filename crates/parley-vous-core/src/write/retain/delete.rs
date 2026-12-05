//! This module owns how retention deletes a bundle it has chosen, bound to the very files whose
//! owner it checked, and how a later pass recovers what an interrupted one left aside (spec §5.1).
//!
//! # Quarantine names
//!
//! Checking a file by name and then deleting it by name leaves a window in which another file
//! can take the name. So retention first moves the bundle aside, each part in one atomic
//! no-replace rename beneath the held directory ([`Filesystem::rename_in`]), to a name no other
//! program can know or plant: `.retention-<token>-<stem>.held` for the receipt `<stem>.jsonl`,
//! and `.retention-<token>-<stem>.sidecars` for its sidecar directory `<stem>`, where `<token>`
//! is 128 bits from the randomness port as 32 lowercase hexadecimal digits, shared by the two
//! parts of one bundle. A quarantine name never ends in `.jsonl`, so no retention and no reader
//! takes it for a receipt, and it names the original, so the original name can always be given
//! back. Recovery admits only a name of exactly this shape whose stem is a run id
//! ([`RunId::parse`]): any other `.retention-*` entry is not this module's, and is never
//! renamed.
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
//! **The ownership rule.** Sidecars ever return to the stem, in a rollback here or in recovery
//! below, only behind the receipt of their own run: its first line is the protocol's
//! `receipt.head`, its `run` is the stem and its `tool` this tool's.
//!
//! # Recovery
//!
//! Before it scans, every pass that holds the lock gives back what an earlier one left under
//! quarantine names, in the reverse of the order they were moved aside, without replacing
//! anything, and **never deletes any of it**. After a stop at any step the state is one of:
//!
//! | Left | Means | Recovery |
//! | --- | --- | --- |
//! | `.sidecars` only, `<stem>.jsonl` the receipt of the run `<stem>` (its head's `run` is the stem, its `tool` this tool's) | stopped between the two moves | sidecars to `<stem>` if it is free |
//! | `.sidecars` and `.held` | stopped after both moves, before the receipt was deleted | the receipt to `<stem>.jsonl` if free, then the sidecars to `<stem>` if free and the restored receipt is the run `<stem>`'s; else they stay stranded |
//! | `.held` only | the bundle had no sidecars | the receipt to `<stem>.jsonl` if free |
//! | `.sidecars` only, and no such receipt at `<stem>.jsonl` | the receipt was deleted, and the name may be another run's | nothing: stranded |
//!
//! The receipt goes back before its sidecars, so its name is held while they return to the
//! stem, and sidecars go back only behind the receipt of their own run, by one rule for every
//! case: the receipt's first line is the protocol's `receipt.head` (by the reader's identity
//! rule, so not a tool's record under that event), its `run` is the stem and its `tool` this
//! tool's. A tool name alone does not identify it, since another run of the tool may hold the
//! name, and a receipt given back from `.held` may have been replaced before it was moved aside.
//! (A run id is unique with high probability, not by enforcement: the parent module's "Threat
//! model".) Whatever cannot go back stays
//! under its quarantine name and is reported as stranded. Entries are grouped by token and
//! stem, so each bundle has its own decision. A dry run runs this same recovery on an overlay
//! (the parent module's rule 11), so it moves nothing on the host.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use super::candidates::{
    Judgement, Seen, SidecarName, eligible, head_is_of_run, head_tool, judge, observe, sidecar_name,
};
use super::{Recovery, RetentionOutcome, Stop, StopAt, StrandCause, Stranded};
use crate::port::{DirHandle, EntryKind, Filesystem, FsErrorKind, Randomness, UnixNanos};
use crate::write::line::RunId;

/// The prefix of every quarantine name.
const QUARANTINE_PREFIX: &str = ".retention-";

/// The suffix of a quarantined receipt.
const HELD: &str = ".held";

/// The suffix of a quarantined sidecar directory.
const SIDECARS: &str = ".sidecars";

/// The digits of a token.
const HEX: &[u8; 16] = b"0123456789abcdef";

/// How many digits a token has: 128 bits.
const TOKEN_DIGITS: usize = 32;

/// What deleting needs to know of the run: where, whose receipts, and the filesystem's time to
/// judge a receipt's age by.
pub(super) struct Deleting<'a> {
    pub(super) dir: DirHandle,
    pub(super) dir_path: &'a str,
    pub(super) tool: &'a str,
    pub(super) reference: Option<UnixNanos>,
}

/// What became of the bundles chosen for deletion.
#[derive(Default)]
struct Tally {
    receipts: Vec<String>,
    unfinished: Vec<String>,
    left: Vec<String>,
    spared: Vec<String>,
    stranded: Vec<Stranded>,
}

/// The quarantine names of one bundle, and the names they stand for.
struct Bundle {
    receipt: String,
    stem: String,
    held: String,
    sidecars: String,
}

impl Bundle {
    fn new(receipt: &str, token: &str) -> Self {
        let stem = receipt.strip_suffix(".jsonl").unwrap_or(receipt);
        Self {
            receipt: String::from(receipt),
            stem: String::from(stem),
            held: alloc::format!("{QUARANTINE_PREFIX}{token}-{stem}{HELD}"),
            sidecars: alloc::format!("{QUARANTINE_PREFIX}{token}-{stem}{SIDECARS}"),
        }
    }
}

/// What became of one bundle the pass tried to delete.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    ) -> RetentionOutcome {
        let mut tally = Tally::default();
        let mut excess = excess;
        let (mut removed, mut eligible, mut in_flight, mut unconfirmed) =
            (0_u64, 0_u64, 0_u64, 0_u64);
        let mut stopped = None;
        for candidate in candidates {
            if removed >= excess {
                break;
            }
            let judgement = match judge(fs, self.dir, self.tool, candidate, self.reference) {
                Ok(judgement) => judgement,
                Err(kind) => {
                    stopped = Some(stop(StopAt::Judgment, kind));
                    break;
                }
            };
            match judgement {
                Judgement::Eligible => {
                    eligible = eligible.saturating_add(1);
                    match self.delete_one(fs, randomness, candidate, &mut tally) {
                        Fate::Removed => removed = removed.saturating_add(1),
                        Fate::Kept => {}
                        Fate::Lost => excess = excess.saturating_sub(1),
                        Fate::Stopped(at) => {
                            stopped = Some(at);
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
            }
        }
        if eligible == 0 && stopped.is_none() {
            return if unconfirmed == 0 {
                RetentionOutcome::InFlight { counted }
            } else {
                RetentionOutcome::NoneConfirmed {
                    counted,
                    in_flight,
                    unconfirmed,
                }
            };
        }
        RetentionOutcome::Deleted {
            counted,
            receipts: tally.receipts,
            unfinished: tally.unfinished,
            left: tally.left,
            spared: tally.spared,
            stopped,
            stranded: tally.stranded,
        }
    }

    fn delete_one<F: Filesystem, R: Randomness>(
        &self,
        fs: &mut F,
        randomness: &mut R,
        decided: &Seen,
        tally: &mut Tally,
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
        match head_tool(fs, self.dir, &decided.name) {
            Err(kind) => return quarantine(kind),
            Ok(owner) if owner.as_deref() != Some(self.tool) => return Fate::Lost,
            Ok(_) => {}
        }
        let bundle = Bundle::new(&decided.name, &token(randomness));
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
                Ok(())
            };
            return match (e.kind(), rollback) {
                (FsErrorKind::NotFound, Ok(())) => Fate::Lost,
                // The rollback's error, else the rename's.
                (_, Err(kind)) | (kind, Ok(())) => quarantine(kind),
            };
        }
        match self.check_held(fs, decided, &bundle) {
            Err(kind) => {
                // Not a confirmed state: put it back, by the ownership rule, and stop.
                let _ = self.give_back(fs, &bundle, has_sidecars, &mut tally.stranded);
                return quarantine(kind);
            }
            Ok(Some(ours)) => {
                return match self.give_back(fs, &bundle, has_sidecars, &mut tally.stranded) {
                    Err(kind) => quarantine(kind),
                    Ok(_) if ours => Fate::Kept,
                    Ok(_) => Fate::Lost,
                };
            }
            Ok(None) => {}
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
            // Kept whole, under its own names again where they are free.
            let receipt_back = self.give_back(fs, bundle, has_sidecars, &mut tally.stranded);
            let at = if receipt_back == Ok(true) {
                &bundle.receipt
            } else {
                &bundle.held
            };
            tally.left.push(alloc::format!("{}/{at}", self.dir_path));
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
    ) -> Result<bool, FsErrorKind> {
        let receipt_back = give_name_back(fs, self.dir, &bundle.held, &bundle.receipt, stranded)?;
        if has_sidecars {
            if receipt_back {
                self.return_sidecars(fs, bundle, &bundle.receipt, stranded)?;
            } else {
                stranded.push(Stranded {
                    receipt: bundle.stem.clone(),
                    quarantined_as: bundle.sidecars.clone(),
                    cause: StrandCause::OwnershipUnconfirmed,
                });
            }
        }
        Ok(receipt_back)
    }

    /// Puts the bundle's sidecars back at its stem behind the receipt now at `receipt_at`, by
    /// the one ownership rule recovery uses ([`head_is_of_run`]): only when that receipt is
    /// confirmed the run's own. Otherwise they stay under their quarantine name, reported with
    /// the cause: ownership unconfirmed, the receipt could not be inspected (a host error,
    /// returned), or the stem was taken.
    fn return_sidecars<F: Filesystem>(
        &self,
        fs: &mut F,
        bundle: &Bundle,
        receipt_at: &str,
        stranded: &mut Vec<Stranded>,
    ) -> Result<(), FsErrorKind> {
        let strand = |cause| Stranded {
            receipt: bundle.stem.clone(),
            quarantined_as: bundle.sidecars.clone(),
            cause,
        };
        match head_is_of_run(fs, self.dir, receipt_at, self.tool, &bundle.stem) {
            Ok(true) => {
                give_name_back(fs, self.dir, &bundle.sidecars, &bundle.stem, stranded)?;
                Ok(())
            }
            Ok(false) => {
                stranded.push(strand(StrandCause::OwnershipUnconfirmed));
                Ok(())
            }
            Err(kind) => {
                stranded.push(strand(StrandCause::InspectionFailed));
                Err(kind)
            }
        }
    }

    /// Checks the file under `.held` against the decision: `None` when it is the receipt
    /// decided on (this tool's head, the same length and time, still eligible), `Some(ours)`
    /// when it is confirmed not (with whether it is still this tool's receipt), or a host
    /// error's kind.
    fn check_held<F: Filesystem>(
        &self,
        fs: &F,
        decided: &Seen,
        bundle: &Bundle,
    ) -> Result<Option<bool>, FsErrorKind> {
        let Some(now) = observe(fs, self.dir, &bundle.held)? else {
            return Ok(Some(false));
        };
        let ours = head_tool(fs, self.dir, &bundle.held)?.as_deref() == Some(self.tool);
        if !ours {
            return Ok(Some(false));
        }
        let same = now.len == decided.len && now.modified == decided.modified;
        if same && eligible(fs, self.dir, &now, self.reference)? {
            Ok(None)
        } else {
            Ok(Some(true))
        }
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
    let strand = |cause| Stranded {
        receipt: String::from(name),
        quarantined_as: String::from(quarantine),
        cause,
    };
    match fs.rename_in(dir, quarantine, name) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == FsErrorKind::AlreadyExists => {
            stranded.push(strand(StrandCause::NameTaken));
            Ok(false)
        }
        Err(e) if e.kind() == FsErrorKind::NotFound => Ok(false),
        Err(e) => {
            stranded.push(strand(StrandCause::HostError));
            Err(e.kind())
        }
    }
}

/// Gives back, without replacing anything, what earlier passes left under quarantine names
/// beneath the held directory, and deletes none of it. See the module's "Recovery". Entries are
/// grouped by token and stem, so each bundle has its own decision. A host error, the listing's
/// included, ends recovery with the recovery so far and the stop, and the pass stops before its
/// scan.
pub(super) fn recover<F: Filesystem>(
    fs: &mut F,
    dir: DirHandle,
    tool: &str,
) -> Result<Recovery, (Recovery, Stop)> {
    let mut recovery = Recovery::default();
    let mut names = match fs.list_dir_in(dir, "") {
        Ok(names) => names,
        Err(e) => return Err((recovery, stop(StopAt::Recovery, e.kind()))),
    };
    names.sort_unstable_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    // One pass over the entries, grouped by (token, stem): each bundle its own decision.
    let mut bundles: BTreeMap<(&str, &str), Aside<'_>> = BTreeMap::new();
    for part in names.iter().filter_map(|name| parse(name)) {
        let bundle = bundles.entry((part.token, part.stem)).or_default();
        if part.held {
            bundle.held = Some(part);
        } else {
            bundle.sidecars = Some(part);
        }
    }
    let mut stopped = None;
    for bundle in bundles.values() {
        if let Err(kind) = recover_bundle(fs, dir, tool, bundle, &mut recovery) {
            stopped = Some(stop(StopAt::Recovery, kind));
            break;
        }
    }
    recovery
        .restored
        .sort_unstable_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    match stopped {
        None => Ok(recovery),
        Some(at) => Err((recovery, at)),
    }
}

/// The parts of one bundle left aside under one token and stem.
#[derive(Default)]
struct Aside<'a> {
    held: Option<Part<'a>>,
    sidecars: Option<Part<'a>>,
}

/// Recovers the parts of one bundle, in the reverse of the order they were moved aside: the
/// receipt, then its sidecars, which go back only behind the receipt of their own run. A host
/// error is returned, with the part it left stranded.
fn recover_bundle<F: Filesystem>(
    fs: &mut F,
    dir: DirHandle,
    tool: &str,
    bundle: &Aside<'_>,
    recovery: &mut Recovery,
) -> Result<(), FsErrorKind> {
    let mut move_back = |fs: &mut F, part: &Part<'_>| -> Result<bool, FsErrorKind> {
        let original = part.original();
        let back = give_name_back(fs, dir, part.name, &original, &mut recovery.stranded)?;
        if back {
            recovery.restored.push(original);
        }
        Ok(back)
    };
    // The receipt the sidecars would follow: the one just given back from `.held`, or, with
    // none aside, the one at its name. The receipt goes back first, whatever it is: its name is
    // its own.
    let owner = match &bundle.held {
        Some(part) => move_back(fs, part)?.then(|| part.original()),
        None => bundle
            .sidecars
            .as_ref()
            .map(|part| alloc::format!("{}.jsonl", part.stem)),
    };
    let Some(part) = &bundle.sidecars else {
        return Ok(());
    };
    // One rule for every branch: sidecars go back only behind the receipt of their own run (its
    // head's `run` is the stem, its `tool` this tool's), since a run id is unique with high
    // probability and a tool name is not. A receipt replaced before it was moved aside is given
    // its name back, alone.
    let theirs = match owner {
        None => Ok(false),
        Some(at) => head_is_of_run(fs, dir, &at, tool, part.stem),
    };
    match theirs {
        Ok(true) => {
            move_back(fs, part)?;
        }
        Ok(false) => recovery
            .stranded
            .push(part.stranded(StrandCause::OwnershipUnconfirmed)),
        Err(kind) => {
            recovery
                .stranded
                .push(part.stranded(StrandCause::InspectionFailed));
            return Err(kind);
        }
    }
    Ok(())
}

/// One part of a bundle under its quarantine name.
struct Part<'a> {
    name: &'a str,
    token: &'a str,
    stem: &'a str,
    /// The receipt (`.held`), or its sidecar directory (`.sidecars`).
    held: bool,
}

/// The parts of a quarantine name, or `None` for any other name.
fn parse(name: &str) -> Option<Part<'_>> {
    let rest = name.strip_prefix(QUARANTINE_PREFIX)?;
    let token = rest.get(..TOKEN_DIGITS)?;
    if !token.bytes().all(|b| HEX.contains(&b)) {
        return None;
    }
    let rest = rest.get(TOKEN_DIGITS..)?.strip_prefix('-')?;
    let (stem, held) = match rest.strip_suffix(HELD) {
        Some(stem) => (stem, true),
        None => (rest.strip_suffix(SIDECARS)?, false),
    };
    // Only what this module generates: a 32-digit lowercase token and a run id.
    RunId::parse(stem)?;
    Some(Part {
        name,
        token,
        stem,
        held,
    })
}

impl Part<'_> {
    /// The name it stands for: `<stem>.jsonl` for a receipt, `<stem>` for its sidecars.
    fn original(&self) -> String {
        if self.held {
            alloc::format!("{}.jsonl", self.stem)
        } else {
            String::from(self.stem)
        }
    }

    fn stranded(&self, cause: StrandCause) -> Stranded {
        Stranded {
            receipt: self.original(),
            quarantined_as: String::from(self.name),
            cause,
        }
    }
}

/// A token only this call knows: 128 bits from the randomness port, as lowercase hexadecimal.
fn token<R: Randomness>(randomness: &mut R) -> String {
    let mut bytes = [0_u8; 16];
    randomness.fill(&mut bytes);
    let mut token = String::with_capacity(TOKEN_DIGITS);
    for byte in bytes {
        for nibble in [byte >> 4, byte & 0x0f] {
            token.push(char::from(
                HEX.get(usize::from(nibble)).copied().unwrap_or(b'0'),
            ));
        }
    }
    token
}
