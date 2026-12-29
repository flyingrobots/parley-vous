//! Reading one receipt file: lines, records and quarantine.

use alloc::borrow::ToOwned;
use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::{self, Write as _};

use serde_json::Value;

use super::bounds::{MAX_INTEGER, Shipped, Within, is_plain_integer, place_of, shipped, within};
use super::defect::{Defect, DefectCode};
use super::lines::{Split, read_lines};
use super::path::normalise;
use super::scan::{
    Hit, Inspection, READER_DEPTH_LIMIT, Seg, Top, TopLevelRun, inspect, lenient_top_level_string,
};
use crate::messages::{LineError, sorted_value};
use crate::port::{Environment, Filesystem, FsError, FsErrorKind};
use crate::write::quarantined_receipt_parts;

/// Which kind of file a read is of, which decides how a defect is attributed (§5, §8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Source {
    /// A receipt, whose name is `<run>.jsonl` (§5).
    #[default]
    Receipt,
    /// A segment of the shared history stream, which names a date and holds many runs (§8).
    History,
}

/// What a read is told besides the file.
#[derive(Debug, Clone, Default)]
pub struct ReadOptions {
    /// The directory a relative path is resolved against: the caller's stated working directory.
    /// When `None`, the environment's.
    pub cwd: Option<String>,
    /// Which kind of file it is.
    pub source: Source,
}

/// One way a record breaks the constraint of its schema (spec §1.5): an integer outside its range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    /// The JSON Pointer of the integer.
    pub pointer: String,
    /// What is wrong, as `/t must be <= 9007199254740991`.
    pub problem: String,
}

/// A line that is a record: an object placed in a run by `(run, seq)`.
#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    /// The normalised path of the file.
    pub file: String,
    /// The line's 1-based number.
    pub line: usize,
    /// The run the line names.
    pub run: String,
    /// The `seq` the line states.
    pub seq: u64,
    /// The line, verbatim (exact source text, including number spelling).
    pub raw: String,
    /// The line as a value. Preserves numeric precision (arbitrary precision, never rounded to a
    /// float), but may change a number's original spelling (for example, `1E+2` renders as `1e+2`).
    /// Use [`Record::raw`] when exact source text is required.
    pub value: Value,
    /// The integers of the line that break their bounds; empty when none does.
    pub violations: Vec<Violation>,
    /// Whether the core has a schema for the line's pair. Only a [`PairStatus::Shipped`] pair
    /// has its integer fields checked; no pair is validated against its schema yet, so an empty
    /// `violations` never means valid (spec §1.5: say what was not checked).
    pub pair: PairStatus,
}

impl Record {
    /// Every number of the line that no double states and no integer the core builds holds, as it
    /// was written, in document order (flyingrobots/parley-vous#173): a non-integral decimal that
    /// is not the decimal its double's standard JSON serialisation states (`0.10000000000000001`
    /// rounds to the double of `0.1` and is another decimal; `1e-400` underflows), or an integer
    /// of more than 4096 digits. The record keeps such a number's digits and compares it by exact
    /// value, so it is never rounded; this says which numbers an API that hands a value over as a
    /// double must not hand over as one.
    pub fn unrepresentable_numbers(&self) -> Vec<String> {
        crate::number::unrepresentable_in(&self.raw)
    }
}

/// What the core knows of the schema a line names (spec §4.5, §4.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PairStatus {
    /// A `parley-vous.*` pair the core ships: its integer fields are checked.
    Shipped,
    /// A `parley-vous.*` id the core ships no such version of: partial, only `t` and `seq` are
    /// checked.
    Unshipped,
    /// A tool's own id (§4.6): unvalidated, only `t` and `seq` are checked.
    ToolOwned,
    /// No `_schema` the reader can read: unvalidated, only `t` and `seq` are checked.
    NoSchemaRef,
}

/// What one line is.
#[derive(Debug, Clone, PartialEq)]
pub enum LineOutcome {
    /// A record.
    Record(Box<Record>),
    /// Not a record.
    Defect(Defect),
}

/// Why a file gave no lines. A caller cannot mistake it for an empty file: it is an error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    /// The path could not be normalised.
    Path(super::PathError),
    /// The path is relative and the environment has no working directory to resolve it against.
    NoCurrentDir(String),
    /// The port failed to read the file (not found, permission denied, an I/O error), at its
    /// first read or partway; no line of it is returned, because half a file is not evidence of
    /// what the file held. A loader that reads many files reports `defect` and goes on to the
    /// next, so one bad file does not lose the others.
    Unreadable {
        /// The defect to report: `receipt.unreadable` or `history.unreadable`, attributed to the
        /// file's run when its name names one.
        defect: Box<Defect>,
        /// What the port said, message included. It may name a path, so it is not in the
        /// defect's text: redact it (§5.3) before it is shown.
        source: FsError,
    },
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path(e) => write!(f, "{e}"),
            Self::NoCurrentDir(why) => write!(f, "no working directory: {why}"),
            Self::Unreadable { defect, .. } => {
                write!(f, "{}: {}", defect.code.as_str(), defect.problem)
            }
        }
    }
}

impl core::error::Error for ReadError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Unreadable { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Everything one receipt file held.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FileRead {
    /// The normalised path read.
    pub path: String,
    /// The run the file's name names, for a receipt.
    pub run: Option<String>,
    /// How many complete lines it held.
    pub lines: usize,
    /// The runs its records belong to, sorted.
    pub runs: Vec<String>,
    /// Its records, in file order.
    pub records: Vec<Record>,
    /// Every line that is not a record, and the unterminated fragment, in file order,
    /// attributed. Two kinds are in it and are not the same: a line that is **quarantined**
    /// (wrong text, [`DefectCode::is_quarantine`]) and a line **held back** because this reader
    /// cannot read it ([`DefectCode::is_held_back`]), which is not invalid and keeps its runs
    /// from being folded. See [`FileRead::quarantined`] and [`FileRead::held_back`].
    pub defects: Vec<Defect>,
    /// The quarantine token of the `.retention-<token>-<stem>.held` file this receipt was
    /// recovered from, when `<stem>.jsonl` was missing during read; used to find matching
    /// quarantined sidecars under the same token.
    pub(crate) quarantine_token: Option<String>,
    /// The file's evidence identity commitment computed from its exact bytes (`receipt-bytes/1`
    /// when framed, `artifact-bytes/1` otherwise).
    pub(crate) identity: Option<FileIdentity>,
}

/// The evidence identity of a file computed from its exact raw bytes (spec §2.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum FileIdentity {
    /// Complete, framed receipt file (`receipt-bytes/1`).
    Receipt { receipt_bytes_1: String },
    /// Artifact file (`artifact-bytes/1`): incomplete receipt or history segment.
    Artifact {
        copy: crate::identity::ManifestArtifactCopy,
        artifact_bytes_1: String,
    },
    /// Framing could not be decided within limits.
    Undecided,
}

fn file_identity_of(split: &Split, source: Source) -> FileIdentity {
    let mut raw = Vec::new();
    for line in &split.lines {
        raw.extend_from_slice(&line.bytes);
        raw.push(b'\n');
    }
    if let Some(tail) = &split.unterminated {
        raw.extend_from_slice(&tail.bytes);
    }
    match source {
        Source::History => FileIdentity::Artifact {
            copy: crate::identity::ManifestArtifactCopy::Segment,
            artifact_bytes_1: crate::identity::artifact_identity_hex(&raw),
        },
        Source::Receipt => {
            match crate::identity::frame_receipt(&raw, &crate::identity::FramingLimits::unbounded())
            {
                crate::identity::Framing::Framed { receipt_bytes_1 } => {
                    FileIdentity::Receipt { receipt_bytes_1 }
                }
                crate::identity::Framing::NotFramed { .. } => FileIdentity::Artifact {
                    copy: crate::identity::ManifestArtifactCopy::Incomplete,
                    artifact_bytes_1: crate::identity::artifact_identity_hex(&raw),
                },
                crate::identity::Framing::Undecided(_) => FileIdentity::Undecided,
            }
        }
    }
}

