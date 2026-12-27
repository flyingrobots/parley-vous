//! This module owns the history stream's transform (spec §8, informative): a projection of the
//! stream's copy of a run, configured in code, and the rules the writer enforces around it.
//!
//! A run's copy on the shared stream may be narrowed: a path, a hostname or a repository name that
//! is fine in a local receipt can be wrong on a timeline other people and tools read. A
//! [`HistoryTransform`] is handed each record the receipt takes and returns the record to put on
//! the stream, or nothing to withhold the line. The receipt is never projected. The writer holds
//! the transform to five rules, each fail closed:
//!
//! 1. **It sees what the receipt holds.** The transform is handed the receipt line, read again
//!    from its text, so it sees the record after §5.3 replaced every declared secret, never the
//!    raw one. Every number is handed over as the receipt's text states it, exactly: an integer
//!    beyond 2^53-1 is that integer, never a double's rounding of it. A line holding a number the
//!    writer cannot hold exactly is never handed over (`history.number_unrepresentable`): no
//!    public call writes one, so this is a second guard.
//! 2. **The envelope is the receipt line's.** `event`, `t`, `seq`, `run` and `_schema` are taken
//!    from the receipt line before the transform runs and put back on whatever it returns, so the
//!    two copies of one event agree on all five (§1.3), and a transform that changes the record it
//!    was handed cannot change them.
//! 3. **No declared secret.** What the transform returned is written as the line would be, and
//!    every occurrence of a declared value in that text, in any spelling the secret set holds, and
//!    every number equal in value to a declared number, must lie wholly inside a leaf or a member
//!    name the transform left as the receipt line had it at the same place. Anything else is
//!    withheld (`history.transform_unredacted`): a place that held a declared value may hold only
//!    that value, and no occurrence elsewhere covers a new one. The receipt's own field names and
//!    scalars equal to a secret (flyingrobots/parley#164) are the line's, not something a
//!    transform restored. An array element equal to an element of the receipt line's array at the
//!    same place, matched in order and each at most once, is the line's own whole
//!    (flyingrobots/parley-vous#205), so dropping an earlier element does not make a later one
//!    look added; an element that matches none is compared with the receipt's element at its
//!    own index.
//! 4. **Re-validated against its exact pair** (§4.5). A `parley-vous.*` pair against the schema
//!    the core ships for it, never a tool's; a tool's own pair against the document the run holds
//!    for it ([`Run::hold_schema`](crate::write::Run::hold_schema)). A body that breaks it, or
//!    that the writer could not write (a number it cannot hold, a line that breaks §1.5), is
//!    withheld (`history.transform_invalid`); a pair with no document, or one the writer cannot
//!    evaluate, is withheld too (`history.transform_uncheckable`): an unchecked projection is
//!    never passed off as a checked one.
//! 5. **Withholding is a warning, never a failure.** A transform that fails
//!    ([`TransformFailed`]), or returns a record the writer cannot even write (nested past
//!    [`MAX_DEPTH`]), withholds the line (`history.transform_failed`). Every withheld line is one
//!    warning naming its `seq`, on stderr and in the receipt, and none changes the exit status.
//!    Returning nothing withholds a line with no warning: that is the configured way to narrow.
//!
//! A transform that returns the receipt line's record unchanged appends the receipt line's own
//! bytes, so an identity transform's copy is the receipt's, after the opening line.
//!
//! Writer-generated warnings name the configured transform, the `seq`, and for an uncheckable
//! line the schema pair. Explicit callback refusals instead supply their own diagnostic. The
//! writer scrubs its prose on publication and records the affected fields (spec §5.3).
//!
//! A panic inside a transform is not caught here: the core is `no_std`, and an adapter that runs a
//! transform in another language reports its exception as [`TransformFailed`].

use alloc::borrow::ToOwned as _;
use alloc::boxed::Box;
use alloc::collections::{BTreeMap, VecDeque};
use alloc::string::String;
use alloc::string::ToString as _;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use crate::digest::{sha256, sha256_hex};
use crate::messages::{TransformLosses, TransformLossesKnown};
use crate::read::Validator;
use crate::schema::{Declared, evaluate_declared};
use crate::write::check::check_line;
use crate::write::number::unrepresentable_in;
use crate::write::record::{dismantle_value, value_nests_beyond};
use crate::write::refusal::Refusal;
use crate::write::render::{MAX_DEPTH, render_value};
use crate::write::secrets::SecretSet;

/// The code of the warning for a line withheld because the transform failed on it, or returned a
/// record the writer cannot write at all.
pub const TRANSFORM_FAILED_CODE: &str = "history.transform_failed";
/// The code of the warning for a line withheld because what the transform returned is not a
/// record, holds what the writer cannot write exactly, or no longer validates against the schema
/// for its exact pair.
pub const TRANSFORM_INVALID_CODE: &str = "history.transform_invalid";
/// The code of the warning for a line withheld because the writer holds no schema document for its
/// exact pair, or cannot evaluate the one it holds.
pub const TRANSFORM_UNCHECKABLE_CODE: &str = "history.transform_uncheckable";
/// The code of the warning for a line withheld because what the transform returned would carry a
/// declared secret value the receipt line did not carry at that place.
pub const TRANSFORM_UNREDACTED_CODE: &str = "history.transform_unredacted";
/// The code of the warning for a line never handed to the transform: it holds a number the writer
/// cannot hold exactly.
pub const NUMBER_UNREPRESENTABLE_CODE: &str = "history.number_unrepresentable";

