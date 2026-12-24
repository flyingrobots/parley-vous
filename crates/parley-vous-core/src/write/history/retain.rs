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
//! 3. **Only on a clock inside the calendar.** The clock is read once, when the pass runs, never
//!    taken from the day the run started; a reading after 9999-12-31 places no window, and
//!    nothing is deleted ([`HistoryNotRetained::ClockUnusable`]).
//! 4. **Only dated segments outside the window.** Only a name of the segment grammar
//!    (`YYYY-MM-DD.jsonl`, a real date) is a segment; anything else in the directory is left
//!    alone. The window is the UTC day of that reading and the `days - 1` days before it: a
//!    segment named for a day before the window is a candidate, the run's current one never is.
//! 5. **Never one within the safety margin, by the core's clock.** A candidate named for the day
//!    of the reading or the day before ([`HISTORY_MARGIN_DAYS`]) is
//!    spared whatever the window, since every writer places a line by the UTC day of its own `t`
//!    and a writer whose clock is behind this one by less than a day, or whose append comes less
//!    than a day after it read the clock, may still be writing it.
//! 6. **Never one that may be live, by the filesystem's clock.** A candidate that is not a
//!    regular file (a link, a directory) is spared, and so is one modified within
//!    [`INCOMPLETE_GRACE_NANOS`] of the run's current segment, both times stamped by the host that
//!    holds them: a run whose clock is behind may still be appending to an older segment, and
//!    a clock port that believes it is years ahead cannot expire a segment being written. When
//!    the run's current segment cannot be looked at, nothing is deleted
//!    ([`HistoryNotRetained::NoOwnSegment`]).
//! 7. **Oldest first, in the core's order**, whatever order the host listed them in. A segment
//!    another run deleted first is passed over.
//! 8. **The file deleted is the file judged.** A segment is moved to a name only the pass knows
//!    before it is deleted, and deleted only if it is unchanged there; one that changed goes
//!    back, and one whose name was taken meanwhile is left under the quarantine name and
//!    reported (the `quarantine` module). A host without an atomic no-replace rename beneath a
//!    handle has no retention ([`HistoryNotRetained::Unsupported`]).
//! 9. **A host error stops the pass** ([`HistoryStop`]): no later segment is touched, and nothing
//!    the error left uncertain is reported as deleted.
//! 10. **A dry run deletes nothing** and says what a live pass would delete.
//!
//! No lock is taken. A decision depends on a segment's name, length and time alone, never on
//! its contents, and each deletion is of a file moved aside first, so two passes at once can only
//! both try to move the same name: the second finds it gone, or finds the segment a writer made
//! again there, which is fresh, and gives it back.
//!
//! # What the margin does not cover
//!
//! No lock is taken between a writer and retention either, and the margin and the grace period
//! narrow the window without closing it. A writer that reads its clock, is suspended for longer
//! than both, and then appends to a segment retention has meanwhile moved aside loses that line;
//! so does a writer whose clock is wrong by more than a day, behind the clock retention reads, on a
//! segment the filesystem's times also show unmodified for a day. History retention is therefore
//! not lossless under concurrency, and is not claimed to be: the stream is a secondary copy, and
//! the receipt is the record. A guarantee would need a lock that writers and retention share,
//! which the specification does not define (spec §8).

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use super::day::{Day, HISTORY_MARGIN_DAYS};
use super::quarantine::{Removed, remove_judged};
use super::{History, HostSink};
use crate::messages::{ReceiptStep, SchemaRef};
use crate::port::{
    DirHandle, EntryKind, Filesystem, FsErrorKind, Randomness, UnixMillis, UnixNanos,
};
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
    /// The host has no atomic no-replace rename beneath a held directory
    /// ([`Filesystem::supports_rename_in`]), so the file deleted could not be bound to the file
    /// judged. A dry run says so too, as a live pass would.
    Unsupported,
    /// The clock reads a day outside the supported calendar (after 9999-12-31), so no window can
    /// be placed: nothing is deleted.
    ClockUnusable,
}

/// A segment retention moved aside, found it must not delete, and could not give its name back:
/// a writer created the segment again meanwhile. It is left, whole, under `held`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryStranded {
    /// The segment's name.
    pub segment: String,
    /// The quarantine name it is left under, beneath the stream's directory.
    pub held: String,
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
        /// The segments moved aside and left there, never deleted.
        stranded: Vec<HistoryStranded>,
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

