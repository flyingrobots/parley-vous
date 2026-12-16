//! This module owns the conformance export: known answers a host's lifting and lowering must
//! reproduce (docs/ARCHITECTURE.md, Tables 1h to 1j). Every value here is built and compared by
//! Rust variant and field name, never by code, so a host whose codes or field order are wrong
//! fails even when it lowers and lifts with the same wrong table. Each check goes through the
//! port traits on [`ImportedPorts`], as the core's rules will.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use parley_vous_core::port::{
    Access, ByteWindow, Clock, DirHandle, EntryKind, EnvError, EnvErrorKind, Environment,
    Filesystem, FsError, FsErrorKind, IfAbsent, Metadata, Randomness, StreamError, StreamName,
    Streams, UnixNanos,
};

use crate::Exports;
use crate::bindings::exports::parley_vous::core::conformance::Guest;
use crate::bindings::parley_vous::core::types as wit;
use crate::convert::{
    entry_metadata_to_wit, env_error_to_wit, fs_error_to_wit, metadata_to_wit, stream_error_to_wit,
};
use crate::ports::ImportedPorts;

/// `short-write`'s `written` in Tables 1i and 1j: every byte different.
const WRITTEN: u64 = 0x1122_3344_5566_7788;

/// The handle `expect-known` passes to every `-in` import (Table 1i): above 2^31, so a host that
/// reads a `u32` signed records another number.
const HELD: DirHandle = DirHandle::new(0x8000_0008);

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
        let _ = ports.hard_link("/known/link/existing", "/known/link/new");
        let _ = ports.remove_file("/known/remove/file");
        let _ = ports.remove_dir_all("/known/remove/dir-all");
        let _ = ports.write(StreamName::Stdout, b"stdout");
        let _ = ports.write(StreamName::Stderr, b"stderr");
        let _ = ports.read_at(
            "/known/window",
            ByteWindow::new(0x0102_0304_0506_0708, 0x8000_0001),
        );
        let mut random = [0; 33];
        ports.fill(&mut random);
        // Table 1h's directory-handle rows: each handle names the import it is sent to.
        let _ = ports.open_dir("/known/open-dir");
        let _ = ports.open_dir_to_read("/known/open-dir-to-read");
        ports.close_dir(DirHandle::new(0x8000_0001));
        let created = DirHandle::new(0x8000_0002);
        let _ = ports.create_new_in(created, "access/default", b"default", Access::Default);
        let _ = ports.create_new_in(
            created,
            "access/owner-only",
            b"owner-only",
            Access::OwnerOnly,
        );
        let _ = ports.append_in(DirHandle::new(0x8000_0003), "append-in", b"append-in");
        let _ = ports.remove_in(DirHandle::new(0x8000_0004), "remove-in");
        let _ = ports.metadata_in(DirHandle::new(0x8000_0005), "metadata-in");
        let _ = ports.list_dir_in(DirHandle::new(0x8000_0006), "list-dir-in");
        let _ = ports.read_in(DirHandle::new(0x8000_0007), "read-in");
        // Retention's rows: the window is send-known's `read-at` window, and `rename-in`'s two
        // names say which is which.
        let _ = ports.read_at_in(
            DirHandle::new(0x8000_0009),
            "read-at-in",
            ByteWindow::new(0x0102_0304_0506_0708, 0x8000_0001),
        );
        let _ = ports.rename_in(
            DirHandle::new(0x8000_000A),
            "rename-in/from",
            "rename-in/to",
        );
        let _ = ports.remove_dir_all_in(DirHandle::new(0x8000_000B), "remove-dir-all-in");
    }

    fn expect_known() -> Vec<String> {
        let mut m = Mismatches(Vec::new());
        expect_metadata(&mut m);
        expect_files(&mut m);
        expect_fs_results(&mut m);
        expect_dir_handles(&mut m);
        expect_dir_handle_errors(&mut m);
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

    fn known_entry_metadata(kind: String) -> Result<wit::EntryMetadata, wit::FsError> {
        let metadata = match kind.as_str() {
            "file" => Metadata::new(EntryKind::File, 0x4142_4344_4546_4748, UnixNanos::new(-8)),
            "link" => Metadata::link(UnixNanos::new(-9)),
            _ => {
                return Err(fs_error_to_wit(&FsError::new(
                    FsErrorKind::Other,
                    String::from("unknown name"),
                )));
            }
        };
        Ok(entry_metadata_to_wit(metadata))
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

/// Records `result` as a mismatch unless it is the error of the kind named `name`, with the
/// message `name` (Table 1i: a path under `/known/err/` is answered so).
fn expect_fs_error<T>(
    m: &mut Mismatches,
    call: &str,
    result: Result<T, FsError>,
    name: &str,
    kind: FsErrorKind,
) {
    match result {
        Err(error) => {
            m.check(error.kind() == kind, &format!("{call}: kind"));
            m.check(error.message() == name, &format!("{call}: message"));
        }
        Ok(_) => m.check(false, &format!("{call}: ok")),
    }
}

/// Table 1i's rows for the other result shapes of the filesystem: the ok answer of every
/// `result<_, fs-error>` operation, and the error branch of every shape the host lowers, so a
/// host that lowers an error at the wrong offsets fails here whichever operation it is lowered for.
fn expect_fs_results(m: &mut Mismatches) {
    let mut ports = ImportedPorts;
    let ok = "/known/ok";
    m.check(
        ports.create_dir_all(ok, Access::Default).is_ok(),
        "create-dir-all /known/ok",
    );
    m.check(
        ports.create_new(ok, b"", Access::Default).is_ok(),
        "create-new /known/ok",
    );
    m.check(
        ports.append(ok, b"", IfAbsent::Fail).is_ok(),
        "append /known/ok",
    );
    m.check(ports.hard_link(ok, ok).is_ok(), "hard-link /known/ok");
    m.check(ports.remove_file(ok).is_ok(), "remove-file /known/ok");
    m.check(ports.remove_dir_all(ok).is_ok(), "remove-dir-all /known/ok");
    // short-write carries a payload at its own offset, so it is the kind each shape is asked for.
    let path = "/known/err/short-write";
    let kind = FsErrorKind::ShortWrite { written: WRITTEN };
    let name = "short-write";
    expect_fs_error(
        m,
        "read-at /known/err/short-write",
        ports.read_at(path, ByteWindow::new(0, 1)),
        name,
        kind,
    );
    expect_fs_error(
        m,
        "metadata /known/err/short-write",
        ports.metadata(path),
        name,
        kind,
    );
    expect_fs_error(
        m,
        "list-dir /known/err/short-write",
        ports.list_dir(path),
        name,
        kind,
    );
    expect_fs_error(
        m,
        "canonicalize /known/err/short-write",
        ports.canonicalize(path),
        name,
        kind,
    );
    expect_fs_error(
        m,
        "create-dir-all /known/err/short-write",
        ports.create_dir_all(path, Access::Default),
        name,
        kind,
    );
    expect_fs_error(
        m,
        "create-new /known/err/short-write",
        ports.create_new(path, b"", Access::Default),
        name,
        kind,
    );
    expect_fs_error(
        m,
        "append /known/err/short-write",
        ports.append(path, b"", IfAbsent::Fail),
        name,
        kind,
    );
    expect_fs_error(
        m,
        "hard-link /known/err/short-write",
        ports.hard_link(path, "/known/link/new"),
        name,
        kind,
    );
    expect_fs_error(
        m,
        "remove-dir-all /known/err/short-write",
        ports.remove_dir_all(path),
        name,
        kind,
    );
    // Every kind through one `result<_, fs-error>`.
    for (name, kind) in FS_ERROR_KINDS {
        let path = format!("/known/err/{name}");
        let call = format!("remove-file {path}");
        expect_fs_error(m, &call, ports.remove_file(&path), name, kind);
    }
}

/// Table 1i's directory-handle rows: `creates-anchored` both ways, the two capability queries, the
/// handles `open-dir` and `open-dir-to-read` return, both cases of `metadata-in` and the ok answer
/// of every `-in` import.
fn expect_dir_handles(m: &mut Mismatches) {
    let mut ports = ImportedPorts;
    // No argument tells the two calls apart, so the host answers by their order.
    m.check(ports.creates_anchored(), "creates-anchored");
    m.check(!ports.creates_anchored(), "creates-anchored 2");
    // Opposite answers, so a host that binds one query to the other, or lowers a bool inverted,
    // fails one of them.
    m.check(ports.supports_rename_in(), "supports-rename-in");
    m.check(
        !ports.supports_remove_dir_all_in(),
        "supports-remove-dir-all-in",
    );
    m.check(
        ports.open_dir("/known/handle").map(DirHandle::get) == Ok(0xF000_0001),
        "open-dir /known/handle",
    );
    m.check(
        ports.open_dir_to_read("/known/handle").map(DirHandle::get) == Ok(0xF000_0002),
        "open-dir-to-read /known/handle",
    );
    match ports.metadata_in(HELD, "file") {
        Ok(found) => {
            m.check(found.kind() == EntryKind::File, "metadata-in file: kind");
            m.check(
                found.byte_len() == 0x3132_3334_3536_3738,
                "metadata-in file: len",
            );
            m.check(found.modified().get() == -6, "metadata-in file: modified");
            m.check(!found.is_link(), "metadata-in file: link");
        }
        Err(_) => m.check(false, "metadata-in file: an error"),
    }
    match ports.metadata_in(HELD, "link") {
        Ok(found) => {
            m.check(found.is_link(), "metadata-in link: link");
            m.check(found.modified().get() == -7, "metadata-in link: modified");
        }
        Err(_) => m.check(false, "metadata-in link: an error"),
    }
    m.check(
        ports.list_dir_in(HELD, "names").as_deref()
            == Ok(&[String::from("a"), String::new(), String::from("é")][..]),
        "list-dir-in names",
    );
    m.check(
        ports.read_in(HELD, "bytes").as_deref() == Ok(&[0, 1, 2, 0xff][..]),
        "read-in bytes",
    );
    m.check(
        ports
            .read_at_in(HELD, "bytes", ByteWindow::new(0, 4))
            .as_deref()
            == Ok(&[0, 1, 2, 0xff][..]),
        "read-at-in bytes",
    );
    m.check(
        ports
            .create_new_in(HELD, "ok", b"", Access::Default)
            .is_ok(),
        "create-new-in ok",
    );
    m.check(ports.append_in(HELD, "ok", b"").is_ok(), "append-in ok");
    m.check(ports.remove_in(HELD, "ok").is_ok(), "remove-in ok");
    m.check(
        ports.remove_dir_all_in(HELD, "ok").is_ok(),
        "remove-dir-all-in ok",
    );
    m.check(ports.rename_in(HELD, "ok", "to").is_ok(), "rename-in ok");
}

/// Table 1i's directory-handle error rows: the error branch of every directory-handle import,
/// so a host that lowers one at the wrong offsets fails whichever import it is lowered for.
fn expect_dir_handle_errors(m: &mut Mismatches) {
    let mut ports = ImportedPorts;
    let name = "short-write";
    let kind = FsErrorKind::ShortWrite { written: WRITTEN };
    let path = "/known/err/short-write";
    let relative = "err/short-write";
    expect_fs_error(
        m,
        "open-dir /known/err/short-write",
        ports.open_dir(path),
        name,
        kind,
    );
    expect_fs_error(
        m,
        "open-dir-to-read /known/err/short-write",
        ports.open_dir_to_read(path),
        name,
        kind,
    );
    expect_fs_error(
        m,
        "metadata-in err/short-write",
        ports.metadata_in(HELD, relative),
        name,
        kind,
    );
    expect_fs_error(
        m,
        "list-dir-in err/short-write",
        ports.list_dir_in(HELD, relative),
        name,
        kind,
    );
    expect_fs_error(
        m,
        "read-in err/short-write",
        ports.read_in(HELD, relative),
        name,
        kind,
    );
    expect_fs_error(
        m,
        "create-new-in err/short-write",
        ports.create_new_in(HELD, relative, b"", Access::Default),
        name,
        kind,
    );
    expect_fs_error(
        m,
        "append-in err/short-write",
        ports.append_in(HELD, relative, b""),
        name,
        kind,
    );
    expect_fs_error(
        m,
        "remove-in err/short-write",
        ports.remove_in(HELD, relative),
        name,
        kind,
    );
    expect_fs_error(
        m,
        "read-at-in err/short-write",
        ports.read_at_in(HELD, relative, ByteWindow::new(0, 1)),
        name,
        kind,
    );
    expect_fs_error(
        m,
        "remove-dir-all-in err/short-write",
        ports.remove_dir_all_in(HELD, relative),
        name,
        kind,
    );
    expect_fs_error(
        m,
        "rename-in err/short-write",
        ports.rename_in(HELD, relative, "to"),
        name,
        kind,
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
    // Neither takes an argument, so the host answers by the order of the calls.
    m.check(
        ports.current_dir().as_deref() == Ok("/cwd/é"),
        "current-dir",
    );
    expect_env_error(
        m,
        "current-dir 2",
        ports.current_dir(),
        EnvErrorKind::NotUnicode,
        "not-unicode",
    );
    expect_env_error(
        m,
        "current-dir 3",
        ports.current_dir(),
        EnvErrorKind::Unavailable,
        "unavailable",
    );
    m.check(ports.home_dir() == Ok(None), "home-dir");
    m.check(
        ports.home_dir().as_ref().map(|home| home.as_deref()) == Ok(Some("/home/é")),
        "home-dir 2",
    );
    expect_env_error(
        m,
        "home-dir 3",
        ports.home_dir(),
        EnvErrorKind::NotUnicode,
        "not-unicode",
    );
    expect_env_error(
        m,
        "home-dir 4",
        ports.home_dir(),
        EnvErrorKind::Unavailable,
        "unavailable",
    );
}

/// Records `result` as a mismatch unless it is an environment error of this kind and message.
fn expect_env_error<T>(
    m: &mut Mismatches,
    call: &str,
    result: Result<T, EnvError>,
    kind: EnvErrorKind,
    message: &str,
) {
    match result {
        Err(error) => {
            m.check(error.kind() == kind, &format!("{call}: kind"));
            m.check(error.message() == message, &format!("{call}: message"));
        }
        Ok(_) => m.check(false, &format!("{call}: ok")),
    }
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
