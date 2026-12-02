//! Where receipts are, for a working directory (spec §5, §5.2).

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use super::defect::{Defect, DefectCode};
use super::file::{
    FileRead, ReadError, ReadOptions, Source, defect, read_receipt_file, run_of_file_name,
};
use super::path::normalise;
use crate::digest::sha256_hex;
use crate::port::{EntryKind, EnvError, Environment, Filesystem, FsError, FsErrorKind};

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
    /// The port could not say: not the same as absent. The error's message may name a path, so
    /// redact it (spec §5.3) before it is shown.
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

/// The working directory used and the locations worked out from it, before any file is listed.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Placed {
    /// The working directory everything was resolved against.
    pub cwd: String,
    /// The locations, repo first, then state when the environment names a state base.
    pub locations: Vec<ReceiptLocation>,
    /// What stopped a location from being worked out: no state base, a state base the
    /// environment could not give. The repo location is still there when this is not empty.
    pub problems: Vec<Defect>,
}

/// Everything read from the located files.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Loaded {
    /// What was located.
    pub located: Located,
    /// The files read, in the order located.
    pub reads: Vec<(Where, FileRead)>,
    /// The files that could not be read, each with where it was found: each error is a
    /// [`ReadError::Unreadable`].
    pub unreadable: Vec<(Where, ReadError)>,
}

fn current_dir(env: &impl Environment) -> Result<String, LocateError> {
    env.current_dir()
        .map_err(|e| LocateError::NoCurrentDir(e.to_string()))
}

fn join(dir: &str, rest: &str) -> String {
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
fn state_base(env: &impl Environment) -> Result<Option<String>, LocateError> {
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

/// Whether `dir` is a directory, asking the port about each component in turn so that a
/// component that is not a directory (a file where `.parley-vous` should be) means nothing is
/// there, as it does for the writer. A component the port cannot inspect makes it `Unknown`.
fn presence(fs: &impl Filesystem, dir: &str) -> Presence {
    let mut path = String::new();
    for component in dir.split('/').filter(|c| !c.is_empty()) {
        path.push('/');
        path.push_str(component);
        match fs.metadata(&path) {
            Ok(m) if m.kind() == EntryKind::Directory => {}
            Ok(_) => return Presence::Absent,
            Err(e) if e.kind() == FsErrorKind::NotFound => return Presence::Absent,
            Err(e) => return Presence::Unknown(e),
        }
    }
    Presence::Present
}

fn locations_for(
    fs: &impl Filesystem,
    env: &impl Environment,
    cwd: &str,
) -> Result<Placed, LocateError> {
    let mut dirs = vec![(Where::Repo, repo_receipt_dir(env, Some(cwd))?)];
    let mut problems = Vec::new();
    // The state location is worked out on its own: a state base the environment cannot give is a
    // problem, never a reason to lose the repo location, and never silent.
    match state_receipt_dir(fs, env, Some(cwd)) {
        Ok(Some(state)) => dirs.push((Where::State, state)),
        Ok(None) => problems.push(problem(
            DefectCode::StateBaseUnavailable,
            "§5",
            cwd,
            None,
            String::from("no state directory: XDG_STATE_HOME is not set, empty or absolute and there is no home directory; receipts there were not looked for"),
        )),
        Err(e) => problems.push(problem(
            DefectCode::StateBaseUnavailable,
            "§5",
            cwd,
            None,
            format!("no state directory: {e}; receipts there were not looked for"),
        )),
    }
    let locations = dirs
        .into_iter()
        .map(|(kind, dir)| ReceiptLocation {
            presence: presence(fs, &dir),
            kind,
            dir,
        })
        .collect();
    Ok(Placed {
        cwd: cwd.to_owned(),
        locations,
        problems,
    })
}

/// Both locations a writer could have chosen, repo first, the state one only when the
/// environment names a state base. Creates nothing.
///
/// # Errors
///
/// [`LocateError`] when a path cannot be worked out.
pub fn receipt_locations(
    fs: &impl Filesystem,
    env: &impl Environment,
    cwd: Option<&str>,
) -> Result<Placed, LocateError> {
    let cwd = resolve_cwd(env, cwd)?;
    locations_for(fs, env, &cwd)
}

/// The normalised path of a file a caller names (a history segment), resolved against the stated
/// working directory when there is one, else the environment's.
///
/// # Errors
///
/// [`LocateError`] when it cannot be resolved.
pub fn resolve_named(
    env: &impl Environment,
    cwd: Option<&str>,
    named: &str,
) -> Result<String, LocateError> {
    if named.starts_with('/') {
        return normalise("/", named).map_err(LocateError::Path);
    }
    normalise(&resolve_cwd(env, cwd)?, named).map_err(LocateError::Path)
}

fn problem(
    code: DefectCode,
    section: &'static str,
    file: &str,
    run: Option<String>,
    what: String,
) -> Defect {
    let mut d = defect(code, section, file, 0, what, &[]);
    d.run = run;
    d
}

#[allow(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "a receipt is `<run>.jsonl` exactly (§5)"
)]
/// The receipt files of one present directory, sorted by name; what could not be listed or
/// inspected goes to `problems`.
fn list_receipts(fs: &impl Filesystem, dir: &str, problems: &mut Vec<Defect>) -> Vec<String> {
    let mut names = match fs.list_dir(dir) {
        Ok(names) => names,
        Err(e) => {
            let what = format!("the directory could not be listed ({:?})", e.kind());
            problems.push(problem(
                DefectCode::LocationUnreadable,
                "§5",
                dir,
                None,
                what,
            ));
            return Vec::new();
        }
    };
    names.sort();
    let mut files = Vec::new();
    for name in names.into_iter().filter(|n| n.ends_with(".jsonl")) {
        let path = join(dir, &name);
        match fs.metadata(&path) {
            Ok(m) if m.kind() == EntryKind::File => files.push(path),
            Ok(_) => {}
            Err(e) if e.kind() == FsErrorKind::NotFound => {}
            Err(e) => {
                let what = format!("the file could not be inspected ({:?})", e.kind());
                let run = run_of_file_name(&path);
                problems.push(problem(
                    DefectCode::ReceiptUnreadable,
                    "§5",
                    &path,
                    run,
                    what,
                ));
            }
        }
    }
    files
}

