//! This module owns the overlay a dry run's retention pass runs on (spec §4.3): a [`Filesystem`]
//! that reads through to the host and keeps every change to itself.
//!
//! A dry run is the live pass, the same recovery and deletion code, run against an [`Overlay`]
//! of the host's filesystem. So it cannot drift from a live pass: it decides as one would, and
//! reports it as what would be done. Nothing reaches the host. The overlay makes only the writes
//! the host makes ([`Capabilities::probe`]). It cannot foresee a write the host would fail when
//! a live pass tried it (a full disk, a permission changed meanwhile); such a failure can only
//! make a live pass do less than the dry run reported.
//!
//! The overlay models the one directory retention acts in, the receipt directory held open,
//! by its top-level names: each name the pass has renamed, removed or created is recorded, and
//! every other name, and everything beneath a name, is the host's. Reads beneath the held
//! directory go to the host under the name an entry has there now; writes change only the
//! record. Retention renames, removes and creates only top-level names, so the record is
//! complete for it; an operation the overlay cannot model (a write beneath a name, a write by
//! path, holding another directory open) is refused, and refusing is never a mutation.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::port::{
    Access, ByteWindow, DirHandle, EntryKind, Filesystem, FsError, FsErrorKind, IfAbsent, Metadata,
    UnixNanos,
};

/// What the pass made of a top-level name.
#[derive(Debug, Clone)]
enum Entry {
    /// Nothing is there now.
    Gone,
    /// The host's entry that had this name is there now.
    Host(String),
    /// A file the pass created (the lock): its bytes.
    Created(Vec<u8>),
}

/// Where a name leads now.
enum Target<'a> {
    Host(&'a str),
    Created(&'a [u8]),
}

/// The writes beneath a held directory the host can make, as [`Capabilities::probe`] found:
/// the overlay refuses one the host would refuse, so the simulated pass does no more than a
/// live one.
#[derive(Debug, Clone, Copy)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one independent capability per write operation the pass uses"
)]
pub(super) struct Capabilities {
    create: bool,
    rename: bool,
    remove: bool,
    remove_dir: bool,
}

impl Capabilities {
    /// Asks the host, without changing anything, which writes beneath `dir` it makes: each is
    /// called with an empty name, which a host that implements it refuses with
    /// [`FsErrorKind::InvalidPath`] before it acts (the port's contract), and one that does not
    /// refuses otherwise (the trait's default).
    pub(super) fn probe<F: Filesystem>(host: &mut F, dir: DirHandle) -> Self {
        let made = |outcome: Result<(), FsError>| {
            outcome.is_err_and(|e| e.kind() == FsErrorKind::InvalidPath)
        };
        Self {
            create: made(host.create_new_in(dir, "", &[], Access::OwnerOnly)),
            rename: made(host.rename_in(dir, "", "")),
            remove: made(host.remove_in(dir, "")),
            remove_dir: made(host.remove_dir_all_in(dir, "")),
        }
    }
}

/// A host filesystem seen through the changes of a pass that never reach it.
pub(super) struct Overlay<'a, F> {
    host: &'a F,
    can: Capabilities,
    names: BTreeMap<String, Entry>,
}

impl<'a, F: Filesystem> Overlay<'a, F> {
    /// The host as it is, with no change yet, making the writes `can` says the host makes.
    pub(super) fn new(host: &'a F, can: Capabilities) -> Self {
        Self {
            host,
            can,
            names: BTreeMap::new(),
        }
    }

    /// Where the top-level `name` leads now, or `None` when the pass removed what was there.
    fn target<'s>(&'s self, name: &'s str) -> Option<Target<'s>> {
        match self.names.get(name) {
            None => Some(Target::Host(name)),
            Some(Entry::Gone) => None,
            Some(Entry::Host(host)) => Some(Target::Host(host)),
            Some(Entry::Created(bytes)) => Some(Target::Created(bytes)),
        }
    }

