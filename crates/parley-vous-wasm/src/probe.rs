//! This module owns the probe export. Until the core has rules, it is the module's API: each probe
//! function calls one port operation through its trait, on [`ImportedPorts`], and returns what the
//! trait returned, so a host's value crosses into the core's types and back.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use parley_vous_core::port::{Clock, Environment, Filesystem, Randomness, Streams};

use crate::bindings::exports::parley_vous::core::probe::Guest;
use crate::bindings::parley_vous::core::types::{
    Access, ByteWindow, EnvError, FileMetadata, FsError, IfAbsent, StreamError, StreamName,
};
use crate::convert::{
    access_from_wit, env_error_to_wit, fs_error_to_wit, if_absent_from_wit, metadata_to_wit,
    stream_error_to_wit, stream_from_wit, window_from_wit,
};
use crate::ports::ImportedPorts;
use crate::runtime::trap;

/// The probe: the exported interface `parley-vous:core/probe`.
pub(crate) struct Probe;

impl Guest for Probe {
    fn read(path: String) -> Result<Vec<u8>, FsError> {
        ImportedPorts.read(&path).map_err(|e| fs_error_to_wit(&e))
    }

    fn read_at(path: String, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        ImportedPorts
            .read_at(&path, window_from_wit(window))
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn metadata(path: String) -> Result<FileMetadata, FsError> {
        ImportedPorts
            .metadata(&path)
            .map(metadata_to_wit)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn list_dir(path: String) -> Result<Vec<String>, FsError> {
        ImportedPorts
            .list_dir(&path)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn canonicalize(path: String) -> Result<String, FsError> {
        ImportedPorts
            .canonicalize(&path)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn create_dir_all(path: String, access: Access) -> Result<(), FsError> {
        ImportedPorts
            .create_dir_all(&path, access_from_wit(access))
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn create_new(path: String, bytes: Vec<u8>, access: Access) -> Result<(), FsError> {
        ImportedPorts
            .create_new(&path, &bytes, access_from_wit(access))
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn append(path: String, bytes: Vec<u8>, if_absent: IfAbsent) -> Result<(), FsError> {
        ImportedPorts
            .append(&path, &bytes, if_absent_from_wit(if_absent))
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn hard_link(existing: String, new: String) -> Result<(), FsError> {
        ImportedPorts
            .hard_link(&existing, &new)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn remove_file(path: String) -> Result<(), FsError> {
        ImportedPorts
            .remove_file(&path)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn remove_dir_all(path: String) -> Result<(), FsError> {
        ImportedPorts
            .remove_dir_all(&path)
            .map_err(|e| fs_error_to_wit(&e))
    }

    fn write(stream: StreamName, bytes: Vec<u8>) -> Result<(), StreamError> {
        ImportedPorts
            .write(stream_from_wit(stream), &bytes)
            .map_err(|e| stream_error_to_wit(&e))
    }

    fn wall() -> i64 {
        ImportedPorts.wall().get()
    }

    fn monotonic() -> u64 {
        ImportedPorts.monotonic().get()
    }

    fn var(name: String) -> Result<Option<String>, EnvError> {
        ImportedPorts.var(&name).map_err(|e| env_error_to_wit(&e))
    }

    fn current_dir() -> Result<String, EnvError> {
        ImportedPorts
            .current_dir()
            .map_err(|e| env_error_to_wit(&e))
    }

    fn home_dir() -> Result<Option<String>, EnvError> {
        ImportedPorts.home_dir().map_err(|e| env_error_to_wit(&e))
    }

    fn fill(len: u32) -> Vec<u8> {
        let Ok(len) = usize::try_from(len) else {
            trap()
        };
        let mut bytes = vec![0; len];
        ImportedPorts.fill(&mut bytes);
        bytes
    }
}
