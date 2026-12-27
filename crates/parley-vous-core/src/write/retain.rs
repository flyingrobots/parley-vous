//! This module owns retention (spec §5.1): which of a tool's receipt bundles a run deletes, how it
//! deletes them, and the `receipt.step` that records the decision.
//!
//! A run calls [`Run::retain`](crate::write::Run::retain) once its head is written. The rules, in
//! the order they are applied:
//!
//! 1. **Only beneath the held directory.** Retention lists, looks at, reads and deletes through
//!    the receipt directory the run has held open since placement
//!    ([`Filesystem::open_dir`]), never by path, and never through a link: a name that is a link
//!    is not a receipt, and a link, a file or anything but a directory at a sidecar name spares
//!    the whole bundle, untouched (rule 9). A host that cannot hold the directory open has no
//!    retention ([`NotRetained::NoHeldDirectory`]).
//! 2. **Only after a head the receipt took whole.** A head whose append failed, or was cut
//!    short, declares nothing in the receipt, and the receipt cannot record a deletion
//!    ([`NotRetained::HeadNotInReceipt`]).
//! 3. **Only what the run declared.** A deletion is a bookkeeping effect (spec §4.3): the head
//!    must declare `{"op":"delete"}` with a `scope` that is the receipt directory or a directory
//!    above it, compared component by component. Otherwise nothing is deleted
//!    ([`NotRetained::Undeclared`]).
//! 4. **One pass at a time, fail safe.** A pass that may act first takes an exclusive lock,
//!    `.retention.lock` beneath the receipt directory, by an exclusive create. If it is there,
//!    the pass does nothing, recovery included, and says so ([`NotRetained::Locked`]); a lock is
//!    never broken or aged out, so one left by a pass that stopped (a crash) disables retention
//!    there until a person removes it, once no retention pass is running ("Removing an
//!    abandoned lock", below). The pass removes its lock when it is done, on every path; one it
//!    cannot remove is reported ([`Retained::lock_left`]).
//! 5. **Only this tool's receipts.** Only a name of the shape this writer gives a receipt is a
//!    candidate: a run id ([`RunId::parse`](crate::write::RunId::parse)) and `.jsonl`; the lock,
//!    a quarantine name and any other name never are. Such a file counts when its first line is
//!    the protocol's `receipt.head` by the reader's identity rule (`read::identity`): its event
//!    is `receipt.head` and its `_schema.id`, when that is a string, is exactly the shipped one;
//!    with no string `_schema.id` (absent, `null` or not a string) the event alone decides. Its
//!    `tool` must be this run's, exactly as its head publishes it (`/tool` is never scrubbed, so
//!    a secret that overlaps the name does not change whose a receipt is). The same rule decides
//!    an `end`. The first line is read in bounded memory, whatever its length: whole when it is
//!    at most 64 KiB, and otherwise by the writer's line contract (identity in its first 64 KiB,
//!    `_schema` last; the `head` module and `write::build_head`), and the whole line is
//!    validated in bounded memory by the reader's line rules and integer rules (spec §1.5: a valid
//!    line, nothing beyond the reader's limits, the envelope's `t` and `seq`, and the shipped
//!    head's integer fields when `_schema` is exactly that pair; not full schema validation).
//!    Only a head that passes, with a string `run` and a `seq`, is evidence of ownership: an empty file, a first line that is not one, is not a head, or is a
//!    long one out of the contract, is not this tool's and is never counted or deleted. A head
//!    longer than 64 MiB, or with more member names open at once than [`HEAD_MEMBER_BUDGET`], is
//!    not judged: it may be this tool's, so it is never counted or deleted, and it is reported
//!    ([`Retained::unjudged`], a step of its own). A head counted at the scan that can no longer
//!    be judged at the decision or the final check is kept, never deleted, and still counts; it
//!    is reported apart ([`Retained::unjudged_counted`]). A scope redacted in its `op` or
//!    `scope` authorizes nothing; a secret in another member of the entry changes nothing.
//! 6. **Never this run's own receipt, and never one in flight.** The run's own receipt counts
//!    toward the policy and is never a candidate. A receipt whose last line is not a
//!    newline-terminated `end` of its own run (its `run` is the head's), valid by the reader's
//!    line rules (`read::scan_line`: a line that repeats a member name is no `end`), is spared
//!    until it has gone unmodified for more than 24 hours, by
//!    **the filesystem's clock**: the age is the run's own receipt's modification time less the
//!    candidate's, both stamped by the host that holds them, so a clock port that believes it is
//!    years ahead cannot expire a receipt another run is still writing
//!    (flyingrobots/parley-vous#208). When the run's own receipt cannot be looked at, no
//!    incomplete receipt is deleted.
//! 7. **Oldest first, by the core's own order, until the excess is removed.** Candidates are
//!    ordered by modification time, then by name in byte order, whatever order the host listed
//!    them in, and walked oldest first until as many receipts as the count is exceeded by are
//!    removed or the candidates run out: one spared, stranded or not confirmed does not use up
//!    the quota, and the next eligible one goes in its place. With none eligible, the outcome is
//!    `InFlight` only when every candidate was in flight; when some changed, went or were no
//!    longer this tool's after the scan it is `NoneConfirmed`, with both counts. **The floor is
//!    the scan's**: the count is taken once, from the scan, and only what the pass confirms
//!    changes it. A cooperating writer that removes its own receipt after the scan (its run
//!    abandoned, `Run::abort`) can leave fewer than the count once the pass is done; retention
//!    never deletes a receipt it has not confirmed eligible, and does not coordinate with
//!    writers beyond the lock between passes. This is within the cooperating-writers model.
//! 8. **Re-read at the decision, and bound to the files checked at the deletion.** The age, the
//!    `end` and the owner are read at the decision, not at the scan, and a receipt whose length
//!    or modification time moved since the scan is skipped, never re-placed in the order, so
//!    oldest first holds: its run may be alive (flyingrobots/parley#112).
//!    To delete, the sidecar directory and then the receipt are moved, each in one atomic
//!    no-replace rename beneath the held directory ([`Filesystem::rename_in`]), to quarantine
//!    names that carry 128 random bits and the original name
//!    (`.retention-<token>-<stem>.held` and `.retention-<token>-<stem>-<owner>.sidecars`, the
//!    owner being the digest of the receipt's first line taken before the move); the receipt is
//!    checked under its quarantine name and deleted only if it passes, and the sidecars only
//!    under theirs, never by the original stem, which a new receipt may own by then. Another
//!    file put at the name at any moment is either not moved, or moved, found wanting and moved
//!    back; a part whose name was taken meanwhile is left under its quarantine name, never
//!    deleted, and reported with both names ([`Stranded`]). A host without an atomic rename
//!    beneath a handle deletes nothing. The details are in the `delete` module.
//! 9. **Receipt, then sidecars.** A bundle is deleted in steps, not atomically: a stop between
//!    them leaves what rule 10 recovers or reports. Only a directory at the stem, not a link and
//!    not a file, is the bundle's sidecar directory: anything else there spares the whole bundle, untouched, and it
//!    is reported (`spared`); what was moved aside is looked at again, and anything but that
//!    directory goes back. The receipt is deleted first, then its sidecar directory. A receipt
//!    that cannot be removed goes back under its own name where it is free, and its sidecars
//!    behind it by the ownership rule (the `delete` module); a sidecar directory that cannot be wholly removed stays under its quarantine
//!    name and is reported.
//! 10. **Recovery before the scan.** A pass that holds the lock first gives back what an
//!     interrupted pass left under quarantine names, the receipt before its sidecars, never
//!     replacing anything and never deleting any of it ([`Recovery`]); the `delete` module's
//!     table says what each leftover means and what becomes of it.
//! 11. **A dry run is the live pass on an overlay, and mutates nothing** (spec §4.3). It is a
//!     dry run when the bootstrap line or the head says so, whichever does. The very code of a
//!     live pass (the lock, recovery, the decision, the deletions) runs against an overlay of the
//!     host's filesystem (the `overlay` module) that reads through to the host and keeps every
//!     change to itself, so nothing reaches the host and the dry run decides as a live pass from
//!     the same state would: a lock held on the host makes it `Locked`, and a host that says it
//!     has no atomic rename or contained directory removal beneath a handle
//!     ([`Filesystem::supports_rename_in`], [`Filesystem::supports_remove_dir_all_in`]) makes
//!     both `Unsupported`. What that pass did is reported as what would be done: `WouldDelete`,
//!     and steps that say "would restore" and "would delete". The parity is of decisions: the
//!     overlay cannot see a write the host would fail at the time (a full disk, a permission
//!     changed later). Such a failure stops a live pass (rule 13), so it can only make a live
//!     pass do less than the dry run said, never something else.
//! 12. **A recovery that meets a host error stops the pass before its scan**, its listing's
//!     included: nothing is scanned or deleted ([`RetentionOutcome::Stopped`]), and the lock is
//!     released.
//! 13. **A host error stops the pass.** A host error at any step (recovery, the scan, a
//!     judgment, a bundle's quarantine or check, its deletion) ends the pass after the rollback
//!     its step needs, the ownership rule still applying: no later scan, judgment or deletion is
//!     made, and the outcome says where and the error's kind (`Stopped`, or the `stopped` of
//!     `Deleted` or, for a dry run, `WouldDelete`, whose step then says it could not determine
//!     what else it would do). A moved sidecar entry that cannot be looked at stays quarantined and is
//!     reported. A confirmed condition (a bundle spared, a receipt changed, gone or no longer
//!     this tool's) does not stop the pass. The excess is recomputed as the pass goes: a receipt
//!     confirmed gone or no longer this tool's no longer counts, so the pass never deletes below
//!     the count.
//! 14. **A host error is never a confirmed state.** Every read and write in recovery, the scan,
//!     a judgment, a quarantine check and a deletion has one of three results: a confirmed state
//!     (there, this tool's, another's, gone by `NotFound`, eligible), an expected refusal where
//!     the port documents one (`AlreadyExists` for a name taken, `NotFound` for a name gone), or
//!     an unexpected host error. Only a confirmed state changes the excess or a bundle's fate;
//!     an unexpected host error is never read as "not ours", "gone", "kept" or "in flight", and
//!     stops the pass (rule 13). A stranded entry says which it was
//!     ([`StrandCause`]): its name taken, its ownership unconfirmed, an inspection failed, a
//!     host error refusing its rename back, its writer resumed, or its receipt not quarantined
//!     with it.
//! 15. **A reader's pass never deletes beneath a read in flight** (flyingrobots/parley-vous#435).
//!     A pass of the reads scope (`Retention::reads_by_count`, a reader's retention of its own
//!     receipts) counts and deletes only this tool's recorded reads (`read::is_recorded_read`),
//!     never a tool's receipt or a run of the reader's that is not a read. A read lists the
//!     directory and then reads what it listed, so the pass looks for a read in flight (a receipt
//!     whose head is a recorded read of any reader, other than the run's own, that is not
//!     eligible by rule 6) at the decision, and defers when it finds one, deleting nothing
//!     ([`RetentionOutcome::Deferred`]); and again under the quarantine name, just before each
//!     deletion, giving the receipt back under its own name when a read started meanwhile. A
//!     read that lists a receipt the pass then sets aside finds it under its quarantine name
//!     (`read::read_receipt_file`), or back under its own.
//!
//! The lock is between retention passes only. No lock between a running program and retention
//! is defined, and the window it leaves is accepted (spec §5.1).
//!
//! # Threat model
//!
//! The owner's ruling of 2026-12-04: retention is built for **cooperating writers**.
//!
//! It **does** defend against concurrent cooperating writers (runs of this tool and of others
//! appending to and creating receipts beside it) and concurrent retention passes, crashes at any
//! step, partial operations, ambiguous filesystem outcomes and ordinary host errors. Against
//! them it preserves foreign receipts and sidecars, never overwrites anything during recovery,
//! spares evidence on any ownership conflict or uncertainty it detects, mutates nothing on the
//! host in a dry run, and keeps the secure-path precondition on the receipt directory
//! ([`Filesystem::creates_anchored`]).
//!
//! It does **not** defend against deliberate interference by the same user or by root, such as
//! an actor that swaps a receipt file between two system calls in the receipt directory. The
//! secure-path rule already limits that directory to this user and root, and such an actor
//! could delete the receipts outright. This is a stated boundary, not a weakened guarantee:
//! races between cooperating programs stay in scope.
//!
//! It also does not rest on, or claim, more than the following:
//!
//! - **Run ids are unique with high probability, not by enforcement.** A run id is a ULID, a
//!   millisecond time and 80 random bits, so two runs sharing one is improbable but possible.
//!   Retention identifies a run's receipt by its head's `run` and `tool` together, and is not an
//!   enforced ownership invariant.
//! - **A bundle is not deleted atomically.** It goes in steps: the sidecars aside, the receipt
//!   aside, the receipt deleted, the sidecars deleted. A stop between steps leaves parts under
//!   quarantine names, which the next pass recovers or reports, and never deletes.
//! - **No durability is claimed across a crash.** No step is synced to disk (the port promises
//!   no `fsync`, spec §5.4). A crash can lose a rename or a removal the host had not yet made
//!   durable; recovery handles what it finds on disk afterwards.
//!
//! # Removing an abandoned lock
//!
//! A `.retention.lock` left by a pass that stopped disables retention in its directory until a
//! person removes it, and removing it is safe only when **no retention pass is running** there.
//! The lock holds the receipt file name of the run whose pass took it (`<run>.jsonl`), so an
//! operator confirms that run is over before removing it: its receipt ends with an `end` line,
//! or no process of the program that wrote it is running. Any program whose receipts are in the
//! directory may take the lock, so confirm too that no such program is running a pass (none of
//! its runs started in the directory is still live). Then remove the file; the next pass
//! recovers whatever the stopped one left under quarantine names.

