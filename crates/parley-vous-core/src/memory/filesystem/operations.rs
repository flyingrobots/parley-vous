//! This module owns the in-memory filesystem's port operations.

use alloc::string::String;
use alloc::vec::Vec;

use super::{MemoryFilesystem, Node, Owner, STICKY, error};
use crate::memory::fault::{Fault, Op};
use crate::memory::path::{Last, child, child_prefix, normalised, parent, resolve, resolve_noting};
use crate::port::{
    Access, ByteWindow, DirHandle, EntryKind, Filesystem, FsError, FsErrorKind, IfAbsent, Metadata,
};

impl MemoryFilesystem {
    /// `append` to the existing file at `key`, after the fault the call met, if any.
    fn append_existing(
        &mut self,
        key: &str,
        path: &str,
        bytes: &[u8],
        fault: Option<Fault>,
    ) -> Result<(), FsError> {
        let Some(Node::File { inode }) = self.nodes.get(key) else {
            return Err(error(FsErrorKind::NotFound, "no such file: ", path));
        };
        let file = self
            .files
            .get_mut(inode)
            .ok_or_else(|| error(FsErrorKind::Other, "lost file: ", path))?;
        let (landed, outcome) = after_fault(bytes, fault);
        file.bytes.extend_from_slice(landed);
        file.modified = self.now;
        outcome
    }
}

/// The first `written` bytes, clamped below the length so a short write is always short, and
/// how many that is.
fn short(bytes: &[u8], written: u64) -> (&[u8], u64) {
    let below = bytes.len().saturating_sub(1);
    let landed = usize::try_from(written).map_or(below, |w| w.min(below));
    (
        bytes.get(..landed).unwrap_or_default(),
        u64::try_from(landed).unwrap_or(u64::MAX),
    )
}

/// The bytes a write lands under `fault`, and what the call then returns.
fn after_fault(bytes: &[u8], fault: Option<Fault>) -> (&[u8], Result<(), FsError>) {
    match fault {
        Some(Fault::ShortWrite { written }) => {
            let (landed, written) = short(bytes, written);
            let err = FsError::new(
                FsErrorKind::ShortWrite { written },
                String::from("the append was cut short"),
            );
            (landed, Err(err))
        }
        Some(Fault::PartialWrite { written, message }) => {
            let (landed, _) = short(bytes, written);
            (landed, Err(FsError::new(FsErrorKind::Other, message)))
        }
        Some(Fault::FailAfterEffect(message)) => {
            (bytes, Err(FsError::new(FsErrorKind::Other, message)))
        }
        Some(Fault::Refuse(kind, message)) => (&[], Err(FsError::new(kind, message))),
        None => (bytes, Ok(())),
    }
}

