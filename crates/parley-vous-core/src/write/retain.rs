//! This module owns retention (spec §5.1): which of a tool's receipt bundles a run deletes, how it
//! deletes them, and the `receipt.step` that records the decision.
//!
//! A run calls [`Run::retain`](crate::write::Run::retain) once its head is written. The rules, in
//! the order they are applied:
//!
//! 1. **Only beneath the held directory.** Retention lists, looks at, reads and deletes through
//!    the receipt directory the run has held open since placement
//!    ([`Filesystem::open_dir`]), never by path, and never through a link: a name that is a link
//!    is not a receipt, and a link where a sidecar directory would be is removed, not followed. A
//!    host that cannot hold the directory open has no retention ([`NotRetained::NoHeldDirectory`]).
//! 2. **Only after a head the receipt took whole.** A head whose append failed, or was cut
//!    short, declares nothing in the receipt, and the receipt cannot record a deletion
//!    ([`NotRetained::HeadNotInReceipt`]).
//! 3. **Only what the run declared.** A deletion is a bookkeeping effect (spec §4.3): the head
//!    must declare `{"op":"delete"}` with a `scope` that is the receipt directory or a directory
//!    above it, compared component by component. Otherwise nothing is deleted
//!    ([`NotRetained::Undeclared`]).
//! 4. **Only this tool's receipts.** A `.jsonl` file counts when its first line is a
//!    `receipt.head` whose `tool` is this run's, exactly as its head publishes it (`/tool` is
//!    never scrubbed, so a secret that overlaps the name does not change whose a receipt is). An
//!    empty file, a first line that is not JSON or not a head, or a first line longer than
//!    1 MiB, is not this tool's and is left alone.
//! 5. **Never this run's own receipt, and never one in flight.** The run's own receipt counts
//!    toward the policy and is never a candidate. A receipt whose last line is not a
//!    newline-terminated `end` is spared until it has gone unmodified for more than 24 hours, by
//!    **the filesystem's clock**: the age is the run's own receipt's modification time less the
//!    candidate's, both stamped by the host that holds them, so a clock port that believes it is
//!    years ahead cannot expire a receipt another run is still writing
//!    (flyingrobots/parley-vous#208). When the run's own receipt cannot be looked at, no
//!    incomplete receipt is deleted.
//! 6. **Oldest first, by the core's own order.** Candidates are ordered by modification time, then
//!    by name in byte order, whatever order the host listed them in.
//! 7. **Re-read at the decision, and bound to the files checked at the deletion.** The age, the
//!    `end` and the owner are read at the decision, not at the scan, and a receipt whose length
//!    or modification time moved since is spared: its run may be alive (flyingrobots/parley#112).
//!    To delete, the receipt and then its sidecar directory are moved, each in one atomic
//!    no-replace rename beneath the held directory ([`Filesystem::rename_in`]), to quarantine
//!    names that carry 128 random bits and the original name
//!    (`.retention-<token>-<stem>.held` and `.retention-<token>-<stem>.sidecars`); the receipt is
//!    checked under its quarantine name and deleted only if it passes, and the sidecars only
//!    under theirs, never by the original stem, which a new receipt may own by then. Another
//!    file put at the name at any moment is either not moved, or moved, found wanting and moved
//!    back; a part whose name was taken meanwhile is left under its quarantine name, never
//!    deleted, and reported with both names ([`Stranded`]). A host without an atomic rename
//!    beneath a handle deletes nothing. The details are in the `delete` module.
//! 8. **The bundle as one.** The receipt goes first, then its sidecar directory. A receipt that
//!    cannot be removed goes back under its own name, with its sidecars, where the names are
//!    free; a sidecar directory that cannot be wholly removed stays under its quarantine name
//!    and is reported.
//! 9. **Recovery before the scan.** Every pass that may act first gives back what an
//!    interrupted pass left under quarantine names, never replacing anything and never deleting
//!    any of it ([`Recovery`]): a receipt to `<stem>.jsonl`, and its sidecars to `<stem>` only
//!    when the receipt went back in the same pass. What cannot go back is reported as stranded.
//!    A dry run recovers too, since recovery deletes nothing.
//! 10. **Not on a dry run** (spec §4.3): the step says what would have been deleted.
//!
//! No lock between a running program and retention is defined, and the window it leaves is
//! accepted (spec §5.1).

