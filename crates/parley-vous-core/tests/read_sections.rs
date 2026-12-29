//! A lens states each run it names once (spec §9, §5, §5.3, §2.2, §1.2a, §6): the test plan's rows
//! RD-80a to RD-80h (`docs/topics/parley-read/test-plan.md`), through the in-memory ports. Where
//! the core differs from the TypeScript reader is in `docs/topics/parley-read/core-digest.md`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_query_common;

use std::collections::BTreeSet;

mod read_local_user;
use parley_vous_core::messages::{
    DroppedField, OutcomeAssessmentStatus, ReportedOutcomeTerminal, RunSection,
};
use parley_vous_core::port::UnixMillis;
use parley_vous_core::read::{
    DigestSpec, LineEnvelope, LoadedRecord, Outcome, QueryAnswer, QueryError, QueryId,
    QueryOptions, RUN_SECTION_BYTES, Validation, Validator, digest_for, lens_line, plan_query,
    rank_records, run_section,
};
use parley_vous_core::write::{Refusal, render_value};
use read_local_user::query_receipts;
use read_query_common::{
    DAY, Kind, T0, World, budgeted, dated, end, error, head, millis, request, result, rich, run_id,
    silent, step, warning, writer_run,
};
use serde_json::{Value, json};

const PAST: (u64, u64) = (0, T0 + DAY);
const SECTION_KEYS: [&str; 12] = [
    "run",
    "tool",
    "v",
    "argv",
    "resolved",
    "inv",
    "inv_derivation",
    "reported",
    "assessment",
    "head",
    "folded",
    "dropped",
];

fn sections(answer: &QueryAnswer) -> &[RunSection] {
    answer.digest.runs.as_deref().unwrap()
}

fn section<'a>(answer: &'a QueryAnswer, run: &str) -> &'a RunSection {
    sections(answer).iter().find(|s| s.run == run).unwrap()
}

fn outcome_of(outcome: Outcome) -> OutcomeAssessmentStatus {
    match outcome {
        Outcome::Failed => OutcomeAssessmentStatus::Failed,
        Outcome::Undetermined => OutcomeAssessmentStatus::NotEstablished,
        Outcome::Succeeded => OutcomeAssessmentStatus::Succeeded,
    }
}

fn section_bytes(section: &RunSection) -> usize {
    let mut bounded = section.clone();
    if let Some(folded) = &mut bounded.folded {
        folded.stands_for = None;
    }
    render_value(&serde_json::to_value(&bounded).unwrap())
        .unwrap()
        .len()
}

/// The protocol head of `run` in `load`, when it has one.
fn loaded_head(records: &[LoadedRecord]) -> Option<&LoadedRecord> {
    records
        .iter()
        .find(|r| r.event.as_deref() == Some("receipt.head"))
}

#[test]
fn rd_80a_a_lens_states_each_real_runs_identity_off_its_head() {
    let mut w = World::new();
    let first = writer_run(&mut w, T0, false);
    let broke = writer_run(&mut w, T0 + 1000, true);
    let third = writer_run(&mut w, T0 + 2000, false);
    w.clock.set_wall(UnixMillis::new(millis(T0 + 10_000)));
    let answer = w.answer(&request("what-changed", (0, T0 + 5000)));
    // One section per run the entries name, in the order they first name them.
    let mut order: Vec<&str> = Vec::new();
    for entry in &answer.digest.records {
        if !order.contains(&entry.run.as_str()) {
            order.push(&entry.run);
        }
    }
    let named: Vec<&str> = sections(&answer).iter().map(|s| s.run.as_str()).collect();
    assert_eq!(named, order);
    assert_eq!(named, [broke.as_str(), third.as_str()]);
    for s in sections(&answer) {
        let records = w.records_of(&s.run);
        let head = loaded_head(&records).unwrap();
        assert_eq!(s.tool.as_deref(), head.value["tool"].as_str());
        assert_eq!(s.v.as_deref(), head.value["v"].as_str());
        assert_eq!(json!(s.argv), head.value["argv"]);
        assert_eq!(s.inv.as_deref(), head.value["inv"].as_str());
    }
    let error = answer
        .digest
        .records
        .iter()
        .find(|e| e.event.as_deref() == Some("error"))
        .unwrap();
    assert_eq!(error.code.as_deref(), Some("count.unreadable"));
    assert_eq!(
        section(&answer, &broke).assessment.status,
        OutcomeAssessmentStatus::Failed
    );
    let kept = section(&answer, &third);
    assert_eq!(
        (kept.assessment.status, kept.assessment.reason.as_deref()),
        (OutcomeAssessmentStatus::Succeeded, None)
    );
    let folded = kept.folded.as_ref().unwrap();
    assert_eq!(
        (folded.others, folded.records, folded.stands_for.clone()),
        (1, 4, Some(vec![first]))
    );
    for entry in &answer.digest.records {
        assert!(
            serde_json::to_value(entry)
                .unwrap()
                .get("outcome")
                .is_none()
        );
    }
    let own = w.records_of(&answer.run);
    let lens = own
        .iter()
        .find(|r| r.event.as_deref() == Some("lens"))
        .unwrap();
    assert!(
        matches!(lens.validation, Validation::Validated { .. }),
        "{:?}",
        lens.validation
    );
}

