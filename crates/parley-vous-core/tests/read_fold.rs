//! Folding runs (spec §2.3, §9) through the in-memory ports. Oracle: the spec and the
//! TypeScript reader's rows RD-90, RD-100g, RD-110, RD-112, RD-123b and #165
//! (`docs/topics/parley-read/test-plan.md`). The records are the loader's own, read from receipts.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code fails loudly"
)]
#![allow(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "run numbers in these tests are far below u32::MAX"
)]

mod read_common;

use std::collections::{BTreeMap, BTreeSet};

mod read_local_user;
use parley_vous_core::digest::sha256_hex;
use parley_vous_core::memory::{Fault, MemoryEnvironment, MemoryFilesystem, Op, Paths};
use parley_vous_core::port::FsErrorKind;
use parley_vous_core::read::{
    Bundle, LoadOptions, LoadedRecord, Outcome, View, coverage, fold_bundles, fold_runs,
};
use read_common::{RECEIPTS, lines, put, world};
use read_local_user::load_receipts;

fn world_with_home() -> (MemoryFilesystem, MemoryEnvironment) {
    let (fs, mut env) = world();
    env.set_home_dir(Some("/home/u"));
    (fs, env)
}

fn run_id(n: u32) -> String {
    format!("01M81NYC9E28S33150{n:08}")
}

/// One line of a run: a protocol event (its pair is `parley-vous.<event>`) or a tool's own
/// (`tool` set), with `extra` members (starting with `,`).
fn line(run: &str, seq: u32, t: u32, event: &str, tool: bool, extra: &str) -> String {
    let id = if tool {
        format!("t.{event}")
    } else {
        format!("parley-vous.{event}")
    };
    format!(
        "{{\"event\":\"{event}\",\"t\":{t},\"seq\":{seq},\"run\":\"{run}\",\"producer\":{{\"tool\":\"count\",\"v\":\"0.1.0\",\"hostname\":\"localhost\"}}{extra},\"_schema\":{{\"id\":\"{id}\",\"version\":\"1.0.0\"}}}}"
    )
}

/// What a run says about itself: its `inv`, a result, an `end` status, and members to add.
#[derive(Clone)]
struct Spec {
    inv: Option<&'static str>,
    resolved: &'static str,
    result: &'static str,
    status: u32,
    t0: u32,
    step: &'static str,
    head_extra: &'static str,
    end_redacted: bool,
}

impl Spec {
    fn new() -> Self {
        Self {
            inv: Some("sha256:aa"),
            resolved: "{\"command\":\"count\"}",
            result: "1",
            status: 0,
            t0: 100,
            step: "{\"id\":\"a\"}",
            head_extra: "",
            end_redacted: false,
        }
    }

    /// head (seq 1), step (2), result (3), end (4).
    fn lines(&self, run: &str) -> Vec<String> {
        let inv = self.inv.map_or(String::new(), |i| {
            format!(",\"inv\":\"{i}\",\"inv_derivation\":\"core/1\"")
        });
        let t = self.t0;
        vec![
            line(
                run,
                1,
                t,
                "receipt.head",
                false,
                &format!("{inv},\"resolved\":{}{}", self.resolved, self.head_extra),
            ),
            line(
                run,
                2,
                t + 1,
                "receipt.step",
                false,
                &format!(",\"step\":{}", self.step),
            ),
            line(
                run,
                3,
                t + 2,
                "result",
                true,
                &format!(",\"value\":{}", self.result),
            ),
            line(
                run,
                4,
                t + 3,
                "end",
                false,
                &format!(
                    ",\"status\":{},\"redacted\":{}",
                    self.status, self.end_redacted
                ),
            ),
        ]
    }
}

/// The records of runs written one file each, in run-id order, and the outcome of each as the
/// ranking would state it (failed, succeeded, undetermined).
struct Window {
    records: Vec<LoadedRecord>,
}

fn window(runs: &[(String, Vec<String>)]) -> Window {
    let (mut fs, env) = world_with_home();
    for (run, ls) in runs {
        put(&mut fs, &format!("{RECEIPTS}/{run}.jsonl"), &lines(ls));
    }
    let load = load_receipts(&fs, &env, &LoadOptions::default()).unwrap();
    Window {
        records: load.bundles.into_iter().flat_map(|b| b.records).collect(),
    }
}

fn outcomes_of(records: &[&LoadedRecord]) -> BTreeMap<String, Outcome> {
    let mut out: BTreeMap<String, Outcome> = BTreeMap::new();
    for r in records {
        let o = out.entry(r.run.clone()).or_insert(Outcome::Undetermined);
        match r.event.as_deref() {
            Some("error" | "startup.failed") => *o = Outcome::Failed,
            Some("end") => match r.value.get("status").and_then(serde_json::Value::as_u64) {
                Some(0) => {
                    if *o == Outcome::Undetermined {
                        *o = Outcome::Succeeded;
                    }
                }
                Some(_) => *o = Outcome::Failed,
                // A status that is not a number is unusable: the outcome stays undetermined.
                _ => {}
            },
            _ => {}
        }
    }
    out
}

fn fold_all(
    w: &Window,
    keep: impl Fn(&LoadedRecord) -> bool,
    view: Option<View>,
) -> parley_vous_core::read::Folding<'_> {
    let ranked: Vec<&LoadedRecord> = w.records.iter().filter(|r| keep(r)).collect();
    let outcomes = outcomes_of(&ranked);
    fold_runs(&ranked, Some(&outcomes), view, &BTreeSet::new())
}

fn runs_of(f: &parley_vous_core::read::Folding<'_>) -> BTreeSet<String> {
    f.records.iter().map(|r| r.run.clone()).collect()
}

fn make(specs: &[Spec]) -> (Window, Vec<String>) {
    let ids: Vec<String> = (1..=specs.len() as u32).map(run_id).collect();
    let runs: Vec<(String, Vec<String>)> = ids
        .iter()
        .zip(specs)
        .map(|(id, s)| (id.clone(), s.lines(id)))
        .collect();
    (window(&runs), ids)
}

fn at(base: &Spec, t0: u32) -> Spec {
    Spec { t0, ..base.clone() }
}

// ---- RD-90: what folds ------------------------------------------------------------------------

#[test]
fn rd_90a_five_identical_runs_are_named_once_by_the_most_recent() {
    let specs: Vec<Spec> = (0..5).map(|i| at(&Spec::new(), 100 + i * 10)).collect();
    let (w, ids) = make(&specs);
    let f = fold_all(&w, |_| true, Some(View::Everything));
    assert_eq!(runs_of(&f), BTreeSet::from([ids[4].clone()]));
    assert_eq!(f.records.len(), 4);
    let fold = &f.folds[&ids[4]];
    assert_eq!((fold.others, fold.records), (4, 16));
    let want: Vec<String> = ids[..4].iter().rev().cloned().collect();
    assert_eq!(fold.stands_for, want);
    assert_eq!(f.folded, 16);
}

#[test]
fn rd_90b_the_same_inv_with_a_different_outcome_status_or_error_is_never_folded() {
    for (a, b) in [
        (
            Spec::new(),
            Spec {
                status: 1,
                ..Spec::new()
            },
        ),
        (
            Spec {
                status: 1,
                ..Spec::new()
            },
            Spec {
                status: 2,
                ..Spec::new()
            },
        ),
    ] {
        let (w, _) = make(&[a, b]);
        let f = fold_all(&w, |_| true, None);
        assert!(f.folds.is_empty());
        assert_eq!(f.records.len(), 8);
    }
    // Two failures with different error codes.
    let runs: Vec<(String, Vec<String>)> = ["E1", "E2"]
        .iter()
        .enumerate()
        .map(|(i, code)| {
            let id = run_id(i as u32 + 1);
            let mut ls = Spec::new().lines(&id);
            ls.insert(
                2,
                line(
                    &id,
                    5,
                    110,
                    "error",
                    false,
                    &format!(",\"code\":\"{code}\""),
                ),
            );
            (id, ls)
        })
        .collect();
    let w = window(&runs);
    assert!(fold_all(&w, |_| true, None).folds.is_empty());
    // The same code folds.
    let runs: Vec<(String, Vec<String>)> = (1..=2)
        .map(|i| {
            let id = run_id(i);
            let mut ls = Spec::new().lines(&id);
            ls.insert(2, line(&id, 5, 110, "error", false, ",\"code\":\"E1\""));
            (id, ls)
        })
        .collect();
    assert_eq!(fold_all(&window(&runs), |_| true, None).folds.len(), 1);
}

#[test]
fn rd_90c_a_run_with_no_inv_is_never_folded_and_undetermined_runs_fold_by_their_reason() {
    let no_inv = Spec {
        inv: None,
        ..Spec::new()
    };
    let (w, _) = make(&[no_inv.clone(), no_inv.clone(), no_inv]);
    assert!(fold_all(&w, |_| true, None).folds.is_empty());
    // Two undetermined runs of one inv whose reasons differ: one has no end in the window, one an
    // end whose status it cannot use. They are two sections.
    let (id1, id2, id3) = (run_id(1), run_id(2), run_id(3));
    let no_end = |id: &str| -> Vec<String> { Spec::new().lines(id).into_iter().take(3).collect() };
    let unusable = |id: &str| -> Vec<String> {
        let mut l = Spec::new().lines(id);
        l[3] = line(
            id,
            4,
            103,
            "end",
            false,
            ",\"status\":\"x\",\"redacted\":false",
        );
        l
    };
    let w = window(&[(id1.clone(), no_end(&id1)), (id2.clone(), unusable(&id2))]);
    let ranked: Vec<&LoadedRecord> = w.records.iter().collect();
    let outcomes = outcomes_of(&ranked);
    assert_eq!(outcomes[&id1], Outcome::Undetermined);
    assert_eq!(outcomes[&id2], Outcome::Undetermined);
    assert!(fold_all(&w, |_| true, None).folds.is_empty());
    // Two undetermined runs of one reason do fold.
    let w = window(&[(id2.clone(), unusable(&id2)), (id3.clone(), unusable(&id3))]);
    assert_eq!(fold_all(&w, |_| true, None).folds.len(), 1);
    let w = window(&[(id1.clone(), no_end(&id1)), (id3.clone(), no_end(&id3))]);
    assert_eq!(fold_all(&w, |_| true, None).folds.len(), 1);
}

