//! This module owns the declared inputs of a run (spec §2.2): digesting each by its bytes, the
//! record of what the program read, and the one `receipt.inputs` record that settles them.
//!
//! - [`digest_input`] digests one declared input: a file by its bytes, a `tree` (or any directory)
//!   by [`digest_tree`], a `stdin` input by the bytes the program supplied. An input that cannot
//!   be read has an `error` code and no digest: `input.unreadable`, or `input.unread` for a
//!   `stdin` input nobody supplied.
//! - [`digest_tree`] is SHA-256 over `relative-path NUL file-digest LF` for every regular file,
//!   where:
//!   - **Order.** All entries are sorted by their full scrubbed relative paths by UTF-16 code
//!     unit (the port promises no order, so the core sorts what it found), and entries whose
//!     scrubbed paths are equal by their content digest, so the order never depends on a secret.
//!     Because `.` (0x002E) is below `/` (0x002F), `a.txt` comes before `a/x`, and directories
//!     `1111/` and `2222/` that both scrub to `[redacted]/` have their entries interleaved
//!     (`[redacted]/a`, `[redacted]/b`, `[redacted]/z`). The order is pinned by a literal digest
//!     and by a test of the interleaving.
//!   - **Skipped.** A directory named `.parley-vous`, at any depth (a regular file of that name is
//!     content), and every path under an `exclude` entry, normalised to root-relative spelling
//!     (redundant `.` segments and repeated or trailing `/` removed) with a directory-prefix
//!     boundary check. A `.parley` directory is content.
//!   - **Names are redacted.** The relative paths in the preimage have every declared secret
//!     replaced as the descriptors' paths do, so the digest is over scrubbed names.
//!   - **No links.** A symbolic link inside a tree makes the whole tree unreadable (no digest, so
//!     no `inv`). A link's target may be a credential the exclusions name, and the port cannot
//!     tell the core where it leads without following it; spec §2.2 says a program that cannot
//!     establish the exclusion MUST omit `inv`. (The root a tool declares may itself be a link.)
//!     Nesting deeper than [`MAX_TREE_DEPTH`] is unreadable too.
//!   - **Read through one handle.** The tree is opened once
//!     ([`Filesystem::open_dir_to_read`]) and every entry is listed, looked at and read beneath
//!     that handle with no link followed, so an entry replaced by a link after it was looked at
//!     is refused at its read, not followed. A host that cannot hold a directory open has no
//!     tree digest, and so no `inv`.
//! - [`Inputs`] is the run's record of its declared inputs: [`Inputs::supply`] gives the bytes of
//!   one the writer cannot read (standard input), [`Inputs::read_input`] reads a declared file and
//!   records the digest of the bytes returned, whatever happens to the file afterwards (a tool that
//!   edits in place), [`Inputs::unreadable`] says the program could not read one, and
//!   [`Inputs::settle`] digests whatever is left and gives the `receipt.inputs` record and `inv`.
//!   The last of `supply`, `read_input` and `unreadable` for a path is the record. After
//!   [`Inputs::settle`] each is refused.
//!
//! # A declared file left to settlement
//!
//! Today [`Inputs::settle`] digests a declared file that was not read through
//! [`Inputs::read_input`], supplied or marked unreadable as it is at settlement, and says nothing.
//! If the program read the file by its own means and something rewrote it before settlement, the
//! digest and `inv` describe bytes the program did not read.
//!
//! **The warning** (flyingrobots/parley-vous#333, the owner's decision of 2026-12-04 on #141).
//! [`Inputs::settle`] gives one [`INPUT_DIGESTED_AT_END`] warning ([`Settled::warnings`]) for each
//! declared file it digested itself: one the program neither read through [`Inputs::read_input`],
//! supplied, nor marked unreadable. A fallback read that fails gets only the existing
//! [`INPUT_UNREADABLE`] error and no warning, since no digest stands for unread bytes. Standard
//! input has its own rule ([`INPUT_UNREAD`] with no `inv`), and a `tree` input is out of scope.
//!
//! **The opt-outs.** A tool that means a file to be digested at settlement says so:
//!
//! - **Declared** ([`DeclaredInput::digest_at_end`]): recoverable from the tool's declaration, so
//!   no warning at all.
//! - **At run time** ([`Inputs::digest_at_end`]): not recoverable from the record, so the warning
//!   stays in the receipt and is kept off the console ([`InputWarning::console`] is false; the
//!   caller writes it with [`Run::emit_receipt_warning`](crate::write::Run::emit_receipt_warning),
//!   spec §1.2's receipt-only exception).
//!
//! No new version of `receipt.inputs` or `receipt.head` is needed. The thin TypeScript and Python
//! APIs will expose the opt-outs and pass the warning through, deciding nothing themselves, once
//! they run on the core (flyingrobots/parley-vous#243, flyingrobots/parley-vous#218).
//!
//! The options rejected:
//!
//! - **Silent**, as today: such a receipt cannot be told apart from one whose digest follows the
//!   read.
//! - **Provenance on the descriptor**: it needs new versions of `receipt.inputs` and
//!   `receipt.head`, and cannot be undone once released.
//! - **Refuse**: it breaks tools that rely on the default path, among them footprint and
//!   taskalisk.
//!
//! What a digest proves, warning or not:
//!
//! - A digest taken at settlement (an end-of-handler digest) describes the bytes sampled at that
//!   moment, not necessarily the bytes the tool or a subprocess consumed earlier.
//! - [`Inputs::read_input`] establishes which bytes the helper returned, not whether the
//!   application used them.
//! - The absence of a warning is not proof of consumption.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use serde_json::{Map, Value};

