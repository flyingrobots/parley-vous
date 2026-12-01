//! This module owns the conformance export: known answers a host's lifting and lowering must
//! reproduce. Stubbed: no function reaches a port or returns a known answer yet.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::Exports;
use crate::bindings::exports::parley_vous::core::conformance::Guest;
use crate::bindings::parley_vous::core::types::{
    EnvError, EnvErrorKind, FileMetadata, FsError, FsErrorKind, StreamError, StreamName,
};

fn not_built() -> FsError {
    FsError {
        kind: FsErrorKind::Other,
        message: String::from("not built"),
    }
}

impl Guest for Exports {
    fn send_known() {}

    fn expect_known() -> Vec<String> {
        vec![String::from("not built")]
    }

    fn known_fs_error(_: String) -> Result<(), FsError> {
        Err(not_built())
    }

    fn known_metadata(_: String) -> Result<FileMetadata, FsError> {
        Err(not_built())
    }

    fn known_var(_: String) -> Result<Option<String>, EnvError> {
        Err(EnvError {
            kind: EnvErrorKind::Unavailable,
            message: String::from("not built"),
        })
    }

    fn known_stream_error(_: String) -> Result<(), StreamError> {
        Err(StreamError {
            stream: StreamName::Stdout,
            message: String::from("not built"),
        })
    }
}
