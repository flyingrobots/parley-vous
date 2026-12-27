//! This module owns starting a run: choosing the run id, creating the receipt, announcing it in
//! the bootstrap line, and, when the run cannot start, saying so in one line (spec §3.1, §3.2).
//!
//! A run starts in two steps so that what a tool supplies before the bootstrap line (its resolved
//! arguments, its declared sources) can still fail it:
//!
//! 1. [`reserve_run`] chooses a run id that carries no declared secret, refuses a session that
//!    carries one, and creates the receipt, empty and exclusively ([`place_receipt`](crate::write::place_receipt)). It takes
//!    nothing from the clock before it has checked the reading is usable, and creates nothing for a
//!    run that cannot print. Once the receipt is placed it resolves the shared history stream
//!    (spec §8): an existing directory is held open for the run, a missing one is created only
//!    after the head declares it, or the run has none and says why after its head
//!    ([`Started::history_unavailable`]). No stream is a reason for a run not to start.
//!    A run id that evidence in the receipt directory already holds (a receipt, a sidecar
//!    directory, a receipt retention set aside) is never used: placement takes back what it made
//!    and a fresh id is placed, up to [`RUN_ID_RETRIES`] more times (flyingrobots/parley-vous#362).
//! 2. [`Reserved::bootstrap`] writes the bootstrap line to stdout, which is `seq` 0 and names the
//!    absolute path of the receipt that exists; or [`Reserved::abandon`] removes the receipt and
//!    writes the one `startup.failed` line to stderr.
//!
//! A failure that reaches no bootstrap line is [`StartFailed`]: one line on stderr, status
//! [`STARTUP_FAILED_STATUS`], no receipt, nothing on stdout. A write that fails is reported
//! beside it, never swallowed.

mod direct;

pub(crate) use direct::DirectBootstrap;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use crate::messages::{ReceiptPaths, RecordId, RunBootstrap, SchemaRef, StartupFailed};
use crate::port::{
    Clock, Environment, Filesystem, FsError, FsErrorKind, Randomness, StreamError, StreamName,
    Streams,
};
use crate::write::discovery::Bookkeeping;
use crate::write::history::{
    FIELD as HISTORY_FIELD, History, HistorySelection, HistoryUnavailable,
};
use crate::write::line::{Line, LineWriter, RunId, line_time};
use crate::write::place::{
    NotPlaced, Place, Relocation, StartupCode, StartupFailure, held_failure, names_hold, place_new,
};
use crate::write::record::Record;
use crate::write::refusal::Refusal;
use crate::write::scrub::Scrub;
use crate::write::secrets::SecretSet;

/// The exit status of a run that could not start (spec §3.4).
pub const STARTUP_FAILED_STATUS: u8 = 3;

/// How many times a run id that carries a declared secret is replaced before the run is given up as
/// unable to avoid one: seventeen ids in all, as the TypeScript and Python writers try. A run id
/// that evidence already holds is replaced as many times, by the same count: one held id is
/// already a once-in-a-lifetime collision, so seventeen in a row say the host's randomness or
/// clock does not change between ids.
const RUN_ID_RETRIES: usize = 16;

/// What a run is, for the lines that start it.
#[derive(Debug, Clone)]
pub struct StartConfig<'a> {
    /// The program's name (`tool`).
    pub tool: &'a str,
    /// The program's own version (`v`).
    pub version: &'a str,
    /// The session, when the caller supplied one or one was inherited.
    pub session: Option<&'a str>,
    /// The identity of the question, when known at this point (spec §2.2).
    pub inv: Option<&'a str>,
    /// Whether this is a dry run.
    pub dry_run: bool,
    /// The values of every declared secret of the program (spec §5.3).
    pub secrets: SecretSet,
    /// A failure the caller already knows, found before any receipt exists (no command named, for
    /// one): reported after the checks of the run id and the session, before a receipt is created.
    pub early_failure: Option<StartupFailure>,
}

/// A run that could not start: the line that says so, and the status it ends with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartFailed {
    /// Always [`STARTUP_FAILED_STATUS`].
    pub status: u8,
    /// Why.
    pub failure: StartupFailure,
    /// The `startup.failed` line written to stderr, when one could be written.
    pub line: Option<Line>,
    /// The failure to write it to stderr: nothing else can be said, and the caller can see that.
    pub stderr_failure: Option<StreamError>,
    /// Why no line was written, when the clock's reading was one a line cannot hold: with `line`
    /// `None` and this `None`, nothing was attempted.
    pub refusal: Option<Refusal>,
    /// Paths that may remain after this start, and whose owner may not be known: the reserved
    /// receipt when the run was abandoned and its removal is uncertain, a name placement could
    /// not show gone while it tried run ids (which may be another writer's receipt, published at
    /// the same name while this writer's create failed), a temporary ignore file. They are for a
    /// person to look at: "no receipt" is then not known to be true. A caller **must not** delete
    /// anything on this list. Empty when nothing is known to remain.
    pub receipt_left: Vec<String>,
}

