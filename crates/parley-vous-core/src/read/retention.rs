//! This module owns a read's retention of its own receipts (flyingrobots/parley-vous#435): the
//! policy a caller configures ([`ReaderRetention`]), and the pass every recorded read and
//! drill-down makes over the receipts reads left, through the core's retention
//! ([`Run::retain`](crate::write::Run::retain)) and nothing of its own.
//!
//! The rules, beyond the core retention's own (`write::retain`, rules 1 to 15):
//!
//! 1. **Only this reader's recorded reads.** A receipt counts when its head is this reader's
//!    (`tool` is [`QueryOptions::reader`](super::QueryOptions::reader)'s name) and a recorded read
//!    ([`is_recorded_read`]): `argv` is exactly the program and the command, and `resolved.command`
//!    is that command, `read` or `open`. A tool's receipt, another reader's read and a run of the
//!    reader's program that is not a read are never counted or deleted.
//! 2. **Declared before performed.** A read whose policy may delete declares a `delete`
//!    bookkeeping effect over its receipt directory in its head (spec §4.3); one that keeps all
//!    declares none, and makes no pass.
//! 3. **After the answer, before `end`.** The pass runs once the read's answer is built and its
//!    last step written, so it never deletes beneath the read's own evaluation. A read that
//!    declines, or fails, makes no pass.
//! 4. **Never beneath a read in flight.** The consistency boundary is the core's rule 15: a pass
//!    defers while any read, of any reader, is in flight in the directory, at the decision and
//!    again just before each deletion; and a read that lists a receipt a pass then moves aside
//!    finds it under its quarantine name (`read_receipt_file_authorized`).
//! 5. **Never silently.** Every deletion is recorded by the read that made it, in a
//!    `receipt.step` whose `detail.scope` is `reads` and whose `detail.receipts` names each
//!    receipt deleted. A drill-down that finds no receipt of a run reads those steps
//!    ([`expiry`]) and says the evidence expired, and which read expired it, rather than only
//!    that it is missing.

use alloc::format;
use alloc::string::String;
use core::num::NonZeroU64;

use serde_json::{Map, Value};

use super::answer::QueryError;
use super::load::Load;
use super::recorded::Ports;
use crate::port::{Clock, Filesystem, FsErrorKind, Randomness, Streams};
use crate::write::{Retention, Run};

/// How many receipts of its own reads a reader keeps in the receipt directory a read writes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReaderRetention {
    /// Keep every read's receipt: no read deletes anything, and its head declares no deletion.
    KeepAll,
    /// Keep the newest `n` receipts of this reader's reads, the read's own included.
    KeepLast(NonZeroU64),
}

/// How many receipts of its own reads a reader keeps unless told otherwise.
pub const DEFAULT_READ_RECEIPTS_KEPT: NonZeroU64 = match NonZeroU64::new(100) {
    Some(n) => n,
    None => NonZeroU64::MIN,
};

impl Default for ReaderRetention {
    fn default() -> Self {
        Self::KeepLast(DEFAULT_READ_RECEIPTS_KEPT)
    }
}

impl ReaderRetention {
    /// The core retention policy this asks for, or `None` when it keeps everything.
    pub(crate) const fn policy(self) -> Option<Retention> {
        match self {
            Self::KeepAll => None,
            Self::KeepLast(n) => Some(Retention::reads_by_count(n)),
        }
    }
}

/// The commands a recorded read runs under: a read and a drill-down.
const READ_COMMANDS: [&str; 2] = ["read", "open"];

/// Whether `head`, the members of a protocol `receipt.head`, is a recorded read's, of any reader:
/// its `argv` is exactly its `tool` and a command, and its `resolved.command` is that command,
/// `read` or `open`, as [`query_receipts_authorized`](super::query_receipts_authorized) and
/// [`open_records_authorized`](super::open_records_authorized) record them. A tool's run, or a run of a reader's program
/// that is not a read (a discovery run, `--help`), is not.
pub(crate) fn is_recorded_read(head: &Map<String, Value>) -> bool {
    let Some(tool) = head.get("tool").and_then(Value::as_str) else {
        return false;
    };
    let Some(command) = head
        .get("resolved")
        .and_then(|resolved| resolved.get("command"))
        .and_then(Value::as_str)
        .filter(|command| READ_COMMANDS.contains(command))
    else {
        return false;
    };
    head.get("argv")
        .and_then(Value::as_array)
        .is_some_and(|argv| {
            argv.len() == 2
                && argv.first().and_then(Value::as_str) == Some(tool)
                && argv.get(1).and_then(Value::as_str) == Some(command)
        })
}