#[test]
fn rd_80b_a_run_section_cannot_drift_from_the_head_it_summarises() {
    let mut w = World::new();
    rich(&mut w, &run_id(1), T0 - 4 * DAY, Kind::Ok);
    rich(&mut w, &run_id(2), T0 - 3 * DAY, Kind::Failed);
    rich(&mut w, &run_id(3), T0 - 2 * DAY, Kind::Warned);
    silent(&mut w, &run_id(4), T0 - DAY);
    let mut seen = 0;
    for view in [
        "what-ran",
        "what-failed",
        "what-changed",
        "how-it-decided",
        "everything",
    ] {
        let answer = w.answer(&budgeted(view, PAST, 100, None, None));
        for s in sections(&answer) {
            let records = w.records_of(&s.run);
            let head = loaded_head(&records).unwrap();
            assert_eq!(s.tool.as_deref(), head.value["tool"].as_str(), "{view}");
            assert_eq!(s.v.as_deref(), head.value["v"].as_str(), "{view}");
            assert_eq!(json!(s.argv), head.value["argv"], "{view}");
            assert_eq!(json!(s.resolved), head.value["resolved"], "{view}");
            assert_eq!(s.head, None, "{view}");
            assert_eq!(
                s.assessment.status,
                outcome_of(answer.ranking.outcomes[&s.run]),
                "{view}"
            );
            let value = serde_json::to_value(s).unwrap();
            for key in value.as_object().unwrap().keys() {
                assert!(SECTION_KEYS.contains(&key.as_str()), "{view}: {key}");
            }
            seen += 1;
        }
    }
    // Four runs under each of the five views: the ranking filters nothing, so every run is named.
    assert_eq!(seen, 4 * 5);
}

#[test]
fn rd_80c_a_run_whose_head_is_outside_the_window_still_has_a_section() {
    let mut w = World::new();
    let run = run_id(1);
    w.receipt(
        &run,
        &[
            head(&run, 1, T0 - 10),
            json!({"event": "receipt.inputs", "t": T0 + 1, "seq": 2, "run": run,
                "inputs": [{"path": "a"}], "inv": "inv-from-inputs", "inv_derivation": "core/1",
                "_schema": {"id": "parley-vous.receipt.inputs", "version": "1.0.0"}}),
            end(&run, 3, T0 + 2, 0),
        ],
    );
    let answer = w.answer(&request("everything", (T0, T0 + DAY)));
    let s = section(&answer, &run);
    assert_eq!(s.head.as_deref(), Some("not_in_window"));
    assert_eq!((&s.tool, &s.v, &s.argv), (&None, &None, &None));
    assert_eq!(s.inv.as_deref(), Some("inv-from-inputs"));
    assert_eq!(s.inv_derivation.as_deref(), Some("core/1"));
    assert_eq!(s.assessment.status, OutcomeAssessmentStatus::Succeeded);
}

