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
const EXEMPT: [&str; 16] = [
    "/tool",
    "/v",
    "/inv",
    "/inv_derivation",
    "/complete",
    "/inputs_complete",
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

/// Writer-owned positions that are exempt only on schemas whose exact `(schema_id, schema_version)`
/// declares that root in [`ProjectionContext`](crate::write::ProjectionContext) (currently
/// `receipt_id` commitment fields on `parley-vous.cache.hit@2.0.0`). Keeping them separate from
/// [`EXEMPT`] ensures free `receipt_id` extensions on `cache.hit@1.0.0`, other writer records, or
/// unknown future major versions are still redacted during ordinary writer scrubbing.
const SCOPED_EXEMPT: [&str; 3] = ["/receipt_id/over", "/receipt_id/alg", "/receipt_id/hex"];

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
    let (out, pointers) = scrub_body_pointers(body, secrets, how)?;
    Ok((out, pointers.into_iter().map(Pointer::into_text).collect()))
}

/// As [`scrub_body`], keeping which characters of each pointer came from the tool's member names.
///
/// # Errors
///
/// As [`scrub_body`].
pub(crate) fn scrub_body_pointers(
    body: &Map<String, Value>,
    secrets: &SecretSet,
    how: &Scrub<'_>,
) -> Result<(Map<String, Value>, Vec<Pointer>), Refusal> {
    scrub_body_pointers_at(body, secrets, how, &[])
}

/// As [`scrub_body_pointers`], writing the strings at `places` (JSON Pointers into the body, from
/// the record's builder) as they are: the builder made them from a `ScrubbedPointer`, whose whole
/// text was checked against every secret. Nothing else is exempt but the writer's fixed positions.
///
/// # Errors
///
/// As [`scrub_body`].
pub(crate) fn scrub_body_pointers_at(
    body: &Map<String, Value>,
    secrets: &SecretSet,
    how: &Scrub<'_>,
    places: &[String],
) -> Result<(Map<String, Value>, Vec<Pointer>), Refusal> {
    scrub_body_pointers_with_context(
        body,
        secrets,
        how,
        places,
        crate::write::ProjectionContext::default(),
    )
}

