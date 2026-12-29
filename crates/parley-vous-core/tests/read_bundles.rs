//! Bundles: the lines of one run, folded (spec §1.3, §5, §5.4, §8), through the in-memory ports.
//! Oracle: the spec and the TypeScript reader's rows RD-2b, RD-5, RD-6, RD-8a, RD-11a, RD-13,
//! RD-23, RD-30d, RD-31 and #197, #203 (`docs/topics/parley-read/test-plan.md`).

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
use parley_vous_core::port::{Access, Filesystem, FsErrorKind};
use parley_vous_core::read::{
    Bundle, DefectCode, Load, LoadOptions, LocateOptions, SidecarState, Where,
};
use read_common::{RECEIPTS, RUN, RUN2, lines, ok_end, put, rec, result, transform, world};
use read_local_user::load_receipts;

fn world_with_home() -> (MemoryFilesystem, MemoryEnvironment) {
    let (fs, mut env) = world();
    env.set_home_dir(Some("/home/u"));
    (fs, env)
}

fn load(fs: &MemoryFilesystem, env: &MemoryEnvironment) -> Load {
    load_receipts(fs, env, &LoadOptions::default()).unwrap()
}

fn bundle<'a>(l: &'a Load, run: &str) -> &'a Bundle {
    l.bundles
        .iter()
        .find(|b| b.run == run)
        .unwrap_or_else(|| panic!("no bundle {run}"))
}

fn seqs(b: &Bundle) -> Vec<u64> {
    b.records.iter().map(|r| r.seq).collect()
}

/// The defects of a bundle except the verdicts on a record's contract (`record.*`), which these
/// tests are not about.
fn codes(b: &Bundle) -> Vec<DefectCode> {
    b.defects
        .iter()
        .map(|d| d.code)
        .filter(|c| {
            !matches!(
                c,
                DefectCode::RecordInvalid
                    | DefectCode::RecordUnknownPair
                    | DefectCode::RecordUndecided
            )
        })
        .collect()
}

// ---- RD-2b, RD-5, RD-6, RD-11a -------------------------------------------------------------------

#[test]
fn rd_2b_records_written_out_of_seq_order_come_back_ascending() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 3, 1, ""), rec(RUN, 1, 1, ""), rec(RUN, 2, 1, "")]),
    );
    assert_eq!(seqs(bundle(&load(&fs, &env), RUN)), vec![1, 2, 3]);
}

#[test]
fn rd_5a_an_end_with_no_newline_is_not_a_record_and_the_bundle_is_not_terminated() {
    let (mut fs, env) = world_with_home();
    let mut bytes = lines(&[rec(RUN, 1, 1, "")]);
    bytes.extend_from_slice(ok_end(RUN, 2).as_bytes());
    put(&mut fs, &format!("{RECEIPTS}/{RUN}.jsonl"), &bytes);
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert_eq!((seqs(b), b.terminated), (vec![1], false));
    assert_eq!(codes(b), vec![DefectCode::Unterminated]);
}

#[test]
fn rd_5b_the_same_file_with_its_newline_has_the_end_as_its_last_record_and_is_terminated() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), ok_end(RUN, 2)]),
    );
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert_eq!((seqs(b), b.terminated), (vec![1, 2], true));
    assert_eq!(b.records[1].event.as_deref(), Some("end"));
}

#[test]
fn rd_11a_a_quarantined_end_is_no_end_no_record_and_a_defect_of_the_bundle() {
    let (mut fs, env) = world_with_home();
    let bad = ok_end(RUN, 2).replace("\"t\":1", "\"t\":1.5"); // invalid text: quarantined, never a record
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), bad]),
    );
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert_eq!((seqs(b), b.terminated), (vec![1], false));
    assert_eq!(codes(b), vec![DefectCode::Quarantined]);
    assert_eq!(l.quarantined.len(), 1);
}

#[test]
fn rd_6a_two_runs_in_one_file_are_two_bundles_each_with_its_own_records() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/all.jsonl"),
        &lines(&[rec(RUN2, 1, 1, ""), rec(RUN, 1, 1, ""), rec(RUN2, 2, 1, "")]),
    );
    let l = load(&fs, &env);
    assert_eq!(
        l.bundles
            .iter()
            .map(|b| (b.run.as_str(), seqs(b)))
            .collect::<Vec<_>>(),
        vec![(RUN, vec![1]), (RUN2, vec![1, 2])]
    );
}

#[test]
fn rd_6b_the_same_line_twice_is_one_record_with_two_copies() {
    let (mut fs, env) = world_with_home();
    let line = rec(RUN, 1, 1, ",\"a\":1");
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[line.clone(), line]),
    );
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert_eq!(
        (b.records.len(), b.records[0].copies, b.duplicates),
        (1, 2, 1)
    );
    assert_eq!(codes(b), vec![]);
}

#[test]
fn rd_6c_a_copy_may_carry_a_field_another_omits_and_a_disagreement_is_a_defect() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[
            rec(RUN, 1, 1, ""),
            rec(RUN, 1, 1, ",\"detail\":\"fuller\""),
            rec(RUN, 2, 5, ""),
            rec(RUN, 2, 6, ""),
        ]),
    );
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert_eq!(b.records[0].value["detail"], "fuller");
    assert_eq!(b.records[1].t, Some(5), "the first copy's value stands");
    let [d] = b.defects.as_slice() else {
        panic!("{:?}", b.defects)
    };
    assert_eq!(
        (d.code, d.section, d.run.as_deref(), d.line),
        (DefectCode::CopiesDisagree, "§1.3", Some(RUN), 4)
    );
    assert!(
        d.problem.contains("seq 2") && d.problem.contains('t'),
        "{}",
        d.problem
    );
}

#[test]
fn a_field_first_supplied_by_a_later_copy_keeps_that_copy_as_its_source() {
    // Spec §1.3: a later copy adds the fields it alone carries, and a disagreement names
    // what each copy stated and which copy stands. The standing value of a field the first
    // copy omitted came from the copy that supplied it, not from the first copy's line.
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
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert_eq!(b.records[0].value["body"], "kept-from-second");
    assert_eq!(
        b.records[0].line, 1,
        "the record keeps the first copy's line"
    );
    let [d] = b.defects.as_slice() else {
        panic!("{:?}", b.defects)
    };
    assert_eq!(
        (d.code, d.section, d.run.as_deref()),
        (DefectCode::CopiesDisagree, "§1.3", Some(RUN))
    );
    let stood = format!("the copy at line 2 of {path} stands and states \"kept-from-second\"");
    let ignored = "the copy at line 3 states \"later-conflict\"";
    assert!(d.problem.contains(&stood), "{}", d.problem);
    assert!(d.problem.contains(ignored), "{}", d.problem);
    assert!(
        !d.problem.contains("line 1 of")
            || !d.problem.contains("stands and states \"kept-from-second\""),
        "the first copy did not state the retained body: {}",
        d.problem
    );
}

#[test]
fn copies_agree_when_they_state_one_value_however_it_is_written() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[
            rec(RUN, 1, 1, ",\"n\":100,\"o\":{\"a\":1,\"b\":[1.0,2]}"),
            rec(RUN, 1, 1, ",\"o\":{\"b\":[1,2.00],\"a\":1e0},\"n\":1e2"),
        ]),
    );
    let l = load(&fs, &env);
    assert_eq!(codes(bundle(&l, RUN)), vec![]);
    // Values that differ by a digit are a disagreement, however many digits there are.
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN2}.jsonl"),
        &lines(&[
            rec(RUN2, 1, 1, ",\"n\":9007199254740993"),
            rec(RUN2, 1, 1, ",\"n\":9007199254740992"),
        ]),
    );
    assert_eq!(
        codes(bundle(&load(&fs, &env), RUN2)),
        vec![DefectCode::CopiesDisagree]
    );
}

#[test]
fn rd_6d_the_same_run_in_both_locations_is_one_bundle_naming_both_and_no_record_twice() {
    let (mut fs, env) = world_with_home();
    let key = "0c9a453fad615c83";
    let state = format!("/home/u/.local/state/parley-vous/{key}/receipts");
    let body = lines(&[rec(RUN, 1, 1, ""), rec(RUN, 2, 1, "")]);
    put(&mut fs, &format!("{RECEIPTS}/{RUN}.jsonl"), &body);
    put(&mut fs, &format!("{state}/{RUN}.jsonl"), &body);
    let l = load(&fs, &env);
    assert_eq!(l.bundles.len(), 1);
    let b = &l.bundles[0];
    assert_eq!(
        b.sources.iter().map(|s| s.kind).collect::<Vec<_>>(),
        vec![Where::Repo, Where::State]
    );
    assert_eq!(
        (seqs(b), b.records[0].copies, b.duplicates),
        (vec![1, 2], 2, 2)
    );
}

// ---- held-back lines, attribution (#197, #198, #188) ----------------------------------------------

fn deep(n_prefix: &str, levels: usize) -> String {
    format!(
        "{{{n_prefix}\"x\":{}{}}}",
        "[".repeat(levels - 1),
        "]".repeat(levels - 1)
    )
}

#[test]
fn flyingrobots_parley_vous_197_a_held_back_line_naming_no_run_is_every_run_of_its_files_defect() {
    let (mut fs, env) = world_with_home();
    let nameless = deep("\"event\":\"x\",", 128);
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), rec(RUN2, 1, 1, ""), nameless]),
    );
    let l = load(&fs, &env);
    for run in [RUN, RUN2] {
        let b = bundle(&l, run);
        assert_eq!(codes(b), vec![DefectCode::BeyondReaderLimit], "{run}");
        assert!(b.records.iter().all(|r| r.run_held_back), "{run}");
    }
}

#[test]
fn a_line_that_names_a_run_is_that_bundles_defect_though_its_file_holds_no_other_line_of_it() {
    let (mut fs, env) = world_with_home();
    let held = deep(
        &format!("\"event\":\"x\",\"t\":1,\"seq\":9,\"run\":\"{RUN2}\","),
        128,
    );
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), held]),
    );
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN2}.jsonl"),
        &lines(&[rec(RUN2, 1, 1, "")]),
    );
    let l = load(&fs, &env);
    assert_eq!(codes(bundle(&l, RUN2)), vec![DefectCode::BeyondReaderLimit]);
    assert_eq!(codes(bundle(&l, RUN)), vec![]);
}

#[test]
fn flyingrobots_parley_vous_188_two_copies_of_a_record_at_the_depth_limit_fold_and_a_deeper_one_is_held_back()
 {
    let (mut fs, env) = world_with_home();
    let at = |t: u32| {
        deep(
            &format!("\"event\":\"x\",\"t\":{t},\"seq\":4,\"run\":\"{RUN}\","),
            127,
        )
    };
    let past = deep(
        &format!("\"event\":\"x\",\"t\":1,\"seq\":5,\"run\":\"{RUN}\","),
        128,
    );
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[at(1), at(1), past]),
    );
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert_eq!((seqs(b), b.records[0].copies), (vec![4], 2));
    assert_eq!(codes(b), vec![DefectCode::BeyondReaderLimit]);
}