#[test]
fn rd_80d_an_undetermined_outcome_says_why_and_only_an_undetermined_one() {
    let mut w = World::new();
    let (open, unusable, failed, ok) = (run_id(1), run_id(2), run_id(3), run_id(4));
    w.receipt(
        &open,
        &[
            head(&open, 1, T0 - 4 * DAY),
            step(&open, 2, T0 - 4 * DAY + 1),
        ],
    );
    let mut bad_end = end(&unusable, 3, T0 - 3 * DAY + 2, 0);
    bad_end["status"] = json!("done");
    w.receipt(
        &unusable,
        &[
            head(&unusable, 1, T0 - 3 * DAY),
            step(&unusable, 2, T0 - 3 * DAY + 1),
            bad_end,
        ],
    );
    rich(&mut w, &failed, T0 - 2 * DAY, Kind::Failed);
    dated(&mut w, &ok, T0 - DAY);
    let answer = w.answer(&budgeted("everything", PAST, 100, None, None));
    let reason = |run: &str| {
        let s = section(&answer, run);
        (s.assessment.status, s.assessment.reason.clone())
    };
    assert_eq!(
        reason(&open),
        (
            OutcomeAssessmentStatus::NotEstablished,
            Some(String::from("no_terminal_in_window"))
        )
    );
    assert_eq!(
        reason(&unusable),
        (
            OutcomeAssessmentStatus::NotEstablished,
            Some(String::from("terminal_unusable"))
        )
    );
    assert_eq!(reason(&failed), (OutcomeAssessmentStatus::Failed, None));
    assert_eq!(reason(&ok), (OutcomeAssessmentStatus::Succeeded, None));
    // The schema refuses a reason beside `succeeded`, and a `not_established` with none.
    let line: Value = serde_json::from_str(lens_line(&answer.digest).unwrap().trim_end()).unwrap();
    let at = |run: &str| sections(&answer).iter().position(|s| s.run == run).unwrap();
    let mut reasoned = line.clone();
    reasoned["runs"][at(&ok)]["assessment"]["reason"] = json!("no_terminal_in_window");
    let mut unreasoned = line.clone();
    unreasoned["runs"][at(&open)]["assessment"]
        .as_object_mut()
        .unwrap()
        .remove("reason");
    for refused in [reasoned, unreasoned] {
        assert!(matches!(
            Validator::shipped().validate(&refused),
            Validation::Invalid { .. }
        ));
    }
    assert!(matches!(
        Validator::shipped().validate(&line),
        Validation::Validated { .. }
    ));
}

fn big_head(run: &str, argv_bytes: usize, inv_bytes: usize) -> Value {
    let argv: Vec<String> = (0..argv_bytes / 10)
        .map(|i| format!("arg-{i:05}"))
        .collect();
    json!({"event": "receipt.head", "t": T0, "seq": 1, "run": run, "tool": "count", "v": "0.1.0",
        "argv": argv, "inv": "i".repeat(inv_bytes), "inv_derivation": "core/1",
        "_schema": {"id": "parley-vous.receipt.head", "version": "1.0.0"}})
}

#[test]
fn rd_80e_a_large_argv_is_dropped_whole_and_the_section_says_so() {
    let mut w = World::new();
    let (long, both) = (run_id(1), run_id(2));
    w.receipt(
        &long,
        &[big_head(&long, 10_000, 20), end(&long, 2, T0 + 1, 0)],
    );
    w.receipt(&both, &[big_head(&both, 10_000, 1_000)]);
    let load = w.load();
    let own = |run: &str| -> Vec<&LoadedRecord> {
        load.bundles
            .iter()
            .find(|b| b.run == run)
            .unwrap()
            .records
            .iter()
            .collect()
    };
    let first = run_section(&long, &own(&long), Some(Outcome::Succeeded), None).unwrap();
    assert_eq!(first.dropped, Some(vec![DroppedField::Argv]));
    assert_eq!(first.inv.as_deref(), Some("i".repeat(20).as_str()));
    assert_eq!(first.inv_derivation.as_deref(), Some("core/1"));
    let second = run_section(&both, &own(&both), Some(Outcome::Undetermined), None).unwrap();
    assert_eq!(
        second.dropped,
        Some(vec![DroppedField::Argv, DroppedField::Inv])
    );
    assert_eq!(second.inv, None);
    assert_eq!(second.inv_derivation, None);
    for s in [&first, &second] {
        assert!(
            section_bytes(s) <= RUN_SECTION_BYTES,
            "{}",
            section_bytes(s)
        );
        assert_eq!(
            (s.tool.as_deref(), s.v.as_deref()),
            (Some("count"), Some("0.1.0"))
        );
        assert_eq!(s.argv, None);
    }
    assert_eq!(
        second.reported.terminal,
        ReportedOutcomeTerminal::NoneInWindow
    );
    assert_eq!(
        second.assessment.status,
        OutcomeAssessmentStatus::NotEstablished
    );
    assert_eq!(
        second.assessment.reason.as_deref(),
        Some("no_terminal_in_window")
    );
    // Through a read under a byte bound, the line stays under it.
    let answer = w.answer(&budgeted("what-ran", PAST, 20, Some(4096), None));
    assert!(answer.digest_bytes <= 4096);
    for s in sections(&answer) {
        assert!(section_bytes(s) <= RUN_SECTION_BYTES);
        assert!(s.dropped.as_ref().unwrap().contains(&DroppedField::Argv));
    }
}

