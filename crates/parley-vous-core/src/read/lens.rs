//! This module owns a read's digest (spec §9, informative; flyingrobots/parley#46, #50, #77, #83,
//! #90, #100): the `parley-vous.lens` record a read answers with, bounded by its budget, and what
//! that bound cost. It is pure: it reads, writes and records nothing.
//!
//! - **What it names.** The head of the ranking ([`rank_records`](super::rank_records)) after the
//!   fold ([`fold_runs`]), which reorders and never filters, so what the digest does not name is
//!   exactly what the fold left out and the tail the bound cut: two numbers `loss` states.
//! - **What it cannot see.** A source the load could not read (a receipt, a history segment, a
//!   receipt location, or the state base) has no readable `t`, so nothing shows its records fall
//!   outside the window, and the ranking never held them.
//!   When the load reports one ([`DigestSpec::unread`]), `loss.bound` is `count-only` even if the
//!   digest names every record it saw: `none` would claim the window was answered whole
//!   (flyingrobots/parley-vous#532).
//! - **The bound.** At most `budget.records` records, and, when `budget.bytes` is stated, a line of
//!   at most that many bytes, its newline included, measured on the text the writer writes
//!   ([`lens_line`]). Records are dropped from the end until it fits. The envelope and the lens's
//!   own fields are not negotiable, so a byte bound too small for a digest naming no records
//!   cannot be met: [`Digested::fits`] is false and the read declines, naming the smallest bound
//!   that would hold one ([`sufficient_bytes`]).
//! - **Each entry** carries the record's `event`, `t` and, on the protocol's `error` or `warning`,
//!   its well-formed `code`, read off the loaded record ([`lens_entry`]).
//! - **Each run** the entries name is stated once, in a section ([`run_section`]) read off the
//!   window's records for the run: the head's `tool`, `v`, `argv`, `resolved` and the run's
//!   established `(inv, inv_derivation)` pair across its carriers (contracts Table 5), the
//!   window's outcome and, for an undetermined one, why; `head: "not_in_window"` when the window
//!   does not hold the head; the run's fold. A section is bounded by [`RUN_SECTION_BYTES`] by
//!   dropping whole fields, never by cutting a string.
//!
//! The reference is `docs/topics/parley-read/core-digest.md`.

use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use super::accounting::LoadAccounting;
use super::answer::QueryId;
use super::bundle::LoadedRecord;
use super::fold::{InvPair, Outcome, RunFold, View, fold_runs, invocation_pair_state};
use super::query::AcceptedQuery;
use super::validate::Validation;
use crate::format;
use crate::messages::{
    Authority, DroppedField, Lens, LensAsker, LensBudget, LensEvidence, LensEvidenceIdentity,
    LensEvidenceStable, LensLoss, LensQueryRef, LensView, LensWindow, OutcomeAssessment,
    OutcomeAssessmentStatus, PolicyRef, RecordRef, ReportedOutcome, ReportedOutcomeTerminal,
    RunFolded, RunSection, SchemaRef,
};
use crate::write::{IntegerFault, MAX_DEPTH, Record, Refusal, Violation, render_value};

/// The most UTF-8 bytes one run section's serialised JSON takes, the ids of the runs it stands for
/// left out, unless the fields it never drops alone take more.
pub const RUN_SECTION_BYTES: usize = 512;

/// The fields a section drops to fit [`RUN_SECTION_BYTES`], in the order it drops them: `resolved`
/// first, the largest and the tool's own shape, then the protocol's.
const DROPPABLE: [DroppedField; 5] = [
    DroppedField::Resolved,
    DroppedField::Argv,
    DroppedField::Inv,
    DroppedField::V,
    DroppedField::Tool,
];

/// The envelope the writer will give the digest's line, which the byte bound is measured with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineEnvelope {
    /// The read's own run.
    pub run: String,
    /// The `seq` the line will take.
    pub seq: u64,
    /// The `t` the line will carry.
    pub t: u64,
}

/// What a digest is of: the question, the recorded query it answers, the session its lines carry
/// (§2.1, never invented) and the envelope of its line.
#[derive(Debug, Clone, Copy)]
pub struct DigestSpec<'q> {
    /// The accepted question, whose budget bounds the digest.
    pub query: &'q AcceptedQuery,
    /// The recorded query, by `(run, seq)`.
    pub answers: &'q QueryId,
    /// The session the read's lines carry.
    pub session: Option<&'q str>,
    /// The envelope of the digest's line.
    pub envelope: &'q LineEnvelope,
    /// Whether the load could not read a source (`Load::defects` is not empty): records the
    /// digest never saw may be in the window, so its loss is never `none`.
    pub unread: bool,
}

