//! This module owns where receipts are, for a working directory (spec §5): the two locations a
//! writer may use, the state key that names the fallback, and the lexical normalisation every path
//! passes through before a port sees it.
//!
//! Both the reader (`read`) and the writer (`write`) use it, so they cannot derive different keys:
//! "two programs that derive the key differently by one byte look in different directories" (§5).
//! `conformance/locations/state-keys.jsonl` holds the vectors both run.

mod path;

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};
use core::fmt;

use crate::digest::sha256_hex;
use crate::port::{EnvError, Environment, Filesystem};

pub use path::{PathError, normalise};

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

/// Why the locations could not be worked out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocateError {
    /// A path could not be normalised.
    Path(PathError),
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

fn current_dir(env: &impl Environment) -> Result<String, LocateError> {
    env.current_dir()
        .map_err(|e| LocateError::NoCurrentDir(e.to_string()))
}

pub(crate) fn join(dir: &str, rest: &str) -> String {
    if dir == "/" {
        format!("/{rest}")
    } else {
        format!("{dir}/{rest}")
    }
}

/// The working directory a read is made against: `cwd` when stated, resolved against the
/// environment's when relative, else the environment's. An absolute `cwd` asks nothing of the
/// environment.
///
/// # Errors
///
/// [`LocateError`] when it cannot be had.
pub fn resolve_cwd(env: &impl Environment, cwd: Option<&str>) -> Result<String, LocateError> {
    match cwd {
        Some(c) if c.starts_with('/') => normalise("/", c),
        Some(c) => normalise(&current_dir(env)?, c),
        None => normalise(&current_dir(env)?, "."),
    }
    .map_err(LocateError::Path)
}

/// `<cwd>/.parley-vous/receipts`, with `cwd` resolved first (§5).
///
/// # Errors
///
/// [`LocateError`] when `cwd` cannot be resolved.
pub fn repo_receipt_dir(env: &impl Environment, cwd: Option<&str>) -> Result<String, LocateError> {
    Ok(join(&resolve_cwd(env, cwd)?, ".parley-vous/receipts"))
}

/// The state base: `XDG_STATE_HOME` when set, non-empty and absolute, else `~/.local/state`
/// (§5); `None` when neither is to be had.
pub(crate) fn state_base(env: &impl Environment) -> Result<Option<String>, LocateError> {
    let xdg = env.var("XDG_STATE_HOME").map_err(LocateError::Env)?;
    if let Some(x) = xdg.filter(|x| x.starts_with('/')) {
        return normalise("/", &x).map(Some).map_err(LocateError::Path);
    }
    match env.home_dir().map_err(LocateError::Env)? {
        Some(home) => normalise(&home, ".local/state")
            .map(Some)
            .map_err(LocateError::Path),
        None => Ok(None),
    }
}

/// The git worktree root above `cwd`, or `cwd` itself (§5). An error probing for `.git` means
/// "not here", as it does for the writer, so both derive one key.
fn worktree_root(fs: &impl Filesystem, cwd: &str) -> String {
    let mut dir = cwd.to_owned();
    loop {
        if fs.metadata(&join(&dir, ".git")).is_ok() {
            return dir;
        }
        match dir.rsplit_once('/') {
            Some((parent, _)) if dir != "/" => {
                dir = if parent.is_empty() {
                    String::from("/")
                } else {
                    parent.to_owned()
                };
            }
            _ => return cwd.to_owned(),
        }
    }
}

/// The state-directory fallback for `cwd`'s repository, or `None` when the environment names no
/// state base (no usable `XDG_STATE_HOME` and no home directory).
///
/// The key is the first 16 hex digits of the SHA-256 of the canonical path of the worktree root
/// (or of the working directory outside git), exactly as the writer derives it. A root the port
/// cannot canonicalize keeps its own text.
///
/// # Errors
///
/// [`LocateError`] when the environment cannot answer.
pub fn state_receipt_dir(
    fs: &impl Filesystem,
    env: &impl Environment,
    cwd: Option<&str>,
) -> Result<Option<String>, LocateError> {
    let cwd = resolve_cwd(env, cwd)?;
    let Some(base) = state_base(env)? else {
        return Ok(None);
    };
    let root = worktree_root(fs, &cwd);
    let canonical = fs.canonicalize(&root).unwrap_or(root);
    let digest = sha256_hex(canonical.as_bytes());
    let key = digest.get(..16).unwrap_or_default();
    Ok(Some(join(&base, &format!("parley-vous/{key}/receipts"))))
}
