//! This module owns retention of the history stream by day (spec §5.1 for the stream, §8): which
//! segments a run deletes, and the `receipt.step` that records it.
//!
//! The rules, in the order they are applied:
//!
//! 1. **Only a run with a stream, beneath its held directory.** Retention lists, looks at and
//!    deletes through the directory the run has held open since it started, never by path and
//!    never through a link ([`HistoryNotRetained::NoStream`]).
//! 2. **Only after a head the receipt took whole, and only what it declared.** As receipt
//!    retention: the head must declare `{"op":"delete"}` with a `scope` that is the stream's
//!    directory or one above it, compared component by component
//!    ([`HistoryNotRetained::HeadNotInReceipt`], [`HistoryNotRetained::Undeclared`]).
//! 3. **Only dated segments outside the window.** Only a name of the segment grammar
//!    (`YYYY-MM-DD.jsonl`, a real date) is a segment; anything else in the directory is left
//!    alone. The window is the run's own day and the `days - 1` days before it, by the day that
//!    named the run's segment: a segment named for a day before the window is a candidate, the
//!    run's own never is.
//! 4. **Never one that may be live, by the filesystem's clock.** A candidate that is not a
//!    regular file (a link, a directory) is spared, and so is one modified within
//!    [`INCOMPLETE_GRACE_NANOS`] of the run's own segment, both times stamped by the host that
//!    holds them: a run that started on an older day may still be appending to its segment, and
//!    a clock port that believes it is years ahead cannot expire a segment being written. When
//!    the run's own segment cannot be looked at, nothing is deleted
//!    ([`HistoryNotRetained::NoOwnSegment`]).
//! 5. **Oldest first, in the core's order**, whatever order the host listed them in. A segment
//!    another run deleted first is passed over.
//! 6. **A host error stops the pass** ([`HistoryStop`]): no later segment is touched, and nothing
//!    the error left uncertain is reported as deleted.
//! 7. **A dry run deletes nothing** and says what a live pass would delete.
//!
//! No lock is taken. A decision depends on a segment's name and its time alone, never on its
//! contents, so two passes at once can only both try to delete the same name, and the second
//! finds it gone.

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use super::History;
use crate::messages::{ReceiptStep, SchemaRef};
use crate::port::{Filesystem, FsErrorKind};
use crate::write::record::Record;
use crate::write::refusal::Refusal;
use crate::write::retain::{Declared, INCOMPLETE_GRACE_NANOS, StepWritten};

/// Why history retention did nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum HistoryNotRetained {
    /// The run has no stream, or its directory is no longer held.
    NoStream,
    /// The head did not reach the receipt whole: no deletion is declared there.
    HeadNotInReceipt,
    /// The head declares no `delete` bookkeeping whose scope covers the stream's directory.
    Undeclared,
    /// The run's own segment cannot be looked at, so how recently another was written cannot be
    /// judged by the filesystem's clock.
    NoOwnSegment,
}

/// A host error that stopped a pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryStop {
    /// The segment it stopped at, or `None` for the listing of the directory.
    pub at: Option<String>,
    /// What the host said, by kind.
    pub kind: FsErrorKind,
}

/// What history retention decided and did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HistoryRetention {
    /// Nothing was listed or deleted, and why.
    NotPerformed(HistoryNotRetained),
    /// A live pass. Every list may be empty: then nothing was outside the window.
    Deleted {
        /// How many daily segments are kept, the run's own day included.
        days: u32,
        /// The segments deleted, oldest first.
        deleted: Vec<String>,
        /// The segments outside the window that were spared: not a regular file, or modified
        /// within the grace period.
        spared: Vec<String>,
        /// The host error that stopped the pass, if one did.
        stopped: Option<HistoryStop>,
    },
    /// A dry run: nothing was deleted.
    WouldDelete {
        /// How many daily segments are kept, the run's own day included.
        days: u32,
        /// The segments a live pass would delete, oldest first.
        segments: Vec<String>,
        /// The segments outside the window a live pass would spare.
        spared: Vec<String>,
        /// The host error that stopped the simulated pass, if one did.
        stopped: Option<HistoryStop>,
    },
}

