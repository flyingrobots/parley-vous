//! The drill-down (spec §9, §5, §1.3, §2.3; flyingrobots/parley#51 and #78): the test plan's rows
//! RD-30, RD-31, RD-32, RD-33 and RD-60 (`docs/topics/parley-read/test-plan.md`), through the
//! in-memory ports. Where the core differs from the TypeScript reader is in
//! `docs/topics/parley-read/core-drilldown.md`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_query_common;

mod read_local_user;
use parley_vous_core::digest::sha256_hex;
use parley_vous_core::port::{Access, Filesystem, StreamName};
use parley_vous_core::read::{
    AskerRequest, LoadOptions, LoadedRecord, LocateOptions, OpenAnswer, OpenBudgetRequest,
    OpenOutcome, OpenOutcomeKind, OpenRequest, Opened, QueryOptions, READER_DEPTH_LIMIT,
    RecordRequest, ReuseReason, SidecarState, Validation, Validator, WindowRequest, plan_open,
    record_bytes,
};
use read_local_user::{load_receipts, open_records};
use read_query_common::{RECEIPTS, T0, WIDE, World, end, head, receipt_path, run_id, step};
use serde_json::{Value, json};

const OPEN: OpenOutcomeKind = OpenOutcomeKind::Opened;
const OVER: OpenOutcomeKind = OpenOutcomeKind::OverBudget;
const SIDECAR: OpenOutcomeKind = OpenOutcomeKind::SidecarUnavailable;
const NO_RUN: OpenOutcomeKind = OpenOutcomeKind::RunNotFound;
const NO_SEQ: OpenOutcomeKind = OpenOutcomeKind::SeqNotFound;

// ---- requests and answers ------------------------------------------------------------------------

fn id(run: &str, seq: u64) -> RecordRequest {
    RecordRequest {
        run: Some(run.to_owned()),
        seq: Some(json!(seq)),
    }
}

fn ask(ids: Vec<RecordRequest>, bytes: Option<Value>) -> OpenRequest {
    OpenRequest {
        asker: Some(AskerRequest {
            tool: Some("t".to_owned()),
            task: Some("flyingrobots/parley#51".to_owned()),
            ..AskerRequest::default()
        }),
        view: Some("how-it-decided".to_owned()),
        window: Some(WindowRequest {
            from: Some(json!(WIDE.0)),
            to: Some(json!(WIDE.1)),
            ..WindowRequest::default()
        }),
        records: Some(ids),
        budget: bytes.map(|b| OpenBudgetRequest {
            bytes: Some(b),
            ms: None,
        }),
        ..OpenRequest::default()
    }
}

fn open_with(w: &mut World, request: &OpenRequest, opts: &QueryOptions) -> OpenOutcome {
    open_records(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.random,
        &mut w.streams,
        request,
        opts,
    )
    .unwrap()
}

fn opened_with(w: &mut World, request: &OpenRequest, opts: &QueryOptions) -> OpenAnswer {
    match open_with(w, request, opts) {
        OpenOutcome::Answered(answer) => *answer,
        OpenOutcome::Refused(r) => panic!("refused: {r:?}"),
        OpenOutcome::Declined(d) => panic!("declined: {:?}", d.decline),
    }
}

fn opened(w: &mut World, request: &OpenRequest) -> OpenAnswer {
    opened_with(w, request, &QueryOptions::default())
}

fn refusal_codes(w: &mut World, request: &OpenRequest) -> Vec<&'static str> {
    match open_with(w, request, &QueryOptions::default()) {
        OpenOutcome::Refused(refusals) => {
            for r in &refusals {
                let code = r.code.as_str();
                assert!(
                    code.split('.').count() >= 2
                        && code.split('.').all(|s| !s.is_empty()
                            && s.bytes().all(|b| b.is_ascii_lowercase()
                                || b.is_ascii_digit()
                                || b == b'_')),
                    "{code}"
                );
                assert!(!r.problem.is_empty() && !r.remedy.is_empty() && !r.section.is_empty());
            }
            let mut codes: Vec<_> = refusals.iter().map(|r| r.code.as_str()).collect();
            codes.sort_unstable();
            codes
        }
        OpenOutcome::Answered(_) | OpenOutcome::Declined(_) => {
            panic!("accepted; it should have been refused")
        }
    }
}

fn kinds(answer: &OpenAnswer) -> Vec<OpenOutcomeKind> {
    answer.opened.iter().map(|o| o.outcome).collect()
}

fn record_of(o: &Opened) -> &LoadedRecord {
    o.record
        .as_ref()
        .unwrap_or_else(|| panic!("no record for {:?}: {:?}", o.id, o.outcome))
}

/// The record the loader returns at `(run, seq)`, loading as `opts` say.
fn loaded_at(w: &World, opts: &LoadOptions, run: &str, seq: u64) -> LoadedRecord {
    load_receipts(&w.fs, &w.env, opts)
        .unwrap()
        .bundles
        .into_iter()
        .find(|b| b.run == run)
        .unwrap()
        .records
        .into_iter()
        .find(|r| r.seq == seq)
        .unwrap()
}

fn loaded(w: &World, run: &str, seq: u64) -> LoadedRecord {
    loaded_at(w, &LoadOptions::default(), run, seq)
}