use crate::digest::sha256_hex;
use crate::location::normalise;
use crate::messages::{InputDescriptor, ReceiptInputs, SchemaRef, Warning as WarningMessage};
use crate::port::{DirHandle, EntryKind, Filesystem, FsError, FsErrorKind};
use crate::write::inv::{INV_DERIVATION, Question, scrub_descriptors};
use crate::write::outputs::CompletenessClaim;
use crate::write::record::Record;
use crate::write::refusal::Refusal;
use crate::write::secrets::SecretSet;

/// The code recorded for a declared input the program could not read, when it gives none.
pub const INPUT_UNREADABLE: &str = "input.unreadable";

/// The code recorded for a `stdin` input nobody supplied.
pub const INPUT_UNREAD: &str = "input.unread";

/// The code of the warning about a declared file the writer digested itself at settlement: the
/// program neither read it through [`Inputs::read_input`], supplied it, nor marked it unreadable,
/// and did not opt it out (flyingrobots/parley-vous#333, the owner's decision on #141).
pub const INPUT_DIGESTED_AT_END: &str = "input.digested_at_end";

/// The deepest directory nesting [`digest_tree`] follows: a directory this many levels below the
/// root is walked, and a tree with one deeper is unreadable.
pub const MAX_TREE_DEPTH: usize = 256;

/// The name of a directory every tree digest skips: the protocol's own state (spec §5).
const STATE_DIRECTORY: &str = ".parley-vous";

/// A declared input of the run: where it is, what it is for and, for a `tree`, what to leave out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredInput {
    /// The input's path (relative to the run's working directory, or absolute), or `-` for
    /// standard input.
    pub path: String,
    /// What it is for: `stdin`, `tree`, or another role the tool names.
    pub role: Option<String>,
    /// Paths under a `tree` input, relative to it, left out of its digest, such as a credential
    /// file (spec §2.2: a secret source is not an input).
    pub exclude: Vec<String>,
    /// The tool declares that this file is meant to be digested at settlement (its intentional
    /// acquisition policy), so no [`INPUT_DIGESTED_AT_END`] warning is given for it. Declared with
    /// the input, it is recoverable from the tool's declaration; [`Inputs::digest_at_end`] is the
    /// run-time opt-out, which is not.
    pub digest_at_end: bool,
}

/// Why an operation on the declared inputs was refused. None carries a path or a secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputError {
    /// The path is not a declared input of this run.
    NotDeclared,
    /// The input has the role `stdin`: supply its bytes with [`Inputs::supply`].
    IsStdin,
    /// The input has the role `tree`: it is digested through its directory, so it is neither read
    /// with [`Inputs::read_input`] nor supplied with [`Inputs::supply`].
    IsTree,
    /// The inputs are settled; a record can no longer change.
    Settled,
    /// The code is not two or more dot-separated lowercase segments (spec §6).
    BadCode,
    /// Two declarations share a path, so an observation of one could be taken for the other.
    Ambiguous,
    /// The file could not be read; the input is recorded unreadable.
    Read(FsErrorKind),
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotDeclared => f.write_str("the path is not a declared input of this run"),
            Self::IsStdin => f.write_str("a stdin input is supplied, not read"),
            Self::IsTree => f.write_str("a tree input is digested, not read or supplied"),
            Self::Settled => f.write_str("the inputs are already settled (spec §2.2)"),
            Self::Ambiguous => f.write_str("two declared inputs share a path"),
            Self::BadCode => f.write_str(
                "the code is not two or more dot-separated lowercase segments (spec §6)",
            ),
            Self::Read(error) => write!(f, "the input could not be read ({error:?})"),
        }
    }
}

