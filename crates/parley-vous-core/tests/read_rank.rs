//! The view orders the answer (spec §9, §6.1, §1.2a): the test plan's rows RD-17, RD-18, RD-40 and
//! RD-19 (`docs/topics/parley-read/test-plan.md`), through the in-memory ports. Where the core
//! differs from the TypeScript reader is in `docs/topics/parley-read/core-query.md`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_query_common;

use parley_vous_core::port::UnixMillis;
use parley_vous_core::read::{
    LoadedRecord, Outcome, QueryAnswer, SchemaRef, Tier, UnvalidatedWhy, Validation, View,
    on_failure_surface, rank_records,
};
use read_query_common::{
    DAY, Kind, T0, WIDE, World, at, dated, end, error, events, head, ids, millis, placed, request,
    result, rich, run_id, silent, time_order, warning, writer_run,
};
use serde_json::{Value, json};

fn read(w: &mut World, view: &str) -> QueryAnswer {
    w.answer(&request(view, WIDE))
}

fn seed_three(w: &mut World) {
    rich(w, &run_id(1), T0 - 3 * DAY, Kind::Ok);
    rich(w, &run_id(2), T0 - 2 * DAY, Kind::Ok);
    rich(w, &run_id(3), T0 - DAY, Kind::Ok);
}

fn three(view: &str) -> QueryAnswer {
    let mut w = World::new();
    seed_three(&mut w);
    read(&mut w, view)
}

fn why(answer: &QueryAnswer, run: &str, seq: u64) -> String {
    placed(answer, run, seq).why.join(" ")
}

// ---- RD-17 the view's surface orders the answer --------------------------------------------------

#[test]
fn rd_17a_the_views_surface_ranks_above_the_records_that_do_not_touch_it() {
    let answer = three("what-changed");
    let ranked = &answer.ranking.ranked;
    let surface: Vec<_> = ranked.iter().filter(|r| r.tier == Tier::Surface).collect();
    assert_eq!(
        surface
            .iter()
            .map(|r| r.record.event.clone().unwrap())
            .collect::<Vec<_>>(),
        ["result", "result", "result"]
    );
    let last = surface.iter().map(|r| r.rank).max().unwrap();
    let off: Vec<_> = ranked.iter().filter(|r| r.tier != Tier::Surface).collect();
    assert_eq!(off.len(), 9);
    assert!(off.iter().all(|r| r.rank > last));
    assert_eq!(ranked.len(), 12);
    assert_eq!(answer.ranking.counts.failure, 0);
    assert!(surface[0].why.join(" ").contains("what-changed"));
}

#[test]
fn rd_17b_how_it_decided_puts_the_decisions_first() {
    let answer = three("how-it-decided");
    let records = answer.ranking.records();
    assert_eq!(events(&records[..3]), ["receipt.step"; 3]);
    assert!(!events(&records[3..]).contains(&"receipt.step".to_owned()));
    assert_eq!(time_order(&records[..3]), ids(&records[..3]));
    assert_eq!(time_order(&records[3..]), ids(&records[3..]));
}

#[test]
fn rd_17c_what_ran_puts_the_heads_and_the_ends_first() {
    let answer = three("what-ran");
    let records = answer.ranking.records();
    assert_eq!(
        events(&records[..6]),
        [
            "receipt.head",
            "end",
            "receipt.head",
            "end",
            "receipt.head",
            "end"
        ]
    );
    assert_eq!(
        events(&records[6..]),
        [
            "receipt.step",
            "result",
            "receipt.step",
            "result",
            "receipt.step",
            "result"
        ]
    );
}

#[test]
fn rd_17d_the_identity_view_ranks_nothing() {
    let answer = three("everything");
    let records = answer.ranking.records();
    assert_eq!(ids(&records), time_order(&records));
    assert!(
        answer
            .ranking
            .ranked
            .iter()
            .all(|r| r.tier == Tier::Surface)
    );
    assert!(!answer.ranking.implies_change);
}

#[test]
fn rd_17e_a_view_no_record_touches_leaves_the_time_order_alone_and_hides_nothing() {
    let mut w = World::new();
    silent(&mut w, &run_id(1), T0 - 2 * DAY);
    silent(&mut w, &run_id(2), T0 - DAY);
    let answer = read(&mut w, "how-it-decided");
    let records = answer.ranking.records();
    assert_eq!(records.len(), 6);
    assert_eq!(ids(&records), time_order(&records));
    assert!(answer.ranking.ranked.iter().all(|r| r.tier == Tier::Other));
    assert_eq!(answer.ranking.counts.surface, 0);
}

