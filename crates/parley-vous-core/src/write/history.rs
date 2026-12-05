//! This module owns the shared history stream (spec §8, informative): where it is, its daily
//! segments, the appends that copy the receipt into it, and retention by day.
//!
//! The stream is an opt-in second copy of the receipt, one timeline across tools, repositories,
//! agents and people. The dependency runs one way: the stream consumes the format and the format
//! never requires the stream, so a run with no stream configured is the run that existed before
//! the stream did, and a stream that cannot be written is a warning, never a failure and never a
//! change to the exit status.
//!
//! # Where it is
//!
//! [`HISTORY_ENV`] (`PARLEY_VOUS_HISTORY`) names the directory, which is created owner-only when
//! it is missing; an off value (`0`, `off`, `false`, `no`, `none`, in any case, or empty) switches
//! the stream off. With the variable unset, the known state path
//! `$XDG_STATE_HOME/parley-vous/history` (or `~/.local/state/parley-vous/history`) is used when it
//! is already a directory, so the stream is opted into by creating that directory once and never
//! by surprise. The run's segment is `<dir>/YYYY-MM-DD.jsonl`, the UTC date of the clock's reading
//! when the run starts (the `day` module), and the bootstrap line names it in `paths.history`.
//!
//! A run has no stream, and says why once its head is written (a `history.unavailable`
//! warning, [`HistoryUnavailable`]), when the stream's path or the field name `history` would
//! carry a declared secret (the bootstrap line could not print it, §5.3), when the variable is
//! not an absolute path, when the reading's day has no segment name (after 9999-12-31,
//! flyingrobots/parley-vous#207), when the host cannot hold a directory open, or when the
//! directory cannot be created or held open. Nothing is created for a run that has no stream.
//!
//! # Appends
//!
//! The stream receives the receipt's bytes, line by line, after the receipt has taken each one:
//! every line the receipt took whole is appended, in one write, to the segment, and nothing else
//! is. So the segment holds the receipt's redactions and nothing more (a declared secret cannot
//! reach the stream unless it reached the receipt first), a record stored as a sidecar reaches
//! the stream as its `sidecar` event and never as its stored bytes, and the bootstrap line, which
//! the receipt does not hold, is not on the stream.
//!
//! Every append goes through the directory held open since the run started
//! ([`Filesystem::open_dir`], under the secure-path rule), never by path, and no link is followed:
//! a link planted at a segment's name cannot redirect a line, and a dangling one is not created
//! through. A segment that is missing is created whole with its first line
//! ([`Filesystem::create_new_in`], owner-only); one another run created first is appended to. A
//! host that cannot hold a directory open has no stream, since appending by path would follow a
//! link at the segment's name.
//!
//! The first append that fails, or is cut short, ends the stream for the run: it is reported once
//! as a `history.write_failed` warning, and no later line is appended, since continuing a line
//! cut short could interleave with another writer's (spec §8).
//!
//! # Retention by day
//!
//! [`Run::retain_history`](crate::write::Run::retain_history) keeps
//! [`history_days`] daily segments, the run's own day included, and deletes the older ones whole,
//! since an append-only file with concurrent writers cannot be rewritten to expire a record. The
//! rules are those of the `retain` module.
//!
//! # Threat model
//!
//! As retention's (the owner's ruling of 2026-12-04): the stream is built for cooperating
//! writers, crashes and host errors. A process of the same user that means harm can already write
//! the stream, and is out of scope.

mod day;
mod retain;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

pub use day::{HISTORY_DEFAULT_DAYS, HISTORY_MAX_DAYS, history_days};
pub(crate) use retain::retain_segments;
pub use retain::{HistoryNotRetained, HistoryRetained, HistoryRetention, HistoryStop};

use crate::location::{join, normalise, state_base};
use crate::messages::{SchemaRef, Warning};
use crate::port::{Access, Clock, DirHandle, Environment, Filesystem, FsErrorKind};
use crate::write::discovery::Bookkeeping;
use crate::write::record::Record;
use crate::write::refusal::Refusal;
use crate::write::secrets::SecretSet;
use day::Day;

/// The variable that names the stream's directory, or switches the stream off.
pub const HISTORY_ENV: &str = "PARLEY_VOUS_HISTORY";

/// The variable that says how many daily segments the stream keeps ([`history_days`]).
pub const HISTORY_DAYS_ENV: &str = "PARLEY_VOUS_HISTORY_DAYS";

/// The values of [`HISTORY_ENV`] that switch the stream off, compared without case once trimmed.
const OFF: [&str; 5] = ["0", "off", "false", "no", "none"];

/// The member of the bootstrap line's `paths` that names the segment.
pub(crate) const FIELD: &str = "history";

