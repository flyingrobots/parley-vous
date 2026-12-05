//! This module owns which files retention counts and chooses (spec §5.1): what a receipt's name
//! and head must be for it to be this tool's, how a candidate is looked at again at the
//! decision, and whether it may be deleted.

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use super::INCOMPLETE_GRACE_NANOS;
use crate::port::{ByteWindow, DirHandle, EntryKind, Filesystem, FsError, FsErrorKind, UnixNanos};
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

/// A read's result under the rule that a host error is never a confirmed state: `Ok` is a
/// confirmed state, `Err` the kind of an unexpected host error, which stops the pass.
pub(super) type Checked<T> = Result<T, FsErrorKind>;

/// A host error's kind, unless it is `NotFound`, which `confirmed_absent` turns into a state.
fn unexpected(e: &FsError) -> FsErrorKind {
    e.kind()
}

/// This tool's receipts in the held directory, each as first seen. The listing's order is the
/// host's and is not used.
///
/// Only a name of the shape this writer gives a receipt counts, a run id and `.jsonl`
/// ([`RunId::parse`]): the lock, a quarantine name, and any other name are never candidates.
pub(super) fn scan<F: Filesystem>(fs: &F, dir: DirHandle, tool: &str) -> Checked<Vec<Seen>> {
    let names = fs.list_dir_in(dir, "").map_err(|e| unexpected(&e))?;
    let mut found = Vec::new();
    for name in names.into_iter().filter(|name| is_receipt_name(name)) {
        let Some(seen) = observe(fs, dir, &name)? else {
            continue;
        };
        if head_tool(fs, dir, &seen.name)?.as_deref() == Some(tool) {
            found.push(seen);
        }
    }
    Ok(found)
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
    /// It is still this tool's receipt, but changed since the scan: it is skipped, never
    /// re-placed in the order, and still counts.
    Changed,
    /// It went (confirmed `NotFound`), or is confirmed no longer this tool's: it is skipped,
    /// and no longer counts.
    Gone,
}

/// Judges `candidate` at its decision, re-observing it: another run may have appended since the
/// scan. One that changed is skipped, never re-placed in the order, since its new time could
/// make it the newest and adopting it would break oldest first; and the name may now hold
/// another file, so whose it is is read again, not carried from the scan. A host error is no
/// judgment: it is returned, and stops the pass.
pub(super) fn judge<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    tool: &str,
    candidate: &Seen,
    reference: Option<UnixNanos>,
) -> Checked<Judgement> {
    let Some(now) = observe(fs, dir, &candidate.name)? else {
        return Ok(Judgement::Gone);
    };
    if head_tool(fs, dir, &candidate.name)?.as_deref() != Some(tool) {
        return Ok(Judgement::Gone);
    }
    if now.len != candidate.len || now.modified != candidate.modified {
        return Ok(Judgement::Changed);
    }
    Ok(if eligible(fs, dir, candidate, reference)? {
        Judgement::Eligible
    } else {
        Judgement::InFlight
    })
}

/// Whether the receipt `seen` may be deleted: it has gone unmodified for more than the grace
/// period by the filesystem's clock (`reference`, the run's own receipt's time), or its last
/// line is `end`.
pub(super) fn eligible<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    seen: &Seen,
    reference: Option<UnixNanos>,
) -> Checked<bool> {
    Ok(stale(seen, reference) || has_ended(fs, dir, seen)?)
}

/// Whether `seen` has gone unmodified for more than the grace period by the filesystem's clock.
fn stale(seen: &Seen, reference: Option<UnixNanos>) -> bool {
    reference
        .and_then(|r| r.get().checked_sub(seen.modified.get()))
        .is_some_and(|age| age > INCOMPLETE_GRACE_NANOS)
}

/// The regular file `name` beneath the held directory, looked at without following a link:
/// `None` when nothing is there (confirmed `NotFound`) or what is there is not a regular file.
pub(super) fn observe<F: Filesystem>(fs: &F, dir: DirHandle, name: &str) -> Checked<Option<Seen>> {
    match fs.metadata_in(dir, name) {
        Ok(meta) => Ok(
            (!meta.is_link() && meta.kind() == EntryKind::File).then(|| Seen {
                name: String::from(name),
                len: meta.byte_len(),
                modified: meta.modified(),
            }),
        ),
        Err(e) if e.kind() == FsErrorKind::NotFound => Ok(None),
        Err(e) => Err(unexpected(&e)),
    }
}