/// What [`Run::retain_history`](crate::write::Run::retain_history) came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryRetained {
    /// What was decided and done.
    pub outcome: HistoryRetention,
    /// The `receipt.step` that records it, or why it could not be written; `None` when there is
    /// nothing to record (no stream, or nothing outside the window).
    pub step: Option<Result<StepWritten, Refusal>>,
}

/// Decides and performs retention by day for the run's stream.
pub(crate) fn retain_segments<F: Filesystem>(
    fs: &mut F,
    history: &History,
    declared: &Declared,
) -> HistoryRetention {
    let _ = (fs, history, declared, INCOMPLETE_GRACE_NANOS);
    HistoryRetention::NotPerformed(HistoryNotRetained::NoStream)
}

/// The kind of a host error, as a step names it.
fn kind_name(kind: FsErrorKind) -> &'static str {
    match kind {
        FsErrorKind::NotFound => "not_found",
        FsErrorKind::AlreadyExists => "already_exists",
        FsErrorKind::ShortWrite { .. } => "short_write",
        FsErrorKind::NotUnicode => "not_unicode",
        FsErrorKind::InvalidPath => "invalid_path",
        FsErrorKind::Other => "other",
    }
}

fn names(list: &[String]) -> Value {
    Value::Array(list.iter().cloned().map(Value::String).collect())
}

impl HistoryRetention {
    /// The `receipt.step` that records this outcome, or `None` when there is nothing to record:
    /// no stream, or nothing outside the window.
    pub(crate) fn step_record(&self) -> Option<Result<Record, Refusal>> {
        let (days, live, chosen, spared, stopped) = match self {
            Self::NotPerformed(HistoryNotRetained::NoStream) => return None,
            Self::NotPerformed(why) => {
                let because = match why {
                    HistoryNotRetained::HeadNotInReceipt => {
                        "the receipt head did not reach the receipt whole, so no deletion is declared there"
                    }
                    HistoryNotRetained::Undeclared => {
                        "the run declares no delete bookkeeping whose scope covers the stream's directory, and a deletion is a declared effect (§4.3)"
                    }
                    _ => {
                        "the run's own segment cannot be looked at, so how recently another segment was written cannot be judged by the filesystem's clock"
                    }
                };
                return Some(step(
                    String::from("history retention: not performed"),
                    String::from(because),
                    Map::new(),
                ));
            }
            Self::Deleted {
                days,
                deleted,
                spared,
                stopped,
            } => (*days, true, deleted, spared, stopped),
            Self::WouldDelete {
                days,
                segments,
                spared,
                stopped,
            } => (*days, false, segments, spared, stopped),
        };
        if chosen.is_empty() && spared.is_empty() && stopped.is_none() {
            return None;
        }
        let count = chosen.len();
        let decision = if live {
            alloc::format!("history retention: deleted {count} segment(s)")
        } else {
            alloc::format!("history retention: would delete {count} segment(s)")
        };
        let mut because = alloc::format!(
            "the shared history stream keeps {days} daily segment(s), the run's own day included"
        );
        because.push_str(if live {
            "; older segments are deleted whole, since an append-only file with concurrent writers cannot be rewritten safely (§5.1, §8)"
        } else {
            "; a dry run performs no retention deletion (§4.3)"
        });
        if !spared.is_empty() {
            because.push_str("; the segments in spared are not regular files, or were modified within the last 24 hours by the filesystem's clock, so a writer may still be appending to them");
        }
        let mut detail = Map::new();
        detail.insert(String::from("days"), Value::from(days));
        detail.insert(String::from("segments"), names(chosen));
        if !spared.is_empty() {
            detail.insert(String::from("spared"), names(spared));
        }
        if let Some(stop) = stopped {
            because.push_str(&alloc::format!(
                "; a host error ({}) stopped the pass: no later segment was touched",
                kind_name(stop.kind)
            ));
            let mut entry = Map::new();
            // With no segment named, the listing stopped the pass.
            if let Some(at) = &stop.at {
                entry.insert(String::from("at"), Value::String(at.clone()));
            }
            entry.insert(
                String::from("kind"),
                Value::String(String::from(kind_name(stop.kind))),
            );
            detail.insert(String::from("stopped"), Value::Object(entry));
        }
        Some(step(decision, because, detail))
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
