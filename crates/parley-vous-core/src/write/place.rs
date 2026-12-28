//! This module owns where the receipt goes (spec §5, §5.2): the repository location when the
//! ignore-file rule can be satisfied there, otherwise the state location, otherwise a startup
//! failure (§3.2).
//!
//! The receipt is created here, empty and exclusively, before the bootstrap line names its path
//! (§3.1). Nothing is created through a symbolic link that does not resolve: the port refuses it,
//! and the writer takes that as an unusable location, so a link planted at `.parley-vous`, at its
//! `.gitignore`, at `receipts` or at the receipt's own name cannot make the writer create
//! something elsewhere. A link that does resolve to a directory is followed (the port documents it,
//! §5 does not forbid it, and git tracks only the link, so what is created under its target is not
//! staged); a `.gitignore` that is itself a link is never trusted, because git does not read one.
//!
//! **Every fallback from the repository location to the state location is explained**, by owner
//! ruling of 2026-12-02: [`Place::relocated`] is `Some` whenever the receipt is in the state
//! location, with a [`RelocationCause`], and the run writes it as a `receipt.relocated` warning
//! after the receipt head (`Started::write_relocation`). When both locations fail, the startup
//! failure names both causes.
//!
//! **A run id that evidence already holds is never used again** (flyingrobots/parley-vous#362, the
//! retention threat model's SHOULD). Run ids are random, so their uniqueness is only probable, and
//! retention takes a run id to name one run's evidence. Once the receipt is created, exclusively,
//! the directory it is in is listed (through the held directory on a host that holds one): a
//! sidecar directory `<run>`, or a name retention set a bundle of that run aside under
//! (`.retention-<token>-<run>.held`, `.retention-<token>-<run>-<owner>.sidecars`), holds the id,
//! as a receipt already at `<run>.jsonl` does by refusing the create. A held id is not a reason to
//! go to the state directory, which would put two receipts of one id on disk: the placement is
//! [`NotPlaced::Held`], the receipt it made is taken back, and the run picks a fresh id
//! ([`reserve_run`](crate::write::reserve_run)). A directory that cannot be listed cannot show the
//! id free, so that location is not used ([`RelocationCause::ReceiptDirUnlisted`]). This defends
//! against cooperating writers and crashes, not a process of the same user that means harm: a name
//! made after the listing is not seen.
//!
//! What this part leaves behind: the ignore file, once made, is the writer's persistent state
//! (§5.2) and stays even when the receipt then goes elsewhere, and so does an empty `receipts/`
//! directory. Nothing is removed that is not shown to be this run's: a create that reports an
//! error on a host that creates by path leaves the name alone (another writer may have published
//! it), and the run id is given up. A temporary file that cannot be removed, a receipt that cannot
//! be shown gone, and such a name are named in [`Place::left_behind`] as paths that may remain,
//! whose owner may not be known.
//!
//! The ignore file is created by linking a whole temporary file into place, so no process reads it
//! empty. A filesystem without hard links cannot do that, so on one every run fails to establish
//! hygiene, relocates, and says so (`IgnoreFileNotCreated`): §5.2 allows the fallback.
//!
//! Every path handed to a port is normalised: the working directory is resolved once, lexically,
//! and the state directory comes from the derivation the reader shares
//! (`location::state_receipt_dir`, spec §5's "state key, exactly"), so the writer and the reader of
//! one working directory look in the same places.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::location::{Where, resolve_cwd, state_receipt_dir};
use crate::messages::{SchemaRef, Warning};
use crate::port::{
    Access, DirHandle, EntryKind, Environment, Filesystem, FsError, FsErrorKind, IfAbsent,
};
use crate::write::ignore::{IgnoreVerdict, ignore_verdict};
use crate::write::line::RunId;
use crate::write::record::Record;
use crate::write::refusal::Refusal;
use crate::write::retain::quarantined_stem;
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
    /// The first argument names no command of a tool that has several.
    UnknownCommand,
    /// The core reader refused the question before any run started.
    QueryRefused,
    /// The tool's own declaration cannot be described: a line of discovery would break its own
    /// schema (a bookkeeping operation outside the protocol's three, an emitted version that is
    /// not `SemVer`, an empty intent).
    DeclarationInvalid,
    /// The terminal application's private capture paths could not be opened.
    InteractiveSink,
    /// No controlling terminal could be opened.
    InteractiveTerminal,
    /// The host callback receiving the capture paths failed.
    InteractiveCaptureCallback,
}

