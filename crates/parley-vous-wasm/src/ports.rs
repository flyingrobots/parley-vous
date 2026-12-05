//! This module owns [`ImportedPorts`]: the core's five port traits, each implemented over the
//! module's imports. Each trait method calls the import of the same name and converts its values;
//! the trait method's documentation is the contract the host fulfils.

use alloc::string::String;
use alloc::vec::Vec;

use parley_vous_core::port::{
    Access, ByteWindow, Clock, DirHandle, EnvError, Environment, Filesystem, FsError, FsErrorKind,
    IfAbsent, Metadata, MonotonicNanos, Randomness, StreamError, StreamName, Streams, UnixMillis,
};

use crate::bindings::parley_vous::core::types as wit;
use crate::bindings::parley_vous::core::{clock, environment, filesystem, randomness, streams};
use crate::convert::{
    access_to_wit, entry_metadata_from_wit, env_error_from_wit, fs_error_from_wit, handle_from_wit,
    handle_to_wit, if_absent_to_wit, metadata_from_wit, stream_to_wit, window_to_wit,
};
use crate::runtime::trap;

/// The host's ports, reached through the module's imports. It holds nothing: the host holds every
/// resource, an open directory included, and each call completes before it returns.
pub(crate) struct ImportedPorts;

/// The error for a handle no host of this boundary issued, which is never passed to the host.
fn not_a_handle() -> FsError {
    FsError::new(
        FsErrorKind::Other,
        String::from("not a directory handle this host issued"),
    )
}

/// Calls `call` with the host's number for `dir`, or refuses a handle no host could have issued.
fn with_handle<T>(
    dir: DirHandle,
    call: impl FnOnce(u32) -> Result<T, wit::FsError>,
) -> Result<T, FsError> {
    let Some(handle) = handle_to_wit(dir) else {
        return Err(not_a_handle());
    };
    call(handle).map_err(fs_error_from_wit)
}

impl Filesystem for ImportedPorts {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        filesystem::read(path).map_err(fs_error_from_wit)
    }

    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        filesystem::read_at(path, window_to_wit(window)).map_err(fs_error_from_wit)
    }

    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        filesystem::metadata(path)
            .map(metadata_from_wit)
            .map_err(fs_error_from_wit)
    }

    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        filesystem::list_dir(path).map_err(fs_error_from_wit)
    }

    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        filesystem::canonicalize(path).map_err(fs_error_from_wit)
    }

    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        filesystem::create_dir_all(path, access_to_wit(access)).map_err(fs_error_from_wit)
    }

    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        filesystem::create_new(path, bytes, access_to_wit(access)).map_err(fs_error_from_wit)
    }

    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        filesystem::append(path, bytes, if_absent_to_wit(if_absent)).map_err(fs_error_from_wit)
    }

    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        filesystem::hard_link(existing, new).map_err(fs_error_from_wit)
    }

    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        filesystem::remove_file(path).map_err(fs_error_from_wit)
    }

    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        filesystem::remove_dir_all(path).map_err(fs_error_from_wit)
    }

    fn creates_anchored(&self) -> bool {
        filesystem::creates_anchored()
    }

    fn open_dir(&mut self, path: &str) -> Result<DirHandle, FsError> {
        filesystem::open_dir(path)
            .map(handle_from_wit)
            .map_err(fs_error_from_wit)
    }

    fn close_dir(&mut self, dir: DirHandle) {
        // A handle no host issued is not open, and closing one that is not open is ignored.
        if let Some(handle) = handle_to_wit(dir) {
            filesystem::close_dir(handle);
        }
    }

    fn create_new_in(
        &mut self,
        dir: DirHandle,
        relative: &str,
        bytes: &[u8],
        access: Access,
    ) -> Result<(), FsError> {
        with_handle(dir, |handle| {
            filesystem::create_new_in(handle, relative, bytes, access_to_wit(access))
        })
    }

    fn remove_in(&mut self, dir: DirHandle, relative: &str) -> Result<(), FsError> {
        with_handle(dir, |handle| filesystem::remove_in(handle, relative))
    }

    fn metadata_in(&self, dir: DirHandle, relative: &str) -> Result<Metadata, FsError> {
        with_handle(dir, |handle| filesystem::metadata_in(handle, relative))
            .map(entry_metadata_from_wit)
    }

    fn open_dir_to_read(&mut self, path: &str) -> Result<DirHandle, FsError> {
        filesystem::open_dir_to_read(path)
            .map(handle_from_wit)
            .map_err(fs_error_from_wit)
    }

    fn list_dir_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<String>, FsError> {
        with_handle(dir, |handle| filesystem::list_dir_in(handle, relative))
    }

    fn read_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<u8>, FsError> {
        with_handle(dir, |handle| filesystem::read_in(handle, relative))
    }

    fn append_in(&mut self, dir: DirHandle, relative: &str, bytes: &[u8]) -> Result<(), FsError> {
        with_handle(dir, |handle| filesystem::append_in(handle, relative, bytes))
    }

    fn read_at_in(
        &self,
        dir: DirHandle,
        relative: &str,
        window: ByteWindow,
    ) -> Result<Vec<u8>, FsError> {
        with_handle(dir, |handle| {
            filesystem::read_at_in(handle, relative, window_to_wit(window))
        })
    }

    fn rename_in(&mut self, dir: DirHandle, from: &str, to: &str) -> Result<(), FsError> {
        with_handle(dir, |handle| filesystem::rename_in(handle, from, to))
    }

    fn remove_dir_all_in(&mut self, dir: DirHandle, relative: &str) -> Result<(), FsError> {
        with_handle(dir, |handle| {
            filesystem::remove_dir_all_in(handle, relative)
        })
    }

    fn supports_rename_in(&self) -> bool {
        filesystem::supports_rename_in()
    }

    fn supports_remove_dir_all_in(&self) -> bool {
        filesystem::supports_remove_dir_all_in()
    }
}

impl Streams for ImportedPorts {
    fn write(&mut self, stream: StreamName, bytes: &[u8]) -> Result<(), StreamError> {
        streams::write(stream_to_wit(stream), bytes)
            .map_err(|message| StreamError::new(stream, message))
    }
}

impl Clock for ImportedPorts {
    fn wall(&mut self) -> UnixMillis {
        UnixMillis::new(clock::wall())
    }

    fn monotonic(&mut self) -> MonotonicNanos {
        MonotonicNanos::new(clock::monotonic())
    }
}

impl Environment for ImportedPorts {
    fn var(&self, name: &str) -> Result<Option<String>, EnvError> {
        environment::var(name).map_err(env_error_from_wit)
    }

    fn current_dir(&self) -> Result<String, EnvError> {
        environment::current_dir().map_err(env_error_from_wit)
    }

    fn home_dir(&self) -> Result<Option<String>, EnvError> {
        environment::home_dir().map_err(env_error_from_wit)
    }
}

impl Randomness for ImportedPorts {
    /// Fills `dest` from the host. The import returns a buffer, so this allocates one of `dest`'s
    /// length for the call. The port cannot fail, so a host that returns other than `dest.len()`
    /// bytes, or a `dest` longer than the import can ask for, traps.
    fn fill(&mut self, dest: &mut [u8]) {
        let Ok(len) = u32::try_from(dest.len()) else {
            trap()
        };
        let bytes = randomness::fill(len);
        if bytes.len() != dest.len() {
            trap()
        }
        dest.copy_from_slice(&bytes);
    }
}
