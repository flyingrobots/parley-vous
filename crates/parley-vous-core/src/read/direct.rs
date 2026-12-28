//! Loading only the runs a drill-down names (flyingrobots/parley-vous#432, the owner's ruling on
//! #410): an identity lookup must not require a traversal of the whole history.
//!
//! A writer names a receipt for its run, `<run>.jsonl`, in one of two locations (§5), so a run is
//! looked up by that name, in both, and only those receipts are parsed. Every other receipt is
//! still read, as bytes, to search it for the ids (rule 6): what the direct path saves is the
//! parsing, folding and bundles of runs not named, not the reading. The rules:
//!
//! 1. **The name is a hint, the contents are the proof.** A run is located when a receipt named
//!    for it, in either location, holds a record of it. A receipt named for it that holds none
//!    (its lines are another run's), or that cannot be read, locates nothing.
//! 2. **A run the names do not locate is looked for everywhere.** When any run named is not
//!    located, the whole history is loaded as [`load_receipts`](crate::read::load_receipts) loads it, and the answer says
//!    which runs were not located and why ([`Resolution::Scanned`]): a renamed receipt, a missing
//!    one, a run only on the history stream and a run known only by a held-back line are each
//!    answered exactly as the full load answers them.
//! 3. **Every copy a name locates is read.** Both locations are looked in, so a receipt relocated
//!    to the state directory is found there, and two copies, one in each, are both read and fold
//!    as the full load folds them, a disagreement kept as its `copies.disagree` defect.
//! 4. **History segments are scanned.** A segment holds many runs and has no locator, so every
//!    segment named is read whole, as the full load reads it.
//! 5. **A located run's bundle is the full load's.** It is built by the same code from the files
//!    read, its sidecars resolved beside the receipt that names them, validated and ruled on as
//!    any bundle is.
//! 6. **A run another receipt names is looked for everywhere.** Before a run is reported as
//!    resolved directly, every other receipt listed, in both locations, is searched for its id as
//!    bytes: a receipt named for another run may hold a copy of its lines, which the full load
//!    folds in. When a line holds the id (as JSON spells it, or a `\u` escape of any of its
//!    characters), its top-level `run` member is checked with [`lenient_top_level_string`]. A line
//!    whose own unique top-level `run` is another run's (such as a finished drill-down's `query`
//!    record or step mentioning the ids it opened) is skipped; a line whose top-level `run` is the
//!    run's, or cannot be read as another run's, sends the run to the whole history
//!    ([`UnlocatedWhy::HeldElsewhere`]). A receipt that cannot be read holds nothing the full load
//!    sees. The receipt of the run the caller is writing, the drill-down's own, is not searched:
//!    it names the ids it opens, and its lines are its own run's.
//!
//! Nothing is kept between calls: no index, no cache.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use super::file::{FileRead, ReadError, run_of_file_name};
use super::lines::CHUNK_BYTES;
use super::load::{Load, LoadOptions, assemble};
use super::locate::{
    Loaded, LocateError, LocateOptions, LocatedFile, Where, locate_history, locate_named_receipts,
    locate_named_receipts_admitted, locate_receipt_files, locate_receipt_files_admitted,
    read_files_for, resolve_cwd,
};
use super::scan::lenient_top_level_string;
use crate::port::{ByteWindow, Environment, Filesystem};

/// How the runs named were found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolution {
    /// Every run named was found by the name of its receipt and confirmed by its contents, and no
    /// receipt named for another run holds its id.
    Direct,
    /// At least one was not, so the whole history was loaded, as [`load_receipts`](crate::read::load_receipts) loads it.
    Scanned(Vec<Unlocated>),
}

/// A run named that its receipt's name did not locate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unlocated {
    /// The run.
    pub run: String,
    /// Why.
    pub why: UnlocatedWhy,
    /// The receipts named for it that were found, in the order located.
    pub receipts: Vec<String>,
}

/// Why a run was not located by its receipt's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnlocatedWhy {
    /// No receipt in either location is named for it.
    NoReceipt,
    /// Every receipt named for it could not be read.
    Unreadable,
    /// A receipt named for it was read and holds no record of it: the name is not its contents.
    NotItsContents,
    /// A receipt named for another run may hold lines of it: its id is among that receipt's
    /// bytes. Only the full load folds such a copy in.
    HeldElsewhere,
}

/// A load of the runs named, and how they were found.
#[derive(Debug, Clone, PartialEq)]
pub struct RunsLoad {
    /// The load.
    pub load: Load,
    /// How the runs were found.
    pub resolution: Resolution,
}