use alloc::string::String;
use alloc::vec::Vec;
use core::num::NonZeroU64;

mod delete;

use delete::Deleting;

use serde_json::{Map, Value};

use crate::messages::{ReceiptStep, SchemaRef};
use crate::port::{ByteWindow, DirHandle, EntryKind, Filesystem, Randomness, UnixNanos};
use crate::write::head::Head;
use crate::write::line::Line;
use crate::write::place::Place;
use crate::write::record::Record;
use crate::write::refusal::Refusal;

/// How long an incomplete receipt must have gone unmodified before retention may delete it, in
/// nanoseconds: 24 hours (spec §5.1). A receipt unmodified for exactly this long is spared.
pub const INCOMPLETE_GRACE_NANOS: i64 = 24 * 60 * 60 * 1_000_000_000;

/// The longest first line retention reads to learn whose a receipt is: a longer one is not a
/// head it can read, and the file is left alone.
const HEAD_READ_LIMIT: u64 = 1024 * 1024;

/// How much of a file retention reads at a time, for the head and for the last line.
const CHUNK: u32 = 8192;

/// A retention policy (spec §5.1): keep at most `count` of this tool's receipts in its receipt
/// directory, the run's own included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Retention {
    count: NonZeroU64,
}

impl Retention {
    /// Keep at most `count` receipts of this tool.
    pub const fn by_count(count: NonZeroU64) -> Self {
        Self { count }
    }

    /// How many receipts of this tool are kept.
    pub const fn count(self) -> NonZeroU64 {
        self.count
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
    /// The receipt directory could not be listed through the handle.
    Unlisted,
    /// The head did not reach the receipt whole, so no deletion is declared there, and the
    /// receipt cannot record one.
    HeadNotInReceipt,
    /// Another retention pass holds the lock (`.retention.lock` beneath the receipt directory).
    /// A lock is never broken or aged out: one a crashed pass left disables retention there until
    /// a person removes it.
    Locked,
    /// The lock could not be taken for another reason: the pass does nothing.
    LockFailed,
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
    /// A dry run: nothing was deleted, and `receipts` would have been.
    WouldDelete {
        /// This tool's receipts in the directory.
        counted: u64,
        /// The receipt file names, oldest first.
        receipts: Vec<String>,
    },
    /// Bundles were deleted.
    Deleted {
        /// This tool's receipts in the directory.
        counted: u64,
        /// The receipt file names whose bundles are wholly gone, oldest first.
        receipts: Vec<String>,
        /// The receipt file names whose deletion began and did not finish: the receipt could not
        /// be removed (its sidecars are kept), or its sidecar directory could not be wholly
        /// removed.
        unfinished: Vec<String>,
        /// The absolute path of every part of an unfinished bundle that may remain: the receipt,
        /// or its sidecar directory.
        left: Vec<String>,
        /// Files retention moved aside to check and found were not this tool's eligible receipt,
        /// and could not move back because their name was taken meanwhile: each is left, never
        /// deleted, under its quarantine name.
        stranded: Vec<Stranded>,
    },
}

/// A file retention moved aside, found it must not delete, and could not give its name back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stranded {
    /// The name it had, beneath the receipt directory, now held by another file.
    pub receipt: String,
    /// The name it is left under, beneath the receipt directory.
    pub quarantined_as: String,
}

impl Stranded {
    fn to_value(&self) -> Value {
        let mut both = Map::new();
        both.insert(String::from("receipt"), Value::String(self.receipt.clone()));
        both.insert(
            String::from("quarantined_as"),
            Value::String(self.quarantined_as.clone()),
        );
        Value::Object(both)
    }
}

