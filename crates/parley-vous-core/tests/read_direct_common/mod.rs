//! A filesystem that counts what a load reads, shared by the direct drill-down's differential test
//! and the scale measurement (flyingrobots/parley-vous#432).

#![allow(
    unreachable_pub,
    dead_code,
    reason = "a test helper, shared by several test files"
)]

use std::cell::RefCell;
use std::collections::BTreeSet;

use parley_vous_core::memory::MemoryFilesystem;
use parley_vous_core::port::{
    Access, ByteWindow, Filesystem, FsError, FsErrorKind, IfAbsent, Metadata,
};

/// What a load asked of the filesystem.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tally {
    /// Each file whose bytes were read (`read` or `read_at`), each once.
    pub files: BTreeSet<String>,
    /// Calls to `read` and `read_at`.
    pub reads: usize,
    /// Bytes those calls returned.
    pub bytes: usize,
    /// Calls to `metadata`.
    pub metadata: usize,
    /// Calls to `list_dir`.
    pub listings: usize,
}

/// A read-only view of an in-memory filesystem that counts every read. A load only reads, so its
/// writes fail.
pub struct Counted<'a> {
    inner: &'a MemoryFilesystem,
    tally: RefCell<Tally>,
}

impl<'a> Counted<'a> {
    pub fn new(inner: &'a MemoryFilesystem) -> Self {
        Self {
            inner,
            tally: RefCell::new(Tally::default()),
        }
    }

    pub fn tally(&self) -> Tally {
        self.tally.borrow().clone()
    }

    fn bytes(&self, path: &str, got: &Result<Vec<u8>, FsError>) {
        let mut t = self.tally.borrow_mut();
        t.files.insert(path.to_owned());
        t.reads += 1;
        t.bytes += got.as_ref().map_or(0, Vec::len);
    }
}

fn refused() -> FsError {
    FsError::new(FsErrorKind::Other, "a load does not write".to_owned())
}

impl Filesystem for Counted<'_> {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        let got = self.inner.read(path);
        self.bytes(path, &got);
        got
    }

    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        let got = self.inner.read_at(path, window);
        self.bytes(path, &got);
        got
    }

    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        self.tally.borrow_mut().metadata += 1;
        self.inner.metadata(path)
    }

    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        self.tally.borrow_mut().listings += 1;
        self.inner.list_dir(path)
    }

    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        self.inner.canonicalize(path)
    }

    fn create_dir_all(&mut self, _: &str, _: Access) -> Result<(), FsError> {
        Err(refused())
    }

    fn create_new(&mut self, _: &str, _: &[u8], _: Access) -> Result<(), FsError> {
        Err(refused())
    }

    fn append(&mut self, _: &str, _: &[u8], _: IfAbsent) -> Result<(), FsError> {
        Err(refused())
    }

    fn hard_link(&mut self, _: &str, _: &str) -> Result<(), FsError> {
        Err(refused())
    }

    fn remove_file(&mut self, _: &str) -> Result<(), FsError> {
        Err(refused())
    }

    fn remove_dir_all(&mut self, _: &str) -> Result<(), FsError> {
        Err(refused())
    }
}