impl Filesystem for MemoryFilesystem {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        let key = resolve(&self.nodes, path, Last::Follow)?;
        self.fault(Op::Read, &key)?;
        Ok(self.file_at(&key, path)?.bytes.clone())
    }

    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        let key = resolve(&self.nodes, path, Last::Follow)?;
        self.fault(Op::ReadAt, &key)?;
        let bytes = &self.file_at(&key, path)?.bytes;
        let start = usize::try_from(window.offset())
            .unwrap_or(usize::MAX)
            .min(bytes.len());
        let len = usize::try_from(window.max_len()).unwrap_or(usize::MAX);
        let end = start.saturating_add(len).min(bytes.len());
        Ok(bytes.get(start..end).map_or_else(Vec::new, <[u8]>::to_vec))
    }

    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        let key = resolve(&self.nodes, path, Last::Follow)?;
        self.fault(Op::Metadata, &key)?;
        match self.nodes.get(&key) {
            Some(Node::Directory { modified, .. }) => {
                Ok(Metadata::new(EntryKind::Directory, 0, *modified))
            }
            Some(Node::Other { modified }) => Ok(Metadata::new(EntryKind::Other, 0, *modified)),
            Some(Node::File { .. }) => {
                let file = self.file_at(&key, path)?;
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
        self.fault(Op::ListDir, &key)?;
        match self.nodes.get(&key) {
            Some(Node::Directory { .. }) => {}
            Some(_) => return Err(error(FsErrorKind::Other, "not a directory: ", path)),
            None => return Err(error(FsErrorKind::NotFound, "no such directory: ", path)),
        }
        if self.not_unicode.contains(&key) {
            return Err(error(
                FsErrorKind::NotUnicode,
                "a name is not UTF-8 in: ",
                path,
            ));
        }
        let prefix = child_prefix(&key);
        let mut names: Vec<String> = self
            .nodes
            .range(prefix.clone()..)
            .map(|(child, _)| child)
            .take_while(|child| child.starts_with(&prefix))
            .filter_map(|child| child.strip_prefix(&prefix))
            .filter(|name| !name.is_empty() && !name.contains('/'))
            .map(String::from)
            .collect();
        // Descending, deliberately: the port promises no order (see MemoryFilesystem).
        names.reverse();
        Ok(names)
    }

    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        let key = resolve(&self.nodes, path, Last::Follow)?;
        self.fault(Op::Canonicalize, &key)?;
        match self.nodes.get(&key) {
            Some(Node::Directory { .. } | Node::File { .. } | Node::Other { .. }) => Ok(key),
            Some(Node::Symlink { .. }) | None => {
                Err(error(FsErrorKind::NotFound, "no such path: ", path))
            }
        }
    }

    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        normalised(path)?;
        // One component at a time, so a link that does not resolve to a directory stops the
        // walk before anything is created at or below it.
        let mut current = String::from("/");
        for component in path.split('/').filter(|c| !c.is_empty()) {
            let candidate = child(&current, component);
            match self.nodes.get(&candidate) {
                Some(Node::Directory { .. }) => current = candidate,
                Some(Node::Symlink { .. }) => {
                    let target = resolve(&self.nodes, &candidate, Last::Follow)?;
                    if !matches!(self.nodes.get(&target), Some(Node::Directory { .. })) {
                        return Err(error(
                            FsErrorKind::Other,
                            "a symbolic link that does not resolve to a directory: ",
                            &candidate,
                        ));
                    }
                    current = target;
                }
                Some(Node::File { .. } | Node::Other { .. }) => {
                    return Err(error(FsErrorKind::Other, "not a directory: ", &candidate));
                }
                None => {
                    self.fault(Op::CreateDirAll, &candidate)?;
                    let id = self.next_directory;
                    self.next_directory += 1;
                    let directory = Node::Directory {
                        id,
                        access,
                        modified: self.now,
                    };
                    self.nodes.insert(candidate.clone(), directory);
                    current = candidate;
                }
            }
        }
        Ok(())
    }

    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        self.create_new_at(path, bytes, access, true)
    }

    fn creates_anchored(&self) -> bool {
        true
    }

    fn open_dir(&mut self, path: &str) -> Result<DirHandle, FsError> {
        let key = resolve(&self.nodes, path, Last::Follow)?;
        let directory = match self.nodes.get(&key) {
            Some(Node::Directory { id, .. }) => *id,
            Some(_) => return Err(error(FsErrorKind::Other, "not a directory: ", path)),
            None => return Err(error(FsErrorKind::NotFound, "no such directory: ", path)),
        };
        self.require_secure_chain(path)?;
        self.require_links_held_securely(path)?;
        let id = self.next_handle;
        self.next_handle += 1;
        self.handles.insert(id, directory);
        Ok(DirHandle::new(id))
    }

    fn close_dir(&mut self, dir: DirHandle) {
        self.handles.remove(&dir.get());
        self.readers.remove(&dir.get());
    }

    fn open_dir_to_read(&mut self, path: &str) -> Result<DirHandle, FsError> {
        let key = resolve(&self.nodes, path, Last::Follow)?;
        let directory = match self.nodes.get(&key) {
            Some(Node::Directory { id, .. }) => *id,
            Some(_) => return Err(error(FsErrorKind::Other, "not a directory: ", path)),
            None => return Err(error(FsErrorKind::NotFound, "no such directory: ", path)),
        };
        let id = self.next_handle;
        self.next_handle += 1;
        self.handles.insert(id, directory);
        self.readers.insert(id);
        Ok(DirHandle::new(id))
    }

    fn list_dir_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<String>, FsError> {
        if relative.is_empty() {
            // The held directory itself: a write handle checks it, as every other operation
            // through it does; a handle opened to read has containment only.
            let held = self.held_path(dir)?;
            if !self.readers.contains(&dir.get()) {
                self.require_held_trusted(&held)?;
            }
            return self.list_dir(&held);
        }
        let path = self.beneath_no_link(dir, relative)?;
        self.list_dir(&path)
    }

    fn read_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<u8>, FsError> {
        let path = self.beneath_no_link(dir, relative)?;
        self.read(&path)
    }

    fn read_at_in(
        &self,
        dir: DirHandle,
        relative: &str,
        window: ByteWindow,
    ) -> Result<Vec<u8>, FsError> {
        let path = self.beneath_no_link(dir, relative)?;
        self.read_at(&path, window)
    }

    fn remove_dir_all_in(&mut self, dir: DirHandle, relative: &str) -> Result<(), FsError> {
        // Every component on the way is checked and none followed; `remove_dir_all` removes a
        // link at the last name, and every link inside, without following it.
        let (parent, last) = self.walk_beneath(dir, relative, None)?;
        self.remove_dir_all(&alloc::format!("{parent}/{last}"))
    }

    fn supports_rename_in(&self) -> bool {
        true
    }

    fn supports_remove_dir_all_in(&self) -> bool {
        true
    }

    fn rename_in(&mut self, dir: DirHandle, from: &str, to: &str) -> Result<(), FsError> {
        let (from_dir, from_last) = self.walk_beneath(dir, from, None)?;
        let (to_dir, to_last) = self.walk_beneath(dir, to, None)?;
        // The entry itself moves, a link included; nothing at `to` is ever replaced.
        let source = resolve(
            &self.nodes,
            &alloc::format!("{from_dir}/{from_last}"),
            Last::NoFollow,
        )?;
        if !self.nodes.contains_key(&source) {
            return Err(error(FsErrorKind::NotFound, "no such entry: ", from));
        }
        let target = self.vacant(&alloc::format!("{to_dir}/{to_last}"))?;
        let prefix = child_prefix(&source);
        // A directory cannot move beneath itself (EINVAL on a native host): the tree would lose
        // it. Refused before anything changes.
        if target == source || target.starts_with(&prefix) {
            return Err(error(
                FsErrorKind::Other,
                "cannot move a directory beneath itself: ",
                to,
            ));
        }
        // A rename writes both directories: the one it leaves and the one it enters.
        self.fault(Op::Rename, &source)?;
        self.fault(Op::Rename, &target)?;
        let moving: Vec<String> = self
            .nodes
            .keys()
            .filter(|key| **key == source || key.starts_with(&prefix))
            .cloned()
            .collect();
        for key in moving {
            let rest = key.get(source.len()..).unwrap_or("");
            let moved = alloc::format!("{target}{rest}");
            // A directory's name that is not UTF-8 goes with it: the marker is keyed by path.
            if self.not_unicode.remove(&key) {
                self.not_unicode.insert(moved.clone());
            }
            if let Some(node) = self.nodes.remove(&key) {
                self.nodes.insert(moved, node);
            }
        }
        Ok(())
    }

    fn create_new_in(
        &mut self,
        dir: DirHandle,
        relative: &str,
        bytes: &[u8],
        access: Access,
    ) -> Result<(), FsError> {
        let (parent, last) = self.walk_beneath(dir, relative, Some(access))?;
        let path = alloc::format!("{parent}/{last}");
        // The file appears whole or not at all, and what a failed call made is taken back here, by
        // what it made: a name that held anything before the call (a dangling link included) is
        // not touched.
        let was_there = resolve(&self.nodes, &path, Last::NoFollow)
            .is_ok_and(|key| self.nodes.contains_key(&key));
        let outcome = self.create_new_at(&path, bytes, access, false);
        if outcome.is_err()
            && !was_there
            && let Ok(key) = resolve(&self.nodes, &path, Last::NoFollow)
            && let Some(Node::File { inode }) = self.nodes.remove(&key)
        {
            self.files.remove(&inode);
        }
        outcome
    }

    fn metadata_in(&self, dir: DirHandle, relative: &str) -> Result<Metadata, FsError> {
        let (parent, last) = self.locate_beneath(dir, relative)?;
        let path = alloc::format!("{parent}/{last}");
        // lstat: a link at the name is a name that exists, reported as itself (a kind of "other"),
        // not followed to something outside, and not "gone" because it points nowhere.
        let key = resolve(&self.nodes, &path, Last::NoFollow)?;
        match self.nodes.get(&key) {
            Some(Node::Symlink { modified, .. }) => {
                // As `metadata` meets its fault before it answers, so does a lookup of the link.
                self.fault(Op::Metadata, &key)?;
                Ok(Metadata::link(*modified))
            }
            _ => self.metadata(&path),
        }
    }

    fn remove_in(&mut self, dir: DirHandle, relative: &str) -> Result<(), FsError> {
        let (parent, last) = self.walk_beneath(dir, relative, None)?;
        self.remove_file(&alloc::format!("{parent}/{last}"))
    }

    fn append_in(&mut self, dir: DirHandle, relative: &str, bytes: &[u8]) -> Result<(), FsError> {
        let (parent, last) = self.walk_beneath(dir, relative, None)?;
        let path = alloc::format!("{parent}/{last}");
        // The file itself is not a link either.
        let key = resolve(&self.nodes, &path, Last::NoFollow)?;
        if matches!(self.nodes.get(&key), Some(Node::Symlink { .. })) {
            return Err(error(FsErrorKind::Other, "a link is not followed: ", &path));
        }
        self.append_at(&path, bytes, IfAbsent::Fail, false)
    }

    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        self.append_at(path, bytes, if_absent, true)
    }

    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        let source = resolve(&self.nodes, existing, Last::Follow)?;
        let inode = match self.nodes.get(&source) {
            Some(Node::File { inode }) => *inode,
            Some(Node::Directory { .. }) => {
                return Err(error(FsErrorKind::Other, "is a directory: ", existing));
            }
            Some(Node::Other { .. }) => {
                return Err(error(FsErrorKind::Other, "not a regular file: ", existing));
            }
            Some(Node::Symlink { .. }) | None => {
                return Err(error(FsErrorKind::NotFound, "no such file: ", existing));
            }
        };
        let key = self.vacant(new)?;
        self.fault(Op::HardLink, &key)?;
        self.nodes.insert(key, Node::File { inode });
        Ok(())
    }

    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        let key = resolve(&self.nodes, path, Last::NoFollow)?;
        match self.nodes.get(&key) {
            Some(Node::File { .. } | Node::Symlink { .. } | Node::Other { .. }) => {}
            Some(Node::Directory { .. }) => {
                return Err(error(FsErrorKind::Other, "is a directory: ", path));
            }
            None => return Err(error(FsErrorKind::NotFound, "no such file: ", path)),
        }
        self.fault(Op::RemoveFile, &key)?;
        self.nodes.remove(&key);
        self.collect_unnamed();
        Ok(())
    }

    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        let key = resolve(&self.nodes, path, Last::NoFollow)?;
        match self.nodes.get(&key) {
            Some(Node::Symlink { .. }) => {
                // The link goes; what it points to is never touched.
                self.fault(Op::RemoveDirAll, &key)?;
                self.nodes.remove(&key);
                return Ok(());
            }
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
        // Children before their directory: in descending byte order, an entry comes before the
        // directory holding it. Each removal meets its own fault, so a removal can stop partway.
        let prefix = child_prefix(&key);
        let mut doomed: Vec<String> = self
            .nodes
            .keys()
            .filter(|other| **other == key || other.starts_with(&prefix))
            .cloned()
            .collect();
        doomed.reverse();
        let mut outcome = Ok(());
        for entry in doomed {
            if let Err(err) = self.fault(Op::RemoveDirAll, &entry) {
                outcome = Err(err);
                break;
            }
            self.nodes.remove(&entry);
            self.not_unicode.remove(&entry);
        }
        self.collect_unnamed();
        outcome
    }
}