/// What [`Run::retain`](crate::write::Run::retain) came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Retained {
    /// What was decided and done.
    pub outcome: RetentionOutcome,
    /// The `receipt.step` that records the decision, or why it could not be written; `None` when
    /// there was no decision to record ([`RetentionOutcome::WithinCount`]).
    pub step: Option<Result<Line, Refusal>>,
    /// What the pass did with files an earlier, interrupted pass left under quarantine names,
    /// before it scanned.
    pub recovery: Recovery,
    /// The `receipt.step` that records the recovery, or why it could not be written; `None` when
    /// there was nothing to recover.
    pub recovery_step: Option<Result<Line, Refusal>>,
    /// The absolute path of the lock this pass took and could not remove: retention stays
    /// disabled there until a person removes it.
    pub lock_left: Option<String>,
}

/// What retention did with files an earlier pass left under quarantine names: none is ever
/// deleted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Recovery {
    /// The names given back, beneath the receipt directory.
    pub restored: Vec<String>,
    /// Those whose name is taken: each is left under its quarantine name.
    pub stranded: Vec<Stranded>,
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
        let delete_scopes = body
            .get("effects")
            .and_then(|effects| effects.get("bookkeeping"))
            .and_then(Value::as_array)
            .map_or_else(Vec::new, |entries| {
                entries
                    .iter()
                    .filter(|entry| entry.get("op").and_then(Value::as_str) == Some("delete"))
                    .filter_map(|entry| entry.get("scope").and_then(Value::as_str))
                    .map(String::from)
                    .collect()
            });
        Self {
            in_receipt: true,
            tool,
            dry_run,
            delete_scopes,
        }
    }

    /// Whether a declared `delete` scope covers `dir`: the scope is absolute and names `dir` or a
    /// directory above it, by whole components.
    fn covers(&self, dir: &str) -> bool {
        self.delete_scopes.iter().any(|scope| {
            let Some(rest) = scope.strip_prefix('/') else {
                return false;
            };
            let scope_names = rest.split('/').filter(|name| !name.is_empty());
            let mut dir_names = dir.split('/').filter(|name| !name.is_empty());
            let mut matched = true;
            for name in scope_names {
                if matches!(name, "." | "..") || dir_names.next() != Some(name) {
                    matched = false;
                    break;
                }
            }
            matched
        })
    }
}

/// One receipt as retention saw it: its name, and its length and modification time.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Seen {
    name: String,
    len: u64,
    modified: UnixNanos,
}

/// Decides and performs retention for the run whose receipt is at `place`, and says what it did:
/// first what it recovered of an interrupted pass, then what it decided.
pub(crate) fn retain_bundles<F: Filesystem, R: Randomness>(
    fs: &mut F,
    randomness: &mut R,
    place: &Place,
    declared: &Declared,
    policy: Retention,
) -> (Recovery, RetentionOutcome) {
    let Some(dir) = place.handle else {
        return (
            Recovery::default(),
            RetentionOutcome::NotPerformed(NotRetained::NoHeldDirectory),
        );
    };
    if !declared.in_receipt {
        return (
            Recovery::default(),
            RetentionOutcome::NotPerformed(NotRetained::HeadNotInReceipt),
        );
    }
    if !declared.covers(&place.dir) {
        return (
            Recovery::default(),
            RetentionOutcome::NotPerformed(NotRetained::Undeclared),
        );
    }
    let recovery = delete::recover(fs, dir);
    let outcome = decide(fs, randomness, place, declared, policy, dir);
    (recovery, outcome)
}

