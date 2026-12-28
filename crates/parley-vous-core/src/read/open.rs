//! This module owns the drill-down (spec §9, informative; flyingrobots/parley#51): opening records
//! in full by `(run, seq)`, the identity a `parley-vous.lens` names them by.
//!
//! A digest names records and holds none of them, because §9 keeps an answer small and "projecting
//! down is cheap, expanding back up may be impossible within a budget". The drill-down is the way
//! back up. Its rules:
//!
//! 1. **A drill-down is a recorded read.** It states an asker, a view and a window, as any read
//!    does, and at least one well-formed id; [`plan_open`] refuses it otherwise, touching no port.
//!    Accepted, [`open_records`] records it through the core's writer as a run of its own whose
//!    `parley-vous.query` record names the ids in `records`, so the store learns which records
//!    were opened as well as which questions were asked. The view and the window are recorded and
//!    select nothing: an id opens by identity whatever its `t`.
//! 2. **One outcome per id asked, in the order asked, never a failure of the whole read.** An id is
//!    [`OpenOutcomeKind::Opened`], or [`OpenOutcomeKind::SidecarUnavailable`] when it is a `sidecar`
//!    event or the record one stores and the stored bytes were not established intact, or
//!    [`OpenOutcomeKind::RunNotFound`] / [`OpenOutcomeKind::SeqNotFound`] when half of it does not
//!    resolve, or [`OpenOutcomeKind::OverBudget`] past `budget.bytes`. One broken id does not lose
//!    the others, and an id asked twice is answered twice.
//! 3. **The loader's rulings travel with the record.** Every id whose run resolved carries its
//!    bundle's [`Ruling`], so a record whose bundle is unavailable for reuse still opens, and says
//!    so (§2.3, §5.4): the failed run's `error` is usually the record a reader most needs.
//! 4. **A byte bound cuts whole records.** `budget.bytes`, when stated, is spent in the order asked
//!    on what each opened outcome returns ([`Opened::cost`]); an id that does not fit in what
//!    remains is `over_budget`, with its size and no part of its contents, and a later id that fits
//!    still opens. The bound is inclusive, and an outcome that returns no contents costs nothing.
//!
//! A sidecar's contents are checked by the loader, which compares the stored bytes with the
//! declared `bytes` and `sha256` before it restores the record (§5); the drill-down reports the
//! loader's [`SidecarResolution`] and reads nothing a second time. A record restored from a
//! sidecar opens with the sidecar that restored it ([`LoadedRecord::restored_by`]); a `sidecar`
//! event opened by its own `seq` brings the record it stores only when the bundle's record at its
//! source is exactly that record ([`SidecarResolution::matches_record`]).
//!
//! `budget.ms` is the read's deadline (`budget.rs`, flyingrobots/parley#71): measured from the call,
//! checked after the load and after the ids are opened. A drill-down past it declines with the
//! read's `query.over_budget` and opens nothing ([`OpenOutcome::Declined`]): opening some ids and
//! not others by the clock would make an id's outcome depend on how busy the machine was.

use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value, json};

use super::answer::{Pinned, QueryError, QueryId, QueryOptions};
use super::budget::{BudgetDecline, BudgetPhase, Deadline, Over, decline};
use super::bundle::{LoadedRecord, SidecarResolution, SidecarState, plain_u64};
use super::defect::Defect;
use super::direct::{Resolution, load_runs_admitted};
use super::load::{Load, LoadOptions};
use super::locate::{LocateOptions, resolve_cwd};
use super::query::{
    AcceptedQuery, AskerRequest, BudgetRequest, QueryRefusal, QueryRequest, RefusalCode,
    RefusalField, WindowRequest, bounded_integer, plan_query,
};
use super::recorded::{
    Ports, detail, load_failed, query_message, settle, start_run_as, unplaceable,
};
use super::respond::decline_on_run;
use super::retention::{expiry, retain_reads};
use super::reuse::{Lookup, Ruling};
use crate::messages::{Page, RecordId, SchemaRef};
use crate::port::{Clock, Environment, Filesystem, Randomness, Streams};
use crate::write::{Record, Route, Run};

/// One id as the caller states it: a `run` and a `seq`, either possibly absent, and `seq` a JSON
/// value so that a fraction or a negative number is refused rather than rejected by a type.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RecordRequest {
    /// The run the record belongs to: non-empty.
    pub run: Option<String>,
    /// The record's `seq`: an integer from 0 to 2^53-1.
    pub seq: Option<Value>,
}

/// The bounds a drill-down may state. Its record bound is the ids themselves, so there is none to
/// state here.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OpenBudgetRequest {
    /// The most bytes the opened records may occupy together ([`Opened::cost`]).
    pub bytes: Option<Value>,
    /// The most milliseconds the drill-down may spend.
    pub ms: Option<Value>,
}

/// What a caller asks.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OpenRequest {
    /// Who the drill-down is for.
    pub asker: Option<AskerRequest>,
    /// One of the five view tokens: recorded, and selects nothing.
    pub view: Option<String>,
    /// The stretch of history the caller was reading: recorded, and selects nothing.
    pub window: Option<WindowRequest>,
    /// Free text, recorded and never parsed.
    pub note: Option<String>,
    /// The records to open, in the order asked, as a `parley-vous.lens` names them.
    pub records: Option<Vec<RecordRequest>>,
    /// Optional bounds.
    pub budget: Option<OpenBudgetRequest>,
}

/// A record named by its identity.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RecordKey {
    /// The run.
    pub run: String,
    /// The `seq` within it.
    pub seq: u64,
}

/// Why a drill-down was refused: a read's own code, or one of the drill-down's two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenRefusalCode {
    /// A refusal the read's own rules give ([`plan_query`]).
    Query(RefusalCode),
    /// `open.records_missing`: no ids, or an empty list.
    RecordsMissing,
    /// `open.records_invalid`: an id without a non-empty `run` and a `seq` from 0 to 2^53-1.
    RecordsInvalid,
}

impl OpenRefusalCode {
    /// The code as text.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Query(code) => code.as_str(),
            Self::RecordsMissing => "open.records_missing",
            Self::RecordsInvalid => "open.records_invalid",
        }
    }
}

/// The field of the request a refusal is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenRefusalField {
    /// A field a read has too.
    Query(RefusalField),
    /// `records`.
    Records,
}

/// Why a drill-down was refused, with §6's fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenRefusal {
    /// The stable code.
    pub code: OpenRefusalCode,
    /// The field it is about.
    pub field: OpenRefusalField,
    /// What is wrong.
    pub problem: String,
    /// What to do instead.
    pub remedy: String,
    /// What it is measured against.
    pub section: &'static str,
}

