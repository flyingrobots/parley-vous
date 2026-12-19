//! Scratch probes for standing-copy provenance. Not part of the subject.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::print_stdout,
    reason = "investigative probe"
)]

mod read_common;

use parley_vous_core::digest::sha256_hex;
use parley_vous_core::memory::{MemoryEnvironment, MemoryFilesystem};
use parley_vous_core::read::{
    Bundle, DefectCode, LoadOptions, LocateOptions, load_receipts,
};
use read_common::{RECEIPTS, RUN, lines, put, rec, transform, world};

fn world_with_home() -> (MemoryFilesystem, MemoryEnvironment) {
    let (fs, mut env) = world();
    env.set_home_dir(Some("/example/u"));
    (fs, env)
}

fn bundle<'a>(l: &'a parley_vous_core::read::Load, run: &str) -> &'a Bundle {
    l.bundles.iter().find(|b| b.run == run).unwrap()
}

fn sidecar_event(run: &str, seq: u32, source: u32, path: &str, stored: &[u8]) -> String {
    format!(
        "{{\"event\":\"sidecar\",\"t\":1,\"seq\":{seq},\"run\":\"{run}\",\"source\":{source},\"path\":\"{path}\",\"bytes\":{},\"sha256\":\"{}\",\"_schema\":{{\"id\":\"parley-vous.sidecar\",\"version\":\"1.0.0\"}}}}",
        stored.len(),
        sha256_hex(stored)
    )
}

fn dump(label: &str, b: &Bundle, seq: u64) {
    let rec = b.records.iter().find(|r| r.seq == seq).unwrap();
    println!("PROBE {label}");
    println!("  record.file={} record.line={} copies={} projected={} body={:?}", rec.file, rec.line, rec.copies, rec.projected, rec.value.get("body"));
    for d in &b.defects {
        println!(
            "  defect code={} section={} file={} line={} seq={:?} problem={}",
            d.code.as_str(),
            d.section,
            d.file,
            d.line,
            d.seq,
            d.problem
        );
    }
}

#[test]
fn probe_acceptance_fixture_prints_the_diagnostic() {
    let (mut fs, env) = world_with_home();
    let path = format!("{RECEIPTS}/{RUN}.jsonl");
    put(
        &mut fs,
        &path,
        &lines(&[
            rec(RUN, 1, 1, ""),
            rec(RUN, 1, 1, ",\"body\":\"kept-from-second\""),
            rec(RUN, 1, 1, ",\"body\":\"later-conflict\""),
        ]),
    );
    let l = load_receipts(&fs, &env, &LoadOptions::default()).unwrap();
    let b = bundle(&l, RUN);
    dump("acceptance", b, 1);
    let rec = &b.records[0];
    assert_eq!(rec.value["body"], "kept-from-second");
    assert_eq!(rec.line, 1);
    let d = b
        .defects
        .iter()
        .find(|d| d.code == DefectCode::CopiesDisagree)
        .unwrap();
    assert!(
        d.problem.contains(&format!(
            "the copy at line 2 of {path} stands and states \"kept-from-second\""
        )),
        "{}",
        d.problem
    );
    assert!(
        d.problem
            .contains("the copy at line 3 states \"later-conflict\""),
        "{}",
        d.problem
    );
    assert!(
        !d.problem.contains("line 1 of")
            || !d.problem.contains("stands and states \"kept-from-second\""),
        "{}",
        d.problem
    );
}

#[test]
fn probe_first_copy_that_carried_the_field_still_stands() {
    let (mut fs, env) = world_with_home();
    let path = format!("{RECEIPTS}/{RUN}.jsonl");
    put(
        &mut fs,
        &path,
        &lines(&[
            rec(RUN, 1, 1, ",\"body\":\"from-first\""),
            rec(RUN, 1, 1, ""),
            rec(RUN, 1, 1, ",\"body\":\"later-conflict\""),
        ]),
    );
    let l = load_receipts(&fs, &env, &LoadOptions::default()).unwrap();
    let b = bundle(&l, RUN);
    dump("first-carried", b, 1);
    assert_eq!(b.records[0].value["body"], "from-first");
    assert_eq!(b.records[0].line, 1);
    let d = b
        .defects
        .iter()
        .find(|d| d.code == DefectCode::CopiesDisagree)
        .unwrap();
    assert!(
        d.problem.contains(&format!(
            "the copy at line 1 of {path} stands and states \"from-first\""
        )),
        "{}",
        d.problem
    );
}

