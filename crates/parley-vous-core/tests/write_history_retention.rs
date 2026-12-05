//! Retention of the shared history stream by day (spec §5.1 for the stream, §8), through the
//! in-memory ports: the TypeScript writer's rows PE-22h and 22o, the carried case of a believed
//! clock reading after the year 9999 (flyingrobots/parley-vous#207), and the rules the core adds:
//! only under a declared `delete`, only dated segments, never one that may be live by the
//! filesystem's clock, never through a link.
//!
//! The oracle is spec §5.1 and §8 and the rows of `docs/topics/parley-emit/test-plan.md`: keep
//! `days` daily segments, the run's own day included, and delete the older ones whole; a dry run
//! deletes nothing and says so; an unusable window is the default, 14.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod history_common;

use history_common::{
    DAY_MS, HIST, HOUR_MS, Hooked, Host, NOW_MS, OTHER_LINE, Proc, TODAY, end, host, how, names,
    parsed, plant, proc, receipt_text, start, warnings,
};
use parley_vous_core::memory::{Fault, Op, Paths};
use parley_vous_core::port::{Access, Filesystem, FsErrorKind, UnixMillis};
use parley_vous_core::write::{
    HISTORY_DEFAULT_DAYS, HISTORY_MAX_DAYS, HistoryNotRetained, HistoryRetained, HistoryRetention,
    HistoryStop, NoStream, Run, history_days,
};
use serde_json::{Value, json};

fn retain(h: &mut Host, p: &mut Proc, run: &mut Run) -> HistoryRetained {
    run.retain_history(
        &mut h.fs,
        &mut h.clock,
        &mut p.streams,
        &mut parley_vous_core::memory::MemoryRandomness::from_seed(5),
    )
    .unwrap()
}

/// The `receipt.step` lines in the run's receipt that speak of history retention.
fn steps(h: &Host, run: &Run) -> Vec<Value> {
    parsed(&receipt_text(h, run))
        .into_iter()
        .filter(|l| {
            l["event"] == "receipt.step"
                && l["decision"]
                    .as_str()
                    .is_some_and(|d| d.starts_with("history retention"))
        })
        .collect()
}

/// Segments of today, yesterday, two and five days ago, and two files that are not segments,
/// every one last written five days ago.
fn planted(h: &mut Host) {
    for name in [
        "2026-12-01.jsonl",
        "2026-11-30.jsonl",
        "2026-11-27.jsonl",
        "notes.txt",
        "2026-11-31.jsonl",
    ] {
        plant(h, &format!("{HIST}/{name}"), b"{}\n", -5 * DAY_MS);
    }
}

// PE-22h

#[test]
fn stream_retention_keeps_the_configured_number_of_daily_segments_and_never_the_live_one() {
    let mut h = host();
    planted(&mut h);
    let mut p = proc();
    p.env.set_var("PARLEY_VOUS_HISTORY_DAYS", "2");
    let mut run = start(&mut h, &mut p, how("count"));
    let retained = retain(&mut h, &mut p, &mut run);
    let gone = ["2026-11-27.jsonl".to_owned(), "2026-11-30.jsonl".to_owned()];
    assert_eq!(
        retained.outcome,
        HistoryRetention::Deleted {
            days: 2,
            deleted: gone.to_vec(),
            spared: vec![],
            stopped: None,
            stranded: vec![],
        }
    );
    assert_eq!(
        names(&h, HIST),
        ["2026-11-31.jsonl", "2026-12-01.jsonl", TODAY, "notes.txt"]
    );
    let steps = steps(&h, &run);
    assert_eq!(steps.len(), 1);
    assert_eq!(
        steps[0]["decision"],
        "history retention: deleted 2 segment(s)"
    );
    assert_eq!(steps[0]["detail"]["segments"], json!(gone));
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
}

#[test]
fn a_dry_run_deletes_no_segment_and_says_what_it_would() {
    let mut h = host();
    planted(&mut h);
    let mut p = proc();
    p.env.set_var("PARLEY_VOUS_HISTORY_DAYS", "2");
    let mut run = start(
        &mut h,
        &mut p,
        history_common::How {
            dry_run: true,
            ..how("count")
        },
    );
    let before = names(&h, HIST);
    let retained = retain(&mut h, &mut p, &mut run);
    assert_eq!(
        retained.outcome,
        HistoryRetention::WouldDelete {
            days: 2,
            segments: vec!["2026-11-27.jsonl".to_owned(), "2026-11-30.jsonl".to_owned()],
            spared: vec![],
            stopped: None,
        }
    );
    assert_eq!(names(&h, HIST), before);
    let steps = steps(&h, &run);
    assert_eq!(steps.len(), 1);
    assert_eq!(
        steps[0]["decision"],
        "history retention: would delete 2 segment(s)"
    );
}

