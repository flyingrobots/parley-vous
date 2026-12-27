//! The three limits of the shared history stream the owner ruled on (flyingrobots/parley-vous#369,
//! ruling of 2026-12-05: A, B, B), through the in-memory ports:
//!
//! 1. The supported calendar ends at 9999-12-31: a reading past it places no line on the stream
//!    and deletes nothing, says so in a structured line, and leaves the receipt whole.
//! 2. A line goes to the segment of the UTC day of its own `t`, reassessed at every append, and
//!    retention places its window by the clock when it runs, sparing a safety margin of days.
//! 3. The stream's directory is created after the head declares it; `paths.history` states the
//!    intended placement, and a creation that fails later is a structured warning.
//!
//! The oracle of each expected value is the ruling and spec §8 (draft under Unreleased): segment
//! names are UTC dates `YYYY-MM-DD` from 0000-01-01 to 9999-12-31, today's and yesterday's
//! segments are never deleted whatever the window, and bookkeeping is declared before it is
//! performed (§4.3).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod history_common;

use history_common::{
    DAY_MS, HIST, HOUR_MS, Host, NOW_MS, Proc, SEGMENT, TODAY, bootstrap, emit, end, host, how,
    names, parsed, plant, prepare, proc, proc_in, receipt_text, result, start, text, warnings,
};
use parley_vous_core::memory::{MemoryFilesystem, MemoryRandomness};
use parley_vous_core::port::{
    Access, ByteWindow, DirHandle, Filesystem, FsError, FsErrorKind, IfAbsent, Metadata, UnixMillis,
};
use parley_vous_core::write::{
    HistoryNotRetained, HistoryRetained, HistoryRetention, NoStream, Route, Run,
};
use serde_json::{Value, json};

/// The first millisecond of 2026-12-03 (UTC), the day after the test's "now".
const MIDNIGHT: i64 = NOW_MS - NOW_MS % DAY_MS + DAY_MS;

/// 10000-01-01T00:00:00Z: the first reading past the supported calendar. Oracle: 253 402 300 800
/// seconds is 9999-12-31T23:59:59Z plus one second (ISO 8601, proleptic Gregorian).
const PAST_9999: i64 = 253_402_300_800_000;

fn retain(h: &mut Host, p: &mut Proc, run: &mut Run) -> HistoryRetained {
    run.retain_history(
        &mut h.fs,
        &mut h.clock,
        &mut p.streams,
        &mut MemoryRandomness::from_seed(5),
    )
    .unwrap()
}

/// The warnings of `code` in `text`, each line parsed.
fn warning_lines(text: &str, code: &str) -> Vec<Value> {
    parsed(text)
        .into_iter()
        .filter(|l| l["event"] == "warning" && l["code"] == code)
        .collect()
}

/// Whether the result line numbered `n` is in `text`.
fn holds_result(text: &str, n: u32) -> bool {
    parsed(text)
        .iter()
        .any(|l| l["event"] == "result" && l["n"] == n)
}

// Ruling point 1: an unusable clock prevents history placement and retention with a structured
// warning, and does not prevent the receipt.

#[test]
fn a_clock_that_passes_9999_mid_run_ends_the_stream_with_a_warning_and_keeps_the_receipt() {
    let mut h = host();
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    emit(&mut h, &mut p, &mut run, Route::Stdout, &result(1));
    h.clock.set_wall(UnixMillis::new(PAST_9999));
    emit(&mut h, &mut p, &mut run, Route::Stdout, &result(2));
    assert_eq!(end(&mut h, &mut p, &mut run), 0, "the status is unchanged");
    let receipt = receipt_text(&h, &run);
    assert!(
        holds_result(&receipt, 2),
        "the receipt holds the later line"
    );
    assert_eq!(parsed(&receipt).last().unwrap()["event"], "end");
    let segment = text(&h, SEGMENT);
    assert!(
        holds_result(&segment, 1),
        "the earlier line is on the stream"
    );
    assert!(
        !holds_result(&segment, 2),
        "no line past 9999-12-31 is placed in any segment: {segment}"
    );
    assert_eq!(names(&h, HIST), [TODAY], "no segment name is fabricated");
    let said = warning_lines(&receipt, "history.unavailable");
    assert_eq!(said.len(), 1, "{receipt}");
    let problem = said[0]["problem"].as_str().unwrap();
    assert!(problem.contains("9999-12-31"), "{problem}");
}

