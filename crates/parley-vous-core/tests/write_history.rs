//! The shared history stream (spec §8, informative), through the in-memory ports: where it is,
//! the appends that copy the receipt into it, and what a run says when it cannot have one. The
//! TypeScript writer's rows PE-22a to 22g and 22i to 22n, the core half of PE-31e and PE-34h, and
//! the carried case of a link at a segment's name (flyingrobots/parley-vous#222). Retention by
//! day (PE-22h, 22o, flyingrobots/parley-vous#207) is in `write_history_retention.rs`.
//!
//! The oracle of every expected value is spec §8 and §5.3, and the rows of
//! `docs/topics/parley-emit/test-plan.md`: the stream receives the receipt's bytes and nothing
//! else, it is opt-in, and it never fails a run.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod history_common;

use history_common::{
    HIST, Hooked, Host, OTHER_LINE, SEGMENT, all_valid, bootstrap, emit, end, host, how, parsed,
    plant, proc, proc_in, receipt_text, record, result, start, step, stream, text, warnings,
};
use parley_vous_core::memory::{Fault, MemoryFilesystem, Op, Paths};
use parley_vous_core::port::{
    Access, ByteWindow, Filesystem, FsError, FsErrorKind, IfAbsent, Metadata, StreamName,
};
use parley_vous_core::write::{
    NoStream, REDACTION_UNCHECKED_CODE, Refusal, Route, Run, Scrub, SecretSet, StartConfig,
    reserve_run,
};
use serde_json::{Value, json};

/// A short run: a step, a result and a warning, then `end`.
fn short_run(h: &mut Host, p: &mut history_common::Proc, run: &mut Run) -> u8 {
    emit(h, p, run, Route::Receipt, &step("asked"));
    emit(h, p, run, Route::Stdout, &result(1));
    let warning = record(
        r#"{"event":"warning","code":"input.guessed","problem":"guessed","_schema":{"id":"parley-vous.warning","version":"1.0.0"}}"#,
    );
    emit(h, p, run, Route::Stderr, &warning);
    end(h, p, run)
}

// PE-22a

#[test]
fn a_run_with_no_stream_configured_is_untouched() {
    let mut h = host();
    let mut p = proc_in("/work");
    let mut run = start(&mut h, &mut p, how("count"));
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    let receipt = run.started().place.path.clone();
    assert_eq!(bootstrap(&p)["paths"], json!({ "receipt": receipt }));
    assert_eq!(run.started().history_bookkeeping(), []);
    assert_eq!(run.started().history_path(), None);
    assert_eq!(
        warnings(&stream(&p, StreamName::Stderr), "history.unavailable"),
        0
    );
    assert_eq!(
        h.fs.metadata("/state").map_err(|e| e.kind()),
        Err(FsErrorKind::NotFound),
        "nothing is created under the state directory"
    );
    assert!(all_valid(&receipt_text(&h, &run)) > 0);
}

// PE-22b

#[test]
fn the_stream_receives_the_receipts_bytes_exactly() {
    let mut h = host();
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    assert_eq!(text(&h, SEGMENT), receipt_text(&h, &run));
    assert_eq!(bootstrap(&p)["paths"]["history"], SEGMENT);
    assert_eq!(run.started().history_path(), Some(SEGMENT));
    let declared: Vec<(String, String)> = run
        .started()
        .history_bookkeeping()
        .into_iter()
        .map(|b| (b.op, b.scope))
        .collect();
    assert_eq!(
        declared,
        [
            ("create".to_owned(), "/hist/".to_owned()),
            ("append".to_owned(), "/hist/".to_owned()),
            ("delete".to_owned(), "/hist/".to_owned()),
        ]
    );
    assert_eq!(h.fs.access(SEGMENT), Some(Access::OwnerOnly));
    assert!(all_valid(&stream(&p, StreamName::Stdout)) > 0);
}

// PE-22c