/// Counts, chooses and deletes, once the pass may act beneath `dir`.
fn decide<F: Filesystem, R: Randomness>(
    fs: &mut F,
    randomness: &mut R,
    place: &Place,
    declared: &Declared,
    policy: Retention,
    dir: DirHandle,
) -> RetentionOutcome {
    let own = place.path.rsplit('/').next().unwrap_or_default();
    let Ok(found) = scan(fs, dir, &declared.tool) else {
        return RetentionOutcome::NotPerformed(NotRetained::Unlisted);
    };
    let counted = u64::try_from(found.len()).unwrap_or(u64::MAX);
    let Some(excess) = counted.checked_sub(policy.count().get()).filter(|n| *n > 0) else {
        return RetentionOutcome::WithinCount { counted };
    };
    let reference = observe(fs, dir, own).map(|seen| seen.modified);
    let mut candidates: Vec<Seen> = found.into_iter().filter(|seen| seen.name != own).collect();
    candidates.sort_by(|a, b| {
        a.modified
            .cmp(&b.modified)
            .then_with(|| a.name.as_bytes().cmp(b.name.as_bytes()))
    });
    let chosen = choose(fs, dir, &declared.tool, &candidates, excess, reference);
    if chosen.is_empty() {
        return RetentionOutcome::InFlight { counted };
    }
    if declared.dry_run {
        return RetentionOutcome::WouldDelete {
            counted,
            receipts: chosen.into_iter().map(|seen| seen.name).collect(),
        };
    }
    let deleting = Deleting {
        dir,
        dir_path: &place.dir,
        tool: &declared.tool,
        reference,
    };
    deleting.delete(fs, randomness, chosen, counted)
}

/// This tool's receipts in the held directory, each as first seen. The listing's order is the
/// host's and is not used.
fn scan<F: Filesystem>(fs: &F, dir: DirHandle, tool: &str) -> Result<Vec<Seen>, ()> {
    let names = fs.list_dir_in(dir, "").map_err(|_| ())?;
    Ok(names
        .into_iter()
        .filter(|name| {
            name.strip_suffix(".jsonl")
                .is_some_and(|stem| !stem.is_empty())
        })
        .filter_map(|name| observe(fs, dir, &name))
        .filter(|seen| head_tool(fs, dir, &seen.name).as_deref() == Some(tool))
        .collect())
}

/// The oldest of `candidates` that may be deleted, at most `excess` of them, each as observed at
/// its decision.
fn choose<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    tool: &str,
    candidates: &[Seen],
    excess: u64,
    reference: Option<UnixNanos>,
) -> Vec<Seen> {
    let mut chosen: Vec<Seen> = Vec::new();
    for candidate in candidates {
        if u64::try_from(chosen.len()).unwrap_or(u64::MAX) >= excess {
            break;
        }
        // Re-observed here: another run may have appended since the scan.
        let Some(now) = observe(fs, dir, &candidate.name) else {
            continue;
        };
        // The name may now hold another file: whose it is is read again, not carried from the
        // scan.
        if head_tool(fs, dir, &now.name).as_deref() != Some(tool) {
            continue;
        }
        if eligible(fs, dir, &now, reference) {
            chosen.push(now);
        }
    }
    chosen
}

/// Whether the receipt `seen` may be deleted: its last line is `end`, or it has gone unmodified
/// for more than the grace period by the filesystem's clock (`reference`, the run's own
/// receipt's time).
fn eligible<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    seen: &Seen,
    reference: Option<UnixNanos>,
) -> bool {
    let stale = reference
        .and_then(|r| r.get().checked_sub(seen.modified.get()))
        .is_some_and(|age| age > INCOMPLETE_GRACE_NANOS);
    stale || has_ended(fs, dir, seen)
}

/// The regular file `name` beneath the held directory, looked at without following a link.
fn observe<F: Filesystem>(fs: &F, dir: DirHandle, name: &str) -> Option<Seen> {
    let meta = fs.metadata_in(dir, name).ok()?;
    (!meta.is_link() && meta.kind() == EntryKind::File).then(|| Seen {
        name: String::from(name),
        len: meta.byte_len(),
        modified: meta.modified(),
    })
}

