//! This module owns where the receipt goes (spec §5, §5.2): the repository location when the
//! ignore-file rule can be satisfied there, otherwise the state location, otherwise a startup
//! failure (§3.2).
//!
//! The receipt is created here, empty and exclusively, before the bootstrap line names its path
//! (§3.1). Nothing is created through a symbolic link that does not resolve to a directory or a
//! file that is there: the port refuses it, and the writer takes that as an unusable location, so
//! a link planted at `.parley-vous`, at its `.gitignore`, at `receipts` or at the receipt's own
//! name cannot make the writer create something elsewhere. A location that cannot be used for any
//! reason other than a user's ignore file or a secret in its path is left without a word, as the
//! bootstrap line's absolute `paths.receipt` says where the receipt went.
//!
//! Every path handed to a port is normalised: the working directory is resolved once, lexically,
//! and the state directory comes from the reader's derivation (`read::state_receipt_dir`, spec §5's
//! "state key, exactly"), so the writer and the reader of one working directory look in the same
//! places.

use alloc::format;
use alloc::string::String;

use crate::port::{Access, Environment, Filesystem, FsErrorKind};
use crate::read::{Where, repo_receipt_dir, resolve_cwd, state_receipt_dir};
use crate::write::ignore::{IgnoreVerdict, ignore_verdict};
use crate::write::secrets::SecretSet;

/// Why a run cannot start: the code a `parley-vous.startup.failed` line carries (§3.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartupCode {
    /// No permitted location is writable, or the receipt cannot be created in one.
    ReceiptUnwritable,
    /// Every location the writer can choose has a path that carries a declared secret, or no run
    /// id free of one could be chosen.
    SecretInPath,
    /// The session id carries a declared secret, and cannot be printed.
    SecretInIdentity,
    /// The arguments (or what the tool supplies before the bootstrap line) could not be
    /// interpreted: the caller's report of it.
    ArgumentsInvalid,
}

impl StartupCode {
    /// The `code` of the startup line, in the `startup.` namespace.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ReceiptUnwritable => "startup.receipt_unwritable",
            Self::SecretInPath => "startup.secret_in_path",
            Self::SecretInIdentity => "startup.secret_in_identity",
            Self::ArgumentsInvalid => "startup.arguments_invalid",
        }
    }
}

/// A run that cannot reach its bootstrap line. It is written as one `startup.failed` line on
/// stderr, with exit status 3 (§3.2). The texts may name a path, so the line they go on is
/// scrubbed like any other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartupFailure {
    /// Which failure.
    pub code: StartupCode,
    /// What is wrong, in one sentence.
    pub problem: String,
    /// The lever to pull.
    pub remedy: String,
}

/// Why the receipt is not where the working directory would put it, when that is worth a warning
/// (`receipt.relocated`, §6.1): a user's ignore file, or a declared secret in the path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relocation {
    /// Always `receipt.relocated`.
    pub code: &'static str,
    /// What was found.
    pub problem: String,
    /// The lever to pull.
    pub remedy: String,
}

/// A receipt the writer created, empty, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// Which of the two locations.
    pub kind: Where,
    /// The receipt directory, normalised.
    pub dir: String,
    /// The receipt's path, normalised and absolute: what the bootstrap line's `paths.receipt` says.
    pub path: String,
    /// Why the repository location was not used, when it is worth saying.
    pub relocated: Option<Relocation>,
}

const RELOCATED: &str = "receipt.relocated";

fn join(dir: &str, name: &str) -> String {
    if dir == "/" {
        format!("/{name}")
    } else {
        format!("{dir}/{name}")
    }
}

fn unwritable(cwd: &str) -> StartupFailure {
    StartupFailure {
        code: StartupCode::ReceiptUnwritable,
        problem: format!(
            "No writable receipt location: {} is not usable and the state directory is not writable",
            join(cwd, ".parley-vous")
        ),
        remedy: String::from(
            "make .parley-vous writable or set XDG_STATE_HOME to a writable absolute path",
        ),
    }
}

/// Creates the directory `dir` and, in it, the receipt `<run>.jsonl`, empty. `Err` when either
/// cannot be done, including when something is already at the receipt's name, a dangling link
/// included.
fn reserve<F: Filesystem>(fs: &mut F, dir: &str, path: &str) -> Result<(), ()> {
    fs.create_dir_all(dir, Access::Default).map_err(|_| ())?;
    fs.create_new(path, b"", Access::Default).map_err(|_| ())
}

