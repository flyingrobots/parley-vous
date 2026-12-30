//! Drill-down `parley-vous.page` emission (flyingrobots/parley-vous#433):
//!
//! Each requested identity in a drill-down emits one `parley-vous.page` line on stdout (and in the
//! receipt) carrying the Wesley-generated `OpenedRecord` payload with the original record nested
//! under its own identity and envelope.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]

#[path = "read_query_common/mod.rs"]
mod read_query_common;

mod read_local_user;
use parley_vous_core::port::{Access, Filesystem, StreamName};
use parley_vous_core::read::{
    AskerRequest, OpenBudgetRequest, OpenOutcome, OpenOutcomeKind, OpenRefusalCode, OpenRequest,
    QueryOptions, RecordRequest, WindowRequest,
};
use parley_vous_core::schema::{Verdict, validate_against};
use read_local_user::open_records;
use read_query_common::{RECEIPTS, T0, WIDE, World, end, head, receipt_path, run_id, step};
use serde_json::{Value, json};

fn page_schema() -> Value {
    let text = include_str!("../../../schemas/parley-vous.page.schema.json");
    serde_json::from_str(text).expect("valid page schema json")
}

fn ask(records: Vec<RecordRequest>, bytes: Option<u64>) -> OpenRequest {
    OpenRequest {
        asker: Some(AskerRequest {
            tool: Some(String::from("test-agent")),
            cwd: None,
            task: None,
            ..AskerRequest::default()
        }),
        view: Some(String::from("everything")),
        window: Some(WindowRequest {
            from: Some(json!(WIDE.0)),
            to: Some(json!(WIDE.1)),
            ..WindowRequest::default()
        }),
        note: None,
        records: Some(records),
        budget: bytes.map(|b| OpenBudgetRequest {
            bytes: Some(json!(b)),
            ms: None,
        }),
    }
}

fn id(run: &str, seq: u64) -> RecordRequest {
    RecordRequest {
        run: Some(String::from(run)),
        seq: Some(json!(seq)),
    }
}

fn step_with(run: &str, seq: u64, t: u64, decision: &str) -> Value {
    let mut line = step(run, seq, t);
    line["decision"] = json!(decision);
    line
}

fn stdout_lines(w: &World) -> Vec<Value> {
    w.stream_lines(StreamName::Stdout)
        .into_iter()
        .map(|l| serde_json::from_str(&l).expect("valid json line"))
        .collect()
}

fn page_lines(w: &World) -> Vec<Value> {
    stdout_lines(w)
        .into_iter()
        .filter(|l| l["event"] == json!("page"))
        .collect()
}

fn assert_valid_page(line: &Value) {
    let schema = page_schema();
    let verdict = validate_against(&schema, line);
    assert!(
        matches!(verdict, Verdict::Valid),
        "page line failed schema validation: {verdict:?}\nline: {line}"
    );
    assert_eq!(line["event"], json!("page"));
    assert_eq!(line["_schema"]["id"], json!("parley-vous.page"));
    assert_eq!(line["_schema"]["version"], json!("1.0.0"));
}

fn seed_run(w: &mut World, run: &str) {
    w.receipt(
        run,
        &[
            head(run, 0, T0),
            step_with(run, 1, T0 + 10, "first decision"),
            step_with(run, 2, T0 + 20, "second decision"),
            end(run, 3, T0 + 30, 0),
        ],
    );
}

