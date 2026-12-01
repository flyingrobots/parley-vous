//! This module owns the conversions between the WIT's values (`wit/parley-vous.wit`, as
//! wit-bindgen generates them) and the port traits' values in `parley-vous-core`. Each pair is
//! exhaustive both ways, so a case added on one side fails to compile until the other has it.

use alloc::string::String;

use parley_vous_core::port::{
    Access, ByteWindow, EntryKind, EnvError, EnvErrorKind, FsError, FsErrorKind, IfAbsent,
    Metadata, StreamError, StreamName, UnixNanos,
};

use crate::bindings::parley_vous::core::types as wit;

pub(crate) fn access_to_wit(access: Access) -> wit::Access {
    match access {
        Access::Default => wit::Access::Default,
        Access::OwnerOnly => wit::Access::OwnerOnly,
    }
}

pub(crate) fn access_from_wit(access: wit::Access) -> Access {
    match access {
        wit::Access::Default => Access::Default,
        wit::Access::OwnerOnly => Access::OwnerOnly,
    }
}

pub(crate) fn if_absent_to_wit(if_absent: IfAbsent) -> wit::IfAbsent {
    match if_absent {
        IfAbsent::Fail => wit::IfAbsent::Fail,
        IfAbsent::Create(access) => wit::IfAbsent::Create(access_to_wit(access)),
    }
}

pub(crate) fn if_absent_from_wit(if_absent: wit::IfAbsent) -> IfAbsent {
    match if_absent {
        wit::IfAbsent::Fail => IfAbsent::Fail,
        wit::IfAbsent::Create(access) => IfAbsent::Create(access_from_wit(access)),
    }
}

pub(crate) fn window_to_wit(window: ByteWindow) -> wit::ByteWindow {
    wit::ByteWindow {
        offset: window.offset(),
        max_len: window.max_len(),
    }
}

pub(crate) fn window_from_wit(window: wit::ByteWindow) -> ByteWindow {
    ByteWindow::new(window.offset, window.max_len)
}

pub(crate) fn metadata_from_wit(metadata: wit::FileMetadata) -> Metadata {
    let kind = match metadata.kind {
        wit::EntryKind::File => EntryKind::File,
        wit::EntryKind::Directory => EntryKind::Directory,
        wit::EntryKind::Other => EntryKind::Other,
    };
    Metadata::new(kind, metadata.len, UnixNanos::new(metadata.modified))
}

pub(crate) fn metadata_to_wit(metadata: Metadata) -> wit::FileMetadata {
    let kind = match metadata.kind() {
        EntryKind::File => wit::EntryKind::File,
        EntryKind::Directory => wit::EntryKind::Directory,
        EntryKind::Other => wit::EntryKind::Other,
    };
    wit::FileMetadata {
        kind,
        len: metadata.byte_len(),
        modified: metadata.modified().get(),
    }
}

pub(crate) fn fs_error_from_wit(error: wit::FsError) -> FsError {
    let kind = match error.kind {
        wit::FsErrorKind::NotFound => FsErrorKind::NotFound,
        wit::FsErrorKind::AlreadyExists => FsErrorKind::AlreadyExists,
        wit::FsErrorKind::ShortWrite(written) => FsErrorKind::ShortWrite { written },
        wit::FsErrorKind::NotUnicode => FsErrorKind::NotUnicode,
        wit::FsErrorKind::InvalidPath => FsErrorKind::InvalidPath,
        wit::FsErrorKind::Other => FsErrorKind::Other,
    };
    FsError::new(kind, error.message)
}

pub(crate) fn fs_error_to_wit(error: &FsError) -> wit::FsError {
    let kind = match error.kind() {
        FsErrorKind::NotFound => wit::FsErrorKind::NotFound,
        FsErrorKind::AlreadyExists => wit::FsErrorKind::AlreadyExists,
        FsErrorKind::ShortWrite { written } => wit::FsErrorKind::ShortWrite(written),
        FsErrorKind::NotUnicode => wit::FsErrorKind::NotUnicode,
        FsErrorKind::InvalidPath => wit::FsErrorKind::InvalidPath,
        FsErrorKind::Other => wit::FsErrorKind::Other,
    };
    wit::FsError {
        kind,
        message: String::from(error.message()),
    }
}

pub(crate) fn env_error_from_wit(error: wit::EnvError) -> EnvError {
    let kind = match error.kind {
        wit::EnvErrorKind::NotUnicode => EnvErrorKind::NotUnicode,
        wit::EnvErrorKind::Unavailable => EnvErrorKind::Unavailable,
    };
    EnvError::new(kind, error.message)
}

pub(crate) fn env_error_to_wit(error: &EnvError) -> wit::EnvError {
    let kind = match error.kind() {
        EnvErrorKind::NotUnicode => wit::EnvErrorKind::NotUnicode,
        EnvErrorKind::Unavailable => wit::EnvErrorKind::Unavailable,
    };
    wit::EnvError {
        kind,
        message: String::from(error.message()),
    }
}

pub(crate) fn stream_to_wit(stream: StreamName) -> wit::StreamName {
    match stream {
        StreamName::Stdout => wit::StreamName::Stdout,
        StreamName::Stderr => wit::StreamName::Stderr,
    }
}

pub(crate) fn stream_from_wit(stream: wit::StreamName) -> StreamName {
    match stream {
        wit::StreamName::Stdout => StreamName::Stdout,
        wit::StreamName::Stderr => StreamName::Stderr,
    }
}

pub(crate) fn stream_error_to_wit(error: &StreamError) -> wit::StreamError {
    wit::StreamError {
        stream: stream_to_wit(error.stream()),
        message: String::from(error.message()),
    }
}
