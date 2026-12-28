//! This module owns a run after its bootstrap line: where each line goes (the sinks), the
//! receipt's head and the lines after it, large records stored beside the receipt, the
//! `redaction` events, the terminal `end` and the exit status (spec §1.2, §3.3, §3.4, §5, §5.3,
//! §5.4).
//!
//! # What a run publishes about redactions
//!
//! One invariant, which every rule below serves:
//!
//! > Nothing written to any sink contains a declared secret; every replacement made in any line
//! > written is recorded as a redaction event pointing at it; `end.redacted` is true when a
//! > redaction event or a head `redacted` field may have reached the receipt, and false only when
//! > neither can have.
//!
//! So: a diagnostic the run writes is a line like any other, and a secret replaced in it is
//! recorded; a redaction event's pointer is not scrubbed again, and a pointer that, once escaped,
//! would carry a secret refuses the record ([`Refusal::PointerCarriesSecret`]) because the receipt
//! cannot both record the place and not leak it; and a clock that cannot give a time is a failed
//! port (status 4), not a reason to drop an event.
//!
//! `end.redacted` fails closed (spec §3.3; owner's ruling on flyingrobots/parley-vous#329):
//!
//! - It is set when the append of the head that carries `redacted`, or of a `redaction` event,
//!   succeeded, or failed in any way not listed below, which may have left bytes:
//!   [`FsErrorKind::Other`] (the outcome is unknown, a flush or close error among them) and
//!   [`FsErrorKind::ShortWrite`] with any byte written.
//! - An outcome that guarantees no byte landed does not set it: [`FsErrorKind::NotFound`],
//!   [`FsErrorKind::InvalidPath`], a short write of none, or a receipt already dead (no append is
//!   made).
//! - It is sticky: nothing clears it once set.
//! - The failed append is still a failed receipt sink: reported, status 4. `true` says nothing
//!   about delivery, durability or completeness.
//! - [`Run::end`] reads it once, to build the one `end` line every sink and [`Ended::line`] carry.
//!
//! A [`Run`] takes a [`Started`] and the three ports it writes through on every call; it keeps no
//! port. Every line is built by the run's one [`LineWriter`](crate::write::line::LineWriter), so there is one `seq` and nothing is
//! written twice under two.
//!
//! - **Routing.** A [`Route`] names the stream a line goes to, `stdout` for a result and `stderr`
//!   for an error or a warning; the receipt always takes a copy, as one event with the stream's
//!   copy (§1.3). A line for the receipt alone (a step) takes [`Route::Receipt`]. The head is the
//!   receipt's first line and is never on a stream.
//! - **Sidecars.** A record whose line is over [`SIDECAR_THRESHOLD`] bytes is stored beside the
//!   receipt at `<run>/<seq>.json`; the stream copy is unaffected, and the receipt carries a
//!   `sidecar` event in its place, which takes the next `seq`. If the sidecar cannot be written
//!   the record stays inline in the receipt, an error is reported, and the run ends with status 4.
//! - **Redaction events.** For each place a declared secret was replaced in a line (and the head's
//!   effects, §5.3), a `redaction` event naming the line's `seq` follows it in the receipt.
//! - **Failures.** A sink that fails is dead for the rest of the run, and the failure is reported
//!   as an `error` line to the sinks that still work, once, before `end`. The run then ends with
//!   status 4, which takes precedence over a reported error (§3.4). A failure after `end` has
//!   begun is carried by the exit status alone.
//! - **`end`.** One per run; nothing follows it; `end(0)` after a reported error is refused.

mod direct;

use alloc::boxed::Box;
use alloc::collections::{BTreeSet, VecDeque};
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::Map;

use crate::digest::sha256_hex;
use crate::messages::{
    End, Error, HistoryTransform as HistoryTransformLine, ReceiptStep, Redaction, SchemaRef,
    Sidecar,
};
use crate::port::{Access, Clock, Filesystem, FsErrorKind, Randomness, StreamName, Streams};
use crate::write::copies::{Copies, with_receipt_extra};
use crate::write::declared::Supplied;
use crate::write::head::Head;
use crate::write::history::{
    HistoryRetained, HistoryTransform, HistoryUnavailable, HistoryWarning, NoStream,
    TransformIdentity, WithholdCause, retain_segments,
};
use crate::write::line::{Line, Wanted};
use crate::write::record::Record;
use crate::write::refusal::{Refusal, Violation};
use crate::write::retain::{
    Declared, Retained, Retention, StepWritten, retain_bundles_with_peer, unjudged_step,
};
use crate::write::scrub::Scrub;
use crate::write::start::{Started, remove_receipt_file};
use crate::write::unvalidated::{Unvalidated, Verdict, evaluate as evaluate_written};
use crate::write::withhold::{Check, Rendered, ScrubbedPointer, Withheld};

/// The size, in bytes of a line without its newline, above which the receipt stores the record
/// beside itself (spec §5).
pub const SIDECAR_THRESHOLD: usize = 65_536;

/// The exit status of a run whose protocol output, receipt or finalisation failed (spec §3.4).
pub const SINK_FAILED_STATUS: u8 = 4;

/// The exit status of a run that reported a structured error (spec §3.4).
pub const ERROR_STATUS: u8 = 2;

/// Where a line goes, besides the receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// Standard output and the receipt: a result.
    Stdout,
    /// Standard error and the receipt: an error or a warning.
    Stderr,
    /// The receipt alone: a reasoning step, progress.
    Receipt,
}

/// A package diagnostic after the core has checked its closed kind and trace shape.
#[derive(Clone, Copy)]
pub(crate) struct CapturedFailure<'a> {
    pub code: &'static str,
    pub problem: &'a str,
    pub remedy: Option<&'a str>,
    pub trace: Option<(&'static str, &'a str)>,
}

/// Which record fields belong solely to the receipt, and who provided them.
#[derive(Clone, Copy)]
enum ReceiptMembers<'a> {
    Shared,
    Tool(&'a [&'a str]),
    CapturedTrace,
    ReceiptWarning,
}

impl<'a> ReceiptMembers<'a> {
    fn copies(self, route: Route) -> Wanted {
        match (route, self) {
            (Route::Receipt, _) => Wanted::ReceiptAlone,
            (_, Self::CapturedTrace) => Wanted::WithCapturedTrace,
            _ => Wanted::StreamAndReceipt,
        }
    }

    fn names(self) -> &'a [&'a str] {
        match self {
            Self::Tool(names) => names,
            Self::CapturedTrace => &["detail"],
            _ => &[],
        }
    }
}

/// The events the writer owns, each with a method of its own.
const RESERVED_EVENTS: [&str; 6] = [
    "run",
    "startup.failed",
    "receipt.head",
    "sidecar",
    "redaction",
    "end",
];

/// A sink of a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sink {
    Stdout,
    Stderr,
    Receipt,
    Sidecar,
    Warning,
    /// The clock gave no time a line can hold: not a sink, a refused line.
    Clock,
}

impl Sink {
    /// The code of the error that reports this sink's failure (spec §6: stable, never prose).
    fn code(self) -> &'static str {
        match self {
            Self::Stdout => "sink.stdout_failed",
            Self::Stderr => "sink.stderr_failed",
            Self::Receipt => "sink.receipt_failed",
            Self::Sidecar => "sink.sidecar_failed",
            Self::Warning => "sink.warning_failed",
            Self::Clock => "port.clock_refused",
        }
    }

    /// What is said of it: fixed text, since the host's description may name a value.
    fn problem(self) -> &'static str {
        match self {
            Self::Stdout => "writing to standard output failed; later lines are not written there",
            Self::Stderr => "writing to standard error failed; later lines are not written there",
            Self::Receipt => "writing to the receipt failed; later lines are not written there",
            Self::Sidecar => "a record could not be stored beside the receipt",
            Self::Warning => "the receipt.relocated warning could not be written",
            Self::Clock => {
                "the clock gave no time a line can hold; a line was refused and the run ends with status 4"
            }
        }
    }
}

/// A terminal writer failure. A redaction refusal remains observable after later sink failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RunFailure {
    Delivery,
    Redaction,
}

/// What a run has done so far, to say how it ends.
#[derive(Debug)]
pub struct Run {
    started: Started,
    direct: Option<direct::Direct>,
    /// The schema documents the program holds, by `(id, version)`: a tool's record the scrub
    /// changed is held to its pair's document (spec §5.3).
    documents: Documents,
    /// The sidecar files this run stored, relative to the held directory: with the receipt they
    /// are one unit, and are taken back with it.
    sidecars: Vec<String>,
    /// The sinks that failed: nothing more is written to them.
    dead: Vec<Sink>,
    /// Failures not yet told to the run: each is an `error` line still to be written, in order.
    /// A line cannot be built with a clock that refuses, so they wait for a valid reading.
    pending: VecDeque<Pending>,
    /// The `(id, version)` pairs already warned as not checked: one warning per pair per run.
    unchecked: Unchecked,
    /// A sink failed: the run ends with status 4.
    failure: Option<RunFailure>,
    /// An `error` line was written: the run ends with status 2 unless a sink failed.
    reported_error: bool,
    /// A head that carries `redacted`, or a `redaction` event, may have reached the receipt
    /// (`end.redacted`, §3.3). Set fail closed and never cleared.
    redacted: bool,
    /// What the head declared that retention needs; empty until the head is written.
    declared: Declared,
    /// Bound output slots and occurrences not yet written in a `receipt.outputs` record.
    pub(crate) outputs: crate::write::outputs::OutputLog,
    phase: Phase,
}

/// The schema documents a run holds. It prints only how many: they are the tool's text.
#[derive(Default)]
struct Documents(Vec<(String, String, crate::schema::HeldSchema)>);

impl Documents {
    fn find(&self, id: &str, version: &str) -> Option<&crate::schema::HeldSchema> {
        self.0
            .iter()
            .find(|(i, v, _)| i == id && v == version)
            .map(|(_, _, document)| document)
    }
}

/// The `(id, version)` pairs already warned as not checked. The pairs are a tool's text and can
/// hold a declared secret, so its `Debug` shows only how many.
#[derive(Default)]
struct Unchecked(BTreeSet<(String, String)>);

impl core::fmt::Debug for Unchecked {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Unchecked")
            .field("pairs", &self.0.len())
            .finish()
    }
}

impl core::fmt::Debug for Documents {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("Documents").field(&self.0.len()).finish()
    }
}

/// Something the run still has to write, in order: a diagnostic of a failed sink, or the
/// `redaction` event of a place a secret was replaced. Each waits for a clock that can build its
/// line; none is a sink failure.
#[derive(Clone)]
enum Pending {
    RendererFailed,
    Diagnostic(Sink),
    Redaction {
        seq: u64,
        at: String,
        /// The event records a replacement in a warning about a withheld history line: the
        /// transform withholding it raises no warning either (spec §8), so a warning cannot
        /// raise warnings for ever through its own redaction events.
        quiet: bool,
    },
    /// A record that was withheld, with what is safe to say of it: the pointers of the fields
    /// that broke their schema and the record's schema pair (spec §5.3).
    Withheld {
        fields: Vec<ScrubbedPointer>,
        schema_id: String,
        schema_version: String,
    },
    /// A record withheld because redaction left it invalid under its declared schema, or because
    /// that document cannot be evaluated (spec §5.3): the structured error that stands in for it.
    Schema(Box<Withheld>),
    /// A warning about the shared history stream (spec §8): it is not an error and changes no
    /// status.
    History(HistoryWarning),
    /// A warning that a written tool record does not validate, or that its pair's document cannot
    /// be evaluated (ADR 0002): not an error, and it changes no status.
    Unvalidated(Box<Unvalidated>),
    /// The `receipt.step` that records the `seq` the projected stream copy's opening line took,
    /// which the receipt has no line at (spec §8).
    Projection {
        seq: u64,
        name: String,
        sha256: String,
    },
    /// The `secret.short` warning (spec §5.3): a supplied secret is short. Its text is fixed and
    /// says nothing of which secret or what value.
    ShortSecret,
    /// A record to write as it is, for the unit test of the branch that drops one that cannot be
    /// built.
    #[cfg(test)]
    Raw(Record),
}

