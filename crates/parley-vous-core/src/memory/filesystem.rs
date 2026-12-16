//! This module owns the in-memory filesystem: its state and the setup a test arranges. The port
//! operations are in `filesystem/operations.rs`.

mod operations;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;

use super::fault::{Fault, FaultId, Faults, Op, Paths};
use super::path::{Last, format_owned, normalised, parent, resolve};
use crate::port::{Access, FsError, FsErrorKind, UnixNanos};

/// What one path names, keyed by its resolved path.
#[derive(Debug, Clone)]
pub(super) enum Node {
    Directory {
        /// The directory's own identity: it survives a move, and a directory made at the same
        /// path later is another.
        id: u64,
        access: Access,
        modified: UnixNanos,
    },
    /// A name for the file `inode`; two names for one inode are hard links.
    File { inode: u64 },
    Symlink {
        target: String,
        /// When the link was made: what a lookup of the link itself reports.
        modified: UnixNanos,
    },
    /// Neither a file nor a directory: a pipe, a socket, a device.
    Other { modified: UnixNanos },
}

#[derive(Debug, Clone)]
struct FileData {
    bytes: Vec<u8>,
    access: Access,
    modified: UnixNanos,
}

/// A filesystem held in memory: directories, files with more than one name, symbolic links,
/// and entries of another kind. It starts with the root directory `/` only.
///
/// It stamps each change with a time the test sets, given to [`MemoryFilesystem::new`] and moved
/// with [`MemoryFilesystem::set_time`], so modification times are what the test says. That time
/// is separate from any [`MemoryClock`](super::MemoryClock), as a host's file times are from a
/// clock a test injects: retention judges a receipt's age by file times alone (§5.1), so a test
/// of it sets this time.
///
/// [`list_dir`](crate::port::Filesystem::list_dir) returns names in descending byte order. The
/// port promises no order, so a core that forgets to sort fails its tests instead of passing on
/// an order no real host guarantees.
///
/// A test makes an operation fail with [`MemoryFilesystem::inject`],
/// [`MemoryFilesystem::make_read_only`], [`MemoryFilesystem::add_name_not_unicode`] and
/// [`MemoryFilesystem::add_other`]. [`Access`] is recorded, never enforced: a directory the
/// process may not write is arranged with `make_read_only`.
///
/// Every operation refuses a path that is not normalised with
/// [`FsErrorKind::InvalidPath`], as the port requires of a host. A directory's modification time
/// is when it was created and never changes; no rule reads it (retention reads a receipt file's
/// time).
#[derive(Debug, Clone)]
pub struct MemoryFilesystem {
    nodes: BTreeMap<String, Node>,
    files: BTreeMap<u64, FileData>,
    next_inode: u64,
    now: UnixNanos,
    /// Read operations take `&self` and still count the calls a fault has met.
    faults: RefCell<Faults>,
    /// Directories holding an entry whose name is not UTF-8.
    not_unicode: BTreeSet<String>,
    /// The directories held open: handle number to directory identity.
    handles: BTreeMap<u64, u64>,
    /// The handles opened to read beneath ([`Filesystem::open_dir_to_read`]): the secure-path rule
    /// is not applied through them, and nothing is written through them.
    ///
    /// [`Filesystem::open_dir_to_read`]: crate::port::Filesystem::open_dir_to_read
    readers: BTreeSet<u64>,
    /// The owner and mode bits of a directory that is not the default (this user's, `0o755`), by
    /// directory identity.
    attrs: BTreeMap<u64, (Owner, u32)>,
    next_handle: u64,
    next_directory: u64,
}

/// Who owns a directory, as the secure-path rule sees it
/// ([`Filesystem::creates_anchored`](crate::port::Filesystem::creates_anchored)).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    /// The user the process runs as.
    User,
    /// The superuser (uid 0).
    Root,
    /// Any other user.
    Other,
}

/// The sticky bit of a mode.
pub const STICKY: u32 = 0o1000;

fn error(kind: FsErrorKind, what: &str, path: &str) -> FsError {
    FsError::new(kind, format_owned(what, path))
}