impl StartupCode {
    /// The `code` of the startup line, in the `startup.` namespace.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ReceiptUnwritable => "startup.receipt_unwritable",
            Self::SecretInPath => "startup.secret_in_path",
            Self::SecretInIdentity => "startup.secret_in_identity",
            Self::ArgumentsInvalid => "startup.arguments_invalid",
            Self::UnknownCommand => "startup.unknown_command",
            Self::QueryRefused => "startup.query_refused",
            Self::DeclarationInvalid => "startup.declaration_invalid",
            Self::InteractiveSink => "startup.interactive_sink",
            Self::InteractiveTerminal => "startup.interactive_terminal",
            Self::InteractiveCaptureCallback => "startup.interactive_capture_callback",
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

impl StartupFailure {
    /// The arguments, or what the tool supplies before the bootstrap line, could not be
    /// interpreted (spec §3.2): `message` is the tool's own word for what is wrong.
    pub fn arguments_invalid(message: &str) -> Self {
        Self {
            code: StartupCode::ArgumentsInvalid,
            problem: alloc::format!("the arguments could not be interpreted: {message}"),
            remedy: String::from("fix the arguments; see the command's --help"),
        }
    }

    /// No command is named, and the tool has several: `commands` are their names.
    pub fn unknown_command(commands: &[&str]) -> Self {
        let names = commands.join(", ");
        Self {
            code: StartupCode::UnknownCommand,
            problem: alloc::format!("no command named; commands are {names}"),
            remedy: alloc::format!("name one of: {names}"),
        }
    }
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
    /// `.parley-vous/.gitignore` is a symbolic link, which git does not read (§5.2).
    IgnoreFileLink,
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
    /// The receipt could not be created there: no permission, a host error. (A name already
    /// taken holds the run id, and is not a relocation: placement refuses the id.)
    ReceiptNotCreated,
    /// The receipt directory could not be listed after the receipt was created, so the run id
    /// could not be shown free of a sidecar directory or a set-aside bundle that holds it.
    ReceiptDirUnlisted,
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
    /// What was found, and that the receipt went to the state directory.
    pub problem: String,
    /// The lever to pull.
    pub remedy: String,
    /// The path the remedy applies to, when there is one and it does not carry a declared secret
    /// in a place the writer chose (the fixed names `.gitignore` and `receipts` may, and then the
    /// line shows the target scrubbed, `…/.[redacted]`: a redacted target is not a usable one, and
    /// the cause says what to look at).
    pub remedy_target: Option<String>,
    /// The cause alone, without the consequence: what the startup failure says when the state
    /// location fails too.
    why: String,
    /// The lever alone, without the alternative of leaving the receipt where it went.
    fix: String,
}

impl Relocation {
    #[allow(
        clippy::unnecessary_box_returns,
        reason = "boxed so the internal Results are small on a 64-bit host (result_large_err); the type is smaller on wasm32, where the lint cannot see why"
    )]
    fn new(cause: RelocationCause, why: String, fix: &str, target: Option<&str>) -> Box<Self> {
        Box::new(Self {
            cause,
            code: RELOCATED,
            problem: format!("{why}, so the receipt went to the state directory"),
            remedy: format!("{fix}, or leave the receipt where it went"),
            remedy_target: target.map(String::from),
            why,
            fix: String::from(fix),
        })
    }

    /// Why the repository location took no receipt, without the warning's account of where it
    /// went: for a failure that names this cause beside another.
    pub(crate) fn why(&self) -> &str {
        &self.why
    }

    /// What would let the repository location take the receipt, as [`Relocation::why`].
    pub(crate) fn fix(&self) -> &str {
        &self.fix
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
            producer: crate::write::placeholder_producer(),
            extra: serde_json::Map::new(),
        };
        Record::from_message(&message)
    }
}

/// A receipt the writer created, empty, and where. It is not `Clone`: it owns the directory
/// handle held open since placement, and a copy could let go of it under the original.
#[derive(Debug, PartialEq, Eq)]
pub struct Place {
    /// Which of the two locations.
    pub kind: Where,
    /// The receipt directory, normalised.
    pub dir: String,
    /// The receipt's path, normalised and absolute: what the bootstrap line's `paths.receipt` says.
    pub path: String,
    /// Why the repository location was not used: `Some` for every receipt in the state location,
    /// whatever the cause.
    pub relocated: Option<Relocation>,
    /// Paths that may remain after placement, and whose owner may not be known: the temporary
    /// ignore file when its removal failed, a receipt of a run id placement gave up that could not
    /// be shown gone, or a name a create failed at on a host that creates by path, which may be
    /// another writer's receipt published at the same time. They are reported for a person to
    /// look at; a caller **must not** delete anything on this list. Empty when nothing is known
    /// to remain.
    pub left_behind: Vec<String>,
    /// The ignore file (`.parley-vous/.gitignore`, §5.2) this placement created, whatever
    /// location the receipt then took: it is linked into place before the repository's receipt is
    /// tried, so a placement that falls back to the state directory can still have made it, and it
    /// stays as the writer's state. `None` when it was already there or was not made. A run
    /// declares it among its bookkeeping (§4.3).
    pub ignore_created: Option<String>,
    /// The receipt directory, held open since placement ([`Filesystem::open_dir`]), when the host
    /// can. Everything the run creates inside the bundle later goes through it, and nothing
    /// resolves the directory by path again; the run closes it when it ends. `None` for a host
    /// that cannot hold a directory open: the receipt is appended to by path and no sidecar is
    /// stored.
    pub handle: Option<DirHandle>,
}

