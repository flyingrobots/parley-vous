//! This module owns holding a redacted record to the schema it declares (spec §5.3, "Redaction and
//! the declared schema"), and the structured error that stands in for a record it withholds.
//!
//! Replacing a secret can leave a record invalid under its declared schema (an integer field now
//! holds `[redacted]`), and a program must not publish that, in either form. The rule, in full:
//!
//! 1. It applies to a **tool's record that the scrub changed**, and only when the writer **holds a
//!    schema document** for the record's pair ([`Check::document`]). A record the scrub did not
//!    change is written as before, whatever its schema; a pair with no document is exempt. A
//!    writer-built record is exempt too, except where the scrub changed one of its receipt-only
//!    members ([`Check::receipt_only`]), which are always a tool's text: it is then judged against
//!    its builder's members as scrubbed and its receipt members as handed over, so only those
//!    replacements can withhold it, as [`Withheld::Conflict`] when one made a copy invalid, or as
//!    [`Withheld::Unchecked`] (rule 3) when a copy cannot be evaluated, whether or not the
//!    replacement introduced a violation.
//! 2. Each copy a sink would receive is checked as scrubbed and as handed over. A failure the
//!    scrubbed copy has and the original did not is one redaction caused: [`Withheld::Conflict`].
//!    A record already invalid in the same way is not this rule's business.
//! 3. **"Cannot evaluate" is never a pass.** When the shared evaluator
//!    ([`crate::schema::evaluate_declared`]) says `Undecided` for any copy of a
//!    changed record, the record is withheld as [`Withheld::Unchecked`], whether or not it would
//!    have been valid: the writer cannot show it is, and the spec says a program that holds the
//!    document and cannot evaluate it is not exempt. It never rests on the verdict about the
//!    original, which only ever *removes* a conflict, never an unchecked.
//! 4. A withheld record takes no `seq` and nothing of it is written anywhere; the structured error
//!    ([`Withheld::to_record`]) names the schema pair and each field by JSON Pointer and carries no
//!    value, no validator wording and no part of the schema. The run closes with status
//!    [`WITHHELD_STATUS`].
//!
//! A pointer can name a member the scrub renamed, or a member a schema requires and the record
//! lacks, and either name can be the secret, so every pointer is scrubbed token by token before it
//! goes into a [`Withheld`].

use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use serde_json::{Map, Value};

use crate::messages::Error as ErrorMessage;
use crate::schema::{Declared, evaluate_with_provenance};
use crate::write::line::LineWriter;
use crate::write::record::Record;
use crate::write::refusal::Refusal;
use crate::write::scrub::Pointer;
use crate::write::secrets::{REDACTED, SecretSet};

/// The code of the error that stands in for a record redaction made invalid (spec §5.3).
pub const REDACTION_CONFLICT_CODE: &str = "redaction.schema_conflict";

/// The code of the error that stands in for a changed record whose schema document the writer
/// holds and cannot evaluate (spec §5.3). It means "not checked", never "invalid".
pub const REDACTION_UNCHECKED_CODE: &str = "redaction.schema_unchecked";

/// The exit status of a run that withheld a record: output the program could not write (§3.4).
pub const WITHHELD_STATUS: u8 = 4;

/// What to hold a tool's record to: the schema document the writer holds for the record's pair,
/// if it holds one, and which top-level members only the receipt's copy carries.
#[derive(Debug, Clone, Copy)]
pub struct Check<'a> {
    /// The document for the record's `(id, version)`; `None` exempts the record (§5.3).
    pub document: Option<&'a Value>,
    /// Top-level members only the receipt's copy carries (the stream copy is the record without
    /// them). Both copies are checked, and neither is written when either fails. These members are
    /// always scrubbed as a tool's text, even in a writer-built record ([`Scrub::Writer`](crate::write::Scrub::Writer)), and a
    /// writer-built record whose receipt member the scrub changed is checked too (rule 1).
    pub receipt_only: &'a [&'a str],
}

impl Check<'_> {
    /// No schema document: nothing to check.
    pub const NONE: Check<'static> = Check {
        document: None,
        receipt_only: &[],
    };
}