impl From<QueryRefusal> for OpenRefusal {
    fn from(r: QueryRefusal) -> Self {
        Self {
            code: OpenRefusalCode::Query(r.code),
            field: OpenRefusalField::Query(r.field),
            problem: r.problem,
            remedy: r.remedy,
            section: r.section,
        }
    }
}

/// A drill-down that stated everything it had to. Made only by [`plan_open`].
#[derive(Debug, Clone, PartialEq)]
pub struct AcceptedOpen {
    query: AcceptedQuery,
    records: Vec<RecordKey>,
}

impl AcceptedOpen {
    /// The read it is recorded as: the asker, the view, the window, the note, and the budget, whose
    /// `records` is the number of ids asked.
    pub fn query(&self) -> &AcceptedQuery {
        &self.query
    }
    /// The ids, in the order asked, exactly as recorded.
    pub fn records(&self) -> &[RecordKey] {
        &self.records
    }
}

/// Accepts a drill-down or refuses it, naming every refusal at once: the read's own, in its order,
/// then the drill-down's for the ids. Pure: it reads, writes and records nothing.
///
/// The record bound is the ids: `budget.records` is the number asked. `budget.bytes` and
/// `budget.ms` are held to a read's rule for a bound (an integer from 1 to 2^53-1).
///
/// # Errors
///
/// Every [`OpenRefusal`] the request earns.
pub fn plan_open(request: &OpenRequest) -> Result<AcceptedOpen, Vec<OpenRefusal>> {
    let ids = request.records.as_deref().unwrap_or_default();
    let asked = u64::try_from(ids.len()).unwrap_or(u64::MAX).max(1);
    let budget = request.budget.clone().unwrap_or_default();
    let planned = plan_query(&QueryRequest {
        asker: request.asker.clone(),
        view: request.view.clone(),
        window: request.window.clone(),
        note: request.note.clone(),
        budget: Some(BudgetRequest {
            records: Some(json!(asked)),
            bytes: budget.bytes,
            ms: budget.ms,
        }),
        fold: None,
    });
    let (query, mut refusals) = match planned {
        Ok(query) => (Some(query), Vec::new()),
        Err(refusals) => (None, refusals.into_iter().map(OpenRefusal::from).collect()),
    };
    let keys: Option<Vec<RecordKey>> = ids.iter().map(key).collect();
    if ids.is_empty() {
        refusals.push(OpenRefusal {
            code: OpenRefusalCode::RecordsMissing,
            field: OpenRefusalField::Records,
            problem: String::from("the drill-down names no records to open"),
            remedy: String::from(
                "name at least one record by (run, seq), as a parley-vous.lens names them in its records",
            ),
            section: "§9",
        });
    } else if keys.is_none() {
        refusals.push(OpenRefusal {
            code: OpenRefusalCode::RecordsInvalid,
            field: OpenRefusalField::Records,
            problem: String::from(
                "a record is not named by a non-empty run and an integer seq from 0 to 2^53-1",
            ),
            remedy: String::from(
                "name each record as {run, seq}, exactly as a parley-vous.lens carries it",
            ),
            section: "§1.3",
        });
    }
    match (query, keys) {
        (Some(query), Some(records)) if refusals.is_empty() => Ok(AcceptedOpen { query, records }),
        _ => Err(refusals),
    }
}

fn key(id: &RecordRequest) -> Option<RecordKey> {
    let run = id.run.clone().filter(|r| !r.is_empty())?;
    let seq = u64::try_from(bounded_integer(id.seq.as_ref()?, 0)?).ok()?;
    Some(RecordKey { run, seq })
}

/// What became of one id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenOutcomeKind {
    /// `opened`: the record, in full.
    Opened,
    /// `over_budget`: it did not fit in what remained of `budget.bytes`.
    OverBudget,
    /// `sidecar_unavailable`: a sidecar involved was not established intact.
    SidecarUnavailable,
    /// `run_not_found`.
    RunNotFound,
    /// `seq_not_found`.
    SeqNotFound,
}

impl OpenOutcomeKind {
    /// The outcome as text.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Opened => "opened",
            Self::OverBudget => "over_budget",
            Self::SidecarUnavailable => "sidecar_unavailable",
            Self::RunNotFound => "run_not_found",
            Self::SeqNotFound => "seq_not_found",
        }
    }
}

/// One id's outcome.
#[derive(Debug, Clone, PartialEq)]
pub struct Opened {
    /// The id, as asked.
    pub id: RecordKey,
    /// What became of it.
    pub outcome: OpenOutcomeKind,
    /// The record at that `(run, seq)`, in full, when the outcome returns one. For
    /// `sidecar_unavailable` it is the `sidecar` event and nothing more: the contents it stands
    /// for are not claimed.
    pub record: Option<LoadedRecord>,
    /// When the id names a `sidecar` event whose stored bytes are intact: the record it holds.
    pub held: Option<LoadedRecord>,
    /// The sidecar involved, when the id is one or is the record one stores.
    pub sidecar: Option<SidecarResolution>,
    /// For `over_budget`: what the record would have cost ([`Opened::cost`]).
    pub bytes: Option<u64>,
    /// The rulings of the id's bundle, whenever its run resolved.
    pub bundle: Option<Ruling>,
    /// For any outcome but `opened`: what went wrong.
    pub problem: Option<String>,
    /// For any outcome but `opened`: what a caller can do about it.
    pub remedy: Option<String>,
}

impl Opened {
    /// What this outcome occupies against `budget.bytes`: for `opened`, [`record_bytes`] of the
    /// record and of the record it holds, so a record stored in a sidecar is sized by its contents
    /// and opening the `sidecar` event is no way past the bound; nothing for an outcome that returns
    /// no contents.
    pub fn cost(&self) -> u64 {
        if self.outcome != OpenOutcomeKind::Opened {
            return 0;
        }
        self.record
            .iter()
            .chain(self.held.iter())
            .map(record_bytes)
            .fold(0, u64::saturating_add)
    }

    fn failed(id: &RecordKey, outcome: OpenOutcomeKind, problem: String, remedy: &str) -> Self {
        Self {
            id: id.clone(),
            outcome,
            record: None,
            held: None,
            sidecar: None,
            bytes: None,
            bundle: None,
            problem: Some(problem),
            remedy: Some(String::from(remedy)),
        }
    }
}

/// A record's size as the drill-down returns it: the length in UTF-8 bytes of its JSON as the core
/// renders it, compact. A number is rendered from its value as read, not copied from the line, so
/// `1E2` renders, and costs, as `1e+2`. A digest's size is its rendered line too.
pub fn record_bytes(record: &LoadedRecord) -> u64 {
    serde_json::to_string(&record.value)
        .map_or(0, |text| u64::try_from(text.len()).unwrap_or(u64::MAX))
}

