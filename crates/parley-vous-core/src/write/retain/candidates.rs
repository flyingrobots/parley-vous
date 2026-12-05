//! This module owns which files retention counts and chooses (spec §5.1): what a receipt's name
//! and head must be for it to be this tool's, how a candidate is looked at again at the
//! decision, and whether it may be deleted.

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use super::INCOMPLETE_GRACE_NANOS;
use crate::port::{ByteWindow, DirHandle, EntryKind, Filesystem, FsErrorKind, UnixNanos};
use crate::read::identity::is_protocol_record;
use crate::write::line::RunId;

/// The longest first line retention reads to learn whose a receipt is: a longer one is not a
/// head it can read, and the file is left alone.
const HEAD_READ_LIMIT: u64 = 1024 * 1024;

/// How much of a file retention reads at a time, for the head and for the last line.
const CHUNK: u32 = 8192;

/// One receipt as retention saw it: its name, and its length and modification time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Seen {
    pub(super) name: String,
    pub(super) len: u64,
    pub(super) modified: UnixNanos,
}

/// This tool's receipts in the held directory, each as first seen. The listing's order is the
/// host's and is not used.
///
/// Only a name of the shape this writer gives a receipt counts, a run id and `.jsonl`
/// ([`RunId::parse`]): the lock, a quarantine name, and any other name are never candidates.
pub(super) fn scan<F: Filesystem>(fs: &F, dir: DirHandle, tool: &str) -> Result<Vec<Seen>, ()> {
    let names = fs.list_dir_in(dir, "").map_err(|_| ())?;
    Ok(names
        .into_iter()
        .filter(|name| is_receipt_name(name))
        .filter_map(|name| observe(fs, dir, &name))
        .filter(|seen| head_tool(fs, dir, &seen.name).as_deref() == Some(tool))
        .collect())
}

/// Whether `name` is a receipt's name as this writer gives one: a run id and `.jsonl`.
fn is_receipt_name(name: &str) -> bool {
    !name.starts_with(".retention")
        && name
            .strip_suffix(".jsonl")
            .is_some_and(|stem| RunId::parse(stem).is_some())
}

/// What a candidate is at its decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Judgement {
    /// It may be deleted.
    Eligible,
    /// It is still in flight.
    InFlight,
    /// It is still this tool's receipt, but changed since the scan, or its last line could not
    /// be read: it is skipped, never re-placed in the order, and still counts.
    Changed,
    /// It went, or is no longer this tool's: it is skipped, and no longer counts.
    Gone,
}

/// Judges `candidate` at its decision, re-observing it: another run may have appended since the
/// scan. One that changed is skipped, never re-placed in the order, since its new time could
/// make it the newest and adopting it would break oldest first; and the name may now hold
/// another file, so whose it is is read again, not carried from the scan.
pub(super) fn judge<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    tool: &str,
    candidate: &Seen,
    reference: Option<UnixNanos>,
) -> Judgement {
    let Some(now) = observe(fs, dir, &candidate.name) else {
        return Judgement::Gone;
    };
    if head_tool(fs, dir, &candidate.name).as_deref() != Some(tool) {
        return Judgement::Gone;
    }
    if now.len != candidate.len || now.modified != candidate.modified {
        return Judgement::Changed;
    }
    if stale(candidate, reference) {
        return Judgement::Eligible;
    }
    // A tail that cannot be read is no evidence of a receipt in flight.
    match has_ended(fs, dir, candidate) {
        Some(true) => Judgement::Eligible,
        Some(false) => Judgement::InFlight,
        None => Judgement::Changed,
    }
}

/// Whether the receipt `seen` may be deleted: its last line is `end`, or it has gone unmodified
/// for more than the grace period by the filesystem's clock (`reference`, the run's own
/// receipt's time).
pub(super) fn eligible<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    seen: &Seen,
    reference: Option<UnixNanos>,
) -> bool {
    stale(seen, reference) || has_ended(fs, dir, seen) == Some(true)
}

/// Whether `seen` has gone unmodified for more than the grace period by the filesystem's clock.
fn stale(seen: &Seen, reference: Option<UnixNanos>) -> bool {
    reference
        .and_then(|r| r.get().checked_sub(seen.modified.get()))
        .is_some_and(|age| age > INCOMPLETE_GRACE_NANOS)
}

/// The regular file `name` beneath the held directory, looked at without following a link.
pub(super) fn observe<F: Filesystem>(fs: &F, dir: DirHandle, name: &str) -> Option<Seen> {
    let meta = fs.metadata_in(dir, name).ok()?;
    (!meta.is_link() && meta.kind() == EntryKind::File).then(|| Seen {
        name: String::from(name),
        len: meta.byte_len(),
        modified: meta.modified(),
    })
}

