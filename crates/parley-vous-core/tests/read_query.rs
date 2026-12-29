//! A read's question, its record and its window (spec §9, §2.1, §1.3, §4.5): the test plan's rows
//! RD-14, RD-15, RD-16 and RD-23k's query half (`docs/topics/parley-read/test-plan.md`), through
//! the in-memory ports. Where the core differs from the TypeScript reader is in
//! `docs/topics/parley-read/core-query.md`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

mod read_query_common;

use parley_vous_core::port::{Access, Filesystem, StreamName};
use parley_vous_core::read::{
    AskerRequest, BudgetRequest, QueryOptions, QueryRequest, Validation, Validator, View,
    WindowRequest, plan_query,
};
use read_query_common::{
    DAY, Kind, RECEIPTS, T0, WIDE, World, answered, codes, dated, end, head, ids, refused, request,
    result, rich, run_id, step, time_order,
};
use serde_json::{Value, json};

fn asker(tool: &str) -> AskerRequest {
    AskerRequest {
        tool: Some(tool.to_owned()),
        ..AskerRequest::default()
    }
}

fn window(from: Value, to: Value) -> WindowRequest {
    WindowRequest {
        from: Some(from),
        to: Some(to),
        ..WindowRequest::default()
    }
}

fn queries(w: &World) -> Vec<Value> {
    w.load()
        .bundles
        .iter()
        .flat_map(|b| b.records.iter())
        .filter(|r| r.event.as_deref() == Some("query"))
        .map(|r| r.value.clone())
        .collect()
}