/// Why a run did not start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartError {
    /// The run could not start, and said so (spec §3.2).
    Failed(Box<StartFailed>),
    /// The line could not be written at all, because the clock's reading is not a time a line can
    /// hold. No startup line is possible, since it too carries `t`: the run ends as a failed port
    /// (status 4, spec §5.4) and the caller names it on whatever channel it still has.
    Refused {
        /// What the clock gave.
        refusal: Refusal,
        /// Paths that may remain, whose owner may not be known, as
        /// [`StartFailed::receipt_left`]: never to be deleted by the caller. Empty when nothing
        /// is known to remain.
        receipt_left: Vec<String>,
    },
}

/// A run with a run id and a receipt that exists, empty, and no line written yet.
#[derive(Debug)]
pub struct Reserved {
    output: super::OutputMode,
    writer: LineWriter,
    place: Place,
    /// The shared history stream (spec §8), resolved once the receipt is placed.
    history: History,
}

/// A run that has announced its receipt.
#[derive(Debug)]
pub struct Started {
    pub(super) output: super::OutputMode,
    /// The complete structured bootstrap reached stdout, even after its failure report is drained.
    bootstrap_delivered: bool,
    /// The run's writer: its next `seq` is 1, the receipt head's.
    pub writer: LineWriter,
    /// Where the receipt is.
    pub place: Place,
    /// The bootstrap line written to stdout, `seq` 0.
    pub bootstrap: Line,
    /// The failure to write it to stdout, held for the report after the head (spec §5: the head is
    /// the receipt's first line, so a stdout that refuses the bootstrap line is reported once the
    /// head is in place).
    pub stdout_failure: Option<StreamError>,
    /// Whether the relocation warning has been written (it is written once).
    warned: bool,
    /// The shared history stream (spec §8): it receives every line the receipt takes.
    pub(crate) history: History,
    /// The initiating request written on the bootstrap line (`triggered_by`, ruling A1, OG-55).
    triggered_by: Option<RecordId>,
}

/// Starts a run: see the module's description of the two steps.
///
/// # Errors
///
/// [`StartError::Failed`] after writing one `startup.failed` line to stderr when no run id free of
/// a declared secret can be chosen (`startup.secret_in_path`), the session carries a secret
/// (`startup.secret_in_identity`), no receipt location is usable (`startup.receipt_unwritable`,
/// or `startup.secret_in_path` when every path would carry a secret), or every candidate id is
/// one that evidence already holds (`startup.receipt_unwritable`); [`StartError::Refused`]
/// when the clock reads a time a line cannot hold.
pub fn reserve_run<F, E, C, R, S>(
    fs: &mut F,
    env: &E,
    clock: &mut C,
    randomness: &mut R,
    streams: &mut S,
    config: &StartConfig<'_>,
) -> Result<Reserved, StartError>
where
    F: Filesystem,
    E: Environment,
    C: Clock,
    R: Randomness,
    S: Streams,
{
    reserve_run_with_output(
        fs,
        env,
        clock,
        randomness,
        streams,
        config,
        super::OutputMode::default(),
    )
}

/// Reserves a run with the selected stream rendering.
///
/// # Errors
///
/// As for [`reserve_run`].
pub fn reserve_run_with_output<
    F: Filesystem,
    E: Environment,
    C: Clock,
    R: Randomness,
    S: Streams,
>(
    fs: &mut F,
    env: &E,
    clock: &mut C,
    randomness: &mut R,
    streams: &mut S,
    config: &StartConfig<'_>,
    output: super::OutputMode,
) -> Result<Reserved, StartError> {
    identify_run(clock, randomness, streams, config, output)?
        .reserve(fs, env, clock, randomness, streams, config)
}

/// The checked run identity, before any host credential resolver or receipt placement.
#[derive(Debug)]
pub(crate) struct Identified {
    history: HistorySelection,
    output: super::OutputMode,
    writer: LineWriter,
}

/// Chooses an identity and rules on early startup failures before placement or host callbacks.
pub(crate) fn identify_run<C: Clock, R: Randomness, S: Streams>(
    clock: &mut C,
    randomness: &mut R,
    streams: &mut S,
    config: &StartConfig<'_>,
    output: super::OutputMode,
) -> Result<Identified, StartError> {
    identify_run_with_producer(clock, randomness, streams, config, output, None)
}