/// The bundles of `runs`: directly, by their receipts' names, when every one is located that way,
/// else from the whole history (see the module's rules). The other options are the load's: the
/// working directory, the history segments, sidecars and validation.
///
/// # Errors
///
/// [`LocateError`] when the working directory cannot be had.
pub fn load_runs(
    fs: &impl Filesystem,
    env: &impl Environment,
    opts: &LoadOptions,
    runs: &BTreeSet<String>,
) -> Result<RunsLoad, LocateError> {
    load_runs_writing(fs, env, opts, runs, None, super::NumberProfile::Exact)
}

/// As [`load_runs`], for a caller writing the receipt of run `writing`, whose lines are that run's
/// own: that receipt is not searched for the runs named (the module's rule 6).
pub(super) fn load_runs_writing(
    fs: &impl Filesystem,
    env: &impl Environment,
    opts: &LoadOptions,
    runs: &BTreeSet<String>,
    writing: Option<&str>,
    numbers: super::NumberProfile<'_>,
) -> Result<RunsLoad, LocateError> {
    load_runs_admitted(fs, env, opts, runs, writing, numbers, None)
}

pub(super) fn load_runs_admitted(
    fs: &impl Filesystem,
    env: &impl Environment,
    opts: &LoadOptions,
    runs: &BTreeSet<String>,
    writing: Option<&str>,
    numbers: super::NumberProfile<'_>,
    admitted: Option<&super::AdmittedSources>,
) -> Result<RunsLoad, LocateError> {
    let cwd = resolve_cwd(env, opts.locate.cwd.as_deref())?;
    let mut located = match admitted {
        Some(admitted) => locate_named_receipts_admitted(fs, env, Some(&cwd), runs, admitted)?,
        None => locate_named_receipts(fs, env, Some(&cwd), runs)?,
    };
    let (mut reads, mut unreadable) = read_files_for(fs, env, &located.files, numbers);
    let mut unlocated: Vec<Unlocated> = runs
        .iter()
        .filter_map(|run| unlocated(run, &located.files, &reads, &unreadable))
        .collect();
    if unlocated.is_empty() {
        unlocated = held_elsewhere(fs, env, &cwd, runs, &located.files, writing, admitted)?;
    }
    if !unlocated.is_empty() {
        let whole = LoadOptions {
            locate: LocateOptions {
                cwd: Some(cwd),
                history: opts.locate.history.clone(),
            },
            ..opts.clone()
        };
        return Ok(RunsLoad {
            load: super::load::load_for_admitted(fs, env, &whole, numbers, admitted)?,
            resolution: Resolution::Scanned(unlocated),
        });
    }
    let receipts = located.files.len();
    locate_history(env, &opts.locate.history, &mut located);
    if let Some(admitted) = admitted {
        let mut kept = located.files.split_off(receipts);
        kept.retain(|f| admitted.admits(&f.path));
        located.files.extend(kept);
    }
    let segments = located.files.get(receipts..).unwrap_or_default();
    let (segment_reads, segment_unreadable) = read_files_for(fs, env, segments, numbers);
    reads.extend(segment_reads);
    unreadable.extend(segment_unreadable);
    let loaded = Loaded {
        located,
        reads,
        unreadable,
    };
    Ok(RunsLoad {
        load: assemble(fs, &loaded, opts, Some(runs), numbers),
        resolution: Resolution::Direct,
    })
}

/// Why `run` is not located by the receipts named for it, or `None` when one of them holds a
/// record of it.
fn unlocated(
    run: &str,
    files: &[LocatedFile],
    reads: &[(Where, FileRead)],
    unreadable: &[(Where, ReadError)],
) -> Option<Unlocated> {
    let named = |name: Option<&str>| name == Some(run);
    let holds = reads
        .iter()
        .any(|(_, read)| named(read.run.as_deref()) && read.runs.iter().any(|r| r == run));
    if holds {
        return None;
    }
    let receipts: Vec<String> = files
        .iter()
        .filter(|f| f.kind != Where::History)
        .filter(|f| run_of_file_name(&f.path).as_deref() == Some(run))
        .map(|f| f.path.clone())
        .collect();
    let read_any = reads.iter().any(|(_, read)| named(read.run.as_deref()));
    let unread_any = unreadable.iter().any(|(_, e)| match e {
        ReadError::Unreadable { defect, .. } => named(defect.run.as_deref()),
        ReadError::Path(_) | ReadError::NoCurrentDir(_) => false,
    });
    let why = if read_any {
        UnlocatedWhy::NotItsContents
    } else if unread_any {
        UnlocatedWhy::Unreadable
    } else {
        UnlocatedWhy::NoReceipt
    };
    Some(Unlocated {
        run: String::from(run),
        why,
        receipts,
    })
}