/// The members of the envelope, which are the receipt line's on every copy (§1.3).
pub(super) const ENVELOPE: [&str; 6] = ["event", "t", "seq", "run", "_schema", "producer"];

/// How many of the numbers a `history.number_unrepresentable` warning names, and how many
/// characters of each.
const NUMBERS_SHOWN: usize = 3;
const NUMBER_CHARS: usize = 40;

/// What a transform is called on the stream: its name and the SHA-256 of its source text. The
/// opening line of a projected copy carries both (`parley-vous.history.transform`), so a reader can
/// tell two projections apart and which one wrote a copy.
///
/// The digest is of the source text as the transform's runtime renders it, which an adapter
/// supplies: it is not a build identity. Two transforms with one source and different closed-over
/// values have one digest, so name the configuration when that matters.
#[derive(Debug, Clone, PartialEq)]
pub struct TransformIdentity {
    name: String,
    sha256: String,
    losses: TransformLosses,
}

impl TransformIdentity {
    /// The identity of a transform named `name` whose source text is `source`. The name is
    /// trimmed of white space, and an empty one is `anonymous`; the digest is SHA-256, hex, of the
    /// source's UTF-8 bytes. `losses` defaults to `unknown` (contracts Table 6).
    pub fn new(name: &str, source: &str) -> Self {
        let name = name.trim();
        Self {
            name: String::from(if name.is_empty() { "anonymous" } else { name }),
            sha256: sha256_hex(source.as_bytes()),
            losses: TransformLosses {
                known: TransformLossesKnown::Unknown,
                entries: None,
                extra: Map::new(),
            },
        }
    }

    /// Sets the transform's declared loss contract (`losses` on `parley-vous.history.transform`).
    #[must_use]
    pub fn with_losses(mut self, losses: TransformLosses) -> Self {
        self.losses = losses;
        self
    }

    /// What the transform is called.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The SHA-256, hex, of its source text.
    pub fn sha256(&self) -> &str {
        &self.sha256
    }

    /// What the transform's contract says it can lose from the lines it projects.
    pub fn losses(&self) -> &TransformLosses {
        &self.losses
    }
}

/// The original callback failure: its contents never reach a sink.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransformFailed;

/// The outcome of a failed or explicitly refused projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectionError {
    /// A callback failed without supplying a diagnostic.
    Failed,
    /// The callback returned a nonfinite numeric value the host cannot carry in JSON.
    NonfiniteNumber,
    /// The callback returned an integer larger than the exact JSON writer can read back.
    OversizedInteger,
    /// A structured refusal the writer checks before reporting.
    Refused(HistoryRefusal),
}

impl From<TransformFailed> for ProjectionError {
    fn from(_: TransformFailed) -> Self {
        Self::Failed
    }
}

/// A tool-supplied diagnostic for a withheld stream line.
#[derive(Clone, PartialEq, Eq)]
pub struct HistoryRefusal {
    code: String,
    problem: String,
    remedy: Option<String>,
}

impl HistoryRefusal {
    /// The callback's diagnostic code.
    pub fn code(&self) -> &str {
        &self.code
    }
    /// The explanation, scrubbed before the writer publishes it or returns it to the host.
    pub fn problem(&self) -> &str {
        &self.problem
    }
    /// Optional remediation text.
    pub fn remedy(&self) -> Option<&str> {
        self.remedy.as_deref()
    }
}

impl core::fmt::Debug for HistoryRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("HistoryRefusal").finish_non_exhaustive()
    }
}

impl ProjectionError {
    /// Builds a refusal with the caller's code and explanation. Invalid codes and empty
    /// explanations become ordinary callback failures. The projection also checks the code
    /// against the active run's declared secrets before any diagnostic can leave the process.
    pub fn refuse(code: &str, problem: &str, remedy: Option<&str>) -> Self {
        if !crate::format::code(code) || problem.is_empty() {
            return Self::Failed;
        }
        Self::Refused(HistoryRefusal {
            code: code.into(),
            problem: problem.into(),
            remedy: remedy.map(String::from),
        })
    }

    /// Reads the refusal fields supplied by a dynamically typed callback. Only strings
    /// can be a code or a problem, and a non-string optional remedy is dropped.
    pub fn from_refusal(fields: &Value) -> Self {
        match (
            fields.get("code").and_then(Value::as_str),
            fields.get("problem").and_then(Value::as_str),
        ) {
            (Some(code), Some(problem)) => {
                Self::refuse(code, problem, fields.get("remedy").and_then(Value::as_str))
            }
            _ => Self::Failed,
        }
    }
}