impl core::fmt::Debug for Pending {
    /// Names the kind and counts what it holds: a pending item carries the tool's own strings (a
    /// schema pair, pointers into its record), and none of them is printed.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::RendererFailed => f.write_str("RendererFailed"),
            Self::ShortSecret => f.write_str("ShortSecret"),
            Self::Diagnostic(sink) => f.debug_tuple("Diagnostic").field(sink).finish(),
            Self::Redaction { seq, .. } => f
                .debug_struct("Redaction")
                .field("seq", seq)
                .finish_non_exhaustive(),
            Self::Withheld { fields, .. } => f
                .debug_struct("Withheld")
                .field("fields", &fields.len())
                .finish_non_exhaustive(),
            Self::Schema(_) => f.debug_struct("Schema").finish_non_exhaustive(),
            Self::History(_) => f.debug_struct("History").finish_non_exhaustive(),
            Self::Unvalidated(_) => f.debug_struct("Unvalidated").finish_non_exhaustive(),
            Self::Projection { seq, .. } => f
                .debug_struct("Projection")
                .field("seq", seq)
                .finish_non_exhaustive(),
            #[cfg(test)]
            Self::Raw(_) => f.debug_struct("Raw").finish_non_exhaustive(),
        }
    }
}

/// Where a run is: the head once, then lines, then `end` once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// Bootstrapped: the head is next.
    Started,
    /// The head is the receipt's first line: lines and `end` may follow.
    HeadWritten,
    /// `end` has begun.
    Ended,
}

/// How a run ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ended {
    /// The exit status the process exits with: `end.status`, unless a write failed after `end`
    /// began, which makes it 4 and leaves the `end` already written as it was.
    pub status: u8,
    /// The `end` line, when one was built.
    pub line: Option<Line>,
    /// An append to the shared history stream failed while `end` was written, with this kind:
    /// the append is unconfirmed, so the stream may lack the run's last line, or may hold it when
    /// the host failed after the bytes landed (a close error). Nothing may follow `end` (spec
    /// §3.3), so the run cannot say it in a line, and the status is unchanged, as for any stream
    /// failure (spec §8); the caller is told here.
    pub history_failed: Option<FsErrorKind>,
    /// The history transform withheld the `end` line from the stream, for this cause. Nothing may
    /// follow `end` (spec §3.3), so its warning cannot be written: the caller is told here. The
    /// status is unchanged, as for any withheld line.
    pub history_withheld: Option<WithholdCause>,
}

/// What one emission came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Emitted {
    /// The record's line, with the `seq` and `t` of the event: the stream's copy, and the
    /// receipt's too unless `receipt_copy` holds another.
    pub line: Line,
    /// The receipt's copy, when it carries members the stream's does not
    /// ([`Run::emit_with_receipt_extra`]): one event with `line`, its `seq` and `t`, other bytes.
    pub receipt_copy: Option<Line>,
    /// The receipt's copy was stored beside the receipt, which carries a `sidecar` event in its
    /// place.
    pub sidecar: Option<Line>,
    /// The receipt confirmed the event: its copy, or the `sidecar` reference to the stored copy,
    /// was appended whole and the append reported success. `false` means no confirmed append: the
    /// receipt sink failed on this append or had failed before (spec §5.4). A failure reported
    /// after the bytes landed (a close or flush error) is also `false`, so a later reader may still
    /// find the event; `false` never promises it is absent.
    pub receipt: bool,
}

impl Run {
    /// The checked callback diagnostic if the shared stream withheld the terminal
    /// line under an explicit refusal. The receipt has already ended, so no warning
    /// can be appended. The category is also returned in [`Ended::history_withheld`].
    pub fn history_refusal(&self) -> Option<&crate::write::HistoryRefusal> {
        if self.phase != Phase::Ended {
            return None;
        }
        self.pending.iter().find_map(|pending| match pending {
            Pending::History(HistoryWarning::Withheld(line)) => line.refusal(),
            _ => None,
        })
    }

    /// A run that has announced its receipt.
    pub fn new(started: Started) -> Self {
        Self {
            started,
            direct: None,
            documents: Documents::default(),
            sidecars: Vec::new(),
            dead: Vec::new(),
            pending: VecDeque::new(),
            unchecked: Unchecked::default(),
            failure: None,
            reported_error: false,
            redacted: false,
            declared: Declared::default(),
            outputs: crate::write::outputs::OutputLog {
                bound: BTreeSet::new(),
                pending: Vec::new(),
                next_slot: 1,
            },
            phase: Phase::Started,
        }
    }

    /// The run's started state: its writer, receipt and bootstrap line.
    pub fn started(&self) -> &Started {
        &self.started
    }

    /// Tells the run it holds the schema document for the pair `(id, version)`. A tool's record of
    /// that pair that the scrub changed is then held to the document before any copy is written:
    /// when redaction made it invalid, or the document cannot be evaluated, the record is
    /// withheld ([`Refusal::Withheld`], status 4, spec §5.3) and a structured error stands in
    /// for it. A record of a pair with no document, and a record the scrub did not change, are
    /// written as before.
    pub fn hold_schema(&mut self, id: &str, version: &str, document: serde_json::Value) {
        self.hold_schema_with_provenance(
            id,
            version,
            crate::schema::HeldSchema {
                document,
                inexact_numbers: Vec::new(),
            },
        );
    }

    pub(crate) fn hold_schema_with_provenance(
        &mut self,
        id: &str,
        version: &str,
        mut document: crate::schema::HeldSchema,
    ) {
        if let Some(existing) = self.documents.find(id, version)
            && existing.document == document.document
        {
            document
                .inexact_numbers
                .extend_from_slice(&existing.inexact_numbers);
            document.inexact_numbers.sort();
            document.inexact_numbers.dedup();
        }
        self.documents
            .0
            .retain(|(i, v, _)| !(i == id && v == version));
        self.started.history.hold_schema(id, version, &document);
        self.documents
            .0
            .push((String::from(id), String::from(version), document));
    }

    /// Hold the authoritative document for a protocol record supplied by the host tool.
    pub(crate) fn hold_shipped_for_tool(&mut self, record: &Record) {
        let id = record.schema_id();
        let version = record.schema_version();
        if id.starts_with("parley-vous.")
            && self.documents.find(id, version).is_none()
            && let Some(document) = crate::read::Validator::load_document(id, version)
        {
            self.hold_schema(id, version, document);
        }
    }

    /// Configures the transform that projects the run's copy on the shared history stream (spec
    /// §8, informative), before the head is written. The receipt is never projected. The
    /// transform is handed each record the receipt takes, as the receipt holds it, and what it
    /// returns reaches the stream only under the rules of [`HistoryTransform`]'s module: the
    /// envelope is the receipt line's, no declared secret the receipt line did not carry at that
    /// place, and re-validated against the schema for its exact pair (the shipped one for a
    /// `parley-vous.*` pair, the one [`Run::hold_schema`] holds for a tool's). A line it cannot
    /// pass is withheld from the stream with one warning naming its `seq`, written to stderr and
    /// the receipt; a warning never changes the exit status.
    ///
    /// The stream's copy then opens with a `parley-vous.history.transform` line naming the
    /// transform and the digest of its source ([`TransformIdentity`]), which takes the next `seq`
    /// before the head and is written to the stream alone, and the receipt records that `seq` in a
    /// `receipt.step` after the head. A run with no stream, or whose head does not declare it,
    /// writes neither, and its receipt is the one it writes with no transform. Calling it again
    /// before the head replaces the transform.
    ///
    /// # Errors
    ///
    /// [`Refusal::OutOfOrder`] once the head is written and [`Refusal::AfterEnd`] after `end`:
    /// nothing is configured, and the stream's copy is what it was.
    pub fn project_history(
        &mut self,
        identity: TransformIdentity,
        transform: Box<dyn HistoryTransform>,
    ) -> Result<(), Refusal> {
        match self.phase {
            Phase::Started => {}
            Phase::HeadWritten => return Err(Refusal::OutOfOrder),
            Phase::Ended => return Err(Refusal::AfterEnd),
        }
        self.started.history.project(identity, transform);
        for (id, version, document) in &self.documents.0 {
            self.started.history.hold_schema(id, version, document);
        }
        Ok(())
    }

    /// How many lines the history transform kept off the stream so far, the ones it withheld by
    /// returning nothing and the warnings about withheld lines included; 0 with no transform.
    pub fn withheld_from_history(&self) -> u64 {
        self.started.history.withheld()
    }

    /// Whether stdout, stderr, receipt or sidecar delivery has failed.
    pub fn sink_failed(&self) -> bool {
        !self.dead.is_empty()
    }

    /// Whether a requested record has been withheld because redaction prevented publication.
    pub fn redaction_refused(&self) -> bool {
        self.failure == Some(RunFailure::Redaction)
    }

    /// Gives the run up without ending it: takes back the receipt this run reserved and the
    /// sidecars it stored, and releases the directory held open since placement. It writes no
    /// line, `startup.failed` included. A caller that cannot go on after a refused head (it could
    /// not rebuild one) calls this instead of dropping the run, which would leave the directory
    /// held until the process exits.
    ///
    /// The receipt and its sidecars are one bundle (spec §5), and the order keeps it whole where
    /// it can: **the receipt goes first**, and only when it is gone are the sidecars it names
    /// removed. A receipt that cannot be removed keeps every sidecar, and each that is, or may be, still
    /// there is reported (one already gone is not). A sidecar that cannot be removed after the receipt went is reported alone. The
    /// return is the absolute path of every part of the bundle that remains or may remain: **empty
    /// only when nothing does**. It fails closed: a part is left out only when its absence is
    /// established (its removal succeeded, or the host said `NotFound`), so a listed path may or
    /// may not still exist, and an unlisted one is known gone. The directory is released whatever
    /// remains.
    ///
    /// On a run that has ended it does **nothing** and returns nothing left: the receipt is
    /// complete, `end` already released the directory, and a finished receipt is never taken back.
    pub fn abort<F: Filesystem>(self, fs: &mut F) -> Vec<String> {
        if self.phase == Phase::Ended {
            return Vec::new();
        }
        let place = &self.started.place;
        let mut left = Vec::new();
        let receipt_left = remove_receipt_file(fs, place);
        if receipt_left {
            left.push(place.path.clone());
        }
        for relative in &self.sidecars {
            let path = alloc::format!("{}/{relative}", place.dir);
            let removed = if receipt_left {
                // The receipt that names it is still there: the bundle stays whole, and the
                // sidecar is reported only if it is, or may be, still there (a name that is not
                // found is not a survivor).
                // Looked for through the held directory: the pathname may now name another place.
                // Without the handle, or when the host cannot tell, it is not shown to be gone.
                place.handle.is_some_and(|dir| {
                    fs.metadata_in(dir, relative)
                        .is_err_and(|e| e.kind() == FsErrorKind::NotFound)
                })
            } else if let Some(dir) = place.handle {
                match fs.remove_in(dir, relative) {
                    Ok(()) => true,
                    Err(e) => e.kind() == FsErrorKind::NotFound,
                }
            } else {
                false
            };
            if !removed {
                left.push(path);
            }
        }
        if let Some(dir) = place.handle {
            fs.close_dir(dir);
        }
        let mut history = self.started.history;
        history.close(fs);
        left
    }

    /// Lets go of a run that could not end (its `end` was refused, as by a clock that reads no
    /// time a line can hold): the receipt and its sidecars stay as written, with no `end`, which
    /// tells a reader the run did not finish (spec §5.4), and the directory held open since
    /// placement is released ([`Place::release`]). Unlike [`Run::abort`] it removes nothing. On a
    /// run that has ended it does nothing: `end` already released the directory.
    ///
    /// [`Place::release`]: super::Place::release
    pub fn release<F: Filesystem>(mut self, fs: &mut F) {
        self.started.place.release(fs);
        self.started.history.close(fs);
    }