#[test]
fn a_line_quarantined_for_a_seq_above_two_to_the_53_is_a_missing_line_a_fold_refuses_but_the_run_is_readable()
 {
    // Owner's ruling (2026-12-02): the run carries the defect and a fold refuses it, because a
    // line is missing from its sequence; its other records stay readable; never held back whole.
    let (mut fs, env) = world_with_home();
    let big = ok_end(RUN, 1).replace("\"seq\":1", "\"seq\":9007199254740992");
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), big]),
    );
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert_eq!(codes(b), vec![DefectCode::Quarantined]);
    assert_eq!(b.defects[0].run.as_deref(), Some(RUN));
    assert_eq!((b.records.len(), b.foldable()), (1, false));
    assert!(
        b.records.iter().all(|r| !r.run_held_back),
        "never held back whole"
    );
    let [r] = b.fold_refusals.as_slice() else {
        panic!("{:?}", b.fold_refusals)
    };
    assert_eq!((r.code, r.line), (DefectCode::Quarantined, 2));
}

#[test]
fn a_clean_run_is_foldable_and_a_blank_line_or_a_disagreement_alone_does_not_refuse() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[
            rec(RUN, 1, 1, ""),
            String::new(),
            rec(RUN, 2, 1, ""),
            rec(RUN, 2, 9, ""),
        ]),
    );
    let b = load(&fs, &env).bundles.remove(0);
    assert_eq!(
        codes(&b),
        vec![DefectCode::Blank, DefectCode::CopiesDisagree]
    );
    assert!(
        b.foldable(),
        "a blank line holds no event, so none is missing; copies that disagree are a different defect"
    );
}

#[test]
fn every_kind_of_quarantined_line_makes_the_run_unfoldable() {
    let cases: [(&str, DefectCode); 4] = [
        ("stray text", DefectCode::Quarantined),
        (
            "{\"event\":\"x\",\"t\":1.5,\"seq\":9,\"run\":\"01M81NYC9E28S33150VJB00001\"}",
            DefectCode::Quarantined,
        ),
        ("{\"event\":\"x\"}", DefectCode::NoEnvelope),
        (
            "{\"event\":\"x\",\"t\":1,\"seq\":9,\"run\":\"01M81NYC9E28S33150VJB00001\"",
            DefectCode::Unterminated,
        ),
    ];
    for (text, code) in cases {
        let (mut fs, env) = world_with_home();
        let mut bytes = lines(&[rec(RUN, 1, 1, "")]);
        bytes.extend_from_slice(text.as_bytes());
        if code != DefectCode::Unterminated {
            bytes.push(b'\n');
        }
        put(&mut fs, &format!("{RECEIPTS}/{RUN}.jsonl"), &bytes);
        let b = load(&fs, &env).bundles.remove(0);
        assert_eq!(
            (
                b.foldable(),
                b.fold_refusals.iter().map(|r| r.code).collect::<Vec<_>>()
            ),
            (false, vec![code]),
            "{text}"
        );
        assert_eq!(b.records.len(), 1, "{text}: the records stay readable");
    }
}

#[test]
fn a_held_back_line_refuses_the_fold_of_every_run_it_could_belong_to() {
    let (mut fs, env) = world_with_home();
    let nameless = deep("\"event\":\"x\",", 128);
    put(
        &mut fs,
        &format!("{RECEIPTS}/all.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), rec(RUN2, 1, 1, ""), nameless]),
    );
    let l = load(&fs, &env);
    for run in [RUN, RUN2] {
        let b = bundle(&l, run);
        assert_eq!(
            (b.foldable(), b.fold_refusals[0].code),
            (false, DefectCode::BeyondReaderLimit),
            "{run}"
        );
    }
}

#[test]
fn a_quarantined_line_that_names_another_run_refuses_that_runs_fold_not_its_files() {
    let (mut fs, env) = world_with_home();
    let stray = format!("{{\"event\":\"x\",\"t\":1,\"seq\":9,\"run\":\"{RUN2}\",\"a\":1,\"a\":2}}");
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), stray]),
    );
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN2}.jsonl"),
        &lines(&[rec(RUN2, 1, 1, "")]),
    );
    let l = load(&fs, &env);
    assert_eq!(
        (bundle(&l, RUN).foldable(), bundle(&l, RUN2).foldable()),
        (true, false)
    );
}

// ---- sidecars (RD-8a, RD-31, #203) ----------------------------------------------------------------

fn sidecar_event(run: &str, seq: u32, source: u32, path: &str, stored: &[u8]) -> String {
    format!(
        "{{\"event\":\"sidecar\",\"t\":1,\"seq\":{seq},\"run\":\"{run}\",\"producer\":{{\"tool\":\"t\",\"v\":\"0.1.0\",\"hostname\":\"localhost\"}},\"source\":{source},\"path\":\"{path}\",\"bytes\":{},\"sha256\":\"{}\",\"_schema\":{{\"id\":\"parley-vous.sidecar\",\"version\":\"1.0.0\"}}}}",
        stored.len(),
        sha256_hex(stored)
    )
}

fn with_sidecar(stored: &[u8], path: &str) -> (MemoryFilesystem, MemoryEnvironment) {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), sidecar_event(RUN, 3, 2, path, stored)]),
    );
    if !path.contains("..") && !path.starts_with('/') && path != "." {
        put(&mut fs, &format!("{RECEIPTS}/{path}"), stored);
    }
    (fs, env)
}

const STORED: &[u8] = b"{\"event\":\"x\",\"t\":2,\"seq\":2,\"run\":\"01M81NYC9E28S33150VJB00001\",\"big\":\"payload\"}\n";

#[test]
fn rd_8a_an_intact_sidecar_returns_the_record_it_holds_at_its_source_and_the_event_too() {
    let (fs, env) = with_sidecar(STORED, "r/2.json");
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert_eq!(seqs(b), vec![1, 2, 3]);
    assert_eq!(
        (
            b.records[1].from_sidecar,
            b.records[1].value["big"].as_str()
        ),
        (true, Some("payload"))
    );
    assert_eq!(b.records[2].event.as_deref(), Some("sidecar"));
    let [s] = b.sidecars.as_slice() else { panic!() };
    assert_eq!(
        (s.state, s.source, s.seq),
        (SidecarState::Intact, Some(2), 3)
    );
    assert_eq!(
        s.actual,
        Some((u64::try_from(STORED.len()).unwrap(), sha256_hex(STORED)))
    );
    assert_eq!(codes(b), vec![]);
}

#[test]
fn rd_31c_a_missing_sidecar_is_a_defect_with_its_state_and_loses_nothing_else() {
    let (mut fs, env) = with_sidecar(STORED, "r/2.json");
    fs.remove_file(&format!("{RECEIPTS}/r/2.json")).unwrap();
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert_eq!(seqs(b), vec![1, 3]);
    assert_eq!(b.sidecars[0].state, SidecarState::Missing);
    let [d] = b.defects.as_slice() else { panic!() };
    assert_eq!(
        (d.code, d.section, d.seq, d.run.as_deref()),
        (DefectCode::SidecarMissing, "§5", Some(2), Some(RUN))
    );
}

#[test]
fn rd_31d_a_sidecar_that_does_not_match_its_digest_or_length_is_not_restored() {
    let (mut fs, env) = with_sidecar(STORED, "r/2.json");
    fs.remove_file(&format!("{RECEIPTS}/r/2.json")).unwrap();
    let mut edited = STORED.to_vec();
    edited[20] = b'Z';
    put(&mut fs, &format!("{RECEIPTS}/r/2.json"), &edited);
    let b = load(&fs, &env).bundles.remove(0);
    let s = &b.sidecars[0];
    assert_eq!(s.state, SidecarState::DigestMismatch);
    assert_eq!(s.actual.as_ref().unwrap().1, sha256_hex(&edited));
    assert_eq!(
        (seqs(&b), codes(&b)),
        (vec![1, 3], vec![DefectCode::SidecarDigestMismatch])
    );
    // The digest matches and the declared length does not.
    let (fs, env) = {
        let (mut fs, env) = world_with_home();
        let event = sidecar_event(RUN, 3, 2, "r/2.json", STORED)
            .replace(&format!("\"bytes\":{}", STORED.len()), "\"bytes\":5");
        put(
            &mut fs,
            &format!("{RECEIPTS}/{RUN}.jsonl"),
            &lines(&[rec(RUN, 1, 1, ""), event]),
        );
        put(&mut fs, &format!("{RECEIPTS}/r/2.json"), STORED);
        (fs, env)
    };
    let b = load(&fs, &env).bundles.remove(0);
    assert_eq!(
        (b.sidecars[0].state, codes(&b)),
        (
            SidecarState::BytesMismatch,
            vec![DefectCode::SidecarBytesMismatch]
        )
    );
}

#[test]
fn a_sidecar_path_that_is_absolute_or_leaves_the_receipts_directory_is_never_read() {
    for path in [
        "../escape.json",
        "/etc/escape.json",
        "r/../../escape.json",
        ".",
    ] {
        let (mut fs, env) = with_sidecar(STORED, path);
        put(&mut fs, "/work/.parley-vous/escape.json", STORED);
        put(&mut fs, "/etc/escape.json", STORED);
        // Reading anything would fail: the path must not reach the port.
        fs.inject(
            Op::Read,
            Paths::Under("/"),
            Fault::Refuse(FsErrorKind::Other, "must not read".to_owned()),
            0,
            None,
        )
        .unwrap();
        let b = load(&fs, &env).bundles.remove(0);
        assert_eq!(b.sidecars[0].state, SidecarState::EscapesBundle, "{path}");
        assert_eq!(
            (b.sidecars[0].resolved.clone(), seqs(&b), codes(&b)),
            (None, vec![1, 3], vec![DefectCode::SidecarEscapesBundle]),
            "{path}"
        );
    }
}

#[test]
fn a_sidecar_event_that_names_no_source_path_bytes_or_digest_is_unreadable() {
    let (mut fs, env) = world_with_home();
    let bad = format!(
        "{{\"event\":\"sidecar\",\"t\":1,\"seq\":3,\"run\":\"{RUN}\",\"path\":\"r/2.json\",\"_schema\":{{\"id\":\"parley-vous.sidecar\",\"version\":\"1.0.0\"}}}}"
    );
    put(&mut fs, &format!("{RECEIPTS}/{RUN}.jsonl"), &lines(&[bad]));
    let b = load(&fs, &env).bundles.remove(0);
    assert_eq!(
        (b.sidecars[0].state, codes(&b)),
        (
            SidecarState::Unreadable,
            vec![DefectCode::SidecarUnreadable]
        )
    );
}

#[test]
fn a_sidecar_file_the_port_cannot_read_is_unreadable_not_missing() {
    let (mut fs, env) = with_sidecar(STORED, "r/2.json");
    fs.inject(
        Op::Read,
        Paths::Exactly(&format!("{RECEIPTS}/r/2.json")),
        Fault::Refuse(FsErrorKind::Other, "denied".to_owned()),
        0,
        None,
    )
    .unwrap();
    let b = load(&fs, &env).bundles.remove(0);
    assert_eq!(
        (b.sidecars[0].state, codes(&b)),
        (
            SidecarState::Unreadable,
            vec![DefectCode::SidecarUnreadable]
        )
    );
    assert!(
        !b.defects[0].problem.contains("denied"),
        "the port's message is not in the text"
    );
}

