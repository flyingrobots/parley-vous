//! Receipt bundles: the lines of one run, folded (spec §1.3, §5, §8).

use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use super::bounds::{MAX_INTEGER, shipped};
use super::defect::{Defect, DefectCode};
use super::file::{FileRead, LineOutcome, PairStatus, Record, Violation, scan_stored};
use super::identity::is_protocol_record;
use super::locate::Where;
use super::path::normalise;
use super::reuse::{ReuseEligibility, rule};
use super::scan::{READER_DEPTH_LIMIT, Top, inspect};
use super::validate::{UnvalidatedWhy, Validation, Validator};
use crate::digest::sha256_hex;
use crate::messages::sorted_value;
use crate::port::{Filesystem, FsErrorKind};
use crate::schema::values_equal;

/// A receipt file a run's records were read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleSource {
    /// Where it was found.
    pub kind: Where,
    /// Its normalised path.
    pub receipt: String,
}

/// A copy of a run that says it is a projection of the receipt copy (§8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Projection {
    /// The file whose copy of this run is a projection.
    pub file: String,
    /// Where that file was found.
    pub kind: Where,
    /// The transform's name, as its `parley-vous.history.transform` line states it.
    pub name: String,
    /// The SHA-256 of the transform's source, as that line states it.
    pub sha256: String,
    /// The `seq` the transform line itself took.
    pub seq: u64,
    /// The `seq` values where this copy's body differed from the record and the record was
    /// returned instead.
    pub superseded: Vec<u64>,
    /// The `seq` values a copy read elsewhere carries and this copy does not.
    pub withheld: Vec<u64>,
    /// True when no unprojected copy of the run was read.
    pub sole: bool,
}

/// What became of a `sidecar` event's stored file (§5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidecarState {
    /// The bytes are the declared ones and hold one JSON object: restored.
    Intact,
    /// Not at its path.
    Missing,
    /// The event does not say enough, or the file could not be read.
    Unreadable,
    /// The bytes do not match the declared `sha256`.
    DigestMismatch,
    /// The bytes match the digest and not the declared length.
    BytesMismatch,
    /// The path is absolute or leaves the receipt's directory; never read.
    EscapesBundle,
    /// The bytes are not one JSON object this reader reads.
    Unparseable,
    /// The stored object contains a number the consuming reader cannot return exactly.
    NumberUnrepresentable,
    /// The stored record is not the one the event expects: another run, another `seq`, no
    /// `event`, or the event itself.
    WrongRecord,
    /// Resolution was off, so nothing was established.
    Unchecked,
}

impl SidecarState {
    /// The state as a reuse reason names it (`sidecar.missing`).
    pub const fn reason(self) -> &'static str {
        match self {
            Self::Intact => "sidecar.intact",
            Self::Missing => "sidecar.missing",
            Self::Unreadable => "sidecar.unreadable",
            Self::DigestMismatch => "sidecar.digest_mismatch",
            Self::BytesMismatch => "sidecar.bytes_mismatch",
            Self::EscapesBundle => "sidecar.escapes_bundle",
            Self::NumberUnrepresentable => "sidecar.number_unrepresentable",
            Self::Unparseable => "sidecar.unparseable",
            Self::WrongRecord => "sidecar.wrong_record",
            Self::Unchecked => "sidecar.unchecked",
        }
    }
}

/// State of the `path` member on a `sidecar` record (spec §2.5 manifest membership).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum SidecarPathState {
    /// `path` was a non-empty string.
    #[default]
    Present,
    /// `path` was absent from the `sidecar` record.
    Missing,
    /// `path` was the empty string `""`.
    Empty,
    /// `path` was present but not a JSON string.
    NotString,
}

/// One `sidecar` event and what the reader found of its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidecarResolution {
    /// The `seq` of the record the sidecar holds, when the event states one.
    pub source: Option<u64>,
    /// The `seq` of the `sidecar` event itself, a record in its own right.
    pub seq: u64,
    /// The path as declared, relative to the receipt's directory.
    pub path: String,
    /// The normalised path it resolved to; `None` when it would leave the bundle.
    pub resolved: Option<String>,
    /// What was found.
    pub state: SidecarState,
    /// The declared `bytes`.
    pub declared_bytes: Option<u64>,
    /// The declared `sha256`.
    pub declared_sha256: Option<String>,
    /// The stored bytes' length and SHA-256, when they could be read.
    pub actual: Option<(u64, String)>,
    /// The bundle's record at `source` is exactly the record these verified bytes hold: no other
    /// copy of that `seq` disagreed with it or added a field to it. False unless the sidecar is
    /// intact. When false for an intact sidecar, the bundle's record is not this sidecar's payload
    /// (another copy stood, or contributed), so a caller must not present it as what the sidecar
    /// holds.
    pub matches_record: bool,
    /// This sidecar's stored record disagreed on a member it shares with a copy that stood
    /// (a `copies.disagree` defect, §1.3). False unless the sidecar is intact; a sidecar that
    /// only lacks members another copy carries does not disagree.
    pub disagrees: bool,
    /// The normalised path of the receipt file that carried this `sidecar` event.
    pub(crate) receipt_file: Option<String>,
    /// Whether the `sidecar` event stated a usable string `path`.
    pub(crate) path_state: SidecarPathState,
}

/// One event of a run: copies folded.
#[derive(Debug, Clone, PartialEq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag is a separate fact about where a record's copies came from"
)]
pub struct LoadedRecord {
    /// The run.
    pub run: String,
    /// The `seq`.
    pub seq: u64,
    /// The record's `event`, when a string.
    pub event: Option<String>,
    /// The record's `t`, when a plain integer in range.
    pub t: Option<u64>,
    /// The file the first copy came from.
    pub file: String,
    /// The first copy's line (a restored record: its `sidecar` event's line).
    pub line: usize,
    /// How many lines carried this `(run, seq)`.
    pub copies: usize,
    /// Restored from a sidecar.
    pub from_sidecar: bool,
    /// The `seq` of each `sidecar` event whose verified stored record this is: empty unless
    /// `from_sidecar`. A record restored by one event is not restored by another that names the
    /// same source and did not resolve.
    pub restored_by: Vec<u64>,
    /// Every copy came from a projection (§8).
    pub projected: bool,
    /// The transforms whose copies this body came from.
    pub projected_by: Vec<String>,
    /// The record, copies merged.
    pub value: Value,
    /// The integers of any copy that break their bounds (spec §1.5).
    pub violations: Vec<Violation>,
    /// What the core knows of the record's pair.
    pub pair: PairStatus,
    /// The run had a line held back, so this record's run is never folded into another.
    pub run_held_back: bool,
    /// Every copy of this record is the opening `history.transform` line of its own projected
    /// file, the one the loader took as that file's mark (§8): the line names the projection, not
    /// a place in the run's sequence. One ordinary copy anywhere makes it `false`.
    pub opener_only: bool,
    /// What validating the merged record found (spec §4.5, §4.6).
    pub validation: Validation,
    /// Two or more held copies of this `(run, seq)` disagreed on a shared field
    /// (`copies.disagree` or `copies.projected_disagree`): under contracts Table 3b-i the record
    /// is `not_interpreted`, whatever each copy is.
    pub copies_disagree: bool,
}

/// Everything read of one run.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Bundle {
    /// The run.
    pub run: String,
    /// The files its records were read from, in the order read.
    pub sources: Vec<BundleSource>,
    /// One record per `(run, seq)`, ascending by `seq`.
    pub records: Vec<LoadedRecord>,
    /// Its `sidecar` events, resolved.
    pub sidecars: Vec<SidecarResolution>,
    /// The copies of it that say they are projections, one note per file.
    pub projections: Vec<Projection>,
    /// The lines kept that are not records and name this run, and what was found wrong while
    /// folding: copies that disagree, sidecars that cannot be used.
    pub defects: Vec<Defect>,
    /// How many extra copies of an event were folded into one record.
    pub duplicates: usize,
    /// A newline-terminated `end` was read: the run reported termination (§5.4).
    pub terminated: bool,
    /// `end.status`, when it is a plain integer in range.
    pub status: Option<u64>,
    /// The receipt is partial: the head carries `redacted`, a `redaction` event was emitted, or
    /// `end.redacted` is true (§3.3, §5.3).
    pub redacted: bool,
    /// Whether anything in the bundle rules reuse out (§2.3, §5.3, §5.4).
    pub reuse: ReuseEligibility,
    /// Why a fold must refuse this run (owner's ruling of 2026-12-02): a line of the run was
    /// quarantined or held back, so a line is missing from its sequence and nothing says the run
    /// is the same as another. The records stay readable. A fold (slice 7b) MUST NOT fold a run
    /// whose refusals are not empty, into another or another into it.
    pub fold_refusals: Vec<FoldRefusal>,
}

