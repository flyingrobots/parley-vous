//! The reuse ruling (spec §2.3, §5.3, §5.4) and the opening of a record with it, through the
//! in-memory ports. Oracle: the spec and the TypeScript reader's rows RD-8b, RD-9a to RD-9g,
//! RD-32b, RD-126a to RD-126c, RD-122c (the half that is not a number), and #197
//! (`docs/topics/parley-read/test-plan.md`).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_common;

mod read_local_user;
use parley_vous_core::digest::sha256_hex;
use parley_vous_core::memory::{Fault, MemoryEnvironment, MemoryFilesystem, Op, Paths};
use parley_vous_core::port::{Filesystem, FsErrorKind};
use parley_vous_core::read::{
    Bundle, DefectCode, Load, LoadOptions, LocateOptions, Lookup, ReuseReason, SidecarState,
};
use read_common::{RECEIPTS, RUN, RUN2, end, lines, ok_end, put, rec, world};
use read_local_user::load_receipts;

fn world_with_home() -> (MemoryFilesystem, MemoryEnvironment) {
    let (fs, mut env) = world();
    env.set_home_dir(Some("/home/u"));
    (fs, env)
}

fn load_with(fs: &MemoryFilesystem, env: &MemoryEnvironment, opts: &LoadOptions) -> Load {
    load_receipts(fs, env, opts).unwrap()
}

fn load(fs: &MemoryFilesystem, env: &MemoryEnvironment) -> Load {
    load_with(fs, env, &LoadOptions::default())
}

fn bundle<'a>(l: &'a Load, run: &str) -> &'a Bundle {
    l.bundles.iter().find(|b| b.run == run).unwrap()
}

fn reasons(b: &Bundle) -> Vec<&'static str> {
    b.reuse.reasons.iter().map(|r| r.as_str()).collect()
}

const STORED: &[u8] = b"{\"event\":\"x\",\"t\":2,\"seq\":2,\"run\":\"01M81NYC9E28S33150VJB00001\",\"big\":\"payload\"}\n";

fn sidecar_event(seq: u32, source: u32, path: &str, stored: &[u8]) -> String {
    format!(
        "{{\"event\":\"sidecar\",\"t\":1,\"seq\":{seq},\"run\":\"{RUN}\",\"source\":{source},\"path\":\"{path}\",\"bytes\":{},\"sha256\":\"{}\",\"_schema\":{{\"id\":\"parley-vous.sidecar\",\"version\":\"1.0.0\"}}}}",
        stored.len(),
        sha256_hex(stored)
    )
}

/// A complete run, terminated with status 0, whose second record is in a sidecar at `r/2.json`.
fn complete(path: &str, stored: &[u8]) -> (MemoryFilesystem, MemoryEnvironment) {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[
            rec(RUN, 1, 1, ""),
            sidecar_event(3, 2, path, stored),
            ok_end(RUN, 4),
        ]),
    );
    if !path.contains("..") && !path.starts_with('/') {
        put(&mut fs, &format!("{RECEIPTS}/{path}"), stored);
    }
    (fs, env)
}

fn head(run: &str, extra: &str) -> String {
    format!(
        "{{\"event\":\"receipt.head\",\"t\":1,\"seq\":0,\"run\":\"{run}\"{extra},\"_schema\":{{\"id\":\"parley-vous.receipt.head\",\"version\":\"1.0.0\"}}}}"
    )
}

// ---- RD-9g, RD-9a to RD-9f, RD-8b ----------------------------------------------------------------

#[test]
fn rd_9g_an_intact_complete_successful_unredacted_bundle_is_not_ruled_out() {
    let (fs, env) = complete("r/2.json", STORED);
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert_eq!(b.sidecars[0].state, SidecarState::Intact);
    assert_eq!(
        (b.terminated, b.status, b.redacted, b.reuse.unavailable),
        (true, Some(0), false, false)
    );
    assert_eq!(b.reuse.reasons, vec![]);
}

