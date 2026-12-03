//! This module owns scrubbing a record's body: replacing declared secrets wherever the body
//! carries them, and reporting each place as a JSON Pointer (spec §5.3).
//!
//! There are two modes, because a record is one of two kinds. A **tool's record** is scrubbed in
//! full: strings, numbers and booleans whose text is a secret, and member names. A **writer-built
//! record** (the writer's own error, step, head, `end`) is scrubbed more narrowly, so that a
//! declared secret that happens to equal one of the protocol's own words cannot make the writer's
//! own line invalid: its field names are not renamed, its numbers and booleans are the writer's
//! own and never a secret, and the strings at the places that hold a digest or a protocol token
//! (`EXEMPT`) are left alone. Those are positions, never names: a free value or a tool's object
//! inside a writer-built record is scrubbed in strings wherever it is, but not in names and
//! scalars, so a tool's value that is a number, a boolean or a name must be scrubbed with
//! [`Scrub::Tool`] before it goes into a writer-built record (flyingrobots/parley-vous#161).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use crate::write::refusal::{Refusal, Violation};
use crate::write::secrets::{REDACTED, SecretSet};
use crate::write::shape::{escape, matches, pointer};

/// How a record is scrubbed.
#[derive(Debug, Clone, Copy)]
pub enum Scrub<'a> {
    /// A tool's record: strings, scalars and member names, in full.
    Tool,
    /// A record the writer built: strings only, with the members named in `verbatim` (the schema
    /// document of a `schema` line, the head's `redacted`) left exactly as given, and the
    /// strings at the writer's own positions (digests, the tool's identity, its own `code`)
    /// left alone. Use it only for what the writer built: a tool's number, boolean or member
    /// name in it is not scrubbed, so scrub a tool's value with [`Scrub::Tool`] first.
    Writer {
        /// Top-level members to leave untouched.
        verbatim: &'a [&'a str],
    },
}

/// The places in a writer-built record where a string is the writer's own and is never scrubbed,
/// as JSON Pointers (`*` is any array index): digests (a secret cannot occur in one except by
/// coincidence of hex, and replacing it would corrupt the digest), the tool's declared identity
/// that every discovery line prints regardless (`tool`, `v`, `inv`, a command's `name`, an
/// emitted type's `id` and `version`), the `code` of a diagnostic the writer itself raises, a
/// bookkeeping entry's `op` (one of the protocol's own tokens) and an input's `error` code.
///
/// These are positions, not names: a free value (`measured`, `limit`, an unnamed member) or a
/// tool's object (`resolved`) can hold a tool's string under any name at all, `id` and `name`
/// included, and it is scrubbed there. A tool's own diagnostic is not writer-built, and its `code`
/// is scrubbed like anything else.
const EXEMPT: [&str; 13] = [
    "/tool",
    "/v",
    "/inv",
    "/name",
    "/code",
    "/sha256",
    "/id",
    "/version",
    "/inputs/*/sha256",
    "/inputs/*/error",
    "/effects/bookkeeping/*/op",
    "/emits/*/id",
    "/emits/*/version",
];

/// The body with every secret replaced, and the JSON Pointer of each place that changed, in the
/// order found (a member's contents before its renamed name), each once.
///
/// # Errors
///
/// [`Refusal::Invalid`] when renaming makes two members of one object the same name: the record
/// is not mended by keeping one.
pub(crate) fn scrub_body(
    body: &Map<String, Value>,
    secrets: &SecretSet,
    how: &Scrub<'_>,
) -> Result<(Map<String, Value>, Vec<String>), Refusal> {
    if secrets.is_empty() {
        return Ok((body.clone(), Vec::new()));
    }
    let mut walker = Walker {
        secrets,
        full: matches!(how, Scrub::Tool),
        path: Vec::new(),
        names: Vec::new(),
        found: Vec::new(),
        leaked: false,
    };
    let verbatim: &[&str] = match how {
        Scrub::Tool => &[],
        Scrub::Writer { verbatim } => verbatim,
    };
    let out = walker.members(body, verbatim)?;
    if walker.leaked {
        return Err(Refusal::PointerCarriesSecret);
    }
    let mut seen: Vec<String> = Vec::new();
    for pointer in walker.found {
        if !seen.contains(&pointer) {
            seen.push(pointer);
        }
    }
    Ok((out, seen))
}