    /// Writes every line still waiting (a diagnostic of a failed sink, a `redaction` event) now,
    /// so the next line takes exactly the writer's next `seq` ([`LineWriter::next_seq`]). A reader
    /// that measures a line before writing it calls this first.
    ///
    /// # Errors
    ///
    /// [`Refusal::ClockOutOfRange`] when the clock gives no time a waiting line can hold: the lines
    /// before it stay written and the rest still wait, and the run ends with status 4.
    ///
    /// [`LineWriter::next_seq`]: super::LineWriter::next_seq
    pub(crate) fn settle<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
    ) -> Result<(), Refusal> {
        self.drain(fs, clock, streams)
            .map_err(|e| self.port_refusal(e))
    }

    /// Whether the run has ended: nothing may follow `end`.
    pub fn has_ended(&self) -> bool {
        self.phase == Phase::Ended
    }

    /// The status the run's recorded conditions give so far: 4 once a sink or port failed or a
    /// record was withheld, 2 once an error was delivered, else 0. It is an observation, not what
    /// `end(0)` returns: after a delivered error `end(0)` is [`Refusal::StatusContradictsError`]
    /// and the run stays open, so the caller closes it with `end(2)`; after a failure `end` closes
    /// with 4 whatever it is given (but for the reserved statuses it refuses).
    pub fn status_now(&self) -> u8 {
        if self.failure.is_some() {
            SINK_FAILED_STATUS
        } else if self.reported_error {
            ERROR_STATUS
        } else {
            0
        }
    }

    /// Writes the receipt head as the receipt's first line, `seq` 1, then the relocation warning
    /// when the receipt is in the state directory (`seq` 2, spec §5), then a `redaction` event
    /// for each place the head's effects were replaced, and last the report of a stdout that
    /// refused the bootstrap line, so the head is first whatever stdout did (spec §3.4).
    ///
    /// # Errors
    ///
    /// | Refusal | Side effects | Recovery |
    /// | --- | --- | --- |
    /// | [`Refusal::OutOfOrder`] | none: nothing written, no `seq` | the head is written already: carry on with [`Run::emit`] and [`Run::end`] |
    /// | [`Refusal::AfterEnd`] | none | the run is closed: nothing to retry |
    /// | [`Refusal::SecretsDiffer`] | none | rebuild the head from the supplied-secret state the run's writer holds, and call again |
    /// | [`Refusal::ClockOutOfRange`] | none; the run ends with status 4 from now on (a failed port, spec §5.4) | call again when the clock reads a time a line can hold |
    /// | [`Refusal::PointerCarriesSecret`] | none | a redaction pointer in the head would carry a secret: rename the field |
    /// | any other refusal of [`Head::line`] | none | the head is not one the writer can write: build another |
    ///
    /// Until a head is written, `emit` and `end` refuse with [`Refusal::OutOfOrder`], so a run whose
    /// head cannot be built cannot close its receipt: the receipt it reserved is the caller's to
    /// remove.
    pub fn write_head<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        head: &Head,
        supplied: &Supplied,
    ) -> Result<(), Refusal> {
        match self.phase {
            Phase::Started => {}
            Phase::HeadWritten => return Err(Refusal::OutOfOrder),
            Phase::Ended => return Err(Refusal::AfterEnd),
        }
        // The stream is a write: one the head does not declare, its creation and its appends,
        // is not made (spec §4.3, §8).
        let undeclared = self
            .started
            .history
            .path()
            .is_some_and(|path| !Declared::of(head).covers_append_and_create(path));
        // A projected copy opens with the line that names its transform, before the head, so a
        // reader of the stream meets the projection before any line it projected (spec §8). It
        // is staged: built with its `seq` first, published only once the head is built, and
        // taken back with its `seq` when the head is refused, so a refusal changes nothing.
        // The head's secret state is checked first, before any clock is read or `seq` taken, so
        // a head refused for its secrets is refused as that whatever the clock says.
        head.check_supplied(&self.started.writer, supplied)?;
        match (self.started.triggered_by(), head.triggered_by()) {
            (Some(boot), Some(h)) if boot.run != h.run || boot.seq != h.seq => {
                return Err(Refusal::TriggeredByMismatch);
            }
            (None, Some(_)) => return Err(Refusal::TriggeredByMismatch),
            _ => {}
        }
        let before = self.started.writer.next_seq();
        let opening = if undeclared {
            Announcement::None
        } else {
            self.stage_projection(clock)?
        };
        let bootstrap_triggered_by = self.started.triggered_by().cloned();
        let line = match head.line_with_triggered_by(
            &mut self.started.writer,
            clock,
            supplied,
            bootstrap_triggered_by.as_ref(),
        ) {
            Ok(line) => line,
            Err(refusal) => {
                self.started.writer.rewind_to(before);
                return Err(self.clock_refusal(refusal));
            }
        };
        self.phase = Phase::HeadWritten;
        if undeclared {
            self.started.history.decline(fs, NoStream::Undeclared);
        }
        let opening = match opening {
            Announcement::None => None,
            Announcement::Line(opening) => Some((opening.to_bytes(), opening.seq(), opening.t())),
            Announcement::Unbuildable => {
                self.started.history.decline(fs, NoStream::Unannounced);
                None
            }
        };
        // Declared before performed (spec §4.3): nothing reaches the stream, and a missing
        // directory is not created, until the receipt has taken the head that declares it. The
        // opening line is placed first, then the head, so a reader of the stream still meets the
        // projection before any line it projected.
        self.started.history.hold();
        let (written, may_hold) = self.deliver_receipt_detail(fs, &line);
        let announced =
            self.started
                .history
                .establish(fs, written.is_ok(), &Declared::of(head), opening);
        // Retention acts on what the receipt declares: only a head the receipt took whole
        // declares a deletion, and a receipt that refused it cannot record one.
        if written.is_ok() {
            self.declared = Declared::of(head);
            // A dry run the bootstrap line announced on stdout stays one, whatever the head says
            // (spec §4.3): retention honours either.
            if announces_dry_run(&self.started.bootstrap) {
                self.declared.announce_dry_run();
            }
        }
        // The head's `redacted` field counts once the receipt may hold it: fail closed, since a
        // false claim hides a redaction and a true one only says the receipt is redacted.
        self.redacted |= head.redacted_any() && may_hold;
        let mut failures: Vec<Sink> = written.err().flatten().into_iter().collect();
        let relocation =
            self.started
                .write_relocation_to(fs, clock, streams, self.alive(Sink::Receipt));
        if relocation.receipt_failure.is_some() {
            failures.extend(self.kill(Sink::Receipt));
        }
        if relocation.stderr_failure.is_some() {
            failures.extend(self.kill(Sink::Stderr));
        }
        if relocation.refusal.is_some() {
            failures.extend(self.kill(Sink::Warning));
        }
        self.note_history();
        self.queue_redactions(&line);
        if let Some(relocated) = &relocation.line {
            self.queue_redactions(relocated);
        }
        // A stream asked for and not had is said once, after the head (spec §8: a warning, never
        // a failure).
        if let Some(why) = self.started.history.unavailable() {
            let warning = HistoryWarning::Unavailable(Box::new(why.clone()));
            self.pending.push_back(Pending::History(warning));
        }
        // The receipt says why it has no line at the `seq` the opening line took.
        if let Some((seq, identity)) = announced {
            self.pending.push_back(Pending::Projection {
                seq,
                name: String::from(identity.name()),
                sha256: String::from(identity.sha256()),
            });
        }
        // A short secret is said once, after the head, and only when the warning's fixed text
        // would be written as it is (flyingrobots/parley-vous#387).
        if super::short_secret::warns_of_short_secret(self.started.writer.secrets()) {
            self.pending.push_back(Pending::ShortSecret);
        }
        if self.started.stdout_failure.take().is_some() {
            failures.extend(self.kill(Sink::Stdout));
        }
        self.report(fs, clock, streams, &failures);
        Ok(())
    }

    /// Writes one record: to the stream its route names and to the receipt, as one event. A record
    /// of event `error` is a reported error and makes the run's status 2. An `error` or a
    /// `warning` goes to stderr whatever route is named (spec §1.2, §6).
    ///
    /// A sink that fails is not an error here: it is reported in the run and in its status.
    ///
    /// The requested record is never written when this returns an error, and takes no `seq`.
    /// Before it is built, though, queued diagnostics of earlier failures are written. So **a
    /// refusal that comes after the drain begins can leave diagnostics written and their `seq`s
    /// taken**, whether the drain's own clock refused or the record's own refusal came after a
    /// successful drain: the run is open, the diagnostics are not written again, and the call may
    /// be repeated or the run ended.
    ///
    /// # Errors
    ///
    /// | Refusal | Side effects | Recovery |
    /// | --- | --- | --- |
    /// | [`Refusal::OutOfOrder`] | none: nothing written, no `seq` | write the head ([`Run::write_head`]), then call again |
    /// | [`Refusal::AfterEnd`] | none | the run is closed: nothing to retry |
    /// | [`Refusal::ReservedEvent`] | none | use another event name; the run can still end |
    /// | [`Refusal::ClockOutOfRange`] while queued diagnostics are written | diagnostics before it stay written; the run ends with status 4 from now on (a failed port, spec §5.4), even if the call is repeated and succeeds | call again when the clock recovers |
    /// | [`Refusal::PointerCarriesSecret`] | none for the record: nothing of it is written and it takes no `seq`. A waiting diagnostic is drained first, so one drained earlier in the same call **stays written, in order, with its `seq`**. The record is withheld: the run ends with status 4 and an `error` (`output.record_withheld`) is written with the next call | the record names a field whose escaped pointer would carry a secret: rename the field or do not pass that value as a secret |
    /// | [`Refusal::ClockOutOfRange`] while building the record itself | queued diagnostics were written first and stay written; the record is not written | call again with the same record when the clock recovers. The refusal is a failed port: an `error` (`port.clock_refused`) is queued once and written with the next call, and the run ends with status 4 even if the retry succeeds. The reserved-name and event-secret checks, and scrubbing, run before the clock is read; rendering and the final line checks run after it, so the retry can still return any refusal of rendering or of the final line check, for example a number it cannot hold, a repeated name given through `Record::ordered`, or a schema violation such as a forbidden `null` |
    /// | [`Refusal::Unrepresentable`], [`Refusal::Invalid`], [`Refusal::EventCarriesSecret`] | as above: the record is withheld, the run ends with status 4, and an `error` (`output.record_withheld`, naming the fields that broke their schema as `fields` and the record's pair as `record_schema`) follows with the next call | change the record, or end the run |
    /// | any other refusal of [`LineWriter::line`](super::LineWriter::line) for the record (nesting, an owned member, no event) | queued diagnostics were written first and stay written; the record is not written | change the record, or end the run: it can still close its receipt |
    pub fn emit<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        route: Route,
        record: &Record,
        scrub: &Scrub<'_>,
    ) -> Result<Emitted, Refusal> {
        self.require_lines()?;
        self.emit_event(
            fs,
            clock,
            streams,
            route,
            record,
            ReceiptMembers::Shared,
            scrub,
        )
    }

    /// Writes one record as [`Run::emit`] does, with `receipt_extra` the members only the
    /// receipt's copy carries (`receiptExtra`, spec §1.3): the stream's copy is the record, the
    /// receipt's is the record with them, and both are one event with one `seq` and one `t`. A
    /// member of `receipt_extra` the record also carries (`event` included) must hold an equal
    /// JSON value and is written once, from the record. The record and the receipt's members are
    /// scrubbed as one record, so each replacement among them is recorded in a `redaction` event
    /// naming its place in the receipt's copy (§5.3); both copies are held to the schema document
    /// the run holds for the pair ([`Run::hold_schema`]) and neither is written when either is
    /// withheld. The receipt's copy is the one measured against [`SIDECAR_THRESHOLD`] and stored
    /// beside the receipt. On [`Route::Receipt`] (a record that is not an error or a warning) there
    /// is no stream copy, and the receipt takes the record with them as one line.
    ///
    /// An empty `receipt_extra` is [`Run::emit`]. Whatever `scrub` says, the receipt's own
    /// members are a tool's text: under [`Scrub::Writer`] the writer's exemptions (`verbatim`,
    /// its fixed positions such as `/name` and `/code`, its numbers, booleans and names) cover
    /// only the members the record's builder supplied, so a secret in a receipt member is
    /// replaced and recorded wherever it sits, on every route, and a writer-built record whose
    /// receipt member's replacement breaks the document the run holds is withheld (§5.3).
    ///
    /// # Errors
    ///
    /// Those of [`Run::emit`], and, before anything is written or a queued diagnostic drained,
    /// as callers' defects that change nothing in the run:
    ///
    /// | Refusal | Cause |
    /// | --- | --- |
    /// | [`Refusal::OwnedMember`] | `t`, `seq`, `run` or `_schema` in `receipt_extra`: the writer owns them |
    /// | [`Refusal::CopiesDisagree`] | a shared member holds another value (compared as handed over, before any scrub); `at` names it, scrubbed |
    /// | [`Refusal::TooDeep`] | `receipt_extra` nests beyond [`MAX_DEPTH`](super::MAX_DEPTH) |
    #[expect(
        clippy::too_many_arguments,
        reason = "the three ports, the route and the scrub of `emit`, and the event's two parts"
    )]
    pub fn emit_with_receipt_extra<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        route: Route,
        record: &Record,
        receipt_extra: &Map<String, serde_json::Value>,
        scrub: &Scrub<'_>,
    ) -> Result<Emitted, Refusal> {
        self.require_lines()?;
        if receipt_extra.is_empty() {
            return self.emit_event(
                fs,
                clock,
                streams,
                route,
                record,
                ReceiptMembers::Shared,
                scrub,
            );
        }
        let (whole, own) =
            with_receipt_extra(record, receipt_extra, self.started.writer.secrets())?;
        let own: Vec<&str> = own.iter().map(String::as_str).collect();
        self.emit_event(
            fs,
            clock,
            streams,
            route,
            &whole,
            ReceiptMembers::Tool(&own),
            scrub,
        )
    }

    /// Writes a `warning` to the receipt alone, not to standard error: the one case spec §1.2
    /// allows, a warning the tool opted out of its console copy, such as an
    /// [`InputWarning`](crate::write::InputWarning) whose [`console`](crate::write::InputWarning::console)
    /// is false. Otherwise as [`Run::emit`].
    ///
    /// # Errors
    ///
    /// Those of [`Run::emit`], and [`Refusal::WrongRoute`] for a record that is not a `warning`.
    pub fn emit_receipt_warning<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        record: &Record,
        scrub: &Scrub<'_>,
    ) -> Result<Emitted, Refusal> {
        self.require_lines()?;
        if record.event() != "warning" {
            return Err(Refusal::WrongRoute);
        }
        self.emit_event(
            fs,
            clock,
            streams,
            Route::Receipt,
            record,
            ReceiptMembers::ReceiptWarning,
            scrub,
        )
    }

    /// [`Run::emit`] of `record`, whose members named in `receipt_only` are the receipt's alone.
    /// For a receipt-only warning the route is kept (spec §1.2's receipt-only exception,
    /// [`Run::emit_receipt_warning`]); otherwise errors and warnings go to standard error.
    #[expect(
        clippy::too_many_arguments,
        reason = "the arguments of `emit_with_receipt_extra`, the extra already merged, and whether the route is kept as named"
    )]
    fn emit_event<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        route: Route,
        record: &Record,
        members: ReceiptMembers<'_>,
        scrub: &Scrub<'_>,
    ) -> Result<Emitted, Refusal> {
        check_route(record, route)?;
        // A diagnostic that waited for a clock is written ahead of this record, and this record
        // waits for it: a clock that refuses here refuses the record, which is as it was.
        self.drain(fs, clock, streams)
            .map_err(|e| self.port_refusal(e))?;
        // Errors and warnings are stderr's (spec §1.2, §6) whatever route the caller named, except
        // the receipt-only warning §1.2 allows (`emit_receipt_warning`).
        let route = if matches!(members, ReceiptMembers::ReceiptWarning) {
            route
        } else if matches!(record.event(), "error" | "warning") {
            Route::Stderr
        } else {
            route
        };
        let held = self
            .documents
            .find(record.schema_id(), record.schema_version());
        let check = Check {
            document: held.map(|schema| &schema.document),
            receipt_only: members.names(),
        };
        // With no stream copy, the receipt's is the one line; its own members are still scrubbed
        // as a tool's text.
        let copies = match self.started.writer.copies_checked(
            clock,
            record,
            scrub,
            &check,
            members.copies(route),
            held.map_or(&[], |schema| schema.inexact_numbers.as_slice()),
        ) {
            Ok(copies) => copies,
            Err(refusal) => return Err(self.output_refusal(refusal, record)),
        };
        if record.event() == "error" {
            self.reported_error = true;
        }
        let Copies {
            receipt: line,
            stream,
        } = copies;
        let mut failures: Vec<Sink> = Vec::new();
        let stream_alive = self.stream_alive(route);
        let stream_failure = self.deliver_stream(streams, stream.as_ref().unwrap_or(&line), route);
        let stream_took = stream_alive && stream_failure.is_none();
        failures.extend(stream_failure);
        let mut sidecar = None;
        let took;
        if line.text().len() > SIDECAR_THRESHOLD
            && self.alive(Sink::Receipt)
            && self.alive(Sink::Sidecar)
            && self.started.place.handle.is_some()
            && self.sidecar_reference_survives(&line)
        {
            match self.store_sidecar(fs, clock, &line) {
                Ok(event) => {
                    // The reference is returned only once the receipt has taken it.
                    let (written, may_hold) = self.deliver_receipt_detail(fs, &event);
                    took = written.is_ok();
                    if written.is_ok() {
                        sidecar = Some(event);
                    } else if !may_hold {
                        // The append cannot have left the reference (the receipt is gone, or no
                        // byte was written): the file it would name is an orphan, taken back
                        // through the held directory. When the reference may be there, the file
                        // stays, so a reader finds what it names.
                        let relative =
                            alloc::format!("{}/{}.json", self.started.writer.id(), line.seq());
                        self.retract_sidecar(fs, &relative);
                    }
                    failures.extend(written.err().flatten());
                }
                Err(sidecar_failures) => {
                    failures.extend(sidecar_failures);
                    let written = self.deliver_receipt(fs, &line);
                    took = written.is_ok();
                    failures.extend(written.err().flatten());
                }
            }
        } else {
            let written = self.deliver_receipt(fs, &line);
            took = written.is_ok();
            failures.extend(written.err().flatten());
        }
        // The receipt's copy holds every replacement of the event, each at its place there.
        self.queue_redactions(&line);
        // A tool's record whose pair has a document is held to it as published (ADR 0002): only
        // the copies a sink took.
        let stream_copy = stream.as_ref().unwrap_or(&line);
        let published: Vec<&str> = [(took, line.text()), (stream_took, stream_copy.text())]
            .into_iter()
            .filter_map(|(sent, text)| sent.then_some(text))
            .collect();
        self.queue_published(scrub, record, &published);
        self.report(fs, clock, streams, &failures);
        Ok(match stream {
            Some(stream) => Emitted {
                line: stream,
                receipt_copy: Some(line),
                sidecar,
                receipt: took,
            },
            None => Emitted {
                line,
                receipt_copy: None,
                sidecar,
                receipt: took,
            },
        })
    }

    /// Applies the retention policy to this tool's receipts in the run's receipt directory (spec
    /// §5.1), and records the decision as a `receipt.step` in the receipt. The rules, and the
    /// order they are applied in, are those of [`Retention`]'s module: only beneath the directory
    /// held since placement and never through a link, only under a `delete` bookkeeping effect
    /// the head declared, only this tool's receipts, never the run's own receipt or one still in
    /// flight, oldest first, nothing on a dry run, and each bundle as one, the receipt first.
    ///
    /// Within the count nothing is recorded. A deletion that fails is not a sink failure and does
    /// not change the exit status: the step and [`Retained::outcome`] say what remains.
    ///
    /// # Errors
    ///
    /// [`Refusal::OutOfOrder`] before the head and [`Refusal::AfterEnd`] after `end`: nothing is
    /// listed or deleted. A refusal of the step's own line (the clock's) is in [`Retained::step`],
    /// after the deletions it would have recorded.
    pub fn retain<F: Filesystem, C: Clock, S: Streams, R: Randomness>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        randomness: &mut R,
        policy: Retention,
    ) -> Result<Retained, Refusal> {
        self.retain_with_peer(fs, clock, streams, randomness, policy, None)
    }

    pub(crate) fn retain_with_peer<F: Filesystem, C: Clock, S: Streams, R: Randomness>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        randomness: &mut R,
        policy: Retention,
        peer: Option<crate::port::DirHandle>,
    ) -> Result<Retained, Refusal> {
        self.require_lines()?;
        let pass = retain_bundles_with_peer(
            fs,
            randomness,
            &self.started.place,
            &self.declared,
            policy,
            peer,
        );
        Ok(self.finish_retain(fs, clock, streams, policy, pass))
    }

    pub(crate) fn record_retention_stop<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        policy: Retention,
        stop: crate::write::Stop,
    ) -> Result<Retained, Refusal> {
        self.require_lines()?;
        let pass = crate::write::retain::Pass {
            recovery: crate::write::Recovery::default(),
            outcome: crate::write::RetentionOutcome::Stopped(stop),
            lock_left: None,
            unjudged: crate::write::retain::Unjudged::default(),
        };
        Ok(self.finish_retain(fs, clock, streams, policy, pass))
    }

    fn finish_retain<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        policy: Retention,
        pass: crate::write::retain::Pass,
    ) -> Retained {
        let mut record_step = |record: Result<Record, Refusal>| {
            // `emit` is Ok when a sink failed: whether the receipt took the step is the step's
            // own append (`Emitted::receipt`), not the sink's state after the lines that follow.
            let emitted = self.emit(
                fs,
                clock,
                streams,
                Route::Receipt,
                &record?,
                &Scrub::Writer { verbatim: &[] },
            )?;
            Ok(StepWritten {
                line: emitted.line,
                in_receipt: emitted.receipt,
            })
        };
        let recovery_step = pass.recovery.step_record().map(&mut record_step);
        let unjudged_step = unjudged_step(&pass.unjudged).map(&mut record_step);
        let step = pass.outcome.step_record(policy).map(&mut record_step);
        Retained {
            outcome: pass.outcome,
            step,
            recovery: pass.recovery,
            recovery_step,
            lock_left: pass.lock_left,
            unjudged: pass.unjudged.at_scan,
            unjudged_counted: pass.unjudged.counted,
            unjudged_step,
        }
    }

    /// Applies retention by day to the shared history stream (spec §5.1 for the stream, §8): keeps
    /// the UTC day the clock reads now and the days before it up to
    /// [`history_days`](super::history_days) in all, deletes older segments whole, and records the
    /// decision as a `receipt.step`. The rules are those of the history module's `retain`: only
    /// beneath the stream's directory held for the run, only under a `delete` bookkeeping effect
    /// the head declared, nothing on a clock past 9999-12-31, never a segment within the safety
    /// margin of [`HISTORY_MARGIN_DAYS`](super::HISTORY_MARGIN_DAYS) by the clock, the run's
    /// current segment or one modified within the last 24 hours by the filesystem's clock, each
    /// segment moved aside and checked again before it is deleted, so that a line another run
    /// appended up to that check is given back, not deleted (one an append that opened the
    /// segment earlier writes after the check is lost: the history module's "Threat model"), and
    /// nothing on a dry run. `randomness` names the
    /// quarantine.
    ///
    /// A run with no stream does nothing and records nothing. A deletion that fails is not a sink
    /// failure and does not change the exit status.
    ///
    /// # Errors
    ///
    /// [`Refusal::OutOfOrder`] before the head and [`Refusal::AfterEnd`] after `end`: nothing is
    /// listed or deleted. A refusal of the step's own line is in [`HistoryRetained::step`].
    pub fn retain_history<F: Filesystem, C: Clock, S: Streams, R: Randomness>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        randomness: &mut R,
    ) -> Result<HistoryRetained, Refusal> {
        self.require_lines()?;
        // The window is placed by the clock's reading now, never by the day the run started.
        let now = clock.wall();
        let outcome = retain_segments(fs, randomness, &self.started.history, &self.declared, now);
        let step = outcome.step_record().map(|record| {
            let emitted = self.emit(
                fs,
                clock,
                streams,
                Route::Receipt,
                &record?,
                &Scrub::Writer { verbatim: &[] },
            )?;
            Ok(StepWritten {
                line: emitted.line,
                in_receipt: emitted.receipt,
            })
        });
        Ok(HistoryRetained { outcome, step })
    }

    /// Queues the warning of a history append that failed, once: the stream ended for the run;
    /// and the warning of each line the transform withheld.
    fn note_history(&mut self) {
        if let Some(kind) = self.started.history.take_failure() {
            let warning = HistoryWarning::WriteFailed(kind);
            self.pending.push_back(Pending::History(warning));
        }
        // A line that could not be placed ended the stream: said once, as a stream not had.
        if let Some(cause) = self.started.history.take_ended() {
            let warning = HistoryWarning::Unavailable(Box::new(HistoryUnavailable::ended(cause)));
            self.pending.push_back(Pending::History(warning));
        }
        for mut line in self.started.history.take_withheld() {
            // Ordinary warnings go to the line writer with their original prose so it can
            // record redaction pointers. Only the terminal diagnostic bypasses that writer.
            if self.phase == Phase::Ended {
                line.scrub_terminal_refusal(self.started.writer.secrets());
            }
            let warning = HistoryWarning::Withheld(Box::new(line));
            self.pending.push_back(Pending::History(warning));
        }
    }

    /// Builds the opening line of the projected stream copy, when a transform is configured and
    /// the stream is open: `parley-vous.history.transform`, naming the transform (scrubbed like
    /// any text of the tool's) and its digest, with the next `seq`. Nothing is written here: the
    /// caller publishes it to the stream alone once the head is built. A line that cannot be built
    /// for a reason other than the clock is [`Announcement::Unbuildable`], and the stream is then
    /// given up ([`NoStream::Unannounced`]): a projected copy never goes out unannounced, and the
    /// receipt's whole copy never goes out in its place.
    ///
    /// # Errors
    ///
    /// The clock's refusal: nothing built, no `seq` taken, a failed port.
    pub(crate) fn producer(&self) -> &crate::messages::Producer {
        self.started.writer.producer()
    }

    fn stage_projection<C: Clock>(&mut self, clock: &mut C) -> Result<Announcement, Refusal> {
        let Some(identity) = self.started.history.to_announce() else {
            return Ok(Announcement::None);
        };
        let message = HistoryTransformLine {
            event: String::from("history.transform"),
            t: 0,
            seq: 0,
            run: String::new(),
            // `name` is a place the writer's scrub leaves alone: it is scrubbed here.
            name: self.started.writer.scrubbed(identity.name()),
            sha256: String::from(identity.sha256()),
            losses: identity.losses().clone(),
            schema: SchemaRef {
                id: String::from(HistoryTransformLine::SCHEMA_ID),
                version: String::from(HistoryTransformLine::SCHEMA_VERSION),
            },
            producer: crate::write::placeholder_producer(),
            extra: Map::new(),
        };
        let built = Record::from_message(&message).and_then(|record| {
            self.started
                .writer
                .line(clock, &record, &Scrub::Writer { verbatim: &[] })
        });
        match built {
            Ok(line) => Ok(Announcement::Line(Box::new(line))),
            Err(refusal @ Refusal::ClockOutOfRange { .. }) => Err(self.clock_refusal(refusal)),
            Err(_) => Ok(Announcement::Unbuildable),
        }
    }

    /// Reports an uncaught failure of the tool as the `error` the protocol requires, code
    /// `uncaught.exception` (spec §6). The problem is the tool's text and is scrubbed.
    ///
    /// # Errors
    ///
    /// As [`Run::emit`]: [`Refusal::OutOfOrder`] before the head, [`Refusal::AfterEnd`] after
    /// `end` (the process then exits 4, §3.3, and writes nothing), and the clock's refusal, retried
    /// when it recovers.
    pub fn uncaught<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        problem: &str,
    ) -> Result<Emitted, Refusal> {
        self.flush_outputs(fs, clock, streams)?;
        self.uncaught_with_context(fs, clock, streams, problem, None, None)
    }

    /// Reports a tool handler exception with optional remediation and a receipt-only stack.
    /// The writer owns the schema, event and code; it scrubs the caller's diagnostic text.
    ///
    /// # Errors
    ///
    /// A writer refusal under the same rules as [`Self::emit_with_receipt_extra`].
    pub fn uncaught_with_context<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        problem: &str,
        remedy: Option<&str>,
        stack: Option<&str>,
    ) -> Result<Emitted, Refusal> {
        self.report_failure(
            fs,
            clock,
            streams,
            CapturedFailure {
                code: "uncaught.exception",
                problem,
                remedy,
                trace: stack.map(|text| ("stack", text)),
            },
        )
    }

    /// The package lost a required diagnostic while formatting or reporting it. Its run
    /// remains open so delivered records can finish, but even a successful retry cannot
    /// retroactively deliver the missing output (§3.4).
    pub(crate) fn note_unreported_failure(&mut self) -> Result<(), Refusal> {
        self.require_lines()?;
        self.failure.get_or_insert(RunFailure::Delivery);
        Ok(())
    }

    /// Writes a fixed diagnosis selected by the core's caller boundary.
    pub(crate) fn report_failure<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        failure: CapturedFailure<'_>,
    ) -> Result<Emitted, Refusal> {
        self.require_lines()?;
        self.flush_outputs(fs, clock, streams)?;
        let CapturedFailure {
            code,
            problem,
            remedy,
            trace,
        } = failure;
        let problem = if problem.is_empty() {
            "an uncaught failure reported no message"
        } else {
            problem
        };
        let mut fields = Map::new();
        let members = match trace {
            Some((key, text)) => {
                fields.insert(String::from("detail"), serde_json::json!({(key):text}));
                ReceiptMembers::CapturedTrace
            }
            None => ReceiptMembers::Shared,
        };
        let record = error_record_with(code, problem, remedy, fields)?;
        self.emit_event(
            fs,
            clock,
            streams,
            Route::Stderr,
            &record,
            members,
            &Scrub::Writer { verbatim: &[] },
        )
    }

    /// Admission for end, before an adapter settles its inputs or the run writes diagnostics.
    pub(crate) fn check_end_status(&self, status: u8) -> Result<(), Refusal> {
        self.require_lines()?;
        // 3 is a startup failure, and 4 a failure the run must have recorded (spec §3.4).
        if status == 3 || (status == 4 && self.failure.is_none()) {
            return Err(Refusal::ReservedStatus);
        }
        // A failed sink fixes the status at 4 (spec §5.4): the tool's own `0` or `2` is not a
        // contradiction then, since it does not decide the status.
        if status == 0 && self.reported_error && self.failure.is_none() {
            return Err(Refusal::StatusContradictsError);
        }
        if status == 2 && !self.reported_error && self.failure.is_none() {
            return Err(Refusal::ReservedStatus);
        }
        Ok(())
    }

    /// Closes the run with `end`, to stdout and the receipt as one event, and gives the exit
    /// status. A sink that failed before makes the status 4 whatever `status` is; a write that
    /// fails during `end` makes the exit status 4 and leaves the `end` as it was written.
    ///
    /// The checks run in the order of the table. The `3`, `0` after an error and `2` with no
    /// error and no failed sink checks come before the override to `4` for a recorded sink
    /// failure, so a caller cannot name `3` and have it hidden by the failure. `end` is not
    /// written while a diagnostic a sink can take is still waiting: with a clock that never
    /// recovers neither can be built and the run cannot close (the exit status is then 4, for the
    /// caller to use).
    ///
    /// # Errors
    ///
    /// | Refusal | Side effects | Recovery |
    /// | --- | --- | --- |
    /// | [`Refusal::OutOfOrder`] | none: nothing written, no `seq`, the run stays open | write the head ([`Run::write_head`]) first, then end |
    /// | [`Refusal::AfterEnd`] | none | the run is closed: nothing to retry |
    /// | [`Refusal::ReservedStatus`] (`3`; `4` unless the run records a failure; or `2` with no reported error and no recorded failure. After a recorded failure `2` is accepted and the status becomes `4`, and `4` is accepted) | none, the run stays open | call again with an allowed status: `0`, `2` after a reported error or a failure, `4` only after a failure, or the tool's own |
    /// | [`Refusal::StatusContradictsError`] (`0` after a reported error, with no failure recorded: a failure fixes the status at 4) | none, the run stays open | call again with `2` |
    /// | [`Refusal::ClockOutOfRange`] (or another refusal of [`LineWriter::line`](super::LineWriter::line)) while queued diagnostics are written, or for `end` itself | **partial progress**: diagnostics written before it stay written, in order; the run is open | call `end` again when the clock recovers: it writes the rest, then `end` |
    pub fn end<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        status: u8,
    ) -> Result<Ended, Refusal> {
        self.check_end_status(status)?;
        // Known outputs are recorded before `end`, including when the caller made no completeness
        // claim: a missing claim never stops the writer recording an output it knows of.
        self.flush_outputs(fs, clock, streams)?;
        // A diagnostic a sink can still take is written before `end`, which fixes the run's
        // contents: with a clock that still refuses, so does `end`, and the run stays open.
        self.drain(fs, clock, streams)
            .map_err(|e| self.port_refusal(e))?;
        // A failure first seen while preparing end gets its warning before end. No sink has
        // received the provisional line, and the renderer has been disabled for the retry.
        let (status, line, bytes) = loop {
            let effective = if self.failure.is_some() {
                SINK_FAILED_STATUS
            } else {
                status
            };
            let line = self.end_line(clock, effective)?;
            let bytes = self.alive(Sink::Stdout).then(|| {
                self.started
                    .output
                    .bytes(&line, self.started.writer.secrets())
            });
            let renderer_failed = self.started.output.take_warning();
            // A last line the stream cannot place ends it, said before `end`, which nothing may
            // follow (spec §8).
            let history_ended = if renderer_failed {
                None
            } else {
                self.started.history.end_before_last(line.t())
            };
            if !renderer_failed && history_ended.is_none() {
                break (effective, line, bytes);
            }
            self.started.writer.rewind_to(line.seq());
            if renderer_failed {
                self.pending.push_back(Pending::RendererFailed);
            }
            if let Some(cause) = history_ended {
                let warning =
                    HistoryWarning::Unavailable(Box::new(HistoryUnavailable::ended(cause)));
                self.pending.push_back(Pending::History(warning));
            }
            self.drain(fs, clock, streams)
                .map_err(|e| self.port_refusal(e))?;
        };
        self.phase = Phase::Ended;
        let stdout_failed = bytes.is_some_and(|bytes| {
            super::human::write_bytes(streams, StreamName::Stdout, &bytes).is_err()
        });
        if stdout_failed {
            self.kill(Sink::Stdout);
        }
        let receipt_failed = self.deliver_receipt(fs, &line).err().flatten().is_some();
        // The directory held open since placement is let go with the last line, and so is the
        // stream's.
        if let Some(dir) = self.started.place.handle.take() {
            fs.close_dir(dir);
        }
        self.started.history.close(fs);
        let exit = if !stdout_failed && !receipt_failed {
            status
        } else {
            SINK_FAILED_STATUS
        };
        // The queue was drained before `end`: a stream failure in it now came with `end`.
        let history_failed = self.pending.iter().find_map(|item| match item {
            Pending::History(HistoryWarning::WriteFailed(kind)) => Some(*kind),
            _ => None,
        });
        // So did the transform's withholding of `end`, whose warning nothing may follow.
        let history_withheld = self.pending.iter().find_map(|item| match item {
            Pending::History(HistoryWarning::Withheld(line)) => Some(line.cause()),
            _ => None,
        });
        Ok(Ended {
            status: exit,
            line: Some(line),
            history_failed,
            history_withheld,
        })
    }

    fn end_line<C: Clock>(&mut self, clock: &mut C, status: u8) -> Result<Line, Refusal> {
        let message = End {
            event: String::from("end"),
            t: 0,
            seq: 0,
            run: String::new(),
            status: i64::from(status),
            receipt: self.started.place.path.clone(),
            redacted: self.redacted,
            schema: SchemaRef {
                id: String::from(End::SCHEMA_ID),
                version: String::from(End::SCHEMA_VERSION),
            },
            producer: crate::write::placeholder_producer(),
            extra: Map::new(),
        };
        let record = Record::from_message(&message)?;
        self.started
            .writer
            .line(clock, &record, &Scrub::Writer { verbatim: &[] })
            .map_err(|e| self.clock_refusal(e))
    }

    /// A clock that cannot give a time a line can hold is a failed port (spec §5.4): the run ends
    /// with status 4 even if a retry succeeds, since the caller may have dropped what was refused.
    fn port_refusal(&mut self, refusal: Refusal) -> Refusal {
        if matches!(refusal, Refusal::ClockOutOfRange { .. }) {
            self.failure.get_or_insert(RunFailure::Delivery);
        }
        refusal
    }

    /// The schema diagnostic queued by the latest refused emit. The bridge renders it with
    /// the same line writer that will publish it when the pending diagnostics drain.
    pub(crate) fn queued_schema_refusal(&self) -> Option<&Withheld> {
        match self.pending.back() {
            Some(Pending::Schema(withheld)) => Some(withheld),
            _ => None,
        }
    }

    /// What a refusal of a record means for the run. A clock that cannot give a time is a failed
    /// port, told of once it recovers; a record the writer could not write (a number it cannot
    /// hold, a line that breaks §1.5, a secret as the event or in a pointer) is output that was
    /// withheld: the run ends with status 4 and says so in an `error` written with the next call,
    /// naming the fields that broke their schema and the record's schema pair (spec §3.4, §5.3,
    /// §5.4). The refusals that say the caller built the record wrong change nothing.
    fn output_refusal(&mut self, refusal: Refusal, record: &Record) -> Refusal {
        // A record redaction made invalid under its declared schema: the structured error that
        // stands in for it names the fields and the schema pair, from what the check found.
        if let Refusal::Withheld(withheld) = &refusal {
            self.failure = Some(RunFailure::Redaction);
            // The queued copy is the writer's own to scrub as it writes the error, and so to
            // record the replacements; the copy that leaves the run holds no secret in its identity.
            self.pending.push_back(Pending::Schema(withheld.clone()));
            let writer = &self.started.writer;
            let scrubbed = withheld.with_identity_scrubbed(&|text| writer.scrubbed(text));
            return Refusal::Withheld(Box::new(scrubbed));
        }
        if matches!(
            refusal,
            Refusal::Unrepresentable { .. }
                | Refusal::Invalid(_)
                | Refusal::EventCarriesSecret
                | Refusal::PointerCarriesSecret
        ) {
            self.failure.get_or_insert(RunFailure::Delivery);
            // Every place the line broke its schema, not the first the check found.
            let mut raw_fields = self.started.writer.take_refused_at();
            if raw_fields.is_empty()
                && let Refusal::Invalid(
                    Violation::Type { at } | Violation::Null { at } | Violation::Integer { at, .. },
                ) = &refusal
            {
                raw_fields.push(at.clone());
            }
            let fields: Vec<ScrubbedPointer> = raw_fields
                .iter()
                .map(|raw| self.started.writer.scrub_pointer(raw))
                .collect();
            // The schema pair is the tool's text and is kept as it came: the error's own line
            // scrubs it once, as it is written, and records the replacement (spec §5.3). The queue
            // prints none of it (`Pending`'s `Debug`).
            self.pending.push_back(Pending::Withheld {
                fields,
                schema_id: String::from(record.schema_id()),
                schema_version: String::from(record.schema_version()),
            });
            return refusal;
        }
        self.clock_refusal(refusal)
    }

    /// A clock refusal of a line the run was asked for: a failed port, and a diagnostic is queued
    /// (once) for the next valid reading, so the failed run says why.
    fn clock_refusal(&mut self, refusal: Refusal) -> Refusal {
        if matches!(refusal, Refusal::ClockOutOfRange { .. }) {
            self.failure.get_or_insert(RunFailure::Delivery);
            let queued = self
                .pending
                .iter()
                .any(|item| matches!(item, Pending::Diagnostic(Sink::Clock)));
            if !queued {
                self.pending.push_back(Pending::Diagnostic(Sink::Clock));
            }
        }
        refusal
    }

    /// Lines and `end` need the head before them and nothing after `end`.
    pub(crate) fn require_lines(&self) -> Result<(), Refusal> {
        match self.phase {
            Phase::HeadWritten => Ok(()),
            Phase::Started if self.direct.is_some() => Ok(()),
            Phase::Started => Err(Refusal::OutOfOrder),
            Phase::Ended => Err(Refusal::AfterEnd),
        }
    }

    /// Marks `sink` dead, and says whether this is news.
    fn kill(&mut self, sink: Sink) -> Option<Sink> {
        self.failure.get_or_insert(RunFailure::Delivery);
        if !matches!(sink, Sink::Warning | Sink::Clock) {
            if self.dead.contains(&sink) {
                return None;
            }
            self.dead.push(sink);
        }
        Some(sink)
    }

    fn alive(&self, sink: Sink) -> bool {
        !self.dead.contains(&sink)
    }

    /// Writes the line to its stream and the receipt. The sinks that failed now are returned.
    fn deliver<F: Filesystem, S: Streams>(
        &mut self,
        fs: &mut F,
        streams: &mut S,
        line: &Line,
        route: Route,
    ) -> Vec<Sink> {
        let mut failed: Vec<Sink> = Vec::new();
        failed.extend(self.deliver_stream(streams, line, route));
        failed.extend(self.deliver_receipt(fs, line).err().flatten());
        failed
    }

    fn deliver_stream<S: Streams>(
        &mut self,
        streams: &mut S,
        line: &Line,
        route: Route,
    ) -> Option<Sink> {
        let (name, sink, alive) = match route {
            Route::Stdout => (StreamName::Stdout, Sink::Stdout, self.alive(Sink::Stdout)),
            Route::Stderr => (StreamName::Stderr, Sink::Stderr, self.alive(Sink::Stderr)),
            Route::Receipt => return None,
        };
        if !alive
            || self
                .started
                .output
                .write(streams, name, line, self.started.writer.secrets())
                .is_ok()
        {
            return None;
        }
        self.kill(sink)
    }

    /// Appends `line` to the receipt. `Ok` is a line that was written; `Err` is one that was not:
    /// with the sink that failed just now, or `None` when the receipt was dead already.
    fn deliver_receipt<F: Filesystem>(
        &mut self,
        fs: &mut F,
        line: &Line,
    ) -> Result<(), Option<Sink>> {
        self.deliver_receipt_detail(fs, line).0
    }

    /// As [`Run::deliver_receipt`], and whether the receipt may now hold the line, wholly or in
    /// part: a write that failed after some bytes landed (a close or flush error, a short write)
    /// may have, and only a receipt that was not there, or a write refused before any byte, cannot
    /// have. Evidence of a redaction is counted fail closed on that.
    fn deliver_receipt_detail<F: Filesystem>(
        &mut self,
        fs: &mut F,
        line: &Line,
    ) -> (Result<(), Option<Sink>>, bool) {
        if !self.alive(Sink::Receipt) {
            return (Err(None), false);
        }
        // `Fail`: a receipt that was removed while the run was writing is not created again.
        let appended = self.started.append_receipt(fs, line);
        self.note_history();
        match appended {
            Ok(()) => (Ok(()), true),
            Err(e) => {
                let may_hold = match e.kind() {
                    FsErrorKind::NotFound | FsErrorKind::InvalidPath => false,
                    FsErrorKind::ShortWrite { written } => written > 0,
                    _ => true,
                };
                (Err(self.kill(Sink::Receipt)), may_hold)
            }
        }
    }

    /// Takes back a sidecar file this run stored, through the held directory. The ledger forgets it
    /// only once it is gone (removed, or not there): a removal that failed leaves it on the ledger
    /// for a later attempt, the abort's among them.
    fn retract_sidecar<F: Filesystem>(&mut self, fs: &mut F, relative: &str) {
        let Some(dir) = self.started.place.handle else {
            return;
        };
        let gone = match fs.remove_in(dir, relative) {
            Ok(()) => true,
            Err(e) => e.kind() == FsErrorKind::NotFound,
        };
        if gone {
            self.sidecars.retain(|stored| stored != relative);
        }
    }

    /// Whether the `sidecar` event for `line` would name what is stored: the event is scrubbed
    /// like any line, and a declared secret inside its `path` (`json`, a digit of the `seq`) would
    /// rewrite the reference to a name no file has. Then the record stays inline, which a sidecar
    /// is optional for (spec §5).
    fn sidecar_reference_survives(&self, line: &Line) -> bool {
        let relative = alloc::format!("{}/{}.json", self.started.writer.id(), line.seq());
        !self.started.writer.holds_secret_in(&relative)
    }

    /// Stores `line`'s record beside the receipt and builds the `sidecar` event that stands in
    /// its place. Nothing of the event is written here.
    fn store_sidecar<F: Filesystem, C: Clock>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        line: &Line,
    ) -> Result<Line, Vec<Sink>> {
        let relative = alloc::format!("{}/{}.json", self.started.writer.id(), line.seq());
        let bytes = line.text().as_bytes();
        // The bundle moves as one: the file, and the directory for the run, are created beneath
        // the receipt's own directory by the port's `create_new_in`, which a host anchors to a
        // handle for it and checks on every component, so a link swapped in anywhere on the way
        // is never written through.
        let Some(dir) = self.started.place.handle else {
            return Err(Vec::new());
        };
        let stored = fs
            .create_new_in(dir, &relative, bytes, Access::OwnerOnly)
            .map_err(|_| ());
        if stored.is_err() {
            return Err(Vec::from_iter(self.kill(Sink::Sidecar)));
        }
        self.sidecars.push(relative.clone());
        let message = Sidecar {
            event: String::from("sidecar"),
            t: 0,
            seq: 0,
            run: String::new(),
            source: i64::try_from(line.seq()).unwrap_or(i64::MAX),
            path: relative.clone(),
            bytes: i64::try_from(bytes.len()).unwrap_or(i64::MAX),
            sha256: sha256_hex(bytes),
            schema: SchemaRef {
                id: String::from(Sidecar::SCHEMA_ID),
                version: String::from(Sidecar::SCHEMA_VERSION),
            },
            producer: crate::write::placeholder_producer(),
            extra: Map::new(),
        };
        let built = Record::from_message(&message).and_then(|record| {
            self.started
                .writer
                .line(clock, &record, &Scrub::Writer { verbatim: &[] })
        });
        // The record stays inline when its stand-in cannot be built, and the file this call
        // stored, which no reference will name, is taken back through the same handle.
        built.map_err(|_| {
            self.retract_sidecar(fs, &relative);
            Vec::from_iter(self.kill(Sink::Sidecar))
        })
    }

    /// Queues a `redaction` event for each place `line` had a secret replaced. They are written
    /// after the line, in order, as soon as the clock allows: a clock that refuses is not a sink
    /// failure, and `end` is not written while one still waits.
    /// Whether the stream `route` names is still alive (the receipt route has none).
    fn stream_alive(&self, route: Route) -> bool {
        match route {
            Route::Stdout => self.alive(Sink::Stdout),
            Route::Stderr => self.alive(Sink::Stderr),
            Route::Receipt => false,
        }
    }

    /// Evaluates the copies of `record` a sink took (`published`) against its pair's document and
    /// queues the warning that calls for (ADR 0002).
    fn queue_published(&mut self, scrub: &Scrub<'_>, record: &Record, published: &[&str]) {
        let document = self
            .documents
            .find(record.schema_id(), record.schema_version());
        let verdict = written_verdict(scrub, document, published, self.started.writer.secrets());
        self.queue_unvalidated(verdict, record);
    }

    /// Queues the warning a written tool record's verdict calls for (ADR 0002): one per invalid
    /// record, one per pair whose document cannot be evaluated.
    fn queue_unvalidated(&mut self, verdict: Option<Verdict>, record: &Record) {
        let id = String::from(record.schema_id());
        let version = String::from(record.schema_version());
        match verdict {
            None | Some(Verdict::Valid) => {}
            Some(Verdict::Invalid(at)) => {
                self.pending
                    .push_back(Pending::Unvalidated(Box::new(Unvalidated::Invalid {
                        id,
                        version,
                        at,
                    })));
            }
            Some(Verdict::Unchecked) => {
                if self.unchecked.0.insert((id.clone(), version.clone())) {
                    self.pending.push_back(Pending::Unvalidated(Box::new(
                        Unvalidated::Unchecked { id, version },
                    )));
                }
            }
        }
    }

    /// The record a queued item stands for, built for this run's writer.
    fn build_pending(&self, item: &Pending) -> Result<Record, Refusal> {
        match item {
            Pending::RendererFailed => super::record::warning(
                "human.renderer_failed",
                "the tool's human renderer failed; the run now uses default prose",
                "fix the renderer; the receipt is complete regardless",
            ),
            Pending::Diagnostic(sink) => error_record(sink.code(), sink.problem()),
            Pending::Withheld {
                fields,
                schema_id,
                schema_version,
                ..
            } => withheld_record(
                &Rendered::of(fields, self.started.writer.secrets()),
                schema_id,
                schema_version,
            ),
            Pending::Schema(withheld) => withheld.to_record(&self.started.writer),
            Pending::History(warning) => warning.to_record(),
            Pending::Unvalidated(warning) => warning.to_record(&self.started.writer),
            Pending::Projection { seq, name, sha256 } => projection_step(*seq, name, sha256),
            Pending::ShortSecret => super::short_secret::short_secret_record(),
            #[cfg(test)]
            Pending::Raw(record) => Ok(record.clone()),
            Pending::Redaction { seq, at, .. } => redaction_record(*seq, at),
        }
    }

    fn queue_redactions(&mut self, line: &Line) {
        self.queue_redactions_quiet(line, false);
    }

    /// As [`Run::queue_redactions`], marking each event `quiet` when `line` is a warning about a
    /// withheld history line.
    fn queue_redactions_quiet(&mut self, line: &Line, quiet: bool) {
        for place in line.redacted_at() {
            self.pending.push_back(Pending::Redaction {
                seq: line.seq(),
                at: place.clone(),
                quiet,
            });
        }
    }

    /// Queues each failure to be reported once, and writes what can be written now.
    fn report<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        failures: &[Sink],
    ) {
        self.pending
            .extend(failures.iter().copied().map(Pending::Diagnostic));
        // What cannot be written now stays queued: the next write, or `end`, tries again. The
        // clock that refused is a failed port all the same.
        if let Err(refusal) = self.drain(fs, clock, streams) {
            let _ = self.port_refusal(refusal);
        }
    }

    /// Writes the queued diagnostics as `error` lines to the sinks that still work, in order.
    /// A failure found while writing one joins the queue, so each is reported once.
    ///
    /// # Errors
    ///
    /// The refusal of the line that could not be built (the clock's): that diagnostic and those
    /// after it stay queued. A queue no sink can take is dropped: there is nowhere to say it.
    fn drain<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
    ) -> Result<(), Refusal> {
        loop {
            if self.started.output.take_warning() {
                self.pending.push_back(Pending::RendererFailed);
            }
            let Some(item) = self.pending.front().cloned() else {
                break;
            };
            let sinks_left = match item {
                Pending::RendererFailed
                | Pending::ShortSecret
                | Pending::Diagnostic(_)
                | Pending::Withheld { .. }
                | Pending::Schema(_)
                | Pending::History(_)
                | Pending::Unvalidated(_) => self.alive(Sink::Stderr) || self.alive(Sink::Receipt),
                Pending::Projection { .. } => self.alive(Sink::Receipt),
                #[cfg(test)]
                Pending::Raw(_) => true,
                Pending::Redaction { .. } => self.alive(Sink::Receipt),
            };
            let built = self.build_pending(&item);
            // Nowhere to say it, or not a record that can be built: it is dropped.
            let (true, Ok(record)) = (sinks_left, built) else {
                self.pending.pop_front();
                continue;
            };
            // A pointer is writer-built from what the scrub already replaced: it is not scrubbed
            // again (its segments name the replaced keys, `[redacted]`, never the secret).
            let scrub = Scrub::Writer { verbatim: &["at"] };
            let line = match self.started.writer.line(clock, &record, &scrub) {
                Ok(line) => line,
                // The clock may recover: the item waits, and so does everything behind it.
                Err(refusal @ Refusal::ClockOutOfRange { .. }) => return Err(refusal),
                // Any other refusal is permanent, and no retry changes it: the item is dropped so
                // it cannot block the run, and the run keeps the status 4 of a failed output.
                Err(_) => {
                    self.pending.pop_front();
                    self.failure.get_or_insert(RunFailure::Delivery);
                    continue;
                }
            };
            self.pending.pop_front();
            let found = match item {
                Pending::RendererFailed
                | Pending::ShortSecret
                | Pending::Diagnostic(_)
                | Pending::Withheld { .. }
                | Pending::Schema(_)
                | Pending::History(_)
                | Pending::Unvalidated(_) => {
                    // Where the error's own line was scrubbed before it was built is recorded too.
                    let replaced: Vec<String> = match &item {
                        Pending::Schema(withheld) => withheld.replaced_at(&self.started.writer),
                        // Field pointers were scrubbed when the line was checked: each that holds
                        // the marker names a replacement in this line's own `fields`.
                        Pending::Withheld { fields, .. } => {
                            Rendered::of(fields, self.started.writer.secrets())
                                .replaced_places("/fields/")
                        }
                        _ => Vec::new(),
                    };
                    let line = line.with_redacted_at(&replaced);
                    // A warning about a withheld line that the transform withholds in turn raises
                    // no warning of its own (spec §8: the stream's gaps, not the warnings, are
                    // what it is missing).
                    let quiet = matches!(item, Pending::History(HistoryWarning::Withheld(_)));
                    self.started.history.set_quiet(quiet);
                    let found = self.deliver(fs, streams, &line, Route::Stderr);
                    self.started.history.set_quiet(false);
                    // A diagnostic is a line like any other: a secret replaced in it is recorded,
                    // and the events that record it carry the warning's quiet.
                    self.queue_redactions_quiet(&line, quiet);
                    found
                }
                Pending::Projection { .. } => {
                    let found = self.deliver_receipt(fs, &line).err().flatten();
                    self.queue_redactions(&line);
                    found.into_iter().collect()
                }
                Pending::Redaction { quiet, .. } => {
                    self.started.history.set_quiet(quiet);
                    let (written, may_hold) = self.deliver_receipt_detail(fs, &line);
                    self.started.history.set_quiet(false);
                    // `end.redacted` is true once the receipt may hold a redaction event.
                    self.redacted |= may_hold;
                    written.err().flatten().into_iter().collect()
                }
                #[cfg(test)]
                Pending::Raw(_) => self.deliver(fs, streams, &line, Route::Stderr),
            };
            self.pending
                .extend(found.into_iter().map(Pending::Diagnostic));
        }
        Ok(())
    }
}