impl MemoryFilesystem {
    /// The path of `relative` beneath the directory `dir` holds open, found as `metadata_in` finds
    /// it, refused when its last component is a link.
    fn beneath_no_link(&self, dir: DirHandle, relative: &str) -> Result<String, FsError> {
        let (parent, last) = self.locate_beneath(dir, relative)?;
        let path = alloc::format!("{parent}/{last}");
        let key = resolve(&self.nodes, &path, Last::NoFollow)?;
        if matches!(self.nodes.get(&key), Some(Node::Symlink { .. })) {
            return Err(error(FsErrorKind::Other, "a link is not followed: ", &path));
        }
        Ok(path)
    }

    /// As [`MemoryFilesystem::walk_beneath`] without making anything: a directory that is missing
    /// is `NotFound`, and a link or an untrusted directory on the way is refused.
    fn locate_beneath(&self, dir: DirHandle, relative: &str) -> Result<(String, String), FsError> {
        let names: Vec<&str> = relative.split('/').collect();
        if names
            .iter()
            .any(|name| name.is_empty() || *name == "." || *name == ".." || name.contains('\0'))
        {
            return Err(error(FsErrorKind::InvalidPath, "not names: ", relative));
        }
        let mut current = self.held_path(dir)?;
        // A handle opened to read has containment, not the secure-path rule.
        let trust = !self.readers.contains(&dir.get());
        if trust {
            self.require_held_trusted(&current)?;
        }
        let Some((last, middle)) = names.split_last() else {
            return Err(error(FsErrorKind::InvalidPath, "not names: ", relative));
        };
        for name in middle {
            let next = if current == "/" {
                alloc::format!("/{name}")
            } else {
                alloc::format!("{current}/{name}")
            };
            let key = resolve(&self.nodes, &next, Last::NoFollow)?;
            match self.nodes.get(&key) {
                Some(Node::Directory { .. }) if trust => self.require_trusted(&next)?,
                Some(Node::Directory { .. }) => {}
                None => return Err(error(FsErrorKind::NotFound, "no such directory: ", &next)),
                Some(Node::Symlink { .. }) => {
                    return Err(error(FsErrorKind::Other, "a link is not followed: ", &next));
                }
                Some(_) => return Err(error(FsErrorKind::Other, "not a directory: ", &next)),
            }
            current = next;
        }
        Ok((
            if current == "/" {
                String::new()
            } else {
                current
            },
            String::from(*last),
        ))
    }

