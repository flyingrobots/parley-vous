//! This module owns the warning about a tool's record that does not validate against the schema
//! document the run holds for its pair (ADR 0002, option E; flyingrobots/parley-vous#328).
//!
//! The rule, in full:
//!
//! 1. It applies to a **tool's record** (written with [`Scrub::Tool`](crate::write::Scrub)) whose
//!    pair has a document, once the record **is written**: each copy a sink took, as written, is
//!    evaluated. A writer-built record is never evaluated, so a warning this module writes never
//!    raises another.
//! 2. A record redaction changed has already been held to the merged rule ([`super::withhold`]):
//!    if redaction caused a failure, or the document cannot be evaluated, it was withheld and is
//!    not written. What is written fails, if at all, only as it did before redaction, and is
//!    warned about here like a record redaction did not change.
//! 3. **Invalid**: the record stays written as it is, and one `warning` ([`RECORD_INVALID_CODE`])
//!    names the schema by `id` and `version` and each failing field by JSON Pointer. It never
//!    changes the run's status.
//! 4. **Cannot evaluate**: one `warning` ([`RECORD_UNCHECKED_CODE`]) per exact `(id, version)`
//!    pair per run, however many records of it are written.
//! 5. The warning carries no value, no validator wording and no part of the schema. Every pointer
//!    is scrubbed token by token ([`ScrubbedPointer`]), and the pair is the tool's text, scrubbed
//!    as any other: a declared secret that is a field name or part of the pair is never named.
//!    The `warning` message has no member for them, so they are in its `problem`, which is
//!    scrubbed once as the warning is built, keeping the markers the pointers already hold, and
//!    written as it is, its replacement recorded.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::{Map, Value};

use crate::messages::Warning as WarningMessage;
use crate::schema::Declared;
use crate::write::line::LineWriter;
use crate::write::record::Record;
use crate::write::refusal::Refusal;
use crate::write::secrets::SecretSet;
use crate::write::withhold::{Rendered, ScrubbedPointer, scrub_keeping_markers};

/// The code of the warning about a written tool record that does not validate against the schema
/// document the run holds for its pair (ADR 0002).
pub const RECORD_INVALID_CODE: &str = "output.record_invalid";

/// The code of the warning, once per pair per run, that the run holds a schema document for a
/// tool record's pair and cannot evaluate it, so records of that pair are not checked (ADR 0002).
/// It means "not checked", never "invalid".
pub const RECORD_UNCHECKED_CODE: &str = "output.record_unchecked";

/// What evaluating a written record's copies found.
#[derive(Debug)]
pub(crate) enum Verdict {
    /// Every copy validates.
    Valid,
    /// A copy does not: the failing fields, each scrubbed, each once.
    Invalid(Vec<ScrubbedPointer>),
    /// No copy fails, and the document could not be evaluated for one.
    Unchecked,
}

/// Evaluates each copy of a written line (its text, as a sink took it) against `document`.
pub(crate) fn evaluate(
    document: &crate::schema::HeldSchema,
    copies: &[&str],
    secrets: &SecretSet,
) -> Verdict {
    let mut at: Vec<ScrubbedPointer> = Vec::new();
    let mut undecided = false;
    for text in copies {
        // The line was rendered and checked by this writer, so it parses; a copy that does not is
        // not shown valid.
        let Ok(value) = serde_json::from_str::<Value>(text) else {
            undecided = true;
            continue;
        };
        match document.evaluate(&value) {
            Declared::Valid => {}
            Declared::Undecided { .. } => undecided = true,
            Declared::Invalid { pointers, .. } => {
                for pointer in pointers {
                    let scrubbed = ScrubbedPointer::new(&pointer, secrets);
                    if !at.contains(&scrubbed) {
                        at.push(scrubbed);
                    }
                }
            }
        }
    }
    if !at.is_empty() {
        Verdict::Invalid(at)
    } else if undecided {
        Verdict::Unchecked
    } else {
        Verdict::Valid
    }
}