#[test]
fn an_existing_state_directory_enables_the_stream() {
    let mut h = host();
    h.fs.create_dir_all("/state/parley-vous/history", Access::OwnerOnly)
        .unwrap();
    let mut p = proc_in("/work");
    let mut run = start(&mut h, &mut p, how("count"));
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    let segment = "/state/parley-vous/history/2026-12-02.jsonl";
    assert_eq!(bootstrap(&p)["paths"]["history"], segment);
    assert_eq!(text(&h, segment), receipt_text(&h, &run));
}

#[test]
fn a_directory_the_writer_creates_for_the_stream_is_owner_only() {
    let mut h = host();
    let mut p = proc_in("/work");
    p.env.set_var("PARLEY_VOUS_HISTORY", "/home/u/deep/hist");
    let mut run = start(&mut h, &mut p, how("count"));
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    for dir in ["/home", "/home/u", "/home/u/deep", "/home/u/deep/hist"] {
        assert_eq!(h.fs.access(dir), Some(Access::OwnerOnly), "{dir}");
    }
    assert_eq!(
        text(&h, "/home/u/deep/hist/2026-12-02.jsonl"),
        receipt_text(&h, &run)
    );
}

// PE-22d

#[test]
fn the_stream_can_be_switched_off_explicitly() {
    for off in ["off", "0", "FALSE", " no ", "none", "", "  "] {
        let mut h = host();
        h.fs.create_dir_all("/state/parley-vous/history", Access::OwnerOnly)
            .unwrap();
        let mut p = proc_in("/work");
        p.env.set_var("PARLEY_VOUS_HISTORY", off);
        let mut run = start(&mut h, &mut p, how("count"));
        assert_eq!(short_run(&mut h, &mut p, &mut run), 0, "{off:?}");
        assert_eq!(
            names_in(&h, "/state/parley-vous/history"),
            Vec::<String>::new(),
            "{off:?}"
        );
        assert_eq!(bootstrap(&p)["paths"].get("history"), None, "{off:?}");
        assert_eq!(run.started().history_bookkeeping(), [], "{off:?}");
        let stderr = stream(&p, StreamName::Stderr);
        for code in ["history.unavailable", "history.write_failed"] {
            assert_eq!(warnings(&stderr, code), 0, "{off:?}");
        }
    }
}

fn names_in(h: &Host, dir: &str) -> Vec<String> {
    history_common::names(h, dir)
}

// PE-22e

#[test]
fn two_tools_in_two_repositories_share_one_timeline_ordered_by_t() {
    let mut h = host();
    h.fs.create_dir_all("/repo-a", Access::Default).unwrap();
    h.fs.create_dir_all("/repo-b", Access::Default).unwrap();
    let mut pa = proc_in("/repo-a");
    let mut pb = proc_in("/repo-b");
    for p in [&mut pa, &mut pb] {
        p.env.set_var("PARLEY_VOUS_HISTORY", HIST);
    }
    let mut a = start(
        &mut h,
        &mut pa,
        history_common::How {
            session: Some("ses_a"),
            seed: 1,
            ..how("alpha")
        },
    );
    h.clock.set_wall(parley_vous_core::port::UnixMillis::new(
        history_common::NOW_MS + 1,
    ));
    let mut b = start(
        &mut h,
        &mut pb,
        history_common::How {
            session: Some("ses_b"),
            seed: 2,
            ..how("beta")
        },
    );
    for n in 0..3 {
        let t = history_common::NOW_MS + 2 + i64::from(n) * 2;
        h.clock.set_wall(parley_vous_core::port::UnixMillis::new(t));
        emit(&mut h, &mut pa, &mut a, Route::Stdout, &result(n));
        h.clock
            .set_wall(parley_vous_core::port::UnixMillis::new(t + 1));
        emit(&mut h, &mut pb, &mut b, Route::Stdout, &result(n));
    }
    assert_eq!(end(&mut h, &mut pa, &mut a), 0);
    assert_eq!(end(&mut h, &mut pb, &mut b), 0);

    let segment = parsed(&text(&h, SEGMENT));
    let heads: Vec<(&Value, &Value)> = segment
        .iter()
        .filter(|l| l["event"] == "receipt.head")
        .map(|l| (&l["tool"], &l["session"]))
        .collect();
    assert_eq!(
        heads,
        [
            (&json!("alpha"), &json!("ses_a")),
            (&json!("beta"), &json!("ses_b"))
        ]
    );
    let mut ordered = segment.clone();
    ordered.sort_by_key(|l| (l["t"].as_u64().unwrap(), l["seq"].as_u64().unwrap()));
    for (run, repo) in [(&a, "/repo-a"), (&b, "/repo-b")] {
        let id = Value::String(run.started().writer.id().to_owned());
        let slice: Vec<&Value> = segment.iter().filter(|l| l["run"] == id).collect();
        let by_t: Vec<&Value> = ordered.iter().filter(|l| l["run"] == id).collect();
        let receipt = parsed(&receipt_text(&h, run));
        assert_eq!(slice, receipt.iter().collect::<Vec<_>>(), "{repo}");
        assert_eq!(by_t, slice, "ordering by (t, seq) keeps {repo}'s order");
        assert!(run.started().place.path.starts_with(repo));
    }
    assert_eq!(
        segment.len(),
        parsed(&receipt_text(&h, &a)).len() + parsed(&receipt_text(&h, &b)).len()
    );
}