#[test]
fn retention_deletes_no_segment_the_run_did_not_declare() {
    let mut h = host();
    planted(&mut h);
    let mut p = proc();
    p.env.set_var("PARLEY_VOUS_HISTORY_DAYS", "2");
    let mut run = start(
        &mut h,
        &mut p,
        history_common::How {
            delete: false,
            ..how("count")
        },
    );
    let before = names(&h, HIST);
    let retained = retain(&mut h, &mut p, &mut run);
    assert_eq!(
        retained.outcome,
        HistoryRetention::NotPerformed(HistoryNotRetained::Undeclared)
    );
    assert_eq!(names(&h, HIST), before);
    assert_eq!(
        steps(&h, &run)[0]["decision"],
        "history retention: not performed"
    );
}

#[test]
fn a_stale_segment_modified_within_a_day_is_spared() {
    // A run that started on an older day may still be appending to its segment.
    let mut h = host();
    plant(
        &mut h,
        &format!("{HIST}/2026-11-20.jsonl"),
        b"{}\n",
        -HOUR_MS,
    );
    plant(
        &mut h,
        &format!("{HIST}/2026-11-19.jsonl"),
        b"{}\n",
        -25 * HOUR_MS,
    );
    let mut p = proc();
    p.env.set_var("PARLEY_VOUS_HISTORY_DAYS", "1");
    let mut run = start(&mut h, &mut p, how("count"));
    let retained = retain(&mut h, &mut p, &mut run);
    assert_eq!(
        retained.outcome,
        HistoryRetention::Deleted {
            days: 1,
            deleted: vec!["2026-11-19.jsonl".to_owned()],
            spared: vec!["2026-11-20.jsonl".to_owned()],
            stopped: None,
            stranded: vec![],
        }
    );
    assert_eq!(names(&h, HIST), ["2026-11-20.jsonl", TODAY]);
}

#[test]
fn a_believed_future_clock_does_not_expire_a_segment_still_being_written() {
    // The clock believes it is the year 9000; the filesystem's own times say the real segments
    // were written an hour ago.
    let mut h = host();
    plant(
        &mut h,
        &format!("{HIST}/2026-12-02.jsonl"),
        b"{}\n",
        -HOUR_MS,
    );
    plant(
        &mut h,
        &format!("{HIST}/2026-12-01.jsonl"),
        b"{}\n",
        -HOUR_MS,
    );
    h.clock.set_wall(UnixMillis::new(221_845_478_400_000));
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    let own = run.started().history_path().unwrap().to_owned();
    assert!(own.starts_with("/hist/9000-"), "{own}");
    let retained = retain(&mut h, &mut p, &mut run);
    assert!(
        matches!(&retained.outcome, HistoryRetention::Deleted { deleted, spared, .. } if deleted.is_empty() && spared.len() == 2),
        "{retained:?}"
    );
    assert!(names(&h, HIST).contains(&"2026-12-02.jsonl".to_owned()));
}

#[test]
fn a_link_at_a_stale_segments_name_is_neither_followed_nor_deleted() {
    let mut h = host();
    plant(&mut h, "/elsewhere/keep", b"kept\n", -5 * DAY_MS);
    h.fs.create_dir_all(HIST, Access::OwnerOnly).unwrap();
    // The link itself is old too, so only its being a link spares it.
    h.fs.set_time(history_common::at(-5 * DAY_MS));
    h.fs.symlink(&format!("{HIST}/2026-11-01.jsonl"), "/elsewhere/keep")
        .unwrap();
    h.fs.set_time(history_common::at(0));
    let mut p = proc();
    let mut run = start(&mut h, &mut p, how("count"));
    let retained = retain(&mut h, &mut p, &mut run);
    assert!(
        matches!(&retained.outcome, HistoryRetention::Deleted { deleted, spared, .. } if deleted.is_empty() && spared == &["2026-11-01.jsonl".to_owned()]),
        "{retained:?}"
    );
    assert_eq!(names(&h, HIST), ["2026-11-01.jsonl", TODAY]);
    assert_eq!(h.fs.read("/elsewhere/keep").unwrap(), b"kept\n");
}