#[test]
fn flyingrobots_parley_vous_203_a_sidecar_that_is_not_one_object_is_unparseable_whatever_numbers_it_holds()
 {
    for stored in [
        &b"[1, 0.1000000000000000055]"[..],
        b"3",
        b"not json",
        b"{\"a\":1,\"a\":2}",
        b"\xff\xfe",
        b"",
        b"{\"a\":1} {\"b\":2}",
    ] {
        let (fs, env) = with_sidecar(stored, "r/2.json");
        let b = load(&fs, &env).bundles.remove(0);
        assert_eq!(
            (b.sidecars[0].state, seqs(&b)),
            (SidecarState::Unparseable, vec![1, 3]),
            "{stored:?}"
        );
        assert_eq!(codes(&b), vec![DefectCode::SidecarUnparseable]);
    }
    // An object holding a number a double cannot hold is restored with its digits: the core holds
    // numbers as text, so there is nothing to refuse.
    let stored = b"{\"event\":\"x\",\"t\":2,\"seq\":2,\"run\":\"01M81NYC9E28S33150VJB00001\",\"v\":0.1000000000000000055}";
    let (fs, env) = with_sidecar(stored, "r/2.json");
    let b = load(&fs, &env).bundles.remove(0);
    assert_eq!(b.sidecars[0].state, SidecarState::Intact);
    assert_eq!(b.records[1].value["v"].to_string(), "0.1000000000000000055");
}

#[test]
fn rd_31e_with_resolution_off_a_sidecar_is_unchecked_nothing_is_read_and_nothing_is_a_defect() {
    let (mut fs, env) = with_sidecar(STORED, "r/2.json");
    fs.inject(
        Op::Read,
        Paths::Under("/"),
        Fault::Refuse(FsErrorKind::Other, "must not read".to_owned()),
        0,
        None,
    )
    .unwrap();
    let opts = LoadOptions {
        sidecars: false,
        ..LoadOptions::default()
    };
    let b = load_receipts(&fs, &env, &opts).unwrap().bundles.remove(0);
    assert_eq!(
        (b.sidecars[0].state, seqs(&b), codes(&b)),
        (SidecarState::Unchecked, vec![1, 3], vec![])
    );
    let expected = format!("{RECEIPTS}/r/2.json");
    assert_eq!(b.sidecars[0].resolved.as_deref(), Some(expected.as_str()));
}

#[test]
fn sidecar_opt_out_skips_validation_and_never_holds_a_fold() {
    let missing_meta = format!(
        "{{\"event\":\"sidecar\",\"t\":1,\"seq\":4,\"run\":\"{RUN}\",\"producer\":{{\"tool\":\"t\",\"v\":\"0.1.0\",\"hostname\":\"localhost\"}},\"source\":2,\"_schema\":{{\"id\":\"parley-vous.sidecar\",\"version\":\"1.0.0\"}}}}"
    );
    let missing_digest = format!(
        "{{\"event\":\"sidecar\",\"t\":1,\"seq\":5,\"run\":\"{RUN}\",\"producer\":{{\"tool\":\"t\",\"v\":\"0.1.0\",\"hostname\":\"localhost\"}},\"source\":2,\"path\":\"r/5.json\",\"_schema\":{{\"id\":\"parley-vous.sidecar\",\"version\":\"1.0.0\"}}}}"
    );
    let self_ref = sidecar_event(RUN, 6, 6, "r/6.json", STORED);
    let escaping = sidecar_event(RUN, 3, 2, "../x.json", STORED);

    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[
            rec(RUN, 1, 1, ""),
            escaping,
            missing_meta,
            missing_digest,
            self_ref,
        ]),
    );
    let opts = LoadOptions {
        sidecars: false,
        ..LoadOptions::default()
    };
    let mut read_blocked = fs.clone();
    read_blocked
        .inject(
            Op::Read,
            Paths::Under("/"),
            Fault::Refuse(FsErrorKind::Other, "must not read".to_owned()),
            0,
            None,
        )
        .unwrap();
    let disabled = load_receipts(&read_blocked, &env, &opts)
        .unwrap()
        .bundles
        .remove(0);
    assert_eq!(codes(&disabled), vec![]);
    assert!(disabled.foldable());
    let expected_5 = format!("{RECEIPTS}/r/5.json");
    let expected_6 = format!("{RECEIPTS}/r/6.json");
    assert_eq!(
        disabled
            .sidecars
            .iter()
            .map(|s| (s.seq, s.state, s.resolved.as_deref()))
            .collect::<Vec<_>>(),
        vec![
            (3, SidecarState::Unchecked, None),
            (4, SidecarState::Unchecked, None),
            (5, SidecarState::Unchecked, Some(expected_5.as_str())),
            (6, SidecarState::Unchecked, Some(expected_6.as_str())),
        ]
    );

    // Enabled mode retains strict validation for all of the same events.
    let enabled = load(&fs, &env).bundles.remove(0);
    assert!(!enabled.foldable());
    assert_eq!(
        enabled
            .sidecars
            .iter()
            .map(|s| (s.seq, s.state))
            .collect::<Vec<_>>(),
        vec![
            (3, SidecarState::EscapesBundle),
            (4, SidecarState::Unreadable),
            (5, SidecarState::Unreadable),
            (6, SidecarState::WrongRecord),
        ]
    );
}

#[test]
fn a_restored_record_folds_with_a_copy_at_its_source_seq() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[
            rec(RUN, 2, 2, ",\"small\":1"),
            sidecar_event(RUN, 3, 2, "r/2.json", STORED),
        ]),
    );
    put(&mut fs, &format!("{RECEIPTS}/r/2.json"), STORED);
    let b = load(&fs, &env).bundles.remove(0);
    assert_eq!(
        (
            b.records[0].copies,
            b.records[0].from_sidecar,
            b.records[0].value["big"].as_str()
        ),
        (2, true, Some("payload"))
    );
}

// ---- history copies (RD-23, RD-30d) ---------------------------------------------------------------

const SHA_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const SHA_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn with_history(
    receipt: &[String],
    segments: &[(&str, Vec<String>)],
) -> (MemoryFilesystem, MemoryEnvironment, LoadOptions) {
    let (mut fs, env) = world_with_home();
    if !receipt.is_empty() {
        put(&mut fs, &format!("{RECEIPTS}/{RUN}.jsonl"), &lines(receipt));
    }
    let mut history = Vec::new();
    for (name, ls) in segments {
        put(&mut fs, &format!("/work/h/{name}"), &lines(ls));
        history.push(format!("h/{name}"));
    }
    let opts = LoadOptions {
        locate: LocateOptions {
            history,
            ..LocateOptions::default()
        },
        ..LoadOptions::default()
    };
    (fs, env, opts)
}

fn whole() -> Vec<String> {
    vec![
        rec(RUN, 1, 1, ",\"body\":\"full one\""),
        rec(RUN, 2, 2, ",\"body\":\"full two\""),
        rec(RUN, 3, 3, ",\"body\":\"full three\""),
    ]
}

#[test]
fn rd_23a_the_receipts_bodies_win_over_a_projected_copy_and_the_note_lists_superseded_and_withheld()
{
    let projected = vec![
        transform(RUN, 9, "narrow", SHA_A),
        rec(RUN, 1, 1, ",\"body\":\"narrowed\""),
        rec(RUN, 3, 3, ",\"body\":\"full three\""),
    ];
    let (fs, env, opts) = with_history(&whole(), &[("2026-12-01.jsonl", projected)]);
    let l = load_receipts(&fs, &env, &opts).unwrap();
    let b = bundle(&l, RUN);
    assert_eq!(
        b.records
            .iter()
            .map(|r| r.value["body"].as_str().unwrap_or("-"))
            .collect::<Vec<_>>(),
        vec!["full one", "full two", "full three", "-"]
    );
    let [p] = b.projections.as_slice() else {
        panic!("{:?}", b.projections)
    };
    assert_eq!(
        (p.name.as_str(), p.sha256.as_str(), p.seq, p.kind, p.sole),
        ("narrow", SHA_A, 9, Where::History, false)
    );
    assert_eq!(
        (p.superseded.clone(), p.withheld.clone()),
        (vec![1], vec![2])
    );
    assert_eq!(codes(b), vec![]);
    // The transform line is a record of its own, marked projected.
    let t = b.records.iter().find(|r| r.seq == 9).unwrap();
    assert_eq!(
        (t.projected, t.projected_by.clone()),
        (true, vec!["narrow".to_owned()])
    );
    assert!(!b.records[0].projected);
}

#[test]
fn rd_23b_an_identical_projected_copy_dedupes_and_supersedes_nothing() {
    let copy = vec![
        transform(RUN, 9, "id", SHA_A),
        whole()[0].clone(),
        whole()[1].clone(),
        whole()[2].clone(),
    ];
    let (fs, env, opts) = with_history(&whole(), &[("a.jsonl", copy)]);
    let b = load_receipts(&fs, &env, &opts).unwrap().bundles.remove(0);
    assert_eq!(
        b.records.iter().map(|r| r.copies).collect::<Vec<_>>(),
        vec![2, 2, 2, 1]
    );
    assert_eq!(
        (
            b.projections[0].superseded.clone(),
            b.projections[0].withheld.clone()
        ),
        (vec![], vec![])
    );
    // With no transform line there is no note at all.
    let plain = whole();
    let (fs, env, opts) = with_history(&whole(), &[("a.jsonl", plain)]);
    let b = load_receipts(&fs, &env, &opts).unwrap().bundles.remove(0);
    assert_eq!(
        (
            b.records.iter().map(|r| r.copies).collect::<Vec<_>>(),
            b.projections.len()
        ),
        (vec![2, 2, 2], 0)
    );
}

#[test]
fn rd_23d_a_copy_that_is_only_on_the_stream_is_returned_and_marked_projected_and_sole() {
    let only = vec![
        transform(RUN, 9, "narrow", SHA_A),
        rec(RUN, 1, 1, ",\"body\":\"narrowed\""),
    ];
    let (fs, env, opts) = with_history(&[], &[("a.jsonl", only)]);
    let l = load_receipts(&fs, &env, &opts).unwrap();
    let b = bundle(&l, RUN);
    assert_eq!(
        b.records
            .iter()
            .map(|r| (r.seq, r.projected))
            .collect::<Vec<_>>(),
        vec![(1, true), (9, true)]
    );
    assert!(b.projections[0].sole);
    assert_eq!(
        b.sources.iter().map(|s| s.kind).collect::<Vec<_>>(),
        vec![Where::History]
    );
}

#[test]
fn rd_23e_two_projections_disagree_as_projections_not_as_a_writers_copies() {
    let a = vec![
        transform(RUN, 9, "a", SHA_A),
        rec(RUN, 1, 1, ",\"body\":\"from a\""),
    ];
    let b = vec![
        transform(RUN, 9, "b", SHA_B),
        rec(RUN, 1, 1, ",\"body\":\"from b\""),
    ];
    let (fs, env, opts) = with_history(&[], &[("1.jsonl", a), ("2.jsonl", b)]);
    let l = load_receipts(&fs, &env, &opts).unwrap();
    let bun = bundle(&l, RUN);
    assert_eq!(
        bun.projections
            .iter()
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>(),
        vec!["a", "b"]
    );
    assert!(
        bun.defects
            .iter()
            .all(|d| d.code == DefectCode::CopiesProjectedDisagree),
        "{:?}",
        codes(bun)
    );
    assert!(
        bun.defects
            .iter()
            .any(|d| d.section == "§8" && d.problem.contains("body"))
    );
    assert_eq!(
        bun.records
            .iter()
            .find(|r| r.seq == 1)
            .unwrap()
            .projected_by,
        vec!["a".to_owned(), "b".to_owned()]
    );
}