use alloc::string::String;
use alloc::vec::Vec;
use core::num::NonZeroU64;

mod anchor;
mod candidates;
mod custody_gate;
mod delete;
mod head;
mod history_invariants;
mod json_check;
mod overlay;
mod recovery;
mod step;
mod witnessed;
pub(crate) use delete::{
    quarantined_receipt_parts, quarantined_receipt_stem, quarantined_sidecars_matches,
    quarantined_stem,
};
pub(crate) use step::unjudged_step;

use candidates::{ReadScanCache, Scan, Seen, observe, reads_in_flight_in_dirs, scan};
use delete::Deleting;
use overlay::Overlay;

use serde_json::Value;

use crate::port::{Access, DirHandle, Filesystem, FsErrorKind, Randomness};
use crate::write::head::Head;
use crate::write::line::Line;
use crate::write::place::Place;
use crate::write::refusal::Refusal;

/// How long an incomplete receipt must have gone unmodified before retention may delete it, in
/// nanoseconds: 24 hours (spec §5.1). A receipt unmodified for exactly this long is spared.
pub const INCOMPLETE_GRACE_NANOS: i64 = 24 * 60 * 60 * 1_000_000_000;

/// A retention policy (spec §5.1): keep at most `count` of this tool's receipts in its receipt
/// directory, the run's own included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Retention {
    count: NonZeroU64,
    scope: Scope,
}

