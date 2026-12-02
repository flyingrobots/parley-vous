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
//! and the state directory comes from the shared derivation (`location::state_receipt_dir`, spec §5's
//! "state key, exactly"), so the writer and the reader of one working directory look in the same
//! places.

use alloc::format;
use alloc::string::String;

use crate::location::{Where, resolve_cwd, state_receipt_dir};
use crate::messages::{SchemaRef, Warning};
use crate::port::{Access, EntryKind, Environment, Filesystem, FsErrorKind};
use crate::write::ignore::{IgnoreVerdict, ignore_verdict};
use crate::write::record::Record;
use crate::write::refusal::Refusal;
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

/// Why the receipt went to the state directory instead of the repository.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelocationCause {
    /// The receipt path under the working directory would carry a declared secret.
    SecretInPath,
    /// `.parley-vous/.gitignore` has no line consisting of `*`: a user's file (§5.2).
    IgnoreFileNoStar,
    /// `.parley-vous/.gitignore` has a negation that can match `receipts`, or one the writer
    /// cannot evaluate (§5.2).
    IgnoreFileNegation,
    /// `.parley-vous/.gitignore` has a line holding a NUL, which the writer cannot rule out (§5.2).
    IgnoreFileNul,
    /// `.parley-vous/.gitignore` could not be read: a directory, a link that does not resolve, no
    /// permission.
    IgnoreFileUnreadable,
    /// `.parley-vous/.gitignore` could not be created.
    IgnoreFileNotCreated,
    /// `.parley-vous` is a file, or something else that is not a directory.
    ParleyVousNotADirectory,
    /// `.parley-vous` could not be created or used: a link that does not resolve, a read-only
    /// directory, no permission.
    ParleyVousUnusable,
    /// `.parley-vous/receipts` could not be created or used.
    ReceiptDirUnusable,
    /// The receipt could not be created there: the name is taken, a link, no permission.
    ReceiptNotCreated,
}

/// A `receipt.relocated` warning (§6.1): why the receipt is not where the working directory would
/// put it. Every fallback has one, so the bootstrap line's absolute `paths.receipt` is never the
/// only evidence that something was wrong. The texts may name a path or quote a line of the user's
/// ignore file, so the line they go on is scrubbed like any other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relocation {
    /// What happened.
    pub cause: RelocationCause,
    /// Always `receipt.relocated`.
    pub code: &'static str,
    /// What was found.
    pub problem: String,
    /// The lever to pull.
    pub remedy: String,
    /// The path the remedy applies to, when there is one and it carries no declared secret.
    pub remedy_target: Option<String>,
}

impl Relocation {
    fn new(
        cause: RelocationCause,
        mut problem: String,
        remedy: &str,
        target: Option<&str>,
    ) -> Self {
        problem.push_str(", so the receipt went to the state directory");
        Self {
            cause,
            code: RELOCATED,
            problem,
            remedy: String::from(remedy),
            remedy_target: target.map(String::from),
        }
    }

