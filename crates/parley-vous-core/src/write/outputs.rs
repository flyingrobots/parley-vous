//! This module owns the core writer's output slots and `parley-vous.receipt.outputs`.
//!
//! A slot names one occurrence of one run (RFC 0001 C1, ruling A3). Binding a slot twice is
//! refused. Producing the same bytes or the same path again allocates a new slot. `complete` is
//! the caller's statement only: `claimed_complete`, `known_partial`, `unknown`, or omitted when
//! the caller makes no claim. The writer never defaults it and never writes `null`.
//!
//! A record's `complete`, where present, speaks for every output stated in that record and the
//! ones before it, and for none stated after. A later record without `complete` neither withdraws
//! nor extends an earlier claim. `claimed_complete` is testimony, not a verification and not a
//! footprint authority: this module never checks a claim against the files on disk.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::Map;

use crate::digest::sha256_hex;
use crate::messages::{
    FootprintComplete, OutputDescriptor, OutputState, ReceiptOutputs, SchemaRef,
};
use crate::port::{Clock, Filesystem, Streams};
use crate::write::record::Record;
use crate::write::refusal::Refusal;
use crate::write::run::{Emitted, Route, Run};
use crate::write::scrub::Scrub;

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
    pub bound: BTreeSet<String>,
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
    /// [`Refusal::OutOfOrder`] before the head, [`Refusal::AfterEnd`] after `end`, and
    /// [`Refusal::EmptyOutputField`] for an empty path.
    pub fn record_output(&mut self, output: ObservedOutput) -> Result<String, Refusal> {
        self.require_lines()?;
        check_output(&output)?;
        let slot = self.allocate_slot();
        self.bind_allocated(slot.clone(), output)?;
        Ok(slot)
    }

    /// Binds `slot` to `output`. A second binding of the same slot is refused.
    ///
    /// # Errors
    ///
    /// [`Refusal::OutOfOrder`] before the head, [`Refusal::AfterEnd`] after `end`,
    /// [`Refusal::EmptyOutputField`] for an empty slot or path, and [`Refusal::SlotBound`] when
    /// the slot is already bound in this run.
    pub fn bind_slot(&mut self, slot: &str, output: ObservedOutput) -> Result<(), Refusal> {
        self.require_lines()?;
        if slot.is_empty() {
            return Err(Refusal::EmptyOutputField);
        }
        check_output(&output)?;
        if self.outputs.bound.contains(slot) {
            return Err(Refusal::SlotBound);
        }
        self.bind_allocated(String::from(slot), output)
    }

    /// Writes one `parley-vous.receipt.outputs` record for the occurrences bound and not yet
    /// emitted. `complete` is the caller's statement: `Some` writes that claim, `None` leaves the
    /// member out. The writer supplies no default and never writes `null`.
    ///
    /// Returns `Ok(None)` when there is nothing left to record. An empty record is never written:
    /// a run that emits none has stated nothing about its outputs.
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
        self.require_lines()?;
        if self.outputs.pending.is_empty() {
            return Ok(None);
        }
        let record = self.outputs_record(complete)?;
        let emitted = self.emit(
            fs,
            clock,
            streams,
            Route::Receipt,
            &record,
            &Scrub::Writer { verbatim: &[] },
        )?;
        self.outputs.pending.clear();
        Ok(Some(emitted))
    }

    /// Records pending outputs with no completeness claim. Used on success and on handled failure.
    pub(crate) fn flush_outputs<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
    ) -> Result<(), Refusal> {
        if self.outputs.pending.is_empty() {
            return Ok(());
        }
        self.emit_outputs(fs, clock, streams, None).map(|_| ())
    }

    fn allocate_slot(&mut self) -> String {
        loop {
            let slot = alloc::format!("out-{}", self.outputs.next_slot);
            self.outputs.next_slot = self.outputs.next_slot.saturating_add(1);
            if !self.outputs.bound.contains(&slot) {
                return slot;
            }
        }
    }

    fn bind_allocated(&mut self, slot: String, output: ObservedOutput) -> Result<(), Refusal> {
        if !self.outputs.bound.insert(slot.clone()) {
            return Err(Refusal::SlotBound);
        }
        self.outputs.pending.push((slot, output));
        Ok(())
    }

    fn outputs_record(&self, complete: Option<CompletenessClaim>) -> Result<Record, Refusal> {
        let mut outputs = Vec::new();
        for (slot, output) in &self.outputs.pending {
            outputs.push(descriptor(slot, output)?);
        }
        let message = ReceiptOutputs {
            event: String::from("receipt.outputs"),
            t: 0,
            seq: 0,
            run: String::new(),
            outputs,
            complete: complete.map(CompletenessClaim::as_footprint),
            schema: SchemaRef {
                id: String::from(ReceiptOutputs::SCHEMA_ID),
                version: String::from(ReceiptOutputs::SCHEMA_VERSION),
            },
            producer: crate::write::placeholder_producer(),
            extra: Map::new(),
        };
        Record::from_message(&message)
    }
}

fn check_output(output: &ObservedOutput) -> Result<(), Refusal> {
    if output.path.is_empty() {
        Err(Refusal::EmptyOutputField)
    } else {
        Ok(())
    }
}

fn descriptor(slot: &str, output: &ObservedOutput) -> Result<OutputDescriptor, Refusal> {
    let observed = match &output.effect {
        OutputEffect::Produce { bytes } => digested("produce", bytes)?,
        OutputEffect::Modify { bytes } => digested("modify", bytes)?,
        OutputEffect::Delete => ObservedFields::bare("delete"),
        OutputEffect::ProduceUnknown => ObservedFields::unknown("produce"),
        OutputEffect::ModifyUnknown => ObservedFields::unknown("modify"),
        OutputEffect::DeleteUnknown => ObservedFields::unknown("delete"),
        OutputEffect::ProduceWithheld => ObservedFields::withheld("produce"),
        OutputEffect::ModifyWithheld => ObservedFields::withheld("modify"),
    };
    Ok(OutputDescriptor {
        slot: String::from(slot),
        path: output.path.clone(),
        op: String::from(observed.op),
        sha256: observed.sha256,
        bytes: observed.bytes,
        state: observed.state,
        extra: Map::new(),
    })
}

struct ObservedFields {
    op: &'static str,
    sha256: Option<String>,
    bytes: Option<i64>,
    state: Option<OutputState>,
}

impl ObservedFields {
    fn bare(op: &'static str) -> Self {
        Self {
            op,
            sha256: None,
            bytes: None,
            state: None,
        }
    }

    fn unknown(op: &'static str) -> Self {
        Self {
            state: Some(OutputState::Unknown),
            ..Self::bare(op)
        }
    }

    fn withheld(op: &'static str) -> Self {
        Self {
            state: Some(OutputState::Withheld),
            ..Self::bare(op)
        }
    }
}

fn digested(op: &'static str, bytes: &[u8]) -> Result<ObservedFields, Refusal> {
    let len = i64::try_from(bytes.len()).map_err(|_| {
        Refusal::Unreadable(String::from(
            "an output's byte length is outside the schema's range",
        ))
    })?;
    Ok(ObservedFields {
        op,
        sha256: Some(sha256_hex(bytes)),
        bytes: Some(len),
        state: None,
    })
}
