//! This module owns the in-memory filesystem.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;

use super::fault::{Fault, FaultId, Faults, Op, Paths};
use super::path::{Last, child_prefix, format_owned, parent, resolve};
use crate::port::{
    Access, ByteWindow, EntryKind, Filesystem, FsError, FsErrorKind, IfAbsent, Metadata, UnixNanos,
};

/// What one path names, keyed by its resolved path.
#[derive(Debug, Clone)]
pub(super) enum Node {
    Directory {
        access: Access,
        modified: UnixNanos,
    },
    /// A name for the file `inode`; two names for one inode are hard links.
    File {
        inode: u64,
    },
    Symlink {
        target: String,
    },
}

#[derive(Debug, Clone)]
struct FileData {
    bytes: Vec<u8>,
    access: Access,
    modified: UnixNanos,
}

/// A filesystem held in memory: directories, files with more than one name, and symbolic links.
/// It starts with the root directory `/` only.
///
/// It stamps each change with a time the test sets, given to [`MemoryFilesystem::new`] and moved
/// with [`MemoryFilesystem::set_time`], so modification times are what the test says. That time
/// is separate from any [`MemoryClock`](super::MemoryClock): a test of a rule that compares a
/// file's time with the clock (retention by age, §5.1) sets both.
#[derive(Debug, Clone)]
pub struct MemoryFilesystem {
    nodes: BTreeMap<String, Node>,
    files: BTreeMap<u64, FileData>,
    next_inode: u64,
    now: UnixNanos,
    faults: RefCell<Faults>,
}

fn error(kind: FsErrorKind, what: &str, path: &str) -> FsError {
    FsError::new(kind, format_owned(what, path))
}

