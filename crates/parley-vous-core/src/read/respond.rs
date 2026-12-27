//! This module owns the lines a read writes after its load besides its steps: the warning for the
//! lines it held back (flyingrobots/parley-vous#198), the warning for the sources it could not read
//! (flyingrobots/parley-vous#532), its decline (`query.over_budget`), and its digest's
//! `parley-vous.lens` line, written at exactly the envelope it was measured with.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value, json};

use super::answer::QueryError;
use super::budget::BudgetDecline;
use super::bundle::LoadedRecord;
use super::defect::DefectCode;
use super::lens::LineEnvelope;
use super::load::Load;
use super::recorded::Ports;
use super::scan::READER_DEPTH_LIMIT;
use crate::messages::Lens;
use crate::port::{Clock, Filesystem, MonotonicNanos, Streams, UnixMillis};
use crate::write::{ERROR_STATUS, Emitted, Record, Route, Run, Scrub};

/// The code of the warning a read gives when its load held lines back as beyond this reader's
/// limits (spec §1.5).
pub const BEYOND_LIMIT_WARNING: &str = "read.beyond_reader_limit";

/// The code of the warning a read gives when its load could not read a source: a receipt, a
/// history segment, a receipt location, or the state base it could not work out
/// (flyingrobots/parley-vous#532).
pub const SOURCE_UNREADABLE_WARNING: &str = "read.source_unreadable";

/// How many run ids a warning names; `runs_total` counts them all.
const NAMED_RUNS: usize = 20;

/// The lines the load held back as beyond this reader's limits, and the runs they hold back: every
/// bundle with such a line, and every run such a line names, whether or not a bundle holds it.
/// A run is its name and whether that name is a spelling kept escaped (`Defect::run_is_escaped`:
/// it holds a surrogate escape with no partner), so an escaped run is never one with the run
/// whose id is that spelling's text.
pub(super) fn held_back(
    load: &Load,
    admitted: Option<&super::AdmittedSources>,
) -> (usize, BTreeSet<(String, bool)>) {
    let mut runs: BTreeSet<(String, bool)> = load
        .bundles
        .iter()
        .filter(|b| {
            !admitted.is_some_and(|a| a.is_run_withheld(&b.run))
                && b.held_back()
                    .any(|d| d.code == DefectCode::BeyondReaderLimit)
        })
        .map(|b| (b.run.clone(), false))
        .collect();
    let mut lines = 0;
    for defect in load.quarantined.iter().filter(|d| {
        d.code == DefectCode::BeyondReaderLimit
            && !admitted.is_some_and(|a| a.is_defect_withheld(d))
    }) {
        lines += 1;
        if let Some(run) = &defect.run {
            runs.insert((run.clone(), defect.run_is_escaped));
        }
    }
    (lines, runs)
}

/// The runs of the window the fold must leave alone: each whose bundle is not foldable (a line
/// missing from its sequence: quarantined, torn, held back, unreadable, or a sidecar that cannot be
/// used), and each the load holds no bundle for.
pub(super) fn never_fold(load: &Load, window: &[&LoadedRecord]) -> BTreeSet<String> {
    let foldable: BTreeSet<&str> = load
        .bundles
        .iter()
        .filter(|b| b.foldable())
        .map(|b| b.run.as_str())
        .collect();
    window
        .iter()
        .map(|r| r.run.as_str())
        .filter(|run| !foldable.contains(run))
        .map(String::from)
        .collect()
}

fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => Map::new(),
    }
}

/// Warns of the lines the load held back, when there are any: how many, and which runs they hold
/// back, the first [`NAMED_RUNS`] of them by id in `runs`, and, when there are any, the first of
/// those named by an escaped spelling in `runs_escaped`; `runs_total` counts both.
pub(super) fn warn_held_back<F: Filesystem, C: Clock, S: Streams>(
    ports: &mut Ports<'_, F, C, S>,
    run: &mut Run,
    load: &Load,
    admitted: Option<&super::AdmittedSources>,
) -> Result<(), QueryError> {
    let (lines, runs) = held_back(load, admitted);
    if lines == 0 {
        return Ok(());
    }
    let spelt = |escaped: bool| -> Vec<&String> {
        runs.iter()
            .filter(|(_, e)| *e == escaped)
            .map(|(run, _)| run)
            .take(NAMED_RUNS)
            .collect()
    };
    let mut detail =
        object(json!({"lines": lines, "runs": spelt(false), "runs_total": runs.len()}));
    let escaped = spelt(true);
    if !escaped.is_empty() {
        detail.insert(String::from("runs_escaped"), json!(escaped));
    }
    let record = Record::from_map(object(json!({
        "event": "warning",
        "code": BEYOND_LIMIT_WARNING,
        "problem": format!("{lines} line(s) are beyond a limit of this reader (nesting deeper than {READER_DEPTH_LIMIT} levels, a surrogate escape with no partner, or an object key serde_json reserves for its numbers); they are not invalid, only unreadable here, each is kept verbatim, is not among the records of this answer, and its run is never folded"),
        "remedy": format!("read the lines verbatim from the receipts: a load keeps each one's bytes, file and line number, and its cause, as a {} defect", DefectCode::BeyondReaderLimit.as_str()),
        "detail": Value::Object(detail),
        "_schema": {"id": "parley-vous.warning", "version": "1.0.0"},
    })))
    .map_err(QueryError::Write)?;
    ports.emit(run, Route::Stderr, &record).map(|_| ())
}

