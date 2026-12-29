//! This module owns the run a read is recorded as (spec §9, §2.1, §2.2): its question (`resolved`
//! and `inv`), its head and declared effects, starting it through the core's writer, and the
//! records it writes, the `parley-vous.query` record and its steps.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use serde_json::{Map, Value, json};

use super::answer::{QueryError, QueryOptions};
use super::fold::View;
use super::locate::{LocateError, repo_receipt_dir, resolve_named, state_receipt_dir};
use super::query::AcceptedQuery;
use crate::messages::{HeadEffects, ReadQuery, ReadQueryView, ReceiptStep, SchemaRef};
use crate::port::{Clock, Environment, Filesystem, Randomness, Streams};
use crate::write::{
    DeclaredSecrets, ERROR_STATUS, HeadInput, Place, Question, Record, Route, Run,
    SINK_FAILED_STATUS, Scrub, SecretSet, StartConfig, StartError, Started, StartupCode,
    StartupFailure, build_head, collect_secret_values, reserve_run,
};

/// The three ports a run writes through.
pub(super) struct Ports<'p, F, C, S> {
    pub(super) fs: &'p mut F,
    pub(super) clock: &'p mut C,
    pub(super) streams: &'p mut S,
}

impl<F: Filesystem, C: Clock, S: Streams> Ports<'_, F, C, S> {
    pub(super) fn emit(
        &mut self,
        run: &mut Run,
        route: Route,
        record: &Record,
    ) -> Result<u64, QueryError> {
        run.emit(
            self.fs,
            self.clock,
            self.streams,
            route,
            record,
            &Scrub::Tool,
        )
        .map(|emitted| emitted.line.seq())
        .map_err(QueryError::Write)
    }

    /// Emits `record` and says whether the receipt took it ([`Emitted::receipt`]): the writer's
    /// own outcome for the receipt's copy, inline or as a reference to a stored sidecar.
    ///
    /// [`Emitted::receipt`]: crate::write::Emitted::receipt
    pub(super) fn emit_recorded(
        &mut self,
        run: &mut Run,
        route: Route,
        record: &Record,
    ) -> Result<(u64, bool), QueryError> {
        run.emit(
            self.fs,
            self.clock,
            self.streams,
            route,
            record,
            &Scrub::Tool,
        )
        .map(|emitted| (emitted.line.seq(), emitted.receipt))
        .map_err(QueryError::Write)
    }

    pub(super) fn step(
        &mut self,
        run: &mut Run,
        decision: String,
        because: &str,
        detail: Map<String, Value>,
    ) -> Result<u64, QueryError> {
        let step = ReceiptStep {
            event: String::from("receipt.step"),
            t: 0,
            seq: 0,
            run: String::new(),
            decision,
            because: String::from(because),
            detail: Some(detail),
            schema: SchemaRef {
                id: String::from(ReceiptStep::SCHEMA_ID),
                version: String::from(ReceiptStep::SCHEMA_VERSION),
            },
            producer: crate::write::placeholder_producer(),
            extra: Map::new(),
        };
        let record = Record::from_message(&step).map_err(QueryError::Write)?;
        self.emit(run, Route::Receipt, &record)
    }
}

/// Enforces RFC 0001 Table 2: a `parley-vous.lens` is written only by a read that validates;
/// a read with validation switched off (`QueryOptions::validate == false`) writes no lens.
pub(super) fn require_validation(opts: &QueryOptions) -> Result<(), QueryError> {
    if !opts.validate {
        return Err(QueryError::ValidationRequired);
    }
    Ok(())
}

/// Target context for starting a recorded read or drill-down run.
pub(super) struct RunTarget<'a> {
    pub(super) cwd: &'a str,
    pub(super) opts: &'a QueryOptions,
    pub(super) admitted: Option<&'a super::AdmittedSources>,
}
/// Starts the run a read is recorded as and writes its head: the program `opts.reader` names,
/// command `read`, its `resolved` and `inv` the question, its bookkeeping the receipt directory
/// placement chose. A head that cannot be built or written takes the receipt back
/// ([`QueryError::Abandoned`], naming what could not be removed).
pub(super) fn start_run<F, E, C, R, S>(
    ports: &mut Ports<'_, F, C, S>,
    env: &E,
    randomness: &mut R,
    accepted: &AcceptedQuery,
    target: &RunTarget<'_>,
) -> Result<Run, QueryError>
where
    F: Filesystem,
    E: Environment,
    C: Clock,
    R: Randomness,
    S: Streams,
{
    require_validation(target.opts)?;
    start_run_as(ports, env, randomness, "read", &question(accepted), target)
}