/// The `tool` the first line of `name` names, when that line is a `receipt.head` with a string
/// `tool` no longer than [`HEAD_READ_LIMIT`]; `None` is confirmed "not this tool's": nothing
/// there, an empty file, a first line that is not a protocol head, or one too long.
pub(super) fn head_tool<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    name: &str,
) -> Checked<Option<String>> {
    Ok(read_head(fs, dir, name)?
        .and_then(|head| head.get("tool").and_then(Value::as_str).map(String::from)))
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
) -> Checked<bool> {
    Ok(read_head(fs, dir, name)?.is_some_and(|head| {
        head.get("tool").and_then(Value::as_str) == Some(tool)
            && head.get("run").and_then(Value::as_str) == Some(run)
    }))
}

/// The `tool` and `run` the first line of `name` names, when it is a protocol `receipt.head`
/// with both as strings; `None` when it is confirmed not one. A host error is returned.
pub(super) fn head_identity<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    name: &str,
) -> Checked<Option<(String, String)>> {
    Ok(read_head(fs, dir, name)?.and_then(|head| {
        let field = |key: &str| head.get(key).and_then(Value::as_str).map(String::from);
        Some((field("tool")?, field("run")?))
    }))
}

/// The first line of `name` when it is a `receipt.head` no longer than [`HEAD_READ_LIMIT`];
/// `None` when it is confirmed not one (nothing there, empty, not JSON, not a protocol head, too
/// long). A read error other than `NotFound` is returned.
fn read_head<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    name: &str,
) -> Checked<Option<Map<String, Value>>> {
    let mut first: Vec<u8> = Vec::new();
    loop {
        let offset = u64::try_from(first.len()).unwrap_or(u64::MAX);
        let chunk = match fs.read_at_in(dir, name, ByteWindow::new(offset, CHUNK)) {
            Ok(chunk) => chunk,
            Err(e) if e.kind() == FsErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(unexpected(&e)),
        };
        if chunk.is_empty() {
            return Ok(None);
        }
        let end = chunk.iter().position(|byte| *byte == b'\n');
        let take = chunk.get(..end.unwrap_or(chunk.len())).unwrap_or_default();
        first.extend_from_slice(take);
        if u64::try_from(first.len()).unwrap_or(u64::MAX) > HEAD_READ_LIMIT {
            return Ok(None);
        }
        if end.is_some() {
            break;
        }
    }
    let Ok(head) = serde_json::from_slice::<Map<String, Value>>(&first) else {
        return Ok(None);
    };
    // The protocol's head by the reader's rule (spec §4.6): event `receipt.head` and a string
    // `_schema.id` that is exactly the shipped one, or no string `_schema.id`.
    Ok(is_protocol_record(&head, "receipt.head").then_some(head))
}

/// What is at a bundle's sidecar name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SidecarName {
    /// Nothing (confirmed `NotFound`): the bundle has no sidecars.
    Absent,
    /// A directory, not a link: the bundle's sidecar directory.
    Directory,
    /// Anything else: the whole bundle is spared.
    Stranger,
}

/// What is at the sidecar name `stem` beneath the held directory, looked at without following a
/// link; a host error is returned.
pub(super) fn sidecar_name<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    stem: &str,
) -> Checked<SidecarName> {
    match fs.metadata_in(dir, stem) {
        Err(e) if e.kind() == FsErrorKind::NotFound => Ok(SidecarName::Absent),
        Ok(meta) if !meta.is_link() && meta.kind() == EntryKind::Directory => {
            Ok(SidecarName::Directory)
        }
        Ok(_) => Ok(SidecarName::Stranger),
        Err(e) => Err(unexpected(&e)),
    }
}

/// Whether the receipt's last line is a newline-terminated `end` (spec §3.3, §5.4), read from its
/// last [`CHUNK`] bytes as `seen` measured it. A last line longer than that is not read as `end`,
/// which spares the receipt: fail safe. A read error is returned (`NotFound`: it went, and is
/// not ended).
fn has_ended<F: Filesystem>(fs: &F, dir: DirHandle, seen: &Seen) -> Checked<bool> {
    if seen.len == 0 {
        return Ok(false);
    }
    let offset = seen.len.saturating_sub(u64::from(CHUNK));
    let tail = match fs.read_at_in(dir, &seen.name, ByteWindow::new(offset, CHUNK)) {
        Ok(tail) => tail,
        Err(e) if e.kind() == FsErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(unexpected(&e)),
    };
    let Some(body) = tail.strip_suffix(b"\n") else {
        return Ok(false);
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
        return Ok(false);
    };
    // The protocol's `end` by the reader's rule: a tool's record named `end` closes nothing.
    Ok(serde_json::from_slice::<Map<String, Value>>(last)
        .is_ok_and(|line| is_protocol_record(&line, "end")))
}
