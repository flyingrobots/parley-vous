//! This module owns the bridge's handle table and the operations on a run it holds (ADR 0001,
//! Decision 3): [`Bridge`] issues a `u32` for each run it starts, never 0 and never twice, and
//! answers every operation with a payload, a refusal included. Starting a run is `start`, reading
//! is `read` and the core's identity is `identity`, each in a module of its own.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use serde_json::value::RawValue;

use super::generated::{AbortOutcome, CloseOutcome, EmitOutcome, EmitRequest, EndOutcome, Route};
use super::outcome::{self, Outcome};
use super::payload::{self, EMIT_REQUEST};
use crate::number::unrepresentable_in;
use crate::port::{Clock, Environment, Filesystem, Randomness, Streams};
use crate::write::{self, Record, Refusal, Run, Scrub};

/// The five ports an operation reaches the host through, as the core's rules take them.
pub struct Host<'p, F, E, C, R, S> {
    /// The filesystem.
    pub fs: &'p mut F,
    /// The environment.
    pub env: &'p E,
    /// The clock.
    pub clock: &'p mut C,
    /// Randomness.
    pub randomness: &'p mut R,
    /// Standard output and standard error.
    pub streams: &'p mut S,
}

/// The largest handle: a handle is an `Int` in the bridge SDL, which is a signed 32-bit integer.
const LAST_HANDLE: u32 = 0x7fff_ffff;

/// The runs one module instance holds, by handle, and the next handle to issue.
///
/// A run stays here from `start` until `close` (after its `end`) or `abort`. Every operation is
/// answered with a payload: a handle the bridge does not hold is `bridge.unknown_handle`, and
/// nothing here traps or panics on what a caller passes. A trap (a host that throws out of an
/// import, or a panic) leaves the bridge in no state worth keeping: the adapter discards the
/// instance, and every run it held with it.
#[derive(Debug)]
pub struct Bridge {
    runs: BTreeMap<u32, Run>,
    next: u32,
}

impl Default for Bridge {
    fn default() -> Self {
        Self::new()
    }
}

impl Bridge {
    /// A bridge that holds no run; its first handle is 1.
    pub const fn new() -> Self {
        Self {
            runs: BTreeMap::new(),
            next: 1,
        }
    }

    /// Takes a handle for `run`, or `None` once every handle has been issued.
    pub(super) fn issue(&mut self, run: Run) -> Option<u32> {
        let handle = self.next;
        if handle > LAST_HANDLE {
            return None;
        }
        self.next = handle.saturating_add(1);
        self.runs.insert(handle, run);
        Some(handle)
    }

    /// Whether a handle can still be issued: checked before a run is started, so no run starts
    /// that cannot be named.
    pub(super) fn can_issue(&self) -> bool {
        self.next <= LAST_HANDLE
    }

    /// Writes one record of the run `run`: the payload is an [`EmitRequest`], the result an
    /// [`EmitOutcome`].
    ///
    /// The record is a protocol message carried as it is. It must state a complete `_schema` pair
    /// (`bridge.payload_invalid` naming `/record/_schema`, `/record/_schema/id` or
    /// `/record/_schema/version` otherwise); any pair is taken, the core's own and a tool's alike,
    /// and the writer holds it to the rules and to the document the run holds for it
    /// ([`Run::emit`]). A refusal of the writer is its `write.` code (or the withheld record's
    /// `redaction.` code, or `port.clock_refused`) with the pointers it names under `/record`;
    /// what the run does about it is [`Run::emit`]'s. Written, it is `write.written` with the
    /// stream's line as written and, when the record was stored beside the receipt, the `sidecar`
    /// line that stands for it; `write.unconfirmed` when the receipt did not confirm its copy, with
    /// the line the run constructed, which says nothing of whether a stream took it.
    pub fn emit<F, E, C, R, S>(
        &mut self,
        host: &mut Host<'_, F, E, C, R, S>,
        run: u32,
        request_bytes: &[u8],
    ) -> Vec<u8>
    where
        F: Filesystem,
        E: Environment,
        C: Clock,
        R: Randomness,
        S: Streams,
    {
        let Some(open) = self.runs.get_mut(&run) else {
            return emit_outcome(outcome::code(outcome::UNKNOWN_HANDLE), None);
        };
        let request: EmitRequest = match payload::read(request_bytes, &EMIT_REQUEST) {
            Ok(request) => request,
            Err(refused) => return emit_outcome(refused, None),
        };
        let Some(member) = request.record.get("_schema") else {
            return emit_outcome(
                outcome::pointing(
                    outcome::PAYLOAD_INVALID,
                    alloc::vec!["/record/_schema".into()],
                ),
                None,
            );
        };
        if let Err(pointers) = payload::pair(member, "/record/_schema") {
            return emit_outcome(outcome::pointing(outcome::PAYLOAD_INVALID, pointers), None);
        }
        let route = match request.route {
            Route::Stdout => write::Route::Stdout,
            Route::Stderr => write::Route::Stderr,
            Route::Receipt => write::Route::Receipt,
        };
        // The record from its own text, so the writer names a number as the tool wrote it.
        let text = record_text(request_bytes);
        let record = match text {
            Some(text) => Record::parse(text),
            None => Record::from_map(request.record),
        };
        let emitted = record.and_then(|record| {
            open.emit(
                host.fs,
                host.clock,
                host.streams,
                route,
                &record,
                &Scrub::Tool,
            )
        });
        match emitted {
            Ok(emitted) => emit_outcome(
                outcome::code(if emitted.receipt {
                    outcome::RECORD_WRITTEN
                } else {
                    outcome::RECORD_UNCONFIRMED
                }),
                Some((
                    emitted.line.text(),
                    emitted.sidecar.as_ref().map(write::Line::text),
                )),
            ),
            Err(refusal) => {
                let refusal = in_document_order(refusal, text);
                emit_outcome(outcome::refusal(&refusal, "/record"), None)
            }
        }
    }