impl FileRead {
    /// The defects that are quarantined lines or the fragment: wrong text, not a limit of this
    /// reader.
    pub fn quarantined(&self) -> impl Iterator<Item = &Defect> {
        self.defects.iter().filter(|d| d.code.is_quarantine())
    }

    /// The lines this reader held back (spec §1.5): not invalid, only unreadable by it.
    pub fn held_back(&self) -> impl Iterator<Item = &Defect> {
        self.defects.iter().filter(|d| d.code.is_held_back())
    }

    /// The decoded runs a line of this file was held back from (spec §1.5): a decoded run a
    /// held-back line names (`!defect.run_is_escaped`), and, for one that names none, every run
    /// the file holds, since it could be any of them. Sorted.
    ///
    /// Escaped lone-surrogate run spellings (`defect.run_is_escaped`) are excluded so they cannot
    /// collide with a decoded run whose text matches the escape spelling. Use
    /// [`FileRead::held_back_run_identities`] to include escaped identities.
    pub fn held_back_runs(&self) -> Vec<String> {
        self.collect_held_back_runs(|| {})
    }

    /// The run identities a line of this file was held back from (spec §1.5), distinguishing
    /// decoded names (`(run, false)`) from escaped lone-surrogate spellings (`(run, true)`).
    /// Sorted.
    pub fn held_back_run_identities(&self) -> Vec<(String, bool)> {
        self.collect_held_back_run_identities(|| {})
    }

    fn collect_held_back_runs(&self, on_expand: impl FnMut()) -> Vec<String> {
        self.collect_held_back_run_identities(on_expand)
            .into_iter()
            .filter_map(|(run, escaped)| (!escaped).then_some(run))
            .collect()
    }

    fn collect_held_back_run_identities(&self, mut on_expand: impl FnMut()) -> Vec<(String, bool)> {
        let mut runs = BTreeSet::new();
        let mut has_unnamed = false;
        for defect in self.held_back() {
            match &defect.run {
                Some(run) => {
                    runs.insert((run.clone(), defect.run_is_escaped));
                }
                None => has_unnamed = true,
            }
        }
        if has_unnamed {
            on_expand();
            runs.extend(self.runs.iter().cloned().map(|run| (run, false)));
        }
        runs.into_iter().collect()
    }

    /// The quarantined lines that count against the decoded `run`: the ones attributed to it
    /// (`!defect.run_is_escaped`), and a held-back line that names no run, which could be any run
    /// of the file's.
    ///
    /// Escaped lone-surrogate run spellings (`defect.run_is_escaped`) never match a decoded run
    /// query. Use [`FileRead::defects_for_run_identity`] to query them under their own identity.
    pub fn defects_for_run(&self, run: &str) -> Vec<&Defect> {
        self.defects_for_run_identity(run, false)
    }

    /// The defects attributed to `(run, escaped)`, where `escaped` matches
    /// [`Defect::run_is_escaped`]. An unnamed held-back line matches only decoded runs
    /// (`escaped == false`) that the file holds.
    pub fn defects_for_run_identity(&self, run: &str, escaped: bool) -> Vec<&Defect> {
        self.defects
            .iter()
            .filter(|d| match &d.run {
                Some(named) => d.run_is_escaped == escaped && named == run,
                None => !escaped && d.code.is_held_back() && self.runs.iter().any(|r| r == run),
            })
            .collect()
    }
}

pub(super) fn defect(
    code: DefectCode,
    section: &'static str,
    file: &str,
    line: usize,
    problem: String,
    raw: &[u8],
) -> Defect {
    Defect {
        code,
        section,
        file: file.to_owned(),
        line,
        problem,
        run: None,
        seq: None,
        raw: alloc::sync::Arc::from(raw),
        run_is_escaped: false,
    }
}

fn shown(names: &[String], total: usize) -> String {
    let mut text = names
        .iter()
        .map(|n| format!("{n:?}"))
        .collect::<Vec<_>>()
        .join(", ");
    if total > names.len() {
        let _ = write!(text, ", and {} more", total - names.len());
    }
    text
}

fn pointer(path: &[Seg]) -> String {
    let mut out = String::new();
    for seg in path {
        out.push('/');
        match seg {
            Seg::Key(key) => out.push_str(&key.replace('~', "~0").replace('/', "~1")),
            Seg::Item(n) => out.push_str(&n.to_string()),
            Seg::Deep => out.push('?'),
        }
    }
    out
}

/// The `seq` a line states at its top level, when it is a plain integer in range.
fn javascript_number_defect(
    file: &str,
    n: usize,
    bytes: &[u8],
    text: &str,
    ins: &Inspection,
) -> Option<Defect> {
    let mut tokens = crate::number::unrepresentable_tokens(text);
    let shown: Vec<String> = tokens
        .by_ref()
        .take(3)
        .map(|token| {
            if token.len() > 40 {
                format!(
                    "{}… ({} characters)",
                    token.get(..40).unwrap_or(token),
                    token.len()
                )
            } else {
                token.to_owned()
            }
        })
        .collect();
    if !shown.is_empty() {
        let mut detail = shown.join(", ");
        let extra = tokens.count();
        if extra > 0 {
            let _ = write!(detail, ", and {extra} more");
        }
        let message = format!(
            "the line holds a number this reader cannot represent exactly ({detail}): a non-integral decimal a double does not give back, or an integer of more than {} digits; the line is kept verbatim and is not returned as a record with the number rounded",
            crate::number::MAX_EXACT_DIGITS
        );
        let mut d = naming_its_run(
            defect(
                DefectCode::NumberUnrepresentable,
                "§1.1",
                file,
                n,
                message,
                bytes,
            ),
            ins,
        );
        d.seq = stated_seq(&ins.hits);
        return Some(d);
    }
    let seq = ins.hits.iter().find(|h| is_top_level(h, "seq"))?;
    if !is_plain_integer(&seq.token) || within(&seq.token, 0, MAX_INTEGER) != Within::Above {
        return None;
    }
    let problem = format!(
        "the line's seq is {}, beyond the largest seq this reader places (9007199254740991), so the line cannot be placed without changing it; kept verbatim, never a record at another seq",
        seq.token
    );
    Some(naming_its_run(
        defect(
            DefectCode::NumberUnrepresentable,
            "§1.3",
            file,
            n,
            problem,
            bytes,
        ),
        ins,
    ))
}

fn stated_seq(hits: &[Hit]) -> Option<u64> {
    let hit = hits.iter().find(|h| is_top_level(h, "seq"))?;
    (is_plain_integer(&hit.token) && within(&hit.token, 0, MAX_INTEGER) == Within::In)
        .then(|| hit.token.parse().ok())
        .flatten()
}

fn is_top_level(hit: &Hit, name: &str) -> bool {
    matches!(hit.path.as_slice(), [Seg::Key(k)] if k == name)
}

/// The run a line names, when it names exactly one: a repeated top-level `run` states no single
/// run. Nested duplicate `run` keys do not clear a unique top-level `run`.
fn stated_run(ins: &Inspection) -> Option<String> {
    if ins.top_level_run == TopLevelRun::Repeated {
        None
    } else {
        ins.run.clone().filter(|r| !r.is_empty())
    }
}