/// A projection of one record for the stream's copy of a run (spec §8): configured in code with
/// [`Run::project_history`](crate::write::Run::project_history), never by the environment.
///
/// It is handed the record the receipt holds, as one JSON object, and returns the record to put
/// on the stream (`Ok(Some(..))`), nothing to withhold the line (`Ok(None)`), or
/// [`TransformFailed`]. Whatever it returns, the envelope is the receipt line's, and the rules of
/// this module's documentation hold. A closure `FnMut(Value) -> Result<Option<Value>,
/// TransformFailed>` is a transform. It is `Send` and `Sync`, so a [`Run`](crate::write::Run)
/// that stores one can still move to, and be shared with, another thread.
pub trait HistoryTransform: Send + Sync {
    /// Projects one record.
    ///
    /// # Errors
    ///
    /// [`TransformFailed`] when the transform cannot project it: the line is withheld and warned.
    fn project(&mut self, record: Value) -> Result<Option<Value>, TransformFailed>;

    /// Projects a record with the original builder's field provenance. Existing
    /// callbacks receive the same JSON record. A callback composing built-ins
    /// should pass `context` through to each transform in turn.
    ///
    /// # Errors
    ///
    /// A callback failure or an explicit diagnostic refusal.
    fn project_with_context(
        &mut self,
        record: Value,
        _context: super::ProjectionContext,
    ) -> Result<Option<Value>, ProjectionError> {
        self.project(record).map_err(ProjectionError::from)
    }
}

impl<F> HistoryTransform for F
where
    F: FnMut(Value) -> Result<Option<Value>, TransformFailed> + Send + Sync,
{
    fn project(&mut self, record: Value) -> Result<Option<Value>, TransformFailed> {
        self(record)
    }
}

/// A caller's context-aware callback, including a composition of built-ins.
pub struct ContextualTransform<F>(pub F);

impl<F> HistoryTransform for ContextualTransform<F>
where
    F: FnMut(Value, super::ProjectionContext) -> Result<Option<Value>, ProjectionError>
        + Send
        + Sync,
{
    fn project(&mut self, record: Value) -> Result<Option<Value>, TransformFailed> {
        self.project_with_context(record, super::ProjectionContext::default())
            .map_err(|_| TransformFailed)
    }
    fn project_with_context(
        &mut self,
        record: Value,
        context: super::ProjectionContext,
    ) -> Result<Option<Value>, ProjectionError> {
        (self.0)(record, context)
    }
}

/// Why a line was withheld from the stream: the code of its warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WithholdCause {
    /// A checked explicit refusal. After a terminal refusal, the callback's precise
    /// diagnostic is available from [`Run::history_refusal`](crate::write::Run::history_refusal).
    Refused,
    /// The transform failed, or returned a record the writer cannot write at all
    /// ([`TRANSFORM_FAILED_CODE`]).
    Failed,
    /// What it returned is not a record, cannot be written exactly, or does not validate
    /// ([`TRANSFORM_INVALID_CODE`]).
    Invalid,
    /// The writer cannot re-validate it ([`TRANSFORM_UNCHECKABLE_CODE`]).
    Uncheckable,
    /// It would carry a declared secret ([`TRANSFORM_UNREDACTED_CODE`]).
    Unredacted,
    /// The receipt line holds a number the writer cannot hold exactly
    /// ([`NUMBER_UNREPRESENTABLE_CODE`]).
    NumberUnrepresentable,
}

impl WithholdCause {
    /// The writer's cause code. Explicit refusals have this category and carry
    /// the callback's own code on the actual warning.
    pub fn code(self) -> &'static str {
        match self {
            Self::Refused => "history.transform_refused",
            Self::Failed => TRANSFORM_FAILED_CODE,
            Self::Invalid => TRANSFORM_INVALID_CODE,
            Self::Uncheckable => TRANSFORM_UNCHECKABLE_CODE,
            Self::Unredacted => TRANSFORM_UNREDACTED_CODE,
            Self::NumberUnrepresentable => NUMBER_UNREPRESENTABLE_CODE,
        }
    }
}

#[derive(Clone, Debug)]
enum Diagnostic {
    Writer(WithholdCause),
    Callback(HistoryRefusal),
}

/// A line withheld from the stream, and what its warning says: fixed text, the `seq`, the pair
/// of an uncheckable line, the numbers of an unrepresentable one, and the transform's name.
#[derive(Clone)]
pub(crate) struct WithheldLine {
    diagnostic: Diagnostic,
    /// What was found, a fixed phrase.
    pub(crate) why: &'static str,
    pub(crate) seq: Option<u64>,
    /// The line's schema pair, for an uncheckable line.
    pub(crate) pair: Option<(String, String)>,
    /// The numbers as written, for an unrepresentable one.
    pub(crate) numbers: Vec<String>,
    /// The transform's name, as configured.
    pub(crate) name: String,
}

impl core::fmt::Debug for WithheldLine {
    /// Names the cause and the `seq`: the rest is the tool's text.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("WithheldLine")
            .field("cause", &self.cause())
            .field("seq", &self.seq)
            .finish_non_exhaustive()
    }
}

