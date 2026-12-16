//! One caller-provided record through the bridge, including its receipt-only fields (§1.3).

use alloc::string::String;
use alloc::vec::Vec;
use serde_json::{Map, Value};

use super::{Bridge, Host};
use crate::bridge::generated::{
    DiagnosticContract, EmitOutcome, EmitRequest, Route, SchemaPair, UncaughtRequest,
    WithheldDiagnostic,
};
use crate::bridge::outcome::{self, Outcome};
use crate::bridge::payload::{self, EMIT_REQUEST};
use crate::port::{Clock, Environment, Filesystem, Randomness, Streams};
use crate::write::{self, CapturedFailure, Emitted, Record, Refusal, Scrub};

impl Bridge {
    /// Records text captured by the package in a receipt-only writer step. Callers cannot
    /// choose the event's fields or its route.
    pub fn capture<F: Filesystem, E, C: Clock, R, S: Streams>(
        &mut self,
        host: &mut Host<'_, F, E, C, R, S>,
        run: u32,
        bytes: &[u8],
    ) -> Vec<u8> {
        let Some(open) = self.runs.get_mut(&run) else {
            return emit_outcome(outcome::code(outcome::UNKNOWN_HANDLE), None);
        };
        let request = match payload::read(bytes, &payload::CAPTURE_REQUEST) {
            Ok(request) => request,
            Err(refused) => return emit_outcome(refused, None),
        };
        if !crate::bridge::capture::method_valid(&request) {
            return emit_outcome(
                outcome::pointing(
                    outcome::PAYLOAD_INVALID,
                    alloc::vec![String::from("/method")],
                ),
                None,
            );
        }
        match crate::bridge::capture::write(&mut open.run, host, &request) {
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

    /// Reports one of the closed writer diagnostics. The package supplies its explanation,
    /// remedy and receipt-only trace. The writer owns the schema, event identity and stderr route.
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
        let unreported = request.contract == DiagnosticContract::UnreportedV1;
        let both_traces = request.stack.is_some() && request.traceback.is_some();
        let invalid: Vec<_> = [
            ("/problem", unreported == request.problem.is_some()),
            ("/remedy", unreported && request.remedy.is_some()),
            (
                "/stack",
                both_traces || (unreported && request.stack.is_some()),
            ),
            (
                "/traceback",
                both_traces || (unreported && request.traceback.is_some()),
            ),
        ]
        .into_iter()
        .filter(|(_, invalid)| *invalid)
        .map(|(field, _)| String::from(field))
        .collect();
        if !invalid.is_empty() {
            return emit_outcome(outcome::pointing(outcome::PAYLOAD_INVALID, invalid), None);
        }
        let code = match request.contract {
            DiagnosticContract::UnreportedV1 => {
                return match open.run.note_unreported_failure() {
                    Ok(()) => emit_outcome(outcome::code("write.failure_recorded"), None),
                    Err(refused) => emit_outcome(outcome::refusal(&refused, ""), None),
                };
            }
            DiagnosticContract::UncaughtV1 => "uncaught.exception",
            DiagnosticContract::WriterFailureV1 | DiagnosticContract::ReportingFailureV1 => {
                "uncaught.writer_failure"
            }
            DiagnosticContract::ExitV1 => "uncaught.exit",
        };
        let trace = request
            .stack
            .as_deref()
            .map(|s| ("stack", s))
            .or_else(|| request.traceback.as_deref().map(|s| ("traceback", s)));
        if request.contract == DiagnosticContract::ReportingFailureV1
            && let Err(refused) = open.run.note_unreported_failure()
        {
            return emit_outcome(outcome::refusal(&refused, ""), None);
        }
        match open.run.report_failure(
            host.fs,
            host.clock,
            host.streams,
            CapturedFailure {
                code,
                problem: request.problem.as_deref().unwrap_or_default(),
                remedy: request.remedy.as_deref(),
                trace,
            },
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
            Some(text) => Record::parse_with_order(text, open.source_member_order),
            None => Record::from_map_with_order(request.record, open.source_member_order),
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
        open.run.hold_shipped_for_tool(&record);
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
            Err(refusal) => {
                let withheld = if matches!(refusal, Refusal::Withheld(_)) {
                    open.run.queued_schema_refusal().map(|raw| {
                        let writer = &open.run.started().writer;
                        let (at, redacted) = raw.rendered(writer.secrets());
                        let (id, version, construct) = match raw {
                            write::Withheld::Conflict { id, version, .. } => (id, version, None),
                            write::Withheld::Unchecked {
                                id,
                                version,
                                construct,
                                ..
                            } => {
                                let safe = !construct.is_empty()
                                    && !writer.secrets().occurs_in(construct)
                                    && !construct.contains("[redacted]")
                                    && construct != "a keyword outside the subset";
                                (id, version, safe.then(|| construct.clone()))
                            }
                        };
                        WithheldDiagnostic {
                            schema: SchemaPair {
                                id: writer.scrubbed(id),
                                version: writer.scrubbed(version),
                            },
                            problem: writer.scrubbed(&raw.problem()),
                            at: at.texts,
                            redacted: redacted.texts,
                            construct,
                        }
                    })
                } else {
                    None
                };
                encode_emit(refused(refusal, &record, &extra), None, withheld)
            }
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

pub(super) fn emit_outcome(outcome: Outcome, written: Option<&Emitted>) -> Vec<u8> {
    encode_emit(outcome, written, None)
}

fn encode_emit(
    outcome: Outcome,
    written: Option<&Emitted>,
    withheld: Option<WithheldDiagnostic>,
) -> Vec<u8> {
    let payload = EmitOutcome {
        outcome,
        withheld,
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