#[test]
fn rd_80f_only_an_error_or_a_warning_entry_carries_its_code_and_only_a_well_formed_one() {
    let mut w = World::new();
    let run = run_id(1);
    let mut malformed = error(&run, 4, T0 + 3);
    malformed["code"] = json!("Not A Code");
    let mut coded = result(&run, 5, T0 + 4);
    coded["code"] = json!("count.done");
    w.receipt(
        &run,
        &[
            head(&run, 1, T0),
            error(&run, 2, T0 + 1),
            warning(&run, 3, T0 + 2),
            malformed,
            coded,
            end(&run, 6, T0 + 5, 2),
        ],
    );
    let answer = w.answer(&budgeted("everything", PAST, 100, None, None));
    let code = |seq: i64| {
        answer
            .digest
            .records
            .iter()
            .find(|e| e.seq == seq)
            .unwrap()
            .code
            .clone()
    };
    assert_eq!(code(2).as_deref(), Some("count.unreadable"));
    assert_eq!(code(3).as_deref(), Some("input.encoding_guessed"));
    assert_eq!(code(4), None);
    assert_eq!(code(5), None);
}

/// Four runs, seventeen records, ranked under `everything`.
fn seeded_ranking(w: &mut World) -> Vec<LoadedRecord> {
    rich(w, &run_id(1), T0 - 4 * DAY, Kind::Ok);
    rich(w, &run_id(2), T0 - 3 * DAY, Kind::Failed);
    rich(w, &run_id(3), T0 - 2 * DAY, Kind::Warned);
    rich(w, &run_id(4), T0 - DAY, Kind::Ok);
    w.load()
        .bundles
        .into_iter()
        .flat_map(|b| b.records)
        .collect()
}

#[test]
fn rd_80g_the_byte_search_is_exact_with_run_sections_in_the_line() {
    let mut w = World::new();
    let records = seeded_ranking(&mut w);
    let refs: Vec<&LoadedRecord> = records.iter().collect();
    let ranking = rank_records(parley_vous_core::read::View::Everything, &refs);
    let ranked = ranking.records();
    let answers = QueryId {
        run: run_id(9),
        seq: 2,
    };
    let envelope = LineEnvelope {
        run: run_id(9),
        seq: 5,
        t: T0 + DAY,
    };
    let digest_under = |bytes: Option<u64>| {
        let query = plan_query(&budgeted("everything", PAST, 100, bytes, None)).unwrap();
        let spec = DigestSpec {
            query: &query,
            answers: &answers,
            session: None,
            envelope: &envelope,
            unread: false,
        };
        let d = digest_for(&spec, &ranked, Some(&ranking.outcomes), &BTreeSet::new()).unwrap();
        (d.records.len(), d.bytes, d.fits)
    };
    let (all, unbounded, _) = digest_under(None);
    assert_eq!(all, 17);
    let mut previous = 0;
    let mut jumps = 0;
    for bytes in 1..=u64::try_from(unbounded).unwrap() + 64 {
        let (named, size, fits) = digest_under(Some(bytes));
        if fits {
            assert!(u64::try_from(size).unwrap() <= bytes, "{bytes}: {size}");
        } else {
            assert_eq!(named, 0, "{bytes}");
        }
        assert!(named >= previous, "{bytes}: {named} after {previous}");
        // Where one more record first fits, its line is exactly the bound: one byte less held it
        // not, so the search found the largest prefix (a bound whose digits change moves the line).
        let digits_same = (bytes - 1).to_string().len() == bytes.to_string().len();
        if named > previous && fits && digits_same {
            assert_eq!(u64::try_from(size).unwrap(), bytes, "{bytes}");
            jumps += 1;
        }
        previous = named;
    }
    assert_eq!(previous, 17);
    assert!(jumps >= 10, "{jumps}");
}