#[test]
fn rd_17f_two_records_stamped_the_same_millisecond_are_ordered_by_run_and_seq() {
    let mut w = World::new();
    let (a, b) = (run_id(7), run_id(3));
    w.receipt(&a, &[head(&a, 1, T0), end(&a, 2, T0, 0)]);
    w.receipt(&b, &[head(&b, 1, T0), end(&b, 2, T0, 0)]);
    let want = [
        format!("{b}:1"),
        format!("{b}:2"),
        format!("{a}:1"),
        format!("{a}:2"),
    ];
    // The load hands the records over in run and seq order already, so they are ranked reversed:
    // only the key's run and seq parts can put them back.
    let load = w.load();
    let mut records: Vec<&LoadedRecord> =
        load.bundles.iter().flat_map(|b| b.records.iter()).collect();
    records.reverse();
    assert_eq!(
        ids(&rank_records(View::Everything, &records).records()),
        want
    );
    let answer = read(&mut w, "everything");
    assert_eq!(ids(&answer.ranking.records()), want);
}

#[test]
fn rd_17g_rank_records_is_pure_and_its_order_does_not_depend_on_the_input_order() {
    let mut w = World::new();
    seed_three(&mut w);
    let load = w.load();
    let records: Vec<&LoadedRecord> = load.bundles.iter().flat_map(|b| b.records.iter()).collect();
    let before: Vec<LoadedRecord> = records.iter().map(|r| (*r).clone()).collect();
    let once = rank_records(View::WhatChanged, &records);
    let twice = rank_records(View::WhatChanged, &records);
    let mut reversed = records.clone();
    reversed.reverse();
    let shuffled = rank_records(View::WhatChanged, &reversed);
    assert_eq!(twice, once);
    assert_eq!(shuffled, once);
    assert_eq!(
        records.iter().map(|r| (*r).clone()).collect::<Vec<_>>(),
        before
    );
    let after = w.load();
    assert_eq!(after, load);
    assert!(
        after
            .bundles
            .iter()
            .flat_map(|b| b.records.iter())
            .all(|r| r.event.as_deref() != Some("query"))
    );
}

#[test]
fn rd_17h_a_record_with_no_usable_t_sorts_last_in_its_tier_rather_than_anywhere() {
    let mut w = World::new();
    let run = run_id(1);
    let mut undated = result(&run, 3, 0);
    undated["t"] = json!("soon");
    w.receipt(
        &run,
        &[
            undated,
            result(&run, 4, T0 + 10),
            head(&run, 1, T0),
            end(&run, 2, T0 + 20, 0),
        ],
    );
    let load = w.load();
    let records: Vec<&LoadedRecord> = load.bundles[0].records.iter().collect();
    let ranking = rank_records(View::WhatChanged, &records);
    assert_eq!(
        ids(&ranking.records()),
        [
            format!("{run}:4"),
            format!("{run}:3"),
            format!("{run}:1"),
            format!("{run}:2")
        ]
    );
    assert_eq!(ranking.ranked[1].tier, Tier::Surface);
    assert!(ranking.ranked[1].why.join(" ").contains("no usable t"));
    assert_eq!(ranking.ranked.len(), 4);
}

#[test]
fn rd_17i_an_undated_failed_peer_precedes_a_dated_succeeded_peer_in_a_change_view() {
    let mut w = World::new();
    let failed = run_id(1);
    let ok = run_id(2);
    let mut undated_failed = result(&failed, 2, 0);
    undated_failed["t"] = json!("soon");
    w.receipt(
        &failed,
        &[
            head(&failed, 1, T0),
            undated_failed,
            end(&failed, 3, T0 + 10, 2),
        ],
    );
    w.receipt(
        &ok,
        &[
            head(&ok, 1, T0),
            result(&ok, 2, T0 + 5),
            end(&ok, 3, T0 + 10, 0),
        ],
    );
    let load = w.load();
    let records: Vec<&LoadedRecord> = load.bundles.iter().flat_map(|b| &b.records).collect();
    let ranking = rank_records(View::WhatChanged, &records);
    let surface: Vec<_> = ranking
        .ranked
        .iter()
        .filter(|entry| entry.tier == Tier::Surface)
        .collect();
    assert_eq!(surface.len(), 2);
    assert_eq!(
        ids(&[&surface[0].record, &surface[1].record]),
        [format!("{failed}:2"), format!("{ok}:2"),]
    );
    assert_eq!(surface[0].outcome, Outcome::Failed);
    assert_eq!(surface[1].outcome, Outcome::Succeeded);
    assert!(
        surface[0]
            .why
            .iter()
            .any(|reason| reason == "no usable t, so it sorts last in its tier and outcome group"),
        "unexpected why: {:?}",
        surface[0].why
    );
}