/// One id resolved against a load, borrowing from it: nothing is copied until the byte bound has
/// said the outcome is returned.
struct Found<'l> {
    outcome: OpenOutcomeKind,
    record: Option<&'l LoadedRecord>,
    held: Option<&'l LoadedRecord>,
    sidecar: Option<Cow<'l, SidecarResolution>>,
    bundle: Option<Ruling>,
    problem: Option<String>,
    remedy: Option<String>,
}

impl<'l> Found<'l> {
    fn failed(outcome: OpenOutcomeKind, problem: String, remedy: &str) -> Self {
        Self {
            outcome,
            record: None,
            held: None,
            sidecar: None,
            bundle: None,
            problem: Some(problem),
            remedy: Some(String::from(remedy)),
        }
    }

    fn opened(record: &'l LoadedRecord, bundle: Ruling) -> Self {
        Self {
            outcome: OpenOutcomeKind::Opened,
            record: Some(record),
            held: None,
            sidecar: None,
            bundle: Some(bundle),
            problem: None,
            remedy: None,
        }
    }

    fn with_sidecar(mut self, sidecar: SidecarResolution) -> Self {
        self.sidecar = Some(Cow::Owned(sidecar));
        self
    }

    /// [`Opened::cost`], each record rendered once however often it is asked for.
    fn cost(
        &self,
        rendered: &mut BTreeMap<(&'l str, u64), u64>,
        numbers: super::NumberProfile<'_>,
    ) -> u64 {
        if self.outcome != OpenOutcomeKind::Opened {
            return 0;
        }
        self.record
            .iter()
            .chain(self.held.iter())
            .map(|r| {
                *rendered.entry((r.run.as_str(), r.seq)).or_insert_with(|| {
                    if numbers.javascript() {
                        super::javascript::record_bytes(r)
                    } else {
                        record_bytes(r)
                    }
                })
            })
            .fold(0, u64::saturating_add)
    }

    /// The outcome, its records copied out of the load.
    fn into_opened(self, id: &RecordKey) -> Opened {
        Opened {
            id: id.clone(),
            outcome: self.outcome,
            record: self.record.cloned(),
            held: self.held.cloned(),
            sidecar: self.sidecar.map(Cow::into_owned),
            bytes: None,
            bundle: self.bundle,
            problem: self.problem,
            remedy: self.remedy,
        }
    }
}

/// Resolves one id against a load. Pure over the load: it reads nothing further. `own_run` is the
/// drill-down's own run, which it does not answer with.
pub fn open_one(load: &Load, own_run: &str, id: &RecordKey) -> Opened {
    resolve(load, own_run, id, &mut BTreeMap::new()).into_opened(id)
}

fn resolve<'l>(
    load: &'l Load,
    own_run: &str,
    id: &RecordKey,
    index: &mut BTreeMap<&'l str, Unresolved<'l>>,
) -> Found<'l> {
    if id.run == own_run {
        return Found::failed(
            OpenOutcomeKind::RunNotFound,
            format!(
                "run {} is this drill-down's own, which a read does not answer with",
                id.run
            ),
            "open it from the next read, once this one has ended",
        );
    }
    let Some(bundle) = load.bundles.iter().find(|b| b.run == id.run) else {
        // A run known only by a line this reader held back has no bundle; the load still finds
        // its line by its place, and rules the run out of reuse.
        if let Lookup::SeqNotFound { held_back } = load.lookup(&id.run, id.seq) {
            let mut out = seq_not_found(id, held_back);
            out.bundle = load.reuse_of(&id.run).map(|reuse| Ruling {
                reuse,
                ..Ruling::default()
            });
            return out;
        }
        // A read that reader retention expired is unavailable evidence, said so, never silently
        // missing (flyingrobots/parley-vous#435).
        if let Some(expired) = expiry(load, &id.run) {
            return Found::failed(
                OpenOutcomeKind::RunNotFound,
                expired.problem(&id.run),
                expired.remedy(),
            );
        }
        return Found::failed(
            OpenOutcomeKind::RunNotFound,
            format!(
                "no receipt in either location, nor any history segment read, holds run {}",
                id.run
            ),
            "check the working directory the read was made against, and the history segments named: receipts are found under the initial working directory of the run that wrote them (§5)",
        );
    };
    let ruling = bundle.ruling();
    let record_at = |seq: u64| bundle.records.iter().find(|r| r.seq == seq);
    // The id is a `sidecar` event: the pointer's own outcome, whatever other events name its source.
    if let Some(pointer) = bundle.sidecars.iter().find(|s| s.seq == id.seq) {
        return open_pointer(pointer, record_at(pointer.seq), record_at, ruling);
    }
    // A `sidecar` event the loader resolved no file for: one only a projected history copy holds
    // (§8), whose segment never carries the stored bytes. Opened by its own seq or by its source,
    // it is unchecked, never a plain record nor a missing one.
    let unresolved = index.entry(bundle.run.as_str()).or_insert_with(|| {
        unresolved_pointers(bundle.records.iter(), bundle.sidecars.iter().map(|s| s.seq))
    });
    if let Some(pointer) = unresolved.by_seq.get(&Seq(id.seq)) {
        return unresolved_pointer(pointer, ruling);
    }
    let record = record_at(id.seq);
    // The record a sidecar restored opens with a sidecar that restored it and whose payload it is
    // (its provenance), even when another event naming the same source did not resolve. When
    // another copy stood or added to it, no sidecar stores this record, and none is named.
    if let Some(record) = record.filter(|r| r.from_sidecar) {
        let restorer = bundle.sidecars.iter().find(|s| {
            s.state == SidecarState::Intact
                && s.matches_record
                && record.restored_by.contains(&s.seq)
        });
        return Found {
            sidecar: restorer.map(Cow::Borrowed),
            ..Found::opened(record, ruling)
        };
    }
    // No sidecar restored it: one that was to hold it and is not intact is the outcome, and the
    // pointer is its stand-in (§5), so it is what is returned; the contents are not claimed.
    if let Some(sidecar) = bundle
        .sidecars
        .iter()
        .find(|s| s.source == Some(id.seq) && s.state != SidecarState::Intact)
    {
        return Found {
            record: record_at(sidecar.seq),
            sidecar: Some(Cow::Borrowed(sidecar)),
            bundle: Some(ruling),
            ..Found::failed(
                OpenOutcomeKind::SidecarUnavailable,
                sidecar_problem(sidecar),
                sidecar_remedy(sidecar.state),
            )
        };
    }
    let Some(record) = record else {
        // Absent from every whole copy: a projected sidecar event that names it stands in for it.
        if let Some(pointer) = unresolved.by_source.get(&Seq(id.seq)) {
            return unresolved_pointer(pointer, ruling);
        }
        let held_back = bundle
            .defects
            .iter()
            .find(|d| d.code.is_held_back() && d.seq == Some(id.seq));
        let mut out = seq_not_found(id, held_back);
        out.bundle = Some(ruling);
        return out;
    };
    Found::opened(record, ruling)
}

