//! This module owns the filesystem port: receipts, sidecars, the `.gitignore` of §5.2, the
//! history stream, declared inputs and the directories that hold them.
//!
//! Every operation completes before it returns, and no file handle outlives a call. An operation
//! names its file by path, except the `_in` operations, which name it relative to a directory the
//! host holds open: a [`DirHandle`] from [`Filesystem::open_dir`] (the receipt's bundle, held for
//! the run) or [`Filesystem::open_dir_to_read`] (a declared `tree` input, held while it is
//! digested). Such a handle outlives the call that opened it, until [`Filesystem::close_dir`].
//!
//! Every path the core passes is normalised: absolute, and either `/` or `/` followed by
//! components none of which is empty, `.` or `..`, with no trailing `/` and no NUL. A host MUST
//! refuse any other path with [`FsErrorKind::InvalidPath`] before it acts. This is a safety
//! rule, not tidiness: on POSIX a trailing `/` or a final `/.` follows a symbolic link, so
//! `std::fs::remove_dir_all("bundle/link/")` deletes the directory the link points to, outside
//! the path the core named.
//!
//! Paths are followed through symbolic links except where an operation says otherwise; a final
//! link is never followed to create something. A link loop and a path through something that
//! is not a directory are refused with [`FsErrorKind::Other`]. Hosts bound link expansion
//! differently (macOS allows 32 links in one resolution, Linux 40); a chain longer than the
//! host's bound is a loop. The core never relies on more than 32.
//!
//! An operation that writes opens, writes and closes the file within the call, and returns an
//! error if any of the three fails: a failure the host learns of only when it flushes or closes
//! the file is that operation's failure, reported as [`FsErrorKind::Other`] (§5.4: a write or
//! close error is exit status 4). A host whose language discards close errors (Rust's `File` on
//! drop) closes explicitly and observes the result.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use super::clock::UnixNanos;

/// What a path names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntryKind {
    /// A regular file.
    File,
    /// A directory.
    Directory,
    /// Anything else: a device, a socket, a pipe.
    Other,
}

/// What [`Filesystem::metadata`] reports about a path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Metadata {
    kind: EntryKind,
    len: u64,
    modified: UnixNanos,
    link: bool,
}

impl Metadata {
    /// A path of `kind`, `len` bytes long, last modified at `modified`.
    pub const fn new(kind: EntryKind, len: u64, modified: UnixNanos) -> Self {
        Self {
            kind,
            len,
            modified,
            link: false,
        }
    }

    /// A symbolic link itself, made at `modified`, as [`Filesystem::metadata_in`] reports one:
    /// its kind is [`EntryKind::Other`] and [`Metadata::is_link`] is true.
    pub const fn link(modified: UnixNanos) -> Self {
        Self {
            kind: EntryKind::Other,
            len: 0,
            modified,
            link: true,
        }
    }

    /// Whether this describes a symbolic link itself, not what it leads to. Only
    /// [`Filesystem::metadata_in`] reports one; an operation that follows links never does.
    pub const fn is_link(&self) -> bool {
        self.link
    }

    /// What the path names.
    pub const fn kind(&self) -> EntryKind {
        self.kind
    }

    /// Its length in bytes. Meaningful for a file only.
    pub const fn byte_len(&self) -> u64 {
        self.len
    }

    /// When its content last changed. Retention compares it, to the nanosecond, before deleting
    /// a receipt another run may still be writing (§5.1).
    pub const fn modified(&self) -> UnixNanos {
        self.modified
    }
}

/// The permissions a created file or directory gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Access {
    /// The host's default for a new file or directory (on POSIX, the mode less the umask).
    Default,
    /// Readable and writable by the owner only (on POSIX, `0o600` for a file and `0o700` for a
    /// directory). The history stream, which spans tools and repositories, is created this way.
    OwnerOnly,
}

/// A directory the host holds open, named by a number the host chose. It means nothing to the
/// core but "that directory": see [`Filesystem::open_dir`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DirHandle(u64);

impl DirHandle {
    /// The handle the host numbers `id`.
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    /// The host's number for it.
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// What [`Filesystem::append`] does when the file does not exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IfAbsent {
    /// Fail with [`FsErrorKind::NotFound`]. A receipt is appended to this way: one that retention
    /// deleted is not created again.
    Fail,
    /// Create it with this access.
    Create(Access),
}

/// A range of a file to read: up to `max_len` bytes starting `offset` bytes in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ByteWindow {
    offset: u64,
    max_len: u32,
}

