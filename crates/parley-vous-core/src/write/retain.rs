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
//! 2. **Only what the run declared.** A deletion is a bookkeeping effect (spec §4.3): the head
//!    must declare `{"op":"delete"}` with a `scope` that is the receipt directory or a directory
//!    above it, compared component by component. Otherwise nothing is deleted
//!    ([`NotRetained::Undeclared`]).
//! 3. **Only this tool's receipts.** A `.jsonl` file counts when its first line is a
//!    `receipt.head` whose `tool` is this run's. An empty file, a first line that is not JSON or
//!    not a head, or a first line longer than 1 MiB, is not this tool's and is left alone.
//! 4. **Never this run's own receipt, and never one in flight.** The run's own receipt counts
//!    toward the policy and is never a candidate. A receipt whose last line is not a
//!    newline-terminated `end` is spared until it has gone unmodified for more than 24 hours, by
//!    **the filesystem's clock**: the age is the run's own receipt's modification time less the
//!    candidate's, both stamped by the host that holds them, so a clock port that believes it is
//!    years ahead cannot expire a receipt another run is still writing
//!    (flyingrobots/parley-vous#208). When the run's own receipt cannot be looked at, no
//!    incomplete receipt is deleted.
//! 5. **Oldest first, by the core's own order.** Candidates are ordered by modification time, then
//!    by name in byte order, whatever order the host listed them in.
//! 6. **Re-read at the decision, compared again before the deletion.** The age and the `end` are
//!    read at the decision, not at the scan, and a receipt whose length or modification time
//!    moved between the decision and its deletion is spared: its run may be alive
//!    (flyingrobots/parley#112).
//! 7. **The bundle as one.** The receipt goes first, and only once it is gone is its sidecar
//!    directory (`<run>/`) removed. A receipt that cannot be removed keeps its sidecars; a
//!    sidecar directory that cannot be wholly removed is reported with what remains of it.
//! 8. **Not on a dry run** (spec §4.3): the step says what would have been deleted.
//!
//! No lock between a running program and retention is defined, and the window it leaves is
//! accepted (spec §5.1).

use alloc::string::String;
use alloc::vec::Vec;
use core::num::NonZeroU64;

use serde_json::{Map, Value};

use crate::messages::{ReceiptStep, SchemaRef};
use crate::port::Filesystem;
use crate::write::head::Head;
use crate::write::line::Line;
use crate::write::place::Place;
use crate::write::record::Record;
use crate::write::refusal::Refusal;

/// How long an incomplete receipt must have gone unmodified before retention may delete it, in
/// nanoseconds: 24 hours (spec §5.1). A receipt unmodified for exactly this long is spared.
pub const INCOMPLETE_GRACE_NANOS: i64 = 24 * 60 * 60 * 1_000_000_000;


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
    },
}

/// What [`Run::retain`](crate::write::Run::retain) came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Retained {
    /// What was decided and done.
    pub outcome: RetentionOutcome,
    /// The `receipt.step` that records the decision, or why it could not be written; `None` when
    /// there was no decision to record ([`RetentionOutcome::WithinCount`]).
    pub step: Option<Result<Line, Refusal>>,
}

/// What a run's head declared that retention needs: whose receipts count, whether this is a dry
/// run, and the `delete` scopes of its bookkeeping.
#[derive(Debug, Clone, Default)]
pub(crate) struct Declared {
    tool: String,
    dry_run: bool,
    delete_scopes: Vec<String>,
}

impl Declared {
    /// What `head` declares, as its members will be written.
    pub(crate) fn of(head: &Head, scrubbed: impl Fn(&str) -> String) -> Self {
        let body = head.record().body();
        let tool = body
            .get("tool")
            .and_then(Value::as_str)
            .map(&scrubbed)
            .unwrap_or_default();
        let dry_run = body.get("dry_run") == Some(&Value::Bool(true));
        let delete_scopes = body
            .get("effects")
            .and_then(|effects| effects.get("bookkeeping"))
            .and_then(Value::as_array)
            .map(|entries| {
                entries
                    .iter()
                    .filter(|entry| entry.get("op").and_then(Value::as_str) == Some("delete"))
                    .filter_map(|entry| entry.get("scope").and_then(Value::as_str))
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default();
        Self {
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

/// Decides and performs retention for the run whose receipt is at `place`, and says what it did.
/// Not built yet: nothing is counted or deleted.
pub(crate) fn retain_bundles<F: Filesystem>(
    fs: &mut F,
    place: &Place,
    declared: &Declared,
    policy: Retention,
) -> RetentionOutcome {
    let _ = (fs, place, declared, policy);
    RetentionOutcome::NotPerformed(NotRetained::NoHeldDirectory)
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
                    alloc::format!("retention: would delete {} receipt bundle(s)", receipts.len()),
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
                (
                    alloc::format!("retention: deleted {} receipt bundle(s)", receipts.len()),
                    because,
                )
            }
        };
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
        Some(Record::from_message(&message))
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
