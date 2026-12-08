//! Loading only the runs a drill-down names (flyingrobots/parley-vous#432, the owner's ruling on
//! #410): an identity lookup must not require a traversal of the whole history.
//!
//! A writer names a receipt for its run, `<run>.jsonl`, in one of two locations (§5), so a run is
//! looked up by that name, in both, and nowhere else among the receipts. The rules:
//!
//! 1. **The name is a hint, the contents are the proof.** A run is located when a receipt named
//!    for it, in either location, holds a record of it. A receipt named for it that holds none
//!    (its lines are another run's), or that cannot be read, locates nothing.
//! 2. **A run the names do not locate is looked for everywhere.** When any run named is not
//!    located, the whole history is loaded as [`load_receipts`] loads it, and the answer says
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
//!
//! What this does not see, by design, is a copy of a located run's lines inside a receipt named
//! for another run: finding it would mean opening every receipt, which is the traversal the
//! ruling removes. The full load folds such a stray copy in; the direct path does not, and says
//! it resolved directly. A writer never writes one: it names each receipt for its own run.
//!
//! Nothing is kept between calls: no index, no cache.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use super::file::{FileRead, ReadError, run_of_file_name};
use super::load::{Load, LoadOptions, assemble, load_receipts};
use super::locate::{
    Loaded, LocateError, LocateOptions, LocatedFile, Where, locate_history, locate_named_receipts,
    read_files, resolve_cwd,
};
use crate::port::{Environment, Filesystem};

/// How the runs named were found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolution {
    /// Every run named was found by the name of its receipt and confirmed by its contents.
    Direct,
    /// At least one was not, so the whole history was loaded, as [`load_receipts`] loads it.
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
    let cwd = resolve_cwd(env, opts.locate.cwd.as_deref())?;
    let mut located = locate_named_receipts(fs, env, Some(&cwd), runs)?;
    let (mut reads, mut unreadable) = read_files(fs, env, &located.files);
    let unlocated: Vec<Unlocated> = runs
        .iter()
        .filter_map(|run| unlocated(run, &located.files, &reads, &unreadable))
        .collect();
    if !unlocated.is_empty() {
        let whole = LoadOptions {
            locate: LocateOptions {
                cwd: Some(cwd),
                history: opts.locate.history.clone(),
            },
            ..opts.clone()
        };
        return Ok(RunsLoad {
            load: load_receipts(fs, env, &whole)?,
            resolution: Resolution::Scanned(unlocated),
        });
    }
    let receipts = located.files.len();
    locate_history(env, &opts.locate.history, &mut located);
    let segments = located.files.get(receipts..).unwrap_or_default();
    let (segment_reads, segment_unreadable) = read_files(fs, env, segments);
    reads.extend(segment_reads);
    unreadable.extend(segment_unreadable);
    let loaded = Loaded {
        located,
        reads,
        unreadable,
    };
    Ok(RunsLoad {
        load: assemble(fs, &loaded, opts, Some(runs)),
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