/// A ranking bounded to a budget, and what that cost.
#[derive(Debug, Clone, PartialEq)]
pub struct Digested<'a> {
    /// The `parley-vous.lens` record, its envelope the one it was measured with.
    pub lens: Lens,
    /// The records it names, in rank order.
    pub records: Vec<&'a LoadedRecord>,
    /// How many records of the window it does not name, the folded ones included. Zero is a
    /// count, not an absence.
    pub excluded: usize,
    /// How many of `excluded` the fold left out rather than the bound.
    pub folded: usize,
    /// The line in UTF-8 bytes, its newline included, as the writer writes it.
    pub bytes: usize,
    /// Whether the line is within `budget.bytes`: always true when none is stated, false only
    /// when even a digest naming no records is over it, which a read declines rather than writes.
    pub fits: bool,
}

/// The entry a digest names `record` by: its `(run, seq)`, and its `event` and `t` as the loader
/// read them, each absent when the record carries none usably, never filled in. The protocol's own
/// `error` or `warning` also carries its `code` when the code is spec §6's shape
/// (`parley-vous-code`); no other record does, whatever members it has.
pub fn lens_entry(record: &LoadedRecord) -> RecordRef {
    let diagnostic = record.is_protocol("error") || record.is_protocol("warning");
    let code = record
        .value
        .get("code")
        .and_then(Value::as_str)
        .filter(|code| diagnostic && format::code(code));
    RecordRef {
        run: record.run.clone(),
        seq: to_i64(record.seq),
        event: record.event.clone().filter(|e| !e.is_empty()),
        t: record.t.and_then(|t| i64::try_from(t).ok()),
        code: code.map(ToOwned::to_owned),
        extra: Map::new(),
    }
}

/// A `seq` or a count as the integer a lens carries. Every `seq` and count is at most 2^53-1, so
/// none is clamped.
fn to_i64(n: impl TryInto<i64>) -> i64 {
    n.try_into().unwrap_or(i64::MAX)
}

fn non_empty(value: Option<&Value>) -> Option<&str> {
    value.and_then(Value::as_str).filter(|s| !s.is_empty())
}

/// What a lens says about `run`, read off `own`, the window's records of that run, with the
/// window's `outcome` for it and its fold when it stands for others.
///
/// Evidence is the protocol's only (`LoadedRecord::is_protocol`): the head is the first protocol
/// `receipt.head` by `seq`, the `(inv, inv_derivation)` pair is taken from the run's protocol
/// carriers under contracts Table 5 (and omitted when absent, malformed, or conflicting), and an
/// undetermined run's `reason` is `end_status_unusable` when the window holds a protocol `end` for
/// it and `no_end_in_window` otherwise. The section is bounded by [`RUN_SECTION_BYTES`],
/// `folded.stands_for` left out of the measure: fields are dropped whole, in the order `resolved`,
/// `argv`, `inv`, `v`, `tool`, and named in `dropped`, which is about size and nothing else.
///
/// # Errors
///
/// The writer's refusal when the bounded section could not be written inside the lens line: a
/// value nested beyond what the writer writes three levels down ([`Refusal::TooDeep`]), or a
/// number the loader keeps exactly but the writer cannot write ([`Refusal::Unrepresentable`]).
/// Such a value is not dropped for size, since size is not why it cannot be carried.
pub fn run_section(
    run: &str,
    own: &[&LoadedRecord],
    outcome: Option<Outcome>,
    fold: Option<&RunFold>,
) -> Result<RunSection, Refusal> {
    let section = bound_section(section_of(run, own, outcome, fold));
    writable(&section)?;
    Ok(section)
}

/// The state of a single outcome-bearing record under contracts Table 3b-i.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RecordState {
    /// Schema known, valid under it, held copies agree.
    Usable,
    /// Schema known, held copies agree, fails schema (or invalid `end.status`, e.g. `3`).
    Unusable,
    /// No schema for version, constraint undecided (§4.5 partial), or held copies disagree.
    NotInterpreted,
}

/// The protocol schema id of `record` when it is one that bears on the outcome (Table 3b-i):
/// `parley-vous.end`, `parley-vous.startup.failed`, or `parley-vous.error`.
/// A `parley-vous.warning` changes no row; a tool-owned record or a record without `_schema.id`
/// counts for nothing.
///
/// Records carrying one of these ids stay in outcome accounting even when `_schema.version` or
/// `event` is missing or malformed so Table 3b-i never mistakes a malformed or unvalidated
/// protocol record for an absent one; [`record_state`] decides whether its contents may be used.
fn outcome_protocol_id(record: &LoadedRecord) -> Option<&str> {
    record
        .value
        .get("_schema")
        .and_then(|s| s.get("id"))
        .and_then(Value::as_str)
        .filter(|id| {
            matches!(
                *id,
                "parley-vous.end" | "parley-vous.startup.failed" | "parley-vous.error"
            )
        })
}

/// The `event` token required for an outcome-bearing protocol schema id.
fn expected_outcome_event(id: &str) -> Option<&'static str> {
    match id {
        "parley-vous.end" => Some("end"),
        "parley-vous.startup.failed" => Some("startup.failed"),
        "parley-vous.error" => Some("error"),
        _ => None,
    }
}