impl core::error::Error for InputError {}

/// The input's descriptor, without a digest or an error.
fn base(declared: &DeclaredInput) -> InputDescriptor {
    InputDescriptor {
        path: declared.path.clone(),
        role: declared.role.clone(),
        sha256: None,
        error: None,
        from: None,
        origin: None,
        extra: Map::new(),
    }
}

fn with_digest(declared: &DeclaredInput, digest: String) -> InputDescriptor {
    InputDescriptor {
        sha256: Some(digest),
        ..base(declared)
    }
}

fn with_error(declared: &DeclaredInput, code: &str) -> InputDescriptor {
    InputDescriptor {
        error: Some(String::from(code)),
        ..base(declared)
    }
}

/// Digests one declared input by its bytes. A relative path is resolved against `cwd`; an
/// absolute one stands. `supplied` is the bytes the program handed over for it; a `tree` is never
/// digested from them, only through its directory with its `exclude` applied ([`digest_tree`]).
///
/// An input that cannot be read has an `error` and no `sha256`.
pub fn digest_input(
    fs: &mut impl Filesystem,
    cwd: &str,
    declared: &DeclaredInput,
    supplied: Option<&[u8]>,
    secrets: &SecretSet,
) -> InputDescriptor {
    let is_stdin = declared.role.as_deref() == Some("stdin");
    let is_tree = declared.role.as_deref() == Some("tree");
    if let Some(bytes) = supplied.filter(|_| !is_tree) {
        return with_digest(declared, sha256_hex(bytes));
    }
    if is_stdin {
        return with_error(declared, INPUT_UNREAD);
    }
    match digest_path(fs, cwd, declared, secrets).0 {
        Some(digest) => with_digest(declared, digest),
        None => with_error(declared, INPUT_UNREADABLE),
    }
}

/// The digest of a declared path, and the kind of entry it was when looked at.
fn digest_path(
    fs: &mut impl Filesystem,
    cwd: &str,
    declared: &DeclaredInput,
    secrets: &SecretSet,
) -> (Option<String>, Option<EntryKind>) {
    let Ok(path) = normalise(cwd, &declared.path) else {
        return (None, None);
    };
    let Ok(kind) = fs.metadata(&path).map(|m| m.kind()) else {
        return (None, None);
    };
    let tree = declared.role.as_deref() == Some("tree");
    let digest = match kind {
        EntryKind::Directory => digest_tree(fs, &path, &declared.exclude, secrets).ok(),
        // A `tree` that is a file is not a tree.
        EntryKind::File if !tree => fs.read(&path).ok().map(|bytes| sha256_hex(&bytes)),
        EntryKind::File | EntryKind::Other => None,
    };
    (digest, Some(kind))
}

/// Normalise a relative `exclude` entry to the root-relative spelling the walk produces:
/// strip redundant `.` segments and repeated or trailing `/`.
fn normalise_exclude(entry: &str) -> Option<String> {
    if entry.starts_with('/') {
        return None;
    }
    let mut parts = Vec::new();
    for segment in entry.split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        parts.push(segment);
    }
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// Whether `relative` is one of `exclude`, or under one.
fn excluded(relative: &str, exclude: &[String]) -> bool {
    exclude.iter().any(|raw| {
        normalise_exclude(raw).is_some_and(|entry| {
            relative == entry
                || relative
                    .strip_prefix(&entry)
                    .is_some_and(|rest| rest.starts_with('/'))
        })
    })
}

