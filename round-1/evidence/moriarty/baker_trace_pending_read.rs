//! Case probe: log every `read_at` of the pending-read witness fixture.
//! This file exists only in the case export. It is not part of the pull request.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "probe fails loudly"
)]

use std::cell::RefCell;

use parley_vous_core::memory::{Fault, MemoryEnvironment, MemoryFilesystem, Op, Paths};
use parley_vous_core::port::{
    Access, ByteWindow, Filesystem, FsError, FsErrorKind, IfAbsent, Metadata, UnixNanos,
};
use parley_vous_core::read::{
    DefectCode, ReadError, ReadOptions, read_receipt_file, CHUNK_BYTES,
};

const RUN: &str = "01M81NYC9E28S33150VJB00001";

fn ok_end(run: &str, seq: u32) -> String {
    format!(
        "{{\"event\":\"end\",\"t\":1,\"seq\":{seq},\"run\":\"{run}\",\"status\":0,\"receipt\":\"/p\",\"redacted\":false,\"_schema\":{{\"id\":\"parley-vous.end\",\"version\":\"1.0.0\"}}}}"
    )
}

struct Trace<'a> {
    inner: &'a MemoryFilesystem,
    log: RefCell<Vec<String>>,
}

impl Filesystem for Trace<'_> {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        self.inner.read(path)
    }
    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        let result = self.inner.read_at(path, window);
        let line = match &result {
            Ok(bytes) => format!(
                "read_at path={path} offset={} max_len={} ok_len={}",
                window.offset(),
                window.max_len(),
                bytes.len()
            ),
            Err(err) => format!(
                "read_at path={path} offset={} max_len={} err={:?}",
                window.offset(),
                window.max_len(),
                err.kind()
            ),
        };
        self.log.borrow_mut().push(line);
        result
    }
    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        self.inner.metadata(path)
    }
    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        self.inner.list_dir(path)
    }
    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        self.inner.canonicalize(path)
    }
    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        let _ = (path, access);
        panic!("probe does not write");
    }
    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        let _ = (path, bytes, access);
        panic!("probe does not write");
    }
    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        let _ = (path, bytes, if_absent);
        panic!("probe does not write");
    }
    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        let _ = (existing, new);
        panic!("probe does not write");
    }
    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        let _ = path;
        panic!("probe does not write");
    }
    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        let _ = path;
        panic!("probe does not write");
    }
}

fn fixture() -> (MemoryFilesystem, MemoryEnvironment, String, Vec<u8>) {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/work", Access::Default).unwrap();
    let env = MemoryEnvironment::new("/work");
    let path = format!("/work/{RUN}.jsonl");
    let base = ok_end(RUN, 1);
    let pad = "x".repeat(70_000);
    let line = format!(
        "{},\"pad\":\"{pad}\"}}",
        base.strip_suffix('}').expect("an end line ends with }")
    );
    let bytes = format!("{line}\n").into_bytes();
    fs.create_new(&path, &bytes, Access::Default).unwrap();
    (fs, env, path, bytes)
}

#[test]
fn trace_unfaulted_and_faulted_pending_read() {
    let (mut fs, env, path, bytes) = fixture();
    println!("CHUNK_BYTES={CHUNK_BYTES}");
    println!("file_len={}", bytes.len());
    println!(
        "newline_in_first_chunk={}",
        bytes[..(CHUNK_BYTES as usize).min(bytes.len())].contains(&b'\n')
    );

    {
        let trace = Trace {
            inner: &fs,
            log: RefCell::new(Vec::new()),
        };
        let whole = read_receipt_file(&trace, &env, &path, &ReadOptions::default()).unwrap();
        println!("unfaulted_records={}", whole.records.len());
        for line in trace.log.borrow().iter() {
            println!("unfaulted {line}");
        }
        assert_eq!(whole.records.len(), 1);
    }

    fs.inject(
        Op::ReadAt,
        Paths::Exactly(&path),
        Fault::Refuse(FsErrorKind::Other, "x".to_owned()),
        1,
        None,
    )
    .unwrap();

    let trace = Trace {
        inner: &fs,
        log: RefCell::new(Vec::new()),
    };
    let err = read_receipt_file(&trace, &env, &path, &ReadOptions::default()).unwrap_err();
    for line in trace.log.borrow().iter() {
        println!("faulted {line}");
    }
    match err {
        ReadError::Unreadable { defect, source } => {
            println!("faulted_code={}", defect.code.as_str());
            println!("faulted_section={}", defect.section);
            println!("faulted_run={:?}", defect.run);
            println!("faulted_kind={:?}", source.kind());
            assert_eq!(defect.code, DefectCode::ReceiptUnreadable);
        }
        other => panic!("not unreadable: {other:?}"),
    }
}

#[test]
fn trace_old_short_fixture_second_read_is_eof_probe() {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/work", Access::Default).unwrap();
    let env = MemoryEnvironment::new("/work");
    let path = "/work/f.jsonl";
    let line = format!("{}\n", ok_end(RUN, 1));
    let bytes = format!("{line}{line}");
    fs.create_new(path, bytes.as_bytes(), Access::Default)
        .unwrap();
    println!("old_file_len={}", bytes.len());

    fs.inject(
        Op::ReadAt,
        Paths::Exactly(path),
        Fault::Refuse(FsErrorKind::Other, "x".to_owned()),
        1,
        None,
    )
    .unwrap();
    let trace = Trace {
        inner: &fs,
        log: RefCell::new(Vec::new()),
    };
    let err = read_receipt_file(&trace, &env, path, &ReadOptions::default()).unwrap_err();
    for line in trace.log.borrow().iter() {
        println!("old_faulted {line}");
    }
    match err {
        ReadError::Unreadable { defect, .. } => {
            assert_eq!(defect.code, DefectCode::ReceiptUnreadable);
        }
        other => panic!("not unreadable: {other:?}"),
    }
}