/// The `end.status` when it is an integer `0..=255` other than `3` (spec §3.4).
fn end_status_code(record: &LoadedRecord) -> Option<i64> {
    record
        .value
        .get("status")
        .and_then(Value::as_i64)
        .filter(|c| (0..=255).contains(c) && *c != 3)
}

/// Classifies a record carrying an outcome protocol id per contracts Table 3b-i.
///
/// Order: disagreeing copies make the occurrence `NotInterpreted` first, whatever each copy is;
/// partial and unvalidated records are `NotInterpreted` (never `Usable`); invalid records are
/// `Unusable`; only a `Validation::Validated` record whose `(_schema.id, _schema.version)` is a
/// shipped pair matching its validation schema and whose `event` matches that protocol id can be
/// `Usable` (with `end.status` checked against spec §3.4).
fn record_state(record: &LoadedRecord) -> RecordState {
    if record.copies_disagree {
        return RecordState::NotInterpreted;
    }
    match &record.validation {
        Validation::Partial { .. } | Validation::Unvalidated { .. } => RecordState::NotInterpreted,
        Validation::Invalid { .. } => RecordState::Unusable,
        Validation::Validated { schema } => {
            let Some(record_id) = outcome_protocol_id(record) else {
                return RecordState::NotInterpreted;
            };
            let record_version = record
                .value
                .get("_schema")
                .and_then(|s| s.get("version"))
                .and_then(Value::as_str)
                .filter(|v| !v.is_empty());
            let record_event = record.value.get("event").and_then(Value::as_str);
            if schema.id != record_id
                || record_version != Some(schema.version.as_str())
                || record_event != expected_outcome_event(record_id)
                || super::bounds::shipped(&schema.id, &schema.version).is_none()
            {
                return RecordState::NotInterpreted;
            }
            if record_id == "parley-vous.end" && end_status_code(record).is_none() {
                RecordState::Unusable
            } else {
                RecordState::Usable
            }
        }
    }
}

/// Applies a disclosure policy to `assessment.support` (contracts §`support`, after Table 3b-iii).
///
/// Any witness in `support` that `may_disclose` rejects is omitted. When at least one witness is
/// withheld:
/// - a `succeeded` or `failed` assessment becomes `not_established` with reason `support_withheld`
///   (disclosing only that a forbidden witness exists);
/// - an assessment that is already `not_established` keeps its own reason and drops only the
///   withheld witness(es) from `support`;
/// - `not_assessed` is unchanged.
pub fn apply_support_disclosure(
    mut assessment: OutcomeAssessment,
    mut may_disclose: impl FnMut(&RecordRef) -> bool,
) -> OutcomeAssessment {
    let Some(support) = assessment.support.take() else {
        return assessment;
    };
    let mut kept = Vec::new();
    let mut withheld_any = false;
    for witness in support {
        if may_disclose(&witness) {
            kept.push(witness);
        } else {
            withheld_any = true;
        }
    }
    assessment.support = (!kept.is_empty()).then_some(kept);
    if withheld_any
        && matches!(
            assessment.status,
            OutcomeAssessmentStatus::Succeeded | OutcomeAssessmentStatus::Failed
        )
    {
        assessment.status = OutcomeAssessmentStatus::NotEstablished;
        assessment.reason = Some(String::from("support_withheld"));
    }
    assessment
}

/// Table 3b-ii: builds `reported` from the run's recognized and unread terminal records.
fn build_reported(
    recognized_terminals: &[(&LoadedRecord, RecordState)],
    unread: Option<Vec<RecordRef>>,
) -> ReportedOutcome {
    match recognized_terminals {
        [] if unread.is_some() => ReportedOutcome {
            terminal: ReportedOutcomeTerminal::NotInterpreted,
            code: None,
            codes: None,
            source: None,
            unread,
            extra: Map::new(),
        },
        [] => ReportedOutcome {
            terminal: ReportedOutcomeTerminal::NoneInWindow,
            code: None,
            codes: None,
            source: None,
            unread: None,
            extra: Map::new(),
        },
        [(record, state)] => match *state {
            RecordState::Unusable => ReportedOutcome {
                terminal: ReportedOutcomeTerminal::EndUnusable,
                code: None,
                codes: None,
                source: Some(lens_entry(record)),
                unread,
                extra: Map::new(),
            },
            RecordState::Usable if outcome_protocol_id(record) == Some("parley-vous.end") => {
                ReportedOutcome {
                    terminal: ReportedOutcomeTerminal::End,
                    code: end_status_code(record),
                    codes: None,
                    source: Some(lens_entry(record)),
                    unread,
                    extra: Map::new(),
                }
            }
            _ => ReportedOutcome {
                terminal: ReportedOutcomeTerminal::StartupFailed,
                code: None,
                codes: None,
                source: Some(lens_entry(record)),
                unread,
                extra: Map::new(),
            },
        },
        many => {
            let mut codes_set: BTreeSet<i64> = BTreeSet::new();
            for (record, state) in many {
                if *state == RecordState::Usable
                    && outcome_protocol_id(record) == Some("parley-vous.end")
                    && let Some(c) = end_status_code(record)
                {
                    codes_set.insert(c);
                }
            }
            ReportedOutcome {
                terminal: ReportedOutcomeTerminal::Conflicting,
                code: None,
                codes: Some(codes_set.into_iter().collect()),
                source: None,
                unread,
                extra: Map::new(),
            }
        }
    }
}