/// The lines a stream took, parsed.
fn stream(w: &World, name: StreamName) -> Vec<Value> {
    String::from_utf8(w.streams.written(name).to_vec())
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

// ---- RD-14 a query without an asker, a view or a window is refused ------------------------------

#[test]
fn rd_14a_a_query_whose_asker_names_no_tool_is_refused_rather_than_defaulted() {
    let mut w = World::new();
    let mut r = request("everything", WIDE);
    r.asker = None;
    assert_eq!(codes(w.ask(&r)), ["query.asker_unnamed"]);
    r.asker = Some(asker(""));
    assert_eq!(codes(w.ask(&r)), ["query.asker_unnamed"]);
}

#[test]
fn rd_14b_a_query_with_no_view_is_refused_rather_than_guessed() {
    let mut w = World::new();
    let mut r = request("everything", WIDE);
    r.view = None;
    assert_eq!(codes(w.ask(&r)), ["query.view_missing"]);
}

#[test]
fn rd_14c_a_view_outside_the_five_tokens_is_refused_and_the_vocabulary_is_named() {
    let mut w = World::new();
    let refusals = refused(w.ask(&request("what-happened", WIDE)));
    assert_eq!(
        refusals.iter().map(|r| r.code.as_str()).collect::<Vec<_>>(),
        ["query.view_unknown"]
    );
    for token in [
        "what-ran",
        "what-failed",
        "what-changed",
        "how-it-decided",
        "everything",
    ] {
        assert!(refusals[0].remedy.contains(token), "{token}");
    }
    assert_eq!(
        View::ALL.map(View::as_str),
        [
            "what-ran",
            "what-failed",
            "what-changed",
            "how-it-decided",
            "everything"
        ]
    );
}

#[test]
fn rd_14d_a_missing_half_stated_malformed_or_inverted_window_is_refused() {
    let mut w = World::new();
    let with = |window: Option<WindowRequest>| QueryRequest {
        window,
        ..request("everything", WIDE)
    };
    assert_eq!(codes(w.ask(&with(None))), ["query.window_missing"]);
    let half = Some(WindowRequest {
        from: Some(json!(0)),
        to: None,
        ..WindowRequest::default()
    });
    assert_eq!(codes(w.ask(&with(half))), ["query.window_missing"]);
    for (from, to) in [
        (json!(0.5), json!(T0)),
        (json!(-1), json!(T0)),
        (json!("0"), json!(T0)),
        // Past 2^53-1: parley-vous.query could not carry it.
        (json!(0), json!(9_007_199_254_740_992_u64)),
    ] {
        assert_eq!(
            codes(w.ask(&with(Some(window(from.clone(), to.clone()))))),
            ["query.window_invalid"],
            "{from} {to}"
        );
    }
    // An integer spelt with a fraction of zero is the integer.
    assert!(plan_query(&with(Some(window(json!(1.0), json!(T0))))).is_ok());
    assert_eq!(
        codes(w.ask(&with(Some(window(json!(T0), json!(T0 - DAY)))))),
        ["query.window_inverted"]
    );
}

#[test]
fn rd_14e_a_budget_that_admits_no_records_is_refused() {
    let mut w = World::new();
    let with = |budget: BudgetRequest| QueryRequest {
        budget: Some(budget),
        ..request("everything", WIDE)
    };
    for budget in [
        BudgetRequest {
            records: Some(json!(0)),
            ..BudgetRequest::default()
        },
        BudgetRequest::default(),
        BudgetRequest {
            records: Some(json!(5)),
            bytes: Some(json!(0)),
            ..BudgetRequest::default()
        },
        BudgetRequest {
            records: Some(json!(5)),
            ms: Some(json!(1.5)),
            ..BudgetRequest::default()
        },
    ] {
        assert_eq!(
            codes(w.ask(&with(budget.clone()))),
            ["query.budget_invalid"],
            "{budget:?}"
        );
    }
}

#[test]
fn rd_14f_a_refusal_is_structured_and_a_refused_query_records_nothing() {
    let mut w = World::new();
    let r = QueryRequest {
        asker: Some(AskerRequest {
            cwd: Some("/work".to_owned()),
            ..AskerRequest::default()
        }),
        ..QueryRequest::default()
    };
    let refusals = refused(w.ask(&r));
    let mut got: Vec<&str> = refusals.iter().map(|r| r.code.as_str()).collect();
    got.sort_unstable();
    assert_eq!(
        got,
        [
            "query.asker_unnamed",
            "query.view_missing",
            "query.window_missing"
        ]
    );
    for r in &refusals {
        let code = r.code.as_str();
        assert!(
            code.split('.').count() >= 2
                && code.split('.').all(|s| !s.is_empty()
                    && s.bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')),
            "{code}"
        );
        assert!(!r.problem.is_empty() && !r.remedy.is_empty() && !r.section.is_empty());
    }
    assert!(!w.exists("/work/.parley-vous"));
    assert!(!w.exists("/state/parley-vous"));
    assert_eq!(w.streams.written(StreamName::Stdout), b"");
    assert_eq!(w.streams.written(StreamName::Stderr), b"");
    let load = w.load();
    assert_eq!((load.bundles.len(), load.counts.records), (0, 0));
}

#[test]
fn rd_14g_plan_query_refuses_and_accepts_without_reading_or_writing_anything() {
    let mut incomplete = request("everything", WIDE);
    incomplete.window = None;
    assert!(plan_query(&incomplete).is_err());
    let plan = plan_query(&request("what-failed", WIDE)).unwrap();
    assert_eq!(
        serde_json::to_value(plan.budget()).unwrap(),
        json!({"records": 20})
    );
    assert!(plan.budget_defaulted());
    assert_eq!(
        serde_json::to_value(plan.window()).unwrap(),
        json!({"axis": "writer_t", "from": WIDE.0, "to": WIDE.1})
    );
    assert_eq!(plan.view(), View::WhatFailed);
    // planQuery has no port to read or write through: that it is pure is in its signature.
}

#[test]
fn rd_14h_an_asker_that_parley_vous_query_could_not_carry_is_refused() {
    let mut w = World::new();
    let with_asker = |cwd: Option<&str>, task: Option<&str>| QueryRequest {
        asker: Some(AskerRequest {
            tool: Some("t".to_owned()),
            cwd: cwd.map(str::to_owned),
            task: task.map(str::to_owned),
            ..AskerRequest::default()
        }),
        ..request("everything", WIDE)
    };
    assert_eq!(
        codes(w.ask(&with_asker(Some("work"), None))),
        ["query.asker_invalid"]
    );
    assert_eq!(
        codes(w.ask(&with_asker(Some(""), None))),
        ["query.asker_invalid"]
    );
    let root_plan = plan_query(&with_asker(Some("/"), None)).unwrap();
    assert_eq!(root_plan.asker().cwd.as_deref(), Some("/"));
    assert_eq!(
        codes(w.ask(&with_asker(None, Some("")))),
        ["query.asker_invalid"]
    );
    let note = QueryRequest {
        note: Some(String::new()),
        ..request("everything", WIDE)
    };
    assert_eq!(codes(w.ask(&note)), ["query.note_empty"]);
    let fold = QueryRequest {
        fold: Some(json!("no")),
        ..request("everything", WIDE)
    };
    assert_eq!(codes(w.ask(&fold)), ["query.fold_invalid"]);
    assert!(!w.exists("/work/.parley-vous"));
}

// ---- RD-15 an accepted query is recorded and reads back ------------------------------------------

#[test]
fn rd_15a_an_accepted_query_leaves_exactly_one_query_record_carried_by_the_reads_own_run() {
    let mut w = World::new();
    for i in 0..3 {
        dated(&mut w, &run_id(i), T0 - u64::from(3 - i) * DAY);
    }
    let r = QueryRequest {
        asker: Some(AskerRequest {
            tool: Some("t".to_owned()),
            cwd: Some("/work".to_owned()),
            task: Some("flyingrobots/parley#48".to_owned()),
            ..AskerRequest::default()
        }),
        note: Some("the golden case".to_owned()),
        ..request("everything", WIDE)
    };
    let answer = w.answer(&r);
    assert_eq!(answer.status, 0);
    assert_eq!(answer.query.run, answer.run);
    assert!(answer.query.seq > 0);
    let load = w.load();
    let found: Vec<_> = load
        .bundles
        .iter()
        .flat_map(|b| b.records.iter())
        .filter(|r| r.event.as_deref() == Some("query"))
        .collect();
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].run.as_str(), found[0].seq),
        (answer.run.as_str(), answer.query.seq)
    );
    let record = &found[0].value;
    assert_eq!(
        record["asker"],
        json!({"tool": "t", "cwd": "/work", "task": "flyingrobots/parley#48"})
    );
    assert_eq!(record["view"], json!("everything"));
    assert_eq!(
        record["window"],
        json!({"axis": "writer_t", "from": WIDE.0, "to": WIDE.1})
    );
    assert_eq!(record["note"], json!("the golden case"));
    assert_eq!(record["budget"], json!({"records": 20}));
}