/// Applies `retention` to this reader's read receipts in the read's receipt directory, through
/// the core's retention, which records what it did as `receipt.step` lines in the read's receipt.
/// A policy that keeps everything does nothing. A deletion that fails does not fail the read: the
/// step says what remains, as it does for a tool.
///
/// When `other_dir` is supplied (the other receipt location of the working directory), active
/// reads recorded there also defer deletion.
///
/// # Errors
///
/// [`QueryError::Write`] when the run refuses retention (before its head, or after its `end`).
pub(super) fn retain_reads<F, C, S, R>(
    ports: &mut Ports<'_, F, C, S>,
    randomness: &mut R,
    run: &mut Run,
    retention: ReaderRetention,
    load: &Load,
) -> Result<(), QueryError>
where
    F: Filesystem,
    C: Clock,
    S: Streams,
    R: Randomness,
{
    let Some(policy) = retention.policy() else {
        return Ok(());
    };
    let other_dir = load
        .located
        .locations
        .iter()
        .find(|loc| loc.dir != run.started().place.dir)
        .map(|loc| loc.dir.as_str());
    let (peer, peer_error) = match other_dir {
        Some(path) => match ports.fs.open_dir(path) {
            Ok(dir) => (Some(dir), None),
            Err(e) if e.kind() == FsErrorKind::NotFound => (None, None),
            Err(e) => (None, Some(e.kind())),
        },
        None => (None, None),
    };
    let result = if let Some(kind) = peer_error {
        run.record_retention_stop(
            ports.fs,
            ports.clock,
            ports.streams,
            policy,
            crate::write::Stop {
                at: crate::write::StopAt::Scan,
                kind,
            },
        )
        .map(drop)
        .map_err(QueryError::Write)
    } else {
        run.retain_with_peer(
            ports.fs,
            ports.clock,
            ports.streams,
            randomness,
            policy,
            peer,
        )
        .map(drop)
        .map_err(QueryError::Write)
    };
    if let Some(dir) = peer {
        ports.fs.close_dir(dir);
    }
    result
}

/// What the load's records of reader retention say of a run no receipt holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Expiry {
    /// A read's retention deleted the run's receipt: `by` is that read's run.
    Expired { by: String },
    /// No record names the run, but reader retention here has deleted reads up to `through`, a
    /// later run, whose records may themselves have expired since.
    Possibly { through: String },
}

impl Expiry {
    /// The problem a drill-down states for `run` when its receipt is not found.
    pub(super) fn problem(&self, run: &str) -> String {
        match self {
            Self::Expired { by } => format!(
                "run {run} expired: no receipt holds it any longer, because reader retention deleted it, as the receipt of read {by} records; its evidence is unavailable, not missing"
            ),
            Self::Possibly { through } => format!(
                "no receipt in either location, nor any history segment read, holds run {run}, and it may have expired: reader retention here has deleted read receipts up to run {through}, and the read that deleted this one may have expired in its turn"
            ),
        }
    }

    /// The remedy a drill-down states with [`Expiry::problem`].
    pub(super) const fn remedy(&self) -> &'static str {
        match self {
            Self::Expired { .. } => {
                "make the read again to get fresh evidence, and keep more read receipts (a larger ReaderRetention::KeepLast, or KeepAll) where a lens must stay openable for longer"
            }
            Self::Possibly { .. } => {
                "check the working directory the read was made against and the history segments named; if the run was a read, make it again, and keep more read receipts (a larger ReaderRetention::KeepLast, or KeepAll) where a lens must stay openable for longer"
            }
        }
    }
}

/// What the load's reader-retention steps say of `run`, which no bundle holds: the read whose
/// step names `<run>.jsonl` among the receipts it deleted (`detail.receipts`, `detail.scope`
/// `reads`), or, failing that, the latest run any such step deleted when `run` is no later than
/// it (run ids order by time, spec §2.1), or `None`.
pub(super) fn expiry(load: &Load, run: &str) -> Option<Expiry> {
    let name = format!("{run}.jsonl");
    let mut through: Option<&str> = None;
    for bundle in &load.bundles {
        for record in &bundle.records {
            let Some(deleted) = reader_retention_deletions(&record.value) else {
                continue;
            };
            for receipt in deleted.iter().filter_map(Value::as_str) {
                if receipt == name {
                    return Some(Expiry::Expired {
                        by: record.run.clone(),
                    });
                }
                if let Some(stem) = receipt.strip_suffix(".jsonl")
                    && through.is_none_or(|latest| stem > latest)
                {
                    through = Some(stem);
                }
            }
        }
    }
    through
        .filter(|latest| run <= *latest)
        .map(|latest| Expiry::Possibly {
            through: String::from(latest),
        })
}

/// The receipts a reader-retention step records deleting: a protocol `receipt.step` whose
/// decision records actual deletions (`retention: deleted ...`, or `retention: deferred` with
/// receipts already deleted before deferring — never a dry-run `retention: would delete ...`)
/// and whose `detail.scope` is `reads`, its `detail.receipts`.
fn reader_retention_deletions(value: &Value) -> Option<&alloc::vec::Vec<Value>> {
    let line = value.as_object()?;
    if !super::identity::is_protocol_record(line, "receipt.step") {
        return None;
    }
    line.get("decision")
        .and_then(Value::as_str)
        .filter(|d| d.starts_with("retention: deleted ") || *d == "retention: deferred")?;
    let detail = line.get("detail")?;
    (detail.get("scope").and_then(Value::as_str) == Some("reads"))
        .then(|| detail.get("receipts").and_then(Value::as_array))
        .flatten()
}
