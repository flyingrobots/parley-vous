//! A read's first response is a digest (spec §9, §1.3, §4.5): the test plan's rows RD-20, RD-21,
//! RD-22 and RD-50 (`docs/topics/parley-read/test-plan.md`), through the in-memory ports. Where the
//! core differs from the TypeScript reader is in `docs/topics/parley-read/core-digest.md`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_query_common;

use parley_vous_core::format;
use parley_vous_core::messages::{Lens, LensLossBound, OutcomeAssessmentStatus};
use parley_vous_core::port::{StreamName, UnixMillis};
use parley_vous_core::read::{
    DigestSpec, LineEnvelope, LoadedRecord, Outcome, QueryAnswer, QueryId, Validation, Validator,
    digest_for, lens_entry, lens_line, plan_query, rank_records,
};
use parley_vous_core::write::{Refusal, Violation};
use read_query_common::{
    DAY, Kind, T0, Ticking, WIDE, World, budgeted, dated, end, head, millis, request, rich, run_id,
    silent, step, writer_run,
};
use serde_json::{Value, json};

/// A window that ends before the reads' own records, so one read never sees another.
const PAST: (u64, u64) = (0, T0 + DAY);

fn ids(lens: &Lens) -> Vec<String> {
    lens.records
        .iter()
        .map(|r| format!("{}:{}", r.run, r.seq))
        .collect()
}

fn answer_ids(answer: &QueryAnswer) -> Vec<String> {
    answer
        .ranking
        .records()
        .iter()
        .map(|r| format!("{}:{}", r.run, r.seq))
        .collect()
}

/// Every `lens` record the directory holds now.
fn lenses(w: &World) -> Vec<LoadedRecord> {
    w.load()
        .bundles
        .into_iter()
        .flat_map(|b| b.records)
        .filter(|r| r.event.as_deref() == Some("lens"))
        .collect()
}

fn validated_as_lens(validation: &Validation) -> bool {
    matches!(validation, Validation::Validated { schema }
        if schema.id == "parley-vous.lens" && schema.version == "2.0.0")
}

fn seed_days(w: &mut World, runs: u32) {
    for i in 0..runs {
        dated(w, &run_id(i), T0 - u64::from(runs - i) * 1000);
    }
}

/// The lens line the read wrote to its receipt, with its newline, in bytes.
fn receipt_lens_bytes(w: &World, answer: &QueryAnswer) -> usize {
    let lines = w.receipt_lines(&answer.receipt);
    let line = lines
        .iter()
        .find(|l| l.contains("\"event\":\"lens\""))
        .unwrap();
    line.len() + 1
}

// ---- RD-20 a read's first response is a digest ----------------------------------------------------

#[test]
fn rd_20a_a_read_answers_with_one_lens_record_carried_by_its_own_run() {
    let mut w = World::new();
    seed_days(&mut w, 3);
    let answer = w.answer(&request("what-ran", WIDE));
    let found = lenses(&w);
    assert_eq!(found.len(), 1, "{found:?}");
    let lens = &found[0];
    assert_eq!(lens.run, answer.run);
    let query = &lens.value["query"];
    assert_eq!(
        (
            query["run"].as_str().unwrap(),
            query["seq"].as_u64().unwrap()
        ),
        (answer.query.run.as_str(), answer.query.seq)
    );
    assert_eq!(lens.value["asker"]["tool"], json!("t"));
    assert_eq!(lens.value["asker"]["cwd"], json!("/work"));
    assert_eq!(lens.value["view"], json!("what-ran"));
    assert_eq!(
        lens.value["window"],
        json!({"axis": "writer_t", "from": WIDE.0, "to": WIDE.1})
    );
    // The budget applied, the default included.
    assert_eq!(lens.value["budget"], json!({"records": 20}));
}