/// Which receipts a policy counts and deletes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scope {
    /// Every receipt of this tool.
    Tool,
    /// Only this tool's recorded reads (`read::is_recorded_read`): a reader's retention of its
    /// own receipts (flyingrobots/parley-vous#435). A pass of this scope defers while any read
    /// is in flight in the directory, whichever reader made it (rule 15).
    Reads,
}

impl Retention {
    /// Keep at most `count` receipts of this tool.
    pub const fn by_count(count: NonZeroU64) -> Self {
        Self {
            count,
            scope: Scope::Tool,
        }
    }

    /// Keep at most `count` of this tool's recorded reads, and touch no other receipt
    /// (`read::ReaderRetention`).
    pub(crate) const fn reads_by_count(count: NonZeroU64) -> Self {
        Self {
            count,
            scope: Scope::Reads,
        }
    }

    /// How many receipts of this tool are kept.
    pub const fn count(self) -> NonZeroU64 {
        self.count
    }

    /// Which receipts the policy counts and deletes.
    pub(crate) const fn scope(self) -> Scope {
        self.scope
    }
}

/// Whose receipts a pass counts and may delete: `tool`'s, and of those only its recorded reads
/// when `reads`.
#[derive(Debug, Clone, Copy)]
struct Owner<'a> {
    tool: &'a str,
    reads: bool,
}