/// Why a record was withheld in place of being written (spec §5.3).
///
/// Its `Display` and `Debug` print no string of the tool's: the event, the schema pair and the
/// pointers are the tool's text, and a declared secret can be in any of them. The code is the
/// error's, and the fields are for the caller who holds the value.
///
/// **The contract for the pointers.** They are [`ScrubbedPointer`]s, which only the writer that
/// holds the secrets can make, so no code outside the core can put a pointer into a `Withheld`
/// and have it written as it is. And the writer that *renders* the error ([`Withheld::to_record`])
/// checks every pointer again against its own secrets, so a `Withheld` moved between writers
/// writes nothing the receiving writer would not scrub: a pointer that carries one of its
/// secrets is left out and counted (`detail.withheld_pointers`), never written.
#[derive(Clone, PartialEq, Eq)]
pub enum Withheld {
    /// Redaction made the record invalid under its declared schema.
    Conflict {
        /// The record's `event`: the tool's own name for it, never a declared secret.
        event: String,
        /// `_schema.id`.
        id: String,
        /// `_schema.version`.
        version: String,
        /// Where the redacted record is invalid, each scrubbed, each once.
        at: Vec<ScrubbedPointer>,
        /// Where a secret was replaced.
        redacted: Vec<ScrubbedPointer>,
    },
    /// The writer holds the schema document and cannot evaluate it.
    Unchecked {
        /// The record's `event`: the tool's own name for it, never a declared secret.
        event: String,
        /// `_schema.id`.
        id: String,
        /// `_schema.version`.
        version: String,
        /// Where a secret was replaced.
        redacted: Vec<ScrubbedPointer>,
        /// What the evaluator could not decide: a fixed phrase, or a keyword of its own table
        /// with a scrubbed pointer. Never a value of the schema. It is for the caller's own
        /// diagnostics and is not on the error line.
        construct: String,
    },
}

impl Withheld {
    fn parts(&self) -> (&str, &str, &[ScrubbedPointer]) {
        match self {
            Self::Conflict {
                id,
                version,
                redacted,
                ..
            }
            | Self::Unchecked {
                id,
                version,
                redacted,
                ..
            } => (id, version, redacted),
        }
    }