/// `d`, attributed to the run the line's own text names, when it names exactly one (§1.4, §1.5:
/// "attributed to the run when it can be").
fn naming_its_run(mut d: Defect, ins: &Inspection) -> Defect {
    d.run = stated_run(ins);
    d.run_is_escaped = d.run.is_some() && ins.run_is_escaped;
    d
}

/// What the core knows of the pair a line names, and its table of integer fields when it ships it.
fn pair_of(ins: &Inspection) -> (PairStatus, Option<&'static Shipped>) {
    match (&ins.schema_id, &ins.schema_version) {
        (Some(id), Some(version)) => match shipped(id, version) {
            Some(pair) => (PairStatus::Shipped, Some(pair)),
            None if id.starts_with("parley-vous.") => (PairStatus::Unshipped, None),
            None => (PairStatus::ToolOwned, None),
        },
        _ => (PairStatus::NoSchemaRef, None),
    }
}

/// What the integer rules found.
struct Integers<'a> {
    /// The plain integers a bound applies to, with the bound.
    ranged: Vec<(&'a Hit, i64, i64)>,
    /// The integer fields of a shipped pair that hold `null`.
    nulls: Vec<&'a Hit>,
}

/// The integers of a line a rule binds, with their ranges, and what is wrong with the text of
/// the others (spec §1.5, rule 1): an integer field not written as digits, and a `seq` outside
/// the range that places a line in its run.
fn integer_rules<'a>(
    ins: &'a Inspection,
    pair: Option<&Shipped>,
    javascript: bool,
    why: &mut Vec<String>,
) -> Integers<'a> {
    let mut ranged = Vec::new();
    let mut nulls = Vec::new();
    for hit in &ins.hits {
        let envelope = is_top_level(hit, "t") || is_top_level(hit, "seq");
        let place = pair.and_then(|p| place_of(p, &hit.path));
        if !envelope && place.is_none() {
            continue;
        }
        if hit.token == "null" {
            // Rule 3: `null` is not an integer, where the pair's schema says the field is one.
            if place.is_some() {
                nulls.push(hit);
            }
            continue;
        }
        if !is_plain_integer(&hit.token) {
            let what = if envelope {
                "is not written as an integer"
            } else {
                "is an integer field not written as an integer"
            };
            why.push(format!(
                "{} {what} (a fraction, an exponent or -0)",
                pointer(&hit.path)
            ));
            continue;
        }
        let (min, max) = place.map_or((0, MAX_INTEGER), |p| (p.min, p.max));
        ranged.push((hit, min, max));
        if !javascript && is_top_level(hit, "seq") {
            match within(&hit.token, 0, MAX_INTEGER) {
                Within::Below => why.push(String::from(
                    "/seq must be >= 0, or the line cannot be placed in its run",
                )),
                Within::Above => why.push(format!(
                    "/seq must be <= {MAX_INTEGER}, or the line cannot be placed in its run"
                )),
                Within::In => {}
            }
        }
    }
    Integers { ranged, nulls }
}

/// The line as UTF-8 text and what its text says, or the defect that it is not a JSON object.
fn text_of_object<'a>(
    file: &str,
    n: usize,
    bytes: &'a [u8],
    custom: bool,
) -> Result<(&'a str, Inspection), Box<Defect>> {
    let quarantine = |code, section, problem: &str| {
        Box::new(defect(code, section, file, n, problem.to_owned(), bytes))
    };
    if bytes.iter().all(|b| matches!(b, b' ' | b'\t' | b'\r')) {
        return Err(quarantine(
            DefectCode::Blank,
            "§1.4",
            "a blank line is not a JSON object; quarantined, never a record",
        ));
    }
    let Ok(text) = core::str::from_utf8(bytes) else {
        return Err(quarantine(
            DefectCode::Quarantined,
            "§1.4",
            "not valid UTF-8; quarantined and kept as written, never decoded with a replacement character",
        ));
    };
    let Ok(ins) = inspect(text, custom) else {
        // Not JSON, but a torn line may still show the run it was writing.
        let mut d = quarantine(
            DefectCode::Quarantined,
            "§1.4",
            "not JSON; quarantined and kept, and evidence of nothing but the fact that something wrote it",
        );
        d.run = lenient_top_level_string(text, "run").filter(|r| !r.is_empty());
        return Err(d);
    };
    if ins.top != Top::Object {
        return Err(quarantine(
            DefectCode::Quarantined,
            "§1.4",
            "JSON, but not an object; quarantined, never a record",
        ));
    }
    Ok((text, ins))
}

/// A line this reader cannot read (spec §1.5): not invalid, only unreadable by it. It keeps the
/// run and `seq` its text states, so a drill-down finds it by the id it uses and the run is
/// never folded into another.
fn held_back(file: &str, n: usize, bytes: &[u8], ins: &Inspection, problem: String) -> Defect {
    let mut d = naming_its_run(
        defect(
            DefectCode::BeyondReaderLimit,
            "§1.5",
            file,
            n,
            problem,
            bytes,
        ),
        ins,
    );
    d.seq = stated_seq(&ins.hits);
    d
}

/// Maximum estimated path bytes handed to one `integer_places` call, unless
/// a single path is itself larger than this.
const BATCH_PATH_BYTES: usize = 512 * 1024;

/// Maximum diagnostic pointers kept for one line's custom integer faults.
const MAX_DIAGNOSTIC_POINTERS: usize = 3;

/// Places the caller's validator names as integer fields written badly.
/// Every custom non-integer path stays in the prefix tree until the call that
/// asks about it. One call is handed at most `READER_DEPTH_LIMIT^2` path
/// segments and at most `BATCH_PATH_BYTES` of estimated path bytes, unless one
/// path is itself larger than either bound. Once the validator fails or the
/// three diagnostic pointers one line keeps are collected, later batches are
/// skipped.
fn custom_integer_places(
    validator: &dyn super::ReadValidator,
    text: &str,
    ins: &Inspection,
) -> Vec<String> {
    let hit_ids = ins.custom.hit_nodes();
    if hit_ids.is_empty() {
        return Vec::new();
    }
    let seg_budget = READER_DEPTH_LIMIT.saturating_mul(READER_DEPTH_LIMIT);
    let mut selected = Vec::new();
    let mut batch: Vec<Vec<Seg>> = Vec::new();
    let mut batch_segs = 0usize;
    let mut batch_bytes = 0usize;
    for &id in hit_ids {
        let len = ins.custom.path_len(id);
        let bytes = ins.custom.path_bytes(id);
        if !batch.is_empty()
            && (batch_segs.saturating_add(len) > seg_budget
                || batch_bytes.saturating_add(bytes) > BATCH_PATH_BYTES)
        {
            let refs: Vec<&[Seg]> = batch.iter().map(Vec::as_slice).collect();
            keep_diagnostic_pointers(&mut selected, validator.integer_places(text, &refs));
            if validator.failed() || selected.len() >= MAX_DIAGNOSTIC_POINTERS {
                return selected;
            }
            batch.clear();
            batch_segs = 0;
            batch_bytes = 0;
        }
        batch_segs = batch_segs.saturating_add(len);
        batch_bytes = batch_bytes.saturating_add(bytes);
        batch.push(ins.custom.path_at(id));
    }
    if !batch.is_empty() {
        let refs: Vec<&[Seg]> = batch.iter().map(Vec::as_slice).collect();
        keep_diagnostic_pointers(&mut selected, validator.integer_places(text, &refs));
    }
    selected
}