// ---- RD-18 a purpose that implies a change puts the failures first -------------------------------

fn seed_pair(w: &mut World) {
    rich(w, &run_id(1), T0 - 2 * DAY, Kind::Failed);
    rich(w, &run_id(2), T0 - DAY, Kind::Ok);
}

#[test]
fn rd_18a_a_change_purpose_puts_the_failure_surface_first() {
    let mut w = World::new();
    seed_pair(&mut w);
    let answer = read(&mut w, "what-changed");
    let (failed, ok) = (run_id(1), run_id(2));
    assert!(answer.ranking.implies_change);
    let records = answer.ranking.records();
    assert_eq!(
        ids(&records[..2]),
        [format!("{failed}:3"), format!("{failed}:5")]
    );
    assert_eq!(events(&records[..2]), ["error", "end"]);
    assert_eq!(placed(&answer, &failed, 3).tier, Tier::Failure);
    assert!(why(&answer, &failed, 3).contains("failure surface"));
    assert_eq!(placed(&answer, &failed, 1).outcome, Outcome::Failed);
    assert_eq!(placed(&answer, &ok, 1).outcome, Outcome::Succeeded);
    // The failed run's head, off both surfaces, still ranks above the successful run's,
    assert!(at(&answer, &failed, 1) < at(&answer, &ok, 1));
    // and the successful run's result, on the surface, above every record off it.
    assert!(at(&answer, &ok, 4) < at(&answer, &failed, 1));
    assert_eq!(answer.ranking.counts.failure, 2);
    assert_eq!(records.len(), 8);
    // Every record carries the reasons it was placed by.
    assert!(answer.ranking.ranked.iter().all(|r| r.why.len() >= 3));
}

#[test]
fn rd_18b_a_view_that_implies_no_change_promotes_no_failure() {
    let (mut one, mut two) = (World::new(), World::new());
    seed_pair(&mut one);
    seed_pair(&mut two);
    let all = read(&mut one, "everything");
    let records = all.ranking.records();
    assert_eq!(ids(&records), time_order(&records));
    assert_eq!(all.ranking.counts.failure, 0);
    assert!(
        all.ranking
            .ranked
            .iter()
            .all(|r| matches!(r.outcome, Outcome::Failed | Outcome::Succeeded))
    );
    let ran = read(&mut two, "what-ran");
    assert!(!ran.ranking.implies_change);
    assert_eq!(ran.ranking.counts.failure, 0);
    let first = ran.ranking.records()[0];
    assert_eq!(
        (first.run.as_str(), first.seq, first.event.as_deref()),
        (run_id(1).as_str(), 1, Some("receipt.head"))
    );
}

#[test]
fn rd_18c_a_window_with_only_successes_ranks_by_surface_and_then_by_time() {
    let mut w = World::new();
    rich(&mut w, &run_id(1), T0 - 2 * DAY, Kind::Ok);
    rich(&mut w, &run_id(2), T0 - DAY, Kind::Ok);
    let answer = read(&mut w, "what-changed");
    assert!(answer.ranking.implies_change);
    assert_eq!(answer.ranking.counts.failure, 0);
    assert_eq!(answer.ranking.counts.succeeded_runs, 2);
    let records = answer.ranking.records();
    assert_eq!(
        ids(&records[..2]),
        [format!("{}:4", run_id(1)), format!("{}:4", run_id(2))]
    );
    assert_eq!(ids(&records[2..]), time_order(&records[2..]));
    assert_eq!(records.len(), 8);
}