#[test]
fn rd_20b_the_digest_loads_as_validated_against_parley_vous_lens_1_0_0_in_its_own_bundle() {
    let mut w = World::new();
    seed_days(&mut w, 3);
    let answer = w.answer(&request("everything", WIDE));
    let load = w.load();
    let own = load.bundles.iter().find(|b| b.run == answer.run).unwrap();
    assert!(own.terminated);
    assert_eq!(own.status, Some(0));
    assert_eq!(own.defects, []);
    let lens = own
        .records
        .iter()
        .find(|r| r.event.as_deref() == Some("lens"))
        .unwrap();
    assert!(validated_as_lens(&lens.validation), "{:?}", lens.validation);
}

/// Three reads on a ticking wall clock: the first finds which reading the digest's line was
/// measured at, the second (based so that reading is the last 13-digit time) its size, the third
/// reads under exactly that size. A line written at a second reading would be 14 digits wide.
#[test]
fn rd_20c_the_line_is_written_at_the_wall_reading_it_was_measured_at() {
    let read = |base: i64, bytes: Option<u64>| {
        let mut w = World::new();
        seed_days(&mut w, 2);
        let mut clock = Ticking { base, taken: 0 };
        let answer = read_query_common::answered(w.ask_on(
            &mut clock,
            &budgeted("how-it-decided", PAST, 20, bytes, None),
        ));
        let out = w.stream_lines(StreamName::Stdout);
        let written = out[out.len() - 2].clone();
        (answer, written)
    };
    let (probe, _) = read(1_000_000_000_000, None);
    let at = probe.digest.t - 1_000_000_000_000;
    let base = 9_999_999_999_999 - at;
    let (sized, _) = read(base, None);
    assert_eq!(sized.digest.t, 9_999_999_999_999);
    let cap = u64::try_from(sized.digest_bytes).unwrap();
    let (capped, written) = read(base, Some(cap));
    assert!(
        u64::try_from(capped.digest_bytes).unwrap() <= cap,
        "{written}"
    );
    assert_eq!(lens_line(&capped.digest).unwrap(), format!("{written}\n"));
}

