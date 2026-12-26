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
use crate::messages::from_ordered_line;
use crate::schema::{Declared, evaluate_declared};

/// A payload type: its name and the text of its generated schema.
pub(super) struct Shape {
    name: &'static str,
    schema: &'static str,
}

/// The generated schema of each payload an operation takes.
pub(super) const QUERY_PLAN_REQUEST: Shape = Shape {
    name: "QueryPlanRequest",
    schema: include_str!("../../schema-data/generated/bridge/QueryPlanRequest.schema.json"),
};
pub(super) const OPEN_PLAN_REQUEST: Shape = Shape {
    name: "OpenPlanRequest",
    schema: include_str!("../../schema-data/generated/bridge/OpenPlanRequest.schema.json"),
};
pub(super) const TOOL_DECLARATION: Shape = Shape {
    name: "ToolDeclaration",
    schema: include_str!("../../schema-data/generated/bridge/ToolDeclaration.schema.json"),
};
pub(super) const STARTUP_RESOLUTION: Shape = Shape {
    name: "StartupResolution",
    schema: include_str!("../../schema-data/generated/bridge/StartupResolution.schema.json"),
};
pub(super) const START_CONFIGURATION: Shape = Shape {
    name: "StartConfiguration",
    schema: include_str!("../../schema-data/generated/bridge/StartConfiguration.schema.json"),
};
pub(super) const HOOK_REPLY: Shape = Shape {
    name: "HookReply",
    schema: include_str!("../../schema-data/generated/bridge/HookReply.schema.json"),
};
pub(super) const CAPTURE_REQUEST: Shape = Shape {
    name: "CaptureRequest",
    schema: include_str!("../../schema-data/generated/bridge/CaptureRequest.schema.json"),
};
pub(super) const UNCAUGHT_REQUEST: Shape = Shape {
    name: "UncaughtRequest",
    schema: include_str!("../../schema-data/generated/bridge/UncaughtRequest.schema.json"),
};
pub(super) const INPUT_REQUEST: Shape = Shape {
    name: "InputRequest",
    schema: include_str!("../../schema-data/generated/bridge/InputRequest.schema.json"),
};
pub(super) const DIRECT_RUN_REQUEST: Shape = Shape {
    name: "DirectRunRequest",
    schema: include_str!("../../schema-data/generated/bridge/DirectRunRequest.schema.json"),
};
pub(super) const WRITER_OPERATION_REQUEST: Shape = Shape {
    name: "WriterOperationRequest",
    schema: include_str!("../../schema-data/generated/bridge/WriterOperationRequest.schema.json"),
};
pub(super) const STANDALONE_RANK_REQUEST: Shape = Shape {
    name: "StandaloneRankRequest",
    schema: include_str!("../../schema-data/generated/bridge/StandaloneRankRequest.schema.json"),
};
pub(super) const DIGEST_TREE_REQUEST: Shape = Shape {
    name: "DigestTreeRequest",
    schema: include_str!("../../schema-data/generated/bridge/DigestTreeRequest.schema.json"),
};
pub(super) const RETAIN_HISTORY_REQUEST: Shape = Shape {
    name: "RetainHistoryRequest",
    schema: include_str!("../../schema-data/generated/bridge/RetainHistoryRequest.schema.json"),
};
pub(super) const CANONICAL_REQUEST: Shape = Shape {
    name: "CanonicalRequest",
    schema: include_str!("../../schema-data/generated/bridge/CanonicalRequest.schema.json"),
};
pub(super) const COMPUTE_INV_REQUEST: Shape = Shape {
    name: "ComputeInvRequest",
    schema: include_str!("../../schema-data/generated/bridge/ComputeInvRequest.schema.json"),
};
pub(super) const SCRUB_REQUEST: Shape = Shape {
    name: "ScrubRequest",
    schema: include_str!("../../schema-data/generated/bridge/ScrubRequest.schema.json"),
};
pub(super) const REDACT_SECRETS_REQUEST: Shape = Shape {
    name: "RedactSecretsRequest",
    schema: include_str!("../../schema-data/generated/bridge/RedactSecretsRequest.schema.json"),
};
pub(super) const VALIDATE_RECORD_REQUEST: Shape = Shape {
    name: "ValidateRecordRequest",
    schema: include_str!("../../schema-data/generated/bridge/ValidateRecordRequest.schema.json"),
};
pub(super) const OPEN_STANDALONE_REQUEST: Shape = Shape {
    name: "OpenStandaloneRequest",
    schema: include_str!("../../schema-data/generated/bridge/OpenStandaloneRequest.schema.json"),
};
pub(super) const EMIT_REQUEST: Shape = Shape {
    name: "EmitRequest",
    schema: include_str!("../../schema-data/generated/bridge/EmitRequest.schema.json"),
};
pub(super) const READER_VALIDATION_REPLY: Shape = Shape {
    name: "ReaderValidationReply",
    schema: include_str!("../../schema-data/generated/bridge/ReaderValidationReply.schema.json"),
};
pub(super) const READ_LOAD_REQUEST: Shape = Shape {
    name: "ReadLoadRequest",
    schema: include_str!("../../schema-data/generated/bridge/ReadLoadRequest.schema.json"),
};
pub(super) const READ_REQUEST: Shape = Shape {
    name: "ReadRequest",
    schema: include_str!("../../schema-data/generated/bridge/ReadRequest.schema.json"),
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
    match from_ordered_line::<Value>(text).map_err(|_| unreadable())? {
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

/// The exact text of the member `name` of the JSON object `text`, a payload [`read`] already
/// admitted, found by a scan of its bytes that honours strings and their escapes; `None` when the
/// object has no such member. A member name is compared once its escapes are read. The core never
/// reads a payload with `serde_json`'s `raw_value`, which would read an object whose first key is
/// its private token as other JSON.
pub(super) fn member_text<'t>(text: &'t str, name: &str) -> Option<&'t str> {
    object_members(text).find_map(|(key, value)| (key == name).then_some(value))
}

