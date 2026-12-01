//! This module owns the conformance export: known answers a host's lifting and lowering must
//! reproduce (docs/ARCHITECTURE.md, Tables 1h to 1j). Every value here is built and compared by
//! Rust variant and field name, never by code, so a host whose codes or field order are wrong
//! fails even when it lowers and lifts with the same wrong table. Each check goes through the
//! port traits on [`ImportedPorts`], as the core's rules will.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use parley_vous_core::port::{
    Access, ByteWindow, Clock, EntryKind, EnvError, EnvErrorKind, Environment, Filesystem, FsError,
    FsErrorKind, IfAbsent, Metadata, Randomness, StreamError, StreamName, Streams, UnixNanos,
};

use crate::Exports;
use crate::bindings::exports::parley_vous::core::conformance::Guest;
use crate::bindings::parley_vous::core::types as wit;
use crate::convert::{env_error_to_wit, fs_error_to_wit, metadata_to_wit, stream_error_to_wit};
use crate::ports::ImportedPorts;

/// `short-write`'s `written` in Tables 1i and 1j: every byte different.
const WRITTEN: u64 = 0x1122_3344_5566_7788;

/// The `fs-error-kind` cases by name, in Table 1g's order.
const FS_ERROR_KINDS: [(&str, FsErrorKind); 6] = [
    ("not-found", FsErrorKind::NotFound),
    ("already-exists", FsErrorKind::AlreadyExists),
    ("short-write", FsErrorKind::ShortWrite { written: WRITTEN }),
    ("not-unicode", FsErrorKind::NotUnicode),
    ("invalid-path", FsErrorKind::InvalidPath),
    ("other", FsErrorKind::Other),
];

/// The mismatches `expect-known` reports, one line each.
struct Mismatches(Vec<String>);

impl Mismatches {
    fn check(&mut self, holds: bool, what: &str) {
        if !holds {
            self.0.push(String::from(what));
        }
    }
}

impl Guest for Exports {
    fn send_known() {
        let mut ports = ImportedPorts;
        // Table 1h. The answers are ignored: this checks what the host receives.
        let _ = ports.create_dir_all("/known/access/default", Access::Default);
        let _ = ports.create_dir_all("/known/access/owner-only", Access::OwnerOnly);
        let _ = ports.create_new("/known/access/default", b"default", Access::Default);
        let _ = ports.create_new("/known/access/owner-only", b"owner-only", Access::OwnerOnly);
        let _ = ports.append("/known/if-absent/fail", b"fail", IfAbsent::Fail);
        let _ = ports.append(
            "/known/if-absent/create-default",
            b"create-default",
            IfAbsent::Create(Access::Default),
        );
        let _ = ports.append(
            "/known/if-absent/create-owner-only",
            b"create-owner-only",
            IfAbsent::Create(Access::OwnerOnly),
        );
        let _ = ports.write(StreamName::Stdout, b"stdout");
        let _ = ports.write(StreamName::Stderr, b"stderr");
        let _ = ports.read_at(
            "/known/window",
            ByteWindow::new(0x0102_0304_0506_0708, 0x8000_0001),
        );
        let mut random = [0; 33];
        ports.fill(&mut random);
    }

    fn expect_known() -> Vec<String> {
        let mut m = Mismatches(Vec::new());
        expect_metadata(&mut m);
        expect_files(&mut m);
        expect_environment(&mut m);
        expect_streams_clock_randomness(&mut m);
        m.0
    }

    fn known_fs_error(kind: String) -> Result<(), wit::FsError> {
        let found = FS_ERROR_KINDS.iter().find(|(name, _)| *name == kind);
        let (kind, message) = match found {
            Some((name, kind)) => (*kind, format!("known {name}")),
            None => (FsErrorKind::Other, String::from("unknown name")),
        };
        Err(fs_error_to_wit(&FsError::new(kind, message)))
    }

    fn known_metadata(kind: String) -> Result<wit::FileMetadata, wit::FsError> {
        let (kind, len, modified) = match kind.as_str() {
            "file" => (EntryKind::File, 0x0A0B_0C0D_0E0F_1011, -4),
            "directory" => (EntryKind::Directory, 0x2122_2324_2526_2728, -5),
            "other" => (EntryKind::Other, 11, 13),
            _ => {
                return Err(fs_error_to_wit(&FsError::new(
                    FsErrorKind::Other,
                    String::from("unknown name"),
                )));
            }
        };
        Ok(metadata_to_wit(Metadata::new(
            kind,
            len,
            UnixNanos::new(modified),
        )))
    }

