//! This module owns a record: what the writer is asked to write, before it has an envelope.
//!
//! A record is an event name, the schema pair it claims (`_schema`), and the body. It does not
//! carry `t`, `seq` or `run`: the writer owns the envelope (spec §1.3), so that one run has one
//! sequence and one clock whoever asks for a line.

use alloc::string::String;
use alloc::vec::Vec;

use alloc::string::ToString as _;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::messages::from_ordered_line;
use crate::messages::{LineError, SchemaRef, Warning};
use crate::write::check::unreadable;
use crate::write::number::unrepresentable_in;
use crate::write::refusal::Refusal;
use crate::write::render::MAX_DEPTH;

/// A `parley-vous.warning` the writer raises.
pub(crate) fn warning(code: &str, problem: &str, remedy: &str) -> Result<Record, Refusal> {
    warning_with_remedy(code, problem, Some(remedy))
}

/// Build a warning whose remedy can be absent.
pub(crate) fn warning_with_remedy(
    code: &str,
    problem: &str,
    remedy: Option<&str>,
) -> Result<Record, Refusal> {
    let message = Warning {
        event: String::from("warning"),
        t: 0,
        seq: 0,
        run: String::new(),
        code: String::from(code),
        problem: String::from(problem),
        measured: None,
        limit: None,
        remedy: remedy.map(String::from),
        remedy_target: None,
        schema: SchemaRef {
            id: String::from(Warning::SCHEMA_ID),
            version: String::from(Warning::SCHEMA_VERSION),
        },
        producer: crate::write::placeholder_producer(),
        extra: serde_json::Map::new(),
    };
    Record::from_message(&message)
}

/// Object member order at each nested path. Entries name fields, never their values.
pub(crate) type MemberOrder = alloc::collections::BTreeMap<Vec<String>, Vec<String>>;

/// What to write: an event, its schema pair and its body.
#[derive(Clone, PartialEq)]
pub struct Record {
    event: String,
    schema_id: String,
    schema_version: String,
    body: Map<String, Value>,
    /// The numbers in the source text that cannot be written exactly, as the text spells them.
    /// Kept to name them if the line is refused; the record is not refused here, because only the
    /// writer knows which of them is a declared secret and must not be named.
    unrepresentable: Vec<String>,
    /// Body members to write first, in this order (see [`Record::ordered`]).
    order: Vec<&'static str>,
    nested_order: MemberOrder,
    pub(super) source_member_order: bool,
    /// Places (JSON Pointers into the body) whose strings the record's builder wrote already
    /// scrubbed, from a `ScrubbedPointer`: a writer-mode scrub writes them as they are.
    verbatim: Vec<String>,
    /// Places (JSON Pointers into the body) where the record's builder replaced a declared secret
    /// before the writer saw it: the line names each among the places it records in `redaction`
    /// events (spec §5.3), though the writer's scrub, finding a marker there, changes nothing.
    redacted: Vec<String>,
}

impl core::fmt::Debug for Record {
    /// Counts the body's members and names nothing: a record holds the tool's own values, its
    /// event included, which may be declared secrets until the writer scrubs them.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Record")
            .field("members", &self.body.len())
            .finish_non_exhaustive()
    }
}

impl Record {
    /// A record from the text of one JSON object that names its `event` and `_schema` and carries
    /// no member the writer owns.
    ///
    /// # Errors
    ///
    /// [`Refusal::Unreadable`] when the text is not a JSON object the core reads;
    /// [`Refusal::Invalid`] when an object repeats a member name; and every refusal of
    /// [`Record::from_map`]. A number the text holds that cannot be written exactly does not
    /// refuse the record, which may yet replace it as a secret: the writer refuses the line and
    /// names it, as the text spells it, unless it is a secret.
    pub fn parse(text: &str) -> Result<Self, Refusal> {
        Self::parse_with_order(text, false)
    }

    pub(crate) fn parse_with_order(text: &str, source_member_order: bool) -> Result<Self, Refusal> {
        let members: Map<String, Value> = from_ordered_line(text).map_err(parse_refusal)?;
        let mut record = Self::from_map_with_order(members, source_member_order)?;
        record.unrepresentable = unrepresentable_in(text);
        Ok(record)
    }