// PE-22f

#[test]
fn a_stream_under_an_unwritable_directory_is_a_warning_not_a_failure() {
    let mut h = host();
    h.fs.create_dir_all("/ro", Access::Default).unwrap();
    h.fs.make_read_only("/ro").unwrap();
    let mut p = proc_in("/work");
    p.env.set_var("PARLEY_VOUS_HISTORY", "/ro/hist");
    let mut run = start(&mut h, &mut p, how("count"));
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    // The directory is created only after the head declares it (flyingrobots/parley-vous#369,
    // ruling point 3): the bootstrap line states the intended placement and the head its
    // bookkeeping, and the failure that follows is the structured warning.
    assert_eq!(
        bootstrap(&p)["paths"]["history"],
        "/ro/hist/2026-12-02.jsonl"
    );
    let head = &parsed(&receipt_text(&h, &run))[0];
    assert!(
        head["effects"]["bookkeeping"]
            .as_array()
            .unwrap()
            .contains(&json!({"op": "create", "scope": "/ro/hist/"})),
        "{head}"
    );
    let receipt = receipt_text(&h, &run);
    assert_eq!(warnings(&receipt, "history.unavailable"), 1, "{receipt}");
    assert_eq!(
        warnings(&stream(&p, StreamName::Stderr), "history.unavailable"),
        1
    );
    assert_eq!(
        run.started().history_unavailable().map(|u| u.cause),
        Some(NoStream::CannotCreate)
    );
    assert!(all_valid(&receipt) > 0);
    assert_eq!(
        h.fs.metadata("/ro/hist").map_err(|e| e.kind()),
        Err(FsErrorKind::NotFound)
    );
}

#[test]
fn a_relative_stream_directory_is_a_warning_not_a_failure() {
    let mut h = host();
    let mut p = proc_in("/work");
    p.env.set_var("PARLEY_VOUS_HISTORY", "hist");
    let mut run = start(&mut h, &mut p, how("count"));
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    assert_unavailable(&h, &p, &run, NoStream::NotAbsolute);
    assert_eq!(
        h.fs.metadata("/work/hist").map_err(|e| e.kind()),
        Err(FsErrorKind::NotFound)
    );
}

/// One `history.unavailable` warning on stderr and in the receipt, no `paths.history`, no
/// bookkeeping, and every line valid.
fn assert_unavailable(h: &Host, p: &history_common::Proc, run: &Run, cause: NoStream) {
    let stderr = stream(p, StreamName::Stderr);
    let receipt = receipt_text(h, run);
    assert_eq!(warnings(&stderr, "history.unavailable"), 1, "{stderr}");
    assert_eq!(warnings(&receipt, "history.unavailable"), 1, "{receipt}");
    assert_eq!(
        run.started().history_unavailable().map(|u| u.cause),
        Some(cause)
    );
    assert_eq!(bootstrap(p)["paths"].get("history"), None);
    assert_eq!(run.started().history_bookkeeping(), []);
    assert_eq!(
        parsed(&receipt)[0]["event"],
        "receipt.head",
        "the head is first"
    );
    assert!(all_valid(&receipt) > 0 && all_valid(&stderr) > 0);
}