#[test]
fn golden_two_opened_records_emit_two_page_lines_with_nested_originals() {
    let mut w = World::new();
    let run = run_id(1);
    seed_run(&mut w, &run);

    let req = ask(vec![id(&run, 1), id(&run, 2)], None);
    let out = open_records(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.random,
        &mut w.streams,
        &req,
        &QueryOptions::default(),
    )
    .expect("open ok");
    let OpenOutcome::Answered(answer) = out else {
        panic!("expected Answered, got {out:?}");
    };

    let all = stdout_lines(&w);
    let events: Vec<&str> = all.iter().map(|l| l["event"].as_str().unwrap()).collect();
    assert_eq!(events, ["run", "query", "page", "page", "end"], "{all:?}");

    let pages = page_lines(&w);
    assert_eq!(pages.len(), 2);

    // Outer envelope belongs to the drill-down read, not the opened run.
    for page in &pages {
        assert_valid_page(page);
        assert_eq!(page["run"], json!(answer.run));
        assert_ne!(page["run"], json!(run));
        assert_eq!(page["outcome"], json!("opened"));
        assert_eq!(page["bundle"]["terminated"], json!(true));
    }
    assert!(pages[0]["seq"].as_u64().unwrap() < pages[1]["seq"].as_u64().unwrap());

    // Pagination contract: first page has_more=true with a meaningful cursor; last has_more=false
    // and omits cursor.
    assert_eq!(pages[0]["has_more"], json!(true));
    let cursor = pages[0]["cursor"]
        .as_str()
        .expect("cursor required when has_more is true");
    assert_ne!(cursor, "");
    assert!(
        cursor.contains('1'),
        "cursor should point to next index: {cursor}"
    );
    assert!(
        cursor.contains(&run),
        "cursor should identify next record: {cursor}"
    );

    assert_eq!(pages[1]["has_more"], json!(false));
    assert!(
        pages[1].get("cursor").is_none(),
        "last page must omit cursor: {}",
        pages[1]
    );

    // Nested records keep their original identity, timestamp, event and contents.
    assert_eq!(pages[0]["id"], json!({"run": run, "seq": 1}));
    assert_eq!(pages[0]["record"]["run"], json!(run));
    assert_eq!(pages[0]["record"]["seq"], json!(1));
    assert_eq!(pages[0]["record"]["t"], json!(T0 + 10));
    assert_eq!(pages[0]["record"]["event"], json!("receipt.step"));
    assert_eq!(pages[0]["record"]["decision"], json!("first decision"));

    assert_eq!(pages[1]["id"], json!({"run": run, "seq": 2}));
    assert_eq!(pages[1]["record"]["run"], json!(run));
    assert_eq!(pages[1]["record"]["seq"], json!(2));
    assert_eq!(pages[1]["record"]["t"], json!(T0 + 20));
    assert_eq!(pages[1]["record"]["event"], json!("receipt.step"));
    assert_eq!(pages[1]["record"]["decision"], json!("second decision"));

    // Known failure mode: no top-level stdout line carries the opened run's id or event.
    assert!(
        all.iter().all(|l| l["run"] != json!(run)),
        "opened record must not be re-emitted at top level"
    );
}

#[test]
fn missing_run_and_missing_seq_emit_page_lines_without_record() {
    let mut w = World::new();
    let present = run_id(2);
    let absent = run_id(99);
    seed_run(&mut w, &present);

    let req = ask(vec![id(&absent, 1), id(&present, 42)], None);
    let out = open_records(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.random,
        &mut w.streams,
        &req,
        &QueryOptions::default(),
    )
    .expect("open ok");
    assert!(matches!(out, OpenOutcome::Answered(_)));

    let pages = page_lines(&w);
    assert_eq!(pages.len(), 2);
    for page in &pages {
        assert_valid_page(page);
    }

    assert_eq!(pages[0]["id"], json!({"run": absent, "seq": 1}));
    assert_eq!(pages[0]["outcome"], json!("run_not_found"));
    assert!(pages[0].get("record").is_none());
    assert!(pages[0]["problem"].as_str().is_some());
    assert!(pages[0]["remedy"].as_str().is_some());
    assert_eq!(pages[0]["has_more"], json!(true));
    assert!(pages[0]["cursor"].as_str().is_some());

    assert_eq!(pages[1]["id"], json!({"run": present, "seq": 42}));
    assert_eq!(pages[1]["outcome"], json!("seq_not_found"));
    assert!(pages[1].get("record").is_none());
    assert!(pages[1]["problem"].as_str().is_some());
    assert!(pages[1]["remedy"].as_str().is_some());
    assert_eq!(pages[1]["has_more"], json!(false));
    assert!(pages[1].get("cursor").is_none());
}