    /// A record from a JSON object that names its `event` and `_schema`.
    ///
    /// # Errors
    ///
    /// [`Refusal::NoEvent`] unless `event` is a non-empty string; [`Refusal::NoSchema`] unless
    /// `_schema` is an object of exactly a string `id` and a string `version`;
    /// [`Refusal::OwnedMember`] when the object carries `t`, `seq` or `run`; [`Refusal::TooDeep`]
    /// when it nests beyond [`MAX_DEPTH`] levels, the line's own object counted as the first.
    pub fn from_map(members: Map<String, Value>) -> Result<Self, Refusal> {
        Self::from_map_with_order(members, false)
    }

    pub(crate) fn from_map_with_order(
        mut members: Map<String, Value>,
        source_member_order: bool,
    ) -> Result<Self, Refusal> {
        // Before anything walks it: `serde_json` drops and clones a value recursively, so a record
        // nested without end is taken apart here, one level at a time, and refused.
        if nests_beyond(&members, MAX_DEPTH) {
            dismantle(members);
            return Err(Refusal::TooDeep);
        }
        if !source_member_order {
            members.sort_keys();
            for value in members.values_mut() {
                value.sort_all_objects();
            }
        }
        let event = match members.shift_remove("event") {
            Some(Value::String(event)) if !event.is_empty() => event,
            _ => return Err(Refusal::NoEvent),
        };
        let (schema_id, schema_version) = match members.shift_remove("_schema") {
            Some(Value::Object(stamp)) if stamp.len() == 2 => {
                match (stamp.get("id"), stamp.get("version")) {
                    (Some(Value::String(id)), Some(Value::String(version))) => {
                        (id.clone(), version.clone())
                    }
                    _ => return Err(Refusal::NoSchema),
                }
            }
            _ => return Err(Refusal::NoSchema),
        };
        for owned in ["t", "seq", "run", "producer"] {
            if members.contains_key(owned) {
                return Err(Refusal::OwnedMember { name: owned.into() });
            }
        }
        Ok(Self {
            event,
            schema_id,
            schema_version,
            body: members,
            unrepresentable: Vec::new(),
            order: Vec::new(),
            nested_order: MemberOrder::new(),
            source_member_order,
            verbatim: Vec::new(),
            redacted: Vec::new(),
        })
    }

    /// A record from a generated message. The message's own `t`, `seq` and `run` are dropped: the
    /// writer gives the line its own, so a message is built with placeholders there.
    ///
    /// # Errors
    ///
    /// [`Refusal::Invalid`] when two members of the message come out as one name (an `extra` entry
    /// named like a field), and every refusal of [`Record::from_map`].
    pub fn from_message<T: Serialize>(message: &T) -> Result<Self, Refusal> {
        Self::from_message_with_order(message, false)
    }

    pub(super) fn from_message_with_order<T: Serialize>(
        message: &T,
        source_member_order: bool,
    ) -> Result<Self, Refusal> {
        // Before it is serialised: serialising a message nested without end aborts the process.
        if !crate::write::measure::within(message, MAX_DEPTH) {
            return Err(Refusal::TooDeep);
        }
        let text = serde_json::to_string(message)
            .map_err(|_| Refusal::Unreadable(String::from("the message does not serialise")))?;
        // Through the one entry point, so a repeated name is refused and not silently merged.
        let mut members: Map<String, Value> = from_ordered_line(&text).map_err(unreadable)?;
        for owned in ["t", "seq", "run", "producer"] {
            members.shift_remove(owned);
        }
        Self::from_map_with_order(members, source_member_order)
    }

    /// The event name.
    pub fn event(&self) -> &str {
        &self.event
    }

    /// The `id` of the schema the record claims.
    pub fn schema_id(&self) -> &str {
        &self.schema_id
    }

    /// The `version` of the schema the record claims.
    pub fn schema_version(&self) -> &str {
        &self.schema_version
    }