#[test]
fn rd_18d_a_run_whose_end_the_window_does_not_hold_is_undetermined_not_guessed() {
    let mut w = World::new();
    rich(&mut w, &run_id(1), T0 - 3 * DAY, Kind::Failed);
    rich(&mut w, &run_id(2), T0 - 2 * DAY, Kind::Ok);
    rich(&mut w, &run_id(3), T0 - DAY, Kind::Ok);
    let answer = w.answer(&request("what-changed", (0, T0 - DAY + 1)));
    let outcomes = &answer.ranking.outcomes;
    assert_eq!(outcomes[&run_id(1)], Outcome::Failed);
    assert_eq!(outcomes[&run_id(2)], Outcome::Succeeded);
    assert_eq!(outcomes[&run_id(3)], Outcome::Undetermined);
    assert_eq!(answer.ranking.counts.undetermined_runs, 1);
    // The undetermined run is the latest and still ranks above the one known to have succeeded.
    assert!(at(&answer, &run_id(3), 1) < at(&answer, &run_id(2), 1));
    assert!(at(&answer, &run_id(1), 1) < at(&answer, &run_id(3), 1));
    assert!(why(&answer, &run_id(3), 1).contains("not established"));
}

#[test]
fn rd_18e_a_warning_in_a_run_that_succeeded_is_not_promoted_and_does_not_make_its_run_a_failed_one()
{
    let mut w = World::new();
    let run = run_id(1);
    rich(&mut w, &run, T0 - DAY, Kind::Warned);
    let answer = read(&mut w, "what-changed");
    let warned = placed(&answer, &run, 3);
    assert_eq!(warned.record.event.as_deref(), Some("warning"));
    assert_eq!(warned.tier, Tier::Other);
    assert_eq!(ids(&answer.ranking.records())[0], format!("{run}:4"));
    assert!(at(&answer, &run, 4) < at(&answer, &run, 3));
    assert_eq!(answer.ranking.counts.failure, 0);
    assert_eq!(answer.ranking.outcomes[&run], Outcome::Succeeded);
    assert_eq!(answer.ranking.counts.failed_runs, 0);
    assert_eq!(answer.ranking.ranked.len(), 5);
}

// ---- RD-40 under a change view a warning ranks with its run's failure ----------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fate {
    Succeeded,
    Failed,
    /// Its `end` is stamped ten days on, outside a window that closes at T0.
    Cut,
}

fn warned_run(w: &mut World, run: &str, at: u64, fate: Fate) {
    let middle = if fate == Fate::Failed {
        error(run, 3, at + 2)
    } else {
        result(run, 3, at + 2)
    };
    let closes = if fate == Fate::Cut {
        T0 + 10 * DAY
    } else {
        at + 3
    };
    let status = if fate == Fate::Failed { 2 } else { 0 };
    w.receipt(
        run,
        &[
            head(run, 1, at),
            warning(run, 2, at + 1),
            middle,
            end(run, 4, closes, status),
        ],
    );
}

#[test]
fn rd_40a_a_history_of_runs_that_warned_and_went_on_still_names_the_change_surface_first() {
    let mut w = World::new();
    for i in 0..25 {
        warned_run(
            &mut w,
            &run_id(i),
            T0 - u64::from(25 - i) * DAY,
            Fate::Succeeded,
        );
    }
    let answer = w.answer(&request("what-changed", (0, T0 + 1000)));
    assert_eq!(answer.counts.in_window, 100);
    let records = answer.ranking.records();
    // The issue's reproduction was a bound of 20 whose every record was a warning: the digest of 20
    // names 20 tool results and no warning, and counts the other 80 as excluded.
    assert_eq!(events(&records), vec!["result"; 20]);
    let named: Vec<&str> = answer
        .digest
        .records
        .iter()
        .map(|e| e.event.as_deref().unwrap())
        .collect();
    assert_eq!(named, vec!["result"; 20]);
    assert_eq!(answer.digest.loss.excluded, 80);
    assert_eq!(answer.ranking.counts.failure, 0);
}

#[test]
fn rd_40b_a_failed_runs_warning_is_promoted_with_its_failure_and_a_succeeded_runs_is_not() {
    let mut w = World::new();
    let (failed, ok) = (run_id(1), run_id(2));
    warned_run(&mut w, &failed, T0 - 2 * DAY, Fate::Failed);
    warned_run(&mut w, &ok, T0 - DAY, Fate::Succeeded);
    let answer = read(&mut w, "what-changed");
    let records = answer.ranking.records();
    assert_eq!(
        ids(&records[..3]),
        [
            format!("{failed}:2"),
            format!("{failed}:3"),
            format!("{failed}:4")
        ]
    );
    assert_eq!(events(&records[..3]), ["warning", "error", "end"]);
    assert!(
        answer.ranking.ranked[..3]
            .iter()
            .all(|r| r.tier == Tier::Failure)
    );
    assert_eq!(answer.ranking.counts.failure, 3);
    assert_eq!(placed(&answer, &ok, 3).tier, Tier::Surface);
    assert_eq!(placed(&answer, &ok, 2).tier, Tier::Other);
    assert!(at(&answer, &ok, 3) < at(&answer, &ok, 2));
    assert!(why(&answer, &ok, 2).contains("not established as failed"));
    assert_eq!(records.len(), 8);
}