    /// The code of the error this stands in for.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Conflict { .. } => REDACTION_CONFLICT_CODE,
            Self::Unchecked { .. } => REDACTION_UNCHECKED_CODE,
        }
    }

    /// Where in the error's line (`/detail/at/<i>`, `/detail/redacted/<i>`) a pointer was
    /// scrubbed before the line was built, so the line's own scrub did not find it, as `writer`
    /// renders them. Attach them to the written line with
    /// [`Line::with_redacted_at`](crate::write::Line::with_redacted_at), so each is recorded in a
    /// `redaction` event (spec §5.3). Empty when no pointer named a secret.
    pub fn replaced_at(&self, writer: &LineWriter) -> Vec<String> {
        let (at, redacted) = self.rendered(writer.secrets());
        let mut places = at.replaced_places("/detail/at/");
        places.extend(redacted.replaced_places("/detail/redacted/"));
        places
    }

    /// The pointers of the fields found invalid: empty for [`Withheld::Unchecked`], where no field
    /// was shown to be invalid. A pointer that could not be written is not among them.
    pub fn pointers(&self) -> Vec<&str> {
        match self {
            Self::Conflict { at, .. } => at.iter().filter_map(ScrubbedPointer::text).collect(),
            Self::Unchecked { .. } => Vec::new(),
        }
    }

    /// The pointer of each value the scrub replaced in the withheld record. A pointer that could
    /// not be written is not among them.
    pub fn redacted(&self) -> Vec<&str> {
        self.parts()
            .2
            .iter()
            .filter_map(ScrubbedPointer::text)
            .collect()
    }

    /// Both pointer lists as `secrets`' writer would write them.
    pub(crate) fn rendered(&self, secrets: &SecretSet) -> (Rendered, Rendered) {
        let at = match self {
            Self::Conflict { at, .. } => Rendered::of(at, secrets),
            Self::Unchecked { .. } => Rendered::of(&[], secrets),
        };
        (at, Rendered::of(self.parts().2, secrets))
    }

    /// The error's `problem`. The event and the schema pair are the tool's own text and are
    /// scrubbed once, as the line is written. The pointers are in `detail`, where they are written
    /// as they are (already scrubbed): none is embedded in prose, which the line would scrub a
    /// second time.
    pub(crate) fn problem(&self) -> String {
        let (id, version, _) = self.parts();
        let (Self::Conflict { event, .. } | Self::Unchecked { event, .. }) = self;
        match self {
            Self::Conflict { .. } => format!(
                "the {event} record was not published: replacing a declared secret left it invalid under {id}@{version}"
            ),
            Self::Unchecked { .. } => format!(
                "the {event} record was not published because it could not be checked: a declared secret was replaced, and this writer cannot evaluate the schema document it holds for {id}@{version}, so the redacted record was not validated against it"
            ),
        }
    }

    /// The structured error that stands in for the record (spec §6): code, problem, remedy, and a
    /// `detail` of the schema's `id` and `version`, `at` (a conflict only) and `redacted`. It
    /// carries no value, no validator wording and no part of the schema. The caller writes it with
    /// [`Scrub::Writer`](crate::write::Scrub), to the error stream and the receipt, and the run
    /// closes with [`WITHHELD_STATUS`].
    ///
    /// # Errors
    ///
    /// A [`Refusal`] only if the error could not be built, which it always can.
    pub fn to_record(&self, writer: &LineWriter) -> Result<Record, Refusal> {
        let (id, version, _) = self.parts();
        let (at, redacted) = self.rendered(writer.secrets());
        let remedy = match self {
            Self::Conflict { .. } => {
                "keep a declared secret out of any field whose schema the replacement marker cannot satisfy: leave the field out, or declare it as an unconstrained string; the run will close with status 4"
            }
            Self::Unchecked { .. } => {
                "keep the type's declared schema within the keywords this writer evaluates, or keep declared secrets out of records of this type; the record was not shown to be invalid, and the value was replaced, not exposed; the run will close with status 4"
            }
        };
        let strings = |items: &[String]| {
            Value::Array(items.iter().map(|s| Value::String(s.clone())).collect())
        };
        let mut schema = Map::new();
        schema.insert(String::from("id"), Value::String(String::from(id)));
        schema.insert(
            String::from("version"),
            Value::String(String::from(version)),
        );
        let mut detail = Map::new();
        detail.insert(String::from("schema"), Value::Object(schema));
        if matches!(self, Self::Conflict { .. }) {
            detail.insert(String::from("at"), strings(&at.texts));
        }
        detail.insert(String::from("redacted"), strings(&redacted.texts));
        // A pointer that carries a secret and could not be written even as the placeholder is
        // counted, not written.
        if at.omitted + redacted.omitted > 0 {
            detail.insert(
                String::from("withheld_pointers"),
                Value::from(at.omitted + redacted.omitted),
            );
        }
        let mut members = Map::new();
        members.insert(
            String::from("code"),
            Value::String(String::from(self.code())),
        );
        members.insert(String::from("problem"), Value::String(self.problem()));
        members.insert(String::from("remedy"), Value::String(String::from(remedy)));
        members.insert(String::from("detail"), Value::Object(detail));
        members.insert(String::from("event"), Value::String(String::from("error")));
        let mut stamp = Map::new();
        stamp.insert(
            String::from("id"),
            Value::String(String::from(ErrorMessage::SCHEMA_ID)),
        );
        stamp.insert(
            String::from("version"),
            Value::String(String::from(ErrorMessage::SCHEMA_VERSION)),
        );
        members.insert(String::from("_schema"), Value::Object(stamp));
        // The pointers are written as they are: each is a `ScrubbedPointer` this writer has just
        // checked against its own secrets.
        let mut places: Vec<String> = Vec::new();
        if matches!(self, Self::Conflict { .. }) {
            places.extend(at.places("/detail/at/"));
        }
        places.extend(redacted.places("/detail/redacted/"));
        Ok(Record::from_map(members)?.with_verbatim_places(places))
    }
}