    /// What the top-level `name` is now, looked at without following a link.
    fn look(&self, dir: DirHandle, name: &str) -> Result<Metadata, FsError> {
        match self.target(name) {
            None => Err(not_found(name)),
            Some(Target::Host(host)) => self.host.metadata_in(dir, host),
            Some(Target::Created(bytes)) => Ok(Metadata::new(
                EntryKind::File,
                u64::try_from(bytes.len()).unwrap_or(u64::MAX),
                UnixNanos::new(0),
            )),
        }
    }

    /// `relative` with its first name replaced by the host's name for what is there now.
    fn host_path(&self, relative: &str) -> Result<HostPath, FsError> {
        let (first, rest) = relative.split_once('/').unwrap_or((relative, ""));
        match self.target(first) {
            Some(Target::Created(bytes)) if rest.is_empty() => {
                Ok(HostPath::Created(bytes.to_vec()))
            }
            // Nothing there, or a path beneath a file the pass created.
            None | Some(Target::Created(_)) => Err(not_found(relative)),
            Some(Target::Host(host)) if rest.is_empty() => Ok(HostPath::Path(String::from(host))),
            Some(Target::Host(host)) => Ok(HostPath::Path(alloc::format!("{host}/{rest}"))),
        }
    }
}

/// Where a read beneath the held directory goes.
enum HostPath {
    Path(String),
    Created(Vec<u8>),
}

fn not_found(name: &str) -> FsError {
    FsError::new(
        FsErrorKind::NotFound,
        alloc::format!("not there in the dry run's view: {name}"),
    )
}

fn refused() -> FsError {
    FsError::new(
        FsErrorKind::Other,
        String::from("a dry run's overlay does not model this operation"),
    )
}

/// A top-level name: one name, not a path.
fn top_level(relative: &str) -> Result<&str, FsError> {
    if relative.is_empty() || relative.contains('/') {
        Err(refused())
    } else {
        Ok(relative)
    }
}