/// The runs of `runs` whose id is among the bytes of a receipt, in either location, named for
/// another run (the module's rule 6), each with the receipts named for it in `named`. The receipt
/// named for `writing` is not searched.
fn held_elsewhere(
    fs: &impl Filesystem,
    env: &impl Environment,
    cwd: &str,
    runs: &BTreeSet<String>,
    named: &[LocatedFile],
    writing: Option<&str>,
    admitted: Option<&super::AdmittedSources>,
) -> Result<Vec<Unlocated>, LocateError> {
    let locate_opts = LocateOptions {
        cwd: Some(String::from(cwd)),
        history: Vec::new(),
    };
    let all = match admitted {
        Some(admitted) => locate_receipt_files_admitted(fs, env, &locate_opts, admitted)?,
        None => locate_receipt_files(fs, env, &locate_opts)?,
    };
    let mut ids: Vec<Id> = runs.iter().map(|run| Id::new(run)).collect();
    for file in &all.files {
        let file_run = run_of_file_name(&file.path);
        if file_run.is_some() && file_run.as_deref() == writing {
            continue;
        }
        let mut sought: Vec<&mut Id> = ids
            .iter_mut()
            .filter(|id| !id.held && file_run.as_deref() != Some(id.run.as_str()))
            .collect();
        if !sought.is_empty() {
            search(fs, &file.path, &mut sought);
        }
    }
    Ok(ids
        .into_iter()
        .filter(|id| id.held)
        .map(|id| Unlocated {
            receipts: named
                .iter()
                .filter(|f| run_of_file_name(&f.path).as_deref() == Some(id.run.as_str()))
                .map(|f| f.path.clone())
                .collect(),
            run: id.run,
            why: UnlocatedWhy::HeldElsewhere,
        })
        .collect())
}

/// A run id searched for, as JSON spells it, and whether a receipt was found to hold it.
struct Id {
    run: String,
    /// The id as a JSON string spells it, without its quotes: `"` and `\` escaped, control
    /// characters escaped, every other character as itself.
    spelt: Vec<u8>,
    held: bool,
}

impl Id {
    fn new(run: &str) -> Self {
        let quoted = serde_json::to_string(run).unwrap_or_default();
        let spelt = quoted
            .strip_prefix('"')
            .and_then(|q| q.strip_suffix('"'))
            .unwrap_or(run);
        Self {
            run: String::from(run),
            spelt: spelt.as_bytes().to_vec(),
            held: false,
        }
    }

    /// Whether `\u<unit>` could spell one of the id's characters: the character itself, or half
    /// of the surrogate pair that spells one past U+FFFF.
    fn escapes(&self, unit: u16) -> bool {
        self.run.chars().any(|c| {
            let mut pair = [0u16; 2];
            c.encode_utf16(&mut pair).contains(&unit)
        })
    }
}