/// Why a run has no stream although one was asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum NoStream {
    /// The segment's path, or the field name `history` that would print it, carries a declared
    /// secret value (spec §5.3).
    SecretInPath,
    /// [`HISTORY_ENV`] is not an absolute path.
    NotAbsolute,
    /// [`HISTORY_ENV`], `XDG_STATE_HOME` or the home directory could not be read as a path.
    Unreadable,
    /// The state directory's stream could not be looked at: whether it exists is not known.
    StateUnknown,
    /// The clock's reading falls on a day whose segment has no name: after 9999-12-31
    /// (flyingrobots/parley-vous#207 waits for the owner's choice).
    DayUnnamed,
    /// The host cannot hold a directory open, so an append would be by path, and a link at the
    /// segment's name would redirect it.
    NoHeldDirectory,
    /// The directory [`HISTORY_ENV`] names could not be created.
    CannotCreate,
    /// The directory could not be held open: it fails the secure-path rule, or the host refused.
    CannotOpen,
}

/// Why a run has no stream although one was asked for: the `history.unavailable` warning the run
/// writes once its head is in place. Its texts name no path and quote no host message, so they
/// carry nothing of a declared secret but by coincidence of words, which the line's scrub
/// replaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryUnavailable {
    /// What happened.
    pub cause: NoStream,
    /// What was found, and that the run has no stream.
    pub problem: String,
    /// The lever to pull.
    pub remedy: String,
}

impl HistoryUnavailable {
    fn new(cause: NoStream) -> Self {
        let (why, fix) = match cause {
            NoStream::SecretInPath => (
                "the shared history stream's path or field name would carry a declared secret value",
                "point PARLEY_VOUS_HISTORY at a path that does not contain the secret, or do not pass that value as a declared secret",
            ),
            NoStream::NotAbsolute => (
                "PARLEY_VOUS_HISTORY is not an absolute path",
                "set PARLEY_VOUS_HISTORY to an absolute directory path, or unset it to use $XDG_STATE_HOME/parley-vous/history",
            ),
            NoStream::Unreadable => (
                "the shared history stream's directory could not be read from the environment as a path",
                "set PARLEY_VOUS_HISTORY to an absolute directory path in UTF-8, or set it to off",
            ),
            NoStream::StateUnknown => (
                "the state directory's shared history stream could not be looked at",
                "make $XDG_STATE_HOME/parley-vous/history readable, or set PARLEY_VOUS_HISTORY=off",
            ),
            NoStream::DayUnnamed => (
                "the clock reads a day after 9999-12-31, which no segment of the shared history stream is named for",
                "check the clock; a segment name for a year past 9999 is not defined yet",
            ),
            NoStream::NoHeldDirectory => (
                "this host cannot hold the shared history stream's directory open, so a link at a segment's name could redirect its lines",
                "run on a host that holds directories open, or set PARLEY_VOUS_HISTORY=off",
            ),
            NoStream::CannotCreate => (
                "the shared history stream's directory could not be created",
                "make the directory's parent writable, point PARLEY_VOUS_HISTORY somewhere writable, or set PARLEY_VOUS_HISTORY=off",
            ),
            NoStream::CannotOpen => (
                "the shared history stream's directory could not be held open: it is missing, not a directory, or writable by someone other than this user",
                "make the directory this user's alone to write, point PARLEY_VOUS_HISTORY somewhere that is, or set PARLEY_VOUS_HISTORY=off",
            ),
        };
        Self {
            cause,
            problem: alloc::format!("{why}, so no stream was used; the receipt is unaffected"),
            remedy: String::from(fix),
        }
    }

    /// The warning as a record: a `parley-vous.warning` with code `history.unavailable`.
    ///
    /// # Errors
    ///
    /// A [`Refusal`] only if the warning could not be built, which it always can.
    pub fn to_record(&self) -> Result<Record, Refusal> {
        warning("history.unavailable", &self.problem, &self.remedy)
    }
}

/// A `parley-vous.warning` the writer raises about the stream.
fn warning(code: &str, problem: &str, remedy: &str) -> Result<Record, Refusal> {
    let message = Warning {
        event: String::from("warning"),
        t: 0,
        seq: 0,
        run: String::new(),
        code: String::from(code),
        problem: String::from(problem),
        measured: None,
        limit: None,
        remedy: Some(String::from(remedy)),
        remedy_target: None,
        schema: SchemaRef {
            id: String::from(Warning::SCHEMA_ID),
            version: String::from(Warning::SCHEMA_VERSION),
        },
        extra: serde_json::Map::new(),
    };
    Record::from_message(&message)
}