impl Owner<'_> {
    /// Whether the receipt whose head is `head` is one this pass counts and may delete.
    fn owns(self, head: &head::HeadIdentity) -> bool {
        head.tool == self.tool && (!self.reads || head.read)
    }
}

/// Why retention did nothing: it could not, or it was not allowed to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum NotRetained {
    /// The receipt directory is not held open ([`Filesystem::creates_anchored`] is false), so
    /// nothing can be deleted beneath it without resolving a path again.
    NoHeldDirectory,
    /// The head declares no `delete` bookkeeping whose scope covers the receipt directory.
    Undeclared,
    /// The head did not reach the receipt whole, so no deletion is declared there, and the
    /// receipt cannot record one.
    HeadNotInReceipt,
    /// Another retention pass holds the lock (`.retention.lock` beneath the receipt directory).
    /// A lock is never broken or aged out: one a crashed pass left disables retention there until
    /// a person removes it, once no retention pass is running (the module's "Removing an
    /// abandoned lock").
    Locked,
    /// The lock could not be taken for another reason: the pass does nothing.
    LockFailed,
    /// The host does not support a write retention needs beneath the held directory
    /// ([`Filesystem::supports_rename_in`], [`Filesystem::supports_remove_dir_all_in`]).
    Unsupported,
}

/// What retention decided and did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RetentionOutcome {
    /// Nothing was counted or deleted, and why.
    NotPerformed(NotRetained),
    /// This tool's receipts (`counted`, the run's own included) are within the count: nothing was
    /// deleted and no decision is recorded.
    WithinCount {
        /// This tool's receipts in the directory.
        counted: u64,
    },
    /// The count is exceeded, but every receipt past it is still in flight: nothing was deleted.
    InFlight {
        /// This tool's receipts in the directory.
        counted: u64,
    },
    /// The count is exceeded, but no receipt past it was confirmed for deletion at the decision,
    /// and not all because they are in flight: some changed, went, or were no longer this tool's
    /// after the scan. Nothing was deleted.
    NoneConfirmed {
        /// This tool's receipts in the directory.
        counted: u64,
        /// The candidates still in flight.
        in_flight: u64,
        /// The candidates that changed, went or were no longer this tool's after the scan.
        unconfirmed: u64,
    },
    /// A dry run: nothing was deleted, and `receipts` would have been.
    WouldDelete {
        /// This tool's receipts in the directory.
        counted: u64,
        /// The receipt file names, oldest first.
        receipts: Vec<String>,
        /// Why each in `receipts` could be deleted, in the same order.
        routes: Vec<EligibleBy>,
        /// The receipt file names a live pass would spare: something other than a directory is
        /// at their sidecar name.
        spared: Vec<String>,
        /// The receipt file names a live pass would spare for a recovery conflict at their
        /// stem.
        conflicted: Vec<String>,
        /// The host error that stopped the simulated pass, if one did: what it would do past
        /// that point could not be determined.
        stopped: Option<Stop>,
    },
    /// A host error stopped the pass before it deleted anything: in recovery or the scan.
    Stopped(Stop),
    /// A reader's pass (rule 15) found a read in flight in the directory, so it deleted nothing
    /// more: at the decision, or under a quarantine name, where what it set aside went back.
    Deferred {
        /// This reader's read receipts in the directory.
        counted: u64,
        /// The receipt file names of the reads in flight, in byte order.
        active: Vec<String>,
        /// The receipt file names whose bundles the pass deleted before it found the read,
        /// oldest first: usually none.
        receipts: Vec<String>,
    },
    /// Bundles were deleted.
    Deleted {
        /// This tool's receipts in the directory.
        counted: u64,
        /// The receipt file names whose bundles are wholly gone, oldest first.
        receipts: Vec<String>,
        /// Why each in `receipts` could be deleted, in the same order.
        routes: Vec<EligibleBy>,
        /// The receipt file names whose deletion began and did not finish: the receipt could not
        /// be removed (its sidecars are kept), or its sidecar directory could not be wholly
        /// removed.
        unfinished: Vec<String>,
        /// The absolute path of every part of an unfinished bundle that may remain: the receipt,
        /// or its sidecar directory.
        left: Vec<String>,
        /// The receipt file names whose sidecar name holds something other than a directory (a
        /// file, a link): the whole bundle is spared, and nothing at either name is touched.
        spared: Vec<String>,
        /// The receipt file names spared because recovery left a conflict at their stem
        /// (something of theirs could not be given back there): the stem is not theirs to
        /// delete.
        conflicted: Vec<String>,
        /// The host error that stopped the pass, if one did: no later bundle was touched.
        stopped: Option<Stop>,
        /// Files retention moved aside to check and found were not this tool's eligible receipt,
        /// and could not move back because their name was taken meanwhile: each is left, never
        /// deleted, under its quarantine name.
        stranded: Vec<Stranded>,
    },
}

