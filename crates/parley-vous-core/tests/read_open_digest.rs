//! The drill-down against the core's own digest and deadline (spec §9, §6, §1.3): the test plan's
//! rows RD-30b, RD-34a and RD-74a (`docs/topics/parley-read/test-plan.md`), through the in-memory
//! ports. The reference is `docs/topics/parley-read/core-drilldown.md`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_query_common;

mod read_local_user;
use parley_vous_core::port::{Clock, UnixMillis};
use parley_vous_core::read::{
    AskerRequest, BudgetBound, BudgetPhase, LoadedRecord, OpenAnswer, OpenBudgetRequest,
    OpenDeclined, OpenOutcome, OpenOutcomeKind, OpenRequest, QueryOptions, RecordRequest,
    ReuseReason, Validation, WindowRequest,
};
use read_local_user::open_records;
use read_query_common::{
    Scripted, T0, WIDE, World, answered, budgeted, end, head, millis, run_id, step, writer_run,
};
use serde_json::{Value, json};

fn ask(view: &str, window: (u64, u64), ids: &[(String, u64)], ms: Option<u64>) -> OpenRequest {
    OpenRequest {
        asker: Some(AskerRequest {
            tool: Some("t".to_owned()),
            ..AskerRequest::default()
        }),
        view: Some(view.to_owned()),
        window: Some(WindowRequest {
            from: Some(json!(window.0)),
            to: Some(json!(window.1)),
            ..WindowRequest::default()
        }),
        records: Some(
            ids.iter()
                .map(|(run, seq)| RecordRequest {
                    run: Some(run.clone()),
                    seq: Some(json!(seq)),
                })
                .collect(),
        ),
        budget: ms.map(|ms| OpenBudgetRequest {
            bytes: None,
            ms: Some(json!(ms)),
        }),
        ..OpenRequest::default()
    }
}

fn open_on<C: Clock>(w: &mut World, clock: &mut C, request: &OpenRequest) -> OpenOutcome {
    open_records(
        &mut w.fs,
        &w.env,
        clock,
        &mut w.random,
        &mut w.streams,
        request,
        &QueryOptions::default(),
    )
    .unwrap()
}

fn opened(outcome: OpenOutcome) -> OpenAnswer {
    match outcome {
        OpenOutcome::Answered(answer) => *answer,
        OpenOutcome::Refused(r) => panic!("refused: {r:?}"),
        OpenOutcome::Declined(d) => panic!("declined: {:?}", d.decline),
    }
}

fn declined(outcome: OpenOutcome) -> OpenDeclined {
    match outcome {
        OpenOutcome::Declined(d) => *d,
        OpenOutcome::Refused(r) => panic!("refused: {r:?}"),
        OpenOutcome::Answered(_) => panic!("the drill-down answered; it should have declined"),
    }
}

fn record_of(answer: &OpenAnswer, i: usize) -> &LoadedRecord {
    answer.opened[i].record.as_ref().unwrap()
}

/// Head, four decisions, end, from seq 1 to 6, ending with `status`.
fn five_steps(w: &mut World, run: &str, status: u64) {
    w.receipt(
        run,
        &[
            head(run, 1, T0),
            step(run, 2, T0 + 2),
            step(run, 3, T0 + 3),
            step(run, 4, T0 + 4),
            step(run, 5, T0 + 5),
            end(run, 6, T0 + 100, status),
        ],
    );
}

// ---- RD-30b every id a digest names opens to the record the read answered with -------------------

#[test]
fn rd_30b_every_id_a_digest_names_opens_to_the_record_the_read_answered_with() {
    let mut w = World::new();
    let (a, b) = (run_id(1), run_id(2));
    five_steps(&mut w, &a, 0);
    five_steps(&mut w, &b, 2);
    let read = answered(w.ask(&budgeted("what-failed", WIDE, 5, None, None)));
    assert_eq!(read.digest.records.len(), 5);
    let ids: Vec<(String, u64)> = read
        .digest
        .records
        .iter()
        .map(|r| (r.run.clone(), u64::try_from(r.seq).unwrap()))
        .collect();
    let mut clock = w.clock.clone();
    let answer = opened(open_on(
        &mut w,
        &mut clock,
        &ask("what-failed", WIDE, &ids, None),
    ));
    let kinds: Vec<_> = answer.opened.iter().map(|o| o.outcome).collect();
    assert_eq!(kinds, [OpenOutcomeKind::Opened; 5]);
    let answered = read.ranking.records();
    for (i, r) in answered.iter().enumerate() {
        assert_eq!(&record_of(&answer, i).value, &r.value, "rank {i}");
        assert_eq!(
            (
                record_of(&answer, i).run.as_str(),
                record_of(&answer, i).seq
            ),
            (r.run.as_str(), r.seq)
        );
    }
}

// ---- RD-34a every id a real digest names opens -----------------------------------------------------