#[test]
fn rd_23f_the_least_projected_copy_wins_whichever_file_was_read_first() {
    let projected = vec![
        transform(RUN, 9, "narrow", SHA_A),
        rec(RUN, 1, 1, ",\"body\":\"narrowed\""),
    ];
    let (fs, env, opts) =
        with_history(&[], &[("1.jsonl", projected.clone()), ("2.jsonl", whole())]);
    let (fs2, env2, opts2) = with_history(&[], &[("1.jsonl", whole()), ("2.jsonl", projected)]);
    let a = load_receipts(&fs, &env, &opts).unwrap();
    let b = load_receipts(&fs2, &env2, &opts2).unwrap();
    let body = |l: &Load| {
        bundle(l, RUN)
            .records
            .iter()
            .map(|r| r.value["body"].as_str().unwrap_or("-").to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(body(&a), body(&b));
    assert_eq!(body(&a)[0], "full one");
}

#[test]
fn rd_23g_a_transform_line_names_a_run_so_other_runs_in_the_segment_are_unaffected() {
    let seg = vec![
        transform(RUN, 9, "narrow", SHA_A),
        rec(RUN, 1, 1, ",\"body\":\"narrowed\""),
        rec(RUN2, 1, 1, ",\"body\":\"whole\""),
    ];
    let (fs, env, opts) = with_history(&[], &[("a.jsonl", seg)]);
    let l = load_receipts(&fs, &env, &opts).unwrap();
    assert_eq!(
        (
            bundle(&l, RUN).projections.len(),
            bundle(&l, RUN2).projections.len()
        ),
        (1, 0)
    );
    assert!(!bundle(&l, RUN2).records[0].projected);
}

#[test]
fn rd_23j_a_projected_copy_that_changes_the_envelope_is_still_a_disagreement() {
    let projected = vec![
        transform(RUN, 9, "narrow", SHA_A),
        rec(RUN, 1, 99, ",\"body\":\"narrowed\""),
    ];
    let (fs, env, opts) = with_history(&whole(), &[("a.jsonl", projected)]);
    let b = load_receipts(&fs, &env, &opts).unwrap().bundles.remove(0);
    assert_eq!(b.records[0].t, Some(1));
    assert_eq!(b.records[0].value["body"], "full one");
    let [d] = b.defects.as_slice() else {
        panic!("{:?}", b.defects)
    };
    assert_eq!((d.code, d.section), (DefectCode::CopiesDisagree, "§1.3"));
    assert!(d.problem.contains('t'), "{}", d.problem);
    assert_eq!(b.projections[0].superseded, vec![1]);
}

#[test]
fn rd_23i_a_history_segment_that_cannot_be_read_is_a_loose_defect_and_the_receipts_still_load() {
    let (mut fs, env, mut opts) = with_history(&whole(), &[]);
    opts.locate.history = vec!["h/missing.jsonl".to_owned()];
    fs.create_dir_all("/work/h", Access::Default).unwrap();
    let l = load_receipts(&fs, &env, &opts).unwrap();
    assert_eq!(bundle(&l, RUN).records.len(), 3);
    assert_eq!(
        l.defects
            .iter()
            .map(|d| (d.code, d.section))
            .collect::<Vec<_>>(),
        vec![(DefectCode::HistoryUnreadable, "§8")]
    );
}

#[test]
fn rd_30d_a_run_whose_only_copy_is_in_a_named_segment_is_found_with_it_and_not_without() {
    let (fs, env, opts) = with_history(&[], &[("a.jsonl", whole())]);
    assert_eq!(
        bundle(&load_receipts(&fs, &env, &opts).unwrap(), RUN)
            .records
            .len(),
        3
    );
    assert_eq!(load(&fs, &env).bundles.len(), 0);
}

// ---- the load ---------------------------------------------------------------------------------------

#[test]
fn a_receipt_that_cannot_be_read_is_a_loose_defect_and_the_other_bundles_load() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, "")]),
    );
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN2}.jsonl"),
        &lines(&[rec(RUN2, 1, 1, "")]),
    );
    fs.inject(
        Op::ReadAt,
        Paths::Exactly(&format!("{RECEIPTS}/{RUN}.jsonl")),
        Fault::Refuse(FsErrorKind::Other, "denied".to_owned()),
        0,
        None,
    )
    .unwrap();
    let l = load(&fs, &env);
    assert_eq!(
        l.bundles.iter().map(|b| b.run.as_str()).collect::<Vec<_>>(),
        vec![RUN2]
    );
    assert_eq!(
        l.defects
            .iter()
            .map(|d| (d.code, d.run.clone()))
            .collect::<Vec<_>>(),
        vec![(DefectCode::ReceiptUnreadable, Some(RUN.to_owned()))]
    );
}

#[test]
fn rd_13a_a_thousand_small_receipts_load_in_one_pass() {
    let (mut fs, env) = world_with_home();
    for i in 0..1000 {
        let run = format!("01M81NYC9E28S33150V{i:07}");
        let ls: Vec<String> = (1..=6).map(|s| rec(&run, s, 1, "")).collect();
        put(&mut fs, &format!("{RECEIPTS}/{run}.jsonl"), &lines(&ls));
    }
    let l = load(&fs, &env);
    assert_eq!(
        (
            l.bundles.len(),
            l.bundles.iter().map(|b| b.records.len()).sum::<usize>(),
            l.quarantined.len()
        ),
        (1000, 6000, 0)
    );
}

#[test]
fn result_lines_of_a_tool_fold_like_any_other() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[result(RUN, 1, "1"), result(RUN, 1, "1.0")]),
    );
    assert_eq!(codes(&load(&fs, &env).bundles[0]), vec![]);
}

// ---- review of PR 261: numbers, shapes ------------------------------------------------------------

fn disagrees(a: &str, b: &str) -> bool {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[
            rec(RUN, 1, 1, &format!(",\"n\":{a}")),
            rec(RUN, 1, 1, &format!(",\"n\":{b}")),
        ]),
    );
    let b = load(&fs, &env).bundles.remove(0);
    assert_eq!(b.records[0].copies, 2, "{a} {b:?}");
    b.defects
        .iter()
        .any(|d| d.code == DefectCode::CopiesDisagree)
}

#[test]
fn numbers_with_huge_exponents_compare_exactly_by_value() {
    // Different numbers, which a saturating exponent called equal.
    for (a, b) in [
        ("1e9223372036854775807", "10e9223372036854775807"),
        ("1e9223372036854775807", "100e9223372036854775807"),
        ("1e-9223372036854775808", "0.1e-9223372036854775808"),
        ("1e99999999999999999999", "-1e99999999999999999999"),
        ("1e99999999999999999999", "1e99999999999999999998"),
        ("1e99999999999999999999", "2e99999999999999999999"),
        ("1e-99999999999999999999", "-1e-99999999999999999999"),
        ("1e99999999999999999999", "1e-99999999999999999999"),
    ] {
        assert!(disagrees(a, b), "{a} and {b} are two numbers");
    }
    // One number in two spellings, which a text comparison called two.
    for (a, b) in [
        ("1e99999999999999999999", "10e99999999999999999998"),
        ("1.0e99999999999999999999", "1e99999999999999999999"),
        ("1e0999999999999999999999", "1e999999999999999999999"),
        ("0e99999999999999999999", "0"),
        ("-0e99999999999999999999", "0"),
        ("0.0", "-0"),
        ("0.001e-99999999999999999995", "1e-99999999999999999998"),
        ("1E+5", "1e5"),
    ] {
        assert!(!disagrees(a, b), "{a} and {b} are one number");
    }
}

#[test]
fn numbers_differ_by_sign_exponent_and_digits() {
    for (a, b) in [
        ("1", "-1"),
        ("1e2", "1e3"),
        ("12", "13"),
        ("1.5", "15"),
        ("0.1", "0.10000000000000001"),
        ("true", "1"),
        ("\"1\"", "1"),
        ("null", "0"),
    ] {
        assert!(disagrees(a, b), "{a} {b}");
    }
}

#[test]
fn objects_and_arrays_agree_only_when_they_state_the_same_members_and_items() {
    for (a, b) in [
        ("{\"a\":1}", "{\"b\":1}"),
        ("{\"a\":1}", "{\"a\":1,\"b\":2}"),
        ("{\"a\":1,\"b\":2}", "{\"a\":1}"),
        ("[1,2]", "[1,2,3]"),
        ("[1,2,3]", "[1,2]"),
        ("[1,2]", "[2,1]"),
        ("[]", "{}"),
        ("{\"a\":{\"b\":1}}", "{\"a\":{\"b\":2}}"),
    ] {
        assert!(disagrees(a, b), "{a} {b}");
    }
    assert!(!disagrees(
        "{\"a\":{\"b\":[1,{\"c\":2}]},\"d\":null}",
        "{\"d\":null,\"a\":{\"b\":[1.0,{\"c\":2e0}]}}"
    ));
}

#[test]
fn a_disagreement_keeps_every_value_and_says_which_copy_stood() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ",\"n\":1"), rec(RUN, 1, 1, ",\"n\":2")]),
    );
    let b = load(&fs, &env).bundles.remove(0);
    let d = &b.defects[0];
    // The defect names the field and both values, and which copy is the record.
    assert!(
        d.problem.contains("seq 1") && d.problem.contains("\"n\"") || d.problem.contains(" n"),
        "{}",
        d.problem
    );
    assert!(
        d.problem.contains('1') && d.problem.contains('2'),
        "{}",
        d.problem
    );
    assert!(
        d.problem.contains("line 1") && d.problem.contains("stands"),
        "{}",
        d.problem
    );
    assert_eq!(b.records[0].value["n"], 1);
}

// ---- review of PR 261: sidecars ---------------------------------------------------------------------

#[test]
fn a_sidecars_stored_record_must_be_the_record_the_event_expects() {
    let text = std::str::from_utf8(STORED).unwrap();
    for (what, stored) in [
        (
            "another run",
            text.replace("01M81NYC9E28S33150VJB00001", RUN2),
        ),
        ("another seq", text.replace("\"seq\":2", "\"seq\":6")),
        (
            "no run",
            text.replace(",\"run\":\"01M81NYC9E28S33150VJB00001\"", ""),
        ),
        ("no seq", text.replace("\"seq\":2,", "")),
        ("no event", text.replace("\"event\":\"x\",", "")),
        (
            "a sidecar event",
            text.replace(
                "\"event\":\"x\"",
                "\"event\":\"sidecar\",\"_schema\":{\"id\":\"parley-vous.sidecar\",\"version\":\"1.0.0\"}",
            ),
        ),
    ] {
        let (fs, env) = with_sidecar(stored.as_bytes(), "r/2.json");
        let b = load(&fs, &env).bundles.remove(0);
        assert_eq!(
            (b.sidecars[0].state, seqs(&b)),
            (SidecarState::WrongRecord, vec![1, 3]),
            "{what}"
        );
        assert_eq!(codes(&b), vec![DefectCode::SidecarWrongRecord], "{what}");
        assert!(!b.foldable(), "{what}");
    }
}

#[test]
fn a_sidecar_that_names_itself_as_its_source_is_refused_by_that_guard_alone() {
    // The stored record is the run's own, at seq 3, with an event of its own: every other check
    // passes, so only the guard against a source equal to the event's own seq refuses it.
    let own = std::str::from_utf8(STORED)
        .unwrap()
        .replace("\"seq\":2", "\"seq\":3");
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[sidecar_event(RUN, 3, 3, "r/3.json", own.as_bytes())]),
    );
    put(&mut fs, &format!("{RECEIPTS}/r/3.json"), own.as_bytes());
    fs.inject(
        Op::Read,
        Paths::Under("/"),
        Fault::Refuse(FsErrorKind::Other, "must not read".to_owned()),
        0,
        None,
    )
    .unwrap();
    let b = load(&fs, &env).bundles.remove(0);
    assert_eq!(
        (b.sidecars[0].state, seqs(&b), b.records[0].copies),
        (SidecarState::WrongRecord, vec![3], 1)
    );
}

