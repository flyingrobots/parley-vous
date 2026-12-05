//! This module owns turning a JSON value into the text of a line.
//!
//! The text is compact (no whitespace), keeps each member's name and value as the value holds
//! them, writes strings as `JSON.stringify` does (`"` and `\` escaped, control characters as
//! `\b`, `\f`, `\n`, `\r`, `\t` or `\u00xx`, everything else as itself), and writes every number as
//! `number` decides. Objects keep the order the value holds them in, which is sorted by UTF-8
//! bytes, except in the `inv` preimage ([`render_preimage`]), whose members are in UTF-16 order.

use alloc::string::{String, ToString as _};
use alloc::vec::Vec;
use core::fmt::Write as _;

use serde_json::{Map, Value};

use crate::write::number;
use crate::write::refusal::Refusal;
use crate::write::shape::Shape;

/// The deepest nesting the core writes, the line's own object counted as the first level. It is
/// the depth the core reads (`serde_json`'s 127), so what it writes it can read back.
pub const MAX_DEPTH: usize = 127;

/// Writes `value` as JSON text, with every number as the numeric corpus pins.
///
/// # Errors
///
/// [`Refusal::Unrepresentable`] naming every number in the value that cannot be written exactly,
/// in document order; [`Refusal::TooDeep`] for a value nested beyond [`MAX_DEPTH`].
pub fn render_value(value: &Value) -> Result<String, Refusal> {
    let mut renderer = Renderer::new(None);
    renderer.value(value, 1)?;
    renderer.finish()
}

/// Writes `value` as [`render_value`] does, except that the members of every object, at any depth
/// and inside arrays, are in the order of their names as sequences of unsigned UTF-16 code units,
/// the property ordering of RFC 8785 §3.2.3: the `inv` preimage (`inv.rs`). The text is still
/// UTF-8, and array order, escaping and numbers are as [`render_value`] writes them.
///
/// # Errors
///
/// As [`render_value`].
pub(crate) fn render_preimage(value: &Value) -> Result<String, Refusal> {
    let mut renderer = Renderer::new(None);
    renderer.utf16_members = true;
    renderer.value(value, 1)?;
    renderer.finish()
}

/// What a line is made of besides its body and schema stamp.
#[derive(Clone, Copy)]
pub(crate) struct LineParts<'a> {
    pub(crate) event: &'a str,
    pub(crate) t: u64,
    pub(crate) seq: u64,
    pub(crate) run: &'a str,
    /// Body members to write first, in this order; the others follow in the map's order.
    pub(crate) order: &'a [&'static str],
    pub(crate) nested_order: &'a super::MemberOrder,
}

/// Writes a line: the envelope members first (`event`, `t`, `seq`, `run`), then the body in its
/// own order, then `_schema`, so a line always opens with its event and ends with its schema.
///
/// A number at a field the shape calls an integer is written exactly as it was held, so that
/// a line holding `1.0` there shows it to the check that follows and is refused, not mended.
pub(crate) fn render_line(
    parts: &LineParts<'_>,
    body: &Map<String, Value>,
    schema: &Value,
    shape: &Shape,
) -> Result<String, Refusal> {
    let LineParts {
        event,
        t,
        seq,
        run,
        order,
        nested_order,
    } = *parts;
    let mut renderer = Renderer::new(Some(shape));
    if !nested_order.is_empty() {
        renderer.nested_order = Some(nested_order);
    }
    renderer.out.push_str("{\"event\":");
    renderer.string(event);
    let _ = write!(renderer.out, ",\"t\":{t},\"seq\":{seq},\"run\":");
    renderer.string(run);
    // The members a record asked to have first, in that order, then the rest as the map holds them.
    let first = order.iter().filter_map(|name| body.get_key_value(*name));
    let rest = body
        .iter()
        .filter(|(name, _)| !order.contains(&name.as_str()));
    for (name, member) in first.chain(rest) {
        renderer.out.push(',');
        renderer.string(name);
        renderer.out.push(':');
        renderer.path.push(name.clone());
        renderer.value(member, 2)?;
        renderer.path.pop();
    }
    renderer.out.push_str(",\"_schema\":");
    renderer.value(schema, 2)?;
    renderer.out.push('}');
    renderer.finish()
}

struct Renderer<'a> {
    out: String,
    /// Numbers that cannot be written, as written.
    bad: Vec<String>,
    shape: Option<&'a Shape>,
    path: Vec<String>,
    /// Write each object's members in UTF-16 code-unit order of their names, not the map's order.
    utf16_members: bool,
    nested_order: Option<&'a super::MemberOrder>,
}