/// The digest of the directory at `root`: SHA-256, as 64 lowercase hexadecimal digits, over
/// `name NUL file-digest LF` for every regular file under it, where `name` is the path relative
/// to `root` with every declared secret replaced (as a descriptor's path is) and the lines are in
/// the order of those scrubbed names.
///
/// - **Order.** All entries are sorted by their full scrubbed relative paths by UTF-16 code unit,
///   and entries whose scrubbed paths are equal by their content digest, so the order never
///   depends on a secret. Because `.` (0x002E) is below `/` (0x002F), `a.txt` comes before `a/x`,
///   and directories `1111/` and `2222/` that both scrub to `[redacted]/` have their entries
///   interleaved (`[redacted]/a`, `[redacted]/b`, `[redacted]/z`).
/// - **Skipped.** A directory named `.parley-vous` at any depth (a regular file of that name is
///   content), and every path under an `exclude` entry (relative to `root`, normalised to
///   root-relative spelling with redundant `.` segments and repeated or trailing `/` removed,
///   matched on a directory-prefix boundary).
/// - **Links.** A symbolic link inside the tree, to a file or a directory, makes the tree
///   unreadable: no digest, so no `inv`. The declared `root` itself may be a link. A directory
///   nested deeper than [`MAX_TREE_DEPTH`] is unreadable too.
/// - **One handle.** `root` is opened with [`Filesystem::open_dir_to_read`], and every entry is
///   listed, looked at and read beneath it ([`Filesystem::list_dir_in`],
///   [`Filesystem::metadata_in`], [`Filesystem::read_in`]) with no link followed, so an entry
///   replaced by a link after it was looked at is refused, not followed. The handle is closed
///   before this returns.
///
/// # Errors
///
/// The port's error when the root cannot be opened to read (a host that cannot hold a directory
/// open refuses) or an entry cannot be listed, inspected or read; [`FsError`] of kind `Other`
/// when the tree holds a symbolic link or nests too deep. One unreadable entry makes the whole
/// tree unreadable.
pub fn digest_tree(
    fs: &mut impl Filesystem,
    root: &str,
    exclude: &[String],
    secrets: &SecretSet,
) -> Result<String, FsError> {
    // Every entry is listed, looked at and read through one handle to the root, with no link
    // followed beneath it: an entry that becomes a link after it was looked at is refused when it
    // is read, never followed (spec §2.2: a credential's contents never reach the digest).
    let held = fs.open_dir_to_read(root)?;
    let mut entries: Vec<(Vec<u16>, String, String)> = Vec::new();
    let walked = walk(
        fs,
        &Tree {
            held,
            exclude,
            secrets,
        },
        "",
        0,
        &mut entries,
    );
    fs.close_dir(held);
    walked?;
    // The order is a function of the scrubbed full relative paths and the contents alone, never
    // of a secret: UTF-16 code units of the full scrubbed path, and entries whose scrubbed paths
    // are equal by their content digest. The port's own order, which it does not promise, plays no
    // part.
    entries.sort();
    let mut preimage: Vec<u8> = Vec::new();
    for (_, named, content) in &entries {
        preimage.extend_from_slice(named.as_bytes());
        preimage.push(0);
        preimage.extend_from_slice(content.as_bytes());
        preimage.push(b'\n');
    }
    Ok(sha256_hex(&preimage))
}

/// What a walk of one tree holds throughout.
struct Tree<'a> {
    held: DirHandle,
    exclude: &'a [String],
    secrets: &'a SecretSet,
}

fn link_in_tree() -> FsError {
    FsError::new(
        FsErrorKind::Other,
        String::from("a symbolic link inside a tree"),
    )
}

/// Adds every regular file under `relative` (the root when empty) to `entries`: its name as the
/// preimage holds it (declared secrets replaced, as the descriptors' paths are: a name that holds
/// one would otherwise let a reader test guesses against the digest), the sort key of that name,
/// and its content digest.
fn walk(
    fs: &impl Filesystem,
    tree: &Tree<'_>,
    relative: &str,
    depth: usize,
    entries: &mut Vec<(Vec<u16>, String, String)>,
) -> Result<(), FsError> {
    // No link is followed beneath the root, so no directory can repeat; only depth is bounded.
    if depth > MAX_TREE_DEPTH {
        return Err(FsError::new(
            FsErrorKind::Other,
            String::from("a tree nested too deep"),
        ));
    }
    // The port promises no order, and none is used: `digest_tree` sorts what is found.
    for name in fs.list_dir_in(tree.held, relative)? {
        let name_relative = if relative.is_empty() {
            name.clone()
        } else {
            alloc::format!("{relative}/{name}")
        };
        if excluded(&name_relative, tree.exclude) {
            continue;
        }
        // `metadata_in` does not follow a link: it reports one as itself (`is_link`).
        let entry = fs.metadata_in(tree.held, &name_relative)?;
        match entry.kind() {
            EntryKind::Directory if name == STATE_DIRECTORY => {}
            EntryKind::Directory => walk(fs, tree, &name_relative, depth + 1, entries)?,
            EntryKind::File => {
                // Read beneath the handle with no link followed: a file replaced by a link since
                // it was looked at is refused here.
                let bytes = fs.read_in(tree.held, &name_relative)?;
                let named = tree
                    .secrets
                    .replace(&name_relative)
                    .unwrap_or_else(|| name_relative.clone());
                let key = named.encode_utf16().collect();
                entries.push((key, named, sha256_hex(&bytes)));
            }
            // A link is not followed, and not digested: its target is not known to lie outside
            // the excluded paths, and spec §2.2 has a program that cannot establish the exclusion
            // of a credential omit `inv`. `metadata_in` says which entries are links, from the
            // held directory alone: no path lookup, which could follow a renamed or retargeted
            // root elsewhere. A device, socket or pipe is skipped unread.
            EntryKind::Other if entry.is_link() => return Err(link_in_tree()),
            EntryKind::Other => {}
        }
    }
    Ok(())
}

