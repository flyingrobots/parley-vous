//! Loading every bundle of a working directory.

use alloc::string::String;
use alloc::vec::Vec;

use super::bundle::Bundle;
use super::defect::Defect;
use super::locate::{LocateError, LocateOptions, Located, Where};
use crate::port::{Environment, Filesystem};

/// What to load.
#[derive(Debug, Clone)]
pub struct LoadOptions {
    /// What to locate.
    pub locate: LocateOptions,
    /// Resolve and check sidecars; on by default. Off reports the `sidecar` events and restores
    /// no record.
    pub sidecars: bool,
}

impl Default for LoadOptions {
    fn default() -> Self {
        Self {
            locate: LocateOptions::default(),
            sidecars: true,
        }
    }
}

/// One file read.
#[derive(Debug, Clone, PartialEq)]
pub struct FileSummary {
    /// The normalised path.
    pub file: String,
    /// Where it was found.
    pub kind: Where,
    /// The run its name names.
    pub run: Option<String>,
    /// Its complete lines.
    pub lines: usize,
    /// The runs its records belong to.
    pub runs: Vec<String>,
}

/// What a load found.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Load {
    /// What was located.
    pub located: Located,
    /// The files read.
    pub files: Vec<FileSummary>,
    /// Every run found, ascending by run id.
    pub bundles: Vec<Bundle>,
    /// Every line kept that is not a record, across every file, attributed.
    pub quarantined: Vec<Defect>,
    /// Defects that belong to no bundle: a file that could not be read, a location that could not
    /// be worked out.
    pub defects: Vec<Defect>,
}

/// Every run in both receipt locations of a working directory, and in the history segments
/// named.
///
/// # Errors
///
/// [`LocateError`] when the working directory cannot be had.
pub fn load_receipts(
    fs: &impl Filesystem,
    env: &impl Environment,
    opts: &LoadOptions,
) -> Result<Load, LocateError> {
    let _ = (fs, env, opts);
    Ok(Load::default())
}
