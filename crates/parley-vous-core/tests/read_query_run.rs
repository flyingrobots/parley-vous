//! The run a read is recorded as, against what it does to the filesystem (spec §4.3, §5, §5.2,
//! §5.4): the head declares its bookkeeping, and no failed read leaves the receipt directory held
//! open. Review threads on flyingrobots/parley-vous#357; `docs/topics/parley-read/core-query.md`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_query_common;

mod read_local_user;
use parley_vous_core::memory::MemoryEnvironment;
use parley_vous_core::memory::{Fault, MemoryRandomness, Op, Paths};
use parley_vous_core::port::{
    Access, Clock, DirHandle, Filesystem, FsErrorKind, MonotonicNanos, UnixMillis,
};
use parley_vous_core::port::{EnvError, EnvErrorKind, Environment, StreamName};
use parley_vous_core::read::{
    AskerRequest, OpenRequest, QueryError, QueryOptions, QueryOutcome, RecordRequest, WindowRequest,
};
use parley_vous_core::write::Refusal;
use read_local_user::{open_records, query_receipts};
use read_query_common::{RECEIPTS, WIDE, World, request};
use serde_json::{Value, json};
use std::cell::Cell;

fn head_effects(w: &World, run: &str) -> Value {
    let load = w.load();
    load.bundles
        .iter()
        .find(|b| b.run == run)
        .unwrap()
        .records
        .iter()
        .find(|r| r.event.as_deref() == Some("receipt.head"))
        .unwrap()
        .value["effects"]
        .clone()
}

fn entry(op: &str, scope: &str) -> Value {
    json!({"op": op, "scope": scope})
}

#[test]
fn the_head_declares_the_receipt_and_the_ignore_file_it_made_in_the_repository() {
    let mut w = World::new();
    let answer = w.answer(&request("everything", WIDE));
    let dir = "/work/.parley-vous/receipts/";
    assert!(answer.receipt.starts_with(dir), "{}", answer.receipt);
    assert!(w.exists("/work/.parley-vous/.gitignore"));
    let effects = head_effects(&w, &answer.run);
    assert_eq!(effects["writes"], json!([]));
    let bookkeeping = effects["bookkeeping"].as_array().unwrap();
    // The default reader retention may delete this reader's own read receipts, so it is declared
    // (flyingrobots/parley-vous#435).
    for want in [
        entry("create", dir),
        entry("append", dir),
        entry("create", "/work/.parley-vous/.gitignore"),
        entry("delete", dir),
    ] {
        assert!(bookkeeping.contains(&want), "{want} in {bookkeeping:?}");
    }
    assert_eq!(bookkeeping.len(), 4, "{bookkeeping:?}");
}

#[test]
fn the_head_declares_the_state_directory_when_placement_falls_back_to_it() {
    let mut w = World::new();
    w.fs.make_read_only("/work").unwrap();
    let answer = w.answer(&request("everything", WIDE));
    assert!(
        answer.receipt.starts_with("/state/parley-vous/"),
        "{}",
        answer.receipt
    );
    let dir = format!("{}/", answer.receipt.rsplit_once('/').unwrap().0);
    let effects = head_effects(&w, &answer.run);
    let bookkeeping = effects["bookkeeping"].as_array().unwrap();
    assert_eq!(
        bookkeeping,
        &vec![
            entry("create", &dir),
            entry("append", &dir),
            entry("delete", &dir)
        ],
        "no ignore file is made in the state directory"
    );
}

/// A wall clock that reads a time a line can hold for its first `good` readings, then one it
/// cannot (spec §5.4: a failed port).
struct FailingClock {
    good: u32,
    read: u32,
}

impl Clock for FailingClock {
    fn wall(&mut self) -> UnixMillis {
        self.read += 1;
        if self.read <= self.good {
            UnixMillis::new(1_796_181_228_333)
        } else {
            UnixMillis::new(-1)
        }
    }