/// The locations and the receipt files in them, then the history segments the caller named.
/// Creates nothing: it holds only the ports' read operations.
///
/// A directory that cannot be listed, a file that cannot be inspected, a state base that cannot be
/// had, a history name that cannot be resolved and a location the port cannot inspect
/// ([`Presence::Unknown`]) are each a defect in `problems` and hide nothing else, so a list is
/// never mistaken for a complete one while `problems` is not empty. Only a working directory that
/// cannot be had is an error, because nothing can be located without it.
///
/// # Errors
///
/// [`LocateError`] when the working directory cannot be had.
pub fn locate_receipt_files(
    fs: &impl Filesystem,
    env: &impl Environment,
    opts: &LocateOptions,
) -> Result<Located, LocateError> {
    let cwd = resolve_cwd(env, opts.cwd.as_deref())?;
    let Placed {
        locations,
        problems: mut placed_problems,
        ..
    } = locations_for(fs, env, &cwd)?;
    let mut files = Vec::new();
    let mut problems = Vec::new();
    problems.append(&mut placed_problems);
    for location in &locations {
        match &location.presence {
            Presence::Present => {
                for path in list_receipts(fs, &location.dir, &mut problems) {
                    files.push(LocatedFile {
                        kind: location.kind,
                        path,
                    });
                }
            }
            Presence::Unknown(e) => {
                let what = format!("the directory could not be inspected ({:?})", e.kind());
                problems.push(problem(
                    DefectCode::LocationUnreadable,
                    "§5",
                    &location.dir,
                    None,
                    what,
                ));
            }
            Presence::Absent => {}
        }
    }
    for named in &opts.history {
        match resolve_named(env, Some(&cwd), named) {
            Ok(path) => files.push(LocatedFile {
                kind: Where::History,
                path,
            }),
            Err(e) => problems.push(problem(
                DefectCode::HistoryUnreadable,
                "§8",
                named,
                None,
                format!("the segment's name cannot be resolved: {e}"),
            )),
        }
    }
    Ok(Located {
        cwd,
        locations,
        files,
        problems,
    })
}

/// [`locate_receipt_files`], then every file read through [`read_receipt_file`]. One file that
/// cannot be read does not lose the others: it is in `unreadable`.
///
/// # Errors
///
/// [`LocateError`] when the working directory cannot be had.
pub fn read_located(
    fs: &impl Filesystem,
    env: &impl Environment,
    opts: &LocateOptions,
) -> Result<Loaded, LocateError> {
    let located = locate_receipt_files(fs, env, opts)?;
    let mut reads = Vec::new();
    let mut unreadable = Vec::new();
    for file in &located.files {
        let source = match file.kind {
            Where::History => Source::History,
            Where::Repo | Where::State => Source::Receipt,
        };
        let read_opts = ReadOptions { cwd: None, source };
        match read_receipt_file(fs, env, &file.path, &read_opts) {
            Ok(read) => reads.push((file.kind, read)),
            Err(e) => unreadable.push((file.kind, e)),
        }
    }
    Ok(Loaded {
        located,
        reads,
        unreadable,
    })
}