#[test]
fn retention_on_a_clock_past_9999_deletes_nothing_and_records_why() {
    let mut h = host();
    plant(
        &mut h,
        &format!("{HIST}/2000-01-01.jsonl"),
        b"{}\n",
        -30 * DAY_MS,
    );
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    h.clock.set_wall(UnixMillis::new(PAST_9999));
    let retained = retain(&mut h, &mut p, &mut run);
    assert_eq!(
        retained.outcome,
        HistoryRetention::NotPerformed(HistoryNotRetained::ClockUnusable)
    );
    assert!(names(&h, HIST).contains(&"2000-01-01.jsonl".to_owned()));
    let step = retained.step.unwrap().unwrap();
    let line: Value = serde_json::from_str(step.line.text()).unwrap();
    assert_eq!(line["decision"], "history retention: not performed");
    let because = line["because"].as_str().unwrap();
    assert!(because.contains("9999-12-31"), "{because}");
}

// Ruling point 2: the current segment is reassessed at append time, and retention's window and
// safety margin are placed by the clock when it runs.

#[test]
fn a_line_written_after_midnight_utc_goes_to_the_new_days_segment() {
    let mut h = host();
    h.clock.set_wall(UnixMillis::new(MIDNIGHT - 1_000));
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    emit(&mut h, &mut p, &mut run, Route::Stdout, &result(1));
    h.clock.set_wall(UnixMillis::new(MIDNIGHT + 1_000));
    emit(&mut h, &mut p, &mut run, Route::Stdout, &result(2));
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
    let before = text(&h, SEGMENT);
    let after = text(&h, "/hist/2026-12-03.jsonl");
    assert!(
        holds_result(&before, 1) && !holds_result(&before, 2),
        "{before}"
    );
    assert!(holds_result(&after, 2), "{after}");
    assert_eq!(
        format!("{before}{after}"),
        receipt_text(&h, &run),
        "the two segments hold the receipt's bytes, split at midnight"
    );
    assert_eq!(
        bootstrap(&p)["paths"]["history"],
        SEGMENT,
        "the bootstrap line names the segment the run starts in"
    );
}

#[test]
fn a_run_that_declared_only_its_first_segment_ends_its_stream_at_midnight() {
    let mut h = host();
    h.clock.set_wall(UnixMillis::new(MIDNIGHT - 1_000));
    let mut p = proc();
    let mut run = start(
        &mut h,
        &mut p,
        history_common::How {
            append_scope: Some(SEGMENT),
            ..how("count")
        },
    );
    emit(&mut h, &mut p, &mut run, Route::Stdout, &result(1));
    h.clock.set_wall(UnixMillis::new(MIDNIGHT + 1_000));
    emit(&mut h, &mut p, &mut run, Route::Stdout, &result(2));
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
    assert!(!holds_result(&text(&h, SEGMENT), 2), "no undeclared append");
    assert_eq!(names(&h, HIST), [TODAY], "no undeclared segment");
    let receipt = receipt_text(&h, &run);
    assert!(holds_result(&receipt, 2));
    assert_eq!(warnings(&receipt, "history.unavailable"), 1, "{receipt}");
}

#[test]
fn retention_places_its_window_by_the_clock_when_it_runs() {
    let mut h = host();
    plant(
        &mut h,
        &format!("{HIST}/2026-12-01.jsonl"),
        b"{}\n",
        -5 * DAY_MS,
    );
    let mut p = proc();
    p.env.set_var("PARLEY_VOUS_HISTORY_DAYS", "2");
    let mut run = start(&mut h, &mut p, how("count"));
    // Two days on, by the clock: the window is 2026-12-03 and 2026-12-04.
    h.clock.set_wall(UnixMillis::new(NOW_MS + 2 * DAY_MS));
    emit(&mut h, &mut p, &mut run, Route::Stdout, &result(1));
    let retained = retain(&mut h, &mut p, &mut run);
    assert_eq!(
        retained.outcome,
        HistoryRetention::Deleted {
            days: 2,
            deleted: vec!["2026-12-01.jsonl".to_owned()],
            // Written within the last 24 hours by the filesystem's clock.
            spared: vec![TODAY.to_owned()],
            stopped: None,
            stranded: vec![],
        }
    );
}