#[test]
fn rd_90d_a_redacted_run_and_a_run_the_window_cannot_show_unredacted_never_fold() {
    let redacted_head = Spec {
        head_extra: ",\"redacted\":[\"/a\"]",
        ..Spec::new()
    };
    let redacted_end = Spec {
        end_redacted: true,
        ..Spec::new()
    };
    for odd in [redacted_head, redacted_end] {
        let (w, _) = make(&[Spec::new(), odd]);
        assert!(fold_all(&w, |_| true, None).folds.is_empty());
    }
    // A redaction event.
    let id1 = run_id(1);
    let id2 = run_id(2);
    let mut l2 = Spec::new().lines(&id2);
    l2.push(line(
        &id2,
        5,
        110,
        "redaction",
        false,
        ",\"in\":3,\"at\":\"/v\"",
    ));
    let w = window(&[(id1.clone(), Spec::new().lines(&id1)), (id2, l2)]);
    assert!(fold_all(&w, |_| true, None).folds.is_empty());
    // Two runs whose window holds neither head nor end: nothing shows they are unredacted.
    let (w, _) = make(&[Spec::new(), Spec::new()]);
    let f = fold_all(
        &w,
        |r| !matches!(r.event.as_deref(), Some("receipt.head" | "end")),
        None,
    );
    assert!(f.folds.is_empty());
}

#[test]
fn rd_90e_the_fold_counts_the_records_of_the_runs_it_left_out() {
    // Twelve runs in four groups of three (four inv values), four records each.
    let invs = ["sha256:a1", "sha256:a2", "sha256:a3", "sha256:a4"];
    let specs: Vec<Spec> = (0..12)
        .map(|i| Spec {
            inv: Some(invs[i % 4]),
            ..at(&Spec::new(), 100 + i as u32 * 10)
        })
        .collect();
    let (w, _) = make(&specs);
    let f = fold_all(&w, |_| true, Some(View::Everything));
    assert_eq!(f.folded, 8 * 4);
    assert_eq!(f.folds.len(), 4);
    assert!(f.folds.values().all(|x| x.others == 2 && x.records == 8));
    assert_eq!(f.records.len(), 4 * 4);
}

#[test]
fn rd_90g_a_thousand_identical_runs_fold_into_one() {
    let specs: Vec<Spec> = (0..1000).map(|i| at(&Spec::new(), 100 + i)).collect();
    let (w, ids) = make(&specs);
    let f = fold_all(&w, |_| true, Some(View::Everything));
    let fold = &f.folds[&ids[999]];
    assert_eq!(
        (fold.others, fold.records, fold.stands_for.len()),
        (999, 3996, 999)
    );
    assert_eq!(f.records.len(), 4);
}

#[test]
fn rd_90i_the_count_a_reader_states_from_the_sections_is_the_windows() {
    // 50 runs: seven groups of one invocation (4, 4, 6, 3, 3, 10, 10 runs) and ten that stand alone.
    let sizes = [4_usize, 4, 6, 3, 3, 10, 10];
    let mut specs = Vec::new();
    let inv_names = ["g1", "g2", "g3", "g4", "g5", "g6", "g7"];
    for (g, n) in sizes.iter().enumerate() {
        for k in 0..*n {
            specs.push(Spec {
                inv: Some(inv_names[g]),
                ..at(&Spec::new(), 100 + (g * 20 + k) as u32)
            });
        }
    }
    let solo = ["s0", "s1", "s2", "s3", "s4", "s5", "s6", "s7", "s8", "s9"];
    for s in solo {
        specs.push(Spec {
            inv: Some(s),
            ..Spec::new()
        });
    }
    assert_eq!(specs.len(), 50);
    let (w, _) = make(&specs);
    let f = fold_all(&w, |_| true, Some(View::Everything));
    let sections = runs_of(&f).len();
    let others: usize = f.folds.values().map(|x| x.others).sum();
    assert_eq!(sections, 17);
    assert_eq!(sections + others, 50);
    assert!(f.folds.values().all(|x| x.records == x.others * 4));
}

#[test]
fn rd_90k_a_window_with_no_fold_states_one_run_per_section() {
    let specs: Vec<Spec> = ["a", "b", "c", "d", "e"]
        .iter()
        .map(|i| Spec {
            inv: Some(i),
            ..Spec::new()
        })
        .collect();
    let (w, _) = make(&specs);
    let f = fold_all(&w, |_| true, Some(View::Everything));
    assert!(f.folds.is_empty());
    assert_eq!(runs_of(&f).len(), 5);
    assert_eq!(f.folded, 0);
}

#[test]
fn nothing_folds_without_outcomes_and_a_held_back_run_never_folds() {
    let (w, ids) = make(&[Spec::new(), Spec::new()]);
    let ranked: Vec<&LoadedRecord> = w.records.iter().collect();
    let f = fold_runs(&ranked, None, None, &BTreeSet::new());
    assert!(f.folds.is_empty() && f.records.len() == 8);
    let outcomes = outcomes_of(&ranked);
    let held = BTreeSet::from([ids[0].clone()]);
    let f = fold_runs(&ranked, Some(&outcomes), None, &held);
    assert!(f.folds.is_empty());
    assert_eq!(f.records.len(), 8);
}

// ---- RD-100g, RD-123b: resolved ----------------------------------------------------------------

#[test]
fn rd_100g_runs_of_one_inv_whose_resolved_differs_are_not_folded() {
    let a = Spec {
        resolved: "{\"cwd\":\"/a\"}",
        ..at(&Spec::new(), 100)
    };
    let b = Spec {
        resolved: "{\"cwd\":\"/b\"}",
        ..at(&Spec::new(), 110)
    };
    let b2 = Spec {
        resolved: "{\"cwd\":\"/b\"}",
        ..at(&Spec::new(), 120)
    };
    let (w, ids) = make(&[a, b, b2]);
    let f = fold_all(&w, |_| true, None);
    assert_eq!(f.folds.keys().collect::<Vec<_>>(), vec![&ids[2]]);
    assert_eq!(f.folds[&ids[2]].stands_for, vec![ids[1].clone()]);
    assert_eq!(
        runs_of(&f),
        BTreeSet::from([ids[0].clone(), ids[2].clone()])
    );
}

#[test]
fn rd_123b_runs_whose_resolved_holds_integers_beyond_2_to_the_53_fold_by_their_exact_digits() {
    let r = |v: &'static str| Spec {
        resolved: v,
        ..Spec::new()
    };
    let specs = [
        Spec {
            t0: 100,
            ..r("{\"command\":\"count\",\"limit\":9007199254740993}")
        },
        Spec {
            t0: 110,
            ..r("{\"command\":\"count\",\"limit\":9007199254740992}")
        },
        Spec {
            t0: 120,
            ..r("{\"limit\":9007199254740993,\"command\":\"count\"}")
        },
    ];
    let (w, ids) = make(&specs);
    let f = fold_all(&w, |_| true, None);
    assert_eq!(f.folds.keys().collect::<Vec<_>>(), vec![&ids[2]]);
    assert_eq!(f.folds[&ids[2]].stands_for, vec![ids[0].clone()]);
    // A number is compared by its value, not its spelling.
    let (w, _) = make(&[
        Spec {
            t0: 100,
            ..r("{\"n\":1.0}")
        },
        Spec {
            t0: 110,
            ..r("{\"n\":1}")
        },
        Spec {
            t0: 120,
            ..r("{\"n\":1e0}")
        },
    ]);
    assert_eq!(fold_all(&w, |_| true, None).folds.len(), 1);
}

// ---- RD-110: a fold never hides a record that differs ------------------------------------------

#[test]
fn rd_110a_two_runs_whose_results_differ_are_both_returned() {
    let (w, _) = make(&[
        Spec {
            result: "1",
            ..Spec::new()
        },
        Spec {
            result: "2",
            ..Spec::new()
        },
    ]);
    let f = fold_all(&w, |_| true, Some(View::Everything));
    assert!(f.folds.is_empty());
    assert_eq!(f.records.len(), 8);
}