#[test]
fn rd_9a_a_sidecar_with_a_wrong_digest_marks_its_bundle_unavailable_for_reuse() {
    let (mut fs, env) = complete("r/2.json", STORED);
    fs.remove_file(&format!("{RECEIPTS}/r/2.json")).unwrap();
    put(
        &mut fs,
        &format!("{RECEIPTS}/r/2.json"),
        b"{\"edited\":true}\n",
    );
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert!(b.reuse.unavailable);
    assert_eq!(reasons(b), vec!["sidecar.digest_mismatch"]);
}

#[test]
fn rd_9b_a_missing_sidecar_marks_its_bundle_unavailable_for_reuse() {
    let (mut fs, env) = complete("r/2.json", STORED);
    fs.remove_file(&format!("{RECEIPTS}/r/2.json")).unwrap();
    let l = load(&fs, &env);
    assert_eq!(reasons(bundle(&l, RUN)), vec!["sidecar.missing"]);
    assert!(bundle(&l, RUN).reuse.unavailable);
}

#[test]
fn rd_9c_a_sidecar_path_that_would_leave_the_bundle_is_never_read_and_rules_reuse_out() {
    let (mut fs, env) = complete("../escape.json", STORED);
    put(&mut fs, "/work/.parley-vous/escape.json", STORED);
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert_eq!(b.sidecars[0].state, SidecarState::EscapesBundle);
    assert!(b.records.iter().all(|r| !r.from_sidecar));
    assert_eq!(reasons(b), vec!["sidecar.escapes_bundle"]);
}

#[test]
fn rd_9d_a_receipt_with_no_end_is_unavailable_for_reuse() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, "")]),
    );
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert_eq!(
        (b.terminated, b.status, b.reuse.unavailable),
        (false, None, true)
    );
    assert_eq!(reasons(b), vec!["receipt.no_end"]);
}

#[test]
fn rd_9e_a_redacted_receipt_is_unavailable_for_reuse_by_each_of_the_three_ways() {
    let redacted_end = ok_end(RUN, 2).replace("\"redacted\":false", "\"redacted\":true");
    let redaction = format!(
        "{{\"event\":\"redaction\",\"t\":1,\"seq\":2,\"run\":\"{RUN}\",\"in\":1,\"at\":\"/a\",\"_schema\":{{\"id\":\"parley-vous.redaction\",\"version\":\"1.0.0\"}}}}"
    );
    for (name, file) in [
        ("end.redacted", vec![rec(RUN, 1, 1, ""), redacted_end]),
        (
            "head.redacted",
            vec![head(RUN, ",\"redacted\":[\"/a\"]"), ok_end(RUN, 2)],
        ),
        (
            "a redaction event",
            vec![rec(RUN, 1, 1, ""), redaction, ok_end(RUN, 3)],
        ),
    ] {
        let (mut fs, env) = world_with_home();
        put(&mut fs, &format!("{RECEIPTS}/{RUN}.jsonl"), &lines(&file));
        let l = load(&fs, &env);
        let b = bundle(&l, RUN);
        assert!(b.redacted, "{name}");
        assert_eq!(reasons(b), vec!["receipt.redacted"], "{name}");
    }
}

#[test]
fn rd_9f_a_status_that_is_not_exactly_zero_is_unavailable_for_reuse() {
    for status in ["2", "1", "255", "\"0\"", "null"] {
        let (mut fs, env) = world_with_home();
        put(
            &mut fs,
            &format!("{RECEIPTS}/{RUN}.jsonl"),
            &lines(&[rec(RUN, 1, 1, ""), end(RUN, "1", "2", status)]),
        );
        let l = load(&fs, &env);
        let b = bundle(&l, RUN);
        // A status that is not a number also fails the end's schema: a second, true reason.
        let want: &[&str] = if status.starts_with(char::is_numeric) {
            &["end.status_nonzero"]
        } else {
            &["end.status_nonzero", "record.invalid"]
        };
        assert_eq!(reasons(b), want, "{status}");
        assert!(b.terminated, "{status}");
    }
    // The exact value decides: every spelling of zero is success; a status beyond the safe
    // range is a status other than zero, and `status` cannot state it.
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[end(RUN, "1", "2", "0")]),
    );
    let l = load(&fs, &env);
    assert!(!bundle(&l, RUN).reuse.unavailable);
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[end(RUN, "1", "2", "18446744073709551615")]),
    );
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    // Beyond 2^53-1 the end is also invalid against its schema (spec §1.5), a second reason.
    assert_eq!(
        (b.status, reasons(b)),
        (None, vec!["end.status_nonzero", "record.invalid"])
    );
}