/// The top-level members of an already validated object, in source order, with each value's
/// original spelling. Strings, nested objects and escaped member names are scanned once.
pub(super) fn object_members(text: &str) -> impl Iterator<Item = (String, &str)> {
    let bytes = text.as_bytes();
    let start = skip_space(bytes, 0);
    let mut at = (bytes.get(start) == Some(&b'{')).then(|| skip_space(bytes, start + 1));
    core::iter::from_fn(move || {
        let from = at.take()?;
        let key_end = string_end(bytes, from)?;
        let key = serde_json::from_str(text.get(from..key_end)?).ok()?;
        let colon = skip_space(bytes, key_end);
        if bytes.get(colon) != Some(&b':') {
            return None;
        }
        let start = skip_space(bytes, colon + 1);
        let end = value_end(bytes, start)?;
        let next = skip_space(bytes, end);
        if bytes.get(next) == Some(&b',') {
            at = Some(skip_space(bytes, next + 1));
        }
        Some((key, text.get(start..end)?))
    })
}

fn skip_space(bytes: &[u8], mut at: usize) -> usize {
    while bytes
        .get(at)
        .is_some_and(|b| matches!(b, b' ' | b'\t' | b'\n' | b'\r'))
    {
        at += 1;
    }
    at
}

/// The index just past the string that starts at `at`.
fn string_end(bytes: &[u8], at: usize) -> Option<usize> {
    if bytes.get(at) != Some(&b'"') {
        return None;
    }
    let mut i = at + 1;
    loop {
        match bytes.get(i)? {
            b'\\' => i += 2,
            b'"' => return Some(i + 1),
            _ => i += 1,
        }
    }
}

/// The index just past the JSON value that starts at `at`.
fn value_end(bytes: &[u8], at: usize) -> Option<usize> {
    match bytes.get(at)? {
        b'"' => string_end(bytes, at),
        b'{' | b'[' => {
            let (mut i, mut depth) = (at, 0_usize);
            loop {
                match bytes.get(i)? {
                    b'"' => {
                        i = string_end(bytes, i)?;
                        continue;
                    }
                    b'{' | b'[' => depth += 1,
                    b'}' | b']' => {
                        depth = depth.checked_sub(1)?;
                        if depth == 0 {
                            return Some(i + 1);
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
        }
        _ => {
            let mut i = at;
            while bytes
                .get(i)
                .is_some_and(|b| !matches!(b, b',' | b'}' | b']' | b' ' | b'\t' | b'\n' | b'\r'))
            {
                i += 1;
            }
            Some(i)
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