#[test]
fn an_absolute_sidecar_path_is_refused_inside_the_receipts_directory_or_out_of_it() {
    // Spec §5: the path MUST be relative. An absolute one that happens to name a file inside the
    // receipts directory is refused as well, and the port is never asked for it.
    for path in [
        format!("{RECEIPTS}/r/2.json"),
        "/etc/escape.json".to_owned(),
    ] {
        let (mut fs, env) = world_with_home();
        put(
            &mut fs,
            &format!("{RECEIPTS}/{RUN}.jsonl"),
            &lines(&[rec(RUN, 1, 1, ""), sidecar_event(RUN, 3, 2, &path, STORED)]),
        );
        put(&mut fs, &format!("{RECEIPTS}/r/2.json"), STORED);
        put(&mut fs, "/etc/escape.json", STORED);
        fs.inject(
            Op::Read,
            Paths::Under("/"),
            Fault::Refuse(FsErrorKind::Other, "must not read".to_owned()),
            0,
            None,
        )
        .unwrap();
        fs.inject(
            Op::Canonicalize,
            Paths::Under("/"),
            Fault::Refuse(FsErrorKind::Other, "must not ask".to_owned()),
            0,
            None,
        )
        .unwrap();
        let b = load(&fs, &env).bundles.remove(0);
        assert_eq!(
            (
                b.sidecars[0].state,
                b.sidecars[0].resolved.clone(),
                seqs(&b)
            ),
            (SidecarState::EscapesBundle, None, vec![1, 3]),
            "{path}"
        );
    }
}

#[test]
fn a_symlink_out_of_the_receipts_directory_is_never_followed_and_nothing_of_the_target_is_shown() {
    for how in ["file", "directory"] {
        let (mut fs, env) = world_with_home();
        put(&mut fs, "/outside/secret.json", STORED);
        fs.create_dir_all(&format!("{RECEIPTS}/r"), Access::Default)
            .unwrap();
        let path = if how == "file" {
            fs.symlink(&format!("{RECEIPTS}/r/2.json"), "/outside/secret.json")
                .unwrap();
            "r/2.json"
        } else {
            fs.symlink(&format!("{RECEIPTS}/d"), "/outside").unwrap();
            "d/secret.json"
        };
        put(
            &mut fs,
            &format!("{RECEIPTS}/{RUN}.jsonl"),
            &lines(&[rec(RUN, 1, 1, ""), sidecar_event(RUN, 3, 2, path, STORED)]),
        );
        fs.inject(
            Op::Read,
            Paths::Under("/outside"),
            Fault::Refuse(FsErrorKind::Other, "must not read".to_owned()),
            0,
            None,
        )
        .unwrap();
        let b = load(&fs, &env).bundles.remove(0);
        let s = &b.sidecars[0];
        assert_eq!(
            (s.state, s.actual.clone(), seqs(&b)),
            (SidecarState::EscapesBundle, None, vec![1, 3]),
            "{how}"
        );
        assert_eq!(codes(&b), vec![DefectCode::SidecarEscapesBundle], "{how}");
        assert!(!b.foldable());
    }
}

#[test]
fn a_symlink_that_stays_inside_the_receipts_directory_is_followed() {
    let (mut fs, env) = world_with_home();
    put(&mut fs, &format!("{RECEIPTS}/real/2.json"), STORED);
    fs.symlink(&format!("{RECEIPTS}/r"), &format!("{RECEIPTS}/real"))
        .unwrap();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[
            rec(RUN, 1, 1, ""),
            sidecar_event(RUN, 3, 2, "r/2.json", STORED),
        ]),
    );
    let b = load(&fs, &env).bundles.remove(0);
    assert_eq!(
        (b.sidecars[0].state, seqs(&b)),
        (SidecarState::Intact, vec![1, 2, 3])
    );
}

#[test]
fn a_sidecar_event_only_a_history_segment_carries_is_not_resolved_beside_the_segment() {
    // Spec §5: the stored bytes are beside the receipt. A segment's directory is not it.
    let (mut fs, env) = world_with_home();
    put(&mut fs, "/work/h/r/2.json", STORED);
    put(
        &mut fs,
        "/work/h/a.jsonl",
        &lines(&[sidecar_event(RUN, 3, 2, "r/2.json", STORED)]),
    );
    fs.inject(
        Op::Read,
        Paths::Under("/work/h"),
        Fault::Refuse(FsErrorKind::Other, "must not read".to_owned()),
        0,
        None,
    )
    .unwrap();
    let opts = LoadOptions {
        locate: LocateOptions {
            history: vec!["h/a.jsonl".to_owned()],
            ..LocateOptions::default()
        },
        ..LoadOptions::default()
    };
    let b = load_receipts(&fs, &env, &opts).unwrap().bundles.remove(0);
    assert_eq!(
        (b.sidecars[0].state, seqs(&b), codes(&b)),
        (SidecarState::Unchecked, vec![3], vec![])
    );
}

#[test]
fn a_sidecar_unusable_or_unchecked_is_a_fold_refusal_only_when_it_is_unusable() {
    for (what, path) in [("missing", "r/2.json"), ("escaping", "../x.json")] {
        let (mut fs, env) = with_sidecar(STORED, path);
        if what == "missing" {
            fs.remove_file(&format!("{RECEIPTS}/{path}")).unwrap();
        }
        let b = load(&fs, &env).bundles.remove(0);
        assert!(!b.foldable(), "{what}");
    }
    let (fs, env) = with_sidecar(STORED, "r/2.json");
    let opts = LoadOptions {
        sidecars: false,
        ..LoadOptions::default()
    };
    assert!(
        load_receipts(&fs, &env, &opts).unwrap().bundles[0].foldable(),
        "resolution off is the caller's choice and refuses nothing"
    );
    assert!(load(&fs, &env).bundles[0].foldable());
}

#[test]
fn a_restored_record_is_the_receipts_and_wins_over_a_projection_of_it() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[sidecar_event(RUN, 3, 2, "r/2.json", STORED)]),
    );
    put(&mut fs, &format!("{RECEIPTS}/r/2.json"), STORED);
    put(
        &mut fs,
        "/work/h/a.jsonl",
        &lines(&[
            transform(RUN, 9, "narrow", SHA_A),
            rec(RUN, 2, 2, ",\"big\":\"narrowed\""),
        ]),
    );
    let opts = LoadOptions {
        locate: LocateOptions {
            history: vec!["h/a.jsonl".to_owned()],
            ..LocateOptions::default()
        },
        ..LoadOptions::default()
    };
    let b = load_receipts(&fs, &env, &opts).unwrap().bundles.remove(0);
    let r = b.records.iter().find(|r| r.seq == 2).unwrap();
    assert_eq!(
        (r.value["big"].as_str(), r.from_sidecar, r.projected),
        (Some("payload"), true, false)
    );
    assert_eq!(b.projections[0].superseded, vec![2]);
    assert_eq!(codes(&b), vec![]);
}

// ---- review of PR 261: what counts against a run -------------------------------------------------------

#[test]
fn a_quarantined_line_or_fragment_naming_no_run_refuses_every_run_of_its_file() {
    for tail in [
        "garbage\n",
        "{\"event\":\"x\"}\n",
        "{\"event\":\"x\",\"t\":1",
    ] {
        let (mut fs, env) = world_with_home();
        let mut bytes = lines(&[rec(RUN, 1, 1, ""), rec(RUN2, 1, 1, "")]);
        bytes.extend_from_slice(tail.as_bytes());
        put(&mut fs, &format!("{RECEIPTS}/all.jsonl"), &bytes);
        let l = load(&fs, &env);
        assert_eq!(
            l.bundles.iter().map(Bundle::foldable).collect::<Vec<_>>(),
            vec![false, false],
            "{tail:?}"
        );
    }
    // A blank line holds no event.
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/all.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), rec(RUN2, 1, 1, ""), String::new()]),
    );
    assert_eq!(
        load(&fs, &env)
            .bundles
            .iter()
            .map(Bundle::foldable)
            .collect::<Vec<_>>(),
        vec![true, true]
    );
}

#[test]
fn flyingrobots_parley_vous_453_unattributed_defect_bytes_are_shared_across_runs() {
    let runs: Vec<String> = (0..8)
        .map(|i| format!("00000000-0000-4000-8000-00000000000{i}"))
        .collect();
    let payload = "x".repeat(4096);
    let malformed_line = format!("not-json-{payload}\n");
    let unterminated = format!("{{\"event\":\"x\",\"pad\":\"{payload}\"");

    let (mut fs, env) = world_with_home();
    let mut bytes = lines(&runs.iter().map(|r| rec(r, 1, 1, "")).collect::<Vec<_>>());
    bytes.extend_from_slice(malformed_line.as_bytes());
    bytes.extend_from_slice(unterminated.as_bytes());
    put(&mut fs, &format!("{RECEIPTS}/all.jsonl"), &bytes);

    let l = load(&fs, &env);
    assert_eq!(l.bundles.len(), runs.len());
    assert_eq!(l.quarantined.len(), 2);

    let q_line = l
        .quarantined
        .iter()
        .find(|d| d.code == DefectCode::Quarantined)
        .expect("quarantined line");
    let q_tail = l
        .quarantined
        .iter()
        .find(|d| d.code == DefectCode::Unterminated)
        .expect("unterminated tail");
    assert_eq!(q_line.run, None);
    assert_eq!(q_tail.run, None);
    assert_eq!(&*q_line.raw, malformed_line.trim_end().as_bytes());
    assert_eq!(&*q_tail.raw, unterminated.as_bytes());

    let line_ptr = q_line.raw.as_ptr();
    let tail_ptr = q_tail.raw.as_ptr();
    let expected_line_len = q_line.raw.len();
    let expected_tail_len = q_tail.raw.len();

    for b in &l.bundles {
        assert!(!b.foldable(), "bundle {} must refuse fold", b.run);
        let b_line = b
            .defects
            .iter()
            .find(|d| d.code == DefectCode::Quarantined)
            .expect("bundle quarantined defect");
        let b_tail = b
            .defects
            .iter()
            .find(|d| d.code == DefectCode::Unterminated)
            .expect("bundle unterminated defect");
        assert_eq!(b_line.run, None);
        assert_eq!(b_tail.run, None);
        assert_eq!(b_line.section, "§1.4");
        assert_eq!(b_tail.section, "§5.4");
        assert_eq!(b_line.line, runs.len() + 1);
        assert_eq!(b_tail.line, runs.len() + 2);
        assert_eq!(b_line.raw.as_ptr(), line_ptr, "shared raw bytes for line");
        assert_eq!(b_line.raw.len(), expected_line_len);
        assert_eq!(b_tail.raw.as_ptr(), tail_ptr, "shared raw bytes for tail");
        assert_eq!(b_tail.raw.len(), expected_tail_len);
    }

    // Payload remains readable after dropping load.quarantined and all other bundles.
    let Load { mut bundles, .. } = l;
    let last = bundles.pop().expect("at least one bundle");
    drop(bundles);
    let kept_line = last
        .defects
        .iter()
        .find(|d| d.code == DefectCode::Quarantined)
        .expect("kept quarantined defect");
    let kept_tail = last
        .defects
        .iter()
        .find(|d| d.code == DefectCode::Unterminated)
        .expect("kept unterminated defect");
    assert_eq!(&*kept_line.raw, malformed_line.trim_end().as_bytes());
    assert_eq!(&*kept_tail.raw, unterminated.as_bytes());
}

