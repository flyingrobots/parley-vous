//! This module owns which files retention counts and chooses (spec §5.1): what a receipt's name
//! and head must be for it to be this tool's, how a candidate is looked at again at the
//! decision, and whether it may be deleted.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use super::head::{HeadRead, read_head, read_identity};
use super::{EligibleBy, INCOMPLETE_GRACE_NANOS, Owner};
use crate::port::{ByteWindow, DirHandle, EntryKind, Filesystem, FsError, FsErrorKind, UnixNanos};
use crate::read::identity::is_protocol_record;
use crate::read::{DefectCode, LineOutcome, scan_line};
use crate::write::line::RunId;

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

/// What the scan found.
pub(super) struct Scan {
    /// This tool's receipts, each as first seen.
    pub(super) found: Vec<Seen>,
    /// The receipts whose head could not be judged ([`HeadRead::Unjudged`]): never counted or
    /// deleted, and reported.
    pub(super) unjudged: Vec<String>,
}

/// This tool's receipts in the held directory, each as first seen, and those whose head could
/// not be judged. The listing's order is the host's and is not used.
///
/// Only a name of the shape this writer gives a receipt counts, a run id and `.jsonl`
/// ([`RunId::parse`]): the lock, a quarantine name, and any other name are never candidates.
///
/// # Errors
///
/// A host error stops the scan: its kind is returned with the receipts not judged so far, which
/// are still reported.
pub(super) fn scan<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    owner: Owner<'_>,
) -> Result<Scan, (FsErrorKind, Vec<String>)> {
    let names = fs
        .list_dir_in(dir, "")
        .map_err(|e| (unexpected(&e), Vec::new()))?;
    let mut scan = Scan {
        found: Vec::new(),
        unjudged: Vec::new(),
    };
    let stopped = names
        .into_iter()
        .filter(|name| is_receipt_name(name))
        .try_for_each(|name| {
            let Some(seen) = observe(fs, dir, &name)? else {
                return Ok(());
            };
            match read_head(fs, dir, &seen.name)? {
                HeadRead::Head(head) if owner.owns(&head) => scan.found.push(seen),
                HeadRead::Unjudged => scan.unjudged.push(seen.name),
                HeadRead::Head(_) | HeadRead::NotHead => {}
            }
            Ok(())
        });
    scan.unjudged
        .sort_unstable_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    match stopped {
        Ok(()) => Ok(scan),
        Err(kind) => Err((kind, scan.unjudged)),
    }
}

/// Per-pass cache of unchanged receipts confirmed not to be active reads, keyed by
/// filename and validated by `(len, modified)` so catch-up passes do not re-read every
/// unchanged receipt's head and tail on each deletion.
#[derive(Default)]
pub(super) struct ReadScanCache {
    primary: BTreeMap<String, (u64, UnixNanos)>,
    peer: BTreeMap<String, (u64, UnixNanos)>,
}

/// The receipts of the reads in flight in `dir` (other than `own`) and optional `peer` receipt
/// directory, in byte order (the parent module's rule 15): each a receipt whose head is a
/// recorded read of any reader (`read::is_recorded_read`) — or an oversized head whose read
/// status could not be checked whole — and which is not eligible by rule 6, judged against
/// `reference`, the filesystem's time of the run's own receipt. A read that crashed and has gone
/// unmodified for more than the grace period is not in flight. A host error is returned.
pub(super) fn reads_in_flight_in_dirs<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    own: &str,
    peer: Option<DirHandle>,
    reference: Option<UnixNanos>,
    cache: &mut ReadScanCache,
) -> Checked<Vec<String>> {
    let mut active = Vec::new();
    collect_reads_in_flight(
        fs,
        dir,
        Some(own),
        reference,
        &mut cache.primary,
        &mut active,
    )?;
    if let Some(other) = peer {
        collect_reads_in_flight(fs, other, None, reference, &mut cache.peer, &mut active)?;
    }
    active.sort_unstable_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    Ok(active)
}

fn collect_reads_in_flight<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    own: Option<&str>,
    reference: Option<UnixNanos>,
    not_active: &mut BTreeMap<String, (u64, UnixNanos)>,
    active: &mut Vec<String>,
) -> Checked<()> {
    let names = fs.list_dir_in(dir, "").map_err(|e| unexpected(&e))?;
    for name in names
        .into_iter()
        .filter(|name| is_receipt_name(name) && own != Some(name.as_str()))
    {
        let Some(seen) = observe(fs, dir, &name)? else {
            not_active.remove(&name);
            continue;
        };
        let stamp = (seen.len, seen.modified);
        if not_active.get(&name) == Some(&stamp) {
            continue;
        }
        match read_head(fs, dir, &name)? {
            HeadRead::Head(head) => {
                if (head.read || head.read_unverified)
                    && eligible(fs, dir, &seen, &head.run, reference)?.is_none()
                {
                    active.push(name);
                } else {
                    not_active.insert(name, stamp);
                }
            }
            HeadRead::NotHead => {
                not_active.insert(name, stamp);
            }
            HeadRead::Unjudged => {}
        }
    }
    Ok(())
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
    /// It may be deleted, and why.
    Eligible(EligibleBy),
    /// It is still in flight.
    InFlight,
    /// It is still this tool's receipt, but changed since the scan: it is skipped, never
    /// re-placed in the order, and still counts.
    Changed,
    /// It went (confirmed `NotFound`), or is confirmed no longer this tool's: it is skipped,
    /// and no longer counts.
    Gone,
    /// Its head can no longer be judged ([`HeadRead::Unjudged`]): it may still be this tool's,
    /// so it is skipped, still counts, and is reported.
    Unjudged,
}