/// What the program has told the writer about each declared input, and the record that settles
/// them (see the module documentation).
pub struct Inputs {
    cwd: String,
    declared: Vec<DeclaredInput>,
    secrets: SecretSet,
    supplied: BTreeMap<String, Vec<u8>>,
    read: BTreeMap<String, String>,
    unread: BTreeMap<String, String>,
    /// Paths the program opted out at run time ([`Inputs::digest_at_end`]).
    at_end: BTreeSet<String>,
    /// Paths the caller told the writer are unbound (RFC 0001 OG-04): no `inv` is emitted.
    unbound: BTreeSet<String>,
    /// Whether the caller told the writer a secret dependency cannot be committed (OG-04).
    uncommittable_secret: bool,
    settled: bool,
}

impl fmt::Debug for Inputs {
    /// Counts what it holds; the paths, bytes and secrets are the tool's.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Inputs")
            .field("declared", &self.declared.len())
            .field("settled", &self.settled)
            .finish_non_exhaustive()
    }
}

/// The result of settling the inputs: the redacted descriptors, `inv` when it can be known, and
/// the [`INPUT_DIGESTED_AT_END`] warnings.
pub struct Settled {
    inputs: Vec<InputDescriptor>,
    inv: Option<String>,
    warnings: Vec<InputWarning>,
    /// The places in the record where settlement replaced a declared secret.
    redacted: Vec<String>,
}

impl fmt::Debug for Settled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Settled")
            .field("inputs", &self.inputs.len())
            .field("inv", &self.inv.is_some())
            .field("warnings", &self.warnings.len())
            .field("redacted", &self.redacted.len())
            .finish()
    }
}

/// A warning settlement gives about a declared file it digested itself (flyingrobots/parley-vous#333).
/// The caller writes it: with [`Run::emit`](crate::write::Run::emit) on standard error and the
/// receipt when [`InputWarning::console`] is true, otherwise with
/// [`Run::emit_receipt_warning`](crate::write::Run::emit_receipt_warning) to the receipt alone
/// (spec §1.2).
pub struct InputWarning {
    record: Record,
    console: bool,
}

impl fmt::Debug for InputWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InputWarning")
            .field("console", &self.console)
            .finish_non_exhaustive()
    }
}

impl InputWarning {
    /// The `warning` record, its path redacted as the descriptor's is.
    pub fn record(&self) -> &Record {
        &self.record
    }

    /// Whether it goes to the console (standard error) as well as the receipt: false when the
    /// program opted the input out at run time, which the receipt alone records.
    pub fn console(&self) -> bool {
        self.console
    }
}

/// The warning for the declared file whose path, as the receipt carries it, is `path`. When
/// `redacted`, the path had a declared secret replaced, and the warning's `/problem` is marked so
/// the line that carries it records that replacement (§5.3).
fn digested_at_end(
    path: &str,
    console: bool,
    redacted: bool,
    secrets: &SecretSet,
) -> Result<InputWarning, Refusal> {
    // The fixed words are scrubbed here with settlement's secrets, as the path was, so the whole
    // problem holds no secret outside a marker and a writer keeps it as it is (a secret `red` in
    // "declared" is replaced here, once).
    let mut changed = redacted;
    let mut scrub = |text: &str| match secrets.replace(text) {
        Some(replaced) => {
            changed = true;
            replaced
        }
        None => String::from(text),
    };
    let before = scrub("the declared input ");
    let after = scrub(
        " was not read through the writer, supplied or marked unreadable, so the writer digested it at settlement: the digest and inv describe its bytes at that moment, not necessarily the bytes the program read",
    );
    let mut members = Map::new();
    members.insert(
        String::from("event"),
        Value::String(String::from("warning")),
    );
    members.insert(
        String::from("code"),
        Value::String(String::from(INPUT_DIGESTED_AT_END)),
    );
    members.insert(
        String::from("problem"),
        Value::String(alloc::format!("{before}{path}{after}")),
    );
    members.insert(
        String::from("remedy"),
        Value::String(String::from(
            "read the input through the writer's read-input call, supply its bytes, or declare it digest-at-end if that is intended",
        )),
    );
    let mut stamp = Map::new();
    stamp.insert(
        String::from("id"),
        Value::String(String::from(WarningMessage::SCHEMA_ID)),
    );
    stamp.insert(
        String::from("version"),
        Value::String(String::from(WarningMessage::SCHEMA_VERSION)),
    );
    members.insert(String::from("_schema"), Value::Object(stamp));
    // The path was scrubbed once, at settlement, as the descriptor's was: the problem is a
    // verbatim place, so a writer does not scrub it again and damage a marker (a secret `red`
    // would turn `[redacted]` into `[[redacted]acted]`); a writer holding a secret settlement did
    // not still scrubs it.
    let record =
        Record::from_map(members)?.with_verbatim_places(alloc::vec![String::from("/problem")]);
    let record = if changed {
        record.with_redacted_places(alloc::vec![String::from("/problem")])
    } else {
        record
    };
    Ok(InputWarning { record, console })
}