/// A read whose working directory cannot be read cannot be placed, and its run says so as any
/// run does (spec §3.2, flyingrobots/parley-vous#427): placement, given the environment as it is,
/// writes the one `startup.failed` line, and nothing else is written. Should the directory be
/// readable by then, the reserved run is abandoned with the same failure, so the read never runs
/// against a directory other than the one it could not read.
pub(super) fn unplaceable<F, E, C, R, S>(
    ports: &mut Ports<'_, F, C, S>,
    env: &E,
    randomness: &mut R,
    opts: &QueryOptions,
) -> QueryError
where
    F: Filesystem,
    E: Environment,
    C: Clock,
    R: Randomness,
    S: Streams,
{
    let reader = &opts.reader;
    let config = StartConfig {
        tool: &reader.name,
        version: &reader.version,
        session: opts.session.as_deref(),
        inv: None,
        dry_run: false,
        secrets: SecretSet::new(core::iter::empty::<&str>()),
        early_failure: None,
    };
    match reserve_run(
        ports.fs,
        env,
        ports.clock,
        randomness,
        ports.streams,
        &config,
    ) {
        Err(start) => QueryError::Start(start),
        Ok(reserved) => {
            let failure = StartupFailure {
                code: StartupCode::ReceiptUnwritable,
                problem: String::from(
                    "No writable receipt location: the working directory could not be read",
                ),
                remedy: String::from("run from a directory that exists"),
            };
            QueryError::Start(StartError::Failed(Box::new(reserved.abandon(
                ports.fs,
                ports.clock,
                ports.streams,
                &config,
                failure,
            ))))
        }
    }
}

/// Starts the run a read is recorded as, under `command`, with `resolved` as the head's `resolved`
/// and the preimage of its `inv`: [`start_run`] for any recorded read, a drill-down included.
pub(super) fn start_run_as<F, E, C, R, S>(
    ports: &mut Ports<'_, F, C, S>,
    env: &E,
    randomness: &mut R,
    command: &str,
    resolved: &Map<String, Value>,
    target: &RunTarget<'_>,
) -> Result<Run, QueryError>
where
    F: Filesystem,
    E: Environment,
    C: Clock,
    R: Randomness,
    S: Streams,
{
    let opts = target.opts;
    let secrets = SecretSet::new(core::iter::empty::<&str>());
    let reader = &opts.reader;
    let inv = Question {
        tool: &reader.name,
        version: &reader.version,
        command,
        resolved,
    }
    .inv(&secrets, &[])
    .map_err(QueryError::Write)?;
    let argv = [reader.name.clone(), String::from(command)];
    let declared = DeclaredSecrets::classify(core::iter::empty::<&str>());
    let supplied = collect_secret_values(&argv, &declared, env).map_err(QueryError::Secrets)?;
    let config = StartConfig {
        tool: &reader.name,
        version: &reader.version,
        session: opts.session.as_deref(),
        inv: inv.as_deref(),
        dry_run: false,
        secrets,
        early_failure: None,
    };
    let reserved = reserve_run(
        ports.fs,
        env,
        ports.clock,
        randomness,
        ports.streams,
        &config,
    )
    .map_err(QueryError::Start)?;
    let mut run = Run::new(
        reserved
            .bootstrap(ports.fs, ports.clock, ports.streams, &config)
            .map_err(QueryError::Start)?,
    );
    let head = match build_head(
        &HeadInput {
            tool: &reader.name,
            version: &reader.version,
            inv: inv.as_deref(),
            session: opts.session.as_deref(),
            argv: &argv,
            resolved,
            inputs: &[],
            effects: effects(ports.fs, env, target, run.started()),
            dry_run: false,
        },
        &declared,
        &supplied,
    ) {
        Ok(head) => head,
        Err(refusal) => {
            // Built once placement is known, so it can declare the directory in use; a head that
            // cannot be built takes the receipt back, as one that cannot be written does.
            let left = run.abort(ports.fs);
            return Err(QueryError::Abandoned { refusal, left });
        }
    };
    if let Err(refusal) = run.write_head(ports.fs, ports.clock, ports.streams, &head, &supplied) {
        // A run whose head cannot be written cannot close its receipt: it is taken back.
        let left = run.abort(ports.fs);
        return Err(QueryError::Abandoned { refusal, left });
    }
    Ok(run)
}