/// Whether `op` can report an error of `kind` under the port's contract. A short write is the
/// [`Fault::ShortWrite`] fault, never a refusal, and a path that is not normalised is refused
/// before any fault is met.
fn reports(op: Op, kind: FsErrorKind) -> bool {
    match kind {
        FsErrorKind::NotFound | FsErrorKind::Other => true,
        FsErrorKind::AlreadyExists => {
            matches!(op, Op::CreateNew | Op::Append | Op::HardLink | Op::Rename)
        }
        FsErrorKind::NotUnicode => op == Op::ListDir,
        FsErrorKind::ShortWrite { .. } | FsErrorKind::InvalidPath => false,
    }
}

/// A fault's scope is a normalised path, as every path the core passes is.
fn scope_is_normalised(paths: Paths<'_>) -> Result<(), FsError> {
    match paths {
        Paths::Exactly(path) | Paths::Under(path) => normalised(path),
    }
}

/// The operations a read-only directory refuses.
const WRITES: [Op; 7] = [
    Op::CreateDirAll,
    Op::CreateNew,
    Op::Append,
    Op::HardLink,
    Op::RemoveFile,
    Op::RemoveDirAll,
    Op::Rename,
];

impl MemoryFilesystem {
    /// The path the directory `dir` holds open has now.
    fn held_path(&self, dir: crate::port::DirHandle) -> Result<String, FsError> {
        let Some(id) = self.handles.get(&dir.get()) else {
            return Err(FsError::new(
                FsErrorKind::Other,
                String::from("not an open directory"),
            ));
        };
        self.nodes
            .iter()
            .find_map(|(path, node)| match node {
                Node::Directory { id: found, .. } if found == id => Some(path.clone()),
                _ => None,
            })
            .ok_or_else(|| {
                FsError::new(
                    FsErrorKind::NotFound,
                    String::from("the directory held open is gone"),
                )
            })
    }

    /// A filesystem holding only the root directory, created at `now`, whose changes are stamped
    /// with `now` until [`MemoryFilesystem::set_time`] moves it. There is no default time, so no
    /// test compares a file's age with a clock it never set.
    pub fn new(now: UnixNanos) -> Self {
        let mut nodes = BTreeMap::new();
        let root = Node::Directory {
            id: 0,
            access: Access::Default,
            modified: now,
        };
        nodes.insert(String::from("/"), root);
        Self {
            nodes,
            files: BTreeMap::new(),
            next_inode: 0,
            now,
            faults: RefCell::new(Faults::default()),
            not_unicode: BTreeSet::new(),
            handles: BTreeMap::new(),
            readers: BTreeSet::new(),
            attrs: BTreeMap::new(),
            next_handle: 0,
            next_directory: 1,
        }
    }