/// The `tool` the first line of `name` names, when that line is a `receipt.head` with a string
/// `tool` no longer than [`HEAD_READ_LIMIT`]; `None` means "not this tool's" to a caller that
/// deletes.
fn head_tool<F: Filesystem>(fs: &F, dir: DirHandle, name: &str) -> Option<String> {
    let mut first: Vec<u8> = Vec::new();
    loop {
        let offset = u64::try_from(first.len()).ok()?;
        let chunk = fs
            .read_at_in(dir, name, ByteWindow::new(offset, CHUNK))
            .ok()?;
        if chunk.is_empty() {
            return None;
        }
        let end = chunk.iter().position(|byte| *byte == b'\n');
        first.extend_from_slice(chunk.get(..end.unwrap_or(chunk.len()))?);
        if u64::try_from(first.len()).ok()? > HEAD_READ_LIMIT {
            return None;
        }
        if end.is_some() {
            break;
        }
    }
    let head: Map<String, Value> = serde_json::from_slice(&first).ok()?;
    if head.get("event").and_then(Value::as_str) != Some("receipt.head") {
        return None;
    }
    head.get("tool").and_then(Value::as_str).map(String::from)
}

/// Whether the receipt's last line is a newline-terminated `end` (spec §3.3, §5.4), read from its
/// last [`CHUNK`] bytes as `seen` measured it. A last line longer than that is not read as `end`,
/// which spares the receipt: fail safe.
fn has_ended<F: Filesystem>(fs: &F, dir: DirHandle, seen: &Seen) -> bool {
    if seen.len == 0 {
        return false;
    }
    let offset = seen.len.saturating_sub(u64::from(CHUNK));
    let Ok(tail) = fs.read_at_in(dir, &seen.name, ByteWindow::new(offset, CHUNK)) else {
        return false;
    };
    let Some(body) = tail.strip_suffix(b"\n") else {
        return false;
    };
    // The last line is whole only when a newline inside the window precedes it, or the window
    // starts at the file's first byte; otherwise it began before the window, and its suffix,
    // whatever it looks like, is not a line.
    let last = match body.iter().rposition(|byte| *byte == b'\n') {
        Some(at) => body.get(at.saturating_add(1)..),
        None if offset == 0 => Some(body),
        None => None,
    };
    let Some(last) = last else {
        return false;
    };
    serde_json::from_slice::<Map<String, Value>>(last)
        .is_ok_and(|line| line.get("event").and_then(Value::as_str) == Some("end"))
}

impl Recovery {
    /// The `receipt.step` that records this recovery, or `None` when there was nothing to
    /// recover.
    pub(crate) fn step_record(&self) -> Option<Result<Record, Refusal>> {
        if self.restored.is_empty() && self.stranded.is_empty() {
            return None;
        }
        let mut detail = Map::new();
        detail.insert(String::from("restored"), strings(&self.restored));
        detail.insert(
            String::from("stranded"),
            Value::Array(self.stranded.iter().map(Stranded::to_value).collect()),
        );
        Some(step(
            alloc::format!(
                "retention: restored {} name(s) an interrupted pass left aside",
                self.restored.len()
            ),
            String::from(
                "an earlier retention pass stopped after moving files to quarantine names; each is given back its own name where that name is free, and the rest, in stranded, are left under their quarantine names and never deleted (§5.1)",
            ),
            detail,
        ))
    }
}

/// A `receipt.step` record.
fn step(decision: String, because: String, detail: Map<String, Value>) -> Result<Record, Refusal> {
    let message = ReceiptStep {
        event: String::from("receipt.step"),
        t: 0,
        seq: 0,
        run: String::new(),
        decision,
        because,
        detail: (!detail.is_empty()).then_some(detail),
        schema: SchemaRef {
            id: String::from(ReceiptStep::SCHEMA_ID),
            version: String::from(ReceiptStep::SCHEMA_VERSION),
        },
        extra: Map::new(),
    };
    Record::from_message(&message)
}

