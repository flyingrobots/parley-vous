//! This module owns what a run says about its shared history stream (spec §8): why it has none
//! although one was asked for (`history.unavailable`), and that an append failed
//! (`history.write_failed`). Both are warnings: neither changes the exit status.

use alloc::boxed::Box;
use alloc::string::String;
#[cfg(test)]
use alloc::vec::Vec;

use crate::port::FsErrorKind;
use crate::write::history::project::WithheldLine;
use crate::write::record::{Record, warning, warning_with_remedy};
use crate::write::refusal::Refusal;

/// Why a run has no stream although one was asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum NoStream {
    /// The segment's path, or the field name `history` that would print it, carries a declared
    /// secret value (spec §5.3).
    SecretInPath,
    /// [`HISTORY_ENV`](super::HISTORY_ENV) is not an absolute path.
    NotAbsolute,
    /// [`HISTORY_ENV`](super::HISTORY_ENV), `XDG_STATE_HOME` or the home directory could not be read as a path.
    Unreadable,
    /// The state directory's stream could not be looked at: whether it exists is not known.
    StateUnknown,
    /// The clock's reading falls on a day outside the supported calendar, which ends at
    /// 9999-12-31 (spec §8; the owner's ruling on flyingrobots/parley-vous#369): no segment is
    /// named for it, and none is fabricated.
    DayUnnamed,
    /// The host cannot hold a directory open, so an append would be by path, and a link at the
    /// segment's name would redirect it.
    NoHeldDirectory,
    /// The directory [`HISTORY_ENV`](super::HISTORY_ENV) names could not be created.
    CannotCreate,
    /// The directory could not be held open: it fails the secure-path rule, or the host refused.
    CannotOpen,
    /// The head declares no `append` bookkeeping, or no `create` bookkeeping, whose scope covers
    /// the segment, the run's first or a later day's (spec §4.3): the stream is a write the run
    /// did not declare, so nothing is appended to it or created in it.
    Undeclared,
    /// A history transform is configured and the opening line that names it on the stream
    /// (`parley-vous.history.transform`) could not be written, for a reason other than the clock:
    /// its event would carry a declared secret. A projected copy never goes out unannounced, and
    /// the whole copy never goes out in its place.
    Unannounced,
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
    pub(crate) fn new(cause: NoStream) -> Self {
        let (why, fix) = texts(cause);
        Self {
            cause,
            problem: alloc::format!("{why}, so no stream was used; the receipt is unaffected"),
            remedy: String::from(fix),
        }
    }

    /// The warning of a stream that ended mid-run, for `cause`: a line could not be placed, and
    /// none after it is on the stream.
    pub(crate) fn ended(cause: NoStream) -> Self {
        let (why, fix) = texts(cause);
        Self {
            cause,
            problem: alloc::format!(
                "{why}, so the stream ends here and the rest of this run is not in it; the receipt is unaffected"
            ),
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

/// What was found, and the lever to pull, for `cause`.
fn texts(cause: NoStream) -> (&'static str, &'static str) {
    match cause {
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
            "the clock reads a day after 9999-12-31, where the shared history stream's calendar ends, so no segment is named for it",
            "check the clock; the stream names segments for UTC days up to 9999-12-31 only (spec §8)",
        ),
        NoStream::NoHeldDirectory => (
            "this host cannot hold the shared history stream's directory open, so a link at a segment's name could redirect its lines",
            "run on a host that holds directories open, or set PARLEY_VOUS_HISTORY=off",
        ),
        NoStream::CannotCreate => (
            "the shared history stream's directory could not be created",
            "make the directory's parent writable, point PARLEY_VOUS_HISTORY somewhere writable, or set PARLEY_VOUS_HISTORY=off",
        ),
        NoStream::Undeclared => (
            "the receipt head does not declare both append and create bookkeeping whose scopes cover the shared history stream's segment for the day a line falls on, and a write is a declared effect (§4.3)",
            "declare the stream's bookkeeping in the head's effects, or set PARLEY_VOUS_HISTORY=off",
        ),
        NoStream::Unannounced => (
            "a history transform is configured and the line that would name it on the shared history stream could not be written",
            "do not pass a value of the event name history.transform as a declared secret, remove the transform, or set PARLEY_VOUS_HISTORY=off",
        ),
        NoStream::CannotOpen => (
            "the shared history stream's directory could not be held open: it is missing, not a directory, or writable by someone other than this user",
            "make the directory this user's alone to write, point PARLEY_VOUS_HISTORY somewhere that is, or set PARLEY_VOUS_HISTORY=off",
        ),
    }
}

/// A warning about the shared history stream, waiting for the run to write it.
#[derive(Debug, Clone)]
pub(crate) enum HistoryWarning {
    /// The run has no stream although one was asked for (`history.unavailable`).
    Unavailable(Box<HistoryUnavailable>),
    /// An append failed, and the stream ended for the run (`history.write_failed`).
    WriteFailed(FsErrorKind),
    /// The transform withheld a line from the stream (`history.transform_*`,
    /// `history.number_unrepresentable`).
    Withheld(Box<WithheldLine>),
}

impl HistoryWarning {
    /// The warning as a record.
    pub(crate) fn to_record(&self) -> Result<Record, Refusal> {
        match self {
            Self::Unavailable(why) => why.to_record(),
            Self::WriteFailed(kind) => write_failed_record(*kind),
            Self::Withheld(line) => {
                warning_with_remedy(line.code(), &line.problem(), line.remedy())
            }
        }
    }
}

/// The `history.write_failed` warning for an append that failed with `kind`. It names the kind,
/// never the host's message, which may name a path.
fn write_failed_record(kind: FsErrorKind) -> Result<Record, Refusal> {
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

#[cfg(test)]
mod tests {
    use super::*;

    use crate::memory::{MemoryClock, MemoryRandomness};
    use crate::port::{MonotonicNanos, UnixMillis};
    use crate::write::{LineWriter, RunId, Scrub, SecretSet, check_line};

    #[test]
    fn every_warning_is_a_valid_line_with_its_code() {
        let mut clock =
            MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0));
        let run = RunId::generate(&mut clock, &mut MemoryRandomness::from_seed(1));
        let mut writer = LineWriter::new(run, SecretSet::none());
        // `seq` 0 is the bootstrap line's: a warning takes a later one.
        let first =
            Record::parse(r#"{"event":"run","_schema":{"id":"x.start","version":"1.0.0"}}"#)
                .expect("a record");
        writer
            .line(&mut clock, &first, &Scrub::Writer { verbatim: &[] })
            .expect("the first line");
        let mut records: Vec<(Record, &str)> = Vec::new();
        for cause in [
            NoStream::SecretInPath,
            NoStream::NotAbsolute,
            NoStream::Unreadable,
            NoStream::StateUnknown,
            NoStream::DayUnnamed,
            NoStream::NoHeldDirectory,
            NoStream::CannotCreate,
            NoStream::CannotOpen,
            NoStream::Undeclared,
            NoStream::Unannounced,
        ] {
            let record = HistoryUnavailable::new(cause).to_record();
            records.push((record.expect("a record"), "history.unavailable"));
        }
        for kind in [FsErrorKind::Other, FsErrorKind::ShortWrite { written: 3 }] {
            let record = HistoryWarning::WriteFailed(kind).to_record();
            records.push((record.expect("a record"), "history.write_failed"));
        }
        for (record, code) in records {
            let line = writer
                .line(&mut clock, &record, &Scrub::Writer { verbatim: &[] })
                .expect("a line");
            assert_eq!(check_line(line.text()), Ok(()), "{}", line.text());
            let parsed: serde_json::Value = serde_json::from_str(line.text()).expect("json");
            assert_eq!(
                (parsed["event"].as_str(), parsed["code"].as_str()),
                (Some("warning"), Some(code))
            );
        }
    }
}