impl fmt::Display for Withheld {
    /// What happened and the code it is reported as: no string of the record's or its schema's.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a record was withheld; reported as {}", self.code())
    }
}

impl fmt::Debug for Withheld {
    /// The kind only: the fields hold the tool's strings.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Conflict { .. } => f.debug_struct("Conflict").finish_non_exhaustive(),
            Self::Unchecked { .. } => f.debug_struct("Unchecked").finish_non_exhaustive(),
        }
    }
}

impl Withheld {
    /// A copy with the record's event and schema pair passed through `scrub`: the copy that leaves
    /// a run holds no declared secret in its identity. (The pointers are scrubbed already.)
    #[must_use]
    pub fn with_identity_scrubbed(&self, scrub: &dyn Fn(&str) -> String) -> Self {
        let mut copy = self.clone();
        let (Self::Conflict {
            event, id, version, ..
        }
        | Self::Unchecked {
            event, id, version, ..
        }) = &mut copy;
        *event = scrub(event);
        *id = scrub(id);
        *version = scrub(version);
        copy
    }
}

/// A JSON Pointer the writer scrubbed, and whether it replaced anything. It is the one type for a
/// pointer that goes into an error the writer builds.
///
/// **The contract.** Only the writer that holds the secrets can make one (the constructors are the
/// core's, and need its [`SecretSet`]), so a pointer outside the core cannot be marked as written
/// as it is. A pointer is made in three steps: (1) each decoded token has its secrets replaced, a
/// marker already in a token being the writer's own; (2) the whole assembled text is checked
/// against every secret, since one can span a `/` and a key (`/note`), and a pointer that still
/// carries one becomes the placeholder `/[redacted]`; (3) that placeholder is checked the same
/// way, and if it too carries a secret the pointer is **omitted**: it has no text, it is counted
/// where it is rendered, and nothing of it is published. `replaced` is true only when a
/// replacement was made, never inferred from the marker's spelling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScrubbedPointer {
    /// The pointer as it is written; `None` when it could not be written at all.
    text: Option<String>,
    replaced: bool,
}

impl ScrubbedPointer {
    /// The pointer as it is written, or `None` for one that was omitted.
    pub fn text(&self) -> Option<&str> {
        self.text.as_deref()
    }

    /// Whether the scrub replaced anything on the way to this pointer.
    pub fn replaced(&self) -> bool {
        self.replaced
    }

    /// A pointer the scrub of the record itself found: its names were scrubbed as they were
    /// found, and a replaced name is what makes it `replaced`.
    pub(crate) fn from_found(found: &Pointer, secrets: &SecretSet) -> Self {
        Self::finish(String::from(found.text()), found.is_renamed(), secrets)
    }

    /// `raw`, a pointer whose names may be the record's (already scrubbed) or the schema's (raw),
    /// scrubbed as the type's contract says.
    pub(crate) fn new(raw: &str, secrets: &SecretSet) -> Self {
        if raw.is_empty() {
            return Self {
                text: Some(String::new()),
                replaced: false,
            };
        }
        let mut text = String::new();
        let mut replaced = false;
        for token in raw.split('/').skip(1) {
            let name = token.replace("~1", "/").replace("~0", "~");
            let (name, changed) = scrub_keeping_markers(&name, secrets);
            replaced |= changed;
            text.push('/');
            text.push_str(&name.replace('~', "~0").replace('/', "~1"));
        }
        Self::finish(text, replaced, secrets)
    }

    /// Steps 2 and 3 of the contract, for a pointer whose names are scrubbed.
    fn finish(text: String, replaced: bool, secrets: &SecretSet) -> Self {
        if !occurs_outside_markers(secrets, &text) {
            return Self {
                text: Some(text),
                replaced,
            };
        }
        let placeholder = format!("/{REDACTED}");
        if occurs_outside_markers(secrets, &placeholder) {
            return Self {
                text: None,
                replaced: true,
            };
        }
        Self {
            text: Some(placeholder),
            replaced: true,
        }
    }