/// The opening line of a projected stream copy, staged until the head is built.
enum Announcement {
    /// No transform, no stream, or a stream the head does not declare.
    None,
    /// The line, its `seq` taken, to publish to the stream alone.
    Line(Box<Line>),
    /// It cannot be built: the stream is given up.
    Unbuildable,
}

/// Whether `record` may be emitted on `route`: not a reserved event; standard error for errors and
/// warnings only (spec §1.2, §6); a result to standard output and the receipt, never the receipt
/// alone (spec §1.2).
fn check_route(record: &Record, route: Route) -> Result<(), Refusal> {
    if RESERVED_EVENTS.contains(&record.event()) {
        return Err(Refusal::ReservedEvent);
    }
    if route == Route::Stderr && !matches!(record.event(), "error" | "warning") {
        return Err(Refusal::WrongRoute);
    }
    if route == Route::Receipt && record.event() == "result" {
        return Err(Refusal::WrongRoute);
    }
    Ok(())
}

/// What a written record's copies show against its pair's document (ADR 0002): a warning, never a
/// refusal, and only for a tool's record (`Scrub::Tool`) whose pair has a document; a
/// writer-built record is never evaluated, so a warning never raises another.
fn written_verdict(
    scrub: &Scrub<'_>,
    document: Option<&crate::schema::HeldSchema>,
    published: &[&str],
    secrets: &crate::write::secrets::SecretSet,
) -> Option<Verdict> {
    let (Scrub::Tool, Some(document)) = (scrub, document) else {
        return None;
    };
    if published.is_empty() {
        return None;
    }
    Some(evaluate_written(document, published, secrets))
}

