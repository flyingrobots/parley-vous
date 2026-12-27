//! The digest's share of folding and of a section's `resolved` (spec §9, §2.2, §2.3, §5.3): the
//! test plan's rows that slice 7b (`docs/topics/parley-read/core-fold.md`, Table 4) left to the
//! digest: RD-90e's loss and refusals, RD-90f, RD-90j, RD-100a to RD-100f, RD-110d's and RD-110h's
//! lens, RD-110g and RD-110j. Where the core differs from the TypeScript reader is in
//! `docs/topics/parley-read/core-digest.md`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_query_common;

use std::collections::BTreeSet;

use parley_vous_core::messages::{DroppedField, LensLossBound, RunSection};
use parley_vous_core::port::{StreamName, UnixMillis};
use parley_vous_core::read::{
    DigestSpec, LineEnvelope, LoadedRecord, Outcome, QueryAnswer, QueryId, QueryRequest,
    Validation, Validator, View, digest_for, lens_line, plan_query, rank_records, run_section,
    sufficient_bytes,
};
use read_query_common::{
    DAY, T0, World, budgeted, end, millis, request, run_id, step, writer_run, writer_run_with,
};
use serde_json::{Value, json};

const PAST: (u64, u64) = (0, T0 + DAY);

fn sections(answer: &QueryAnswer) -> &[RunSection] {
    answer.digest.runs.as_deref().unwrap()
}

fn validates(line: &Value) -> bool {
    matches!(
        Validator::shipped().validate(line),
        Validation::Validated { .. }
    )
}

fn line_of(answer: &QueryAnswer) -> Value {
    serde_json::from_str(lens_line(&answer.digest).unwrap().trim_end()).unwrap()
}

/// A head carrying `inv` and `members`, a step, a result of `value`, and an end of 0.
fn inv_run(w: &mut World, run: &str, at: u64, inv: &str, value: u64, members: &Value) {
    let mut head = json!({"event": "receipt.head", "t": at, "seq": 1, "run": run,
        "producer": {"tool": "count", "v": "0.1.0", "hostname": "localhost"},
        "tool": "count", "v": "0.1.0", "argv": ["count"], "resolved": {},
        "inv": inv, "inv_derivation": "core/1", "inputs": [],
        "_schema": {"id": "parley-vous.receipt.head", "version": "1.0.0"}});
    for (k, v) in members.as_object().unwrap() {
        head[k] = v.clone();
    }
    w.receipt(
        run,
        &[
            head,
            step(run, 2, at + 1),
            json!({"event": "result", "t": at + 2, "seq": 3, "run": run, "value": value,
                "_schema": {"id": "t.count", "version": "1.0.0"}}),
            end(run, 4, at + 3, 0),
        ],
    );
}

fn records(w: &World) -> Vec<LoadedRecord> {
    w.load()
        .bundles
        .into_iter()
        .flat_map(|b| b.records)
        .collect()
}