impl<F: Filesystem> Filesystem for Overlay<'_, F> {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        let _ = path;
        Err(refused())
    }

    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        let _ = (path, window);
        Err(refused())
    }

    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        let _ = path;
        Err(refused())
    }

    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        let _ = path;
        Err(refused())
    }

    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        let _ = path;
        Err(refused())
    }

    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        let _ = (path, access);
        Err(refused())
    }

    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        let _ = (path, bytes, access);
        Err(refused())
    }

    fn creates_anchored(&self) -> bool {
        self.host.creates_anchored()
    }

    fn create_new_in(
        &mut self,
        dir: DirHandle,
        relative: &str,
        bytes: &[u8],
        access: Access,
    ) -> Result<(), FsError> {
        let _ = access;
        if !self.can.create {
            return Err(refused());
        }
        let name = top_level(relative)?;
        match self.look(dir, name) {
            Ok(_) => Err(FsError::new(
                FsErrorKind::AlreadyExists,
                alloc::format!("already there in the dry run's view: {name}"),
            )),
            Err(e) if e.kind() == FsErrorKind::NotFound => {
                self.names
                    .insert(String::from(name), Entry::Created(bytes.to_vec()));
                Ok(())
            }
            Err(e) => Err(e),
        }
    }

    fn remove_in(&mut self, dir: DirHandle, relative: &str) -> Result<(), FsError> {
        if !self.can.remove {
            return Err(refused());
        }
        let name = top_level(relative)?;
        let meta = self.look(dir, name)?;
        if meta.kind() == EntryKind::Directory && !meta.is_link() {
            return Err(FsError::new(
                FsErrorKind::Other,
                alloc::format!("is a directory: {name}"),
            ));
        }
        self.names.insert(String::from(name), Entry::Gone);
        Ok(())
    }

    fn remove_dir_all_in(&mut self, dir: DirHandle, relative: &str) -> Result<(), FsError> {
        if !self.can.remove_dir {
            return Err(refused());
        }
        let name = top_level(relative)?;
        let meta = self.look(dir, name)?;
        // As the host would: a link is removed, not followed; a file is not a directory.
        if meta.kind() != EntryKind::Directory && !meta.is_link() {
            return Err(FsError::new(
                FsErrorKind::Other,
                alloc::format!("not a directory: {name}"),
            ));
        }
        self.names.insert(String::from(name), Entry::Gone);
        Ok(())
    }

    fn rename_in(&mut self, dir: DirHandle, from: &str, to: &str) -> Result<(), FsError> {
        if !self.can.rename {
            return Err(refused());
        }
        let from = top_level(from)?;
        let to = top_level(to)?;
        self.look(dir, from)?;
        match self.look(dir, to) {
            Ok(_) => {
                return Err(FsError::new(
                    FsErrorKind::AlreadyExists,
                    alloc::format!("already there in the dry run's view: {to}"),
                ));
            }
            Err(e) if e.kind() == FsErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        let moved = match self.names.get(from) {
            None => Entry::Host(String::from(from)),
            Some(entry) => entry.clone(),
        };
        self.names.insert(String::from(to), moved);
        self.names.insert(String::from(from), Entry::Gone);
        Ok(())
    }

    fn metadata_in(&self, dir: DirHandle, relative: &str) -> Result<Metadata, FsError> {
        match self.host_path(relative)? {
            HostPath::Path(path) => self.host.metadata_in(dir, &path),
            HostPath::Created(bytes) => Ok(Metadata::new(
                EntryKind::File,
                u64::try_from(bytes.len()).unwrap_or(u64::MAX),
                UnixNanos::new(0),
            )),
        }
    }

    fn list_dir_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<String>, FsError> {
        if !relative.is_empty() {
            return match self.host_path(relative)? {
                HostPath::Path(path) => self.host.list_dir_in(dir, &path),
                HostPath::Created(_) => Err(FsError::new(
                    FsErrorKind::Other,
                    alloc::format!("not a directory: {relative}"),
                )),
            };
        }
        let mut names: Vec<String> = self
            .host
            .list_dir_in(dir, "")?
            .into_iter()
            .filter(|name| !self.names.contains_key(name))
            .collect();
        names.extend(
            self.names
                .keys()
                .filter(|name| self.look(dir, name).is_ok())
                .cloned(),
        );
        Ok(names)
    }

    fn read_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<u8>, FsError> {
        match self.host_path(relative)? {
            HostPath::Path(path) => self.host.read_in(dir, &path),
            HostPath::Created(bytes) => Ok(bytes),
        }
    }

    fn read_at_in(
        &self,
        dir: DirHandle,
        relative: &str,
        window: ByteWindow,
    ) -> Result<Vec<u8>, FsError> {
        match self.host_path(relative)? {
            HostPath::Path(path) => self.host.read_at_in(dir, &path, window),
            HostPath::Created(bytes) => {
                let start = usize::try_from(window.offset())
                    .unwrap_or(usize::MAX)
                    .min(bytes.len());
                let len = usize::try_from(window.max_len()).unwrap_or(usize::MAX);
                let end = start.saturating_add(len).min(bytes.len());
                Ok(bytes.get(start..end).map_or_else(Vec::new, <[u8]>::to_vec))
            }
        }
    }

    fn append_in(&mut self, dir: DirHandle, relative: &str, bytes: &[u8]) -> Result<(), FsError> {
        let _ = (dir, relative, bytes);
        Err(refused())
    }

    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        let _ = (path, bytes, if_absent);
        Err(refused())
    }

    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        let _ = (existing, new);
        Err(refused())
    }

    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        let _ = path;
        Err(refused())
    }

    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        let _ = path;
        Err(refused())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "test code fails loudly")]

    use alloc::vec;

    use super::*;
    use crate::memory::MemoryFilesystem;

    /// A host with `/d/a` (a file), `/d/s/1.json` (a directory), held open.
    fn host() -> (MemoryFilesystem, DirHandle) {
        let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
        fs.create_dir_all("/d/s", Access::Default).unwrap();
        fs.create_new("/d/a", b"a", Access::Default).unwrap();
        fs.create_new("/d/s/1.json", b"{}", Access::Default)
            .unwrap();
        let dir = fs.open_dir("/d").unwrap();
        (fs, dir)
    }

    fn all() -> Capabilities {
        Capabilities {
            create: true,
            rename: true,
            remove: true,
            remove_dir: true,
        }
    }

    #[test]
    fn the_probe_finds_what_the_host_makes_and_changes_nothing() {
        let (mut host, dir) = host();
        let can = Capabilities::probe(&mut host, dir);
        assert!(can.create && can.rename && can.remove && can.remove_dir);
        assert_eq!(listed(&host, dir), vec!["a", "s"]);
    }

    #[test]
    fn a_write_the_host_cannot_make_is_refused_in_the_view() {
        let (host, dir) = host();
        let mut overlay = Overlay::new(
            &host,
            Capabilities {
                rename: false,
                ..all()
            },
        );
        assert!(overlay.rename_in(dir, "a", "b").is_err());
        assert_eq!(listed(&overlay, dir), vec!["a", "s"]);
    }

    fn listed<F: Filesystem>(fs: &F, dir: DirHandle) -> Vec<String> {
        let mut names = fs.list_dir_in(dir, "").unwrap();
        names.sort();
        names
    }

    #[test]
    fn a_rename_moves_the_name_in_the_view_and_never_on_the_host() {
        let (host, dir) = host();
        let mut overlay = Overlay::new(&host, all());
        overlay.rename_in(dir, "a", "b").unwrap();
        overlay.rename_in(dir, "s", "t").unwrap();
        assert_eq!(listed(&overlay, dir), vec!["b", "t"]);
        assert_eq!(overlay.read_in(dir, "b").unwrap(), b"a");
        assert_eq!(overlay.read_in(dir, "t/1.json").unwrap(), b"{}");
        assert_eq!(
            overlay.metadata_in(dir, "a").unwrap_err().kind(),
            FsErrorKind::NotFound
        );
        assert_eq!(listed(&host, dir), vec!["a", "s"]);
    }

    #[test]
    fn a_rename_never_replaces_in_the_view() {
        let (host, dir) = host();
        let mut overlay = Overlay::new(&host, all());
        let refused = overlay.rename_in(dir, "a", "s").unwrap_err();
        assert_eq!(refused.kind(), FsErrorKind::AlreadyExists);
        assert_eq!(listed(&overlay, dir), vec!["a", "s"]);
    }

    #[test]
    fn removals_and_a_created_lock_stay_in_the_view() {
        let (host, dir) = host();
        let mut overlay = Overlay::new(&host, all());
        overlay
            .create_new_in(dir, "lock", b"x", Access::OwnerOnly)
            .unwrap();
        assert_eq!(
            overlay
                .create_new_in(dir, "lock", b"y", Access::OwnerOnly)
                .unwrap_err()
                .kind(),
            FsErrorKind::AlreadyExists
        );
        overlay.remove_in(dir, "a").unwrap();
        assert!(
            overlay.remove_in(dir, "s").is_err(),
            "a directory is not a file"
        );
        overlay.remove_dir_all_in(dir, "s").unwrap();
        assert_eq!(listed(&overlay, dir), vec!["lock"]);
        overlay.remove_in(dir, "lock").unwrap();
        assert_eq!(listed(&overlay, dir), Vec::<String>::new());
        assert_eq!(listed(&host, dir), vec!["a", "s"]);
        assert_eq!(host.read("/d/s/1.json").unwrap(), b"{}");
    }

    #[test]
    fn writes_it_cannot_model_are_refused() {
        let (host, dir) = host();
        let mut overlay = Overlay::new(&host, all());
        assert!(overlay.remove_in(dir, "s/1.json").is_err());
        assert!(overlay.append_in(dir, "a", b"more").is_err());
        assert!(overlay.create_new("/d/z", b"z", Access::Default).is_err());
        assert_eq!(host.read("/d/a").unwrap(), b"a");
    }
}