/// A `sidecar` event opened by its own `seq`. Intact, it brings the record it stores, but only
/// when the bundle's record at its source is exactly that record: when another copy stood or
/// added a field, the bundle's record is not this sidecar's payload and is not shown as it.
fn open_pointer<'l>(
    pointer: &'l SidecarResolution,
    record: Option<&'l LoadedRecord>,
    record_at: impl Fn(u64) -> Option<&'l LoadedRecord>,
    ruling: Ruling,
) -> Found<'l> {
    if pointer.state != SidecarState::Intact {
        return Found {
            record,
            sidecar: Some(Cow::Borrowed(pointer)),
            bundle: Some(ruling),
            ..Found::failed(
                OpenOutcomeKind::SidecarUnavailable,
                sidecar_problem(pointer),
                sidecar_remedy(pointer.state),
            )
        };
    }
    let Some(record) = record else {
        // An intact sidecar's event is a record of its bundle; this is not reached by a load.
        return Found {
            sidecar: Some(Cow::Borrowed(pointer)),
            bundle: Some(ruling),
            ..Found::failed(
                OpenOutcomeKind::SeqNotFound,
                format!(
                    "the sidecar event at seq {} is not a record of its run",
                    pointer.seq
                ),
                "load the bundle again",
            )
        };
    };
    let source = pointer.source.unwrap_or_default();
    if !pointer.matches_record {
        let file = pointer.resolved.as_deref().unwrap_or(&pointer.path);
        let (why, remedy) = if pointer.disagrees {
            (
                "another copy of that seq disagrees with it and stands",
                format!(
                    "open seq {source} for the record the reader kept and see the bundle's copies.disagree defect for that seq; the sidecar's verified bytes are at {file}"
                ),
            )
        } else {
            (
                "another copy of that seq carries members it does not store",
                format!(
                    "open seq {source} for the record the reader kept; the sidecar's verified bytes are at {file}"
                ),
            )
        };
        return Found {
            sidecar: Some(Cow::Borrowed(pointer)),
            problem: Some(format!(
                "the sidecar at {} is intact, but the run's record at seq {source} is not the record it stores: {why}, so that record is not returned as this sidecar's contents",
                pointer.path
            )),
            remedy: Some(remedy),
            ..Found::opened(record, ruling)
        };
    }
    Found {
        held: record_at(source),
        sidecar: Some(Cow::Borrowed(pointer)),
        ..Found::opened(record, ruling)
    }
}

/// The outcome of an id that is, or names the source of, a `sidecar` event with no resolution:
/// `sidecar_unavailable`, the event itself as the record, and an `unchecked` resolution built from
/// what the event declares, with nothing resolved and nothing read.
/// The `sidecar` events of a bundle the loader resolved no file for, by their own `seq` and by the
/// source each declares (the first for a source).
struct Unresolved<'l> {
    by_seq: BTreeMap<Seq, &'l LoadedRecord>,
    by_source: BTreeMap<Seq, &'l LoadedRecord>,
}

/// A `seq` as the index of unresolved sidecar events keys it. Every comparison of two is counted
/// in the unit tests (the `tally` module), so a test can bound the work an index does however it is
/// written: a lookup in a set, or a scan of one.
#[derive(Debug, Clone, Copy)]
struct Seq(u64);

impl PartialEq for Seq {
    fn eq(&self, other: &Self) -> bool {
        #[cfg(test)]
        tally::COMPARISONS.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
        self.0 == other.0
    }
}

impl Eq for Seq {}

impl PartialOrd for Seq {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Seq {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        #[cfg(test)]
        tally::COMPARISONS.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
        self.0.cmp(&other.0)
    }
}

/// What the unit tests count: comparisons of `Seq`s and builds of `Unresolved`.
#[cfg(test)]
mod tally {
    use core::sync::atomic::AtomicUsize;

    pub(super) static COMPARISONS: AtomicUsize = AtomicUsize::new(0);
    pub(super) static BUILDS: AtomicUsize = AtomicUsize::new(0);
}

/// Builds [`Unresolved`] in one pass over each: the resolved `seq`s are collected once, and only a
/// projected record (the only kind the loader leaves unresolved, §8) is looked up among them.
fn unresolved_pointers<'l>(
    records: impl Iterator<Item = &'l LoadedRecord>,
    resolved: impl Iterator<Item = u64>,
) -> Unresolved<'l> {
    #[cfg(test)]
    tally::BUILDS.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
    let resolved: BTreeSet<Seq> = resolved.map(Seq).collect();
    let mut out = Unresolved {
        by_seq: BTreeMap::new(),
        by_source: BTreeMap::new(),
    };
    for r in records {
        if r.projected && r.is_protocol("sidecar") && !resolved.contains(&Seq(r.seq)) {
            out.by_seq.insert(Seq(r.seq), r);
            if let Some(source) = plain_u64(r.value.get("source")) {
                out.by_source.entry(Seq(source)).or_insert(r);
            }
        }
    }
    out
}

fn unresolved_pointer(pointer: &LoadedRecord, ruling: Ruling) -> Found<'_> {
    let declared = |key: &str| pointer.value.get(key);
    let sidecar = SidecarResolution {
        source: plain_u64(declared("source")),
        seq: pointer.seq,
        path: String::from(declared("path").and_then(Value::as_str).unwrap_or_default()),
        resolved: None,
        state: SidecarState::Unchecked,
        declared_bytes: plain_u64(declared("bytes")),
        declared_sha256: declared("sha256").and_then(Value::as_str).map(String::from),
        actual: None,
        matches_record: false,
        disagrees: false,
        receipt_file: Some(pointer.file.clone()),
        path_state: super::bundle::SidecarPathState::Present,
    };
    Found {
        record: Some(pointer),
        bundle: Some(ruling),
        ..Found::failed(
            OpenOutcomeKind::SidecarUnavailable,
            format!(
                "the sidecar event at seq {} is only in a history copy of the run, so its file was never resolved: the record it stands for is not established either way",
                pointer.seq
            ),
            &format!(
                "open it from the receipt that holds the run, whose directory holds the sidecar's file (§5); a history segment never carries the stored bytes{}",
                sidecar
                    .source
                    .map_or_else(String::new, |s| format!(", so seq {s} cannot be restored from it"))
            ),
        )
    }
    .with_sidecar(sidecar)
}

