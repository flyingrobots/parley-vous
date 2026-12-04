//! This module owns holding a redacted record to the schema it declares (spec §5.3, "Redaction and
//! the declared schema"), and the structured error that stands in for a record it withholds.
//!
//! Replacing a secret can leave a record invalid under its declared schema (an integer field now
//! holds `[redacted]`), and a program must not publish that, in either form. The rule, in full:
//!
//! 1. It applies to a **tool's record that the scrub changed**, and only when the writer **holds a
//!    schema document** for the record's pair ([`Check::document`]). A record the scrub did not
//!    change is written as before, whatever its schema; a pair with no document is exempt.
//! 2. Each copy a sink would receive is checked as scrubbed and as handed over. A failure the
//!    scrubbed copy has and the original did not is one redaction caused: [`Withheld::Conflict`].
//!    A record already invalid in the same way is not this rule's business.
//! 3. **"Cannot evaluate" is never a pass.** When the shared evaluator
//!    ([`evaluate_declared`](crate::schema::evaluate_declared)) says `Undecided` for any copy of a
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
use crate::schema::{Declared, evaluate_declared};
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
    /// them). Both copies are checked, and neither is written when either fails.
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
        at: Vec<String>,
        /// Where a secret was replaced.
        redacted: Vec<String>,
        /// Where in the error's own line a replacement was made before the line was built: a
        /// pointer that named the secret is scrubbed first, so the line's own scrub finds
        /// nothing, and the places are kept here for the `redaction` events (§5.3).
        replaced: Vec<String>,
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
        redacted: Vec<String>,
        /// Where in the error's own line a pointer was scrubbed before the line was built (see
        /// [`Withheld::Conflict`]).
        replaced: Vec<String>,
        /// What the evaluator could not decide: a fixed phrase, or a keyword of its own table
        /// with a scrubbed pointer. Never a value of the schema. It is for the caller's own
        /// diagnostics and is not on the error line.
        construct: String,
    },
}

