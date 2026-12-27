//! Lines and quarantine through the filesystem port (spec §1.4, §1.5, §5.4). Oracle: the spec
//! text, the line vectors, and the TypeScript reader's rows RD-2e, RD-4a to RD-4d, RD-5a, RD-5b,
//! RD-6a, RD-11a, RD-127b, RD-127c and RD-128 (`docs/topics/parley-read/test-plan.md`), with the
//! differences recorded in `docs/topics/parley-read/core-lines.md` where the core is not the same.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_common;

mod read_local_user;
use parley_vous_core::memory::{Fault, Op, Paths};
use parley_vous_core::port::FsErrorKind;
use parley_vous_core::read::{
    Defect, DefectCode, FileRead, LineOutcome, PairStatus, READER_DEPTH_LIMIT, ReadError,
    ReadOptions, Record, Source, scan_line,
};
use read_common::{RUN, RUN2, end, ok_end, put, result, world};
use read_local_user::read_receipt_file;

const FILE: &str = "/work/f.jsonl";

fn scan(text: &str) -> LineOutcome {
    scan_line(FILE, 7, text.as_bytes())
}

fn defect(text: &str) -> Defect {
    match scan(text) {
        LineOutcome::Defect(d) => d,
        LineOutcome::Record(r) => panic!("a record, not a defect: {r:?}"),
    }
}

fn record(text: &str) -> Record {
    match scan(text) {
        LineOutcome::Record(r) => *r,
        LineOutcome::Defect(d) => panic!("a defect, not a record: {d:?}"),
    }
}

fn read(contents: &str) -> FileRead {
    let (mut fs, env) = world();
    put(&mut fs, FILE, contents.as_bytes());
    read_receipt_file(&fs, &env, FILE, &ReadOptions::default()).unwrap()
}

fn codes(file: &FileRead) -> Vec<(DefectCode, usize)> {
    file.defects.iter().map(|d| (d.code, d.line)).collect()
}

// ---- RD-4: what is not a record -------------------------------------------------------------

#[test]
fn rd_4a_a_stray_line_is_quarantined_with_its_bytes_and_is_in_no_record() {
    let file = read(&format!(
        "{}\nnot json\n{}\n",
        ok_end(RUN, 1),
        ok_end(RUN, 2)
    ));
    assert_eq!(
        file.records.iter().map(|r| r.seq).collect::<Vec<_>>(),
        vec![1, 2]
    );
    assert_eq!(codes(&file), vec![(DefectCode::Quarantined, 2)]);
    let d = &file.defects[0];
    assert_eq!(
        (d.raw.as_ref(), d.section, d.file.as_str()),
        (&b"not json"[..], "§1.4", FILE)
    );
    assert_eq!(file.lines, 3);
}

#[test]
fn rd_4b_a_json_array_or_scalar_on_a_line_is_quarantined() {
    for text in ["[1,2]", "3", "\"s\"", "null", "true"] {
        let d = defect(text);
        assert_eq!(
            (d.code, d.section, d.line),
            (DefectCode::Quarantined, "§1.4", 7),
            "{text}"
        );
        assert_eq!(d.raw.as_ref(), text.as_bytes());
    }
}

#[test]
fn rd_4c_a_blank_line_is_quarantined_as_blank() {
    for text in ["", "   ", "\t", "\r"] {
        assert_eq!(defect(text).code, DefectCode::Blank, "{text:?}");
    }
    // Only JSON whitespace is blank here; a no-break space is text that is not JSON.
    assert_eq!(defect("\u{a0}").code, DefectCode::Quarantined);
    assert_eq!(defect("\u{c}").code, DefectCode::Quarantined);
}

#[test]
fn rd_4d_an_object_with_no_usable_run_and_seq_is_quarantined_as_no_envelope() {
    for text in [
        "{\"event\":\"x\"}".to_owned(),
        "{\"event\":\"x\",\"seq\":1}".to_owned(),
        format!("{{\"run\":\"{RUN}\"}}"),
        "{\"run\":\"\",\"seq\":1}".to_owned(),
        "{\"run\":7,\"seq\":1}".to_owned(),
        format!("{{\"run\":\"{RUN}\",\"seq\":\"1\"}}"),
        format!("{{\"run\":\"{RUN}\",\"seq\":null}}"),
        "{}".to_owned(),
    ] {
        let d = defect(&text);
        assert_eq!(
            (d.code, d.section),
            (DefectCode::NoEnvelope, "§1.3"),
            "{text}"
        );
        assert_eq!(d.raw.as_ref(), text.as_bytes());
    }
}

#[test]
fn a_crlf_line_is_a_record_and_a_bom_or_invalid_utf8_is_not() {
    let r = record(&format!("{}\r", ok_end(RUN, 1)));
    assert_eq!((r.run.as_str(), r.seq, r.line), (RUN, 1, 7));
    assert!(r.raw.ends_with("}\r"));
    let bom = scan_line(FILE, 1, format!("\u{feff}{}", ok_end(RUN, 1)).as_bytes());
    assert!(matches!(bom, LineOutcome::Defect(d) if d.code == DefectCode::Quarantined));
    // Never decoded with a replacement character: the bytes are kept and the line is refused.
    let mut bytes = b"{\"event\":\"x\",\"run\":\"r\",\"seq\":1,\"note\":\"".to_vec();
    bytes.extend_from_slice(&[0xff, 0xfe]);
    bytes.extend_from_slice(b"\"}");
    let LineOutcome::Defect(d) = scan_line(FILE, 1, &bytes) else {
        panic!("a record")
    };
    assert_eq!(
        (d.code, d.raw.as_ref()),
        (DefectCode::Quarantined, bytes.as_slice())
    );
    assert!(d.problem.contains("UTF-8"), "{}", d.problem);
}