impl Place {
    /// Lets go of the directory held open since placement, and keeps the receipt. A caller that
    /// places a receipt and goes no further than that (it never starts a [`Run`](crate::write::Run))
    /// calls this once it is done: the handle is the host's open directory, and nothing but a run
    /// that ends or is abandoned lets go of it otherwise. Calling it again, or on a placement
    /// that held nothing, does nothing.
    pub fn release<F: Filesystem>(&mut self, fs: &mut F) {
        if let Some(dir) = self.handle.take() {
            fs.close_dir(dir);
        }
    }

    /// Appends `bytes` to the receipt, which exists: through the open directory when there is
    /// one, otherwise by path. A receipt that is gone is not created again.
    ///
    /// # Errors
    ///
    /// The host's.
    pub(crate) fn append<F: Filesystem>(&self, fs: &mut F, bytes: &[u8]) -> Result<(), FsError> {
        match self.handle {
            Some(dir) => {
                let name = self.path.rsplit('/').next().unwrap_or(&self.path);
                fs.append_in(dir, name, bytes)
            }
            // By path: this relies on the host's rule for a host that creates by path (see
            // `Filesystem::creates_anchored`): every directory from the receipt's up to `/` passes the secure-path rule.
            None => fs.append(&self.path, bytes, IfAbsent::Fail),
        }
    }
}

const RELOCATED: &str = "receipt.relocated";

fn join(dir: &str, name: &str) -> String {
    if dir == "/" {
        format!("/{name}")
    } else {
        format!("{dir}/{name}")
    }
}

const FIX_IGNORE: &str =
    "make .parley-vous/.gitignore a line consisting of * with no negation that can match receipts";

/// What may remain after placing the receipt, whatever its owner, and the ignore file placement
/// made.
#[derive(Default)]
struct Leftovers {
    files: Vec<String>,
    /// The ignore file hygiene linked into place.
    ignore_created: Option<String>,
}

/// Why a location took no receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unmade {
    /// Evidence there already holds the run id: something at `<run>.jsonl`, at `<run>`, or under
    /// a quarantine name of that stem.
    Held,
    /// The create of the receipt failed, other than for a name already taken: it shows nothing
    /// about evidence that already holds the id (a create can fail while staging, before it
    /// meets the name), and on a host that creates by path it may have published something. The
    /// id is not used anywhere, so no second receipt of it is made.
    Retired,
    /// The directory could not be listed, so the run id could not be shown free there; the
    /// receipt this call made is gone.
    Unlisted,
    /// The directory could not be listed, and the receipt this call made could not be shown
    /// gone: the id is retired, and its path is in `left`.
    UnlistedLeft,
    /// The directory could not be used (made, resolved or held open): no create was tried, so
    /// nothing of the id is there.
    Failed,
}

/// Whether a name in the receipt directory holds `run`: its sidecar directory, or a bundle of it
/// that retention set aside. The receipt's own name is held by the exclusive create.
fn holds(name: &str, run: &str) -> bool {
    name == run || quarantined_stem(name) == Some(run)
}

impl Leftovers {
    fn held(self, dir: String) -> NotPlaced {
        NotPlaced::Held {
            dir,
            left_behind: self.files,
            ignore_created: self.ignore_created,
        }
    }
}

/// Takes back the receipt this call created, through the held directory when there is one, and
/// says whether it is shown gone. Only a removal that succeeds, or a removal or a later look that
/// says `NotFound`, shows it; anything else, a look that fails some other way included, counts it
/// as possibly left, and its path goes in `left`.
fn take_back<F: Filesystem>(
    fs: &mut F,
    held: Option<DirHandle>,
    name: &str,
    path: &str,
    left: &mut Leftovers,
) -> bool {
    let removed = match held {
        Some(dir) => fs.remove_in(dir, name),
        None => fs.remove_file(path),
    };
    let gone = match removed {
        Ok(()) => true,
        Err(e) if e.kind() == FsErrorKind::NotFound => true,
        Err(_) => match held {
            Some(dir) => fs.metadata_in(dir, name),
            None => fs.metadata(path),
        }
        .is_err_and(|e| e.kind() == FsErrorKind::NotFound),
    };
    if !gone {
        left.files.push(String::from(path));
    }
    gone
}

/// Whether a listing of a receipt directory shows `run` held: a receipt `<run>.jsonl`, its
/// sidecar directory, or a quarantine name of it.
pub(crate) fn names_hold(names: &[String], run: &str) -> bool {
    names
        .iter()
        .any(|n| n.strip_suffix(".jsonl") == Some(run) || holds(n, run))
}

