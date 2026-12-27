//! This module owns the bridge's outcome codes (ADR 0001, Decision 3 and Table 7): the code each
//! operation answers with, and the code of each refusal of the writer, each in the format
//! `parley-vous-code`. A code is stable; the text a refusal displays is not part of it.
//!
//! The `bridge.` codes are the bridge's own; a `startup.`, `query.`, `redaction.` or `port.` code
//! is the protocol's, carried as the core gave it; `run.`, `write.` and `read.` name what an
//! operation came to. None of them is ever a line in a receipt.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

pub(super) use super::generated::Outcome;
use super::generated::SchemaPair;
use crate::write::{Refusal, Violation};

/// The bytes are not bridge JSON: not UTF-8, a byte-order mark, not JSON, nested beyond what the
/// core reads, or a repeated member name.
pub const PAYLOAD_UNREADABLE: &str = "bridge.payload_unreadable";
/// The payload is JSON of the wrong shape; the pointers name what does not match.
pub const PAYLOAD_INVALID: &str = "bridge.payload_invalid";
/// The payload states a complete `_schema` pair the operation does not take.
pub const UNKNOWN_SCHEMA: &str = "bridge.unknown_schema";
/// The handle names no run this instance holds: never issued, or closed.
pub const UNKNOWN_HANDLE: &str = "bridge.unknown_handle";
/// `close` of a run that has not ended: it stays open.
pub const RUN_OPEN: &str = "bridge.run_open";
/// Every handle a module instance can issue has been issued: start a new instance.
pub const HANDLES_EXHAUSTED: &str = "bridge.handles_exhausted";

/// `start`: the run started and is open under the handle returned.
pub const RUN_STARTED: &str = "run.started";
/// `start`: a discovery run (`--schema`, `--help`) was written and ended.
pub const RUN_DISCOVERED: &str = "run.discovered";
/// `start`: the run bootstrapped and was given up, without an `end`, because its head could not
/// be built or written; `left` names what of it remains.
pub const RUN_ABANDONED: &str = "run.abandoned";
/// `emit`: the record was written.
pub const RECORD_WRITTEN: &str = "write.written";
/// `emit`: the receipt did not confirm the record's copy (`write::Emitted::receipt` false, spec
/// §5.4): the receipt may or may not hold it, and the run ends with status 4. It says nothing of
/// whether a stream took the line.
pub const RECORD_UNCONFIRMED: &str = "write.unconfirmed";
/// `end`: the run ended with the status returned.
pub const RUN_ENDED: &str = "run.ended";
/// `abort`: the run was given up and its handle closed.
pub const RUN_ABORTED: &str = "run.aborted";
/// `close`: the handle was closed.
pub const RUN_CLOSED: &str = "run.closed";
/// `read`: the read ran, ranked and ended, and its receipt confirmed the query record; it says
/// nothing of stdout. The core builds no `lens` or `page` line yet (flyingrobots/parley-vous#223), so the
/// answer carries none.
pub const READ_RECORDED: &str = "read.recorded";
/// `read`: as `read.recorded`, but the receipt did not confirm the query record
/// (`read::QueryAnswer::recorded` false): the next read may not find it, and the status is 4.
pub const READ_UNRECORDED: &str = "read.unrecorded";
/// `start` or `read`: the clock read a time no line can hold, so nothing could be written
/// (spec §5.4); the writer's own code for that failed port.
pub const CLOCK_REFUSED: &str = "port.clock_refused";

/// An outcome with no pointers.
pub(super) fn code(code: &str) -> Outcome {
    Outcome {
        code: code.to_owned(),
        pointers: None,
        expected: None,
        given: None,
        tokens: None,
        withheld: None,
    }
}

/// An outcome naming `pointers`, sorted and each once; none when it is empty.
pub(super) fn pointing(code: &str, mut pointers: Vec<String>) -> Outcome {
    pointers.sort();
    pointers.dedup();
    Outcome {
        code: code.to_owned(),
        pointers: (!pointers.is_empty()).then_some(pointers),
        expected: None,
        given: None,
        tokens: None,
        withheld: None,
    }
}