#[test]
fn probe_later_copy_in_a_second_file_is_named() {
    let (mut fs, env) = world_with_home();
    let first = format!("{RECEIPTS}/{RUN}.jsonl");
    let second = format!("/work/h/{RUN}.jsonl");
    put(
        &mut fs,
        &first,
        &lines(&[rec(RUN, 1, 1, "")]),
    );
    put(
        &mut fs,
        &second,
        &lines(&[
            rec(RUN, 1, 1, ",\"body\":\"kept-from-history\""),
            rec(RUN, 1, 1, ",\"body\":\"later-conflict\""),
        ]),
    );
    let opts = LoadOptions {
        locate: LocateOptions {
            history: vec![format!("h/{RUN}.jsonl")],
            ..LocateOptions::default()
        },
        ..LoadOptions::default()
    };
    let l = load_receipts(&fs, &env, &opts).unwrap();
    let b = bundle(&l, RUN);
    dump("second-file", b, 1);
    assert_eq!(b.records[0].file, first);
    assert_eq!(b.records[0].line, 1);
    assert_eq!(b.records[0].value["body"], "kept-from-history");
    let d = b
        .defects
        .iter()
        .find(|d| d.code == DefectCode::CopiesDisagree)
        .unwrap();
    assert!(
        d.problem.contains(&format!(
            "the copy at line 1 of {second} stands and states \"kept-from-history\""
        )),
        "{}",
        d.problem
    );
    assert!(
        d.problem
            .contains("the copy at line 2 states \"later-conflict\""),
        "{}",
        d.problem
    );
}

#[test]
fn probe_sidecar_supplies_then_history_disagrees() {
    let (mut fs, env) = world_with_home();
    let receipt = format!("{RECEIPTS}/{RUN}.jsonl");
    let stored = format!(
        "{{\"event\":\"x\",\"t\":1,\"seq\":1,\"run\":\"{RUN}\",\"body\":\"kept-from-sidecar\",\"_schema\":{{\"id\":\"t.x\",\"version\":\"1.0.0\"}}}}\n"
    );
    put(
        &mut fs,
        &receipt,
        &lines(&[
            rec(RUN, 1, 1, ""),
            sidecar_event(RUN, 2, 1, "r/1.json", stored.as_bytes()),
        ]),
    );
    put(&mut fs, &format!("{RECEIPTS}/r/1.json"), stored.as_bytes());
    let history = "/work/h/plain.jsonl";
    put(
        &mut fs,
        history,
        &lines(&[rec(RUN, 1, 1, ",\"body\":\"later-conflict\"")]),
    );
    let opts = LoadOptions {
        locate: LocateOptions {
            history: vec!["h/plain.jsonl".to_owned()],
            ..LocateOptions::default()
        },
        ..LoadOptions::default()
    };
    let l = load_receipts(&fs, &env, &opts).unwrap();
    let b = bundle(&l, RUN);
    dump("sidecar-then-history", b, 1);
    // History is unprojected and folded before sidecars, so the history copy supplies body first.
    assert_eq!(b.records[0].line, 1);
    assert_eq!(b.records[0].file, receipt);
}

#[test]
fn probe_receipt_omits_sidecar_supplies_and_is_standing_if_sidecar_is_first_holder() {
    let (mut fs, env) = world_with_home();
    let receipt = format!("{RECEIPTS}/{RUN}.jsonl");
    let stored = format!(
        "{{\"event\":\"x\",\"t\":1,\"seq\":1,\"run\":\"{RUN}\",\"body\":\"kept-from-sidecar\",\"_schema\":{{\"id\":\"t.x\",\"version\":\"1.0.0\"}}}}\n"
    );
    put(
        &mut fs,
        &receipt,
        &lines(&[
            rec(RUN, 1, 1, ""),
            sidecar_event(RUN, 2, 1, "r/1.json", stored.as_bytes()),
            rec(RUN, 1, 1, ",\"body\":\"later-conflict\""),
        ]),
    );
    put(&mut fs, &format!("{RECEIPTS}/r/1.json"), stored.as_bytes());
    let l = load_receipts(&fs, &env, &LoadOptions::default()).unwrap();
    let b = bundle(&l, RUN);
    dump("sidecar-after-later-receipt-copy", b, 1);
    // Unprojected receipt lines fold first: line 3 supplies body before the sidecar.
    assert_eq!(b.records[0].value["body"], "later-conflict");
    assert_eq!(b.records[0].line, 1);
    let d = b
        .defects
        .iter()
        .find(|d| d.code == DefectCode::CopiesDisagree)
        .unwrap();
    println!("sidecar-after diagnostic: {}", d.problem);
}