#[test]
fn rd_40c_a_warning_in_a_run_whose_outcome_is_undetermined_is_not_promoted() {
    let mut w = World::new();
    let (cut, ok) = (run_id(1), run_id(2));
    warned_run(&mut w, &cut, T0 - 2 * DAY, Fate::Cut);
    warned_run(&mut w, &ok, T0 - DAY, Fate::Succeeded);
    let answer = w.answer(&request("what-changed", (0, T0)));
    assert_eq!(answer.ranking.outcomes[&cut], Outcome::Undetermined);
    assert_eq!(placed(&answer, &cut, 2).tier, Tier::Other);
    assert_eq!(answer.ranking.counts.failure, 0);
    assert!(at(&answer, &cut, 2) < at(&answer, &ok, 2));
    assert_eq!(answer.ranking.ranked.len(), 7);
}

#[test]
fn rd_40d_what_failed_keeps_every_warning_on_its_surface() {
    let mut w = World::new();
    let (failed, ok) = (run_id(1), run_id(2));
    warned_run(&mut w, &failed, T0 - 2 * DAY, Fate::Failed);
    warned_run(&mut w, &ok, T0 - DAY, Fate::Succeeded);
    let answer = read(&mut w, "what-failed");
    assert_eq!(placed(&answer, &failed, 2).tier, Tier::Surface);
    assert_eq!(placed(&answer, &ok, 2).tier, Tier::Surface);
    let surface: Vec<_> = answer
        .ranking
        .ranked
        .iter()
        .filter(|r| r.tier == Tier::Surface)
        .collect();
    assert_eq!(
        surface
            .iter()
            .map(|r| r.record.event.clone().unwrap())
            .collect::<Vec<_>>(),
        ["warning", "error", "end", "warning"]
    );
    assert_eq!(surface.iter().map(|r| r.rank).max(), Some(surface.len()));
    assert!(on_failure_surface(&placed(&answer, &ok, 2).record));
    assert_eq!(answer.ranking.ranked.len(), 8);
}

// ---- RD-19 ranking reorders and never filters ----------------------------------------------------

#[test]
fn rd_19a_all_five_views_answer_with_the_same_records_and_only_the_order_differs() {
    let mut orders: Vec<Vec<String>> = Vec::new();
    for view in View::ALL {
        let mut w = World::new();
        rich(&mut w, &run_id(1), T0 - 3 * DAY, Kind::Failed);
        rich(&mut w, &run_id(2), T0 - 2 * DAY, Kind::Warned);
        rich(&mut w, &run_id(3), T0 - DAY, Kind::Ok);
        orders.push(ids(&read(&mut w, view.as_str()).ranking.records()));
    }
    let held: Vec<Vec<String>> = orders
        .iter()
        .map(|o| {
            let mut s = o.clone();
            s.sort();
            s
        })
        .collect();
    assert!(held.iter().all(|h| *h == held[0]));
    assert_eq!(orders[0].len(), 13);
    assert!(orders.iter().any(|o| *o != orders[0]));
}