/// A warning to write about a tool's record (rules 3 and 4). The pair is held as the tool gave it
/// and scrubbed when the warning is built; the pointers are scrubbed already.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Unvalidated {
    /// A written record does not validate.
    Invalid {
        /// `_schema.id`.
        id: String,
        /// `_schema.version`.
        version: String,
        /// The failing fields.
        at: Vec<ScrubbedPointer>,
    },
    /// The document for the pair cannot be evaluated.
    Unchecked {
        /// `_schema.id`.
        id: String,
        /// `_schema.version`.
        version: String,
    },
}

impl core::fmt::Debug for Unvalidated {
    /// The kind only: the fields hold the tool's strings.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Invalid { .. } => f.debug_struct("Invalid").finish_non_exhaustive(),
            Self::Unchecked { .. } => f.debug_struct("Unchecked").finish_non_exhaustive(),
        }
    }
}

impl Unvalidated {
    /// The `warning` (spec §6): `code`, `problem` and `remedy`. The problem names the pair and,
    /// for an invalid record, each pointer that `writer` can write; a pointer that carries one of
    /// its secrets even as the placeholder is counted, not written.
    ///
    /// # Errors
    ///
    /// A [`Refusal`] only if the warning could not be built, which it always can.
    pub(crate) fn to_record(&self, writer: &LineWriter) -> Result<Record, Refusal> {
        // The whole problem is scrubbed here, once, keeping the markers the pointers already hold
        // (a secret `red` would otherwise turn `/[redacted]` into `/[[redacted]acted]`), and is
        // then written as it is: a verbatim place, with its replacement recorded (§5.3).
        let secrets = writer.secrets();
        let mut pointer_replaced = false;
        // The pair is the tool's raw text: it is scrubbed whole first, so a secret that itself
        // contains a marker is replaced too; the marker-keeping scrub below is for the rest.
        let mut pair_replaced = false;
        let mut raw = |text: &str| match secrets.replace(text) {
            Some(replaced) => {
                pair_replaced = true;
                replaced
            }
            None => String::from(text),
        };
        let (code, problem, remedy) = match self {
            Self::Invalid { id, version, at } => {
                let (id, version) = (raw(id), raw(version));
                let rendered = Rendered::of(at, secrets);
                // Only pointers the text includes count as a replacement in it.
                pointer_replaced = !rendered.replaced_places("").is_empty();
                let mut fields = rendered.texts.join(", ");
                if rendered.omitted > 0 {
                    if !fields.is_empty() {
                        fields.push_str(", ");
                    }
                    fields.push_str("and ");
                    fields.push_str(&rendered.omitted.to_string());
                    fields.push_str(" field(s) not named because the name holds a declared secret");
                }
                (
                    RECORD_INVALID_CODE,
                    format!(
                        "a record written as {id}@{version} does not validate against the schema document this run holds for it, at: {fields}"
                    ),
                    "make the program's record match the schema it declares, or correct the schema; the record was written as it was, and this warning does not change the exit status",
                )
            }
            Self::Unchecked { id, version } => {
                let (id, version) = (raw(id), raw(version));
                (
                    RECORD_UNCHECKED_CODE,
                    format!(
                        "records written as {id}@{version} are not checked: this writer cannot evaluate the schema document the run holds for that pair"
                    ),
                    "keep the type's schema within the keywords this writer evaluates to have its records checked; the records were written as they were, and this warning does not change the exit status",
                )
            }
        };
        let (problem, scrubbed) = scrub_keeping_markers(&problem, secrets);
        let mut members = Map::new();
        members.insert(
            String::from("event"),
            Value::String(String::from("warning")),
        );
        members.insert(String::from("code"), Value::String(String::from(code)));
        members.insert(String::from("problem"), Value::String(problem));
        members.insert(String::from("remedy"), Value::String(String::from(remedy)));
        let mut stamp = Map::new();
        stamp.insert(
            String::from("id"),
            Value::String(String::from(WarningMessage::SCHEMA_ID)),
        );
        stamp.insert(
            String::from("version"),
            Value::String(String::from(WarningMessage::SCHEMA_VERSION)),
        );
        members.insert(String::from("_schema"), Value::Object(stamp));
        let record =
            Record::from_map(members)?.with_verbatim_places(alloc::vec![String::from("/problem")]);
        Ok(if scrubbed || pointer_replaced || pair_replaced {
            record.with_redacted_places(alloc::vec![String::from("/problem")])
        } else {
            record
        })
    }
}