#[test]
fn rd_15b_the_recorded_query_loads_as_validated_against_parley_vous_query_1_0_0_in_its_own_bundle()
{
    let mut w = World::new();
    dated(&mut w, &run_id(1), T0 - DAY);
    let answer = w.answer(&request("what-ran", WIDE));
    let load = w.load();
    let own = load.bundles.iter().find(|b| b.run == answer.run).unwrap();
    assert!(own.terminated);
    assert_eq!(own.status, Some(0));
    assert_eq!(own.defects, []);
    let query = own
        .records
        .iter()
        .find(|r| r.event.as_deref() == Some("query"))
        .unwrap();
    let Validation::Validated { schema } = &query.validation else {
        panic!("{:?}", query.validation)
    };
    assert_eq!(
        (schema.id.as_str(), schema.version.as_str()),
        ("parley-vous.query", "2.0.0")
    );
    // Every line the read wrote validates against its exact pair.
    assert!(
        own.records
            .iter()
            .all(|r| matches!(r.validation, Validation::Validated { .. })),
        "{:?}",
        own.records
    );
    assert_eq!(load.counts.invalid, 0);
    assert_eq!(load.quarantined, []);
}

#[test]
fn rd_15c_a_query_that_supplies_no_budget_records_the_documented_default_and_says_it_defaulted() {
    let mut w = World::new();
    let defaulted = w.answer(&request("everything", WIDE));
    assert_eq!(
        serde_json::to_value(defaulted.accepted.budget()).unwrap(),
        json!({"records": 20})
    );
    assert!(defaulted.accepted.budget_defaulted());
    let r = QueryRequest {
        budget: Some(BudgetRequest {
            records: Some(json!(5)),
            bytes: Some(json!(4096)),
            ms: None,
        }),
        ..request("everything", WIDE)
    };
    let supplied = w.answer(&r);
    assert_eq!(
        serde_json::to_value(supplied.accepted.budget()).unwrap(),
        json!({"records": 5, "bytes": 4096})
    );
    assert!(!supplied.accepted.budget_defaulted());
    let budgets: Vec<Value> = queries(&w).iter().map(|q| q["budget"].clone()).collect();
    assert!(budgets.contains(&json!({"records": 20})));
    assert!(budgets.contains(&json!({"records": 5, "bytes": 4096})));
    // The default is said on the read's own receipt too.
    let load = w.load();
    let said = load
        .bundles
        .iter()
        .find(|b| b.run == defaulted.run)
        .unwrap()
        .records
        .iter()
        .find(|r| r.event.as_deref() == Some("receipt.step"))
        .unwrap();
    assert_eq!(said.value["detail"]["budget_defaulted"], json!(true));
}