    fn monotonic(&mut self) -> MonotonicNanos {
        MonotonicNanos::new(0)
    }
}

#[test]
fn no_read_leaves_a_directory_held_open_whichever_line_the_clock_refuses() {
    let mut failed = 0;
    for good in 0..40 {
        let mut w = World::new();
        let mut clock = FailingClock { good, read: 0 };
        let outcome = query_receipts(
            &mut w.fs,
            &w.env,
            &mut clock,
            &mut MemoryRandomness::from_seed(3),
            &mut w.streams,
            &request("everything", WIDE),
            &QueryOptions::default(),
        );
        failed += usize::from(outcome.is_err());
        for id in 0..64 {
            assert!(
                w.fs.create_new_in(DirHandle::new(id), "probe", b"", Access::Default)
                    .is_err(),
                "handle {id} is still open after a read whose clock refused after {good} readings: {outcome:?}"
            );
        }
    }
    assert!(failed > 0, "some reads failed on the clock");
}

#[test]
fn the_head_declares_the_ignore_file_placement_made_before_it_fell_back_to_state() {
    let mut w = World::new();
    // Hygiene succeeds and makes `.parley-vous/.gitignore`; the repository's receipt directory
    // then cannot be made, so placement falls back to the state directory.
    w.fs.inject(
        Op::CreateDirAll,
        Paths::Exactly("/work/.parley-vous/receipts"),
        Fault::Refuse(FsErrorKind::Other, "no permission".to_owned()),
        0,
        None,
    )
    .unwrap();
    let answer = w.answer(&request("everything", WIDE));
    assert!(
        answer.receipt.starts_with("/state/parley-vous/"),
        "{}",
        answer.receipt
    );
    assert!(
        w.exists("/work/.parley-vous/.gitignore"),
        "the ignore file was made"
    );
    let dir = format!("{}/", answer.receipt.rsplit_once('/').unwrap().0);
    let effects = head_effects(&w, &answer.run);
    let bookkeeping = effects["bookkeeping"].as_array().unwrap();
    assert_eq!(
        bookkeeping,
        &vec![
            entry("create", &dir),
            entry("append", &dir),
            entry("delete", &dir),
            entry("create", "/work/.parley-vous/.gitignore"),
        ]
    );
}

#[test]
fn the_head_declares_no_ignore_file_that_was_already_there() {
    let mut w = World::new();
    w.fs.create_dir_all("/work/.parley-vous", Access::Default)
        .unwrap();
    w.fs.create_new("/work/.parley-vous/.gitignore", b"*\n", Access::Default)
        .unwrap();
    let answer = w.answer(&request("everything", WIDE));
    let dir = "/work/.parley-vous/receipts/";
    let effects = head_effects(&w, &answer.run);
    assert_eq!(
        effects["bookkeeping"].as_array().unwrap(),
        &vec![
            entry("create", dir),
            entry("append", dir),
            entry("delete", dir)
        ]
    );
}

#[test]
fn a_read_whose_head_is_refused_says_whether_its_receipt_was_taken_back() {
    let (mut left_behind, mut clean) = (0, 0);
    for good in 0..40 {
        for stuck in [false, true] {
            let mut w = World::new();
            if stuck {
                w.fs.inject(
                    Op::RemoveFile,
                    Paths::Under(RECEIPTS),
                    Fault::Refuse(FsErrorKind::Other, "no permission".to_owned()),
                    0,
                    None,
                )
                .unwrap();
            }
            let mut clock = FailingClock { good, read: 0 };
            let outcome = query_receipts(
                &mut w.fs,
                &w.env,
                &mut clock,
                &mut MemoryRandomness::from_seed(3),
                &mut w.streams,
                &request("everything", WIDE),
                &QueryOptions::default(),
            );
            let Err(QueryError::Abandoned { refusal, left }) = outcome else {
                continue;
            };
            assert!(
                matches!(refusal, Refusal::ClockOutOfRange { .. }),
                "{refusal:?}"
            );
            if stuck {
                assert_eq!(left.len(), 1, "{left:?}");
                assert!(
                    left[0].starts_with(RECEIPTS) && w.exists(&left[0]),
                    "{left:?}"
                );
                left_behind += 1;
            } else {
                assert_eq!(left, Vec::<String>::new());
                clean += 1;
            }
        }
    }
    assert!(left_behind > 0 && clean > 0, "{left_behind} {clean}");
}

