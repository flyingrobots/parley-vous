//! Where receipts are, for a working directory (spec §5, §5.2).

use alloc::borrow::ToOwned;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::defect::{Defect, DefectCode};
use super::file::{FileRead, ReadError, ReadOptions, Source, defect, run_of_file_name};
pub use crate::location::{LocateError, Where, repo_receipt_dir, resolve_cwd, state_receipt_dir};
use crate::location::{join, normalise};
use crate::port::{EntryKind, Environment, Filesystem, FsError, FsErrorKind};
use crate::write::quarantined_receipt_stem;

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
    admitted: Option<&super::AdmittedSources>,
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
            String::from("no state directory: XDG_STATE_HOME is not set, empty or not absolute and there is no home directory; receipts there were not looked for"),
        )),
        Err(e) => problems.push(problem(
            DefectCode::StateBaseUnavailable,
            "§5",
            cwd,
            None,
            format!("no state directory: {e}; receipts there were not looked for"),
        )),
    }
    if let Some(admitted) = admitted
        && !admitted.allow_builtin_discovery()
    {
        dirs.retain(|(_, dir)| admitted.admits(dir));
        for src in admitted.sources() {
            if !dirs.iter().any(|(_, existing)| existing == src) {
                dirs.push((Where::Repo, src.clone()));
            }
        }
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
    locations_for(fs, env, &cwd, None)
}