/// A file retention moved aside, found it must not delete, and could not give its name back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stranded {
    /// The name it had, beneath the receipt directory.
    pub receipt: String,
    /// The name it is left under, beneath the receipt directory.
    pub quarantined_as: String,
    /// Why it was not given its name back.
    pub cause: StrandCause,
}

/// Why a quarantined entry stays under its quarantine name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum StrandCause {
    /// Its name was taken meanwhile: the rename back refused to replace what is there.
    NameTaken,
    /// Sidecars whose receipt is not confirmed as their run's: none is at the name, or the one
    /// there is another run's or another tool's.
    OwnershipUnconfirmed,
    /// It, or the receipt it would go back behind, could not be looked at: a host error.
    InspectionFailed,
    /// The rename back failed with a host error.
    HostError,
    /// The receipt is the run's own and it went back, but its writer resumed meanwhile and made
    /// a new sidecar directory at the stem: the old sidecars stay aside, both are evidence, and
    /// merging them is an operator's task.
    WriterResumed,
    /// Sidecars whose receipt was not quarantined with them (no `.held` under their token):
    /// whose they are cannot be proven, since two invocations can write byte-identical heads
    /// with the same run id, so they are never restored automatically and are left for an
    /// operator.
    ReceiptNotQuarantined,
}

/// Why a receipt could be deleted (spec §5.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EligibleBy {
    /// It is complete: its last line is a newline-terminated `end`, valid by the reader's rules.
    Completed,
    /// It is incomplete (its last line is whole and not a valid `end`) and has gone unmodified for more
    /// than 24 hours by the filesystem's clock: its run is treated as crashed.
    Idle,
    /// Its last line is longer than retention reads to verify an `end`, or beyond the reader's
    /// limits (nested deeper than it reads, a lone surrogate escape), so whether it is complete is
    /// not known; it has gone unmodified for more than 24 hours by its modification
    /// time, which alone makes it eligible.
    IdleCompletionUnverified,
}

/// Where a host error stopped a pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum StopAt {
    /// Giving back what an interrupted pass left aside.
    Recovery,
    /// Listing and reading this tool's receipts.
    Scan,
    /// Looking at a candidate again at its decision.
    Judgment,
    /// Moving a bundle aside, or checking it under its quarantine name.
    Quarantine,
    /// Deleting a bundle under its quarantine names.
    Deletion,
}

/// A host error that stopped a pass (rule 13): where, and its kind. No later scan, judgment or
/// deletion was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stop {
    /// The step it stopped at.
    pub at: StopAt,
    /// The error's kind, as the host reported it.
    pub kind: FsErrorKind,
}

/// A `receipt.step` the run built, and whether the receipt took it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepWritten {
    /// The step's line.
    pub line: Line,
    /// Whether the receipt took the line: false when the receipt's sink failed, before or while
    /// it was written, so the decision is not recorded there.
    pub in_receipt: bool,
}