/// A line that is missing from a run's sequence, which a fold must not paper over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoldRefusal {
    /// What became of the line: [`DefectCode::Quarantined`], [`DefectCode::NoEnvelope`],
    /// [`DefectCode::Unterminated`] or [`DefectCode::BeyondReaderLimit`].
    pub code: DefectCode,
    /// The file it was in.
    pub file: String,
    /// Its line.
    pub line: usize,
}

// ---- building one bundle -------------------------------------------------------------------------

/// A file read, as the bundles see it.
pub(super) struct Source<'a> {
    pub(super) kind: Where,
    pub(super) read: &'a FileRead,
    /// The indexes into `read.records` of each run's records, built once per file so a bundle
    /// does not scan every record of every file.
    pub(super) by_run: &'a BTreeMap<String, Vec<usize>>,
}

/// What a source's `parley-vous.history.transform` line says about one run's copy in it (§8).
#[derive(Clone)]
struct Transform {
    file: String,
    kind: Where,
    name: String,
    sha256: String,
    seq: u64,
    /// The line the mark is on: the opener is that line and no other of the file.
    line: usize,
}

struct Raw<'a> {
    kind: Where,
    file: &'a str,
    line: usize,
    seq: u64,
    obj: &'a Map<String, Value>,
    record: &'a Record,
    projection: Option<Transform>,
}

/// One competing copy of a `(run, seq)` occurrence retained when copies disagreed
/// (`copies.disagree` or `copies.projected_disagree`), together with its validation verdict.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CompetingCopy {
    /// The unmerged JSON object carried by this copy.
    pub(crate) value: Value,
    /// What validating this individual copy found (spec §4.5, §4.6).
    pub(crate) validation: Validation,
}

struct RawCompetingCopy {
    obj: Map<String, Value>,
    file: String,
    line: usize,
    from_sidecar: bool,
    restored_by: Option<u64>,
}

struct Held {
    base: Map<String, Value>,
    kind: Where,
    file: String,
    line: usize,
    copies: usize,
    from_sidecar: bool,
    restored_by: Vec<u64>,
    /// Original sidecar attribution of the retained first copy (before merging later copies).
    base_from_sidecar: bool,
    base_restored_by: Option<u64>,
    projected_by: Vec<String>,
    violations: Vec<Violation>,
    only_openers: bool,
    /// The file and line of the copy that supplied each retained field.
    field_at: BTreeMap<String, (String, usize)>,
    /// Unmerged competing copies of this `(run, seq)` when any competing copy differed.
    competing_copies: Vec<RawCompetingCopy>,
}

fn record_competing_copy(
    seen: &mut Held,
    obj: &Map<String, Value>,
    file: &str,
    line: usize,
    from_sidecar: bool,
    restored_by: Option<u64>,
) {
    if !seen.competing_copies.is_empty() || !objects_equal(&seen.base, obj) {
        if seen.competing_copies.is_empty() {
            seen.competing_copies.push(RawCompetingCopy {
                obj: seen.base.clone(),
                file: seen.file.clone(),
                line: seen.line,
                from_sidecar: seen.base_from_sidecar,
                restored_by: seen.base_restored_by,
            });
        }
        seen.competing_copies.push(RawCompetingCopy {
            obj: obj.clone(),
            file: file.to_owned(),
            line,
            from_sidecar,
            restored_by,
        });
    }
}

fn field_sources(
    obj: &Map<String, Value>,
    file: &str,
    line: usize,
) -> BTreeMap<String, (String, usize)> {
    obj.keys()
        .map(|key| (key.clone(), (file.to_owned(), line)))
        .collect()
}

const ENVELOPE: [&str; 6] = ["event", "t", "seq", "run", "producer", "_schema"];

fn str_of<'a>(obj: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    obj.get(key).and_then(Value::as_str)
}

/// A JSON number that is a plain integer from 0 to 2^53-1, as a `sidecar` event's `source` and
/// `bytes` are read.
pub(super) fn plain_u64(value: Option<&Value>) -> Option<u64> {
    value
        .and_then(Value::as_u64)
        .filter(|n| *n <= u64::try_from(MAX_INTEGER).unwrap_or(0))
}

fn defect(
    code: DefectCode,
    section: &'static str,
    file: &str,
    line: usize,
    run: &str,
    problem: String,
) -> Defect {
    Defect {
        code,
        section,
        file: file.to_owned(),
        line,
        problem,
        run: Some(run.to_owned()),
        seq: None,
        raw: alloc::sync::Arc::from([]),
        run_is_escaped: false,
    }
}

fn add_violations(into: &mut Vec<Violation>, from: &[Violation]) {
    for v in from {
        if !into.contains(v) {
            into.push(v.clone());
        }
    }
}

/// One copy of an event, on its way into the fold.
struct Incoming<'a> {
    obj: &'a Map<String, Value>,
    kind: Where,
    file: &'a str,
    line: usize,
    from_sidecar: bool,
    /// The `seq` of the `sidecar` event that restored this copy, when one did.
    restored_by: Option<u64>,
    projected_by: &'a [String],
    violations: &'a [Violation],
    /// This copy is the opening transform line of its own projected file.
    opener: bool,
}

/// How much of a value a defect quotes: enough to see what each copy said, not a megabyte.
const QUOTE_LIMIT: usize = 400;

fn quote(value: &Value) -> String {
    let text = value.to_string();
    if text.len() <= QUOTE_LIMIT {
        return text;
    }
    let cut = (0..=QUOTE_LIMIT)
        .rev()
        .find(|n| text.is_char_boundary(*n))
        .unwrap_or(0);
    format!(
        "{}… ({} bytes)",
        text.get(..cut).unwrap_or_default(),
        text.len()
    )
}

/// Folds a copy into the event at its `seq` (§1.3): the first copy is the record, a later copy
/// contributes the fields it alone carries, and a disagreement on a shared field is a defect of
/// the writer and not a second event. The defect says what each copy stated and which one stands;
/// the first copy in the bundle's order (see [`build_bundle`]) is the record.
fn fold(
    held: &mut BTreeMap<u64, Held>,
    seq: u64,
    run: &str,
    defects: &mut Vec<Defect>,
    copy: &Incoming<'_>,
) {
    let Some(seen) = held.get_mut(&seq) else {
        held.insert(
            seq,
            Held {
                base: copy.obj.clone(),
                kind: copy.kind,
                file: copy.file.to_owned(),
                line: copy.line,
                copies: 1,
                from_sidecar: copy.from_sidecar,
                restored_by: copy.restored_by.into_iter().collect(),
                base_from_sidecar: copy.from_sidecar,
                base_restored_by: copy.restored_by,
                projected_by: copy.projected_by.to_vec(),
                violations: copy.violations.to_vec(),
                only_openers: copy.opener,
                field_at: field_sources(copy.obj, copy.file, copy.line),
                competing_copies: Vec::new(),
            },
        );
        return;
    };
    record_competing_copy(
        seen,
        copy.obj,
        copy.file,
        copy.line,
        copy.from_sidecar,
        copy.restored_by,
    );
    seen.copies += 1;
    seen.only_openers &= copy.opener;
    seen.from_sidecar |= copy.from_sidecar;
    seen.restored_by.extend(copy.restored_by);
    add_violations(&mut seen.violations, copy.violations);
    for (key, value) in copy.obj {
        match seen.base.get(key) {
            None => {
                seen.base.insert(key.clone(), value.clone());
                seen.field_at
                    .insert(key.clone(), (copy.file.to_owned(), copy.line));
            }
            Some(have) if values_equal(have, value) => {}
            Some(have) => {
                let (stood_file, stood_line) = seen
                    .field_at
                    .get(key)
                    .map_or((seen.file.as_str(), seen.line), |(file, line)| {
                        (file.as_str(), *line)
                    });
                let mut d = defect(
                    DefectCode::CopiesDisagree,
                    "§1.3",
                    copy.file,
                    copy.line,
                    run,
                    format!(
                        "seq {seq}: copies of one event disagree on {key}: the copy at line {} of {} stands and states {}; the copy at line {} states {}, which is not used",
                        stood_line,
                        stood_file,
                        quote(have),
                        copy.line,
                        quote(value)
                    ),
                );
                d.seq = Some(seq);
                defects.push(d);
            }
        }
    }
}