// PE-22o

#[test]
fn an_unusable_parley_vous_history_days_falls_back_to_the_default() {
    for raw in [
        "0",
        "-3",
        "2.5",
        "many",
        "",
        "1e400",
        "9007199254740991",
        "+3",
        "1e2",
        "36501",
    ] {
        assert_eq!(history_days(Some(raw)), HISTORY_DEFAULT_DAYS, "{raw:?}");
    }
    assert_eq!(history_days(None), HISTORY_DEFAULT_DAYS);
    assert_eq!(history_days(Some(" 3 ")), 3);
    assert_eq!(history_days(Some("36500")), HISTORY_MAX_DAYS);
    assert_eq!(HISTORY_DEFAULT_DAYS, 14);
}

#[test]
fn a_run_with_an_unusable_window_completes_with_the_default_applied() {
    let mut h = host();
    plant(
        &mut h,
        &format!("{HIST}/2026-11-27.jsonl"),
        b"{}\n",
        -5 * DAY_MS,
    );
    plant(
        &mut h,
        &format!("{HIST}/2025-10-28.jsonl"),
        b"{}\n",
        -400 * DAY_MS,
    );
    let mut p = proc();
    p.env
        .set_var("PARLEY_VOUS_HISTORY_DAYS", "9007199254740991");
    let mut run = start(&mut h, &mut p, how("count"));
    let retained = retain(&mut h, &mut p, &mut run);
    assert!(
        matches!(&retained.outcome, HistoryRetention::Deleted { days: 14, deleted, .. } if deleted == &["2025-10-28.jsonl".to_owned()]),
        "{retained:?}"
    );
    assert_eq!(end(&mut h, &mut p, &mut run), 0);
    assert_eq!(names(&h, HIST), ["2026-11-27.jsonl", TODAY]);
}

// flyingrobots/parley-vous#207: a believed reading after 9999-12-31 names no segment (the owner
// has not chosen between ending the believed range there and six-digit years), so the run has no
// stream, says so, and deletes nothing, today's real segments included.

#[test]
fn a_reading_after_the_year_9999_names_no_segment_and_deletes_nothing() {
    // 10000-01-05, and 2^48 - 1 (in the year 10889), the last reading a run id holds.
    for reading in [253_402_300_800_000 + 4 * DAY_MS, (1 << 48) - 1] {
        let mut h = host();
        plant(
            &mut h,
            &format!("{HIST}/2000-01-01.jsonl"),
            b"{}\n",
            -30 * DAY_MS,
        );
        plant(&mut h, &format!("{HIST}/{TODAY}"), b"{}\n", -30 * DAY_MS);
        h.clock.set_wall(UnixMillis::new(reading));
        let mut p = proc();
        let mut run = start(&mut h, &mut p, how("count"));
        assert_eq!(
            run.started().history_unavailable().map(|u| u.cause),
            Some(NoStream::DayUnnamed),
            "{reading}"
        );
        let retained = retain(&mut h, &mut p, &mut run);
        assert_eq!(
            retained.outcome,
            HistoryRetention::NotPerformed(HistoryNotRetained::NoStream)
        );
        assert_eq!(end(&mut h, &mut p, &mut run), 0);
        assert_eq!(names(&h, HIST), ["2000-01-01.jsonl", TODAY], "{reading}");
        assert_eq!(warnings(&receipt_text(&h, &run), "history.unavailable"), 1);
        assert!(NOW_MS < reading);
    }
}

// Codex round 1: the file deleted is the file judged. Another, cooperating run acts between
// retention's judgment and its deletion.

/// A run whose retention meets another run through `hooked`, over [`planted`] segments kept two
/// days: `2026-11-27.jsonl` and `2026-11-30.jsonl` are outside the window.
fn retain_hooked(arm: impl FnOnce(&mut Hooked)) -> (Hooked, HistoryRetained) {
    let mut h = host();
    planted(&mut h);
    let mut p = proc();
    p.env.set_var("PARLEY_VOUS_HISTORY_DAYS", "2");
    let mut run = start(&mut h, &mut p, how("count"));
    let mut fs = Hooked::new(h.fs);
    arm(&mut fs);
    let retained = run
        .retain_history(
            &mut fs,
            &mut h.clock,
            &mut p.streams,
            &mut parley_vous_core::memory::MemoryRandomness::from_seed(5),
        )
        .unwrap();
    (fs, retained)
}

