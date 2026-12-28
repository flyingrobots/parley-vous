//! This module owns making a read: [`query_receipts`] refuses a request, or records it as a run of
//! its own and answers it with the window's records ranked by its view (spec §9, informative).
//!
//! A refused read is not a run and records nothing: no receipt, no line, no directory. An accepted
//! read is a run like any other parley program's, written through the core's writer: its
//! `parley-vous.query` record goes to stdout and to a receipt beside the ones being read, so the
//! next read finds it, and the answer names it by `(run, seq)`. The read's own records are never
//! in its answer: a read does not answer itself.
//!
//! The answer is a digest ([`digest_for`](super::digest_for)): the head of the window in rank order
//! ([`rank_records`](super::rank_records)) after the fold, bounded by the budget, written as the
//! read's `parley-vous.lens` record on stdout and in its receipt. A read past its `budget.ms` at a
//! check between phases, or whose `budget.bytes` cannot hold a digest naming no records, declines
//! instead ([`QueryDeclined`], `budget.rs`): it is still a recorded run, and ends with status 2.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use super::budget::{BudgetDecline, Deadline};
use super::fold::View;
use super::load::{Load, LoadOptions};
use super::locate::{LocateError, resolve_cwd};
use super::query::{AcceptedQuery, QueryRefusal, QueryRequest, plan_query};
use super::rank::Ranking;
use super::recorded::{Ports, settle, start_run, unplaceable};
use super::reply::answer;
use super::retention::ReaderRetention;
use crate::messages::Lens;
use crate::port::{Clock, EnvError, Environment, Filesystem, Randomness, Streams};
use crate::write::{Refusal, StartError, UnreadableVariable};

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
    /// How many receipts of this reader's own reads to keep
    /// ([`ReaderRetention`]).
    pub retention: ReaderRetention,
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
            retention: ReaderRetention::default(),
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
    /// Records in the window, the digest's bound disregarded: what the digest was drawn from.
    pub in_window: usize,
    /// Records the digest names.
    pub answered: usize,
    /// Records of the window the digest does not name, the folded ones included. Zero is a count,
    /// not an absence (§9).
    pub excluded: usize,
    /// How many of `excluded` the fold left out, rather than the bound.
    pub folded: usize,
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
    /// The ranking the digest was cut from: `ranked` holds the records the digest names, in rank
    /// order and with their places in the whole window's order, while `outcomes` and `counts`
    /// describe the whole window. A run's outcome is the window's, so one whose `end` the bound cut
    /// is still succeeded. What the bound cut and the fold left out is in none of it.
    pub ranking: Ranking,
    /// The digest, exactly as the read's `parley-vous.lens` record carries it.
    pub digest: Lens,
    /// The digest's line in UTF-8 bytes, its newline included: the length of the line the writer
    /// rendered for stdout, which is the line the byte bound was measured on. It is not a count of
    /// bytes delivered: when a sink failed (status 4), stdout may hold less of it, or none.
    pub digest_bytes: usize,
    /// The digest's line as the writer rendered it for stdout, without its trailing newline: the
    /// exact text, its members in the order rendered and every number as written, which a caller
    /// that passes the lens on carries rather than re-serialises [`QueryAnswer::digest`]. Like
    /// [`QueryAnswer::digest_bytes`], it is not a record of delivery: when a sink failed (status
    /// 4), stdout may hold less of it, or none.
    pub digest_line: String,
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

/// A read that was recorded and declined on its budget: it wrote no digest.
#[derive(Debug, Clone, PartialEq)]
pub struct QueryDeclined {
    /// The read's own run.
    pub run: String,
    /// The receipt the read wrote, where its query and its decline are.
    pub receipt: String,
    /// The query record, by `(run, seq)`.
    pub query: QueryId,
    /// What was asked, as recorded.
    pub accepted: AcceptedQuery,
    /// Why it declined, as its `parley-vous.error` states it.
    pub decline: BudgetDecline,
    /// The load the read made before it declined: whole, never part of one.
    pub load: Load,
    /// The read's exit status: 2, or 4 when a sink failed (§3.4).
    pub status: u8,
    /// Whether the receipt confirmed the query record ([`QueryAnswer::recorded`]).
    pub recorded: bool,
}

/// What a read came to.
#[derive(Debug, Clone, PartialEq)]
pub enum QueryOutcome {
    /// Refused before anything was read or written.
    Refused(Vec<QueryRefusal>),
    /// Recorded and answered.
    Answered(Box<QueryAnswer>),
    /// Recorded, and declined because it could not answer within its budget.
    Declined(Box<QueryDeclined>),
}

/// Why a read that was accepted could not be answered.
#[derive(Debug)]
pub enum QueryError {
    /// The read's run could not start (§3.2), a working directory that could not be read included
    /// (flyingrobots/parley-vous#427): it said so, and nothing was read.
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
    /// A reader validator failed. Its error was reported by the read and its receipt settled.
    Validator {
        /// Exit status after reporting.
        status: u8,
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
/// A refused read touches no port. An accepted one reads the monotonic clock once, which its
/// `budget.ms` runs from, and is a run (`tool` and `v` from [`QueryOptions::reader`], command
/// `read`): its bootstrap line, its `parley-vous.query` record and its `parley-vous.lens` digest go
/// to stdout, and its receipt holds the head, the query, a step saying it was recorded, a step
/// saying how the window ranked, the digest, a step saying what the digest named, and `end`. A
/// read that declines holds a step and a `query.over_budget` error in place of the digest and its
/// step. `asker.cwd` is the working directory when the request states none; `asker.task` is never
/// inferred. `inv` is over the question: the view, the window, the budget, the asker's tool and
/// task, and `fold` when stated, never the directory (§2.2).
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
    query_with_profile(
        fs,
        env,
        clock,
        randomness,
        streams,
        request,
        (opts, super::NumberProfile::Exact, false),
        None,
    )
}

#[allow(
    clippy::too_many_arguments,
    reason = "internal profile wrapper forwards host ports, query options, and optional admitted sources"
)]
pub(crate) fn query_with_profile<F, E, C, R, S>(
    fs: &mut F,
    env: &E,
    clock: &mut C,
    randomness: &mut R,
    streams: &mut S,
    request: &QueryRequest,
    (opts, numbers, package_layout): (&QueryOptions, super::NumberProfile<'_>, bool),
    admitted: Option<&super::AdmittedSources>,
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
    // The deadline is the whole read's, so its clock starts before anything else is read.
    let deadline = Deadline::start(accepted.budget().ms, clock);
    let Ok(cwd) = resolve_cwd(env, None) else {
        // Spec §3.2: the read's run cannot be placed, and says so (flyingrobots/parley-vous#427).
        let mut ports = Ports { fs, clock, streams };
        return Err(unplaceable(&mut ports, env, randomness, opts));
    };
    accepted.infer_cwd(&cwd);
    // Placement, the load and the head all work from this one reading of the working directory,
    // which is what the query records: a host's directory can move between two readings.
    let env = &Pinned { env, cwd: &cwd };
    let mut ports = Ports { fs, clock, streams };
    let mut run = start_run(&mut ports, env, randomness, &accepted, &cwd, opts)?;
    answer(
        &mut ports,
        env,
        randomness,
        &mut run,
        accepted,
        (&cwd, opts, &deadline, numbers, package_layout, admitted),
    )
    .map_err(|error| settle(&mut ports, run, error))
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
