//! The drill-down resolves the runs it names directly (flyingrobots/parley-vous#432, the owner's
//! ruling on #410): it reads each run's receipt by its name, `<run>.jsonl`, in both locations, and
//! the history segments named, instead of every receipt in the history.
//!
//! The full load stays the oracle. [`differential`] answers the same ids from `load_receipts` and
//! from `load_runs` over the same history and asserts the outcomes, and each named run's bundle,
//! are identical; each case then says which way the runs were found and what was read. The cases:
//! twenty ids across many receipts, a receipt relocated to the state directory, two copies that
//! disagree, a receipt whose name is not its contents, a renamed receipt, a missing one, ids only
//! in a history segment, a receipt beside a projection of it, held-back lines, sidecars, an
//! unreadable copy, the byte bound, a run whose name is not a file name, and a run's lines inside
//! a receipt named for another run (flyingrobots/parley-vous#529), which sends the run to the scan.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_direct_common;
mod read_query_common;

use std::collections::BTreeSet;

mod read_local_user;
use parley_vous_core::digest::sha256_hex;
use parley_vous_core::memory::{Fault, Op, Paths};
use parley_vous_core::port::{Access, Filesystem, FsErrorKind};
use parley_vous_core::read::{
    AskerRequest, CHUNK_BYTES, Load, LoadOptions, LocateOptions, OpenAnswer, OpenOutcome,
    OpenOutcomeKind, OpenRequest, Opened, QueryOptions, READER_DEPTH_LIMIT, RecordKey,
    RecordRequest, Resolution, Unlocated, UnlocatedWhy, WindowRequest, open_in_order,
    state_receipt_dir,
};
use read_direct_common::{Counted, Tally};
use read_local_user::{load_receipts, load_runs, locate_receipt_files, open_records};
use read_query_common::{
    Kind, RECEIPTS, T0, WIDE, World, end, head, receipt_path, rich, run_id, step,
};
use serde_json::{Value, json};

/// A run id no world holds, standing for the drill-down's own run.
const OWN: &str = "01M81NYC9E28S33150VJBZZZZZ";

/// What the direct path came to, once the oracle agreed with it.
struct Direct {
    opened: Vec<Opened>,
    resolution: Resolution,
    tally: Tally,
    /// The files read into the load, as its file summaries name them.
    parsed: BTreeSet<String>,
    load: Load,
}

fn key(run: &str, seq: u64) -> RecordKey {
    RecordKey {
        run: run.to_owned(),
        seq,
    }
}

/// Every seq from 0 to `last` of each run.
fn keys(runs: &[&str], last: u64) -> Vec<RecordKey> {
    runs.iter()
        .flat_map(|run| (0..=last).map(move |seq| key(run, seq)))
        .collect()
}

/// Answers `ids` from the full load and from the direct path over the same history, and asserts
/// they are the same, outcome for outcome and bundle for bundle.
fn differential(w: &World, opts: &LoadOptions, ids: &[RecordKey], bytes: Option<u64>) -> Direct {
    let full = load_receipts(&w.fs, &w.env, opts).unwrap();
    let runs: BTreeSet<String> = ids.iter().map(|k| k.run.clone()).collect();
    let counted = Counted::new(&w.fs);
    let direct = load_runs(&counted, &w.env, opts, &runs).unwrap();
    let tally = counted.tally();
    let oracle = open_in_order(&full, OWN, ids, bytes);
    let opened = open_in_order(&direct.load, OWN, ids, bytes);
    assert_eq!(opened, oracle, "the direct path answers as the full load");
    for run in &runs {
        assert_eq!(
            direct.load.bundles.iter().find(|b| &b.run == run),
            full.bundles.iter().find(|b| &b.run == run),
            "run {run}'s bundle"
        );
    }
    Direct {
        opened,
        resolution: direct.resolution,
        tally,
        parsed: direct.load.files.iter().map(|f| f.file.clone()).collect(),
        load: direct.load,
    }
}

/// Every receipt in either location.
fn every_receipt(w: &World) -> BTreeSet<String> {
    let located = locate_receipt_files(&w.fs, &w.env, &LocateOptions::default()).unwrap();
    located.files.into_iter().map(|f| f.path).collect()
}

