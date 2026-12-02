//! Receipt bundles: the lines of one run, folded (spec §1.3, §5, §8).

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::Value;

use super::defect::Defect;
use super::file::{PairStatus, Violation};
use super::locate::Where;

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
    /// Resolution was off, so nothing was established.
    Unchecked,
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
}

/// One event of a run: copies folded.
#[derive(Debug, Clone, PartialEq)]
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
}