// PE-22g

#[test]
fn a_stream_that_fails_mid_run_is_one_warning_and_leaves_the_status_alone() {
    let mut h = host();
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    let head = receipt_text(&h, &run);
    // One append fails, as a full disk does; any later append would land.
    h.fs.inject(
        Op::Append,
        Paths::Exactly(SEGMENT),
        Fault::Refuse(FsErrorKind::Other, "no space".into()),
        0,
        Some(1),
    )
    .unwrap();
    for n in 0..3 {
        emit(&mut h, &mut p, &mut run, Route::Stdout, &result(n));
    }
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
    let receipt = receipt_text(&h, &run);
    assert_eq!(
        warnings(&stream(&p, StreamName::Stderr), "history.write_failed"),
        1
    );
    assert_eq!(warnings(&receipt, "history.write_failed"), 1);
    assert_eq!(text(&h, SEGMENT), head, "one attempted append, then none");
    assert!(all_valid(&receipt) > 0);
}

// PE-22i

#[test]
fn eight_interleaved_runs_never_tear_a_line_of_the_stream() {
    // The host's half, eight real processes appending at once, is the adapter's (one write of a
    // whole line, O_APPEND): here each line is one append through the port, interleaved run by run.
    let mut h = host();
    let mut procs: Vec<history_common::Proc> = Vec::new();
    let mut runs: Vec<Run> = Vec::new();
    let tools: Vec<String> = (0..8).map(|i| format!("tool-{i}")).collect();
    for (i, tool) in tools.iter().enumerate() {
        let cwd = format!("/repo-{i}");
        h.fs.create_dir_all(&cwd, Access::Default).unwrap();
        let mut p = proc_in(&cwd);
        p.env.set_var("PARLEY_VOUS_HISTORY", HIST);
        let seed = u64::try_from(i).unwrap() + 1;
        runs.push(start(
            &mut h,
            &mut p,
            history_common::How { seed, ..how(tool) },
        ));
        procs.push(p);
    }
    for n in 0..60 {
        for (p, run) in procs.iter_mut().zip(runs.iter_mut()) {
            emit(&mut h, p, run, Route::Stdout, &result(n));
        }
    }
    for (p, run) in procs.iter_mut().zip(runs.iter_mut()) {
        assert_eq!(end(&mut h, p, run), 0);
    }
    let segment = text(&h, SEGMENT);
    assert!(segment.ends_with('\n'));
    assert_eq!(all_valid(&segment), 8 * 62);
    let lines = parsed(&segment);
    for run in &runs {
        let id = Value::String(run.started().writer.id().to_owned());
        let slice: Vec<Value> = lines.iter().filter(|l| l["run"] == id).cloned().collect();
        assert_eq!(slice.len(), 62);
        assert_eq!(slice, parsed(&receipt_text(&h, run)));
    }
}

// PE-22j

#[test]
fn a_large_record_reaches_the_stream_as_its_receipt_line() {
    let mut h = host();
    let mut p = proc();
    let mut run = start(
        &mut h,
        &mut p,
        history_common::How {
            resolved_bytes: 70_000,
            ..how("count")
        },
    );
    let rows = "z".repeat(70_000);
    let big = record(&format!(
        r#"{{"event":"result","rows":"{rows}","_schema":{{"id":"x.result","version":"1.0.0"}}}}"#
    ));
    emit(&mut h, &mut p, &mut run, Route::Stdout, &big);
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
    let segment = text(&h, SEGMENT);
    assert_eq!(segment, receipt_text(&h, &run));
    let first = segment.lines().next().unwrap();
    assert!(first.len() > 70_000);
    assert_eq!(
        serde_json::from_str::<Value>(first).unwrap()["event"],
        "receipt.head"
    );
    assert!(parsed(&segment).iter().any(|l| l["event"] == "sidecar"));
    assert!(
        !segment.contains(&rows),
        "the stored rows never reach the stream"
    );
}