/// Chooses an identity with caller-supplied producer metadata.
pub(crate) fn identify_run_with_producer<C: Clock, R: Randomness, S: Streams>(
    clock: &mut C,
    randomness: &mut R,
    streams: &mut S,
    config: &StartConfig<'_>,
    mut output: super::OutputMode,
    producer: Option<crate::messages::Producer>,
) -> Result<Identified, StartError> {
    // Nothing is created, and no id is spent, for a clock no line can carry.
    line_time(clock.wall()).map_err(|refusal| StartError::Refused {
        refusal,
        receipt_left: Vec::new(),
    })?;
    // A run id is never the placeholder (`RunId`), so every line below names a run's own id,
    // except the one that names the placeholder because no id free of a secret was found.
    let mut run = RunId::generate(clock, randomness);
    for _ in 0..RUN_ID_RETRIES {
        if !config.secrets.occurs_in(run.as_str()) {
            break;
        }
        run = RunId::generate(clock, randomness);
    }
    let unchosen = config.secrets.occurs_in(run.as_str());
    let mut writer = LineWriter::new(run, config.secrets.clone());
    if unchosen {
        // The line must not name a candidate, which carries a secret: it names the placeholder,
        // the one line that may (spec §3.2).
        writer = LineWriter::for_secret_placeholder(config.secrets.clone());
    }
    writer.set_producer(producer.unwrap_or_else(|| crate::messages::Producer {
        tool: String::from(config.tool),
        v: String::from(config.version),
        hostname: String::from("unknown"),
        pid: None,
        instance: None,
    }));
    let routing = config.early_failure.as_ref().filter(|f| {
        matches!(
            f.code,
            StartupCode::InteractiveSink
                | StartupCode::InteractiveTerminal
                | StartupCode::InteractiveCaptureCallback
        )
    });
    let failure = if let Some(failure) = routing {
        failure.clone()
    } else if unchosen {
        StartupFailure {
            code: StartupCode::SecretInPath,
            problem: String::from("no run id free of a declared secret value could be chosen"),
            remedy: String::from("do not pass a value this short as a declared secret"),
        }
    } else if config
        .session
        .is_some_and(|session| config.secrets.occurs_in(session))
    {
        // A session is the caller's and can be withheld, so one that carries a secret is a
        // failure: the startup line omits it. The tool's name and version are public, and printed
        // on every startup line whatever they hold, so a secret inside them is not protectable and
        // the run goes on (spec §5.3).
        StartupFailure {
            code: StartupCode::SecretInIdentity,
            problem: String::from(
                "the session id contains a declared secret value and cannot be printed",
            ),
            remedy: String::from("supply a session id that does not contain the secret"),
        }
    } else if let Some(early) = config.early_failure.clone() {
        // Found before any receipt exists: no command is named. Reported once the run id and the
        // session are known to be free of a secret, and before anything is created.
        early
    } else {
        return Ok(Identified {
            output,
            writer,
            history: HistorySelection::Environment,
        });
    };
    Err(start_error(
        &mut writer,
        clock,
        streams,
        config,
        failure,
        &mut output,
        Vec::new(),
    ))
}

impl Identified {
    pub(crate) fn with_history(mut self, history: HistorySelection) -> Self {
        self.history = history;
        self
    }

    pub(crate) fn reserve<F: Filesystem, E: Environment, C: Clock, R: Randomness, S: Streams>(
        self,
        fs: &mut F,
        env: &E,
        clock: &mut C,
        randomness: &mut R,
        streams: &mut S,
        config: &StartConfig<'_>,
    ) -> Result<Reserved, StartError> {
        let Self {
            mut output,
            mut writer,
            history,
        } = self;
        match place_fresh(fs, env, clock, randomness, &mut writer, &config.secrets) {
            Ok(place) => {
                let history = History::open(fs, env, clock, &config.secrets, history);
                Ok(Reserved {
                    output,
                    writer,
                    place,
                    history,
                })
            }
            Err((failure, left)) => Err(start_error(
                &mut writer,
                clock,
                streams,
                config,
                failure,
                &mut output,
                left,
            )),
        }
    }
}

fn start_error<C: Clock, S: Streams>(
    writer: &mut LineWriter,
    clock: &mut C,
    streams: &mut S,
    config: &StartConfig<'_>,
    failure: StartupFailure,
    output: &mut super::OutputMode,
    left: Vec<String>,
) -> StartError {
    match say(writer, clock, streams, config, failure, output) {
        Ok(mut failed) => {
            failed.receipt_left = left;
            StartError::Failed(Box::new(failed))
        }
        Err(refusal) => StartError::Refused {
            refusal,
            receipt_left: left,
        },
    }
}

/// Places the receipt for the writer's run id, and while that id cannot be used (evidence already
/// holds it, or a receipt of it may remain), for a fresh one, which replaces the writer's (nothing
/// is written yet): up to [`RUN_ID_RETRIES`] more draws, a draw that carries a declared secret or
/// repeats an id already tried counting as one. What an attempt made and could not show gone, and
/// the ignore file it created, are the placed receipt's to report and declare, or the failure's
/// to report.
///
/// When every draw is used up, the failure names the last collision, its id and its directory,
/// and how many draws were not usable apart from it; the failure line takes an id no candidate
/// had ([`failure_id`]).
/// The failure of a start that placed no id in all its tries: the last retirement's reason when
/// the last unusable attempt was one (a persistent create failure is not a collision), else the
/// last collision, with the draws that were not usable counted apart.
fn exhausted(
    retired: Option<&StartupFailure>,
    collision: Option<&(RunId, String)>,
    unusable: usize,
) -> StartupFailure {
    let remedy = "check that the host's randomness and clock change between run ids";
    let mut failure = match (retired, collision) {
        (Some(failure), _) => failure.clone(),
        (None, Some((id, dir))) => held_failure(id.as_str(), dir, remedy),
        (None, None) => StartupFailure {
            code: StartupCode::ReceiptUnwritable,
            problem: String::from("No receipt: no draw gave a usable run id"),
            remedy: String::from(remedy),
        },
    };
    failure.problem = if retired.is_some() {
        alloc::format!(
            "{}; no run id could be placed in {} tries",
            failure.problem,
            RUN_ID_RETRIES + 1
        )
    } else {
        alloc::format!(
            "{}; no run id that existing evidence does not already hold could be chosen in {} tries",
            failure.problem,
            RUN_ID_RETRIES + 1
        )
    };
    if unusable > 0 {
        failure.problem = alloc::format!(
            "{}; {unusable} more draws were not usable (a repeat of an id already tried, or one carrying a declared secret)",
            failure.problem
        );
    }
    failure
}