#[test]
fn held_back_line_emits_seq_not_found_page_naming_reader_limit() {
    let mut w = World::new();
    let run = run_id(3);
    // Nesting deeper than READER_DEPTH_LIMIT (128) is held back as line.beyond_reader_limit.
    let deep = format!("{}{}", "[".repeat(140), "]".repeat(140));
    let held_line = format!(
        "{{\"event\":\"step\",\"t\":{},\"seq\":2,\"run\":\"{run}\",\"x\":{deep},\"_schema\":{{\"id\":\"demo.step\",\"version\":\"1.0.0\"}}}}",
        T0 + 20
    );
    let mut raw = String::new();
    raw.push_str(&serde_json::to_string(&head(&run, 0, T0)).unwrap());
    raw.push('\n');
    raw.push_str(&serde_json::to_string(&step_with(&run, 1, T0 + 10, "ok")).unwrap());
    raw.push('\n');
    raw.push_str(&held_line);
    raw.push('\n');
    raw.push_str(&serde_json::to_string(&end(&run, 3, T0 + 30, 0)).unwrap());
    raw.push('\n');
    w.fs.create_dir_all(RECEIPTS, Access::Default).unwrap();
    w.fs.create_new(&receipt_path(&run), raw.as_bytes(), Access::Default)
        .unwrap();

    let req = ask(vec![id(&run, 2)], None);
    let out = open_records(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.random,
        &mut w.streams,
        &req,
        &QueryOptions::default(),
    )
    .expect("open ok");
    let OpenOutcome::Answered(answer) = out else {
        panic!("expected Answered, got {out:?}");
    };
    assert_eq!(answer.opened[0].outcome, OpenOutcomeKind::SeqNotFound);

    let pages = page_lines(&w);
    assert_eq!(pages.len(), 1);
    assert_valid_page(&pages[0]);
    assert_eq!(pages[0]["id"], json!({"run": run, "seq": 2}));
    assert_eq!(pages[0]["outcome"], json!("seq_not_found"));
    assert!(pages[0].get("record").is_none());
    let remedy = pages[0]["remedy"].as_str().unwrap();
    assert!(remedy.contains("line.beyond_reader_limit"), "{remedy}");
    assert_eq!(pages[0]["has_more"], json!(false));
    assert!(pages[0].get("cursor").is_none());
}

#[test]
fn sidecar_unavailable_emits_page_with_pointer_and_sidecar_resolution() {
    let mut w = World::new();
    let run = run_id(4);
    let pointer = json!({
        "event": "sidecar",
        "t": T0 + 10,
        "seq": 2,
        "run": run,
        "source": 1,
        "path": "sidecars/missing.json",
        "bytes": 42,
        "sha256": "a".repeat(64),
        "_schema": {"id": "parley-vous.sidecar", "version": "1.0.0"}
    });
    w.receipt(
        &run,
        &[head(&run, 0, T0), pointer, end(&run, 3, T0 + 30, 0)],
    );

    let req = ask(vec![id(&run, 1)], None);
    let out = open_records(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.random,
        &mut w.streams,
        &req,
        &QueryOptions::default(),
    )
    .expect("open ok");
    assert!(matches!(out, OpenOutcome::Answered(_)));

    let pages = page_lines(&w);
    assert_eq!(pages.len(), 1);
    assert_valid_page(&pages[0]);
    assert_eq!(pages[0]["id"], json!({"run": run, "seq": 1}));
    assert_eq!(pages[0]["outcome"], json!("sidecar_unavailable"));
    assert_eq!(pages[0]["record"]["event"], json!("sidecar"));
    assert_eq!(pages[0]["record"]["seq"], json!(2));
    assert_eq!(pages[0]["sidecar"]["state"], json!("missing"));
    assert!(pages[0]["problem"].as_str().is_some());
    assert!(pages[0]["remedy"].as_str().is_some());
    assert_eq!(pages[0]["has_more"], json!(false));
    assert!(pages[0].get("cursor").is_none());
}

