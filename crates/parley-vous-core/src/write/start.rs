//! This module owns starting a run: choosing the run id, creating the receipt, announcing it in
//! the bootstrap line, and, when the run cannot start, saying so in one line (spec §3.1, §3.2).
//!
//! A run starts in two steps so that what a tool supplies before the bootstrap line (its resolved
//! arguments, its declared sources) can still fail it:
//!
//! 1. [`reserve_run`] chooses a run id that carries no declared secret, refuses a session that
//!    carries one, and creates the receipt, empty and exclusively ([`place_receipt`]). It takes
//!    nothing from the clock before it has checked the reading is usable, and creates nothing for a
//!    run that cannot print. Once the receipt is placed it resolves the shared history stream
//!    (spec §8): the directory is held open for the run, or the run has none and says why after
//!    its head ([`Started::history_unavailable`]). No stream is a reason for a run not to start.
//! 2. [`Reserved::bootstrap`] writes the bootstrap line to stdout, which is `seq` 0 and names the
//!    absolute path of the receipt that exists; or [`Reserved::abandon`] removes the receipt and
//!    writes the one `startup.failed` line to stderr.
//!
//! A failure that reaches no bootstrap line is [`StartFailed`]: one line on stderr, status
//! [`STARTUP_FAILED_STATUS`], no receipt, nothing on stdout. A write that fails is reported
//! beside it, never swallowed.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use crate::messages::{ReceiptPaths, RunBootstrap, SchemaRef, StartupFailed};
use crate::port::{
    Clock, Environment, Filesystem, FsError, FsErrorKind, Randomness, StreamError, StreamName,
    Streams,
};
use crate::write::discovery::Bookkeeping;
use crate::write::history::{FIELD as HISTORY_FIELD, History, HistoryUnavailable};
use crate::write::line::{Line, LineWriter, RunId, line_time};
use crate::write::place::{Place, StartupCode, StartupFailure, place_receipt};
use crate::write::record::Record;
use crate::write::refusal::Refusal;
use crate::write::scrub::Scrub;
use crate::write::secrets::SecretSet;

/// The exit status of a run that could not start (spec §3.4).
pub const STARTUP_FAILED_STATUS: u8 = 3;

/// How many times a run id that carries a declared secret is replaced before the run is given up as
/// unable to avoid one: seventeen ids in all, as the TypeScript and Python writers try.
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
    /// The path of a reserved receipt that could not be removed, when the run was abandoned after
    /// reserving one: the caller is told, since "no receipt" is then not true.
    pub receipt_left: Option<String>,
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
        /// The path of an empty receipt that was reserved and could not be removed; `None` when
        /// none was reserved or it is gone.
        receipt_left: Option<String>,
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
}

/// Starts a run: see the module's description of the two steps.
///
/// # Errors
///
/// [`StartError::Failed`] after writing one `startup.failed` line to stderr when no run id free of
/// a declared secret can be chosen (`startup.secret_in_path`), the session carries a secret
/// (`startup.secret_in_identity`), or no receipt location is usable (`startup.receipt_unwritable`,
/// or `startup.secret_in_path` when every path would carry a secret); [`StartError::Refused`]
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
    mut output: super::OutputMode,
) -> Result<Reserved, StartError> {
    // Nothing is created, and no id is spent, for a clock no line can carry.
    line_time(clock.wall()).map_err(|refusal| StartError::Refused {
        refusal,
        receipt_left: None,
    })?;
    let mut run = RunId::generate(clock, randomness);
    for _ in 0..RUN_ID_RETRIES {
        if !config.secrets.occurs_in(run.as_str()) {
            break;
        }
        run = RunId::generate(clock, randomness);
    }
    let mut writer = LineWriter::new(run, config.secrets.clone());
    let failure = if config.secrets.occurs_in(writer.run().as_str()) {
        // The line must not name a candidate, which carries a secret: it names the placeholder.
        writer = LineWriter::new(RunId::placeholder(), config.secrets.clone());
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
        match place_receipt(fs, env, writer.run().as_str(), &config.secrets) {
            Ok(place) => {
                // Opt-in and unable to fail the run: resolved only once the run has a receipt.
                let history = History::open(fs, env, clock, &config.secrets);
                return Ok(Reserved {
                    output,
                    writer,
                    place,
                    history,
                });
            }
            Err(failure) => failure,
        }
    };
    match say(&mut writer, clock, streams, config, failure, &mut output) {
        Ok(failed) => Err(StartError::Failed(Box::new(failed))),
        Err(refusal) => Err(StartError::Refused {
            refusal,
            receipt_left: None,
        }),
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
        receipt_left: None,
    })
}

impl Reserved {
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
        mut self,
        fs: &mut F,
        clock: &mut C,
        streams: &mut S,
        config: &StartConfig<'_>,
    ) -> Result<Started, StartError> {
        let message = RunBootstrap {
            event: String::from("run"),
            t: 0,
            seq: 0,
            tool: String::from(config.tool),
            v: String::from(config.version),
            inv: config.inv.map(String::from),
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
            dry_run: config.dry_run.then_some(true),
            extra: serde_json::Map::new(),
        };
        // The spec's example order: the envelope, `tool`, `v`, then what the run was given.
        let built = Record::from_message(&message)
            .map(|r| r.ordered(&["tool", "v", "inv", "session", "paths", "dry_run"]));
        let written = built.and_then(|record| {
            self.writer
                .line(clock, &record, &Scrub::Writer { verbatim: &[] })
        });
        let line = match written {
            Ok(line) => line,
            Err(refusal) => {
                let receipt_left = remove_receipt(fs, &self.place);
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
        let receipt_left = remove_receipt(fs, &self.place);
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

/// Removes the receipt this run reserved; the path comes back when it could not be removed (and is
/// still there), so the caller is told rather than left to assume "no receipt".
pub(crate) fn remove_receipt<F: Filesystem>(fs: &mut F, place: &Place) -> Option<String> {
    let left = remove_receipt_file(fs, place);
    // The run is over: the directory held since placement is let go.
    if let Some(dir) = place.handle {
        fs.close_dir(dir);
    }
    left.then(|| place.path.clone())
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
    /// effects (spec §4.3): `create` and `delete` of the stream's directory and `append` to the
    /// segment. Empty when the run has no stream. Retention by day deletes nothing unless the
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
        self.history
            .mirror(fs, &bytes, self.writer.secrets(), line.projection_context);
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