/// An environment whose working directory moves after it is first read, as another thread's
/// `chdir` can move a real process's.
struct Moving {
    inner: MemoryEnvironment,
    reads: Cell<u32>,
}

impl Environment for Moving {
    fn var(&self, name: &str) -> Result<Option<String>, EnvError> {
        self.inner.var(name)
    }

    fn current_dir(&self) -> Result<String, EnvError> {
        self.reads.set(self.reads.get() + 1);
        Ok(if self.reads.get() == 1 {
            "/work".to_owned()
        } else {
            "/elsewhere".to_owned()
        })
    }

    fn home_dir(&self) -> Result<Option<String>, EnvError> {
        self.inner.home_dir()
    }
}

#[test]
fn the_receipt_is_placed_in_the_directory_the_read_was_made_against() {
    let mut w = World::new();
    w.fs.create_dir_all("/elsewhere", Access::Default).unwrap();
    let env = Moving {
        inner: w.env.clone(),
        reads: Cell::new(0),
    };
    let outcome = query_receipts(
        &mut w.fs,
        &env,
        &mut w.clock,
        &mut w.random,
        &mut w.streams,
        &request("everything", WIDE),
        &QueryOptions::default(),
    )
    .unwrap();
    let QueryOutcome::Answered(answer) = outcome else {
        panic!("refused")
    };
    assert!(answer.receipt.starts_with(RECEIPTS), "{}", answer.receipt);
    assert!(!w.exists("/elsewhere/.parley-vous"));
    assert!(answer.load.bundles.iter().any(|b| b.run == answer.run));
}

/// An environment whose working directory cannot be read, as a deleted one cannot.
struct NoCwd(MemoryEnvironment);

impl Environment for NoCwd {
    fn var(&self, name: &str) -> Result<Option<String>, EnvError> {
        self.0.var(name)
    }

    fn current_dir(&self) -> Result<String, EnvError> {
        Err(EnvError::new(
            EnvErrorKind::Unavailable,
            "the working directory was deleted".to_owned(),
        ))
    }

    fn home_dir(&self) -> Result<Option<String>, EnvError> {
        self.0.home_dir()
    }
}

/// Spec §3.2 (flyingrobots/parley-vous#427): a read whose run cannot be placed says so in exactly
/// one `startup.failed` line on stderr, writes nothing on stdout and leaves no receipt.
fn says_it_could_not_start(w: &World, error: &QueryError) {
    assert!(matches!(error, QueryError::Start(_)), "{error:?}");
    let stderr = w.stream_lines(StreamName::Stderr);
    assert_eq!(stderr.len(), 1, "{stderr:?}");
    let line: Value = serde_json::from_str(&stderr[0]).unwrap();
    assert_eq!(line["event"], "startup.failed", "{line}");
    assert_eq!(line["seq"], 0, "{line}");
    assert!(
        line["code"].as_str().unwrap().starts_with("startup."),
        "{line}"
    );
    assert_eq!(w.stream_lines(StreamName::Stdout), Vec::<String>::new());
}

#[test]
fn a_query_without_a_working_directory_emits_startup_failed() {
    let mut w = World::new();
    let env = NoCwd(w.env.clone());
    let error = query_receipts(
        &mut w.fs,
        &env,
        &mut w.clock,
        &mut w.random,
        &mut w.streams,
        &request("everything", WIDE),
        &QueryOptions::default(),
    )
    .unwrap_err();
    says_it_could_not_start(&w, &error);
}