/// Every `budget.bytes` from 1 to past the unbounded line, through `digest_for` over one ranking:
/// each line written is within its bound, and where one more record first fits its line is exactly
/// the bound, so the search found the largest prefix. Returns, for each bound, what the digest
/// named and its line, when it fits.
fn sweep(records: &[LoadedRecord], view: View) -> Vec<(u64, usize, Option<Value>)> {
    let refs: Vec<&LoadedRecord> = records.iter().collect();
    let ranking = rank_records(view, &refs);
    let ranked = ranking.records();
    let answers = QueryId {
        run: run_id(99),
        seq: 2,
    };
    let envelope = LineEnvelope {
        run: run_id(99),
        seq: 5,
        t: T0 + DAY,
    };
    let under = |bytes: Option<u64>| {
        let query = plan_query(&budgeted(view.as_str(), PAST, 1000, bytes, None)).unwrap();
        let spec = DigestSpec {
            query: &query,
            answers: &answers,
            session: None,
            envelope: &envelope,
            unread: false,
        };
        let d = digest_for(&spec, &ranked, Some(&ranking.outcomes), &BTreeSet::new()).unwrap();
        let line: Value = serde_json::from_str(lens_line(&d.lens).unwrap().trim_end()).unwrap();
        (d.records.len(), d.bytes, d.fits, line, d.folded)
    };
    let (_, unbounded, _, _, folded) = under(None);
    let mut seen = Vec::new();
    let mut previous = 0;
    let mut jumps = 0;
    for bytes in 1..=u64::try_from(unbounded).unwrap() + 32 {
        let (named, size, fits, line, _) = under(Some(bytes));
        assert!(
            !fits || u64::try_from(size).unwrap() <= bytes,
            "{bytes}: {size}"
        );
        assert!(named >= previous, "{bytes}");
        let digits_same = (bytes - 1).to_string().len() == bytes.to_string().len();
        if named > previous && digits_same {
            assert_eq!(u64::try_from(size).unwrap(), bytes, "{bytes}");
            jumps += 1;
        }
        previous = named;
        seen.push((bytes, named, fits.then_some(line)));
    }
    assert!(jumps > 0);
    // The smallest bound that holds a digest at all is the one `sufficient_bytes` names.
    let first = seen.iter().find(|(_, _, line)| line.is_some()).unwrap().0;
    let base = plan_query(&budgeted(view.as_str(), PAST, 1000, None, None)).unwrap();
    let spec = DigestSpec {
        query: &base,
        answers: &answers,
        session: None,
        envelope: &envelope,
        unread: false,
    };
    assert_eq!(
        sufficient_bytes(&spec, ranked.len(), folded).unwrap(),
        first
    );
    seen
}

#[test]
fn rd_90e_the_loss_separates_what_the_fold_left_out_from_what_the_budget_cut() {
    let mut w = World::new();
    for i in 0..12 {
        let inv = format!("inv-{}", i % 4);
        inv_run(
            &mut w,
            &run_id(i),
            T0 - 100_000 + u64::from(i) * 100,
            &inv,
            u64::from(i % 4),
            &json!({}),
        );
    }
    let answer = w.answer(&budgeted("everything", PAST, 6, None, None));
    assert_eq!(answer.counts.in_window, 48);
    let loss = &answer.digest.loss;
    assert_eq!(loss.excluded, 48 - 6);
    // Eight runs folded away, four records each, whatever the budget.
    assert_eq!(loss.folded, Some(32));
    assert_eq!(loss.bound, LensLossBound::CountOnly);
    let wide = w.answer(&budgeted("everything", PAST, 100, None, None));
    assert_eq!(wide.digest.loss.folded, Some(32));
    assert_eq!(wide.digest.loss.bound, LensLossBound::CountOnly);
    // The schema refuses `folded` above 0 beside `none`, a section folded for no others, and the
    // old `{runs, records}` shape.
    let line = line_of(&wide);
    let mut none = line.clone();
    none["loss"] = json!({"bound": "none", "excluded": 0, "folded": 32});
    let at = sections(&wide)
        .iter()
        .position(|s| s.folded.is_some())
        .unwrap();
    let mut zero = line.clone();
    zero["runs"][at]["folded"]["others"] = json!(0);
    let mut old = line.clone();
    old["runs"][at]["folded"] = json!({"runs": 3, "records": 8});
    for refused in [none, zero, old] {
        assert!(!validates(&refused), "{refused}");
    }
    assert!(validates(&line));
}

#[test]
fn rd_90f_the_byte_search_and_the_sufficient_size_are_exact_with_a_fold() {
    let mut w = World::new();
    for i in 0..5 {
        inv_run(
            &mut w,
            &run_id(i),
            T0 - 10_000 + u64::from(i) * 100,
            "inv-1",
            1,
            &json!({}),
        );
    }
    inv_run(&mut w, &run_id(9), T0 - 20_000, "inv-2", 2, &json!({}));
    let seen = sweep(&records(&w), View::Everything);
    let written: Vec<&Value> = seen.iter().filter_map(|(_, _, l)| l.as_ref()).collect();
    assert!(written.iter().all(|l| l["loss"]["folded"] == json!(16)));
}