/// Closes a recorded read whose answer failed, and says what failed: a refused line ends the run
/// with status 4 where the writer allows it, the status of that `end` kept on the error, and
/// otherwise the run stays without an `end`, which says truthfully that it did not finish. A run
/// that could not end still lets go of its directory; its receipt stays.
pub(super) fn settle<F: Filesystem, C: Clock, S: Streams>(
    ports: &mut Ports<'_, F, C, S>,
    mut run: Run,
    mut error: QueryError,
) -> QueryError {
    if matches!(error.cause(), QueryError::Write(_))
        && !run.has_ended()
        && let Ok(ended) = run.end(ports.fs, ports.clock, ports.streams, SINK_FAILED_STATUS)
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
    run.release(ports.fs);
    error
}

/// Reports receipts that could not be located as the run's `error`, and ends it with status 2.
pub(super) fn load_failed<F: Filesystem, C: Clock, S: Streams>(
    ports: &mut Ports<'_, F, C, S>,
    run: &mut Run,
    error: LocateError,
) -> QueryError {
    let record = Record::from_map(object(json!({
        "event": "error",
        "code": "read.receipts_unlocatable",
        "problem": "the receipts of the working directory could not be located, so the read has no answer",
        "remedy": "make the working directory readable through the environment and read again",
        "_schema": {"id": "parley-vous.error", "version": "1.0.0"},
    })));
    let status = match record
        .map_err(QueryError::Write)
        .and_then(|r| ports.emit(run, Route::Stderr, &r))
    {
        Ok(_) => run
            .end(ports.fs, ports.clock, ports.streams, ERROR_STATUS)
            .map_or(SINK_FAILED_STATUS, |ended| ended.status),
        Err(_) => run
            .end(ports.fs, ports.clock, ports.streams, SINK_FAILED_STATUS)
            .map_or(SINK_FAILED_STATUS, |ended| ended.status),
    };
    QueryError::Load { error, status }
}

pub(crate) fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => Map::new(),
    }
}

/// A step's `detail`, with `fold` when it was stated.
pub(super) fn detail(value: Value, fold: Option<bool>) -> Map<String, Value> {
    let mut map = object(value);
    if let Some(fold) = fold {
        map.insert(String::from("fold"), Value::Bool(fold));
    }
    map
}

/// The head's `resolved`, and what enters `inv`: the question, never the clock or the directory
/// (§2.2). `asker.cwd` is left out: it moves with the process, and an `inv` that moves with the
/// directory identifies nothing.
fn question(accepted: &AcceptedQuery) -> Map<String, Value> {
    let asker = accepted.asker();
    let mut who = Map::new();
    who.insert(String::from("tool"), Value::String(asker.tool.clone()));
    if let Some(task) = &asker.task {
        who.insert(String::from("task"), Value::String(task.clone()));
    }
    if let Some(on_behalf_of) = &asker.on_behalf_of {
        who.insert(
            String::from("on_behalf_of"),
            Value::String(on_behalf_of.clone()),
        );
    }
    detail(
        json!({
            "command": "read",
            "view": accepted.view().as_str(),
            "window": accepted.window(),
            "budget": accepted.budget(),
            "asker": who,
        }),
        accepted.fold(),
    )
}