fn seq_not_found<'l>(id: &RecordKey, held_back: Option<&Defect>) -> Found<'l> {
    match held_back {
        Some(line) if line.code == super::DefectCode::NumberUnrepresentable => Found::failed(
            OpenOutcomeKind::SeqNotFound,
            format!(
                "run {} has a line at seq {} that this reader cannot represent exactly",
                id.run, id.seq
            ),
            "read the line verbatim from the load's line.number_unrepresentable defect",
        ),
        Some(line) => Found::failed(
            OpenOutcomeKind::SeqNotFound,
            format!(
                "run {} has a line at seq {} that this reader cannot read (line {} of {}), so it is not a record and is not opened",
                id.run, id.seq, line.line, line.file
            ),
            "read the line verbatim: the load keeps its bytes in the defect that holds it back, under line.beyond_reader_limit",
        ),
        None => Found::failed(
            OpenOutcomeKind::SeqNotFound,
            format!("run {} holds no record at seq {}", id.run, id.seq),
            "name a seq the run's receipt holds; a quarantined line has no seq and cannot be opened (§1.4)",
        ),
    }
}

fn sidecar_problem(s: &SidecarResolution) -> String {
    let holding = s
        .source
        .map_or_else(String::new, |source| format!(" holding seq {source}"));
    if s.state == SidecarState::NumberUnrepresentable {
        return format!(
            "the sidecar at {}{holding} contains a number this reader cannot represent exactly",
            s.path
        );
    }
    if s.state == SidecarState::Unchecked {
        return format!(
            "the sidecar at {}{holding} was not resolved, so its contents are not established either way",
            s.path
        );
    }
    format!(
        "the sidecar at {}{holding} is {}, so the record it stands for cannot be opened",
        s.path,
        s.state.reason()
    )
}

const fn sidecar_remedy(state: SidecarState) -> &'static str {
    match state {
        SidecarState::Unchecked => "open it again with sidecar resolution on",
        SidecarState::NumberUnrepresentable => {
            "read the verified stored bytes with a reader that can represent their numbers exactly"
        }
        _ => {
            "the receipt and its sidecars are one bundle (§5): restore the bundle from wherever it was copied whole"
        }
    }
}

/// Resolves each id in the order asked and applies the byte bound as it goes, copying a record out
/// of the load only when its outcome is returned: an id past the bound costs no copy, however
/// large its record or often it is asked for. Each id is judged against what remains, so a small
/// record after an over-budget one may still fit and nothing is skipped silently; the bound is
/// inclusive. An over-budget id keeps its bundle's ruling, names its cost and holds no contents.
pub fn open_in_order(
    load: &Load,
    own_run: &str,
    ids: &[RecordKey],
    bytes: Option<u64>,
) -> Vec<Opened> {
    open_in_order_for(load, own_run, ids, bytes, super::NumberProfile::Exact)
}

fn open_in_order_for(
    load: &Load,
    own_run: &str,
    ids: &[RecordKey],
    bytes: Option<u64>,
    numbers: super::NumberProfile<'_>,
) -> Vec<Opened> {
    let mut rendered = BTreeMap::new();
    // Each bundle's unresolved sidecar events, indexed the first time an id names its run.
    let mut index = BTreeMap::new();
    let mut used: u64 = 0;
    ids.iter()
        .map(|id| {
            let found = resolve(load, own_run, id, &mut index);
            let Some(bound) = bytes else {
                return found.into_opened(id);
            };
            let cost = found.cost(&mut rendered,numbers);
            if cost == 0 || used.saturating_add(cost) <= bound {
                used = used.saturating_add(cost);
                return found.into_opened(id);
            }
            Opened {
                bytes: Some(cost),
                bundle: found.bundle,
                ..Opened::failed(
                    id,
                    OpenOutcomeKind::OverBudget,
                    format!(
                        "the record occupies {cost} bytes and {} of the {bound}-byte budget remain, so it is not returned: a record is whole or absent",
                        bound.saturating_sub(used)
                    ),
                    "ask for it again alone or under a larger budget.bytes; an id past the bound is not lost, and later ids that fit were still opened",
                )
            }
        })
        .collect()
}

/// How the outcomes came out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OpenCounts {
    /// Ids asked.
    pub asked: usize,
    /// `opened`.
    pub opened: usize,
    /// `over_budget`.
    pub over_budget: usize,
    /// `sidecar_unavailable`.
    pub sidecar_unavailable: usize,
    /// `run_not_found`.
    pub run_not_found: usize,
    /// `seq_not_found`.
    pub seq_not_found: usize,
    /// Outcomes whose bundle is unavailable for reuse.
    pub reuse_unavailable: usize,
}

impl OpenCounts {
    fn of(opened: &[Opened]) -> Self {
        let count = |kind: OpenOutcomeKind| opened.iter().filter(|o| o.outcome == kind).count();
        Self {
            asked: opened.len(),
            opened: count(OpenOutcomeKind::Opened),
            over_budget: count(OpenOutcomeKind::OverBudget),
            sidecar_unavailable: count(OpenOutcomeKind::SidecarUnavailable),
            run_not_found: count(OpenOutcomeKind::RunNotFound),
            seq_not_found: count(OpenOutcomeKind::SeqNotFound),
            reuse_unavailable: opened
                .iter()
                .filter(|o| o.bundle.as_ref().is_some_and(|b| b.reuse.unavailable))
                .count(),
        }
    }
}

/// A drill-down that was recorded and answered.
#[derive(Debug, Clone, PartialEq)]
pub struct OpenAnswer {
    /// The drill-down's own run, never a run being read.
    pub run: String,
    /// The receipt it wrote, where its query is.
    pub receipt: String,
    /// The recorded `parley-vous.query`, by `(run, seq)`.
    pub query: QueryId,
    /// What was asked, as recorded: the budget applied is `accepted.query().budget()`.
    pub accepted: AcceptedOpen,
    /// One outcome per id asked, in the order asked.
    pub opened: Vec<Opened>,
    /// How they came out.
    pub counts: OpenCounts,
    /// The load the ids were resolved against: the bundles of the runs they name when every one
    /// was found by its receipt's name ([`Resolution::Direct`]), else the whole history.
    pub load: Load,
    /// How the runs named were found.
    pub resolution: Resolution,
    /// The drill-down's exit status (§3.4).
    pub status: u8,
    /// Whether the receipt confirmed the query record ([`QueryAnswer::recorded`]).
    ///
    /// [`QueryAnswer::recorded`]: super::QueryAnswer::recorded
    pub recorded: bool,
}