/// Warn when the package's numeric profile could not expose a line without rounding it.
pub(super) fn warn_numbers<F: Filesystem, C: Clock, S: Streams>(
    ports: &mut Ports<'_, F, C, S>,
    run: &mut Run,
    load: &Load,
    admitted: Option<&super::AdmittedSources>,
) -> Result<(), QueryError> {
    let lines = load
        .quarantined
        .iter()
        .filter(|d| {
            d.code == DefectCode::NumberUnrepresentable
                && !admitted.is_some_and(|a| a.is_defect_withheld(d))
        })
        .count();
    if lines == 0 {
        return Ok(());
    }
    // Only the runs of the lines this warning counts. A run held back for another reason, such as
    // a line beyond the reader limit, is not one of them (flyingrobots/parley-vous#466).
    let mut runs: BTreeSet<&str> = load
        .bundles
        .iter()
        .filter(|b| {
            !admitted.is_some_and(|a| a.is_run_withheld(&b.run))
                && b.held_back()
                    .any(|d| d.code == DefectCode::NumberUnrepresentable)
        })
        .map(|b| b.run.as_str())
        .collect();
    runs.extend(
        load.quarantined
            .iter()
            .filter(|d| {
                d.code == DefectCode::NumberUnrepresentable
                    && !admitted.is_some_and(|a| a.is_defect_withheld(d))
            })
            .filter_map(|d| d.run.as_deref()),
    );
    let record=Record::from_map(object(json!({
        "event":"warning","code":"read.number_unrepresentable",
        "problem":format!("{lines} line(s) of {} run(s) hold a number this reader cannot represent exactly; each is kept verbatim, is not among the records of this answer, and its run is never folded",runs.len()),
        "remedy":"read the lines verbatim from the receipts: a load keeps each one's bytes, file and line number as a line.number_unrepresentable defect",
        "detail":{"lines":lines,"runs":runs.iter().take(NAMED_RUNS).collect::<Vec<_>>(),"runs_total":runs.len()},
        "_schema":{"id":"parley-vous.warning","version":"1.0.0"}
    }))).map_err(QueryError::Write)?;
    ports.emit(run, Route::Stderr, &record).map(|_| ())
}

/// Warns of the sources the load could not read, when there are any (`Load::defects`): how many,
/// their codes, and the runs their files are named for, the first [`NAMED_RUNS`] of them by id in
/// `runs`; `runs_total` counts them all. Their records may be in the window, so the answer may be
/// missing evidence, and the lens says `count-only` whatever the budget cut.
pub(super) fn warn_unread<F: Filesystem, C: Clock, S: Streams>(
    ports: &mut Ports<'_, F, C, S>,
    run: &mut Run,
    load: &Load,
    admitted: Option<&super::AdmittedSources>,
) -> Result<(), QueryError> {
    let defects: Vec<_> = load
        .defects
        .iter()
        .filter(|d| !admitted.is_some_and(|a| a.is_defect_withheld(d)))
        .collect();
    let sources = defects.len();
    if sources == 0 {
        return Ok(());
    }
    let codes: BTreeSet<&str> = defects.iter().map(|d| d.code.as_str()).collect();
    let runs: BTreeSet<&String> = defects.iter().filter_map(|d| d.run.as_ref()).collect();
    let named: Vec<&&String> = runs.iter().take(NAMED_RUNS).collect();
    let record = Record::from_map(object(json!({
        "event": "warning",
        "code": SOURCE_UNREADABLE_WARNING,
        "problem": format!("{sources} source(s) of the history could not be read; their records may be in the window, so this answer may be missing evidence, the lens says count-only, and its excluded count covers only the records that were read"),
        "remedy": "make each source readable and read again: a load names each one, its file and why, as a defect",
        "detail": {"sources": sources, "codes": codes, "runs": named, "runs_total": runs.len()},
        "_schema": {"id": "parley-vous.warning", "version": "1.0.0"},
    })))
    .map_err(QueryError::Write)?;
    ports.emit(run, Route::Stderr, &record).map(|_| ())
}