#[test]
fn rd_8b_with_sidecar_resolution_off_a_sidecar_is_unchecked_and_reuse_is_ruled_out() {
    let (fs, env) = complete("r/2.json", STORED);
    let opts = LoadOptions {
        sidecars: false,
        ..LoadOptions::default()
    };
    let l = load_with(&fs, &env, &opts);
    let b = bundle(&l, RUN);
    assert_eq!(b.sidecars[0].state, SidecarState::Unchecked);
    assert!(b.records.iter().all(|r| !r.from_sidecar));
    assert!(
        !b.defects.iter().any(|d| matches!(
            d.code,
            DefectCode::SidecarMissing | DefectCode::SidecarDigestMismatch
        )),
        "{:?}",
        b.defects
    );
    assert_eq!(reasons(b), vec!["sidecar.unchecked"]);
    assert!(b.reuse.unavailable);
}

#[test]
fn every_reason_is_named_once_and_in_the_order_found() {
    // Two bad sidecars of one state are one reason; no end, redacted head: all four, once each.
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[
            head(RUN, ",\"redacted\":[\"/a\"]"),
            sidecar_event(3, 1, "r/1.json", STORED),
            sidecar_event(4, 2, "r/2.json", STORED),
        ]),
    );
    let l = load(&fs, &env);
    assert_eq!(
        reasons(bundle(&l, RUN)),
        vec!["sidecar.missing", "receipt.no_end", "receipt.redacted"]
    );
}

// ---- RD-32b, #197: the opened record's ruling ----------------------------------------------------

#[test]
fn rd_32b_a_record_whose_bundle_is_unavailable_for_reuse_still_opens_and_says_so() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, "")]),
    );
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN2}.jsonl"),
        &lines(&[rec(RUN2, 1, 1, ""), end(RUN2, "1", "2", "2")]),
    );
    let l = load(&fs, &env);
    for (run, seq, why) in [
        (RUN, 1, "receipt.no_end"),
        (RUN2, 1, "end.status_nonzero"),
        (RUN2, 2, "end.status_nonzero"),
    ] {
        let Lookup::Opened { record, ruling } = l.lookup(run, seq) else {
            panic!("{run} {seq}")
        };
        assert_eq!((record.run.as_str(), record.seq), (run, seq));
        assert!(ruling.reuse.unavailable, "{run}");
        assert_eq!(
            ruling
                .reuse
                .reasons
                .iter()
                .map(|r| r.as_str())
                .collect::<Vec<_>>(),
            vec![why]
        );
        assert_eq!(ruling.terminated, run == RUN2);
    }
}

#[test]
fn an_open_record_of_a_whole_run_says_reuse_is_not_ruled_out() {
    let (fs, env) = complete("r/2.json", STORED);
    let l = load(&fs, &env);
    let Lookup::Opened { record, ruling } = l.lookup(RUN, 2) else {
        panic!()
    };
    assert!(record.from_sidecar);
    assert_eq!(
        (
            ruling.terminated,
            ruling.status,
            ruling.redacted,
            ruling.reuse.unavailable
        ),
        (true, Some(0), false, false)
    );
}

#[test]
fn a_run_or_seq_that_is_not_there_is_not_found_and_a_held_back_line_says_why() {
    let (mut fs, env) = world_with_home();
    let held = format!(
        "{{\"event\":\"x\",\"t\":1,\"seq\":9,\"run\":\"{RUN}\",\"x\":{}{}}}",
        "[".repeat(127),
        "]".repeat(127)
    );
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), held]),
    );
    let l = load(&fs, &env);
    assert_eq!(l.lookup(RUN2, 1), Lookup::RunNotFound);
    assert_eq!(l.lookup(RUN, 7), Lookup::SeqNotFound { held_back: None });
    let Lookup::SeqNotFound { held_back: Some(d) } = l.lookup(RUN, 9) else {
        panic!()
    };
    assert_eq!(d.code, DefectCode::BeyondReaderLimit);
}