// ---- RD-5, RD-11: the unterminated fragment -------------------------------------------------

#[test]
fn rd_5a_an_unterminated_final_line_is_ignored_and_reported() {
    let text = format!("{}\n{}", ok_end(RUN, 1), ok_end(RUN, 2));
    let file = read(&text);
    assert_eq!(
        file.records.iter().map(|r| r.seq).collect::<Vec<_>>(),
        vec![1]
    );
    assert_eq!(codes(&file), vec![(DefectCode::Unterminated, 2)]);
    assert_eq!((file.defects[0].section, file.lines), ("§5.4", 1));
    assert_eq!(file.defects[0].raw.as_ref(), ok_end(RUN, 2).as_bytes());
}

#[test]
fn rd_5b_the_same_file_with_its_newline_has_the_end_as_its_last_record() {
    let file = read(&format!("{}\n{}\n", ok_end(RUN, 1), ok_end(RUN, 2)));
    assert_eq!(
        file.records.iter().map(|r| r.seq).collect::<Vec<_>>(),
        vec![1, 2]
    );
    assert_eq!(file.defects, []);
    assert_eq!(file.records[1].value["event"], "end");
}

#[test]
fn rd_11a_a_quarantined_end_is_no_record_of_an_end() {
    let file = read(&format!("{}\n{}", ok_end(RUN, 1), ok_end(RUN, 2)));
    assert!(
        file.records
            .iter()
            .all(|r| r.value["event"] != "end" || r.seq == 1)
    );
    assert_eq!(file.defects.len(), 1);
    let stray = read("{\"event\":\"end\",\"run\":\"r\",\"seq\":\nnot json\n");
    assert_eq!(stray.records, []);
    assert_eq!(codes(&stray).len(), 2);
}

// ---- RD-2e, RD-6a: files ----------------------------------------------------------------------

fn unreadable(err: ReadError) -> (Defect, parley_vous_core::port::FsError) {
    match err {
        ReadError::Unreadable { defect, source } => (*defect, source),
        other => panic!("not an unreadable file: {other:?}"),
    }
}

#[test]
fn rd_2e_a_file_that_cannot_be_read_is_an_error_a_caller_cannot_mistake_for_an_empty_file() {
    let (mut fs, env) = world();
    let path = format!("/work/{RUN}.jsonl");
    put(&mut fs, &path, ok_end(RUN, 1).as_bytes());
    fs.inject(
        Op::ReadAt,
        Paths::Exactly(&path),
        Fault::Refuse(FsErrorKind::Other, "permission denied".to_owned()),
        0,
        None,
    )
    .unwrap();
    let (d, source) =
        unreadable(read_receipt_file(&fs, &env, &path, &ReadOptions::default()).unwrap_err());
    assert_eq!(d.code, DefectCode::ReceiptUnreadable);
    assert_eq!(
        (d.run.as_deref(), d.file.as_str(), d.section),
        (Some(RUN), path.as_str(), "§5")
    );
    // The port's message is kept for the caller, and is not in the defect's text.
    assert_eq!(
        (source.kind(), source.message()),
        (FsErrorKind::Other, "permission denied")
    );
    assert!(!d.problem.contains("permission denied"), "{}", d.problem);
}

#[test]
fn unreadable_display_omits_raw_port_message_and_keeps_internal_source() {
    let (mut fs, env) = world();
    let path = format!("/work/{RUN}.jsonl");
    let secret = "/private/home/alice/secret-receipt.jsonl: permission denied";
    put(&mut fs, &path, ok_end(RUN, 1).as_bytes());
    fs.inject(
        Op::ReadAt,
        Paths::Exactly(&path),
        Fault::Refuse(FsErrorKind::Other, secret.to_owned()),
        0,
        None,
    )
    .unwrap();
    let err = read_receipt_file(&fs, &env, &path, &ReadOptions::default()).unwrap_err();
    let displayed = err.to_string();
    assert!(
        !displayed.contains("/private/home/alice/secret-receipt.jsonl"),
        "public Display leaked raw port path: {displayed}"
    );
    assert!(
        !displayed.contains("permission denied"),
        "public Display leaked raw port message: {displayed}"
    );
    let (d, source) = unreadable(err);
    assert_eq!(displayed, format!("{}: {}", d.code.as_str(), d.problem));
    assert_eq!(
        (source.kind(), source.message()),
        (FsErrorKind::Other, secret)
    );
}

#[test]
fn a_file_that_fails_after_a_good_chunk_is_an_error_and_gives_none_of_its_lines() {
    let (mut fs, env) = world();
    let line = format!("{}\n", ok_end(RUN, 1));
    put(&mut fs, FILE, format!("{line}{line}").as_bytes());
    fs.inject(
        Op::ReadAt,
        Paths::Exactly(FILE),
        Fault::Refuse(FsErrorKind::Other, "x".to_owned()),
        1,
        None,
    )
    .unwrap();
    let (d, _) =
        unreadable(read_receipt_file(&fs, &env, FILE, &ReadOptions::default()).unwrap_err());
    assert_eq!(d.code, DefectCode::ReceiptUnreadable);
}