impl ByteWindow {
    /// Up to `max_len` bytes starting `offset` bytes into the file. `max_len` is a `u32`, so one
    /// read allocates at most 4 GiB.
    pub const fn new(offset: u64, max_len: u32) -> Self {
        Self { offset, max_len }
    }

    /// Where the window starts, in bytes from the start of the file.
    pub const fn offset(&self) -> u64 {
        self.offset
    }

    /// The most bytes the window covers.
    pub const fn max_len(&self) -> u32 {
        self.max_len
    }
}

/// Why a filesystem operation failed. The core decides what each kind means for the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FsErrorKind {
    /// The path, or a directory on the way to it, does not exist.
    NotFound,
    /// The path already exists, and the operation creates only.
    AlreadyExists,
    /// An append wrote `written` bytes of the line and stopped. The host does not continue it,
    /// because continuing could interleave with another writer's append.
    ShortWrite {
        /// How many bytes reached the file.
        written: u64,
    },
    /// A name the host found is not valid UTF-8.
    NotUnicode,
    /// The path is not normalised: it is not absolute, or it has an empty, `.` or `..`
    /// component, a trailing `/`, or a NUL. The host refuses it before acting.
    InvalidPath,
    /// Anything else: permission denied, not a directory, a symbolic link loop, a full disk.
    Other,
}

/// A filesystem operation failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FsError {
    kind: FsErrorKind,
    message: String,
}

impl FsError {
    /// An error of `kind`, as the host describes it.
    pub fn new(kind: FsErrorKind, message: String) -> Self {
        Self { kind, message }
    }

    /// Why the operation failed.
    pub fn kind(&self) -> FsErrorKind {
        self.kind
    }

    /// The host's description of the failure. It may name a path, so the core never prints it
    /// without the redaction a line gets (§5.3).
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for FsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            FsErrorKind::NotFound => write!(f, "not found: {}", self.message),
            FsErrorKind::AlreadyExists => write!(f, "already exists: {}", self.message),
            FsErrorKind::ShortWrite { written } => {
                write!(f, "short write after {written} bytes: {}", self.message)
            }
            FsErrorKind::NotUnicode => write!(f, "not valid UTF-8: {}", self.message),
            FsErrorKind::InvalidPath => write!(f, "not a normalised path: {}", self.message),
            FsErrorKind::Other => f.write_str(&self.message),
        }
    }
}

impl core::error::Error for FsError {}

/// The filesystem port.
///
/// Every operation may block. Reads allocate in proportion to what they return. None of them
/// syncs to disk: §5.4 makes no `fsync` promise.
pub trait Filesystem {
    /// The whole content of the file at `path`.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::NotFound`] when it does not exist; [`FsErrorKind::Other`] when it is a
    /// directory or cannot be read.
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError>;

    /// The bytes of the file at `path` inside `window`: fewer than its `max_len` when the file
    /// ends first, and none when the window starts at or past the end.
    ///
    /// # Errors
    ///
    /// As [`Filesystem::read`].
    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError>;

    /// What `path` names, its length and when it last changed.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::NotFound`] when it does not exist.
    fn metadata(&self, path: &str) -> Result<Metadata, FsError>;

    /// The names of the entries of the directory at `path`, each once, without `.` or `..`, in no
    /// particular order: the core sorts them where order matters.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::NotFound`] when it does not exist; [`FsErrorKind::NotUnicode`] when a name
    /// is not UTF-8; [`FsErrorKind::Other`] when it is not a directory.
    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError>;