fn envelope_defect(key: &str, r: &Raw<'_>, run: &str) -> Defect {
    let mut d = defect(
        DefectCode::CopiesDisagree,
        "§1.3",
        r.file,
        r.line,
        run,
        format!(
            "seq {}: a projected copy disagrees with the record on {key}, which a projection never changes",
            r.seq
        ),
    );
    d.seq = Some(r.seq);
    d
}

fn projected_disagree_defect(key: &str, r: &Raw<'_>, run: &str) -> Defect {
    let mut d = defect(
        DefectCode::CopiesProjectedDisagree,
        "§8",
        r.file,
        r.line,
        run,
        format!(
            "seq {}: two projections of one event disagree on {key}, and neither copy is the less projected one, so neither is preferred",
            r.seq
        ),
    );
    d.seq = Some(r.seq);
    d
}

fn objects_equal(a: &Map<String, Value>, b: &Map<String, Value>) -> bool {
    a.len() == b.len()
        && a.iter()
            .all(|(k, v)| b.get(k).is_some_and(|w| values_equal(v, w)))
}

/// Folds the projected copies over the records already held, and returns one note per source (§8).
///
/// Where a copy from an unprojected source is already held, that body is the record and a
/// projected copy that differs from it is *superseded*, not a writer's disagreement. A `seq` no
/// unprojected copy carries is taken from the projected copies and marked as theirs. Two projected
/// copies of one `(run, seq)` are folded in an order fixed by the transform's name, its digest and
/// the file, never the order the files were read in, and a disagreement between them is its own
/// code: neither is the less projected one.
/// Whether `r` is the opening `history.transform` line of its own projected file: the first one
/// the loader took as the file's mark, at the `seq` that mark states.
fn is_opener(r: &Raw<'_>, t: &Transform) -> bool {
    r.file == t.file
        && r.line == t.line
        && r.seq == t.seq
        && is_protocol_record(r.obj, "history.transform")
}

