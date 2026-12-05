//! This module owns making a read: [`query_receipts`] refuses a request, or records it as a run of
//! its own and answers it with the window's records ranked by its view (spec §9, informative).
//!
//! A refused read is not a run and records nothing: no receipt, no line, no directory. An accepted
//! read is a run like any other parley program's, written through the core's writer: its
//! `parley-vous.query` record goes to stdout and to a receipt beside the ones being read, so the
//! next read finds it, and the answer names it by `(run, seq)`. The read's own records are never
//! in its answer: a read does not answer itself.
//!
//! The answer is every record of the window in rank order ([`rank_records`](super::rank_records)).
//! Nothing here bounds it: the digest, the budget's cut, `budget.ms` and the decline are slice 7a.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::json;

use super::bundle::LoadedRecord;
use super::fold::View;
use super::load::{Load, LoadOptions, load_receipts};
use super::locate::{LocateError, LocateOptions, resolve_cwd};
use super::query::{AcceptedQuery, QueryRefusal, QueryRequest, plan_query};
use super::rank::{Ranking, rank_records};
use super::recorded::{Ports, detail, load_failed, query_message, start_run};
use crate::messages::QueryWindow;
use crate::port::{Clock, EnvError, Environment, Filesystem, Randomness, Streams};
use crate::write::{
    Record, Refusal, Route, Run, SINK_FAILED_STATUS, StartError, UnreadableVariable,
};

/// The program a read records itself as (§2.1): not the asker, who the read is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReaderIdentity {
    /// `tool` on the read's own lines.
    pub name: String,
    /// `v` on them.
    pub version: String,
}

impl ReaderIdentity {
    /// The core's own identity, from its manifest, so it cannot drift from it. A package that
    /// embeds the core names itself instead.
    pub fn core() -> Self {
        Self {
            name: String::from(env!("CARGO_PKG_NAME")),
            version: String::from(env!("CARGO_PKG_VERSION")),
        }
    }
}

/// How to make a read. The working directory is the environment's, which is where the read's own
/// receipt is placed too, so the next read finds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryOptions {
    /// History segments to read beside the receipts (§8), relative to the working directory or
    /// absolute.
    pub history: Vec<String>,
    /// Resolve and check sidecars ([`LoadOptions::sidecars`]).
    pub sidecars: bool,
    /// Validate each record ([`LoadOptions::validate`]).
    pub validate: bool,
    /// The program the read records itself as.
    pub reader: ReaderIdentity,
    /// The session the read's lines carry; never invented (§2.1).
    pub session: Option<String>,
}

impl Default for QueryOptions {
    fn default() -> Self {
        let load = LoadOptions::default();
        Self {
            history: Vec::new(),
            sidecars: load.sidecars,
            validate: load.validate,
            reader: ReaderIdentity::core(),
            session: None,
        }
    }
}

/// A record named by its identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryId {
    /// The read's own run.
    pub run: String,
    /// The `seq` of its `query` record.
    pub seq: u64,
}

/// What the answer was drawn from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AnswerCounts {
    /// Records the load returned, the read's own included.
    pub scanned: usize,
    /// Records in the window: the answer's.
    pub in_window: usize,
    /// Records of other runs with no usable `t`, which no window holds.
    pub undated: usize,
    /// The read's own records, which it does not answer with.
    pub own: usize,
}

