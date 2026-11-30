//! This module owns the in-memory filesystem.

use alloc::string::String;
use alloc::vec::Vec;

use crate::port::{
    Access, ByteWindow, Filesystem, FsError, FsErrorKind, IfAbsent, Metadata, UnixNanos,
};

/// A filesystem held in memory: directories, files with more than one name, and symbolic links.
/// It starts with the root directory `/` only.
#[derive(Debug, Clone, Default)]
pub struct MemoryFilesystem {
    now: Option<UnixNanos>,
}

fn not_implemented() -> FsError {
    FsError::new(FsErrorKind::Other, "not implemented".into())
}

impl MemoryFilesystem {
    /// A filesystem holding only the root directory, whose clock reads the epoch.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the time every later change is stamped with.
    pub fn set_time(&mut self, now: UnixNanos) {
        let _ = (now, self.now);
    }

    /// Makes `link` a symbolic link to `target`, which may be relative to `link`'s directory and
    /// need not exist.
    ///
    /// # Errors
    ///
    /// As [`Filesystem::create_new`].
    pub fn symlink(&mut self, link: &str, target: &str) -> Result<(), FsError> {
        let _ = (link, target);
        Err(not_implemented())
    }

    /// The access the file or directory at `path` was created with, following symbolic links, or
    /// `None` when nothing is there.
    pub fn access(&self, path: &str) -> Option<Access> {
        let _ = path;
        None
    }
}

impl Filesystem for MemoryFilesystem {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        let _ = path;
        Ok(Vec::new())
    }

    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        let _ = (path, window);
        Ok(Vec::new())
    }

    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        let _ = path;
        Err(not_implemented())
    }

    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        let _ = path;
        Ok(Vec::new())
    }

    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        let _ = path;
        Err(not_implemented())
    }

    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        let _ = (path, access);
        Ok(())
    }

    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        let _ = (path, bytes, access);
        Ok(())
    }

    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        let _ = (path, bytes, if_absent);
        Ok(())
    }

    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        let _ = (existing, new);
        Ok(())
    }

    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        let _ = path;
        Ok(())
    }

    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        let _ = path;
        Ok(())
    }
}