// PE-22k

#[test]
fn the_stream_carries_the_receipts_redaction_and_nothing_more() {
    let mut h = host();
    let mut p = proc();
    let mut run = start(
        &mut h,
        &mut p,
        history_common::How {
            secrets: &["hunter2"],
            ..how("count")
        },
    );
    emit(
        &mut h,
        &mut p,
        &mut run,
        Route::Receipt,
        &step("token hunter2"),
    );
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
    let segment = text(&h, SEGMENT);
    assert_eq!(segment, receipt_text(&h, &run));
    assert!(segment.contains("[redacted]"));
    assert!(parsed(&segment).iter().any(|l| l["event"] == "redaction"));
    assert!(!segment.contains("hunter2"));
}

// PE-22l

#[test]
fn a_short_append_is_abandoned_rather_than_continued() {
    let mut h = host();
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    let head = receipt_text(&h, &run);
    h.fs.inject(
        Op::Append,
        Paths::Exactly(SEGMENT),
        Fault::ShortWrite { written: 5 },
        0,
        Some(1),
    )
    .unwrap();
    emit(&mut h, &mut p, &mut run, Route::Stdout, &result(1));
    emit(&mut h, &mut p, &mut run, Route::Stdout, &result(2));
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
    let receipt = receipt_text(&h, &run);
    let cut = receipt.lines().nth(1).unwrap().get(..5).unwrap();
    assert_eq!(
        text(&h, SEGMENT),
        format!("{head}{cut}"),
        "the line is not continued, and nothing follows"
    );
    assert_eq!(warnings(&receipt, "history.write_failed"), 1);
}

// PE-22m

#[test]
fn a_secret_in_the_streams_path_means_no_stream_and_the_head_is_still_first() {
    let mut h = host();
    let mut p = proc_in("/work");
    p.env.set_var("PARLEY_VOUS_HISTORY", "/data/s3cretdir/hist");
    let mut run = start(
        &mut h,
        &mut p,
        history_common::How {
            secrets: &["s3cretdir"],
            ..how("count")
        },
    );
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    assert_unavailable(&h, &p, &run, NoStream::SecretInPath);
    for written in [
        stream(&p, StreamName::Stdout),
        stream(&p, StreamName::Stderr),
        receipt_text(&h, &run),
    ] {
        assert!(!written.contains("s3cretdir"), "{written}");
    }
    assert_eq!(
        h.fs.metadata("/data").map_err(|e| e.kind()),
        Err(FsErrorKind::NotFound)
    );
}

// PE-22n

#[test]
fn a_secret_that_would_rename_the_paths_field_means_no_stream() {
    let mut h = host();
    let mut p = proc();
    let mut run = start(
        &mut h,
        &mut p,
        history_common::How {
            secrets: &["istor"],
            ..how("count")
        },
    );
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    assert_unavailable(&h, &p, &run, NoStream::SecretInPath);
    assert_eq!(
        h.fs.metadata(HIST).map_err(|e| e.kind()),
        Err(FsErrorKind::NotFound)
    );
}

// The carried case: a link at a segment's name (flyingrobots/parley-vous#222).

#[test]
fn a_dangling_link_at_the_segments_name_is_not_created_through() {
    let mut h = host();
    h.fs.create_dir_all("/elsewhere", Access::Default).unwrap();
    h.fs.create_dir_all(HIST, Access::OwnerOnly).unwrap();
    h.fs.symlink(SEGMENT, "/elsewhere/target").unwrap();
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    assert_eq!(
        h.fs.metadata("/elsewhere/target").map_err(|e| e.kind()),
        Err(FsErrorKind::NotFound)
    );
    assert_eq!(warnings(&receipt_text(&h, &run), "history.write_failed"), 1);
}

