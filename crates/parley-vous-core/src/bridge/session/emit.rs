//! One caller-provided record through the bridge, including its receipt-only fields (§1.3).

use alloc::string::String;
use alloc::vec::Vec;
use serde_json::{Map, Value};

use super::{Bridge, Host};
use crate::bridge::generated::{EmitOutcome, EmitRequest, Route, UncaughtRequest};
use crate::bridge::outcome::{self, Outcome};
use crate::bridge::payload::{self, EMIT_REQUEST};
use crate::port::{Clock, Environment, Filesystem, Randomness, Streams};
use crate::write::{self, Emitted, Record, Refusal, Scrub};

impl Bridge {
    /// Reports a handler exception. Only the explanation, remedy and receipt-only stack come
    /// from the package. The writer defines the code, schema, event identity and stderr route.
    pub fn uncaught<F: Filesystem, E, C: Clock, R, S: Streams>(
        &mut self,
        host: &mut Host<'_, F, E, C, R, S>,
        run: u32,
        bytes: &[u8],
    ) -> Vec<u8> {
        let Some(open) = self.runs.get_mut(&run) else {
            return emit_outcome(outcome::code(outcome::UNKNOWN_HANDLE), None);
        };
        let request: UncaughtRequest = match payload::read(bytes, &payload::UNCAUGHT_REQUEST) {
            Ok(request) => request,
            Err(refused) => return emit_outcome(refused, None),
        };
        match open.run.uncaught_with_context(
            host.fs,
            host.clock,
            host.streams,
            &request.problem,
            request.remedy.as_deref(),
            request.stack.as_deref(),
        ) {
            Ok(written) => emit_outcome(
                outcome::code(if written.receipt {
                    outcome::RECORD_WRITTEN
                } else {
                    outcome::RECORD_UNCONFIRMED
                }),
                Some(&written),
            ),
            Err(refused) => emit_outcome(outcome::refusal(&refused, ""), None),
        }
    }

    /// Writes one caller-provided record to the run and returns an [`EmitOutcome`]. Both
    /// `record` and `receiptExtra` are scrubbed as tool data. The core validates their copies,
    /// assigns one event identity and records any redactions. An invalid payload names the
    /// offending request member. A writer refusal reports the core's code and pointers under
    /// the input member they refer to. The caller cannot select writer scrubbing exemptions.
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
        let source = core::str::from_utf8(request_bytes).ok();
        let text = source.and_then(|s| payload::member_text(s, "record"));
        let record = match text {
            Some(text) => Record::parse(text),
            None => Record::from_map(request.record),
        };
        let mut record = match record {
            Ok(record) => record,
            Err(refusal) => return emit_outcome(outcome::refusal(&refusal, "/record"), None),
        };
        let extra = request.receipt_extra.unwrap_or_default();
        if !extra.is_empty()
            && let Some(raw) = source.and_then(|s| payload::member_text(s, "receiptExtra"))
        {
            for (name, bytes) in payload::object_members(raw) {
                if name != "event" && !record.body().contains_key(&name) {
                    record.remember_receipt_numbers(bytes);
                }
            }
        }
        match open.run.emit_with_receipt_extra(
            host.fs,
            host.clock,
            host.streams,
            route,
            &record,
            &extra,
            &Scrub::Tool,
        ) {
            Ok(emitted) => emit_outcome(
                outcome::code(if emitted.receipt {
                    outcome::RECORD_WRITTEN
                } else {
                    outcome::RECORD_UNCONFIRMED
                }),
                Some(&emitted),
            ),
            Err(refusal) => emit_outcome(refused(refusal, &record, &extra), None),
        }
    }
}

/// A writer refusal names places in the merged event. Locate each reported pointer under the
/// request member that supplied its value. A disagreement names the conflicting receipt extra.
fn refused(mut refusal: Refusal, record: &Record, extra: &Map<String, Value>) -> Outcome {
    if let Refusal::Unrepresentable { tokens, .. } = &mut refusal {
        let mut ordered = Vec::with_capacity(tokens.len());
        for source in record.unrepresentable() {
            if let Some(at) = tokens.iter().position(|t| t == source) {
                ordered.push(tokens.remove(at));
            }
        }
        ordered.append(tokens);
        *tokens = ordered;
    }
    let from_extra = matches!(
        refusal,
        Refusal::CopiesDisagree { .. } | Refusal::OwnedMember { .. }
    );
    let mut outcome = outcome::refusal(&refusal, "");
    if let Some(pointers) = &mut outcome.pointers {
        for pointer in &mut *pointers {
            let member = pointer
                .strip_prefix('/')
                .and_then(|p| p.split('/').next())
                .map(|p| p.replace("~1", "/").replace("~0", "~"));
            let receipt_only = member.is_some_and(|m| {
                extra.contains_key(&m)
                    && (from_extra || (m != "event" && !record.body().contains_key(&m)))
            });
            let prefix = if receipt_only {
                "/receiptExtra"
            } else {
                "/record"
            };
            pointer.insert_str(0, prefix);
        }
        pointers.sort();
    }
    outcome
}

fn emit_outcome(outcome: Outcome, written: Option<&Emitted>) -> Vec<u8> {
    let payload = EmitOutcome {
        outcome,
        line: None,
        receipt_copy: None,
        sidecar: None,
    };
    let mut messages = Vec::new();
    if let Some(emitted) = written {
        messages.push(("line", emitted.line.text()));
        if let Some(receipt) = &emitted.receipt_copy {
            messages.push(("receiptCopy", receipt.text()));
        }
        if let Some(sidecar) = &emitted.sidecar {
            messages.push(("sidecar", sidecar.text()));
        }
    }
    payload::write(&payload, &messages)
}