/// Creates the receipt, empty and exclusively, then lists its directory for evidence that already
/// holds the run id.
///
/// A name something else held is never touched: the create refuses it with `AlreadyExists`,
/// which is [`Unmade::Held`], and nothing is removed. A create that fails some other way shows
/// nothing about the id (it can fail while staging, before it meets the name), so the id is
/// [`Unmade::Retired`] and never placed elsewhere. On a host that creates by path such a create
/// may also have published something at the name (the port says a create that fails at the close
/// "may exist"), and another writer may have published it in the meantime, so nothing is removed:
/// unless a look shows the name empty, the path is named in `left`. (A host that holds
/// directories open publishes nothing at the name when its create fails, by the port's
/// contract.) A receipt this call created for an id that is held, or that cannot be shown free, is
/// taken back; one that cannot be shown gone is named in `left`, and the id is
/// [`Unmade::UnlistedLeft`]: retired, not relocated.
///
/// The listing comes after the create on purpose: while this receipt holds `<run>.jsonl`, a
/// retention pass's recovery cannot give a set-aside receipt of that id its name back, and cannot
/// give back its sidecars, which go back only behind their receipt.
fn create_receipt<F: Filesystem>(
    fs: &mut F,
    dir: &str,
    path: &str,
    left: &mut Leftovers,
    secrets: &SecretSet,
) -> Result<(Option<DirHandle>, String), Unmade> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let run = name.strip_suffix(".jsonl").unwrap_or(name);
    // The directory the receipt is named in: the canonical one placement opened, on a host that
    // holds directories open, so the announced path is where the receipt is, not the alias it was
    // given (flyingrobots/parley-vous#302).
    let (held, announced) = if fs.creates_anchored() {
        // The directory is held open FIRST, at its canonical path (which resolves a link placement
        // accepted), and the receipt is created through that handle, as is everything after it. A
        // host that holds directories open and cannot hold this one has failed this location:
        // there is no silent switch to creating by path.
        let canonical = fs.canonicalize(dir).map_err(|_| Unmade::Failed)?;
        // The canonical path is the one announced: one that carries a declared secret (a link's
        // target the alias did not show) cannot be printed, so this location is not used.
        if secrets.occurs_in(&join(&canonical, name)) {
            return Err(Unmade::Failed);
        }
        let held = fs.open_dir(&canonical).map_err(|_| Unmade::Failed)?;
        // The host leaves nothing it created when a create fails, and what is at the name now may
        // be another's: nothing is removed here. A create can fail before its exclusive
        // publication (while staging the file), so a failure other than `AlreadyExists` shows
        // nothing about the id: a receipt of it may be set aside, or another writer may take the
        // name next. The id is retired, never placed anywhere else ([`Unmade::Retired`]).
        if let Err(e) = fs.create_new_in(held, name, b"", Access::Default) {
            let unmade = if e.kind() == FsErrorKind::AlreadyExists {
                Unmade::Held
            } else {
                Unmade::Retired
            };
            fs.close_dir(held);
            return Err(unmade);
        }
        (Some(held), canonical)
    } else {
        if let Err(e) = fs.create_new(path, b"", Access::Default) {
            if e.kind() == FsErrorKind::AlreadyExists {
                return Err(Unmade::Held);
            }
            // The id is retired either way; the path is named only when a look cannot show the
            // name empty (a create by path that fails may still have published something).
            let shown_empty = e.kind() == FsErrorKind::NotFound
                || fs
                    .metadata(path)
                    .is_err_and(|e| e.kind() == FsErrorKind::NotFound);
            if !shown_empty {
                left.files.push(String::from(path));
            }
            return Err(Unmade::Retired);
        }
        (None, String::from(dir))
    };
    let listed = match held {
        Some(dir) => fs.list_dir_in(dir, ""),
        None => fs.list_dir(dir),
    };
    let verdict = match listed {
        Ok(names) if names.iter().any(|n| holds(n, run)) => Unmade::Held,
        Ok(_) => return Ok((held, announced)),
        Err(_) => Unmade::Unlisted,
    };
    let gone = take_back(fs, held, name, path, left);
    if let Some(dir) = held {
        fs.close_dir(dir);
    }
    Err(match verdict {
        Unmade::Unlisted if !gone => Unmade::UnlistedLeft,
        verdict => verdict,
    })
}