/// Asserts the direct path read exactly `parsed` into its load, and read the bytes of those,
/// of `extra` (sidecars) and of every receipt in either location: every other receipt only
/// searched for the runs' ids, unparsed (`core-drilldown.md`, "Resolving the runs named", rule 6).
fn assert_read(w: &World, out: &Direct, parsed: &[&str], extra: &[&str]) {
    assert_eq!(out.parsed, files(parsed), "the files read into the load");
    let mut bytes = every_receipt(w);
    bytes.extend(parsed.iter().chain(extra).map(|p| (*p).to_owned()));
    assert_eq!(out.tally.files, bytes, "the files whose bytes were read");
}

fn plain(w: &World, ids: &[RecordKey]) -> Direct {
    differential(w, &LoadOptions::default(), ids, None)
}

fn kinds(opened: &[Opened]) -> BTreeSet<&'static str> {
    opened.iter().map(|o| o.outcome.as_str()).collect()
}

fn text(lines: &[Value]) -> String {
    lines.iter().map(|l| l.to_string() + "\n").collect()
}

fn put(w: &mut World, path: &str, text: &str) {
    let dir = path.rsplit_once('/').unwrap().0;
    w.fs.create_dir_all(dir, Access::Default).unwrap();
    w.fs.create_new(path, text.as_bytes(), Access::Default)
        .unwrap();
}

fn state_dir(w: &World) -> String {
    state_receipt_dir(&w.fs, &w.env, None).unwrap().unwrap()
}

fn three(run: &str) -> Vec<Value> {
    vec![
        head(run, 1, T0),
        step(run, 2, T0 + 1),
        end(run, 3, T0 + 2, 0),
    ]
}

fn files(paths: &[&str]) -> BTreeSet<String> {
    paths.iter().map(|p| (*p).to_owned()).collect()
}

fn scanned(whys: &[(&str, UnlocatedWhy, &[&str])]) -> Resolution {
    Resolution::Scanned(
        whys.iter()
            .map(|(run, why, receipts)| Unlocated {
                run: (*run).to_owned(),
                why: *why,
                receipts: receipts.iter().map(|r| (*r).to_owned()).collect(),
            })
            .collect(),
    )
}

/// Forty runs in the repo location, every fifth failed and every third warned.
fn many() -> World {
    let mut w = World::new();
    for i in 0..40 {
        let kind = match i % 5 {
            0 => Kind::Failed,
            3 => Kind::Warned,
            _ => Kind::Ok,
        };
        rich(&mut w, &run_id(i), T0 + u64::from(i) * 10, kind);
    }
    w
}

// ---- golden --------------------------------------------------------------------------------------

#[test]
fn twenty_ids_across_many_receipts_open_directly_parsing_only_their_receipts() {
    let w = many();
    let runs: Vec<String> = (0..20).map(|i| run_id(i * 2)).collect();
    let named: Vec<&str> = runs.iter().map(String::as_str).collect();
    let out = plain(&w, &keys(&named, 6));
    assert_eq!(out.resolution, Resolution::Direct);
    let receipts: Vec<String> = runs.iter().map(|r| receipt_path(r)).collect();
    let receipts: Vec<&str> = receipts.iter().map(String::as_str).collect();
    assert_read(&w, &out, &receipts, &[]);
    assert_eq!(
        every_receipt(&w).len(),
        40,
        "the other twenty are only searched"
    );
    assert_eq!(out.load.bundles.len(), 20);
    assert_eq!(
        kinds(&out.opened),
        BTreeSet::from(["opened", "seq_not_found"])
    );
}

// ---- relocated, copies, a name that is not its contents, renamed, missing -------------------------

#[test]
fn a_receipt_relocated_to_the_state_directory_is_found_there() {
    let mut w = many();
    let r = run_id(100);
    let moved = format!("{}/{r}.jsonl", state_dir(&w));
    put(&mut w, &moved, &text(&three(&r)));
    let t = run_id(7);
    let out = plain(&w, &keys(&[&r, &t], 4));
    assert_eq!(out.resolution, Resolution::Direct);
    assert_read(&w, &out, &[&moved, &receipt_path(&t)], &[]);
    assert!(
        out.opened
            .iter()
            .any(|o| o.id.run == r && o.record.is_some())
    );
}