/// `bridge.unknown_schema` for the complete pair `(id, version)` given at `at`, where the operation
/// takes `expected` (ADR 0001 Table 7). The pair is two strings the caller wrote as an identity,
/// echoed as written; no other value of the payload is.
pub(super) fn unknown_schema(at: &str, expected: &str, (id, version): (&str, &str)) -> Outcome {
    Outcome {
        expected: Some(expected.to_owned()),
        given: Some(SchemaPair {
            id: id.to_owned(),
            version: version.to_owned(),
        }),
        ..pointing(UNKNOWN_SCHEMA, vec![at.to_owned()])
    }
}

/// The outcome of a refusal of the writer's, its pointers under `at` (where the record sits in
/// the payload). A pointer names a member of the scrubbed line, never a value.
pub(super) fn refusal(refusal: &Refusal, at: &str) -> Outcome {
    let under = |pointer: &str| alloc::format!("{at}{pointer}");
    if let Refusal::Unrepresentable { tokens, withheld } = refusal {
        // The writer names only the numbers that are not secrets, and counts the rest.
        return Outcome {
            tokens: (!tokens.is_empty()).then(|| tokens.clone()),
            withheld: Some(i64::try_from(*withheld).unwrap_or(i64::MAX)),
            ..code("write.unrepresentable")
        };
    }
    let (name, pointers): (&str, Vec<String>) = match refusal {
        Refusal::Unrepresentable { .. } => ("write.unrepresentable", Vec::new()),
        Refusal::Invalid(violation) => ("write.invalid", violated(violation, &under)),
        Refusal::OwnedMember { name } => ("write.owned_member", vec![under(&pointer_to(name))]),
        Refusal::NoEvent => ("write.no_event", vec![under("/event")]),
        Refusal::NoSchema => ("write.no_schema", vec![under("/_schema")]),
        Refusal::EventCarriesSecret => ("write.event_carries_secret", Vec::new()),
        Refusal::ClockOutOfRange { .. } => (CLOCK_REFUSED, Vec::new()),
        Refusal::ReservedEvent => ("write.reserved_event", vec![under("/event")]),
        Refusal::WrongRoute => ("write.wrong_route", Vec::new()),
        Refusal::OutOfOrder => ("write.out_of_order", Vec::new()),
        Refusal::ReservedStatus => ("write.reserved_status", Vec::new()),
        Refusal::PointerCarriesSecret => ("write.pointer_carries_secret", Vec::new()),
        Refusal::AfterEnd => ("write.after_end", Vec::new()),
        Refusal::StatusContradictsError => ("write.status_contradicts_error", Vec::new()),
        Refusal::SecretsDiffer => ("write.secrets_differ", Vec::new()),
        Refusal::Withheld(withheld) => (
            withheld.code(),
            withheld.pointers().into_iter().map(under).collect(),
        ),
        Refusal::CopiesDisagree { at: shared } => (
            "write.copies_disagree",
            shared.text().map(under).into_iter().collect(),
        ),
        Refusal::TooDeep => ("write.too_deep", Vec::new()),
        Refusal::Unreadable(_) => (PAYLOAD_UNREADABLE, Vec::new()),
        Refusal::SlotBound => ("write.slot_bound", Vec::new()),
        Refusal::EmptyOutputField => ("write.empty_output_field", Vec::new()),
        Refusal::TriggeredByCarriesSecret => ("write.triggered_by_carries_secret", Vec::new()),
        Refusal::TriggeredByMismatch => ("write.triggered_by_mismatch", Vec::new()),
    };
    pointing(name, pointers)
}

fn violated(violation: &Violation, under: &dyn Fn(&str) -> String) -> Vec<String> {
    match violation {
        Violation::Integer { at, .. } | Violation::Type { at } | Violation::Null { at } => {
            vec![under(at)]
        }
        Violation::RepeatedName => Vec::new(),
    }
}

/// The JSON Pointer of the top-level member `name` (RFC 6901: `~` is `~0`, `/` is `~1`).
fn pointer_to(name: &str) -> String {
    alloc::format!("/{}", name.replace('~', "~0").replace('/', "~1"))
}
