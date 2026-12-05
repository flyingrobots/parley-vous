//! This module owns failure injection for the in-memory filesystem: which operation on which
//! paths fails, how, and for how many calls.

use alloc::string::String;
use alloc::vec::Vec;

use crate::port::FsErrorKind;

/// A filesystem operation a fault can be attached to: one per [`Filesystem`] method.
///
/// [`Filesystem`]: crate::port::Filesystem
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Op {
    /// [`Filesystem::read`](crate::port::Filesystem::read).
    Read,
    /// [`Filesystem::read_at`](crate::port::Filesystem::read_at).
    ReadAt,
    /// [`Filesystem::metadata`](crate::port::Filesystem::metadata).
    Metadata,
    /// [`Filesystem::list_dir`](crate::port::Filesystem::list_dir).
    ListDir,
    /// [`Filesystem::canonicalize`](crate::port::Filesystem::canonicalize).
    Canonicalize,
    /// [`Filesystem::create_dir_all`](crate::port::Filesystem::create_dir_all).
    CreateDirAll,
    /// [`Filesystem::create_new`](crate::port::Filesystem::create_new).
    CreateNew,
    /// [`Filesystem::append`](crate::port::Filesystem::append).
    Append,
    /// [`Filesystem::hard_link`](crate::port::Filesystem::hard_link), matched on its `new` path.
    HardLink,
    /// [`Filesystem::remove_file`](crate::port::Filesystem::remove_file).
    RemoveFile,
    /// [`Filesystem::remove_dir_all`](crate::port::Filesystem::remove_dir_all).
    RemoveDirAll,
    /// [`Filesystem::rename_in`](crate::port::Filesystem::rename_in), matched on its `from`
    /// path and then on its `to` path, since a rename writes both directories.
    Rename,
}

/// Which paths a fault applies to. A path here is normalised, as every path the core passes is
/// ([`MemoryFilesystem::inject`](super::MemoryFilesystem::inject) refuses any other), and holds
/// no symbolic link: it is compared with the path the operation acts on after the in-memory
/// filesystem resolved it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paths<'a> {
    /// This path only.
    Exactly(&'a str),
    /// This directory and everything below it.
    Under(&'a str),
}

/// What happens instead of the operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// The operation fails before any effect, with this kind and message. Permission denied, a
    /// read-only directory, a full disk and an I/O error are `Refuse(FsErrorKind::Other, ..)`.
    /// The kind is one the operation can report: `NotFound` and `Other` on any operation,
    /// `AlreadyExists` on `CreateNew`, `Append` and `HardLink`, `NotUnicode` on `ListDir`. A
    /// short write is [`Fault::ShortWrite`], and `InvalidPath` is decided before any fault.
    Refuse(FsErrorKind, String),
    /// [`Op::Append`] only: the first `written` bytes reach the file, then the call fails with
    /// [`FsErrorKind::ShortWrite`]. `written` is clamped below the length of the bytes, so a
    /// short write is always short.
    ShortWrite {
        /// How many bytes reach the file.
        written: u64,
    },
    /// [`Op::CreateNew`] and [`Op::Append`] only: the effect happens in full (the file is
    /// created, the bytes land, the time is stamped), then the call fails with
    /// [`FsErrorKind::Other`] and this message, as a failure reported at flush or close does.
    FailAfterEffect(String),
    /// [`Op::CreateNew`] and [`Op::Append`] only: the first `written` bytes reach the file (a
    /// new file is created holding them), then the call fails with [`FsErrorKind::Other`] and
    /// `message`, as a write that fails partway (a full disk) does. `written` is clamped below
    /// the length of the bytes.
    PartialWrite {
        /// How many bytes reach the file.
        written: u64,
        /// The host's description of the failure.
        message: String,
    },
}

/// A fault attached by [`MemoryFilesystem::inject`](super::MemoryFilesystem::inject), for
/// [`MemoryFilesystem::clear_fault`](super::MemoryFilesystem::clear_fault).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FaultId(u64);

/// The paths a fault covers, owned.
#[derive(Debug, Clone)]
enum Scope {
    Exactly(String),
    Under(String),
}

impl Scope {
    fn covers(&self, key: &str) -> bool {
        match self {
            Scope::Exactly(path) => key == path,
            Scope::Under(dir) => {
                dir == "/"
                    || key == dir
                    || key
                        .strip_prefix(dir.as_str())
                        .is_some_and(|rest| rest.starts_with('/'))
            }
        }
    }
}

/// The faults attached to one in-memory filesystem, in the order they were added.
#[derive(Debug, Clone, Default)]
pub(super) struct Faults {
    entries: Vec<Entry>,
    next_id: u64,
}

#[derive(Debug, Clone)]
struct Entry {
    id: FaultId,
    ops: Vec<Op>,
    scope: Scope,
    fault: Fault,
    /// Matching calls still to let through.
    skip: u32,
    /// Matching calls still to fail; `None` is every one.
    remaining: Option<u32>,
}

impl Faults {
    pub(super) fn add(
        &mut self,
        ops: &[Op],
        paths: Paths<'_>,
        fault: Fault,
        skip: u32,
        times: Option<u32>,
    ) -> FaultId {
        let id = FaultId(self.next_id);
        self.next_id = self.next_id.saturating_add(1);
        let scope = match paths {
            Paths::Exactly(path) => Scope::Exactly(String::from(path)),
            Paths::Under(dir) => Scope::Under(String::from(dir)),
        };
        self.entries.push(Entry {
            id,
            ops: ops.to_vec(),
            scope,
            fault,
            skip,
            remaining: times,
        });
        id
    }

    pub(super) fn clear(&mut self, id: FaultId) {
        self.entries.retain(|entry| entry.id != id);
    }

    pub(super) fn clear_all(&mut self) {
        self.entries.clear();
    }

    /// The fault the next `op` on `key` meets, if any; counts the call against the fault that
    /// decides it.
    pub(super) fn meet(&mut self, op: Op, key: &str) -> Option<Fault> {
        let entry = self.entries.iter_mut().find(|entry| {
            entry.ops.contains(&op) && entry.scope.covers(key) && entry.remaining != Some(0)
        })?;
        if entry.skip > 0 {
            entry.skip -= 1;
            return None;
        }
        if let Some(remaining) = entry.remaining.as_mut() {
            *remaining = remaining.saturating_sub(1);
        }
        Some(entry.fault.clone())
    }
}