#[test]
fn a_one_day_window_never_deletes_yesterdays_segment() {
    let mut h = host();
    for name in ["2026-11-30.jsonl", "2026-12-01.jsonl"] {
        plant(&mut h, &format!("{HIST}/{name}"), b"{}\n", -5 * DAY_MS);
    }
    let mut p = proc();
    p.env.set_var("PARLEY_VOUS_HISTORY_DAYS", "1");
    let mut run = start(&mut h, &mut p, how("count"));
    let retained = retain(&mut h, &mut p, &mut run);
    assert_eq!(
        retained.outcome,
        HistoryRetention::Deleted {
            days: 1,
            deleted: vec!["2026-11-30.jsonl".to_owned()],
            // Within the safety margin: today's and yesterday's segments are never deleted.
            spared: vec!["2026-12-01.jsonl".to_owned()],
            stopped: None,
            stranded: vec![],
        }
    );
    assert_eq!(names(&h, HIST), ["2026-12-01.jsonl", TODAY]);
}

#[test]
fn retention_after_midnight_measures_the_grace_period_from_the_current_segment() {
    let mut h = host();
    // 23 hours before the start segment (2026-12-02.jsonl, modified at 0), but 25 hours before
    // the current segment (2026-12-03.jsonl, modified at +2 hours).
    plant(
        &mut h,
        &format!("{HIST}/2026-11-29.jsonl"),
        b"{}\n",
        -23 * HOUR_MS,
    );
    h.clock.set_wall(UnixMillis::new(MIDNIGHT - 1_000));
    let mut p = proc();
    p.env.set_var("PARLEY_VOUS_HISTORY_DAYS", "2");
    let mut run = start(&mut h, &mut p, how("count"));
    h.clock.set_wall(UnixMillis::new(MIDNIGHT + 1_000));
    h.fs.set_time(history_common::at(2 * HOUR_MS));
    emit(&mut h, &mut p, &mut run, Route::Stdout, &result(1));
    let retained = retain(&mut h, &mut p, &mut run);
    assert_eq!(
        retained.outcome,
        HistoryRetention::Deleted {
            days: 2,
            deleted: vec!["2026-11-29.jsonl".to_owned()],
            spared: vec![],
            stopped: None,
            stranded: vec![],
        }
    );
    assert_eq!(names(&h, HIST), [TODAY, "2026-12-03.jsonl"]);
}

// Ruling point 3: declare the bookkeeping effect before performing it.

struct WatchCreate {
    fs: MemoryFilesystem,
    watch_dir: String,
    receipt_path: String,
    head_in_receipt_when_created: Option<bool>,
}