impl Settled {
    /// The [`INPUT_DIGESTED_AT_END`] warnings, one for each declared file the writer digested
    /// itself and the program did not opt out, in declaration order.
    pub fn warnings(&self) -> &[InputWarning] {
        &self.warnings
    }

    /// The descriptors as the receipt carries them: `path` and `role` redacted.
    pub fn inputs(&self) -> &[InputDescriptor] {
        &self.inputs
    }

    /// The run's `inv`, absent when any input could not be read.
    pub fn inv(&self) -> Option<&str> {
        self.inv.as_deref()
    }

    /// Where settlement replaced a declared secret, as JSON Pointers into the record
    /// (`/inputs/<i>/path`, `/inputs/<i>/role`). The record's line names each, so the run records
    /// it in a `redaction` event (spec §5.3).
    pub fn redacted_at(&self) -> &[String] {
        &self.redacted
    }

    /// The `receipt.inputs` record, to be written to the receipt only, before `end` (spec §2.2),
    /// with no `complete` claim (absent means unstated, which a reader treats as `unknown`).
    /// Write it with [`Scrub::Writer`](crate::write::Scrub::Writer) and no `verbatim` members:
    /// the descriptors' `path` and `role` are its verbatim positions, written as settled (and
    /// so as `inv` was computed over them) by a writer that holds the run's secrets.
    ///
    /// # Errors
    ///
    /// A [`Refusal`] when the record cannot be built.
    pub fn record(&self) -> Result<Record, Refusal> {
        self.record_with_complete(None)
    }

    /// The `receipt.inputs` record carrying the caller's optional completeness testimony
    /// (`complete`, contracts `InputDescriptor` section). Passing `None` omits `complete` (never
    /// `null`). The writer never writes `claimed_complete` on its own account and never verifies
    /// the claim.
    ///
    /// # Errors
    ///
    /// A [`Refusal`] when the record cannot be built.
    pub fn record_with_complete(
        &self,
        complete: Option<CompletenessClaim>,
    ) -> Result<Record, Refusal> {
        let message = ReceiptInputs {
            event: String::from("receipt.inputs"),
            t: 0,
            seq: 0,
            run: String::new(),
            inputs: self.inputs.clone(),
            inv: self.inv.clone(),
            inv_derivation: self.inv.as_ref().map(|_| String::from(INV_DERIVATION)),
            complete: complete.map(CompletenessClaim::as_footprint),
            schema: SchemaRef {
                id: String::from(ReceiptInputs::SCHEMA_ID),
                version: String::from(ReceiptInputs::SCHEMA_VERSION),
            },
            producer: crate::write::placeholder_producer(),
            extra: Map::new(),
        };
        // The descriptors' `path` and `role` were scrubbed once, at settlement, and `inv` was
        // computed over them as they are: scrubbing them again would damage the markers (a
        // secret `red` turns `[redacted]` into `[[redacted]acted]`) and break the identity. They
        // are the record's verbatim positions, which a writer honours only where none of its own
        // secrets occurs outside a marker, so a writer holding a secret the settlement did not
        // still scrubs them. The places settlement changed are carried to the line, which names
        // them among its redactions (spec §5.3: a redaction is discoverable in the receipt).
        let mut places = Vec::new();
        for (index, input) in self.inputs.iter().enumerate() {
            places.push(alloc::format!("/inputs/{index}/path"));
            if input.role.is_some() {
                places.push(alloc::format!("/inputs/{index}/role"));
            }
        }
        Ok(Record::from_message(&message)?
            .with_verbatim_places(places)
            .with_redacted_places(self.redacted.clone()))
    }
}