#[test]
fn a_read_that_fails_before_a_record_is_complete_gives_none_of_its_bytes() {
    // The earlier test fails the read that follows a file smaller than one chunk, so every
    // record byte has already been returned. This file's only record crosses the 64 KiB chunk,
    // and the second read fails while that record is still incomplete.
    let (mut fs, env) = world();
    let path = format!("/work/{RUN}.jsonl");
    let base = ok_end(RUN, 1);
    let pad = "x".repeat(70_000);
    // `_schema` is the last member, so only the object's own closing brace comes off.
    let line = format!(
        "{},\"pad\":\"{pad}\"}}",
        base.strip_suffix('}').expect("an end line ends with }")
    );
    assert!(
        line.len() + 1 > 64 * 1024,
        "the file must cross one 64 KiB read, so the refused read still holds record bytes"
    );
    assert!(
        line.contains("\"_schema\":{\"id\":\"parley-vous.end\",\"version\":\"1.0.0\"},\"pad\":"),
        "pad is a sibling of _schema, not a member of it"
    );
    put(&mut fs, &path, format!("{line}\n").as_bytes());
    let whole = read_receipt_file(&fs, &env, &path, &ReadOptions::default()).unwrap();
    assert_eq!(
        whole.records.len(),
        1,
        "without the fault the record is read: {:?}",
        whole.defects
    );
    fs.inject(
        Op::ReadAt,
        Paths::Exactly(&path),
        Fault::Refuse(FsErrorKind::Other, "x".to_owned()),
        1,
        None,
    )
    .unwrap();
    let (d, source) =
        unreadable(read_receipt_file(&fs, &env, &path, &ReadOptions::default()).unwrap_err());
    assert_eq!(d.code, DefectCode::ReceiptUnreadable);
    assert_eq!(
        (d.run.as_deref(), d.file.as_str(), d.section),
        (Some(RUN), path.as_str(), "§5")
    );
    assert_eq!(source.kind(), FsErrorKind::Other);
}

#[test]
fn a_missing_file_and_a_history_segment_are_unreadable_under_their_own_codes() {
    let (fs, env) = world();
    let (d, source) = unreadable(
        read_receipt_file(&fs, &env, "/work/none.jsonl", &ReadOptions::default()).unwrap_err(),
    );
    assert_eq!(
        (d.code, source.kind()),
        (DefectCode::ReceiptUnreadable, FsErrorKind::NotFound)
    );
    let opts = ReadOptions {
        source: Source::History,
        ..ReadOptions::default()
    };
    let (d, _) =
        unreadable(read_receipt_file(&fs, &env, "/work/2026-12-01.jsonl", &opts).unwrap_err());
    assert_eq!(
        (d.code, d.run, d.section),
        (DefectCode::HistoryUnreadable, None, "§8")
    );
}

#[test]
fn the_pair_a_record_names_says_what_the_core_could_check() {
    let ended = end(RUN, "1", "4", "0");
    assert_eq!(record(&ended).pair, PairStatus::Shipped);
    assert_eq!(
        record(&ended.replace("\"1.0.0\"", "\"9.9.9\"")).pair,
        PairStatus::Unshipped
    );
    assert_eq!(record(&result(RUN, 4, "1")).pair, PairStatus::ToolOwned);
    assert_eq!(
        record(&format!("{{\"run\":\"{RUN}\",\"seq\":1,\"t\":1}}")).pair,
        PairStatus::NoSchemaRef
    );
    assert_eq!(
        record(&format!(
            "{{\"run\":\"{RUN}\",\"seq\":1,\"_schema\":{{\"id\":3}}}}"
        ))
        .pair,
        PairStatus::NoSchemaRef
    );
}

#[test]
fn rd_6a_two_runs_in_one_file_are_two_runs_and_records_keep_file_order() {
    let file = read(&format!(
        "{}\n{}\n{}\n",
        ok_end(RUN2, 1),
        ok_end(RUN, 1),
        ok_end(RUN2, 2)
    ));
    assert_eq!(file.runs, vec![RUN.to_owned(), RUN2.to_owned()]);
    assert_eq!(
        file.records
            .iter()
            .map(|r| (r.run.as_str(), r.seq, r.line))
            .collect::<Vec<_>>(),
        vec![(RUN2, 1, 1), (RUN, 1, 2), (RUN2, 2, 3)]
    );
}

// ---- attribution (spec §1.4 "attributed to the run when it can be") --------------------------

#[test]
fn a_quarantined_line_is_attributed_to_the_run_of_the_file_that_names_it() {
    let (mut fs, env) = world();
    let path = format!("/work/{RUN}.jsonl");
    put(
        &mut fs,
        &path,
        format!("{}\nstray\n", ok_end(RUN, 1)).as_bytes(),
    );
    let file = read_receipt_file(&fs, &env, &path, &ReadOptions::default()).unwrap();
    assert_eq!(file.defects[0].run.as_deref(), Some(RUN));
    assert_eq!(file.run.as_deref(), Some(RUN));
}

#[test]
fn a_file_with_one_run_attributes_to_it_whatever_it_is_called() {
    let file = read(&format!("{}\nstray\n", ok_end(RUN, 1)));
    assert_eq!(file.defects[0].run.as_deref(), Some(RUN));
}