#[test]
fn rd_110b_only_runs_whose_result_records_are_all_equal_fold() {
    let pair = |a: &'static str, b: &'static str| {
        let (w, _) = make(&[
            Spec {
                result: a,
                ..at(&Spec::new(), 100)
            },
            Spec {
                result: b,
                ..at(&Spec::new(), 110)
            },
        ]);
        fold_all(&w, |_| true, None).folds.len()
    };
    assert_eq!(
        pair("{\"a\":1,\"b\":2}", "{\"b\":2,\"a\":1}"),
        1,
        "key order"
    );
    assert_eq!(
        pair("{\"a\":{\"x\":1}}", "{\"a\":{\"x\":2}}"),
        0,
        "nested value"
    );
    assert_eq!(pair("[1]", "[1,2]"), 0, "one against two");
    assert_eq!(pair("1", "1.0"), 1, "the same number written twice");
    assert_eq!(
        pair("9007199254740993", "9007199254740992"),
        0,
        "beyond 2^53"
    );
    // A result that is one record against two.
    let id1 = run_id(1);
    let id2 = run_id(2);
    let mut l2 = Spec::new().lines(&id2);
    l2.insert(3, line(&id2, 5, 105, "result", true, ",\"value\":1"));
    let w = window(&[(id1.clone(), Spec::new().lines(&id1)), (id2, l2)]);
    assert!(fold_all(&w, |_| true, None).folds.is_empty());
    // Pages and sidecars: a page's content differs; a sidecar is its bytes and digest alone.
    let page =
        |run: &str, content: &str| line(run, 5, 105, "page", false, &format!(",\"n\":{content}"));
    let side = |run: &str, sha: &str, path: &str| {
        line(
            run,
            6,
            106,
            "sidecar",
            false,
            &format!(",\"source\":3,\"path\":\"{path}\",\"bytes\":10,\"sha256\":\"{sha}\""),
        )
    };
    for (pa, pb, folds) in [("1", "2", false), ("1", "1", true)] {
        let (a, b) = (run_id(1), run_id(2));
        let (mut la, mut lb) = (Spec::new().lines(&a), Spec::new().lines(&b));
        la.push(page(&a, pa));
        lb.push(page(&b, pb));
        let w = window(&[(a, la), (b, lb)]);
        assert_eq!(
            fold_all(&w, |_| true, None).folds.len(),
            usize::from(folds),
            "{pa} {pb}"
        );
    }
    for (sa, sb, pa, pb, folds) in [
        ("aa", "bb", "r/1.json", "r/1.json", false),
        ("aa", "aa", "r/1.json", "r/2.json", true),
    ] {
        let (a, b) = (run_id(1), run_id(2));
        let (mut la, mut lb) = (Spec::new().lines(&a), Spec::new().lines(&b));
        la.push(side(&a, sa, pa));
        lb.push(side(&b, sb, pb));
        let w = window(&[(a, la), (b, lb)]);
        assert_eq!(
            fold_all(&w, |_| true, None).folds.len(),
            usize::from(folds),
            "{sa} {sb}"
        );
    }
}

#[test]
fn rd_110c_runs_whose_decisions_differ_do_not_fold_under_a_view_that_states_them() {
    let steps = (
        Spec {
            step: "{\"id\":\"a\"}",
            ..at(&Spec::new(), 100)
        },
        Spec {
            step: "{\"id\":\"b\"}",
            ..at(&Spec::new(), 110)
        },
    );
    let (w, _) = make(&[steps.0, steps.1]);
    for (view, folds) in [
        (View::HowItDecided, false),
        (View::Everything, false),
        (View::WhatRan, true),
        (View::WhatFailed, true),
        (View::WhatChanged, true),
    ] {
        assert_eq!(
            fold_all(&w, |_| true, Some(view)).folds.len(),
            usize::from(folds),
            "{view:?}"
        );
    }
    // Cache hits that differ.
    let hit = |run: &str, why: &str| {
        line(
            run,
            5,
            105,
            "cache.hit",
            false,
            &format!(",\"reason\":\"{why}\""),
        )
    };
    let (a, b) = (run_id(1), run_id(2));
    let (mut la, mut lb) = (Spec::new().lines(&a), Spec::new().lines(&b));
    la.push(hit(&a, "x"));
    lb.push(hit(&b, "y"));
    let w = window(&[(a, la), (b, lb)]);
    for (view, folds) in [
        (View::HowItDecided, false),
        (View::Everything, false),
        (View::WhatRan, false),
        (View::WhatFailed, true),
        (View::WhatChanged, true),
    ] {
        assert_eq!(
            fold_all(&w, |_| true, Some(view)).folds.len(),
            usize::from(folds),
            "{view:?}"
        );
    }
    // Equal decisions fold under every view.
    let (w, _) = make(&[Spec::new(), Spec::new()]);
    for view in [
        View::HowItDecided,
        View::Everything,
        View::WhatRan,
        View::WhatFailed,
        View::WhatChanged,
    ] {
        assert_eq!(
            fold_all(&w, |_| true, Some(view)).folds.len(),
            1,
            "{view:?}"
        );
    }
}

#[test]
fn rd_110f_and_i_a_fold_lists_its_runs_by_latest_record_then_greater_id_an_undated_run_last() {
    // Seven runs of one invocation. Latest records out of id order; two pairs tied; one run undated.
    let times = [500_u32, 300, 500, 400, 400, 100];
    let mut runs: Vec<(String, Vec<String>)> = Vec::new();
    for (i, t) in times.iter().enumerate() {
        let id = run_id(i as u32 + 1);
        runs.push((id.clone(), at(&Spec::new(), *t - 3).lines(&id)));
    }
    // The seventh run's lines state no `t` at all: it has no dated record, and is listed last.
    let id7 = run_id(7);
    let undated: Vec<String> = Spec::new()
        .lines(&id7)
        .into_iter()
        .map(|l| {
            let (before, after) = l.split_once("\"t\":").unwrap();
            let (_, rest) = after.split_once(',').unwrap();
            format!("{before}{rest}")
        })
        .collect();
    runs.push((id7, undated));
    let w = window(&runs);
    let f = fold_all(&w, |_| true, None);
    let rep = run_id(3);
    let fold = &f.folds[&rep];
    // Latest per run: 1:500 2:300 3:500 4:400 5:400 6:100, 7 undated. The tie at 500 is won by 3 (the
    // greater id); then 1; the 400 tie by 5, then 4; then 2, 6, 7.
    let want: Vec<String> = [1, 5, 4, 2, 6, 7].iter().map(|n| run_id(*n)).collect();
    assert_eq!(fold.stands_for, want);
    assert_eq!(fold.others, 6);
}

#[test]
fn rd_110k_a_fold_names_runs_not_records_a_folded_runs_result_can_sit_at_another_seq() {
    let (a, b) = (run_id(1), run_id(2));
    let la = Spec::new().lines(&a);
    // b took one more step: its result is at seq 4 and its end at seq 5, where a's are at 3 and 4.
    let mut lb = Spec::new().lines(&b);
    lb.insert(
        2,
        line(
            &b,
            3,
            102,
            "receipt.step",
            false,
            ",\"step\":{\"id\":\"a\"}",
        ),
    );
    lb[3] = line(&b, 4, 102, "result", true, ",\"value\":1");
    lb[4] = line(&b, 5, 103, "end", false, ",\"status\":0,\"redacted\":false");
    let w = window(&[(a.clone(), la), (b.clone(), lb)]);
    let seq_of = |run: &str, event: &str| {
        w.records
            .iter()
            .find(|r| r.run == run && r.event.as_deref() == Some(event))
            .map(|r| r.seq)
    };
    assert_ne!(seq_of(&a, "result"), seq_of(&b, "result"));
    assert_ne!(seq_of(&a, "end"), seq_of(&b, "end"));
    // Under `what-changed` the extra step is not compared, and the runs fold.
    let f = fold_all(&w, |_| true, Some(View::WhatChanged));
    assert_eq!(f.folds.len(), 1);
    let (rep, fold) = f.folds.iter().next().unwrap();
    assert_eq!((rep.as_str(), fold.stands_for.len()), (b.as_str(), 1));
}

#[test]
fn rd_110l_a_session_on_a_tool_s_own_record_is_content_and_on_a_read_s_own_lens_is_identity() {
    // A tool's own results that differ only in `session` are two results.
    let pair = |a: &'static str, b: &'static str| {
        let (w, _) = make(&[
            Spec {
                result: a,
                ..at(&Spec::new(), 100)
            },
            Spec {
                result: b,
                ..at(&Spec::new(), 110)
            },
        ]);
        fold_all(&w, |_| true, Some(View::Everything)).folds.len()
    };
    assert_eq!(pair("1", "1"), 1);
    // The value of a result is data: `session` nested inside is content too.
    assert_eq!(pair("{\"session\":\"a\"}", "{\"session\":\"b\"}"), 0);
    assert_eq!(pair("{\"session\":\"a\"}", "{\"session\":\"a\"}"), 1);
    // A read's own lens: `session` and `query` are identity; its other members are its result.
    let lens = |run: &str, extra: &str| line(run, 5, 105, "lens", false, extra);
    let tool_lens = |run: &str, extra: &str| line(run, 5, 105, "lens", true, extra);
    let cases: Vec<(&str, &str, bool, bool)> = vec![
        (
            ",\"session\":\"x\",\"n\":1",
            ",\"session\":\"y\",\"n\":1",
            false,
            true,
        ),
        (",\"n\":1", ",\"session\":\"y\",\"n\":1", false, true),
        (
            ",\"query\":{\"run\":\"a\",\"seq\":1},\"n\":1",
            ",\"query\":{\"run\":\"b\",\"seq\":9},\"n\":1",
            false,
            true,
        ),
        (",\"n\":1", ",\"n\":2", false, false),
        (
            ",\"n\":{\"session\":\"x\"}",
            ",\"n\":{\"session\":\"y\"}",
            false,
            false,
        ),
        // A tool's own record that happens to be named `lens`: compared whole.
        (",\"session\":\"x\"", ",\"session\":\"y\"", true, false),
        (",\"query\":1", ",\"query\":2", true, false),
        (",\"session\":\"x\"", ",\"session\":\"x\"", true, true),
    ];
    for (ea, eb, tool, folds) in cases {
        let (a, b) = (run_id(1), run_id(2));
        let (mut la, mut lb) = (Spec::new().lines(&a), Spec::new().lines(&b));
        let mk = if tool { tool_lens } else { lens };
        la.push(mk(&a, ea));
        lb.push(mk(&b, eb));
        let w = window(&[(a, la), (b, lb)]);
        assert_eq!(
            fold_all(&w, |_| true, Some(View::Everything)).folds.len(),
            usize::from(folds),
            "{ea} / {eb} tool={tool}"
        );
    }
}

// ---- RD-112: the window decides --------------------------------------------------------------