/// What became of one line.
pub(crate) enum Projected {
    /// The bytes to append, newline included.
    Line(Vec<u8>),
    /// Withheld; with the warning to raise, or none when the transform withheld it.
    Withheld(Option<WithheldLine>),
}

/// The run's projection: the transform, what it is called, and the schema documents a projected
/// line is re-validated against.
pub(crate) struct Projection {
    pub(crate) identity: TransformIdentity,
    transform: Box<dyn HistoryTransform>,
    /// The schemas the core ships: a `parley-vous.*` pair is held to these alone.
    shipped: Validator,
    /// The documents the run holds for a tool's own pairs.
    documents: Vec<(String, String, crate::schema::HeldSchema)>,
    /// The `seq` the opening line took, once it has.
    pub(crate) opened: Option<u64>,
}

impl core::fmt::Debug for Projection {
    /// Names nothing of the transform or the documents: they are the tool's.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Projection")
            .field("opened", &self.opened)
            .finish_non_exhaustive()
    }
}

/// The envelope of a receipt line.
struct Envelope {
    event: Value,
    t: Value,
    seq: Value,
    run: Value,
    producer: Value,
    schema: Value,
}

impl Projection {
    pub(crate) fn new(identity: TransformIdentity, transform: Box<dyn HistoryTransform>) -> Self {
        Self {
            identity,
            transform,
            shipped: Validator::shipped(),
            documents: Vec::new(),
            opened: None,
        }
    }

    /// Holds `document` for the tool's pair `(id, version)`, in place of any held before.
    pub(crate) fn hold_schema(
        &mut self,
        id: &str,
        version: &str,
        document: crate::schema::HeldSchema,
    ) {
        self.documents
            .retain(|(i, v, _)| !(i == id && v == version));
        self.documents
            .push((String::from(id), String::from(version), document));
    }

    /// The document a projected line of `(id, version)` is held to: the shipped one for a
    /// protocol pair, the run's for a tool's own.
    fn evaluate(&self, id: &str, version: &str, value: &Value) -> Option<Declared> {
        if id.starts_with("parley-vous.") {
            return self
                .shipped
                .document(id, version)
                .map(|doc| evaluate_declared(doc, value));
        }
        self.documents
            .iter()
            .find(|(i, v, _)| i == id && v == version)
            .map(|(_, _, document)| document.evaluate(value))
    }

    /// A withheld line with its warning.
    fn withheld(&self, cause: WithholdCause, why: &'static str, seq: Option<u64>) -> Projected {
        Projected::Withheld(Some(WithheldLine {
            diagnostic: Diagnostic::Writer(cause),
            why,
            seq,
            pair: None,
            numbers: Vec::new(),
            name: self.identity.name.clone(),
        }))
    }

    /// Preserve a callback's diagnostic only if its code is safe on every sink.
    fn refused(&self, refusal: HistoryRefusal, secrets: &SecretSet, seq: Option<u64>) -> Projected {
        if secrets.occurs_in(&refusal.code) {
            return self.withheld(
                WithholdCause::Unredacted,
                "refused the line under a code carrying a declared secret",
                seq,
            );
        }
        Projected::Withheld(Some(WithheldLine {
            diagnostic: Diagnostic::Callback(refusal),
            why: "refused the line",
            seq,
            pair: None,
            numbers: Vec::new(),
            name: self.identity.name.clone(),
        }))
    }

    fn callback_failure(
        &self,
        error: ProjectionError,
        secrets: &SecretSet,
        seq: Option<u64>,
    ) -> Projected {
        match error {
            ProjectionError::Refused(refusal) => self.refused(refusal, secrets, seq),
            ProjectionError::Failed => self.withheld(WithholdCause::Failed, "failed", seq),
            ProjectionError::NonfiniteNumber => self.withheld(
                WithholdCause::Invalid,
                "returned a number that is not finite",
                seq,
            ),
            ProjectionError::OversizedInteger => self.withheld(
                WithholdCause::Invalid,
                "returned an integer of more than 4096 digits",
                seq,
            ),
        }
    }