#[test]
fn a_torn_tail_that_names_its_run_refuses_that_run_alone() {
    let (mut fs, env) = world_with_home();
    let mut bytes = lines(&[rec(RUN, 1, 1, ""), rec(RUN2, 1, 1, "")]);
    bytes.extend_from_slice(
        format!("{{\"event\":\"x\",\"t\":1,\"seq\":2,\"run\":\"{RUN2}\",\"note\":\"tor").as_bytes(),
    );
    put(&mut fs, &format!("{RECEIPTS}/all.jsonl"), &bytes);
    let l = load(&fs, &env);
    assert_eq!(
        (bundle(&l, RUN).foldable(), bundle(&l, RUN2).foldable()),
        (true, false)
    );
    assert_eq!(bundle(&l, RUN2).defects[0].code, DefectCode::Unterminated);
    // The same for a complete line that is not JSON.
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/all.jsonl"),
        &lines(&[
            rec(RUN, 1, 1, ""),
            rec(RUN2, 1, 1, ""),
            format!("{{\"event\":\"x\",\"run\":\"{RUN2}\",\"seq\":2,\"note\":"),
        ]),
    );
    let l = load(&fs, &env);
    assert_eq!(
        (bundle(&l, RUN).foldable(), bundle(&l, RUN2).foldable()),
        (true, false)
    );
}

#[test]
fn a_torn_tail_with_a_truncated_utf8_character_keeps_attribution_only_when_the_run_is_complete() {
    // Complete run id followed by a later field ending mid-character (first byte of U+00E9).
    let (mut fs, env) = world_with_home();
    let mut tail = format!("{{\"event\":\"x\",\"t\":1,\"seq\":2,\"run\":\"{RUN2}\",\"note\":\"caf")
        .into_bytes();
    tail.push(0xc3);
    let mut bytes = lines(&[rec(RUN, 1, 1, ""), rec(RUN2, 1, 1, "")]);
    bytes.extend_from_slice(&tail);
    put(&mut fs, &format!("{RECEIPTS}/all.jsonl"), &bytes);
    let l = load(&fs, &env);
    assert_eq!(
        (bundle(&l, RUN).foldable(), bundle(&l, RUN2).foldable()),
        (true, false)
    );
    let d = &bundle(&l, RUN2).defects[0];
    assert_eq!(d.code, DefectCode::Unterminated);
    assert_eq!(d.run.as_deref(), Some(RUN2));
    assert_eq!(&*d.raw, tail.as_slice());

    // Fragment cut inside the run value (ending mid-character): stays unattributed.
    let (mut fs, env) = world_with_home();
    let mut cut_tail = format!("{{\"event\":\"x\",\"t\":1,\"seq\":2,\"run\":\"{RUN2}").into_bytes();
    cut_tail.push(0xc3);
    let mut bytes = lines(&[rec(RUN, 1, 1, ""), rec(RUN2, 1, 1, "")]);
    bytes.extend_from_slice(&cut_tail);
    put(&mut fs, &format!("{RECEIPTS}/all.jsonl"), &bytes);
    let l = load(&fs, &env);
    assert_eq!(
        (bundle(&l, RUN).foldable(), bundle(&l, RUN2).foldable()),
        (false, false)
    );
    assert_eq!(bundle(&l, RUN).defects[0].run, None);
    assert_eq!(&*bundle(&l, RUN).defects[0].raw, cut_tail.as_slice());

    // Invalid UTF-8 byte before a second run member: do not guess the first run.
    let (mut fs, env) = world_with_home();
    let mut ambiguous_tail =
        format!("{{\"event\":\"x\",\"run\":\"{RUN2}\",\"note\":\"").into_bytes();
    ambiguous_tail.push(0xff);
    ambiguous_tail.extend_from_slice(format!("\",\"run\":\"{RUN}\"").as_bytes());
    let mut bytes = lines(&[rec(RUN, 1, 1, ""), rec(RUN2, 1, 1, "")]);
    bytes.extend_from_slice(&ambiguous_tail);
    put(&mut fs, &format!("{RECEIPTS}/all.jsonl"), &bytes);
    let l = load(&fs, &env);
    assert_eq!(
        (bundle(&l, RUN).foldable(), bundle(&l, RUN2).foldable()),
        (false, false)
    );
    assert_eq!(bundle(&l, RUN).defects[0].run, None);
    assert_eq!(&*bundle(&l, RUN).defects[0].raw, ambiguous_tail.as_slice());
}

#[test]
fn a_run_whose_receipt_cannot_be_read_is_not_foldable_and_the_defect_is_in_its_bundle() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), rec(RUN, 2, 1, "")]),
    );
    put(
        &mut fs,
        &format!("{RECEIPTS}/zz.jsonl"),
        &lines(&[rec(RUN, 3, 1, "")]),
    );
    fs.inject(
        Op::ReadAt,
        Paths::Exactly(&format!("{RECEIPTS}/{RUN}.jsonl")),
        Fault::Refuse(FsErrorKind::Other, "denied".to_owned()),
        0,
        None,
    )
    .unwrap();
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert_eq!((seqs(b), b.foldable()), (vec![3], false));
    assert_eq!(codes(b), vec![DefectCode::ReceiptUnreadable]);
    assert_eq!(l.defects.len(), 1, "it is still a defect of the load too");
    assert_eq!(
        l.defects, b.defects,
        "one unreadable receipt observation appears identically in both lists, not as two defects"
    );
}

#[test]
fn a_receipt_the_locator_cannot_inspect_is_in_its_run_when_another_source_names_that_run() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, ""), rec(RUN, 2, 1, "")]),
    );
    put(
        &mut fs,
        &format!("{RECEIPTS}/zz.jsonl"),
        &lines(&[rec(RUN, 3, 1, "")]),
    );
    fs.inject(
        Op::Metadata,
        Paths::Exactly(&format!("{RECEIPTS}/{RUN}.jsonl")),
        Fault::Refuse(FsErrorKind::Other, "denied".to_owned()),
        0,
        None,
    )
    .unwrap();
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert_eq!((seqs(b), b.foldable()), (vec![3], false));
    assert_eq!(codes(b), vec![DefectCode::ReceiptUnreadable]);
    assert_eq!(
        l.defects
            .iter()
            .map(|d| (d.code, d.run.clone()))
            .collect::<Vec<_>>(),
        vec![(DefectCode::ReceiptUnreadable, Some(RUN.to_owned()))],
        "the location failure stays a defect of the load too"
    );
}

#[test]
fn a_receipt_the_locator_cannot_inspect_and_no_other_source_names_builds_no_bundle() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[rec(RUN, 1, 1, "")]),
    );
    fs.inject(
        Op::Metadata,
        Paths::Exactly(&format!("{RECEIPTS}/{RUN}.jsonl")),
        Fault::Refuse(FsErrorKind::Other, "denied".to_owned()),
        0,
        None,
    )
    .unwrap();
    let l = load(&fs, &env);
    assert!(
        l.bundles.iter().all(|b| b.run != RUN),
        "no readable source names the run, so the load builds no bundle for it"
    );
    assert_eq!(
        l.defects
            .iter()
            .map(|d| (d.code, d.run.clone()))
            .collect::<Vec<_>>(),
        vec![(DefectCode::ReceiptUnreadable, Some(RUN.to_owned()))]
    );
}

#[test]
fn a_location_that_cannot_be_listed_stays_a_load_defect_and_names_no_run() {
    let (mut fs, env) = world_with_home();
    fs.create_dir_all(RECEIPTS, Access::Default).unwrap();
    let state = "/home/u/.local/state/parley-vous/0c9a453fad615c83/receipts";
    put(
        &mut fs,
        &format!("{state}/{RUN2}.jsonl"),
        &lines(&[rec(RUN2, 1, 1, "")]),
    );
    fs.inject(
        Op::ListDir,
        Paths::Exactly(RECEIPTS),
        Fault::Refuse(FsErrorKind::Other, "denied".to_owned()),
        0,
        None,
    )
    .unwrap();
    let l = load(&fs, &env);
    let unnamed: Vec<_> = l
        .defects
        .iter()
        .filter(|d| d.code == DefectCode::LocationUnreadable)
        .collect();
    assert_eq!(unnamed.len(), 1, "{:?}", l.defects);
    assert_eq!(unnamed[0].run, None);
    let b = bundle(&l, RUN2);
    assert!(b.foldable());
    assert!(
        b.defects
            .iter()
            .all(|d| d.code != DefectCode::LocationUnreadable),
        "an unresolved location is not assigned to a run"
    );
}

// ---- review of PR 261: which copy is the record --------------------------------------------------------

#[test]
fn the_record_is_the_receipts_then_the_files_in_path_order_never_the_order_the_caller_named() {
    let make = |order: [&str; 2]| {
        let (mut fs, env) = world_with_home();
        put(
            &mut fs,
            "/work/h/a.jsonl",
            &lines(&[rec(RUN, 1, 1, ",\"v\":\"history a\"")]),
        );
        put(
            &mut fs,
            "/work/h/b.jsonl",
            &lines(&[rec(RUN, 1, 1, ",\"v\":\"history b\"")]),
        );
        let opts = LoadOptions {
            locate: LocateOptions {
                history: order.iter().map(|s| format!("h/{s}")).collect(),
                ..LocateOptions::default()
            },
            ..LoadOptions::default()
        };
        (fs, env, opts)
    };
    let mut results = Vec::new();
    for order in [["a.jsonl", "b.jsonl"], ["b.jsonl", "a.jsonl"]] {
        let (fs, env, opts) = make(order);
        let b = load_receipts(&fs, &env, &opts).unwrap().bundles.remove(0);
        results.push((
            b.records[0].value["v"].clone(),
            b.defects
                .iter()
                .map(|d| d.problem.clone())
                .collect::<Vec<_>>(),
            b.sources
                .iter()
                .map(|s| s.receipt.clone())
                .collect::<Vec<_>>(),
        ));
    }
    assert_eq!(results[0], results[1]);
    assert_eq!(results[0].0, "history a");
    // A receipt beats a history file whatever the names.
    let (mut fs, env, opts) = make(["a.jsonl", "b.jsonl"]);
    put(
        &mut fs,
        &format!("{RECEIPTS}/z.jsonl"),
        &lines(&[rec(RUN, 1, 1, ",\"v\":\"receipt\"")]),
    );
    let b = load_receipts(&fs, &env, &opts).unwrap().bundles.remove(0);
    assert_eq!(b.records[0].value["v"], "receipt");
}

#[test]
fn a_receipt_location_file_that_carries_a_transform_line_is_not_a_projection() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[
            transform(RUN, 9, "narrow", SHA_A),
            rec(RUN, 1, 1, ",\"v\":1"),
        ]),
    );
    let b = load(&fs, &env).bundles.remove(0);
    assert_eq!(
        (b.projections.len(), b.records.iter().any(|r| r.projected)),
        (0, false)
    );
}