impl Withheld {
    fn parts(&self) -> (&str, &str, &[String]) {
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

    /// Where in the error's line (`/problem`, `/detail/at/<i>`) a pointer was scrubbed before the
    /// line was built, so the line's own scrub did not find it. Attach them to the written line
    /// with [`Line::with_redacted_at`](crate::write::Line::with_redacted_at), so each is recorded
    /// in a `redaction` event (spec §5.3). Empty when no pointer named a secret.
    pub fn replaced_at(&self) -> &[String] {
        match self {
            Self::Conflict { replaced, .. } | Self::Unchecked { replaced, .. } => replaced,
        }
    }

    /// The pointers of the fields found invalid: empty for [`Withheld::Unchecked`], where no field
    /// was shown to be invalid.
    pub fn pointers(&self) -> &[String] {
        match self {
            Self::Conflict { at, .. } => at,
            Self::Unchecked { .. } => &[],
        }
    }

    /// The pointer of each value the scrub replaced in the withheld record.
    pub fn redacted(&self) -> &[String] {
        self.parts().2
    }

    /// The error's `problem`. The event and the schema pair are the tool's own text and are
    /// scrubbed once, as the line is written. The pointers are in `detail`, where they are written
    /// as they are (already scrubbed): none is embedded in prose, which the line would scrub a
    /// second time.
    fn problem(&self) -> String {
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
    pub fn to_record(&self) -> Result<Record, Refusal> {
        let (id, version, redacted) = self.parts();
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
        if let Self::Conflict { at, .. } = self {
            detail.insert(String::from("at"), strings(at));
        }
        detail.insert(String::from("redacted"), strings(redacted));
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
        // The pointers are written as they are: each was made by `ScrubbedPointer`.
        let mut places: Vec<String> = Vec::new();
        if let Self::Conflict { at, .. } = self {
            places.extend((0..at.len()).map(|i| format!("/detail/at/{i}")));
        }
        places.extend((0..redacted.len()).map(|i| format!("/detail/redacted/{i}")));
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

/// Where in the error's `detail.redacted` a pointer holds a replacement: those whose scrub
/// replaced a name, by the pointer's own flag and not by the look of its text.
fn replaced_in_redacted(redacted: &[ScrubbedPointer]) -> Vec<String> {
    redacted
        .iter()
        .enumerate()
        .filter(|(_, pointer)| pointer.replaced)
        .map(|(index, _)| format!("/detail/redacted/{index}"))
        .collect()
}

/// A JSON Pointer the writer scrubbed, and whether it replaced anything. It is the one type for a
/// pointer that goes into an error the writer builds: it is made by [`ScrubbedPointer::new`] (or
/// from a pointer the scrub of the record itself found), so its text has been checked against
/// every secret as a whole, and the record that carries it marks its place as written as it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ScrubbedPointer {
    /// The pointer as it is written.
    pub(crate) text: String,
    /// A replacement happened: a name was replaced, or the whole pointer was withheld. Never
    /// inferred from the marker's spelling: a member literally named `[redacted]` was not
    /// replaced.
    pub(crate) replaced: bool,
}

impl ScrubbedPointer {
    /// A pointer the scrub of the record itself found: its names were scrubbed as they were
    /// found, and a replaced name is what makes it `replaced`.
    pub(crate) fn from_found(found: &Pointer) -> Self {
        Self {
            text: String::from(found.text()),
            replaced: found.is_renamed(),
        }
    }

    /// `raw`, a pointer whose names may be the record's (already scrubbed) or the schema's (raw),
    /// scrubbed: (1) each decoded token has its secrets replaced, a marker already in a token being
    /// the writer's own and left alone; (2) then the whole assembled text is checked against every
    /// secret, since one can span a `/` and a key (`/note`), and if one still occurs outside a
    /// marker the whole pointer becomes the placeholder `/[redacted]`; (3) `replaced` is true only
    /// when a replacement was made.
    pub(crate) fn new(raw: &str, secrets: &SecretSet) -> Self {
        if raw.is_empty() {
            return Self {
                text: String::new(),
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
        if occurs_outside_markers(secrets, &text) {
            return Self {
                text: format!("/{REDACTED}"),
                replaced: true,
            };
        }
        Self { text, replaced }
    }
}

/// `name` with its secrets replaced, leaving a marker that is already in it alone (the writer's
/// own text), and whether anything was replaced.
fn scrub_keeping_markers(name: &str, secrets: &SecretSet) -> (String, bool) {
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
fn occurs_outside_markers(secrets: &SecretSet, text: &str) -> bool {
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
            format!("{} {rest}", ScrubbedPointer::new(pointer, secrets).text)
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
                stream.0.remove(*name);
                let renamed = secrets.replace(name);
                stream.1.remove(renamed.as_deref().unwrap_or(name));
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
    check: &Check<'_>,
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
        match evaluate_declared(document, &after) {
            Declared::Valid => {}
            Declared::Undecided { gaps } => {
                return Err(Box::new(Withheld::Unchecked {
                    event: String::from(event),
                    id,
                    version,
                    redacted: redacted.iter().map(|p| p.text.clone()).collect(),
                    replaced: replaced_in_redacted(redacted),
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
                    match evaluate_declared(document, &envelope(before, head)) {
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
    let mut at: Vec<String> = Vec::new();
    let mut at_seen: BTreeSet<String> = BTreeSet::new();
    let mut replaced: Vec<String> = Vec::new();
    for pointer in raw {
        let scrubbed = ScrubbedPointer::new(&pointer, secrets);
        if at_seen.insert(scrubbed.text.clone()) {
            if scrubbed.replaced {
                replaced.push(format!("/detail/at/{}", at.len()));
            }
            at.push(scrubbed.text);
        }
    }
    replaced.extend(replaced_in_redacted(redacted));
    Err(Box::new(Withheld::Conflict {
        event: String::from(event),
        id,
        version,
        at,
        redacted: redacted.iter().map(|p| p.text.clone()).collect(),
        replaced,
    }))
}