#[test]
fn a_link_planted_at_the_segments_name_does_not_redirect_lines() {
    let mut h = host();
    plant(&mut h, "/elsewhere/file", b"", 0);
    h.fs.create_dir_all(HIST, Access::OwnerOnly).unwrap();
    h.fs.symlink(SEGMENT, "/elsewhere/file").unwrap();
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    assert_eq!(text(&h, "/elsewhere/file"), "");
    assert_eq!(warnings(&receipt_text(&h, &run), "history.write_failed"), 1);
}

#[test]
fn a_segment_removed_mid_run_is_created_again_whole() {
    let mut h = host();
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    h.fs.remove_file(SEGMENT).unwrap();
    emit(&mut h, &mut p, &mut run, Route::Stdout, &result(1));
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
    let receipt = receipt_text(&h, &run);
    let after_head: String = receipt.split_inclusive('\n').skip(1).collect();
    assert_eq!(text(&h, SEGMENT), after_head);
    assert_eq!(warnings(&receipt, "history.write_failed"), 0);
}

#[test]
fn a_stream_directory_others_can_write_is_not_used() {
    let mut h = host();
    h.fs.create_dir_all(HIST, Access::Default).unwrap();
    h.fs.make_untrusted(HIST).unwrap();
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    assert_unavailable(&h, &p, &run, NoStream::CannotOpen);
    assert_eq!(names_in(&h, HIST), Vec::<String>::new());
}

/// The memory filesystem as a host that cannot hold a directory open.
struct PathOnly(MemoryFilesystem);

impl Filesystem for PathOnly {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        self.0.read(path)
    }
    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        self.0.read_at(path, window)
    }
    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        self.0.metadata(path)
    }
    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        self.0.list_dir(path)
    }
    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        self.0.canonicalize(path)
    }
    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        self.0.create_dir_all(path, access)
    }
    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        self.0.create_new(path, bytes, access)
    }
    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        self.0.append(path, bytes, if_absent)
    }
    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        self.0.hard_link(existing, new)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        self.0.remove_file(path)
    }
    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        self.0.remove_dir_all(path)
    }
}

#[test]
fn a_host_that_cannot_hold_a_directory_open_has_no_stream() {
    let mut fs = PathOnly(host().fs);
    let mut p = proc();
    let mut clock = host().clock;
    let cfg = StartConfig {
        tool: "count",
        version: "0.1.0",
        session: None,
        inv: None,
        dry_run: false,
        secrets: SecretSet::none(),
        early_failure: None,
    };
    let reserved = reserve_run(
        &mut fs,
        &p.env,
        &mut clock,
        &mut parley_vous_core::memory::MemoryRandomness::from_seed(3),
        &mut p.streams,
        &cfg,
    )
    .unwrap();
    assert_eq!(reserved.history_path(), None);
    let began = reserved
        .bootstrap(&mut fs, &mut clock, &mut p.streams, &cfg)
        .unwrap();
    assert_eq!(
        began.history_unavailable().map(|u| u.cause),
        Some(NoStream::NoHeldDirectory)
    );
    assert_eq!(
        fs.metadata(HIST).map_err(|e| e.kind()),
        Err(FsErrorKind::NotFound)
    );
}

// PE-31e, the core's half: without a transform (flyingrobots/parley-vous#284) the stream is the
// receipt, so a record withheld as unchecked (its schema has a pattern no engine in the core
// compiles) is on no stream, and the error that stands in for it names no pattern and no engine.