#[test]
fn rd_122c_the_record_a_broken_sidecar_holds_answers_sidecar_unavailable_with_the_ruling() {
    let (mut fs, env) = complete("r/2.json", STORED);
    fs.remove_file(&format!("{RECEIPTS}/r/2.json")).unwrap();
    let l = load(&fs, &env);
    let Lookup::SidecarUnavailable { sidecar, ruling } = l.lookup(RUN, 2) else {
        panic!("{:?}", l.lookup(RUN, 2))
    };
    assert_eq!(sidecar.state, SidecarState::Missing);
    assert_eq!(
        ruling.reuse.reasons,
        vec![ReuseReason::Sidecar(SidecarState::Missing)]
    );
    // The sidecar event is a record in its own right and opens.
    assert!(matches!(l.lookup(RUN, 3), Lookup::Opened { .. }));
}

// ---- RD-126a to RD-126c, #197: a line held back rules the run out ------------------------------

fn deep(prefix: &str, levels: usize) -> String {
    format!(
        "{{{prefix}\"x\":{}{}}}",
        "[".repeat(levels - 1),
        "]".repeat(levels - 1)
    )
}

#[test]
fn rd_126a_a_held_back_run_is_unavailable_for_reuse_and_a_whole_one_is_open() {
    let (mut fs, env) = world_with_home();
    let held = deep(
        &format!("\"event\":\"x\",\"t\":1,\"seq\":9,\"run\":\"{RUN}\","),
        128,
    );
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), ok_end(RUN, 2), held]),
    );
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN2}.jsonl"),
        &lines(&[rec(RUN2, 1, 1, ""), ok_end(RUN2, 2)]),
    );
    let l = load(&fs, &env);
    let held = bundle(&l, RUN);
    assert_eq!(reasons(held), vec!["line.beyond_reader_limit"]);
    assert!(held.reuse.unavailable && held.records.iter().all(|r| r.run_held_back));
    let whole = bundle(&l, RUN2);
    assert!(!whole.reuse.unavailable && whole.records.iter().all(|r| !r.run_held_back));
}

#[test]
fn rd_126c_in_a_history_segment_each_deep_line_rules_out_the_run_its_text_names() {
    let (mut fs, env) = world_with_home();
    let third = "01M81NYC9E28S33150VJB00003";
    let line = |run: &str, seq: u32, levels: usize| {
        deep(
            &format!("\"event\":\"x\",\"t\":1,\"seq\":{seq},\"run\":\"{run}\","),
            levels,
        )
    };
    put(
        &mut fs,
        "/work/h/seg.jsonl",
        &lines(&[
            rec(RUN, 1, 1, ""),
            ok_end(RUN, 2),
            rec(RUN2, 1, 1, ""),
            ok_end(RUN2, 2),
            line(RUN, 3, 128),
            line(RUN2, 3, 200),
            line(third, 1, 128),
        ]),
    );
    let opts = LoadOptions {
        locate: LocateOptions {
            history: vec![String::from("h/seg.jsonl")],
            ..LocateOptions::default()
        },
        ..LoadOptions::default()
    };
    let l = load_with(&fs, &env, &opts);
    for run in [RUN, RUN2] {
        let b = bundle(&l, run);
        assert!(b.reuse.unavailable, "{run}");
        assert!(reasons(b).contains(&"line.beyond_reader_limit"), "{run}");
        assert!(b.records.iter().all(|r| r.run_held_back), "{run}");
    }
    // The third run has no other line there, so it has no bundle; the load still never claims
    // it reusable, and says which line it held back.
    assert!(l.bundles.iter().all(|b| b.run != third));
    let reuse = l.reuse_of(third).expect("the line names the run");
    assert!(reuse.unavailable);
    assert_eq!(
        reuse.reasons,
        vec![ReuseReason::Defect(DefectCode::BeyondReaderLimit)]
    );
    let Lookup::SeqNotFound { held_back: Some(d) } = l.lookup(third, 1) else {
        panic!("{:?}", l.lookup(third, 1))
    };
    assert_eq!(d.code, DefectCode::BeyondReaderLimit);
    assert_eq!(l.reuse_of("01M81NYC9E28S33150VJB00009"), None);
    assert_eq!(l.reuse_of(RUN2).as_ref(), Some(&bundle(&l, RUN2).reuse));
}

