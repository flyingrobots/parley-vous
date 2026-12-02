//! Where receipts are, for a working directory (spec §5, §5.2).

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use super::defect::Defect;
use super::file::{FileRead, ReadError};
use crate::port::{EnvError, Environment, Filesystem, FsError};

/// Where a receipt file was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Where {
    /// `<cwd>/.parley-vous/receipts`, the writer's default.
    Repo,
    /// `$XDG_STATE_HOME/parley-vous/<repo-hash>/receipts`, the writer's fallback.
    State,
    /// A segment of the shared history stream a caller named (§8).
    History,
}

/// Whether a location's directory exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Presence {
    /// It is a directory.
    Present,
    /// Nothing is there, or what is there is not a directory: the writer never needed it.
    Absent,
    /// The port could not say: not the same as absent.
    Unknown(FsError),
}

/// One of the two directories a writer may have used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceiptLocation {
    /// Which of the two.
    pub kind: Where,
    /// Its normalised path.
    pub dir: String,
    /// Whether it exists.
    pub presence: Presence,
}

/// What to locate.
#[derive(Debug, Clone, Default)]
pub struct LocateOptions {
    /// The working directory whose receipts to find; the environment's when `None`.
    pub cwd: Option<String>,
    /// Segments of the shared history stream to read beside the receipts (§8), as the caller names
    /// them: relative to `cwd`, or absolute.
    pub history: Vec<String>,
}

/// Why the locations could not be worked out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocateError {
    /// A path could not be normalised.
    Path(super::PathError),
    /// A relative path needs the working directory and the environment has none.
    NoCurrentDir(String),
    /// The environment could not answer (a variable or the home directory is not UTF-8).
    Env(EnvError),
}

impl fmt::Display for LocateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path(e) => write!(f, "{e}"),
            Self::NoCurrentDir(why) => write!(f, "no working directory: {why}"),
            Self::Env(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for LocateError {}

/// A receipt file found, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocatedFile {
    /// Where it was found.
    pub kind: Where,
    /// Its normalised path.
    pub path: String,
}

/// The working directory used, the two locations and the files in them, and what could not be
/// listed.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Located {
    /// The working directory everything was resolved against.
    pub cwd: String,
    /// The locations, repo first, then state when the environment names a state base.
    pub locations: Vec<ReceiptLocation>,
    /// Receipt files, repo then state, each sorted by name, then the named history segments.
    pub files: Vec<LocatedFile>,
    /// What could not be listed or inspected. Not empty means `files` may be incomplete.
    pub problems: Vec<Defect>,
}

/// Everything read from the located files.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Loaded {
    /// What was located.
    pub located: Located,
    /// The files read, in the order located.
    pub reads: Vec<(Where, FileRead)>,
    /// The files that could not be read: each is a [`ReadError::Unreadable`].
    pub unreadable: Vec<ReadError>,
}

/// The working directory a read is made against: `cwd` when stated, resolved against the
/// environment's when relative, else the environment's.
///
/// # Errors
///
/// [`LocateError`] when it cannot be had.
pub fn resolve_cwd(env: &impl Environment, cwd: Option<&str>) -> Result<String, LocateError> {
    let _ = (env, cwd);
    Err(LocateError::NoCurrentDir(String::new()))
}

/// `<cwd>/.parley-vous/receipts`.
///
/// # Errors
///
/// [`LocateError`] when `cwd` cannot be resolved.
pub fn repo_receipt_dir(env: &impl Environment, cwd: &str) -> Result<String, LocateError> {
    let _ = (env, cwd);
    Ok(String::new())
}

/// The state-directory fallback for `cwd`'s repository, or `None` when the environment names no
/// state base (no usable `XDG_STATE_HOME` and no home directory).
///
/// # Errors
///
/// [`LocateError`] when the environment cannot answer.
pub fn state_receipt_dir(
    fs: &impl Filesystem,
    env: &impl Environment,
    cwd: Option<&str>,
) -> Result<Option<String>, LocateError> {
    let _ = (fs, env, cwd);
    Ok(None)
}

/// Both locations a writer could have chosen, repo first. Creates nothing.
///
/// # Errors
///
/// [`LocateError`] when a path cannot be worked out.
pub fn receipt_locations(
    fs: &impl Filesystem,
    env: &impl Environment,
    cwd: Option<&str>,
) -> Result<Vec<ReceiptLocation>, LocateError> {
    let _ = (fs, env, cwd);
    Ok(Vec::new())
}

/// The normalised path of a file a caller names (a history segment), resolved against the stated
/// working directory when there is one.
///
/// # Errors
///
/// [`LocateError`] when it cannot be resolved.
pub fn resolve_named(
    env: &impl Environment,
    cwd: Option<&str>,
    named: &str,
) -> Result<String, LocateError> {
    let _ = (env, cwd, named);
    Ok(String::new())
}

/// The locations and the receipt files in them. Creates nothing.
///
/// # Errors
///
/// [`LocateError`] when a path cannot be worked out.
pub fn locate_receipt_files(
    fs: &impl Filesystem,
    env: &impl Environment,
    opts: &LocateOptions,
) -> Result<Located, LocateError> {
    let _ = (fs, env, opts);
    Ok(Located::default())
}

/// [`locate_receipt_files`], then every file read. One file that cannot be read does not lose the
/// others.
///
/// # Errors
///
/// [`LocateError`] when a path cannot be worked out.
pub fn read_located(
    fs: &impl Filesystem,
    env: &impl Environment,
    opts: &LocateOptions,
) -> Result<Loaded, LocateError> {
    let _ = (fs, env, opts);
    Ok(Loaded::default())
}