fn fold_projections(
    run: &str,
    raws: &[Raw<'_>],
    held: &mut BTreeMap<u64, Held>,
    defects: &mut Vec<Defect>,
    sole: bool,
) -> Vec<Projection> {
    let mut projected: Vec<&Raw<'_>> = raws.iter().filter(|r| r.projection.is_some()).collect();
    projected.sort_by(|a, b| {
        let (x, y) = (a.projection.as_ref(), b.projection.as_ref());
        let key = |t: Option<&Transform>| {
            t.map_or_else(Default::default, |t| {
                (t.name.clone(), t.sha256.clone(), t.file.clone())
            })
        };
        key(x).cmp(&key(y)).then(a.line.cmp(&b.line))
    });
    let mut notes: Vec<Projection> = Vec::new();
    for r in projected {
        let Some(t) = r.projection.as_ref() else {
            continue;
        };
        let at = notes
            .iter()
            .position(|n| n.file == t.file)
            .unwrap_or_else(|| {
                notes.push(Projection {
                    file: t.file.clone(),
                    kind: t.kind,
                    name: t.name.clone(),
                    sha256: t.sha256.clone(),
                    seq: t.seq,
                    superseded: Vec::new(),
                    withheld: Vec::new(),
                    sole,
                });
                notes.len() - 1
            });
        let Some(seen) = held.get_mut(&r.seq) else {
            held.insert(
                r.seq,
                Held {
                    base: r.obj.clone(),
                    kind: r.kind,
                    file: r.file.to_owned(),
                    line: r.line,
                    copies: 1,
                    from_sidecar: false,
                    restored_by: Vec::new(),
                    base_from_sidecar: false,
                    base_restored_by: None,
                    projected_by: vec![t.name.clone()],
                    violations: r.record.violations.clone(),
                    only_openers: is_opener(r, t),
                    field_at: field_sources(r.obj, r.file, r.line),
                    competing_copies: Vec::new(),
                },
            );
            continue;
        };
        seen.copies += 1;
        seen.only_openers &= is_opener(r, t);
        if seen.projected_by.is_empty() {
            let mut envelope_disagreed = false;
            for key in ENVELOPE {
                if let (Some(a), Some(b)) = (r.obj.get(key), seen.base.get(key))
                    && !values_equal(a, b)
                {
                    envelope_disagreed = true;
                    defects.push(envelope_defect(key, r, run));
                }
            }
            if envelope_disagreed {
                record_competing_copy(seen, r.obj, r.file, r.line, false, None);
            }
            if !objects_equal(&seen.base, r.obj)
                && let Some(note) = notes.get_mut(at)
                && !note.superseded.contains(&r.seq)
            {
                note.superseded.push(r.seq);
            }
            add_violations(&mut seen.violations, &r.record.violations);
            continue;
        }
        if !seen.projected_by.contains(&t.name) {
            seen.projected_by.push(t.name.clone());
        }
        record_competing_copy(seen, r.obj, r.file, r.line, false, None);
        for (key, value) in r.obj {
            match seen.base.get(key) {
                None => {
                    seen.base.insert(key.clone(), value.clone());
                    seen.field_at
                        .insert(key.clone(), (r.file.to_owned(), r.line));
                }
                Some(have) if values_equal(have, value) => {}
                Some(_) if ENVELOPE.contains(&key.as_str()) => {
                    defects.push(envelope_defect(key, r, run));
                }
                Some(_) => defects.push(projected_disagree_defect(key, r, run)),
            }
        }
        add_violations(&mut seen.violations, &r.record.violations);
    }
    notes
}

/// Sequences whose held copies disagreed on a shared field (Table 3b-i).
fn disagreed_seqs_of(defects: &[Defect]) -> BTreeSet<u64> {
    defects
        .iter()
        .filter(|d| {
            matches!(
                d.code,
                DefectCode::CopiesDisagree | DefectCode::CopiesProjectedDisagree
            )
        })
        .filter_map(|d| d.seq)
        .collect()
}

/// The pair a record names, as far as the core knows it.
fn pair_of_value(obj: &Map<String, Value>) -> PairStatus {
    let schema = obj.get("_schema").and_then(Value::as_object);
    let id = schema.and_then(|s| str_of(s, "id"));
    let version = schema.and_then(|s| str_of(s, "version"));
    match (id, version) {
        (Some(id), Some(version)) => {
            if shipped(id, version).is_some() {
                PairStatus::Shipped
            } else if id.starts_with("parley-vous.") {
                PairStatus::Unshipped
            } else {
                PairStatus::ToolOwned
            }
        }
        _ => PairStatus::NoSchemaRef,
    }
}

fn dir_of(file: &str) -> &str {
    match file.rsplit_once('/') {
        Some(("", _)) | None => "/",
        Some((dir, _)) => dir,
    }
}

/// The normalised path of a sidecar's file, when it stays strictly inside `dir` (§5).
fn within(dir: &str, path: &str) -> Option<String> {
    if path.starts_with('/') {
        return None;
    }
    let target = normalise(dir, path).ok()?;
    let prefix = if dir == "/" {
        String::from("/")
    } else {
        format!("{dir}/")
    };
    (target != dir && target.starts_with(&prefix)).then_some(target)
}

fn parse_stored(bytes: &[u8]) -> Option<Map<String, Value>> {
    let text = core::str::from_utf8(bytes).ok()?;
    let ins = inspect(text, false).ok()?;
    if ins.top != Top::Object
        || ins.repeated_total > 0
        || ins.depth > READER_DEPTH_LIMIT
        || ins.lone_surrogate
        || ins.reserved_key
    {
        return None;
    }
    match sorted_value(text).ok()? {
        Value::Object(map) => Some(map),
        _ => None,
    }
}

/// The canonical path and bytes of the sidecar file at `target`, which must lie strictly inside
/// the canonical `dir` once every symbolic link is resolved. The error is the state and the path
/// to report; a file outside is refused before any byte of it is read.
/// Result of reading a sidecar's verified-contained bytes.
type SidecarRead = Result<(String, Vec<u8>), (SidecarState, Option<String>)>;

/// Reads a sidecar inside `dir`, falling back to a quarantined sidecar directory matching the
/// receipt's quarantine token when the original `<stem>/<file>` is absent.
fn read_sidecar_bytes(
    fs: &impl Filesystem,
    dir: &str,
    run: &str,
    target: &str,
    quarantine_token: Option<&str>,
) -> SidecarRead {
    match read_inside(fs, dir, target) {
        Ok(found) => Ok(found),
        Err((SidecarState::Missing, resolved)) => quarantine_token
            .and_then(|tok| read_quarantined_sidecar(fs, dir, tok, run, target))
            .unwrap_or(Err((SidecarState::Missing, resolved))),
        Err(err) => Err(err),
    }
}

fn read_inside(fs: &impl Filesystem, dir: &str, target: &str) -> SidecarRead {
    let state_of = |e: &crate::port::FsError| {
        if e.kind() == FsErrorKind::NotFound {
            SidecarState::Missing
        } else {
            SidecarState::Unreadable
        }
    };
    let canonical = fs
        .canonicalize(target)
        .map_err(|e| (state_of(&e), Some(target.to_owned())))?;
    if !crate::contain::strictly_inside(fs, dir, &canonical) {
        return Err((SidecarState::EscapesBundle, None));
    }
    let meta = fs
        .metadata(&canonical)
        .map_err(|e| (state_of(&e), Some(canonical.clone())))?;
    if meta.kind() != crate::port::EntryKind::File {
        return Err((SidecarState::Unreadable, Some(canonical)));
    }
    let stored = fs
        .read(&canonical)
        .map_err(|e| (state_of(&e), Some(canonical.clone())))?;
    Ok((canonical, stored))
}

/// Whether a stored record is the one the event expects: the run's, at `source`, with an
/// `event` of its own that is not a protocol `sidecar` event (a sidecar does not store a
/// sidecar). A record of a tool's own that is named `sidecar` is an ordinary record and may be
/// stored (§5): it is accepted by what it is, not by the name of its event.
fn is_the_record(stored: &Map<String, Value>, run: &str, source: u64) -> bool {
    str_of(stored, "run") == Some(run)
        && plain_u64(stored.get("seq")) == Some(source)
        && str_of(stored, "event").is_some()
        && !is_protocol_record(stored, "sidecar")
}

/// A stored sidecar record and the integer violations its bytes carry.
type StoredRecord = (Map<String, Value>, Vec<Violation>);

/// The record a sidecar's stored bytes hold, when the receipt reader would accept them as a line.
///
/// A stored object with no usable `run` and `seq` is still returned: whether it is the record the
/// event expects is `WrongRecord`, not a failure to read the bytes.
fn stored_record(
    file: &str,
    stored: &[u8],
    numbers: super::NumberProfile<'_>,
) -> Result<StoredRecord, SidecarState> {
    match scan_stored(file, stored, numbers) {
        LineOutcome::Record(record) => match record.value {
            Value::Object(map) => Ok((map, record.violations)),
            _ => Err(SidecarState::Unparseable),
        },
        LineOutcome::Defect(defect) if defect.code == DefectCode::NumberUnrepresentable => {
            Err(SidecarState::NumberUnrepresentable)
        }
        LineOutcome::Defect(defect) if defect.code == DefectCode::NoEnvelope => {
            parse_stored(stored)
                .map(|map| (map, Vec::new()))
                .ok_or(SidecarState::Unparseable)
        }
        LineOutcome::Defect(_) => Err(SidecarState::Unparseable),
    }
}

/// Resolves one `sidecar` event against the bytes beside the receipt (§5).
///
/// The bytes are beside the receipt: an event only a history segment carries is not resolved
/// (`Unchecked`), because the segment's directory is not the receipt's. The path is resolved
/// lexically, then through the port's `canonicalize`, and the canonical file must lie under the
/// canonical receipt directory, so a symbolic link out of it is refused before any byte is read
/// and nothing of its target (length, digest) is shown.
fn sidecar_path_of(obj: &Map<String, Value>) -> (Option<String>, SidecarPathState) {
    match obj.get("path") {
        None => (None, SidecarPathState::Missing),
        Some(Value::String(s)) if s.is_empty() => (None, SidecarPathState::Empty),
        Some(Value::String(s)) => (Some(s.clone()), SidecarPathState::Present),
        Some(_) => (None, SidecarPathState::NotString),
    }
}

fn resolve_sidecar(
    fs: &impl Filesystem,
    run: &str,
    event: &SidecarEvent,
    (read, numbers): (bool, super::NumberProfile<'_>),
    quarantine_token: Option<&str>,
) -> (SidecarResolution, Option<StoredRecord>) {
    let (seq, obj) = (event.seq, &event.base);
    let source = plain_u64(obj.get("source"));
    let (path, path_state) = sidecar_path_of(obj);
    let declared_bytes = plain_u64(obj.get("bytes"));
    let declared_sha256 = str_of(obj, "sha256").map(str::to_owned);
    let at = |state: SidecarState, resolved: Option<String>, actual: Option<(u64, String)>| {
        SidecarResolution {
            source,
            seq,
            path: path.clone().unwrap_or_default(),
            resolved,
            state,
            declared_bytes,
            declared_sha256: declared_sha256.clone(),
            actual,
            matches_record: false,
            disagrees: false,
            receipt_file: Some(event.file.clone()),
            path_state,
        }
    };
    if !read {
        let resolved = (event.kind != Where::History)
            .then(|| path.as_deref().and_then(|p| within(dir_of(&event.file), p)))
            .flatten();
        return (at(SidecarState::Unchecked, resolved, None), None);
    }
    let (Some(source), Some(path), Some(sha), Some(bytes)) = (
        source,
        path.as_deref(),
        declared_sha256.as_deref(),
        declared_bytes,
    ) else {
        return (at(SidecarState::Unreadable, None, None), None);
    };
    if source == seq {
        return (at(SidecarState::WrongRecord, None, None), None);
    }
    if event.kind == Where::History {
        return (at(SidecarState::Unchecked, None, None), None);
    }
    let dir = dir_of(&event.file);
    let Some(target) = within(dir, path) else {
        return (at(SidecarState::EscapesBundle, None, None), None);
    };
    let (canonical, stored) = match read_sidecar_bytes(fs, dir, run, &target, quarantine_token) {
        Ok(found) => found,
        Err((state, resolved)) => return (at(state, resolved, None), None),
    };
    let actual = (
        u64::try_from(stored.len()).unwrap_or(u64::MAX),
        sha256_hex(&stored),
    );
    if actual.1 != sha {
        return (
            at(SidecarState::DigestMismatch, Some(canonical), Some(actual)),
            None,
        );
    }
    if actual.0 != bytes {
        return (
            at(SidecarState::BytesMismatch, Some(canonical), Some(actual)),
            None,
        );
    }
    let (map, violations) = match stored_record(&canonical, &stored, numbers) {
        Ok(found) => found,
        Err(state) => return (at(state, Some(canonical), Some(actual)), None),
    };
    if numbers.javascript()
        && core::str::from_utf8(&stored)
            .is_ok_and(|s| crate::number::unrepresentable_tokens(s).next().is_some())
    {
        return (
            at(
                SidecarState::NumberUnrepresentable,
                Some(canonical),
                Some(actual),
            ),
            None,
        );
    }
    if is_the_record(&map, run, source) {
        numbers.capture_order(
            &event.file,
            event.line,
            core::str::from_utf8(&stored).unwrap_or_default(),
            &map,
        );
        (
            at(SidecarState::Intact, Some(canonical), Some(actual)),
            Some((map, violations)),
        )
    } else {
        (
            at(SidecarState::WrongRecord, Some(canonical), Some(actual)),
            None,
        )
    }
}

fn sidecar_problem(s: &SidecarResolution) -> (DefectCode, String) {
    let source = s.source.map_or_else(String::new, |n| n.to_string());
    match s.state {
        SidecarState::Missing => (
            DefectCode::SidecarMissing,
            format!("the sidecar holding seq {source} is not at {}", s.path),
        ),
        SidecarState::DigestMismatch => (
            DefectCode::SidecarDigestMismatch,
            format!(
                "the sidecar at {} does not match its declared sha256",
                s.path
            ),
        ),
        SidecarState::BytesMismatch => (
            DefectCode::SidecarBytesMismatch,
            format!(
                "the sidecar at {} is not the declared number of bytes",
                s.path
            ),
        ),
        SidecarState::EscapesBundle => (
            DefectCode::SidecarEscapesBundle,
            format!(
                "the sidecar path {} is absolute or leaves the receipt's directory and was not read",
                s.path
            ),
        ),
        SidecarState::NumberUnrepresentable => (
            DefectCode::SidecarNumberUnrepresentable,
            format!(
                "the sidecar at {} holds a number this reader cannot represent exactly",
                s.path
            ),
        ),
        SidecarState::Unparseable => (
            DefectCode::SidecarUnparseable,
            format!(
                "the sidecar at {} is not one JSON object this reader reads, so it holds no record",
                s.path
            ),
        ),
        SidecarState::WrongRecord => (
            DefectCode::SidecarWrongRecord,
            format!(
                "the sidecar at {} holds a record that is not the one its event expects",
                s.path
            ),
        ),
        SidecarState::Unreadable | SidecarState::Intact | SidecarState::Unchecked => (
            DefectCode::SidecarUnreadable,
            String::from(
                "the sidecar event does not name a source, path, bytes and sha256, or its file could not be read",
            ),
        ),
    }
}

fn transform_of(source: &Source<'_>, run: &str) -> Option<Transform> {
    let (read, kind) = (source.read, source.kind);
    let r = source
        .by_run
        .get(run)?
        .iter()
        .filter_map(|i| read.records.get(*i))
        .find(|r| {
            r.value
                .as_object()
                .is_some_and(|m| is_protocol_record(m, "history.transform"))
        })?;
    Some(Transform {
        file: read.path.clone(),
        kind,
        name: str_of_value(&r.value, "name")
            .unwrap_or_default()
            .to_owned(),
        sha256: str_of_value(&r.value, "sha256")
            .unwrap_or_default()
            .to_owned(),
        seq: r.seq,
        line: r.line,
    })
}

fn str_of_value<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str)
}