#[test]
fn flyingrobots_parley_vous_197_a_line_that_names_no_run_rules_out_every_run_of_its_file() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[
            rec(RUN, 1, 1, ""),
            ok_end(RUN, 2),
            rec(RUN2, 1, 1, ""),
            ok_end(RUN2, 2),
            deep("\"event\":\"x\",", 128),
        ]),
    );
    let l = load(&fs, &env);
    for run in [RUN, RUN2] {
        let b = bundle(&l, run);
        assert!(b.reuse.unavailable, "{run}");
        assert_eq!(reasons(b), vec!["line.beyond_reader_limit"], "{run}");
    }
}

#[test]
fn a_receipt_that_could_not_be_read_rules_the_run_out_though_a_copy_is_whole() {
    let (mut fs, env) = world_with_home();
    let whole = lines(&[rec(RUN, 1, 1, ""), ok_end(RUN, 2)]);
    put(&mut fs, &format!("{RECEIPTS}/{RUN}.jsonl"), &whole);
    put(&mut fs, "/work/h/seg.jsonl", &whole);
    fs.inject(
        Op::ReadAt,
        Paths::Exactly(&format!("{RECEIPTS}/{RUN}.jsonl")),
        Fault::Refuse(FsErrorKind::Other, "denied".to_owned()),
        0,
        None,
    )
    .unwrap();
    let opts = LoadOptions {
        locate: LocateOptions {
            history: vec![String::from("h/seg.jsonl")],
            ..LocateOptions::default()
        },
        ..LoadOptions::default()
    };
    let l = load_with(&fs, &env, &opts);
    let b = bundle(&l, RUN);
    assert_eq!(reasons(b), vec!["receipt.unreadable"]);
    assert!(b.reuse.unavailable);
}

// ---- Codex round 1: reuse clears only on positive, unambiguous evidence --------------------------

/// A complete run (a record and a good end) with `extra` lines after, in one receipt.
fn with_lines(extra: &[String]) -> (MemoryFilesystem, MemoryEnvironment) {
    let (mut fs, env) = world_with_home();
    let mut all = vec![rec(RUN, 1, 1, ""), ok_end(RUN, 2)];
    all.extend_from_slice(extra);
    put(&mut fs, &format!("{RECEIPTS}/{RUN}.jsonl"), &lines(&all));
    (fs, env)
}

#[test]
fn a_line_missing_from_the_run_s_sequence_blocks_reuse_whatever_the_end_says() {
    for (name, extra, want) in [
        (
            "quarantined",
            "this is not json".to_owned(),
            "line.quarantined",
        ),
        (
            "no envelope",
            format!("{{\"event\":\"x\",\"run\":\"{RUN}\"}}"),
            "line.no_envelope",
        ),
    ] {
        let (fs, env) = with_lines(&[extra]);
        let l = load(&fs, &env);
        let b = bundle(&l, RUN);
        assert!(!b.foldable(), "{name}");
        assert_eq!(reasons(b), vec![want], "{name}");
        assert!(b.reuse.unavailable, "{name}");
    }
    // An unterminated fragment is a missing line too.
    let (mut fs, env) = world_with_home();
    let mut bytes = lines(&[rec(RUN, 1, 1, ""), ok_end(RUN, 2)]);
    bytes.extend_from_slice(b"{\"event\":\"x\"");
    put(&mut fs, &format!("{RECEIPTS}/{RUN}.jsonl"), &bytes);
    let l = load(&fs, &env);
    assert_eq!(reasons(bundle(&l, RUN)), vec!["line.unterminated"]);
}