    /// The warning as a record, for the part of the run that writes it once the head is in place:
    /// a `parley-vous.warning` with `code`, `problem`, `remedy` and `remedy_target`.
    ///
    /// # Errors
    ///
    /// A [`Refusal`] only if the warning could not be built, which it always can.
    pub fn to_record(&self) -> Result<Record, Refusal> {
        let message = Warning {
            event: String::from("warning"),
            t: 0,
            seq: 0,
            run: String::new(),
            code: String::from(self.code),
            problem: self.problem.clone(),
            measured: None,
            limit: None,
            remedy: Some(self.remedy.clone()),
            remedy_target: self.remedy_target.clone(),
            schema: SchemaRef {
                id: String::from(Warning::SCHEMA_ID),
                version: String::from(Warning::SCHEMA_VERSION),
            },
            extra: serde_json::Map::new(),
        };
        Record::from_message(&message)
    }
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

const FIX_IGNORE: &str = "make .parley-vous/.gitignore a line consisting of * with no negation that can match receipts, or leave the receipt where it went";

/// Establishes §5.2 in `parley`: the ignore file exists and is the writer's to rely on.
///
/// The ignore file is written whole to a temporary name and linked into place, so no process can
/// read it empty, and create-if-absent holds when two programs start at once: a link that finds
/// the name taken is the other program's file, which is then judged like any other. The temporary
/// file is removed whatever happens.
fn hygiene<F: Filesystem>(fs: &mut F, parley: &str, run: &str) -> Result<(), Relocation> {
    use RelocationCause as Why;
    if fs.create_dir_all(parley, Access::Default).is_err() {
        // A file where the directory should be, or a directory that cannot be made.
        return Err(match fs.metadata(parley) {
            Ok(m) if m.kind() != EntryKind::Directory => Relocation::new(
                Why::ParleyVousNotADirectory,
                format!("{parley} is not a directory"),
                "remove or rename it so .parley-vous can be a directory, or leave the receipt where it went",
                Some(parley),
            ),
            _ => Relocation::new(
                Why::ParleyVousUnusable,
                format!(
                    "{parley} could not be used as a directory (a link that does not resolve, a read-only directory or no permission)"
                ),
                "make .parley-vous a writable directory, or leave the receipt where it went",
                Some(parley),
            ),
        });
    }
    let file = join(parley, ".gitignore");
    let not_created = || {
        Relocation::new(
            Why::IgnoreFileNotCreated,
            format!("{file} could not be created"),
            "make .parley-vous writable, or leave the receipt where it went",
            Some(&file),
        )
    };
    let unreadable = || {
        Relocation::new(
            Why::IgnoreFileUnreadable,
            format!(
                "{file} could not be read (a directory, a link that does not resolve, or no permission)"
            ),
            "make .parley-vous/.gitignore a readable file consisting of *, or leave the receipt where it went",
            Some(&file),
        )
    };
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
                // The name is taken: another program's file, or a link; the read below decides.
                Err(e) if e.kind() == FsErrorKind::AlreadyExists => {}
                Err(_) => return Err(not_created()),
            }
        }
        Err(_) => return Err(unreadable()),
    }
    let content = fs.read(&file).map_err(|_| unreadable())?;
    let user = |cause, why: String| {
        Relocation::new(
            cause,
            format!("{why}, so it is a user's file and was left alone"),
            FIX_IGNORE,
            Some(&file),
        )
    };
    match ignore_verdict(&content) {
        IgnoreVerdict::Ours => Ok(()),
        IgnoreVerdict::NoStar => Err(user(
            Why::IgnoreFileNoStar,
            format!("{file} exists without a line consisting of *"),
        )),
        IgnoreVerdict::Nul => Err(user(
            Why::IgnoreFileNul,
            format!(
                "{file} has a line consisting of *, but also a line holding a NUL byte, which this writer cannot rule out as a negation that re-includes receipts/, where git add would stage a receipt"
            ),
        )),
        IgnoreVerdict::Negation(line) => Err(user(
            Why::IgnoreFileNegation,
            format!(
                "{file} has a line consisting of *, but its negation {line} can re-include receipts/, or cannot be evaluated by this writer and so counts as one that can; git add would then stage a receipt"
            ),
        )),
    }
}

/// Tries the repository location: `Ok` when the receipt is created there, else why not.
fn try_repo<F: Filesystem>(
    fs: &mut F,
    cwd: &str,
    run: &str,
    secrets: &SecretSet,
) -> Result<Place, Relocation> {
    use RelocationCause as Why;
    let repo_dir = join(cwd, ".parley-vous/receipts");
    let repo_path = join(&repo_dir, &format!("{run}.jsonl"));
    if secrets.occurs_in(&repo_path) {
        return Err(Relocation::new(
            Why::SecretInPath,
            String::from(
                "the receipt path under the working directory would carry a declared secret value",
            ),
            "run from a directory whose path does not contain the secret, or leave the receipt where it went",
            None,
        ));
    }
    hygiene(fs, &join(cwd, ".parley-vous"), run)?;
    if fs.create_dir_all(&repo_dir, Access::Default).is_err() {
        return Err(Relocation::new(
            Why::ReceiptDirUnusable,
            format!(
                "{repo_dir} could not be used as a directory (a link that does not resolve, or no permission)"
            ),
            "make .parley-vous/receipts a writable directory, or leave the receipt where it went",
            Some(&repo_dir),
        ));
    }
    if fs.create_new(&repo_path, b"", Access::Default).is_err() {
        return Err(Relocation::new(
            Why::ReceiptNotCreated,
            format!(
                "{repo_path} could not be created (the name is taken, a link that does not resolve, or no permission)"
            ),
            "make .parley-vous/receipts writable, or leave the receipt where it went",
            Some(&repo_path),
        ));
    }
    Ok(Place {
        kind: Where::Repo,
        dir: repo_dir,
        path: repo_path,
        relocated: None,
    })
}

/// Creates the directory `dir` and, in it, the receipt, empty.
fn reserve<F: Filesystem>(fs: &mut F, dir: &str, path: &str) -> Result<(), ()> {
    fs.create_dir_all(dir, Access::Default).map_err(|_| ())?;
    fs.create_new(path, b"", Access::Default).map_err(|_| ())
}

/// Chooses the receipt's location and creates the receipt there, empty (spec §5, §3.1).
///
/// The repository location is `.parley-vous/receipts/<run>.jsonl` under the initial working
/// directory; it is used when its ignore file is the writer's (§5.2), the path carries no declared
/// secret and everything can be created. Otherwise the state location, keyed as §5 says, is
/// tried, and [`Place::relocated`] says why the repository one was not used: every fallback has a
/// [`Relocation`], whatever the cause.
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
    let relocation = match try_repo(fs, &cwd, run, secrets) {
        Ok(place) => return Ok(place),
        Err(relocation) => relocation,
    };
    let Ok(Some(state_dir)) = state_receipt_dir(&*fs, env, Some(&cwd)) else {
        return Err(unwritable(&cwd));
    };
    let state_path = join(&state_dir, &format!("{run}.jsonl"));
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
        relocated: Some(relocation),
    })
}