#[test]
fn a_file_with_several_runs_and_no_run_in_its_name_leaves_a_stray_line_unattributed() {
    let file = read(&format!("{}\n{}\nstray\n", ok_end(RUN, 1), ok_end(RUN2, 1)));
    assert_eq!(file.defects[0].run, None);
    assert_eq!(file.held_back_runs(), Vec::<String>::new());
    assert_eq!(file.defects_for_run(RUN).len(), 0);
}

fn deep(prefix: &str, levels: usize) -> String {
    // `levels` counts the line's own object as the first.
    let k = levels - 1;
    format!("{{{prefix}\"x\":{}{}}}", "[".repeat(k), "]".repeat(k))
}

fn naming(run: &str, seq: &str) -> String {
    format!("\"event\":\"x\",\"t\":1,\"seq\":{seq},\"run\":\"{run}\",")
}

#[test]
fn flyingrobots_parley_vous_202_a_held_back_line_that_names_no_run_counts_against_every_run_of_the_file()
 {
    let nameless = deep("\"event\":\"x\",", READER_DEPTH_LIMIT + 1);
    let file = read(&format!(
        "{}\n{}\n{nameless}\n",
        ok_end(RUN, 1),
        ok_end(RUN2, 1)
    ));
    let d = &file.defects[0];
    assert_eq!(
        (d.code, d.run.clone(), d.line),
        (DefectCode::BeyondReaderLimit, None, 3)
    );
    assert_eq!(file.held_back_runs(), vec![RUN.to_owned(), RUN2.to_owned()]);
    for run in [RUN, RUN2] {
        assert_eq!(file.defects_for_run(run).len(), 1, "{run}");
    }
}

#[test]
fn flyingrobots_parley_vous_198_a_held_back_run_is_named_though_the_file_holds_no_other_line_of_it()
{
    let held = deep(&naming(RUN2, "9"), READER_DEPTH_LIMIT + 1);
    let file = read(&format!("{}\n{held}\n", ok_end(RUN, 1)));
    assert_eq!(file.runs, vec![RUN.to_owned()]);
    assert_eq!(file.held_back_runs(), vec![RUN2.to_owned()]);
    assert_eq!(file.defects_for_run(RUN2).len(), 1);
    assert_eq!(file.defects_for_run(RUN).len(), 0);
}

#[test]
fn a_line_that_is_only_quarantined_is_not_held_back() {
    let file = read(&format!(
        "{}\nstray\n{}\n",
        ok_end(RUN, 1),
        end(RUN, "1", "2", "0").replace("\"t\":1", "\"t\":1.0")
    ));
    assert_eq!(file.defects.len(), 2);
    assert_eq!(file.held_back_runs(), Vec::<String>::new());
}

// ---- reader limits (spec §1.5; RD-128, flyingrobots/parley-vous#188, #201) ------------------

#[test]
fn rd_128_the_limit_is_127_levels_counting_the_lines_own_object_and_the_line_at_it_is_a_record() {
    let at = deep(&naming(RUN, "4"), READER_DEPTH_LIMIT);
    let r = record(&at);
    assert_eq!((r.run.as_str(), r.seq), (RUN, 4));
    assert_eq!(r.violations, []);
    let arrays_only = format!(
        "{{{}\"x\":{{\"y\":{}{}}}}}",
        naming(RUN, "4"),
        "[".repeat(124),
        "]".repeat(124)
    );
    assert_eq!(record(&arrays_only).seq, 4);
}

#[test]
fn rd_128_one_level_past_the_limit_is_held_back_not_invalid_and_keeps_its_run_and_seq() {
    let past = deep(&naming(RUN, "4"), READER_DEPTH_LIMIT + 1);
    let d = defect(&past);
    assert_eq!((d.code, d.section), (DefectCode::BeyondReaderLimit, "§1.5"));
    assert_eq!((d.run.as_deref(), d.seq, d.line), (Some(RUN), Some(4), 7));
    assert_eq!(d.raw.as_ref(), past.as_bytes());
    assert!(d.problem.contains("127"), "{}", d.problem);
    assert!(d.code.is_held_back() && !d.code.is_quarantine());
}

#[test]
fn flyingrobots_parley_vous_201_a_line_too_deep_to_walk_keeps_its_seq_for_a_drill_down() {
    for levels in [5_000, 50_000, 500_000] {
        let line = deep(&naming(RUN, "12"), levels);
        let d = defect(&line);
        assert_eq!(d.code, DefectCode::BeyondReaderLimit, "{levels}");
        assert_eq!((d.run.as_deref(), d.seq), (Some(RUN), Some(12)), "{levels}");
    }
}

#[test]
fn a_line_of_objects_nested_past_the_limit_is_held_back_and_a_nested_array_line_is_not_an_object() {
    let objects = format!(
        "{{{}\"x\":{}1{}}}",
        naming(RUN, "4"),
        "{\"a\":".repeat(200),
        "}".repeat(200)
    );
    assert_eq!(defect(&objects).code, DefectCode::BeyondReaderLimit);
    let array = format!("{}1{}", "[".repeat(100_000), "]".repeat(100_000));
    assert_eq!(defect(&array).code, DefectCode::Quarantined);
}

#[test]
fn a_deep_line_that_is_not_json_or_repeats_a_name_is_still_judged_by_its_text() {
    let broken = format!("{{{}\"x\":{}", naming(RUN, "4"), "[".repeat(1_000));
    assert_eq!(defect(&broken).code, DefectCode::Quarantined);
    assert!(defect(&broken).problem.contains("not JSON"));
}