/// One line keeps the first three distinct pointers the validator names.
fn keep_diagnostic_pointers(selected: &mut Vec<String>, found: Vec<String>) {
    for pointer in found {
        if selected.len() == MAX_DIAGNOSTIC_POINTERS {
            break;
        }
        if !selected.contains(&pointer) {
            selected.push(pointer);
        }
    }
}

fn is_beyond_limit(ins: &Inspection) -> Option<String> {
    if ins.depth > READER_DEPTH_LIMIT {
        return Some(format!(
            "the line nests {} levels, deeper than the {READER_DEPTH_LIMIT} this reader reads; it is not invalid, only unreadable by this reader, and is kept verbatim and not returned as a record",
            ins.depth
        ));
    }
    if ins.reserved_key {
        return Some(String::from(
            "an object in the line has a key serde_json reserves: its number key, which can make this reader's build read the object as a number, or its raw-value key, which can make a build with serde_json's raw_value feature enabled read it as the JSON its string holds (serde_json checks only an object's first member name, so whether it does depends on where the key stands); the core holds back both, wherever they stand, so that every build answers alike. The line is not invalid, only unreadable by this reader, and is kept verbatim and not returned as a record",
        ));
    }
    ins.lone_surrogate.then(|| {
        String::from(
            "the line holds a surrogate escape with no partner, which this reader cannot hold in a string; it is not invalid, only unreadable by this reader, and is kept verbatim and not returned as a record",
        )
    })
}

/// The outcome of one complete line of the file `file`, numbered `n`.
///
/// The order of the checks is the one in this module's documentation.
pub fn scan_line(file: &str, n: usize, bytes: &[u8]) -> LineOutcome {
    scan_for(file, n, bytes, super::NumberProfile::Exact)
}

/// The line rules a sidecar's stored bytes are read by, under the load's integer profile.
///
/// A number a JavaScript reader cannot hold is left for the sidecar's own check, which reports
/// `NumberUnrepresentable` rather than treating the bytes as no record.
pub(super) fn scan_stored(
    file: &str,
    bytes: &[u8],
    numbers: super::NumberProfile<'_>,
) -> LineOutcome {
    scan_for(file, 1, bytes, numbers)
}

fn scan_for(file: &str, n: usize, bytes: &[u8], numbers: super::NumberProfile<'_>) -> LineOutcome {
    let (text, ins) = match text_of_object(file, n, bytes, numbers.validator().is_some()) {
        Ok(found) => found,
        Err(d) => return LineOutcome::Defect(*d),
    };
    // Spec §1.5, on the text: a repeated member name, at any depth; an integer field not written
    // as digits; and a `seq` outside the range that places a line. Such a line is invalid for
    // every reader, so it is judged before any limit of this one, whatever its depth.
    let mut why: Vec<String> = Vec::new();
    if ins.repeated_total > 0 {
        why.push(format!(
            "it repeats a member name ({}), so it states no single value",
            shown(&ins.repeated, ins.repeated_total)
        ));
    }
    let (status, pair) = pair_of(&ins);
    let custom = numbers.validator();
    let integers = integer_rules(
        &ins,
        pair.filter(|_| custom.is_none()),
        numbers.javascript(),
        &mut why,
    );
    if let Some(validator) = custom {
        let selected = custom_integer_places(validator, text, &ins);
        if !selected.is_empty() {
            why.push(format!(
                "{} is an integer field written with a fraction, an exponent or -0",
                selected.join(", ")
            ));
        }
    }
    if !why.is_empty() {
        let problem = format!(
            "invalid line: {}; quarantined and kept, never a record and never read as one value",
            why.join("; ")
        );
        let d = defect(DefectCode::Quarantined, "§1.5", file, n, problem, bytes);
        return LineOutcome::Defect(naming_its_run(d, &ins));
    }
    // Then what this reader cannot read: not invalid, since another reader may read it.
    if let Some(problem) = is_beyond_limit(&ins) {
        return LineOutcome::Defect(held_back(file, n, bytes, &ins, problem));
    }
    if numbers.javascript()
        && let Some(d) = javascript_number_defect(file, n, bytes, text, &ins)
    {
        return LineOutcome::Defect(d);
    }
    let (Some(run), Some(seq)) = (stated_run(&ins), stated_seq(&ins.hits)) else {
        let problem = String::from(
            "no usable run and seq, so the line cannot be placed in a run or deduplicated; quarantined",
        );
        let d = defect(DefectCode::NoEnvelope, "§1.3", file, n, problem, bytes);
        return LineOutcome::Defect(naming_its_run(d, &ins));
    };
    let value = match sorted_value(text) {
        Ok(value) => value,
        Err(LineError::DuplicateKey(key)) => {
            // The scan found no repeat and the parser did: the two disagree, so say so, and keep
            // the line out as the invalid line it is.
            let problem = format!(
                "invalid line: it repeats the member name {key:?}, so it states no single value; quarantined and kept, never a record"
            );
            let d = defect(DefectCode::Quarantined, "§1.5", file, n, problem, bytes);
            return LineOutcome::Defect(naming_its_run(d, &ins));
        }
        Err(e) => {
            let problem = format!(
                "this reader's parser refused it: {e}; it is not invalid, only unreadable by this reader, and is kept verbatim and not returned as a record"
            );
            return LineOutcome::Defect(held_back(file, n, bytes, &ins, problem));
        }
    };
    LineOutcome::Record(Box::new(Record {
        file: file.to_owned(),
        line: n,
        run,
        seq,
        raw: text.to_owned(),
        value,
        violations: violations_of(integers),
        pair: status,
    }))
}

/// The bounds the integers break, and the integer fields that hold `null`, in the line's order.
fn violations_of(integers: Integers<'_>) -> Vec<Violation> {
    let mut found: Vec<(usize, Violation)> = Vec::new();
    let mut at = |hit: &Hit, what: String| {
        let pointer = pointer(&hit.path);
        let order = hit.order;
        found.push((
            order,
            Violation {
                problem: format!("{pointer} {what}"),
                pointer,
            },
        ));
    };
    for (hit, min, max) in integers.ranged {
        match within(&hit.token, min, max) {
            Within::In => {}
            Within::Below => at(hit, format!("must be >= {min}")),
            Within::Above => at(hit, format!("must be <= {max}")),
        }
    }
    for hit in integers.nulls {
        at(hit, String::from("must be an integer, not null"));
    }
    found.sort_by_key(|(order, _)| *order);
    found.into_iter().map(|(_, v)| v).collect()
}

fn current_dir(env: &impl Environment) -> Result<String, ReadError> {
    env.current_dir()
        .map_err(|e| ReadError::NoCurrentDir(e.to_string()))
}

/// The run a file's name names: `<run>.jsonl` (§5).
pub(super) fn run_of_file_name(path: &str) -> Option<String> {
    let name = path.rsplit('/').next()?;
    name.strip_suffix(".jsonl")
        .filter(|run| !run.is_empty())
        .map(str::to_owned)
}