#[test]
fn a_record_withheld_as_unchecked_is_not_on_the_stream_and_its_error_names_no_pattern() {
    let mut h = host();
    let mut p = proc();
    let mut run = start(
        &mut h,
        &mut p,
        history_common::How {
            secrets: &["8675309"],
            ..how("count")
        },
    );
    let schema =
        json!({"type": "object", "properties": {"value": {"type": "integer"}}, "pattern": "^zq"});
    run.hold_schema("count.result", "1.0.0", schema);
    let withheld = record(
        r#"{"event":"result","value":8675309,"_schema":{"id":"count.result","version":"1.0.0"}}"#,
    );
    let refused = run.emit(
        &mut h.fs,
        &mut h.clock,
        &mut p.streams,
        Route::Stdout,
        &withheld,
        &Scrub::Tool,
    );
    assert!(matches!(refused, Err(Refusal::Withheld(_))), "{refused:?}");
    let ended = run.end(&mut h.fs, &mut h.clock, &mut p.streams, 4).unwrap();
    assert_eq!(ended.status, 4);
    let segment = text(&h, SEGMENT);
    assert_eq!(segment, receipt_text(&h, &run));
    let lines = parsed(&segment);
    assert!(lines.iter().all(|l| l["event"] != "result"));
    assert!(lines.iter().any(|l| l["code"] == REDACTION_UNCHECKED_CODE));
    for fragment in ["8675309", "pattern", "^zq"] {
        assert!(!segment.contains(fragment), "{fragment}");
    }
}

// PE-34h, the core's half: the TypeScript writer's sink object that throws is a JavaScript
// exception the adapter reports (`uncaught.writer_failure`); in the core, a stream directory that
// fails after the head is a host error like any other, and the run still ends complete.

#[test]
fn a_stream_directory_that_fails_after_the_head_leaves_a_complete_receipt() {
    let mut h = host();
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    h.fs.remove_dir_all(HIST).unwrap();
    emit(&mut h, &mut p, &mut run, Route::Stdout, &result(1));
    let retained = run
        .retain_history(
            &mut h.fs,
            &mut h.clock,
            &mut p.streams,
            &mut parley_vous_core::memory::MemoryRandomness::from_seed(5),
        )
        .unwrap();
    assert!(
        !matches!(&retained.outcome, parley_vous_core::write::HistoryRetention::Deleted { deleted, .. } if !deleted.is_empty()),
        "{retained:?}"
    );
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
    let receipt = receipt_text(&h, &run);
    assert_eq!(parsed(&receipt).last().unwrap()["event"], "end");
    assert_eq!(warnings(&receipt, "history.write_failed"), 1);
    assert!(all_valid(&receipt) > 0 && all_valid(&stream(&p, StreamName::Stderr)) > 0);
}

#[test]
fn a_segment_another_run_creates_between_the_two_calls_is_appended_to() {
    let mut h = host();
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    h.fs.remove_file(SEGMENT).unwrap();
    let mut fs = Hooked::new(h.fs);
    fs.create_meanwhile = true;
    let emitted = run
        .emit(
            &mut fs,
            &mut h.clock,
            &mut p.streams,
            Route::Stdout,
            &result(1),
            &Scrub::Tool,
        )
        .unwrap();
    let ours = emitted.line.to_bytes();
    let segment = fs.fs.read(SEGMENT).unwrap();
    assert_eq!(segment, [OTHER_LINE, ours.as_slice()].concat());
    let receipt = String::from_utf8(fs.fs.read(&run.started().place.path).unwrap()).unwrap();
    assert_eq!(warnings(&receipt, "history.write_failed"), 0);
}

// Codex round 1: the stream is a write the head declares (spec §4.3).

#[test]
fn a_stream_the_head_does_not_declare_is_not_written() {
    let mut h = host();
    let mut p = proc();
    let mut run = start(
        &mut h,
        &mut p,
        history_common::How {
            declare: false,
            ..how("count")
        },
    );
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    assert_eq!(
        h.fs.metadata(SEGMENT).map_err(|e| e.kind()),
        Err(FsErrorKind::NotFound),
        "nothing is appended"
    );
    let receipt = receipt_text(&h, &run);
    assert_eq!(warnings(&receipt, "history.unavailable"), 1);
    assert_eq!(
        run.started().history_unavailable().map(|u| u.cause),
        Some(NoStream::Undeclared)
    );
    assert!(all_valid(&receipt) > 0);
}

// Codex round 1: nothing is created beneath a directory the secure-path rule refuses.