/// The `tool` the first line of `name` names, when that line is a `receipt.head` with a string
/// `tool` no longer than [`HEAD_READ_LIMIT`]; `None` means "not this tool's" to a caller that
/// deletes.
pub(super) fn head_tool<F: Filesystem>(fs: &F, dir: DirHandle, name: &str) -> Option<String> {
    let head = read_head(fs, dir, name)?;
    head.get("tool").and_then(Value::as_str).map(String::from)
}

/// Whether the first line of `name` is a `receipt.head` of `tool` written by the run `run`. A
/// run id is unique with high probability (a ULID: 80 random bits per millisecond), so this
/// identifies the receipt where a tool name alone does not; it is not an enforced invariant.
pub(super) fn head_is_of_run<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    name: &str,
    tool: &str,
    run: &str,
) -> bool {
    read_head(fs, dir, name).is_some_and(|head| {
        head.get("tool").and_then(Value::as_str) == Some(tool)
            && head.get("run").and_then(Value::as_str) == Some(run)
    })
}

/// The first line of `name` when it is a `receipt.head` no longer than [`HEAD_READ_LIMIT`].
fn read_head<F: Filesystem>(fs: &F, dir: DirHandle, name: &str) -> Option<Map<String, Value>> {
    let mut first: Vec<u8> = Vec::new();
    loop {
        let offset = u64::try_from(first.len()).ok()?;
        let chunk = fs
            .read_at_in(dir, name, ByteWindow::new(offset, CHUNK))
            .ok()?;
        if chunk.is_empty() {
            return None;
        }
        let end = chunk.iter().position(|byte| *byte == b'\n');
        first.extend_from_slice(chunk.get(..end.unwrap_or(chunk.len()))?);
        if u64::try_from(first.len()).ok()? > HEAD_READ_LIMIT {
            return None;
        }
        if end.is_some() {
            break;
        }
    }
    let head: Map<String, Value> = serde_json::from_slice(&first).ok()?;
    // The protocol's head by the reader's rule (spec §4.6): event `receipt.head` and no
    // `_schema.id`, or exactly the shipped one; a tool's own record under that event is not it.
    is_protocol_record(&head, "receipt.head").then_some(head)
}

/// What is at a bundle's sidecar name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SidecarName {
    /// Nothing: the bundle has no sidecars.
    Absent,
    /// A directory, not a link: the bundle's sidecar directory.
    Directory,
    /// Anything else: the whole bundle is spared.
    Stranger,
    /// It cannot be looked at: a host error, which stops the pass.
    Unreadable,
}

/// What is at the sidecar name `stem` beneath the held directory, looked at without following a
/// link.
pub(super) fn sidecar_name<F: Filesystem>(fs: &F, dir: DirHandle, stem: &str) -> SidecarName {
    match fs.metadata_in(dir, stem) {
        Err(e) if e.kind() == FsErrorKind::NotFound => SidecarName::Absent,
        Ok(meta) if !meta.is_link() && meta.kind() == EntryKind::Directory => {
            SidecarName::Directory
        }
        Ok(_) => SidecarName::Stranger,
        Err(_) => SidecarName::Unreadable,
    }
}

/// Whether the receipt's last line is a newline-terminated `end` (spec §3.3, §5.4), read from its
/// last [`CHUNK`] bytes as `seen` measured it, or `None` when they cannot be read. A last line
/// longer than that is not read as `end`, which spares the receipt: fail safe.
fn has_ended<F: Filesystem>(fs: &F, dir: DirHandle, seen: &Seen) -> Option<bool> {
    if seen.len == 0 {
        return Some(false);
    }
    let offset = seen.len.saturating_sub(u64::from(CHUNK));
    let tail = fs
        .read_at_in(dir, &seen.name, ByteWindow::new(offset, CHUNK))
        .ok()?;
    let Some(body) = tail.strip_suffix(b"\n") else {
        return Some(false);
    };
    // The last line is whole only when a newline inside the window precedes it, or the window
    // starts at the file's first byte; otherwise it began before the window, and its suffix,
    // whatever it looks like, is not a line.
    let last = match body.iter().rposition(|byte| *byte == b'\n') {
        Some(at) => body.get(at.saturating_add(1)..),
        None if offset == 0 => Some(body),
        None => None,
    };
    let Some(last) = last else {
        return Some(false);
    };
    // The protocol's `end` by the reader's rule: a tool's record named `end` closes nothing.
    Some(
        serde_json::from_slice::<Map<String, Value>>(last)
            .is_ok_and(|line| is_protocol_record(&line, "end")),
    )
}