#[test]
fn rd_34a_every_id_a_digest_the_cores_writer_wrote_names_opens() {
    let mut w = World::new();
    writer_run(&mut w, T0, false);
    let broke = writer_run(&mut w, T0 + 1000, true);
    writer_run(&mut w, T0 + 2000, false);
    w.clock.set_wall(UnixMillis::new(millis(T0 + 10_000)));
    let window = (0, T0 + 5000);
    let read = answered(w.ask(&budgeted("what-changed", window, 4, None, None)));
    // The ids come from the lens as the receipt holds it, not from the answer: a cold reader has
    // the receipt and nothing else.
    let load = w.load();
    let lens = load
        .bundles
        .iter()
        .find(|b| b.run == read.run)
        .unwrap()
        .records
        .iter()
        .find(|r| r.event.as_deref() == Some("lens"))
        .unwrap();
    let ids: Vec<(String, u64)> = lens.value["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r: &Value| {
            (
                r["run"].as_str().unwrap().to_owned(),
                r["seq"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(ids.len(), 4);
    let mut clock = w.clock.clone();
    let answer = opened(open_on(
        &mut w,
        &mut clock,
        &ask("what-changed", window, &ids, None),
    ));
    let returned: Vec<(String, u64)> = answer
        .opened
        .iter()
        .map(|o| (o.id.run.clone(), o.id.seq))
        .collect();
    assert_eq!(returned, ids);
    for (o, (run, seq)) in answer.opened.iter().zip(&ids) {
        let r = o.record.as_ref().unwrap();
        assert_eq!((&r.run, r.seq), (run, *seq));
    }
    assert!(
        answer
            .opened
            .iter()
            .all(|o| o.outcome == OpenOutcomeKind::Opened)
    );
    let top = &answer.opened[0];
    let record = top.record.as_ref().unwrap();
    assert_eq!(
        (record.run.as_str(), record.event.as_deref()),
        (broke.as_str(), Some("error"))
    );
    let ruling = top.bundle.as_ref().unwrap();
    assert!(ruling.reuse.unavailable);
    assert!(ruling.reuse.reasons.contains(&ReuseReason::StatusNonzero));
    for o in &answer.opened {
        let loaded = load
            .bundles
            .iter()
            .find(|b| b.run == o.id.run)
            .unwrap()
            .records
            .iter()
            .find(|r| r.seq == o.id.seq)
            .unwrap();
        let got = o.record.as_ref().unwrap();
        assert_eq!(got.value, loaded.value);
        assert_eq!(got.validation, loaded.validation);
    }
}

// ---- RD-74a the drill-down applies the read's deadline ----------------------------------------------

#[test]
fn rd_74a_a_drill_down_past_its_deadline_declines_and_opens_nothing() {
    let mut w = World::new();
    let a = run_id(1);
    five_steps(&mut w, &a, 0);
    let ids = [(a.clone(), 2), (a.clone(), 3)];
    // The call, then after the load: 41 ms against 40.
    let mut late = Scripted::new(&[0, 41]);
    let out = declined(open_on(
        &mut w,
        &mut late,
        &ask("everything", WIDE, &ids, Some(40)),
    ));
    assert_eq!(out.status, 2);
    assert_eq!(out.decline.bound, BudgetBound::Ms);
    assert_eq!(out.decline.phase, BudgetPhase::Load);
    assert_eq!(
        (out.decline.measured.ms, out.decline.at_least.ms),
        (Some(41), Some(41))
    );
    assert_eq!(out.decline.sufficient.ms, None);
    let load = w.load();
    let own = load.bundles.iter().find(|b| b.run == out.run).unwrap();
    assert_eq!(own.status, Some(2));
    let query = own
        .records
        .iter()
        .find(|r| r.event.as_deref() == Some("query"))
        .unwrap();
    assert!(matches!(query.validation, Validation::Validated { .. }));
    assert_eq!(query.value["budget"], json!({"records": 2, "ms": 40}));
    let error = own
        .records
        .iter()
        .find(|r| r.event.as_deref() == Some("error"))
        .unwrap();
    assert_eq!(error.value["code"], json!("query.over_budget"));
    assert!(
        !own.records
            .iter()
            .any(|r| r.event.as_deref() == Some("receipt.step")
                && r.value["detail"].get("opened").is_some())
    );

    // Past it only after the ids were opened: the last check, so the time spent is sufficient.
    let mut after = Scripted::new(&[0, 10, 41]);
    let out = declined(open_on(
        &mut w,
        &mut after,
        &ask("everything", WIDE, &ids, Some(40)),
    ));
    assert_eq!(out.decline.phase, BudgetPhase::Open);
    assert_eq!(
        (out.decline.sufficient.ms, out.decline.at_least.ms),
        (Some(41), None)
    );
    assert_eq!(out.status, 2);
    let load = w.load();
    let own = load.bundles.iter().find(|b| b.run == out.run).unwrap();
    assert_eq!(own.status, Some(2));
    let error = own
        .records
        .iter()
        .find(|r| r.event.as_deref() == Some("error"))
        .unwrap();
    assert_eq!(error.value["code"], json!("query.over_budget"));
    assert_eq!(error.value["detail"]["phase"], json!("open"));
    assert!(
        !own.records
            .iter()
            .any(|r| r.event.as_deref() == Some("receipt.step")
                && r.value["detail"].get("opened").is_some())
    );

    // Met exactly: every id opens, and the clock was read at the call, after the load and after
    // the opening.
    let mut exact = Scripted::new(&[0, 40, 40]);
    let answer = opened(open_on(
        &mut w,
        &mut exact,
        &ask("everything", WIDE, &ids, Some(40)),
    ));
    // Every id asked for opens, in the order asked: a partial or empty answer fails.
    let got: Vec<(String, u64, OpenOutcomeKind)> = answer
        .opened
        .iter()
        .map(|o| (o.id.run.clone(), o.id.seq, o.outcome))
        .collect();
    let want: Vec<(String, u64, OpenOutcomeKind)> = ids
        .iter()
        .map(|(run, seq)| (run.clone(), *seq, OpenOutcomeKind::Opened))
        .collect();
    assert_eq!(got, want);
    assert_eq!(exact.taken, 3);
    let budget = answer.accepted.query().budget();
    assert_eq!((budget.records, budget.ms), (2, Some(40)));
}