#[test]
fn two_copies_that_disagree_are_both_read_and_the_disagreement_kept() {
    let mut w = many();
    let r = run_id(100);
    let state = format!("{}/{r}.jsonl", state_dir(&w));
    let mut other = three(&r);
    other[1]["decision"] = json!("decided otherwise");
    other.push(step(&r, 4, T0 + 3));
    put(&mut w, &receipt_path(&r), &text(&three(&r)));
    put(&mut w, &state, &text(&other));
    let out = plain(&w, &keys(&[&r], 5));
    assert_eq!(out.resolution, Resolution::Direct);
    assert_read(&w, &out, &[&receipt_path(&r), &state], &[]);
    let bundle = &out.load.bundles[0];
    assert!(
        bundle
            .defects
            .iter()
            .any(|d| d.code.as_str() == "copies.disagree"),
        "{:?}",
        bundle.defects
    );
    // The state copy's own seq is still there: copies fold, they do not replace.
    assert!(
        out.opened
            .iter()
            .any(|o| o.id.seq == 4 && o.record.is_some())
    );
}

#[test]
fn a_receipt_whose_name_is_not_its_contents_is_not_taken_for_the_run() {
    let mut w = many();
    let (r, s) = (run_id(101), run_id(102));
    // `R.jsonl` holds S's lines, and S has no receipt of its own name.
    put(&mut w, &receipt_path(&r), &text(&three(&s)));
    let t = run_id(3);
    let out = plain(&w, &keys(&[&r, &s, &t], 3));
    assert_eq!(
        out.resolution,
        scanned(&[
            (&r, UnlocatedWhy::NotItsContents, &[&receipt_path(&r)]),
            (&s, UnlocatedWhy::NoReceipt, &[]),
        ])
    );
    let of = |run: &str| -> BTreeSet<&str> {
        out.opened
            .iter()
            .filter(|o| o.id.run == run)
            .map(|o| o.outcome.as_str())
            .collect()
    };
    assert_eq!(of(&r), BTreeSet::from(["run_not_found"]));
    assert_eq!(of(&s), BTreeSet::from(["opened", "seq_not_found"]));
}

#[test]
fn a_renamed_receipt_is_found_by_the_scan() {
    let mut w = many();
    let r = run_id(100);
    put(
        &mut w,
        &format!("{RECEIPTS}/renamed.jsonl"),
        &text(&three(&r)),
    );
    let t = run_id(3);
    let out = plain(&w, &keys(&[&r, &t], 3));
    assert_eq!(
        out.resolution,
        scanned(&[(&r, UnlocatedWhy::NoReceipt, &[])])
    );
    assert!(
        out.opened
            .iter()
            .any(|o| o.id.run == r && o.record.is_some())
    );
}

#[test]
fn a_missing_receipt_is_looked_for_everywhere_and_is_run_not_found() {
    let w = many();
    let m = run_id(100);
    let t = run_id(3);
    let out = plain(&w, &keys(&[&m, &t], 2));
    assert_eq!(
        out.resolution,
        scanned(&[(&m, UnlocatedWhy::NoReceipt, &[])])
    );
    assert!(
        out.opened
            .iter()
            .filter(|o| o.id.run == m)
            .all(|o| o.outcome == OpenOutcomeKind::RunNotFound)
    );
}

#[test]
fn a_run_whose_name_is_not_a_file_name_is_never_looked_up_by_path() {
    let w = many();
    // A run id that, joined to the receipts directory, would name run 5's receipt.
    let sneaky = format!("../receipts/{}", run_id(5));
    let out = plain(&w, &[key(&sneaky, 1)]);
    assert_eq!(
        out.resolution,
        scanned(&[(&sneaky, UnlocatedWhy::NoReceipt, &[])])
    );
    assert_eq!(kinds(&out.opened), BTreeSet::from(["run_not_found"]));
}

// ---- history segments ----------------------------------------------------------------------------

fn with_history(names: &[&str]) -> LoadOptions {
    LoadOptions {
        locate: LocateOptions {
            history: names.iter().map(|n| (*n).to_owned()).collect(),
            ..LocateOptions::default()
        },
        ..LoadOptions::default()
    }
}