    /// The record with these body members written first, in this order, after the envelope; the
    /// rest follow as before. A line whose members the specification's example shows in an order
    /// (the bootstrap and the startup line) keeps it, as the other writers do.
    #[must_use]
    pub fn ordered(mut self, first: &[&'static str]) -> Self {
        self.order = first.to_vec();
        self
    }

    pub(crate) fn with_nested_order(mut self, nested: MemberOrder) -> Self {
        self.nested_order = nested;
        self
    }

    pub(crate) const fn nested_order(&self) -> &MemberOrder {
        &self.nested_order
    }

    /// This record with the strings at `places` marked as already scrubbed.
    #[must_use]
    pub(crate) fn with_verbatim_places(mut self, places: Vec<String>) -> Self {
        self.verbatim = places;
        self
    }

    pub(crate) fn verbatim_places(&self) -> &[String] {
        &self.verbatim
    }

    /// This record with `places` named as places its builder replaced a declared secret.
    #[must_use]
    pub(crate) fn with_redacted_places(mut self, places: Vec<String>) -> Self {
        self.redacted = places;
        self
    }

    pub(crate) fn redacted_places(&self) -> &[String] {
        &self.redacted
    }

    /// Adds the body member `name`, for the receipt's own members of an event (`copies`), which
    /// refuses the names the writer owns and any the record has before it calls this.
    pub(crate) fn insert_member(&mut self, name: String, value: Value) {
        self.body.insert(name, value);
    }

    pub(crate) fn order(&self) -> &[&'static str] {
        &self.order
    }

    /// Retains original numeric spellings from a receipt-only member parsed from bridge JSON.
    /// The writer alone can decide which failed numbers are safe to disclose.
    pub(crate) fn remember_receipt_numbers(&mut self, member_text: &str) {
        self.unrepresentable.extend(unrepresentable_in(member_text));
    }

    pub(crate) fn unrepresentable(&self) -> &[String] {
        &self.unrepresentable
    }

    pub(super) fn with_scrubbed_body(mut self, body: Map<String, Value>) -> Self {
        self.body = body;
        self
    }

    pub(crate) fn body(&self) -> &Map<String, Value> {
        &self.body
    }
}

/// Whether the object, counted as level 1, has a container below `limit` levels. Iterative: the
/// walk has no depth of its own to overflow.
pub(crate) fn nests_beyond(members: &Map<String, Value>, limit: usize) -> bool {
    let mut stack: Vec<(&Value, usize)> = members.values().map(|v| (v, 2)).collect();
    while let Some((value, level)) = stack.pop() {
        match value {
            Value::Array(items) => {
                if level > limit {
                    return true;
                }
                stack.extend(items.iter().map(|v| (v, level + 1)));
            }
            Value::Object(children) => {
                if level > limit {
                    return true;
                }
                stack.extend(children.values().map(|v| (v, level + 1)));
            }
            _ => {}
        }
    }
    false
}

/// Whether `value`, counted as level 1, has a container below `limit` levels. Iterative, like
/// [`nests_beyond`], so a value nested far past the limit is measured without being walked by
/// recursion (and, by whoever calls this first, without being cloned).
pub(crate) fn value_nests_beyond(value: &Value, limit: usize) -> bool {
    let mut stack: Vec<(&Value, usize)> = alloc::vec![(value, 1)];
    while let Some((value, level)) = stack.pop() {
        match value {
            Value::Array(items) => {
                if level > limit {
                    return true;
                }
                stack.extend(items.iter().map(|v| (v, level + 1)));
            }
            Value::Object(children) => {
                if level > limit {
                    return true;
                }
                stack.extend(children.values().map(|v| (v, level + 1)));
            }
            _ => {}
        }
    }
    false
}

/// Drops `members` without recursion: `serde_json` drops a value by recursing, which a value
/// nested far enough overflows.
fn dismantle(members: Map<String, Value>) {
    let mut stack: Vec<Value> = Vec::new();
    stack.push(Value::Object(members));
    while let Some(value) = stack.pop() {
        match value {
            Value::Array(items) => stack.extend(items),
            Value::Object(children) => stack.extend(children.into_iter().map(|(_, v)| v)),
            _ => {}
        }
    }
}

/// Drops `value` without recursion, as [`dismantle`] drops an object.
pub(crate) fn dismantle_value(value: Value) {
    let mut stack: Vec<Value> = alloc::vec![value];
    while let Some(value) = stack.pop() {
        match value {
            Value::Array(items) => stack.extend(items),
            Value::Object(children) => stack.extend(children.into_iter().map(|(_, v)| v)),
            _ => {}
        }
    }
}

/// What the text of a record that is not read is refused as: a text nested beyond the depth the
/// core reads is [`Refusal::TooDeep`], as a record built any other way is.
fn parse_refusal(error: LineError) -> Refusal {
    match &error {
        LineError::Json(e) if e.to_string().starts_with("recursion limit exceeded") => {
            Refusal::TooDeep
        }
        _ => unreadable(error),
    }
}