impl<'a> Renderer<'a> {
    fn new(shape: Option<&'a Shape>) -> Self {
        Self {
            out: String::new(),
            bad: Vec::new(),
            shape,
            path: Vec::new(),
            utf16_members: false,
            nested_order: None,
        }
    }

    fn finish(self) -> Result<String, Refusal> {
        if self.bad.is_empty() {
            Ok(self.out)
        } else {
            Err(Refusal::Unrepresentable {
                tokens: self.bad,
                withheld: 0,
            })
        }
    }

    fn value(&mut self, value: &Value, depth: usize) -> Result<(), Refusal> {
        match value {
            Value::Null => self.out.push_str("null"),
            Value::Bool(true) => self.out.push_str("true"),
            Value::Bool(false) => self.out.push_str("false"),
            Value::Number(n) => self.number(&n.to_string()),
            Value::String(s) => self.string(s),
            Value::Array(items) => {
                if depth > MAX_DEPTH {
                    return Err(Refusal::TooDeep);
                }
                self.out.push('[');
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        self.out.push(',');
                    }
                    if self.shape.is_some() {
                        self.path.push(alloc::format!("{index}"));
                    }
                    self.value(item, depth + 1)?;
                    if self.shape.is_some() {
                        self.path.pop();
                    }
                }
                self.out.push(']');
            }
            Value::Object(members) => {
                if depth > MAX_DEPTH {
                    return Err(Refusal::TooDeep);
                }
                self.out.push('{');
                if let Some(keys) = self.nested_order.and_then(|layout| layout.get(&self.path)) {
                    let requested = keys.iter().filter_map(|key| members.get_key_value(key));
                    let remaining = members.iter().filter(|(key, _)| !keys.contains(key));
                    for (index, (key, value)) in requested.chain(remaining).enumerate() {
                        self.member(index, key, value, depth)?;
                    }
                } else if self.utf16_members {
                    // The map holds its members in UTF-8 byte order, which differs from UTF-16
                    // order where a name has a character from U+E000 to U+FFFF at the place
                    // another has one beyond U+FFFF. The members are written in the sorted order
                    // here, since a map would put them back in its own. A name that is a proper
                    // prefix of a longer one sorts first, as `Iterator::cmp` orders it.
                    let mut sorted: Vec<(&String, &Value)> = members.iter().collect();
                    sorted.sort_by(|(a, _), (b, _)| a.encode_utf16().cmp(b.encode_utf16()));
                    for (index, (name, member)) in sorted.into_iter().enumerate() {
                        self.member(index, name, member, depth)?;
                    }
                } else {
                    for (index, (name, member)) in members.iter().enumerate() {
                        self.member(index, name, member, depth)?;
                    }
                }
                self.out.push('}');
            }
        }
        Ok(())
    }

    /// One member of an object at `depth`, preceded by a comma unless it is the first.
    fn member(
        &mut self,
        index: usize,
        name: &str,
        member: &Value,
        depth: usize,
    ) -> Result<(), Refusal> {
        if index > 0 {
            self.out.push(',');
        }
        self.string(name);
        self.out.push(':');
        if self.shape.is_some() {
            self.path.push(String::from(name));
        }
        self.value(member, depth + 1)?;
        if self.shape.is_some() {
            self.path.pop();
        }
        Ok(())
    }

    fn number(&mut self, token: &str) {
        if self
            .shape
            .is_some_and(|shape| shape.integer_at(&self.path).is_some())
        {
            self.out.push_str(token);
            return;
        }
        match number::render(token) {
            Ok(text) => self.out.push_str(&text),
            Err(number::Unrepresentable) => self.bad.push(String::from(token)),
        }
    }

    fn string(&mut self, text: &str) {
        self.out.push('"');
        for c in text.chars() {
            match c {
                '"' => self.out.push_str("\\\""),
                '\\' => self.out.push_str("\\\\"),
                '\u{8}' => self.out.push_str("\\b"),
                '\u{c}' => self.out.push_str("\\f"),
                '\n' => self.out.push_str("\\n"),
                '\r' => self.out.push_str("\\r"),
                '\t' => self.out.push_str("\\t"),
                c if c < ' ' => {
                    let _ = write!(self.out, "\\u{:04x}", u32::from(c));
                }
                c => self.out.push(c),
            }
        }
        self.out.push('"');
    }
}