#[test]
fn a_lone_surrogate_escape_and_the_reserved_number_key_are_beyond_this_reader_not_invalid() {
    let lone = format!("{{{}\"x\":\"\\ud800\"}}", naming(RUN, "4"));
    let d = defect(&lone);
    assert_eq!(
        (d.code, d.run.as_deref(), d.seq),
        (DefectCode::BeyondReaderLimit, Some(RUN), Some(4))
    );
    let reserved = format!(
        "{{{}\"x\":{{\"$serde_json::private::Number\":\"1\"}}}}",
        naming(RUN, "4")
    );
    assert_eq!(defect(&reserved).code, DefectCode::BeyondReaderLimit);
    // A well-formed surrogate pair is a character.
    assert_eq!(
        record(&format!("{{{}\"x\":\"\\ud83d\\ude00\"}}", naming(RUN, "4"))).seq,
        4
    );
}

// ---- spec §1.5 rule 2: a repeated member name ------------------------------------------------

#[test]
fn rd_127b_a_repeated_member_name_quarantines_the_line_wherever_it_is() {
    let n = naming(RUN, "4");
    for text in [
        end(RUN, "1", "4", "3").replace("\"status\":3", "\"status\":3,\"status\":0"),
        end(RUN, "1", "4", "0").replace("\"t\":1,", "\"t\":1,\"t\":2,"),
        end(RUN, "1", "4", "0").replace(
            "\"id\":\"parley-vous.end\"",
            "\"id\":\"parley-vous.end\",\"id\":\"x\"",
        ),
        format!("{{{n}\"free\":{{\"a\":1,\"a\":1}}}}"),
        format!("{{{n}\"list\":[{{\"a\":1}},{{\"b\":1,\"b\":2}}]}}"),
        format!("{{{n}\"\\u0061\":1,\"a\":2}}"),
        format!("{{{n}\"a\\/b\":1,\"a/b\":2}}"),
        format!("{{{n}\"\\ud83d\\ude00\":1,\"\u{1f600}\":2}}"),
        format!("{{{n}\"\":1,\"\":2}}"),
    ] {
        let d = defect(&text);
        assert_eq!(
            (d.code, d.section),
            (DefectCode::Quarantined, "§1.5"),
            "{text}"
        );
        assert!(d.problem.contains("repeats a member name"), "{}", d.problem);
        assert_eq!(d.raw.as_ref(), text.as_bytes());
    }
}

#[test]
fn the_same_name_in_two_objects_or_names_that_differ_are_not_repeats() {
    let n = naming(RUN, "4");
    for text in [
        format!("{{{n}\"a\":{{\"a\":1}},\"b\":[{{\"a\":1}},{{\"a\":2}}]}}"),
        format!("{{{n}\"\\u00e9\":1,\"e\\u0301\":2,\"A\":3,\"a\":4}}"),
    ] {
        assert_eq!(record(&text).seq, 4);
    }
}

// ---- spec §1.5 rule 1: integers ---------------------------------------------------------------

#[test]
fn an_envelope_integer_not_written_as_digits_quarantines_the_line() {
    for (t, seq) in [
        ("1.0", "4"),
        ("1e2", "4"),
        ("-0", "4"),
        ("1", "4.0"),
        ("1", "4E0"),
        ("1", "-0"),
        ("0.5", "4"),
    ] {
        let text = end(RUN, t, seq, "0");
        let d = defect(&text);
        assert_eq!(
            (d.code, d.section),
            (DefectCode::Quarantined, "§1.5"),
            "{t} {seq}"
        );
        assert!(
            d.problem.contains("not written as an integer"),
            "{}",
            d.problem
        );
        assert_eq!(d.raw.as_ref(), text.as_bytes());
    }
}

#[test]
fn an_integer_field_of_a_shipped_schema_not_written_as_digits_quarantines_the_line() {
    for status in ["0.0", "1e0", "-0", "0e0"] {
        assert_eq!(
            defect(&end(RUN, "1", "4", status)).code,
            DefectCode::Quarantined,
            "{status}"
        );
    }
    let head = |argv: &str| {
        format!(
            "{{\"event\":\"receipt.head\",\"t\":1,\"seq\":1,\"run\":\"{RUN}\",\"tool\":\"t\",\"v\":\"1\",\"argv\":[],\"redacted\":{{\"argv\":{argv}}},\"_schema\":{{\"id\":\"parley-vous.receipt.head\",\"version\":\"1.0.0\"}}}}"
        )
    };
    assert_eq!(defect(&head("[1.0]")).code, DefectCode::Quarantined);
    assert_eq!(record(&head("[1]")).seq, 1);
}

#[test]
fn rd_127c_the_same_spelling_in_a_free_value_or_an_unknown_pair_is_not_an_integer_field() {
    for value in [
        "1.0",
        "1e2",
        "-0",
        "123456789012345678901234567890",
        "0.1000000000000000055",
    ] {
        let r = record(&result(RUN, 4, value));
        assert!(r.violations.is_empty(), "{value}");
    }
    // An unshipped version of a shipped id: only what binds without the schema applies.
    let unknown = end(RUN, "1", "4", "1.0").replace("\"1.0.0\"", "\"9.9.9\"");
    assert_eq!(record(&unknown).seq, 4);
    let unknown_big = end(RUN, "1", "4", "9999").replace("\"1.0.0\"", "\"9.9.9\"");
    assert_eq!(record(&unknown_big).violations, []);
}