#[test]
fn rd_112a_a_window_that_closes_inside_two_runs_compares_what_it_holds() {
    // A answers 1 and, much later, 2, then ends; B answers 1 and ends after that.
    let (a, b) = (run_id(1), run_id(2));
    let la = vec![
        line(
            &a,
            1,
            100,
            "receipt.head",
            false,
            ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\"",
        ),
        line(&a, 2, 101, "result", true, ",\"value\":1"),
        line(&a, 3, 500, "result", true, ",\"value\":2"),
        line(&a, 4, 501, "end", false, ",\"status\":0,\"redacted\":false"),
    ];
    let lb = vec![
        line(
            &b,
            1,
            102,
            "receipt.head",
            false,
            ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\"",
        ),
        line(&b, 2, 103, "result", true, ",\"value\":1"),
        line(&b, 3, 200, "end", false, ",\"status\":0,\"redacted\":false"),
    ];
    let w = window(&[(a.clone(), la), (b.clone(), lb)]);
    // The window closes at t 150: it holds both runs' head and first result, and no end.
    let cut = fold_all(&w, |r| r.t.is_some_and(|t| t <= 150), None);
    assert_eq!(cut.folds.keys().collect::<Vec<_>>(), vec![&b]);
    assert_eq!((cut.folds[&b].others, cut.folds[&b].records), (1, 2));
    assert_eq!(cut.folds[&b].stands_for, vec![a.clone()]);
    // Both whole: the results differ, so nothing folds.
    assert!(fold_all(&w, |_| true, None).folds.is_empty());
}

#[test]
fn rd_112b_a_window_that_opens_after_a_runs_head_folds_on_what_follows() {
    // The heads are outside the window; `receipt.inputs` carries the `inv`; the ends say unredacted.
    let (a, b) = (run_id(1), run_id(2));
    let mk = |run: &str, first: Option<(u32, &str)>, t: u32| {
        let mut ls = vec![line(
            run,
            1,
            t,
            "receipt.head",
            false,
            ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\"",
        )];
        if let Some((ft, v)) = first {
            ls.push(line(run, 2, ft, "result", true, &format!(",\"value\":{v}")));
        }
        ls.push(line(
            run,
            3,
            t + 20,
            "receipt.inputs",
            false,
            ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\"",
        ));
        ls.push(line(run, 4, t + 21, "result", true, ",\"value\":2"));
        ls.push(line(
            run,
            5,
            t + 22,
            "end",
            false,
            ",\"status\":0,\"redacted\":false",
        ));
        ls
    };
    let w = window(&[
        (a.clone(), mk(&a, Some((101, "1")), 100)),
        (b.clone(), mk(&b, None, 200)),
    ]);
    // The window opens after A's first result: no head of either run is in it.
    let cut = fold_all(&w, |r| r.t.is_some_and(|t| t >= 110), None);
    assert_eq!(cut.folds.keys().collect::<Vec<_>>(), vec![&b]);
    assert_eq!((cut.folds[&b].others, cut.folds[&b].records), (1, 3));
    assert!(fold_all(&w, |_| true, None).folds.is_empty());
}

#[test]
fn rd_112c_two_runs_the_window_shows_to_have_failed_fold_across_its_closing_edge() {
    let (a, b) = (run_id(1), run_id(2));
    let mk = |run: &str, t: u32, extra_result: bool| {
        let mut ls = vec![
            line(
                run,
                1,
                t,
                "receipt.head",
                false,
                ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\"",
            ),
            line(run, 2, t + 1, "error", false, ",\"code\":\"E1\""),
            line(run, 3, t + 2, "result", true, ",\"value\":1"),
        ];
        if extra_result {
            ls.push(line(run, 4, t + 400, "result", true, ",\"value\":2"));
        }
        ls.push(line(
            run,
            5,
            t + 500,
            "end",
            false,
            ",\"status\":2,\"redacted\":false",
        ));
        ls
    };
    let w = window(&[
        (a.clone(), mk(&a, 100, true)),
        (b.clone(), mk(&b, 200, false)),
    ]);
    let cut = fold_all(&w, |r| r.t.is_some_and(|t| t <= 350), None);
    assert_eq!(cut.folds.keys().collect::<Vec<_>>(), vec![&b]);
    assert_eq!((cut.folds[&b].others, cut.folds[&b].records), (1, 3));
    assert!(fold_all(&w, |_| true, None).folds.is_empty());
}

#[test]
fn rd_112d_a_run_redacted_only_after_the_window_closes_folds_the_window_shows_nothing_redacted() {
    let (a, b) = (run_id(1), run_id(2));
    let head = |run: &str, t: u32| {
        line(
            run,
            1,
            t,
            "receipt.head",
            false,
            ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\"",
        )
    };
    let la = vec![
        head(&a, 100),
        line(&a, 2, 101, "result", true, ",\"value\":1"),
        line(
            &a,
            3,
            600,
            "redaction",
            false,
            ",\"in\":2,\"at\":\"/value\"",
        ),
        line(&a, 4, 601, "end", false, ",\"status\":0,\"redacted\":true"),
    ];
    let lb = vec![
        head(&b, 110),
        line(&b, 2, 111, "result", true, ",\"value\":1"),
        line(&b, 3, 700, "end", false, ",\"status\":0,\"redacted\":false"),
    ];
    let w = window(&[(a, la), (b.clone(), lb)]);
    let cut = fold_all(&w, |r| r.t.is_some_and(|t| t <= 200), None);
    assert_eq!(cut.folds.keys().collect::<Vec<_>>(), vec![&b]);
    assert_eq!((cut.folds[&b].others, cut.folds[&b].records), (1, 2));
    assert!(fold_all(&w, |_| true, None).folds.is_empty());
}

// ---- #165: a window clock that steps back --------------------------------------------------------

#[test]
fn flyingrobots_parley_vous_165_what_a_window_holds_of_a_run_is_decided_by_membership_not_by_time()
{
    // A run whose clock steps back at seq 3: its `t` runs 100, 200, 50, 300.
    let a = run_id(1);
    let ls = vec![
        line(
            &a,
            1,
            100,
            "receipt.head",
            false,
            ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\"",
        ),
        line(&a, 2, 200, "result", true, ",\"value\":1"),
        line(&a, 3, 50, "result", true, ",\"value\":2"),
        line(&a, 4, 300, "end", false, ",\"status\":0,\"redacted\":false"),
    ];
    let w = window(&[(a, ls)]);
    let run: Vec<LoadedRecord> = w.records.clone();
    // A window by time, [90, 250], holds seq 1, 2 and the stepped-back seq 3's neighbour only.
    let by_time: BTreeSet<u64> = run
        .iter()
        .filter(|r| r.t.is_some_and(|t| (90..=250).contains(&t)))
        .map(|r| r.seq)
        .collect();
    assert_eq!(by_time, BTreeSet::from([1, 2]));
    let c = coverage(&run, &by_time);
    assert_eq!(
        (c.whole, c.head_in_window, c.end_in_window),
        (false, true, false)
    );
    // A window holding the first and the last record and not the middle is not the whole run: a
    // reader that looked only at the first and last record would have called it whole.
    let ends_only = BTreeSet::from([1, 2, 4]);
    let c = coverage(&run, &ends_only);
    assert_eq!(
        (c.whole, c.head_in_window, c.end_in_window),
        (false, true, true)
    );
    let all: BTreeSet<u64> = run.iter().map(|r| r.seq).collect();
    assert!(coverage(&run, &all).whole);
    // A window that holds neither head nor end says so.
    let middle = BTreeSet::from([2, 3]);
    let c = coverage(&run, &middle);
    assert_eq!((c.head_in_window, c.end_in_window), (false, false));
}

// ---- Codex round 1 on PR 275 ------------------------------------------------------------------

fn load_of(runs: &[(String, Vec<String>)]) -> parley_vous_core::read::Load {
    let (mut fs, env) = world_with_home();
    for (run, ls) in runs {
        put(&mut fs, &format!("{RECEIPTS}/{run}.jsonl"), &lines(ls));
    }
    load_receipts(&fs, &env, &LoadOptions::default()).unwrap()
}

fn fold_bundles_of(
    bundles: &[Bundle],
    present: &[Bundle],
) -> parley_vous_core::read::Folding<'static> {
    // The ranked records are the loader's, in a leaked list for the test's sake.
    let all: Vec<&'static LoadedRecord> = Box::leak(Box::new(
        bundles
            .iter()
            .flat_map(|b| b.records.clone())
            .collect::<Vec<_>>(),
    ))
    .iter()
    .collect();
    let outcomes = outcomes_of(&all);
    fold_bundles(present, &all, Some(&outcomes), None)
}

#[test]
fn a_run_whose_bundle_is_not_foldable_never_folds_and_a_run_without_a_bundle_never_folds() {
    let (one, two, three) = (run_id(1), run_id(2), run_id(3));
    let mut with_junk = Spec::new().lines(&two);
    with_junk.push("this is not json".to_owned());
    let l = load_of(&[
        (one.clone(), Spec::new().lines(&one)),
        (two.clone(), with_junk),
        (three.clone(), Spec::new().lines(&three)),
    ]);
    let bundle = |run: &str| l.bundles.iter().find(|x| x.run == run).unwrap();
    assert!(!bundle(&two).foldable());
    assert!(bundle(&one).foldable() && bundle(&three).foldable());
    // one and three fold; two is a run with a missing line and stands alone.
    let f = fold_bundles_of(&l.bundles, &l.bundles);
    assert_eq!(f.folds.keys().collect::<Vec<_>>(), vec![&three]);
    assert_eq!(f.folds[&three].stands_for, vec![one.clone()]);
    assert!(f.records.iter().any(|r| r.run == two));
    // A run the caller gave no bundle for is not known to be foldable: it never folds.
    let without_c: Vec<Bundle> = l
        .bundles
        .iter()
        .filter(|x| x.run != three)
        .cloned()
        .collect();
    let f = fold_bundles_of(&l.bundles, &without_c);
    assert!(f.folds.is_empty());
}

