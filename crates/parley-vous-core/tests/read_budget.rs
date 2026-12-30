//! A read within its budget, and one that declines (spec §9, §6, §3.4): the test plan's rows
//! RD-70 to RD-73 (`docs/topics/parley-read/test-plan.md`), and the warning a read gives for the
//! lines it held back (flyingrobots/parley-vous#198), through the in-memory ports. Where the core
//! differs from the TypeScript reader is in `docs/topics/parley-read/core-digest.md`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_query_common;

use std::collections::BTreeSet;

use parley_vous_core::port::{Access, Filesystem, StreamName};
use parley_vous_core::read::{
    BudgetBound, BudgetPhase, DigestSpec, LineEnvelope, LoadedRecord, QueryDeclined, QueryId,
    Validation, Validator, digest_for, plan_query, rank_records, sufficient_bytes,
};
use read_query_common::{
    DAY, RealClock, Scripted, T0, World, answered, budgeted, dated, declined, request, run_id,
};
use serde_json::{Value, json};

const PAST: (u64, u64) = (0, T0 + DAY);
const HOUR: u64 = 3_600_000;

fn seeded() -> World {
    let mut w = World::new();
    for i in 0..3 {
        dated(&mut w, &run_id(i), T0 - u64::from(3 - i) * 1000);
    }
    w
}

fn decline_on(w: &mut World, script: &[u64], ms: u64) -> QueryDeclined {
    let mut clock = Scripted::new(script);
    declined(w.ask_on(
        &mut clock,
        &budgeted("everything", PAST, 20, None, Some(ms)),
    ))
}

/// The decisions of the `receipt.step` lines in a receipt, in order.
fn steps(w: &World, receipt: &str) -> Vec<String> {
    w.receipt_lines(receipt)
        .iter()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .filter(|v| v["event"] == json!("receipt.step"))
        .map(|v| v["decision"].as_str().unwrap().to_owned())
        .collect()
}