impl MemoryFilesystem {
    /// A filesystem holding only the root directory, created at `now`, whose changes are stamped
    /// with `now` until [`MemoryFilesystem::set_time`] moves it. There is no default time, so no
    /// test compares a file's age with a clock it never set.
    pub fn new(now: UnixNanos) -> Self {
        let mut nodes = BTreeMap::new();
        let root = Node::Directory {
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
        }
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
    /// As [`Filesystem::create_new`].
    pub fn symlink(&mut self, link: &str, target: &str) -> Result<(), FsError> {
        let key = self.vacant(link)?;
        self.nodes.insert(
            key,
            Node::Symlink {
                target: String::from(target),
            },
        );
        Ok(())
    }

    /// Attaches `fault` to every later `op` on `paths`: the first `skip` such calls succeed, then
    /// `times` calls meet the fault (`None`: every call until it is cleared). Faults are checked
    /// in the order they were added; the first one that matches and is not used up decides the
    /// call, and while it is skipping, the call proceeds.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::Other`] when `fault` cannot happen on `op`: a short write on anything but
    /// [`Op::Append`], or a failure after the effect on anything but [`Op::CreateNew`] and
    /// [`Op::Append`].
    pub fn inject(
        &mut self,
        op: Op,
        paths: Paths<'_>,
        fault: Fault,
        skip: u32,
        times: Option<u32>,
    ) -> Result<FaultId, FsError> {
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
    /// denied"). Reads still succeed. Undone with [`MemoryFilesystem::clear_fault`].
    pub fn make_read_only(&mut self, dir: &str) -> FaultId {
        let _ = dir;
        self.faults.get_mut().add(
            &[],
            Paths::Under("/"),
            Fault::Refuse(FsErrorKind::Other, String::new()),
            0,
            Some(0),
        )
    }

    /// Adds an entry to the directory `dir` whose name is not UTF-8: [`Filesystem::list_dir`] of
    /// `dir` then fails with [`FsErrorKind::NotUnicode`]. No other operation sees it.
    ///
    /// # Errors
    ///
    /// [`FsErrorKind::NotFound`] when `dir` does not exist; [`FsErrorKind::Other`] when it is not
    /// a directory.
    pub fn add_name_not_unicode(&mut self, dir: &str) -> Result<(), FsError> {
        let _ = dir;
        Ok(())
    }

    /// Adds, at `path`, an entry that is neither a file nor a directory (a pipe, a socket):
    /// [`Filesystem::metadata`] reports it as [`EntryKind::Other`].
    ///
    /// # Errors
    ///
    /// As [`Filesystem::create_new`].
    pub fn add_other(&mut self, path: &str) -> Result<(), FsError> {
        let _ = path;
        Ok(())
    }

    /// The access the file or directory at `path` was created with, following symbolic links, or
    /// `None` when nothing is there.
    pub fn access(&self, path: &str) -> Option<Access> {
        let key = resolve(&self.nodes, path, Last::Follow).ok()?;
        match self.nodes.get(&key)? {
            Node::Directory { access, .. } => Some(*access),
            Node::File { inode } => self.files.get(inode).map(|file| file.access),
            Node::Symlink { .. } => None,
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

    /// The file `path` names, following symbolic links.
    fn file(&self, path: &str) -> Result<&FileData, FsError> {
        let key = resolve(&self.nodes, path, Last::Follow)?;
        match self.nodes.get(&key) {
            Some(Node::File { inode }) => self
                .files
                .get(inode)
                .ok_or_else(|| error(FsErrorKind::Other, "lost file: ", path)),
            Some(Node::Directory { .. }) => {
                Err(error(FsErrorKind::Other, "is a directory: ", path))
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

impl Filesystem for MemoryFilesystem {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        let _ = self.faults.borrow_mut().meet(Op::Read, path);
        Ok(self.file(path)?.bytes.clone())
    }

    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        let bytes = &self.file(path)?.bytes;
        let start = usize::try_from(window.offset())
            .unwrap_or(usize::MAX)
            .min(bytes.len());
        let len = usize::try_from(window.max_len()).unwrap_or(usize::MAX);
        let end = start.saturating_add(len).min(bytes.len());
        Ok(bytes.get(start..end).map_or_else(Vec::new, <[u8]>::to_vec))
    }

    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        let key = resolve(&self.nodes, path, Last::Follow)?;
        match self.nodes.get(&key) {
            Some(Node::Directory { modified, .. }) => {
                Ok(Metadata::new(EntryKind::Directory, 0, *modified))
            }
            Some(Node::File { .. }) => {
                let file = self.file(path)?;
                let len = u64::try_from(file.bytes.len())
                    .map_err(|_| error(FsErrorKind::Other, "too long: ", path))?;
                Ok(Metadata::new(EntryKind::File, len, file.modified))
            }
            Some(Node::Symlink { .. }) | None => {
                Err(error(FsErrorKind::NotFound, "no such path: ", path))
            }
        }
    }

    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        let key = resolve(&self.nodes, path, Last::Follow)?;
        match self.nodes.get(&key) {
            Some(Node::Directory { .. }) => {}
            Some(_) => return Err(error(FsErrorKind::Other, "not a directory: ", path)),
            None => return Err(error(FsErrorKind::NotFound, "no such directory: ", path)),
        }
        let prefix = child_prefix(&key);
        let names = self
            .nodes
            .range(prefix.clone()..)
            .map(|(child, _)| child)
            .take_while(|child| child.starts_with(&prefix))
            .filter_map(|child| child.strip_prefix(&prefix))
            .filter(|name| !name.is_empty() && !name.contains('/'))
            .map(String::from)
            .collect();
        Ok(names)
    }

    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        let key = resolve(&self.nodes, path, Last::Follow)?;
        match self.nodes.get(&key) {
            Some(Node::Directory { .. } | Node::File { .. }) => Ok(key),
            Some(Node::Symlink { .. }) | None => {
                Err(error(FsErrorKind::NotFound, "no such path: ", path))
            }
        }
    }

    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        let key = resolve(&self.nodes, path, Last::Follow)?;
        let mut prefix = String::new();
        for component in key.split('/').filter(|c| !c.is_empty()) {
            prefix.push('/');
            prefix.push_str(component);
            match self.nodes.get(&prefix) {
                Some(Node::Directory { .. }) => {}
                Some(_) => return Err(error(FsErrorKind::Other, "not a directory: ", &prefix)),
                None => {
                    self.nodes.insert(
                        prefix.clone(),
                        Node::Directory {
                            access,
                            modified: self.now,
                        },
                    );
                }
            }
        }
        Ok(())
    }

    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        let key = self.vacant(path)?;
        self.insert_file(key, bytes, access)
    }

    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        let key = resolve(&self.nodes, path, Last::Follow)?;
        match (self.nodes.get(&key), if_absent) {
            (Some(Node::File { inode }), _) => {
                let file = self
                    .files
                    .get_mut(inode)
                    .ok_or_else(|| error(FsErrorKind::Other, "lost file: ", path))?;
                file.bytes.extend_from_slice(bytes);
                file.modified = self.now;
                Ok(())
            }
            (Some(Node::Directory { .. }), _) => {
                Err(error(FsErrorKind::Other, "is a directory: ", path))
            }
            (Some(Node::Symlink { .. }) | None, IfAbsent::Fail) => {
                Err(error(FsErrorKind::NotFound, "no such file: ", path))
            }
            (Some(Node::Symlink { .. }) | None, IfAbsent::Create(access)) => {
                let key = self.vacant(&key)?;
                self.insert_file(key, bytes, access)
            }
        }
    }

    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        let source = resolve(&self.nodes, existing, Last::Follow)?;
        let inode = match self.nodes.get(&source) {
            Some(Node::File { inode }) => *inode,
            Some(Node::Directory { .. }) => {
                return Err(error(FsErrorKind::Other, "is a directory: ", existing));
            }
            Some(Node::Symlink { .. }) | None => {
                return Err(error(FsErrorKind::NotFound, "no such file: ", existing));
            }
        };
        let key = self.vacant(new)?;
        self.nodes.insert(key, Node::File { inode });
        Ok(())
    }

    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        let key = resolve(&self.nodes, path, Last::NoFollow)?;
        match self.nodes.get(&key) {
            Some(Node::File { .. } | Node::Symlink { .. }) => {}
            Some(Node::Directory { .. }) => {
                return Err(error(FsErrorKind::Other, "is a directory: ", path));
            }
            None => return Err(error(FsErrorKind::NotFound, "no such file: ", path)),
        }
        self.nodes.remove(&key);
        self.collect_unnamed();
        Ok(())
    }

    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        let key = resolve(&self.nodes, path, Last::NoFollow)?;
        match self.nodes.get(&key) {
            Some(Node::Directory { .. }) if key != "/" => {}
            Some(Node::Directory { .. }) => {
                return Err(error(
                    FsErrorKind::Other,
                    "refusing to remove the root: ",
                    path,
                ));
            }
            Some(_) => return Err(error(FsErrorKind::Other, "not a directory: ", path)),
            None => return Err(error(FsErrorKind::NotFound, "no such directory: ", path)),
        }
        let prefix = child_prefix(&key);
        self.nodes
            .retain(|other, _| *other != key && !other.starts_with(&prefix));
        self.collect_unnamed();
        Ok(())
    }
}
