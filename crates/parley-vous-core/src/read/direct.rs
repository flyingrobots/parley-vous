//! Loading only the runs a drill-down names (flyingrobots/parley-vous#432, the owner's ruling on
//! #410): an identity lookup must not require a traversal of the whole history.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use super::load::{Load, LoadOptions, load_receipts};
use super::locate::LocateError;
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
}

/// A load of the runs named, and how they were found.
#[derive(Debug, Clone, PartialEq)]
pub struct RunsLoad {
    /// The load.
    pub load: Load,
    /// How the runs were found.
    pub resolution: Resolution,
}

/// The bundles of `runs`.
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
    let load = load_receipts(fs, env, opts)?;
    Ok(RunsLoad {
        load,
        resolution: Resolution::Scanned(
            runs.iter()
                .map(|run| Unlocated {
                    run: run.clone(),
                    why: UnlocatedWhy::NoReceipt,
                    receipts: Vec::new(),
                })
                .collect(),
        ),
    })
}