fn place_fresh<F, E, C, R>(
    fs: &mut F,
    env: &E,
    clock: &mut C,
    randomness: &mut R,
    writer: &mut LineWriter,
    secrets: &SecretSet,
) -> Result<Place, (StartupFailure, Vec<String>)>
where
    F: Filesystem,
    E: Environment,
    C: Clock,
    R: Randomness,
{
    let mut left_behind = Vec::new();
    let mut ignore_created = None;
    let mut collision: Option<(RunId, String)> = None;
    // The last attempt whose id was retired in the state directory, and why: when no id is ever
    // placed, the failure is that, not a collision (a persistent create failure is not one).
    let mut retired: Option<StartupFailure> = None;
    let mut unusable = 0_usize;
    let mut tried: Vec<RunId> = Vec::new();
    let mut held_dirs: Vec<String> = Vec::new();
    // Set once a receipt could not be created in the repository location: that id is retired,
    // and every later id goes straight to the state location, for this reason.
    let mut skip_repo: Option<Box<Relocation>> = None;
    let Some(first) = writer.run().cloned() else {
        // Only the writer of a placeholder line has no run, and it is never placed.
        return Err((
            StartupFailure {
                code: StartupCode::SecretInPath,
                problem: String::from("no run id free of a declared secret value could be chosen"),
                remedy: String::from("do not pass a value this short as a declared secret"),
            },
            left_behind,
        ));
    };
    let mut candidate = first;
    for attempt in 0..=RUN_ID_RETRIES {
        if attempt > 0 {
            let drawn = RunId::generate(clock, randomness);
            // A repeated draw is not placed again: an earlier attempt may have left a receipt of
            // it, and a location that fails before its exclusive create would then take a second.
            if secrets.occurs_in(drawn.as_str()) || tried.contains(&drawn) {
                unusable += 1;
                continue;
            }
            candidate = drawn;
            let existing = writer.producer().clone();
            *writer = LineWriter::new(candidate.clone(), secrets.clone())
                .with_producer_prescrubbed(existing);
        }
        tried.push(candidate.clone());
        match place_new(fs, env, &candidate, secrets, skip_repo.as_deref()) {
            Ok(mut place) => {
                left_behind.append(&mut place.left_behind);
                place.left_behind = left_behind;
                place.ignore_created = place.ignore_created.or(ignore_created);
                return Ok(place);
            }
            Err(NotPlaced::Failed(failure, mut left)) => {
                left_behind.append(&mut left);
                return Err((failure, left_behind));
            }
            Err(NotPlaced::Held {
                dir,
                left_behind: mut left,
                ignore_created: created,
            }) => {
                left_behind.append(&mut left);
                ignore_created = ignore_created.or(created);
                if !held_dirs.contains(&dir) {
                    held_dirs.push(dir.clone());
                }
                collision = Some((candidate.clone(), dir));
                retired = None;
            }
            Err(NotPlaced::Retired {
                dir,
                failure,
                left_behind: mut left,
                ignore_created: created,
            }) => {
                left_behind.append(&mut left);
                ignore_created = ignore_created.or(created);
                if !held_dirs.contains(&dir) {
                    held_dirs.push(dir);
                }
                retired = Some(*failure);
            }
            Err(NotPlaced::NotCreated {
                dir,
                relocation,
                left_behind: mut left,
                ignore_created: created,
            }) => {
                left_behind.append(&mut left);
                ignore_created = ignore_created.or(created);
                // The repository directory is listed again before the failure line names an id.
                if !held_dirs.contains(&dir) {
                    held_dirs.push(dir);
                }
                // Until a later attempt says otherwise, this is why no id is placed: the
                // repository retired it, which is not evidence holding it.
                retired = Some(StartupFailure {
                    code: StartupCode::ReceiptUnwritable,
                    problem: alloc::format!("Run could not start: {}", relocation.why()),
                    remedy: String::from(relocation.fix()),
                });
                skip_repo = Some(relocation);
            }
        }
    }
    let failure = exhausted(retired.as_ref(), collision.as_ref(), unusable);
    let existing = writer.producer().clone();
    *writer = match failure_id(&*fs, clock, randomness, &tried, &held_dirs, secrets) {
        Some(named) => LineWriter::new(named, secrets.clone()).with_producer_prescrubbed(existing),
        // Every id the search allows carries a secret: §3.2's one case for the placeholder.
        None => {
            LineWriter::for_secret_placeholder(secrets.clone()).with_producer_prescrubbed(existing)
        }
    };
    Err((failure, left_behind))
}

