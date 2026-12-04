//! The `receipt.relocated` warning is written (owner ruling, 2026-12-02): after the receipt head,
//! as the next line of the run, to the receipt and to stderr as one event with one `seq` and `t`,
//! where the TypeScript writer wrote its own. The head is a later part; these tests stand one in.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code fails loudly"
)]

use parley_vous_core::memory::{
    Fault, MemoryClock, MemoryEnvironment, MemoryFilesystem, MemoryRandomness, MemoryStreams, Op,
    Paths,
};
use parley_vous_core::messages::{Warning, from_line};
use parley_vous_core::port::{
    Access, Filesystem, FsErrorKind, IfAbsent, MonotonicNanos, StreamName, UnixMillis, UnixNanos,
};
use parley_vous_core::write::{
    Record, Scrub, SecretSet, StartConfig, Started, check_line, reserve_run,
};

struct World {
    fs: MemoryFilesystem,
    env: MemoryEnvironment,
    clock: MemoryClock,
    rng: MemoryRandomness,
    streams: MemoryStreams,
}

fn world(user_ignore: Option<&[u8]>) -> World {
    let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
    fs.create_dir_all("/work", Access::Default).unwrap();
    if let Some(content) = user_ignore {
        fs.create_dir_all("/work/.parley-vous", Access::Default)
            .unwrap();
        fs.create_new("/work/.parley-vous/.gitignore", content, Access::Default)
            .unwrap();
    }
    let mut env = MemoryEnvironment::new("/work");
    env.set_var("XDG_STATE_HOME", "/state");
    World {
        fs,
        env,
        clock: MemoryClock::new(UnixMillis::new(1_796_181_228_333), MonotonicNanos::new(0)),
        rng: MemoryRandomness::from_seed(11),
        streams: MemoryStreams::new(),
    }
}

fn config<'a>(secrets: &[&str]) -> StartConfig<'a> {
    StartConfig {
        tool: "count",
        version: "0.1.0",
        session: None,
        inv: None,
        dry_run: false,
        secrets: SecretSet::new(secrets.iter().copied()),
        early_failure: None,
    }
}