#[test]
fn only_a_redacted_that_is_exactly_false_clears_reuse() {
    let good = ok_end(RUN, 2);
    for (spelling, want) in [
        ("\"redacted\":false", None),
        ("\"redacted\":true", Some("receipt.redacted")),
        ("\"redacted\":null", Some("end.redaction_unstated")),
        ("\"redacted\":\"false\"", Some("end.redaction_unstated")),
        ("\"redacted\":0", Some("end.redaction_unstated")),
        ("\"redacted\":[]", Some("end.redaction_unstated")),
    ] {
        let end = good.replace("\"redacted\":false", spelling);
        let (mut fs, env) = world_with_home();
        put(
            &mut fs,
            &format!("{RECEIPTS}/{RUN}.jsonl"),
            &lines(&[rec(RUN, 1, 1, ""), end]),
        );
        let l = load(&fs, &env);
        let b = bundle(&l, RUN);
        let got: Vec<&str> = reasons(b)
            .into_iter()
            .filter(|r| r.starts_with("end.redaction") || *r == "receipt.redacted")
            .collect();
        assert_eq!(got, want.into_iter().collect::<Vec<_>>(), "{spelling}");
    }
    // No `redacted` at all.
    let end = good.replace(",\"redacted\":false", "");
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), end]),
    );
    let l = load(&fs, &env);
    assert!(reasons(bundle(&l, RUN)).contains(&"end.redaction_unstated"));
}

#[test]
fn conflicting_termination_evidence_blocks_reuse() {
    // Two ends at different seqs.
    let (fs, env) = with_lines(&[ok_end(RUN, 3)]);
    let l = load(&fs, &env);
    assert!(reasons(bundle(&l, RUN)).contains(&"end.multiple"));
    // Two copies of the end at one seq that disagree, in the receipt and a history segment.
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), ok_end(RUN, 2)]),
    );
    put(
        &mut fs,
        "/work/h/seg.jsonl",
        &lines(&[end(RUN, "9", "2", "0")]),
    );
    let opts = LoadOptions {
        locate: LocateOptions {
            history: vec![String::from("h/seg.jsonl")],
            ..LocateOptions::default()
        },
        ..LoadOptions::default()
    };
    let l = load_with(&fs, &env, &opts);
    let b = bundle(&l, RUN);
    assert!(
        b.defects
            .iter()
            .any(|d| d.code == DefectCode::CopiesDisagree)
    );
    assert!(reasons(b).contains(&"copies.disagree"), "{:?}", reasons(b));
    // Copies that disagree on any record the reuse needs block it, not only on the end.
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), ok_end(RUN, 2)]),
    );
    put(&mut fs, "/work/h/seg.jsonl", &lines(&[rec(RUN, 1, 7, "")]));
    let l = load_with(&fs, &env, &opts);
    assert!(reasons(bundle(&l, RUN)).contains(&"copies.disagree"));
}

#[test]
fn an_end_the_schema_refuses_blocks_reuse() {
    // The end is a record of its own pair: one that does not hold it is not positive evidence.
    let bad = ok_end(RUN, 2).replace("\"receipt\":\"/p\",", "");
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), bad]),
    );
    let l = load(&fs, &env);
    assert_eq!(reasons(bundle(&l, RUN)), vec!["record.invalid"]);
}

#[test]
fn a_run_known_only_by_a_held_back_line_never_answers_run_not_found() {
    let (mut fs, env) = world_with_home();
    let third = "01M81NYC9E28S33150VJB00003";
    put(
        &mut fs,
        "/work/h/seg.jsonl",
        &lines(&[deep(
            &format!("\"event\":\"x\",\"t\":1,\"seq\":4,\"run\":\"{third}\","),
            128,
        )]),
    );
    let opts = LoadOptions {
        locate: LocateOptions {
            history: vec![String::from("h/seg.jsonl")],
            ..LocateOptions::default()
        },
        ..LoadOptions::default()
    };
    let l = load_with(&fs, &env, &opts);
    assert!(matches!(
        l.lookup(third, 4),
        Lookup::SeqNotFound { held_back: Some(_) }
    ));
    assert_eq!(l.lookup(third, 5), Lookup::SeqNotFound { held_back: None });
    assert_eq!(l.lookup(RUN2, 1), Lookup::RunNotFound);
}