fn stream(w: &World, name: StreamName) -> Vec<Value> {
    String::from_utf8(w.streams.written(name).to_vec())
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

// ---- receipts ------------------------------------------------------------------------------------

fn decision(run: &str, seq: u64, text: &str) -> Value {
    let mut s = step(run, seq, T0 + seq);
    s["decision"] = json!(text);
    s
}

/// Head, four decisions, end: five records worth opening, seq 1 to 6, ending with `status`.
fn five_steps(w: &mut World, run: &str, status: u64) {
    w.receipt(
        run,
        &[
            head(run, 1, T0),
            decision(run, 2, "first"),
            decision(run, 3, "second"),
            decision(run, 4, "third"),
            decision(run, 5, "fourth"),
            end(run, 6, T0 + 100, status),
        ],
    );
}

fn tool_result(run: &str, seq: u64, extra: &Value) -> Value {
    let mut r = json!({"event": "result", "t": T0 + 50, "seq": seq, "run": run, "value": 1,
        "_schema": {"id": "t.count", "version": "1.0.0"}});
    for (k, v) in extra.as_object().unwrap() {
        r[k] = v.clone();
    }
    r
}

/// A run whose result at seq 2 is stored beside the receipt, with the `sidecar` event at seq 3.
/// Returns the stored bytes and their path.
fn with_sidecar(w: &mut World, run: &str) -> (String, String) {
    let rows: Vec<Value> = (0..10).map(|i| json!({"i": i})).collect();
    let stored = tool_result(run, 2, &json!({"rows": rows})).to_string();
    let rel = format!("{run}/2.json");
    let path = format!("{RECEIPTS}/{rel}");
    w.fs.create_dir_all(&format!("{RECEIPTS}/{run}"), Access::Default)
        .unwrap();
    w.fs.create_new(&path, stored.as_bytes(), Access::Default)
        .unwrap();
    w.receipt(
        run,
        &[
            head(run, 1, T0),
            json!({"event": "sidecar", "t": T0 + 60, "seq": 3, "run": run, "source": 2, "path": rel,
                "bytes": stored.len(), "sha256": sha256_hex(stored.as_bytes()),
                "_schema": {"id": "parley-vous.sidecar", "version": "1.0.0"}}),
            end(run, 4, T0 + 100, 0),
        ],
    );
    (stored, path)
}

/// Head, three results of about 6 KB (seq 2 to 4), a small step at 5, end at 6.
fn big_results(w: &mut World, run: &str) {
    let big = |seq: u64| {
        tool_result(
            run,
            seq,
            &json!({"report": format!("{}{seq}", "r".repeat(6000))}),
        )
    };
    w.receipt(
        run,
        &[
            head(run, 1, T0),
            big(2),
            big(3),
            big(4),
            decision(run, 5, "small"),
            end(run, 6, T0 + 100, 0),
        ],
    );
}

// ---- RD-30 a drill-down opens records by identity, in full --------------------------------------

#[test]
fn rd_30a_a_drill_down_answers_every_id_in_the_order_asked_in_full() {
    let mut w = World::new();
    let a = run_id(1);
    five_steps(&mut w, &a, 0);
    let answer = opened(&mut w, &ask(vec![id(&a, 4), id(&a, 1), id(&a, 6)], None));
    let asked: Vec<_> = answer.opened.iter().map(|o| o.id.seq).collect();
    assert_eq!(asked, [4, 1, 6]);
    assert_eq!(kinds(&answer), [OPEN, OPEN, OPEN]);
    for o in &answer.opened {
        assert_eq!(record_of(o), &loaded(&w, &o.id.run, o.id.seq));
    }
    assert_eq!(
        record_of(&answer.opened[0]).value["decision"],
        json!("third")
    );
    assert_eq!(
        (answer.counts.asked, answer.counts.opened),
        (3, 3),
        "{:?}",
        answer.counts
    );
}

#[test]
fn rd_30c_an_id_asked_twice_is_answered_twice() {
    let mut w = World::new();
    let a = run_id(1);
    five_steps(&mut w, &a, 0);
    let answer = opened(&mut w, &ask(vec![id(&a, 2), id(&a, 3), id(&a, 2)], None));
    assert_eq!(kinds(&answer), [OPEN, OPEN, OPEN]);
    let asked: Vec<_> = answer
        .opened
        .iter()
        .map(|o| (o.id.run.as_str(), o.id.seq))
        .collect();
    assert_eq!(asked, [(a.as_str(), 2), (a.as_str(), 3), (a.as_str(), 2)]);
    for o in &answer.opened {
        assert_eq!(record_of(o).seq, o.id.seq);
        assert_eq!(record_of(o), &loaded(&w, &a, o.id.seq));
    }
    assert_eq!(record_of(&answer.opened[0]), record_of(&answer.opened[2]));
}

#[test]
fn rd_30d_a_drill_down_sees_the_history_segments_a_load_would() {
    let mut w = World::new();
    let b = run_id(2);
    // A run present only on the shared stream (§8): one plain segment, no receipt in either location.
    let lines = [
        head(&b, 1, T0),
        decision(&b, 2, "first"),
        decision(&b, 3, "second"),
        end(&b, 4, T0 + 100, 0),
    ];
    let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
    w.fs.create_dir_all("/work/h", Access::Default).unwrap();
    w.fs.create_new("/work/h/a.jsonl", text.as_bytes(), Access::Default)
        .unwrap();
    let request = ask(vec![id(&b, 3)], None);
    let without = opened(&mut w, &request);
    assert_eq!(kinds(&without), [NO_RUN]);
    let opts = QueryOptions {
        history: vec!["h/a.jsonl".to_owned()],
        ..QueryOptions::default()
    };
    let with = opened_with(&mut w, &request, &opts);
    assert_eq!(kinds(&with), [OPEN]);
    let load = LoadOptions {
        locate: LocateOptions {
            history: opts.history.clone(),
            ..LocateOptions::default()
        },
        ..LoadOptions::default()
    };
    assert_eq!(record_of(&with.opened[0]), &loaded_at(&w, &load, &b, 3));
}

// ---- RD-31 a sidecar opens with its contents, or says why not ------------------------------------

#[test]
fn rd_31a_a_record_stored_in_a_sidecar_opens_with_its_contents() {
    let mut w = World::new();
    let a = run_id(1);
    let (stored, _) = with_sidecar(&mut w, &a);
    let answer = opened(&mut w, &ask(vec![id(&a, 2)], None));
    let o = &answer.opened[0];
    assert_eq!(o.outcome, OPEN);
    let record = record_of(o);
    assert!(record.from_sidecar);
    assert_eq!(
        record.value,
        serde_json::from_str::<Value>(&stored).unwrap()
    );
    assert_eq!(record.value["rows"].as_array().unwrap().len(), 10);
    let sidecar = o.sidecar.as_ref().unwrap();
    assert_eq!(sidecar.state, SidecarState::Intact);
    assert_eq!(
        sidecar.actual.as_ref().map(|(_, sha)| sha.as_str()),
        sidecar.declared_sha256.as_deref()
    );
    assert!(o.held.is_none());
}

#[test]
fn rd_31b_opening_the_sidecar_pointer_brings_the_record_it_holds() {
    let mut w = World::new();
    let a = run_id(1);
    let (stored, _) = with_sidecar(&mut w, &a);
    let answer = opened(&mut w, &ask(vec![id(&a, 3)], None));
    let o = &answer.opened[0];
    assert_eq!(o.outcome, OPEN);
    assert_eq!(record_of(o).event.as_deref(), Some("sidecar"));
    let held = o.held.as_ref().unwrap();
    assert_eq!(held.seq, 2);
    assert_eq!(held.value, serde_json::from_str::<Value>(&stored).unwrap());
    assert_eq!(o.sidecar.as_ref().unwrap().state, SidecarState::Intact);
}

#[test]
fn rd_31c_a_missing_sidecar_is_that_ids_outcome_and_does_not_lose_the_others() {
    let mut w = World::new();
    let (a, b) = (run_id(1), run_id(2));
    let (_, path) = with_sidecar(&mut w, &a);
    five_steps(&mut w, &b, 0);
    w.fs.remove_file(&path).unwrap();
    let answer = opened(&mut w, &ask(vec![id(&a, 2), id(&a, 3), id(&b, 3)], None));
    assert_eq!(kinds(&answer), [SIDECAR, SIDECAR, OPEN]);
    for o in &answer.opened[..2] {
        assert_eq!(o.sidecar.as_ref().unwrap().state, SidecarState::Missing);
        assert!(o.held.is_none());
        // What is there is the pointer, and only the pointer: no contents are claimed.
        assert_eq!(record_of(o).event.as_deref(), Some("sidecar"));
        assert!(o.problem.as_deref().unwrap().contains("missing"));
        assert!(
            o.bundle
                .as_ref()
                .unwrap()
                .reuse
                .reasons
                .contains(&ReuseReason::Sidecar(SidecarState::Missing))
        );
    }
    assert_eq!(
        (answer.counts.sidecar_unavailable, answer.counts.opened),
        (2, 1)
    );
}

#[test]
fn rd_31d_a_mismatched_sidecar_is_reported_not_opened() {
    let mut w = World::new();
    let a = run_id(1);
    let (stored, path) = with_sidecar(&mut w, &a);
    w.fs.remove_file(&path).unwrap();
    let changed = stored.replace("\"i\":0", "\"i\":9");
    w.fs.create_new(&path, changed.as_bytes(), Access::Default)
        .unwrap();
    let answer = opened(&mut w, &ask(vec![id(&a, 2)], None));
    let o = &answer.opened[0];
    assert_eq!(o.outcome, SIDECAR);
    assert!(o.record.as_ref().is_none_or(|r| !r.from_sidecar));
    let sidecar = o.sidecar.as_ref().unwrap();
    assert_eq!(sidecar.state, SidecarState::DigestMismatch);
    let declared = sha256_hex(stored.as_bytes());
    assert_eq!(sidecar.declared_sha256.as_deref(), Some(declared.as_str()));
    assert_eq!(
        sidecar.actual.as_ref().map(|(_, sha)| sha.clone()),
        Some(sha256_hex(changed.as_bytes()))
    );
}

#[test]
fn rd_31e_with_resolution_off_a_sidecar_is_unchecked_never_intact() {
    let mut w = World::new();
    let a = run_id(1);
    with_sidecar(&mut w, &a);
    let opts = QueryOptions {
        sidecars: false,
        ..QueryOptions::default()
    };
    let answer = opened_with(&mut w, &ask(vec![id(&a, 2), id(&a, 3)], None), &opts);
    assert_eq!(kinds(&answer), [SIDECAR, SIDECAR]);
    let states: Vec<_> = answer
        .opened
        .iter()
        .map(|o| o.sidecar.as_ref().unwrap().state)
        .collect();
    assert_eq!(states, [SidecarState::Unchecked, SidecarState::Unchecked]);
}

// ---- RD-32 an id that does not resolve, and a bundle that cannot be reused ---------------------

#[test]
fn rd_32a_an_id_that_does_not_resolve_says_which_half_did_not() {
    let mut w = World::new();
    let (a, c) = (run_id(1), run_id(3));
    five_steps(&mut w, &a, 0);
    let answer = opened(&mut w, &ask(vec![id(&c, 1), id(&a, 99), id(&a, 2)], None));
    assert_eq!(kinds(&answer), [NO_RUN, NO_SEQ, OPEN]);
    for o in &answer.opened[..2] {
        assert!(o.record.is_none());
        assert_ne!(o.problem.as_deref().unwrap(), "");
        assert_ne!(o.remedy.as_deref().unwrap(), "");
    }
    assert!(answer.opened[0].bundle.is_none());
    assert!(answer.opened[1].bundle.as_ref().unwrap().terminated);
    let c = answer.counts;
    assert_eq!(
        (c.asked, c.opened, c.run_not_found, c.seq_not_found),
        (3, 1, 1, 1)
    );
}

#[test]
fn rd_32b_a_record_whose_bundle_is_unavailable_for_reuse_still_opens_and_says_so() {
    let mut w = World::new();
    let (a, b) = (run_id(1), run_id(2));
    w.receipt(&a, &[head(&a, 1, T0), decision(&a, 2, "first")]); // no end: it never terminated
    five_steps(&mut w, &b, 2); // ended with status 2
    let answer = opened(&mut w, &ask(vec![id(&a, 2), id(&b, 6)], None));
    assert_eq!(kinds(&answer), [OPEN, OPEN]);
    let (unended, failed) = (&answer.opened[0], &answer.opened[1]);
    assert_eq!(record_of(unended), &loaded(&w, &a, 2));
    let ruling = unended.bundle.as_ref().unwrap();
    assert!(ruling.reuse.unavailable && !ruling.terminated);
    assert!(ruling.reuse.reasons.contains(&ReuseReason::NoEnd));
    assert_eq!(record_of(failed).value["status"], json!(2));
    let ruling = failed.bundle.as_ref().unwrap();
    assert!(ruling.reuse.reasons.contains(&ReuseReason::StatusNonzero));
    assert_eq!(ruling.status, Some(2));
    assert_eq!(answer.counts.reuse_unavailable, 2);
}

// ---- RD-33 a drill-down is a recorded read --------------------------------------------------------

#[test]
fn rd_33a_a_drill_down_that_cannot_state_its_question_is_refused_and_writes_nothing() {
    let mut w = World::new();
    let a = run_id(1);
    let full = ask(vec![id(&a, 1)], None);
    let without = |f: fn(&mut OpenRequest)| {
        let mut r = full.clone();
        f(&mut r);
        r
    };
    let with_ids = |ids: Vec<RecordRequest>| OpenRequest {
        records: Some(ids),
        ..full.clone()
    };
    assert_eq!(
        refusal_codes(&mut w, &without(|r| r.asker = None)),
        ["query.asker_unnamed"]
    );
    assert_eq!(
        refusal_codes(&mut w, &without(|r| r.view = None)),
        ["query.view_missing"]
    );
    assert_eq!(
        refusal_codes(&mut w, &without(|r| r.window = None)),
        ["query.window_missing"]
    );
    assert_eq!(
        refusal_codes(&mut w, &without(|r| r.records = None)),
        ["open.records_missing"]
    );
    assert_eq!(
        refusal_codes(&mut w, &with_ids(vec![])),
        ["open.records_missing"]
    );
    let bad = [
        RecordRequest {
            run: Some(String::new()),
            seq: Some(json!(1)),
        },
        RecordRequest {
            run: None,
            seq: Some(json!(1)),
        },
        RecordRequest {
            run: Some(a.clone()),
            seq: Some(json!(-1)),
        },
        RecordRequest {
            run: Some(a.clone()),
            seq: Some(json!(1.5)),
        },
        RecordRequest {
            run: Some(a.clone()),
            seq: Some(json!("1")),
        },
        RecordRequest {
            run: Some(a.clone()),
            seq: Some(json!(9_007_199_254_740_992_u64)),
        },
        RecordRequest {
            run: Some(a.clone()),
            seq: None,
        },
    ];
    for b in bad {
        assert_eq!(
            refusal_codes(&mut w, &with_ids(vec![id(&a, 1), b.clone()])),
            ["open.records_invalid"],
            "{b:?}"
        );
    }
    assert_eq!(
        refusal_codes(&mut w, &OpenRequest::default()),
        [
            "open.records_missing",
            "query.asker_unnamed",
            "query.view_missing",
            "query.window_missing"
        ]
    );
    assert!(!w.exists("/work/.parley-vous"));
    assert!(!w.exists("/state"));
    assert_eq!(w.streams.written(StreamName::Stdout), b"");
    assert_eq!(w.streams.written(StreamName::Stderr), b"");
    // The plan alone says the same, with no port at all.
    assert!(plan_open(&OpenRequest::default()).is_err());
    assert_eq!(plan_open(&full).unwrap().records()[0].seq, 1);
}

#[test]
fn rd_33b_a_drill_down_is_recorded_as_a_query_naming_the_ids_it_opens() {
    let mut w = World::new();
    let (a, c) = (run_id(1), run_id(3));
    five_steps(&mut w, &a, 0);
    let mut request = ask(vec![id(&a, 2), id(&c, 1)], None);
    request.note = Some("resuming".to_owned());
    let answer = opened(&mut w, &request);
    assert_eq!(answer.status, 0);
    assert!(answer.recorded);
    let load = w.load();
    let own = load.bundles.iter().find(|b| b.run == answer.run).unwrap();
    assert!(own.terminated);
    assert_eq!(own.status, Some(0));
    assert_eq!(own.defects, []);
    let queries: Vec<_> = own
        .records
        .iter()
        .filter(|r| r.event.as_deref() == Some("query"))
        .collect();
    assert_eq!(queries.len(), 1);
    let q = queries[0];
    assert_eq!(q.seq, answer.query.seq);
    let Validation::Validated { schema } = &q.validation else {
        panic!("{:?}", q.validation)
    };
    assert_eq!(
        (schema.id.as_str(), schema.version.as_str()),
        ("parley-vous.query", "2.0.0")
    );
    assert_eq!(
        q.value["records"],
        json!([{"run": a, "seq": 2}, {"run": c, "seq": 1}])
    );
    assert_eq!(q.value["view"], json!("how-it-decided"));
    assert_eq!(
        q.value["window"],
        json!({"axis": "writer_t", "from": WIDE.0, "to": WIDE.1})
    );
    assert_eq!(q.value["budget"], json!({"records": 2}));
    assert_eq!(q.value["asker"]["tool"], json!("t"));
    assert_eq!(q.value["note"], json!("resuming"));
    // The outcome is a decision in the receipt, so the next reader sees what the drill-down found.
    assert!(
        own.records
            .iter()
            .any(|r| r.event.as_deref() == Some("receipt.step")
                && r.value["detail"]["opened"] == json!(1)
                && r.value["detail"]["run_not_found"] == json!(1))
    );
    // Every line it wrote validates against its exact pair; its own records are nowhere in its answer.
    assert!(
        own.records
            .iter()
            .all(|r| matches!(r.validation, Validation::Validated { .. })),
        "{:?}",
        own.records
    );
    assert!(
        answer
            .opened
            .iter()
            .all(|o| o.record.as_ref().is_none_or(|r| r.run != answer.run))
    );
    assert_eq!(load.counts.invalid, 0);
    assert_eq!(load.quarantined, []);
    // The query line on its own stream validates on its own, too.
    let out = stream(&w, StreamName::Stdout);
    let line = out.iter().find(|l| l["event"] == json!("query")).unwrap();
    assert!(matches!(
        Validator::shipped().validate(line),
        Validation::Validated { .. }
    ));
    // The run is the drill-down's command, and its `inv` is over the ids it asked.
    let head = own
        .records
        .iter()
        .find(|r| r.event.as_deref() == Some("receipt.head"))
        .unwrap();
    assert_eq!(head.value["resolved"]["command"], json!("open"));
    assert_eq!(head.value["resolved"]["records"], q.value["records"]);
    assert!(head.value["resolved"].get("budget").is_none());
}

#[test]
fn rd_33c_a_drill_downs_own_record_can_be_opened_by_the_next_one() {
    let mut w = World::new();
    let a = run_id(1);
    five_steps(&mut w, &a, 0);
    let first = opened(&mut w, &ask(vec![id(&a, 5)], None));
    let second = opened(
        &mut w,
        &ask(vec![id(&first.query.run, first.query.seq)], None),
    );
    let o = &second.opened[0];
    assert_eq!(o.outcome, OPEN);
    assert_eq!(record_of(o).event.as_deref(), Some("query"));
    assert_eq!(record_of(o).value["records"], json!([{"run": a, "seq": 5}]));
}

// ---- RD-60 a byte budget: whole records up to the bound, over_budget past it ---------------------

#[test]
fn rd_60a_a_bound_that_fits_two_of_three_large_records_opens_two_and_refuses_the_third() {
    let mut w = World::new();
    let a = run_id(1);
    big_results(&mut w, &a);
    let each = record_bytes(&loaded(&w, &a, 2));
    let answer = opened(
        &mut w,
        &ask(
            vec![id(&a, 2), id(&a, 3), id(&a, 4)],
            Some(json!(each * 2 + 100)),
        ),
    );
    assert_eq!(kinds(&answer), [OPEN, OPEN, OVER]);
    assert_eq!(record_of(&answer.opened[0]), &loaded(&w, &a, 2));
    assert_eq!(record_of(&answer.opened[1]), &loaded(&w, &a, 3));
    let third = &answer.opened[2];
    assert_eq!(third.bytes, Some(record_bytes(&loaded(&w, &a, 4))));
    assert!(third.record.is_none() && third.held.is_none() && third.sidecar.is_none());
    assert!(third.problem.as_deref().unwrap().contains("budget"));
    assert_ne!(third.remedy.as_deref().unwrap(), "");
    assert!(third.bundle.as_ref().unwrap().terminated);
    let c = answer.counts;
    assert_eq!((c.asked, c.opened, c.over_budget), (3, 2, 1));
}

#[test]
fn rd_60b_the_bound_is_inclusive() {
    let mut w = World::new();
    let a = run_id(1);
    big_results(&mut w, &a);
    let total = record_bytes(&loaded(&w, &a, 2)) + record_bytes(&loaded(&w, &a, 3));
    let at = opened(&mut w, &ask(vec![id(&a, 2), id(&a, 3)], Some(json!(total))));
    assert_eq!(kinds(&at), [OPEN, OPEN]);
    let below = opened(
        &mut w,
        &ask(vec![id(&a, 2), id(&a, 3)], Some(json!(total - 1))),
    );
    assert_eq!(kinds(&below), [OPEN, OVER]);
}

#[test]
fn rd_60c_a_bound_smaller_than_the_first_record_refuses_it_and_still_opens_a_later_small_one() {
    let mut w = World::new();
    let a = run_id(1);
    big_results(&mut w, &a);
    let small = record_bytes(&loaded(&w, &a, 5));
    let answer = opened(
        &mut w,
        &ask(vec![id(&a, 2), id(&a, 5)], Some(json!(small + 10))),
    );
    assert_eq!(kinds(&answer), [OVER, OPEN]);
    let asked: Vec<_> = answer.opened.iter().map(|o| o.id.seq).collect();
    assert_eq!(asked, [2, 5]);
    assert!(answer.opened[0].bytes.unwrap() > small + 10);
}

#[test]
fn rd_60d_a_sidecar_record_is_sized_by_its_contents() {
    let mut w = World::new();
    let a = run_id(1);
    let (stored, _) = with_sidecar(&mut w, &a);
    let contents = record_bytes(&loaded(&w, &a, 2));
    assert_eq!(contents, u64::try_from(stored.len()).unwrap());
    let below = opened(&mut w, &ask(vec![id(&a, 2)], Some(json!(contents - 1))));
    assert_eq!(kinds(&below), [OVER]);
    assert_eq!(below.opened[0].bytes, Some(contents));
    let at = opened(&mut w, &ask(vec![id(&a, 2)], Some(json!(contents))));
    assert_eq!(kinds(&at), [OPEN]);
    // The pointer is no way past the bound: it costs itself and the record it holds.
    let full = opened(&mut w, &ask(vec![id(&a, 3)], None));
    let cost = full.opened[0].cost();
    assert_eq!(cost, record_bytes(&loaded(&w, &a, 3)) + contents);
    let refused = opened(&mut w, &ask(vec![id(&a, 3)], Some(json!(cost - 1))));
    let o = &refused.opened[0];
    assert_eq!((o.outcome, o.bytes), (OVER, Some(cost)));
    assert!(o.held.is_none() && o.record.is_none());
    let fits = opened(&mut w, &ask(vec![id(&a, 3)], Some(json!(cost))));
    assert_eq!(kinds(&fits), [OPEN]);
}

#[test]
fn rd_60e_outcomes_that_return_no_contents_cost_nothing() {
    let mut w = World::new();
    let (a, b, c) = (run_id(1), run_id(2), run_id(3));
    let (_, path) = with_sidecar(&mut w, &a);
    big_results(&mut w, &b);
    w.fs.remove_file(&path).unwrap();
    let size = record_bytes(&loaded(&w, &b, 2));
    let answer = opened(
        &mut w,
        &ask(
            vec![id(&c, 1), id(&b, 99), id(&a, 2), id(&b, 2)],
            Some(json!(size)),
        ),
    );
    assert_eq!(kinds(&answer), [NO_RUN, NO_SEQ, SIDECAR, OPEN]);
    assert!(answer.opened[..3].iter().all(|o| o.cost() == 0));
}

#[test]
fn rd_60f_a_record_is_never_cut_part_way() {
    let mut w = World::new();
    let a = run_id(1);
    big_results(&mut w, &a);
    let ids = || vec![id(&a, 2), id(&a, 3), id(&a, 4), id(&a, 5)];
    let all: u64 = [2, 3, 4, 5]
        .iter()
        .map(|s| record_bytes(&loaded(&w, &a, *s)))
        .sum();
    assert!(all <= 25_000, "{all}");
    for bytes in [1_u64, 5000, 6500, 13_000, 20_000, 25_000] {
        let answer = opened(&mut w, &ask(ids(), Some(json!(bytes))));
        let asked: Vec<_> = answer
            .opened
            .iter()
            .map(|o| (o.id.run.as_str(), o.id.seq))
            .collect();
        assert_eq!(
            asked,
            [
                (a.as_str(), 2),
                (a.as_str(), 3),
                (a.as_str(), 4),
                (a.as_str(), 5)
            ]
        );
        if bytes >= all {
            assert_eq!(kinds(&answer), [OPEN; 4], "{bytes}");
        }
        let mut used = 0;
        for o in &answer.opened {
            let whole = loaded(&w, &o.id.run, o.id.seq);
            if o.outcome == OPEN {
                assert_eq!(record_of(o), &whole);
                used += o.cost();
            } else {
                assert_eq!(o.outcome, OVER);
                assert!(o.record.is_none() && o.held.is_none());
                assert_eq!(o.bytes, Some(record_bytes(&whole)));
            }
        }
        assert!(used <= bytes, "{used} > {bytes}");
    }
}

#[test]
fn rd_60g_the_recorded_budget_is_the_one_applied() {
    let mut w = World::new();
    let a = run_id(1);
    big_results(&mut w, &a);
    let ids = || vec![id(&a, 2), id(&a, 3), id(&a, 4)];
    let answer = opened(&mut w, &ask(ids(), Some(json!(7000))));
    let budget = answer.accepted.query().budget();
    assert_eq!(
        (budget.records, budget.bytes, budget.ms),
        (3, Some(7000), None)
    );
    let load = w.load();
    let own = load.bundles.iter().find(|b| b.run == answer.run).unwrap();
    let q = own
        .records
        .iter()
        .find(|r| r.event.as_deref() == Some("query"))
        .unwrap();
    assert!(matches!(q.validation, Validation::Validated { .. }));
    assert_eq!(q.value["budget"], json!({"records": 3, "bytes": 7000}));
    assert!(
        own.records
            .iter()
            .any(|r| r.event.as_deref() == Some("receipt.step")
                && r.value["detail"]["opened"] == json!(1)
                && r.value["detail"]["over_budget"] == json!(2))
    );
    let head = own
        .records
        .iter()
        .find(|r| r.event.as_deref() == Some("receipt.head"))
        .unwrap();
    assert_eq!(head.value["resolved"]["budget"], json!({"bytes": 7000}));
    let plain = opened(&mut w, &ask(ids(), None));
    let budget = plain.accepted.query().budget();
    assert_eq!((budget.records, budget.bytes, budget.ms), (3, None, None));
    assert_eq!(kinds(&plain), [OPEN, OPEN, OPEN]);
}

#[test]
fn rd_60h_a_malformed_byte_bound_is_refused_and_writes_nothing() {
    let mut w = World::new();
    let a = run_id(1);
    big_results(&mut w, &a);
    for bytes in [json!(0), json!(-1), json!(1.5), json!("10")] {
        let codes = refusal_codes(&mut w, &ask(vec![id(&a, 2)], Some(bytes.clone())));
        assert_eq!(codes, ["query.budget_invalid"], "{bytes}");
    }
    let files: Vec<_> = w.fs.list_dir(RECEIPTS).unwrap();
    assert_eq!(files.len(), 1, "{files:?}");
    assert!(w.exists(&receipt_path(&a)));
    assert!(!w.exists("/state"));
    assert_eq!(w.streams.written(StreamName::Stdout), b"");
}

// ---- the core's own cases (core-drilldown.md, Table 3) --------------------------------------------

/// A line of `run` at `seq` nested past the reader's depth limit: held back, never a record.
fn held_back_line(run: &str, seq: u64) -> String {
    let levels = READER_DEPTH_LIMIT + 1;
    format!(
        "{{\"event\":\"x\",\"t\":{T0},\"seq\":{seq},\"run\":\"{run}\",\"x\":{}{}}}",
        "[".repeat(levels),
        "]".repeat(levels)
    )
}

#[test]
fn a_seq_this_reader_held_back_is_not_found_and_names_the_line_with_or_without_a_bundle() {
    let mut w = World::new();
    let (a, d) = (run_id(1), run_id(4));
    let text = format!(
        "{}\n{}\n{}\n",
        head(&a, 1, T0),
        held_back_line(&a, 2),
        held_back_line(&d, 1)
    );
    w.fs.create_dir_all(RECEIPTS, Access::Default).unwrap();
    w.fs.create_new(&receipt_path(&a), text.as_bytes(), Access::Default)
        .unwrap();
    let answer = opened(&mut w, &ask(vec![id(&a, 2), id(&d, 1), id(&a, 1)], None));
    assert_eq!(kinds(&answer), [NO_SEQ, NO_SEQ, OPEN]);
    for o in &answer.opened[..2] {
        let problem = o.problem.as_deref().unwrap();
        assert!(problem.contains("cannot read"), "{problem}");
        assert!(o.bundle.as_ref().unwrap().reuse.unavailable);
    }
    // A run known only by its held-back line has no bundle; its ruling is still unavailable.
    assert!(answer.load.bundles.iter().all(|b| b.run != d));
}

#[test]
fn an_id_naming_the_drill_downs_own_run_is_not_one_it_answers_with() {
    // The in-memory world is deterministic, so a second world gives its drill-down the run id the
    // first world's drill-down had.
    let mut first = World::new();
    let own = opened(&mut first, &ask(vec![id(&run_id(1), 1)], None)).run;
    let mut w = World::new();
    let answer = opened(&mut w, &ask(vec![id(&own, 1)], None));
    assert_eq!(answer.run, own);
    assert_eq!(kinds(&answer), [NO_RUN]);
    assert!(answer.opened[0].problem.as_deref().unwrap().contains("own"));
    assert!(answer.opened[0].record.is_none());
}

// ---- Codex round 1 on #390 ---------------------------------------------------------------------

/// Puts `stored` at `<run>/<name>` beside the receipts and returns the `sidecar` event at `seq`
/// that names it for `source`.
fn sidecar_file(
    w: &mut World,
    run: &str,
    seq: u64,
    source: u64,
    name: &str,
    stored: &str,
) -> Value {
    let rel = format!("{run}/{name}");
    w.fs.create_dir_all(&format!("{RECEIPTS}/{run}"), Access::Default)
        .unwrap();
    w.fs.create_new(
        &format!("{RECEIPTS}/{rel}"),
        stored.as_bytes(),
        Access::Default,
    )
    .unwrap();
    json!({"event": "sidecar", "t": T0 + 60, "seq": seq, "run": run, "source": source, "path": rel,
        "bytes": stored.len(), "sha256": sha256_hex(stored.as_bytes()),
        "_schema": {"id": "parley-vous.sidecar", "version": "1.0.0"}})
}

/// Two `sidecar` events naming source 2: one at `missing_seq` whose file is gone, one at
/// `intact_seq` whose file is intact.
fn two_pointers(w: &mut World, run: &str, missing_seq: u64, intact_seq: u64) -> String {
    let stored = tool_result(run, 2, &json!({"rows": [1, 2, 3]})).to_string();
    let gone = sidecar_file(w, run, missing_seq, 2, "gone.json", &stored);
    w.fs.remove_file(&format!("{RECEIPTS}/{run}/gone.json"))
        .unwrap();
    let kept = sidecar_file(w, run, intact_seq, 2, "kept.json", &stored);
    let (first, second) = if missing_seq < intact_seq {
        (gone, kept)
    } else {
        (kept, gone)
    };
    w.receipt(
        run,
        &[head(run, 1, T0), first, second, end(run, 5, T0 + 100, 0)],
    );
    stored
}

#[test]
fn a_source_restored_by_an_intact_pointer_opens_whichever_order_a_missing_pointer_beside_it_has() {
    for (missing, intact) in [(3, 4), (4, 3)] {
        let mut w = World::new();
        let a = run_id(1);
        let stored = two_pointers(&mut w, &a, missing, intact);
        let answer = opened(
            &mut w,
            &ask(vec![id(&a, 2), id(&a, missing), id(&a, intact)], None),
        );
        assert_eq!(
            kinds(&answer),
            [OPEN, SIDECAR, OPEN],
            "missing {missing}, intact {intact}"
        );
        let source = &answer.opened[0];
        assert_eq!(
            record_of(source).value,
            serde_json::from_str::<Value>(&stored).unwrap()
        );
        let restorer = source.sidecar.as_ref().unwrap();
        assert_eq!(
            (restorer.seq, restorer.state),
            (intact, SidecarState::Intact)
        );
        let gone = &answer.opened[1];
        assert_eq!(gone.sidecar.as_ref().unwrap().state, SidecarState::Missing);
        assert!(gone.held.is_none());
        let kept = &answer.opened[2];
        assert_eq!(kept.held.as_ref().unwrap().seq, 2);
    }
}

#[test]
fn an_intact_pointer_whose_source_another_copy_overrode_does_not_return_that_copy_as_its_contents()
{
    let mut w = World::new();
    let a = run_id(1);
    let inline = tool_result(&a, 2, &json!({"report": "A"}));
    let stored = tool_result(&a, 2, &json!({"report": "B"})).to_string();
    let pointer = sidecar_file(&mut w, &a, 3, 2, "2.json", &stored);
    w.receipt(
        &a,
        &[
            head(&a, 1, T0),
            inline.clone(),
            pointer,
            end(&a, 4, T0 + 100, 0),
        ],
    );
    let answer = opened(&mut w, &ask(vec![id(&a, 3), id(&a, 2)], None));
    let o = &answer.opened[0];
    assert_eq!(o.outcome, OPEN);
    assert_eq!(record_of(o).event.as_deref(), Some("sidecar"));
    // The loader kept the inline copy, A; B's digest must not be shown beside A as its contents.
    assert!(o.held.is_none(), "{:?}", o.held.as_ref().map(|h| &h.value));
    assert!(
        o.problem.as_deref().unwrap().contains("disagree"),
        "{:?}",
        o.problem
    );
    assert!(
        o.remedy.as_deref().unwrap().contains("copies.disagree"),
        "{:?}",
        o.remedy
    );
    assert_eq!(o.cost(), record_bytes(record_of(o)));
    // The record at seq 2 is the bundle's, and its ruling says the copies disagree. No sidecar
    // stores that record, so none is named beside it.
    let source = &answer.opened[1];
    assert_eq!(record_of(source).value["report"], json!("A"));
    assert!(source.sidecar.is_none(), "{:?}", source.sidecar);
    let reasons = &source.bundle.as_ref().unwrap().reuse.reasons;
    assert!(
        reasons.iter().any(|r| r.as_str() == "copies.disagree"),
        "{reasons:?}"
    );
}

#[test]
fn a_records_cost_is_its_rendered_json_so_an_exponent_costs_as_rendered() {
    let mut w = World::new();
    let a = run_id(1);
    let raw = format!(
        "{{\"event\":\"result\",\"t\":{},\"seq\":2,\"run\":\"{a}\",\"value\":1E2,\"_schema\":{{\"id\":\"t.count\",\"version\":\"1.0.0\"}}}}",
        T0 + 50
    );
    let text = format!("{}\n{raw}\n{}\n", head(&a, 1, T0), end(&a, 3, T0 + 100, 0));
    w.fs.create_dir_all(RECEIPTS, Access::Default).unwrap();
    w.fs.create_new(&receipt_path(&a), text.as_bytes(), Access::Default)
        .unwrap();
    let rendered = serde_json::to_string(&loaded(&w, &a, 2).value).unwrap();
    assert!(rendered.contains("1e+2"), "{rendered}");
    let cost = u64::try_from(rendered.len()).unwrap();
    assert_eq!(cost, u64::try_from(raw.len()).unwrap() + 1);
    assert_eq!(record_bytes(&loaded(&w, &a, 2)), cost);
    let at = opened(&mut w, &ask(vec![id(&a, 2)], Some(json!(cost))));
    assert_eq!(kinds(&at), [OPEN]);
    let below = opened(&mut w, &ask(vec![id(&a, 2)], Some(json!(cost - 1))));
    assert_eq!(kinds(&below), [OVER]);
    assert_eq!(below.opened[0].bytes, Some(cost));
}

// ---- Codex round 2 on #390 ---------------------------------------------------------------------

#[test]
fn a_source_opens_with_the_sidecar_whose_payload_it_is_not_one_whose_copy_lost() {
    let mut w = World::new();
    let a = run_id(1);
    let inline = tool_result(&a, 2, &json!({"report": "A"}));
    let lost = tool_result(&a, 2, &json!({"report": "B"})).to_string();
    let same = inline.to_string();
    let first = sidecar_file(&mut w, &a, 3, 2, "b.json", &lost);
    let second = sidecar_file(&mut w, &a, 4, 2, "a.json", &same);
    w.receipt(
        &a,
        &[
            head(&a, 1, T0),
            inline,
            first,
            second,
            end(&a, 5, T0 + 100, 0),
        ],
    );
    let answer = opened(&mut w, &ask(vec![id(&a, 2), id(&a, 3), id(&a, 4)], None));
    assert_eq!(kinds(&answer), [OPEN, OPEN, OPEN]);
    let source = &answer.opened[0];
    assert_eq!(record_of(source).value["report"], json!("A"));
    assert_eq!(source.sidecar.as_ref().map(|s| s.seq), Some(4));
    assert!(answer.opened[1].held.is_none());
    assert_eq!(
        answer.opened[2].held.as_ref().unwrap().value["report"],
        json!("A")
    );
}

#[test]
fn a_sidecar_whose_numbers_are_spelt_otherwise_than_an_inline_copy_still_holds_that_record() {
    let mut w = World::new();
    let a = run_id(1);
    let inline = tool_result(&a, 2, &json!({"n": 1, "m": 100}));
    // §1.3: copies agree when they state one value, however it is written.
    let stored = inline
        .to_string()
        .replace("\"n\":1", "\"n\":1.0")
        .replace("\"m\":100", "\"m\":1E2");
    assert!(stored.contains("1.0") && stored.contains("1E2"), "{stored}");
    let pointer = sidecar_file(&mut w, &a, 3, 2, "2.json", &stored);
    w.receipt(
        &a,
        &[head(&a, 1, T0), inline, pointer, end(&a, 4, T0 + 100, 0)],
    );
    let answer = opened(&mut w, &ask(vec![id(&a, 3), id(&a, 2)], None));
    let o = &answer.opened[0];
    assert!(o.problem.is_none(), "{:?}", o.problem);
    assert_eq!(o.held.as_ref().unwrap().seq, 2);
    assert_eq!(answer.opened[1].sidecar.as_ref().map(|s| s.seq), Some(3));
}

#[test]
fn a_copy_that_adds_a_field_without_disagreeing_is_not_called_a_disagreement() {
    let mut w = World::new();
    let a = run_id(1);
    let inline = tool_result(&a, 2, &json!({"report": "A", "extra": 1}));
    let stored = tool_result(&a, 2, &json!({"report": "A"})).to_string();
    let pointer = sidecar_file(&mut w, &a, 3, 2, "2.json", &stored);
    w.receipt(
        &a,
        &[head(&a, 1, T0), inline, pointer, end(&a, 4, T0 + 100, 0)],
    );
    let answer = opened(&mut w, &ask(vec![id(&a, 3)], None));
    let bundle = answer.load.bundles.iter().find(|b| b.run == a).unwrap();
    assert!(
        bundle
            .defects
            .iter()
            .all(|d| d.code.as_str() != "copies.disagree")
    );
    let o = &answer.opened[0];
    assert!(o.held.is_none());
    let (problem, remedy) = (o.problem.as_deref().unwrap(), o.remedy.as_deref().unwrap());
    assert!(!problem.contains("disagree"), "{problem}");
    assert!(!remedy.contains("copies.disagree"), "{remedy}");
    assert!(remedy.contains("seq 2"), "{remedy}");
}

// ---- Codex round 3 on #390 ---------------------------------------------------------------------

#[test]
fn a_sidecar_that_agrees_on_every_member_it_stores_is_not_said_to_disagree_when_another_does() {
    let mut w = World::new();
    let a = run_id(1);
    let inline = tool_result(&a, 2, &json!({"report": "A", "extra": 1}));
    let agrees = tool_result(&a, 2, &json!({"report": "A"})).to_string();
    let differs = tool_result(&a, 2, &json!({"report": "B"})).to_string();
    let first = sidecar_file(&mut w, &a, 3, 2, "a.json", &agrees);
    let second = sidecar_file(&mut w, &a, 4, 2, "b.json", &differs);
    w.receipt(
        &a,
        &[
            head(&a, 1, T0),
            inline,
            first,
            second,
            end(&a, 5, T0 + 100, 0),
        ],
    );
    let answer = opened(&mut w, &ask(vec![id(&a, 3), id(&a, 4)], None));
    let (agreeing, disagreeing) = (&answer.opened[0], &answer.opened[1]);
    assert!(agreeing.held.is_none() && disagreeing.held.is_none());
    let (problem, remedy) = (
        agreeing.problem.as_deref().unwrap(),
        agreeing.remedy.as_deref().unwrap(),
    );
    assert!(!problem.contains("disagree"), "{problem}");
    assert!(!remedy.contains("copies.disagree"), "{remedy}");
    assert!(
        disagreeing.problem.as_deref().unwrap().contains("disagree"),
        "{:?}",
        disagreeing.problem
    );
    assert!(
        disagreeing
            .remedy
            .as_deref()
            .unwrap()
            .contains("copies.disagree")
    );
}

// ---- review threads on #390 --------------------------------------------------------------------

#[test]
fn a_sidecar_event_only_a_projected_history_copy_holds_is_unchecked_by_either_seq() {
    let mut w = World::new();
    let a = run_id(1);
    w.receipt(&a, &[head(&a, 1, T0), end(&a, 5, T0 + 100, 0)]);
    // A projection of the run (§8) carries a `sidecar` event at seq 3 for source 2; the whole
    // receipt has neither, and a history segment never carries the stored bytes.
    let segment = [
        json!({"event": "history.transform", "t": T0, "seq": 8, "run": a, "name": "narrow",
            "sha256": "a".repeat(64), "_schema": {"id": "parley-vous.history.transform", "version": "1.0.0"}}),
        json!({"event": "sidecar", "t": T0 + 60, "seq": 3, "run": a, "source": 2, "path": format!("{a}/2.json"),
            "bytes": 10, "sha256": "b".repeat(64), "_schema": {"id": "parley-vous.sidecar", "version": "1.0.0"}}),
    ];
    let text: String = segment.iter().map(|l| l.to_string() + "\n").collect();
    w.fs.create_dir_all("/work/h", Access::Default).unwrap();
    w.fs.create_new("/work/h/seg.jsonl", text.as_bytes(), Access::Default)
        .unwrap();
    let opts = QueryOptions {
        history: vec!["h/seg.jsonl".to_owned()],
        ..QueryOptions::default()
    };
    let answer = opened_with(&mut w, &ask(vec![id(&a, 3), id(&a, 2)], None), &opts);
    assert_eq!(kinds(&answer), [SIDECAR, SIDECAR]);
    for o in &answer.opened {
        let sidecar = o.sidecar.as_ref().unwrap();
        assert_eq!(
            (sidecar.seq, sidecar.source, sidecar.state),
            (3, Some(2), SidecarState::Unchecked)
        );
        assert!(sidecar.resolved.is_none() && sidecar.actual.is_none());
        assert_eq!(record_of(o).event.as_deref(), Some("sidecar"));
        assert!(o.held.is_none());
        let remedy = o.remedy.as_deref().unwrap();
        assert!(remedy.contains("history"), "{remedy}");
        assert!(!remedy.contains("resolution on"), "{remedy}");
    }
}

/// A receipt of `receipt` lines and a projection of the run carrying `projected` lines, the
/// segment named in the options returned.
fn with_projection(
    w: &mut World,
    run: &str,
    receipt: &[Value],
    projected: &[Value],
) -> QueryOptions {
    w.receipt(run, receipt);
    let mut segment = vec![
        json!({"event": "history.transform", "t": T0, "seq": 8, "run": run,
        "name": "narrow", "sha256": "a".repeat(64),
        "_schema": {"id": "parley-vous.history.transform", "version": "1.0.0"}}),
    ];
    segment.extend(projected.iter().cloned());
    let text: String = segment.iter().map(|l| l.to_string() + "\n").collect();
    w.fs.create_dir_all("/work/h", Access::Default).unwrap();
    w.fs.create_new("/work/h/seg.jsonl", text.as_bytes(), Access::Default)
        .unwrap();
    QueryOptions {
        history: vec!["h/seg.jsonl".to_owned()],
        ..QueryOptions::default()
    }
}

fn projected_pointer(run: &str, source: &Value, bytes: &Value) -> Value {
    json!({"event": "sidecar", "t": T0 + 60, "seq": 3, "run": run, "source": source,
        "path": format!("{run}/2.json"), "bytes": bytes, "sha256": "b".repeat(64),
        "_schema": {"id": "parley-vous.sidecar", "version": "1.0.0"}})
}

#[test]
fn a_record_the_receipt_holds_opens_though_a_projected_sidecar_event_names_it() {
    let mut w = World::new();
    let a = run_id(1);
    let opts = with_projection(
        &mut w,
        &a,
        &[
            head(&a, 1, T0),
            decision(&a, 2, "kept"),
            end(&a, 5, T0 + 100, 0),
        ],
        &[projected_pointer(&a, &json!(2), &json!(10))],
    );
    let answer = opened_with(&mut w, &ask(vec![id(&a, 2), id(&a, 3)], None), &opts);
    assert_eq!(kinds(&answer), [OPEN, SIDECAR]);
    assert_eq!(
        record_of(&answer.opened[0]).value["decision"],
        json!("kept")
    );
    assert!(answer.opened[0].sidecar.is_none());
    let pointer = answer.opened[1].sidecar.as_ref().unwrap();
    assert_eq!((pointer.seq, pointer.state), (3, SidecarState::Unchecked));
}

#[test]
fn a_projected_sidecar_events_declared_numbers_past_two_to_the_53_are_not_read() {
    let mut w = World::new();
    let a = run_id(1);
    let past = json!(9_007_199_254_740_992_u64);
    let opts = with_projection(
        &mut w,
        &a,
        &[head(&a, 1, T0), end(&a, 5, T0 + 100, 0)],
        &[projected_pointer(&a, &past, &past)],
    );
    let answer = opened_with(&mut w, &ask(vec![id(&a, 3)], None), &opts);
    assert_eq!(kinds(&answer), [SIDECAR]);
    let pointer = answer.opened[0].sidecar.as_ref().unwrap();
    assert_eq!((pointer.source, pointer.declared_bytes), (None, None));
}

#[test]
fn a_record_only_a_projection_holds_opens_as_itself_though_a_projected_sidecar_event_names_it() {
    let mut w = World::new();
    let a = run_id(1);
    let opts = with_projection(
        &mut w,
        &a,
        &[head(&a, 1, T0), end(&a, 5, T0 + 100, 0)],
        &[
            decision(&a, 2, "projected"),
            projected_pointer(&a, &json!(2), &json!(10)),
        ],
    );
    let answer = opened_with(&mut w, &ask(vec![id(&a, 2), id(&a, 3)], None), &opts);
    assert_eq!(kinds(&answer), [OPEN, SIDECAR]);
    let record = record_of(&answer.opened[0]);
    assert!(record.projected);
    assert_eq!(record.value["decision"], json!("projected"));
}