/// Where a file is read from decides which copy is the record: the receipts (repo, then state)
/// before the history stream (§8: the receipt copy is the record).
fn rank(kind: Where) -> u8 {
    match kind {
        Where::Repo => 0,
        Where::State => 1,
        Where::History => 2,
    }
}

/// The lines of `run` in each source, with the source's projection mark (§8), and the sources
/// that hold any. The sources are taken in a fixed order, kind then path, never the order they
/// were read or named in, so which copy is the record is not an accident of reading. Only a
/// history file can be a projection.
fn gather<'a>(
    run: &str,
    sources: &'a [Source<'a>],
    detect_from_content: bool,
) -> (Vec<Raw<'a>>, Vec<BundleSource>) {
    let mut ordered: Vec<&Source<'a>> = sources.iter().collect();
    ordered.sort_by(|a, b| (rank(a.kind), &a.read.path).cmp(&(rank(b.kind), &b.read.path)));
    let mut raws = Vec::new();
    let mut found = Vec::new();
    for source in ordered {
        let transform = if detect_from_content || source.kind == Where::History {
            transform_of(source, run)
        } else {
            None
        };
        let mut any = false;
        for r in source
            .by_run
            .get(run)
            .into_iter()
            .flatten()
            .filter_map(|i| source.read.records.get(*i))
        {
            let Some(obj) = r.value.as_object() else {
                continue;
            };
            any = true;
            raws.push(Raw {
                kind: source.kind,
                file: &source.read.path,
                line: r.line,
                seq: r.seq,
                obj,
                record: r,
                projection: transform.clone(),
            });
        }
        if any {
            found.push(BundleSource {
                kind: source.kind,
                receipt: source.read.path.clone(),
            });
        }
    }
    (raws, found)
}

/// A `sidecar` event as held, before it is resolved.
struct SidecarEvent {
    seq: u64,
    kind: Where,
    file: String,
    line: usize,
    base: Map<String, Value>,
}

/// What a verified sidecar's comparison left to settle once every copy is folded: its index among
/// the resolutions, its source `seq`, how many members the record at `source` had right after
/// this sidecar's copy was folded, and whether the record then was the stored one (§1.3). No
/// stored record is kept: a copy folded later can only add a member, never change one, so the
/// record is still the stored one exactly when it still has that many members.
type Verified = (usize, u64, usize, bool);

/// Resolves every `sidecar` event held (and any plain-history `sidecar` event that no receipt
/// copy occupies, so it still produces its `Unchecked` entry), folds each record restored back in
/// at the `seq` it names (§5), and returns the resolutions and verification state. Run after receipt
/// copies and before plain history and projections: a restored record is the receipt's own, and
/// neither plain history nor a projection ever beats it.
fn read_quarantined_sidecar(
    fs: &impl Filesystem,
    dir: &str,
    token: &str,
    stem: &str,
    target: &str,
) -> Option<SidecarRead> {
    let prefix = if dir == "/" {
        format!("/{stem}/")
    } else {
        format!("{dir}/{stem}/")
    };
    let rest = target.strip_prefix(&prefix)?;
    let mut names = fs.list_dir(dir).ok()?;
    names.sort_unstable();
    for entry in names {
        if !crate::write::quarantined_sidecars_matches(&entry, token, stem, None) {
            continue;
        }
        let quarantined = if dir == "/" {
            format!("/{entry}/{rest}")
        } else {
            format!("{dir}/{entry}/{rest}")
        };
        match read_inside(fs, dir, &quarantined) {
            Ok(found) => return Some(Ok(found)),
            Err((SidecarState::Missing, _)) => {}
            Err(err) => return Some(Err(err)),
        }
    }
    None
}