/// Table 3b-iii: builds `assessment` from `reported`, recognized terminals, and errors.
fn build_assessment(
    reported: &ReportedOutcome,
    recognized_terminals: &[(&LoadedRecord, RecordState)],
    usable_errors: &[&LoadedRecord],
    unread_errors: &[&LoadedRecord],
) -> OutcomeAssessment {
    let first_error = usable_errors.first().copied();
    let has_error = first_error.is_some();
    let has_unread_error = !unread_errors.is_empty();
    let one_error = || first_error.map(|r| alloc::vec![lens_entry(r)]);
    let all_unread_errors = || {
        (!unread_errors.is_empty()).then(|| unread_errors.iter().map(|r| lens_entry(r)).collect())
    };
    let conflict_terminals = || {
        (!recognized_terminals.is_empty()).then(|| {
            recognized_terminals
                .iter()
                .map(|(r, _)| lens_entry(r))
                .collect()
        })
    };
    let not_established = |reason: &str, support: Option<Vec<RecordRef>>| OutcomeAssessment {
        status: OutcomeAssessmentStatus::NotEstablished,
        reason: Some(String::from(reason)),
        support,
        extra: Map::new(),
    };

    match reported.terminal {
        // Row 1
        ReportedOutcomeTerminal::Conflicting => {
            not_established("records_conflict", conflict_terminals())
        }
        // Row 2
        ReportedOutcomeTerminal::EndUnusable => not_established("terminal_unusable", None),
        // Row 3: any terminal with `unread` present
        _ if reported.unread.is_some() => not_established("records_not_interpreted", None),
        // Rows 4, 5, 6: end of 0
        ReportedOutcomeTerminal::End if reported.code == Some(0) && has_error => {
            not_established("records_conflict", one_error())
        }
        ReportedOutcomeTerminal::End if reported.code == Some(0) && has_unread_error => {
            not_established("records_not_interpreted", all_unread_errors())
        }
        ReportedOutcomeTerminal::End if reported.code == Some(0) => OutcomeAssessment {
            status: OutcomeAssessmentStatus::Succeeded,
            reason: None,
            support: None,
            extra: Map::new(),
        },
        // Row 7: end of 2 or 4
        ReportedOutcomeTerminal::End if matches!(reported.code, Some(2 | 4)) => OutcomeAssessment {
            status: OutcomeAssessmentStatus::Failed,
            reason: None,
            support: None,
            extra: Map::new(),
        },
        // Rows 8, 8a, 9: end with a tool-owned status (1, or 5..=255)
        ReportedOutcomeTerminal::End if has_error => {
            not_established("records_conflict", one_error())
        }
        ReportedOutcomeTerminal::End if has_unread_error => {
            not_established("records_not_interpreted", all_unread_errors())
        }
        ReportedOutcomeTerminal::End => not_established("tool_defined_status", None),
        // Row 10: startup.failed
        ReportedOutcomeTerminal::StartupFailed => OutcomeAssessment {
            status: OutcomeAssessmentStatus::Failed,
            reason: None,
            support: None,
            extra: Map::new(),
        },
        // Rows 11, 12, 13: none_in_window
        ReportedOutcomeTerminal::NoneInWindow if has_error => OutcomeAssessment {
            status: OutcomeAssessmentStatus::Failed,
            reason: None,
            support: one_error(),
            extra: Map::new(),
        },
        ReportedOutcomeTerminal::NoneInWindow if has_unread_error => {
            not_established("records_not_interpreted", all_unread_errors())
        }
        ReportedOutcomeTerminal::NoneInWindow => not_established("no_terminal_in_window", None),
        // Already covered by the `unread.is_some()` guard (row 3)
        ReportedOutcomeTerminal::NotInterpreted => not_established("records_not_interpreted", None),
    }
}