    /// A pointer for a test, as it would be after the contract: written, and `replaced` as told.
    #[cfg(test)]
    pub(crate) fn for_test(text: &str, replaced: bool) -> Self {
        Self {
            text: Some(String::from(text)),
            replaced,
        }
    }
}

/// A list of pointers as one writer writes them: each checked against that writer's own secrets,
/// those that carry one left out and counted.
pub(crate) struct Rendered {
    /// The pointers written, in order.
    pub(crate) texts: Vec<String>,
    /// Whether each of those had a replacement made.
    replaced: Vec<bool>,
    /// How many were left out.
    pub(crate) omitted: usize,
}

impl Rendered {
    /// `list` as the writer holding `secrets` writes it.
    pub(crate) fn of(list: &[ScrubbedPointer], secrets: &SecretSet) -> Self {
        let mut out = Self {
            texts: Vec::new(),
            replaced: Vec::new(),
            omitted: 0,
        };
        for pointer in list {
            match pointer.text() {
                Some(text) if !occurs_outside_markers(secrets, text) => {
                    out.texts.push(String::from(text));
                    out.replaced.push(pointer.replaced());
                }
                _ => out.omitted += 1,
            }
        }
        out
    }

    /// `<prefix><i>` for each pointer written: the places the writer marks as written as they are.
    pub(crate) fn places(&self, prefix: &str) -> Vec<String> {
        (0..self.texts.len())
            .map(|i| format!("{prefix}{i}"))
            .collect()
    }

    /// `<prefix><i>` for each pointer written that had a replacement made.
    pub(crate) fn replaced_places(&self, prefix: &str) -> Vec<String> {
        self.replaced
            .iter()
            .enumerate()
            .filter(|(_, replaced)| **replaced)
            .map(|(i, _)| format!("{prefix}{i}"))
            .collect()
    }
}

/// `name` with its secrets replaced, leaving a marker that is already in it alone (the writer's
/// own text), and whether anything was replaced.
pub(crate) fn scrub_keeping_markers(name: &str, secrets: &SecretSet) -> (String, bool) {
    let mut out = String::new();
    let mut changed = false;
    let mut rest = name;
    while !rest.is_empty() {
        let (piece, marker, after) = match rest.find(REDACTED) {
            Some(at) => (
                rest.get(..at).unwrap_or(""),
                REDACTED,
                rest.get(at + REDACTED.len()..).unwrap_or(""),
            ),
            None => (rest, "", ""),
        };
        match secrets.replace(piece) {
            Some(replaced) => {
                changed = true;
                out.push_str(&replaced);
            }
            None => out.push_str(piece),
        }
        out.push_str(marker);
        rest = after;
    }
    (out, changed)
}

/// Whether a declared secret occurs in `text` other than wholly inside a marker `[redacted]`.
pub(crate) fn occurs_outside_markers(secrets: &SecretSet, text: &str) -> bool {
    let markers: Vec<(usize, usize)> = text
        .match_indices(REDACTED)
        .map(|(at, found)| (at, at + found.len()))
        .collect();
    secrets.spans(text).into_iter().any(|(start, end)| {
        !markers
            .iter()
            .any(|(m_start, m_end)| *m_start <= start && end <= *m_end)
    })
}

/// What the evaluator could not decide, with the pointer it begins with scrubbed: a gap is a fixed
/// phrase, or `<pointer> <keyword of the evaluator's own table>`.
fn scrub_gap(gap: &str, secrets: &SecretSet) -> String {
    match gap.split_once(' ') {
        Some((pointer, rest)) if pointer.is_empty() || pointer.starts_with('/') => {
            format!(
                "{} {rest}",
                ScrubbedPointer::new(pointer, secrets).text().unwrap_or("")
            )
        }
        _ => String::from(gap),
    }
}

