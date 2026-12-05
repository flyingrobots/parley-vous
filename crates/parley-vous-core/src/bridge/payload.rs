//! This module owns bridge JSON (ADR 0001, Decision 2): reading the bytes of a payload into its
//! generated type, refusing what is not one with a named outcome, and writing a result.
//!
//! Reading, in order, each step's refusal an outcome and never a trap:
//!
//! 1. The bytes are UTF-8 with no byte-order mark, and one JSON value that
//!    [`messages::from_line`](crate::messages::from_line) reads: it refuses a repeated member name
//!    and `serde_json`'s reserved number key at any depth. Otherwise `bridge.payload_unreadable`.
//! 2. The value is an object: otherwise `bridge.payload_invalid` naming the root, `""`.
//! 3. A `_schema` member: a payload is not a message, so a complete pair is
//!    `bridge.unknown_schema` naming `/_schema`, the payload type's name and the pair given, and anything else there is
//!    `bridge.payload_invalid` naming `/_schema`, `/_schema/id` or `/_schema/version` (Table 7).
//! 4. The payload's generated schema (`generated/bridge/<Type>.schema.json`), evaluated by the
//!    core's own evaluator, which compares numbers exactly: `bridge.payload_invalid` naming every
//!    member that fails, as JSON Pointers, sorted, each once, and never a value.
//! 5. The generated type, which then reads what the schema admitted.
//!
//! An embedded protocol message is a JSON object the payload carries as it is: its numbers keep
//! their text (`arbitrary_precision`), `null` stays apart from absence, and its `_schema` pair is
//! the message's own, which the operation, not this module, holds to its rules.
//!
//! A result is the generated type written by `serde_json`, with each protocol message it carries
//! spliced in as the exact text the run wrote, so the line a payload returns is byte for byte the
//! line the stream and the receipt took.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use super::outcome::{self, Outcome};
use crate::messages::from_line;
use crate::schema::{Declared, evaluate_declared};

/// A payload type: its name and the text of its generated schema.
pub(super) struct Shape {
    name: &'static str,
    schema: &'static str,
}

/// The generated schema of each payload an operation takes.
pub(super) const TOOL_DECLARATION: Shape = Shape {
    name: "ToolDeclaration",
    schema: include_str!("../../../../generated/bridge/ToolDeclaration.schema.json"),
};
pub(super) const START_CONFIGURATION: Shape = Shape {
    name: "StartConfiguration",
    schema: include_str!("../../../../generated/bridge/StartConfiguration.schema.json"),
};
pub(super) const EMIT_REQUEST: Shape = Shape {
    name: "EmitRequest",
    schema: include_str!("../../../../generated/bridge/EmitRequest.schema.json"),
};
pub(super) const READ_REQUEST: Shape = Shape {
    name: "ReadRequest",
    schema: include_str!("../../../../generated/bridge/ReadRequest.schema.json"),
};

/// Reads `bytes` as the payload `shape` describes, into its generated type.
#[allow(
    clippy::result_large_err,
    reason = "the outcome is the call's answer, built once and written once; a box would only move it; allowed, not expected: on wasm32 the outcome is small enough not to trigger it"
)]
pub(super) fn read<T: DeserializeOwned>(bytes: &[u8], shape: &Shape) -> Result<T, Outcome> {
    let object = read_object(bytes)?;
    if let Some(member) = object.get("_schema") {
        return Err(match pair(member, "/_schema") {
            Ok(given) => outcome::unknown_schema("/_schema", shape.name, given),
            Err(pointers) => outcome::pointing(outcome::PAYLOAD_INVALID, pointers),
        });
    }
    let value = Value::Object(object);
    // The schema is generated and committed beside the type; a test holds every one of them
    // inside the evaluator's subset, so `Undecided` is not reached, and is not taken for a pass.
    let schema: Value = serde_json::from_str(shape.schema)
        .map_err(|_| outcome::pointing(outcome::PAYLOAD_INVALID, vec![String::new()]))?;
    match evaluate_declared(&schema, &value) {
        Declared::Valid => {}
        Declared::Invalid { pointers, .. } => {
            return Err(outcome::pointing(outcome::PAYLOAD_INVALID, pointers));
        }
        Declared::Undecided { .. } => {
            return Err(outcome::pointing(
                outcome::PAYLOAD_INVALID,
                vec![String::new()],
            ));
        }
    }
    serde_json::from_value(value)
        .map_err(|_| outcome::pointing(outcome::PAYLOAD_INVALID, vec![String::new()]))
}

/// Step 1 and 2: the bytes as one JSON object.
#[allow(
    clippy::result_large_err,
    reason = "the outcome is the call's answer, built once and written once; a box would only move it; allowed, not expected: on wasm32 the outcome is small enough not to trigger it"
)]
fn read_object(bytes: &[u8]) -> Result<Map<String, Value>, Outcome> {
    let unreadable = || outcome::code(outcome::PAYLOAD_UNREADABLE);
    let text = core::str::from_utf8(bytes).map_err(|_| unreadable())?;
    if text.starts_with('\u{feff}') {
        return Err(unreadable());
    }
    match from_line::<Value>(text).map_err(|_| unreadable())? {
        Value::Object(object) => Ok(object),
        _ => Err(outcome::pointing(
            outcome::PAYLOAD_INVALID,
            vec![String::new()],
        )),
    }
}

/// The `(id, version)` pair a `_schema` member at `at` states, or the pointers of what keeps it
/// from being one: `at` itself when it is not an object, else each half that is missing or not a
/// string.
pub(super) fn pair<'v>(member: &'v Value, at: &str) -> Result<(&'v str, &'v str), Vec<String>> {
    let Value::Object(object) = member else {
        return Err(vec![at.to_owned()]);
    };
    let half = |name: &str| object.get(name).and_then(Value::as_str);
    match (half("id"), half("version")) {
        (Some(id), Some(version)) => Ok((id, version)),
        (id, version) => {
            let mut pointers = Vec::new();
            if id.is_none() {
                pointers.push(alloc::format!("{at}/id"));
            }
            if version.is_none() {
                pointers.push(alloc::format!("{at}/version"));
            }
            Err(pointers)
        }
    }
}

/// `value` written as bridge JSON, with each `(name, text)` of `messages` added as a member whose
/// value is `text`, verbatim: the exact text of a line the run wrote, which is one JSON object.
pub(super) fn write<T: Serialize>(value: &T, messages: &[(&str, &str)]) -> Vec<u8> {
    let Ok(mut text) = serde_json::to_string(value) else {
        // A generated payload of strings, integers and objects the core read always writes; this
        // is reached by no input, and says so under a code rather than as a trap.
        return Vec::from(br#"{"outcome":{"code":"bridge.result_unwritable"}}"#.as_slice());
    };
    if text.ends_with('}') && !messages.is_empty() {
        text.pop();
        let mut first = text.ends_with('{');
        for (name, message) in messages {
            if !first {
                text.push(',');
            }
            first = false;
            text.push('"');
            text.push_str(name);
            text.push_str("\":");
            text.push_str(message);
        }
        text.push('}');
    }
    text.into_bytes()
}
