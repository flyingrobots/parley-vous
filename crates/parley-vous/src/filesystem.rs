//! POSIX filesystem port. Only directory descriptors outlive an operation.
mod held;
mod io;

use held::{Held, directories, parent, publish, remove_tree};
use io::{absolute, err, io_err, other, relative};
use parley_vous_core::port::{
    Access, ByteWindow, DirHandle, Filesystem, FsError, IfAbsent, Metadata,
};
use rustix::fs::{self as sys, AtFlags, Mode, OFlags};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::os::unix::fs::DirBuilderExt as _;

/// Native POSIX filesystem. Each issued handle retains its original directory identity.
#[derive(Default, Debug)]
pub struct NativeFilesystem {
    handles: BTreeMap<u64, Held>,
    last: u64,
}

impl NativeFilesystem {
    fn issue(&mut self, file: File, writable: bool) -> Result<DirHandle, FsError> {
        self.last = self
            .last
            .checked_add(1)
            .ok_or_else(|| other("directory handles exhausted"))?;
        self.handles.insert(self.last, Held { file, writable });
        Ok(DirHandle::new(self.last))
    }

    fn held(&self, handle: DirHandle, writing: bool) -> Result<&Held, FsError> {
        let h = self
            .handles
            .get(&handle.get())
            .ok_or_else(|| other("closed directory handle"))?;
        if writing && !h.writable {
            return Err(other("read-only directory handle"));
        }
        Ok(h)
    }
}

impl Filesystem for NativeFilesystem {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        io::read_file(io::open_read(sys::CWD, absolute(path)?, false)?, None)
    }
    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        io::read_file(
            io::open_read(sys::CWD, absolute(path)?, false)?,
            Some(window),
        )
    }
    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        io::metadata(&sys::stat(absolute(path)?).map_err(err)?)
    }
    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        let file = sys::open(
            absolute(path)?,
            OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::RDONLY,
            Mode::empty(),
        )
        .map_err(err)?;
        io::names(&file)
    }
    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        fs::canonicalize(absolute(path)?)
            .map_err(io_err)?
            .into_os_string()
            .into_string()
            .map_err(|_| io::not_unicode())
    }
    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(match access {
                Access::OwnerOnly => 0o700,
                Access::Default => 0o777,
            })
            .create(absolute(path)?)
            .map_err(|e| other(&e.to_string()))
    }
    fn create_new(&mut self, path: &str, data: &[u8], access: Access) -> Result<(), FsError> {
        let fd = sys::open(absolute(path)?, io::EXCLUSIVE, io::mode(access, false)).map_err(err)?;
        io::write_close(File::from(fd), data, false)
    }
    fn append(&mut self, path: &str, data: &[u8], absent: IfAbsent) -> Result<(), FsError> {
        io::append_path(absolute(path)?, data, absent)
    }
    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        fs::hard_link(absolute(existing)?, absolute(new)?).map_err(io_err)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        fs::remove_file(absolute(path)?).map_err(io_err)
    }
    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        let path = absolute(path)?;
        if path == "/" {
            return Err(other("cannot remove the filesystem root"));
        }
        fs::remove_dir_all(path).map_err(io_err)
    }
    fn creates_anchored(&self) -> bool {
        true
    }
    fn open_dir(&mut self, path: &str) -> Result<DirHandle, FsError> {
        self.issue(held::secure_root(absolute(path)?)?, true)
    }
    fn open_dir_to_read(&mut self, path: &str) -> Result<DirHandle, FsError> {
        let dir = sys::open(
            absolute(path)?,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map_err(err)?;
        self.issue(dir.into(), false)
    }
    fn close_dir(&mut self, handle: DirHandle) {
        self.handles.remove(&handle.get());
    }

    fn create_new_in(
        &mut self,
        handle: DirHandle,
        path: &str,
        bytes: &[u8],
        access: Access,
    ) -> Result<(), FsError> {
        let path = relative(path, false)?;
        let (dir, name) = parent(self.held(handle, true)?, path, true)?;
        publish(&dir, name, bytes, access)
    }
    fn remove_in(&mut self, handle: DirHandle, path: &str) -> Result<(), FsError> {
        let path = relative(path, false)?;
        let (dir, name) = parent(self.held(handle, true)?, path, false)?;
        sys::unlinkat(dir, name, AtFlags::empty()).map_err(err)
    }
    fn metadata_in(&self, handle: DirHandle, path: &str) -> Result<Metadata, FsError> {
        let path = relative(path, false)?;
        let (dir, name) = parent(self.held(handle, false)?, path, false)?;
        io::metadata(&sys::statat(dir, name, AtFlags::SYMLINK_NOFOLLOW).map_err(err)?)
    }
    fn list_dir_in(&self, handle: DirHandle, path: &str) -> Result<Vec<String>, FsError> {
        let path = relative(path, true)?;
        let dir = directories(self.held(handle, false)?, path, false)?;
        io::names(&dir)
    }
    fn read_in(&self, handle: DirHandle, path: &str) -> Result<Vec<u8>, FsError> {
        self.read_held(handle, path, None)
    }
    fn read_at_in(
        &self,
        handle: DirHandle,
        path: &str,
        window: ByteWindow,
    ) -> Result<Vec<u8>, FsError> {
        self.read_held(handle, path, Some(window))
    }
    fn remove_dir_all_in(&mut self, handle: DirHandle, path: &str) -> Result<(), FsError> {
        let path = relative(path, false)?;
        let (dir, name) = parent(self.held(handle, true)?, path, false)?;
        remove_tree(&dir, name)
    }
    fn supports_remove_dir_all_in(&self) -> bool {
        true
    }
    fn rename_in(&mut self, handle: DirHandle, src: &str, dest: &str) -> Result<(), FsError> {
        let src = relative(src, false)?;
        let dest = relative(dest, false)?;
        let held = self.held(handle, true)?;
        let (from, a) = parent(held, src, false)?;
        if dest == src
            || dest
                .strip_prefix(src)
                .is_some_and(|tail| tail.starts_with('/'))
        {
            let source = sys::statat(&from, a, AtFlags::SYMLINK_NOFOLLOW).map_err(err)?;
            if dest == src
                && sys::FileType::from_raw_mode(source.st_mode) != sys::FileType::Directory
            {
                return Err(err(rustix::io::Errno::EXIST));
            }
            return Err(other("cannot rename onto or beneath the source"));
        }
        let (to, b) = parent(held, dest, false)?;
        held::rename(&from, a, &to, b)
    }
    fn supports_rename_in(&self) -> bool {
        held::CAN_RENAME
    }
    fn append_in(&mut self, handle: DirHandle, path: &str, bytes: &[u8]) -> Result<(), FsError> {
        let path = relative(path, false)?;
        let (dir, name) = parent(self.held(handle, true)?, path, false)?;
        let fd =
            sys::openat(dir, name, io::APPEND | OFlags::NOFOLLOW, Mode::empty()).map_err(err)?;
        io::write_close(fd.into(), bytes, true)
    }
}

impl NativeFilesystem {
    fn read_held(
        &self,
        handle: DirHandle,
        path: &str,
        window: Option<ByteWindow>,
    ) -> Result<Vec<u8>, FsError> {
        let path = relative(path, false)?;
        let (dir, name) = parent(self.held(handle, false)?, path, false)?;
        io::read_file(io::open_read(dir, name, true)?, window)
    }
}