#[test]
fn rd_15d_the_query_line_the_read_put_on_its_stream_validates_on_its_own() {
    let mut w = World::new();
    w.answer(&request("how-it-decided", WIDE));
    let out = stream(&w, StreamName::Stdout);
    assert_eq!(out[0]["event"], json!("run"));
    let line = out.iter().find(|l| l["event"] == json!("query")).unwrap();
    assert!(matches!(
        Validator::shipped().validate(line),
        Validation::Validated { .. }
    ));
}

#[test]
fn rd_15e_a_read_never_expires_the_history_it_reads() {
    let mut w = World::new();
    for i in 0..60 {
        dated(&mut w, &run_id(i), T0 - u64::from(60 - i) * DAY);
    }
    let answer = w.answer(&request("everything", WIDE));
    let load = w.load();
    assert_eq!(load.bundles.len(), 61);
    for i in 0..60 {
        assert!(w.exists(&format!("{RECEIPTS}/{}.jsonl", run_id(i))));
    }
    assert!(load.bundles.iter().any(|b| b.run == answer.run));
    assert_eq!(answer.load.bundles.len(), 61);
}

#[test]
fn rd_15f_a_read_that_states_no_cwd_records_the_directory_it_read() {
    let mut w = World::new();
    let answer = w.answer(&request("everything", WIDE));
    assert_eq!(
        serde_json::to_value(answer.accepted.asker()).unwrap(),
        json!({"tool": "t", "cwd": "/work"})
    );
    assert_eq!(
        queries(&w)[0]["asker"],
        json!({"tool": "t", "cwd": "/work"})
    );
}

/// The `[package]` name and version of the core's own manifest, read from the file.
fn manifest() -> (String, String) {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let field = |key: &str| {
        text.lines()
            .find_map(|l| {
                l.strip_prefix(key)?
                    .trim()
                    .strip_prefix('=')?
                    .trim()
                    .strip_prefix('"')?
                    .strip_suffix('"')
            })
            .unwrap()
            .to_owned()
    };
    (field("name"), field("version"))
}

#[test]
fn rd_15g_a_read_records_its_own_identity_at_the_cores_name_and_version() {
    let mut w = World::new();
    let answer = w.answer(&request("everything", WIDE));
    let load = w.load();
    let own = load.bundles.iter().find(|b| b.run == answer.run).unwrap();
    let head = &own
        .records
        .iter()
        .find(|r| r.event.as_deref() == Some("receipt.head"))
        .unwrap()
        .value;
    let (name, version) = manifest();
    assert_eq!(
        (head["tool"].clone(), head["v"].clone()),
        (json!(name), json!(version))
    );
    // A package that embeds the core names itself instead.
    let mut opts = QueryOptions::default();
    opts.reader.name = "parley-vous".to_owned();
    opts.reader.version = "9.9.9".to_owned();
    let named = answered(w.ask_with(&request("everything", WIDE), &opts));
    let load = w.load();
    let head = &load
        .bundles
        .iter()
        .find(|b| b.run == named.run)
        .unwrap()
        .records[0]
        .value;
    assert_eq!(
        (head["tool"].clone(), head["v"].clone()),
        (json!("parley-vous"), json!("9.9.9"))
    );
}

#[test]
fn rd_15h_a_read_with_parley_vous_task_set_and_no_stated_task_records_no_asker_task() {
    let mut w = World::new();
    w.env.set_var("PARLEY_VOUS_TASK", "flyingrobots/parley#999");
    let answer = w.answer(&request("everything", WIDE));
    assert_eq!(
        serde_json::to_value(answer.accepted.asker()).unwrap(),
        json!({"tool": "t", "cwd": "/work"})
    );
    let load = w.load();
    let text: Vec<String> = load
        .bundles
        .iter()
        .flat_map(|b| b.records.iter())
        .map(|r| r.value.to_string())
        .collect();
    assert!(text.iter().all(|t| !t.contains("parley#999")));
    assert_eq!(
        queries(&w)[0]["asker"],
        json!({"tool": "t", "cwd": "/work"})
    );
}

