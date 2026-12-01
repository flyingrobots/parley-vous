//! This module owns the probe export: until the core has rules, each probe function will call one
//! port operation through its trait, over the imports, and return what the trait returned.

use alloc::string::String;
use alloc::vec::Vec;

use crate::bindings::exports::parley_vous::core::probe::Guest;
use crate::bindings::parley_vous::core::types::{
    Access, ByteWindow, EnvError, EnvErrorKind, FileMetadata, FsError, FsErrorKind, IfAbsent,
    StreamError, StreamName,
};

/// The probe. Stubbed: no function reaches a port yet.
pub(crate) struct Probe;

fn not_built() -> FsError {
    FsError {
        kind: FsErrorKind::Other,
        message: String::from("not built"),
    }
}

impl Guest for Probe {
    fn read(_: String) -> Result<Vec<u8>, FsError> {
        Err(not_built())
    }
    fn read_at(_: String, _: ByteWindow) -> Result<Vec<u8>, FsError> {
        Err(not_built())
    }
    fn metadata(_: String) -> Result<FileMetadata, FsError> {
        Err(not_built())
    }
    fn list_dir(_: String) -> Result<Vec<String>, FsError> {
        Err(not_built())
    }
    fn canonicalize(_: String) -> Result<String, FsError> {
        Err(not_built())
    }
    fn create_dir_all(_: String, _: Access) -> Result<(), FsError> {
        Err(not_built())
    }
    fn create_new(_: String, _: Vec<u8>, _: Access) -> Result<(), FsError> {
        Err(not_built())
    }
    fn append(_: String, _: Vec<u8>, _: IfAbsent) -> Result<(), FsError> {
        Err(not_built())
    }
    fn hard_link(_: String, _: String) -> Result<(), FsError> {
        Err(not_built())
    }
    fn remove_file(_: String) -> Result<(), FsError> {
        Err(not_built())
    }
    fn remove_dir_all(_: String) -> Result<(), FsError> {
        Err(not_built())
    }
    fn write(stream: StreamName, _: Vec<u8>) -> Result<(), StreamError> {
        Err(StreamError {
            stream,
            message: String::from("not built"),
        })
    }
    fn wall() -> i64 {
        0
    }
    fn monotonic() -> u64 {
        0
    }
    fn var(_: String) -> Result<Option<String>, EnvError> {
        Err(EnvError {
            kind: EnvErrorKind::Unavailable,
            message: String::from("not built"),
        })
    }
    fn current_dir() -> Result<String, EnvError> {
        Err(EnvError {
            kind: EnvErrorKind::Unavailable,
            message: String::from("not built"),
        })
    }
    fn home_dir() -> Result<Option<String>, EnvError> {
        Err(EnvError {
            kind: EnvErrorKind::Unavailable,
            message: String::from("not built"),
        })
    }
    fn fill(_: u32) -> Vec<u8> {
        Vec::new()
    }
}