/// What the read declares it touches: every admitted receipt location with everything beneath it
/// (`**`: a sidecar is under its run's directory inside the receipt directory, spec §5) and every
/// admitted history segment named, each resolved as the loader resolves it (a segment that cannot
/// be resolved is not read), read; no subject-matter write; and its bookkeeping.
fn effects<F: Filesystem, E: Environment>(
    fs: &F,
    env: &E,
    target: &RunTarget<'_>,
    started: &Started,
) -> HeadEffects {
    let cwd = target.cwd;
    let opts = target.opts;
    let admitted = target.admitted;
    let history = &opts.history;
    let mut reads = Vec::new();
    let discover_builtin = admitted.is_none_or(super::AdmittedSources::allow_builtin_discovery);
    if discover_builtin {
        if let Ok(repo) = repo_receipt_dir(env, Some(cwd)) {
            reads.push(format!("{repo}/**"));
        }
        if let Ok(Some(state)) = state_receipt_dir(fs, env, Some(cwd)) {
            reads.push(format!("{state}/**"));
        }
    }
    if let Some(admitted) = admitted {
        for src in admitted.sources() {
            let glob = format!("{}/**", src.trim_end_matches('/'));
            if !reads.contains(&glob) {
                reads.push(glob);
            }
        }
    }
    for named in history {
        if let Ok(path) = resolve_named(env, Some(cwd), named)
            && admitted.is_none_or(|a| a.allow_builtin_discovery() || a.admits(&path))
            && !reads.contains(&path)
        {
            reads.push(path);
        }
    }
    let mut extra = Map::new();
    extra.insert(
        String::from("bookkeeping"),
        bookkeeping(
            &started.place,
            opts.retention.policy().is_some(),
            &started.history_bookkeeping(),
        ),
    );
    HeadEffects {
        reads: Some(reads),
        writes: Some(Vec::new()),
        network: Some(false),
        idempotent: Some(true),
        extra,
    }
}

/// The evidence writes the read's run performs (spec §4.3): it creates its receipt in the
/// directory placement chose and appends to it (sidecars, under the same directory, included),
/// creates `.parley-vous/.gitignore` (§5.2) exactly when placement reports it made it
/// ([`Place::ignore_created`]), whichever location the receipt took, and — when the shared history
/// stream (§8) is active — creates and appends beneath its directory. When its retention may delete
/// (`retains`), it declares `delete` in the same directory, before it performs it: a read deletes
/// only receipts of this reader's own reads there (`read::retention`), never the history it was
/// asked about.
fn bookkeeping(place: &Place, retains: bool, history: &[crate::write::Bookkeeping]) -> Value {
    let dir = format!("{}/", place.dir);
    let mut entries = vec![
        json!({"op": "create", "scope": dir}),
        json!({"op": "append", "scope": dir}),
    ];
    if retains {
        entries.push(json!({"op": "delete", "scope": dir}));
    }
    if let Some(ignore) = &place.ignore_created {
        entries.push(json!({"op": "create", "scope": ignore}));
    }
    for entry in history {
        if entry.op != "delete" {
            entries.push(json!({"op": entry.op, "scope": entry.scope}));
        }
    }
    Value::Array(entries)
}

/// The `parley-vous.query@2.0.0` message of an accepted read, carrying the caller's session when
/// one was supplied (§2.1). The writer owns the envelope.
pub(super) fn query_message(
    accepted: &AcceptedQuery,
    session: Option<&str>,
    admitted: Option<&super::AdmittedSources>,
) -> ReadQuery {
    ReadQuery {
        event: String::from("query"),
        t: 0,
        seq: 0,
        run: String::new(),
        session: session.map(String::from),
        asker: accepted.asker().clone(),
        authority: admitted.map_or_else(
            || crate::messages::RequestedAuthority {
                source: String::from("none"),
                policy: None,
                extra: Map::new(),
            },
            super::AdmittedSources::to_requested_authority,
        ),
        view: match accepted.view() {
            View::WhatRan => ReadQueryView::WhatRan,
            View::WhatFailed => ReadQueryView::WhatFailed,
            View::WhatChanged => ReadQueryView::WhatChanged,
            View::HowItDecided => ReadQueryView::HowItDecided,
            View::Everything => ReadQueryView::Everything,
        },
        budget: accepted.budget().clone(),
        window: accepted.window().clone(),
        note: accepted.note().map(String::from),
        fold: accepted.fold(),
        records: None,
        schema: SchemaRef {
            id: String::from(ReadQuery::SCHEMA_ID),
            version: String::from(ReadQuery::SCHEMA_VERSION),
        },
        producer: crate::write::placeholder_producer(),
        extra: Map::new(),
    }
}