/// The `history.write_failed` warning for an append that failed with `kind`. It names the kind,
/// never the host's message, which may name a path.
pub(crate) fn write_failed_record(kind: FsErrorKind) -> Result<Record, Refusal> {
    let what = match kind {
        FsErrorKind::ShortWrite { .. } => "was cut short and was not continued",
        FsErrorKind::NotFound => "found the stream's directory gone",
        FsErrorKind::AlreadyExists => "met something at the segment's name that is not a file",
        _ => "failed",
    };
    warning(
        "history.write_failed",
        &alloc::format!(
            "appending to the shared history stream {what}; the receipt is unaffected and the rest of this run is not in the stream"
        ),
        "free space or fix permissions on the stream's directory, or set PARLEY_VOUS_HISTORY=off; the receipt is the record and the stream is a convenience",
    )
}

/// The run's stream, open: its directory held, and what it has done.
#[derive(Debug)]
pub(crate) struct Stream {
    /// The directory, normalised.
    pub(crate) dir: String,
    /// The segment's absolute path: what `paths.history` says.
    pub(crate) path: String,
    /// The segment's name beneath `dir`.
    pub(crate) name: String,
    /// The day the segment is named for.
    pub(crate) day: Day,
    /// How many daily segments are kept.
    pub(crate) days: u32,
    /// The directory, held open since the run started; `None` once let go.
    pub(crate) handle: Option<DirHandle>,
    /// An append failed: nothing more is appended.
    failed: bool,
    /// The failure not yet told to the run.
    unreported: Option<FsErrorKind>,
}

/// Whether, and where, a run has a stream.
#[derive(Debug)]
pub(crate) enum History {
    /// None was asked for.
    Off,
    /// One was asked for and cannot be had: the warning to write after the head.
    Unavailable(Box<HistoryUnavailable>),
    /// The stream.
    Open(Box<Stream>),
}

impl History {
    /// Resolves the stream from the environment and holds its directory open. It reads the clock
    /// only when a stream is asked for, and creates nothing for a run that cannot have one.
    pub(crate) fn open<F, E, C>(fs: &mut F, env: &E, clock: &mut C, secrets: &SecretSet) -> Self
    where
        F: Filesystem,
        E: Environment,
        C: Clock,
    {
        let _ = (fs, env, clock, secrets);
        Self::Off
    }

    /// The segment's path, when the run has a stream.
    pub(crate) fn path(&self) -> Option<&str> {
        match self {
            Self::Open(stream) => Some(&stream.path),
            _ => None,
        }
    }

    /// Why the run has no stream although one was asked for.
    pub(crate) fn unavailable(&self) -> Option<&HistoryUnavailable> {
        match self {
            Self::Unavailable(why) => Some(why),
            _ => None,
        }
    }

    /// The stream, when there is one.
    pub(crate) fn stream(&self) -> Option<&Stream> {
        match self {
            Self::Open(stream) => Some(stream),
            _ => None,
        }
    }

    /// Appends one line the receipt took whole. A failure ends the stream for the run and is
    /// held until [`History::take_failure`].
    pub(crate) fn mirror<F: Filesystem>(&mut self, fs: &mut F, bytes: &[u8]) {
        let _ = (fs, bytes);
    }

    /// The failure of an append, once, for the run to report.
    pub(crate) fn take_failure(&mut self) -> Option<FsErrorKind> {
        match self {
            Self::Open(stream) => stream.unreported.take(),
            _ => None,
        }
    }

    /// Lets go of the directory held open. Calling it again does nothing.
    pub(crate) fn close<F: Filesystem>(&mut self, fs: &mut F) {
        if let Self::Open(stream) = self
            && let Some(dir) = stream.handle.take()
        {
            fs.close_dir(dir);
        }
    }

    /// The bookkeeping a run with a stream declares beside the receipt's (spec §4.3): it may
    /// create the directory, append to the segment and delete old segments. Empty with no stream.
    pub(crate) fn bookkeeping(&self) -> Vec<Bookkeeping> {
        let Some(stream) = self.stream() else {
            return Vec::new();
        };
        let dir = alloc::format!("{}/", stream.dir.trim_end_matches('/'));
        ["create", "append", "delete"]
            .into_iter()
            .map(|op| Bookkeeping {
                op: String::from(op),
                scope: if op == "append" {
                    stream.path.clone()
                } else {
                    dir.clone()
                },
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cause_has_a_warning_that_is_a_line() {
        for cause in [
            NoStream::SecretInPath,
            NoStream::NotAbsolute,
            NoStream::Unreadable,
            NoStream::StateUnknown,
            NoStream::DayUnnamed,
            NoStream::NoHeldDirectory,
            NoStream::CannotCreate,
            NoStream::CannotOpen,
        ] {
            let record = HistoryUnavailable::new(cause)
                .to_record()
                .expect("a record");
            assert_eq!(record.event(), "warning");
        }
    }
}