/// Resolves a single `sidecar` record belonging to a specific framed receipt file, independent of
/// cross-file `(run, seq)` deduplication during bundle folding (spec §2.5).
#[allow(
    clippy::too_many_arguments,
    reason = "internal helper mirroring resolve_sidecar inputs for per-receipt evidence"
)]
pub(super) fn resolve_receipt_sidecar(
    fs: &impl Filesystem,
    run: &str,
    kind: Where,
    file: &str,
    line: usize,
    seq: u64,
    obj: &Map<String, Value>,
    read: (bool, super::NumberProfile<'_>),
    quarantine_token: Option<&str>,
) -> SidecarResolution {
    let event = SidecarEvent {
        seq,
        kind,
        file: file.to_owned(),
        line,
        base: obj.clone(),
    };
    resolve_sidecar(fs, run, &event, read, quarantine_token).0
}

fn restore_sidecars(
    fs: &impl Filesystem,
    run: &str,
    held: &mut BTreeMap<u64, Held>,
    plain_history: &[&Raw<'_>],
    defects: &mut Vec<Defect>,
    read: (bool, super::NumberProfile<'_>),
    quarantine_tokens: &BTreeMap<&str, &str>,
) -> (Vec<SidecarResolution>, Vec<Verified>) {
    let mut by_seq: BTreeMap<u64, SidecarEvent> = held
        .iter()
        .filter(|(_, e)| is_protocol_record(&e.base, "sidecar"))
        .map(|(seq, e)| {
            (
                *seq,
                SidecarEvent {
                    seq: *seq,
                    kind: e.kind,
                    file: e.file.clone(),
                    line: e.line,
                    base: e.base.clone(),
                },
            )
        })
        .collect();
    for r in plain_history {
        if !held.contains_key(&r.seq) && is_protocol_record(r.obj, "sidecar") {
            by_seq.entry(r.seq).or_insert_with(|| SidecarEvent {
                seq: r.seq,
                kind: r.kind,
                file: r.file.to_owned(),
                line: r.line,
                base: r.obj.clone(),
            });
        }
    }
    let events: Vec<SidecarEvent> = by_seq.into_values().collect();
    let mut sidecars = Vec::new();
    let mut verified = Vec::new();
    for event in events {
        let token = quarantine_tokens.get(event.file.as_str()).copied();
        let (resolution, stored) = resolve_sidecar(fs, run, &event, read, token);
        let state = resolution.state;
        let source = resolution.source;
        let problem = sidecar_problem(&resolution);
        sidecars.push(resolution);
        if state == SidecarState::Unchecked {
            continue;
        }
        if state != SidecarState::Intact {
            let mut d = defect(problem.0, "§5", &event.file, event.line, run, problem.1);
            d.seq = source;
            defects.push(d);
            continue;
        }
        if let (Some((stored, violations)), Some(source)) = (stored, source) {
            let copy = Incoming {
                obj: &stored,
                kind: event.kind,
                file: &event.file,
                line: event.line,
                from_sidecar: true,
                restored_by: Some(event.seq),
                projected_by: &[],
                opener: false,
                violations: &violations,
            };
            let before = defects.len();
            fold(held, source, run, defects, &copy);
            let disagrees = defects
                .get(before..)
                .is_some_and(|new| new.iter().any(|d| d.code == DefectCode::CopiesDisagree));
            if let Some(resolution) = sidecars.last_mut() {
                resolution.disagrees = disagrees;
            }
            let (members, same) = held.get(&source).map_or((0, false), |e| {
                (e.base.len(), objects_equal(&e.base, &stored))
            });
            verified.push((sidecars.len() - 1, source, members, same));
        }
    }
    (sidecars, verified)
}

/// Says, once every copy is folded, whether the record at each intact sidecar's `source` is
/// exactly what that sidecar stores ([`SidecarResolution::matches_record`]).
fn mark_matches(
    sidecars: &mut [SidecarResolution],
    verified: Vec<Verified>,
    held: &BTreeMap<u64, Held>,
) {
    for (index, source, members, same) in verified {
        let matches = same && held.get(&source).is_some_and(|e| e.base.len() == members);
        if let Some(resolution) = sidecars.get_mut(index) {
            resolution.matches_record = matches;
        }
    }
}

/// Says, for each projection note, which `seq` values the projection withheld: the ones read
/// elsewhere that it neither carries nor accounts for with a `sidecar` event (§5, §8).
fn mark_withheld(notes: &mut [Projection], raws: &[Raw<'_>], held: &BTreeMap<u64, Held>) {
    let known: Vec<u64> = held
        .iter()
        .filter(|(_, e)| !is_protocol_record(&e.base, "history.transform"))
        .map(|(seq, _)| *seq)
        .collect();
    for note in notes {
        let mut carried = BTreeSet::new();
        let mut stored = BTreeSet::new();
        for r in raws
            .iter()
            .filter(|r| r.projection.as_ref().is_some_and(|t| t.file == note.file))
        {
            carried.insert(r.seq);
            if is_protocol_record(r.obj, "sidecar")
                && let Some(source) = plain_u64(r.obj.get("source"))
            {
                stored.insert(source);
            }
        }
        note.withheld = known
            .iter()
            .copied()
            .filter(|seq| !carried.contains(seq) && !stored.contains(seq))
            .collect();
        note.superseded.sort_unstable();
    }
}

/// Validates each record, as merged, against the schema for its pair (§4.5), and reports what is
/// wrong as a defect of the bundle on the record's first line. An invalid record is still a
/// record; a protocol record whose validation is [`Validation::Partial`] makes its bundle
/// non-foldable under contracts Table 1a (see [`Bundle::foldable`]).
fn validate_records(
    validate: impl Fn(&LoadedRecord) -> Option<Validation>,
    run: &str,
    records: &mut [LoadedRecord],
    defects: &mut Vec<Defect>,
) {
    for r in records {
        let Some(validation) = validate(r) else {
            return;
        };
        r.validation = validation;
        let found = match &r.validation {
            Validation::Invalid { schema, errors } => Some((
                DefectCode::RecordInvalid,
                format!("{}@{}: {}", schema.id, schema.version, errors.join("; ")),
            )),
            Validation::Partial {
                schema, undecided, ..
            } if undecided.is_empty() => Some((
                DefectCode::RecordUnknownPair,
                format!(
                    "no schema for {}@{}; reported as partial, never as validated",
                    schema.id, schema.version
                ),
            )),
            Validation::Partial {
                schema, undecided, ..
            } => Some((
                DefectCode::RecordUndecided,
                format!(
                    "{}@{}: the schema holds a keyword the core could not decide ({}), and no constraint was found to fail",
                    schema.id,
                    schema.version,
                    undecided.join(", ")
                ),
            )),
            Validation::Validated { .. } | Validation::Unvalidated { .. } => None,
        };
        if let Some((code, problem)) = found {
            defects.push(defect(code, "§4.5", &r.file, r.line, run, problem));
        }
    }
}

fn validate_bundle(
    custom: Option<&dyn super::ReadValidator>,
    validator: Option<&Validator>,
    sidecars: &[SidecarResolution],
    run: &str,
    records: &mut [LoadedRecord],
    defects: &mut Vec<Defect>,
) {
    if let Some(custom) = custom {
        let digests: BTreeMap<_, _> = sidecars
            .iter()
            .filter_map(|s| Some((s.seq, s.actual.as_ref()?.1.as_str())))
            .collect();
        validate_records(
            |record| {
                custom.validate(
                    record,
                    record
                        .restored_by
                        .first()
                        .filter(|_| record.from_sidecar)
                        .and_then(|seq| digests.get(seq))
                        .copied(),
                )
            },
            run,
            records,
            defects,
        );
    } else if let Some(validator) = validator {
        validate_records(
            |record| Some(validator.validate(&record.value)),
            run,
            records,
            defects,
        );
    }
}

/// What is missing from a run's sequence: every quarantined line, the unterminated fragment and
/// every held-back line (except a blank line, which holds no event), a receipt that could not be
/// read, and a sidecar that could not be used.
fn fold_refusals_of(defects: &[Defect]) -> Vec<FoldRefusal> {
    defects
        .iter()
        .filter(|d| {
            (d.code.is_quarantine() && d.code != DefectCode::Blank)
                || d.code.is_held_back()
                || d.code.is_missing_evidence()
        })
        .map(|d| FoldRefusal {
            code: d.code,
            file: d.file.clone(),
            line: d.line,
        })
        .collect()
}

fn fold_raw(held: &mut BTreeMap<u64, Held>, run: &str, defects: &mut Vec<Defect>, r: &Raw<'_>) {
    let copy = Incoming {
        obj: r.obj,
        kind: r.kind,
        file: r.file,
        line: r.line,
        from_sidecar: false,
        restored_by: None,
        projected_by: &[],
        opener: false,
        violations: &r.record.violations,
    };
    fold(held, r.seq, run, defects, &copy);
}

fn validate_competing_copies(
    run: &str,
    raw_by_seq: Vec<(u64, Vec<RawCompetingCopy>)>,
    custom: Option<&dyn super::ReadValidator>,
    validator: Option<&Validator>,
    sidecars: &[SidecarResolution],
) -> BTreeMap<u64, Vec<CompetingCopy>> {
    let mut validated: BTreeMap<u64, Vec<CompetingCopy>> = BTreeMap::new();
    let digests: BTreeMap<u64, &str> = sidecars
        .iter()
        .filter_map(|s| Some((s.seq, s.actual.as_ref()?.1.as_str())))
        .collect();

    for (seq, raw_copies) in raw_by_seq {
        if custom.is_some_and(super::ReadValidator::failed) {
            break;
        }
        let mut out = Vec::with_capacity(raw_copies.len());
        let mut aborted = false;
        for raw in raw_copies {
            let pair = pair_of_value(&raw.obj);
            let event = str_of(&raw.obj, "event").map(str::to_owned);
            let t = plain_u64(raw.obj.get("t"));
            let value = Value::Object(raw.obj);
            let validation = if let Some(custom) = custom {
                let sidecar_sha = raw
                    .restored_by
                    .filter(|_| raw.from_sidecar)
                    .and_then(|s| digests.get(&s))
                    .copied();
                let temp = LoadedRecord {
                    run: run.to_owned(),
                    seq,
                    event,
                    t,
                    file: raw.file,
                    line: raw.line,
                    copies: 1,
                    from_sidecar: raw.from_sidecar,
                    restored_by: raw.restored_by.into_iter().collect(),
                    projected: false,
                    projected_by: Vec::new(),
                    value: value.clone(),
                    violations: Vec::new(),
                    pair,
                    run_held_back: false,
                    opener_only: false,
                    validation: Validation::Unvalidated {
                        schema: None,
                        why: UnvalidatedWhy::NoSchemaRef,
                    },
                    copies_disagree: true,
                };
                let Some(v) = custom.validate(&temp, sidecar_sha) else {
                    aborted = true;
                    break;
                };
                v
            } else if let Some(validator) = validator {
                validator.validate(&value)
            } else {
                Validation::Unvalidated {
                    schema: None,
                    why: UnvalidatedWhy::NoSchemaRef,
                }
            };
            out.push(CompetingCopy { value, validation });
        }
        if aborted {
            break;
        }
        validated.insert(seq, out);
    }
    validated
}

fn loaded_record_from_held(
    run: &str,
    seq: u64,
    e: Held,
    run_held_back: bool,
    copies_disagree: bool,
) -> LoadedRecord {
    LoadedRecord {
        run: run.to_owned(),
        seq,
        event: str_of(&e.base, "event").map(str::to_owned),
        t: plain_u64(e.base.get("t")),
        file: e.file,
        line: e.line,
        copies: e.copies,
        from_sidecar: e.from_sidecar,
        restored_by: e.restored_by,
        projected: !e.projected_by.is_empty(),
        projected_by: e.projected_by,
        violations: e.violations,
        pair: pair_of_value(&e.base),
        run_held_back,
        opener_only: e.only_openers,
        validation: Validation::Unvalidated {
            schema: None,
            why: UnvalidatedWhy::NoSchemaRef,
        },
        copies_disagree,
        value: Value::Object(e.base),
    }
}

/// Builds the bundle of `run` from the sources that hold lines of it and the defects that count
/// against it.
pub(super) fn build_bundle(
    fs: &impl Filesystem,
    run: &str,
    sources: &[Source<'_>],
    attributed: Vec<Defect>,
    read_sidecars: (bool, super::NumberProfile<'_>),
    validator: Option<&Validator>,
) -> (Bundle, BTreeMap<u64, Vec<CompetingCopy>>) {
    let mut defects = attributed;
    let (raws, bundle_sources) = gather(run, sources, read_sidecars.1.javascript());
    let mut held: BTreeMap<u64, Held> = BTreeMap::new();
    // Receipts come before history, and a projection is a view of the record: fold receipt copies
    // and restore receipt sidecars first, then fold plain history copies (keeping history as the
    // fallback where no receipt copy exists), and finally fold projections.
    let mut whole = 0_usize;
    let mut plain_history = Vec::new();
    for r in raws.iter().filter(|r| r.projection.is_none()) {
        whole += 1;
        if r.kind == Where::History {
            plain_history.push(r);
            continue;
        }
        fold_raw(&mut held, run, &mut defects, r);
    }
    let quarantine_tokens: BTreeMap<&str, &str> = sources
        .iter()
        .filter_map(|s| {
            s.read
                .quarantine_token
                .as_deref()
                .map(|tok| (s.read.path.as_str(), tok))
        })
        .collect();
    let (mut sidecars, verified) = restore_sidecars(
        fs,
        run,
        &mut held,
        &plain_history,
        &mut defects,
        read_sidecars,
        &quarantine_tokens,
    );
    let restored = verified.len();
    for r in plain_history {
        fold_raw(&mut held, run, &mut defects, r);
    }
    let mut notes = fold_projections(run, &raws, &mut held, &mut defects, whole == 0);
    mark_withheld(&mut notes, &raws, &held);
    mark_matches(&mut sidecars, verified, &held);

    let run_held_back = defects.iter().any(|d| d.code.is_held_back());
    let disagreed_seqs = disagreed_seqs_of(&defects);
    let mut raw_competing: Vec<(u64, Vec<RawCompetingCopy>)> = Vec::new();
    let mut records: Vec<LoadedRecord> = Vec::with_capacity(held.len());
    for (seq, mut e) in held {
        let copies_disagree = disagreed_seqs.contains(&seq);
        if copies_disagree && e.competing_copies.len() >= 2 {
            raw_competing.push((seq, core::mem::take(&mut e.competing_copies)));
        }
        records.push(loaded_record_from_held(
            run,
            seq,
            e,
            run_held_back,
            copies_disagree,
        ));
    }
    validate_bundle(
        read_sidecars.1.validator(),
        validator,
        &sidecars,
        run,
        &mut records,
        &mut defects,
    );
    let competing_copies = validate_competing_copies(
        run,
        raw_competing,
        read_sidecars.1.validator(),
        validator,
        &sidecars,
    );
    let fold_refusals = fold_refusals_of(&defects);
    let terminated = records.iter().any(|r| r.is_protocol("end"));
    let duplicates = (raws.len() + restored).saturating_sub(records.len());
    let mut bundle = Bundle {
        run: run.to_owned(),
        sources: bundle_sources,
        records,
        sidecars,
        projections: notes,
        defects,
        duplicates,
        terminated,
        status: None,
        redacted: false,
        reuse: ReuseEligibility::default(),
        fold_refusals,
    };
    let (status, redacted, reuse) = rule(&bundle);
    bundle.status = status;
    bundle.redacted = redacted;
    bundle.reuse = reuse;
    (bundle, competing_copies)
}

impl LoadedRecord {
    /// Whether this is the protocol's `event` record: its event is `event` and its `_schema.id`
    /// is exactly `parley-vous.<event>` (or names none), not a tool's own record that carries the
    /// event's name.
    pub fn is_protocol(&self, event: &str) -> bool {
        self.value
            .as_object()
            .is_some_and(|m| is_protocol_record(m, event))
    }
}

/// Whether `record` is a protocol record whose validation is [`Validation::Partial`] (contracts
/// Table 1a: an unshipped protocol version or undecided constraint may not be folded on).
fn is_partial_protocol_record(record: &LoadedRecord) -> bool {
    let Validation::Partial { schema, .. } = &record.validation else {
        return false;
    };
    schema.id.starts_with("parley-vous.")
        || record
            .value
            .get("_schema")
            .and_then(|s| s.get("id"))
            .and_then(Value::as_str)
            .is_some_and(|id| id.starts_with("parley-vous."))
}

impl Bundle {
    /// Whether a fold may fold this run: false when a line of it is missing from its sequence
    /// (see [`Bundle::fold_refusals`]) or when any protocol record in the bundle has
    /// [`Validation::Partial`] (contracts Table 1a).
    pub fn foldable(&self) -> bool {
        self.fold_refusals.is_empty() && !self.records.iter().any(is_partial_protocol_record)
    }

    /// The defects that are quarantined lines or fragments naming this run (wrong text).
    pub fn quarantined(&self) -> impl Iterator<Item = &Defect> {
        self.defects.iter().filter(|d| d.code.is_quarantine())
    }

    /// The lines this reader held back from this run (spec §1.5): it never folds the run.
    pub fn held_back(&self) -> impl Iterator<Item = &Defect> {
        self.defects.iter().filter(|d| d.code.is_held_back())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn make_held(event: &str, schema_id: &str) -> Held {
        let base = json!({
            "event": event,
            "_schema": { "id": schema_id, "version": "0.1" },
        })
        .as_object()
        .unwrap()
        .clone();
        Held {
            base,
            kind: Where::Repo,
            file: String::from("receipt.ndjson"),
            line: 1,
            copies: 1,
            from_sidecar: false,
            restored_by: Vec::new(),
            base_from_sidecar: false,
            base_restored_by: None,
            projected_by: Vec::new(),
            violations: Vec::new(),
            only_openers: false,
            field_at: BTreeMap::new(),
            competing_copies: Vec::new(),
        }
    }

    fn make_record(file: &str, line: usize, seq: u64, value: Value) -> Record {
        Record {
            file: String::from(file),
            line,
            run: String::from("run-1"),
            seq,
            raw: String::new(),
            value,
            violations: Vec::new(),
            pair: PairStatus::Shipped,
        }
    }

    fn make_transform(file: &str) -> Transform {
        Transform {
            file: String::from(file),
            kind: Where::History,
            name: String::from("redact"),
            sha256: String::from("00"),
            seq: 0,
            line: 1,
        }
    }

    #[test]
    fn mark_withheld_classifies_carried_stored_and_withheld_and_sorts_superseded() {
        let step =
            json!({ "event": "step", "_schema": { "id": "parley-vous.step", "version": "0.1" } });
        let held = BTreeMap::from([
            (1, make_held("step", "parley-vous.step")),
            (
                2,
                make_held("history.transform", "parley-vous.history.transform"),
            ),
            (3, make_held("step", "parley-vous.step")),
            (4, make_held("step", "parley-vous.step")),
            (5, make_held("step", "parley-vous.step")),
            (6, make_held("sidecar", "parley-vous.sidecar")),
            (7, make_held("sidecar", "example.sidecar")),
            (8, make_held("step", "parley-vous.step")),
            (9, make_held("step", "parley-vous.step")),
        ]);
        // Seq 2 is history.transform (excluded); 3 is stored by protocol sidecar (6);
        // 4 is referenced only by non-protocol sidecar (7); 5 is in projection B only;
        // 8 is carried twice in A; 9 is absent from both.

        let records = [
            make_record("history-a.ndjson", 1, 1, step.clone()),
            make_record(
                "history-a.ndjson",
                2,
                6,
                json!({
                    "event": "sidecar",
                    "source": 3,
                    "_schema": { "id": "parley-vous.sidecar", "version": "0.1" }
                }),
            ),
            make_record(
                "history-a.ndjson",
                3,
                7,
                json!({
                    "event": "sidecar",
                    "source": 4,
                    "_schema": { "id": "example.sidecar", "version": "0.1" }
                }),
            ),
            make_record("history-a.ndjson", 4, 8, step.clone()),
            make_record("history-a.ndjson", 5, 8, step.clone()),
            make_record("history-b.ndjson", 1, 5, step),
        ];

        let tx_a = make_transform("history-a.ndjson");
        let tx_b = make_transform("history-b.ndjson");
        let raws: Vec<Raw<'_>> = records
            .iter()
            .map(|rec| Raw {
                kind: Where::History,
                file: &rec.file,
                line: rec.line,
                seq: rec.seq,
                obj: rec.value.as_object().unwrap(),
                record: rec,
                projection: Some(if rec.file == "history-a.ndjson" {
                    tx_a.clone()
                } else {
                    tx_b.clone()
                }),
            })
            .collect();

        let mut notes = [
            Projection {
                file: String::from("history-a.ndjson"),
                kind: Where::History,
                name: String::from("redact"),
                sha256: String::from("00"),
                seq: 0,
                superseded: vec![8, 1, 3],
                withheld: Vec::new(),
                sole: false,
            },
            Projection {
                file: String::from("history-b.ndjson"),
                kind: Where::History,
                name: String::from("redact"),
                sha256: String::from("00"),
                seq: 0,
                superseded: vec![5, 2],
                withheld: Vec::new(),
                sole: false,
            },
        ];

        mark_withheld(&mut notes, &raws, &held);

        assert_eq!(notes[0].withheld, vec![4, 5, 9]);
        assert_eq!(notes[0].superseded, vec![1, 3, 8]);
        assert_eq!(notes[1].withheld, vec![1, 3, 4, 6, 7, 8, 9]);
        assert_eq!(notes[1].superseded, vec![2, 5]);
    }

    #[test]
    fn mark_withheld_handles_50000_carried_sequences() {
        const COUNT: u64 = 50_000;
        let step_value = json!({
            "event": "step",
            "_schema": { "id": "parley-vous.step", "version": "0.1" }
        });
        let step_obj = step_value.as_object().unwrap();

        let mut held = BTreeMap::new();
        let mut records = Vec::with_capacity(usize::try_from(COUNT).unwrap());
        for seq in 1..=COUNT {
            held.insert(seq, make_held("step", "parley-vous.step"));
            records.push(make_record(
                "history.ndjson",
                usize::try_from(seq).unwrap(),
                seq,
                step_value.clone(),
            ));
        }
        // Two extra known sequences: one stored via sidecar, one withheld.
        let stored_seq = COUNT + 1;
        let withheld_seq = COUNT + 2;
        let sidecar_seq = COUNT + 3;
        held.insert(stored_seq, make_held("step", "parley-vous.step"));
        held.insert(withheld_seq, make_held("step", "parley-vous.step"));
        held.insert(sidecar_seq, make_held("sidecar", "parley-vous.sidecar"));
        records.push(make_record(
            "history.ndjson",
            usize::try_from(sidecar_seq).unwrap(),
            sidecar_seq,
            json!({
                "event": "sidecar",
                "source": stored_seq,
                "_schema": { "id": "parley-vous.sidecar", "version": "0.1" }
            }),
        ));

        let tx = make_transform("history.ndjson");
        let raws: Vec<Raw<'_>> = records
            .iter()
            .map(|rec| Raw {
                kind: Where::History,
                file: &rec.file,
                line: rec.line,
                seq: rec.seq,
                obj: if rec.seq == sidecar_seq {
                    rec.value.as_object().unwrap()
                } else {
                    step_obj
                },
                record: rec,
                projection: Some(tx.clone()),
            })
            .collect();

        let mut notes = vec![Projection {
            file: String::from("history.ndjson"),
            kind: Where::History,
            name: String::from("redact"),
            sha256: String::from("00"),
            seq: 0,
            superseded: Vec::new(),
            withheld: Vec::new(),
            sole: false,
        }];

        mark_withheld(&mut notes, &raws, &held);

        assert_eq!(notes[0].withheld, vec![withheld_seq]);
    }

    #[test]
    fn competing_copy_preserves_inline_base_attribution_after_identical_sidecar_copy() {
        let base_val = json!({
            "event": "step",
            "value": "a",
            "_schema": { "id": "parley-vous.step", "version": "1.0.0" }
        });
        let diff_val = json!({
            "event": "step",
            "value": "b",
            "_schema": { "id": "parley-vous.step", "version": "1.0.0" }
        });
        let base_obj = base_val.as_object().unwrap();
        let diff_obj = diff_val.as_object().unwrap();

        let mut held = BTreeMap::new();
        let mut defects = Vec::new();

        // 1. Inline base copy
        fold(
            &mut held,
            1,
            "run1",
            &mut defects,
            &Incoming {
                obj: base_obj,
                kind: Where::Repo,
                file: "inline.jsonl",
                line: 1,
                from_sidecar: false,
                restored_by: None,
                projected_by: &[],
                violations: &[],
                opener: false,
            },
        );
        // 2. Identical sidecar-restored copy (updates merged Held flags)
        fold(
            &mut held,
            1,
            "run1",
            &mut defects,
            &Incoming {
                obj: base_obj,
                kind: Where::History,
                file: "sidecar.jsonl",
                line: 2,
                from_sidecar: true,
                restored_by: Some(10),
                projected_by: &[],
                violations: &[],
                opener: false,
            },
        );
        // 3. Differing copy (triggers competing_copies initialization)
        fold(
            &mut held,
            1,
            "run1",
            &mut defects,
            &Incoming {
                obj: diff_obj,
                kind: Where::History,
                file: "diff.jsonl",
                line: 3,
                from_sidecar: false,
                restored_by: None,
                projected_by: &[],
                violations: &[],
                opener: false,
            },
        );

        let entry = &held[&1];
        assert!(entry.from_sidecar);
        assert_eq!(entry.restored_by, vec![10]);
        assert_eq!(entry.competing_copies.len(), 2);
        // Retained copy 0 must keep its original inline attribution, not sidecar seq 10.
        assert_eq!(entry.competing_copies[0].file, "inline.jsonl");
        assert_eq!(entry.competing_copies[0].line, 1);
        assert!(!entry.competing_copies[0].from_sidecar);
        assert_eq!(entry.competing_copies[0].restored_by, None);
        assert_eq!(entry.competing_copies[1].file, "diff.jsonl");
        assert_eq!(entry.competing_copies[1].line, 3);
    }
}