#[test]
fn rd_90j_a_cut_representative_takes_its_others_count_with_it_and_the_loss_shows_the_gap() {
    let mut w = World::new();
    // Five runs that stand alone, a group of three, then a group of ten, latest of all.
    for i in 0..5 {
        inv_run(
            &mut w,
            &run_id(i),
            T0 - 90_000 + u64::from(i) * 100,
            &format!("alone-{i}"),
            0,
            &json!({}),
        );
    }
    for i in 5..8 {
        inv_run(
            &mut w,
            &run_id(i),
            T0 - 50_000 + u64::from(i) * 100,
            "three",
            3,
            &json!({}),
        );
    }
    for i in 8..18 {
        inv_run(
            &mut w,
            &run_id(i),
            T0 - 10_000 + u64::from(i) * 100,
            "ten",
            10,
            &json!({}),
        );
    }
    // `everything` orders by time: 5 + 1 runs of four records come before the ten's representative.
    let answer = w.answer(&budgeted("everything", PAST, 24, None, None));
    assert!(!sections(&answer).iter().any(|s| s.run == run_id(17)));
    let stated: i64 = sections(&answer)
        .iter()
        .map(|s| 1 + s.folded.as_ref().map_or(0, |f| f.others))
        .sum();
    assert_eq!(stated, 18 - 10);
    let folded_records: i64 = sections(&answer)
        .iter()
        .filter_map(|s| s.folded.as_ref().map(|f| f.records))
        .sum();
    let loss = answer.digest.loss.folded.unwrap();
    assert_eq!(loss, 9 * 4 + 2 * 4);
    // The shortfall is exactly the ten's: nine runs of four records.
    assert_eq!(loss - folded_records, 9 * 4);
}

#[test]
fn rd_100a_a_run_section_carries_the_resolved_interpretation_off_its_head() {
    let mut w = World::new();
    writer_run(&mut w, T0, false);
    writer_run(&mut w, T0 + 1000, true);
    w.clock.set_wall(UnixMillis::new(millis(T0 + 10_000)));
    let answer = w.answer(&request("what-ran", (0, T0 + 5000)));
    assert_eq!(sections(&answer).len(), 2);
    for s in sections(&answer) {
        let head = w
            .records_of(&s.run)
            .into_iter()
            .find(|r| r.event.as_deref() == Some("receipt.head"))
            .unwrap();
        assert_eq!(json!(s.resolved), head.value["resolved"]);
        assert_eq!(head.value["resolved"], json!({"path": "/work"}));
    }
    assert!(validates(&line_of(&answer)));
}

fn own(load: &parley_vous_core::read::Load, run: &str) -> Vec<LoadedRecord> {
    load.bundles
        .iter()
        .find(|b| b.run == run)
        .unwrap()
        .records
        .clone()
}

#[test]
fn rd_100c_a_resolved_larger_than_the_section_is_dropped_first_and_whole() {
    let mut w = World::new();
    let big: Value = (0..500)
        .map(|i| (format!("key-{i:04}"), json!(i)))
        .collect::<serde_json::Map<String, Value>>()
        .into();
    let argv: Vec<String> = (0..1000).map(|i| format!("arg-{i:05}")).collect();
    inv_run(&mut w, &run_id(1), T0, "a", 1, &json!({"resolved": big}));
    inv_run(
        &mut w,
        &run_id(2),
        T0 + 100,
        "b",
        1,
        &json!({"resolved": big, "argv": argv}),
    );
    let load = w.load();
    let one = own(&load, &run_id(1));
    let two = own(&load, &run_id(2));
    let first = run_section(
        &run_id(1),
        &one.iter().collect::<Vec<_>>(),
        Some(Outcome::Succeeded),
        None,
    )
    .unwrap();
    let second = run_section(
        &run_id(2),
        &two.iter().collect::<Vec<_>>(),
        Some(Outcome::Succeeded),
        None,
    )
    .unwrap();
    assert_eq!(first.dropped, Some(vec![DroppedField::Resolved]));
    assert_eq!(first.argv, Some(vec!["count".to_owned()]));
    assert_eq!(
        second.dropped,
        Some(vec![DroppedField::Resolved, DroppedField::Argv])
    );
    assert_eq!(second.inv.as_deref(), Some("b"));
    let answer = w.answer(&budgeted("everything", PAST, 20, Some(2048), None));
    assert!(answer.digest_bytes <= 2048);
    for s in sections(&answer) {
        assert_eq!(s.resolved, None);
        assert_eq!(s.dropped.as_ref().unwrap()[0], DroppedField::Resolved);
    }
}