#[test]
fn a_segment_appended_to_after_it_was_judged_is_given_back_whole() {
    let (fs, retained) =
        retain_hooked(|fs| fs.append_before_move = Some("2026-11-27.jsonl".to_owned()));
    assert_eq!(
        retained.outcome,
        HistoryRetention::Deleted {
            days: 2,
            deleted: vec!["2026-11-30.jsonl".to_owned()],
            spared: vec!["2026-11-27.jsonl".to_owned()],
            stopped: None,
            stranded: vec![],
        }
    );
    let kept = fs.fs.read(&format!("{HIST}/2026-11-27.jsonl")).unwrap();
    assert_eq!(
        kept,
        [b"{}\n".as_slice(), OTHER_LINE].concat(),
        "the late line survives"
    );
    let mut left = fs.fs.list_dir(HIST).unwrap();
    left.sort();
    assert!(left.iter().all(|n| !n.starts_with(".history-")), "{left:?}");
}

#[test]
fn a_segment_made_again_after_the_old_one_was_moved_aside_is_kept() {
    let (fs, retained) =
        retain_hooked(|fs| fs.recreate_after_move = Some("2026-11-27.jsonl".to_owned()));
    assert!(
        matches!(&retained.outcome, HistoryRetention::Deleted { deleted, stranded, .. } if deleted.len() == 2 && stranded.is_empty()),
        "{retained:?}"
    );
    assert_eq!(
        fs.fs.read(&format!("{HIST}/2026-11-27.jsonl")).unwrap(),
        OTHER_LINE,
        "the new segment is untouched"
    );
}

#[test]
fn a_changed_segment_whose_name_was_taken_is_left_under_its_quarantine_name() {
    let (fs, retained) = retain_hooked(|fs| {
        fs.append_before_move = Some("2026-11-27.jsonl".to_owned());
        fs.recreate_after_move = Some("2026-11-27.jsonl".to_owned());
    });
    let HistoryRetention::Deleted {
        deleted, stranded, ..
    } = &retained.outcome
    else {
        panic!("{retained:?}");
    };
    assert_eq!(deleted, &["2026-11-30.jsonl".to_owned()]);
    assert_eq!(stranded.len(), 1);
    assert_eq!(stranded[0].segment, "2026-11-27.jsonl");
    let held = fs.fs.read(&format!("{HIST}/{}", stranded[0].held)).unwrap();
    assert_eq!(
        held,
        [b"{}\n".as_slice(), OTHER_LINE].concat(),
        "never deleted"
    );
    let step = retained.step.unwrap().unwrap();
    let detail: Value = serde_json::from_str(step.line.text()).unwrap();
    assert_eq!(
        detail["detail"]["stranded"][0]["segment"],
        "2026-11-27.jsonl"
    );
}

// Codex round 2: a host error looking at a segment moved aside stops the pass, and the segment
// goes back.

#[test]
fn a_host_error_after_the_move_gives_the_segment_back_and_stops_the_pass() {
    let mut h = host();
    planted(&mut h);
    let mut p = proc();
    p.env.set_var("PARLEY_VOUS_HISTORY_DAYS", "2");
    let mut run = start(&mut h, &mut p, how("count"));
    // The pass looks at its own segment, then at 2026-11-27.jsonl, then at it under its
    // quarantine name: that third look fails.
    h.fs.inject(
        Op::Metadata,
        Paths::Under(HIST),
        Fault::Refuse(FsErrorKind::Other, "i/o error".into()),
        2,
        Some(1),
    )
    .unwrap();
    let retained = retain(&mut h, &mut p, &mut run);
    assert_eq!(
        retained.outcome,
        HistoryRetention::Deleted {
            days: 2,
            deleted: vec![],
            spared: vec![],
            stopped: Some(HistoryStop {
                at: Some("2026-11-27.jsonl".to_owned()),
                kind: FsErrorKind::Other,
            }),
            stranded: vec![],
        }
    );
    let left = names(&h, HIST);
    assert!(
        left.contains(&"2026-11-27.jsonl".to_owned())
            && left.contains(&"2026-11-30.jsonl".to_owned()),
        "{left:?}"
    );
    let step = steps(&h, &run);
    assert_eq!(step[0]["detail"]["stopped"]["at"], "2026-11-27.jsonl");
}