    /// Projects one receipt line, `bytes` with its newline, under the run's declared `secrets`:
    /// the bytes to append, or the line withheld.
    pub(crate) fn project(
        &mut self,
        bytes: &[u8],
        secrets: &SecretSet,
        context: super::ProjectionContext,
    ) -> Projected {
        let Ok(text) = core::str::from_utf8(bytes) else {
            return self.withheld(WithholdCause::Failed, "could not be read again", None);
        };
        let text = text.strip_suffix('\n').unwrap_or(text);
        let Ok(Value::Object(line)) = serde_json::from_str::<Value>(text) else {
            return self.withheld(WithholdCause::Failed, "could not be read again", None);
        };
        let seq = line.get("seq").and_then(Value::as_u64);
        // Rule 1: a number the writer cannot hold exactly is never handed over, rounded or not.
        let numbers = unrepresentable_in(text);
        if !numbers.is_empty() {
            return self.bad_numbers(seq, numbers);
        }
        let Some(envelope) = envelope_of(&line) else {
            return self.withheld(WithholdCause::Failed, "has no envelope to keep", seq);
        };
        // Rule 2: the envelope was taken above, from a reading the transform is never handed.
        let returned = match self
            .transform
            .project_with_context(Value::Object(line.clone()), context)
        {
            Err(error) => return self.callback_failure(error, secrets, seq),
            Ok(None) => return Projected::Withheld(None),
            // Measured and, when too deep, taken apart without recursion, before anything else
            // walks or drops it: `serde_json` drops a value by recursing.
            Ok(Some(value)) if value_nests_beyond(&value, MAX_DEPTH) => {
                dismantle_value(value);
                return self.withheld(
                    WithholdCause::Failed,
                    "returned a record nested deeper than the writer writes",
                    seq,
                );
            }
            Ok(Some(Value::Object(returned))) => returned,
            Ok(Some(_)) => {
                return self.withheld(
                    WithholdCause::Invalid,
                    "returned something that is not a record",
                    seq,
                );
            }
        };
        let out = with_envelope(&envelope, returned);
        // Written once, as the line would be, with the places the transform left as they were.
        let marked = match Marked::of(&out, &line, secrets) {
            Ok(marked) => marked,
            Err(Refusal::TooDeep) => {
                return self.withheld(
                    WithholdCause::Failed,
                    "returned a record nested deeper than the writer writes",
                    seq,
                );
            }
            Err(_) => {
                return self.withheld(
                    WithholdCause::Invalid,
                    "returned a record holding a number this writer cannot write exactly",
                    seq,
                );
            }
        };
        // JSON equality ignores member order. A reordered copy can introduce a secret
        // spanning adjacent members even when every value is unchanged.
        let unchanged = marked.text == text;
        // Rule 3. A record returned unchanged is the receipt's line, which the stream would carry
        // with no transform at all.
        if !unchanged && marked.discloses(secrets) {
            return self.withheld(
                WithholdCause::Unredacted,
                "returned a body that carries a declared secret value outside the leaves and member names it left as the receipt line had them",
                seq,
            );
        }
        // Rule 4.
        let (id, version) = pair_of(&envelope);
        let out = Value::Object(out);
        let Some(verdict) = self.evaluate(&id, &version, &out) else {
            return self.uncheckable(seq, id, version);
        };
        match verdict {
            Declared::Valid => {}
            Declared::Invalid { .. } => {
                return self.invalid_projection(seq, id, version);
            }
            Declared::Undecided { .. } => return self.uncheckable(seq, id, version),
        }
        if check_line(&marked.text).is_err() {
            return self.withheld(
                WithholdCause::Invalid,
                "returned a body that breaks the rules every line is held to",
                seq,
            );
        }
        if unchanged {
            return Projected::Line(bytes.to_vec());
        }
        let mut line = marked.text.into_bytes();
        line.push(b'\n');
        Projected::Line(line)
    }

    fn bad_numbers(&self, seq: Option<u64>, numbers: Vec<String>) -> Projected {
        Projected::Withheld(Some(WithheldLine {
            diagnostic: Diagnostic::Writer(WithholdCause::NumberUnrepresentable),
            why: "holds a number this writer cannot hold exactly",
            seq,
            pair: None,
            numbers,
            name: self.identity.name.clone(),
        }))
    }

    fn invalid_projection(&self, seq: Option<u64>, id: String, version: String) -> Projected {
        Projected::Withheld(Some(WithheldLine {
            diagnostic: Diagnostic::Writer(WithholdCause::Invalid),
            why: "returned a body that no longer validates against the schema for its pair",
            seq,
            pair: Some((id, version)),
            numbers: Vec::new(),
            name: self.identity.name.clone(),
        }))
    }

    fn uncheckable(&self, seq: Option<u64>, id: String, version: String) -> Projected {
        Projected::Withheld(Some(WithheldLine {
            diagnostic: Diagnostic::Writer(WithholdCause::Uncheckable),
            why: "advertises a schema pair this writer holds no document for, or holds one it cannot evaluate",
            seq,
            pair: Some((id, version)),
            numbers: Vec::new(),
            name: self.identity.name.clone(),
        }))
    }
}

impl WithheldLine {
    pub(crate) fn cause(&self) -> WithholdCause {
        match self.diagnostic {
            Diagnostic::Writer(cause) => cause,
            Diagnostic::Callback(_) => WithholdCause::Refused,
        }
    }

    /// The terminal refusal is returned to the caller without a warning record. Scrub its
    /// prose here since it never goes through the line writer.
    pub(crate) fn scrub_terminal_refusal(&mut self, secrets: &SecretSet) {
        let Diagnostic::Callback(refusal) = &mut self.diagnostic else {
            return;
        };
        if let Some(scrubbed) = secrets.replace(&refusal.problem) {
            refusal.problem = scrubbed;
        }
        if let Some(remedy) = &mut refusal.remedy
            && let Some(scrubbed) = secrets.replace(remedy)
        {
            *remedy = scrubbed;
        }
    }

    pub(crate) fn refusal(&self) -> Option<&HistoryRefusal> {
        match &self.diagnostic {
            Diagnostic::Writer(_) => None,
            Diagnostic::Callback(refusal) => Some(refusal),
        }
    }