#[test]
fn a_projection_never_adds_a_field_to_the_receipts_record_and_two_projections_fold_in_a_fixed_order()
 {
    let projected = vec![
        transform(RUN, 9, "narrow", SHA_A),
        rec(RUN, 1, 1, ",\"body\":\"full one\",\"extra\":\"z\""),
    ];
    let (fs, env, opts) = with_history(&whole(), &[("a.jsonl", projected)]);
    let b = load_receipts(&fs, &env, &opts).unwrap().bundles.remove(0);
    assert!(b.records[0].value.get("extra").is_none());
    assert_eq!(b.projections[0].superseded, vec![1]);
    // Names in the reverse of the file order: the projections still fold, and are listed, by name.
    let one = vec![
        transform(RUN, 9, "b-name", SHA_B),
        rec(RUN, 1, 1, ",\"body\":\"from b\""),
    ];
    let two = vec![
        transform(RUN, 9, "a-name", SHA_A),
        rec(RUN, 1, 1, ",\"body\":\"from a\""),
    ];
    let (fs, env, opts) = with_history(&[], &[("1.jsonl", one), ("2.jsonl", two)]);
    let b = load_receipts(&fs, &env, &opts).unwrap().bundles.remove(0);
    assert_eq!(
        b.records.iter().find(|r| r.seq == 1).unwrap().projected_by,
        vec!["a-name".to_owned(), "b-name".to_owned()]
    );
    assert_eq!(
        b.records.iter().find(|r| r.seq == 1).unwrap().value["body"],
        "from a"
    );
}

#[test]
fn a_violation_in_a_later_copy_is_kept_and_duplicates_count_every_extra_copy() {
    let (mut fs, env) = world_with_home();
    let ok = ok_end(RUN, 4);
    let bad = ok.replace("\"status\":0", "\"status\":256");
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[ok.clone(), bad, ok]),
    );
    let b = load(&fs, &env).bundles.remove(0);
    assert_eq!((b.records[0].copies, b.duplicates), (3, 2));
    assert!(
        b.records[0]
            .violations
            .iter()
            .any(|v| v.pointer == "/status")
    );
    // Restored records count as copies too.
    let (fs, env) = {
        let (mut fs, env) = world_with_home();
        put(
            &mut fs,
            &format!("{RECEIPTS}/{RUN}.jsonl"),
            &lines(&[
                rec(RUN, 2, 2, ""),
                sidecar_event(RUN, 3, 2, "r/2.json", STORED),
            ]),
        );
        put(&mut fs, &format!("{RECEIPTS}/r/2.json"), STORED);
        (fs, env)
    };
    assert_eq!(load(&fs, &env).bundles[0].duplicates, 1);
}

#[test]
fn a_sidecar_event_a_projection_carries_has_no_entry_and_accounts_for_its_source() {
    // The event is a projected copy of the receipt's, so the run's sidecars are the receipt's own
    // and this one is neither listed nor resolved; the `seq` it accounts for is not withheld.
    let receipt = vec![rec(RUN, 1, 1, ""), rec(RUN, 2, 2, ",\"big\":\"payload\"")];
    let projection = vec![
        transform(RUN, 9, "narrow", SHA_A),
        sidecar_event(RUN, 3, 2, "r/2.json", STORED),
    ];
    let (fs, env, opts) = with_history(&receipt, &[("a.jsonl", projection)]);
    let b = load_receipts(&fs, &env, &opts).unwrap().bundles.remove(0);
    assert_eq!((b.sidecars.len(), codes(&b)), (0, vec![]));
    assert_eq!(b.projections[0].withheld, vec![1]);
}

#[test]
fn a_restored_receipt_sidecar_beats_a_plain_history_copy_and_retains_disagreement() {
    let receipt = vec![
        rec(RUN, 1, 1, ""),
        sidecar_event(RUN, 3, 2, "r/2.json", STORED),
    ];
    let history = vec![format!(
        "{{\"event\":\"x\",\"t\":2,\"seq\":2,\"run\":\"{RUN}\",\"big\":\"history\"}}"
    )];
    let (mut fs, env, opts) = with_history(&receipt, &[("a.jsonl", history)]);
    put(&mut fs, &format!("{RECEIPTS}/r/2.json"), STORED);
    let b = load_receipts(&fs, &env, &opts).unwrap().bundles.remove(0);
    let record = b.records.iter().find(|r| r.seq == 2).expect("seq 2");
    assert_eq!(record.value["big"], "payload");
    assert!(record.from_sidecar);
    assert_eq!(record.restored_by, vec![3]);
    assert_eq!(record.copies, 2);
    assert_eq!(record.file, format!("{RECEIPTS}/{RUN}.jsonl"));
    assert_eq!(record.line, 2);
    let [sidecar] = b.sidecars.as_slice() else {
        panic!("expected one sidecar, got {:?}", b.sidecars);
    };
    assert_eq!(sidecar.state, SidecarState::Intact);
    assert!(sidecar.matches_record);
    assert!(!sidecar.disagrees);
    let [d] = b.defects.as_slice() else {
        panic!("expected one defect, got {:?}", b.defects);
    };
    assert_eq!(
        (d.code, d.seq, d.file.as_str(), d.line),
        (DefectCode::CopiesDisagree, Some(2), "/work/h/a.jsonl", 1)
    );
    assert!(
        d.problem.contains(&format!("{RECEIPTS}/{RUN}.jsonl")),
        "defect must name the receipt file: {}",
        d.problem
    );
    assert!(
        d.problem.contains("\"payload\"") && d.problem.contains("stands"),
        "defect must state that the receipt value stands: {}",
        d.problem
    );
    assert!(
        d.problem.contains("\"history\"") && d.problem.contains("not used"),
        "defect must state that the history value is not used: {}",
        d.problem
    );
}

#[test]
fn a_sidecar_event_only_in_plain_history_is_still_recorded_as_unchecked() {
    let receipt = vec![
        rec(RUN, 1, 1, ""),
        sidecar_event(RUN, 3, 2, "r/2.json", STORED),
    ];
    let history = vec![
        rec(RUN, 2, 2, ",\"big\":\"history\""),
        sidecar_event(RUN, 4, 5, "r/5.json", STORED),
    ];
    let (mut fs, env, opts) = with_history(&receipt, &[("a.jsonl", history)]);
    put(&mut fs, &format!("{RECEIPTS}/r/2.json"), STORED);
    let b = load_receipts(&fs, &env, &opts).unwrap().bundles.remove(0);
    let record = b.records.iter().find(|r| r.seq == 2).expect("seq 2");
    assert_eq!(record.value["big"], "payload");
    let states: Vec<_> = b.sidecars.iter().map(|s| (s.seq, s.state)).collect();
    assert_eq!(
        states,
        vec![(3, SidecarState::Intact), (4, SidecarState::Unchecked)]
    );
    assert_eq!(codes(&b), vec![DefectCode::CopiesDisagree]);
}

#[test]
fn an_intact_sidecar_says_whether_the_record_at_its_source_is_exactly_what_it_stores() {
    let (fs, env) = with_sidecar(STORED, "r/2.json");
    assert!(bundle(&load(&fs, &env), RUN).sidecars[0].matches_record);
    // An inline copy of seq 2 that disagrees stands, so the record is not the sidecar's.
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[
            rec(RUN, 1, 1, ""),
            rec(RUN, 2, 2, ",\"big\":\"inline\""),
            sidecar_event(RUN, 3, 2, "r/2.json", STORED),
        ]),
    );
    put(&mut fs, &format!("{RECEIPTS}/r/2.json"), STORED);
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert_eq!(b.sidecars[0].state, SidecarState::Intact);
    assert!(!b.sidecars[0].matches_record);
    assert_eq!(b.records[1].value["big"], "inline");
    // A sidecar that is not intact matches nothing.
    let (mut fs, env) = with_sidecar(STORED, "r/2.json");
    fs.remove_file(&format!("{RECEIPTS}/r/2.json")).unwrap();
    assert!(!bundle(&load(&fs, &env), RUN).sidecars[0].matches_record);
}

#[test]
fn a_sidecar_whose_record_a_later_sidecar_added_to_no_longer_matches_it() {
    let (mut fs, env) = world_with_home();
    let plain = b"{\"event\":\"x\",\"t\":2,\"seq\":2,\"run\":\"01M81NYC9E28S33150VJB00001\"}\n";
    let more = b"{\"event\":\"x\",\"t\":2,\"seq\":2,\"run\":\"01M81NYC9E28S33150VJB00001\",\"big\":\"payload\"}\n";
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[
            rec(RUN, 1, 1, ""),
            sidecar_event(RUN, 3, 2, "r/a.json", plain),
            sidecar_event(RUN, 4, 2, "r/b.json", more),
        ]),
    );
    put(&mut fs, &format!("{RECEIPTS}/r/a.json"), plain);
    put(&mut fs, &format!("{RECEIPTS}/r/b.json"), more);
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert_eq!(b.records[1].value["big"], "payload");
    let matches: Vec<_> = b
        .sidecars
        .iter()
        .map(|s| (s.seq, s.matches_record))
        .collect();
    assert_eq!(matches, [(3, false), (4, true)]);
}

#[test]
fn a_non_regular_sidecar_is_unreadable_without_calling_fs_read() {
    let (mut fs, env) = world_with_home();
    fs.create_dir_all(&format!("{RECEIPTS}/r"), Access::Default)
        .unwrap();
    fs.add_other(&format!("{RECEIPTS}/r/2.json")).unwrap();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[
            rec(RUN, 1, 1, ""),
            sidecar_event(RUN, 3, 2, "r/2.json", STORED),
        ]),
    );
    fs.inject(
        Op::Read,
        Paths::Exactly(&format!("{RECEIPTS}/r/2.json")),
        Fault::Refuse(FsErrorKind::NotFound, "must not read".to_owned()),
        0,
        None,
    )
    .unwrap();
    let l = load(&fs, &env);
    let b = bundle(&l, RUN);
    assert_eq!(b.sidecars.len(), 1);
    assert_eq!(b.sidecars[0].state, SidecarState::Unreadable);
    assert_eq!(codes(b), vec![DefectCode::SidecarUnreadable]);
}

fn line_with_t(run: &str, seq: u32, t: &str) -> String {
    format!(
        "{{\"event\":\"x\",\"t\":{t},\"seq\":{seq},\"run\":\"{run}\",\"_schema\":{{\"id\":\"t.x\",\"version\":\"1.0.0\"}}}}"
    )
}

fn has_t_violation(record: &parley_vous_core::read::LoadedRecord) -> bool {
    record.violations.iter().any(|v| v.pointer == "/t")
}

#[test]
fn a_receipt_record_with_a_negative_t_reports_the_bound_violation() {
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[line_with_t(RUN, 1, "-1")]),
    );
    let b = load(&fs, &env).bundles.remove(0);
    let record = b.records.iter().find(|r| r.seq == 1).expect("record");
    assert!(has_t_violation(record));
}

#[test]
fn a_restored_sidecar_keeps_the_same_integer_violation_as_the_receipt_line() {
    let stored = format!("{}\n", line_with_t(RUN, 2, "-1"));
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[
            rec(RUN, 1, 1, ""),
            sidecar_event(RUN, 3, 2, "r/2.json", stored.as_bytes()),
        ]),
    );
    put(&mut fs, &format!("{RECEIPTS}/r/2.json"), stored.as_bytes());
    let b = load(&fs, &env).bundles.remove(0);
    let record = b.records.iter().find(|r| r.seq == 2).expect("restored");
    assert!(record.from_sidecar);
    assert!(
        has_t_violation(record),
        "a restored record with t -1 must report /t, as the receipt reader does"
    );
}