/// The copies a sink would receive of one line, each as `(as handed over, as scrubbed)`.
fn copies(
    original: &Map<String, Value>,
    scrubbed: &Map<String, Value>,
    receipt_only: &[&str],
    secrets: &SecretSet,
) -> Vec<(Map<String, Value>, Map<String, Value>)> {
    let mut all = Vec::new();
    if !receipt_only.is_empty() {
        let mut stream = (original.clone(), scrubbed.clone());
        // A member is receipt-only by the name the tool gave it, and only if the record has it:
        // its scrubbed spelling is then the one member it became (two members cannot scrub to one
        // name: the scrub refuses that). A name the record lacks removes nothing, whatever it
        // would scrub to, which may be the name of another member.
        for name in receipt_only {
            if original.contains_key(*name) {
                stream.0.shift_remove(*name);
                let renamed = secrets.replace(name);
                stream.1.shift_remove(renamed.as_deref().unwrap_or(name));
            }
        }
        all.push(stream);
    }
    all.push((original.clone(), scrubbed.clone()));
    all
}

fn envelope(body: Map<String, Value>, head: &Map<String, Value>) -> Value {
    let mut line = head.clone();
    line.extend(body);
    Value::Object(line)
}

/// Holds a changed tool's record to its declared schema: `Ok` when it may be written, otherwise
/// why it is withheld. `head` is the envelope the line would carry (`event`, `t`, `seq`, `run`,
/// `_schema`), so each copy is checked as a whole line, as a reader would.
pub(crate) fn judge(
    secrets: &SecretSet,
    (check, inexact): (&Check<'_>, &[String]),
    original: &Map<String, Value>,
    scrubbed: &Map<String, Value>,
    head: &Map<String, Value>,
    redacted: &[ScrubbedPointer],
    pair: (&str, &str),
) -> Result<(), Box<Withheld>> {
    let event = head
        .get("event")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let Some(document) = check.document else {
        return Ok(());
    };
    if redacted.is_empty() {
        return Ok(());
    }
    let (id, version) = (String::from(pair.0), String::from(pair.1));
    let mut raw: Vec<String> = Vec::new();
    let mut raw_seen: BTreeSet<String> = BTreeSet::new();
    for (before, after) in copies(original, scrubbed, check.receipt_only, secrets) {
        let after = envelope(after, head);
        match evaluate_with_provenance(document, &after, inexact) {
            Declared::Valid => {}
            Declared::Undecided { gaps } => {
                return Err(Box::new(Withheld::Unchecked {
                    event: String::from(event),
                    id,
                    version,
                    redacted: redacted.to_vec(),
                    construct: gaps
                        .first()
                        .map_or_else(String::new, |gap| scrub_gap(gap, secrets)),
                }));
            }
            Declared::Invalid {
                errors,
                pointers,
                locations,
            } => {
                // A failure is the same failure when it is in the same place of the record, in
                // the same place of the schema, in the same words: two keywords that say the
                // same thing at one pointer are two failures.
                let was: BTreeSet<(String, String, String)> =
                    match evaluate_with_provenance(document, &envelope(before, head), inexact) {
                        Declared::Invalid {
                            errors,
                            pointers,
                            locations,
                        } => errors
                            .into_iter()
                            .zip(pointers)
                            .zip(locations)
                            .map(|((e, p), l)| (p, l, e))
                            .collect(),
                        _ => BTreeSet::new(),
                    };
                for ((sentence, pointer), location) in
                    errors.into_iter().zip(pointers).zip(locations)
                {
                    let known = was.contains(&(pointer.clone(), location, sentence));
                    if !known && raw_seen.insert(pointer.clone()) {
                        raw.push(pointer);
                    }
                }
            }
        }
    }
    if raw.is_empty() {
        return Ok(());
    }
    let mut at: Vec<ScrubbedPointer> = Vec::new();
    for pointer in raw {
        let scrubbed = ScrubbedPointer::new(&pointer, secrets);
        if !at.contains(&scrubbed) {
            at.push(scrubbed);
        }
    }
    Err(Box::new(Withheld::Conflict {
        event: String::from(event),
        id,
        version,
        at,
        redacted: redacted.to_vec(),
    }))
}
