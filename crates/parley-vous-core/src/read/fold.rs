//! Folding the runs of a window that are one invocation with one result (spec §2.3, §9;
//! flyingrobots/parley#79, #90, #100, #133, #146).
//!
//! A reader that names every run of a burst names the same run many times. [`fold_runs`] groups
//! the runs of a ranked window that are the same invocation with the same result and names each
//! group by its most recent run, which says how many other runs it stands for, how many of their
//! records the fold left out, and which runs they are. The reference is
//! `docs/topics/parley-read/core-fold.md`.
//!
//! Two runs fold only when their established `(inv_derivation, inv)` pair is equal and everything
//! the fold compares is equal too: Table 3b `(reported.terminal, reported.code, reported.codes,
//! assessment.status, assessment.reason)` (never `source`, `unread`, or `support`), the `end`
//! statuses, the error, warning and startup-failure codes in `seq` order, the head's `resolved`,
//! every result record (a tool's own, each `page`, each `sidecar` by the record it restores (by its
//! `bytes` and `sha256` when that record is not in the window), a read's own `lens` without its
//! `session` and `query`), and, under a view that states decisions, every `receipt.step` and
//! `cache.hit`. A run with no established `(inv_derivation, inv)` pair (absent, missing
//! derivation, empty/non-string member, or conflicting carriers), a redacted run, a run the window
//! cannot show to be unredacted, a run whose bundle is not foldable, and every run when no
//! outcomes are stated never fold. The comparison is by the exact value of every number, whatever
//! its spelling or size, and by object members whatever their order.
//!
//! `triggered_by` is not part of `inv` and is not included in the fold key, so two runs of one
//! `(inv_derivation, inv)` and equal testimony that differ only in `triggered_by` fold together.
//!
//! The window decides: only the records handed in are compared, so a run partly inside it is
//! compared by that part (RD-112), and a record outside it is nothing to the fold.

use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::Value;

use super::bundle::{Bundle, LoadedRecord};
use super::lens::reported_and_assessment;
use crate::messages::{
    OutcomeAssessment, OutcomeAssessmentStatus, ReportedOutcome, ReportedOutcomeTerminal,
};
use crate::number::value_key;

/// What the ranking establishes about a run's outcome (spec §3.3, §3.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outcome {
    /// An `error`, a `startup.failed`, or an `end` with a status other than zero.
    Failed,
    /// Neither: a run whose `end` the window does not hold, or whose status is unusable.
    Undetermined,
    /// An `end` of zero and nothing against it.
    Succeeded,
}

impl Outcome {
    /// The outcome as `parley-vous.lens` names it: `failed`, `undetermined` or `succeeded`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Failed => "failed",
            Self::Undetermined => "undetermined",
            Self::Succeeded => "succeeded",
        }
    }
}

/// The five views of spec §9.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    /// Every record.
    Everything,
    /// What ran: heads, commands, cache hits, ends.
    WhatRan,
    /// Errors, warnings and the ends that did not succeed.
    WhatFailed,
    /// Steps and cache hits: why it did what it did.
    HowItDecided,
    /// What the run changed and the inputs it consumed.
    WhatChanged,
}

impl View {
    /// Whether the view's surface holds the decision record `event` (`receipt.step` or
    /// `cache.hit`): under such a view two runs must agree on it to fold.
    pub const fn holds_decision(self, event: &str) -> bool {
        let step = matches!(self, Self::Everything | Self::HowItDecided);
        let hit = matches!(self, Self::Everything | Self::HowItDecided | Self::WhatRan);
        match event.as_bytes() {
            b"receipt.step" => step,
            b"cache.hit" => hit,
            _ => false,
        }
    }
}

/// What a representative's run section says it stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunFold {
    /// How many other runs the representative stands for, itself excluded: at least 1.
    pub others: usize,
    /// How many records of those other runs, in the window, the fold left out.
    pub records: usize,
    /// The ids of those other runs, most recent first: the later latest dated record, ties to the
    /// greater run id, a run with no dated record last. As long as `others`.
    pub stands_for: Vec<String>,
}

/// What folding a window gives.
#[derive(Debug, Clone, PartialEq)]
pub struct Folding<'a> {
    /// The ranked records with every folded-away run's records removed, in the ranking's order.
    pub records: Vec<&'a LoadedRecord>,
    /// Each representative's fold, by its run id. A run that stands only for itself has none.
    pub folds: BTreeMap<String, RunFold>,
    /// How many records of the window the fold left out: the sum of every fold's `records`.
    pub folded: usize,
}