/// The `receipt.step` that records the `seq` the projected stream copy's opening line took.
fn projection_step(seq: u64, name: &str, sha256: &str) -> Result<Record, Refusal> {
    let message = ReceiptStep {
        event: String::from("receipt.step"),
        t: 0,
        seq: 0,
        run: String::new(),
        decision: alloc::format!("the shared stream's copy of this run is a projection by {name}"),
        because: alloc::format!(
            "a history transform is configured, so the stream copy is narrowed and says so: seq {seq} is reserved for its parley-vous.history.transform line, which is written only to the stream (whether that append succeeded, failed or is uncertain), and is why this receipt has no line at that seq. The transform's source digests to {sha256}. The receipt is never projected (spec §8, informative)"
        ),
        detail: None,
        schema: SchemaRef {
            id: String::from(ReceiptStep::SCHEMA_ID),
            version: String::from(ReceiptStep::SCHEMA_VERSION),
        },
        producer: crate::write::placeholder_producer(),
        extra: Map::new(),
    };
    Record::from_message(&message)
}

/// Whether the bootstrap line announced a dry run (`dry_run: true`).
fn announces_dry_run(bootstrap: &Line) -> bool {
    serde_json::from_str::<Map<String, serde_json::Value>>(bootstrap.text())
        .is_ok_and(|line| line.get("dry_run") == Some(&serde_json::Value::Bool(true)))
}