/// Decides and performs retention by day for the run's stream, on the clock's reading `now`.
pub(crate) fn retain_segments<F: Filesystem, R: Randomness>(
    fs: &mut F,
    randomness: &mut R,
    history: &History,
    declared: &Declared,
    now: UnixMillis,
) -> HistoryRetention {
    let not = HistoryRetention::NotPerformed;
    let Some(stream) = history.stream() else {
        return not(HistoryNotRetained::NoStream);
    };
    if stream.handle.is_none() && !matches!(stream.host, Some(HostSink::Daily(_))) {
        return not(HistoryNotRetained::NoStream);
    }
    if !declared.in_receipt() {
        return not(HistoryNotRetained::HeadNotInReceipt);
    }
    if !declared.covers(&stream.dir) {
        return not(HistoryNotRetained::Undeclared);
    }
    let Some(dir) = stream.handle else {
        return not(if matches!(stream.host, Some(HostSink::Daily(_))) {
            HistoryNotRetained::Unsupported
        } else {
            HistoryNotRetained::NoStream
        });
    };
    retain_held(
        fs,
        randomness,
        dir,
        Window {
            now,
            keep: Some(&stream.name),
            days: stream.days,
            dry_run: declared.dry_run(),
        },
    )
}

/// Retention requested by an explicit caller, without a writer run or receipt.
pub(crate) fn retain_directory(
    fs: &mut impl Filesystem,
    randomness: &mut impl Randomness,
    path: &str,
    window: Window<'_>,
) -> HistoryRetention {
    if window
        .keep
        .is_some_and(|name| Day::of_segment(name).is_none())
    {
        return HistoryRetention::NotPerformed(HistoryNotRetained::NoOwnSegment);
    }
    let Ok(dir) = fs.open_dir(path) else {
        return HistoryRetention::NotPerformed(HistoryNotRetained::NoStream);
    };
    let outcome = retain_held(fs, randomness, dir, window);
    fs.close_dir(dir);
    outcome
}

#[derive(Clone, Copy)]
pub(crate) struct Window<'a> {
    pub(crate) now: UnixMillis,
    pub(crate) keep: Option<&'a str>,
    pub(crate) days: u32,
    pub(crate) dry_run: bool,
}

fn retain_held(
    fs: &mut impl Filesystem,
    randomness: &mut impl Randomness,
    dir: DirHandle,
    window: Window<'_>,
) -> HistoryRetention {
    let not = HistoryRetention::NotPerformed;
    if !fs.supports_rename_in() {
        return not(HistoryNotRetained::Unsupported);
    }
    // Never clamped to a day that has a name: a reading outside the calendar places no window.
    let today = Day::of_millis(window.now.get());
    let Some(today_name) = today.segment_name() else {
        return not(HistoryNotRetained::ClockUnusable);
    };
    let keep = window.keep.unwrap_or(&today_name);
    // The reference time is the run's own segment's, stamped by the host that holds the others.
    let own = match fs.metadata_in(dir, keep) {
        Ok(found) if !found.is_link() && found.kind() == EntryKind::File => found.modified(),
        _ => return not(HistoryNotRetained::NoOwnSegment),
    };
    let mut pass = Pass {
        live: !window.dry_run,
        chosen: Vec::new(),
        spared: Vec::new(),
        stranded: Vec::new(),
    };
    let stopped = pass.run(fs, randomness, dir, (keep, today, window.days), own);
    let Pass {
        live,
        chosen,
        spared,
        stranded,
    } = pass;
    if live {
        HistoryRetention::Deleted {
            days: window.days,
            deleted: chosen,
            spared,
            stopped,
            stranded,
        }
    } else {
        HistoryRetention::WouldDelete {
            days: window.days,
            segments: chosen,
            spared,
            stopped,
        }
    }
}

/// One pass over the stream's directory.
struct Pass {
    /// Not a dry run: segments are deleted.
    live: bool,
    /// The segments deleted, or that a live pass would delete.
    chosen: Vec<String>,
    /// The segments outside the window that are spared.
    spared: Vec<String>,
    /// The segments left under a quarantine name.
    stranded: Vec<HistoryStranded>,
}