/// The event tokens the protocol itself defines; any other is a tool's own.
pub(super) const PROTOCOL_EVENTS: &[&str] = &[
    "run",
    "receipt.head",
    "command",
    "schema",
    "receipt.inputs",
    "receipt.step",
    "warning",
    "error",
    "cache.hit",
    "sidecar",
    "page",
    "redaction",
    "end",
    "startup.failed",
    "query",
    "lens",
];

/// The one comparison a record is in. The fold partitions a run's records once, by this, and
/// every comparison reads only its own partition, so a record is never in two and never in none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    /// The protocol's `receipt.head`: the `inv` and the `resolved`.
    Head,
    /// The protocol's `receipt.inputs`: the `inv` when the head is outside the window.
    Inputs,
    /// The protocol's `end`: the statuses and the proof of no redaction.
    End,
    /// The protocol's `error`, `warning` or `startup.failed`: the code sequence.
    Code,
    /// The protocol's `receipt.step` or `cache.hit`: a decision, compared under a view that holds it.
    Decision,
    /// A result, compared whole: a tool's own record, a `page`, a `sidecar` and a `lens`, a record
    /// that carries a protocol event's name under another pair (an `end` under
    /// `parley-vous.future-result`), one with no event token, and one whose token the protocol does
    /// not define.
    Result,
    /// The protocol's own record of an event no comparison reads (`run`, `command`, `schema`,
    /// `redaction`, `query`): a claim of redaction is read by token, apart from the comparisons.
    Outside,
}

fn role(record: &LoadedRecord) -> Role {
    let Some(event) = record.event.as_deref() else {
        return Role::Result;
    };
    if matches!(event, "page" | "sidecar" | "lens")
        || !PROTOCOL_EVENTS.contains(&event)
        || !record.is_protocol(event)
    {
        return Role::Result;
    }
    match event {
        "receipt.head" => Role::Head,
        "receipt.inputs" => Role::Inputs,
        "end" => Role::End,
        "error" | "warning" | "startup.failed" => Role::Code,
        "receipt.step" | "cache.hit" => Role::Decision,
        _ => Role::Outside,
    }
}

/// A value as text with every object's members in key order and every number as its exact key, so
/// two values that state the same thing are the same text.
fn canonical(value: &Value, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            let text = n.to_string();
            out.push_str(&value_key(&text).unwrap_or(text));
        }
        Value::String(s) => out.push_str(&Value::String(s.clone()).to_string()),
        Value::Array(items) => {
            out.push('[');
            for item in items {
                canonical(item, out);
                out.push(',');
            }
            out.push(']');
        }
        Value::Object(members) => {
            let mut keys: Vec<&String> = members.keys().collect();
            keys.sort();
            out.push('{');
            for key in keys {
                out.push_str(&Value::String(key.clone()).to_string());
                out.push(':');
                if let Some(v) = members.get(key) {
                    canonical(v, out);
                }
                out.push(',');
            }
            out.push('}');
        }
    }
}

/// A record as the fold compares it: its members in key order without the envelope's `t`, `seq`
/// and `run`; a read's own `lens` also without its `session` and `query` (its identity, not its
/// result); a `sidecar` by its stored bytes' length and digest alone.
fn payload(record: &LoadedRecord, out: &mut String) {
    let Value::Object(members) = &record.value else {
        canonical(&record.value, out);
        return;
    };
    // A protocol sidecar is its stored bytes' length and digest; a tool's own record that is named
    // `sidecar` is compared whole, like any other record of the tool's.
    if record.is_protocol("sidecar") {
        let mut stated = serde_json::Map::new();
        stated.insert("event".to_owned(), Value::String("sidecar".to_owned()));
        for key in ["bytes", "sha256"] {
            stated.insert(
                key.to_owned(),
                members.get(key).cloned().unwrap_or(Value::Null),
            );
        }
        canonical(&Value::Object(stated), out);
        return;
    }
    let lens = record.is_protocol("lens");
    let kept: serde_json::Map<String, Value> = members
        .iter()
        .filter(|(k, _)| {
            let envelope = matches!(k.as_str(), "t" | "seq" | "run");
            let identity = lens && matches!(k.as_str(), "query" | "session");
            !(envelope || identity)
        })
        .map(|(k, v)| {
            if k == "producer"
                && let Some(obj) = v.as_object()
            {
                let mut normalized = serde_json::Map::new();
                if let Some(tool) = obj.get("tool") {
                    normalized.insert(String::from("tool"), tool.clone());
                }
                if let Some(ver) = obj.get("v") {
                    normalized.insert(String::from("v"), ver.clone());
                }
                return (k.clone(), Value::Object(normalized));
            }
            (k.clone(), v.clone())
        })
        .collect();
    canonical(&Value::Object(kept), out);
}