/// A drill-down that was recorded and declined on its deadline: it opened nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct OpenDeclined {
    /// The drill-down's own run.
    pub run: String,
    /// The receipt it wrote, where its query and its decline are.
    pub receipt: String,
    /// The recorded `parley-vous.query`, by `(run, seq)`.
    pub query: QueryId,
    /// What was asked, as recorded.
    pub accepted: AcceptedOpen,
    /// Why it declined, as its `parley-vous.error` states it.
    pub decline: BudgetDecline,
    /// The load it made before it declined, as [`OpenAnswer::load`].
    pub load: Load,
    /// How the runs named were found.
    pub resolution: Resolution,
    /// Its exit status: 2, or 4 when a sink failed (§3.4).
    pub status: u8,
    /// Whether the receipt confirmed the query record ([`OpenAnswer::recorded`]).
    pub recorded: bool,
}

/// What a drill-down came to.
#[derive(Debug, Clone, PartialEq)]
pub enum OpenOutcome {
    /// Refused before anything was read or written.
    Refused(Vec<OpenRefusal>),
    /// Recorded and answered.
    Answered(Box<OpenAnswer>),
    /// Recorded, and declined because it passed its `budget.ms`: no id was opened.
    Declined(Box<OpenDeclined>),
}

/// Opens records by identity: refuses the drill-down, or records it and answers it with one outcome
/// per id.
///
/// A refused drill-down touches no port. An accepted one is a run like a read's (`tool` and `v`
/// from [`QueryOptions::reader`]), under the command `open`: its bootstrap line and its
/// `parley-vous.query` record, `records` naming the ids, go to stdout, and its receipt holds the
/// head, the query, a step saying it was recorded, a step stating the outcome counts, and `end`.
/// It reads the monotonic clock once when the request is accepted (after [`plan_open`] has
/// validated it, so a refused request touches no port and validation is outside `budget.ms`), after
/// the load and after the ids are opened; past
/// `budget.ms` at either check it declines as a read does (a step, a `query.over_budget` error,
/// status 2) and opens nothing.
/// `inv` is over the question: the ids, the view, the window, `budget.bytes` and `budget.ms` when
/// stated, the asker's tool and task, never the directory (§2.2). The load is the read's: both
/// receipt locations and [`QueryOptions::history`], with [`QueryOptions::sidecars`] and
/// [`QueryOptions::validate`].
///
/// # Errors
///
/// [`QueryError`], as [`query_receipts`](super::query_receipts) gives it.
pub fn open_records<F, E, C, R, S>(
    fs: &mut F,
    env: &E,
    clock: &mut C,
    randomness: &mut R,
    streams: &mut S,
    request: &OpenRequest,
    opts: &QueryOptions,
) -> Result<OpenOutcome, QueryError>
where
    F: Filesystem,
    E: Environment,
    C: Clock,
    R: Randomness,
    S: Streams,
{
    open_records_with_profile(
        fs,
        env,
        clock,
        randomness,
        streams,
        request,
        (opts, super::NumberProfile::Exact),
        None,
    )
}