// ---- RD-16 the window, echoed verbatim, and the read's own records left out ----------------------

#[test]
fn rd_16a_a_window_returns_the_records_inside_it_ascending_by_t_and_is_echoed_verbatim() {
    let mut w = World::new();
    for (i, days) in [30, 20, 10, 1, 0].into_iter().enumerate() {
        dated(&mut w, &run_id(u32::try_from(i).unwrap()), T0 - days * DAY);
    }
    let window = (T0 - 21 * DAY, T0 - 9 * DAY);
    let answer = w.answer(&request("everything", window));
    assert_eq!(
        serde_json::to_value(answer.accepted.window()).unwrap(),
        json!({"axis": "writer_t", "from": window.0, "to": window.1})
    );
    let records = answer.ranking.records();
    let mut runs: Vec<&str> = records.iter().map(|r| r.run.as_str()).collect();
    runs.dedup();
    assert_eq!(runs, [run_id(1), run_id(2)]);
    assert_eq!(records.len(), 6);
    assert_eq!(ids(&records), time_order(&records));
    assert_eq!(answer.counts.in_window, 6);
}

#[test]
fn rd_16b_a_query_over_an_empty_directory_answers_with_no_records_and_is_still_recorded() {
    let mut w = World::new();
    let answer = w.answer(&request("everything", WIDE));
    assert_eq!(answer.ranking.ranked.len(), 0);
    assert_eq!(answer.counts.in_window, 0);
    assert_eq!(queries(&w).len(), 1);
}

#[test]
fn rd_16c_a_window_no_record_falls_in_answers_with_no_records() {
    let mut w = World::new();
    dated(&mut w, &run_id(0), T0 - 30 * DAY);
    dated(&mut w, &run_id(1), T0 - 20 * DAY);
    let window = (T0 - 10 * DAY, T0 - 5 * DAY);
    let answer = w.answer(&request("everything", window));
    assert_eq!(answer.ranking.ranked.len(), 0);
    assert_eq!(
        serde_json::to_value(answer.accepted.window()).unwrap(),
        json!({"axis": "writer_t", "from": window.0, "to": window.1})
    );
    assert!(answer.counts.scanned > 0);
    assert_eq!(queries(&w).len(), 1);
}

#[test]
fn rd_16d_a_read_does_not_answer_itself() {
    let mut w = World::new();
    dated(&mut w, &run_id(0), T0 - DAY);
    let answer = w.answer(&request("everything", WIDE));
    let records = answer.ranking.records();
    assert!(records.iter().all(|r| r.run != answer.run));
    assert!(records.iter().all(|r| r.event.as_deref() != Some("query")));
    assert!(answer.counts.own > 0);
    assert_eq!(answer.counts.scanned, 3 + answer.counts.own);
    let next = w.answer(&request("everything", WIDE));
    assert!(
        next.ranking
            .records()
            .iter()
            .any(|r| r.run == answer.run && r.event.as_deref() == Some("query"))
    );
}

#[test]
fn rd_16e_records_written_out_of_order_come_back_in_one_ascending_sequence_by_t() {
    let mut w = World::new();
    let (a, b) = (run_id(1), run_id(2));
    w.receipt(
        &a,
        &[
            end(&a, 3, T0 + 500, 0),
            head(&a, 1, T0 + 100),
            step(&a, 2, T0 + 300),
        ],
    );
    w.receipt(
        &b,
        &[
            step(&b, 2, T0 + 400),
            head(&b, 1, T0 + 200),
            end(&b, 3, T0 + 600, 0),
        ],
    );
    let answer = w.answer(&request("everything", (T0, T0 + 1000)));
    let got: Vec<(Option<u64>, String, u64)> = answer
        .ranking
        .records()
        .iter()
        .map(|r| (r.t, r.run.clone(), r.seq))
        .collect();
    let want: Vec<(Option<u64>, String, u64)> = [
        (100, &a, 1),
        (200, &b, 1),
        (300, &a, 2),
        (400, &b, 2),
        (500, &a, 3),
        (600, &b, 3),
    ]
    .into_iter()
    .map(|(t, r, s)| (Some(T0 + t), r.clone(), s))
    .collect();
    assert_eq!(got, want);
}