/// The lines of the file at `path`. A receipt that is gone when it is read (`NotFound`) may have
/// been moved aside by a retention pass to be checked (`write::retain`, rule 8), which gives it
/// back when it must not delete it, as when a read is in flight (rule 15): it is read under its
/// quarantine name, `.retention-<token>-<stem>.held` beside it, and failing that once more under
/// its own name, so a read loses nothing a pass set aside after the read listed it
/// (flyingrobots/parley-vous#435). A receipt the pass deleted stays `NotFound`. A history segment
/// is read once.
fn read_receipt_lines(
    fs: &impl Filesystem,
    path: &str,
    source: Source,
) -> Result<(Split, Option<String>), FsError> {
    let first = read_lines(fs, path);
    let gone = matches!(&first, Err(e) if e.kind() == FsErrorKind::NotFound);
    if !gone || source != Source::Receipt {
        return first.map(|split| (split, None));
    }
    let Some((dir, name)) = path.rsplit_once('/') else {
        return first.map(|split| (split, None));
    };
    let Some(stem) = name.strip_suffix(".jsonl") else {
        return first.map(|split| (split, None));
    };
    let dir = if dir.is_empty() { "/" } else { dir };
    if let Ok(mut names) = fs.list_dir(dir) {
        names.sort_unstable();
        for held in &names {
            let Some((token, held_stem)) = quarantined_receipt_parts(held) else {
                continue;
            };
            if held_stem != stem {
                continue;
            }
            let at = if dir == "/" {
                format!("/{held}")
            } else {
                format!("{dir}/{held}")
            };
            if let Ok(split) = read_lines(fs, &at) {
                return Ok((split, Some(token.to_owned())));
            }
        }
    }
    // Given back meanwhile, or never set aside: its own name, once more.
    read_lines(fs, path).map(|split| (split, None))
}

/// Reads one receipt file: buffers it to its newlines, takes each complete line through
/// [`scan_line`], and reports the fragment after the last newline.
///
/// `path` may be relative or hold `..`: it is resolved first, against the stated working
/// directory when `opts` has one and the environment's otherwise, and only the normalised path
/// reaches the port. A missing file or a failed read (including a partial read failure) returns
/// `Err(ReadError::Unreadable { defect, source })`, not a successful [`FileRead`] containing a
/// defect; callers that inspect only `Ok` results will miss it and must extract `defect` from the
/// error and continue with the next file.
///
/// A defect is attributed (§1.4, §1.5) to the usable run its own text names first, even when that
/// differs from the filename. When a non-held-back defect names no usable run, it is attributed to
/// the run the file's name names when that run is one the file holds, else to the only record run
/// the file holds (even when the filename names a different run), else left unattributed rather
/// than guessed. A held-back defect naming no usable run stays unattributed (`None`).
///
/// # Errors
///
/// - [`ReadError::Path`] when the path cannot be normalised.
/// - [`ReadError::NoCurrentDir`] when the path is relative and no working directory is available.
/// - [`ReadError::Unreadable`] when the file is missing or cannot be read (carrying the
///   `receipt.unreadable` or `history.unreadable` [`Defect`] and the underlying port error).
pub(super) fn read_receipt_file(
    fs: &impl Filesystem,
    env: &impl Environment,
    path: &str,
    opts: &ReadOptions,
) -> Result<FileRead, ReadError> {
    read_file_for(fs, env, path, opts, super::NumberProfile::Exact)
}

/// Resolves and normalises `path` against `cwd` (or `env.current_dir()`) without touching any
/// filesystem port. An absolute `path` needs no base, so a stated `cwd` is ignored.
pub(super) fn resolve_read_path(
    env: &impl Environment,
    cwd: Option<&str>,
    path: &str,
) -> Result<String, ReadError> {
    let base = match cwd {
        _ if path.starts_with('/') => String::from("/"),
        Some(cwd) if cwd.starts_with('/') => cwd.to_owned(),
        Some(cwd) => normalise(&current_dir(env)?, cwd).map_err(ReadError::Path)?,
        None => current_dir(env)?,
    };
    normalise(&base, path).map_err(ReadError::Path)
}

