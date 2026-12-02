//! This module owns starting a run: choosing the run id, creating the receipt, announcing it in
//! the bootstrap line, and, when the run cannot start, saying so in one line (spec §3.1, §3.2).
//!
//! A run starts in two steps so that what a tool supplies before the bootstrap line (its resolved
//! arguments, its declared sources) can still fail it:
//!
//! 1. [`reserve_run`] chooses a run id that carries no declared secret, refuses a session that
//!    carries one, and creates the receipt, empty and exclusively ([`place_receipt`]). It takes
//!    nothing from the clock before it has checked the reading is usable, and creates nothing for a
//!    run that cannot print.
//! 2. [`Reserved::bootstrap`] writes the bootstrap line to stdout, which is `seq` 0 and names the
//!    absolute path of the receipt that exists; or [`Reserved::abandon`] removes the receipt and
//!    writes the one `startup.failed` line to stderr.
//!
//! A failure that reaches no bootstrap line is [`StartFailed`]: one line on stderr, status
//! [`STARTUP_FAILED_STATUS`], no receipt, nothing on stdout. A write that fails is reported
//! beside it, never swallowed.

use alloc::boxed::Box;
use alloc::string::String;

use crate::messages::{ReceiptPaths, RunBootstrap, SchemaRef, StartupFailed};
use crate::port::{Clock, Environment, Filesystem, Randomness, StreamError, StreamName, Streams};
use crate::write::line::{Line, LineWriter, RunId, line_time};
use crate::write::place::{Place, StartupCode, StartupFailure, place_receipt};
use crate::write::record::Record;
use crate::write::refusal::Refusal;
use crate::write::scrub::Scrub;
use crate::write::secrets::SecretSet;

/// The exit status of a run that could not start (spec §3.4).
pub const STARTUP_FAILED_STATUS: u8 = 3;

/// How many run ids are tried before the run is given up as unable to avoid a declared secret.
const RUN_ID_TRIES: usize = 16;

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
}

/// Why a run did not start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartError {
    /// The run could not start, and said so (spec §3.2).
    Failed(Box<StartFailed>),
    /// The line could not be written at all, because the clock's reading is not a time a line can
    /// hold. No startup line is possible, since it too carries `t`: the run ends as a failed port
    /// (status 4, spec §5.4) and the caller names it on whatever channel it still has.
    Refused(Refusal),
}

/// A run with a run id and a receipt that exists, empty, and no line written yet.
#[derive(Debug)]
pub struct Reserved {
    writer: LineWriter,
    place: Place,
}

/// A run that has announced its receipt.
#[derive(Debug)]
pub struct Started {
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
    // Nothing is created, and no id is spent, for a clock no line can carry.
    line_time(clock.wall()).map_err(StartError::Refused)?;
    let mut run = RunId::generate(clock, randomness);
    for _ in 1..RUN_ID_TRIES {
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
    } else {
        match place_receipt(fs, env, writer.run().as_str(), &config.secrets) {
            Ok(place) => return Ok(Reserved { writer, place }),
            Err(failure) => failure,
        }
    };
    match say(&mut writer, clock, streams, config, failure) {
        Ok(failed) => Err(StartError::Failed(Box::new(failed))),
        Err(refusal) => Err(StartError::Refused(refusal)),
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
    let line = writer.line(
        clock,
        &Record::from_message(&message)?,
        &Scrub::Writer { verbatim: &[] },
    )?;
    let stderr_failure = streams.write(StreamName::Stderr, &line.to_bytes()).err();
    Ok(StartFailed {
        status: STARTUP_FAILED_STATUS,
        failure,
        line: Some(line),
        stderr_failure,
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

    /// Writes the bootstrap line to stdout: `seq` 0, naming the absolute path of the receipt that
    /// exists (spec §3.1). It is not mirrored into the receipt, whose first line is the head.
    ///
    /// # Errors
    ///
    /// [`StartError::Refused`] when the clock's reading is no longer one a line can hold; the
    /// receipt is then left, empty, for the caller to remove. A stdout that refuses the line is not
    /// an error here: it is held in [`Started::stdout_failure`].
    pub fn bootstrap<C: Clock, S: Streams>(
        mut self,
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
                extra: serde_json::Map::new(),
            },
            schema: SchemaRef {
                id: String::from(RunBootstrap::SCHEMA_ID),
                version: String::from(RunBootstrap::SCHEMA_VERSION),
            },
            dry_run: config.dry_run.then_some(true),
            extra: serde_json::Map::new(),
        };
        let record = Record::from_message(&message).map_err(StartError::Refused)?;
        let line = self
            .writer
            .line(clock, &record, &Scrub::Writer { verbatim: &[] })
            .map_err(StartError::Refused)?;
        let stdout_failure = streams.write(StreamName::Stdout, &line.to_bytes()).err();
        Ok(Started {
            writer: self.writer,
            place: self.place,
            bootstrap: line,
            stdout_failure,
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
        // Best effort: a receipt that cannot be removed is empty, and the run id names it.
        let _ = fs.remove_file(&self.place.path);
        say(&mut self.writer, clock, streams, config, failure.clone()).unwrap_or(StartFailed {
            status: STARTUP_FAILED_STATUS,
            failure,
            line: None,
            stderr_failure: None,
        })
    }
}