impl Filesystem for WatchCreate {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError> {
        self.fs.read(path)
    }
    fn read_at(&self, path: &str, window: ByteWindow) -> Result<Vec<u8>, FsError> {
        self.fs.read_at(path, window)
    }
    fn metadata(&self, path: &str) -> Result<Metadata, FsError> {
        self.fs.metadata(path)
    }
    fn list_dir(&self, path: &str) -> Result<Vec<String>, FsError> {
        self.fs.list_dir(path)
    }
    fn canonicalize(&self, path: &str) -> Result<String, FsError> {
        self.fs.canonicalize(path)
    }
    fn create_dir_all(&mut self, path: &str, access: Access) -> Result<(), FsError> {
        if path == self.watch_dir {
            let has_head = self
                .fs
                .read(&self.receipt_path)
                .ok()
                .and_then(|bytes| String::from_utf8(bytes).ok())
                .is_some_and(|text| text.contains("receipt.head"));
            self.head_in_receipt_when_created = Some(has_head);
        }
        self.fs.create_dir_all(path, access)
    }
    fn create_new(&mut self, path: &str, bytes: &[u8], access: Access) -> Result<(), FsError> {
        self.fs.create_new(path, bytes, access)
    }
    fn creates_anchored(&self) -> bool {
        self.fs.creates_anchored()
    }
    fn open_dir(&mut self, path: &str) -> Result<DirHandle, FsError> {
        self.fs.open_dir(path)
    }
    fn close_dir(&mut self, dir: DirHandle) {
        self.fs.close_dir(dir);
    }
    fn create_new_in(
        &mut self,
        dir: DirHandle,
        relative: &str,
        bytes: &[u8],
        access: Access,
    ) -> Result<(), FsError> {
        self.fs.create_new_in(dir, relative, bytes, access)
    }
    fn remove_in(&mut self, dir: DirHandle, relative: &str) -> Result<(), FsError> {
        self.fs.remove_in(dir, relative)
    }
    fn metadata_in(&self, dir: DirHandle, relative: &str) -> Result<Metadata, FsError> {
        self.fs.metadata_in(dir, relative)
    }
    fn list_dir_in(&self, dir: DirHandle, relative: &str) -> Result<Vec<String>, FsError> {
        self.fs.list_dir_in(dir, relative)
    }
    fn supports_rename_in(&self) -> bool {
        self.fs.supports_rename_in()
    }
    fn rename_in(&mut self, dir: DirHandle, from: &str, to: &str) -> Result<(), FsError> {
        self.fs.rename_in(dir, from, to)
    }
    fn append_in(&mut self, dir: DirHandle, relative: &str, bytes: &[u8]) -> Result<(), FsError> {
        self.fs.append_in(dir, relative, bytes)
    }
    fn append(&mut self, path: &str, bytes: &[u8], if_absent: IfAbsent) -> Result<(), FsError> {
        self.fs.append(path, bytes, if_absent)
    }
    fn hard_link(&mut self, existing: &str, new: &str) -> Result<(), FsError> {
        self.fs.hard_link(existing, new)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), FsError> {
        self.fs.remove_file(path)
    }
    fn remove_dir_all(&mut self, path: &str) -> Result<(), FsError> {
        self.fs.remove_dir_all(path)
    }
}

#[test]
fn the_streams_directory_is_created_only_after_the_head_declares_it() {
    let mut h = host();
    let mut p = proc_in("/work");
    p.env.set_var("PARLEY_VOUS_HISTORY", "/home/u/deep/hist");
    let (mut run, head, supplied) = prepare(&mut h, &mut p, how("count"), |_| {});
    assert_eq!(
        h.fs.metadata("/home/u/deep/hist").map_err(|e| e.kind()),
        Err(FsErrorKind::NotFound),
        "nothing is created before the head"
    );
    assert_eq!(
        bootstrap(&p)["paths"]["history"],
        "/home/u/deep/hist/2026-12-02.jsonl",
        "the intended placement"
    );
    let mut watched = WatchCreate {
        fs: h.fs,
        watch_dir: "/home/u/deep/hist".to_owned(),
        receipt_path: run.started().place.path.clone(),
        head_in_receipt_when_created: None,
    };
    run.write_head(&mut watched, &mut h.clock, &mut p.streams, &head, &supplied)
        .unwrap();
    h.fs = watched.fs;
    assert_eq!(
        watched.head_in_receipt_when_created,
        Some(true),
        "the directory is created only after the head is in the receipt"
    );
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
    assert_eq!(
        text(&h, "/home/u/deep/hist/2026-12-02.jsonl"),
        receipt_text(&h, &run)
    );
}

#[test]
fn a_stream_the_head_does_not_declare_creates_no_directory() {
    let mut h = host();
    let mut p = proc_in("/work");
    p.env.set_var("PARLEY_VOUS_HISTORY", "/home/u/new/hist");
    let mut run = start(
        &mut h,
        &mut p,
        history_common::How {
            declare: false,
            ..how("count")
        },
    );
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
    assert_eq!(
        h.fs.metadata("/home/u/new/hist").map_err(|e| e.kind()),
        Err(FsErrorKind::NotFound)
    );
    assert_eq!(
        run.started().history_unavailable().map(|u| u.cause),
        Some(NoStream::Undeclared)
    );
}