fn events(w: &World, receipt: &str) -> Vec<String> {
    w.receipt_lines(receipt)
        .iter()
        .map(|l| {
            serde_json::from_str::<Value>(l).unwrap()["event"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect()
}

// ---- RD-70 budget.ms is a deadline checked between phases -----------------------------------------

#[test]
fn rd_70a_an_ms_deadline_met_exactly_answers() {
    let mut w = seeded();
    let mut clock = Scripted::new(&[0, 10, 20, 100]);
    let answer = answered(w.ask_on(
        &mut clock,
        &budgeted("everything", PAST, 20, None, Some(100)),
    ));
    assert_eq!(answer.status, 0);
    assert_eq!(answer.digest.records.len(), 9);
    // The call, then after the load, after the ranking and before the digest.
    assert_eq!(clock.taken, 4);
}

#[test]
fn rd_70b_a_load_that_alone_passes_the_deadline_declines_before_ranking() {
    let mut w = seeded();
    let out = decline_on(&mut w, &[0, 101], 100);
    assert_eq!(out.decline.phase, BudgetPhase::Load);
    assert_eq!(out.decline.bound, BudgetBound::Ms);
    assert_eq!(out.decline.at_least.ms, Some(101));
    assert_eq!(out.decline.sufficient.ms, None);
    assert!(
        !steps(&w, &out.receipt)
            .iter()
            .any(|s| s.starts_with("ranked"))
    );
    assert!(!events(&w, &out.receipt).contains(&"lens".to_owned()));
}

#[test]
fn rd_70c_a_deadline_passed_during_the_ranking_declines_before_the_digest() {
    let mut w = seeded();
    let out = decline_on(&mut w, &[0, 10, 101], 100);
    assert_eq!(out.decline.phase, BudgetPhase::Rank);
    assert_eq!(out.decline.at_least.ms, Some(101));
    assert!(
        steps(&w, &out.receipt)
            .iter()
            .any(|s| s.starts_with("ranked"))
    );
    assert!(!events(&w, &out.receipt).contains(&"lens".to_owned()));
}

#[test]
fn rd_70d_a_deadline_passed_before_the_digest_names_the_ms_that_suffices() {
    let mut w = seeded();
    let out = decline_on(&mut w, &[0, 10, 20, 150], 100);
    assert_eq!(out.decline.phase, BudgetPhase::Digest);
    assert_eq!(out.decline.sufficient.ms, Some(150));
    assert_eq!(out.decline.at_least.ms, None);
    let mut clock = Scripted::new(&[0, 10, 20, 150]);
    let again = answered(w.ask_on(
        &mut clock,
        &budgeted("everything", PAST, 20, None, Some(150)),
    ));
    assert_eq!(again.status, 0);
}

// ---- RD-71 a read that declines is a recorded run --------------------------------------------------

#[test]
fn rd_71a_a_declined_read_is_a_recorded_run_that_ends_with_a_structured_error() {
    let mut w = seeded();
    let out = decline_on(&mut w, &[0, 101], 100);
    assert_eq!(out.status, 2);
    let own = w.records_of(&out.run);
    let of = |event: &str| -> Vec<&LoadedRecord> {
        own.iter()
            .filter(|r| r.event.as_deref() == Some(event))
            .collect()
    };
    let validated = |r: &LoadedRecord, id: &str| matches!(&r.validation, Validation::Validated { schema } if schema.id == id);
    assert_eq!(of("query").len(), 1);
    assert!(validated(of("query")[0], "parley-vous.query"));
    let errors = of("error");
    assert_eq!(errors.len(), 1);
    let error = errors[0];
    assert!(
        validated(error, "parley-vous.error"),
        "{:?}",
        error.validation
    );
    assert_eq!(error.value["code"], json!("query.over_budget"));
    assert_eq!(error.value["measured"], json!(101));
    assert_eq!(error.value["limit"], json!(100));
    assert!(
        error.value["remedy"]
            .as_str()
            .unwrap()
            .contains("budget.ms")
    );
    let mut keys: Vec<&String> = error.value["detail"].as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "at_least",
            "bound",
            "given",
            "measured",
            "phase",
            "sufficient"
        ]
    );
    assert_eq!(
        error.value["detail"]["given"],
        json!({"records": 20, "ms": 100})
    );
    assert_eq!(of("lens").len(), 0);
    assert_eq!(of("end")[0].value["status"], json!(2));
}

#[test]
fn rd_71b_a_decline_is_not_a_refusal_the_next_read_sees_it() {
    let mut w = seeded();
    let out = decline_on(&mut w, &[0, 10, 101], 100);
    assert_eq!(out.query.run, out.run);
    assert!(w.exists(&out.receipt));
    assert!(out.recorded);
    let next = w.answer(&request("everything", (0, T0 + 1000 * DAY)));
    let seen = next
        .load
        .bundles
        .iter()
        .flat_map(|b| b.records.iter())
        .any(|r| r.run == out.run && r.seq == out.query.seq && r.event.as_deref() == Some("query"));
    assert!(seen);
}

// ---- RD-72 a bytes budget too small for an empty digest declines ------------------------------------

#[test]
fn rd_72a_a_bytes_budget_that_cannot_hold_an_empty_digest_declines_and_names_the_size_that_would() {
    let mut w = seeded();
    let first = declined(w.ask(&budgeted("everything", PAST, 20, Some(1), None)));
    assert_eq!(
        (first.decline.phase, first.decline.bound),
        (BudgetPhase::Digest, BudgetBound::Bytes)
    );
    let size = first.decline.sufficient.bytes.unwrap();
    // `measured` is the empty digest's line as this read stated `"bytes":1`; the bound that
    // holds it states its own size, digits wider.
    assert_eq!(
        first.decline.measured.bytes,
        Some(rendered_empty(&w, &first))
    );
    assert!(first.decline.measured.bytes.unwrap() < size);
    let fits = w.answer(&budgeted("everything", PAST, 20, Some(size), None));
    assert_eq!(fits.digest.records, []);
    assert!(u64::try_from(fits.digest_bytes).unwrap() <= size);
    let under = declined(w.ask(&budgeted("everything", PAST, 20, Some(size - 1), None)));
    assert_eq!(under.decline.bound, BudgetBound::Bytes);
}

#[test]
fn rd_72b_a_read_over_both_bounds_at_the_last_check_names_both() {
    let mut w = seeded();
    let mut clock = Scripted::new(&[0, 10, 20, 150]);
    let out = declined(w.ask_on(
        &mut clock,
        &budgeted("everything", PAST, 20, Some(1), Some(100)),
    ));
    let d = &out.decline;
    assert_eq!((d.phase, d.bound), (BudgetPhase::Digest, BudgetBound::Ms));
    assert_eq!(d.measured.ms, Some(150));
    assert_eq!(d.sufficient.ms, Some(150));
    let bytes = d.sufficient.bytes.unwrap();
    assert_eq!(d.measured.bytes, Some(rendered_empty(&w, &out)));
    assert!(d.measured.bytes.unwrap() < bytes);
    assert!(d.problem.contains("100 ms deadline"), "{}", d.problem);
    assert!(d.problem.contains("budget.bytes of 1"), "{}", d.problem);
}

#[test]
fn rd_72c_the_smallest_sufficient_bytes_is_exact_against_the_lens_line_as_digest_for_writes_it() {
    let w = seeded();
    let records: Vec<LoadedRecord> = w
        .load()
        .bundles
        .into_iter()
        .flat_map(|b| b.records)
        .collect();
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
    let base = plan_query(&budgeted("everything", PAST, 20, None, None)).unwrap();
    let spec = DigestSpec {
        query: &base,
        answers: &answers,
        session: None,
        envelope: &envelope,
        unread: false,
    };
    let size = sufficient_bytes(&spec, ranked.len(), 0).unwrap();
    let under = |bytes: u64| {
        let query = plan_query(&budgeted("everything", PAST, 20, Some(bytes), None)).unwrap();
        let spec = DigestSpec {
            query: &query,
            answers: &answers,
            session: None,
            envelope: &envelope,
            unread: false,
        };
        digest_for(&spec, &ranked, Some(&ranking.outcomes), &BTreeSet::new()).unwrap()
    };
    let at = under(size);
    assert!(at.fits);
    assert_eq!(at.records.len(), 0);
    assert_eq!(at.lens.runs.as_deref(), Some(&[][..]));
    assert_eq!(u64::try_from(at.bytes).unwrap(), size);
    assert!(!under(size - 1).fits);
}

// ---- RD-73 no ms, no deadline ---------------------------------------------------------------------

#[test]
fn rd_73a_a_read_that_states_no_ms_has_no_deadline() {
    let mut w = seeded();
    for request in [
        request("everything", PAST),
        budgeted("everything", PAST, 5, None, None),
    ] {
        let mut clock = Scripted::new(&[0, HOUR, 2 * HOUR, 3 * HOUR]);
        let answer = answered(w.ask_on(&mut clock, &request));
        assert_eq!(answer.status, 0);
    }
}

#[test]
fn rd_73b_an_ms_no_realistic_history_reaches_is_met() {
    let mut w = seeded();
    let mut clock = RealClock::new();
    let answer = answered(w.ask_on(
        &mut clock,
        &budgeted("everything", PAST, 20, None, Some(HOUR)),
    ));
    assert_eq!(answer.status, 0);
}

// ---- the lines a read held back are said --------------------------------------------------------

#[test]
fn a_read_warns_of_lines_beyond_its_limit_and_names_the_runs_they_hold_back() {
    let mut w = World::new();
    let run = run_id(1);
    let deep = format!(
        r#"{{"event":"result","t":{},"seq":2,"run":"{run}","x":{}{}}}"#,
        T0 + 1,
        "[".repeat(200),
        "]".repeat(200)
    );
    dated(&mut w, &run_id(2), T0 - DAY);
    let mut text = String::new();
    text.push_str(&read_query_common::head(&run, 1, T0).to_string());
    text.push('\n');
    text.push_str(&deep);
    text.push('\n');
    let path = read_query_common::receipt_path(&run);
    w.fs.create_new(&path, text.as_bytes(), Access::Default)
        .unwrap();
    let answer = w.answer(&request("everything", PAST));
    let warnings: Vec<Value> = w
        .stream_lines(StreamName::Stderr)
        .iter()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .filter(|v| v["event"] == json!("warning"))
        .collect();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    let warning = &warnings[0];
    assert_eq!(warning["code"], json!("read.beyond_reader_limit"));
    assert_eq!(warning["detail"]["lines"], json!(1));
    assert_eq!(warning["detail"]["runs"], json!([run]));
    assert_eq!(warning["detail"]["runs_total"], json!(1));
    assert!(matches!(
        Validator::shipped().validate(warning),
        Validation::Validated { .. }
    ));
    assert_eq!(answer.status, 0);
}

/// A deadline of 9 ms passed at 100 ms beside a `bytes` too small: the pair the decline names is
/// one a retry meets, though `ms` gains a digit in the line (Codex round 1 of #367).
#[test]
fn a_decline_over_both_bounds_names_a_pair_a_retry_meets_across_a_digit() {
    let mut w = seeded();
    let mut clock = Scripted::new(&[0, 1, 2, 100]);
    let out = declined(w.ask_on(
        &mut clock,
        &budgeted("everything", PAST, 20, Some(1), Some(9)),
    ));
    let (ms, bytes) = (
        out.decline.sufficient.ms.unwrap(),
        out.decline.sufficient.bytes.unwrap(),
    );
    assert_eq!(ms, 100);
    // `measured` is the empty digest's line as this read stated its budget (`"bytes":1`,
    // `"ms":9`); `sufficient` the one a retry states, with its own `bytes` and `"ms":100`.
    assert_eq!(out.decline.measured.ms, Some(100));
    assert_eq!(out.decline.measured.bytes, Some(rendered_empty(&w, &out)));
    // `"bytes":1` -> `"bytes":1101` (+3 digits) and `"ms":9` -> `"ms":100` (+2 digits).
    assert_eq!(out.decline.measured.bytes, Some(bytes - 5));
    let mut clock = Scripted::new(&[0, 1, 2, 100]);
    let retry = answered(w.ask_on(
        &mut clock,
        &budgeted("everything", PAST, 20, Some(bytes), Some(ms)),
    ));
    assert!(u64::try_from(retry.digest_bytes).unwrap() <= bytes);
}

/// The line of the empty digest a declined read measured, rendered again under the budget it
/// stated: its envelope is the `seq` the decline's step took (nothing came between) and the wall
/// reading of the world's fixed clock.
fn rendered_empty(w: &World, out: &QueryDeclined) -> u64 {
    let own = w.records_of(&out.run);
    let step = own
        .iter()
        .find(|r| {
            r.value["decision"]
                .as_str()
                .is_some_and(|d| d.starts_with("declined"))
        })
        .unwrap();
    let load = w.load();
    let window: Vec<&LoadedRecord> = load
        .bundles
        .iter()
        .flat_map(|b| b.records.iter())
        .filter(|r| r.run != out.run && r.t.is_some_and(|t| t <= PAST.1))
        .collect();
    let ranking = rank_records(out.accepted.view(), &window);
    let ranked = ranking.records();
    let envelope = LineEnvelope {
        run: out.run.clone(),
        seq: step.seq,
        t: step.t.unwrap(),
    };
    let spec = DigestSpec {
        query: &out.accepted,
        answers: &out.query,
        session: None,
        envelope: &envelope,
        unread: false,
    };
    let d = digest_for(&spec, &ranked, Some(&ranking.outcomes), &BTreeSet::new()).unwrap();
    assert!(!d.fits);
    assert_eq!(d.records.len(), 0);
    let mut lens = d.lens;
    lens.producer = serde_json::from_value(step.value["producer"].clone()).unwrap();
    let admitted = parley_vous_core::read::fix_sources(
        &w.env,
        &parley_vous_core::read::AuthoritySelection::local_user(),
        &parley_vous_core::read::HostAuthorityState::Established(
            parley_vous_core::read::HostPolicyConfig {
                allow_builtin_discovery: true,
                ..parley_vous_core::read::HostPolicyConfig::default()
            },
        ),
        &parley_vous_core::read::SourceSelection::builtin_discovery(),
    )
    .unwrap();
    lens.evidence = parley_vous_core::read::build_load_evidence(
        &load,
        &admitted,
        parley_vous_core::read::IdentityMode::Disclose,
        Some(&out.receipt),
    )
    .evidence;
    u64::try_from(parley_vous_core::read::lens_line(&lens).unwrap().len()).unwrap()
}

#[test]
fn a_bytes_decline_measures_the_line_its_stated_budget_renders() {
    let mut w = seeded();
    let out = declined(w.ask(&budgeted("everything", PAST, 20, Some(1), None)));
    let measured = out.decline.measured.bytes.unwrap();
    assert_eq!(measured, rendered_empty(&w, &out));
    // The smallest bound that holds it states its own size, more digits than `1`.
    assert!(out.decline.sufficient.bytes.unwrap() > measured);
}

fn warnings(w: &World) -> Vec<Value> {
    w.stream_lines(StreamName::Stderr)
        .iter()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .filter(|v| v["event"] == json!("warning"))
        .collect()
}

/// A run spelt with an unpaired surrogate escape (`A\ud800B`, kept as spelt) and a run whose id
/// is that spelling's text are two runs, both held back and both counted.
#[test]
fn the_held_back_warning_keeps_an_escaped_run_apart_from_one_that_spells_the_same() {
    let mut w = World::new();
    let holder = run_id(1);
    let escaped = format!(
        r#"{{"event":"result","t":{},"seq":2,"run":"A\ud800B","x":1}}"#,
        T0 + 1
    );
    let literal = format!(
        r#"{{"event":"result","t":{},"seq":3,"run":"A\\ud800B","x":{}{}}}"#,
        T0 + 2,
        "[".repeat(200),
        "]".repeat(200)
    );
    let text = format!(
        "{}\n{escaped}\n{literal}\n",
        read_query_common::head(&holder, 1, T0)
    );
    dated(&mut w, &run_id(2), T0 - DAY);
    w.fs.create_new(
        &read_query_common::receipt_path(&holder),
        text.as_bytes(),
        Access::Default,
    )
    .unwrap();
    let held: Vec<(Option<String>, bool)> = w
        .load()
        .quarantined
        .iter()
        .map(|d| (d.run.clone(), d.run_is_escaped))
        .collect();
    assert_eq!(
        held,
        [
            (Some(r"A\ud800B".to_owned()), true),
            (Some(r"A\ud800B".to_owned()), false)
        ]
    );
    w.answer(&request("everything", PAST));
    let warning = &warnings(&w)[0];
    assert_eq!(warning["detail"]["lines"], json!(2));
    // `holder` stays unaffected: the escaped-run line names its own escaped identity rather than
    // being unattributed, so it must not leak into `holder`'s bundle (flyingrobots/parley-vous#823).
    assert_eq!(warning["detail"]["runs_total"], json!(2));
    assert_eq!(warning["detail"]["runs"], json!([r"A\ud800B"]));
    assert_eq!(warning["detail"]["runs_escaped"], json!([r"A\ud800B"]));
    assert!(matches!(
        Validator::shipped().validate(warning),
        Validation::Validated { .. }
    ));
}

/// A shallow line held back for a surrogate escape with no partner: the warning does not blame
/// nesting, it names every limit a line can be beyond.
#[test]
fn the_held_back_warning_names_the_limits_not_only_nesting() {
    let mut w = World::new();
    let run = run_id(1);
    let shallow = format!(
        r#"{{"event":"result","t":{},"seq":2,"run":"{run}","x":"\ud800"}}"#,
        T0 + 1
    );
    let text = format!("{}\n{shallow}\n", read_query_common::head(&run, 1, T0));
    dated(&mut w, &run_id(2), T0 - DAY);
    w.fs.create_new(
        &read_query_common::receipt_path(&run),
        text.as_bytes(),
        Access::Default,
    )
    .unwrap();
    w.answer(&request("everything", PAST));
    let problem = warnings(&w)[0]["problem"].as_str().unwrap().to_owned();
    assert!(!problem.contains("how deeply"), "{problem}");
    for cause in ["nest", "surrogate", "reserves"] {
        assert!(problem.contains(cause), "{cause}: {problem}");
    }
}

/// A deadline-only decline whose recommended `ms` would put the empty digest over the stated
/// `bytes`: the decline names the `bytes` the retry needs too (Codex round 2 of #367).
#[test]
fn a_deadline_decline_names_the_bytes_its_recommended_ms_needs() {
    let mut w = seeded();
    // The empty digest's size under `{records: 20, bytes, ms: 9}`, from a read that met its ms.
    let mut clock = Scripted::new(&[0]);
    let sized = declined(w.ask_on(
        &mut clock,
        &budgeted("everything", PAST, 20, Some(1), Some(9)),
    ));
    assert_eq!(sized.decline.bound, BudgetBound::Bytes);
    let exact = sized.decline.sufficient.bytes.unwrap();
    // At exactly that size the empty digest fits, so only the deadline fails, at 100 ms.
    let mut clock = Scripted::new(&[0, 1, 2, 100]);
    let out = declined(w.ask_on(
        &mut clock,
        &budgeted("everything", PAST, 20, Some(exact), Some(9)),
    ));
    let d = &out.decline;
    assert_eq!((d.bound, d.phase), (BudgetBound::Ms, BudgetPhase::Digest));
    assert_eq!(d.measured.bytes, None);
    assert_eq!(d.sufficient.ms, Some(100));
    assert_eq!(d.sufficient.bytes, Some(exact + 2));
    assert!(
        d.remedy.contains(&format!("budget.bytes of {}", exact + 2)),
        "{}",
        d.remedy
    );
    let mut clock = Scripted::new(&[0, 1, 2, 100]);
    let retry = answered(w.ask_on(
        &mut clock,
        &budgeted("everything", PAST, 20, Some(exact + 2), Some(100)),
    ));
    assert_eq!(retry.status, 0);
}