    /// Marks the directory at `path` as one this process cannot trust: owned by another user, or
    /// writable by group or others. A host that anchors creation refuses to open it or to walk
    /// through it (see [`Filesystem::open_dir`](crate::port::Filesystem::open_dir)).
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::NotFound`] when `path` is not a directory.
    pub fn make_untrusted(&mut self, path: &str) -> Result<(), FsError> {
        let key = resolve(&self.nodes, path, Last::Follow)?;
        let Some(Node::Directory { id, .. }) = self.nodes.get(&key) else {
            return Err(error(FsErrorKind::NotFound, "no such directory: ", path));
        };
        let id = *id;
        self.attrs.entry(id).or_insert((Owner::User, 0o755)).1 |= 0o020;
        Ok(())
    }

    /// Sets who owns the directory at `path` (a new directory is this user's).
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::NotFound`] when `path` is not a directory.
    pub fn set_owner(&mut self, path: &str, owner: Owner) -> Result<(), FsError> {
        let id = self.directory_id(path)?;
        self.attrs.entry(id).or_insert((Owner::User, 0o755)).0 = owner;
        Ok(())
    }

    /// Sets the mode bits of the directory at `path` (a new directory is `0o755`): `0o022` are the
    /// group and other write bits, [`STICKY`] the sticky bit.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::NotFound`] when `path` is not a directory.
    pub fn set_mode(&mut self, path: &str, mode: u32) -> Result<(), FsError> {
        let id = self.directory_id(path)?;
        self.attrs.entry(id).or_insert((Owner::User, 0o755)).1 = mode;
        Ok(())
    }

    fn directory_id(&self, path: &str) -> Result<u64, FsError> {
        let key = resolve(&self.nodes, path, Last::Follow)?;
        match self.nodes.get(&key) {
            Some(Node::Directory { id, .. }) => Ok(*id),
            _ => Err(error(FsErrorKind::NotFound, "no such directory: ", path)),
        }
    }

    /// Moves the directory `from`, with everything under it, to `to`: a directory held open stays
    /// that directory when its name changes, as it does on a real filesystem, because a handle
    /// names the directory and not the path. A test uses it to put another entry where a directory was.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::NotFound`] when `from` does not exist; [`FsErrorKind::Other`] when it is
    /// not a directory; [`FsErrorKind::InvalidPath`] when either is the root or `to` is inside
    /// `from`; [`FsErrorKind::AlreadyExists`] when `to` exists. A refused move changes nothing.
    pub fn move_dir(&mut self, from: &str, to: &str) -> Result<(), FsError> {
        if from == "/" || to == "/" {
            return Err(error(
                FsErrorKind::InvalidPath,
                "the root does not move: ",
                from,
            ));
        }
        match self.nodes.get(from) {
            Some(Node::Directory { .. }) => {}
            Some(_) => return Err(error(FsErrorKind::Other, "not a directory: ", from)),
            None => return Err(error(FsErrorKind::NotFound, "no such directory: ", from)),
        }
        if self.nodes.contains_key(to) {
            return Err(error(FsErrorKind::AlreadyExists, "exists: ", to));
        }
        // The destination as it will be stored: its parent resolved, so a link to the source (or
        // to a directory inside it) cannot hide that the destination is inside the source.
        let (dir, name) = to.rsplit_once('/').unwrap_or(("", to));
        let dir = if dir.is_empty() { "/" } else { dir };
        let resolved_dir = resolve(&self.nodes, dir, Last::Follow)?;
        let to = if resolved_dir == "/" {
            alloc::format!("/{name}")
        } else {
            alloc::format!("{resolved_dir}/{name}")
        };
        let to = to.as_str();
        if to.strip_prefix(from).is_some_and(|r| r.starts_with('/')) {
            return Err(error(
                FsErrorKind::InvalidPath,
                "a directory cannot move inside itself: ",
                to,
            ));
        }
        if self.nodes.contains_key(to) {
            return Err(error(FsErrorKind::AlreadyExists, "exists: ", to));
        }
        let under =
            |key: &str| key == from || key.strip_prefix(from).is_some_and(|r| r.starts_with('/'));
        let moved = |key: &str| alloc::format!("{to}{}", key.strip_prefix(from).unwrap_or(""));
        let keys: Vec<String> = self.nodes.keys().filter(|k| under(k)).cloned().collect();
        for key in keys {
            if let Some(node) = self.nodes.remove(&key) {
                self.nodes.insert(moved(&key), node);
            }
        }
        // A name that is not UTF-8 goes with its directory.
        let odd: Vec<String> = self
            .not_unicode
            .iter()
            .filter(|k| under(k))
            .cloned()
            .collect();
        for key in odd {
            self.not_unicode.remove(&key);
            self.not_unicode.insert(moved(&key));
        }
        Ok(())
    }

    /// Sets the time every later change is stamped with.
    pub fn set_time(&mut self, now: UnixNanos) {
        self.now = now;
    }

    /// Makes `link` a symbolic link to `target`, which may be relative to `link`'s directory and
    /// need not exist.
    ///
    /// # Errors
    ///
    /// As [`Filesystem::create_new`](crate::port::Filesystem::create_new).
    pub fn symlink(&mut self, link: &str, target: &str) -> Result<(), FsError> {
        let key = self.vacant(link)?;
        self.nodes.insert(
            key,
            Node::Symlink {
                target: String::from(target),
                modified: self.now,
            },
        );
        Ok(())
    }

    /// Attaches `fault` to every later `op` on `paths`: the first `skip` such calls succeed, then
    /// `times` calls meet the fault (`None`: every call until it is cleared). Faults are checked
    /// in the order they were added; the first one that matches and is not used up decides the
    /// call, and while it is skipping, the call proceeds.
    ///
    /// A fault is checked after the operation resolved its path and before any effect. On
    /// `create_dir_all` it is checked for each directory the call would create, so it never
    /// fails on directories that already exist; on `hard_link` it is checked for the new name.
    /// On `remove_dir_all` it is checked for each entry as it is removed, children before their
    /// directory in descending byte order, so a fault on an entry inside stops the removal
    /// partway and leaves that entry and everything not yet removed.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::InvalidPath`] when the scope is not a normalised path.
    /// [`FsErrorKind::Other`] when `fault` cannot happen on `op`: a short write on anything but
    /// [`Op::Append`]; a failure after the effect or a partial write on anything but
    /// [`Op::CreateNew`] and [`Op::Append`]; or a refusal with a kind `op` never reports (see
    /// [`Fault::Refuse`]).
    pub fn inject(
        &mut self,
        op: Op,
        paths: Paths<'_>,
        fault: Fault,
        skip: u32,
        times: Option<u32>,
    ) -> Result<FaultId, FsError> {
        let possible = match &fault {
            Fault::Refuse(kind, _) => reports(op, *kind),
            Fault::ShortWrite { .. } => op == Op::Append,
            Fault::FailAfterEffect(_) | Fault::PartialWrite { .. } => {
                matches!(op, Op::CreateNew | Op::Append)
            }
        };
        if !possible {
            return Err(FsError::new(
                FsErrorKind::Other,
                String::from("this fault cannot happen on this operation"),
            ));
        }
        scope_is_normalised(paths)?;
        Ok(self.faults.get_mut().add(&[op], paths, fault, skip, times))
    }

    /// Detaches the fault `id`. Detaching one already detached does nothing.
    pub fn clear_fault(&mut self, id: FaultId) {
        self.faults.get_mut().clear(id);
    }

    /// Detaches every fault.
    pub fn clear_faults(&mut self) {
        self.faults.get_mut().clear_all();
    }

    /// Makes `dir` and everything under it read-only, as a directory the process may not write:
    /// every later `create_dir_all`, `create_new`, `append`, `hard_link` (by its new name),
    /// `remove_file` and `remove_dir_all` there fails with [`FsErrorKind::Other`] ("permission
    /// denied"). Reads still succeed. Undone with [`MemoryFilesystem::clear_fault`]. `dir` is a
    /// path as [`Paths`] takes it.
    ///
    /// # Errors
    ///
    /// As [`MemoryFilesystem::inject`] for a scope that is not a normalised path.
    pub fn make_read_only(&mut self, dir: &str) -> Result<FaultId, FsError> {
        scope_is_normalised(Paths::Under(dir))?;
        let denied = Fault::Refuse(FsErrorKind::Other, String::from("permission denied"));
        Ok(self
            .faults
            .get_mut()
            .add(&WRITES, Paths::Under(dir), denied, 0, None))
    }

    /// Adds an entry to the directory `dir` whose name is not UTF-8:
    /// [`list_dir`](crate::port::Filesystem::list_dir) of `dir` then fails with
    /// [`FsErrorKind::NotUnicode`]. No other operation sees it, and it goes with the directory.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::NotFound`] when `dir` does not exist; [`FsErrorKind::Other`] when it is not
    /// a directory.
    pub fn add_name_not_unicode(&mut self, dir: &str) -> Result<(), FsError> {
        let key = resolve(&self.nodes, dir, Last::Follow)?;
        match self.nodes.get(&key) {
            Some(Node::Directory { .. }) => {
                self.not_unicode.insert(key);
                Ok(())
            }
            Some(_) => Err(error(FsErrorKind::Other, "not a directory: ", dir)),
            None => Err(error(FsErrorKind::NotFound, "no such directory: ", dir)),
        }
    }

    /// Adds, at `path`, an entry that is neither a file nor a directory (a pipe, a socket):
    /// [`metadata`](crate::port::Filesystem::metadata) reports it as
    /// [`EntryKind::Other`](crate::port::EntryKind::Other), reading it fails with
    /// [`FsErrorKind::Other`], and `remove_file` removes it.
    ///
    /// # Errors
    ///
    /// As [`Filesystem::create_new`](crate::port::Filesystem::create_new).
    pub fn add_other(&mut self, path: &str) -> Result<(), FsError> {
        let key = self.vacant(path)?;
        self.nodes.insert(key, Node::Other { modified: self.now });
        Ok(())
    }

    /// The access the file or directory at `path` was created with, following symbolic links, or
    /// `None` when nothing is there.
    pub fn access(&self, path: &str) -> Option<Access> {
        let key = resolve(&self.nodes, path, Last::Follow).ok()?;
        match self.nodes.get(&key)? {
            Node::Directory { access, .. } => Some(*access),
            Node::File { inode } => self.files.get(inode).map(|file| file.access),
            Node::Symlink { .. } | Node::Other { .. } => None,
        }
    }

    /// The key for a new node at `path`: nothing is there, not even a dangling link, and its
    /// directory exists.
    fn vacant(&self, path: &str) -> Result<String, FsError> {
        let key = resolve(&self.nodes, path, Last::NoFollow)?;
        if self.nodes.contains_key(&key) {
            return Err(error(FsErrorKind::AlreadyExists, "already exists: ", path));
        }
        match self.nodes.get(parent(&key)) {
            Some(Node::Directory { .. }) => Ok(key),
            Some(_) => Err(error(FsErrorKind::Other, "not a directory: ", parent(&key))),
            None => Err(error(
                FsErrorKind::NotFound,
                "no such directory: ",
                parent(&key),
            )),
        }
    }

    /// The fault the next `op` on `key` meets: a refusal is returned as the error; a fault that
    /// lets the effect happen first (a short write, a failure after the effect) is returned for
    /// the operation to apply.
    fn fault(&self, op: Op, key: &str) -> Result<Option<Fault>, FsError> {
        match self.faults.borrow_mut().meet(op, key) {
            Some(Fault::Refuse(kind, message)) => Err(FsError::new(kind, message)),
            other => Ok(other),
        }
    }

    /// The file at the resolved `key`; `path` is what the error names.
    fn file_at(&self, key: &str, path: &str) -> Result<&FileData, FsError> {
        match self.nodes.get(key) {
            Some(Node::File { inode }) => self
                .files
                .get(inode)
                .ok_or_else(|| error(FsErrorKind::Other, "lost file: ", path)),
            Some(Node::Directory { .. }) => {
                Err(error(FsErrorKind::Other, "is a directory: ", path))
            }
            Some(Node::Other { .. }) => {
                Err(error(FsErrorKind::Other, "not a regular file: ", path))
            }
            Some(Node::Symlink { .. }) | None => {
                Err(error(FsErrorKind::NotFound, "no such file: ", path))
            }
        }
    }

    /// Adds a file holding `bytes` under the vacant `key`.
    fn insert_file(&mut self, key: String, bytes: &[u8], access: Access) -> Result<(), FsError> {
        let inode = self.next_inode;
        self.next_inode = inode
            .checked_add(1)
            .ok_or_else(|| error(FsErrorKind::Other, "out of inodes: ", &key))?;
        self.files.insert(
            inode,
            FileData {
                bytes: bytes.to_vec(),
                access,
                modified: self.now,
            },
        );
        self.nodes.insert(key, Node::File { inode });
        Ok(())
    }

    /// Drops the content of every file no name refers to any more.
    fn collect_unnamed(&mut self) {
        let named: BTreeSet<u64> = self
            .nodes
            .values()
            .filter_map(|node| match node {
                Node::File { inode } => Some(*inode),
                _ => None,
            })
            .collect();
        self.files.retain(|inode, _| named.contains(inode));
    }
}