/// A read that was recorded and answered.
#[derive(Debug, Clone, PartialEq)]
pub struct QueryAnswer {
    /// The read's own run (§2.1), never a run being read.
    pub run: String,
    /// The receipt the read wrote, where its query is.
    pub receipt: String,
    /// The query record, by the `(run, seq)` the writer gave it. Whether the receipt holds it is
    /// [`QueryAnswer::recorded`].
    pub query: QueryId,
    /// What was asked, as recorded: the asker, the view, the budget, the window echoed verbatim.
    pub accepted: AcceptedQuery,
    /// Every record of the window, its own excluded, in rank order.
    pub ranking: Ranking,
    /// What the answer was drawn from.
    pub counts: AnswerCounts,
    /// The whole load behind the answer, with its defects and quarantines.
    pub load: Load,
    /// The read's exit status (§3.4).
    pub status: u8,
    /// Whether the receipt took the query record at `query`, by the writer's own outcome for the
    /// receipt's copy (`Emitted::receipt`): appended whole, inline or as the `sidecar` reference to
    /// its stored copy. Never decided by re-reading, so a load that does not restore sidecars, or
    /// cannot read the receipt, does not change it. `false` means the receipt did not confirm the
    /// append (spec §5.4): the run then ends with status 4, and `query` may name a line only stdout
    /// carried. The next read may or may not find it, since an append can fail after its bytes
    /// landed. The answer itself is still the window's.
    pub recorded: bool,
}

impl QueryAnswer {
    /// The view answered by.
    pub fn view(&self) -> View {
        self.accepted.view()
    }
}

/// What a read came to.
#[derive(Debug, Clone, PartialEq)]
pub enum QueryOutcome {
    /// Refused before anything was read or written.
    Refused(Vec<QueryRefusal>),
    /// Recorded and answered.
    Answered(Box<QueryAnswer>),
}

/// Why a read that was accepted could not be answered.
#[derive(Debug)]
pub enum QueryError {
    /// The working directory could not be had: nothing was written.
    Cwd(LocateError),
    /// The read's run could not start (§3.2): it said so, and nothing was read.
    Start(StartError),
    /// The environment could not be read for the run's secrets.
    Secrets(UnreadableVariable),
    /// The writer refused one of the read's lines: `inv` could not be derived (nothing was
    /// written), or a line after the head was refused (the run ended with status 4 where the
    /// writer allowed it, and is otherwise left without an `end`, which says it did not finish).
    Write(Refusal),
    /// The head could not be built or written (a clock that reads no time a line can hold, for
    /// one), so the run was taken back with [`Run::abort`](crate::write::Run::abort). The writer
    /// attempted the bootstrap line on stdout first; stdout may have received nothing, if that
    /// write failed. The receipt was then to be removed.
    Abandoned {
        /// Why the head was refused.
        refusal: Refusal,
        /// The absolute path of every part of the run's bundle that remains or may remain, its
        /// receipt first: empty only when cleanup established that nothing does. It fails closed,
        /// as `Run::abort` does: a listed path may or may not still exist (the host could not
        /// confirm its removal), and an unlisted one is known gone. A receipt named here is an
        /// unfinished one, with no head, that the caller is told of rather than left to assume
        /// gone.
        left: Vec<String>,
    },
    /// The receipts could not be located; the run reported it and ended with `status`.
    Load {
        /// Why.
        error: LocateError,
        /// The read's exit status.
        status: u8,
    },
    /// A failure once the read's run was underway (its query record refused or written, then a
    /// later line refused, the receipts not located): `error`; whether the receipt confirmed the
    /// query record, as [`QueryAnswer::recorded`] would have said, `None` when the query was not
    /// written; and the read's exit status when its run ended after the failure (the `end` that
    /// closes a refused line with status 4), `None` when it did not end. Neither is lost to what
    /// went wrong.
    Unfinished {
        /// Whether the receipt confirmed the query record; `None` when it was not written.
        recorded: Option<bool>,
        /// The read's exit status when its run ended after the failure.
        status: Option<u8>,
        /// What failed: never `Unfinished` itself.
        error: Box<QueryError>,
    },
}

impl QueryError {
    /// What failed, through [`QueryError::Unfinished`].
    pub fn cause(&self) -> &Self {
        match self {
            Self::Unfinished { error, .. } => error,
            other => other,
        }
    }
}