/// As [`scrub_body_pointers_at`], carrying the record's schema-owned
/// [`ProjectionContext`](crate::write::ProjectionContext) so schema-scoped writer exemptions
/// (`SCOPED_EXEMPT`, such as `receipt_id` on `parley-vous.cache.hit@2.0.0`) apply only on the
/// owning `(schema_id, schema_version)` pair.
///
/// # Errors
///
/// As [`scrub_body`].
pub(crate) fn scrub_body_pointers_with_context(
    body: &Map<String, Value>,
    secrets: &SecretSet,
    how: &Scrub<'_>,
    places: &[String],
    projection: crate::write::ProjectionContext,
) -> Result<(Map<String, Value>, Vec<Pointer>), Refusal> {
    if secrets.is_empty() {
        return Ok((body.clone(), Vec::new()));
    }
    let mut walker = Walker {
        secrets,
        places,
        renamed: Vec::new(),
        full: matches!(how, Scrub::Tool),
        projection,
        skip_keys: &[],
        path: Vec::new(),
        names: Vec::new(),
        found: Vec::new(),
    };
    let verbatim: &[&str] = match how {
        Scrub::Tool => &[],
        Scrub::Writer { verbatim } => verbatim,
    };
    let out = walker.members(body, verbatim)?;
    let mut seen: Vec<Pointer> = Vec::new();
    for pointer in walker.found {
        if !seen.iter().any(|p| p.text == pointer.text) {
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
) -> Result<(Value, Vec<Pointer>), Refusal> {
    scrub_value_with_skip(value, secrets, how, &[])
}

/// As [`scrub_value`], leaving string values under any member name in `skip_keys` untouched.
///
/// # Errors
///
/// As [`scrub_body`].
pub(crate) fn scrub_value_with_skip(
    value: &Value,
    secrets: &SecretSet,
    how: &Scrub<'_>,
    skip_keys: &[&str],
) -> Result<(Value, Vec<Pointer>), Refusal> {
    if secrets.is_empty() {
        return Ok((value.clone(), Vec::new()));
    }
    let mut walker = Walker {
        secrets,
        places: &[],
        renamed: Vec::new(),
        full: matches!(how, Scrub::Tool),
        projection: crate::write::ProjectionContext::default(),
        skip_keys,
        path: Vec::new(),
        names: Vec::new(),
        found: Vec::new(),
    };
    let out = walker.value(value)?;
    let mut seen: Vec<Pointer> = Vec::new();
    for pointer in walker.found {
        if !seen.iter().any(|p| p.text == pointer.text) {
            seen.push(pointer);
        }
    }
    Ok((out, seen))
}

/// Scrub a history copy's body, including member names. Keep the writer's fixed
/// identity scalars on protocol messages. Free values beneath a tool's own
/// keys are scrubbed even if those keys are named `id` or `sha256`.
pub(crate) fn projection_body(
    body: &Map<String, Value>,
    secrets: &SecretSet,
    projection: crate::write::ProjectionContext,
) -> Result<Map<String, Value>, Refusal> {
    let mut walker = Walker {
        secrets,
        places: &[],
        renamed: Vec::new(),
        full: true,
        projection,
        skip_keys: &[],
        path: Vec::new(),
        names: Vec::new(),
        found: Vec::new(),
    };
    walker.members(body, &[])
}

/// A JSON Pointer a writer publishes, with which of its bytes came from the tool's member names.
/// The rest is the writer's own text: separators, array indexes and protocol member names.
#[derive(Debug, Clone)]
pub(crate) struct Pointer {
    text: String,
    /// One flag per byte of `text`: true for a byte from a tool's member name.
    tool: Vec<bool>,
    /// Some member name on the way was replaced by the scrub.
    renamed: bool,
}

impl Pointer {
    /// The pointer under `prefix`, which is the writer's own text.
    pub(crate) fn prefixed(self, prefix: &str) -> Self {
        let mut tool = alloc::vec![false; prefix.len()];
        tool.extend(self.tool);
        Self {
            text: format!("{prefix}{}", self.text),
            tool,
            renamed: self.renamed,
        }
    }

    pub(crate) fn into_text(self) -> String {
        self.text
    }

    /// Whether the scrub replaced a member name on the way to the place this names.
    pub(crate) fn is_renamed(&self) -> bool {
        self.renamed
    }

    pub(crate) fn text(&self) -> &str {
        &self.text
    }
}

/// Whether every pointer in `pointers` can be published. A reader sees the whole pointer, escapes
/// and separators included, and a declared secret in it that overlaps text the tool chose (a key
/// `note` under a secret `/note`; `token/suffix` escaped to `token~1suffix`; a secret spanning a
/// `/` and a key) is a secret in the receipt. An occurrence inside the writer's own words (its
/// member names, separators, indexes) is not: those are never scrubbed or refused (owner's ruling
/// of 2026-12-02), so one short secret cannot stop every run. An occurrence wholly inside a
/// marker `[redacted]` is no leak; one that crosses a marker's edge into the tool's text is. One function for every
/// verbatim pointer a writer publishes (a redaction event's `at`, the head's `redacted.resolved`,
/// the effects' places).
///
/// # Errors
///
/// [`Refusal::PointerCarriesSecret`]: the receipt cannot both record the place and not leak it.
pub(crate) fn check_publishable(secrets: &SecretSet, pointers: &[Pointer]) -> Result<(), Refusal> {
    for pointer in pointers {
        // The pointer as published: the marker is not masked, since a secret may cross its edge
        // into text the tool chose. Only an occurrence wholly inside a marker is no leak.
        let markers: Vec<(usize, usize)> = pointer
            .text
            .match_indices(REDACTED)
            .map(|(at, found)| (at, at + found.len()))
            .collect();
        let leaks = secrets
            .spans(&pointer.text)
            .into_iter()
            .any(|(start, end)| {
                let inside_a_marker = markers
                    .iter()
                    .any(|(m_start, m_end)| *m_start <= start && end <= *m_end);
                !inside_a_marker
                    && pointer
                        .tool
                        .get(start..end)
                        .is_some_and(|bytes| bytes.iter().any(|from_tool| *from_tool))
            });
        if leaks {
            return Err(Refusal::PointerCarriesSecret);
        }
    }
    Ok(())
}

struct Walker<'a> {
    secrets: &'a SecretSet,
    /// Places (JSON Pointers) whose strings the record's builder wrote already scrubbed: written
    /// as they are (see `Record::with_verbatim_places`).
    places: &'a [String],
    /// Whether each segment of `path` is a member name the scrub replaced.
    renamed: Vec<bool>,
    /// Tool mode: scalars and member names are scrubbed too.
    full: bool,
    /// A history projection also scrubs names and scalars but preserves writer identity positions.
    projection: crate::write::ProjectionContext,
    /// Member names whose string values are left untouched.
    skip_keys: &'a [&'a str],
    path: Vec<String>,
    /// Whether each segment of `path` is a member name (not an array index).
    names: Vec<bool>,
    found: Vec<Pointer>,
}

