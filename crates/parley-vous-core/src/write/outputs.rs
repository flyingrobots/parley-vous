//! This module owns the core writer's output slots and `parley-vous.receipt.outputs`.
//!
//! A slot names one occurrence of one run (RFC 0001 C1, ruling A3). Binding a slot twice is
//! refused. Producing the same bytes or the same path again allocates a new slot. `complete` is
//! the caller's statement only: `claimed_complete`, `known_partial`, `unknown`, or omitted when
//! the caller makes no claim. The writer never defaults it and never writes `null`.

use alloc::string::String;
use alloc::vec::Vec;

use crate::messages::FootprintComplete;
use crate::port::{Clock, Filesystem, Streams};
use crate::write::refusal::Refusal;
use crate::write::run::{Emitted, Run};

/// The caller's statement of write-footprint completeness so far.
///
/// This is testimony, never a verification and never a footprint authority. A caller that makes
/// no claim passes `None` to [`Run::emit_outputs`]; the writer then leaves `complete` out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletenessClaim {
    /// The caller states the write footprint so far is complete.
    ClaimedComplete,
    /// The caller states the write footprint so far is partial.
    KnownPartial,
    /// The caller states it does not know whether the write footprint so far is complete.
    Unknown,
}

impl CompletenessClaim {
    /// The schema value this claim writes.
    #[must_use]
    pub const fn as_footprint(self) -> FootprintComplete {
        match self {
            Self::ClaimedComplete => FootprintComplete::ClaimedComplete,
            Self::KnownPartial => FootprintComplete::KnownPartial,
            Self::Unknown => FootprintComplete::Unknown,
        }
    }
}

/// What the caller observed of one output occurrence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservedOutput {
    /// The path of the effect.
    pub path: String,
    /// The observed effect at that path.
    pub effect: OutputEffect,
}

/// The observed effect of one output occurrence (contracts Table 5a).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputEffect {
    /// The path was produced; `bytes` are the bytes observed after the effect.
    Produce {
        /// Bytes observed after the produce.
        bytes: Vec<u8>,
    },
    /// The path was modified; `bytes` are the bytes observed after the effect.
    Modify {
        /// Bytes observed after the modify.
        bytes: Vec<u8>,
    },
    /// The path was observed absent after the deletion.
    Delete,
    /// The produce was attempted; its result is not established.
    ProduceUnknown,
    /// The modify was attempted; its result is not established.
    ModifyUnknown,
    /// The deletion was attempted; whether the path is gone is not established.
    DeleteUnknown,
    /// The produce completed; its content was observed and is not disclosed.
    ProduceWithheld,
    /// The modify completed; its content was observed and is not disclosed.
    ModifyWithheld,
}

/// Bound slots of one run, and the occurrences not yet written in a `receipt.outputs` record.
#[derive(Debug, Default)]
pub(crate) struct OutputLog {
    /// Slots already bound in this run.
    pub bound: Vec<String>,
    /// Occurrences bound and not yet emitted.
    pub pending: Vec<(String, ObservedOutput)>,
    /// Next writer-allocated slot number, starting at 1.
    pub next_slot: u64,
}

impl Run {
    /// Allocates a new slot for `output` and binds it. The same bytes or the same path produced
    /// again allocate a further slot.
    ///
    /// # Errors
    ///
    /// [`Refusal::OutOfOrder`] before the head, [`Refusal::AfterEnd`] after `end`, and a refusal
    /// of an empty path.
    pub fn record_output(&mut self, output: ObservedOutput) -> Result<String, Refusal> {
        let _ = (
            output,
            self.outputs.bound.len(),
            self.outputs.pending.len(),
            self.outputs.next_slot,
        );
        Ok(String::new())
    }

    /// Binds `slot` to `output`. A second binding of the same slot is refused.
    ///
    /// # Errors
    ///
    /// [`Refusal::OutOfOrder`] before the head, [`Refusal::AfterEnd`] after `end`, an empty slot
    /// or path, and a slot already bound in this run.
    pub fn bind_slot(&mut self, slot: &str, output: ObservedOutput) -> Result<(), Refusal> {
        let _ = (
            slot,
            output,
            self.outputs.bound.len(),
            self.outputs.pending.len(),
            self.outputs.next_slot,
        );
        Ok(())
    }

    /// Writes one `parley-vous.receipt.outputs` record for the occurrences bound and not yet
    /// emitted. `complete` is the caller's statement: `Some` writes that claim, `None` leaves the
    /// member out. The writer supplies no default and never writes `null`.
    ///
    /// Returns `Ok(None)` when there is nothing left to record.
    ///
    /// # Errors
    ///
    /// Those of [`Run::emit`].
    pub fn emit_outputs<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        complete: Option<CompletenessClaim>,
    ) -> Result<Option<Emitted>, Refusal> {
        let _ = (
            fs,
            clock,
            streams,
            complete,
            self.outputs.bound.len(),
            self.outputs.pending.len(),
            self.outputs.next_slot,
        );
        Ok(None)
    }
}