#[test]
fn ids_only_in_a_history_segment_are_found_by_the_scan() {
    let mut w = many();
    let r = run_id(100);
    put(&mut w, "/work/h/seg.jsonl", &text(&three(&r)));
    let t = run_id(3);
    let out = differential(
        &w,
        &with_history(&["h/seg.jsonl"]),
        &keys(&[&r, &t], 3),
        None,
    );
    assert_eq!(
        out.resolution,
        scanned(&[(&r, UnlocatedWhy::NoReceipt, &[])])
    );
    assert!(
        out.opened
            .iter()
            .any(|o| o.id.run == r && o.record.is_some())
    );
}

#[test]
fn a_receipt_beside_a_projection_of_it_reads_the_segment_and_only_searches_the_other_receipts() {
    let mut w = many();
    let r = run_id(1);
    let u = run_id(200);
    let mut projected = vec![
        json!({"event": "history.transform", "t": T0, "seq": 9, "run": r,
        "name": "narrow", "sha256": "a".repeat(64),
        "_schema": {"id": "parley-vous.history.transform", "version": "1.0.0"}}),
    ];
    let mut body = step(&r, 2, T0 + 1);
    body["decision"] = json!("narrowed");
    projected.push(body);
    projected.push(step(&r, 7, T0 + 7));
    projected.extend(three(&u));
    put(&mut w, "/work/h/seg.jsonl", &text(&projected));
    let out = differential(&w, &with_history(&["h/seg.jsonl"]), &keys(&[&r], 9), None);
    assert_eq!(out.resolution, Resolution::Direct);
    assert_read(&w, &out, &[&receipt_path(&r), "/work/h/seg.jsonl"], &[]);
    let bundle = &out.load.bundles[0];
    assert_ne!(bundle.projections, []);
    assert!(
        out.opened
            .iter()
            .any(|o| o.id.seq == 7 && o.record.is_some())
    );
}

// ---- held-back lines -----------------------------------------------------------------------------

/// A line nested past the reader's depth limit: held back. It names `run` when given one.
fn held_back(run: Option<&str>, seq: u64) -> String {
    let levels = READER_DEPTH_LIMIT + 1;
    let run = run.map_or_else(String::new, |r| format!("\"run\":\"{r}\","));
    format!(
        "{{\"event\":\"x\",\"t\":{T0},\"seq\":{seq},{run}\"x\":{}{}}}",
        "[".repeat(levels),
        "]".repeat(levels)
    )
}

#[test]
fn held_back_lines_count_against_the_run_as_in_the_full_load() {
    let mut w = many();
    let r = run_id(100);
    let receipt = format!(
        "{}\n{}\n{}\n{}\n",
        head(&r, 1, T0),
        held_back(Some(&r), 2),
        held_back(None, 3),
        end(&r, 4, T0 + 4, 0)
    );
    put(&mut w, &receipt_path(&r), &receipt);
    let out = plain(&w, &keys(&[&r], 4));
    assert_eq!(out.resolution, Resolution::Direct);
    assert_read(&w, &out, &[&receipt_path(&r)], &[]);
    let at_2 = &out.opened[2];
    assert_eq!(at_2.outcome, OpenOutcomeKind::SeqNotFound);
    assert!(at_2.problem.as_deref().unwrap().contains("cannot read"));
    assert!(at_2.bundle.as_ref().unwrap().reuse.unavailable);
}

#[test]
fn a_run_known_only_by_a_held_back_line_is_found_by_the_scan() {
    let mut w = many();
    let (r, d) = (run_id(100), run_id(101));
    let receipt = format!("{}\n{}\n", head(&r, 1, T0), held_back(Some(&d), 1));
    put(&mut w, &receipt_path(&r), &receipt);
    let out = plain(&w, &keys(&[&d], 1));
    assert_eq!(
        out.resolution,
        scanned(&[(&d, UnlocatedWhy::NoReceipt, &[])])
    );
    assert_eq!(out.opened[1].outcome, OpenOutcomeKind::SeqNotFound);
}

// ---- sidecars ------------------------------------------------------------------------------------