    /// The directory of `relative` beneath the one `dir` holds open, and the last name: every
    /// component on the way is checked as it is reached and a link is never followed. A missing
    /// directory is made when `make` says with what access.
    fn walk_beneath(
        &mut self,
        dir: DirHandle,
        relative: &str,
        make: Option<Access>,
    ) -> Result<(String, String), FsError> {
        let names: Vec<&str> = relative.split('/').collect();
        if names
            .iter()
            .any(|name| name.is_empty() || *name == "." || *name == ".." || name.contains('\0'))
        {
            return Err(error(FsErrorKind::InvalidPath, "not names: ", relative));
        }
        if self.readers.contains(&dir.get()) {
            return Err(FsError::new(
                FsErrorKind::Other,
                String::from("a directory opened to read is not written through"),
            ));
        }
        let mut current = self.held_path(dir)?;
        self.require_held_trusted(&current)?;
        let Some((last, middle)) = names.split_last() else {
            return Err(error(FsErrorKind::InvalidPath, "not names: ", relative));
        };
        for name in middle {
            let next = if current == "/" {
                alloc::format!("/{name}")
            } else {
                alloc::format!("{current}/{name}")
            };
            let key = resolve(&self.nodes, &next, Last::NoFollow)?;
            match (self.nodes.get(&key), make) {
                (Some(Node::Directory { .. }), _) => self.require_trusted(&next)?,
                (None, Some(access)) => self.create_dir_all(&next, access)?,
                (None, None) => {
                    return Err(error(FsErrorKind::NotFound, "no such directory: ", &next));
                }
                (Some(Node::Symlink { .. }), _) => {
                    return Err(error(FsErrorKind::Other, "a link is not followed: ", &next));
                }
                (Some(_), _) => return Err(error(FsErrorKind::Other, "not a directory: ", &next)),
            }
            current = next;
        }
        Ok((
            if current == "/" {
                String::new()
            } else {
                current
            },
            String::from(*last),
        ))
    }
}