#[test]
fn an_end_that_was_not_verified_against_its_schema_blocks_reuse() {
    let good = ok_end(RUN, 2);
    let no_ref = good.replace(
        ",\"_schema\":{\"id\":\"parley-vous.end\",\"version\":\"1.0.0\"}",
        "",
    );
    let unknown = good.replace("\"version\":\"1.0.0\"", "\"version\":\"9.9.9\"");
    assert_ne!(good, no_ref);
    assert_ne!(good, unknown);
    for (name, end, expect_terminated, expect_reason) in [
        ("no schema reference", no_ref, false, "receipt.no_end"),
        ("unknown version", unknown, true, "end.unverified"),
    ] {
        let (mut fs, env) = world_with_home();
        put(
            &mut fs,
            &format!("{RECEIPTS}/{RUN}.jsonl"),
            &lines(&[rec(RUN, 1, 1, ""), end]),
        );
        let l = load(&fs, &env);
        let b = bundle(&l, RUN);
        assert_eq!(b.terminated, expect_terminated, "{name}");
        assert!(
            reasons(b).contains(&expect_reason),
            "{name}: {:?}",
            reasons(b)
        );
        assert!(b.reuse.unavailable, "{name}");
    }
    // With validation off nothing was verified, so nothing is cleared.
    let (fs, env) = with_lines(&[]);
    let opts = LoadOptions {
        validate: false,
        ..LoadOptions::default()
    };
    let l = load_with(&fs, &env, &opts);
    assert_eq!(reasons(bundle(&l, RUN)), vec!["end.unverified"]);
}

#[test]
fn the_end_must_be_the_last_record_of_the_run() {
    let (fs, env) = with_lines(&[rec(RUN, 3, 1, "")]);
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert_eq!(reasons(b), vec!["end.not_last"]);
    // Beside a second end: both reasons, once each.
    let (fs, env) = with_lines(&[ok_end(RUN, 3)]);
    let l = load(&fs, &env);
    let got = reasons(bundle(&l, RUN));
    assert!(
        got.contains(&"end.multiple") && got.contains(&"end.not_last"),
        "{got:?}"
    );
    // The end at the highest seq, with anything before it, is last.
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), rec(RUN, 2, 1, ""), ok_end(RUN, 3)]),
    );
    let l = load(&fs, &env);
    assert!(!bundle(&l, RUN).reuse.unavailable);
}

// ---- a sidecar reference that only a projection holds, and a projection's own transform line -----

const SHA_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// A run whose receipt is whole and successful, and a history segment projecting it with
/// `projected` lines after a transform line at `transform_seq`.
fn with_projection(
    transform_seq: u32,
    projected: Vec<String>,
) -> (MemoryFilesystem, MemoryEnvironment, LoadOptions) {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), ok_end(RUN, 5)]),
    );
    let mut seg = vec![read_common::transform(RUN, transform_seq, "narrow", SHA_A)];
    seg.extend(projected);
    put(&mut fs, "/work/h/seg.jsonl", &lines(&seg));
    let opts = LoadOptions {
        locate: LocateOptions {
            history: vec![String::from("h/seg.jsonl")],
            ..LocateOptions::default()
        },
        ..LoadOptions::default()
    };
    (fs, env, opts)
}

#[test]
fn a_sidecar_reference_that_only_a_projection_holds_has_no_integrity_result_and_blocks_reuse() {
    // The projection carries a `sidecar` event at a seq the whole receipt does not have; the
    // loader checks the sidecars of the whole copies, so nothing says that file is intact.
    let (fs, env, opts) = with_projection(8, vec![sidecar_event(3, 2, "r/2.json", STORED)]);
    let l = load_with(&fs, &env, &opts);
    let b = bundle(&l, RUN);
    let projected = b
        .records
        .iter()
        .find(|r| r.seq == 3)
        .expect("seq 3 is a record");
    assert_eq!(
        (projected.event.as_deref(), projected.projected),
        (Some("sidecar"), true),
        "the projected sidecar event is a record, from the projection alone"
    );
    assert!(b.sidecars.is_empty(), "and no sidecar was resolved for it");
    assert!(b.reuse.unavailable);
    assert!(
        reasons(b).contains(&"sidecar.unchecked"),
        "{:?}",
        reasons(b)
    );
}

#[test]
fn a_projections_own_transform_line_is_not_a_record_after_the_end() {
    // The transform line names the projection, not the run's sequence: a whole, successful
    // receipt with a history projection beside it is still reusable.
    let (fs, env, opts) = with_projection(9, vec![]);
    let l = load_with(&fs, &env, &opts);
    let b = bundle(&l, RUN);
    assert_eq!(reasons(b), Vec::<&str>::new());
    assert!(!b.reuse.unavailable);
}