/// What [`Run::retain`](crate::write::Run::retain) came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Retained {
    /// What was decided and done.
    pub outcome: RetentionOutcome,
    /// The `receipt.step` that records the decision, or why it could not be written; `None` when
    /// there was no decision to record ([`RetentionOutcome::WithinCount`]).
    pub step: Option<Result<StepWritten, Refusal>>,
    /// What the pass did with files an earlier, interrupted pass left under quarantine names,
    /// before it scanned.
    pub recovery: Recovery,
    /// The `receipt.step` that records the recovery, or why it could not be written; `None` when
    /// there was nothing to recover.
    pub recovery_step: Option<Result<StepWritten, Refusal>>,
    /// The absolute path of the lock this pass took and could not remove: retention stays
    /// disabled there until a person removes it, once no retention pass is running.
    pub lock_left: Option<String>,
    /// The receipts whose first line the scan could not judge (longer than 64 MiB, or more
    /// member names open at once than [`HEAD_MEMBER_BUDGET`]): each is spared, never counted
    /// or deleted.
    pub unjudged: Vec<String>,
    /// The receipts this tool's at the scan, so counted, whose first line could no longer be
    /// judged at the decision or the final check: each is kept, never deleted, and still counts
    /// toward the policy. If it had been moved aside, retention attempts to put it back under its
    /// name; when that fails (the name was taken meanwhile, or a host error), it stays under its
    /// quarantine name, which the outcome's `stranded` entries give. This list names it by its
    /// original name either way.
    pub unjudged_counted: Vec<String>,
    /// The `receipt.step` that records the receipts not judged, or why it could not be written;
    /// `None` when every receipt was judged.
    pub unjudged_step: Option<Result<StepWritten, Refusal>>,
}

/// The most member names retention tracks at once, across the objects open in a head line, to
/// judge whether it repeats one; a head that needs more is not judged.
pub const HEAD_MEMBER_BUDGET: usize = json_check::MAX_MEMBERS;

/// What retention did with files an earlier pass left under quarantine names: none is ever
/// deleted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Recovery {
    /// The names given back, beneath the receipt directory.
    pub restored: Vec<String>,
    /// Those whose name is taken: each is left under its quarantine name.
    pub stranded: Vec<Stranded>,
    /// A dry run: nothing was moved, and `restored` and `stranded` say what a pass would do.
    pub dry_run: bool,
}

/// What a run's head declared that retention needs: whose receipts count, whether this is a dry
/// run, and the `delete` scopes of its bookkeeping.
#[derive(Debug, Clone, Default)]
pub(crate) struct Declared {
    /// Set only for a head the receipt took whole: until then nothing is declared there.
    in_receipt: bool,
    tool: String,
    dry_run: bool,
    delete_scopes: Vec<String>,
    /// The `append` and `create` scopes: the history stream is written only under both (spec §8).
    append_scopes: Vec<String>,
    create_scopes: Vec<String>,
}

/// Whether the head's record of its effects' replacements touched the declaration of the
/// bookkeeping entry at `index`: the entry itself, its `op` or its `scope`. A replacement in
/// another member of the entry leaves the declaration as it was.
fn redacted_entry(redacted: &[String], index: usize) -> bool {
    let entry = alloc::format!("/effects/bookkeeping/{index}");
    redacted.iter().any(|pointer| {
        pointer == &entry
            || pointer.strip_prefix(entry.as_str()).is_some_and(|rest| {
                ["/op", "/scope"].iter().any(|member| {
                    rest == *member
                        || rest
                            .strip_prefix(member)
                            .is_some_and(|deeper| deeper.starts_with('/'))
                })
            })
    })
}

impl Declared {
    /// What `head` declares, once the receipt took it whole. Its `tool` is the identity the head
    /// publishes: the writer writes `/tool` as declared, never scrubbed, and so does every other
    /// writer's head, so ownership is compared with exactly that text.
    pub(crate) fn of(head: &Head) -> Self {
        let body = head.record().body();
        let tool = body
            .get("tool")
            .and_then(Value::as_str)
            .map_or_else(String::new, String::from);
        let dry_run = body.get("dry_run") == Some(&Value::Bool(true));
        Self {
            in_receipt: true,
            tool,
            dry_run,
            delete_scopes: scopes_of(head, "delete"),
            append_scopes: scopes_of(head, "append"),
            create_scopes: scopes_of(head, "create"),
        }
    }

    /// Makes this a dry run: the bootstrap line announced one, whatever the head says.
    pub(crate) fn announce_dry_run(&mut self) {
        self.dry_run = true;
    }

    /// Whether the receipt took the head whole: only then does it declare anything.
    pub(crate) fn in_receipt(&self) -> bool {
        self.in_receipt
    }

    /// Whether this is a dry run, by the bootstrap line or the head.
    pub(crate) fn dry_run(&self) -> bool {
        self.dry_run
    }

    /// Whether a declared `delete` scope covers `dir`: the scope is absolute and names `dir` or a
    /// directory above it, by whole components.
    pub(crate) fn covers(&self, dir: &str) -> bool {
        self.delete_scopes
            .iter()
            .any(|scope| scope_covers(scope, dir))
    }

    /// Whether a declared `append` scope and a declared `create` scope both cover `path`, as
    /// [`Declared::covers`] compares: the history stream appends to its segment and creates it
    /// when it is missing.
    pub(crate) fn covers_append_and_create(&self, path: &str) -> bool {
        let covered = |scopes: &[String]| scopes.iter().any(|scope| scope_covers(scope, path));
        covered(&self.append_scopes) && covered(&self.create_scopes)
    }
}