impl MemoryFilesystem {
    /// `append`, with the path's trust rule when `by_path` (a call through a held directory has
    /// its own: the held directory and the walk beneath it).
    fn append_at(
        &mut self,
        path: &str,
        bytes: &[u8],
        if_absent: IfAbsent,
        by_path: bool,
    ) -> Result<(), FsError> {
        // The name itself, and what it names once a final link is followed: creation never
        // follows a final link, appending to an existing file does.
        let own = resolve(&self.nodes, path, Last::NoFollow)?;
        let key = resolve(&self.nodes, path, Last::Follow)?;
        match (self.nodes.get(&key), if_absent) {
            (Some(Node::File { .. }), _) => {
                if by_path {
                    self.require_path_trust(path, &key)?;
                }
                let fault = self.fault(Op::Append, &key)?;
                self.append_existing(&key, path, bytes, fault)
            }
            (Some(Node::Directory { .. }), _) => {
                Err(error(FsErrorKind::Other, "is a directory: ", path))
            }
            (Some(Node::Other { .. }), _) => {
                Err(error(FsErrorKind::Other, "not a regular file: ", path))
            }
            (Some(Node::Symlink { .. }) | None, IfAbsent::Fail) => {
                Err(error(FsErrorKind::NotFound, "no such file: ", path))
            }
            (Some(Node::Symlink { .. }) | None, IfAbsent::Create(access)) => {
                // The name is absent or a dangling link (a link to a file or directory was matched
                // above); vacant() refuses a link at the name itself with AlreadyExists.
                let key = self.vacant(&own)?;
                if by_path {
                    self.require_path_trust(path, &key)?;
                }
                let fault = self.fault(Op::Append, &key)?;
                let (landed, outcome) = after_fault(bytes, fault);
                self.insert_file(key, landed, access)?;
                outcome
            }
        }
    }