/// Establishes §5.2 in `parley`: the ignore file exists and is the writer's to rely on. `Ok(None)`
/// when it is; `Ok(Some(why))` when it is a user's file; `Err` when it could not be established.
///
/// The ignore file is written whole to a temporary name and linked into place, so no process can
/// read it empty, and `create-if-absent` holds when two programs start at once: a link that finds
/// the name taken is the other program's file, which is then judged like any other. The temporary
/// file is removed whatever happens.
fn hygiene<F: Filesystem>(fs: &mut F, parley: &str, run: &str) -> Result<Option<String>, ()> {
    fs.create_dir_all(parley, Access::Default).map_err(|_| ())?;
    let file = join(parley, ".gitignore");
    match fs.metadata(&file) {
        Ok(_) => {}
        Err(e) if e.kind() == FsErrorKind::NotFound => {
            let tmp = join(parley, &format!(".gitignore.{run}.tmp"));
            let made = fs.create_new(&tmp, b"*\n", Access::Default);
            let linked = match made {
                Ok(()) => fs.hard_link(&tmp, &file),
                Err(e) => Err(e),
            };
            let _ = fs.remove_file(&tmp);
            match linked {
                Ok(()) => {}
                // The name is taken: another program's file, if it resolves; a dangling link is not.
                Err(e) if e.kind() == FsErrorKind::AlreadyExists && fs.metadata(&file).is_ok() => {}
                Err(_) => return Err(()),
            }
        }
        Err(_) => return Err(()),
    }
    let content = fs.read(&file).map_err(|_| ())?;
    Ok(match ignore_verdict(&content) {
        IgnoreVerdict::Ours => None,
        IgnoreVerdict::NoStar => Some(format!("{file} exists without a line consisting of *")),
        IgnoreVerdict::Nul => Some(format!(
            "{file} has a line consisting of *, but also a line holding a NUL byte, which this writer cannot rule out as a negation that re-includes receipts/, where git add would stage a receipt"
        )),
        IgnoreVerdict::Negation(line) => Some(format!(
            "{file} has a line consisting of *, but its negation {line} can re-include receipts/, or cannot be evaluated by this writer and so counts as one that can; git add would then stage a receipt"
        )),
    })
}

/// Chooses the receipt's location and creates the receipt there, empty (spec §5, §3.1).
///
/// The repository location is `.parley-vous/receipts/<run>.jsonl` under the initial working
/// directory; it is used when its ignore file is the writer's (§5.2), the path carries no declared
/// secret and everything can be created. Otherwise the state location, keyed as §5 says, is
/// tried. A user's ignore file and a secret in the repository path are reported in
/// [`Place::relocated`]; any other reason the repository location is unusable is not.
///
/// # Errors
///
/// [`StartupFailure`] with `startup.secret_in_path` when the state location's path carries a
/// declared secret, and with `startup.receipt_unwritable` when it cannot be created, or has no
/// base (no usable `XDG_STATE_HOME` and no home directory), or the working directory is unknown.
pub fn place_receipt<F: Filesystem, E: Environment>(
    fs: &mut F,
    env: &E,
    run: &str,
    secrets: &SecretSet,
) -> Result<Place, StartupFailure> {
    let cwd = resolve_cwd(env, None).map_err(|_| StartupFailure {
        code: StartupCode::ReceiptUnwritable,
        problem: String::from("No writable receipt location: the working directory is not known"),
        remedy: String::from("run from a directory that exists"),
    })?;
    let file_name = format!("{run}.jsonl");
    let mut relocated = None;
    if let Ok(repo_dir) = repo_receipt_dir(env, Some(&cwd)) {
        let repo_path = join(&repo_dir, &file_name);
        if secrets.occurs_in(&repo_path) {
            relocated = Some(Relocation {
                code: RELOCATED,
                problem: String::from(
                    "the receipt path under the working directory would carry a declared secret value, so the receipt went to the state directory",
                ),
                remedy: String::from(
                    "run from a directory whose path does not contain the secret, or leave the receipt where it went",
                ),
            });
        } else {
            match hygiene(fs, &join(&cwd, ".parley-vous"), run) {
                Ok(None) => {
                    if reserve(fs, &repo_dir, &repo_path).is_ok() {
                        return Ok(Place {
                            kind: Where::Repo,
                            dir: repo_dir,
                            path: repo_path,
                            relocated: None,
                        });
                    }
                }
                Ok(Some(why)) => {
                    relocated = Some(Relocation {
                        code: RELOCATED,
                        problem: format!(
                            "{why}, so it is a user's file and was left alone; the receipt went to the state directory"
                        ),
                        remedy: String::from(
                            "make .parley-vous/.gitignore a line consisting of * with no negation that can match receipts, or leave the receipt where it went",
                        ),
                    });
                }
                // The working directory is not usable: fall back without a word.
                Err(()) => {}
            }
        }
    }
    let Ok(Some(state_dir)) = state_receipt_dir(&*fs, env, Some(&cwd)) else {
        return Err(unwritable(&cwd));
    };
    let state_path = join(&state_dir, &file_name);
    if secrets.occurs_in(&state_path) {
        return Err(StartupFailure {
            code: StartupCode::SecretInPath,
            problem: String::from(
                "every receipt location this writer can choose has a path carrying a declared secret value; no receipt path can be printed without disclosing it",
            ),
            remedy: String::from(
                "set XDG_STATE_HOME to an absolute path that does not contain the secret, or do not pass that value as a declared secret",
            ),
        });
    }
    reserve(fs, &state_dir, &state_path).map_err(|()| unwritable(&cwd))?;
    Ok(Place {
        kind: Where::State,
        dir: state_dir,
        path: state_path,
        relocated,
    })
}