#[test]
fn a_tool_sidecar_is_compared_whole_and_a_protocol_sidecar_by_its_bytes_and_digest() {
    let side = |run: &str, id_tool: bool, path: &str, extra: &str| {
        line(
            run,
            5,
            105,
            "sidecar",
            id_tool,
            &format!(",\"source\":3,\"path\":\"{path}\",\"bytes\":10,\"sha256\":\"aa\"{extra}"),
        )
    };
    for (tool, pa, pb, extra_b, folds) in [
        (false, "r/1.json", "r/2.json", "", true),
        (true, "r/1.json", "r/2.json", "", false),
        (true, "r/1.json", "r/1.json", ",\"note\":1", false),
        (true, "r/1.json", "r/1.json", "", true),
    ] {
        let (a, b) = (run_id(1), run_id(2));
        let (mut la, mut lb) = (Spec::new().lines(&a), Spec::new().lines(&b));
        la.push(side(&a, tool, pa, ""));
        lb.push(side(&b, tool, pb, extra_b));
        let w = window(&[(a, la), (b, lb)]);
        assert_eq!(
            fold_all(&w, |_| true, None).folds.len(),
            usize::from(folds),
            "tool={tool} {pa} {pb} {extra_b}"
        );
    }
}

#[test]
fn an_unrecognised_event_with_a_protocol_schema_id_is_part_of_the_result() {
    // An event token the protocol does not define, under a `parley-vous.*` id: not the tool's,
    // and not a token the fold may ignore, so two runs that differ in it do not fold.
    for (va, vb, folds) in [(1, 2, false), (1, 1, true)] {
        let (a, b) = (run_id(1), run_id(2));
        let (mut la, mut lb) = (Spec::new().lines(&a), Spec::new().lines(&b));
        la.push(line(
            &a,
            5,
            105,
            "future.event",
            false,
            &format!(",\"n\":{va}"),
        ));
        lb.push(line(
            &b,
            5,
            105,
            "future.event",
            false,
            &format!(",\"n\":{vb}"),
        ));
        let w = window(&[(a, la), (b, lb)]);
        assert_eq!(
            fold_all(&w, |_| true, None).folds.len(),
            usize::from(folds),
            "{va} {vb}"
        );
    }
}

#[test]
fn a_tool_s_own_sidecar_is_an_ordinary_record_the_loader_does_not_resolve_and_the_runs_fold() {
    // `t.sidecar` is the tool's own event: nothing to resolve, no file to find, no defect, and two
    // identical runs of it fold like any other.
    let tool_sidecar = |run: &str| {
        line(
            run,
            5,
            105,
            "sidecar",
            true,
            ",\"source\":3,\"path\":\"r/none.json\",\"bytes\":10,\"sha256\":\"aa\"",
        )
    };
    let (one, two) = (run_id(1), run_id(2));
    let (mut l1, mut l2) = (Spec::new().lines(&one), Spec::new().lines(&two));
    l1.push(tool_sidecar(&one));
    l2.push(tool_sidecar(&two));
    let l = load_of(&[(one.clone(), l1), (two.clone(), l2)]);
    for b in &l.bundles {
        assert!(b.sidecars.is_empty(), "{}: no sidecar resolved", b.run);
        assert!(
            b.defects
                .iter()
                .all(|d| !d.code.as_str().starts_with("sidecar.")),
            "{}: {:?}",
            b.run,
            b.defects
        );
        assert!(b.foldable());
    }
    let f = fold_bundles_of(&l.bundles, &l.bundles);
    assert_eq!(f.folds.len(), 1);
}

#[test]
fn a_protocol_sidecar_may_store_a_tool_s_own_sidecar_record_and_the_bundle_stays_foldable() {
    // §5 lets an oversized record of a tool be stored beside the receipt, whatever its event is
    // named. A protocol `sidecar` event points at it by the record's identity (the run and the
    // `seq`), not by the name of its event.
    let stored = |run: &str| {
        format!(
            "{{\"event\":\"sidecar\",\"t\":1,\"seq\":2,\"run\":\"{run}\",\"big\":\"payload\",\"_schema\":{{\"id\":\"t.sidecar\",\"version\":\"1.0.0\"}}}}\n"
        )
    };
    let (mut fs, env) = world_with_home();
    let ids = [run_id(1), run_id(2)];
    for id in &ids {
        let bytes = stored(id);
        let mut ls = Spec::new().lines(id);
        // The sidecar event, a protocol line, at seq 5, pointing at seq 2's stored record.
        ls.push(line(
            id,
            5,
            105,
            "sidecar",
            false,
            &format!(
                ",\"source\":2,\"path\":\"r/{id}.json\",\"bytes\":{},\"sha256\":\"{}\"",
                bytes.len(),
                sha256_hex(bytes.as_bytes())
            ),
        ));
        // Seq 2 is stored, not in the receipt: take it out of the receipt's lines.
        ls.remove(1);
        put(&mut fs, &format!("{RECEIPTS}/{id}.jsonl"), &lines(&ls));
        put(
            &mut fs,
            &format!("{RECEIPTS}/r/{id}.json"),
            bytes.as_bytes(),
        );
    }
    let l = load_receipts(&fs, &env, &LoadOptions::default()).unwrap();
    for b in &l.bundles {
        assert_eq!(
            b.sidecars[0].state,
            parley_vous_core::read::SidecarState::Intact,
            "{}",
            b.run
        );
        let restored = b.records.iter().find(|r| r.seq == 2).expect("restored");
        assert!(restored.from_sidecar);
        assert!(b.foldable(), "{:?}", b.defects);
    }
    // The stored bytes name their own run, so the two sidecars differ in digest; the records they
    // restore are equal without the envelope, and that is what the fold compares (#162): the two
    // runs fold, the fold having known it could compare them.
    let f = fold_bundles_of(&l.bundles, &l.bundles);
    assert_eq!(f.folds.len(), 1);
}

#[test]
fn a_tool_s_own_sidecar_event_is_never_read_from_disk() {
    let (one, two) = (run_id(1), run_id(2));
    let (mut fs, env) = world_with_home();
    for id in [&one, &two] {
        let mut ls = Spec::new().lines(id);
        ls.push(line(
            id,
            5,
            105,
            "sidecar",
            true,
            ",\"source\":3,\"path\":\"r/none.json\",\"bytes\":10,\"sha256\":\"aa\"",
        ));
        put(&mut fs, &format!("{RECEIPTS}/{id}.jsonl"), &lines(&ls));
    }
    // Any read of the named path is refused: a tool's own event is an ordinary record, so the
    // reader never goes to look.
    fs.inject(
        Op::Read,
        Paths::Exactly(&format!("{RECEIPTS}/r/none.json")),
        Fault::Refuse(FsErrorKind::Other, "must not read".to_owned()),
        0,
        None,
    )
    .unwrap();
    let l = load_receipts(&fs, &env, &LoadOptions::default()).unwrap();
    for b in &l.bundles {
        assert!(b.sidecars.is_empty(), "{:?}", b.sidecars);
        assert!(
            b.defects
                .iter()
                .all(|d| !d.code.as_str().starts_with("sidecar.")),
            "{:?}",
            b.defects
        );
        assert!(
            b.reuse
                .reasons
                .iter()
                .all(|r| !r.as_str().starts_with("sidecar.")),
            "{:?}",
            b.reuse
        );
    }
}

/// A line whose event is `sidecar` under the pair `id` as written (a raw JSON value).
fn sidecar_line(run: &str, id: Option<&str>, path: &str) -> String {
    let schema = id.map_or(String::new(), |i| {
        format!(",\"_schema\":{{\"id\":{i},\"version\":\"1.0.0\"}}")
    });
    format!(
        "{{\"event\":\"sidecar\",\"t\":105,\"seq\":5,\"run\":\"{run}\",\"source\":3,\"path\":\"{path}\",\"bytes\":10,\"sha256\":\"aa\"{schema}}}"
    )
}

#[test]
fn a_sidecar_event_is_the_protocols_only_by_its_exact_pair_or_by_naming_none() {
    // The exact id `parley-vous.sidecar` is the protocol's; an id that names another pair, the
    // protocol's or a tool's, is not (the event is that pair's, under a name that happens to be
    // `sidecar`); a line that names no pair, or an id that is not a string, is not a protocol
    // record (contracts Table 3b-i, flyingrobots/parley-vous#584).
    for (id, resolved) in [
        (Some("\"parley-vous.sidecar\""), true),
        (None, false),
        (Some("5"), false),
        (Some("null"), false),
        (Some("\"parley-vous.page\""), false),
        (Some("\"parley-vous.sidecar.v2\""), false),
        (Some("\"t.sidecar\""), false),
    ] {
        let one = run_id(1);
        let (mut fs, env) = world_with_home();
        let mut ls = Spec::new().lines(&one);
        ls.push(sidecar_line(&one, id, "r/none.json"));
        put(&mut fs, &format!("{RECEIPTS}/{one}.jsonl"), &lines(&ls));
        // A read of the named path is refused: whoever resolves it would show.
        fs.inject(
            Op::Read,
            Paths::Exactly(&format!("{RECEIPTS}/r/none.json")),
            Fault::Refuse(FsErrorKind::Other, "must not read".to_owned()),
            0,
            None,
        )
        .unwrap();
        let l = load_receipts(&fs, &env, &LoadOptions::default()).unwrap();
        let b = &l.bundles[0];
        assert_eq!(b.sidecars.len(), usize::from(resolved), "{id:?}");
        assert!(
            b.defects
                .iter()
                .any(|d| d.code.as_str().starts_with("sidecar."))
                == resolved,
            "{id:?}: {:?}",
            b.defects
        );
    }
}