/// A bare value with every secret replaced, and the JSON Pointer of each place that changed,
/// relative to the value itself (the value is the empty pointer): no member name is made up for
/// it, so none can be renamed.
///
/// # Errors
///
/// As [`scrub_body`].
pub(crate) fn scrub_value(
    value: &Value,
    secrets: &SecretSet,
    how: &Scrub<'_>,
) -> Result<(Value, Vec<String>), Refusal> {
    if secrets.is_empty() {
        return Ok((value.clone(), Vec::new()));
    }
    let mut walker = Walker {
        secrets,
        full: matches!(how, Scrub::Tool),
        path: Vec::new(),
        names: Vec::new(),
        found: Vec::new(),
        leaked: false,
    };
    let out = walker.value(value)?;
    if walker.leaked {
        return Err(Refusal::PointerCarriesSecret);
    }
    let mut seen: Vec<String> = Vec::new();
    for pointer in walker.found {
        if !seen.contains(&pointer) {
            seen.push(pointer);
        }
    }
    Ok((out, seen))
}

struct Walker<'a> {
    secrets: &'a SecretSet,
    /// Tool mode: scalars and member names are scrubbed too.
    full: bool,
    path: Vec<String>,
    /// Whether each segment of `path` is a member name (not an array index).
    names: Vec<bool>,
    found: Vec<String>,
    /// A pointer, once escaped, would carry a declared secret.
    leaked: bool,
}

impl Walker<'_> {
    fn name(&self, name: &str) -> String {
        if self.full {
            self.secrets
                .replace(name)
                .unwrap_or_else(|| String::from(name))
        } else {
            String::from(name)
        }
    }

    fn mark(&mut self) {
        // The pointer escapes `~` and `/` in a member's name, and the escaped text can equal a
        // secret the name did not hold (`token/suffix` is `token~1suffix`). The marker `[redacted]`
        // is neutralised first: a secret that is a piece of it is no leak.
        let leaks = self
            .path
            .iter()
            .zip(&self.names)
            .filter(|(name, is_name)| **is_name && (name.contains('~') || name.contains('/')))
            .any(|(name, _)| {
                self.secrets
                    .occurs_in(&escape(name).replace(REDACTED, "\u{1}"))
            });
        self.leaked |= leaks;
        self.found.push(pointer(&self.path));
    }

    /// An object's members scrubbed, those named in `verbatim` left as given.
    fn members(
        &mut self,
        members: &Map<String, Value>,
        verbatim: &[&str],
    ) -> Result<Map<String, Value>, Refusal> {
        let mut out = Map::new();
        for (name, member) in members {
            let renamed = self.name(name);
            self.path.push(renamed.clone());
            self.names.push(true);
            let kept = match member {
                _ if verbatim.contains(&name.as_str()) => member.clone(),
                Value::String(_) if !self.full && exempt(&self.path) => member.clone(),
                _ => self.value(member)?,
            };
            if renamed != *name {
                self.mark();
            }
            self.path.pop();
            self.names.pop();
            if out.insert(renamed, kept).is_some() {
                return Err(Refusal::Invalid(Violation::RepeatedName));
            }
        }
        Ok(out)
    }

    fn value(&mut self, value: &Value) -> Result<Value, Refusal> {
        Ok(match value {
            Value::String(text) => match self.secrets.replace(text) {
                Some(replaced) => {
                    self.mark();
                    Value::String(replaced)
                }
                None => value.clone(),
            },
            Value::Number(n) if self.full => {
                // A PIN parsed to a number is still the PIN, in whatever spelling either has.
                if self
                    .secrets
                    .is_number(&alloc::string::ToString::to_string(n))
                {
                    self.mark();
                    Value::String(String::from(REDACTED))
                } else {
                    value.clone()
                }
            }
            Value::Bool(b) if self.full => {
                if self.secrets.is_value(if *b { "true" } else { "false" }) {
                    self.mark();
                    Value::String(String::from(REDACTED))
                } else {
                    value.clone()
                }
            }
            Value::Array(items) => {
                let mut out = Vec::with_capacity(items.len());
                for (index, item) in items.iter().enumerate() {
                    self.path.push(format!("{index}"));
                    self.names.push(false);
                    out.push(self.value(item)?);
                    self.path.pop();
                    self.names.pop();
                }
                Value::Array(out)
            }
            Value::Object(members) => Value::Object(self.members(members, &[])?),
            _ => value.clone(),
        })
    }
}

/// Whether the string at `path` is one of the writer's own positions.
fn exempt(path: &[String]) -> bool {
    EXEMPT.iter().any(|pattern| matches(pattern, path))
}