#[test]
fn rd_100d_a_redacted_value_in_resolved_stays_redacted_in_the_section() {
    let mut w = World::new();
    let run = writer_run_with(&mut w, T0, false, Some("hunter2-secret"));
    w.clock.set_wall(UnixMillis::new(millis(T0 + 10_000)));
    let answer = w.answer(&request("what-ran", (0, T0 + 5000)));
    let s = sections(&answer).iter().find(|s| s.run == run).unwrap();
    let head = w
        .records_of(&run)
        .into_iter()
        .find(|r| r.event.as_deref() == Some("receipt.head"))
        .unwrap();
    assert_eq!(head.value["resolved"]["token"], json!("[redacted]"));
    assert_eq!(json!(s.resolved), head.value["resolved"]);
    let out = w.stream_lines(StreamName::Stdout).join("\n");
    let lens = out
        .lines()
        .find(|l| l.contains("\"event\":\"lens\""))
        .unwrap();
    assert!(lens.contains("[redacted]"));
    assert!(!lens.contains("hunter2-secret"));
}

#[test]
fn rd_100e_only_an_object_resolved_is_carried_and_only_off_a_head_in_the_window() {
    let mut w = World::new();
    for (i, resolved) in [json!("text"), json!([1, 2]), Value::Null]
        .into_iter()
        .enumerate()
    {
        let i = u32::try_from(i).unwrap();
        inv_run(
            &mut w,
            &run_id(i),
            T0 + u64::from(i) * 100,
            &format!("i{i}"),
            1,
            &json!({"resolved": resolved}),
        );
    }
    inv_run(
        &mut w,
        &run_id(5),
        T0 - 2 * DAY,
        "outside",
        1,
        &json!({"resolved": {"a": 1}}),
    );
    let answer = w.answer(&budgeted(
        "everything",
        (T0 - 2 * DAY + 1, T0 + DAY),
        100,
        None,
        None,
    ));
    assert_eq!(sections(&answer).len(), 4);
    for s in sections(&answer) {
        assert_eq!(s.resolved, None, "{}", s.run);
        assert_eq!(s.dropped, None, "{}", s.run);
    }
    let outside = sections(&answer)
        .iter()
        .find(|s| s.run == run_id(5))
        .unwrap();
    assert_eq!(outside.head.as_deref(), Some("not_in_window"));
}

#[test]
fn rd_100f_the_byte_search_is_exact_with_resolved_in_the_sections() {
    let mut w = World::new();
    for i in 0..4_u32 {
        let resolved: serde_json::Map<String, Value> =
            (0..i * 5).map(|k| (format!("k{k}"), json!(k))).collect();
        inv_run(
            &mut w,
            &run_id(i),
            T0 + u64::from(i) * 100,
            &format!("i{i}"),
            1,
            &json!({"resolved": resolved}),
        );
    }
    let seen = sweep(&records(&w), View::Everything);
    let last = seen.last().unwrap().2.as_ref().unwrap();
    assert!(
        last["runs"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["resolved"]["k9"] == json!(9))
    );
}

fn five_identical(w: &mut World) {
    for i in 0..5 {
        inv_run(
            w,
            &run_id(i),
            T0 - 10_000 + u64::from(i) * 100,
            "inv-1",
            1,
            &json!({}),
        );
    }
}

#[test]
fn rd_110d_a_read_that_states_fold_false_folds_nothing_and_says_so() {
    let mut w = World::new();
    five_identical(&mut w);
    let unfolded = w.answer(&QueryRequest {
        fold: Some(json!(false)),
        ..budgeted("everything", PAST, 100, None, None)
    });
    assert_eq!(unfolded.digest.records.len(), 20);
    assert!(sections(&unfolded).iter().all(|s| s.folded.is_none()));
    assert_eq!(unfolded.digest.loss.bound, LensLossBound::NoneInScope);
    assert_eq!(unfolded.digest.fold, Some(false));
    let own = w.records_of(&unfolded.run);
    for event in ["query", "lens"] {
        let r = own
            .iter()
            .find(|r| r.event.as_deref() == Some(event))
            .unwrap();
        assert_eq!(r.value["fold"], json!(false), "{event}");
        assert!(
            matches!(r.validation, Validation::Validated { .. }),
            "{event}"
        );
    }
    let folded = w.answer(&budgeted("everything", PAST, 100, None, None));
    assert_eq!(folded.digest.fold, None);
    assert!(line_of(&folded).get("fold").is_none());
    assert_eq!(folded.digest.records.len(), 4);
}