fn non_empty(value: Option<&Value>) -> Option<&str> {
    value.and_then(Value::as_str).filter(|s| !s.is_empty())
}

/// Whether the record a protocol `sidecar` event names (its `source`) is among `records`, restored
/// from the file the event describes: the loader restores it only when the file's digest and length
/// are the declared ones.
fn restored_here(sidecar: &LoadedRecord, records: &[(Role, &&LoadedRecord)]) -> bool {
    let Some(source) = sidecar.value.get("source").and_then(Value::as_u64) else {
        return false;
    };
    records
        .iter()
        .any(|(_, r)| r.seq == source && r.restored_by.contains(&sidecar.seq))
}

/// What a run's invocation-pair carriers (`run`, `receipt.head`, `receipt.inputs`, `cache.hit`)
/// establish about `(inv_derivation, inv)` (contracts Table 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum InvPair<'a> {
    /// No carrier states either `inv` or `inv_derivation`.
    Absent,
    /// Every carrier that states either member states the same non-empty `(inv_derivation, inv)`.
    Established {
        inv_derivation: &'a str,
        inv: &'a str,
    },
    /// A carrier breaks the line-level rule: one member without the other, or empty/non-string.
    Invalid,
    /// Two carriers of the same run disagree on `inv` or `inv_derivation`.
    Conflict,
}

/// Checks every protocol invocation-pair carrier in `records` and returns what the run establishes.
pub(super) fn invocation_pair_state<'a>(
    records: impl IntoIterator<Item = &'a LoadedRecord>,
) -> InvPair<'a> {
    let mut established: Option<(&'a str, &'a str)> = None;
    for record in records {
        let is_carrier = record.is_protocol("run")
            || record.is_protocol("receipt.head")
            || record.is_protocol("receipt.inputs")
            || record.is_protocol("cache.hit");
        if !is_carrier {
            continue;
        }
        let has_inv = record.value.get("inv").is_some();
        let has_derivation = record.value.get("inv_derivation").is_some();
        if !has_inv && !has_derivation {
            continue;
        }
        if has_inv != has_derivation {
            return InvPair::Invalid;
        }
        let (Some(inv), Some(inv_derivation)) = (
            non_empty(record.value.get("inv")),
            non_empty(record.value.get("inv_derivation")),
        ) else {
            return InvPair::Invalid;
        };
        match established {
            None => established = Some((inv_derivation, inv)),
            Some(prev) if prev != (inv_derivation, inv) => return InvPair::Conflict,
            Some(_) => {}
        }
    }
    match established {
        Some((inv_derivation, inv)) => InvPair::Established {
            inv_derivation,
            inv,
        },
        None => InvPair::Absent,
    }
}

const fn reported_terminal_str(terminal: ReportedOutcomeTerminal) -> &'static str {
    match terminal {
        ReportedOutcomeTerminal::Conflicting => "conflicting",
        ReportedOutcomeTerminal::EndUnusable => "end_unusable",
        ReportedOutcomeTerminal::End => "end",
        ReportedOutcomeTerminal::StartupFailed => "startup_failed",
        ReportedOutcomeTerminal::NotInterpreted => "not_interpreted",
        ReportedOutcomeTerminal::NoneInWindow => "none_in_window",
    }
}

const fn assessment_status_str(status: OutcomeAssessmentStatus) -> &'static str {
    match status {
        OutcomeAssessmentStatus::Succeeded => "succeeded",
        OutcomeAssessmentStatus::Failed => "failed",
        OutcomeAssessmentStatus::NotEstablished => "not_established",
        OutcomeAssessmentStatus::NotAssessed => "not_assessed",
    }
}

fn push_outcome_key(reported: &ReportedOutcome, assessment: &OutcomeAssessment, key: &mut String) {
    key.push_str("|reported:");
    key.push_str(reported_terminal_str(reported.terminal));
    key.push_str("|code:");
    if let Some(code) = reported.code {
        key.push_str(&code.to_string());
    } else {
        key.push_str("none");
    }
    key.push_str("|rcodes:");
    if let Some(codes) = &reported.codes {
        key.push('[');
        for c in codes {
            key.push_str(&c.to_string());
            key.push(',');
        }
        key.push(']');
    } else {
        key.push_str("none");
    }
    key.push_str("|assessment:");
    key.push_str(assessment_status_str(assessment.status));
    key.push_str("|reason:");
    if let Some(reason) = &assessment.reason {
        key.push_str(&Value::String(reason.clone()).to_string());
    } else {
        key.push_str("none");
    }
}