/// `run`'s receipt with its result at seq 2 stored beside it, and the `sidecar` event at seq 3; the
/// stored bytes are `stored`, or the declared ones when `None`; the file is absent when `absent`.
fn sidecared(w: &mut World, run: &str, stored: Option<&str>, absent: bool) -> String {
    let declared = json!({"event": "result", "t": T0 + 2, "seq": 2, "run": run, "value": 7,
        "_schema": {"id": "t.count", "version": "1.0.0"}})
    .to_string();
    let rel = format!("{run}/2.json");
    let file = format!("{RECEIPTS}/{rel}");
    if !absent {
        put(w, &file, stored.unwrap_or(&declared));
    }
    let lines = [
        head(run, 1, T0),
        json!({"event": "sidecar", "t": T0 + 3, "seq": 3, "run": run, "source": 2, "path": rel,
            "bytes": declared.len(), "sha256": sha256_hex(declared.as_bytes()),
            "_schema": {"id": "parley-vous.sidecar", "version": "1.0.0"}}),
        end(run, 4, T0 + 4, 0),
    ];
    put(w, &receipt_path(run), &text(&lines));
    file
}

#[test]
fn sidecars_are_resolved_beside_the_receipts_read_and_no_others() {
    let mut world = many();
    let (ok, gone, bad, other) = (run_id(100), run_id(101), run_id(102), run_id(103));
    let intact = sidecared(&mut world, &ok, None, false);
    sidecared(&mut world, &gone, None, true);
    let changed = sidecared(&mut world, &bad, Some("{\"changed\":true}"), false);
    sidecared(&mut world, &other, None, false);
    let out = plain(&world, &keys(&[&ok, &gone, &bad], 4));
    assert_eq!(out.resolution, Resolution::Direct);
    assert_read(
        &world,
        &out,
        &[
            &receipt_path(&ok),
            &receipt_path(&gone),
            &receipt_path(&bad),
        ],
        &[&intact, &changed],
    );
    assert_eq!(
        kinds(&out.opened),
        BTreeSet::from(["opened", "sidecar_unavailable", "seq_not_found"])
    );
}

// ---- an unreadable copy --------------------------------------------------------------------------

fn refuse_reads(w: &mut World, path: &str) {
    w.fs.inject(
        Op::ReadAt,
        Paths::Exactly(path),
        Fault::Refuse(FsErrorKind::Other, "denied".to_owned()),
        0,
        None,
    )
    .unwrap();
}

#[test]
fn an_unreadable_receipt_beside_a_readable_copy_keeps_its_defect() {
    let mut w = many();
    let r = run_id(100);
    let state = format!("{}/{r}.jsonl", state_dir(&w));
    put(&mut w, &receipt_path(&r), &text(&three(&r)));
    put(&mut w, &state, &text(&three(&r)));
    refuse_reads(&mut w, &receipt_path(&r));
    let out = plain(&w, &keys(&[&r], 3));
    assert_eq!(out.resolution, Resolution::Direct);
    assert!(
        out.load.bundles[0]
            .defects
            .iter()
            .any(|d| d.code.as_str() == "receipt.unreadable")
    );
}

#[test]
fn a_run_whose_every_receipt_is_unreadable_is_looked_for_everywhere() {
    let mut w = many();
    let r = run_id(100);
    let state = format!("{}/{r}.jsonl", state_dir(&w));
    put(&mut w, &receipt_path(&r), &text(&three(&r)));
    put(&mut w, &state, &text(&three(&r)));
    refuse_reads(&mut w, &receipt_path(&r));
    refuse_reads(&mut w, &state);
    let out = plain(&w, &keys(&[&r], 1));
    assert_eq!(
        out.resolution,
        scanned(&[(&r, UnlocatedWhy::Unreadable, &[&receipt_path(&r), &state])])
    );
}

// ---- the byte bound and the drill-down itself ----------------------------------------------------

#[test]
fn the_byte_bound_is_spent_alike() {
    let w = many();
    let runs: Vec<String> = (0..20).map(|i| run_id(i * 2)).collect();
    let named: Vec<&str> = runs.iter().map(String::as_str).collect();
    let out = differential(&w, &LoadOptions::default(), &keys(&named, 5), Some(4_000));
    assert_eq!(out.resolution, Resolution::Direct);
    assert!(kinds(&out.opened).contains("over_budget"));
    assert!(kinds(&out.opened).contains("opened"));
}

/// A drill-down of seq 4 of each of `runs`.
fn drill_down(w: &mut World, runs: &[String]) -> OpenAnswer {
    let request = OpenRequest {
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
        records: Some(
            runs.iter()
                .map(|r| RecordRequest {
                    run: Some(r.clone()),
                    seq: Some(json!(4)),
                })
                .collect(),
        ),
        ..OpenRequest::default()
    };
    let OpenOutcome::Answered(answer) = open_records(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.random,
        &mut w.streams,
        &request,
        &QueryOptions::default(),
    )
    .unwrap() else {
        panic!("the drill-down did not answer");
    };
    *answer
}