#[test]
fn rd_80h_ten_thousand_run_sections_are_built_in_one_bounded_pass() {
    let mut w = World::new();
    dated(&mut w, &run_id(0), T0);
    let template = w.load().bundles[0].records.clone();
    let mut records: Vec<LoadedRecord> = Vec::new();
    for i in 0..10_000_u32 {
        let run = format!("01M81NYC9E28S3315{i:09}");
        for (k, r) in template.iter().enumerate() {
            let mut r = r.clone();
            r.run.clone_from(&run);
            r.t = Some(T0 + u64::from(i) * 10 + u64::try_from(k).unwrap());
            r.value["run"] = json!(run);
            records.push(r);
        }
    }
    let refs: Vec<&LoadedRecord> = records.iter().collect();
    let ranking = rank_records(parley_vous_core::read::View::Everything, &refs);
    let ranked = ranking.records();
    let query = plan_query(&budgeted("everything", PAST, 30_000, None, None)).unwrap();
    let answers = QueryId {
        run: run_id(9),
        seq: 2,
    };
    let envelope = LineEnvelope {
        run: run_id(9),
        seq: 5,
        t: T0 + DAY,
    };
    let spec = DigestSpec {
        query: &query,
        answers: &answers,
        session: None,
        envelope: &envelope,
        unread: false,
    };
    let digested = digest_for(&spec, &ranked, Some(&ranking.outcomes), &BTreeSet::new()).unwrap();
    assert_eq!(digested.records.len(), 30_000);
    let runs = digested.lens.runs.as_ref().unwrap();
    assert_eq!(runs.len(), 10_000);
    // Each section is its own run's, read off the index: the 10,000th names the last run.
    assert_eq!(runs[9_999].run, format!("01M81NYC9E28S3315{:09}", 9_999));
    assert!(runs.iter().all(|s| s.tool.as_deref() == Some("count")));
    // The wall-clock bound is not asserted, as for RD-19c and RD-90g: a debug build on a shared
    // host varies too much. `core-digest.md` records the release build's time.
}

#[test]
fn a_resolved_the_writer_cannot_write_is_refused_not_listed_as_dropped() {
    let mut w = World::new();
    let run = run_id(1);
    let resolved: Value = serde_json::from_str(r#"{"x": 0.1000000000000000055}"#).unwrap();
    let mut first = head(&run, 1, T0);
    first["resolved"] = resolved;
    w.receipt(&run, &[first, end(&run, 2, T0 + 1, 0)]);
    let load = w.load();
    let own: Vec<&LoadedRecord> = load.bundles[0].records.iter().collect();
    // The loader keeps the number exactly; the writer cannot write it.
    assert_eq!(
        own[0].value["resolved"].to_string(),
        r#"{"x":0.1000000000000000055}"#
    );
    let section = run_section(&run, &own, Some(Outcome::Succeeded), None);
    assert!(
        matches!(&section, Err(Refusal::Unrepresentable { tokens, .. }) if tokens == &["0.1000000000000000055"]),
        "{section:?}"
    );
    let read = query_receipts(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.random,
        &mut w.streams,
        &budgeted("everything", PAST, 20, None, None),
        &QueryOptions::default(),
    );
    // The read's query was written, so the failure comes wrapped with what the read still knows.
    let error = read.unwrap_err();
    assert!(
        matches!(
            error.cause(),
            QueryError::Write(Refusal::Unrepresentable { .. })
        ),
        "{error:?}"
    );
}

/// A writable run, then a run whose `resolved` the writer cannot write: a byte bound that names
/// only the first answers with it; one that names the second refuses; and one too small for any
/// digest still says it does not fit, so the read declines (Codex round 2 of #367).
#[test]
fn an_unwritable_section_refuses_only_a_digest_that_names_its_run() {
    let mut w = World::new();
    let (good, bad) = (run_id(1), run_id(2));
    dated(&mut w, &good, T0 - 2 * DAY);
    let mut bad_head = head(&bad, 1, T0 - DAY);
    bad_head["resolved"] = serde_json::from_str(r#"{"x": 0.1000000000000000055}"#).unwrap();
    w.receipt(&bad, &[bad_head, end(&bad, 2, T0 - DAY + 1, 0)]);
    let load = w.load();
    let records: Vec<&LoadedRecord> = load.bundles.iter().flat_map(|b| b.records.iter()).collect();
    let ranking = rank_records(parley_vous_core::read::View::Everything, &records);
    let ranked = ranking.records();
    let answers = QueryId {
        run: run_id(9),
        seq: 2,
    };
    let envelope = LineEnvelope {
        run: run_id(9),
        seq: 5,
        t: T0 + DAY,
    };
    let under = |bytes: u64| {
        let query = plan_query(&budgeted("everything", PAST, 20, Some(bytes), None)).unwrap();
        let spec = DigestSpec {
            query: &query,
            answers: &answers,
            session: None,
            envelope: &envelope,
            unread: false,
        };
        digest_for(&spec, &ranked, Some(&ranking.outcomes), &BTreeSet::new())
            .map(|d| (d.records.len(), d.fits, d.lens.runs.unwrap_or_default()))
    };
    assert!(matches!(under(1), Ok((0, false, _))), "{:?}", under(1));
    let good_only = (1..4000).find_map(|b| match under(b) {
        Ok((3, true, runs)) => Some(runs),
        _ => None,
    });
    let runs = good_only.expect("a bound that names the first run's three records");
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].run, good);
    assert!(matches!(
        under(100_000),
        Err(Refusal::Unrepresentable { .. })
    ));
    // Through a read: a bound too small for any digest declines rather than fails.
    let declined =
        read_query_common::declined(w.ask(&budgeted("everything", PAST, 20, Some(1), None)));
    assert_eq!(
        declined.decline.bound,
        parley_vous_core::read::BudgetBound::Bytes
    );
}