/// The key two runs must share to fold, or `None` when the run never folds.
fn fold_key(own: &[&LoadedRecord], outcome: Option<Outcome>, view: Option<View>) -> Option<String> {
    let _ = outcome?;
    // Evidence that supplies something is the protocol's: the invocation pair must be established
    // across every protocol carrier (`run`, `receipt.head`, `receipt.inputs`, `cache.hit`), the
    // first protocol head gives `resolved`, and the protocol `end`s give the statuses and, with no
    // head, the proof of no redaction. A claim of redaction is read by event token, on every head
    // and every end of the window, whoever's.
    let mut in_seq: Vec<(Role, &&LoadedRecord)> = own.iter().map(|r| (role(r), r)).collect();
    in_seq.sort_by_key(|(_, r)| r.seq);
    let of = |wanted: Role| {
        in_seq
            .iter()
            .filter(move |(r, _)| *r == wanted)
            .map(|(_, r)| **r)
    };
    let head = of(Role::Head).next();
    let InvPair::Established {
        inv_derivation,
        inv,
    } = invocation_pair_state(own.iter().copied())
    else {
        return None;
    };
    let ends: Vec<&LoadedRecord> = of(Role::End).collect();
    let redacted = own.iter().any(|r| match r.event.as_deref() {
        Some("receipt.head") => r.value.get("redacted").is_some(),
        Some("end") => r.value.get("redacted") == Some(&Value::Bool(true)),
        Some("redaction") => true,
        _ => false,
    });
    if redacted {
        return None;
    }
    // Not redacted only on evidence: a protocol head says so by carrying no `redacted`, or a
    // protocol `end` says `redacted: false`. A window holding neither cannot tell (§1.2a), so the
    // run does not fold.
    if head.is_none()
        && !ends
            .iter()
            .any(|e| e.value.get("redacted") == Some(&Value::Bool(false)))
    {
        return None;
    }
    // Contracts Table 3b: fold compares (reported.terminal, reported.code, reported.codes,
    // assessment.status, assessment.reason), never source, unread, or support.
    let sorted: Vec<&LoadedRecord> = in_seq.iter().map(|(_, r)| **r).collect();
    let (reported, assessment) = reported_and_assessment(&sorted, true);
    let mut key = String::new();
    key.push_str(&Value::String(inv_derivation.to_owned()).to_string());
    key.push('|');
    key.push_str(&Value::String(inv.to_owned()).to_string());
    push_outcome_key(&reported, &assessment, &mut key);
    key.push_str("|statuses:");
    for e in &ends {
        canonical(e.value.get("status").unwrap_or(&Value::Null), &mut key);
        key.push(',');
    }
    key.push_str("|codes:");
    for r in of(Role::Code) {
        key.push_str(r.event.as_deref().unwrap_or_default());
        key.push('=');
        canonical(
            r.value
                .get("code")
                .filter(|c| c.is_string())
                .unwrap_or(&Value::Null),
            &mut key,
        );
        key.push(',');
    }
    // The head's `resolved` too, since a section states it: §2.2 keeps the working directory and
    // the like out of `inv`, so one `inv` can carry two interpretations, and a fold must not state
    // one run's for another.
    key.push_str("|resolved:");
    canonical(
        head.and_then(|h| h.value.get("resolved"))
            .unwrap_or(&Value::Null),
        &mut key,
    );
    key.push_str("|results:");
    for r in of(Role::Result) {
        // A protocol `sidecar` whose stored record is in the window has been restored, and the
        // record it restored is compared as the result it is, the body without the envelope: the
        // file's `bytes` and `sha256` cover that record's own run, `t` and `seq`, so they differ
        // between two runs whose results are equal, and where a record is kept is not what the
        // run did. Its event contributes nothing. One whose record is not here (the file is
        // missing or edited, or the window does not hold it) is compared by `bytes` and `sha256`.
        if r.is_protocol("sidecar") && restored_here(r, &in_seq) {
            continue;
        }
        payload(r, &mut key);
        key.push(';');
    }
    key.push_str("|decisions:");
    if let Some(view) = view {
        for r in of(Role::Decision)
            .filter(|r| r.event.as_deref().is_some_and(|e| view.holds_decision(e)))
        {
            payload(r, &mut key);
            key.push(';');
        }
    }
    Some(key)
}