/// Computes `reported` (Table 3b-ii) and `assessment` (Table 3b-iii) from `in_seq`, the window's
/// records for one run sorted ascending by `seq`.
///
/// When `assess` is false (no outcome rule applied), `reported` is still transcribed and
/// `assessment` is `not_assessed` with no `reason` and no `support`.
pub(super) fn reported_and_assessment(
    in_seq: &[&LoadedRecord],
    assess: bool,
) -> (ReportedOutcome, OutcomeAssessment) {
    let mut recognized_terminals: Vec<(&LoadedRecord, RecordState)> = Vec::new();
    let mut unread_terminals: Vec<&LoadedRecord> = Vec::new();
    let mut usable_errors: Vec<&LoadedRecord> = Vec::new();
    let mut unread_errors: Vec<&LoadedRecord> = Vec::new();

    for &record in in_seq {
        let Some(id) = outcome_protocol_id(record) else {
            continue;
        };
        let state = record_state(record);
        match id {
            "parley-vous.end" | "parley-vous.startup.failed" => {
                if state == RecordState::NotInterpreted {
                    unread_terminals.push(record);
                } else {
                    recognized_terminals.push((record, state));
                }
            }
            "parley-vous.error" => {
                if state == RecordState::Usable {
                    usable_errors.push(record);
                } else {
                    // Recognized unusable or not interpreted: both are "an unread error".
                    unread_errors.push(record);
                }
            }
            _ => {}
        }
    }

    let unread = (!unread_terminals.is_empty())
        .then(|| unread_terminals.iter().map(|r| lens_entry(r)).collect());
    let reported = build_reported(&recognized_terminals, unread);
    let assessment = if assess {
        build_assessment(
            &reported,
            &recognized_terminals,
            &usable_errors,
            &unread_errors,
        )
    } else {
        OutcomeAssessment {
            status: OutcomeAssessmentStatus::NotAssessed,
            reason: None,
            support: None,
            extra: Map::new(),
        }
    };
    (reported, assessment)
}

/// What a lens says about `run`, unbounded: [`run_section`]'s fields read off `own`.
fn section_of(
    run: &str,
    own: &[&LoadedRecord],
    outcome: Option<Outcome>,
    fold: Option<&RunFold>,
) -> RunSection {
    let mut in_seq = own.to_vec();
    in_seq.sort_by_key(|r| r.seq);
    let head = in_seq.iter().find(|r| r.is_protocol("receipt.head"));
    let field = |name: &str| head.and_then(|h| h.value.get(name));
    let argv = field("argv").and_then(Value::as_array).and_then(|items| {
        items
            .iter()
            .map(|a| a.as_str().map(ToOwned::to_owned))
            .collect::<Option<Vec<String>>>()
    });
    let (inv, inv_derivation) = match invocation_pair_state(in_seq.iter().copied()) {
        InvPair::Established {
            inv_derivation,
            inv,
        } => (Some(inv.to_owned()), Some(inv_derivation.to_owned())),
        InvPair::Absent | InvPair::Invalid | InvPair::Conflict => (None, None),
    };
    let (reported, assessment) = reported_and_assessment(&in_seq, outcome.is_some());
    RunSection {
        run: run.to_owned(),
        tool: non_empty(field("tool")).map(ToOwned::to_owned),
        v: non_empty(field("v")).map(ToOwned::to_owned),
        argv,
        resolved: field("resolved").and_then(Value::as_object).cloned(),
        inv,
        inv_derivation,
        reported,
        assessment,
        head: head.is_none().then(|| String::from("not_in_window")),
        folded: fold.map(|f| RunFolded {
            others: to_i64(f.others),
            records: to_i64(f.records),
            stands_for: Some(f.stands_for.clone()),
            extra: Map::new(),
        }),
        dropped: None,
        extra: Map::new(),
    }
}

/// Drops whole fields, in [`DROPPABLE`]'s order, until the section's text is at most
/// [`RUN_SECTION_BYTES`]. Whether the writer can write what is left is [`writable`]'s question.
fn bound_section(mut section: RunSection) -> RunSection {
    let mut dropped = Vec::new();
    for field in DROPPABLE {
        if section_bytes(&section) <= RUN_SECTION_BYTES {
            break;
        }
        let present = match field {
            DroppedField::Resolved => section.resolved.take().is_some(),
            DroppedField::Argv => section.argv.take().is_some(),
            DroppedField::Inv => {
                let had_inv = section.inv.take().is_some();
                let had_derivation = section.inv_derivation.take().is_some();
                had_inv || had_derivation
            }
            DroppedField::V => section.v.take().is_some(),
            DroppedField::Tool => section.tool.take().is_some(),
        };
        if present {
            dropped.push(field);
            section.dropped = Some(dropped.clone());
        }
    }
    section
}

/// The size of a section's text without the ids its fold names: the writer's text where the
/// writer can write it, and otherwise the JSON the value holds, every number as its token. Whether
/// the section can be written is [`writable`]'s question, not this one's.
fn section_bytes(section: &RunSection) -> usize {
    let mut measured = section.clone();
    if let Some(folded) = &mut measured.folded {
        folded.stands_for = None;
    }
    let Ok(value) = serde_json::to_value(&measured) else {
        return usize::MAX;
    };
    match render_value(&value) {
        Ok(text) => text.len(),
        Err(_) => serde_json::to_string(&value).map_or(usize::MAX, |text| text.len()),
    }
}

/// Whether the writer can write `section` inside the lens line, three levels down (the line,
/// `runs`, the section).
fn writable(section: &RunSection) -> Result<(), Refusal> {
    if !crate::write::within(section, MAX_DEPTH.saturating_sub(2)) {
        return Err(Refusal::TooDeep);
    }
    let value = serde_json::to_value(section)
        .map_err(|_| Refusal::Unreadable(String::from("the section does not serialise")))?;
    render_value(&value).map(|_| ())
}