#[test]
fn a_drill_down_without_a_working_directory_emits_startup_failed() {
    let mut w = World::new();
    let env = NoCwd(w.env.clone());
    let open = OpenRequest {
        asker: Some(AskerRequest {
            tool: Some("t".to_owned()),
            ..AskerRequest::default()
        }),
        view: Some("everything".to_owned()),
        window: Some(WindowRequest {
            from: Some(json!(WIDE.0)),
            to: Some(json!(WIDE.1)),
            ..WindowRequest::default()
        }),
        records: Some(vec![RecordRequest {
            run: Some("01M8TBWYSDXG03X4NG1KBTJWA3".to_owned()),
            seq: Some(json!(1)),
        }]),
        ..OpenRequest::default()
    };
    let error = open_records(
        &mut w.fs,
        &env,
        &mut w.clock,
        &mut w.random,
        &mut w.streams,
        &open,
        &QueryOptions::default(),
    )
    .unwrap_err();
    says_it_could_not_start(&w, &error);
}

struct MidnightClock {
    calls: u32,
}

impl Clock for MidnightClock {
    fn wall(&mut self) -> UnixMillis {
        self.calls += 1;
        // First four readings (ULID, history, bootstrap, head) on 2026-12-01 UTC;
        // later readings (query, lens, end) on 2026-12-02 UTC.
        if self.calls <= 5 {
            UnixMillis::new(1_796_169_599_000)
        } else {
            UnixMillis::new(1_796_169_601_000)
        }
    }

    fn monotonic(&mut self) -> MonotonicNanos {
        MonotonicNanos::new(0)
    }
}

#[test]
fn the_head_declares_history_create_and_append_without_delete_and_rolls_over_midnight() {
    let mut w = World::new();
    w.env.set_var("PARLEY_VOUS_HISTORY", "/history");
    let mut clock = MidnightClock { calls: 0 };
    let QueryOutcome::Answered(answer) = w.ask_on(&mut clock, &request("everything", WIDE)) else {
        panic!("refused");
    };
    let effects = head_effects(&w, &answer.run);
    let bookkeeping = effects["bookkeeping"].as_array().unwrap();
    assert!(
        bookkeeping.contains(&entry("create", "/history/")),
        "{bookkeeping:?}"
    );
    assert!(
        bookkeeping.contains(&entry("append", "/history/")),
        "{bookkeeping:?}"
    );
    assert!(
        !bookkeeping.contains(&entry("delete", "/history/")),
        "a read never declares retention deletion: {bookkeeping:?}"
    );
    let stderr = w.stream_lines(StreamName::Stderr);
    assert!(
        stderr.is_empty(),
        "expected no history.unavailable warning on stderr, got: {stderr:?}"
    );
    let history_files = w.fs.list_dir("/history").unwrap_or_default();
    assert!(
        w.exists("/history/2026-12-01.jsonl"),
        "history files: {history_files:?}"
    );
    assert!(
        w.exists("/history/2026-12-02.jsonl"),
        "history files: {history_files:?}"
    );
}

#[test]
fn a_read_with_opted_in_state_history_declares_history_bookkeeping_without_warning() {
    let mut w = World::new();
    w.fs.create_dir_all("/state/parley-vous/history", Access::OwnerOnly)
        .unwrap();
    let answer = w.answer(&request("everything", WIDE));
    let effects = head_effects(&w, &answer.run);
    let bookkeeping = effects["bookkeeping"].as_array().unwrap();
    let history_scope = "/state/parley-vous/history/";
    assert!(
        bookkeeping.contains(&entry("create", history_scope)),
        "{bookkeeping:?}"
    );
    assert!(
        bookkeeping.contains(&entry("append", history_scope)),
        "{bookkeeping:?}"
    );
    assert!(
        !bookkeeping.contains(&entry("delete", history_scope)),
        "{bookkeeping:?}"
    );
    assert!(
        w.stream_lines(StreamName::Stderr).is_empty(),
        "{:?}",
        w.stream_lines(StreamName::Stderr)
    );
}