impl Pass {
    /// Walks the segments outside the window that ends on `today`, oldest first, and deletes or
    /// would delete each that is outside the safety margin and a regular file last modified more
    /// than the grace period before the run's current segment (`own`). Returns the host error
    /// that stopped it, if one did.
    fn run<F: Filesystem, R: Randomness>(
        &mut self,
        fs: &mut F,
        randomness: &mut R,
        dir: DirHandle,
        (keep, today, days): (&str, Day, u32),
        own: UnixNanos,
    ) -> Option<HistoryStop> {
        let stop = |at: Option<&str>, kind| {
            Some(HistoryStop {
                at: at.map(String::from),
                kind,
            })
        };
        // The window is the clock's day and the `days - 1` before it, the margin the clock's day
        // and the one before; a start below the calendar leaves nothing older.
        let from = today.back(days.saturating_sub(1))?;
        let margin = today.back(HISTORY_MARGIN_DAYS.saturating_sub(1))?;
        let mut names = match fs.list_dir_in(dir, "") {
            Ok(names) => names,
            Err(e) => return stop(None, e.kind()),
        };
        // The core's order, whatever the host's: by name, which for this grammar is by day.
        names.sort();
        for name in names {
            let Some(day) = Day::of_segment(&name).filter(|day| *day < from) else {
                continue;
            };
            if name == keep {
                continue;
            }
            if day >= margin {
                self.spared.push(name);
                continue;
            }
            let seen = match fs.metadata_in(dir, &name) {
                // Another run deleted it first.
                Err(e) if e.kind() == FsErrorKind::NotFound => continue,
                Err(e) => return stop(Some(&name), e.kind()),
                Ok(found)
                    if found.is_link()
                        || found.kind() != EntryKind::File
                        || !aged(own, found.modified()) =>
                {
                    self.spared.push(name);
                    continue;
                }
                Ok(found) => found,
            };
            if !self.live {
                self.chosen.push(name);
                continue;
            }
            match remove_judged(fs, randomness, dir, &name, seen) {
                Removed::Deleted => self.chosen.push(name),
                Removed::Gone => {}
                Removed::Changed => self.spared.push(name),
                Removed::Stopped(kind) => return stop(Some(&name), kind),
                Removed::Stranded { held, stop: halt } => {
                    self.stranded.push(HistoryStranded {
                        segment: name.clone(),
                        held,
                    });
                    if let Some(kind) = halt {
                        return stop(Some(&name), kind);
                    }
                }
            }
        }
        None
    }
}

/// Whether a segment last modified at `modified` is older than the run's own segment, modified
/// at `own`, by more than the grace period. A time that cannot be compared is not.
fn aged(own: UnixNanos, modified: UnixNanos) -> bool {
    own.get()
        .checked_sub(modified.get())
        .is_some_and(|age| age > INCOMPLETE_GRACE_NANOS)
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
        let no_stranded: &[HistoryStranded] = &[];
        let (days, live, chosen, spared, stopped, stranded) = match self {
            Self::NotPerformed(HistoryNotRetained::NoStream) => return None,
            Self::NotPerformed(why) => {
                let because = match why {
                    HistoryNotRetained::HeadNotInReceipt => {
                        "the receipt head did not reach the receipt whole, so no deletion is declared there"
                    }
                    HistoryNotRetained::Undeclared => {
                        "the run declares no delete bookkeeping whose scope covers the stream's directory, and a deletion is a declared effect (§4.3)"
                    }
                    HistoryNotRetained::Unsupported => {
                        "this host has no atomic no-replace rename beneath a held directory, so the segment deleted could not be bound to the segment judged"
                    }
                    HistoryNotRetained::ClockUnusable => {
                        "the clock reads a day after 9999-12-31, where the shared history stream's calendar ends, so no window can be placed and nothing is deleted (§8)"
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
                stranded,
            } => (*days, true, deleted, spared, stopped, stranded.as_slice()),
            Self::WouldDelete {
                days,
                segments,
                spared,
                stopped,
            } => (*days, false, segments, spared, stopped, no_stranded),
        };
        if chosen.is_empty() && spared.is_empty() && stopped.is_none() && stranded.is_empty() {
            return None;
        }
        let count = chosen.len();
        let decision = if live {
            alloc::format!("history retention: deleted {count} segment(s)")
        } else {
            alloc::format!("history retention: would delete {count} segment(s)")
        };
        let mut because = alloc::format!(
            "the shared history stream keeps {days} daily segment(s), the clock's UTC day included"
        );
        because.push_str(if live {
            "; older segments are deleted whole, since an append-only file with concurrent writers cannot be rewritten safely (§5.1, §8)"
        } else {
            "; a dry run performs no retention deletion (§4.3)"
        });
        if !spared.is_empty() {
            because.push_str("; the segments in spared are of the clock's day or the day before (the safety margin), are not regular files, were modified within the last 24 hours by the filesystem's clock, or changed after they were judged, so a writer may still be appending to them");
        }
        if !stranded.is_empty() {
            because.push_str("; the segments in stranded changed after they were judged and their names were taken meanwhile, so each is left whole under its quarantine name and not deleted");
        }
        let mut detail = Map::new();
        detail.insert(String::from("days"), Value::from(days));
        detail.insert(String::from("segments"), names(chosen));
        if !spared.is_empty() {
            detail.insert(String::from("spared"), names(spared));
        }
        if !stranded.is_empty() {
            let entries = stranded
                .iter()
                .map(|entry| {
                    let mut pair = Map::new();
                    pair.insert(
                        String::from("segment"),
                        Value::String(entry.segment.clone()),
                    );
                    pair.insert(String::from("held"), Value::String(entry.held.clone()));
                    Value::Object(pair)
                })
                .collect();
            detail.insert(String::from("stranded"), Value::Array(entries));
        }
        if let Some(stop) = stopped {
            because.push_str("; a host error (");
            because.push_str(kind_name(stop.kind));
            because.push_str(") stopped the pass: no later segment was touched");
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
        producer: crate::write::placeholder_producer(),
        extra: Map::new(),
    };
    Record::from_message(&message)
}