    /// `create_new`, with the path's trust rule when `by_path`.
    fn create_new_at(
        &mut self,
        path: &str,
        bytes: &[u8],
        access: Access,
        by_path: bool,
    ) -> Result<(), FsError> {
        let key = self.vacant(path)?;
        if by_path {
            self.require_path_trust(path, &key)?;
        }
        let fault = self.fault(Op::CreateNew, &key)?;
        let (landed, outcome) = after_fault(bytes, fault);
        self.insert_file(key, landed, access)?;
        outcome
    }

    /// The one rule for a path host and an anchored one: the directory that holds the entry (the
    /// anchored walk's held root) is one only this user can write, and so is the directory that
    /// holds any link the path passes through, since another user who could write it could
    /// repoint the link. Directories above that are the location the core resolved and
    /// canonicalised at placement: neither kind of host checks them.
    fn require_path_trust(&self, path: &str, key: &str) -> Result<(), FsError> {
        self.require_dir_trusted(parent(key))?;
        self.require_links_held_securely(path)
    }

    /// The directory holding every link the resolver follows on `path` is one only this user can
    /// write: links before the last component, a final link, and links reached through another
    /// link's target, each checked where it is held, as the resolver meets them.
    fn require_links_held_securely(&self, path: &str) -> Result<(), FsError> {
        let mut links = Vec::new();
        resolve_noting(&self.nodes, path, Last::Follow, &mut links)?;
        for link in &links {
            self.require_dir_trusted(parent(link))?;
        }
        Ok(())
    }