/// Asserts `answer` opened what the full load opens for seq 4 of each of `runs`.
fn answers_as_the_full_load(w: &World, answer: &OpenAnswer, runs: &[String]) {
    let full = load_receipts(&w.fs, &w.env, &LoadOptions::default()).unwrap();
    let ids: Vec<RecordKey> = runs.iter().map(|r| key(r, 4)).collect();
    assert_eq!(answer.opened, open_in_order(&full, &answer.run, &ids, None));
}

/// The drill-down's own receipt names the ids it opens before it loads them, and is not searched
/// for them (`core-drilldown.md`, rule 6): the answer still says `Direct`.
#[test]
fn a_drill_down_says_it_resolved_its_runs_directly_and_answers_as_the_full_load() {
    let mut w = many();
    let runs: Vec<String> = (0..20).map(|i| run_id(i * 2)).collect();
    let answer = drill_down(&mut w, &runs);
    assert_eq!(answer.resolution, Resolution::Direct);
    answers_as_the_full_load(&w, &answer, &runs);
    assert_eq!(answer.load.bundles.len(), 20);
}

/// A finished drill-down's receipt names the ids it opened in lines whose own `run` is the first
/// drill-down's, not the runs opened: a second drill-down of them still resolves directly and
/// answers as the full load (`core-drilldown.md`, rule 6).
#[test]
fn a_second_drill_down_of_the_same_runs_resolves_directly() {
    let mut w = many();
    let runs: Vec<String> = (0..3).map(|i| run_id(i * 2)).collect();
    let first = drill_down(&mut w, &runs);
    assert_eq!(first.resolution, Resolution::Direct);
    let second = drill_down(&mut w, &runs);
    assert_eq!(second.resolution, Resolution::Direct);
    answers_as_the_full_load(&w, &second, &runs);
}

/// Another run's receipt mentioning R's id in its own line's body (or carrying a `\u` escape of a
/// character in R's id) leaves R resolved directly: only a line whose own `run` could be R counts.
#[test]
fn another_runs_line_mentioning_the_run_id_leaves_it_direct() {
    let (r, x) = (run_id(1), run_id(2));
    let mut w = World::new();
    put(&mut w, &receipt_path(&r), &text(&three(&r)));
    let mut mention = step(&x, 3, T0 + 3);
    mention["because"] = json!(format!("opened {r} and nested"));
    mention["nested"] = json!({ "run": r });
    let mut escaped_body = step(&x, 4, T0 + 4);
    escaped_body["because"] = json!("escaped_marker");
    let escaped_line = escaped_body
        .to_string()
        .replace("escaped_marker", r"a\u004db");
    let mut lines = three(&x);
    lines.push(mention);
    put(
        &mut w,
        &receipt_path(&x),
        &(text(&lines) + &escaped_line + "\n"),
    );
    let out = plain(&w, &keys(&[&r], 3));
    assert_eq!(out.resolution, Resolution::Direct);
    assert_read(&w, &out, &[&receipt_path(&r)], &[]);
}

/// A line in another run's receipt that mentions R's id without a unique top-level `run` is
/// conservatively treated as possibly belonging to R and sends R to the scan.
#[test]
fn a_malformed_line_mentioning_the_run_id_without_a_unique_run_scans() {
    let (r, x) = (run_id(1), run_id(2));
    let mut w = World::new();
    put(&mut w, &receipt_path(&r), &text(&three(&r)));
    let malformed = format!(r#"{{"run":"{x}","run":"{r}","seq":9}}"#) + "\n";
    put(&mut w, &receipt_path(&x), &(text(&three(&x)) + &malformed));
    let out = plain(&w, &keys(&[&r], 3));
    assert_eq!(out.resolution, held_elsewhere(&r));
}

// ---- a run's lines in another run's receipt ------------------------------------------------------

/// The outcomes for `run`'s ids among `opened`.
fn of_run<'a>(opened: &'a [Opened], run: &str) -> Vec<&'a Opened> {
    opened.iter().filter(|o| o.id.run == run).collect()
}