#[test]
fn a_seq_outside_zero_to_two_to_the_53_minus_1_cannot_place_the_line_and_is_quarantined() {
    for seq in [
        "-1",
        "9007199254740992",
        "18446744073709551616",
        &"9".repeat(5_000),
    ] {
        let d = defect(&end(RUN, "1", seq, "0"));
        assert_eq!(
            (d.code, d.section),
            (DefectCode::Quarantined, "§1.5"),
            "{seq:.30}"
        );
        assert!(d.problem.contains("/seq must be"), "{}", d.problem);
    }
    assert_eq!(
        record(&end(RUN, "1", "9007199254740991", "0")).seq,
        9_007_199_254_740_991
    );
}

#[test]
fn a_bound_broken_by_an_integer_is_a_violation_of_the_record_not_a_defect_of_the_line() {
    let r = record(&end(RUN, "9007199254740992", "4", "256"));
    let got: Vec<_> = r
        .violations
        .iter()
        .map(|v| (v.pointer.as_str(), v.problem.as_str()))
        .collect();
    assert_eq!(
        got,
        vec![
            ("/t", "/t must be <= 9007199254740991"),
            ("/status", "/status must be <= 255"),
        ]
    );
    assert_eq!(
        record(&end(RUN, "-1", "4", "0")).violations[0].problem,
        "/t must be >= 0"
    );
    assert_eq!(
        record(&end(RUN, "1", "4", "-1")).violations[0].problem,
        "/status must be >= 0"
    );
    // The schema's minimum for seq is 1; the envelope's is 0, and the schema's is the one reported.
    let zero = record(&end(RUN, "1", "0", "0"));
    assert_eq!(
        zero.violations
            .iter()
            .map(|v| v.problem.as_str())
            .collect::<Vec<_>>(),
        vec!["/seq must be >= 1"]
    );
    assert_eq!(zero.seq, 0);
}

#[test]
fn a_t_or_seq_of_a_pair_no_schema_covers_binds_to_the_range_of_spec_1_3() {
    let line = |t: &str| result(RUN, 4, "1").replace("\"t\":1", &format!("\"t\":{t}"));
    assert_eq!(record(&line("9007199254740991")).violations, []);
    assert_eq!(
        record(&line("9007199254740992")).violations[0].problem,
        "/t must be <= 9007199254740991"
    );
    assert_eq!(record(&line("-5")).violations[0].problem, "/t must be >= 0");
    // A line with no `_schema` at all is the same.
    assert_eq!(
        record(&format!("{{\"run\":\"{RUN}\",\"seq\":1,\"t\":-1}}"))
            .violations
            .len(),
        1
    );
}

#[test]
fn an_integer_inside_a_nested_array_of_a_shipped_schema_is_found_by_its_place() {
    let lens = |seq: &str| {
        format!(
            "{{\"event\":\"parley-vous.lens\",\"t\":1,\"seq\":1,\"run\":\"{RUN}\",\"records\":[{{\"run\":\"{RUN}\",\"seq\":1,\"t\":1}},{{\"run\":\"{RUN}\",\"seq\":{seq},\"t\":1}}],\"_schema\":{{\"id\":\"parley-vous.lens\",\"version\":\"1.0.0\"}}}}"
        )
    };
    assert_eq!(record(&lens("2")).violations, []);
    let r = record(&lens("9007199254740992"));
    assert_eq!(r.violations[0].pointer, "/records/1/seq");
    assert_eq!(defect(&lens("2.0")).code, DefectCode::Quarantined);
}

#[test]
fn a_record_keeps_its_line_verbatim_and_its_numbers_as_written() {
    let text = result(RUN, 4, "[1.50,1E+2,123456789012345678901234567890]");
    let r = record(&text);
    // The line is kept as written; the value keeps each number's digits (an exponent is respelt).
    assert_eq!(r.raw, text);
    assert_eq!(
        r.value["value"].to_string(),
        "[1.50,1e+2,123456789012345678901234567890]"
    );
}

// ---- review of PR 258 -------------------------------------------------------------------------

#[test]
fn flyingrobots_parley_vous_202_a_file_named_for_one_run_that_holds_two_holds_back_both() {
    // The shape of the issue: `A.jsonl` holds the lines of runs A and B and a line the reader
    // cannot read that names no run. Whatever the file is called, both runs are held back.
    let (mut fs, env) = world();
    let path = format!("/work/{RUN}.jsonl");
    let nameless = deep("\"event\":\"x\",", READER_DEPTH_LIMIT + 1);
    put(
        &mut fs,
        &path,
        format!("{}\n{}\n{nameless}\n", ok_end(RUN, 1), ok_end(RUN2, 1)).as_bytes(),
    );
    let file = read_receipt_file(&fs, &env, &path, &ReadOptions::default()).unwrap();
    assert_eq!(file.run.as_deref(), Some(RUN));
    assert_eq!(file.defects[0].run, None);
    assert_eq!(file.held_back_runs(), vec![RUN.to_owned(), RUN2.to_owned()]);
    for run in [RUN, RUN2] {
        assert_eq!(file.defects_for_run(run).len(), 1, "{run}");
    }
}

#[test]
fn a_nameless_held_back_line_in_a_file_of_one_run_holds_that_run_back_whatever_the_name() {
    let nameless = deep("\"event\":\"x\",", READER_DEPTH_LIMIT + 1);
    let file = read(&format!("{}\n{nameless}\n", ok_end(RUN, 1)));
    assert_eq!(file.held_back_runs(), vec![RUN.to_owned()]);
    assert_eq!(file.defects_for_run(RUN).len(), 1);
}

