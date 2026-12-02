//! This module owns scrubbing a record's body: replacing declared secrets wherever the body
//! carries them, and reporting each place as a JSON Pointer (spec §5.3).
//!
//! There are two modes, because a record is one of two kinds. A **tool's record** is scrubbed in
//! full: strings, numbers and booleans whose text is a secret, and member names. A **writer-built
//! record** (the writer's own error, step, head, `end`) is scrubbed more narrowly, so that a
//! declared secret that happens to equal one of the protocol's own words cannot make the writer's
//! own line invalid: its field names are not renamed, its numbers and booleans are the writer's
//! own and never a secret, and the strings under the keys that name a digest or a protocol token
//! are left alone. A tool's values that reach a writer-built record were scrubbed in full before
//! the record was built (flyingrobots/parley-vous#161).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use crate::write::number;
use crate::write::refusal::{Refusal, Violation};
use crate::write::secrets::{REDACTED, SecretSet};
use crate::write::shape::pointer;

/// How a record is scrubbed.
#[derive(Debug, Clone, Copy)]
pub enum Scrub<'a> {
    /// A tool's record: strings, scalars and member names, in full.
    Tool,
    /// A record the writer built: strings only, with the members named in `verbatim` (the schema
    /// document of a `schema` line, the head's `redacted`) left exactly as given.
    Writer {
        /// Top-level members to leave untouched.
        verbatim: &'a [&'a str],
    },
}

/// Writer-owned string fields never scrubbed in a writer-built record: digests (a secret cannot
/// occur in one except by coincidence of hex, and replacing it would corrupt the digest) and
/// public identity the tool declared and every discovery line prints regardless (the tool's name
/// and version, a command's name, a schema's id and version), and the `code` of a diagnostic the
/// writer itself raises, an `op` of a bookkeeping entry (one of the protocol's own tokens) and an
/// input's `error` code. A tool's own diagnostic is not writer-built, and its `code` is scrubbed
/// like anything else.
const DIGEST_KEYS: [&str; 10] = [
    "sha256", "inv", "tool", "v", "name", "id", "version", "code", "op", "error",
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
        found: Vec::new(),
    };
    let verbatim: &[&str] = match how {
        Scrub::Tool => &[],
        Scrub::Writer { verbatim } => verbatim,
    };
    let out = walker.members(body, verbatim)?;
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
    found: Vec<String>,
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
            let kept = match member {
                _ if verbatim.contains(&name.as_str()) => member.clone(),
                Value::String(_) if !self.full && DIGEST_KEYS.contains(&name.as_str()) => {
                    member.clone()
                }
                _ => self.value(member)?,
            };
            if renamed != *name {
                self.mark();
            }
            self.path.pop();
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
                // A PIN parsed to a number is still the PIN: compare the text it is written as.
                let written = number::render(&alloc::string::ToString::to_string(n));
                if written.is_ok_and(|text| self.secrets.is_value(&text)) {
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
                    out.push(self.value(item)?);
                    self.path.pop();
                }
                Value::Array(out)
            }
            Value::Object(members) => Value::Object(self.members(members, &[])?),
            _ => value.clone(),
        })
    }
}