pub(super) fn receipt_locations_admitted(
    fs: &impl Filesystem,
    env: &impl Environment,
    cwd: Option<&str>,
    admitted: &super::AdmittedSources,
) -> Result<Placed, LocateError> {
    let cwd = resolve_cwd(env, cwd)?;
    locations_for(fs, env, &cwd, Some(admitted))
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
/// inspected goes to `problems`. With `wanted`, only the entries named exactly as one of it are
/// inspected: the rest are not asked about at all.
fn list_receipts(
    fs: &impl Filesystem,
    dir: &str,
    problems: &mut Vec<Defect>,
    wanted: Option<&BTreeSet<String>>,
) -> Vec<String> {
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
    let mut seen = BTreeSet::new();
    let mut quarantined = Vec::new();
    for name in names {
        if name.ends_with(".jsonl") {
            if wanted.is_none_or(|w| w.contains(&name)) {
                let path = join(dir, &name);
                match fs.metadata(&path) {
                    Ok(m) if m.kind() == EntryKind::File => {
                        seen.insert(name);
                        files.push(path);
                    }
                    Ok(_) => {
                        seen.insert(name);
                    }
                    Err(e) if e.kind() == FsErrorKind::NotFound => {}
                    Err(e) => {
                        seen.insert(name);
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
        } else if let Some(stem) = quarantined_receipt_stem(&name) {
            let logical = format!("{stem}.jsonl");
            if wanted.is_none_or(|w| w.contains(&logical)) {
                quarantined.push((logical, name));
            }
        }
    }
    for (logical, held) in quarantined {
        if seen.contains(&logical) {
            continue;
        }
        let held_path = join(dir, &held);
        let logical_path = join(dir, &logical);
        match fs.metadata(&held_path) {
            Ok(m) if m.kind() == EntryKind::File => {
                seen.insert(logical);
                files.push(logical_path);
            }
            Ok(_) => {}
            Err(e) if e.kind() == FsErrorKind::NotFound => {}
            Err(e) => {
                seen.insert(logical);
                let what = format!("the file could not be inspected ({:?})", e.kind());
                let run = run_of_file_name(&logical_path);
                problems.push(problem(
                    DefectCode::ReceiptUnreadable,
                    "§5",
                    &logical_path,
                    run,
                    what,
                ));
            }
        }
    }
    files.sort();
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
    let mut located = locate_receipts(fs, env, opts.cwd.as_deref(), None, None)?;
    locate_history(env, &opts.history, &mut located);
    Ok(located)
}

pub(super) fn locate_receipt_files_admitted(
    fs: &impl Filesystem,
    env: &impl Environment,
    opts: &LocateOptions,
    admitted: &super::AdmittedSources,
) -> Result<Located, LocateError> {
    let mut located = locate_receipts(fs, env, opts.cwd.as_deref(), None, Some(admitted))?;
    let history: Vec<String> = opts
        .history
        .iter()
        .filter(|named| {
            resolve_named(env, Some(&located.cwd), named).is_ok_and(|path| admitted.admits(&path))
        })
        .cloned()
        .collect();
    locate_history(env, &history, &mut located);
    Ok(located)
}

/// The receipts of both locations, repo then state, each sorted by name: every one, or, with
/// `wanted`, only those named exactly as one of it. No history segment.
fn locate_receipts(
    fs: &impl Filesystem,
    env: &impl Environment,
    cwd: Option<&str>,
    wanted: Option<&BTreeSet<String>>,
    admitted: Option<&super::AdmittedSources>,
) -> Result<Located, LocateError> {
    let cwd = resolve_cwd(env, cwd)?;
    let Placed {
        locations,
        problems: mut placed_problems,
        ..
    } = locations_for(fs, env, &cwd, admitted)?;
    let mut files = Vec::new();
    let mut problems = Vec::new();
    problems.append(&mut placed_problems);
    for location in &locations {
        match &location.presence {
            Presence::Present => {
                for path in list_receipts(fs, &location.dir, &mut problems, wanted) {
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
    Ok(Located {
        cwd,
        locations,
        files,
        problems,
    })
}

/// Adds the history segments named, in the order named, after what `located` holds, each
/// resolved against its working directory; a name that cannot be resolved is a problem.
pub(super) fn locate_history(env: &impl Environment, history: &[String], located: &mut Located) {
    for named in history {
        match resolve_named(env, Some(&located.cwd), named) {
            Ok(path) => located.files.push(LocatedFile {
                kind: Where::History,
                path,
            }),
            Err(e) => located.problems.push(problem(
                DefectCode::HistoryUnreadable,
                "§8",
                named,
                None,
                format!("the segment's name cannot be resolved: {e}"),
            )),
        }
    }
}

/// The receipts named for `runs`, `<run>.jsonl` exactly, in both locations, repo then state, as
/// [`locate_receipt_files`] finds them: every file is one a full listing finds, under the name it
/// finds it by. Each location is listed once and only the entries with a wanted name are
/// inspected. A run whose `<run>.jsonl` is not a plain file name (it holds a `/`) matches no entry,
/// so no path is ever built from a run id. No history segment: [`locate_history`] adds them.
///
/// # Errors
///
/// [`LocateError`] when the working directory cannot be had.
pub(super) fn locate_named_receipts(
    fs: &impl Filesystem,
    env: &impl Environment,
    cwd: Option<&str>,
    runs: &BTreeSet<String>,
) -> Result<Located, LocateError> {
    let wanted: BTreeSet<String> = runs.iter().map(|run| format!("{run}.jsonl")).collect();
    locate_receipts(fs, env, cwd, Some(&wanted), None)
}

pub(super) fn locate_named_receipts_admitted(
    fs: &impl Filesystem,
    env: &impl Environment,
    cwd: Option<&str>,
    runs: &BTreeSet<String>,
    admitted: &super::AdmittedSources,
) -> Result<Located, LocateError> {
    let wanted: BTreeSet<String> = runs.iter().map(|run| format!("{run}.jsonl")).collect();
    locate_receipts(fs, env, cwd, Some(&wanted), Some(admitted))
}

/// [`locate_receipt_files`], then every file read through [`super::read_receipt_file`]. One file that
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
    read_located_for(fs, env, opts, super::NumberProfile::Exact)
}

pub(super) fn read_located_admitted(
    fs: &impl Filesystem,
    env: &impl Environment,
    opts: &LocateOptions,
    admitted: &super::AdmittedSources,
) -> Result<Loaded, LocateError> {
    read_located_for_admitted(fs, env, opts, super::NumberProfile::Exact, Some(admitted))
}

pub(super) fn read_located_for(
    fs: &impl Filesystem,
    env: &impl Environment,
    opts: &LocateOptions,
    numbers: super::NumberProfile<'_>,
) -> Result<Loaded, LocateError> {
    read_located_for_admitted(fs, env, opts, numbers, None)
}

pub(super) fn read_located_for_admitted(
    fs: &impl Filesystem,
    env: &impl Environment,
    opts: &LocateOptions,
    numbers: super::NumberProfile<'_>,
    admitted: Option<&super::AdmittedSources>,
) -> Result<Loaded, LocateError> {
    let located = match admitted {
        Some(admitted) => locate_receipt_files_admitted(fs, env, opts, admitted)?,
        None => locate_receipt_files(fs, env, opts)?,
    };
    let (reads, unreadable) = read_files_for(fs, env, &located.files, numbers);
    Ok(Loaded {
        located,
        reads,
        unreadable,
    })
}

/// What each file read, and the files that could not be read, each with where it was found.
pub(super) type Reads = (Vec<(Where, FileRead)>, Vec<(Where, ReadError)>);

/// Reads files in order through [`super::file::read_file_for`] with the selected number profile.
/// The source distinguishes receipts from history segments. An unreadable file does not
/// prevent the remaining files from being read.
pub(super) fn read_files_for(
    fs: &impl Filesystem,
    env: &impl Environment,
    files: &[LocatedFile],
    numbers: super::NumberProfile<'_>,
) -> Reads {
    let mut reads = Vec::new();
    let mut unreadable = Vec::new();
    for file in files {
        let source = match file.kind {
            Where::History => Source::History,
            Where::Repo | Where::State => Source::Receipt,
        };
        let read_opts = ReadOptions { cwd: None, source };
        match super::file::read_file_for(fs, env, &file.path, &read_opts, numbers) {
            Ok(read) => reads.push((file.kind, read)),
            Err(e) => {
                // A complete custom-validator read lists a failed source at its original
                // position, with zero lines. Its diagnostic is carried in unreadable.
                if numbers.validator().is_some()
                    && let ReadError::Unreadable { defect, .. } = &e
                {
                    reads.push((
                        file.kind,
                        FileRead {
                            path: file.path.clone(),
                            run: defect.run.clone(),
                            ..FileRead::default()
                        },
                    ));
                }
                unreadable.push((file.kind, e));
            }
        }
    }
    (reads, unreadable)
}