impl Walker<'_> {
    /// Whether the string at the current place is the writer's own and is written as it is.
    fn own(&self) -> bool {
        let writer_exempt = if self.full {
            self.projection.owns_root(&self.path)
                && (exempt(&self.path) || scoped_exempt(&self.path))
        } else {
            exempt(&self.path)
                || (self.projection.owns_root(&self.path) && scoped_exempt(&self.path))
        };
        writer_exempt || (!self.places.is_empty() && self.places.contains(&pointer(&self.path)))
    }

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
        let mut text = String::new();
        let mut tool: Vec<bool> = Vec::new();
        for (segment, is_name) in self.path.iter().zip(&self.names) {
            text.push('/');
            tool.push(false);
            let escaped = escape(segment);
            // Only the names of a tool's own record are the tool's text.
            tool.extend(core::iter::repeat_n(self.full && *is_name, escaped.len()));
            text.push_str(&escaped);
        }
        let renamed = self.renamed.iter().any(|r| *r);
        self.found.push(Pointer {
            text,
            tool,
            renamed,
        });
    }

    /// An object's members scrubbed, those named in `verbatim` left as given.
    fn members(
        &mut self,
        members: &Map<String, Value>,
        verbatim: &[&str],
    ) -> Result<Map<String, Value>, Refusal> {
        let mut out = Map::new();
        for (name, member) in members {
            let keep =
                self.full && self.projection != crate::write::ProjectionContext::default() && {
                    self.path.push(name.clone());
                    let exempt = self.projection.owns_root(&self.path)
                        && if member.is_string() {
                            exempt(&self.path) || scoped_exempt(&self.path)
                        } else {
                            (member.is_object() || member.is_array())
                                && exempt_container(&self.path)
                        };
                    self.path.pop();
                    exempt
                };
            let renamed = if keep { name.clone() } else { self.name(name) };
            self.path.push(renamed.clone());
            self.names.push(true);
            self.renamed.push(renamed != *name);
            let skip = member.is_string() && self.skip_keys.contains(&name.as_str());
            let kept = match member {
                _ if verbatim.contains(&name.as_str()) => member.clone(),
                Value::String(_) if self.own() || skip => member.clone(),
                _ => self.value(member)?,
            };
            if renamed != *name {
                self.mark();
            }
            self.path.pop();
            self.names.pop();
            self.renamed.pop();
            if out.insert(renamed, kept).is_some() {
                return Err(Refusal::Invalid(Violation::RepeatedName));
            }
        }
        Ok(out)
    }

    fn value(&mut self, value: &Value) -> Result<Value, Refusal> {
        Ok(match value {
            // The writer's own positions hold, whether the string is a member or an array item.
            Value::String(_) if self.own() => value.clone(),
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
                    self.renamed.push(false);
                    out.push(self.value(item)?);
                    self.path.pop();
                    self.names.pop();
                    self.renamed.pop();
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

/// Whether the string at `path` is a schema-scoped writer commitment position.
fn scoped_exempt(path: &[String]) -> bool {
    SCOPED_EXEMPT.iter().any(|pattern| matches(pattern, path))
}

/// Whether `path` is a strict container prefix of an exempt writer position (such as `/receipt_id`
/// for `/receipt_id/hex` or `/inputs` for `/inputs/*/sha256`), so projection keeps its key intact
/// when the writer owns that root.
fn exempt_container(path: &[String]) -> bool {
    EXEMPT.iter().chain(SCOPED_EXEMPT.iter()).any(|pattern| {
        let mut tokens = pattern.split('/').skip(1);
        for name in path {
            match tokens.next() {
                Some("*") => {}
                Some(token) if token == escape(name).as_str() => {}
                _ => return false,
            }
        }
        tokens.next().is_some()
    })
}