#[allow(
    clippy::too_many_arguments,
    reason = "internal profile wrapper forwards host ports, query options, and optional admitted sources"
)]
pub(crate) fn open_records_with_profile<F, E, C, R, S>(
    fs: &mut F,
    env: &E,
    clock: &mut C,
    randomness: &mut R,
    streams: &mut S,
    request: &OpenRequest,
    (opts, numbers): (&QueryOptions, super::NumberProfile<'_>),
    admitted: Option<&super::AdmittedSources>,
) -> Result<OpenOutcome, QueryError>
where
    F: Filesystem,
    E: Environment,
    C: Clock,
    R: Randomness,
    S: Streams,
{
    let mut accepted = match plan_open(request) {
        Ok(accepted) => accepted,
        Err(refusals) => return Ok(OpenOutcome::Refused(refusals)),
    };
    // The deadline is the whole drill-down's, so its clock starts before anything else is read.
    let deadline = Deadline::start(accepted.query.budget().ms, clock);
    let Ok(cwd) = resolve_cwd(env, None) else {
        // Spec §3.2: the read's run cannot be placed, and says so (flyingrobots/parley-vous#427).
        let mut ports = Ports { fs, clock, streams };
        return Err(unplaceable(&mut ports, env, randomness, opts));
    };
    accepted.query.infer_cwd(&cwd);
    let env = &Pinned { env, cwd: &cwd };
    let mut ports = Ports { fs, clock, streams };
    let mut run = start_run_as(
        &mut ports,
        env,
        randomness,
        "open",
        &question(&accepted),
        &cwd,
        opts,
    )?;
    answer(
        &mut ports,
        env,
        randomness,
        &mut run,
        accepted,
        (&cwd, opts, &deadline, numbers, admitted),
    )
    .map_err(|error| settle(&mut ports, run, error))
}

/// Records the drill-down, then the rest of it.
fn answer<F: Filesystem, E: Environment, C: Clock, S: Streams, R: Randomness>(
    ports: &mut Ports<'_, F, C, S>,
    env: &E,
    randomness: &mut R,
    run: &mut Run,
    accepted: AcceptedOpen,
    read: (
        &str,
        &QueryOptions,
        &Deadline,
        super::NumberProfile<'_>,
        Option<&super::AdmittedSources>,
    ),
) -> Result<OpenOutcome, QueryError> {
    let opts = read.1;
    let mut message = query_message(&accepted.query, opts.session.as_deref(), read.4);
    message.records = Some(
        accepted
            .records
            .iter()
            .map(|k| RecordId {
                run: k.run.clone(),
                seq: i64::try_from(k.seq).unwrap_or(i64::MAX),
                extra: Map::new(),
            })
            .collect(),
    );
    let record = Record::from_message(&message).map_err(QueryError::Write)?;
    let (seq, recorded) = ports
        .emit_recorded(run, Route::Stdout, &record)
        .map_err(|error| QueryError::Unfinished {
            recorded: None,
            status: None,
            error: Box::new(error),
        })?;
    finish(ports, env, randomness, run, accepted, read, (seq, recorded)).map_err(|error| {
        QueryError::Unfinished {
            recorded: Some(recorded),
            status: None,
            error: Box::new(error),
        }
    })
}

/// Flush the callback's captured output before reporting any exception, on the same recorded run.
pub(super) fn finish_validation<F: Filesystem, C: Clock, S: Streams>(
    ports: &mut Ports<'_, F, C, S>,
    run: &mut Run,
    validator: &dyn super::ReadValidator,
) -> Result<(), QueryError> {
    for capture in validator.take_captures() {
        run.emit(
            ports.fs,
            ports.clock,
            ports.streams,
            Route::Receipt,
            &capture,
            &crate::write::Scrub::Writer { verbatim: &[] },
        )
        .map_err(QueryError::Write)?;
    }
    if let Some((problem, stack)) = validator.take_failure() {
        let remedy = format!(
            "this is a defect in the tool; report it with the receipt at {}",
            run.started().place.path
        );
        let emitted = run.uncaught_with_context(
            ports.fs,
            ports.clock,
            ports.streams,
            &problem,
            Some(&remedy),
            stack.as_deref(),
        );
        let status = run
            .end(
                ports.fs,
                ports.clock,
                ports.streams,
                if emitted.is_ok() { 2 } else { 4 },
            )
            .map_err(QueryError::Write)?
            .status;
        return Err(QueryError::Validator { status });
    }
    Ok(())
}

/// The rest of a drill-down once its query record is written: the step that says so, the load,
/// the outcomes, the step that counts them, the reader's retention of its own receipts
/// (`read::retention`), and `end`.
fn finish<F: Filesystem, E: Environment, C: Clock, S: Streams, R: Randomness>(
    ports: &mut Ports<'_, F, C, S>,
    env: &E,
    randomness: &mut R,
    run: &mut Run,
    accepted: AcceptedOpen,
    (cwd, opts, deadline, numbers, admitted): (
        &str,
        &QueryOptions,
        &Deadline,
        super::NumberProfile<'_>,
        Option<&super::AdmittedSources>,
    ),
    (seq, recorded): (u64, bool),
) -> Result<OpenOutcome, QueryError> {
    let query = &accepted.query;
    ports.step(
        run,
        format!(
            "recorded the drill-down into {} record(s) before opening them",
            accepted.records.len()
        ),
        "spec §9: reading history is an act, so opening records is recorded like any other read, and the next reader can see which records were opened (flyingrobots/parley#51)",
        detail(
            json!({
                "view": query.view().as_str(),
                "window": query.window(),
                "budget": query.budget(),
                "asked": accepted.records.len(),
            }),
            None,
        ),
    )?;
    let load_options = LoadOptions {
        locate: LocateOptions {
            cwd: Some(String::from(cwd)),
            history: opts.history.clone(),
        },
        sidecars: opts.sidecars,
        validate: opts.validate,
    };
    let own_run = String::from(run.started().writer.id());
    // Table 3d rows 1 & 3: withheld runs are excluded before loading, probing, or reporting.
    let visible_records: Vec<RecordKey> = accepted
        .records
        .iter()
        .filter(|k| !admitted.is_some_and(|a| a.is_run_withheld(&k.run)))
        .cloned()
        .collect();
    // The runs the ids name, each once; the drill-down's own run is never answered from a load.
    let runs: BTreeSet<String> = visible_records
        .iter()
        .filter(|k| k.run != own_run)
        .map(|k| k.run.clone())
        .collect();
    let super::direct::RunsLoad { load, resolution } = load_runs_admitted(
        ports.fs,
        env,
        &load_options,
        &runs,
        Some(&own_run),
        numbers,
        admitted,
    )
    .map_err(|error| load_failed(ports, run, error))?;
    if let Some(validator) = numbers.validator() {
        finish_validation(ports, run, validator)?;
    }
    let query_id = QueryId {
        run: own_run.clone(),
        seq,
    };
    // Past the deadline after the load, nothing is opened: an id's outcome never depends on how
    // busy the machine was.
    let reading = deadline.check(ports.clock);
    if reading.passed {
        return declined(
            ports,
            run,
            accepted,
            (BudgetPhase::Load, reading.elapsed),
            (query_id, recorded, load, resolution),
        );
    }
    let bytes = query.budget().bytes.and_then(|b| u64::try_from(b).ok());
    let opened = open_in_order_for(&load, &own_run, &visible_records, bytes, numbers);
    let reading = deadline.check(ports.clock);
    if reading.passed {
        drop(opened);
        return declined(
            ports,
            run,
            accepted,
            (BudgetPhase::Open, reading.elapsed),
            (query_id, recorded, load, resolution),
        );
    }
    let counts = OpenCounts::of(&opened);
    report_and_emit(ports, run, &opened, counts)?;
    // The outcomes are built: retention now cannot delete beneath this drill-down's evaluation.
    retain_reads(ports, randomness, run, opts.retention, &load)?;
    let ended = run
        .end(ports.fs, ports.clock, ports.streams, 0)
        .map_err(QueryError::Write)?;
    Ok(OpenOutcome::Answered(Box::new(OpenAnswer {
        run: own_run,
        receipt: run.started().place.path.clone(),
        query: query_id,
        accepted,
        opened,
        counts,
        load,
        resolution,
        status: ended.status,
        recorded,
    })))
}

/// Records the drill-down's outcome counts step and emits one `parley-vous.page` line per
/// requested identity, in request order, carrying the Wesley-generated `OpenedRecord` payload with
/// the original record nested under its own envelope (flyingrobots/parley-vous#433).
fn report_and_emit<F: Filesystem, C: Clock, S: Streams>(
    ports: &mut Ports<'_, F, C, S>,
    run: &mut Run,
    opened: &[Opened],
    counts: OpenCounts,
) -> Result<(), QueryError> {
    ports.step(
        run,
        format!("opened {} of {} record(s)", counts.opened, counts.asked),
        "an id that does not resolve, whose sidecar cannot be established, or that does not fit in the byte budget is that id's outcome rather than a failure of the read: one broken id must not lose the others",
        detail(
            json!({
                "asked": counts.asked,
                "opened": counts.opened,
                "over_budget": counts.over_budget,
                "sidecar_unavailable": counts.sidecar_unavailable,
                "run_not_found": counts.run_not_found,
                "seq_not_found": counts.seq_not_found,
                "reuse_unavailable": counts.reuse_unavailable,
            }),
            None,
        ),
    )?;
    for (index, entry) in opened.iter().enumerate() {
        let cursor = opened
            .get(index + 1)
            .map(|next| format!("{}:{}:{}", index + 1, next.id.run, next.id.seq));
        let has_more = cursor.is_some();
        let payload = crate::bridge::opened_record(entry.clone());
        let extra = match serde_json::to_value(&payload) {
            Ok(Value::Object(map)) => map,
            _ => Map::new(),
        };
        let page = Page {
            event: String::from("page"),
            t: 0,
            seq: 0,
            run: String::new(),
            cursor,
            has_more,
            schema: SchemaRef {
                id: String::from(Page::SCHEMA_ID),
                version: String::from(Page::SCHEMA_VERSION),
            },
            producer: crate::write::placeholder_producer(),
            extra,
        };
        let record = Record::from_message(&page).map_err(QueryError::Write)?;
        ports.emit(run, Route::Stdout, &record)?;
    }
    Ok(())
}

/// Reports a drill-down past its deadline at `phase` as a read's decline (a step and a
/// `query.over_budget` error, status 2), and says what it came to. After the opening, only the
/// answer was left to write, so the time spent is sufficient; after the load it is a lower bound.
fn declined<F: Filesystem, C: Clock, S: Streams>(
    ports: &mut Ports<'_, F, C, S>,
    run: &mut Run,
    accepted: AcceptedOpen,
    (phase, elapsed): (BudgetPhase, u64),
    (query, recorded, load, resolution): (QueryId, bool, Load, Resolution),
) -> Result<OpenOutcome, QueryError> {
    let over = Over {
        elapsed: Some(elapsed),
        ..Over::default()
    };
    let refusal = decline(
        accepted.query.budget(),
        phase,
        phase == BudgetPhase::Open,
        over,
    );
    let status = decline_on_run(ports, run, &refusal)?;
    Ok(OpenOutcome::Declined(Box::new(OpenDeclined {
        run: query.run.clone(),
        receipt: run.started().place.path.clone(),
        query,
        accepted,
        decline: refusal,
        load,
        resolution,
        status,
        recorded,
    })))
}

/// The head's `resolved`, and what enters `inv`: the ids, the view, the window, the bounds the
/// caller stated (the record bound is the ids), and the asker's tool and task. `asker.cwd` is left
/// out, as a read leaves it out: it moves with the process.
fn question(accepted: &AcceptedOpen) -> Map<String, Value> {
    let query = &accepted.query;
    let asker = query.asker();
    let mut who = Map::new();
    who.insert(String::from("tool"), Value::String(asker.tool.clone()));
    if let Some(task) = &asker.task {
        who.insert(String::from("task"), Value::String(task.clone()));
    }
    let records: Vec<Value> = accepted
        .records
        .iter()
        .map(|k| json!({"run": k.run, "seq": k.seq}))
        .collect();
    let mut map = Map::new();
    map.insert(String::from("command"), json!("open"));
    map.insert(String::from("records"), Value::Array(records));
    map.insert(String::from("view"), json!(query.view().as_str()));
    map.insert(
        String::from("window"),
        serde_json::to_value(query.window()).unwrap_or(Value::Null),
    );
    let budget = query.budget();
    let mut bounds = Map::new();
    if let Some(bytes) = budget.bytes {
        bounds.insert(String::from("bytes"), json!(bytes));
    }
    if let Some(ms) = budget.ms {
        bounds.insert(String::from("ms"), json!(ms));
    }
    if !bounds.is_empty() {
        map.insert(String::from("budget"), Value::Object(bounds));
    }
    map.insert(String::from("asker"), Value::Object(who));
    map
}

#[cfg(test)]
mod tests {
    use super::{RecordKey, open_in_order, tally};
    use crate::memory::{MemoryEnvironment, MemoryFilesystem};
    use crate::port::{Access, Filesystem, UnixNanos};
    use crate::read::load::{LoadOptions, load_receipts};
    use crate::read::locate::LocateOptions;
    use alloc::borrow::ToOwned;
    use alloc::format;
    use alloc::string::{String, ToString};
    use alloc::vec;
    use alloc::vec::Vec;
    use core::sync::atomic::Ordering::Relaxed;
    use serde_json::{Value, json};

    const RUN: &str = "01M81NYC9E28S33150VJB00001";

    fn sidecar(seq: u64, source: u64) -> Value {
        json!({"event": "sidecar", "t": 1, "seq": seq, "run": RUN, "source": source,
            "path": format!("r/{seq}.json"), "bytes": 1, "sha256": "a".repeat(64),
            "_schema": {"id": "parley-vous.sidecar", "version": "1.0.0"}})
    }

    fn text(lines: &[Value]) -> String {
        lines.iter().map(|l| l.to_string() + "\n").collect()
    }

    /// One run whose receipt holds `n` sidecar events (resolved, as missing) and whose projection
    /// holds `n` more the loader leaves unresolved, opened by `n` ids that name the projected
    /// events and their sources: the index is built once, and its comparisons grow as n log n,
    /// not n squared (Codex rounds 7 and 8 on flyingrobots/parley-vous#390).
    #[test]
    fn a_drill_down_indexes_a_runs_unresolved_sidecar_events_once_and_looks_them_up() {
        const N: u64 = 256;
        let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
        fs.create_dir_all("/work/.parley-vous/receipts", Access::Default)
            .unwrap();
        fs.create_dir_all("/work/h", Access::Default).unwrap();
        let receipt: Vec<Value> = (0..N).map(|i| sidecar(10 + i, 100_000 + i)).collect();
        fs.create_new(
            &format!("/work/.parley-vous/receipts/{RUN}.jsonl"),
            text(&receipt).as_bytes(),
            Access::Default,
        )
        .unwrap();
        let mut projection = vec![json!({"event": "history.transform", "t": 1, "seq": 5,
            "run": RUN, "name": "narrow", "sha256": "a".repeat(64),
            "_schema": {"id": "parley-vous.history.transform", "version": "1.0.0"}})];
        projection.extend((0..N).map(|i| sidecar(10_000 + i, 200_000 + i)));
        fs.create_new(
            "/work/h/seg.jsonl",
            text(&projection).as_bytes(),
            Access::Default,
        )
        .unwrap();
        let env = MemoryEnvironment::new("/work");
        let load = load_receipts(
            &fs,
            &env,
            &LoadOptions {
                locate: LocateOptions {
                    history: vec!["h/seg.jsonl".to_owned()],
                    ..LocateOptions::default()
                },
                ..LoadOptions::default()
            },
        )
        .unwrap();
        let ids: Vec<RecordKey> = (0..N)
            .flat_map(|i| [10_000 + i, 200_000 + i])
            .map(|seq| RecordKey {
                run: RUN.to_owned(),
                seq,
            })
            .collect();
        tally::COMPARISONS.store(0, Relaxed);
        tally::BUILDS.store(0, Relaxed);
        let opened = open_in_order(&load, "another-run", &ids, None);
        let (comparisons, builds) = (
            tally::COMPARISONS.load(Relaxed),
            tally::BUILDS.load(Relaxed),
        );
        assert!(
            opened
                .iter()
                .all(|o| o.outcome == super::OpenOutcomeKind::SidecarUnavailable),
            "{:?}",
            opened.iter().map(|o| o.outcome).collect::<Vec<_>>()
        );
        assert_eq!(builds, 1, "the index is built once per run per drill-down");
        // n log n: 2n records and 2n ids looked up in B-trees of n keys, each lookup a few nodes
        // deep and a few keys scanned in each; about 23,000 here. A scan of the resolved set per
        // projected record alone would be n * n = 65,536, and a rebuild per id far more.
        let bound = 40_000;
        assert!(
            comparisons <= bound,
            "{comparisons} comparisons for {N} resolved and {N} unresolved sidecar events and {} ids; at most {bound} expected",
            ids.len()
        );
    }
}