#[test]
fn a_missing_stream_directory_under_an_untrusted_parent_is_not_created() {
    let mut h = host();
    h.fs.create_dir_all("/shared", Access::Default).unwrap();
    h.fs.make_untrusted("/shared").unwrap();
    let mut p = proc_in("/work");
    p.env.set_var("PARLEY_VOUS_HISTORY", "/shared/hist");
    let mut run = start(&mut h, &mut p, how("count"));
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    assert_unavailable(&h, &p, &run, NoStream::CannotOpen);
    assert_eq!(
        h.fs.metadata("/shared/hist").map_err(|e| e.kind()),
        Err(FsErrorKind::NotFound)
    );
}

// Codex round 1: a stream that refuses only the `end` line is reported to the caller, since
// nothing may follow `end`.

#[test]
fn a_stream_that_refuses_the_end_line_is_reported_in_the_ended_run() {
    let mut h = host();
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    emit(&mut h, &mut p, &mut run, Route::Stdout, &result(1));
    h.fs.inject(
        Op::Append,
        Paths::Exactly(SEGMENT),
        Fault::Refuse(FsErrorKind::Other, "no space".into()),
        0,
        Some(1),
    )
    .unwrap();
    let ended = run.end(&mut h.fs, &mut h.clock, &mut p.streams, 0).unwrap();
    assert_eq!(ended.status, 0);
    assert_eq!(ended.history_failed, Some(FsErrorKind::Other));
    let receipt = receipt_text(&h, &run);
    assert_eq!(parsed(&receipt).last().unwrap()["event"], "end");
    assert!(!text(&h, SEGMENT).contains("\"event\":\"end\""));
}

#[test]
fn a_run_whose_stream_took_every_line_reports_no_failure_at_end() {
    let mut h = host();
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    let ended = run.end(&mut h.fs, &mut h.clock, &mut p.streams, 0).unwrap();
    assert_eq!(ended.history_failed, None);
}

// Codex round 2: an `append` declaration alone does not authorize creating the segment.

#[test]
fn a_head_that_declares_append_but_not_create_gets_no_stream() {
    let mut h = host();
    let mut p = proc();
    let mut run = start(
        &mut h,
        &mut p,
        history_common::How {
            create: false,
            ..how("count")
        },
    );
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    assert_eq!(
        h.fs.metadata(SEGMENT).map_err(|e| e.kind()),
        Err(FsErrorKind::NotFound),
        "the segment is not created"
    );
    assert_eq!(
        run.started().history_unavailable().map(|u| u.cause),
        Some(NoStream::Undeclared)
    );
}

// Codex round 2: an end line the host failed after it landed is reported as unconfirmed, and is
// in the stream.

#[test]
fn an_end_line_that_landed_before_the_host_failed_is_reported_and_present() {
    let mut h = host();
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    h.fs.inject(
        Op::Append,
        Paths::Exactly(SEGMENT),
        Fault::FailAfterEffect("close failed".into()),
        0,
        Some(1),
    )
    .unwrap();
    let ended = run.end(&mut h.fs, &mut h.clock, &mut p.streams, 0).unwrap();
    assert_eq!(ended.history_failed, Some(FsErrorKind::Other));
    assert_eq!(
        text(&h, SEGMENT),
        receipt_text(&h, &run),
        "the end line is there"
    );
}

// Codex round 3: a `create` declaration alone does not authorize appending.

#[test]
fn a_head_that_declares_create_but_not_append_leaves_the_segment_alone() {
    let mut h = host();
    plant(&mut h, SEGMENT, OTHER_LINE, 0);
    let mut p = proc();
    let mut run = start(
        &mut h,
        &mut p,
        history_common::How {
            append: false,
            ..how("count")
        },
    );
    assert_eq!(short_run(&mut h, &mut p, &mut run), 0);
    assert_eq!(
        h.fs.read(SEGMENT).unwrap(),
        OTHER_LINE,
        "its bytes are unchanged"
    );
    assert_eq!(
        run.started().history_unavailable().map(|u| u.cause),
        Some(NoStream::Undeclared)
    );
}
