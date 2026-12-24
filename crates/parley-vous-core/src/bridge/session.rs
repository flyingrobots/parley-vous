//! This module owns the bridge's handle table and the operations on a run it holds (ADR 0001,
//! Decision 3): [`Bridge`] issues a `u32` for each run it starts, never 0 and never twice, and
//! answers every operation with a payload, a refusal included. Starting a run is `start`, reading
//! is `read` and the core's identity is `identity`, each in a module of its own.

mod acquire;
mod direct;
mod emit;
mod inputs;
mod writer;

pub(super) use inputs::OpenRun;

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use super::callbacks::Dispatcher;
use super::generated::{AbortOutcome, CloseOutcome, EndOutcome};
use super::outcome::{self, Outcome};
use super::payload;
use crate::port::{Clock, Environment, Filesystem, Randomness, Streams};
use crate::write::Line;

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
    pub(super) runs: BTreeMap<u32, OpenRun>,
    pub(super) pending: BTreeMap<u32, super::start::Pending>,
    next: u32,
    pub(super) callbacks: Option<Dispatcher>,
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
            pending: BTreeMap::new(),
            next: 1,
            callbacks: None,
        }
    }

    /// A bridge whose slots invoke the adapter's synchronous callback dispatcher. The request
    /// and reply are versioned bridge JSON. A callback may not re-enter this bridge.
    pub fn with_callbacks(
        dispatch: impl Fn(u32, &[u8]) -> Vec<u8> + Send + Sync + 'static,
    ) -> Self {
        Self {
            callbacks: Some(Dispatcher::new(dispatch)),
            ..Self::new()
        }
    }

    /// Takes a handle for `run`, or `None` once every handle has been issued.
    pub(super) fn issue(&mut self, run: OpenRun) -> Option<u32> {
        let handle = self.allocate()?;
        self.runs.insert(handle, run);
        Some(handle)
    }

    pub(super) fn allocate(&mut self) -> Option<u32> {
        let handle = self.next;
        if handle > LAST_HANDLE {
            return None;
        }
        self.next = handle.saturating_add(1);
        Some(handle)
    }

    /// Whether a handle can still be issued: checked before a run is started, so no run starts
    /// that cannot be named.
    pub(super) fn can_issue(&self) -> bool {
        self.next <= LAST_HANDLE
    }

    /// Ends the run `run` with the tool's `status`: the result is an [`EndOutcome`].
    ///
    /// Ended, it is `run.ended` with the exit status the process exits with (4 when a sink failed,
    /// whatever `status` said) and the `end` line as written; the handle stays open until `close`.
    /// Refused, it is the writer's code (`write.reserved_status`, `write.status_contradicts_error`,
    /// `write.after_end`, `port.clock_refused`) with no status, and the run is as [`Run::end`](crate::write::Run::end)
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
        match open.end(host, status) {
            Ok(ended) => end_outcome(
                outcome::code(outcome::RUN_ENDED),
                Some(ended.status),
                ended.line.as_ref().map(Line::text),
            ),
            Err(refusal) => end_outcome(outcome::refusal(&refusal, ""), None, None),
        }
    }

    /// Observes the run's delivery and projection state, including after end and before close.
    pub fn run_state(&self, handle: u32) -> Vec<u8> {
        let open = self.runs.get(&handle);
        let state = super::generated::RunState {
            outcome: outcome::code(if open.is_some() {
                "run.state"
            } else {
                outcome::UNKNOWN_HANDLE
            }),
            sink_failed: open.map(|o| o.run.sink_failed()),
            redaction_refused: open.map(|o| o.run.redaction_refused()),
            withheld_from_history: open
                .map(|o| i64::try_from(o.run.withheld_from_history()).unwrap_or(i64::MAX)),
        };
        payload::write(&state, &[])
    }

    /// Gives the run `run` up and closes its handle: the result is an [`AbortOutcome`].
    ///
    /// A run that has not ended is taken back as [`Run::abort`](crate::write::Run::abort) says, its receipt first, and
    /// `left` names every part of it that remains or may remain; one that has ended is complete
    /// and is only closed, with nothing left. A handle the bridge does not hold is
    /// `bridge.unknown_handle`, with nothing left.
    pub fn abort<F: Filesystem>(&mut self, fs: &mut F, run: u32) -> Vec<u8> {
        let (outcome, left) = match self.runs.remove(&run) {
            Some(open) => (outcome::code(outcome::RUN_ABORTED), open.run.abort(fs)),
            None => match self.pending.remove(&run) {
                Some(pending) => (outcome::code(outcome::RUN_ABORTED), pending.discard(fs)),
                None => (outcome::code(outcome::UNKNOWN_HANDLE), Vec::new()),
            },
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
            None if self.pending.contains_key(&run) => outcome::code(outcome::RUN_OPEN),
            None => outcome::code(outcome::UNKNOWN_HANDLE),
            Some(open) if !open.run.has_ended() => outcome::code(outcome::RUN_OPEN),
            Some(_) => {
                self.runs.remove(&run);
                outcome::code(outcome::RUN_CLOSED)
            }
        };
        payload::write(&CloseOutcome { outcome }, &[])
    }
}

fn end_outcome(outcome: Outcome, status: Option<u8>, line: Option<&str>) -> Vec<u8> {
    let payload = EndOutcome {
        outcome,
        status: status.map(i64::from),
        line: None,
    };
    payload::write(&payload, line.map(|l| ("line", l)).as_slice())
}