/// The id of the failure line of a run whose every candidate was used up, so its `(run, 0)` is
/// no other run's bootstrap event (spec §1.3): one fresh draw, then its successor (a ULID's
/// monotonic step: the random part plus one) while the id is a candidate, carries a declared
/// secret, or is held by evidence in a directory placement found held, as a listing of it now
/// shows (a receipt `<id>.jsonl`, a sidecar directory, a quarantine name). A `RunId` is never the
/// placeholder, so neither is any step. Stuck randomness and a stuck clock still reach a free id:
/// each step is a new id, and the ids taken are finitely many.
///
/// When a directory cannot be listed no id is shown free, and the first step that is none of
/// the ids known to be taken is used **unproven**. That is accepted by the retention threat
/// model (owner's ruling of 2026-12-04, `retain` module, "Threat model"): run-id uniqueness is
/// probabilistic, not an enforced invariant, and a random source that repeats every candidate
/// together with a host error at the last listing is outside the guarantee (spec §2.1).
///
/// `None` only when [`RUN_ID_RETRIES`] and one more steps in all carry a declared secret: the
/// caller then names the placeholder, §3.2's one case for it.
fn failure_id<F: Filesystem, C: Clock, R: Randomness>(
    fs: &F,
    clock: &mut C,
    randomness: &mut R,
    tried: &[RunId],
    dirs: &[String],
    secrets: &SecretSet,
) -> Option<RunId> {
    // A directory that cannot be listed adds no names: the id found is then unproven (spec
    // §2.1), and is used all the same, as the first usable one.
    let mut names = Vec::new();
    for dir in dirs {
        if let Ok(mut found) = fs.list_dir(dir) {
            names.append(&mut found);
        }
    }
    let first = RunId::generate(clock, randomness);
    // Every taken id is a candidate or a name listed: this many taken steps always reach one
    // that is neither. Ids that carry a secret have an allowance of their own.
    let taken_budget = tried.len() + names.len() + 1;
    first_free(first, taken_budget, RUN_ID_RETRIES + 1, |id| {
        if secrets.occurs_in(id.as_str()) {
            Step::Secret
        } else if tried.contains(id) || names_hold(&names, id.as_str()) {
            Step::Taken
        } else {
            Step::Free
        }
    })
}

/// What one step of the search for a failure id found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// Usable: none of the ids known to be taken, and free of a secret.
    Free,
    /// It carries a declared secret.
    Secret,
    /// A candidate, or held by a name listed.
    Taken,
}

/// From `id`, its successors until `judge` finds one [`Step::Free`], which is returned at once:
/// one judgement per step. `None` on the `secret`-th id judged [`Step::Secret`]: the allowance is
/// that many ids in all, never one more. After `taken` ids judged [`Step::Taken`] the next id is
/// returned whatever it is: the caller's count makes that unreachable, and it is never `None`,
/// which is for a secret alone.
fn first_free(
    mut id: RunId,
    taken: usize,
    secret: usize,
    mut judge: impl FnMut(&RunId) -> Step,
) -> Option<RunId> {
    let (mut taken_left, mut secret_left) = (taken, secret);
    loop {
        match judge(&id) {
            Step::Free => return Some(id),
            Step::Secret => {
                secret_left = secret_left.saturating_sub(1);
                if secret_left == 0 {
                    return None;
                }
            }
            Step::Taken => {
                if taken_left == 0 {
                    return Some(id.successor());
                }
                taken_left -= 1;
            }
        }
        id = id.successor();
    }
}

/// Writes the one `startup.failed` line to stderr: `seq` 0, the run's identity, `tool` and `v`, the
/// §6 fields. The run's secrets are replaced in what it says; the tool's name and version are
/// printed as they are (spec §5.3).
fn say<C: Clock, S: Streams>(
    writer: &mut LineWriter,
    clock: &mut C,
    streams: &mut S,
    config: &StartConfig<'_>,
    failure: StartupFailure,
    output: &mut super::OutputMode,
) -> Result<StartFailed, Refusal> {
    let message = StartupFailed {
        event: String::from("startup.failed"),
        t: 0,
        seq: 0,
        run: String::new(),
        tool: String::from(config.tool),
        v: String::from(config.version),
        code: String::from(failure.code.as_str()),
        problem: failure.problem.clone(),
        remedy: Some(failure.remedy.clone()),
        remedy_target: None,
        schema: SchemaRef {
            id: String::from(StartupFailed::SCHEMA_ID),
            version: String::from(StartupFailed::SCHEMA_VERSION),
        },
        producer: crate::write::placeholder_producer(),
        extra: serde_json::Map::new(),
    };
    // The spec's example order: the envelope, `tool`, `v`, then the §6 fields, then the stamp.
    let record =
        Record::from_message(&message)?.ordered(&["tool", "v", "code", "problem", "remedy"]);
    let line = writer.line(clock, &record, &Scrub::Writer { verbatim: &[] })?;
    let stderr_failure = output
        .write(streams, StreamName::Stderr, &line, writer.secrets())
        .err();
    Ok(StartFailed {
        status: STARTUP_FAILED_STATUS,
        failure,
        line: Some(line),
        stderr_failure,
        refusal: None,
        receipt_left: Vec::new(),
    })
}

impl Reserved {
    /// Releases a reservation whose host cancelled before bootstrap.
    pub(crate) fn discard<F: Filesystem>(mut self, fs: &mut F) -> Vec<String> {
        let left = given_back(fs, &self.place);
        self.history.close(fs);
        left
    }

    /// Where the receipt is: it exists, empty.
    pub fn place(&self) -> &Place {
        &self.place
    }

    /// The run's writer, before any line is written.
    pub fn writer(&self) -> &LineWriter {
        &self.writer
    }

    /// The path of the run's segment of the shared history stream (spec §8), when it has one:
    /// what the bootstrap line names in `paths.history`.
    pub fn history_path(&self) -> Option<&str> {
        self.history.path()
    }