/// The line the writer writes for `lens`, byte for byte, its newline included: the record the
/// lens is, at the lens's own `t`, `seq` and `run`. A read declares no secret, so the writer's
/// scrub changes nothing and this is the line it writes.
///
/// # Errors
///
/// [`Refusal::Invalid`] when the lens's `t` or `seq` is negative; every refusal of
/// [`Record::from_message`] and of the writer's rendering (a number it cannot write exactly, a
/// nesting beyond what it writes).
pub fn lens_line(lens: &Lens) -> Result<String, Refusal> {
    render_lens(lens, crate::write::render_record_with_producer)
}

/// The text of a lens's line, rendered by `render` at the lens's own envelope.
fn render_lens(
    lens: &Lens,
    render: fn(&Record, u64, u64, &str, &crate::messages::Producer) -> Result<String, Refusal>,
) -> Result<String, Refusal> {
    let unsigned = |n: i64, at: &str| {
        u64::try_from(n).map_err(|_| {
            Refusal::Invalid(Violation::Integer {
                at: String::from(at),
                fault: IntegerFault::OutOfRange,
            })
        })
    };
    let t = unsigned(lens.t, "/t")?;
    let seq = unsigned(lens.seq, "/seq")?;
    let record = Record::from_message(lens)?;
    let mut text = render(&record, t, seq, &lens.run, &lens.producer)?;
    text.push('\n');
    Ok(text)
}

/// The view as the lens names it.
fn lens_view(view: View) -> LensView {
    match view {
        View::WhatRan => LensView::WhatRan,
        View::WhatFailed => LensView::WhatFailed,
        View::WhatChanged => LensView::WhatChanged,
        View::HowItDecided => LensView::HowItDecided,
        View::Everything => LensView::Everything,
    }
}

/// The lens naming `kept`, the head of a window `total` records long of which the fold left
/// `folded` out, with `runs`, one section per run `kept` names, and `budget` the budget applied.
/// The one place the lens's fields are written, so the smallest digest [`sufficient_bytes`]
/// measures is the digest [`digest_for`] writes.
#[allow(
    clippy::too_many_arguments,
    reason = "build_lens wires spec, accounting, producer, budget, entries, sections, counts, and optional evidence into one Lens"
)]
fn build_lens(
    spec: &DigestSpec<'_>,
    accounting: &LoadAccounting,
    producer: crate::messages::Producer,
    budget: LensBudget,
    kept: Vec<RecordRef>,
    runs: Vec<RunSection>,
    counts: (usize, usize),
    evidence: Option<&LensEvidence>,
    authority: Option<&Authority>,
) -> Lens {
    let (total, folded) = counts;
    let excluded = total.saturating_sub(kept.len());
    let ledger = accounting.finish(excluded, folded);
    let query = spec.query;
    let asker = query.asker();
    let window = query.window();
    Lens {
        event: String::from("lens"),
        t: to_i64(spec.envelope.t),
        seq: to_i64(spec.envelope.seq),
        run: spec.envelope.run.clone(),
        producer,
        session: spec.session.map(ToOwned::to_owned),
        query: LensQueryRef {
            run: spec.answers.run.clone(),
            seq: to_i64(spec.answers.seq),
            extra: Map::new(),
        },
        asker: LensAsker {
            tool: asker.tool.clone(),
            cwd: asker.cwd.clone(),
            task: asker.task.clone(),
            on_behalf_of: asker.on_behalf_of.clone(),
            extra: asker.extra.clone(),
        },
        authority: authority.cloned().unwrap_or_else(|| Authority {
            policy: PolicyRef {
                id: String::from("local-user"),
                version: String::from("1.0.0"),
                extra: Map::new(),
            },
            disclosure: String::from("authorized_scope"),
            narrowing: String::from("none"),
            extra: Map::new(),
        }),
        evidence: evidence.cloned().unwrap_or_else(|| LensEvidence {
            identity: LensEvidenceIdentity::Unidentified,
            id: None,
            stable: LensEvidenceStable::Unknown,
            sources: Vec::new(),
            extra: Map::new(),
        }),
        coverage: ledger.coverage,
        validation: ledger.validation,
        view: lens_view(query.view()),
        budget,
        window: LensWindow {
            axis: window.axis.clone(),
            from: window.from,
            to: window.to,
            extra: window.extra.clone(),
        },
        fold: query.fold(),
        // Computed by contracts Tables 3a-i to 3a-iii via `accounting.finish`.
        loss: LensLoss {
            bound: ledger.bound,
            by: ledger.by,
            excluded: to_i64(excluded),
            folded: Some(to_i64(folded)),
            extra: Map::new(),
        },
        runs: Some(runs),
        records: kept,
        schema: SchemaRef {
            id: String::from(Lens::SCHEMA_ID),
            version: String::from(Lens::SCHEMA_VERSION),
        },
        extra: Map::new(),
    }
}