#[test]
fn a_sidecar_whose_t_is_written_as_a_fraction_is_not_restored_as_a_record() {
    let stored = format!("{}\n", line_with_t(RUN, 2, "1.0"));
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[line_with_t(RUN, 2, "1.0")]),
    );
    let receipt = load(&fs, &env);
    assert!(
        receipt
            .quarantined
            .iter()
            .any(|d| d.code == DefectCode::Quarantined),
        "the receipt reader refuses t written as 1.0"
    );
    assert!(
        receipt
            .bundles
            .iter()
            .all(|b| b.records.iter().all(|r| r.seq != 2)),
        "the receipt reader does not return t written as 1.0 as a record"
    );

    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{RUN}.jsonl"),
        &lines(&[
            rec(RUN, 1, 1, ""),
            sidecar_event(RUN, 3, 2, "r/2.json", stored.as_bytes()),
        ]),
    );
    put(&mut fs, &format!("{RECEIPTS}/r/2.json"), stored.as_bytes());
    let b = load(&fs, &env).bundles.remove(0);
    assert!(
        b.records.iter().all(|r| r.seq != 2),
        "a sidecar must not restore a record the receipt reader refuses"
    );
}

#[test]
fn a_projected_record_keeps_its_integer_violation() {
    let projection = vec![
        transform(RUN, 9, "narrow", SHA_A),
        line_with_t(RUN, 1, "-1"),
    ];
    let (fs, env, opts) = with_history(&[], &[("a.jsonl", projection)]);
    let b = load_receipts(&fs, &env, &opts).unwrap().bundles.remove(0);
    let record = b.records.iter().find(|r| r.seq == 1).expect("projected");
    assert!(record.projected);
    assert!(
        has_t_violation(record),
        "a projected record with t -1 must report /t"
    );
}

#[test]
fn a_later_projection_keeps_its_integer_violation_when_the_receipt_copy_stands() {
    let receipt = vec![line_with_t(RUN, 1, "1")];
    let projection = vec![
        transform(RUN, 9, "narrow", SHA_A),
        line_with_t(RUN, 1, "-1"),
    ];
    let (fs, env, opts) = with_history(&receipt, &[("a.jsonl", projection)]);
    let b = load_receipts(&fs, &env, &opts).unwrap().bundles.remove(0);
    let record = b.records.iter().find(|r| r.seq == 1).expect("record");
    assert_eq!(record.value["t"], 1);
    assert!(
        has_t_violation(record),
        "the projection's /t violation must stay with the folded record"
    );
}

#[test]
fn an_unterminated_array_fragment_does_not_attribute_to_a_single_run() {
    // Regression for flyingrobots/parley-vous#464 (PR #261 review r4778087973):
    // `["run":"A"` is not a root object member, so it must not single out RUN while leaving RUN2
    // foldable. Because its run is unknown, conservative attribution holds back both runs in the
    // history segment.
    let (mut fs, env) = world_with_home();
    let mut seg = lines(&[rec(RUN, 1, 1, ""), rec(RUN2, 1, 1, "")]);
    seg.extend_from_slice(format!(r#"["run":"{RUN}""#).as_bytes());
    let dir = "/home/u/.parley/history";
    let seg_path = format!("{dir}/seg.jsonl");
    put(&mut fs, &seg_path, &seg);
    let opts = LoadOptions {
        locate: LocateOptions {
            history: vec![seg_path],
            ..LocateOptions::default()
        },
        ..LoadOptions::default()
    };
    let l = load_receipts(&fs, &env, &opts).unwrap();
    let a = bundle(&l, RUN);
    let b = bundle(&l, RUN2);
    assert!(
        !a.foldable(),
        "RUN shares a segment with an unattributed defect"
    );
    assert!(!b.foldable(), "RUN2 must also be held back conservatively");
    assert!(l.quarantined.iter().all(|d| d.run.is_none()));
}

#[test]
fn an_escaped_lone_surrogate_run_does_not_poison_a_literal_run_in_another_file() {
    // Regression for flyingrobots/parley-vous#464 (PR #261 review r4778087964):
    // A held-back line with JSON `"run":"A\ud800B"` keeps its undecoded spelling with
    // `run_is_escaped = true`. It must not match a readable run whose decoded id is literally
    // `A\ud800B` (written in JSON as `"A\\ud800B"`).
    let (mut fs, env) = world_with_home();
    let literal_id = r"A\ud800B";
    let dir = "/home/u/.parley/history";
    let good_path = format!("{dir}/good.jsonl");
    let escaped_path = format!("{dir}/escaped.jsonl");
    put(&mut fs, &good_path, &lines(&[rec(r"A\\ud800B", 1, 1, "")]));
    put(
        &mut fs,
        &escaped_path,
        b"{\"event\":\"x\",\"t\":1,\"seq\":2,\"run\":\"A\\ud800B\"}\n",
    );
    let opts = LoadOptions {
        locate: LocateOptions {
            history: vec![good_path, escaped_path],
            ..LocateOptions::default()
        },
        ..LoadOptions::default()
    };
    let l = load_receipts(&fs, &env, &opts).unwrap();
    let good = bundle(&l, literal_id);
    assert!(
        good.foldable(),
        "an undecoded surrogate spelling in another file must not poison the readable run"
    );
    assert!(
        l.quarantined
            .iter()
            .any(|d| d.run.as_deref() == Some(literal_id) && d.run_is_escaped),
        "the held-back defect must still retain its escaped spelling and flag"
    );
}

#[test]
#[ignore = "RED for #823: load.rs wildcard arm leaks escaped-run defects into same-file bundles"]
fn an_escaped_lone_surrogate_held_back_line_does_not_poison_runs_in_the_same_file() {
    // Regression for flyingrobots/parley-vous#823:
    // Oracle: `FileRead::defects_for_run` attribution parity (#489). A held-back line carrying
    // an escaped lone-surrogate run ID (`run_is_escaped == true`) in a shared history segment
    // must remain at file/load scope (`Load::quarantined`) and never leak into the `Bundle::defects`
    // of either an unrelated valid run (`RUN`) or a valid run whose decoded id literally equals
    // the escaped spelling (`A\ud800B`).
    let (mut fs, env) = world_with_home();
    let literal_id = r"A\ud800B";
    let dir = "/home/u/.parley/history";
    let seg_path = format!("{dir}/shared.jsonl");
    let mut bytes = lines(&[
        rec(RUN, 1, 1, ""),
        ok_end(RUN, 2),
        rec(r"A\\ud800B", 1, 1, ""),
    ]);
    bytes.extend_from_slice(b"{\"event\":\"x\",\"t\":1,\"seq\":2,\"run\":\"A\\ud800B\"}\n");
    put(&mut fs, &seg_path, &bytes);
    let opts = LoadOptions {
        locate: LocateOptions {
            history: vec![seg_path],
            ..LocateOptions::default()
        },
        ..LoadOptions::default()
    };
    let l = load_receipts(&fs, &env, &opts).unwrap();

    let unrelated = bundle(&l, RUN);
    assert!(
        unrelated.defects.is_empty(),
        "unrelated run in the same file must not receive escaped-run defects, got: {:?}",
        unrelated.defects
    );
    assert!(
        unrelated.foldable(),
        "unrelated run in the same file must remain foldable"
    );

    let literal = bundle(&l, literal_id);
    assert!(
        literal.defects.is_empty(),
        "decoded run matching the escaped spelling must not receive the escaped-run defect, got: {:?}",
        literal.defects
    );
    assert!(
        literal.foldable(),
        "decoded run matching the escaped spelling must remain foldable"
    );

    assert_eq!(l.counts.quarantined, 1);
    assert_eq!(l.quarantined.len(), 1);
    let defect = &l.quarantined[0];
    assert_eq!(defect.code, DefectCode::BeyondReaderLimit);
    assert_eq!(defect.run.as_deref(), Some(literal_id));
    assert!(defect.run_is_escaped);
}

#[test]
#[ignore = "RED for #823: load.rs wildcard arm leaks escaped-run defects into same-file bundles"]
fn an_escaped_lone_surrogate_quarantined_line_does_not_poison_runs_in_the_same_file() {
    // Regression for flyingrobots/parley-vous#823:
    // Oracle: `FileRead::defects_for_run` attribution parity (#489). A §1.5 quarantined line
    // (duplicate member name) whose `run` holds a lone surrogate (`run_is_escaped == true`) must
    // likewise stay in `Load::quarantined` without leaking into same-file bundles.
    let (mut fs, env) = world_with_home();
    let literal_id = r"A\ud800B";
    let dir = "/home/u/.parley/history";
    let seg_path = format!("{dir}/shared-quarantined.jsonl");
    let mut bytes = lines(&[rec(RUN, 1, 1, ""), rec(r"A\\ud800B", 1, 1, "")]);
    bytes.extend_from_slice(
        b"{\"event\":\"x\",\"t\":1,\"seq\":2,\"run\":\"A\\ud800B\",\"a\":1,\"a\":2}\n",
    );
    put(&mut fs, &seg_path, &bytes);
    let opts = LoadOptions {
        locate: LocateOptions {
            history: vec![seg_path],
            ..LocateOptions::default()
        },
        ..LoadOptions::default()
    };
    let l = load_receipts(&fs, &env, &opts).unwrap();

    let unrelated = bundle(&l, RUN);
    assert!(
        unrelated.defects.is_empty(),
        "unrelated run must not receive escaped-run quarantined defects, got: {:?}",
        unrelated.defects
    );
    assert!(unrelated.foldable());

    let literal = bundle(&l, literal_id);
    assert!(
        literal.defects.is_empty(),
        "decoded run matching the escaped spelling must not receive escaped-run quarantined defects, got: {:?}",
        literal.defects
    );
    assert!(literal.foldable());

    assert_eq!(l.counts.quarantined, 1);
    assert_eq!(l.quarantined.len(), 1);
    let defect = &l.quarantined[0];
    assert_eq!(defect.code, DefectCode::Quarantined);
    assert_eq!(defect.run.as_deref(), Some(literal_id));
    assert!(defect.run_is_escaped);
}

#[test]
fn unattributed_file_defects_still_distribute_to_all_runs_in_a_shared_segment() {
    // Regression guard for flyingrobots/parley-vous#823:
    // True unattributed (`run: None`) held-back and non-blank quarantined defects in a shared
    // history segment must continue distributing to every decoded run in that file, while
    // `DefectCode::Blank` does not.
    let (mut fs, env) = world_with_home();
    let dir = "/home/u/.parley/history";
    let seg_path = format!("{dir}/unattributed.jsonl");
    let mut bytes = lines(&[rec(RUN, 1, 1, ""), rec(RUN2, 1, 1, "")]);
    // Unattributed held-back line (lone surrogate in payload, no `run` field).
    bytes.extend_from_slice(b"{\"event\":\"x\",\"t\":1,\"seq\":2,\"bad\":\"\\ud800\"}\n");
    // Unattributed non-blank quarantined line (not JSON).
    bytes.extend_from_slice(b"not-json\n");
    // Unattributed blank line (must stay out of bundle defects).
    bytes.extend_from_slice(b"\n");
    put(&mut fs, &seg_path, &bytes);
    let opts = LoadOptions {
        locate: LocateOptions {
            history: vec![seg_path],
            ..LocateOptions::default()
        },
        ..LoadOptions::default()
    };
    let l = load_receipts(&fs, &env, &opts).unwrap();

    for run_id in [RUN, RUN2] {
        let b = bundle(&l, run_id);
        assert!(
            !b.foldable(),
            "{run_id} must not be foldable when the shared file has unattributed defects"
        );
        assert_eq!(
            codes(b),
            vec![DefectCode::BeyondReaderLimit, DefectCode::Quarantined],
            "{run_id} must receive unattributed held-back and non-blank quarantined defects only"
        );
    }
    assert_eq!(l.counts.quarantined, 3);
    assert!(
        l.quarantined
            .iter()
            .all(|d| d.run.is_none() && !d.run_is_escaped)
    );
}