/// Judges `candidate` at its decision, re-observing it: another run may have appended since the
/// scan. One that changed is skipped, never re-placed in the order, since its new time could
/// make it the newest and adopting it would break oldest first; and the name may now hold
/// another file, so whose it is is read again, not carried from the scan. A host error is no
/// judgment: it is returned, and stops the pass.
pub(super) fn judge<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    owner: Owner<'_>,
    candidate: &Seen,
    reference: Option<UnixNanos>,
) -> Checked<Judgement> {
    let Some(now) = observe(fs, dir, &candidate.name)? else {
        return Ok(Judgement::Gone);
    };
    let run = match read_head(fs, dir, &candidate.name)? {
        HeadRead::Head(head) if owner.owns(&head) => head.run,
        HeadRead::Unjudged => return Ok(Judgement::Unjudged),
        HeadRead::Head(_) | HeadRead::NotHead => return Ok(Judgement::Gone),
    };
    if now.len != candidate.len || now.modified != candidate.modified {
        return Ok(Judgement::Changed);
    }
    Ok(eligible(fs, dir, candidate, &run, reference)?
        .map_or(Judgement::InFlight, Judgement::Eligible))
}

/// Why the receipt `seen` of the run `run` may be deleted, or `None` when it may not: its last
/// line is a verified `end` of that run (completed), or it has gone unmodified for more than the grace period by the
/// filesystem's clock (`reference`, the run's own receipt's time), its last line verified as not
/// `end` (idle) or not verifiable either way (idle, completion unverified).
pub(super) fn eligible<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    seen: &Seen,
    run: &str,
    reference: Option<UnixNanos>,
) -> Checked<Option<EligibleBy>> {
    let last = last_line(fs, dir, seen, run)?;
    Ok(match last {
        LastLine::End => Some(EligibleBy::Completed),
        _ if !stale(seen, reference) => None,
        LastLine::NotEnd => Some(EligibleBy::Idle),
        LastLine::Unverifiable => Some(EligibleBy::IdleCompletionUnverified),
    })
}

/// What a receipt's last line is, as far as retention can tell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LastLine {
    /// A newline-terminated protocol `end` of the receipt's own run, valid by the reader's
    /// rules.
    End,
    /// Something else, read whole: not `end`, the `end` of another run, a line that repeats a
    /// member name or is otherwise invalid, or no newline-terminated last line at all.
    NotEnd,
    /// Longer than the window retention reads, or beyond the reader's limits (nested deeper than
    /// it reads, a lone surrogate escape), so it cannot be verified either way.
    Unverifiable,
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

/// The digest of the first line of `name` when it is a protocol `receipt.head`
/// ([`HeadIdentity::digest`](super::head::HeadIdentity)); `None` when it is confirmed not one.
/// The ownership rule compares it with the digest a sidecar quarantine name records.
pub(super) fn head_digest<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    name: &str,
) -> Checked<Option<String>> {
    Ok(read_identity(fs, dir, name)?.map(|identity| identity.digest))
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

/// What the receipt's last line is (spec §3.3, §5.4), read from its last [`CHUNK`] bytes as
/// `seen` measured it, and judged by the reader's line rules (`read::scan_line`). A last line
/// longer than that, or beyond the reader's limits, is unverifiable, never read as `end`. A read
/// error is returned (`NotFound`: it went, and is not ended).
fn last_line<F: Filesystem>(fs: &F, dir: DirHandle, seen: &Seen, run: &str) -> Checked<LastLine> {
    if seen.len == 0 {
        return Ok(LastLine::NotEnd);
    }
    // One byte of lookbehind: a last line of exactly CHUNK bytes, its newline included, is whole
    // when the byte before it is a newline.
    let window = CHUNK.saturating_add(1);
    let offset = seen.len.saturating_sub(u64::from(window));
    let tail = match fs.read_at_in(dir, &seen.name, ByteWindow::new(offset, window)) {
        Ok(tail) => tail,
        Err(e) if e.kind() == FsErrorKind::NotFound => return Ok(LastLine::NotEnd),
        Err(e) => return Err(unexpected(&e)),
    };
    let Some(body) = tail.strip_suffix(b"\n") else {
        return Ok(LastLine::NotEnd);
    };
    // The last line is whole only when a newline inside the window precedes it, or the window
    // starts at the file's first byte; otherwise it began before the window, and its suffix,
    // whatever it looks like, is not a line.
    let last = match body.iter().rposition(|byte| *byte == b'\n') {
        Some(at) => body.get(at.saturating_add(1)..),
        None if offset == 0 => Some(body),
        None => None,
    };
    // No longer than CHUNK bytes, its newline included: the lookbehind byte never makes a
    // longer line verifiable.
    let Some(last) = last.filter(|last| last.len() < usize::try_from(CHUNK).unwrap_or(usize::MAX))
    else {
        return Ok(LastLine::Unverifiable);
    };
    // The line is judged as the reader judges it (spec §1.5): one that repeats a member name,
    // at any depth, states no single value and is no `end`; one beyond the reader's limits
    // (nesting, a lone surrogate) is neither an `end` nor not one; and only the protocol's `end`
    // closes a run, never a tool's record of that name.
    Ok(match scan_line("", 0, last) {
        // An `end` the reader reports a violation of (a `status` out of its bounds, say) is
        // invalid against its schema, so it completes nothing.
        LineOutcome::Record(record) => match record.value.as_object() {
            // And it closes only its own run.
            Some(line)
                if is_protocol_record(line, "end")
                    && record.violations.is_empty()
                    && record.run == run =>
            {
                LastLine::End
            }
            _ => LastLine::NotEnd,
        },
        LineOutcome::Defect(defect) if defect.code == DefectCode::BeyondReaderLimit => {
            LastLine::Unverifiable
        }
        LineOutcome::Defect(_) => LastLine::NotEnd,
    })
}