#[test]
fn rd_110g_the_ids_a_fold_names_are_outside_the_sections_bound_and_inside_the_byte_budget() {
    let mut w = World::new();
    for i in 0..40 {
        inv_run(
            &mut w,
            &run_id(i),
            T0 - 100_000 + u64::from(i) * 100,
            "forty",
            1,
            &json!({"argv": ["count", "--all"], "resolved": {"path": "/work"}}),
        );
    }
    let answer = w.answer(&budgeted("what-ran", PAST, 100, None, None));
    let s = &sections(&answer)[0];
    assert_eq!(
        s.folded
            .as_ref()
            .unwrap()
            .stands_for
            .as_ref()
            .unwrap()
            .len(),
        39
    );
    assert_eq!(s.dropped, None);
    assert_eq!(s.argv, Some(vec!["count".to_owned(), "--all".to_owned()]));
    assert_eq!(json!(s.resolved), json!({"path": "/work"}));
    // The ids count against `budget.bytes`: the bound that holds all the records is exact.
    let all = answer.digest.records.len();
    let size = w
        .answer(&budgeted("what-ran", PAST, 100, Some(4096), None))
        .digest_bytes;
    let exact = u64::try_from(size).unwrap();
    let at = w.answer(&budgeted("what-ran", PAST, 100, Some(exact), None));
    assert_eq!(at.digest.records.len(), all);
    let under = w.answer(&budgeted("what-ran", PAST, 100, Some(exact - 1), None));
    assert!(under.digest.records.len() < all);
}

#[test]
fn rd_110h_the_lens_the_reader_writes_validates_and_1_0_0_refuses_a_malformed_stands_for() {
    let mut w = World::new();
    five_identical(&mut w);
    let answer = w.answer(&budgeted("everything", PAST, 100, None, None));
    let line = line_of(&answer);
    assert_eq!(
        line["_schema"],
        json!({"id": "parley-vous.lens", "version": "2.0.0"})
    );
    assert!(validates(&line));
    let at = sections(&answer)
        .iter()
        .position(|s| s.folded.is_some())
        .unwrap();
    let with = |stands_for: Value| {
        let mut l = line.clone();
        l["runs"][at]["folded"]["stands_for"] = stands_for;
        l
    };
    let mut fold = line.clone();
    fold["fold"] = json!("no");
    for refused in [
        with(json!([])),
        with(json!([1, 2, 3, 4])),
        with(json!(["", "a", "b", "c"])),
        fold,
    ] {
        assert!(!validates(&refused), "{refused}");
    }
    let mut renamed = line.clone();
    renamed["_schema"]["id"] = json!("parley.lens");
    assert!(matches!(
        Validator::shipped().validate(&renamed),
        Validation::Unvalidated { .. }
    ));
}

#[test]
fn rd_110j_a_byte_budget_never_shortens_the_ids_a_fold_names() {
    let mut w = World::new();
    inv_run(&mut w, &run_id(99), T0 - 200_000, "older", 2, &json!({}));
    for i in 0..41 {
        inv_run(
            &mut w,
            &run_id(i),
            T0 - 100_000 + u64::from(i) * 100,
            "forty-one",
            1,
            &json!({}),
        );
    }
    let seen = sweep(&records(&w), View::Everything);
    let mut whole = 0;
    for (_, _, line) in &seen {
        let Some(line) = line else { continue };
        assert_eq!(line["loss"]["folded"], json!(160));
        let representative = run_id(40);
        let named = line["records"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["run"] == json!(representative));
        let section = line["runs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["run"] == json!(representative));
        match section {
            Some(s) => {
                assert_eq!(s["folded"]["stands_for"].as_array().unwrap().len(), 40);
                whole += 1;
            }
            None => assert!(!named),
        }
    }
    assert!(whole > 0);
}
