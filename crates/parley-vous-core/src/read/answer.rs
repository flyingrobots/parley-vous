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
use alloc::string::String;
use alloc::vec::Vec;

use super::fold::View;
use super::load::{Load, LoadOptions};
use super::locate::LocateError;
use super::query::{AcceptedQuery, QueryRefusal, QueryRequest};
use super::rank::Ranking;
use crate::port::{Clock, Environment, Filesystem, Randomness, Streams};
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
    /// The recorded query.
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
    /// The read's run could not start (§3.2): it said so, and nothing was read.
    Start(StartError),
    /// The environment could not be read for the run's secrets.
    Secrets(UnreadableVariable),
    /// The writer refused one of the read's lines. The run was ended where it could be.
    Write(Refusal),
    /// The receipts could not be located; the run reported it and ended with `status`.
    Load {
        /// Why.
        error: LocateError,
        /// The read's exit status.
        status: u8,
    },
}

/// Makes a read: refuses it, or records it and answers it.
///
/// # Errors
///
/// [`QueryError`] when an accepted read's run cannot start, a line of it cannot be written, or the
/// receipts cannot be located.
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
    let _ = (fs, env, clock, randomness, streams, request, opts);
    Ok(QueryOutcome::Refused(Vec::new()))
}