#[test]
fn over_budget_emits_page_with_cost_and_no_record_while_later_id_fits() {
    let mut w = World::new();
    let run = run_id(5);
    w.receipt(
        &run,
        &[
            head(&run, 0, T0),
            step_with(&run, 1, T0 + 10, &"x".repeat(500)),
            step_with(&run, 2, T0 + 20, "tiny"),
            end(&run, 3, T0 + 30, 0),
        ],
    );

    let req = ask(vec![id(&run, 1), id(&run, 2)], Some(400));
    let out = open_records(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.random,
        &mut w.streams,
        &req,
        &QueryOptions::default(),
    )
    .expect("open ok");
    assert!(matches!(out, OpenOutcome::Answered(_)));

    let pages = page_lines(&w);
    assert_eq!(pages.len(), 2);
    for page in &pages {
        assert_valid_page(page);
    }

    assert_eq!(pages[0]["id"], json!({"run": run, "seq": 1}));
    assert_eq!(pages[0]["outcome"], json!("over_budget"));
    assert!(pages[0].get("record").is_none());
    assert!(pages[0]["bytes"].as_u64().unwrap() > 400);
    assert_eq!(pages[0]["has_more"], json!(true));
    assert!(pages[0]["cursor"].as_str().is_some());

    assert_eq!(pages[1]["id"], json!({"run": run, "seq": 2}));
    assert_eq!(pages[1]["outcome"], json!("opened"));
    assert_eq!(pages[1]["record"]["decision"], json!("tiny"));
    assert_eq!(pages[1]["has_more"], json!(false));
    assert!(pages[1].get("cursor").is_none());
}

#[test]
fn repeated_id_emits_one_page_per_request_occurrence() {
    let mut w = World::new();
    let run = run_id(6);
    seed_run(&mut w, &run);

    let req = ask(vec![id(&run, 1), id(&run, 1)], None);
    let out = open_records(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.random,
        &mut w.streams,
        &req,
        &QueryOptions::default(),
    )
    .expect("open ok");
    assert!(matches!(out, OpenOutcome::Answered(_)));

    let pages = page_lines(&w);
    assert_eq!(pages.len(), 2);
    assert_valid_page(&pages[0]);
    assert_valid_page(&pages[1]);
    assert_eq!(pages[0]["id"], json!({"run": run, "seq": 1}));
    assert_eq!(pages[1]["id"], json!({"run": run, "seq": 1}));
    assert_eq!(pages[0]["outcome"], json!("opened"));
    assert_eq!(pages[1]["outcome"], json!("opened"));
    assert_eq!(pages[0]["has_more"], json!(true));
    assert!(pages[0]["cursor"].as_str().is_some());
    assert_eq!(pages[1]["has_more"], json!(false));
    assert!(pages[1].get("cursor").is_none());
}

#[test]
fn invalid_record_id_is_refused_with_no_page_lines() {
    let mut w = World::new();
    let req = ask(
        vec![RecordRequest {
            run: Some(String::new()),
            seq: Some(json!(1)),
        }],
        None,
    );
    let out = open_records(
        &mut w.fs,
        &w.env,
        &mut w.clock,
        &mut w.random,
        &mut w.streams,
        &req,
        &QueryOptions::default(),
    )
    .expect("open ok");
    let OpenOutcome::Refused(refusals) = out else {
        panic!("expected Refused, got {out:?}");
    };
    assert!(
        refusals
            .iter()
            .any(|r| r.code == OpenRefusalCode::RecordsInvalid),
        "{refusals:?}"
    );
    assert_eq!(stdout_lines(&w).len(), 0);
}