    pub(crate) fn code(&self) -> &str {
        match &self.diagnostic {
            Diagnostic::Writer(cause) => cause.code(),
            Diagnostic::Callback(refusal) => refusal.code(),
        }
    }

    /// The warning's `problem`.
    pub(crate) fn problem(&self) -> String {
        let seq = self
            .seq
            .map_or_else(|| String::from("?"), |seq| alloc::format!("{seq}"));
        let name = &self.name;
        let why = self.why;
        let pair = || {
            self.pair
                .as_ref()
                .map_or_else(String::new, |(i, v)| alloc::format!(" ({i}@{v})"))
        };
        match &self.diagnostic {
            Diagnostic::Callback(refusal) => refusal.problem.clone(),
            Diagnostic::Writer(WithholdCause::NumberUnrepresentable) => {
                let shown: Vec<String> = self
                    .numbers
                    .iter()
                    .take(NUMBERS_SHOWN)
                    .map(|n| {
                        if n.chars().count() > NUMBER_CHARS {
                            let head: String = n.chars().take(NUMBER_CHARS).collect();
                            alloc::format!("{head}… ({} characters)", n.chars().count())
                        } else {
                            n.clone()
                        }
                    })
                    .collect();
                alloc::format!(
                    "seq {seq} {why} ({}), so it was not handed to the history transform {name} and that line is not on the shared stream; the receipt is unaffected",
                    shown.join(", ")
                )
            }
            Diagnostic::Writer(WithholdCause::Uncheckable) => {
                let pair = pair();
                alloc::format!(
                    "seq {seq} {why}{pair}, so the projection by {name} could not be re-validated and that line is not on the shared stream; the receipt is unaffected"
                )
            }
            Diagnostic::Writer(WithholdCause::Failed | WithholdCause::Refused) => alloc::format!(
                "the history transform {name} {why} on seq {seq}; that line is not on the shared stream and the receipt is unaffected"
            ),
            Diagnostic::Writer(WithholdCause::Invalid | WithholdCause::Unredacted) => {
                let pair = pair();
                alloc::format!(
                    "the history transform {name} {why}{pair} for seq {seq}; that line is not on the shared stream and the receipt is unaffected"
                )
            }
        }
    }

    /// The warning's `remedy`.
    pub(crate) fn remedy(&self) -> Option<&str> {
        Some(match &self.diagnostic {
            Diagnostic::Callback(refusal) => return refusal.remedy(),
            Diagnostic::Writer(WithholdCause::NumberUnrepresentable) => {
                "write an integer of at most 4096 digits, or a decimal as JSON.stringify writes it; a value that is neither belongs in a string"
            }
            Diagnostic::Writer(WithholdCause::Uncheckable) => {
                "hold the schema for the tool's own pair (spec §4.2) within the subset the writer evaluates, so a projection of it can be checked, or remove the transform"
            }
            Diagnostic::Writer(WithholdCause::Failed | WithholdCause::Refused) => {
                "fix the transform or remove it; the stream copy has a gap at that seq and names the projection on its opening line"
            }
            Diagnostic::Writer(WithholdCause::Invalid) => {
                "project within the message's schema and what the receipt line carried, or withhold the line by returning nothing"
            }
            Diagnostic::Writer(WithholdCause::Unredacted) => {
                "a transform narrows a record; it never adds a declared secret value, or restores one spec §5.3 replaced"
            }
        })
    }
}

/// The envelope of a receipt line, when it has all six members.
fn envelope_of(line: &Map<String, Value>) -> Option<Envelope> {
    let get = |key: &str| line.get(key).cloned();
    Some(Envelope {
        event: get("event")?,
        t: get("t")?,
        seq: get("seq")?,
        run: get("run")?,
        producer: get("producer")?,
        schema: get("_schema")?,
    })
}

/// The schema pair the envelope advertises.
fn pair_of(envelope: &Envelope) -> (String, String) {
    let part = |key: &str| {
        envelope
            .schema
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    (part("id"), part("version"))
}

/// The record a transform returned, its envelope replaced by the receipt line's.
fn with_envelope(envelope: &Envelope, returned: Map<String, Value>) -> Map<String, Value> {
    let mut out: Map<String, Value> = returned
        .into_iter()
        .filter(|(key, _)| !ENVELOPE.contains(&key.as_str()))
        .collect();
    out.insert(String::from("event"), envelope.event.clone());
    out.insert(String::from("t"), envelope.t.clone());
    out.insert(String::from("seq"), envelope.seq.clone());
    out.insert(String::from("run"), envelope.run.clone());
    out.insert(String::from("producer"), envelope.producer.clone());
    out.insert(String::from("_schema"), envelope.schema.clone());
    out
}

/// Which element of the receipt line's array each returned element is compared with
/// (flyingrobots/parley-vous#205): one equal to it by its written text, after the last one
/// matched, in order; else the receipt's element at the same index. Each receipt element vouches
/// for at most one returned element, whichever way it was chosen, so one element of the receipt
/// cannot cover two copies of what it holds. The receipt's elements are indexed once, so the rest
/// of the array is not rescanned for every returned element. The index is keyed by the SHA-256
/// of each element's written text, never the text itself: an enclosing array's index is alive
/// while the walk descends, and a key of the whole subtree would hold one copy of it per level.
struct Matcher<'a> {
    prior: &'a [Value],
    /// The receipt's elements by the digest of their written text, each list ascending.
    by_text: BTreeMap<[u8; 32], VecDeque<usize>>,
    used: Vec<bool>,
    /// Matched elements come after this index.
    next: usize,
    track: bool,
}