    /// The secure-path rule (as OpenSSH's `StrictModes`), one definition for every host: walking
    /// down from `/` to `dir`, each directory is owned by this user or by root and is not
    /// writable by group or other. The one exception is a root-owned directory with the sticky
    /// bit (`/tmp`), where others cannot rename or remove entries they do not own; the directory
    /// below it must then be this user's.
    fn require_secure_chain(&self, dir: &str) -> Result<(), FsError> {
        let end = resolve(&self.nodes, dir, Last::Follow)?;
        let mut sticky_above = false;
        let mut prefixes: Vec<&str> = end
            .match_indices('/')
            .map(|(at, _)| at)
            .filter(|at| *at > 0)
            .map(|at| end.get(..at).unwrap_or(""))
            .collect();
        prefixes.insert(0, "/");
        prefixes.push(&end);
        prefixes.dedup();
        for prefix in prefixes {
            let Some(Node::Directory { id, .. }) = self.nodes.get(prefix) else {
                continue;
            };
            let (owner, mode) = self.attrs.get(id).copied().unwrap_or((Owner::User, 0o755));
            let refused = |why: &str| Err(error(FsErrorKind::Other, why, prefix));
            if owner == Owner::Other {
                return refused("a directory another user owns: ");
            }
            if sticky_above && owner != Owner::User {
                return refused("below a sticky directory, not this user's: ");
            }
            sticky_above = false;
            if mode & 0o022 != 0 {
                if owner == Owner::Root && mode & STICKY != 0 {
                    sticky_above = true;
                } else {
                    return refused("not a directory only this user can write: ");
                }
            }
        }
        // A writable sticky directory is accepted only with this user's directory below it: one
        // that ends the chain is a directory others can write.
        if sticky_above {
            return Err(error(
                FsErrorKind::Other,
                "a sticky directory others can write, with no directory of this user's below it: ",
                &end,
            ));
        }
        Ok(())
    }

    fn require_dir_trusted(&self, dir: &str) -> Result<(), FsError> {
        self.require_secure_chain(dir)
    }

    /// The held directory itself, under the anchor rule it was opened by: this user's or root's,
    /// and writable by neither group nor other (a root-owned `0755` anchor qualifies). Beneath it,
    /// [`Self::require_trusted`]'s user-only rule applies.
    fn require_held_trusted(&self, path: &str) -> Result<(), FsError> {
        let key = resolve(&self.nodes, path, Last::NoFollow)?;
        match self.nodes.get(&key) {
            Some(Node::Directory { id, .. }) => {
                let (owner, mode) = self.attrs.get(id).copied().unwrap_or((Owner::User, 0o755));
                if matches!(owner, Owner::User | Owner::Root) && mode & 0o022 == 0 {
                    Ok(())
                } else {
                    Err(error(
                        FsErrorKind::Other,
                        "not a directory only this user can write (or root, for a held anchor): ",
                        path,
                    ))
                }
            }
            _ => Ok(()),
        }
    }

    /// A directory beneath a held one is this user's alone to write.
    fn require_trusted(&self, path: &str) -> Result<(), FsError> {
        let key = resolve(&self.nodes, path, Last::NoFollow)?;
        match self.nodes.get(&key) {
            Some(Node::Directory { id, .. }) => {
                let (owner, mode) = self.attrs.get(id).copied().unwrap_or((Owner::User, 0o755));
                if owner == Owner::User && mode & 0o022 == 0 {
                    Ok(())
                } else {
                    Err(error(
                        FsErrorKind::Other,
                        "not a directory only this user can write: ",
                        path,
                    ))
                }
            }
            _ => Ok(()),
        }
    }
}