/// The budget a query applied, as the lens carries it, with `bytes` in place of the stated one.
fn lens_budget(query: &AcceptedQuery, bytes: Option<i64>) -> LensBudget {
    let budget = query.budget();
    LensBudget {
        records: budget.records,
        bytes,
        ms: budget.ms,
        extra: budget.extra.clone(),
    }
}

/// The line's size in bytes, its newline included, held to the writer's final check.
fn line_bytes(lens: &Lens) -> Result<usize, Refusal> {
    lens_line(lens).map(|line| line.len())
}

/// The size of a candidate line in the byte search, its newline included. The search's candidates
/// differ from one another and from the line [`digest_for`] returns, which [`line_bytes`] checks,
/// only in how many entries and sections they hold, so the size is the same and the check once.
///
/// A candidate holding a section the writer cannot write is measured by its JSON text, every number
/// as its token: the bound then decides whether the prefix reaches that section, and a prefix that
/// does is refused for it.
fn candidate_bytes(lens: &Lens) -> Result<usize, Refusal> {
    match render_lens(lens, crate::write::render_record_unchecked_with_producer) {
        Ok(line) => Ok(line.len()),
        Err(Refusal::Unrepresentable { .. } | Refusal::TooDeep) => serde_json::to_string(lens)
            .map(|text| text.len() + 1)
            .map_err(|_| Refusal::Unreadable(String::from("the lens does not serialise"))),
        Err(other) => Err(other),
    }
}

/// The smallest `budget.bytes` under which this query's digest, over a window `total` records
/// long of which the fold leaves `folded` out, can be written at all: the line of a digest naming
/// no records, with that very number as its stated `bytes`. Pure.
///
/// The digest carries the budget it was bounded by, so its size depends on the digits of the
/// bound. The search starts from 1 and takes the size the line would have under the current
/// candidate until a candidate holds its own line; each step is a size a smaller candidate already
/// needed, so the first fixed point is the least, and it stops within a few steps. It is exact for
/// the same question over the same window, measured with the same envelope: [`digest_for`] under
/// it names no records and fits, and one byte less does not.
///
/// # Errors
///
/// Those of [`lens_line`].
pub fn sufficient_bytes(
    spec: &DigestSpec<'_>,
    total: usize,
    folded: usize,
) -> Result<u64, Refusal> {
    sufficient_bytes_with_producer(
        spec,
        None,
        &crate::write::placeholder_producer(),
        total,
        folded,
    )
}

pub(crate) fn sufficient_bytes_with_producer(
    spec: &DigestSpec<'_>,
    accounting: Option<&LoadAccounting>,
    producer: &crate::messages::Producer,
    total: usize,
    folded: usize,
) -> Result<u64, Refusal> {
    sufficient_bytes_with_evidence(spec, accounting, producer, total, folded, None, None)
}

pub(crate) fn sufficient_bytes_with_evidence(
    spec: &DigestSpec<'_>,
    accounting: Option<&LoadAccounting>,
    producer: &crate::messages::Producer,
    total: usize,
    folded: usize,
    evidence: Option<&LensEvidence>,
    authority: Option<&Authority>,
) -> Result<u64, Refusal> {
    let owned_fallback = LoadAccounting::from_unread(spec.unread);
    let accounting = accounting.unwrap_or(&owned_fallback);
    let size = |bytes: u64| {
        let budget = lens_budget(spec.query, Some(to_i64(bytes)));
        line_bytes(&build_lens(
            spec,
            accounting,
            producer.clone(),
            budget,
            Vec::new(),
            Vec::new(),
            (total, folded),
            evidence,
            authority,
        ))
        .map(|n| u64::try_from(n).unwrap_or(u64::MAX))
    };
    let mut bytes = 1;
    let mut next = size(bytes)?;
    while next > bytes {
        bytes = next;
        next = size(bytes)?;
    }
    Ok(bytes)
}

/// Bounds a ranking to a query's budget and states what that cost. Pure: it reads, writes and
/// mutates nothing.
///
/// `ranked` is the whole window in rank order. Unless the query states `fold: false`, the runs of
/// one invocation with one result are folded first ([`fold_runs`], under the query's view, with
/// `outcomes`; a run in `held_back` never folds). The digest is the prefix of what the fold leaves,
/// in the same order, and `excluded` counts the rest of the window. `outcomes` is the ranking's
/// verdict per run over the whole window: each section carries its run's, and without it no
/// section carries an outcome and nothing folds. Each section is read off the whole window, so a
/// head the bound cut from the entries still identifies its run.
///
/// The byte search is a binary search over the prefix length, sound because the line only grows
/// with the prefix: one more record adds its entry and perhaps its run's section, while the count
/// beside them shrinks by at most a digit and `loss.bound` by the six bytes between `count-only`
/// and `none`.
///
/// # Errors
///
/// Those of [`run_section`] and [`lens_line`]: a section or the line cannot be written.
pub fn digest_for<'a>(
    spec: &DigestSpec<'_>,
    ranked: &[&'a LoadedRecord],
    outcomes: Option<&BTreeMap<String, Outcome>>,
    held_back: &BTreeSet<String>,
) -> Result<Digested<'a>, Refusal> {
    digest_for_with_producer(
        spec,
        None,
        &crate::write::placeholder_producer(),
        ranked,
        outcomes,
        held_back,
    )
}

