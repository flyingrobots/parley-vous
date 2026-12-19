//! Compatibility operations for the public writer. A run owns the sequence and all sink state.

use alloc::vec::Vec;

use super::emit::emit_outcome;
use super::{Bridge, Host};
use crate::bridge::generated::{WriterOperation as Op, WriterOperationRequest};
use crate::bridge::{outcome, payload};
use crate::port::{Clock, Filesystem, Streams};
use crate::write::{Record, Route, Scrub};

impl Bridge {
    /// Apply one writer operation to an existing handle. The caller cannot choose a diagnostic's
    /// route or use a discovery document's exemption for a tool result.
    pub fn writer_operation<F: Filesystem, E, C: Clock, R, S: Streams>(
        &mut self,
        host: &mut Host<'_, F, E, C, R, S>,
        handle: u32,
        bytes: &[u8],
    ) -> Vec<u8> {
        let Some(open) = self.runs.get_mut(&handle) else {
            return emit_outcome(outcome::code(outcome::UNKNOWN_HANDLE), None);
        };
        let request: WriterOperationRequest =
            match payload::read(bytes, &payload::WRITER_OPERATION_REQUEST) {
                Ok(request) => request,
                Err(refused) => return emit_outcome(refused, None),
            };
        let invalid = || emit_outcome(outcome::code(outcome::PAYLOAD_INVALID), None);
        let op = request.operation;
        if request.inv.is_some() && op != Op::Bootstrap
            || request.verbatim.is_some() && op != Op::Describe
            || request.receipt_extra.is_some() && op != Op::WriterError
        {
            return invalid();
        }
        let run = &mut open.run;
        let done = |result| match result {
            Ok(()) => emit_outcome(outcome::code(outcome::RECORD_WRITTEN), None),
            Err(refused) => emit_outcome(outcome::refusal(&refused, ""), None),
        };
        if request.record.is_none() {
            return done(match op {
                Op::Bootstrap => {
                    run.direct_bootstrap(host.fs, host.clock, host.streams, request.inv.as_deref())
                }
                Op::DeclareProjection => {
                    run.direct_declare_projection(host.fs, host.clock, host.streams)
                }
                Op::NoteProjection => run.direct_note_projection(host.fs, host.clock, host.streams),
                Op::FlushDeferredFailures => {
                    run.flush_direct_bootstrap_failure(host.fs, host.clock, host.streams);
                    run.settle(host.fs, host.clock, host.streams)
                }
                _ => return invalid(),
            });
        }
        let Some(text) = core::str::from_utf8(bytes)
            .ok()
            .and_then(|s| payload::member_text(s, "record"))
        else {
            return invalid();
        };
        let record = match Record::parse_with_order(text, open.source_member_order) {
            Ok(record) => record,
            Err(refused) => return emit_outcome(outcome::refusal(&refused, "/record"), None),
        };
        let is = |event: &str, id: &str| {
            record.event() == event
                && record.schema_id() == id
                && record.schema_version() == "1.0.0"
        };
        let route = match op {
            Op::Head if is("receipt.head", "parley-vous.receipt.head") => {
                return done(run.direct_head(host.fs, host.clock, host.streams, &record));
            }
            Op::WriterStep if is("receipt.step", "parley-vous.receipt.step") => Route::Receipt,
            Op::WriterWarning if is("warning", "parley-vous.warning") => Route::Stderr,
            Op::WriterError if is("error", "parley-vous.error") => Route::Stderr,
            Op::Describe if !matches!(record.event(), "error" | "warning") => Route::Stdout,
            _ => return invalid(),
        };
        let verbatim: &[&str] = match request.verbatim.as_deref() {
            None => &[],
            Some("schema") if is("schema", "parley-vous.schema") => &["schema"],
            _ => return invalid(),
        };
        match run.emit_with_receipt_extra(
            host.fs,
            host.clock,
            host.streams,
            route,
            &record,
            &request.receipt_extra.unwrap_or_default(),
            &Scrub::Writer { verbatim },
        ) {
            Ok(written) => emit_outcome(
                outcome::code(if written.receipt {
                    outcome::RECORD_WRITTEN
                } else {
                    outcome::RECORD_UNCONFIRMED
                }),
                Some(&written),
            ),
            Err(refused) => emit_outcome(outcome::refusal(&refused, "/record"), None),
        }
    }
}
