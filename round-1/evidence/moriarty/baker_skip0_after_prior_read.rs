//! Case probe: skip-0 refuse after a prior successful read of the pending-read fixture.
//! Exists only in the case export.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "probe fails loudly")]

use parley_vous_core::memory::{Fault, MemoryEnvironment, MemoryFilesystem, Op, Paths};
use parley_vous_core::port::{Access, Filesystem, UnixNanos};
use parley_vous_core::read::{ReadError, ReadOptions, read_receipt_file};

const RUN: &str = "01M81NYC9E28S33150VJB00001";

fn ok_end(run: &str, seq: u32) -> String {
    format!(
        "{{\"event\":\"end\",\"t\":1,\"seq\":{seq},\"run\":\"{run}\",\"status\":0,\"receipt\":\"/p\",\"redacted\":false,\"_schema\":{{\"id\":\"parley-vous.end\",\"version\":\"1.0.0\"}}}}"
    )
}

fn fixture() -> (MemoryFilesystem, MemoryEnvironment, String) {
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
    fs.create_new(&path, format!("{line}\n").as_bytes(), Access::Default)
        .unwrap();
    (fs, env, path)
}

fn describe(label: &str, result: Result<parley_vous_core::read::FileRead, ReadError>) {
    match result {
        Ok(read) => println!(
            "{label}: Ok lines={} records={} defects={}",
            read.lines,
            read.records.len(),
            read.defects.len()
        ),
        Err(ReadError::Unreadable { defect, source }) => println!(
            "{label}: Err Unreadable code={} section={} kind={:?}",
            defect.code.as_str(),
            defect.section,
            source.kind()
        ),
        Err(other) => println!("{label}: Err other {other:?}"),
    }
}

#[test]
fn skip0_without_prior_read() {
    let (mut fs, env, path) = fixture();
    fs.inject(
        Op::ReadAt,
        Paths::Exactly(&path),
        Fault::Refuse(parley_vous_core::port::FsErrorKind::Other, "x".to_owned()),
        0,
        None,
    )
    .unwrap();
    let result = read_receipt_file(&fs, &env, &path, &ReadOptions::default());
    describe("skip0_without_prior_read", result);
}

#[test]
fn skip0_after_prior_successful_read() {
    let (mut fs, env, path) = fixture();
    let whole = read_receipt_file(&fs, &env, &path, &ReadOptions::default()).unwrap();
    println!("prior_records={}", whole.records.len());
    fs.inject(
        Op::ReadAt,
        Paths::Exactly(&path),
        Fault::Refuse(parley_vous_core::port::FsErrorKind::Other, "x".to_owned()),
        0,
        None,
    )
    .unwrap();
    let result = read_receipt_file(&fs, &env, &path, &ReadOptions::default());
    describe("skip0_after_prior_successful_read", result);
}

#[test]
fn skip1_after_prior_successful_read() {
    let (mut fs, env, path) = fixture();
    let _ = read_receipt_file(&fs, &env, &path, &ReadOptions::default()).unwrap();
    fs.inject(
        Op::ReadAt,
        Paths::Exactly(&path),
        Fault::Refuse(parley_vous_core::port::FsErrorKind::Other, "x".to_owned()),
        1,
        None,
    )
    .unwrap();
    let result = read_receipt_file(&fs, &env, &path, &ReadOptions::default());
    describe("skip1_after_prior_successful_read", result);
}