#[test]
fn the_stream_declares_appends_to_every_segment_of_its_directory() {
    let mut h = host();
    let mut p = proc();
    let run = start(&mut h, &mut p, how("count"));
    let declared: Vec<Value> = run
        .started()
        .history_bookkeeping()
        .into_iter()
        .map(|b| json!({"op": b.op, "scope": b.scope}))
        .collect();
    assert!(
        declared.contains(&json!({"op": "append", "scope": "/hist/"})),
        "a run crossing midnight appends to the next day's segment: {declared:?}"
    );
}

#[test]
fn a_projection_whose_directory_cannot_be_created_after_the_head_still_explains_its_seq() {
    // The opening `history.transform` line takes a `seq` before the head; when the directory then
    // cannot be created, the receipt has no line there, and must say why (spec §8).
    use parley_vous_core::port::Access;
    use parley_vous_core::write::{HistoryTransform, TransformFailed, TransformIdentity};
    let mut h = host();
    h.fs.create_dir_all("/ro", Access::Default).unwrap();
    h.fs.make_read_only("/ro").unwrap();
    let mut p = proc_in("/work");
    p.env.set_var("PARLEY_VOUS_HISTORY", "/ro/hist");
    let identity: Box<dyn HistoryTransform> =
        Box::new(|v: Value| -> Result<Option<Value>, TransformFailed> { Ok(Some(v)) });
    let run = history_common::start_with(&mut h, &mut p, how("count"), |run| {
        run.project_history(TransformIdentity::new("id", "fn id"), identity)
            .unwrap();
    });
    let lines = parsed(&receipt_text(&h, &run));
    let seqs: Vec<u64> = lines.iter().map(|l| l["seq"].as_u64().unwrap()).collect();
    let gaps: Vec<u64> = (1..*seqs.last().unwrap())
        .filter(|s| !seqs.contains(s))
        .collect();
    assert_eq!(gaps.len(), 1, "the opening line took one seq: {lines:?}");
    let explained = lines.iter().any(|l| {
        l["event"] == "receipt.step"
            && l["because"]
                .as_str()
                .unwrap_or("")
                .contains(&format!("seq {}", gaps[0]))
    });
    assert!(explained, "seq {} is not explained: {lines:?}", gaps[0]);
    assert_eq!(
        warning_lines(&receipt_text(&h, &run), "history.unavailable").len(),
        1
    );
}

#[test]
fn an_end_line_past_9999_is_kept_off_the_stream_with_a_warning_before_it() {
    let mut h = host();
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    h.clock.set_wall(UnixMillis::new(PAST_9999));
    assert_eq!(end(&mut h, &mut p, &mut run), 0, "the status is unchanged");
    let receipt = receipt_text(&h, &run);
    let lines = parsed(&receipt);
    assert_eq!(lines.last().unwrap()["event"], "end", "{receipt}");
    let said = warning_lines(&receipt, "history.unavailable");
    assert_eq!(said.len(), 1, "{receipt}");
    assert!(said[0]["problem"].as_str().unwrap().contains("9999-12-31"));
    let segment = text(&h, SEGMENT);
    assert!(!segment.contains("\"event\":\"end\""), "{segment}");
    assert!(!segment.contains("history.unavailable"), "{segment}");
}

#[test]
fn a_head_the_receipt_refuses_creates_no_directory() {
    // Declared before performed (§4.3): only a head the receipt took whole may create the
    // stream's directory.
    let mut h = host();
    let mut p = proc_in("/work");
    p.env.set_var("PARLEY_VOUS_HISTORY", "/home/u/refused/hist");
    let (mut run, head, supplied) = prepare(&mut h, &mut p, how("count"), |_| {});
    h.fs.make_read_only("/work").unwrap();
    let _ = run.write_head(&mut h.fs, &mut h.clock, &mut p.streams, &head, &supplied);
    let _ = run.end(&mut h.fs, &mut h.clock, &mut p.streams, 0);
    let path = run.started().place.path.clone();
    let took_head = h.fs.metadata(&path).is_ok() && text(&h, &path).contains("receipt.head");
    assert!(!took_head, "the receipt refused the head");
    assert_eq!(
        h.fs.metadata("/home/u/refused/hist").map_err(|e| e.kind()),
        Err(FsErrorKind::NotFound),
        "a refused head creates nothing"
    );
}