#[allow(
    clippy::too_many_lines,
    reason = "single-pass read, identity hashing, line scanning, and quarantine handling for one file"
)]
pub(super) fn read_file_for(
    fs: &impl Filesystem,
    env: &impl Environment,
    path: &str,
    opts: &ReadOptions,
    numbers: super::NumberProfile<'_>,
) -> Result<FileRead, ReadError> {
    let path = resolve_read_path(env, opts.cwd.as_deref(), path)?;
    let file_run = match opts.source {
        Source::Receipt => run_of_file_name(&path),
        Source::History => None,
    };
    let mut read = FileRead {
        path: path.clone(),
        run: file_run.clone(),
        ..FileRead::default()
    };
    let unreadable = |error: FsError, problem: String| {
        let (code, section) = match opts.source {
            Source::Receipt => (DefectCode::ReceiptUnreadable, "§5"),
            Source::History => (DefectCode::HistoryUnreadable, "§8"),
        };
        let mut d = defect(code, section, &path, 0, problem, &[]);
        d.run.clone_from(&file_run);
        ReadError::Unreadable {
            defect: Box::new(d),
            source: error,
        }
    };
    let (split, quarantine_token) = read_receipt_lines(fs, &path, opts.source).map_err(|e| {
        let problem = format!("the file could not be read ({:?})", e.kind());
        unreadable(e, problem)
    })?;
    read.quarantine_token = quarantine_token;
    read.lines = split.lines.len();
    read.identity = Some(file_identity_of(&split, opts.source));
    for line in &split.lines {
        match scan_for(&path, line.n, &line.bytes, numbers) {
            LineOutcome::Record(record) => {
                if let Some(value) = record.value.as_object() {
                    numbers.capture_order(&path, line.n, &record.raw, value);
                }
                read.records.push(*record);
            }
            LineOutcome::Defect(d) => read.defects.push(d),
        }
        // The public loader treats a scanner callback's exception as failure to read this
        // entire file. Later sources can still supply records and the read can answer.
        if let Some((message, _)) = numbers
            .validator()
            .and_then(super::ReadValidator::take_failure)
        {
            let source = match opts.source {
                Source::Receipt => "the receipt",
                Source::History => "the history segment",
            };
            let problem = format!("{source} could not be read: {message}");
            return Err(unreadable(
                FsError::new(crate::port::FsErrorKind::Other, message),
                problem,
            ));
        }
    }
    if let Some(rest) = &split.unterminated {
        let mut d = defect(
            DefectCode::Unterminated,
            "§5.4",
            &path,
            rest.n,
            String::from(
                "the final line is not newline-terminated, so it is not a line and is ignored, parseable or not",
            ),
            &rest.bytes,
        );
        // Not a line, but its text may still name the run it belonged to.
        // If a trailing UTF-8 character is truncated, scan the valid prefix;
        // invalid bytes earlier in the fragment stay unattributed.
        let prefix = match core::str::from_utf8(&rest.bytes) {
            Ok(text) => Some(text),
            Err(err) if err.error_len().is_none() => rest
                .bytes
                .get(..err.valid_up_to())
                .and_then(|head| core::str::from_utf8(head).ok()),
            Err(_) => None,
        };
        d.run = prefix
            .and_then(|text| lenient_top_level_string(text, "run"))
            .filter(|r| !r.is_empty());
        read.defects.push(d);
    }
    let runs: BTreeSet<&String> = read.records.iter().map(|r| &r.run).collect();
    read.runs = runs.iter().map(|r| (*r).clone()).collect();
    let target = match &file_run {
        Some(run) if read.runs.contains(run) => Some(run.clone()),
        _ if read.runs.len() == 1 => read.runs.first().cloned(),
        _ => None,
    };
    if let Some(target) = target {
        for d in read
            .defects
            .iter_mut()
            .filter(|d| d.run.is_none() && !d.code.is_held_back())
        {
            d.run = Some(target.clone());
        }
    }
    Ok(read)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::panic, reason = "test code fails loudly")]

    use super::{DefectCode, LineOutcome, scan_for};
    use crate::read::bundle::LoadedRecord;
    use crate::read::scan::{READER_DEPTH_LIMIT, Seg};
    use crate::read::{NumberProfile, ReadValidator, Validation};
    use alloc::string::String;
    use alloc::vec::Vec;

    struct DeepInteger;

    impl ReadValidator for DeepInteger {
        fn failed(&self) -> bool {
            false
        }
        fn integer_places(&self, _source: &str, paths: &[&[Seg]]) -> Vec<String> {
            paths
                .iter()
                .filter(|path| path.len() > 6)
                .map(|path| alloc::format!("deep:{}", path.len()))
                .collect()
        }
        fn take_captures(&self) -> Vec<crate::write::Record> {
            Vec::new()
        }
        fn validate(
            &self,
            _record: &LoadedRecord,
            _sidecar_sha: Option<&str>,
        ) -> Option<Validation> {
            None
        }
        fn take_failure(&self) -> Option<(String, Option<String>)> {
            None
        }
    }

    /// A receipt line whose `x` nests a fraction, `levels` counting the line's own object.
    fn nested_fraction(levels: usize) -> String {
        let mut inner = String::from("0.5");
        for _ in 0..levels.saturating_sub(1) {
            inner = alloc::format!("{{\"k\":{inner}}}");
        }
        alloc::format!(
            "{{\"event\":\"x\",\"t\":1,\"seq\":4,\"run\":\"01M81NYC9E28S33150VJB00001\",\"x\":{inner}}}"
        )
    }

    fn custom_code(levels: usize) -> DefectCode {
        let text = nested_fraction(levels);
        let numbers = NumberProfile::Custom {
            javascript: false,
            validator: &DeepInteger,
        };
        match scan_for("f.jsonl", 1, text.as_bytes(), numbers) {
            LineOutcome::Defect(defect) => defect.code,
            LineOutcome::Record(_) => panic!("a custom integer fraction was read as a record"),
        }
    }

    #[test]
    fn a_custom_integer_fraction_at_the_reader_limit_is_quarantined() {
        assert_eq!(custom_code(READER_DEPTH_LIMIT), DefectCode::Quarantined);
    }

    #[test]
    fn a_custom_integer_fraction_past_the_reader_limit_is_quarantined_not_held_back() {
        assert_eq!(custom_code(READER_DEPTH_LIMIT + 8), DefectCode::Quarantined);
    }

    /// Records what one `integer_places` call was handed, and still names a deep path
    /// so a custom integer fraction past the reader limit stays quarantined.
    struct RecordingInteger {
        calls: core::cell::RefCell<Vec<(usize, usize)>>,
    }

    impl ReadValidator for RecordingInteger {
        fn failed(&self) -> bool {
            false
        }
        fn integer_places(&self, _source: &str, paths: &[&[Seg]]) -> Vec<String> {
            let segments = paths.iter().map(|path| path.len()).sum();
            let longest = paths.iter().map(|path| path.len()).max().unwrap_or(0);
            self.calls.borrow_mut().push((segments, longest));
            paths
                .iter()
                .filter(|path| path.len() > READER_DEPTH_LIMIT)
                .map(|path| alloc::format!("deep:{}", path.len()))
                .collect()
        }
        fn take_captures(&self) -> Vec<crate::write::Record> {
            Vec::new()
        }
        fn validate(
            &self,
            _record: &LoadedRecord,
            _sidecar_sha: Option<&str>,
        ) -> Option<Validation> {
            None
        }
        fn take_failure(&self) -> Option<(String, Option<String>)> {
            None
        }
    }

    /// An object nested `levels` deep, with a fractional number at every level.
    fn nested_fractions(levels: usize) -> String {
        let mut inner = String::from("0.5");
        for _ in 0..levels {
            inner = alloc::format!("{{\"a\":0.5,\"k\":{inner}}}");
        }
        alloc::format!(
            "{{\"event\":\"x\",\"t\":1,\"seq\":4,\"run\":\"01M81NYC9E28S33150VJB00001\",\"x\":{inner}}}"
        )
    }

    /// A line whose only fractions sit in one shallow array, so the deep tree stays empty.
    fn shallow_fractions(count: usize) -> String {
        let mut items = String::from("0.5");
        for _ in 1..count {
            items.push_str(",0.5");
        }
        alloc::format!(
            "{{\"event\":\"x\",\"t\":1,\"seq\":4,\"run\":\"01M81NYC9E28S33150VJB00001\",\"x\":[{items}]}}"
        )
    }

    #[test]
    fn a_shallow_custom_read_still_batches_integer_places() {
        // 8,065 fractions under `x` are 16,130 path segments. None of those paths
        // is past the reader limit, so the deep tree is empty. One call that
        // carries every candidate then exceeds the square of the reader limit.
        let text = shallow_fractions(8_065);
        let validator = RecordingInteger {
            calls: core::cell::RefCell::new(Vec::new()),
        };
        let numbers = NumberProfile::Custom {
            javascript: false,
            validator: &validator,
        };
        let outcome = scan_for("f.jsonl", 1, text.as_bytes(), numbers);
        let calls = validator.calls.borrow();
        assert!(
            !calls.is_empty(),
            "the custom read never asked which places are integers"
        );
        let widest = calls.iter().map(|call| call.0).max().unwrap_or(0);
        assert!(
            widest <= READER_DEPTH_LIMIT * READER_DEPTH_LIMIT,
            "one integer_places call was handed {widest} path segments, more than the square of the reader limit"
        );
        match outcome {
            LineOutcome::Record(_) | LineOutcome::Defect(_) => {}
        }
    }

    /// Names at most three places, as the bridge does for one `integer_places` call.
    struct CappedInteger;

    impl ReadValidator for CappedInteger {
        fn failed(&self) -> bool {
            false
        }
        fn integer_places(&self, _source: &str, paths: &[&[Seg]]) -> Vec<String> {
            paths
                .iter()
                .take(3)
                .map(|path| alloc::format!("/p{}", path.len()))
                .collect()
        }
        fn take_captures(&self) -> Vec<crate::write::Record> {
            Vec::new()
        }
        fn validate(
            &self,
            _record: &LoadedRecord,
            _sidecar_sha: Option<&str>,
        ) -> Option<Validation> {
            None
        }
        fn take_failure(&self) -> Option<(String, Option<String>)> {
            None
        }
    }

    #[test]
    fn a_batched_custom_read_keeps_at_most_three_diagnostic_pointers() {
        // The bridge keeps three pointers from one call. A deep nest is asked in
        // several batches, and joining every batch's pointers grows the quarantine
        // message with the number of batches.
        let text = nested_fractions(2_000);
        let numbers = NumberProfile::Custom {
            javascript: false,
            validator: &CappedInteger,
        };
        let outcome = scan_for("f.jsonl", 1, text.as_bytes(), numbers);
        match outcome {
            LineOutcome::Defect(defect) => {
                assert_eq!(defect.code, DefectCode::Quarantined);
                let named = defect.problem.matches("/p").count();
                assert!(
                    named <= 3,
                    "the quarantine message named {named} diagnostic pointers, more than the three one line kept before batching"
                );
                assert!(
                    named > 0,
                    "the quarantine message named no diagnostic pointer"
                );
            }
            LineOutcome::Record(_) => {
                panic!("a custom integer fraction past the reader limit was read as a record")
            }
        }
    }

    #[test]
    fn a_custom_read_does_not_hand_every_deep_path_to_integer_places() {
        // Nested 2,000 levels, with a fraction at every level. Rebuilding every deep
        // path and handing that list to the callback grows with the square of the
        // depth. One call that stays within the square of the reader limit cannot
        // hold that list. A deep path still has to reach the callback, or a custom
        // integer fraction past the limit would be held back instead of quarantined.
        let text = nested_fractions(2_000);
        let validator = RecordingInteger {
            calls: core::cell::RefCell::new(Vec::new()),
        };
        let numbers = NumberProfile::Custom {
            javascript: false,
            validator: &validator,
        };
        let outcome = scan_for("f.jsonl", 1, text.as_bytes(), numbers);
        let calls = validator.calls.borrow();
        assert!(
            !calls.is_empty(),
            "the custom read never asked which places are integers"
        );
        let widest = calls.iter().map(|call| call.0).max().unwrap_or(0);
        assert!(
            widest <= READER_DEPTH_LIMIT * READER_DEPTH_LIMIT,
            "one integer_places call was handed {widest} path segments, more than the square of the reader limit"
        );
        let longest = calls.iter().map(|call| call.1).max().unwrap_or(0);
        assert!(
            longest > READER_DEPTH_LIMIT,
            "the callback never saw a path past the reader limit"
        );
        match outcome {
            LineOutcome::Defect(defect) => {
                assert_eq!(defect.code, DefectCode::Quarantined);
            }
            LineOutcome::Record(_) => {
                panic!("a custom integer fraction past the reader limit was read as a record")
            }
        }
    }

    /// Fails on the first `integer_places` call and records how many calls followed.
    struct FailingAfterFirst {
        calls: core::cell::Cell<usize>,
        failed: core::cell::Cell<bool>,
    }

    impl ReadValidator for FailingAfterFirst {
        fn failed(&self) -> bool {
            self.failed.get()
        }
        fn integer_places(&self, _source: &str, _paths: &[&[Seg]]) -> Vec<String> {
            self.calls.set(self.calls.get() + 1);
            self.failed.set(true);
            Vec::new()
        }
        fn take_captures(&self) -> Vec<crate::write::Record> {
            Vec::new()
        }
        fn validate(
            &self,
            _record: &LoadedRecord,
            _sidecar_sha: Option<&str>,
        ) -> Option<Validation> {
            None
        }
        fn take_failure(&self) -> Option<(String, Option<String>)> {
            self.failed
                .get()
                .then(|| (String::from("callback failed"), None))
        }
    }

    /// Matches only paths strictly deeper than `min_depth`, so tests can verify
    /// later batches are still consulted while fewer than three pointers have been found.
    struct DeepThresholdInteger {
        min_depth: usize,
        calls: core::cell::Cell<usize>,
    }

    impl ReadValidator for DeepThresholdInteger {
        fn failed(&self) -> bool {
            false
        }
        fn integer_places(&self, _source: &str, paths: &[&[Seg]]) -> Vec<String> {
            self.calls.set(self.calls.get() + 1);
            paths
                .iter()
                .filter(|path| path.len() > self.min_depth)
                .map(|path| alloc::format!("deep:{}", path.len()))
                .collect()
        }
        fn take_captures(&self) -> Vec<crate::write::Record> {
            Vec::new()
        }
        fn validate(
            &self,
            _record: &LoadedRecord,
            _sidecar_sha: Option<&str>,
        ) -> Option<Validation> {
            None
        }
        fn take_failure(&self) -> Option<(String, Option<String>)> {
            None
        }
    }

    #[test]
    fn a_custom_read_stops_asking_integer_places_after_the_validator_fails() {
        // A nest of 2,000 levels is asked in several batches. Once the validator has
        // failed, later batches must not be prepared. A validator that has not failed
        // and has not yet filled the three diagnostic pointers is still asked later
        // batches until three pointers are collected (or all batches finish).
        let text = nested_fractions(2_000);
        let failing = FailingAfterFirst {
            calls: core::cell::Cell::new(0),
            failed: core::cell::Cell::new(false),
        };
        let _ = scan_for(
            "f.jsonl",
            1,
            text.as_bytes(),
            NumberProfile::Custom {
                javascript: false,
                validator: &failing,
            },
        );
        assert_eq!(
            failing.calls.get(),
            1,
            "integer_places was asked {} times after the validator failed",
            failing.calls.get()
        );

        let delayed = DeepThresholdInteger {
            min_depth: 300,
            calls: core::cell::Cell::new(0),
        };
        let outcome = scan_for(
            "f.jsonl",
            1,
            text.as_bytes(),
            NumberProfile::Custom {
                javascript: false,
                validator: &delayed,
            },
        );
        assert!(
            delayed.calls.get() > 1,
            "a validator that had not failed and had fewer than three pointers was asked only once"
        );
        assert!(
            delayed.calls.get() < 10,
            "expected custom_integer_places to stop once three deep pointers were collected; made {} calls",
            delayed.calls.get()
        );
        match outcome {
            LineOutcome::Defect(defect) => {
                assert_eq!(defect.code, DefectCode::Quarantined);
                assert!(
                    defect.problem.contains("deep:301, deep:302, deep:303"),
                    "expected exact first three deep pointers in order; got {}",
                    defect.problem
                );
            }
            LineOutcome::Record(_) => panic!("expected quarantined defect"),
        }
    }

    /// Validator that records byte weight per batch and matches all provided paths.
    struct ByteRecordingInteger {
        batch_bytes: core::cell::RefCell<Vec<usize>>,
    }

    impl ReadValidator for ByteRecordingInteger {
        fn failed(&self) -> bool {
            false
        }
        fn integer_places(&self, _source: &str, paths: &[&[Seg]]) -> Vec<String> {
            let bytes: usize = paths
                .iter()
                .flat_map(|path| path.iter())
                .map(|seg| match seg {
                    Seg::Key(k) => k.len(),
                    Seg::Item(_) | Seg::Deep => 0,
                })
                .sum();
            self.batch_bytes.borrow_mut().push(bytes);
            paths
                .iter()
                .map(|path| {
                    let mut out = String::new();
                    for seg in *path {
                        out.push('/');
                        match seg {
                            Seg::Key(k) => out.push_str(k),
                            Seg::Item(i) => {
                                let _ = core::fmt::Write::write_fmt(&mut out, format_args!("{i}"));
                            }
                            Seg::Deep => out.push('?'),
                        }
                    }
                    out
                })
                .collect()
        }
        fn take_captures(&self) -> Vec<crate::write::Record> {
            Vec::new()
        }
        fn validate(
            &self,
            _record: &LoadedRecord,
            _sidecar_sha: Option<&str>,
        ) -> Option<Validation> {
            None
        }
        fn take_failure(&self) -> Option<(String, Option<String>)> {
            None
        }
    }

    #[test]
    fn a_custom_read_bounds_batch_bytes_and_stops_once_three_pointers_are_collected() {
        // Issue #819: 125 1-KiB keys x 1,000 leaf fractions at depth 126.
        // Without byte-bounded batching and stopping at the 3-pointer cap, one batch carries
        // 16 MiB (128 paths) and keeps asking remaining batches after 3 pointers are collected.
        let mut keys = Vec::with_capacity(125);
        for i in 0..125 {
            let prefix = alloc::format!("k{i:03}_");
            let pad = "a".repeat(1024 - prefix.len());
            keys.push(alloc::format!("{prefix}{pad}"));
        }
        let mut text =
            String::from(r#"{"event":"x","t":1,"seq":4,"run":"01M81NYC9E28S33150VJB00001","#);
        for (idx, key) in keys.iter().enumerate() {
            text.push('"');
            text.push_str(key);
            text.push_str("\":");
            if idx + 1 < keys.len() {
                text.push('{');
            }
        }
        text.push('[');
        for i in 0..1_000 {
            if i > 0 {
                text.push(',');
            }
            text.push_str("0.5");
        }
        text.push(']');
        for _ in 0..keys.len() {
            text.push('}');
        }
        let validator = ByteRecordingInteger {
            batch_bytes: core::cell::RefCell::new(Vec::new()),
        };
        let outcome = scan_for(
            "f.jsonl",
            1,
            text.as_bytes(),
            NumberProfile::Custom {
                javascript: false,
                validator: &validator,
            },
        );
        let batches = validator.batch_bytes.borrow();
        let widest = batches.iter().copied().max().unwrap_or(0);
        assert!(
            widest <= 1024 * 1024,
            "one integer_places batch carried {widest} key bytes, exceeding 1 MiB byte bound"
        );
        assert!(
            batches.len() <= 3,
            "expected custom_integer_places to stop once 3 pointers were collected; made {} calls",
            batches.len()
        );
        match outcome {
            LineOutcome::Defect(defect) => {
                assert_eq!(defect.code, DefectCode::Quarantined);
            }
            LineOutcome::Record(_) => panic!("expected quarantined defect"),
        }
    }

    /// A line nested one level past the reader limit, with `seq` written as `seq`.
    fn nested_seq(seq: &str) -> String {
        let levels = READER_DEPTH_LIMIT + 1;
        let k = levels - 1;
        alloc::format!(
            "{{\"event\":\"x\",\"t\":1,\"seq\":{seq},\"run\":\"01M81NYC9E28S33150VJB00001\",\"x\":{}{}}}",
            "[".repeat(k),
            "]".repeat(k)
        )
    }

    fn defect_code(outcome: LineOutcome) -> DefectCode {
        match outcome {
            LineOutcome::Defect(defect) => defect.code,
            LineOutcome::Record(_) => panic!("the line was read as a record"),
        }
    }

    #[test]
    fn a_nested_seq_outside_its_range_is_held_back_on_the_javascript_profile() {
        // Spec §1.5 makes a `seq` above 2^53-1, and a negative `seq`, invalid by the
        // line's text. The Exact profile quarantines both, nested or not. The
        // JavaScript profile, which `readReceiptFile` uses, leaves that range to a
        // later check. A nested line never reaches that check, so the depth limit
        // holds it back. A nested `1.0` is still quarantined: that spelling is
        // judged before the depth.
        let shallow_big = "{\"event\":\"x\",\"t\":1,\"seq\":9007199254740992,\"run\":\"01M81NYC9E28S33150VJB00001\"}";
        let shallow_neg =
            "{\"event\":\"x\",\"t\":1,\"seq\":-1,\"run\":\"01M81NYC9E28S33150VJB00001\"}";
        let nested_big = nested_seq("9007199254740992");
        let nested_neg = nested_seq("-1");
        let nested_frac = nested_seq("1.0");
        assert_eq!(
            defect_code(scan_for(
                "f.jsonl",
                1,
                shallow_big.as_bytes(),
                NumberProfile::JavaScript
            )),
            DefectCode::NumberUnrepresentable
        );
        assert_eq!(
            defect_code(scan_for(
                "f.jsonl",
                1,
                shallow_neg.as_bytes(),
                NumberProfile::JavaScript
            )),
            DefectCode::NoEnvelope
        );
        assert_eq!(
            defect_code(scan_for(
                "f.jsonl",
                1,
                nested_big.as_bytes(),
                NumberProfile::Exact
            )),
            DefectCode::Quarantined
        );
        assert_eq!(
            defect_code(scan_for(
                "f.jsonl",
                1,
                nested_neg.as_bytes(),
                NumberProfile::Exact
            )),
            DefectCode::Quarantined
        );
        assert_eq!(
            defect_code(scan_for(
                "f.jsonl",
                1,
                nested_big.as_bytes(),
                NumberProfile::JavaScript
            )),
            DefectCode::BeyondReaderLimit
        );
        assert_eq!(
            defect_code(scan_for(
                "f.jsonl",
                1,
                nested_neg.as_bytes(),
                NumberProfile::JavaScript
            )),
            DefectCode::BeyondReaderLimit
        );
        assert_eq!(
            defect_code(scan_for(
                "f.jsonl",
                1,
                nested_frac.as_bytes(),
                NumberProfile::JavaScript
            )),
            DefectCode::Quarantined
        );
    }

    #[test]
    fn stated_run_tracks_top_level_duplicate_run_past_diagnostic_cap_and_ignores_nested_duplicate()
    {
        let truncated_root_dup =
            br#"{"a":0,"a":1,"b":0,"b":1,"c":0,"c":1,"run":"A","run":"B","seq":1}"#;
        let d = match scan_for("f.jsonl", 1, truncated_root_dup, NumberProfile::Exact) {
            LineOutcome::Defect(d) => d,
            LineOutcome::Record(_) => panic!("expected quarantined defect"),
        };
        assert_eq!(d.code, DefectCode::Quarantined);
        assert_eq!(
            d.run, None,
            "top-level duplicate run must clear attribution even when truncated from diagnostics"
        );

        let escaped_root_dup =
            br#"{"a":0,"a":1,"b":0,"b":1,"c":0,"c":1,"run":"A","\u0072un":"B","seq":1}"#;
        let d = match scan_for("f.jsonl", 1, escaped_root_dup, NumberProfile::Exact) {
            LineOutcome::Defect(d) => d,
            LineOutcome::Record(_) => panic!("expected quarantined defect"),
        };
        assert_eq!(d.code, DefectCode::Quarantined);
        assert_eq!(
            d.run, None,
            "escaped top-level duplicate run must clear attribution even when truncated from diagnostics"
        );

        let nested_dup = br#"{"run":"B","seq":1,"x":{"run":"X","run":"Y"}}"#;
        let d = match scan_for("f.jsonl", 1, nested_dup, NumberProfile::Exact) {
            LineOutcome::Defect(d) => d,
            LineOutcome::Record(_) => panic!("expected quarantined defect"),
        };
        assert_eq!(d.code, DefectCode::Quarantined);
        assert_eq!(
            d.run.as_deref(),
            Some("B"),
            "nested duplicate run must not discard a unique top-level run"
        );
    }

    #[test]
    fn held_back_runs_expands_file_runs_once_and_keeps_named_runs() {
        use super::{Defect, FileRead, defect};

        let runs: Vec<String> = (0..500).map(|i| alloc::format!("run-{i:04}")).collect();
        let mut defects: Vec<Defect> = (0..500)
            .map(|i| {
                defect(
                    DefectCode::BeyondReaderLimit,
                    "§1.5",
                    "h.jsonl",
                    i + 1,
                    String::new(),
                    b"{}",
                )
            })
            .collect();
        let mut named = defect(
            DefectCode::BeyondReaderLimit,
            "§1.5",
            "h.jsonl",
            501,
            String::new(),
            b"{}",
        );
        named.run = Some(String::from("run-absent"));
        defects.push(named);

        let file_read = FileRead {
            path: String::from("h.jsonl"),
            run: None,
            lines: 501,
            runs: runs.clone(),
            records: Vec::new(),
            defects,
            quarantine_token: None,
            identity: None,
        };
        let mut expected = runs;
        expected.push(String::from("run-absent"));
        expected.sort();
        let mut expansions = 0_usize;
        let actual = file_read.collect_held_back_runs(|| expansions += 1);
        assert_eq!(expansions, 1, "file runs must be expanded at most once");
        assert_eq!(actual, expected);
        assert_eq!(file_read.held_back_runs(), expected);
    }
}