#[test]
fn only_the_projection_opener_the_loader_recognises_is_exempt_from_end_ordering() {
    // A `history.transform` in a receipt, after a successful end, is a record after the end.
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[
            rec(RUN, 1, 1, ""),
            ok_end(RUN, 5),
            read_common::transform(RUN, 9, "narrow", SHA_A),
        ]),
    );
    let l = load(&fs, &env);
    assert_eq!(reasons(bundle(&l, RUN)), vec!["end.not_last"]);
    // In a history file only the first transform is the opener; a second one is a record after
    // the end like any other.
    let (fs, env, opts) = with_projection(8, vec![read_common::transform(RUN, 12, "again", SHA_A)]);
    let l = load_with(&fs, &env, &opts);
    assert_eq!(reasons(bundle(&l, RUN)), vec!["end.not_last"]);
}

#[test]
fn an_identical_line_in_another_history_file_is_not_an_opener_of_its_own_file() {
    // File A opens with its transform at seq 8. File B, a different projection, opens with its
    // own transform at seq 3 and then carries a byte-identical copy of A's opener at seq 8: that
    // copy is an ordinary record of B, so the record at seq 8 is not only openers.
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), ok_end(RUN, 5)]),
    );
    let a = read_common::transform(RUN, 8, "narrow", SHA_A);
    put(&mut fs, "/work/h/a.jsonl", &lines(std::slice::from_ref(&a)));
    put(
        &mut fs,
        "/work/h/b.jsonl",
        &lines(&[read_common::transform(RUN, 3, "other", SHA_A), a]),
    );
    let opts = LoadOptions {
        locate: LocateOptions {
            history: vec![String::from("h/a.jsonl"), String::from("h/b.jsonl")],
            ..LocateOptions::default()
        },
        ..LoadOptions::default()
    };
    let l = load_with(&fs, &env, &opts);
    let b = bundle(&l, RUN);
    let at8 = b.records.iter().find(|r| r.seq == 8).unwrap();
    assert!(!at8.opener_only, "one ordinary copy anywhere");
    let at3 = b.records.iter().find(|r| r.seq == 3).unwrap();
    assert!(at3.opener_only, "B's own opener");
    assert_eq!(reasons(b), vec!["end.not_last"]);
}

#[test]
fn a_second_identical_transform_line_in_the_same_file_is_not_the_opener() {
    // The file's mark is the first transform line, at its line number. A byte-identical second
    // line in the same file, with the same seq, is an ordinary copy of the record, so the record
    // is not only openers and it is a record after the end.
    let (fs, env, opts) = with_projection(8, vec![read_common::transform(RUN, 8, "narrow", SHA_A)]);
    let l = load_with(&fs, &env, &opts);
    let b = bundle(&l, RUN);
    let at8 = b.records.iter().find(|r| r.seq == 8).unwrap();
    assert_eq!(at8.copies, 2);
    assert!(!at8.opener_only);
    assert_eq!(reasons(b), vec!["end.not_last"]);
}

// ---- #295: reuse clears only on protocol evidence --------------------------------------------

#[test]
fn a_tool_owned_end_is_not_a_termination() {
    // A tool's own event named `end` (its pair is `t.end`) is an ordinary record: it neither
    // terminates the run nor states its status or redaction.
    let tool_end = "{\"event\":\"end\",\"t\":1,\"seq\":2,\"run\":\"01M81NYC9E28S33150VJB00001\",\"status\":0,\"redacted\":false,\"_schema\":{\"id\":\"t.end\",\"version\":\"1.0.0\"}}";
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), tool_end.to_owned()]),
    );
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert!(!b.terminated);
    assert_eq!(reasons(b), vec!["receipt.no_end"]);
}

#[test]
fn an_end_under_another_protocol_pair_is_not_a_termination() {
    let wrong = ok_end(RUN, 2).replace("\"id\":\"parley-vous.end\"", "\"id\":\"parley-vous.page\"");
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), wrong]),
    );
    let l = load(&fs, &env);
    assert!(!bundle(&l, RUN).terminated);
}