    /// Writes the bootstrap line to stdout: `seq` 0, naming the absolute path of the receipt that
    /// exists (spec §3.1). It is not mirrored into the receipt, whose first line is the head.
    ///
    /// # Errors
    ///
    /// [`StartError::Refused`] when the clock's reading is no longer one a line can hold. The
    /// receipt that was reserved is then removed, and when it cannot be, its path is in
    /// `receipt_left`. A stdout that refuses the line is not an error here: it is held in
    /// [`Started::stdout_failure`].
    pub fn bootstrap<F: Filesystem, C: Clock, S: Streams>(
        self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        config: &StartConfig<'_>,
    ) -> Result<Started, StartError> {
        self.bootstrap_triggered_by(fs, clock, streams, config, None)
    }

    /// Writes the bootstrap line to stdout with an optional `triggered_by` link (RFC 0001 C7,
    /// ruling A1, OG-55).
    ///
    /// # Errors
    ///
    /// [`StartError::Failed`] with [`StartupCode::SecretInIdentity`] when `triggered_by.run`
    /// carries a declared secret (the receipt is removed and nothing is printed on stdout);
    /// [`StartError::Refused`] when `triggered_by` is malformed or the clock's reading is outside
    /// `0..=2^53 - 1`.
    pub fn bootstrap_triggered_by<F: Filesystem, C: Clock, S: Streams>(
        mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        config: &StartConfig<'_>,
        triggered_by: Option<&RecordId>,
    ) -> Result<Started, StartError> {
        let normalized_trigger = match check_bootstrap_trigger(triggered_by, self.writer.secrets())
        {
            Ok(link) => link,
            Err(Ok(failure)) => {
                let receipt_left = given_back(fs, &self.place);
                self.history.close(fs);
                return Err(start_error(
                    &mut self.writer,
                    clock,
                    streams,
                    config,
                    failure,
                    &mut self.output,
                    receipt_left,
                ));
            }
            Err(Err(refusal)) => {
                let receipt_left = given_back(fs, &self.place);
                self.history.close(fs);
                return Err(StartError::Refused {
                    refusal,
                    receipt_left,
                });
            }
        };
        let message = RunBootstrap {
            event: String::from("run"),
            t: 0,
            seq: 0,
            tool: String::from(config.tool),
            v: String::from(config.version),
            inv: config.inv.map(String::from),
            inv_derivation: config
                .inv
                .map(|_| String::from(crate::write::inv::INV_DERIVATION)),
            triggered_by: normalized_trigger.clone(),
            run: String::new(),
            session: config.session.map(String::from),
            paths: ReceiptPaths {
                receipt: self.place.path.clone(),
                // `paths` is open and the protocol defines only `receipt`: `history` is the
                // writer's own, documented beside the stream (spec §8).
                extra: self
                    .history
                    .path()
                    .map_or_else(serde_json::Map::new, |path| {
                        serde_json::Map::from_iter([(
                            String::from(HISTORY_FIELD),
                            serde_json::Value::String(String::from(path)),
                        )])
                    }),
            },
            schema: SchemaRef {
                id: String::from(RunBootstrap::SCHEMA_ID),
                version: String::from(RunBootstrap::SCHEMA_VERSION),
            },
            producer: crate::write::placeholder_producer(),
            dry_run: config.dry_run.then_some(true),
            extra: serde_json::Map::new(),
        };
        // The spec's example order: the envelope, `tool`, `v`, then what the run was given.
        let built = Record::from_message(&message).map(|r| {
            r.ordered(&[
                "tool",
                "v",
                "inv",
                "inv_derivation",
                "triggered_by",
                "session",
                "paths",
                "dry_run",
            ])
        });
        let written = built.and_then(|record| {
            self.writer
                .line(clock, &record, &Scrub::Writer { verbatim: &[] })
        });
        let line = match written {
            Ok(line) => line,
            Err(refusal) => {
                let receipt_left = given_back(fs, &self.place);
                self.history.close(fs);
                return Err(StartError::Refused {
                    refusal,
                    receipt_left,
                });
            }
        };
        let stdout_failure = self
            .output
            .write(streams, StreamName::Stdout, &line, self.writer.secrets())
            .err();
        Ok(Started {
            bootstrap_delivered: self.output.is_protocol() && stdout_failure.is_none(),
            output: self.output,
            writer: self.writer,
            place: self.place,
            bootstrap: line,
            stdout_failure,
            warned: false,
            history: self.history,
            triggered_by: normalized_trigger,
        })
    }

    /// Gives the run up before its bootstrap line: removes the receipt that was reserved and
    /// writes the one `startup.failed` line to stderr. A tool whose arguments cannot be interpreted
    /// does this (`startup.arguments_invalid`, spec §3.2: a usage error found before the bootstrap
    /// line is a startup failure and not a command error).
    pub fn abandon<F: Filesystem, C: Clock, S: Streams>(
        mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        config: &StartConfig<'_>,
        failure: StartupFailure,
    ) -> StartFailed {
        let receipt_left = given_back(fs, &self.place);
        self.history.close(fs);
        match say(
            &mut self.writer,
            clock,
            streams,
            config,
            failure.clone(),
            &mut self.output,
        ) {
            Ok(mut failed) => {
                failed.receipt_left = receipt_left;
                failed
            }
            // The clock gave a time no line can hold: nothing was written, and the result says why.
            Err(refusal) => StartFailed {
                status: STARTUP_FAILED_STATUS,
                failure,
                line: None,
                stderr_failure: None,
                refusal: Some(refusal),
                receipt_left,
            },
        }
    }
}