impl<'a> Matcher<'a> {
    fn new(prior: &'a [Value], track: bool, looks: &mut usize) -> Self {
        let mut by_text: BTreeMap<[u8; 32], VecDeque<usize>> = BTreeMap::new();
        if track {
            for (at, element) in prior.iter().enumerate() {
                *looks += 1;
                if let Some(key) = text_key(element) {
                    by_text.entry(key).or_default().push_back(at);
                }
            }
        }
        Self {
            prior,
            by_text,
            used: alloc::vec![false; if track { prior.len() } else { 0 }],
            next: 0,
            track,
        }
    }

    /// The receipt element `item`, at `index` of the returned array, is compared with, if any.
    fn take(&mut self, index: usize, item: &Value, looks: &mut usize) -> Option<&'a Value> {
        if !self.track {
            return None;
        }
        let found = text_key(item)
            .and_then(|key| self.by_text.get_mut(&key))
            .and_then(|queue| {
                while let Some(&at) = queue.front() {
                    *looks += 1;
                    if at < self.next || self.used.get(at).copied().unwrap_or(true) {
                        queue.pop_front();
                        continue;
                    }
                    queue.pop_front();
                    return Some(at);
                }
                None
            });
        let at = match found {
            Some(at) => {
                self.next = at + 1;
                at
            }
            None if self.used.get(index) == Some(&false) => index,
            None => return None,
        };
        if let Some(slot) = self.used.get_mut(at) {
            *slot = true;
        }
        self.prior.get(at)
    }
}

/// The SHA-256 of `value`'s written text: what array elements are matched by. The text is
/// dropped at once.
fn text_key(value: &Value) -> Option<[u8; 32]> {
    render_value(value).ok().map(|text| sha256(text.as_bytes()))
}

/// A projected record written as its line, with the byte ranges of the leaves and member names
/// the transform left as the receipt line had them at the same place, and whether a changed
/// number equals a declared number in value.
struct Marked {
    text: String,
    /// Ascending and not overlapping.
    own: Vec<(usize, usize)>,
    /// A number not left as it was has the value of a declared secret.
    secret_number: bool,
    /// How many receipt elements were looked at to match array elements: the cost the bound
    /// on matching is stated in.
    comparisons: usize,
    /// Whether to mark at all: with no declared secret there is nothing to vouch for, and no
    /// element is matched.
    track: bool,
}

impl Marked {
    /// Writes `out` as the line: `event`, `t`, `seq` and `run` first, then the body in its
    /// order, then `_schema`, as every line is written, marking it against `was`.
    fn of(
        members: &Map<String, Value>,
        prior: &Map<String, Value>,
        secrets: &SecretSet,
    ) -> Result<Self, Refusal> {
        let mut marked = Self {
            text: String::new(),
            own: Vec::new(),
            secret_number: false,
            comparisons: 0,
            track: !secrets.is_empty(),
        };
        marked.text.push('{');
        let order = ["event", "t", "seq", "run", "producer"]
            .into_iter()
            .chain(
                members
                    .keys()
                    .map(String::as_str)
                    .filter(|key| !ENVELOPE.contains(key)),
            )
            .chain(core::iter::once("_schema"));
        for (index, key) in order.enumerate() {
            let Some(value) = members.get(key) else {
                continue;
            };
            if index > 0 {
                marked.text.push(',');
            }
            // The line's own object is level 1, so its members' values are at 2.
            let before = prior.get(key).filter(|_| marked.track);
            marked.member(key, value, before, secrets, 2)?;
        }
        marked.text.push('}');
        Ok(marked)
    }

    /// Writes one member, `name: value`, of an object at `depth`, marking against `was`, the
    /// receipt's value of the same name at the same place, if it had one.
    fn member(
        &mut self,
        name: &str,
        value: &Value,
        was: Option<&Value>,
        secrets: &SecretSet,
        depth: usize,
    ) -> Result<(), Refusal> {
        let start = self.text.len();
        self.text
            .push_str(&render_value(&Value::String(String::from(name)))?);
        if was.is_some() {
            self.own.push((start, self.text.len()));
        }
        self.text.push(':');
        self.value(value, was, secrets, depth)
    }

