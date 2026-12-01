//! This module owns [`ImportedPorts`]: the core's five port traits, each implemented over the
//! module's imports. Each trait method calls the import of the same name and converts its values;
//! the trait method's documentation is the contract the host fulfils.

use alloc::string::String;
use alloc::vec::Vec;

use parley_vous_core::port::{
    Access, ByteWindow, Clock, EnvError, Environment, Filesystem, FsError, IfAbsent, Metadata,
    MonotonicNanos, Randomness, StreamError, StreamName, Streams, UnixMillis,
};

use crate::bindings::parley_vous::core::{clock, environment, filesystem, randomness, streams};
use crate::convert::{
    access_to_wit, env_error_from_wit, fs_error_from_wit, if_absent_to_wit, metadata_from_wit,
    stream_to_wit, window_to_wit,
};
use crate::runtime::trap;

/// The host's ports, reached through the module's imports. It holds nothing: the host holds every
/// resource, and each call completes before it returns.
pub(crate) struct ImportedPorts;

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