fn check_bootstrap_trigger(
    triggered_by: Option<&RecordId>,
    secrets: &SecretSet,
) -> Result<Option<RecordId>, Result<StartupFailure, Refusal>> {
    let Some(link) = triggered_by else {
        return Ok(None);
    };
    match crate::write::triggered_by::validate_triggered_by(link, secrets) {
        Ok(()) => Ok(Some(crate::write::triggered_by::normalize_record_id(link))),
        Err(Refusal::TriggeredByCarriesSecret) => Err(Ok(StartupFailure {
            code: StartupCode::SecretInIdentity,
            problem: String::from(
                "the triggered_by run id contains a declared secret value and cannot be printed",
            ),
            remedy: String::from("supply a triggered_by run id that does not contain the secret"),
        })),
        Err(refusal) => Err(Err(refusal)),
    }
}

/// Removes the receipt file this run reserved, through the held directory when there is one, and
/// says whether it may still be there. It fails closed: the receipt counts as gone only when its
/// absence is established (the remove succeeded, or the remove or a later look said `NotFound`);
/// any other outcome, a look that fails some other way included, counts it as left. It does not let
/// go of the directory.
pub(crate) fn remove_receipt_file<F: Filesystem>(fs: &mut F, place: &Place) -> bool {
    let path = place.path.as_str();
    match place.handle {
        // Relative to the directory held since placement: the name is not looked up again.
        Some(dir) => {
            let name = path.rsplit('/').next().unwrap_or(path);
            fs.remove_in(dir, name)
                .is_err_and(|e| e.kind() != FsErrorKind::NotFound)
        }
        None => match fs.remove_file(path) {
            Ok(()) => false,
            Err(e) if e.kind() == FsErrorKind::NotFound => false,
            Err(_) => !fs
                .metadata(path)
                .is_err_and(|e| e.kind() == FsErrorKind::NotFound),
        },
    }
}

/// What may remain of a start that is given up before its bootstrap line: what placement could not
/// show gone in earlier attempts ([`Place::left_behind`]), and the reserved receipt when its
/// removal is uncertain.
fn given_back<F: Filesystem>(fs: &mut F, place: &Place) -> Vec<String> {
    let mut left = place.left_behind.clone();
    left.append(&mut remove_receipt(fs, place));
    left
}

/// Removes the receipt this run reserved; the path comes back when it could not be removed (and is
/// still there), so the caller is told rather than left to assume "no receipt".
pub(crate) fn remove_receipt<F: Filesystem>(fs: &mut F, place: &Place) -> Vec<String> {
    let left = remove_receipt_file(fs, place);
    // The run is over: the directory held since placement is let go.
    if let Some(dir) = place.handle {
        fs.close_dir(dir);
    }
    left.then(|| place.path.clone()).into_iter().collect()
}

/// What writing the `receipt.relocated` warning came to. Each sink is reported on its own: a
/// receipt that refuses the line is status 4 (§5.4) whether or not stderr took it.
#[derive(Debug, Default)]
pub struct RelocationWritten {
    /// The warning line, when it was built: `None` when the receipt is in the repository, the
    /// warning was written before, or the line could not be built.
    pub line: Option<Line>,
    /// The clock's reading was not one a line can hold: no line, no `seq` taken.
    pub refusal: Option<Refusal>,
    /// The receipt did not take the line.
    pub receipt_failure: Option<FsError>,
    /// Stderr did not take the line.
    pub stderr_failure: Option<StreamError>,
}

impl Started {
    /// The structured bootstrap line when stdout took its bytes. Human output suppresses this
    /// evidence even when the renderer successfully produced prose on stdout.
    pub fn delivered_bootstrap(&self) -> Option<&Line> {
        self.bootstrap_delivered.then_some(&self.bootstrap)
    }

    /// The `triggered_by` link written on the bootstrap line, when present.
    pub fn triggered_by(&self) -> Option<&RecordId> {
        self.triggered_by.as_ref()
    }

    /// The path of the run's segment of the shared history stream (spec §8), when it has one:
    /// what the bootstrap line names in `paths.history`.
    pub fn history_path(&self) -> Option<&str> {
        self.history.path()
    }

    /// Why the run has no stream although one was asked for: the `history.unavailable` warning
    /// [`Run::write_head`](crate::write::Run::write_head) writes after the head.
    pub fn history_unavailable(&self) -> Option<&HistoryUnavailable> {
        self.history.unavailable()
    }

    /// The bookkeeping the run's stream needs declared beside the receipt's, in the head's
    /// effects (spec §4.3): `create`, `append` and `delete` beneath the stream's directory, since
    /// a run that crosses midnight UTC appends to the next day's segment. Empty when the run has no stream. Retention by day deletes nothing unless the
    /// head declares the `delete`.
    pub fn history_bookkeeping(&self) -> Vec<Bookkeeping> {
        self.history.bookkeeping()
    }