#[test]
fn probe_projection_later_copy_supplies_field_then_disagrees() {
    let (mut fs, env) = world_with_home();
    let sha_a = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let sha_b = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let sha_c = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
    put(
        &mut fs,
        "/work/h/a.jsonl",
        &lines(&[transform(RUN, 9, "a", sha_a), rec(RUN, 1, 1, "")]),
    );
    put(
        &mut fs,
        "/work/h/b.jsonl",
        &lines(&[
            transform(RUN, 9, "b", sha_b),
            rec(RUN, 1, 1, ",\"body\":\"kept-from-second\""),
        ]),
    );
    put(
        &mut fs,
        "/work/h/c.jsonl",
        &lines(&[
            transform(RUN, 9, "c", sha_c),
            rec(RUN, 1, 1, ",\"body\":\"later-conflict\""),
        ]),
    );
    let opts = LoadOptions {
        locate: LocateOptions {
            history: vec![
                "h/a.jsonl".to_owned(),
                "h/b.jsonl".to_owned(),
                "h/c.jsonl".to_owned(),
            ],
            ..LocateOptions::default()
        },
        ..LoadOptions::default()
    };
    let l = load_receipts(&fs, &env, &opts).unwrap();
    let b = bundle(&l, RUN);
    dump("projection-later-field", b, 1);
    let rec = b.records.iter().find(|r| r.seq == 1).unwrap();
    println!(
        "projection record projected_by={:?} copies.disagree={} projected_disagree={}",
        rec.projected_by,
        b.defects
            .iter()
            .filter(|d| d.code == DefectCode::CopiesDisagree)
            .count(),
        b.defects
            .iter()
            .filter(|d| d.code == DefectCode::CopiesProjectedDisagree)
            .count()
    );
}

#[test]
fn probe_later_sidecar_supplies_field_then_second_sidecar_disagrees() {
    let (mut fs, env) = world_with_home();
    let receipt = format!("{RECEIPTS}/{RUN}.jsonl");
    let first = format!(
        "{{\"event\":\"x\",\"t\":1,\"seq\":1,\"run\":\"{RUN}\",\"body\":\"kept-from-sidecar\",\"_schema\":{{\"id\":\"t.x\",\"version\":\"1.0.0\"}}}}\n"
    );
    let second = format!(
        "{{\"event\":\"x\",\"t\":1,\"seq\":1,\"run\":\"{RUN}\",\"body\":\"later-conflict\",\"_schema\":{{\"id\":\"t.x\",\"version\":\"1.0.0\"}}}}\n"
    );
    put(
        &mut fs,
        &receipt,
        &lines(&[
            rec(RUN, 1, 1, ""),
            sidecar_event(RUN, 2, 1, "r/1.json", first.as_bytes()),
            sidecar_event(RUN, 3, 1, "r/2.json", second.as_bytes()),
        ]),
    );
    put(&mut fs, &format!("{RECEIPTS}/r/1.json"), first.as_bytes());
    put(&mut fs, &format!("{RECEIPTS}/r/2.json"), second.as_bytes());
    let l = load_receipts(&fs, &env, &LoadOptions::default()).unwrap();
    let b = bundle(&l, RUN);
    dump("two-sidecars", b, 1);
    assert_eq!(b.records.iter().find(|r| r.seq == 1).unwrap().line, 1);
    assert_eq!(
        b.records.iter().find(|r| r.seq == 1).unwrap().value["body"],
        "kept-from-sidecar"
    );
    let d = b
        .defects
        .iter()
        .find(|d| d.code == DefectCode::CopiesDisagree && d.problem.contains("body"))
        .unwrap();
    assert!(
        d.problem.contains(&format!(
            "the copy at line 2 of {receipt} stands and states \"kept-from-sidecar\""
        )),
        "{}",
        d.problem
    );
}

#[test]
fn probe_agreeing_later_copy_does_not_emit_disagree() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[
            rec(RUN, 1, 1, ""),
            rec(RUN, 1, 1, ",\"body\":\"kept-from-second\""),
            rec(RUN, 1, 1, ",\"body\":\"kept-from-second\""),
        ]),
    );
    let l = load_receipts(&fs, &env, &LoadOptions::default()).unwrap();
    let b = bundle(&l, RUN);
    dump("agreeing-later", b, 1);
    assert_eq!(b.records[0].value["body"], "kept-from-second");
    assert_eq!(b.records[0].line, 1);
    assert!(
        b.defects
            .iter()
            .all(|d| d.code != DefectCode::CopiesDisagree)
    );
}
