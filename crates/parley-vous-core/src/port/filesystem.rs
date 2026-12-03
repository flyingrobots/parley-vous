//! This module owns the filesystem port: receipts, sidecars, the `.gitignore` of §5.2, the
//! history stream, declared inputs and the directories that hold them.
//!
//! Every operation names its file by path and completes before it returns; no handle outlives a
//! call.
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
}

impl Metadata {
    /// A path of `kind`, `len` bytes long, last modified at `modified`.
    pub const fn new(kind: EntryKind, len: u64, modified: UnixNanos) -> Self {
        Self {
            kind,
            len,
            modified,
        }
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

/// What [`Filesystem::append`] does when the file does not exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IfAbsent {
    /// Fail with [`FsErrorKind::NotFound`]. A receipt is appended to this way: one that retention
    /// deleted is not created again.
    Fail,
    /// Create it with this access. A history segment is appended to this way.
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

    /// Whether [`Filesystem::create_new_in`] is anchored to the bundle it names (see there). The
    /// core stores a sidecar only when this is true, and keeps the record inline otherwise: a
    /// host that cannot anchor creation is never asked to write a sidecar, because a write that
    /// followed a swapped link has already disclosed the record and cannot be undone. The default
    /// is `false`.
    fn creates_anchored(&self) -> bool {
        false
    }

    /// Creates the file at `relative` beneath `root`, making any directory of `relative` that is
    /// missing, and writes `bytes` to it, only if nothing is there. `root` is the bundle's
    /// directory, an absolute path the run holds; `relative` is one or more `/`-separated names,
    /// none empty, `.` or `..`, the last being the file. Only called when
    /// [`Filesystem::creates_anchored`] is true.
    ///
    /// **Adapter obligation.** The core checks the bundle and then calls this; a link swapped in
    /// at **any** component of `relative` between the two must not redirect a write or the
    /// creation of a directory. A host opens `root` once, without following a link at its own name
    /// (`O_DIRECTORY | O_NOFOLLOW`), and resolves `relative` beneath that handle with containment
    /// enforced on every component: on Linux with `openat2(RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS)`,
    /// elsewhere by walking one component at a time with `openat(O_NOFOLLOW | O_DIRECTORY)` from
    /// the handle, creating a missing directory with `mkdirat` and the file last with `O_EXCL`. A
    /// component that is a symbolic link, to anything, fails the call before anything is written
    /// through it.
    ///
    /// # Errors
    ///
    /// As [`Filesystem::create_new`]; [`FsErrorKind::InvalidPath`] for a `relative` that is not
    /// names; [`FsErrorKind::Other`] when a component is a link, or is not a directory where one
    /// is needed, or when the host cannot anchor the creation, which the default says.
    fn create_new_in(
        &mut self,
        root: &str,
        relative: &str,
        bytes: &[u8],
        access: Access,
    ) -> Result<(), FsError> {
        let _ = (root, relative, bytes, access);
        Err(FsError::new(
            FsErrorKind::Other,
            String::from("this host cannot create a file beneath an open directory"),
        ))
    }

    /// Appends all of `bytes` to the file at `path` in one write, so the append cannot be split
    /// by another writer's whole append. `if_absent` says what happens when there is no file.
    ///
    /// A symbolic link at `path` to an existing file is followed, and the file is appended to.
    /// Creation never follows a final link: under [`IfAbsent::Create`], a dangling link at `path`
    /// is refused and nothing is created, so a link planted at a history segment's name cannot
    /// make the core create a file elsewhere. (The TypeScript writer's `openSync(path, "a")`
    /// follows such a link today.)
    ///
    /// Several writers may append to one file, and create it, at once (the history stream).
    /// A POSIX host implements [`IfAbsent::Create`] this way, which never refuses a regular file
    /// another writer created first:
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