#[test]
fn rd_19b_the_golden_case_on_receipts_the_cores_writer_wrote() {
    let mut w = World::new();
    let first = writer_run(&mut w, T0, false);
    let broke = writer_run(&mut w, T0 + 1000, true);
    let third = writer_run(&mut w, T0 + 2000, false);
    w.clock.set_wall(UnixMillis::new(millis(T0 + 10_000)));
    let window = (0, T0 + 5000);
    let all = w.answer(&request("everything", window));
    let records = all.ranking.records();
    assert_eq!(ids(&records), time_order(&records));
    // Twelve records in the window; the two successful runs are one invocation with one result,
    // so both answers name the second for both: 8 of the 12, with 4 folded (RD-90).
    assert_eq!(all.counts.in_window, 12);
    assert_eq!(records.len(), 8);
    assert_eq!(all.counts.folded, 4);
    let answer = w.answer(&request("what-changed", window));
    assert_eq!(answer.counts.folded, 4);
    let mut held = ids(&answer.ranking.records());
    let mut held_all = ids(&records);
    held.sort();
    held_all.sort();
    assert_eq!(held, held_all);
    assert!(!held.iter().any(|id| id.starts_with(&first)));
    let outcomes = &answer.ranking.outcomes;
    assert_eq!(
        (outcomes[&broke], outcomes[&first], outcomes[&third]),
        (Outcome::Failed, Outcome::Succeeded, Outcome::Succeeded)
    );
    let top: Vec<(String, String)> = answer.ranking.records()[..2]
        .iter()
        .map(|r| (r.run.clone(), r.event.clone().unwrap()))
        .collect();
    assert_eq!(
        top,
        [
            (broke.clone(), "error".to_owned()),
            (broke.clone(), "end".to_owned())
        ]
    );
    let results: Vec<_> = answer
        .ranking
        .ranked
        .iter()
        .filter(|r| r.record.event.as_deref() == Some("result"))
        .collect();
    assert_eq!(results.len(), 1);
    for r in results {
        assert_eq!(r.tier, Tier::Surface);
        let own = answer.ranking.ranked.iter().filter(|o| {
            o.record.run == r.record.run && o.record.event.as_deref() != Some("result")
        });
        assert!(own.into_iter().all(|o| o.rank > r.rank));
    }
    assert_eq!(
        (answer.load.counts.invalid, answer.load.counts.quarantined),
        (0, 0)
    );
}

/// A record of `template`'s shape at another place in another run.
fn like(template: &LoadedRecord, run: &str, seq: u64, t: u64, members: &Value) -> LoadedRecord {
    let mut r = template.clone();
    run.clone_into(&mut r.run);
    r.seq = seq;
    r.t = Some(t);
    let mut value = members.clone();
    value["run"] = json!(run);
    value["seq"] = json!(seq);
    value["t"] = json!(t);
    r.event = value["event"].as_str().map(str::to_owned);
    r.validation = match value.get("_schema").and_then(Value::as_object) {
        Some(s) => {
            let id = s
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let version = s
                .get("version")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            if id.starts_with("parley-vous.") {
                Validation::Validated {
                    schema: SchemaRef { id, version },
                }
            } else {
                Validation::Unvalidated {
                    schema: Some(SchemaRef { id, version }),
                    why: UnvalidatedWhy::ToolOwned,
                }
            }
        }
        None => Validation::Unvalidated {
            schema: None,
            why: UnvalidatedWhy::NoSchemaRef,
        },
    };
    r.value = value;
    r
}

#[test]
fn rd_19c_six_thousand_records_rank_in_one_pass_with_the_full_set_returned_in_rank_order() {
    let mut w = World::new();
    dated(&mut w, &run_id(0), T0);
    let load = w.load();
    let template = &load.bundles[0].records[0];
    let mut records: Vec<LoadedRecord> = Vec::new();
    for i in 0..1000_u32 {
        let run = run_id(i);
        let t = T0 - u64::from(1000 - i) * 1000;
        let failed = i % 10 == 0;
        let fifth = if failed {
            error(&run, 5, t + 4)
        } else {
            result(&run, 5, t + 4)
        };
        for (seq, line) in [
            head(&run, 1, t),
            read_query_common::step(&run, 2, t + 1),
            read_query_common::step(&run, 3, t + 2),
            warning(&run, 4, t + 3),
            fifth,
            end(&run, 6, t + 5, if failed { 2 } else { 0 }),
        ]
        .iter()
        .enumerate()
        {
            let seq = u64::try_from(seq).unwrap() + 1;
            records.push(like(template, &run, seq, line["t"].as_u64().unwrap(), line));
        }
    }
    let refs: Vec<&LoadedRecord> = records.iter().collect();
    let small = rank_records(View::WhatChanged, &refs[..1000]);
    let ranking = rank_records(View::WhatChanged, &refs);
    assert_eq!(small.ranked.len(), 1000);
    assert_eq!(ranking.ranked.len(), 6000);
    let unique: std::collections::BTreeSet<String> = ids(&ranking.records()).into_iter().collect();
    assert_eq!(unique.len(), 6000);
    assert_eq!(ranking.counts.failed_runs, 100);
    assert_eq!(
        ranking.ranked.iter().map(|r| r.rank).collect::<Vec<_>>(),
        (1..=6000).collect::<Vec<_>>()
    );
    // The failed runs' 300 failure-surface records, then the 900 results.
    assert!(
        ranking.ranked[..300]
            .iter()
            .all(|r| r.tier == Tier::Failure)
    );
    assert!(
        ranking.ranked[300..1200]
            .iter()
            .all(|r| r.tier == Tier::Surface)
    );
    // The bound is a wall clock and is not asserted (as RD-90g): the order is one sort of the
    // keys, O(n log n), with the outcomes taken in one pass before it.
}