#[test]
fn a_long_run_id_exceeds_the_section_bound_whole_and_the_lens_budget_still_applies() {
    let long_run = "r".repeat(600);
    // With no droppable fields, a 600-byte run id, `reported`/`assessment` and `head: "not_in_window"`
    // serialise to 713 bytes: mandatory fields are never dropped or cut to fit `RUN_SECTION_BYTES`.
    let bare = run_section(&long_run, &[], None, None).unwrap();
    assert_eq!(bare.run, long_run);
    assert_eq!(bare.head.as_deref(), Some("not_in_window"));
    assert_eq!(bare.dropped, None);
    assert_eq!(section_bytes(&bare), 713);
    assert!(section_bytes(&bare) > RUN_SECTION_BYTES);

    // When all five optional fields are present, they are dropped whole in the exact order
    // `resolved`, `argv`, `inv`, `v`, `tool`, while mandatory fields stay intact above 512 bytes.
    let mut w = World::new();
    let mut full_head = head(&long_run, 1, T0);
    full_head["inv"] = json!("i");
    full_head["inv_derivation"] = json!("core/1");
    full_head["resolved"] = json!({"command": "count"});
    w.receipt(&long_run, &[full_head, end(&long_run, 2, T0 + 1, 0)]);
    let load = w.load();
    let records: Vec<&LoadedRecord> = load.bundles.iter().flat_map(|b| b.records.iter()).collect();
    let with_opt = run_section(&long_run, &records, Some(Outcome::Succeeded), None).unwrap();
    assert_eq!(with_opt.run, long_run);
    assert_eq!(
        with_opt.assessment.status,
        OutcomeAssessmentStatus::Succeeded
    );
    assert_eq!(
        with_opt.dropped,
        Some(vec![
            DroppedField::Resolved,
            DroppedField::Argv,
            DroppedField::Inv,
            DroppedField::V,
            DroppedField::Tool,
        ])
    );
    assert!(section_bytes(&with_opt) > RUN_SECTION_BYTES);

    // The full lens line still obeys or refuses `budget.bytes` separately.
    let ranking = rank_records(parley_vous_core::read::View::Everything, &records);
    let ranked = ranking.records();
    let answers = QueryId {
        run: run_id(9),
        seq: 2,
    };
    let envelope = LineEnvelope {
        run: run_id(9),
        seq: 5,
        t: T0 + DAY,
    };
    let under = |bytes: Option<u64>| {
        let query = plan_query(&budgeted("everything", PAST, 20, bytes, None)).unwrap();
        let spec = DigestSpec {
            query: &query,
            answers: &answers,
            session: None,
            envelope: &envelope,
            unread: false,
        };
        digest_for(&spec, &ranked, Some(&ranking.outcomes), &BTreeSet::new()).unwrap()
    };
    let full = under(None);
    assert_eq!(full.records.len(), 2);
    assert_eq!(full.lens.runs.as_deref().unwrap()[0].run, long_run);
    let tight = under(Some(1024));
    assert!(tight.fits);
    assert!(tight.bytes <= 1024);
    assert_eq!(tight.records.len(), 0);
    let refused = under(Some(1));
    assert!(!refused.fits);
    assert_eq!(refused.records.len(), 0);
    let exact = under(Some(u64::try_from(full.bytes).unwrap() + 16));
    assert!(exact.fits);
    assert!(exact.bytes <= full.bytes + 16);
    assert_eq!(exact.lens.runs.as_deref().unwrap()[0].run, long_run);
}