impl RetentionOutcome {
    /// The `receipt.step` that records this decision, or `None` when there is none to record.
    pub(crate) fn step_record(&self, policy: Retention) -> Option<Result<Record, Refusal>> {
        let count = policy.count().get();
        let mut detail = Map::new();
        let (decision, because) = match self {
            Self::WithinCount { .. } => return None,
            Self::NotPerformed(why) => not_performed(*why),
            Self::InFlight { counted } => {
                counts(&mut detail, *counted, count);
                (
                    String::from("retention: nothing to delete"),
                    alloc::format!(
                        "{} but every receipt past the count is still in flight (no end line yet); only completed bundles, or incomplete ones unmodified for more than 24 hours by the filesystem's clock, are deleted (§5.1)",
                        exceeded(*counted, count)
                    ),
                )
            }
            Self::WouldDelete { counted, receipts } => {
                counts(&mut detail, *counted, count);
                detail.insert(String::from("receipts"), strings(receipts));
                (
                    alloc::format!(
                        "retention: would delete {} receipt bundle(s)",
                        receipts.len()
                    ),
                    alloc::format!(
                        "{}; a dry run performs no retention deletion (§4.3)",
                        exceeded(*counted, count)
                    ),
                )
            }
            Self::Deleted {
                counted,
                receipts,
                unfinished,
                stranded,
                ..
            } => {
                counts(&mut detail, *counted, count);
                detail.insert(String::from("receipts"), strings(receipts));
                let mut because = alloc::format!(
                    "{}; the oldest completed bundles are deleted with their sidecars (§5.1)",
                    exceeded(*counted, count)
                );
                if !unfinished.is_empty() {
                    detail.insert(String::from("unfinished"), strings(unfinished));
                    because.push_str(
                        "; the bundles in unfinished could not be wholly removed, and what remains of each is left in place",
                    );
                }
                if !stranded.is_empty() {
                    detail.insert(
                        String::from("stranded"),
                        Value::Array(stranded.iter().map(Stranded::to_value).collect()),
                    );
                    because.push_str(
                        "; the entries in stranded were moved aside and could not be deleted or given their names back, which were taken meanwhile, so each is left under its quarantine name and not deleted",
                    );
                }
                (
                    alloc::format!("retention: deleted {} receipt bundle(s)", receipts.len()),
                    because,
                )
            }
        };
        Some(step(decision, because, detail))
    }
}

fn not_performed(why: NotRetained) -> (String, String) {
    let because = match why {
        NotRetained::NoHeldDirectory => {
            "this host cannot hold the receipt directory open, and retention deletes only beneath a directory it holds (§5.1)"
        }
        NotRetained::Undeclared => {
            "the run declares no delete bookkeeping whose scope covers the receipt directory, and a deletion is a declared effect (§4.3)"
        }
        NotRetained::Unlisted => "the receipt directory could not be listed (§5.1)",
        NotRetained::Locked => {
            "another retention pass holds the lock (.retention.lock in the receipt directory); a lock is never broken or aged out, so one left by a pass that stopped disables retention here until a person removes it (§5.1)"
        }
        NotRetained::LockFailed => {
            "the retention lock (.retention.lock in the receipt directory) could not be taken, and no pass runs without it (§5.1)"
        }
        NotRetained::HeadNotInReceipt => {
            "the head did not reach the receipt whole, so the receipt declares no deletion (§4.3)"
        }
    };
    (
        String::from("retention: not performed"),
        String::from(because),
    )
}

fn exceeded(counted: u64, count: u64) -> String {
    alloc::format!(
        "this tool has {counted} receipts here, {} over the retention count of {count}",
        counted.saturating_sub(count)
    )
}

fn counts(detail: &mut Map<String, Value>, counted: u64, count: u64) {
    detail.insert(String::from("counted"), Value::from(counted));
    detail.insert(String::from("count"), Value::from(count));
}

fn strings(items: &[String]) -> Value {
    Value::Array(items.iter().cloned().map(Value::String).collect())
}