    fn known_var(name: String) -> Result<Option<String>, wit::EnvError> {
        let error = |kind, message: &str| {
            Err(env_error_to_wit(&EnvError::new(
                kind,
                String::from(message),
            )))
        };
        match name.as_str() {
            "unset" => Ok(None),
            "set" => Ok(Some(String::from("known — é"))),
            "not-unicode" => error(EnvErrorKind::NotUnicode, "known not-unicode"),
            "unavailable" => error(EnvErrorKind::Unavailable, "known unavailable"),
            _ => error(EnvErrorKind::Unavailable, "unknown name"),
        }
    }

    fn known_stream_error(stream: String) -> Result<(), wit::StreamError> {
        let (name, message) = match stream.as_str() {
            "stdout" => (StreamName::Stdout, "known stdout"),
            "stderr" => (StreamName::Stderr, "known stderr"),
            _ => (StreamName::Stdout, "unknown name"),
        };
        Err(stream_error_to_wit(&StreamError::new(
            name,
            String::from(message),
        )))
    }
}

/// Table 1i's `metadata` rows: each field compared on its own, so a swap names the field.
fn expect_metadata(m: &mut Mismatches) {
    let ports = ImportedPorts;
    let cases: [(&str, EntryKind, u64, i64); 3] = [
        ("/known/file", EntryKind::File, 0x0102_0304_0506_0708, -2),
        (
            "/known/directory",
            EntryKind::Directory,
            0x1112_1314_1516_1718,
            -3,
        ),
        ("/known/other", EntryKind::Other, 7, 9),
    ];
    for (path, kind, len, modified) in cases {
        match ports.metadata(path) {
            Ok(found) => {
                m.check(found.kind() == kind, &format!("metadata {path}: kind"));
                m.check(found.byte_len() == len, &format!("metadata {path}: len"));
                m.check(
                    found.modified().get() == modified,
                    &format!("metadata {path}: modified"),
                );
            }
            Err(_) => m.check(false, &format!("metadata {path}: an error")),
        }
    }
}

/// Table 1i's `read`, `list-dir` and `canonicalize` rows, and every `fs-error-kind`.
fn expect_files(m: &mut Mismatches) {
    let ports = ImportedPorts;
    m.check(
        ports.read("/known/bytes").as_deref() == Ok(&[0, 1, 2, 0xff][..]),
        "read /known/bytes",
    );
    for (name, kind) in FS_ERROR_KINDS {
        let path = format!("/known/err/{name}");
        match ports.read(&path) {
            Err(error) => {
                m.check(error.kind() == kind, &format!("read {path}: kind"));
                m.check(error.message() == name, &format!("read {path}: message"));
            }
            Ok(_) => m.check(false, &format!("read {path}: ok")),
        }
    }
    let names = ports.list_dir("/known/names");
    m.check(
        names.as_deref() == Ok(&[String::from("a"), String::new(), String::from("é")][..]),
        "list-dir /known/names",
    );
    m.check(
        ports.canonicalize("/known/canonical").as_deref() == Ok("/canonical/é"),
        "canonicalize /known/canonical",
    );
}

/// Table 1i's `var`, `current-dir` and `home-dir` rows.
fn expect_environment(m: &mut Mismatches) {
    let ports = ImportedPorts;
    m.check(ports.var("UNSET") == Ok(None), "var UNSET");
    m.check(
        ports.var("SET") == Ok(Some(String::from("v — é"))),
        "var SET",
    );
    for (name, kind, message) in [
        ("NOT-UNICODE", EnvErrorKind::NotUnicode, "not-unicode"),
        ("UNAVAILABLE", EnvErrorKind::Unavailable, "unavailable"),
    ] {
        match ports.var(name) {
            Err(error) => {
                m.check(error.kind() == kind, &format!("var {name}: kind"));
                m.check(error.message() == message, &format!("var {name}: message"));
            }
            Ok(_) => m.check(false, &format!("var {name}: ok")),
        }
    }
    m.check(
        ports.current_dir().as_deref() == Ok("/cwd/é"),
        "current-dir",
    );
    m.check(ports.home_dir() == Ok(None), "home-dir");
}

/// Table 1i's `write`, `wall`, `monotonic` and `fill` rows.
fn expect_streams_clock_randomness(m: &mut Mismatches) {
    let mut ports = ImportedPorts;
    m.check(
        ports.write(StreamName::Stdout, b"accept").is_ok(),
        "write stdout: accepted",
    );
    match ports.write(StreamName::Stderr, b"refuse") {
        Err(error) => {
            m.check(error.stream() == StreamName::Stderr, "write stderr: stream");
            m.check(error.message() == "refused", "write stderr: message");
        }
        Ok(()) => m.check(false, "write stderr: refused"),
    }
    m.check(ports.wall().get() == i64::MIN + 1, "wall");
    m.check(ports.monotonic().get() == u64::MAX - 1, "monotonic");
    let mut random = [0; 4];
    ports.fill(&mut random);
    m.check(random == [1, 2, 3, 4], "fill 4");
}