// ---- where the core is not the TypeScript reader (core-query.md) ---------------------------------

#[test]
fn a_tools_own_end_or_error_is_no_evidence_of_an_outcome_and_is_its_result() {
    let mut w = World::new();
    let run = run_id(1);
    let mut own_end = end(&run, 2, T0 + 1, 2);
    own_end["_schema"] = json!({"id": "t.end", "version": "1.0.0"});
    let mut own_error = error(&run, 3, T0 + 2);
    own_error["_schema"] = json!({"id": "t.error", "version": "1.0.0"});
    w.receipt(&run, &[head(&run, 1, T0), own_end, own_error]);
    let answer = read(&mut w, "what-changed");
    // Neither makes the run failed or succeeded: no protocol `end` or `error` is in the window.
    assert_eq!(answer.ranking.outcomes[&run], Outcome::Undetermined);
    assert_eq!(answer.ranking.counts.failure, 0);
    // Both are the tool's results, on what-changed's surface, and on no failure surface.
    assert_eq!(placed(&answer, &run, 2).tier, Tier::Surface);
    assert_eq!(placed(&answer, &run, 3).tier, Tier::Surface);
    assert!(!on_failure_surface(&placed(&answer, &run, 2).record));
    let ran = read(&mut w, "what-ran");
    assert_eq!(placed(&ran, &run, 2).tier, Tier::Other);
}

#[test]
fn runs_stamped_the_same_millisecond_are_ordered_by_the_bytes_of_their_ids() {
    let mut w = World::new();
    let (upper, lower) = ("01M81NYC9E28S33150VJBZZZZZ", "01m81nyc9e28s33150vjb00000");
    w.receipt(upper, &[head(upper, 1, T0)]);
    w.receipt(lower, &[head(lower, 1, T0)]);
    let load = w.load();
    let mut records: Vec<&LoadedRecord> =
        load.bundles.iter().flat_map(|b| b.records.iter()).collect();
    // Ranked in the reverse of the load's order, so the order below is the key's own.
    records.reverse();
    // By bytes `Z` (0x5A) is before `m` (0x6D); a locale's order would put the lower case first.
    assert_eq!(
        ids(&rank_records(View::Everything, &records).records()),
        [format!("{upper}:1"), format!("{lower}:1")]
    );
}

#[test]
fn a_null_schema_stamp_does_not_abort_ranking_and_agrees_with_unattributed_contract() {
    let mut w = World::new();
    let run = run_id(1);
    let mut null_result = result(&run, 2, T0 + 1);
    null_result["_schema"] = Value::Null;
    let mut null_error = error(&run, 3, T0 + 2);
    null_error["_schema"] = Value::Null;
    let valid_neighbor = result(&run, 4, T0 + 3);
    w.receipt(
        &run,
        &[head(&run, 1, T0), null_result, null_error, valid_neighbor],
    );
    let answer = read(&mut w, "what-changed");
    assert_eq!(answer.ranking.ranked.len(), 4);
    // The null-stamped result is unattributed (no string _schema.id) and non-protocol, so it is
    // tool-owned on what-changed's surface, matching its valid neighboring result.
    assert_eq!(placed(&answer, &run, 2).tier, Tier::Surface);
    assert_eq!(placed(&answer, &run, 4).tier, Tier::Surface);
    // The null-stamped error has no string _schema.id, so it is not a protocol error under
    // contracts Table 3b-i (flyingrobots/parley-vous#584): it does not establish failure and is
    // placed on what-changed's surface like any other non-protocol record.
    assert_eq!(placed(&answer, &run, 3).tier, Tier::Surface);
    assert_eq!(answer.ranking.outcomes[&run], Outcome::Undetermined);
}