/// The latest dated record's `t` of a run in the window; `None` when none is dated.
fn latest(own: &[&LoadedRecord]) -> Option<u64> {
    own.iter().filter_map(|r| r.t).max()
}

/// Folds the runs of a ranked window that are one invocation with one result. Pure: it reads,
/// writes and mutates nothing. `ranked` is the whole window in rank order and `outcomes` the
/// ranking's verdict per run over it; without `outcomes` nothing folds. `view` is the view the
/// answer is for: under one whose surface holds the decision records, runs must agree on those
/// too; without it only results are compared. `held_back` names runs that never fold, beside the
/// runs the loader marked (`LoadedRecord::run_held_back`).
pub fn fold_runs<'a>(
    ranked: &[&'a LoadedRecord],
    outcomes: Option<&BTreeMap<String, Outcome>>,
    view: Option<View>,
    held_back: &BTreeSet<String>,
) -> Folding<'a> {
    let none = || Folding {
        records: ranked.to_vec(),
        folds: BTreeMap::new(),
        folded: 0,
    };
    let Some(outcomes) = outcomes else {
        return none();
    };
    let mut by_run: BTreeMap<&str, Vec<&LoadedRecord>> = BTreeMap::new();
    for record in ranked {
        by_run.entry(record.run.as_str()).or_default().push(record);
    }
    let mut groups: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for (run, own) in &by_run {
        if held_back.contains(*run) || own.iter().any(|r| r.run_held_back) {
            continue;
        }
        if let Some(key) = fold_key(own, outcomes.get(*run).copied(), view) {
            groups.entry(key).or_default().push(run);
        }
    }
    let mut away: BTreeSet<&str> = BTreeSet::new();
    let mut folds = BTreeMap::new();
    let mut folded = 0;
    for mut group in groups.into_values() {
        if group.len() < 2 {
            continue;
        }
        // Most recent first: the later latest dated record, ties to the greater run id, a run
        // with no dated record last.
        group.sort_by(|a, b| {
            let at = |run: &&str| by_run.get(*run).and_then(|own| latest(own));
            at(b).cmp(&at(a)).then_with(|| b.cmp(a))
        });
        let mut ids = group.into_iter();
        let Some(best) = ids.next() else { continue };
        let rest: Vec<&str> = ids.collect();
        let mut records = 0;
        for run in &rest {
            away.insert(run);
            records += by_run.get(run).map_or(0, Vec::len);
        }
        folds.insert(
            best.to_owned(),
            RunFold {
                others: rest.len(),
                records,
                stands_for: rest.iter().map(|r| (*r).to_owned()).collect(),
            },
        );
        folded += records;
    }
    if away.is_empty() {
        return none();
    }
    Folding {
        records: ranked
            .iter()
            .filter(|r| !away.contains(r.run.as_str()))
            .copied()
            .collect(),
        folds,
        folded,
    }
}

/// Folds the runs of a ranked window, and only the runs whose bundles are foldable
/// ([`Bundle::foldable`]): a run with a line quarantined, torn, held back or unreadable, or a
/// sidecar that cannot be used, has a line missing from its sequence and nothing says it is the
/// same as another. A run in `ranked` that `bundles` does not hold is not known to be foldable,
/// so it never folds either.
pub fn fold_bundles<'a>(
    bundles: &[Bundle],
    ranked: &[&'a LoadedRecord],
    outcomes: Option<&BTreeMap<String, Outcome>>,
    view: Option<View>,
) -> Folding<'a> {
    let foldable: BTreeSet<&str> = bundles
        .iter()
        .filter(|b| b.foldable())
        .map(|b| b.run.as_str())
        .collect();
    let never: BTreeSet<String> = ranked
        .iter()
        .map(|r| r.run.as_str())
        .filter(|run| !foldable.contains(run))
        .map(ToOwned::to_owned)
        .collect();
    fold_runs(ranked, outcomes, view, &never)
}

/// How much of a run a window holds, decided by which of the run's records the window holds and
/// never by their order in time, so a clock that steps back cannot hide a run's edge
/// (flyingrobots/parley#165).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coverage {
    /// The window holds every record of the run.
    pub whole: bool,
    /// The window holds the run's `receipt.head`, or the run has none.
    pub head_in_window: bool,
    /// The window holds the run's `end`, or the run has none.
    pub end_in_window: bool,
}