/// Establishes §5.2 in `parley`: the ignore file exists, is a regular file, and is the writer's to
/// rely on.
///
/// The ignore file is written whole to a temporary name and linked into place, so no process can
/// read it empty, and create-if-absent holds when two programs start at once: a link that finds
/// the name taken is the other program's file, which is then judged like any other. The temporary
/// file is created exclusively and removed after the link; a file at that name that this run did
/// not create is never removed.
fn hygiene<F: Filesystem>(
    fs: &mut F,
    parley: &str,
    run: &str,
    left: &mut Leftovers,
) -> Result<(), Box<Relocation>> {
    use RelocationCause as Why;
    if fs.create_dir_all(parley, Access::Default).is_err() {
        // A file where the directory should be, or a directory that cannot be made.
        return Err(match fs.metadata(parley) {
            Ok(m) if m.kind() != EntryKind::Directory => Relocation::new(
                Why::ParleyVousNotADirectory,
                format!("{parley} is not a directory"),
                "remove or rename it so .parley-vous can be a directory",
                Some(parley),
            ),
            _ => Relocation::new(
                Why::ParleyVousUnusable,
                format!(
                    "{parley} could not be used as a directory (a link that does not resolve, a read-only directory or no permission)"
                ),
                "make .parley-vous a writable directory",
                Some(parley),
            ),
        });
    }
    let file = join(parley, ".gitignore");
    let not_created = |what: &str| {
        Relocation::new(
            Why::IgnoreFileNotCreated,
            format!("{file} could not be created ({what})"),
            "make .parley-vous writable on a filesystem that has hard links",
            Some(&file),
        )
    };
    let unreadable = || {
        Relocation::new(
            Why::IgnoreFileUnreadable,
            format!(
                "{file} could not be read (a directory, a link that does not resolve, or no permission)"
            ),
            "make .parley-vous/.gitignore a readable file consisting of *",
            Some(&file),
        )
    };
    match fs.metadata(&file) {
        Ok(_) => {}
        Err(e) if e.kind() == FsErrorKind::NotFound => {
            let tmp = join(parley, &format!(".gitignore.{run}.tmp"));
            if fs.metadata(&tmp).is_ok() {
                return Err(not_created(&format!(
                    "the temporary file {tmp} it is made from is already there and is not this run's"
                )));
            }
            let made = fs.create_new(&tmp, b"*\n", Access::Default);
            let linked = match &made {
                Ok(()) => fs.hard_link(&tmp, &file),
                Err(e) => Err(e.clone()),
            };
            // What is at the temporary name is this call's when its create succeeded, or failed some
            // way other than "taken" (the port says a failed create "may exist"). When the create
            // was refused because the name is taken, whatever is there is someone else's: the
            // look above can be a moment out of date, and that file is never removed.
            let ours = made
                .as_ref()
                .err()
                .is_none_or(|e| e.kind() != FsErrorKind::AlreadyExists);
            if ours && fs.remove_file(&tmp).is_err() && fs.metadata(&tmp).is_ok() {
                left.files.push(tmp);
            }
            match linked {
                Ok(()) => left.ignore_created = Some(file.clone()),
                // The name is taken: another program's file, or a link; the read below decides.
                Err(e) if e.kind() == FsErrorKind::AlreadyExists && made.is_ok() => {}
                Err(_) => {
                    return Err(not_created(
                        "the temporary file or its hard link could not be made: no permission, or a filesystem without hard links",
                    ));
                }
            }
        }
        Err(_) => return Err(unreadable()),
    }
    let content = fs.read(&file).map_err(|_| unreadable())?;
    judge(fs, parley, &file, &content)
}