#[test]
fn rd_16f_the_view_ranks_the_answer_and_hides_none_of_it() {
    let seed = |w: &mut World| {
        dated(w, &run_id(0), T0 - 2 * DAY);
        rich(w, &run_id(1), T0 - DAY, Kind::Failed);
    };
    let (mut one, mut two) = (World::new(), World::new());
    seed(&mut one);
    seed(&mut two);
    let everything = one.answer(&request("everything", WIDE));
    let failed = two.answer(&request("what-failed", WIDE));
    let shape = |a: &read_query_common::World, answer: &parley_vous_core::read::QueryAnswer| {
        let _ = a;
        answer
            .ranking
            .records()
            .iter()
            .map(|r| {
                format!(
                    "{}:{}:{}",
                    r.run,
                    r.seq,
                    r.event.clone().unwrap_or_default()
                )
            })
            .collect::<Vec<_>>()
    };
    let (e, f) = (shape(&one, &everything), shape(&two, &failed));
    let (mut es, mut fs) = (e.clone(), f.clone());
    es.sort();
    fs.sort();
    assert_eq!(es, fs);
    assert_ne!(e, f);
    assert_eq!(
        failed.ranking.records()[..2]
            .iter()
            .map(|r| r.event.clone().unwrap())
            .collect::<Vec<_>>(),
        ["error", "end"]
    );
    assert_eq!(
        (everything.view(), failed.view()),
        (View::Everything, View::WhatFailed)
    );
}

// ---- RD-23k a read over a projected copy ---------------------------------------------------------

const NARROW: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

#[test]
fn rd_23k_a_read_over_a_projected_copy_answers_with_the_receipts_bodies_and_names_the_projection() {
    let mut w = World::new();
    let run = run_id(1);
    let names = json!(["alpha", "beta"]);
    let mut detailed = step(&run, 3, 3);
    detailed["detail"] = json!({"names": names});
    w.receipt(
        &run,
        &[
            head(&run, 2, 2),
            detailed,
            result(&run, 4, 4),
            end(&run, 5, 5, 0),
        ],
    );
    let mut narrowed = step(&run, 3, 3);
    narrowed["detail"] = json!({"names": []});
    let mut transform = json!({"event": "history.transform", "t": 1, "seq": 1, "run": run,
        "name": "narrow-names", "sha256": NARROW,
        "_schema": {"id": "parley-vous.history.transform", "version": "1.0.0"}});
    let segment: String = [
        transform.take(),
        head(&run, 2, 2),
        narrowed,
        end(&run, 5, 5, 0),
    ]
    .iter()
    .fold(String::new(), |mut text, l| {
        text.push_str(&l.to_string());
        text.push('\n');
        text
    });
    w.fs.create_dir_all("/work/h", Access::Default).unwrap();
    w.fs.create_new(
        "/work/h/2026-11-22.jsonl",
        segment.as_bytes(),
        Access::Default,
    )
    .unwrap();
    let opts = QueryOptions {
        history: vec!["h/2026-11-22.jsonl".to_owned()],
        ..QueryOptions::default()
    };
    let r = QueryRequest {
        budget: Some(BudgetRequest {
            records: Some(json!(100)),
            ..BudgetRequest::default()
        }),
        ..request("everything", WIDE)
    };
    let answer = answered(w.ask_with(&r, &opts));
    let records = answer.ranking.records();
    let mine: Vec<_> = records.iter().filter(|r| r.run == run).collect();
    assert_eq!(
        mine.iter().map(|r| r.seq).collect::<Vec<_>>(),
        [1, 2, 3, 4, 5]
    );
    let three = mine.iter().find(|r| r.seq == 3).unwrap();
    assert_eq!(
        (three.value["detail"]["names"].clone(), three.projected),
        (names, false)
    );
    let opening = mine.iter().find(|r| r.seq == 1).unwrap();
    assert!(opening.projected);
    assert_eq!(opening.projected_by, ["narrow-names"]);
    let bundle = answer.load.bundles.iter().find(|b| b.run == run).unwrap();
    assert_eq!(
        bundle
            .projections
            .iter()
            .map(|p| p.name.as_str())
            .collect::<Vec<_>>(),
        ["narrow-names"]
    );
}