impl Inputs {
    /// The record of `declared`, to be read relative to `cwd`, whose paths and codes are held
    /// against `secrets`.
    ///
    /// # Errors
    ///
    /// [`InputError::Ambiguous`] when two declarations share a path.
    pub fn new(
        cwd: &str,
        declared: Vec<DeclaredInput>,
        secrets: SecretSet,
    ) -> Result<Self, InputError> {
        for (index, one) in declared.iter().enumerate() {
            if declared
                .iter()
                .skip(index + 1)
                .any(|other| other.path == one.path)
            {
                return Err(InputError::Ambiguous);
            }
        }
        Ok(Self {
            cwd: String::from(cwd),
            declared,
            secrets,
            supplied: BTreeMap::new(),
            read: BTreeMap::new(),
            unread: BTreeMap::new(),
            at_end: BTreeSet::new(),
            unbound: BTreeSet::new(),
            uncommittable_secret: false,
            settled: false,
        })
    }

    /// The original declarations in head order.
    pub(crate) fn declared(&self) -> &[DeclaredInput] {
        &self.declared
    }

    fn find(&self, path: &str) -> Result<&DeclaredInput, InputError> {
        if self.settled {
            return Err(InputError::Settled);
        }
        self.declared
            .iter()
            .find(|d| d.path == path)
            .ok_or(InputError::NotDeclared)
    }

    fn forget(&mut self, path: &str) {
        self.supplied.remove(path);
        self.read.remove(path);
        self.unread.remove(path);
    }

    /// Gives the bytes of a declared input the writer cannot read itself, such as standard input.
    /// A `tree` is refused: it is digested through its directory, with its `exclude` applied.
    ///
    /// # Errors
    ///
    /// [`InputError::NotDeclared`], [`InputError::IsTree`], [`InputError::Settled`].
    pub fn supply(&mut self, path: &str, bytes: &[u8]) -> Result<(), InputError> {
        if self.find(path)?.role.as_deref() == Some("tree") {
            return Err(InputError::IsTree);
        }
        self.forget(path);
        self.supplied.insert(String::from(path), bytes.to_vec());
        Ok(())
    }

    /// Reads a declared file and records it: the bytes returned are the bytes whose digest the
    /// receipt carries, whatever happens to the file afterwards. The caller may do what it likes
    /// with them. A relative path is resolved against the run's working directory.
    ///
    /// When the file cannot be read the input is recorded unreadable, as [`Inputs::unreadable`]
    /// records it, and the port's error is returned.
    ///
    /// # Errors
    ///
    /// [`InputError::NotDeclared`], [`InputError::IsStdin`], [`InputError::IsTree`],
    /// [`InputError::Settled`]; [`InputError::Read`] when the file cannot be read.
    pub fn read_input(&mut self, fs: &impl Filesystem, path: &str) -> Result<Vec<u8>, InputError> {
        let declared = self.find(path)?;
        match declared.role.as_deref() {
            Some("stdin") => return Err(InputError::IsStdin),
            Some("tree") => return Err(InputError::IsTree),
            _ => {}
        }
        let resolved = normalise(&self.cwd, path).map_err(|_| {
            FsError::new(
                FsErrorKind::InvalidPath,
                String::from("the path cannot be normalised"),
            )
        });
        let bytes = resolved.and_then(|p| fs.read(&p));
        self.forget(path);
        match bytes {
            Ok(bytes) => {
                self.read.insert(String::from(path), sha256_hex(&bytes));
                Ok(bytes)
            }
            Err(error) => {
                self.unread
                    .insert(String::from(path), String::from(INPUT_UNREADABLE));
                Err(InputError::Read(error.kind()))
            }
        }
    }

    /// Says the program could not read a declared input, so the writer records it with `error` and
    /// no digest, and omits `inv`, rather than reading the path itself at settlement and
    /// digesting bytes the program never saw. `code` is [`INPUT_UNREADABLE`] when none is given. A
    /// code that holds a declared secret's value is never recorded: [`INPUT_UNREADABLE`] stands in
    /// for it (a code is never redacted, spec §5.3).
    ///
    /// # Errors
    ///
    /// [`InputError::NotDeclared`], [`InputError::Settled`], [`InputError::BadCode`].
    pub fn unreadable(&mut self, path: &str, code: Option<&str>) -> Result<(), InputError> {
        self.find(path)?;
        let code = code.unwrap_or(INPUT_UNREADABLE);
        if !crate::format::code(code) {
            return Err(InputError::BadCode);
        }
        let recorded = if self.secrets.occurs_in(code) {
            INPUT_UNREADABLE
        } else {
            code
        };
        self.forget(path);
        self.unread
            .insert(String::from(path), String::from(recorded));
        Ok(())
    }