/// Makes a read: refuses it, or records it and answers it.
///
/// A refused read touches no port. An accepted one is a run (`tool` and `v` from
/// [`QueryOptions::reader`], command `read`): its bootstrap line and its `parley-vous.query` record
/// go to stdout, and its receipt holds the head, the query, a step saying it was recorded, a step
/// saying how the window ranked, and `end`. `asker.cwd` is the working directory when the request
/// states none; `asker.task` is never inferred. `inv` is over the question: the view, the window,
/// the budget, the asker's tool and task, and `fold` when stated, never the directory (§2.2).
///
/// # Errors
///
/// [`QueryError`] when an accepted read's working directory cannot be had, its run cannot start, a
/// line of it cannot be written, or the receipts cannot be located.
pub fn query_receipts<F, E, C, R, S>(
    fs: &mut F,
    env: &E,
    clock: &mut C,
    randomness: &mut R,
    streams: &mut S,
    request: &QueryRequest,
    opts: &QueryOptions,
) -> Result<QueryOutcome, QueryError>
where
    F: Filesystem,
    E: Environment,
    C: Clock,
    R: Randomness,
    S: Streams,
{
    let mut accepted = match plan_query(request) {
        Ok(accepted) => accepted,
        Err(refusals) => return Ok(QueryOutcome::Refused(refusals)),
    };
    let cwd = resolve_cwd(env, None).map_err(QueryError::Cwd)?;
    accepted.infer_cwd(&cwd);
    // Placement, the load and the head all work from this one reading of the working directory,
    // which is what the query records: a host's directory can move between two readings.
    let env = &Pinned { env, cwd: &cwd };
    let mut ports = Ports { fs, clock, streams };
    let mut run = start_run(&mut ports, env, randomness, &accepted, &cwd, opts)?;
    match answer(&mut ports, env, &mut run, accepted, &cwd, opts) {
        Ok(answer) => Ok(QueryOutcome::Answered(Box::new(answer))),
        Err(mut error) => {
            if matches!(error.cause(), QueryError::Write(_)) && !run.has_ended() {
                // A refused line: status 4 where the writer recorded the failure. Otherwise the
                // run stays without an `end`, which says truthfully that it did not finish.
                // The status of the `end` that closed it is kept, whatever had been written.
                if let Ok(ended) = run.end(ports.fs, ports.clock, ports.streams, SINK_FAILED_STATUS)
                {
                    error = match error {
                        QueryError::Unfinished {
                            recorded, error, ..
                        } => QueryError::Unfinished {
                            recorded,
                            status: Some(ended.status),
                            error,
                        },
                        other => QueryError::Unfinished {
                            recorded: None,
                            status: Some(ended.status),
                            error: Box::new(other),
                        },
                    };
                }
            }
            // A run that could not end still lets go of its directory; its receipt stays.
            run.release(ports.fs);
            Err(error)
        }
    }
}

/// Records the query, loads, ranks and ends the run.
fn answer<F: Filesystem, E: Environment, C: Clock, S: Streams>(
    ports: &mut Ports<'_, F, C, S>,
    env: &E,
    run: &mut Run,
    accepted: AcceptedQuery,
    cwd: &str,
    opts: &QueryOptions,
) -> Result<QueryAnswer, QueryError> {
    let record = Record::from_message(&query_message(&accepted, opts.session.as_deref()))
        .map_err(QueryError::Write)?;
    let (seq, recorded) = ports
        .emit_recorded(run, Route::Stdout, &record)
        .map_err(|error| QueryError::Unfinished {
            recorded: None,
            status: None,
            error: Box::new(error),
        })?;
    // From here the query is written: a later failure still says whether the receipt took it.
    finish(ports, env, run, accepted, cwd, opts, (seq, recorded)).map_err(|error| {
        QueryError::Unfinished {
            recorded: Some(recorded),
            status: None,
            error: Box::new(error),
        }
    })
}