fn limit_breakers(n: &str) -> Vec<(&'static str, String)> {
    // Each is beyond a reader limit; `n` is the members that name the line's `run` and `seq`.
    vec![
        ("deeper than the limit", deep(n, READER_DEPTH_LIMIT + 1)),
        ("a lone surrogate", format!("{{{n}\"x\":\"\\ud800\"}}")),
        (
            "the reserved number key",
            format!("{{{n}\"x\":{{\"$serde_json::private::Number\":\"1\"}}}}"),
        ),
    ]
}

#[test]
fn a_line_beyond_the_limit_alone_is_held_back() {
    for (what, text) in limit_breakers(&naming(RUN, "4")) {
        let d = defect(&text);
        assert_eq!(
            (d.code, d.run.as_deref(), d.seq),
            (DefectCode::BeyondReaderLimit, Some(RUN), Some(4)),
            "{what}"
        );
    }
}

#[test]
fn spec_1_5_a_line_beyond_the_limit_that_is_invalid_by_its_text_is_invalid_for_every_reader() {
    // A repeated name, a `t` of 1.5, a `seq` of 2^53, a repeated `run`: each makes the line
    // invalid wherever it is read, so none is reported as merely unreadable by this reader.
    let faults = [
        (
            "a repeated name",
            format!("{}\"a\":1,\"a\":2,", naming(RUN, "4")),
        ),
        (
            "a repeated run",
            format!("{}\"run\":\"x\",", naming(RUN, "4")),
        ),
        (
            "a fractional t",
            format!("\"event\":\"x\",\"t\":1.5,\"seq\":4,\"run\":\"{RUN}\","),
        ),
        (
            "an exponent in t",
            format!("\"event\":\"x\",\"t\":1e2,\"seq\":4,\"run\":\"{RUN}\","),
        ),
        ("a seq of 2^53", naming(RUN, "9007199254740992")),
        ("a negative zero seq", naming(RUN, "-0")),
    ];
    for (fault, n) in &faults {
        for (what, text) in limit_breakers(n) {
            let d = defect(&text);
            assert_eq!(
                d.code,
                DefectCode::Quarantined,
                "{what} with {fault}: {}",
                d.problem
            );
            assert_eq!(d.section, "§1.5", "{what} with {fault}");
        }
    }
}

#[test]
fn a_member_name_with_a_lone_surrogate_is_its_own_name_and_a_repeat_of_it_is_a_repeat() {
    let n = naming(RUN, "4");
    // Two different lone surrogates are two names: held back, not invalid.
    let two = format!("{{{n}\"\\ud800\":1,\"\\ud801\":2}}");
    assert_eq!(defect(&two).code, DefectCode::BeyondReaderLimit);
    let same = format!("{{{n}\"\\ud800\":1,\"\\ud800\":2}}");
    assert_eq!(defect(&same).code, DefectCode::Quarantined);
    // A lone surrogate is not the replacement character, nor the text of its escape.
    let other = format!("{{{n}\"\\ud800\":1,\"\u{fffd}\":2,\"\\\\ud800\":3}}");
    assert_eq!(defect(&other).code, DefectCode::BeyondReaderLimit);
}

#[test]
fn a_run_with_a_lone_surrogate_is_kept_as_the_line_spelt_it_never_rewritten() {
    let text = "{\"event\":\"x\",\"t\":1,\"seq\":4,\"run\":\"A\\ud800B\"}".to_owned();
    let d = defect(&text);
    assert_eq!(d.code, DefectCode::BeyondReaderLimit);
    assert_eq!(
        (d.run.as_deref(), d.run_is_escaped, d.seq),
        (Some("A\\ud800B"), true, Some(4))
    );
    // An ordinary run is decoded, and says so.
    let d = defect(&deep(&naming(RUN, "4"), READER_DEPTH_LIMIT + 1));
    assert_eq!((d.run.as_deref(), d.run_is_escaped), (Some(RUN), false));
}

#[test]
fn file_attribution_distinguishes_escaped_and_decoded_run_identities() {
    let (mut fs, env) = world();
    let literal_id = r"A\ud800B";
    let path = "/work/history.jsonl";
    let ordinary_record = "{\"event\":\"end\",\"t\":1,\"seq\":1,\"run\":\"A\\\\ud800B\"}";
    let escaped_held_back = "{\"event\":\"x\",\"t\":1,\"seq\":2,\"run\":\"A\\ud800B\"}";
    let normal_held_back = deep(&naming(RUN, "3"), READER_DEPTH_LIMIT + 1);
    put(
        &mut fs,
        path,
        format!("{ordinary_record}\n{escaped_held_back}\n{normal_held_back}\n").as_bytes(),
    );
    let file = read_receipt_file(&fs, &env, path, &ReadOptions::default()).unwrap();

    // Ordinary decoded run queries do not acquire the escaped diagnostic.
    assert_eq!(file.held_back_runs(), vec![RUN.to_owned()]);
    assert_eq!(file.defects_for_run(literal_id).len(), 0);
    assert_eq!(file.defects_for_run_identity(literal_id, false).len(), 0);

    // The escaped diagnostic remains available under its own identity.
    assert_eq!(
        file.held_back_run_identities(),
        vec![(RUN.to_owned(), false), (literal_id.to_owned(), true)]
    );
    let escaped = file.defects_for_run_identity(literal_id, true);
    assert_eq!(escaped.len(), 1);
    assert_eq!(
        (
            escaped[0].run.as_deref(),
            escaped[0].run_is_escaped,
            escaped[0].seq
        ),
        (Some(literal_id), true, Some(2))
    );

    // A normal held-back event still belongs to its decoded run.
    let normal = file.defects_for_run(RUN);
    assert_eq!(normal.len(), 1);
    assert_eq!(
        (
            normal[0].run.as_deref(),
            normal[0].run_is_escaped,
            normal[0].seq
        ),
        (Some(RUN), false, Some(3))
    );
    assert_eq!(file.defects_for_run_identity(RUN, true).len(), 0);
}