/// R's receipt, `three(R)`, and X's, `three(X)` followed by `stray`, R's lines X's receipt holds.
fn stray_copy(stray: &[Value]) -> (World, String, String) {
    let mut w = World::new();
    let (r, x) = (run_id(1), run_id(2));
    put(&mut w, &receipt_path(&r), &text(&three(&r)));
    let mut lines = three(&x);
    lines.extend_from_slice(stray);
    put(&mut w, &receipt_path(&x), &text(&lines));
    (w, r, x)
}

/// R's step 2, decided otherwise than R's own receipt decides it.
fn disagreeing_step(r: &str) -> Value {
    let mut other = step(r, 2, T0 + 1);
    other["decision"] = json!("decided otherwise");
    other
}

fn held_elsewhere(r: &str) -> Resolution {
    scanned(&[(r, UnlocatedWhy::HeldElsewhere, &[&receipt_path(r)])])
}

#[test]
fn a_stray_copy_that_disagrees_sends_the_run_to_the_scan_and_keeps_the_disagreement() {
    let (w, r, x) = stray_copy(&[disagreeing_step(&run_id(1))]);
    let out = plain(&w, &keys(&[&r], 3));
    assert_eq!(out.resolution, held_elsewhere(&r));
    assert!(
        out.tally.files.contains(&receipt_path(&x)),
        "X's receipt is read"
    );
    let bundle = out.load.bundles.iter().find(|b| b.run == r).unwrap();
    assert!(
        bundle
            .defects
            .iter()
            .any(|d| d.code.as_str() == "copies.disagree"),
        "{:?}",
        bundle.defects
    );
}

#[test]
fn a_stray_copy_holding_a_seq_the_runs_own_receipt_lacks_opens_it() {
    let (w, r, _) = stray_copy(&[step(&run_id(1), 9, T0 + 9)]);
    let out = plain(&w, &[key(&r, 9)]);
    assert_eq!(out.resolution, held_elsewhere(&r));
    assert_eq!(out.opened[0].outcome, OpenOutcomeKind::Opened);
}

#[test]
fn a_runs_answer_is_the_same_whether_or_not_the_run_holding_a_stray_copy_is_named() {
    let r = run_id(1);
    let (w, _, x) = stray_copy(&[disagreeing_step(&r), step(&r, 9, T0 + 9)]);
    let ids = [key(&r, 2), key(&r, 9)];
    let alone = plain(&w, &ids);
    let mut with_x = ids.to_vec();
    with_x.push(key(&x, 1));
    let beside = plain(&w, &with_x);
    assert_eq!(alone.resolution, held_elsewhere(&r));
    assert_eq!(beside.resolution, held_elsewhere(&r));
    assert_eq!(of_run(&alone.opened, &r), of_run(&beside.opened, &r));
    let kinds: Vec<OpenOutcomeKind> = alone.opened.iter().map(|o| o.outcome).collect();
    assert_eq!(kinds, [OpenOutcomeKind::Opened, OpenOutcomeKind::Opened]);
    let reuse = &alone.opened[0].bundle.as_ref().unwrap().reuse;
    assert!(reuse.unavailable, "{reuse:?}");
}

/// JSON may spell any character of a run id as a `\u` escape, and the full load reads it as the
/// character: such a copy is found too.
#[test]
fn a_stray_copy_whose_run_id_is_spelt_with_an_escape_sends_the_run_to_the_scan() {
    let r = run_id(1);
    // `M`, the third character, as `\u004d`.
    assert!(r.starts_with("01M"));
    let escaped = r.replacen('M', r"\u004d", 1);
    let line = step(&r, 9, T0 + 9)
        .to_string()
        .replace(&format!("\"{r}\""), &format!("\"{escaped}\""));
    assert!(
        !line.contains(&r),
        "the stray line never spells R's id plainly"
    );
    let mut w = World::new();
    let x = run_id(2);
    put(&mut w, &receipt_path(&r), &text(&three(&r)));
    put(
        &mut w,
        &receipt_path(&x),
        &(text(&three(&x)) + &line + "\n"),
    );
    let out = plain(&w, &[key(&r, 9)]);
    assert_eq!(out.resolution, held_elsewhere(&r));
    assert_eq!(out.opened[0].outcome, OpenOutcomeKind::Opened);
}