/// Starts a run, and stands in for the receipt head (`seq` 1), which a later part writes.
fn started_with_a_head(w: &mut World, c: &StartConfig<'_>) -> Started {
    let reserved = reserve_run(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.rng,
        &mut w.streams,
        c,
    )
    .unwrap();
    let mut started = reserved
        .bootstrap(&mut w.fs, &mut w.clock, &mut w.streams, c)
        .unwrap();
    let head = Record::parse(r#"{"event":"receipt.head","tool":"count","v":"0.1.0","_schema":{"id":"x.head","version":"1.0.0"}}"#).unwrap();
    let line = started
        .writer
        .line(&mut w.clock, &head, &Scrub::Writer { verbatim: &[] })
        .unwrap();
    assert_eq!(line.seq(), 1);
    w.fs.append(&started.place.path, &line.to_bytes(), IfAbsent::Fail)
        .unwrap();
    started
}

#[test]
fn a_relocation_is_written_after_the_head_to_the_receipt_and_to_stderr_as_one_event() {
    let mut w = world(Some(b"*.log\n"));
    let c = config(&[]);
    let mut started = started_with_a_head(&mut w, &c);
    let written = started.write_relocation(&mut w.fs, &mut w.clock, &mut w.streams);
    let line = written.line.clone().expect("a warning was written");
    assert!(
        written.refusal.is_none()
            && written.receipt_failure.is_none()
            && written.stderr_failure.is_none()
    );
    assert_eq!(line.seq(), 2, "the next line of the run, after the head");
    // The receipt: bootstrap is not in it; the head is its first line, the warning its second.
    let receipt = String::from_utf8(w.fs.read(&started.place.path).unwrap()).unwrap();
    let lines: Vec<&str> = receipt.lines().collect();
    assert_eq!(lines.len(), 2, "{receipt}");
    let read: Warning = from_line(lines[1]).unwrap();
    assert_eq!(
        (read.event.as_str(), read.code.as_str(), read.seq),
        ("warning", "receipt.relocated", 2)
    );
    assert!(
        read.problem
            .contains("exists without a line consisting of *"),
        "{}",
        read.problem
    );
    assert_eq!(
        read.remedy_target.as_deref(),
        Some("/work/.parley-vous/.gitignore")
    );
    assert_eq!(check_line(lines[1]), Ok(()));
    // Stderr: the same bytes. One event, one `seq`, one `t` (§1.3).
    let err = String::from_utf8(w.streams.written(StreamName::Stderr).to_vec()).unwrap();
    assert_eq!(err, format!("{}\n", lines[1]));
    // Stdout holds the bootstrap line and nothing else.
    assert_eq!(
        w.streams
            .written(StreamName::Stdout)
            .split(|b| *b == b'\n')
            .count(),
        2
    );
    assert_eq!(started.writer.next_seq(), 3);
}

#[test]
fn a_placement_in_the_repository_writes_no_warning_and_takes_no_seq() {
    let mut w = world(None);
    let c = config(&[]);
    let mut started = started_with_a_head(&mut w, &c);
    let written = started.write_relocation(&mut w.fs, &mut w.clock, &mut w.streams);
    assert!(written.line.is_none() && written.refusal.is_none());
    assert_eq!(started.writer.next_seq(), 2);
    assert_eq!(w.streams.written(StreamName::Stderr), b"");
}

#[test]
fn the_warning_scrubs_a_declared_secret_in_the_user_line_it_quotes() {
    let mut w = world(Some(b"*\n!hunter2/receipts\n"));
    let c = config(&["hunter2"]);
    let mut started = started_with_a_head(&mut w, &c);
    started.write_relocation(&mut w.fs, &mut w.clock, &mut w.streams);
    let receipt = String::from_utf8(w.fs.read(&started.place.path).unwrap()).unwrap();
    assert!(!receipt.contains("hunter2"), "{receipt}");
    assert!(!String::from_utf8_lossy(w.streams.written(StreamName::Stderr)).contains("hunter2"));
}

#[test]
fn a_receipt_that_refuses_the_warning_is_reported_with_the_line_still_on_stderr() {
    // §5.4: a write error is status 4; the caller decides, and sees which sink failed.
    let mut w = world(Some(b"*.log\n"));
    let c = config(&[]);
    let mut started = started_with_a_head(&mut w, &c);
    w.fs.inject(
        Op::Append,
        Paths::Exactly(&started.place.path),
        Fault::Refuse(FsErrorKind::Other, "full".into()),
        0,
        None,
    )
    .unwrap();
    let written = started.write_relocation(&mut w.fs, &mut w.clock, &mut w.streams);
    assert!(written.receipt_failure.is_some());
    assert!(written.line.is_some());
    assert_ne!(w.streams.written(StreamName::Stderr), b"");
    // And a stderr that refuses is reported too.
    let mut w = world(Some(b"*.log\n"));
    let mut started = started_with_a_head(&mut w, &c);
    w.streams.refuse(StreamName::Stderr);
    let written = started.write_relocation(&mut w.fs, &mut w.clock, &mut w.streams);
    assert!(written.stderr_failure.is_some() && written.receipt_failure.is_none());
}

#[test]
fn a_clock_the_line_cannot_hold_is_a_refusal_and_takes_no_seq() {
    let mut w = world(Some(b"*.log\n"));
    let c = config(&[]);
    let mut started = started_with_a_head(&mut w, &c);
    w.clock.set_wall(UnixMillis::new(-1));
    let written = started.write_relocation(&mut w.fs, &mut w.clock, &mut w.streams);
    assert!(written.line.is_none() && written.refusal.is_some());
    assert_eq!(started.writer.next_seq(), 2);
}

#[test]
fn the_warning_is_written_once_whatever_is_called_again() {
    let mut w = world(Some(b"*.log\n"));
    let c = config(&[]);
    let mut started = started_with_a_head(&mut w, &c);
    let first = started.write_relocation(&mut w.fs, &mut w.clock, &mut w.streams);
    assert!(first.line.is_some());
    let again = started.write_relocation(&mut w.fs, &mut w.clock, &mut w.streams);
    assert!(again.line.is_none() && again.refusal.is_none() && again.receipt_failure.is_none());
    let receipt = String::from_utf8(w.fs.read(&started.place.path).unwrap()).unwrap();
    assert_eq!(receipt.matches("receipt.relocated").count(), 1, "{receipt}");
    assert_eq!(started.writer.next_seq(), 3, "no second seq was taken");
    assert_eq!(
        w.streams
            .written(StreamName::Stderr)
            .split(|b| *b == b'\n')
            .count(),
        2
    );
}