    /// Appends `bytes` to the receipt and, once the receipt has taken them whole, to the shared
    /// history stream. A failure of the stream is held for the run to report; it is never the
    /// receipt's.
    ///
    /// # Errors
    ///
    /// The receipt's append failed: nothing was appended to the stream.
    pub(crate) fn append_receipt<F: Filesystem>(
        &mut self,
        fs: &mut F,
        line: &crate::write::Line,
    ) -> Result<(), FsError> {
        let bytes = line.to_bytes();
        self.place.append(fs, &bytes)?;
        self.history.mirror(
            fs,
            (line.t(), &bytes),
            self.writer.secrets(),
            line.projection_context,
        );
        Ok(())
    }

    /// Writes the `receipt.relocated` warning when the receipt went to the state directory: the
    /// next line of the run, to the receipt and to stderr as one event with one `seq` and `t`
    /// (§1.3). Call it after the receipt head, where the TypeScript writer wrote its own: the
    /// head is the receipt's first line (§5), so this is `seq` 2 when the head took 1. It is
    /// written once, and does nothing when the receipt is in the repository.
    pub fn write_relocation<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
    ) -> RelocationWritten {
        self.write_relocation_to(fs, clock, streams, true)
    }

    /// As [`Started::write_relocation`], but with `to_receipt` false the receipt is not appended
    /// to: a receipt whose head could not be written must not start with the warning (the head is
    /// its first line, §5). The warning still takes its `seq` and goes to stderr.
    pub fn write_relocation_to<F: Filesystem, C: Clock, S: Streams>(
        &mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        to_receipt: bool,
    ) -> RelocationWritten {
        let mut written = RelocationWritten::default();
        let Some(why) = self.place.relocated.as_ref().filter(|_| !self.warned) else {
            return written;
        };
        let built = why.to_record().and_then(|record| {
            self.writer
                .line(clock, &record, &Scrub::Writer { verbatim: &[] })
        });
        let line = match built {
            Ok(line) => line,
            Err(refusal) => {
                written.refusal = Some(refusal);
                return written;
            }
        };
        self.warned = true;
        written.receipt_failure = if to_receipt {
            self.append_receipt(fs, &line).err()
        } else {
            None
        };
        written.stderr_failure = self
            .output
            .write(streams, StreamName::Stderr, &line, self.writer.secrets())
            .err();
        written.line = Some(line);
        written
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::String;

    use super::{RunId, Step, first_free};

    #[test]
    fn the_search_for_a_failure_id_stops_at_the_first_free_one() {
        // Codex round 3, finding 3: once an id is usable the search returns it, whatever the
        // listings came to; it never goes on judging the rest of its budget.
        let start = RunId::parse("01M8TBWYSD9999999999999999");
        assert!(start.is_some(), "the fixture is a run id");
        let Some(start) = start else {
            return;
        };
        let mut judged = 0_usize;
        let found = first_free(start, 1_000, 1_000, |_| {
            judged += 1;
            if judged < 3 { Step::Taken } else { Step::Free }
        });
        assert_eq!(judged, 3, "one judgement per step, up to the first free id");
        assert_eq!(
            found.map(|id| String::from(id.as_str())),
            Some(String::from("01M8TBWYSD999999999999999B"))
        );
    }

    #[test]
    fn secret_steps_have_their_own_allowance() {
        let start = RunId::parse("01M8TBWYSD9999999999999999");
        assert!(start.is_some(), "the fixture is a run id");
        let Some(start) = start else {
            return;
        };
        let mut judged = 0_usize;
        // One taken step allowed: four secrets then a free id are still found when five are
        // allowed.
        let found = first_free(start, 1, 5, |_| {
            judged += 1;
            if judged <= 4 {
                Step::Secret
            } else {
                Step::Free
            }
        });
        assert!(found.is_some());
    }

    #[test]
    fn a_step_that_would_wrap_to_the_placeholder_steps_past_it() {
        // A parsed id of time 0 whose random part is all `Z` wraps to twenty-six zeros, the
        // placeholder, which no step may be.
        let start = RunId::parse("0000000000ZZZZZZZZZZZZZZZZ");
        assert!(start.is_some(), "the fixture is a run id");
        let Some(start) = start else {
            return;
        };
        let mut seen = alloc::vec::Vec::new();
        let found = first_free(start, 10, 10, |id| {
            seen.push(String::from(id.as_str()));
            if seen.len() < 2 {
                Step::Taken
            } else {
                Step::Free
            }
        });
        assert_eq!(
            found.map(|id| String::from(id.as_str())),
            Some(String::from("00000000000000000000000001"))
        );
        assert!(
            !seen
                .iter()
                .any(|id| id == super::super::line::PLACEHOLDER_RUN_ID)
        );
    }

    #[test]
    fn the_search_stops_on_the_last_allowed_secret() {
        // Codex round 4, finding 4: an allowance of seventeen admits seventeen ids that carry a
        // secret, never an eighteenth candidate.
        let start = RunId::parse("01M8TBWYSD9999999999999999");
        assert!(start.is_some(), "the fixture is a run id");
        let Some(start) = start else {
            return;
        };
        let mut judged = 0_usize;
        let found = first_free(start, 1, 17, |_| {
            judged += 1;
            if judged <= 17 {
                Step::Secret
            } else {
                Step::Free
            }
        });
        assert!(found.is_none(), "the eighteenth was judged");
        assert_eq!(judged, 17);
    }
}