/// What `window` holds of `run`, the run's records in full. A record is in the window when the
/// window holds its `seq`.
pub fn coverage(run: &[LoadedRecord], window: &BTreeSet<u64>) -> Coverage {
    let held = |event: &str| {
        run.iter()
            .filter(|r| r.is_protocol(event))
            .all(|r| window.contains(&r.seq))
    };
    Coverage {
        whole: run.iter().all(|r| window.contains(&r.seq)),
        head_in_window: held("receipt.head"),
        end_in_window: held("end"),
    }
}

#[cfg(test)]
mod tests {
    use super::{PROTOCOL_EVENTS, Role, role};
    use crate::read::bundle::LoadedRecord;
    use crate::read::file::PairStatus;
    use crate::read::identity::shipped_id;
    use crate::read::validate::{UnvalidatedWhy, Validation};
    use alloc::borrow::ToOwned;
    use alloc::string::String;
    use alloc::vec::Vec;
    use serde_json::{Value, json};

    fn record(event: &str, schema: Option<Value>) -> LoadedRecord {
        let mut value = json!({"event": event});
        if let (Some(id), Some(map)) = (schema, value.as_object_mut()) {
            map.insert("_schema".to_owned(), json!({"id": id, "version": "1.0.0"}));
        }
        LoadedRecord {
            run: "r".to_owned(),
            seq: 1,
            event: Some(event.to_owned()),
            t: Some(1),
            file: "f".to_owned(),
            line: 1,
            copies: 1,
            from_sidecar: false,
            restored_by: Vec::new(),
            projected: false,
            projected_by: Vec::new(),
            value,
            violations: Vec::new(),
            pair: PairStatus::Shipped,
            run_held_back: false,
            opener_only: false,
            validation: Validation::Unvalidated {
                schema: None,
                why: UnvalidatedWhy::NoSchemaRef,
            },
            copies_disagree: false,
        }
    }

    /// The bootstrap line (`event: "run"`, spec §3.1) is under `parley-vous.run.bootstrap`: the
    /// protocol's own record that no comparison reads, never a result.
    #[test]
    fn the_bootstrap_record_is_outside_every_comparison() {
        let boot = record("run", Some(json!("parley-vous.run.bootstrap")));
        assert_eq!(role(&boot), Role::Outside);
        assert!(boot.is_protocol("run"));
        // Under the id its event name would give, or a tool's, it is an ordinary record.
        for other in ["parley-vous.run", "t.run"] {
            assert_eq!(
                role(&record("run", Some(json!(other)))),
                Role::Result,
                "{other}"
            );
        }
    }

    /// Every record lands in exactly one comparison: the protocol's own record of a known event in
    /// the rule of that event, and every other record, whatever its event is called, as a result.
    #[test]
    fn every_record_is_in_exactly_one_comparison() {
        for event in PROTOCOL_EVENTS {
            let own = role(&record(event, Some(json!(shipped_id(event)))));
            let unnamed = role(&record(event, None));
            assert_eq!(
                unnamed,
                Role::Result,
                "{event}: a line that names no pair is not the protocol's (Table 3b-i)"
            );
            // The protocol's own record is a result only for the three events that are results.
            assert_eq!(
                own == Role::Result,
                matches!(*event, "page" | "sidecar" | "lens"),
                "{event}: {own:?}"
            );
            for other in ["parley-vous.future-result", "parley-vous.", "t.x", ""] {
                let r = role(&record(event, Some(json!(other))));
                assert_eq!(r, Role::Result, "{event} under {other:?}");
            }
            let number = role(&record(event, Some(json!(7))));
            assert_eq!(
                number,
                Role::Result,
                "{event}: an id that is not a string is not the protocol's (Table 3b-i)"
            );
        }
        for unknown in ["future.event", "x", ""] {
            assert_eq!(role(&record(unknown, None)), Role::Result, "{unknown}");
        }
        let kinds: Vec<String> = PROTOCOL_EVENTS
            .iter()
            .map(|e| alloc::format!("{:?}", role(&record(e, Some(json!(shipped_id(e)))))))
            .collect();
        for expected in [
            "Head", "Inputs", "End", "Code", "Decision", "Result", "Outside",
        ] {
            assert!(
                kinds.iter().any(|k| k == expected),
                "{expected} is the role of no event"
            );
        }
    }
}