fn redaction_record(seq: u64, at: &str) -> Result<Record, Refusal> {
    let message = Redaction {
        event: String::from("redaction"),
        t: 0,
        seq: 0,
        run: String::new(),
        r#in: i64::try_from(seq).unwrap_or(i64::MAX),
        at: String::from(at),
        schema: SchemaRef {
            id: String::from(Redaction::SCHEMA_ID),
            version: String::from(Redaction::SCHEMA_VERSION),
        },
        producer: crate::write::placeholder_producer(),
        extra: Map::new(),
    };
    Record::from_message(&message)
}

/// The error that says a record was withheld: which fields broke their schema, as JSON Pointers,
/// and the record's schema by its `id` and `version` (spec §5.3). Never the value or the
/// validator's message.
fn withheld_record(
    fields: &Rendered,
    schema_id: &str,
    schema_version: &str,
) -> Result<Record, Refusal> {
    let mut extra = Map::new();
    extra.insert(
        String::from("fields"),
        serde_json::Value::Array(
            fields
                .texts
                .iter()
                .map(|f| serde_json::Value::String(f.clone()))
                .collect(),
        ),
    );
    // A pointer that carries a secret even as the placeholder is counted, not written.
    if fields.omitted > 0 {
        extra.insert(
            String::from("withheld_pointers"),
            serde_json::Value::from(fields.omitted),
        );
    }
    let mut pair = Map::new();
    pair.insert(
        String::from("id"),
        serde_json::Value::String(String::from(schema_id)),
    );
    pair.insert(
        String::from("version"),
        serde_json::Value::String(String::from(schema_version)),
    );
    extra.insert(
        String::from("record_schema"),
        serde_json::Value::Object(pair),
    );
    // The field pointers are written as they are: each was checked against this writer's secrets
    // when it was rendered.
    Ok(error_record_with(
        "output.record_withheld",
        "a record could not be written and was withheld; the run ends with status 4",
        None,
        extra,
    )?
    .with_verbatim_places(fields.places("/fields/")))
}