    /// Ends the run `run` with the tool's `status`: the result is an [`EndOutcome`].
    ///
    /// Ended, it is `run.ended` with the exit status the process exits with (4 when a sink failed,
    /// whatever `status` said) and the `end` line as written; the handle stays open until `close`.
    /// Refused, it is the writer's code (`write.reserved_status`, `write.status_contradicts_error`,
    /// `write.after_end`, `port.clock_refused`) with no status, and the run is as [`Run::end`]
    /// leaves it: open, to be ended again or given up with `abort`.
    pub fn end<F, E, C, R, S>(
        &mut self,
        host: &mut Host<'_, F, E, C, R, S>,
        run: u32,
        status: u8,
    ) -> Vec<u8>
    where
        F: Filesystem,
        E: Environment,
        C: Clock,
        R: Randomness,
        S: Streams,
    {
        let Some(open) = self.runs.get_mut(&run) else {
            return end_outcome(outcome::code(outcome::UNKNOWN_HANDLE), None, None);
        };
        match open.end(host.fs, host.clock, host.streams, status) {
            Ok(ended) => end_outcome(
                outcome::code(outcome::RUN_ENDED),
                Some(ended.status),
                ended.line.as_ref().map(write::Line::text),
            ),
            Err(refusal) => end_outcome(outcome::refusal(&refusal, ""), None, None),
        }
    }

    /// Gives the run `run` up and closes its handle: the result is an [`AbortOutcome`].
    ///
    /// A run that has not ended is taken back as [`Run::abort`] says, its receipt first, and
    /// `left` names every part of it that remains or may remain; one that has ended is complete
    /// and is only closed, with nothing left. A handle the bridge does not hold is
    /// `bridge.unknown_handle`, with nothing left.
    pub fn abort<F: Filesystem>(&mut self, fs: &mut F, run: u32) -> Vec<u8> {
        let (outcome, left) = match self.runs.remove(&run) {
            Some(open) => (outcome::code(outcome::RUN_ABORTED), open.abort(fs)),
            None => (outcome::code(outcome::UNKNOWN_HANDLE), Vec::new()),
        };
        payload::write(&AbortOutcome { outcome, left }, &[])
    }

    /// Closes the handle of the ended run `run`: the result is a [`CloseOutcome`].
    ///
    /// `run.closed` once, then `bridge.unknown_handle`, which an adapter takes as success. A run
    /// that has not ended is not closed: `bridge.run_open`, and the run stays as it is, for `end`
    /// or `abort`; so an abandoned run is a refusal the host sees, not a silent partial receipt.
    pub fn close(&mut self, run: u32) -> Vec<u8> {
        let outcome = match self.runs.get(&run) {
            None => outcome::code(outcome::UNKNOWN_HANDLE),
            Some(open) if !open.has_ended() => outcome::code(outcome::RUN_OPEN),
            Some(_) => {
                self.runs.remove(&run);
                outcome::code(outcome::RUN_CLOSED)
            }
        };
        payload::write(&CloseOutcome { outcome }, &[])
    }
}

/// The record's own text inside an emit request already read as one, or `None` when it cannot be
/// taken (not reached: the request was read whole).
fn record_text(request: &[u8]) -> Option<&str> {
    #[derive(serde::Deserialize)]
    struct Raw<'a> {
        #[serde(borrow)]
        record: &'a RawValue,
    }
    let text = core::str::from_utf8(request).ok()?;
    serde_json::from_str::<Raw<'_>>(text)
        .ok()
        .map(|raw| raw.record.get())
}

/// A refusal of numbers the record cannot hold, its tokens in the order the record's text holds
/// them: the writer names them as written, in the order it renders the record.
fn in_document_order(refusal: Refusal, text: Option<&str>) -> Refusal {
    let (Refusal::Unrepresentable { tokens, withheld }, Some(text)) = (&refusal, text) else {
        return refusal;
    };
    let mut named = tokens.clone();
    let mut ordered = Vec::with_capacity(named.len());
    for token in unrepresentable_in(text) {
        if let Some(at) = named.iter().position(|t| *t == token) {
            ordered.push(named.remove(at));
        }
    }
    ordered.extend(named);
    Refusal::Unrepresentable {
        tokens: ordered,
        withheld: *withheld,
    }
}

fn emit_outcome(outcome: Outcome, written: Option<(&str, Option<&str>)>) -> Vec<u8> {
    let payload = EmitOutcome {
        outcome,
        line: None,
        sidecar: None,
    };
    let mut messages = Vec::new();
    if let Some((line, sidecar)) = written {
        messages.push(("line", line));
        if let Some(sidecar) = sidecar {
            messages.push(("sidecar", sidecar));
        }
    }
    payload::write(&payload, &messages)
}

fn end_outcome(outcome: Outcome, status: Option<u8>, line: Option<&str>) -> Vec<u8> {
    let payload = EndOutcome {
        outcome,
        status: status.map(i64::from),
        line: None,
    };
    payload::write(&payload, line.map(|l| ("line", l)).as_slice())
}