    /// Writes `value` at `depth` (the line's own object is 1, as [`render_value`] counts), marking
    /// against `was`.
    fn value(
        &mut self,
        value: &Value,
        was: Option<&Value>,
        secrets: &SecretSet,
        depth: usize,
    ) -> Result<(), Refusal> {
        match value {
            Value::Object(members) => {
                if depth > MAX_DEPTH {
                    return Err(Refusal::TooDeep);
                }
                let prior = was.and_then(Value::as_object);
                self.text.push('{');
                for (index, (name, child)) in members.iter().enumerate() {
                    if index > 0 {
                        self.text.push(',');
                    }
                    self.member(
                        name,
                        child,
                        prior.and_then(|p| p.get(name)),
                        secrets,
                        depth + 1,
                    )?;
                }
                self.text.push('}');
            }
            Value::Array(items) => {
                if depth > MAX_DEPTH {
                    return Err(Refusal::TooDeep);
                }
                let prior: &[Value] = was.and_then(Value::as_array).map_or(&[], Vec::as_slice);
                let mut matcher = Matcher::new(prior, self.track, &mut self.comparisons);
                self.text.push('[');
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        self.text.push(',');
                    }
                    let before = matcher.take(index, item, &mut self.comparisons);
                    self.value(item, before, secrets, depth + 1)?;
                }
                self.text.push(']');
            }
            leaf => {
                let start = self.text.len();
                self.text.push_str(&render_value(leaf)?);
                let same = was.is_some_and(|w| {
                    !w.is_object()
                        && !w.is_array()
                        && render_value(w).ok().as_deref() == self.text.get(start..)
                });
                if same {
                    self.own.push((start, self.text.len()));
                } else if let Value::Number(n) = leaf
                    && secrets.is_number(&n.to_string())
                {
                    self.secret_number = true;
                }
            }
        }
        Ok(())
    }

    /// Whether the text carries a declared secret anywhere but wholly inside a place left as the
    /// receipt line had it.
    fn discloses(&self, secrets: &SecretSet) -> bool {
        if self.secret_number {
            return true;
        }
        secrets
            .spans(&self.text)
            .into_iter()
            .any(|(from, to)| !self.within(from, to))
    }

    /// Whether `[from, to)` lies wholly inside one own range.
    fn within(&self, from: usize, to: usize) -> bool {
        let at = self.own.partition_point(|&(start, _)| start <= from);
        at > 0 && self.own.get(at - 1).is_some_and(|&(_, end)| to <= end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Codex round 1, finding 6, as narrowed by round 2: each receipt element is indexed once and
    /// the rest of the array is not rescanned for every returned element (a count of elements
    /// looked at, not of the index's own comparisons, which are logarithmic), and nothing is
    /// matched with no secret to check.
    #[test]
    fn each_receipt_element_is_indexed_once_and_none_is_matched_with_no_secret() {
        const N: usize = 3_000;
        let prior: Vec<Value> = (0..N).map(|i| serde_json::json!({"i": i})).collect();
        let out: Vec<Value> = (0..N).map(|j| serde_json::json!({"j": j})).collect();
        let record = |items: Vec<Value>| {
            let mut map = Map::new();
            map.insert(String::from("items"), Value::Array(items));
            map
        };
        let (out, prior) = (record(out), record(prior));
        let marked = Marked::of(&out, &prior, &SecretSet::new(["zq7kx9"])).expect("written");
        assert!(marked.comparisons <= 4 * N, "{} looks", marked.comparisons);
        let marked = Marked::of(&out, &prior, &SecretSet::none()).expect("written");
        assert_eq!(marked.comparisons, 0);
    }

    use alloc::sync::Arc;
    use core::sync::atomic::{AtomicBool, Ordering};

    // PE-35f: receipt text holding a number the writer cannot represent. No public call writes
    // such text (the writer refuses a record it could not read back), so it is handed to the
    // projection directly.
    #[test]
    fn a_number_the_writer_cannot_represent_is_never_rounded_for_a_transform() {
        let called = Arc::new(AtomicBool::new(false));
        let seen = Arc::clone(&called);
        let transform = move |record: Value| -> Result<Option<Value>, TransformFailed> {
            seen.store(true, Ordering::Relaxed);
            Ok(Some(record))
        };
        let mut projection = Projection::new(
            TransformIdentity::new("identity", "fn identity"),
            Box::new(transform),
        );
        let text = concat!(
            r#"{"event":"result","t":1,"seq":77,"run":"01KBG0000000000000000000000","#,
            r#""value":0.10000000000000001,"_schema":{"id":"t.any","version":"1.0.0"}}"#,
            "\n"
        );
        let Projected::Withheld(Some(withheld)) = projection.project(
            text.as_bytes(),
            &SecretSet::none(),
            crate::write::ProjectionContext::default(),
        ) else {
            panic!("the line is withheld, with a warning");
        };
        assert!(
            !called.load(Ordering::Relaxed),
            "the transform is never handed the record"
        );
        assert_eq!(withheld.cause(), WithholdCause::NumberUnrepresentable);
        assert_eq!(withheld.seq, Some(77));
        assert_eq!(withheld.code(), "history.number_unrepresentable");
        assert!(withheld.problem().contains("seq 77"));
        assert!(withheld.problem().contains("0.10000000000000001"));
        assert_eq!(withheld.numbers, ["0.10000000000000001"]);
    }
}