/// Judges the ignore file's content, once it has been read: not a link, a line `*`, no negation
/// that can match `receipts`.
fn judge<F: Filesystem>(
    fs: &F,
    parley: &str,
    file: &str,
    content: &[u8],
) -> Result<(), Box<Relocation>> {
    use RelocationCause as Why;
    let unreadable = || {
        Relocation::new(
            Why::IgnoreFileUnreadable,
            format!(
                "{file} could not be read (a directory, a link that does not resolve, or no permission)"
            ),
            "make .parley-vous/.gitignore a readable file consisting of *",
            Some(file),
        )
    };
    // Git does not read a `.gitignore` that is a symbolic link, so a link, whatever it points to, is
    // never the writer's own. The port has no `lstat`; a file that is not at its own canonical name
    // is a link (or is reached through one, which the canonical parent accounts for).
    let own = fs
        .canonicalize(parley)
        .map(|p| join(&p, ".gitignore"))
        .map_err(|_| unreadable())?;
    if fs.canonicalize(file).map_err(|_| unreadable())? != own {
        return Err(Relocation::new(
            Why::IgnoreFileLink,
            format!(
                "{file} is a symbolic link, which git does not read as a .gitignore, so it cannot be relied on to keep receipts out of git add"
            ),
            "replace .parley-vous/.gitignore with a regular file consisting of *",
            Some(file),
        ));
    }
    let user = |cause, why: String| {
        Relocation::new(
            cause,
            format!("{why}, so it is a user's file and was left alone"),
            FIX_IGNORE,
            Some(file),
        )
    };
    match ignore_verdict(content) {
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

/// Why the repository location took no receipt.
enum RepoMiss {
    /// It cannot be used: the state location is tried, and this says why.
    Relocate(Box<Relocation>),
    /// Evidence in it holds the run id: no location is tried with that id.
    Held(String),
    /// The id is retired there (its create failed, or the receipt it made there could not be
    /// listed past or taken back): a fresh id goes to the state location, for this reason.
    NotCreated(String, Box<Relocation>),
}

impl From<Box<Relocation>> for RepoMiss {
    fn from(relocation: Box<Relocation>) -> Self {
        Self::Relocate(relocation)
    }
}

/// Tries the repository location: `Ok` when the receipt is created there, else why not.
fn try_repo<F: Filesystem>(
    fs: &mut F,
    cwd: &str,
    run: &str,
    secrets: &SecretSet,
    left: &mut Leftovers,
) -> Result<Place, RepoMiss> {
    use RelocationCause as Why;
    let parley = join(cwd, ".parley-vous");
    let repo_dir = join(&parley, "receipts");
    let repo_path = join(&repo_dir, &format!("{run}.jsonl"));
    // Every name this run puts on disk there, not only the receipt's.
    let names = [
        repo_path.as_str(),
        &join(&parley, ".gitignore"),
        &join(&parley, &format!(".gitignore.{run}.tmp")),
    ];
    if names.iter().any(|name| secrets.occurs_in(name)) {
        return Err(Relocation::new(
            Why::SecretInPath,
            String::from(
                "a file the writer would create under the working directory would have a name carrying a declared secret value",
            ),
            "run from a directory whose path does not contain the secret",
            None,
        )
        .into());
    }
    hygiene(fs, &parley, run, left)?;
    if fs.create_dir_all(&repo_dir, Access::Default).is_err() {
        return Err(Relocation::new(
            Why::ReceiptDirUnusable,
            format!(
                "{repo_dir} could not be used as a directory (a link that does not resolve, or no permission)"
            ),
            "make .parley-vous/receipts a writable directory",
            Some(&repo_dir),
        )
        .into());
    }
    let (handle, repo_dir) = match create_receipt(fs, &repo_dir, &repo_path, left, secrets) {
        Ok(placed) => placed,
        Err(Unmade::Held) => return Err(RepoMiss::Held(repo_dir)),
        Err(Unmade::Retired) => {
            let why = Relocation::new(
                Why::ReceiptNotCreated,
                format!(
                    "{repo_path} could not be created (no permission, or a host error), so run id {run} is retired"
                ),
                "make .parley-vous/receipts writable",
                Some(&repo_dir),
            );
            return Err(RepoMiss::NotCreated(repo_dir, why));
        }
        Err(Unmade::UnlistedLeft) => {
            let why = Relocation::new(
                Why::ReceiptDirUnlisted,
                format!(
                    "{repo_dir} could not be listed, and the receipt made there could not be shown gone, so run id {run} is retired"
                ),
                "make .parley-vous/receipts readable",
                Some(&repo_dir),
            );
            return Err(RepoMiss::NotCreated(repo_dir, why));
        }
        // Every other way the receipt directory failed shows nothing about what it holds, so the
        // id is retired there too and never placed in the state location.
        Err(Unmade::Failed) => {
            let why = Relocation::new(
                Why::ReceiptDirUnusable,
                format!(
                    "{repo_dir} could not be held open as a directory (a host error), so run id {run} is retired"
                ),
                "make .parley-vous/receipts a usable directory",
                Some(&repo_dir),
            );
            return Err(RepoMiss::NotCreated(repo_dir, why));
        }
        Err(Unmade::Unlisted) => {
            let why = Relocation::new(
                Why::ReceiptDirUnlisted,
                format!(
                    "{repo_dir} could not be listed, so run id {run} could not be shown free of a sidecar directory or a receipt set aside that already holds it, and is retired"
                ),
                "make .parley-vous/receipts readable",
                Some(&repo_dir),
            );
            return Err(RepoMiss::NotCreated(repo_dir, why));
        }
    };
    Ok(Place {
        kind: Where::Repo,
        path: join(&repo_dir, &format!("{run}.jsonl")),
        dir: repo_dir,
        relocated: None,
        left_behind: Vec::new(),
        ignore_created: None,
        handle,
    })
}

/// Creates the directory `dir` and, in it, the receipt, empty.
fn reserve<F: Filesystem>(
    fs: &mut F,
    dir: &str,
    path: &str,
    left: &mut Leftovers,
    secrets: &SecretSet,
) -> Result<(Option<DirHandle>, String), Unmade> {
    fs.create_dir_all(dir, Access::Default)
        .map_err(|_| Unmade::Failed)?;
    create_receipt(fs, dir, path, left, secrets)
}

/// The outcome of an id retired in the state directory `dir`: why, for the run's failure if no id
/// is ever placed, with what may remain.
fn state_retired(
    unmade: Unmade,
    dir: String,
    path: &str,
    run: &str,
    left: Leftovers,
    repo: &Relocation,
) -> NotPlaced {
    // Both causes, as for any placement that found neither location usable.
    let state = if unmade == Unmade::Retired {
        format!(
            "{path} could not be created (no space, no permission, or a host error), so run id {run} is retired"
        )
    } else {
        format!(
            "{dir} could not be listed, and the receipt made there could not be shown gone, so run id {run} is retired"
        )
    };
    NotPlaced::Retired {
        dir,
        failure: Box::new(both_failed(
            repo,
            &state,
            "make the state directory writable and readable, or set XDG_STATE_HOME to one that is",
        )),
        left_behind: left.files,
        ignore_created: left.ignore_created,
    }
}

/// Placement's failure when the working directory is not known.
fn no_working_directory() -> NotPlaced {
    NotPlaced::Failed(
        StartupFailure {
            code: StartupCode::ReceiptUnwritable,
            problem: String::from(
                "No writable receipt location: the working directory is not known",
            ),
            remedy: String::from("run from a directory that exists"),
        },
        Vec::new(),
    )
}

/// The startup failure when neither location can be used: it says what stopped each.
fn both_failed(repo: &Relocation, state: &str, state_fix: &str) -> StartupFailure {
    StartupFailure {
        code: StartupCode::ReceiptUnwritable,
        problem: format!("No writable receipt location: {}; and {state}", repo.why),
        remedy: format!("{}; or {state_fix}", repo.fix),
    }
}

/// Why [`place_new`] placed no receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NotPlaced {
    /// Evidence in the receipt directory `dir` already holds the run id, or a receipt of it this
    /// placement made there may remain: the id is not used anywhere, and a fresh id may be placed.
    Held {
        /// The directory, normalised.
        dir: String,
        /// Paths that may remain after this attempt, whose owner may not be known, as
        /// [`Place::left_behind`]: the run that places a fresh id reports them with its own.
        left_behind: Vec<String>,
        /// The ignore file this attempt created, as [`Place::ignore_created`]: the run that
        /// places a fresh id finds it there and declares it all the same.
        ignore_created: Option<String>,
    },
    /// The receipt could not be created in the repository location: the id is retired, and a
    /// fresh id goes straight to the state location, explained by `relocation`
    /// ([`place_new`]'s `skip_repo`).
    NotCreated {
        /// The repository receipt directory, normalised.
        dir: String,
        /// Why the repository location took no receipt.
        relocation: Box<Relocation>,
        /// Paths that may remain, as in [`NotPlaced::Held`].
        left_behind: Vec<String>,
        /// The ignore file this attempt created, as in [`NotPlaced::Held`].
        ignore_created: Option<String>,
    },
    /// The receipt could not be made in the state directory `dir` (its create failed, or it could
    /// not be listed past and not taken back): the id is retired, and a fresh id may be placed.
    /// `failure` says why, for the run's failure if no id is ever placed.
    Retired {
        /// The directory, normalised.
        dir: String,
        /// Why the id was retired there.
        failure: Box<StartupFailure>,
        /// Paths that may remain, as in [`NotPlaced::Held`].
        left_behind: Vec<String>,
        /// The ignore file this attempt created, as in [`NotPlaced::Held`].
        ignore_created: Option<String>,
    },
    /// No location can be used. The paths may remain, and their owner may not be known.
    Failed(StartupFailure, Vec<String>),
}

/// The startup failure for a run id that evidence in `dir` already holds.
pub(crate) fn held_failure(run: &str, dir: &str, remedy: &str) -> StartupFailure {
    StartupFailure {
        code: StartupCode::ReceiptUnwritable,
        problem: format!(
            "Run id {run} could not be placed: {dir} already holds evidence of a run with that id (a receipt, a sidecar directory or a receipt retention set aside), or a receipt of it this writer made there could not be shown gone"
        ),
        remedy: String::from(remedy),
    }
}

/// Chooses the receipt's location and creates the receipt there, empty (spec §5, §3.1).
///
/// The repository location is `.parley-vous/receipts/<run>.jsonl` under the initial working
/// directory; it is used when its ignore file is the writer's (§5.2), no name the writer would
/// create there carries a declared secret and everything can be created. Otherwise the state
/// location, keyed as §5 says, is tried, and [`Place::relocated`] says why the repository one was
/// not used: every fallback has a [`Relocation`], whatever the cause.
///
/// # Errors
///
/// [`StartupFailure`] with `startup.secret_in_path` when the state location's path carries a
/// declared secret, and with `startup.receipt_unwritable` when it cannot be created, or has no
/// base (no usable `XDG_STATE_HOME` and no home directory), or the working directory is unknown.
/// The failure names the repository cause and the state cause, and any path that may remain after
/// it (whose owner may not be known: a caller must not delete it). A run id that evidence in the directory the receipt would go to
/// already holds (a receipt, a sidecar directory, a receipt retention set aside) is refused with
/// `startup.receipt_unwritable`, and no other location is tried with it: a run started with
/// [`reserve_run`](crate::write::reserve_run) picks a fresh id instead.
///
/// On a host that holds directories open the returned [`Place`] holds the receipt's directory
/// open ([`Place::handle`]), for a run that goes on to use it. A caller that does not start a run
/// calls [`Place::release`] when it is done with the placement.
pub fn place_receipt<F: Filesystem, E: Environment>(
    fs: &mut F,
    env: &E,
    run: &RunId,
    secrets: &SecretSet,
) -> Result<Place, StartupFailure> {
    place_new(fs, env, run, secrets, None).map_err(|not| {
        let (mut failure, left) = match not {
            NotPlaced::Held {
                dir, left_behind, ..
            } => (
                held_failure(run.as_str(), &dir, "choose another run id"),
                left_behind,
            ),
            NotPlaced::NotCreated {
                relocation,
                left_behind,
                ..
            } => (
                StartupFailure {
                    code: StartupCode::ReceiptUnwritable,
                    problem: format!(
                        "Run id {run} could not be placed: it is retired and placed nowhere else ({})",
                        relocation.why,
                        run = run.as_str()
                    ),
                    remedy: format!("{}, or choose another run id", relocation.fix),
                },
                left_behind,
            ),
            NotPlaced::Retired {
                failure,
                left_behind,
                ..
            } => (*failure, left_behind),
            NotPlaced::Failed(failure, left_behind) => (failure, left_behind),
        };
        // This call returns no place to report them in, so the paths that may remain are named in
        // what the failure says. Their owner may not be known.
        if !left.is_empty() {
            failure.problem = format!(
                "{}; these may remain, and may not be this writer's: {}",
                failure.problem,
                left.join(", ")
            );
        }
        failure
    })
}

/// [`place_receipt`], telling a run id that evidence already holds from a location that cannot
/// be used, so the caller can try a fresh id.
pub(crate) fn place_new<F: Filesystem, E: Environment>(
    fs: &mut F,
    env: &E,
    run: &RunId,
    secrets: &SecretSet,
    skip_repo: Option<&Relocation>,
) -> Result<Place, NotPlaced> {
    // A `RunId` is never the placeholder, which is no run's id (spec §3.2), and always a safe
    // file name: this is the one boundary every receipt passes.
    let run = run.as_str();
    let cwd = resolve_cwd(env, None).map_err(|_| no_working_directory())?;
    let mut left = Leftovers::default();
    // A repository location where a create already failed is not tried again in this start: a
    // fresh id goes straight to the state location, for the same reason.
    let relocation = match skip_repo {
        Some(relocation) => Box::new(relocation.clone()),
        None => match try_repo(fs, &cwd, run, secrets, &mut left) {
            Ok(mut place) => {
                place.left_behind = left.files;
                place.ignore_created = left.ignore_created;
                return Ok(place);
            }
            Err(RepoMiss::Relocate(relocation)) => relocation,
            Err(RepoMiss::Held(dir)) => return Err(left.held(dir)),
            Err(RepoMiss::NotCreated(dir, relocation)) => {
                return Err(NotPlaced::NotCreated {
                    dir,
                    relocation,
                    left_behind: left.files,
                    ignore_created: left.ignore_created,
                });
            }
        },
    };
    let Ok(Some(state_dir)) = state_receipt_dir(&*fs, env, Some(&cwd)) else {
        return Err(NotPlaced::Failed(
            both_failed(
                &relocation,
                "there is no state directory (XDG_STATE_HOME is not set to an absolute path and there is no home directory)",
                "set XDG_STATE_HOME to an absolute path or set HOME",
            ),
            left.files,
        ));
    };
    let state_path = join(&state_dir, &format!("{run}.jsonl"));
    if secrets.occurs_in(&state_path) {
        return Err(NotPlaced::Failed(
            StartupFailure {
                code: StartupCode::SecretInPath,
                problem: String::from(
                    "every receipt location this writer can choose has a path carrying a declared secret value; no receipt path can be printed without disclosing it",
                ),
                remedy: String::from(
                    "set XDG_STATE_HOME to an absolute path that does not contain the secret, or do not pass that value as a declared secret",
                ),
            },
            left.files,
        ));
    }
    let (handle, state_dir) = match reserve(fs, &state_dir, &state_path, &mut left, secrets) {
        Ok(placed) => placed,
        Err(Unmade::Held) => return Err(left.held(state_dir)),
        // An id retired here is redrawn, and the reason is kept for the run's failure.
        Err(unmade @ (Unmade::Retired | Unmade::UnlistedLeft)) => {
            return Err(state_retired(
                unmade,
                state_dir,
                &state_path,
                run,
                left,
                &relocation,
            ));
        }
        Err(Unmade::Unlisted) => {
            return Err(NotPlaced::Failed(
                both_failed(
                    &relocation,
                    "the state directory could not be listed, so the run id could not be shown free of evidence that already holds it",
                    "make the state directory readable or set XDG_STATE_HOME to a readable absolute path",
                ),
                left.files,
            ));
        }
        Err(Unmade::Failed) => {
            return Err(NotPlaced::Failed(
                both_failed(
                    &relocation,
                    "the state directory could not be made (no permission, or a link that does not resolve)",
                    "make the state directory writable or set XDG_STATE_HOME to a writable absolute path",
                ),
                left.files,
            ));
        }
    };
    Ok(Place {
        kind: Where::State,
        path: join(&state_dir, &format!("{run}.jsonl")),
        dir: state_dir,
        relocated: Some(*relocation),
        left_behind: left.files,
        ignore_created: left.ignore_created,
        handle,
    })
}