#[test]
fn a_projection_s_tool_sidecar_does_not_account_for_a_record_the_projection_omits() {
    // The projection carries a tool's own `sidecar` event whose `source` is 2, and omits seq 2.
    // Only a protocol sidecar stands in for the record it stores, so seq 2 stays withheld.
    let one = run_id(1);
    let (mut fs, env) = world_with_home();
    put(
        &mut fs,
        &format!("{RECEIPTS}/{one}.jsonl"),
        &lines(&Spec::new().lines(&one)),
    );
    let tool = line(
        &one,
        5,
        105,
        "sidecar",
        true,
        ",\"source\":2,\"path\":\"r/x.json\",\"bytes\":1,\"sha256\":\"aa\"",
    );
    let seg = vec![
        read_common::transform(&one, 9, "narrow", &"a".repeat(64)),
        Spec::new().lines(&one).remove(0),
        tool,
    ];
    put(&mut fs, "/work/h/seg.jsonl", &lines(&seg));
    let opts = LoadOptions {
        locate: parley_vous_core::read::LocateOptions {
            history: vec![String::from("h/seg.jsonl")],
            ..parley_vous_core::read::LocateOptions::default()
        },
        ..LoadOptions::default()
    };
    let l = load_receipts(&fs, &env, &opts).unwrap();
    let note = &l.bundles[0].projections[0];
    assert!(note.withheld.contains(&2), "{:?}", note.withheld);
}

#[test]
fn a_sidecar_event_that_names_no_pair_is_not_resolved_as_protocol() {
    // Under contracts Table 3b-i (flyingrobots/parley-vous#584), a line with no `_schema` at all
    // is not a protocol record, so it is neither resolved as a protocol sidecar nor folded in.
    let one = run_id(1);
    let stored = format!(
        "{{\"event\":\"x\",\"t\":2,\"seq\":3,\"run\":\"{one}\",\"big\":\"payload\",\"_schema\":{{\"id\":\"t.x\",\"version\":\"1.0.0\"}}}}\n"
    );
    let event = format!(
        "{{\"event\":\"sidecar\",\"t\":105,\"seq\":5,\"run\":\"{one}\",\"source\":3,\"path\":\"r/3.json\",\"bytes\":{},\"sha256\":\"{}\"}}",
        stored.len(),
        sha256_hex(stored.as_bytes())
    );
    let (mut fs, env) = world_with_home();
    let mut ls = Spec::new().lines(&one);
    // Seq 3 is stored, not in the receipt.
    ls.remove(2);
    ls.push(event);
    put(&mut fs, &format!("{RECEIPTS}/{one}.jsonl"), &lines(&ls));
    put(&mut fs, &format!("{RECEIPTS}/r/3.json"), stored.as_bytes());
    let l = load_receipts(&fs, &env, &LoadOptions::default()).unwrap();
    let b = &l.bundles[0];
    assert_eq!(b.sidecars, []);
    assert!(b.records.iter().all(|r| r.seq != 3));
}

// ---- #295: a record is protocol evidence only by its exact schema id --------------------------

/// The runs `a` and `b`, each with the lines `lines_of` makes, after a result at seq 3.
fn fold_count(runs: &[(String, Vec<String>)]) -> usize {
    let w = window(runs);
    fold_all(&w, |_| true, None).folds.len()
}

#[test]
fn a_tool_owned_head_or_end_never_supplies_an_inv_or_proof_of_no_redaction() {
    // The real head and end are outside the window. A tool's own `receipt.head` with an `inv`
    // would supply the key, and a tool's own `end` saying `redacted: false` would supply the proof
    // that nothing was redacted; neither is protocol evidence.
    let (one, two) = (run_id(1), run_id(2));
    let tool_head = |run: &str| line(run, 1, 100, "receipt.head", true, ",\"inv\":\"sha256:aa\"");
    let tool_end = |run: &str| line(run, 4, 103, "end", true, ",\"status\":0,\"redacted\":false");
    let result = |run: &str| line(run, 3, 102, "result", true, ",\"value\":1");
    // A tool's own head with the `inv`, and no protocol head or end: no key, no fold.
    assert_eq!(
        fold_count(&[
            (
                one.clone(),
                vec![tool_head(&one), result(&one), tool_end(&one)]
            ),
            (
                two.clone(),
                vec![tool_head(&two), result(&two), tool_end(&two)]
            ),
        ]),
        0
    );
    // A protocol head gives the key, but a tool's own end is no proof for a window with no head:
    // the `inv` comes from `receipt.inputs`, and the only `redacted: false` is the tool's.
    let inputs = |run: &str| {
        line(
            run,
            2,
            101,
            "receipt.inputs",
            false,
            ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\"",
        )
    };
    assert_eq!(
        fold_count(&[
            (
                one.clone(),
                vec![inputs(&one), result(&one), tool_end(&one)]
            ),
            (
                two.clone(),
                vec![inputs(&two), result(&two), tool_end(&two)]
            ),
        ]),
        0
    );
    // The same with a protocol end holding the proof folds.
    let end = |run: &str| {
        line(
            run,
            4,
            103,
            "end",
            false,
            ",\"status\":0,\"redacted\":false",
        )
    };
    assert_eq!(
        fold_count(&[
            (one.clone(), vec![inputs(&one), result(&one), end(&one)]),
            (two.clone(), vec![inputs(&two), result(&two), end(&two)]),
        ]),
        1
    );
}

#[test]
fn a_record_that_only_resembles_the_readers_lens_keeps_its_session_and_query() {
    let lens = |run: &str, id: &str, session: &str| {
        format!(
            "{{\"event\":\"lens\",\"t\":105,\"seq\":5,\"run\":\"{run}\",\"session\":\"{session}\",\"n\":1,\"_schema\":{{\"id\":\"{id}\",\"version\":\"1.0.0\"}}}}"
        )
    };
    for (id, folds) in [
        ("parley-vous.lens", true),
        ("parley-vous.future-result", false),
        ("parley-vous.lens.v2", false),
        ("t.lens", false),
    ] {
        let (a, b) = (run_id(1), run_id(2));
        let (mut la, mut lb) = (Spec::new().lines(&a), Spec::new().lines(&b));
        la.push(lens(&a, id, "x"));
        lb.push(lens(&b, id, "y"));
        assert_eq!(fold_count(&[(a, la), (b, lb)]), usize::from(folds), "{id}");
    }
}

#[test]
fn a_second_protocol_head_carrying_redacted_blocks_the_fold() {
    let (a, b) = (run_id(1), run_id(2));
    let la = Spec::new().lines(&a);
    let mut lb = Spec::new().lines(&b);
    // A second head at another seq, carrying `redacted`; the first ranked head has none.
    lb.push(line(
        &b,
        7,
        110,
        "receipt.head",
        false,
        ",\"inv\":\"sha256:aa\",\"inv_derivation\":\"core/1\",\"redacted\":[\"/a\"]",
    ));
    assert_eq!(fold_count(&[(a, la), (b, lb)]), 0);
}

#[test]
fn an_end_under_another_pair_is_compared_as_a_result_and_never_dropped() {
    // Every record is compared by exactly one rule: a record that is not the protocol's `end` is a
    // result, whole, whatever its event is called. Two runs that differ only in the status of such
    // a line are two results.
    let other = |run: &str, status: u32| {
        format!(
            "{{\"event\":\"end\",\"t\":106,\"seq\":6,\"run\":\"{run}\",\"status\":{status},\"_schema\":{{\"id\":\"parley-vous.future-result\",\"version\":\"1.0.0\"}}}}"
        )
    };
    for (sa, sb, folds) in [(1, 2, false), (1, 1, true)] {
        let (a, b) = (run_id(1), run_id(2));
        let (mut la, mut lb) = (Spec::new().lines(&a), Spec::new().lines(&b));
        la.push(other(&a, sa));
        lb.push(other(&b, sb));
        assert_eq!(
            fold_count(&[(a, la), (b, lb)]),
            usize::from(folds),
            "{sa} {sb}"
        );
    }
    // The same for a protocol event name carrying a tool's own id, whatever the event.
    for event in ["receipt.step", "receipt.inputs", "error", "redaction_note"] {
        let tool = |run: &str, n: u32| line(run, 6, 106, event, true, &format!(",\"n\":{n}"));
        let (a, b) = (run_id(1), run_id(2));
        let (mut la, mut lb) = (Spec::new().lines(&a), Spec::new().lines(&b));
        la.push(tool(&a, 1));
        lb.push(tool(&b, 2));
        assert_eq!(fold_count(&[(a, la), (b, lb)]), 0, "{event}");
    }
}

#[test]
fn a_tool_owned_head_gives_no_inv_even_beside_a_protocol_end_that_proves_no_redaction() {
    // The protocol `end` says `redacted: false`, so the only thing missing is a key: the `inv` is
    // on a tool's own `receipt.head`, and there is no `receipt.inputs`. Accepting that head's
    // `inv` would make the two runs fold.
    let (one, two) = (run_id(1), run_id(2));
    let make = |run: &str| {
        vec![
            line(run, 1, 100, "receipt.head", true, ",\"inv\":\"sha256:aa\""),
            line(run, 3, 102, "result", true, ",\"value\":1"),
            line(
                run,
                4,
                103,
                "end",
                false,
                ",\"status\":0,\"redacted\":false",
            ),
        ]
    };
    assert_eq!(
        fold_count(&[(one.clone(), make(&one)), (two.clone(), make(&two))]),
        0
    );
}

#[test]
fn swapping_a_protocol_error_for_one_under_another_pair_changes_the_fold() {
    // Two runs whose `error` lines say the same thing: when both are the protocol's they fold;
    // when one is under `parley-vous.future-result` it is a result of that run and the other's is
    // a code, so they do not.
    let error = |run: &str, id: &str| {
        format!(
            "{{\"event\":\"error\",\"t\":106,\"seq\":6,\"run\":\"{run}\",\"code\":\"E1\",\"_schema\":{{\"id\":\"{id}\",\"version\":\"1.0.0\"}}}}"
        )
    };
    for (ia, ib, folds) in [
        ("parley-vous.error", "parley-vous.error", true),
        ("parley-vous.error", "parley-vous.future-result", false),
        ("parley-vous.future-result", "parley-vous.error", false),
        (
            "parley-vous.future-result",
            "parley-vous.future-result",
            true,
        ),
    ] {
        let (a, b) = (run_id(1), run_id(2));
        let (mut la, mut lb) = (Spec::new().lines(&a), Spec::new().lines(&b));
        la.push(error(&a, ia));
        lb.push(error(&b, ib));
        assert_eq!(
            fold_count(&[(a, la), (b, lb)]),
            usize::from(folds),
            "{ia} / {ib}"
        );
    }
}