/// Marks each of `ids` that `path` holds on a line whose own top-level `run` is that id (or
/// cannot be read as another run's), reading the file [`CHUNK_BYTES`] at a time. Lines up to
/// [`CHUNK_BYTES`] are buffered whole so their top-level `run` can be checked. A longer line
/// switches to bounded chunked scanning with overlap matching so an unrelated huge line never
/// grows memory past the chunk size, while any match across chunk boundaries still conservatively
/// marks the id as held. A file that cannot be read holds nothing the full load sees.
fn search(fs: &impl Filesystem, path: &str, ids: &mut [&mut Id]) {
    let line_cap = usize::try_from(CHUNK_BYTES).unwrap_or(usize::MAX);
    let overlap = ids
        .iter()
        .map(|id| id.spelt.len())
        .max()
        .unwrap_or(0)
        .max(6)
        .saturating_sub(1);
    let mut line_buf: Vec<u8> = Vec::new();
    let mut tail: Vec<u8> = Vec::new();
    let mut boundary: Vec<u8> = Vec::new();
    let mut overflowing = false;
    let mut offset: u64 = 0;
    loop {
        let Ok(bytes) = fs.read_at(path, ByteWindow::new(offset, CHUNK_BYTES)) else {
            return;
        };
        if bytes.is_empty() {
            if !overflowing && !line_buf.is_empty() {
                check_line(&line_buf, ids);
            }
            return;
        }
        offset = offset.saturating_add(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
        let mut rest = bytes.as_slice();
        while let Some((head, after)) = rest
            .iter()
            .position(|&b| b == b'\n')
            .and_then(|pos| Some((rest.get(..pos)?, rest.get(pos + 1..)?)))
        {
            if overflowing {
                scan_overflow(&mut tail, &mut boundary, head, overlap, ids);
                overflowing = false;
                tail.clear();
            } else if line_buf.is_empty() {
                check_line(head, ids);
            } else if line_buf.len().saturating_add(head.len()) <= line_cap {
                line_buf.extend_from_slice(head);
                check_line(&line_buf, ids);
                line_buf.clear();
            } else {
                enter_overflow(&mut line_buf, &mut tail, &mut boundary, head, overlap, ids);
                tail.clear();
            }
            if ids.iter().all(|id| id.held) {
                return;
            }
            rest = after;
        }
        if overflowing {
            scan_overflow(&mut tail, &mut boundary, rest, overlap, ids);
            if ids.iter().all(|id| id.held) {
                return;
            }
        } else if line_buf.len().saturating_add(rest.len()) <= line_cap {
            line_buf.extend_from_slice(rest);
        } else {
            enter_overflow(&mut line_buf, &mut tail, &mut boundary, rest, overlap, ids);
            overflowing = true;
            if ids.iter().all(|id| id.held) {
                return;
            }
        }
    }
}

/// Switches a line that exceeded [`CHUNK_BYTES`] into overlap-scanning mode, freeing `line_buf`
/// after scanning it and seeding `tail` with its trailing bytes before scanning `rest`.
fn enter_overflow(
    line_buf: &mut Vec<u8>,
    tail: &mut Vec<u8>,
    boundary: &mut Vec<u8>,
    rest: &[u8],
    overlap: usize,
    ids: &mut [&mut Id],
) {
    if !line_buf.is_empty() {
        mark_matching(line_buf, ids);
        tail.clear();
        if overlap > 0 {
            let start = line_buf.len().saturating_sub(overlap);
            if let Some(suffix) = line_buf.get(start..) {
                tail.extend_from_slice(suffix);
            }
        }
        line_buf.clear();
    }
    scan_overflow(tail, boundary, rest, overlap, ids);
}

/// Scans `slice` in overflow mode, checking the `overlap`-byte boundary with `tail` and updating
/// `tail` with the trailing bytes of the line so far.
fn scan_overflow(
    tail: &mut Vec<u8>,
    boundary: &mut Vec<u8>,
    slice: &[u8],
    overlap: usize,
    ids: &mut [&mut Id],
) {
    if slice.is_empty() {
        return;
    }
    if overlap > 0 && !tail.is_empty() {
        let take = overlap.min(slice.len());
        boundary.clear();
        boundary.extend_from_slice(tail);
        if let Some(prefix) = slice.get(..take) {
            boundary.extend_from_slice(prefix);
        }
        mark_matching(boundary, ids);
    }
    mark_matching(slice, ids);
    if overlap > 0 {
        if slice.len() >= overlap {
            tail.clear();
            if let Some(suffix) = slice.get(slice.len() - overlap..) {
                tail.extend_from_slice(suffix);
            }
        } else {
            let keep = overlap.saturating_sub(slice.len());
            if tail.len() > keep {
                tail.drain(..tail.len() - keep);
            }
            tail.extend_from_slice(slice);
        }
    }
}

/// Marks every unheld `id` whose spelt bytes or a `\u` escape appear in `bytes`.
fn mark_matching(bytes: &[u8], ids: &mut [&mut Id]) {
    let may_have_escape = bytes.windows(2).any(|w| w == b"\\u");
    for id in ids.iter_mut().filter(|id| !id.held) {
        if bytes_match(bytes, may_have_escape, id) {
            id.held = true;
        }
    }
}

/// Checks one receipt line against every unheld `id`. The line's top-level `run` is scanned at
/// most once, and only when an `id` (or a `\u` escape of one of its characters) appears in the
/// line's bytes.
fn check_line(line: &[u8], ids: &mut [&mut Id]) {
    let may_have_escape = line.windows(2).any(|w| w == b"\\u");
    let mut owner: Option<Option<String>> = None;
    for id in ids.iter_mut().filter(|id| !id.held) {
        if !bytes_match(line, may_have_escape, id) {
            continue;
        }
        let line_run = owner.get_or_insert_with(|| {
            core::str::from_utf8(line)
                .ok()
                .and_then(|text| lenient_top_level_string(text, "run"))
        });
        match line_run.as_deref() {
            Some(run) if run != id.run => {}
            _ => id.held = true,
        }
    }
}

/// Whether `bytes` contain `id` as spelt JSON bytes or a `\u` escape of one of its characters.
fn bytes_match(bytes: &[u8], may_have_escape: bool, id: &Id) -> bool {
    let spelt = !id.spelt.is_empty() && bytes.windows(id.spelt.len()).any(|w| w == id.spelt);
    spelt || may_have_escape && holds_escape(bytes, id)
}

/// Whether `bytes` hold a `\u` escape that could spell one of `id`'s characters.
fn holds_escape(bytes: &[u8], id: &Id) -> bool {
    bytes.windows(6).any(|w| match w {
        [b'\\', b'u', hex @ ..] => core::str::from_utf8(hex)
            .ok()
            .and_then(|h| u16::from_str_radix(h, 16).ok())
            .is_some_and(|unit| id.escapes(unit)),
        _ => false,
    })
}