/// Reports `decline` on the run, as a step and one `parley-vous.error`, and ends it with status 2
/// (4 when a sink failed). Returns the exit status.
pub(super) fn decline_on_run<F: Filesystem, C: Clock, S: Streams>(
    ports: &mut Ports<'_, F, C, S>,
    run: &mut Run,
    decline: &BudgetDecline,
) -> Result<u8, QueryError> {
    ports.step(
        run,
        format!("declined the read: {}", decline.problem),
        "flyingrobots/parley#71: a read that cannot answer within its budget says so and names the budget that would; it never answers from a partial load and never writes a line over a stated bound",
        decline.detail(),
    )?;
    let (measured, limit) = decline.threshold();
    let mut error = object(json!({
        "event": "error",
        "code": super::budget::OVER_BUDGET,
        "problem": decline.problem,
        "remedy": decline.remedy,
        "retryable": true,
        "detail": Value::Object(decline.detail()),
        "_schema": {"id": "parley-vous.error", "version": "1.0.0"},
    }));
    if let Some(measured) = measured {
        error.insert(String::from("measured"), json!(measured));
    }
    if let Some(limit) = limit {
        error.insert(String::from("limit"), json!(limit));
    }
    let record = Record::from_map(error).map_err(QueryError::Write)?;
    ports.emit(run, Route::Stderr, &record)?;
    run.end(ports.fs, ports.clock, ports.streams, ERROR_STATUS)
        .map(|ended| ended.status)
        .map_err(QueryError::Write)
}

/// The envelope the digest's line will take: the writer's next `seq` once every waiting line is
/// written, and one wall reading, which the line is then written with.
pub(super) fn envelope_now<F: Filesystem, C: Clock, S: Streams>(
    ports: &mut Ports<'_, F, C, S>,
    run: &mut Run,
) -> Result<(LineEnvelope, UnixMillis), QueryError> {
    run.settle(ports.fs, ports.clock, ports.streams)
        .map_err(QueryError::Write)?;
    let wall = ports.clock.wall();
    let envelope = LineEnvelope {
        run: String::from(run.started().writer.id()),
        seq: run.started().writer.next_seq(),
        // A reading no line can hold is refused by the writer when the line is written.
        t: u64::try_from(wall.get()).unwrap_or(0),
    };
    Ok((envelope, wall))
}

/// Writes the digest's line to stdout and the receipt at the wall reading it was measured with.
/// Returns what the emission came to and the bytes of the stream's line, its newline included.
pub(super) fn emit_lens<F: Filesystem, C: Clock, S: Streams>(
    ports: &mut Ports<'_, F, C, S>,
    run: &mut Run,
    lens: &Lens,
    wall: UnixMillis,
    layout: Option<crate::write::MemberOrder>,
) -> Result<(Emitted, usize), QueryError> {
    let record = Record::from_message(lens).map_err(QueryError::Write)?;
    let record = if let Some(layout) = layout {
        record
            .ordered(&[
                "query", "asker", "view", "budget", "window", "fold", "loss", "runs", "records",
            ])
            .with_nested_order(layout)
    } else {
        record
    };
    let mut held = HeldWall {
        clock: &mut *ports.clock,
        wall,
    };
    let emitted = run
        .emit(
            ports.fs,
            &mut held,
            ports.streams,
            Route::Stdout,
            &record,
            &Scrub::Tool,
        )
        .map_err(QueryError::Write)?;
    // The line measured is the line written: one `seq` and one `t`, both as measured (RD-20c).
    let bytes = emitted.line.text().len() + 1;
    Ok((emitted, bytes))
}

/// The clock with its wall reading held at one value: the digest's line carries the `t` its size
/// was measured with.
struct HeldWall<'c, C> {
    clock: &'c mut C,
    wall: UnixMillis,
}

impl<C: Clock> Clock for HeldWall<'_, C> {
    fn wall(&mut self) -> UnixMillis {
        self.wall
    }

    fn monotonic(&mut self) -> MonotonicNanos {
        self.clock.monotonic()
    }
}