#[test]
fn a_foreign_id_error_is_never_in_the_code_sequence() {
    // Isolates the code partition. Each run holds the protocol's `error` (code E1) and a foreign
    // `error` under `parley-vous.future-result` (code E2), in the opposite order by `seq`. As
    // results the two runs are equal (the foreign line is the same whole), so the only thing that
    // could keep them apart is the code sequence; by token it would read [E1, E2] against
    // [E2, E1], and by identity it reads [E1] against [E1]: they fold.
    let error = |run: &str, seq: u32, code: &str, id: &str| {
        format!(
            "{{\"event\":\"error\",\"t\":106,\"seq\":{seq},\"run\":\"{run}\",\"code\":\"{code}\",\"_schema\":{{\"id\":\"{id}\",\"version\":\"1.0.0\"}}}}"
        )
    };
    let (a, b) = (run_id(1), run_id(2));
    let (mut la, mut lb) = (Spec::new().lines(&a), Spec::new().lines(&b));
    la.push(error(&a, 5, "E1", "parley-vous.error"));
    la.push(error(&a, 6, "E2", "parley-vous.future-result"));
    lb.push(error(&b, 5, "E2", "parley-vous.future-result"));
    lb.push(error(&b, 6, "E1", "parley-vous.error"));
    assert_eq!(fold_count(&[(a, la), (b, lb)]), 1);
}

#[test]
fn two_runs_whose_bootstrap_receipt_paths_differ_still_fold() {
    // Spec §3.1: the bootstrap line is `event: "run"` under `parley-vous.run.bootstrap`. It names
    // the run's receipt, which differs from run to run and is no part of what the run did.
    let bootstrap = |run: &str, path: &str| {
        format!(
            "{{\"event\":\"run\",\"t\":99,\"seq\":0,\"run\":\"{run}\",\"producer\":{{\"tool\":\"count\",\"v\":\"0.1.0\",\"hostname\":\"localhost\"}},\"tool\":\"count\",\"v\":\"0.1.0\",\"paths\":{{\"receipt\":\"{path}\"}},\"_schema\":{{\"id\":\"parley-vous.run.bootstrap\",\"version\":\"1.0.0\"}}}}"
        )
    };
    let (a, b) = (run_id(1), run_id(2));
    let (mut la, mut lb) = (Spec::new().lines(&a), Spec::new().lines(&b));
    la.insert(0, bootstrap(&a, "/work/.parley-vous/receipts/a.jsonl"));
    lb.insert(0, bootstrap(&b, "/work/.parley-vous/receipts/b.jsonl"));
    // The fixture is the shipped shape: each bootstrap line validates against its schema.
    let validator = parley_vous_core::read::Validator::shipped();
    for line in [&la[0], &lb[0]] {
        let value: serde_json::Value = serde_json::from_str(line).unwrap();
        assert!(
            matches!(
                validator.validate(&value),
                parley_vous_core::read::Validation::Validated { .. }
            ),
            "{line}: {:?}",
            validator.validate(&value)
        );
    }
    assert_eq!(fold_count(&[(a, la), (b, lb)]), 1);
}

// ---- #162: a result stored in a sidecar folds by the record it restores --------------------------

/// How a run's result record is kept.
#[derive(Clone, Copy)]
enum Kept {
    /// In the receipt, as any other record.
    Inline,
    /// Over the receipt's threshold: stored beside it, and a `sidecar` event names it.
    Stored,
    /// Stored, and the file is gone.
    StoredThenMissing,
    /// Stored, and the file was edited after the receipt was written.
    StoredThenEdited,
}

/// A run whose `value` is `payload`, kept as `kept` says: its receipt lines, and the sidecar file
/// it needs (path under the receipts directory, bytes).
fn kept_run(id: &str, payload: &str, kept: Kept) -> (Vec<String>, Vec<(String, Vec<u8>)>) {
    let result = line(
        id,
        3,
        102,
        "result",
        true,
        &format!(",\"value\":\"{payload}\""),
    );
    let mut ls = Spec::new().lines(id);
    if matches!(kept, Kept::Inline) {
        ls[2] = result;
        return (ls, Vec::new());
    }
    // The result is stored, not in the receipt; a `sidecar` event at seq 5 names it.
    let stored = format!("{result}\n");
    ls.remove(2);
    // Every sidecar is finalised before `end` reports success (§5): the event is seq 4 and the
    // `end` is seq 5.
    let end = ls.pop().unwrap().replace("\"seq\":4", "\"seq\":5");
    ls.push(line(
        id,
        4,
        103,
        "sidecar",
        false,
        &format!(
            ",\"source\":3,\"path\":\"r/{id}.json\",\"bytes\":{},\"sha256\":\"{}\"",
            stored.len(),
            sha256_hex(stored.as_bytes())
        ),
    ));
    ls.push(end);
    let file = match kept {
        Kept::StoredThenMissing => Vec::new(),
        Kept::StoredThenEdited => vec![(
            format!("r/{id}.json"),
            stored
                .replacen("\"value\":\"", "\"value\":\"EDITED", 1)
                .into_bytes(),
        )],
        _ => vec![(format!("r/{id}.json"), stored.into_bytes())],
    };
    (ls, file)
}

fn sidecar_load(runs: &[(&str, &str, Kept)]) -> parley_vous_core::read::Load {
    let (mut fs, env) = world_with_home();
    for (id, payload, kept) in runs {
        let (ls, files) = kept_run(id, payload, *kept);
        put(&mut fs, &format!("{RECEIPTS}/{id}.jsonl"), &lines(&ls));
        for (path, bytes) in files {
            put(&mut fs, &format!("{RECEIPTS}/{path}"), &bytes);
        }
    }
    load_receipts(&fs, &env, &LoadOptions::default()).unwrap()
}

fn folds_of(load: &parley_vous_core::read::Load) -> usize {
    let records: Vec<LoadedRecord> = load
        .bundles
        .iter()
        .flat_map(|b| b.records.clone())
        .collect();
    let w = Window { records };
    fold_all(&w, |_| true, Some(View::Everything)).folds.len()
}

fn big(tag: &str) -> String {
    // Over the sidecar threshold of 65,536 bytes, and equal for equal tags.
    format!("{tag}{}", "x".repeat(70_123))
}

#[test]
fn two_runs_whose_equal_result_is_stored_in_a_sidecar_fold() {
    // Each sidecar file holds its own run, `t` and `seq`, so its `sha256` differs from the other's:
    // the result is the record's body without them, and that is equal.
    let (a, b) = (run_id(1), run_id(2));
    let value = big("same");
    let load = sidecar_load(&[(&a, &value, Kept::Stored), (&b, &value, Kept::Stored)]);
    for bundle in &load.bundles {
        assert_eq!(
            bundle.sidecars[0].state,
            parley_vous_core::read::SidecarState::Intact
        );
    }
    let digests: Vec<_> = load
        .bundles
        .iter()
        .map(|x| x.sidecars[0].declared_sha256.clone())
        .collect();
    assert_ne!(
        digests[0], digests[1],
        "the digests differ, as the issue says"
    );
    assert_eq!(folds_of(&load), 1);
}

#[test]
fn a_result_in_a_sidecar_and_its_twin_in_the_receipt_fold() {
    // Where a result is stored is not what the run did: a run whose twin of the same record sits
    // just under the threshold in the receipt is the same invocation with the same result.
    let (a, b) = (run_id(1), run_id(2));
    let value = big("same");
    let load = sidecar_load(&[(&a, &value, Kept::Stored), (&b, &value, Kept::Inline)]);
    assert_eq!(folds_of(&load), 1);
}

#[test]
fn a_stored_result_that_differs_in_a_nested_value_does_not_fold() {
    let (a, b) = (run_id(1), run_id(2));
    let load = sidecar_load(&[
        (&a, &big("one"), Kept::Stored),
        (&b, &big("two"), Kept::Stored),
    ]);
    assert_eq!(folds_of(&load), 0);
    // And inline against stored, differing.
    let load = sidecar_load(&[
        (&a, &big("one"), Kept::Stored),
        (&b, &big("two"), Kept::Inline),
    ]);
    assert_eq!(folds_of(&load), 0);
}

#[test]
fn a_sidecar_that_cannot_be_restored_never_reads_as_equal() {
    let (a, b) = (run_id(1), run_id(2));
    let value = big("same");
    for broken in [Kept::StoredThenMissing, Kept::StoredThenEdited] {
        let load = sidecar_load(&[(&a, &value, Kept::Stored), (&b, &value, broken)]);
        assert_eq!(folds_of(&load), 0, "records alone");
        // And by bundles: the run with a sidecar that cannot be used has a line missing.
        let broken_bundle = load.bundles.iter().find(|x| x.run == b).unwrap();
        assert!(!broken_bundle.foldable());
        let f = fold_bundles_of(&load.bundles, &load.bundles);
        assert!(f.folds.is_empty());
    }
    // Two broken ones are no more equal than one: the digests differ, since each covers its run.
    let load = sidecar_load(&[
        (&a, &value, Kept::StoredThenMissing),
        (&b, &value, Kept::StoredThenMissing),
    ]);
    assert_eq!(folds_of(&load), 0);
}