/// The receipt is searched a chunk at a time, keeping the end of each, so an id that straddles two
/// chunks is found.
#[test]
fn a_stray_copy_whose_run_id_straddles_two_chunks_is_found() {
    let (r, x) = (run_id(1), run_id(2));
    let stray = step(&r, 9, T0 + 9).to_string() + "\n";
    let pad = |n: usize| {
        let mut line = step(&x, 4, T0 + 4);
        line["because"] = json!("a".repeat(n));
        line.to_string() + "\n"
    };
    let head = text(&three(&x));
    let chunk = usize::try_from(CHUNK_BYTES).unwrap();
    // R's id starts five bytes before the first chunk ends.
    let before = head.len() + pad(0).len() + stray.find(&r).unwrap();
    let receipt = head + &pad(chunk - 5 - before) + &stray;
    assert_eq!(receipt.find(&r), Some(chunk - 5));
    let mut w = World::new();
    put(&mut w, &receipt_path(&r), &text(&three(&r)));
    put(&mut w, &receipt_path(&x), &receipt);
    let out = plain(&w, &[key(&r, 9)]);
    assert_eq!(out.resolution, held_elsewhere(&r));
    assert_eq!(out.opened[0].outcome, OpenOutcomeKind::Opened);
}

#[test]
fn another_runs_receipt_that_never_names_the_run_leaves_it_direct() {
    let (w, r, _) = stray_copy(&[]);
    let out = plain(&w, &keys(&[&r], 3));
    assert_eq!(out.resolution, Resolution::Direct);
    assert_read(&w, &out, &[&receipt_path(&r)], &[]);
}

/// An oversized single line (> `CHUNK_BYTES`) switches the scanner into bounded overlap mode:
/// an unrelated huge line leaves the run direct, while a run id straddling a chunk boundary
/// inside the oversized line is still found.
#[test]
fn an_oversized_unrelated_line_stays_direct_and_still_catches_straddling_ids() {
    let (r, x) = (run_id(1), run_id(2));
    let chunk = usize::try_from(CHUNK_BYTES).unwrap();

    // Case 1: oversized line with no mention of R leaves resolution Direct.
    let mut w = World::new();
    put(&mut w, &receipt_path(&r), &text(&three(&r)));
    let mut huge = step(&x, 4, T0 + 4);
    huge["because"] = json!("a".repeat(chunk * 3));
    put(
        &mut w,
        &receipt_path(&x),
        &(text(&three(&x)) + &huge.to_string() + "\n"),
    );
    let out = plain(&w, &keys(&[&r], 3));
    assert_eq!(out.resolution, Resolution::Direct);
    assert_read(&w, &out, &[&receipt_path(&r)], &[]);

    // Case 2: oversized line where R's id straddles the 2 * CHUNK_BYTES boundary is still caught.
    let prefix =
        format!("{{\"event\":\"step\",\"t\":{T0},\"seq\":4,\"run\":\"{x}\",\"because\":\"");
    let head = text(&three(&x));
    let pad_len = chunk * 2 - 5 - (head.len() + prefix.len());
    let receipt = format!("{head}{prefix}{}{r}\"}}\n", "a".repeat(pad_len));
    assert_eq!(receipt.find(&r), Some(chunk * 2 - 5));
    let mut w = World::new();
    put(&mut w, &receipt_path(&r), &text(&three(&r)));
    put(&mut w, &receipt_path(&x), &receipt);
    let out = plain(&w, &keys(&[&r], 3));
    assert_eq!(out.resolution, held_elsewhere(&r));

    // Case 3: oversized line where a `\u004d` escape straddles the 2 * CHUNK_BYTES boundary.
    let escaped = r"\u004d";
    let pad_len = chunk * 2 - 3 - (head.len() + prefix.len());
    let receipt = format!("{head}{prefix}{}{escaped}\"}}\n", "a".repeat(pad_len));
    assert_eq!(receipt.find(escaped), Some(chunk * 2 - 3));
    let mut w = World::new();
    put(&mut w, &receipt_path(&r), &text(&three(&r)));
    put(&mut w, &receipt_path(&x), &receipt);
    let out = plain(&w, &keys(&[&r], 3));
    assert_eq!(out.resolution, held_elsewhere(&r));
}