#[test]
fn rd_20c_the_lens_line_the_read_put_on_its_stream_validates_on_its_own() {
    let mut w = World::new();
    seed_days(&mut w, 2);
    let answer = w.answer(&request("how-it-decided", WIDE));
    let out = w.stream_lines(StreamName::Stdout);
    let events: Vec<String> = out
        .iter()
        .map(|l| {
            serde_json::from_str::<Value>(l).unwrap()["event"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    // The bootstrap line first (§3.1), the lens after the query it answers, and only the terminal
    // event after the lens.
    assert_eq!(events.first().map(String::as_str), Some("run"));
    assert_eq!(&events[events.len() - 2..], ["lens", "end"]);
    let query = events.iter().position(|e| e == "query").unwrap();
    assert!(query < events.len() - 2);
    let written = &out[out.len() - 2];
    let value: Value = serde_json::from_str(written).unwrap();
    assert!(validated_as_lens(&Validator::shipped().validate(&value)));
    // The bytes the read reports are the bytes it wrote, and the line the bound is measured on is
    // that line, byte for byte, its summaries and sections included.
    assert_eq!(answer.digest_bytes, written.len() + 1);
    assert_eq!(lens_line(&answer.digest).unwrap(), format!("{written}\n"));
}

#[test]
fn rd_20d_the_digest_names_the_records_the_answer_holds_in_rank_order() {
    let mut w = World::new();
    seed_days(&mut w, 3);
    // A budget that cuts, so the answer's records must stop where the digest does.
    let answer = w.answer(&budgeted("what-changed", PAST, 5, None, None));
    assert_eq!(answer.counts.in_window, 9);
    assert_eq!(ids(&answer.digest), answer_ids(&answer));
    assert_eq!(answer.digest.records.len(), answer.counts.answered);
    assert_eq!(answer.counts.answered, 5);
}

// ---- RD-21 the digest is bounded by the budget ----------------------------------------------------

#[test]
fn rd_21a_a_digest_names_at_most_the_budgets_records_and_counts_the_rest_as_excluded() {
    let mut w = World::new();
    seed_days(&mut w, 10);
    let answer = w.answer(&budgeted("everything", PAST, 7, None, None));
    assert_eq!(answer.counts.in_window, 30);
    assert_eq!(answer.digest.records.len(), 7);
    assert_eq!(answer.ranking.ranked.len(), 7);
    assert_eq!(answer.digest.loss.excluded, 23);
    assert_eq!(answer.counts.excluded, 23);
}

#[test]
fn rd_21b_a_bytes_budget_bounds_the_digest_line_and_raises_the_excluded_count() {
    let mut w = World::new();
    seed_days(&mut w, 10);
    let by_records = w.answer(&budgeted("everything", PAST, 7, None, None));
    let bound = u64::try_from(by_records.digest_bytes).unwrap() - 1;
    let by_bytes = w.answer(&budgeted("everything", PAST, 7, Some(bound), None));
    let named = by_bytes.digest.records.len();
    assert!(named < 7, "{named}");
    assert!(u64::try_from(by_bytes.digest_bytes).unwrap() <= bound);
    assert_eq!(by_bytes.digest_bytes, receipt_lens_bytes(&w, &by_bytes));
    assert_eq!(
        by_bytes.digest.loss.excluded,
        i64::try_from(30 - named).unwrap()
    );
}

#[test]
fn rd_21c_what_the_bound_excluded_is_nowhere_in_the_answer_and_the_count_accounts_for_all_of_it() {
    let mut w = World::new();
    seed_days(&mut w, 10);
    let wide = w.answer(&budgeted("what-ran", PAST, 100, None, None));
    let cut = w.answer(&budgeted("what-ran", PAST, 5, None, None));
    let all = ids(&wide.digest);
    assert_eq!(all.len(), 30);
    // The digest is the head of the wide order and names nothing else.
    assert_eq!(ids(&cut.digest), all[..5]);
    let named = answer_ids(&cut);
    for excluded in &all[5..] {
        assert!(!ids(&cut.digest).contains(excluded), "{excluded}");
        assert!(!named.contains(excluded), "{excluded}");
    }
    assert_eq!(named, all[..5]);
    assert_eq!(
        cut.digest.loss.excluded,
        i64::try_from(cut.counts.in_window - cut.digest.records.len()).unwrap()
    );
}

#[test]
fn rd_21d_a_window_that_fits_the_budget_excludes_nothing_and_says_the_loss_is_none() {
    let mut w = World::new();
    seed_days(&mut w, 3);
    let answer = w.answer(&request("everything", PAST));
    assert_eq!(answer.digest.records.len(), 9);
    assert_eq!(answer.digest.loss.excluded, 0);
    assert_eq!(answer.digest.loss.bound, LensLossBound::NoneInScope);
}

#[test]
fn rd_21e_an_empty_history_answers_with_an_empty_digest_that_excludes_nothing() {
    let mut w = World::new();
    let answer = w.answer(&request("everything", PAST));
    assert_eq!(answer.digest.records, []);
    assert_eq!(answer.digest.runs.as_deref(), Some(&[][..]));
    assert_eq!(answer.digest.loss.excluded, 0);
    assert_eq!(answer.digest.loss.bound, LensLossBound::NoneInScope);
    assert_eq!(lenses(&w).len(), 1);
}

// ---- RD-22 a digest never reads as complete -------------------------------------------------------

#[test]
fn rd_22a_a_truncated_digest_says_count_only_and_a_nonzero_count() {
    let mut w = World::new();
    seed_days(&mut w, 3);
    let cut = w.answer(&budgeted("everything", PAST, 2, None, None));
    let whole = w.answer(&request("everything", PAST));
    assert_eq!(cut.digest.loss.bound, LensLossBound::CountOnly);
    assert_eq!(cut.digest.loss.excluded, 7);
    assert_eq!(whole.digest.loss.bound, LensLossBound::NoneInScope);
    assert_eq!(
        (whole.digest.loss.excluded, whole.digest.loss.folded),
        (0, Some(0))
    );
    // Completeness is stated in `loss` and nowhere else.
    for answer in [&cut, &whole] {
        let loss = serde_json::to_value(&answer.digest.loss).unwrap();
        let mut keys: Vec<&String> = loss.as_object().unwrap().keys().collect();
        keys.sort();
        assert_eq!(keys, ["bound", "by", "excluded", "folded"]);
        let lens = serde_json::to_value(&answer.digest).unwrap();
        for key in ["complete", "truncated", "partial"] {
            assert!(lens.get(key).is_none(), "{key}");
        }
    }
}

#[test]
fn rd_22b_the_digests_size_stays_under_its_bound_as_history_grows() {
    let mut named = Vec::new();
    for runs in [3, 30, 300] {
        let mut w = World::new();
        seed_days(&mut w, runs);
        let answer = w.answer(&budgeted("everything", PAST, 20, Some(3072), None));
        let in_window = 3 * usize::try_from(runs).unwrap();
        assert_eq!(answer.counts.in_window, in_window);
        assert!(answer.digest_bytes <= 3072, "{}", answer.digest_bytes);
        // The bytes the read reports are the bytes the receipt holds.
        assert_eq!(answer.digest_bytes, receipt_lens_bytes(&w, &answer));
        let n = answer.digest.records.len();
        assert_eq!(
            answer.digest.loss.excluded,
            i64::try_from(in_window - n).unwrap()
        );
        named.push((n, answer.digest_bytes));
    }
    // Nine records fit whole; past that the bytes cut before the record count does.
    assert_eq!(named[0].0, 9);
    assert!(named[1].0 < 20 && named[2].0 < 20, "{named:?}");
    assert!(named[2].0 <= named[1].0, "{named:?}");
}

#[test]
fn rd_22c_the_digest_on_receipts_the_cores_writer_wrote_validates_against_its_schema() {
    let mut w = World::new();
    let first = writer_run(&mut w, T0, false);
    writer_run(&mut w, T0 + 1000, true);
    writer_run(&mut w, T0 + 2000, false);
    w.clock.set_wall(UnixMillis::new(millis(T0 + 10_000)));
    let answer = w.answer(&budgeted("what-changed", (0, T0 + 5000), 2, None, None));
    let own = w.records_of(&answer.run);
    let lens = own
        .iter()
        .find(|r| r.event.as_deref() == Some("lens"))
        .unwrap();
    assert!(validated_as_lens(&lens.validation), "{:?}", lens.validation);
    assert_eq!(answer.counts.in_window, 12);
    assert_eq!(answer.digest.records.len(), 2);
    // The other ten are excluded, four of them the first run's, folded into the third.
    assert_eq!(answer.digest.loss.excluded, 10);
    assert_eq!(answer.digest.loss.folded, Some(4));
    assert!(!ids(&answer.digest).iter().any(|id| id.starts_with(&first)));
}

// ---- RD-50 each entry carries a fixed summary -----------------------------------------------------

#[test]
fn rd_50a_a_lens_names_each_real_record_with_the_event_and_t_the_loader_reports() {
    let mut w = World::new();
    writer_run(&mut w, T0, false);
    let broke = writer_run(&mut w, T0 + 1000, true);
    writer_run(&mut w, T0 + 2000, false);
    w.clock.set_wall(UnixMillis::new(millis(T0 + 10_000)));
    let answer = w.answer(&request("what-changed", (0, T0 + 5000)));
    let load = w.load();
    let loaded = |run: &str, seq: i64| {
        load.bundles
            .iter()
            .flat_map(|b| b.records.iter())
            .find(|r| r.run == run && i64::try_from(r.seq).unwrap() == seq)
            .unwrap()
    };
    for entry in &answer.digest.records {
        let record = loaded(&entry.run, entry.seq);
        assert_eq!(entry.event, record.event);
        assert_eq!(entry.t, record.t.map(|t| i64::try_from(t).unwrap()));
    }
    for section in answer.digest.runs.as_deref().unwrap() {
        let status = match answer.ranking.outcomes[&section.run] {
            Outcome::Failed => OutcomeAssessmentStatus::Failed,
            Outcome::Undetermined => OutcomeAssessmentStatus::NotEstablished,
            Outcome::Succeeded => OutcomeAssessmentStatus::Succeeded,
        };
        assert_eq!(section.assessment.status, status);
    }
    let error = answer
        .digest
        .records
        .iter()
        .find(|e| e.run == broke && e.event.as_deref() == Some("error"))
        .unwrap();
    assert_eq!(error.code.as_deref(), Some("count.unreadable"));
    // Twelve records in the window, the first run folded into the third.
    assert_eq!(answer.counts.in_window, 12);
    assert_eq!(answer.digest.records.len(), 8);
    let lens = loaded(&answer.run, answer.digest.seq);
    assert!(validated_as_lens(&lens.validation), "{:?}", lens.validation);
}

fn seed_views(w: &mut World) {
    rich(w, &run_id(1), T0 - 4 * DAY, Kind::Ok);
    rich(w, &run_id(2), T0 - 3 * DAY, Kind::Failed);
    rich(w, &run_id(3), T0 - 2 * DAY, Kind::Warned);
    silent(w, &run_id(4), T0 - DAY);
}

#[test]
fn rd_50b_a_lens_entrys_summary_cannot_drift_from_the_record_it_names() {
    let mut w = World::new();
    seed_views(&mut w);
    let mut seen = 0;
    for view in [
        "what-ran",
        "what-failed",
        "what-changed",
        "how-it-decided",
        "everything",
    ] {
        let answer = w.answer(&budgeted(view, PAST, 100, None, None));
        let load = w.load();
        for entry in &answer.digest.records {
            let record = load
                .bundles
                .iter()
                .flat_map(|b| b.records.iter())
                .find(|r| r.run == entry.run && i64::try_from(r.seq).unwrap() == entry.seq)
                .unwrap();
            // Spec §6's code, read off the loaded record by the rule the schema states.
            let code = record
                .value
                .get("code")
                .and_then(Value::as_str)
                .filter(|_| matches!(record.event.as_deref(), Some("error" | "warning")))
                .filter(|c| format::code(c))
                .map(str::to_owned);
            assert_eq!(entry.event, record.event, "{view}");
            assert_eq!(
                entry.t,
                record.t.map(|t| i64::try_from(t).unwrap()),
                "{view}"
            );
            assert_eq!(entry.code, code, "{view}");
            let keys = serde_json::to_value(entry).unwrap();
            for key in keys.as_object().unwrap().keys() {
                assert!(
                    ["run", "seq", "event", "t", "code"].contains(&key.as_str()),
                    "{key}"
                );
            }
            seen += 1;
        }
    }
    assert_eq!(seen, 5 * 16);
}

#[test]
fn rd_50c_an_undated_record_is_named_with_no_t_rather_than_a_made_up_one() {
    let mut w = World::new();
    let run = run_id(1);
    w.receipt(
        &run,
        &[
            head(&run, 1, T0),
            json!({"event": "result", "seq": 2, "run": run, "_schema": {"id": "t.count", "version": "1.0.0"}}),
            json!({"t": T0 + 2, "seq": 3, "run": run, "value": 1}),
            end(&run, 4, T0 + 3, 0),
        ],
    );
    let load = w.load();
    let records: Vec<&LoadedRecord> = load.bundles[0].records.iter().collect();
    let undated = lens_entry(records[1]);
    assert_eq!(
        (undated.event.as_deref(), undated.t),
        (Some("result"), None)
    );
    let nameless = lens_entry(records[2]);
    assert_eq!(nameless.event, None);
    assert_eq!(nameless.t, Some(i64::try_from(T0 + 2).unwrap()));
    // The line built from them validates against the shipped schema.
    let accepted = plan_query(&budgeted("everything", WIDE, 100, None, None)).unwrap();
    let ranking = rank_records(accepted.view(), &records);
    let answers = QueryId {
        run: run_id(9),
        seq: 2,
    };
    let envelope = LineEnvelope {
        run: run_id(9),
        seq: 5,
        t: T0 + 10,
    };
    let spec = DigestSpec {
        query: &accepted,
        answers: &answers,
        session: None,
        envelope: &envelope,
        unread: false,
    };
    let ranked = ranking.records();
    let digested = digest_for(
        &spec,
        &ranked,
        Some(&ranking.outcomes),
        &std::collections::BTreeSet::new(),
    )
    .unwrap();
    assert_eq!(digested.records.len(), 4);
    let line: Value = serde_json::from_str(lens_line(&digested.lens).unwrap().trim_end()).unwrap();
    assert!(validated_as_lens(&Validator::shipped().validate(&line)));
}

#[test]
fn rd_50d_a_tool_owned_event_token_is_carried_verbatim() {
    let mut w = World::new();
    silent(&mut w, &run_id(1), T0 - DAY);
    let answer = w.answer(&request("what-changed", PAST));
    let result = &answer.digest.records[0];
    assert_eq!(result.event.as_deref(), Some("result"));
    let entry = serde_json::to_value(result).unwrap();
    assert!(entry.get("_schema").is_none() && entry.get("schema").is_none());
}

#[test]
fn rd_50e_a_lens_entrys_outcome_is_the_windows_not_the_digests_prefixs() {
    let mut w = World::new();
    let (ended, cut) = (run_id(1), run_id(2));
    dated(&mut w, &ended, T0 - 2 * DAY);
    w.receipt(
        &cut,
        &[
            head(&cut, 1, T0 - DAY),
            step(&cut, 2, T0 - DAY + 1),
            end(&cut, 3, T0 + 2 * DAY, 0),
        ],
    );
    // `how-it-decided` ranks the two steps first, so a bound of two cuts the first run's `end`.
    let answer = w.answer(&budgeted("how-it-decided", PAST, 2, None, None));
    assert_eq!(answer.digest.records.len(), 2);
    let sections = answer.digest.runs.as_deref().unwrap();
    let of = |run: &str| sections.iter().find(|s| s.run == run).unwrap();
    assert_eq!(
        of(&ended).assessment.status,
        OutcomeAssessmentStatus::Succeeded
    );
    assert_eq!(
        of(&cut).assessment.status,
        OutcomeAssessmentStatus::NotEstablished
    );
}

#[test]
fn a_digest_measured_at_an_envelope_the_writer_refuses_is_refused_too() {
    let mut w = World::new();
    seed_days(&mut w, 1);
    let load = w.load();
    let records: Vec<&LoadedRecord> = load.bundles[0].records.iter().collect();
    let accepted = plan_query(&budgeted("everything", WIDE, 100, Some(100_000), None)).unwrap();
    let ranking = rank_records(accepted.view(), &records);
    let ranked = ranking.records();
    let answers = QueryId {
        run: run_id(9),
        seq: 2,
    };
    let envelope = LineEnvelope {
        run: run_id(9),
        seq: 9_007_199_254_740_992,
        t: T0,
    };
    let spec = DigestSpec {
        query: &accepted,
        answers: &answers,
        session: None,
        envelope: &envelope,
        unread: false,
    };
    let refused = digest_for(
        &spec,
        &ranked,
        Some(&ranking.outcomes),
        &std::collections::BTreeSet::new(),
    );
    assert!(
        matches!(&refused, Err(Refusal::Invalid(Violation::Integer { at, .. })) if at == "/seq"),
        "{refused:?}"
    );
}