/// The scopes of the head's bookkeeping entries of `op`. A scope the head redacted authorizes
/// nothing: its text is no longer the declaration. The head's own record of the replacements
/// decides, never the marker's text, so a scope that literally holds it still counts.
fn scopes_of(head: &Head, op: &str) -> Vec<String> {
    head.record()
        .body()
        .get("effects")
        .and_then(|effects| effects.get("bookkeeping"))
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |entries| {
            entries
                .iter()
                .enumerate()
                .filter(|(index, _)| !redacted_entry(head.effects_redacted(), *index))
                .map(|(_, entry)| entry)
                .filter(|entry| entry.get("op").and_then(Value::as_str) == Some(op))
                .filter_map(|entry| entry.get("scope").and_then(Value::as_str))
                .map(String::from)
                .collect()
        })
}

/// Whether `scope` is absolute and names `path` or a directory above it, by whole components.
fn scope_covers(scope: &str, path: &str) -> bool {
    let Some(rest) = scope.strip_prefix('/') else {
        return false;
    };
    let scope_names = rest.split('/').filter(|name| !name.is_empty());
    let mut path_names = path.split('/').filter(|name| !name.is_empty());
    for name in scope_names {
        if matches!(name, "." | "..") || path_names.next() != Some(name) {
            return false;
        }
    }
    true
}

/// The name of the lock one retention pass holds at a time, beneath the receipt directory. It
/// does not end in `.jsonl`, so nothing takes it for a receipt.
pub(crate) const LOCK_NAME: &str = ".retention.lock";

/// The receipts a pass could not judge: at the scan (never counted), and later (still counted).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Unjudged {
    pub(crate) at_scan: Vec<String>,
    pub(crate) counted: Vec<String>,
}

/// What one pass came to: what it recovered, what it decided, and a lock it could not remove.
pub(crate) struct Pass {
    pub(crate) recovery: Recovery,
    pub(crate) outcome: RetentionOutcome,
    pub(crate) lock_left: Option<String>,
    pub(crate) unjudged: Unjudged,
}

impl Pass {
    fn not_performed(why: NotRetained) -> Self {
        Self {
            recovery: Recovery::default(),
            outcome: RetentionOutcome::NotPerformed(why),
            lock_left: None,
            unjudged: Unjudged::default(),
        }
    }
}

/// Decides and performs retention for the run whose receipt is at `place`, and says what it did:
/// first what it recovered of an interrupted pass, then what it decided. A pass that may act
/// holds the lock throughout and removes it on every path; a dry run takes no lock and moves
/// nothing.
pub(crate) fn retain_bundles_with_peer<F: Filesystem, R: Randomness>(
    fs: &mut F,
    randomness: &mut R,
    place: &Place,
    declared: &Declared,
    policy: Retention,
    peer: Option<DirHandle>,
) -> Pass {
    let Some(dir) = place.handle else {
        return Pass::not_performed(NotRetained::NoHeldDirectory);
    };
    if !declared.in_receipt {
        return Pass::not_performed(NotRetained::HeadNotInReceipt);
    }
    if !declared.covers(&place.dir) {
        return Pass::not_performed(NotRetained::Undeclared);
    }
    if declared.dry_run {
        // Spec §4.3: the live pass itself, on an overlay that keeps every change from the host,
        // reported as what it would do.
        // The overlay answers the host's capabilities as the host does, so a host without an
        // atomic rename (say) deletes nothing in the dry run either.
        let mut overlay = Overlay::new(&*fs);
        return live_pass(&mut overlay, randomness, place, declared, policy, dir, peer)
            .into_dry_run();
    }
    live_pass(fs, randomness, place, declared, policy, dir, peer)
}

/// One pass that acts: the lock, recovery, the decision and the deletions, and the lock let go
/// on every path. A dry run runs it on an [`Overlay`].
fn live_pass<F: Filesystem, R: Randomness>(
    fs: &mut F,
    randomness: &mut R,
    place: &Place,
    declared: &Declared,
    policy: Retention,
    dir: DirHandle,
    peer: Option<DirHandle>,
) -> Pass {
    // Without an atomic rename and a contained directory removal beneath the handle, retention
    // cannot delete only what it checked: it does nothing.
    if !fs.supports_rename_in() || !fs.supports_remove_dir_all_in() {
        return Pass::not_performed(NotRetained::Unsupported);
    }
    let own = place.path.rsplit('/').next().unwrap_or_default();
    match fs.create_new_in(
        dir,
        LOCK_NAME,
        alloc::format!("{own}\n").as_bytes(),
        Access::OwnerOnly,
    ) {
        Ok(()) => {}
        Err(e) if e.kind() == FsErrorKind::AlreadyExists => {
            return Pass::not_performed(NotRetained::Locked);
        }
        Err(_) => return Pass::not_performed(NotRetained::LockFailed),
    }
    // A recovery that meets a host error, its listing's included, stops the pass: nothing is
    // scanned or deleted.
    let (recovery, (outcome, unjudged)) = match delete::recover(fs, dir) {
        Ok(recovery) => {
            // A stem where recovery left something stranded is not settled: no bundle there is
            // deleted, since what is at the stem may not be its sidecars.
            let conflicts: Vec<String> = recovery
                .stranded
                .iter()
                .map(|entry| {
                    let stem = entry
                        .receipt
                        .strip_suffix(".jsonl")
                        .unwrap_or(&entry.receipt);
                    String::from(stem)
                })
                .collect();
            let outcome = decide(
                fs,
                randomness,
                place,
                declared,
                policy,
                (dir, peer),
                &conflicts,
            );
            (recovery, outcome)
        }
        Err((recovery, stop)) => (
            recovery,
            (RetentionOutcome::Stopped(stop), Unjudged::default()),
        ),
    };
    // On every path from here: nothing above returns early.
    let lock_left = match fs.remove_in(dir, LOCK_NAME) {
        Ok(()) => None,
        Err(e) if e.kind() == FsErrorKind::NotFound => None,
        Err(_) => Some(alloc::format!("{}/{LOCK_NAME}", place.dir)),
    };
    Pass {
        recovery,
        outcome,
        lock_left,
        unjudged,
    }
}