    /// The canonical form of `path`: absolute, with every symbolic link, `.` and `..` resolved.
    /// The receipt's state directory is keyed by the canonical path of the repository (§5).
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::NotFound`] when it does not exist.
    fn canonicalize(&self, path: &str) -> Result<String, FsError>;

    /// Creates the directory at `path` and every missing directory above it, each with `access`.
    /// Succeeds when it is already a directory. A symbolic link to a directory is followed.
    ///
    /// Creates nothing through a symbolic link that does not resolve to a directory: when
    /// `path`, or a component above it, is such a link, the call fails and creates nothing at or
    /// below that component. A dangling link is not a missing directory, so the core's §5
    /// fallback applies instead of creating the link's target.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::Other`] when it, or a path above it, exists and is not a directory,
    /// including a symbolic link that does not resolve to a directory. A host maps its own report
    /// of this (EEXIST, ENOENT, ENOTDIR; Rust's `AlreadyExists`) to `Other`, because
    /// [`FsErrorKind::AlreadyExists`] here would read as "already a directory", which is success.
    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError>;

    /// Creates the file at `path` with `access` and writes `bytes` to it, only if nothing is
    /// there, including a dangling symbolic link. The creation is exclusive; the write is not
    /// atomic, so another process may read the file before it is whole.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::AlreadyExists`] when something is at `path`; [`FsErrorKind::NotFound`]
    /// when its directory does not exist; [`FsErrorKind::Other`] when the file could not be
    /// written, flushed or closed, in which case it may exist and hold some or all of `bytes`.
    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError>;

    /// Whether this host holds directories open. A host that returns `true` **must implement
    /// every one** of [`Filesystem::open_dir`], [`Filesystem::close_dir`],
    /// [`Filesystem::create_new_in`], [`Filesystem::append_in`], [`Filesystem::remove_in`], [`Filesystem::metadata_in`] and
    /// [`Filesystem::list_dir_in`], each under the containment obligation stated there: the core
    /// creates, appends to and removes the receipt only through them, stores a sidecar through
    /// them, and lists the held directory once the receipt is created to see that no evidence
    /// already holds the run id (a host that cannot list it has that location refused). A host that returns `false`
    /// (the default) is never asked for any of them for a receipt; its receipt is created and
    /// appended to by path and its large records stay inline, because a write that followed a
    /// swapped link has already disclosed the record and cannot be undone. (Reading a declared
    /// tree is separate: [`Filesystem::open_dir_to_read`] says what it asks of a host, whatever
    /// this returns.) Retention (spec §5.1) lists, looks at, reads and deletes receipts only
    /// through the handle as well, with [`Filesystem::list_dir_in`], [`Filesystem::metadata_in`],
    /// [`Filesystem::read_at_in`], [`Filesystem::rename_in`], [`Filesystem::remove_in`] and
    /// [`Filesystem::remove_dir_all_in`]: a host that returns `false`, or refuses any of them,
    /// has no retention, and never one by path. A host says it implements the two that are not
    /// in the list above with [`Filesystem::supports_rename_in`] and
    /// [`Filesystem::supports_remove_dir_all_in`]; one that says `false` has no retention.
    ///
    /// **One trust rule (the secure-path rule of OpenSSH's `StrictModes`).** Walk from the
    /// directory that holds the entry up to `/`. Each directory must be owned by this process's
    /// user or by root (uid 0), and must not be writable by group or other. One exception: a
    /// root-owned directory with the sticky bit (`/tmp`) is accepted although others can write
    /// it, because they cannot rename or remove entries they do not own; the directory below it
    /// must then be this user's. A directory owned by any other user fails, as does one writable
    /// by group or other without that exception. A link the path traverses is checked in the
    /// directory that holds it, since whoever can write that directory can repoint it. The rule
    /// needs no location root.
    ///
    /// A host that returns `false` applies it in [`Filesystem::create_new`] and
    /// [`Filesystem::append`], failing with [`FsErrorKind::Other`], and the core relies on it for
    /// the receipt's creation and every append to it. An anchored host applies it in
    /// [`Filesystem::open_dir`] to the held directory and everything above it, and beneath the
    /// handle (this user's own, no group or other write) in the `_in` operations, which do not
    /// walk above the held directory again. The threat model is that of
    /// [`Filesystem::open_dir`]: a process of the same user that means harm is out of scope.
    fn creates_anchored(&self) -> bool {
        false
    }

    /// Opens the directory at `path` and returns a handle to **that directory**, not to the name.
    /// The core calls it at receipt placement, **before** the receipt exists, with the
    /// canonical path of the receipt directory (any link on the way, a symlinked `receipts`
    /// among them, was accepted and resolved by the core's own placement); it then creates the
    /// receipt itself through the handle. It calls it once more for a run with a shared history
    /// stream (spec §8), with the stream's normalised directory, and appends to, creates and
    /// deletes the stream's daily segments only through that handle
    /// ([`Filesystem::append_in`], [`Filesystem::create_new_in`], [`Filesystem::list_dir_in`],
    /// [`Filesystem::metadata_in`], [`Filesystem::rename_in`], [`Filesystem::remove_in`]), under
    /// the same rules. Before it creates a missing stream directory, it holds the nearest existing
    /// directory above it open once, and lets it go, so that nothing is created beneath one the
    /// secure-path rule refuses. From then on every create, append or removal inside the
    /// bundle goes through the handle, and **no operation resolves the bundle's root by path
    /// again**: an ancestor replaced by a link afterwards cannot redirect anything, because the
    /// handle still names the directory that was opened. A host that returns
    /// [`Filesystem::creates_anchored`] and cannot open this directory fails the location, and the
    /// core takes its fallback; it never switches to creating by path.
    ///
    /// **Lifetime.** The handle is valid until [`Filesystem::close_dir`] or the end of the run,
    /// whichever comes first; the core closes it once, when the run ends or is abandoned. A host
    /// maps the handle to an open directory (a file descriptor or a handle, `O_DIRECTORY`) and
    /// keeps it open until then.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::NotFound`] when there is no such directory; [`FsErrorKind::Other`] when it
    /// is not a directory, or when the host cannot hold one open, which the default says.
    fn open_dir(&mut self, path: &str) -> Result<DirHandle, FsError> {
        let _ = path;
        Err(FsError::new(
            FsErrorKind::Other,
            String::from("this host cannot hold a directory open"),
        ))
    }

    /// Releases `dir`. A handle closed, or one the host does not know, is ignored.
    fn close_dir(&mut self, dir: DirHandle) {
        let _ = dir;
    }

    /// Creates the file at `relative` beneath the directory `dir` holds open, making any directory
    /// of `relative` that is missing, and writes `bytes` to it, only if nothing is there.
    /// `relative` is one or more `/`-separated names, none empty, `.` or `..`, the last being the
    /// file. Only called when [`Filesystem::creates_anchored`] is true.
    ///
    /// **Adapter obligation.** Resolve `relative` beneath the handle with containment enforced on
    /// **every** component: on Linux with `openat2(RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS)` relative
    /// to the descriptor, elsewhere by walking one component at a time with
    /// `openat(O_NOFOLLOW | O_DIRECTORY)` from it, creating a missing directory with `mkdirat` and
    /// the file last with `O_EXCL`. A component that is a symbolic link, to anything, fails the
    /// call before anything is written through it.
    ///
    /// **The file appears whole or not at all, and the adapter owns its cleanup.** The core never
    /// removes anything after a failed create, because by then the name may be another file's. The
    /// call is two separate steps, and a host does both:
    ///
    /// 1. **Exclusive staging.** The bytes are written where nothing else can name them.
    ///    - On Linux: `openat(directory, ".", O_TMPFILE | O_WRONLY)` on the directory of the last
    ///      component, without `O_EXCL` (a file opened with it cannot be linked afterwards), then
    ///      write every byte and `fsync` as the host's durability calls for. Until it is
    ///      published the file has no name.
    ///    - Elsewhere, where there is no `O_TMPFILE`: make a private staging directory beneath the
    ///      held directory (mode `0700`, created by this call, owned by this process, with an
    ///      **unguessable name**: at least 128 bits from the host's secure random source, in a
    ///      form such as `.staging-<hex>`), create the file inside it with
    ///      `O_CREAT | O_EXCL | O_NOFOLLOW`, and write every byte. The name is random so that
    ///      no one can plant an entry at it first, and `mkdirat` is exclusive, so a name that
    ///      exists is a failure and not a directory to reuse.
    ///
    ///    **One rule for every directory the walk passes through** (the held root, and each
    ///    component beneath it, such as `<run>/`). Mode `0700` protects what is inside the
    ///    staging directory, not its directory entry: another user with write access to a
    ///    directory can rename or replace the entries in it. So the host `fstat`s each directory
    ///    descriptor as it opens it (`O_NOFOLLOW | O_DIRECTORY`) and requires that its owner is
    ///    this process's user and that it has no group or other write permission. There is no
    ///    exception for a sticky directory. The same rule keeps other users from renaming or
    ///    replacing the receipt itself. A directory that fails it fails the operation: for the
    ///    root, [`Filesystem::open_dir`] fails and placement takes its fallback for the location;
    ///    for a directory beneath it, the call fails, the core stores no sidecar and keeps the
    ///    record inline, and says so. When the core makes such a directory itself (`<run>/`) it
    ///    asks for [`Access::OwnerOnly`], which the host creates `0700`. A host that cannot make
    ///    this check on a descriptor must report [`Filesystem::creates_anchored`] as `false`,
    ///    which keeps every large record inline.
    ///
    ///    **Threat model.** These guarantees hold against other users, whom mode `0700` keeps out
    ///    of the staging directory, and against other processes that are not adversarial (a
    ///    concurrent run, a tool scanning the directory): none of them can name, replace or
    ///    remove what this call is writing. They do **not** hold against a process of the same
    ///    user that means harm: it can already read and write everything this process can, the
    ///    receipt included, so it is out of scope.
    /// 2. **Atomic no-replace publication.** The file gets its final name in one step that fails
    ///    if anything is already there.
    ///    - On Linux: `linkat(fd, "", directory, name, AT_EMPTY_PATH)` (or through
    ///      `/proc/self/fd`), which fails with `EEXIST` and never replaces.
    ///    - Elsewhere: a move that refuses to replace: macOS `renamex_np(RENAME_EXCL)`, Linux
    ///      `renameat2(RENAME_NOREPLACE)`, or `link` of the staged file to the final name followed
    ///      by `unlink` of the staging name, since `link` fails on an existing name. Plain
    ///      `renameat` is **not** acceptable: it replaces whatever is at the final name.
    ///
    ///    **The commit point** is the publication itself: the successful `linkat`, `renamex_np` or
    ///    `renameat2`, or, for the `link` fallback, the successful `link` (the staging name's
    ///    `unlink` after it is clean-up, not part of the commit). Before it, an error means
    ///    **this call published nothing** at `relative` (a file another run published there may
    ///    exist, and stays), and the call returns that error. From it on the file is at
    ///    `relative`, whole, and **the call reports success** even if removing the staging entry
    ///    or the staging directory then fails: the leftover is a name inside the private staging
    ///    directory under the held directory (`.staging-*`), which no reader of the bundle lists
    ///    as a receipt or a sidecar; the host leaves it and may remove it on a later call that
    ///    finds a staging directory it owns and no process using it, and it never turns the
    ///    result into an error, since the caller would then wrongly treat a published file as
    ///    absent.
    ///
    /// **On failure** (an error is returned only before the commit point), the call has published
    /// nothing at `relative` and has left anything that was already there untouched: a file, a
    /// link, or the file another process published first when the publication failed with
    /// `EEXIST`. An error says the call published nothing at `relative`; it does not say the name
    /// is empty, and the core does not read it so. With `O_TMPFILE` the file never had a name, so
    /// the host only closes the
    /// descriptor. With a staging directory the host removes that directory's own contents and
    /// the directory, which only this call could have written to, and **never anything at the
    /// final name**, which the host did not create and does not look up again. A directory of
    /// `relative` that the call made on the way stays.
    ///
    /// A host that can do neither (no `O_TMPFILE` and no staging directory with a no-replace
    /// publication) must report [`Filesystem::creates_anchored`] as `false`: the core then keeps
    /// every large record inline and is never asked for this operation.
    ///
    /// # Errors
    ///
    /// As [`Filesystem::create_new`]; [`FsErrorKind::InvalidPath`] for a `relative` that is not
    /// names; [`FsErrorKind::Other`] when a component is a link, or is not a directory where one
    /// is needed, when `dir` is not open, or when the host cannot do this, which the default says.
    /// On any error the call published nothing at `relative` and touched nothing already there:
    /// see the obligation above.
    fn create_new_in(
        &mut self,
        dir: DirHandle,
        relative: &str,
        bytes: &[u8],
        access: Access,
    ) -> Result<(), FsError> {
        let _ = (dir, relative, bytes, access);
        Err(FsError::new(
            FsErrorKind::Other,
            String::from("this host cannot create a file beneath an open directory"),
        ))
    }

    /// Removes the file at `relative` beneath the directory `dir` holds open, under the same
    /// containment obligation as [`Filesystem::create_new_in`]: no component, the file included,
    /// is followed if it is a link (a link at the last name is removed, not what it points to).
    /// The core uses it to take back a receipt it reserved and will not use.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::NotFound`] when it is not there; otherwise as
    /// [`Filesystem::create_new_in`] and [`Filesystem::remove_file`].
    fn remove_in(&mut self, dir: DirHandle, relative: &str) -> Result<(), FsError> {
        let _ = (dir, relative);
        Err(FsError::new(
            FsErrorKind::Other,
            String::from("this host cannot remove a file beneath an open directory"),
        ))
    }

    /// What the file at `relative` beneath the directory `dir` holds open is, found the way
    /// [`Filesystem::create_new_in`] finds it: through the handle, with containment enforced on
    /// every component and no link followed, never by the bundle's pathname (which a rename or a
    /// replaced ancestor can make name something else). The core asks it to tell a file that is
    /// gone from one that remains.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::NotFound`] when it is not there, or when the directory `dir` holds is gone;
    /// otherwise as [`Filesystem::create_new_in`]. **Adapter obligation: `lstat` semantics
    /// beneath the handle** (`fstatat` with `AT_SYMLINK_NOFOLLOW`): a symbolic link at the name,
    /// dangling or not, is a name that exists and is reported as [`Metadata::link`] (kind
    /// [`EntryKind::Other`], [`Metadata::is_link`] true), never followed to something outside and
    /// never reported as gone; anything else is reported with [`Metadata::new`], so a device, a
    /// socket or a pipe is told from a link without a second lookup. The default refuses, which the core reads as
    /// "cannot tell", never as "gone".
    fn metadata_in(&self, dir: DirHandle, relative: &str) -> Result<Metadata, FsError> {
        let _ = (dir, relative);
        Err(FsError::new(
            FsErrorKind::Other,
            String::from("this host cannot look beneath an open directory"),
        ))
    }

    /// Opens the directory at `path` **to read beneath it**, and returns a handle to that
    /// directory. The core digests a declared `tree` input through it (spec §2.2): it lists, looks
    /// at and reads every entry with [`Filesystem::list_dir_in`], [`Filesystem::metadata_in`] and
    /// [`Filesystem::read_in`], so an entry replaced by a symbolic link after the core looked at
    /// it is refused, never followed, and a credential outside the tree cannot reach its digest.
    ///
    /// Links in `path` itself are followed: the directory a tool declares may be a link. The
    /// secure-path rule of [`Filesystem::creates_anchored`] does **not** apply, to the held
    /// directory or beneath it: the core only reads through this handle, and a tree another user
    /// may write is still a tree the tool read. Containment does apply: every `_in` operation on
    /// this handle resolves its `relative` one component at a time beneath it with no link
    /// followed (`openat(O_NOFOLLOW)` from the descriptor, or `openat2(RESOLVE_BENEATH |
    /// RESOLVE_NO_SYMLINKS)`). The write operations ([`Filesystem::create_new_in`],
    /// [`Filesystem::append_in`], [`Filesystem::remove_in`]) refuse a handle opened this way.
    ///
    /// **Lifetime.** As [`Filesystem::open_dir`]'s, except that the core closes this handle with
    /// [`Filesystem::close_dir`] as soon as the tree is digested, whether or not that succeeded.
    ///
    /// A host that cannot hold a directory open refuses, which the default does: the core then
    /// cannot establish that a credential is excluded, so the tree has no digest and the run no
    /// `inv` (spec §2.2).
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::NotFound`] when there is no such directory; [`FsErrorKind::Other`] when it
    /// is not a directory, or when the host cannot hold one open.
    fn open_dir_to_read(&mut self, path: &str) -> Result<DirHandle, FsError> {
        let _ = path;
        Err(FsError::new(
            FsErrorKind::Other,
            String::from("this host cannot hold a directory open to read"),
        ))
    }

    /// The names of the entries of the directory at `relative` beneath the directory `dir` holds
    /// open, as [`Filesystem::list_dir`] gives them (in no particular order). Placement lists the
    /// receipt's directory with it (empty `relative`) right after creating the receipt, so a host
    /// that holds directories open must implement it ([`Filesystem::creates_anchored`]). An empty `relative`
    /// names the held directory itself. Found as [`Filesystem::metadata_in`] finds a name: no
    /// component, the last included, is followed if it is a link.
    ///
    /// # Errors
    ///
    /// As [`Filesystem::list_dir`]; [`FsErrorKind::Other`] when a component is a link, or when
    /// the host cannot do this, which the default says.
    fn list_dir_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<String>, FsError> {
        let _ = (dir, relative);
        Err(FsError::new(
            FsErrorKind::Other,
            String::from("this host cannot list beneath an open directory"),
        ))
    }

    /// The whole content of the file at `relative` beneath the directory `dir` holds open, found
    /// as [`Filesystem::metadata_in`] finds it: no component, the file included, is followed if
    /// it is a link (`O_NOFOLLOW` on the last).
    ///
    /// # Errors
    ///
    /// As [`Filesystem::read`]; [`FsErrorKind::Other`] when a component is a link, or when the
    /// host cannot do this, which the default says.
    fn read_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<u8>, FsError> {
        let _ = (dir, relative);
        Err(FsError::new(
            FsErrorKind::Other,
            String::from("this host cannot read beneath an open directory"),
        ))
    }

    /// The bytes of the file at `relative` beneath the directory `dir` holds open inside `window`,
    /// as [`Filesystem::read_at`] gives them, found as [`Filesystem::read_in`] finds the file: no
    /// component, the file included, is followed if it is a link. Retention reads a receipt's
    /// head and its last line through it (spec §5.1), so it never reads a whole receipt to learn
    /// whose it is, and never reads one through a link.
    ///
    /// A host that refuses, which the default does, is one whose receipts retention cannot tell
    /// apart: it counts none and deletes none.
    ///
    /// # Errors
    ///
    /// As [`Filesystem::read_in`].
    fn read_at_in(
        &self,
        dir: DirHandle,
        relative: &str,
        window: ByteWindow,
    ) -> Result<Vec<u8>, FsError> {
        let _ = (dir, relative, window);
        Err(FsError::new(
            FsErrorKind::Other,
            String::from("this host cannot read beneath an open directory"),
        ))
    }

    /// Removes the directory at `relative` beneath the directory `dir` holds open, and everything
    /// under it, as [`Filesystem::remove_dir_all`] removes one: retention removes a receipt's
    /// sidecars this way once the receipt is gone (spec §5, §5.1).
    ///
    /// **Adapter obligation.** The same containment as [`Filesystem::remove_in`], on every
    /// component and at every depth: `relative` is resolved beneath the handle with no component
    /// followed if it is a link; a link at `relative` itself is removed, not followed; and the
    /// removal walks the directory through descriptors (`openat(O_NOFOLLOW | O_DIRECTORY)` on each
    /// subdirectory, `unlinkat` on each entry, `AT_REMOVEDIR` for a directory), so a link inside is
    /// removed and what it points to is never touched. A handle opened to read
    /// ([`Filesystem::open_dir_to_read`]) is refused. The removal is not atomic: when it fails
    /// partway, some entries may already be gone and the rest remain.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::NotFound`] when nothing is at `relative`, or when the directory `dir` holds
    /// is gone; [`FsErrorKind::Other`] when it is a file, when a component on the way is a link,
    /// when an entry could not be removed (some may already be gone), or when the host cannot do
    /// this, which the default says.
    fn remove_dir_all_in(&mut self, dir: DirHandle, relative: &str) -> Result<(), FsError> {
        let _ = (dir, relative);
        Err(FsError::new(
            FsErrorKind::Other,
            String::from("this host cannot remove a directory beneath an open directory"),
        ))
    }

    /// Gives the entry at `from` beneath the directory `dir` holds open the name `to` beneath the
    /// same directory, in one atomic step that **never replaces** anything at `to`. Retention
    /// moves a receipt it has chosen to a name only it knows before it reads the receipt's owner
    /// a last time and deletes it, so the file it deletes is the file it checked (spec §5.1).
    ///
    /// **Adapter obligation.** Both names are resolved beneath the handle with containment on
    /// every component and no link followed, as [`Filesystem::remove_in`] resolves one; the entry
    /// at `from` is moved itself, a link included, never what it points to. The move is a single
    /// no-replace rename relative to the held descriptor: Linux `renameat2(RENAME_NOREPLACE)`,
    /// macOS `renameatx_np(RENAME_EXCL)`. Plain `renameat` is **not** acceptable, since it
    /// replaces what is at `to`, and neither is `link` then `unlink`, which leaves two names for
    /// a moment and cannot move a directory. A handle opened to read
    /// ([`Filesystem::open_dir_to_read`]) is refused. A host that cannot make the move atomic
    /// refuses, which the default does, and then has no retention.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::NotFound`] when nothing is at `from`, or when the directory `dir` holds is
    /// gone; [`FsErrorKind::AlreadyExists`] when anything is at `to`, a dangling link included,
    /// and nothing moved; [`FsErrorKind::InvalidPath`] for a name that is not names;
    /// [`FsErrorKind::Other`] when a component on the way is a link, when `to` is at or beneath
    /// `from` (a directory never moves beneath itself), when either directory may not be
    /// written, or when the host cannot do this, which the default says. On any error nothing
    /// moved.
    fn rename_in(&mut self, dir: DirHandle, from: &str, to: &str) -> Result<(), FsError> {
        let _ = (dir, from, to);
        Err(FsError::new(
            FsErrorKind::Other,
            String::from("this host cannot rename beneath an open directory"),
        ))
    }

    /// Whether [`Filesystem::rename_in`] is implemented, atomic and no-replace, as its contract
    /// says. Retention moves a receipt aside with it before it deletes one, so a host that says
    /// `false`, which the default does, has no retention, live or dry.
    fn supports_rename_in(&self) -> bool {
        false
    }

    /// Whether [`Filesystem::remove_dir_all_in`] is implemented, under its containment
    /// obligation. Retention removes a bundle's sidecars with it, so a host that says `false`,
    /// which the default does, has no retention, live or dry.
    fn supports_remove_dir_all_in(&self) -> bool {
        false
    }

    /// Appends all of `bytes` to the existing file at `relative` beneath the directory `dir` holds
    /// open, in one write, and never creates it (a receipt that was removed is not created
    /// again). The same obligation as [`Filesystem::create_new_in`]: no component, the file
    /// included, may be a link.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::NotFound`] when the file is not there, or when the directory `dir` holds
    /// open is gone (a receipt removed with its directory leaves nothing to report); otherwise as
    /// [`Filesystem::create_new_in`] and [`Filesystem::append`].
    fn append_in(&mut self, dir: DirHandle, relative: &str, bytes: &[u8]) -> Result<(), FsError> {
        let _ = (dir, relative, bytes);
        Err(FsError::new(
            FsErrorKind::Other,
            String::from("this host cannot append beneath an open directory"),
        ))
    }

    /// Appends all of `bytes` to the file at `path` in one write, so the append cannot be split
    /// by another writer's whole append. `if_absent` says what happens when there is no file.
    ///
    /// A symbolic link at `path` to an existing file is followed, and the file is appended to.
    /// Creation never follows a final link: under [`IfAbsent::Create`], a dangling link at `path`
    /// is refused and nothing is created, so a link planted at the name cannot make the core
    /// create a file elsewhere. (The core appends to a history segment beneath the stream's held
    /// directory instead, with [`Filesystem::append_in`] and [`Filesystem::create_new_in`], so a
    /// link at a segment's name is not followed at all; the TypeScript writer's
    /// `openSync(path, "a")` follows one today.)
    ///
    /// Several writers may append to one file, and create it, at once. A POSIX host implements
    /// [`IfAbsent::Create`] this way, which never refuses a regular file another writer created
    /// first:
    ///
    /// 1. Open `path` with `O_WRONLY | O_APPEND | O_CREAT | O_EXCL | O_NOFOLLOW` and the access's
    ///    mode. On success the file is new: write. `ENOENT` here means the directory is absent:
    ///    report [`FsErrorKind::NotFound`].
    /// 2. On `EEXIST`, something is at the name: a file, perhaps created by another writer an
    ///    instant ago, or a link. Open it with `O_WRONLY | O_APPEND` and no `O_CREAT`, which
    ///    follows a link to an existing file. On success, write.
    /// 3. If that open fails with `ENOENT`, `lstat` the name. A symbolic link is a dangling link:
    ///    report [`FsErrorKind::AlreadyExists`]. Nothing there means the file was removed between
    ///    the two opens (retention deletes old segments): start again at step 1, once. Anything
    ///    else at the name (it changed again): start again at step 1, once.
    /// 4. Any other failure of steps 2 and 3 (`EISDIR` for a link to a directory, `EACCES`), or
    ///    of step 1 other than `EEXIST` and `ENOENT`, is [`FsErrorKind::Other`].
    ///
    /// Under [`IfAbsent::Fail`] the host opens with `O_WRONLY | O_APPEND` only.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::AlreadyExists`] under [`IfAbsent::Create`] when `path` is a dangling
    /// symbolic link; [`FsErrorKind::NotFound`] when the file is absent under
    /// [`IfAbsent::Fail`], or its directory is absent; [`FsErrorKind::Other`] when `path` is a
    /// directory or a link to one; [`FsErrorKind::ShortWrite`] when fewer than all the bytes were
    /// written; [`FsErrorKind::Other`] when the file could not be flushed or closed, in which
    /// case the bytes may or may not have reached it.
    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError>;

    /// Makes `new` a second name for the file at `existing`. Linking a whole file into place is
    /// how the core creates a file no other process can read before it is whole (§5.2). The core
    /// links only a regular file it created; what a host does when `existing` is a symbolic link
    /// is unspecified.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::AlreadyExists`] when something is at `new`; [`FsErrorKind::NotFound`] when
    /// `existing` or `new`'s directory does not exist; [`FsErrorKind::Other`] when `existing` is
    /// a directory.
    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError>;

    /// Removes the name `path`. The file itself goes when it has no other name. A symbolic link
    /// is removed, not followed.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::NotFound`] when it does not exist; [`FsErrorKind::Other`] when it is a
    /// directory.
    fn remove_file(&mut self, path: &str) -> Result<(), FsError>;

    /// Removes the directory at `path` and everything under it: a receipt's sidecars go with it
    /// (§5). A symbolic link at `path` is removed, not followed, as
    /// [`Filesystem::remove_file`] removes one; a symbolic link inside the directory is removed,
    /// not followed. So nothing outside `path` is touched, whatever a link points to; the
    /// normalised path (see the module documentation) is what makes that hold on a real host.
    /// The root `/` is never removed.
    ///
    /// The removal is not atomic. When it fails partway, some entries under `path` may already
    /// be gone and the rest remain.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::NotFound`] when it does not exist; [`FsErrorKind::Other`] when it is a
    /// file or another entry that is not a directory, when it is the root `/`, or when an entry
    /// could not be removed (some may already be gone).
    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError>;
}