    /// Tells the writer that a declared input is unbound (for example, a mutable file read outside
    /// the writer without a pinned commitment). Any previously recorded digest or supplied bytes for
    /// `path` are discarded, the descriptor carries [`INPUT_UNREAD`] with no `sha256`, and
    /// settlement emits neither `inv` nor `inv_derivation` (RFC 0001 C5, case OG-04).
    ///
    /// # Errors
    ///
    /// [`InputError::NotDeclared`], [`InputError::Settled`].
    pub fn unbound(&mut self, path: &str) -> Result<(), InputError> {
        self.find(path)?;
        self.forget(path);
        self.unbound.insert(String::from(path));
        Ok(())
    }

    /// Tells the writer that a relevant secret dependency cannot be lawfully committed. Settlement
    /// emits neither `inv` nor `inv_derivation` (RFC 0001 C5, case OG-04).
    pub fn uncommittable_secret(&mut self) {
        self.uncommittable_secret = true;
    }

    /// Opts a declared file out of the [`INPUT_DIGESTED_AT_END`] warning at run time: the program
    /// means it to be digested at settlement. The opt-out is not in the tool's declaration, so it
    /// cannot be recovered from the record: the warning stays in the receipt and is kept off the
    /// console (the owner's decision on flyingrobots/parley-vous#141).
    ///
    /// # Errors
    ///
    /// [`InputError::NotDeclared`], [`InputError::IsStdin`], [`InputError::IsTree`],
    /// [`InputError::Settled`].
    pub fn digest_at_end(&mut self, path: &str) -> Result<(), InputError> {
        match self.find(path)?.role.as_deref() {
            Some("stdin") => return Err(InputError::IsStdin),
            Some("tree") => return Err(InputError::IsTree),
            _ => {}
        }
        self.at_end.insert(String::from(path));
        Ok(())
    }

    /// Settles the inputs: digests each one the program did not read, redacts the descriptors and
    /// computes `inv` over the redacted preimage. Once only: a second call, and a run that
    /// declared no inputs (whose `inv`, when known, is on the bootstrap line), give `None`.
    ///
    /// # Errors
    ///
    /// A [`Refusal`] when `inv` or the redaction cannot be computed; the inputs are settled
    /// all the same.
    pub fn settle(
        &mut self,
        fs: &mut impl Filesystem,
        question: &Question<'_>,
    ) -> Result<Option<Settled>, Refusal> {
        if self.settled || self.declared.is_empty() {
            self.settled = true;
            return Ok(None);
        }
        self.settled = true;
        // Each descriptor, and whether the writer digested a file itself at settlement: the case
        // the warning is for (a directory is digested as a tree whatever its role).
        let (raw, digested_a_file): (Vec<InputDescriptor>, Vec<bool>) = self
            .declared
            .iter()
            .map(|declared| {
                let is_stdin = declared.role.as_deref() == Some("stdin");
                if self.unbound.contains(&declared.path) {
                    (with_error(declared, INPUT_UNREAD), false)
                } else if let Some(code) = self.unread.get(&declared.path) {
                    (with_error(declared, code), false)
                } else if let Some(digest) = self.read.get(&declared.path) {
                    (with_digest(declared, digest.clone()), false)
                } else if self.supplied.contains_key(&declared.path) || is_stdin {
                    let supplied = self.supplied.get(&declared.path).map(Vec::as_slice);
                    (
                        digest_input(fs, &self.cwd, declared, supplied, &self.secrets),
                        false,
                    )
                } else {
                    match digest_path(fs, &self.cwd, declared, &self.secrets) {
                        (Some(digest), kind) => {
                            (with_digest(declared, digest), kind == Some(EntryKind::File))
                        }
                        (None, _) => (with_error(declared, INPUT_UNREADABLE), false),
                    }
                }
            })
            .unzip();
        // The scrub's pointers are into `{"inputs": [...]}`, so they are the record's own places.
        let (inputs, redacted) = scrub_descriptors(&raw, &self.secrets)?;
        let inv = if !self.unbound.is_empty() || self.uncommittable_secret {
            None
        } else {
            question.inv(&self.secrets, &raw)?
        };
        let mut warnings = Vec::new();
        for (((declared, digested), shown), file) in self
            .declared
            .iter()
            .zip(&raw)
            .zip(&inputs)
            .zip(&digested_a_file)
        {
            // Only a file the writer digested itself: a fallback read that failed has its error
            // and no digest, since nothing stands for unread bytes.
            if *file && !declared.digest_at_end {
                let console = !self.at_end.contains(&declared.path);
                let redacted = shown.path != digested.path;
                warnings.push(digested_at_end(
                    &shown.path,
                    console,
                    redacted,
                    &self.secrets,
                )?);
            }
        }
        Ok(Some(Settled {
            inputs,
            inv,
            warnings,
            redacted,
        }))
    }
}