pub(crate) fn digest_for_with_producer<'a>(
    spec: &DigestSpec<'_>,
    accounting: Option<&LoadAccounting>,
    producer: &crate::messages::Producer,
    ranked: &[&'a LoadedRecord],
    outcomes: Option<&BTreeMap<String, Outcome>>,
    held_back: &BTreeSet<String>,
) -> Result<Digested<'a>, Refusal> {
    digest_for_with_evidence(
        spec, accounting, producer, ranked, outcomes, held_back, None, None,
    )
}

#[allow(
    clippy::too_many_arguments,
    reason = "internal digest entry point wires optional evidence and effective authority alongside spec and ranking"
)]
pub(crate) fn digest_for_with_evidence<'a>(
    spec: &DigestSpec<'_>,
    accounting: Option<&LoadAccounting>,
    producer: &crate::messages::Producer,
    ranked: &[&'a LoadedRecord],
    outcomes: Option<&BTreeMap<String, Outcome>>,
    held_back: &BTreeSet<String>,
    evidence: Option<&LensEvidence>,
    authority: Option<&Authority>,
) -> Result<Digested<'a>, Refusal> {
    let owned_fallback = LoadAccounting::from_unread(spec.unread);
    let accounting = accounting.unwrap_or(&owned_fallback);
    let query = spec.query;
    let folding = if query.fold() == Some(false) {
        fold_runs(ranked, None, None, held_back)
    } else {
        fold_runs(ranked, outcomes, Some(query.view()), held_back)
    };
    let named = folding.records;
    let cap = named
        .len()
        .min(usize::try_from(query.budget().records).unwrap_or(usize::MAX));
    let entries: Vec<RecordRef> = named.iter().take(cap).map(|r| lens_entry(r)).collect();
    // One pass over the window groups each run's records, so no section scans the window (RD-80h).
    let mut by_run: BTreeMap<&str, Vec<&LoadedRecord>> = BTreeMap::new();
    for record in ranked {
        by_run.entry(record.run.as_str()).or_default().push(record);
    }
    // Each run the capped entries name, with the length of the shortest prefix that names it and,
    // when the writer cannot write its section, why. A refusal is the digest's only once the
    // prefix it returns names the run: a run past the byte bound, or a digest too small for any
    // record, does not fail for it.
    let mut sections: Vec<(usize, RunSection, Option<Refusal>)> = Vec::new();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for (at, entry) in entries.iter().enumerate() {
        if seen.insert(entry.run.as_str()) {
            let own = by_run
                .get(entry.run.as_str())
                .map_or(&[][..], Vec::as_slice);
            let outcome = outcomes.and_then(|o| o.get(&entry.run)).copied();
            let fold = folding.folds.get(&entry.run);
            let section = bound_section(section_of(&entry.run, own, outcome, fold));
            let refusal = writable(&section).err();
            sections.push((at + 1, section, refusal));
        }
    }
    let counts = (ranked.len(), folding.folded);
    let stated = query.budget().bytes;
    let build = |keep: usize| {
        let kept = entries.iter().take(keep).cloned().collect();
        let runs = sections
            .iter()
            .filter(|(from, _, _)| *from <= keep)
            .map(|(_, s, _)| s.clone())
            .collect();
        build_lens(
            spec,
            accounting,
            producer.clone(),
            lens_budget(query, stated),
            kept,
            runs,
            counts,
            evidence,
            authority,
        )
    };
    let limit = stated.and_then(|b| usize::try_from(b).ok());
    let mut keep = cap;
    let mut lens = build(keep);
    let size = candidate_bytes(&lens)?;
    if let Some(limit) = limit.filter(|limit| size > *limit) {
        // The largest prefix whose line fits. `lo` is kept rather than known to fit: a bound too
        // small even for an empty digest leaves 0, and `fits` says it could not be met.
        let (mut lo, mut hi) = (0, keep);
        while lo < hi {
            let mid = lo + (hi - lo).div_ceil(2);
            if candidate_bytes(&build(mid))? <= limit {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        keep = lo;
        lens = build(keep);
    }
    if let Some(refusal) = sections
        .iter()
        .filter(|(from, _, _)| *from <= keep)
        .find_map(|(_, _, refusal)| refusal.clone())
    {
        return Err(refusal);
    }
    // The line returned is held to the writer's final check: one the writer would refuse is
    // refused here, not measured as fitting.
    let size = line_bytes(&lens)?;
    Ok(Digested {
        lens,
        records: named.into_iter().take(keep).collect(),
        excluded: ranked.len().saturating_sub(keep),
        folded: folding.folded,
        bytes: size,
        fits: limit.is_none_or(|limit| size <= limit),
    })
}