impl Pass {
    /// What a pass run on an overlay did, as what a dry run would do: deletions become
    /// `WouldDelete`, a recovery becomes what would be given back, and no lock is left.
    fn into_dry_run(self) -> Self {
        let outcome = match self.outcome {
            RetentionOutcome::Deleted {
                counted,
                receipts,
                routes,
                spared,
                conflicted,
                stopped,
                ..
            } => RetentionOutcome::WouldDelete {
                counted,
                receipts,
                routes,
                spared,
                conflicted,
                stopped,
            },
            other => other,
        };
        Self {
            recovery: Recovery {
                dry_run: true,
                ..self.recovery
            },
            outcome,
            lock_left: None,
            unjudged: self.unjudged,
        }
    }
}

/// Counts, chooses and deletes, once the pass may act beneath `dir`, and says which receipts'
/// heads it could not judge, at the scan and later.
fn decide<F: Filesystem, R: Randomness>(
    fs: &mut F,
    randomness: &mut R,
    place: &Place,
    declared: &Declared,
    policy: Retention,
    (dir, peer): (DirHandle, Option<DirHandle>),
    conflicts: &[String],
) -> (RetentionOutcome, Unjudged) {
    let own = place.path.rsplit('/').next().unwrap_or_default();
    let scan_stop = |kind| {
        RetentionOutcome::Stopped(Stop {
            at: StopAt::Scan,
            kind,
        })
    };
    let at_scan = |at_scan: Vec<String>| Unjudged {
        at_scan,
        counted: Vec::new(),
    };
    let owner = Owner {
        tool: &declared.tool,
        reads: policy.scope() == Scope::Reads,
    };
    let Scan { found, unjudged } = match scan(fs, dir, owner) {
        Ok(scan) => scan,
        // The heads not judged before the stop are still reported.
        Err((kind, unjudged)) => return (scan_stop(kind), at_scan(unjudged)),
    };
    let counted = u64::try_from(found.len()).unwrap_or(u64::MAX);
    let Some(excess) = counted.checked_sub(policy.count().get()).filter(|n| *n > 0) else {
        return (RetentionOutcome::WithinCount { counted }, at_scan(unjudged));
    };
    // The filesystem's clock, from the run's own receipt: a host error looking at it stops the
    // pass, rather than passing for "no reference".
    let reference = match observe(fs, dir, own) {
        Ok(seen) => seen.map(|seen| seen.modified),
        Err(kind) => return (scan_stop(kind), at_scan(unjudged)),
    };
    // Rule 15: a reader's pass defers while another read is in flight here or in the other
    // receipt location of the working directory.
    let mut read_cache = ReadScanCache::default();
    if owner.reads {
        match reads_in_flight_in_dirs(fs, dir, own, peer, reference, &mut read_cache) {
            Ok(active) if active.is_empty() => {}
            Ok(active) => {
                let outcome = RetentionOutcome::Deferred {
                    counted,
                    active,
                    receipts: Vec::new(),
                };
                return (outcome, at_scan(unjudged));
            }
            Err(kind) => return (scan_stop(kind), at_scan(unjudged)),
        }
    }
    let mut candidates: Vec<Seen> = found.into_iter().filter(|seen| seen.name != own).collect();
    candidates.sort_by(|a, b| {
        a.modified
            .cmp(&b.modified)
            .then_with(|| a.name.as_bytes().cmp(b.name.as_bytes()))
    });
    let deleting = Deleting {
        dir,
        dir_path: &place.dir,
        owner,
        own,
        peer,
        reference,
        conflicts,
    };
    // Those the decision or the check could no longer judge still count: they are kept apart
    // from those the scan could not judge, which never did.
    let (outcome, mut later) = deleting.delete(
        fs,
        randomness,
        &candidates,
        excess,
        counted,
        &mut read_cache,
    );
    later.sort_unstable_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    later.dedup();
    (
        outcome,
        Unjudged {
            at_scan: unjudged,
            counted: later,
        },
    )
}