#[test]
fn spec_1_4_a_line_that_names_its_run_is_attributed_to_that_run_when_it_can_be_read() {
    // §1.4 and §1.5: "attributed to the run when it can be". The line's text names RUN2, the
    // file's name RUN: the line is attributed to what it names. A line with no readable run
    // takes the file's.
    let (mut fs, env) = world();
    let path = format!("/work/{RUN}.jsonl");
    let repeated = format!("{{{}\"a\":1,\"a\":2}}", naming(RUN2, "9"));
    let no_seq = format!("{{\"run\":\"{RUN2}\",\"event\":\"x\"}}");
    put(
        &mut fs,
        &path,
        format!("{}\n{repeated}\n{no_seq}\nstray\n", ok_end(RUN, 1)).as_bytes(),
    );
    let file = read_receipt_file(&fs, &env, &path, &ReadOptions::default()).unwrap();
    let runs: Vec<_> = file
        .defects
        .iter()
        .map(|d| (d.code, d.run.as_deref()))
        .collect();
    assert_eq!(
        runs,
        vec![
            (DefectCode::Quarantined, Some(RUN2)),
            (DefectCode::NoEnvelope, Some(RUN2)),
            (DefectCode::Quarantined, Some(RUN)),
        ]
    );
}

#[test]
fn a_reserved_key_line_with_no_seq_keeps_the_run_it_named() {
    let text = format!("{{\"run\":\"{RUN}\",\"x\":{{\"$serde_json::private::Number\":\"1\"}}}}");
    let d = defect(&text);
    assert_eq!(
        (d.code, d.run.as_deref(), d.seq),
        (DefectCode::BeyondReaderLimit, Some(RUN), None)
    );
    // With a repeated name it is invalid, as for every reader.
    let both = format!(
        "{{\"run\":\"{RUN}\",\"a\":1,\"a\":2,\"x\":{{\"$serde_json::private::Number\":\"1\"}}}}"
    );
    assert_eq!(defect(&both).code, DefectCode::Quarantined);
}

#[test]
fn a_lens_integer_four_deep_is_checked_for_spelling_and_range() {
    let lens = |folded: &str| {
        format!(
            "{{\"event\":\"parley-vous.lens\",\"t\":1,\"seq\":1,\"run\":\"{RUN}\",\"runs\":[{{\"run\":\"{RUN}\"}},{{\"run\":\"{RUN2}\",\"folded\":{folded}}}],\"_schema\":{{\"id\":\"parley-vous.lens\",\"version\":\"1.0.0\"}}}}"
        )
    };
    assert_eq!(
        record(&lens("{\"others\":2,\"records\":0}"))
            .violations
            .len(),
        0
    );
    for member in ["others", "records"] {
        for spelling in ["1.0", "-0", "1e2"] {
            let d = defect(&lens(&format!("{{\"{member}\":{spelling}}}")));
            assert_eq!(d.code, DefectCode::Quarantined, "{member} {spelling}");
            assert!(
                d.problem.contains(&format!("/runs/1/folded/{member}")),
                "{}",
                d.problem
            );
        }
    }
    let r = record(&lens("{\"others\":9007199254740992,\"records\":-1}"));
    let got: Vec<_> = r
        .violations
        .iter()
        .map(|v| (v.pointer.as_str(), v.problem.as_str()))
        .collect();
    assert_eq!(
        got,
        vec![
            (
                "/runs/1/folded/others",
                "/runs/1/folded/others must be <= 9007199254740991"
            ),
            (
                "/runs/1/folded/records",
                "/runs/1/folded/records must be >= 0"
            ),
        ]
    );
}

#[test]
fn a_null_in_an_integer_field_of_a_shipped_pair_is_a_violation_of_the_record() {
    // Spec §1.5 rule 3: the schema's type there is `integer`, which `null` is not.
    for (line, pointer) in [
        (end(RUN, "null", "4", "0"), "/t"),
        (end(RUN, "1", "4", "null"), "/status"),
    ] {
        let r = record(&line);
        assert_eq!(
            r.violations
                .iter()
                .map(|v| (v.pointer.as_str(), v.problem.clone()))
                .collect::<Vec<_>>(),
            vec![(pointer, format!("{pointer} must be an integer, not null"))],
            "{line}"
        );
    }
    // Not for a pair the core has no schema for: rule 3 needs the schema.
    assert_eq!(record(&result(RUN, 4, "null")).violations.len(), 0);
    let unknown = end(RUN, "1", "4", "null").replace("\"1.0.0\"", "\"9.9.9\"");
    assert_eq!(record(&unknown).violations.len(), 0);
}