#[test]
fn only_the_sidecar_event_that_resolved_is_skipped_when_two_name_one_source() {
    // Two `sidecar` events name seq 3; one file is intact, the other is missing. The record at seq 3
    // is restored by the first only, so the second is compared by its own `bytes` and `sha256`: a
    // run holding it does not fold with a clean run, whatever else is equal.
    let (a, b) = (run_id(1), run_id(2));
    let value = big("same");
    let (mut fs, env) = world_with_home();
    for (id, ghost) in [(&a, true), (&b, false)] {
        let (mut ls, files) = kept_run(id, &value, Kept::Stored);
        if ghost {
            // A second event for the same source, whose file is not there: seq 5, before the `end`,
            // which moves to seq 6; its digest is well formed, so the file's absence is the only
            // thing wrong with it.
            let end = ls.pop().unwrap().replace("\"seq\":5", "\"seq\":6");
            ls.push(line(
                id,
                5,
                104,
                "sidecar",
                false,
                &format!(
                    ",\"source\":3,\"path\":\"r/ghost.json\",\"bytes\":9,\"sha256\":\"{}\"",
                    "ab".repeat(32)
                ),
            ));
            ls.push(end);
        }
        put(&mut fs, &format!("{RECEIPTS}/{id}.jsonl"), &lines(&ls));
        for (path, bytes) in files {
            put(&mut fs, &format!("{RECEIPTS}/{path}"), &bytes);
        }
    }
    let load = load_receipts(&fs, &env, &LoadOptions::default()).unwrap();
    let with_ghost = load.bundles.iter().find(|x| x.run == a).unwrap();
    let states: Vec<_> = with_ghost.sidecars.iter().map(|x| x.state).collect();
    assert!(states.contains(&parley_vous_core::read::SidecarState::Intact));
    assert!(states.contains(&parley_vous_core::read::SidecarState::Missing));
    // Only the file is wrong with the second event: no schema defect names it.
    let invalid_sidecar = with_ghost.defects.iter().any(|d| {
        d.code == parley_vous_core::read::DefectCode::RecordInvalid && d.problem.contains("sidecar")
    });
    assert!(!invalid_sidecar, "{:?}", with_ghost.defects);
    assert_eq!(folds_of(&load), 0, "the unresolved event is not skipped");
}

#[test]
fn fold_runs_compares_records_and_remaining_declarations_and_does_not_track_which_result_came_from_a_file()
 {
    // Run A restores its result from a verified sidecar; run B keeps the same result inline. Each
    // also has a sidecar event whose file is missing, declaring the same `bytes` and `sha256`.
    // `fold_runs` sees, for each, the result and then that declaration: the same, so they fold. It
    // does not know that A's result came from a file and B's did not, nor that the file of the
    // second event is missing. `fold_bundles` knows: both bundles have a sidecar that cannot be
    // used, so neither is foldable and nothing folds.
    let (a, b) = (run_id(1), run_id(2));
    let value = big("same");
    let (mut fs, env) = world_with_home();
    for (id, kept) in [(&a, Kept::Stored), (&b, Kept::Inline)] {
        let (mut ls, files) = kept_run(id, &value, kept);
        let end = ls
            .pop()
            .unwrap()
            .replace("\"seq\":4", "\"seq\":6")
            .replace("\"seq\":5", "\"seq\":6");
        ls.push(line(
            id,
            5,
            104,
            "sidecar",
            false,
            &format!(
                ",\"source\":9,\"path\":\"r/ghost.json\",\"bytes\":9,\"sha256\":\"{}\"",
                "ab".repeat(32)
            ),
        ));
        ls.push(end);
        put(&mut fs, &format!("{RECEIPTS}/{id}.jsonl"), &lines(&ls));
        for (path, bytes) in files {
            put(&mut fs, &format!("{RECEIPTS}/{path}"), &bytes);
        }
    }
    let load = load_receipts(&fs, &env, &LoadOptions::default()).unwrap();
    assert_eq!(
        folds_of(&load),
        1,
        "records and remaining declarations are equal"
    );
    assert!(load.bundles.iter().all(|x| !x.foldable()));
    let f = fold_bundles_of(&load.bundles, &load.bundles);
    assert!(
        f.folds.is_empty(),
        "by bundles, unusable sidecars keep the runs apart"
    );
}

#[test]
fn an_unresolved_sidecar_declaration_is_part_of_the_sequence_ordered_result_key() {
    // The results are compared in `seq` order, and a declaration no restored record accounts for is
    // one of them, at its place: a declaration before the result is not the same key as the same
    // declaration after it.
    let ghost = |id: &str, seq: u32| {
        line(
            id,
            seq,
            104,
            "sidecar",
            false,
            &format!(
                ",\"source\":9,\"path\":\"r/ghost.json\",\"bytes\":9,\"sha256\":\"{}\"",
                "ab".repeat(32)
            ),
        )
    };
    let after = |id: &str| {
        // head 1, step 2, result 3, declaration 4, end 5.
        let mut ls = Spec::new().lines(id);
        let end = ls.pop().unwrap().replace("\"seq\":4", "\"seq\":5");
        ls.push(ghost(id, 4));
        ls.push(end);
        ls
    };
    let before = |id: &str| {
        // head 1, declaration 2, step 3, result 4, end 5.
        let mut ls = Spec::new().lines(id);
        ls[3] = ls[3].replace("\"seq\":4", "\"seq\":5");
        ls[2] = ls[2].replace("\"seq\":3", "\"seq\":4");
        ls[1] = ls[1].replace("\"seq\":2", "\"seq\":3");
        ls.insert(1, ghost(id, 2));
        ls
    };
    let (a, b, c) = (run_id(1), run_id(2), run_id(3));
    // The same order folds; the other does not.
    assert_eq!(
        fold_count(&[(a.clone(), after(&a)), (b.clone(), after(&b))]),
        1
    );
    assert_eq!(
        fold_count(&[(a.clone(), after(&a)), (c.clone(), before(&c))]),
        0
    );
    assert_eq!(
        fold_count(&[(b.clone(), before(&b)), (c.clone(), before(&c))]),
        1
    );
}

#[test]
fn the_key_sorts_by_seq_whatever_order_the_records_are_handed_in() {
    // The loader emits records sorted by `seq`, so a test through it would pass even if the key
    // stopped sorting. Here `fold_runs` is called directly, with the two runs' records in the SAME
    // input order (the declaration first, then the result) and OPPOSITE `seq` order: run A's
    // declaration is seq 4, after its result at seq 3; run B's is seq 2, before its result at
    // seq 4. If the key followed the order it was given, both would read [declaration, result] and
    // fold; by `seq` they read [result, declaration] and [declaration, result], and do not.
    let ghost = |id: &str, seq: u32| {
        line(
            id,
            seq,
            104,
            "sidecar",
            false,
            &format!(
                ",\"source\":9,\"path\":\"r/ghost.json\",\"bytes\":9,\"sha256\":\"{}\"",
                "ab".repeat(32)
            ),
        )
    };
    let (run_a, run_b) = (run_id(1), run_id(2));
    // A: head 1, step 2, result 3, declaration 4, end 5.
    let mut la = Spec::new().lines(&run_a);
    let end = la.pop().unwrap().replace("\"seq\":4", "\"seq\":5");
    la.push(ghost(&run_a, 4));
    la.push(end);
    // B: head 1, declaration 2, step 3, result 4, end 5.
    let mut lb = Spec::new().lines(&run_b);
    lb[3] = lb[3].replace("\"seq\":4", "\"seq\":5");
    lb[2] = lb[2].replace("\"seq\":3", "\"seq\":4");
    lb[1] = lb[1].replace("\"seq\":2", "\"seq\":3");
    lb.insert(1, ghost(&run_b, 2));
    let win = window(&[(run_a.clone(), la), (run_b.clone(), lb)]);
    // The same input order for both runs: the declaration first, then every other record in the
    // order the loader gave (which is seq order, so the declaration moves ahead of its result in
    // A and stays ahead of it in B).
    let mut ranked: Vec<&LoadedRecord> = Vec::new();
    for run in [&run_a, &run_b] {
        let mut own: Vec<&LoadedRecord> = win.records.iter().filter(|r| &r.run == run).collect();
        own.sort_by_key(|r| r.event.as_deref() != Some("sidecar"));
        assert_eq!(own[0].event.as_deref(), Some("sidecar"), "{run}");
        ranked.extend(own);
    }
    let seq_of = |run: &str, event: &str| {
        ranked
            .iter()
            .find(|r| r.run == run && r.event.as_deref() == Some(event))
            .map(|r| r.seq)
            .unwrap()
    };
    assert!(
        seq_of(&run_a, "sidecar") > seq_of(&run_a, "result"),
        "A: result, then declaration"
    );
    assert!(
        seq_of(&run_b, "sidecar") < seq_of(&run_b, "result"),
        "B: declaration, then result"
    );
    let outcomes = outcomes_of(&ranked);
    let f = fold_runs(&ranked, Some(&outcomes), None, &BTreeSet::new());
    assert!(f.folds.is_empty(), "opposite seq order is two keys");
    // And the same seq order, handed in the same shuffled way, folds.
    let run_c = run_id(3);
    let mut lc = Spec::new().lines(&run_c);
    let end = lc.pop().unwrap().replace("\"seq\":4", "\"seq\":5");
    lc.push(ghost(&run_c, 4));
    lc.push(end);
    let mut la2 = Spec::new().lines(&run_a);
    let end = la2.pop().unwrap().replace("\"seq\":4", "\"seq\":5");
    la2.push(ghost(&run_a, 4));
    la2.push(end);
    let win2 = window(&[(run_a.clone(), la2), (run_c.clone(), lc)]);
    let mut ranked2: Vec<&LoadedRecord> = Vec::new();
    for run in [&run_a, &run_c] {
        let mut own: Vec<&LoadedRecord> = win2.records.iter().filter(|r| &r.run == run).collect();
        own.sort_by_key(|r| r.event.as_deref() != Some("sidecar"));
        ranked2.extend(own);
    }
    let outcomes2 = outcomes_of(&ranked2);
    let f2 = fold_runs(&ranked2, Some(&outcomes2), None, &BTreeSet::new());
    assert_eq!(
        f2.folds.len(),
        1,
        "the same seq order folds whatever the input order"
    );
}