/// The rest of a read once its query record is written: the step that says so, the load, the
/// ranking and `end`.
fn finish<F: Filesystem, E: Environment, C: Clock, S: Streams>(
    ports: &mut Ports<'_, F, C, S>,
    env: &E,
    run: &mut Run,
    accepted: AcceptedQuery,
    cwd: &str,
    opts: &QueryOptions,
    (seq, recorded): (u64, bool),
) -> Result<QueryAnswer, QueryError> {
    ports.step(
        run,
        String::from("recorded the read before answering it"),
        "spec §9: a query is itself an event, so the store learns what was asked and a result can name the query it answers",
        detail(json!({
            "view": accepted.view().as_str(),
            "window": accepted.window(),
            "budget": accepted.budget(),
            "budget_defaulted": accepted.budget_defaulted(),
        }), accepted.fold()),
    )?;
    let load_options = LoadOptions {
        locate: LocateOptions {
            cwd: Some(String::from(cwd)),
            history: opts.history.clone(),
        },
        sidecars: opts.sidecars,
        validate: opts.validate,
    };
    let load = match load_receipts(ports.fs, env, &load_options) {
        Ok(load) => load,
        Err(error) => return Err(load_failed(ports, run, error)),
    };
    let own_run = String::from(run.started().writer.run().as_str());
    let (inside, counts) = window_of(&load, &own_run, accepted.window());
    let ranking = rank_records(accepted.view(), &inside);
    ports.step(
        run,
        format!(
            "ranked {} record(s) of the window by the {} view",
            counts.in_window,
            accepted.view().as_str()
        ),
        "spec §9's purpose is the ranking function, not a filter: every record in the window is ranked, so a bound cuts the tail of one total order and can say how long that tail was (flyingrobots/parley#49)",
        detail(json!({
            "scanned": counts.scanned,
            "in_window": counts.in_window,
            "undated": counts.undated,
            "own": counts.own,
            "view": accepted.view().as_str(),
            "implies_change": ranking.implies_change,
            "tiers": {
                "failure": ranking.counts.failure,
                "surface": ranking.counts.surface,
                "other": ranking.counts.other,
                "failed_runs": ranking.counts.failed_runs,
                "undetermined_runs": ranking.counts.undetermined_runs,
                "succeeded_runs": ranking.counts.succeeded_runs,
            },
        }), None),
    )?;
    let ended = run
        .end(ports.fs, ports.clock, ports.streams, 0)
        .map_err(QueryError::Write)?;
    Ok(QueryAnswer {
        run: own_run.clone(),
        receipt: run.started().place.path.clone(),
        query: QueryId { run: own_run, seq },
        accepted,
        ranking,
        counts,
        load,
        status: ended.status,
        recorded,
    })
}

/// The records of other runs the window holds, and the counts of what it was drawn from: a read
/// does not answer itself, and a record with no usable `t` is in no window.
fn window_of<'l>(
    load: &'l Load,
    own_run: &str,
    window: &QueryWindow,
) -> (Vec<&'l LoadedRecord>, AnswerCounts) {
    let (from, to) = bounds(window);
    let mut counts = AnswerCounts::default();
    let mut inside: Vec<&LoadedRecord> = Vec::new();
    for record in load.bundles.iter().flat_map(|b| b.records.iter()) {
        counts.scanned += 1;
        if record.run == own_run {
            counts.own += 1;
        } else if let Some(t) = record.t {
            if (from..=to).contains(&t) {
                inside.push(record);
            }
        } else {
            counts.undated += 1;
        }
    }
    counts.in_window = inside.len();
    (inside, counts)
}

/// The window's bounds as the `t` they are compared with. A planned window is 0 to 2^53-1, so
/// neither conversion fails.
fn bounds(window: &QueryWindow) -> (u64, u64) {
    (
        u64::try_from(window.from).unwrap_or(0),
        u64::try_from(window.to).unwrap_or(0),
    )
}

/// The environment with its working directory fixed at the one reading the read was made against,
/// so the writer's placement (`reserve_run`, which reads it again) puts the receipt where the
/// query says the read was made and where the load looks.
pub(super) struct Pinned<'e, E> {
    pub(super) env: &'e E,
    pub(super) cwd: &'e str,
}

impl<E: Environment> Environment for Pinned<'_, E> {
    fn var(&self, name: &str) -> Result<Option<String>, EnvError> {
        self.env.var(name)
    }

    fn current_dir(&self) -> Result<String, EnvError> {
        Ok(String::from(self.cwd))
    }

    fn home_dir(&self) -> Result<Option<String>, EnvError> {
        self.env.home_dir()
    }
}