fn error_record(code: &str, problem: &str) -> Result<Record, Refusal> {
    error_record_with(code, problem, None, Map::new())
}

fn error_record_with(
    code: &str,
    problem: &str,
    remedy: Option<&str>,
    extra: Map<String, serde_json::Value>,
) -> Result<Record, Refusal> {
    let message = Error {
        event: String::from("error"),
        t: 0,
        seq: 0,
        run: String::new(),
        code: String::from(code),
        problem: String::from(problem),
        measured: None,
        limit: None,
        remedy: remedy.map(String::from),
        remedy_target: None,
        retryable: None,
        schema: SchemaRef {
            id: String::from(Error::SCHEMA_ID),
            version: String::from(Error::SCHEMA_VERSION),
        },
        producer: crate::write::placeholder_producer(),
        extra,
    };
    Record::from_message(&message)
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        reason = "test code fails loudly"
    )]

    use alloc::string::ToString as _;

    use super::*;
    use crate::memory::{
        MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams,
    };
    use crate::messages::HeadEffects;
    use crate::port::{MonotonicNanos, UnixMillis, UnixNanos};
    use crate::write::declared::{DeclaredSecrets, collect_secret_values};
    use crate::write::head::{HeadInput, build_head};
    use crate::write::secrets::SecretSet;
    use crate::write::start::{StartConfig, reserve_run};

    /// A run through the in-memory ports, its head written.
    fn started() -> (Run, MemoryFilesystem, MemoryClock, MemoryStreams) {
        started_with(&[])
    }

    /// As [`started`], the run holding these declared secrets.
    fn started_with(secrets: &[&str]) -> (Run, MemoryFilesystem, MemoryClock, MemoryStreams) {
        let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
        fs.create_dir_all("/work", Access::Default).unwrap();
        let mut env = MemoryEnvironment::new("/work");
        env.set_var("XDG_STATE_HOME", "/state");
        let names: Vec<String> = (0..secrets.len())
            .map(|i| alloc::format!("SECRET_{i}"))
            .collect();
        for (name, value) in names.iter().zip(secrets) {
            env.set_var(name, value);
        }
        let mut clock =
            MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
        let mut streams = MemoryStreams::new();
        let config = StartConfig {
            tool: "t",
            version: "0.1.0",
            session: None,
            inv: None,
            dry_run: false,
            secrets: SecretSet::new(secrets.iter().copied()),
            early_failure: None,
        };
        let reserved = reserve_run(
            &mut fs,
            &env,
            &mut clock,
            &mut MemoryRandomness::from_seed(3),
            &mut streams,
            &config,
        )
        .unwrap();
        let started = reserved
            .bootstrap(&mut fs, &mut clock, &mut streams, &config)
            .unwrap();
        let mut run = Run::new(started);
        let argv = alloc::vec![String::from("t")];
        let declared = DeclaredSecrets::classify(names.iter().map(String::as_str));
        let supplied = collect_secret_values(&argv, &declared, &env).unwrap();
        let head = build_head(
            &HeadInput {
                tool: "t",
                version: "0.1.0",
                inv: None,
                session: None,
                argv: &argv,
                resolved: &Map::new(),
                inputs: &[],
                effects: HeadEffects {
                    reads: None,
                    writes: None,
                    network: None,
                    idempotent: None,
                    extra: Map::new(),
                },
                dry_run: false,
            },
            &declared,
            &supplied,
        )
        .unwrap();
        run.write_head(&mut fs, &mut clock, &mut streams, &head, &supplied)
            .unwrap();
        (run, fs, clock, streams)
    }

    #[test]
    fn an_internal_record_that_can_never_be_built_is_dropped_and_blocks_nothing() {
        let (mut run, mut fs, mut clock, mut streams) = started();
        // A `null` where the error's schema forbids one: the writer refuses it for good.
        let never = Record::parse(
            r#"{"event":"error","code":null,"problem":"p","_schema":{"id":"parley-vous.error","version":"1.0.0"}}"#,
        )
        .unwrap();
        run.pending.push_back(Pending::Raw(never));
        let next = Record::parse(
            r#"{"event":"result","n":1,"_schema":{"id":"x.result","version":"1.0.0"}}"#,
        )
        .unwrap();
        run.emit(
            &mut fs,
            &mut clock,
            &mut streams,
            Route::Stdout,
            &next,
            &Scrub::Tool,
        )
        .unwrap();
        assert!(run.pending.is_empty(), "the item is gone, not retried");
        assert_eq!(run.status_now(), 4, "a failed output keeps its status");
        assert!(
            streams.written(StreamName::Stderr).is_empty(),
            "the refused diagnostic is nowhere"
        );
        let receipt = String::from_utf8(fs.read(&run.started().place.path).unwrap()).unwrap();
        assert_eq!(
            receipt.lines().count(),
            2,
            "the head and the next record: {receipt}"
        );
        assert!(
            receipt
                .lines()
                .nth(1)
                .unwrap()
                .contains(r#""event":"result""#)
        );
    }

    #[test]
    fn a_field_pointer_scrubbed_before_the_error_was_built_is_written_once_and_recorded() {
        let (mut run, mut fs, mut clock, mut streams) = started_with(&["red"]);
        run.pending.push_back(Pending::Withheld {
            fields: alloc::vec![ScrubbedPointer::for_test("/[redacted]", true)],
            schema_id: String::from("x.y"),
            schema_version: String::from("1.0.0"),
        });
        let next = Record::parse(
            r#"{"event":"result","n":1,"_schema":{"id":"x.result","version":"1.0.0"}}"#,
        )
        .unwrap();
        run.emit(
            &mut fs,
            &mut clock,
            &mut streams,
            Route::Stdout,
            &next,
            &Scrub::Tool,
        )
        .unwrap();
        let receipt = String::from_utf8(fs.read(&run.started().place.path).unwrap()).unwrap();
        let error: serde_json::Value = receipt
            .lines()
            .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
            .find(|l| l["code"] == "output.record_withheld")
            .expect("the withheld error");
        assert_eq!(error["fields"], serde_json::json!(["/[redacted]"]));
        assert!(!error.to_string().contains("[[redacted]"), "{error}");
        let recorded = receipt
            .lines()
            .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
            .any(|l| {
                l["event"] == "redaction" && l["at"] == "/fields/0" && l["in"] == error["seq"]
            });
        assert!(recorded, "the replacement in the field list is recorded");
    }

    /// A run with no secret, so its head carries no `redacted`, holding one queued `redaction`
    /// event whose append to the receipt meets `fault`. Only the event can set `end.redacted`.
    fn a_redaction_event_meets(
        fault: crate::memory::Fault,
    ) -> (Run, MemoryFilesystem, MemoryClock, MemoryStreams) {
        let (mut run, mut fs, clock, streams) = started();
        let path = run.started().place.path.clone();
        fs.inject(
            crate::memory::Op::Append,
            crate::memory::Paths::Exactly(&path),
            fault,
            0,
            Some(1),
        )
        .unwrap();
        run.pending.push_back(Pending::Redaction {
            seq: 1,
            at: String::from("/argv/0"),
            quiet: false,
        });
        (run, fs, clock, streams)
    }

    fn end_line(ended: &Ended) -> serde_json::Value {
        serde_json::from_str(ended.line.as_ref().unwrap().text()).unwrap()
    }

    #[test]
    fn a_redaction_event_whose_append_may_have_written_bytes_sets_end_redacted() {
        // Owner's ruling on flyingrobots/parley-vous#329: fail closed. `Other` is an append whose
        // outcome is unknown; a partial or short write with bytes, or a failure after the
        // effect, left some of the line in the receipt.
        use crate::memory::Fault;
        for fault in [
            Fault::Refuse(FsErrorKind::Other, String::from("unknown")),
            Fault::FailAfterEffect(String::from("closed badly")),
            Fault::PartialWrite {
                written: 5,
                message: String::from("disk full"),
            },
            Fault::ShortWrite { written: 5 },
        ] {
            let (mut run, mut fs, mut clock, mut streams) = a_redaction_event_meets(fault.clone());
            let ended = run.end(&mut fs, &mut clock, &mut streams, 0).unwrap();
            let end = end_line(&ended);
            assert_eq!(end["redacted"], true, "{fault:?}");
            // The uncertain append is still a failed receipt sink: reported, and status 4.
            assert_eq!((ended.status, end["status"].as_u64()), (4, Some(4)));
            let stderr = String::from_utf8(streams.written(StreamName::Stderr).to_vec()).unwrap();
            assert!(stderr.contains(r#""event":"error""#), "{fault:?}: {stderr}");
        }
    }

    #[test]
    fn an_append_that_guarantees_no_receipt_bytes_does_not_set_end_redacted() {
        // The file is not there, or the write stopped before its first byte: the receipt cannot
        // hold the event, so the failure is reported but claims no redaction.
        use crate::memory::Fault;
        for fault in [
            Fault::Refuse(FsErrorKind::NotFound, String::from("gone")),
            Fault::ShortWrite { written: 0 },
        ] {
            let (mut run, mut fs, mut clock, mut streams) = a_redaction_event_meets(fault.clone());
            let ended = run.end(&mut fs, &mut clock, &mut streams, 0).unwrap();
            let end = end_line(&ended);
            assert_eq!(end["redacted"], false, "{fault:?}");
            assert_eq!((ended.status, end["status"].as_u64()), (4, Some(4)));
        }
        // A receipt already dead takes no append at all: the event queued behind the result
        // that killed it is dropped, and claims nothing.
        let (mut run, mut fs, mut clock, mut streams) = started();
        let path = run.started().place.path.clone();
        fs.inject(
            crate::memory::Op::Append,
            crate::memory::Paths::Exactly(&path),
            Fault::Refuse(FsErrorKind::Other, String::from("unknown")),
            0,
            None,
        )
        .unwrap();
        let next = Record::parse(
            r#"{"event":"result","n":1,"_schema":{"id":"x.result","version":"1.0.0"}}"#,
        )
        .unwrap();
        run.emit(
            &mut fs,
            &mut clock,
            &mut streams,
            Route::Stdout,
            &next,
            &Scrub::Tool,
        )
        .unwrap();
        run.pending.push_back(Pending::Redaction {
            seq: 1,
            at: String::from("/argv/0"),
            quiet: false,
        });
        let ended = run.end(&mut fs, &mut clock, &mut streams, 0).unwrap();
        assert_eq!(end_line(&ended)["redacted"], false);
    }

    #[test]
    fn end_redacted_is_sticky_once_an_append_may_have_written_a_redaction() {
        // Later writes that succeed (here to stdout, the receipt being dead) do not clear it.
        let (mut run, mut fs, mut clock, mut streams) = a_redaction_event_meets(
            crate::memory::Fault::Refuse(FsErrorKind::Other, String::from("unknown")),
        );
        for n in 1..=3 {
            let next = Record::parse(&alloc::format!(
                r#"{{"event":"result","n":{n},"_schema":{{"id":"x.result","version":"1.0.0"}}}}"#
            ))
            .unwrap();
            run.emit(
                &mut fs,
                &mut clock,
                &mut streams,
                Route::Stdout,
                &next,
                &Scrub::Tool,
            )
            .unwrap();
            assert!(run.redacted, "after result {n}");
        }
        let ended = run.end(&mut fs, &mut clock, &mut streams, 0).unwrap();
        assert_eq!(end_line(&ended)["redacted"], true);
        let stdout = String::from_utf8(streams.written(StreamName::Stdout).to_vec()).unwrap();
        assert_eq!(
            stdout.matches(r#""event":"result""#).count(),
            3,
            "the later writes succeeded: {stdout}"
        );
    }
}
