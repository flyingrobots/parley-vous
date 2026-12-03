//! Folding the runs of a window that are one invocation with one result (spec §2.3, §9;
//! flyingrobots/parley#79, #90, #100, #133, #146).
//!
//! A reader that names every run of a burst names the same run many times. [`fold_runs`] groups
//! the runs of a ranked window that are the same invocation with the same result and names each
//! group by its most recent run, which says how many other runs it stands for, how many of their
//! records the fold left out, and which runs they are. The reference is
//! `docs/topics/parley-read/core-fold.md`.
//!
//! Two runs fold only when their `inv` is equal and everything the fold compares is equal too: the
//! outcome, the `reason` of an undetermined one, the `end` statuses, the error, warning and
//! startup-failure codes in `seq` order, the head's `resolved`, every result record (a tool's own,
//! each `page`, each `sidecar`'s `bytes` and `sha256`, a read's own `lens` without its `session`
//! and `query`), and, under a view that states decisions, every `receipt.step` and `cache.hit`.
//! A run with no `inv`, a redacted run, a run the window cannot show to be unredacted, a run with a
//! line held back, and every run when no outcomes are stated never fold. The comparison is by the
//! exact value of every number, whatever its spelling or size, and by object members whatever
//! their order.
//!
//! The window decides: only the records handed in are compared, so a run partly inside it is
//! compared by that part (RD-112), and a record outside it is nothing to the fold.

use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::Value;

use super::bundle::LoadedRecord;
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
    const fn as_str(self) -> &'static str {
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

const PROTOCOL_PREFIX: &str = "parley-vous.";

/// The event tokens the protocol itself defines; any other is a tool's own.
const PROTOCOL_EVENTS: &[&str] = &[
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

/// The events whose codes are part of a run's result.
const CODED: &[&str] = &["error", "warning", "startup.failed"];

/// A record of the tool's own rather than of the protocol: its `_schema` names an id outside the
/// protocol, or, with none, its event is not a protocol token.
fn tool_owned(record: &LoadedRecord) -> bool {
    let id = record
        .value
        .get("_schema")
        .and_then(|s| s.get("id"))
        .and_then(Value::as_str);
    match id {
        Some(id) => !id.starts_with(PROTOCOL_PREFIX),
        None => record
            .event
            .as_deref()
            .is_none_or(|e| !PROTOCOL_EVENTS.contains(&e)),
    }
}

/// Whether a record carries a run's result: a record of the tool's own, a `page`, a `sidecar`
/// standing in for one, or the `lens` a read answered with. A record with no event token, or one
/// the protocol does not define, counts too, so nothing the reader cannot attribute is left out.
fn is_result(record: &LoadedRecord) -> bool {
    matches!(record.event.as_deref(), Some("page" | "sidecar" | "lens"))
        || tool_owned(record)
        || record.event.is_none()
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
    if record.event.as_deref() == Some("sidecar") {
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
    let lens = record.event.as_deref() == Some("lens") && !tool_owned(record);
    let kept: serde_json::Map<String, Value> = members
        .iter()
        .filter(|(k, _)| {
            !matches!(k.as_str(), "t" | "seq" | "run")
                && !(lens && matches!(k.as_str(), "query" | "session"))
        })
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    canonical(&Value::Object(kept), out);
}

fn non_empty<'a>(value: Option<&'a Value>) -> Option<&'a str> {
    value.and_then(Value::as_str).filter(|s| !s.is_empty())
}

/// The key two runs must share to fold, or `None` when the run never folds.
fn fold_key(own: &[&LoadedRecord], outcome: Option<Outcome>, view: Option<View>) -> Option<String> {
    let outcome = outcome?;
    let head = own
        .iter()
        .find(|r| r.event.as_deref() == Some("receipt.head"));
    let inputs = own.iter().find(|r| {
        r.event.as_deref() == Some("receipt.inputs") && non_empty(r.value.get("inv")).is_some()
    });
    let inv = non_empty(head.and_then(|h| h.value.get("inv")))
        .or_else(|| non_empty(inputs.and_then(|i| i.value.get("inv"))))?;
    let ends: Vec<&&LoadedRecord> = {
        let mut ends: Vec<&&LoadedRecord> = own
            .iter()
            .filter(|r| r.event.as_deref() == Some("end"))
            .collect();
        ends.sort_by_key(|r| r.seq);
        ends
    };
    let redacted = head.is_some_and(|h| h.value.get("redacted").is_some())
        || ends
            .iter()
            .any(|e| e.value.get("redacted") == Some(&Value::Bool(true)))
        || own.iter().any(|r| r.event.as_deref() == Some("redaction"));
    if redacted {
        return None;
    }
    // Not redacted only on evidence: the head says so by carrying no `redacted`, or an `end` says
    // `redacted: false`. A window holding neither cannot tell (§1.2a), so the run does not fold.
    if head.is_none()
        && !ends
            .iter()
            .any(|e| e.value.get("redacted") == Some(&Value::Bool(false)))
    {
        return None;
    }
    let reason = match outcome {
        Outcome::Undetermined if ends.is_empty() => "no_end_in_window",
        Outcome::Undetermined => "end_status_unusable",
        _ => "",
    };
    let mut in_seq: Vec<&&LoadedRecord> = own.iter().collect();
    in_seq.sort_by_key(|r| r.seq);

    let mut key = String::new();
    key.push_str(&Value::String(inv.to_owned()).to_string());
    key.push('|');
    key.push_str(outcome.as_str());
    key.push('|');
    key.push_str(reason);
    key.push_str("|statuses:");
    for e in &ends {
        canonical(e.value.get("status").unwrap_or(&Value::Null), &mut key);
        key.push(',');
    }
    key.push_str("|codes:");
    for r in &in_seq {
        if let Some(event) = r.event.as_deref().filter(|e| CODED.contains(e)) {
            key.push_str(event);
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
    for r in in_seq.iter().filter(|r| is_result(r)) {
        payload(r, &mut key);
        key.push(';');
    }
    key.push_str("|decisions:");
    if let Some(view) = view {
        for r in in_seq
            .iter()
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

/// Folds the runs of a ranked window that are one invocation with one result (a stub: nothing
/// folds).
pub fn fold_runs<'a>(
    ranked: &[&'a LoadedRecord],
    _outcomes: Option<&BTreeMap<String, Outcome>>,
    _view: Option<View>,
    _held_back: &BTreeSet<String>,
) -> Folding<'a> {
    Folding {
        records: ranked.to_vec(),
        folds: BTreeMap::new(),
        folded: 0,
    }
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
pub fn coverage(_run: &[LoadedRecord], _window: &BTreeSet<u64>) -> Coverage {
    Coverage {
        whole: true,
        head_in_window: true,
        end_in_window: true,
    }
}
