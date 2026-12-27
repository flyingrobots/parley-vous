//! Resolving `from` and `triggered_by` references by occurrence coordinates (RFC 0001 C1, C7;
//! `docs/rfc/0001-contracts.md`, Tables 1b and 1c).
//!
//! No relation is ever created from equal digests. When a reader does not hold a reference to
//! resolve, it writes nothing about it.

use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use super::bundle::{Bundle, LoadedRecord};
use super::defect::DefectCode;
use super::load::Load;
use super::validate::Validation;
use crate::schema::values_equal;

/// The resolution status of a `from` reference (contracts Table 1b).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FromStatus {
    /// Held records make two different bindings of the slot, or the target run has conflicting heads.
    Conflicting,
    /// `from.seq` disagrees with the binding record's `seq`, or the reference forms an occurrence cycle.
    Invalid,
    /// One binding is held, and both sides state a digest (or both a size) and they differ.
    ContentMismatch,
    /// One binding is held, and its entry states `withheld`.
    Withheld,
    /// One binding is held, its coordinates agree, and both sides state equal digests.
    Matched,
    /// One binding is held and its coordinates agree, and either side omits a digest.
    MatchedUnchecked,
    /// No interpreted binding is held, and a held `parley-vous.receipt.outputs` record of the run
    /// was not interpreted (`Validation::Partial`).
    BindingNotInterpreted,
    /// No binding is held, and a held `observed` retention record marks the producer's `receipt`
    /// part as `observed_absent`.
    NotRetained,
    /// No binding is held, and no held record that could bind the slot went uninterpreted.
    Unresolved,
}

impl FromStatus {
    /// The Table 1b wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Conflicting => "conflicting",
            Self::Invalid => "invalid",
            Self::ContentMismatch => "content_mismatch",
            Self::Withheld => "withheld",
            Self::Matched => "matched",
            Self::MatchedUnchecked => "matched_unchecked",
            Self::BindingNotInterpreted => "binding_not_interpreted",
            Self::NotRetained => "not_retained",
            Self::Unresolved => "unresolved",
        }
    }
}

/// Why a `from` reference resolved to [`FromStatus::Invalid`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FromInvalidReason {
    /// `from.seq` disagreed with the `seq` of the record binding `(run, slot)`.
    SeqMismatch,
    /// The reference participates in an event/occurrence-level cycle (OG-30).
    Cycle,
}

impl FromInvalidReason {
    /// The reason token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SeqMismatch => "seq_mismatch",
            Self::Cycle => "cycle",
        }
    }
}

/// The resolved result of one `from` reference on an input descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FromResolution {
    /// Run holding the input descriptor.
    pub consumer_run: String,
    /// `seq` of the record holding the input descriptor.
    pub consumer_seq: u64,
    /// Index in the record's `inputs` array.
    pub input_index: usize,
    /// Target producer run from `from.run`.
    pub target_run: String,
    /// Target slot from `from.slot`.
    pub target_slot: String,
    /// Optional corroborating `seq` from `from.seq`.
    pub corroborating_seq: Option<u64>,
    /// The `seq` of the single interpreted binding record, when one exists.
    pub binding_seq: Option<u64>,
    /// Resolution status per Table 1b.
    pub status: FromStatus,
    /// Detail when `status` is [`FromStatus::Invalid`].
    pub invalid_reason: Option<FromInvalidReason>,
    /// True when this reference participates in an occurrence-level cycle.
    pub cycle: bool,
}

/// The resolution status of a run's `triggered_by` reference (contracts Table 1c).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TriggeredByStatus {
    /// Held carriers of the run (`run.bootstrap`, `receipt.head`, their copies) disagree.
    Conflicting,
    /// `triggered_by` names a record of the same run.
    Invalid,
    /// The named record is held in the reader's evidence.
    Held,
    /// The named record is not held.
    Unresolved,
}

impl TriggeredByStatus {
    /// The Table 1c wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Conflicting => "conflicting",
            Self::Invalid => "invalid",
            Self::Held => "held",
            Self::Unresolved => "unresolved",
        }
    }
}

/// The resolved result of a run's `triggered_by` reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriggeredByResolution {
    /// Run carrying `triggered_by`.
    pub run: String,
    /// Target run when carriers agree.
    pub target_run: Option<String>,
    /// Target `seq` when carriers agree.
    pub target_seq: Option<u64>,
    /// Resolution status per Table 1c.
    pub status: TriggeredByStatus,
}

/// All `from` and `triggered_by` resolutions computed from a [`Load`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProvenanceReport {
    /// Resolutions of every `from` reference present in interpreted input records.
    pub from: Vec<FromResolution>,
    /// Resolutions of `triggered_by` for every run whose held carriers carry it.
    pub triggered_by: Vec<TriggeredByResolution>,
}

#[derive(Debug, Clone)]
enum SlotBinding {
    Single { seq: u64, entry: Value },
    Conflicting,
}

struct PendingFrom {
    consumer_run: String,
    consumer_seq: u64,
    consumer_is_head: bool,
    input_index: usize,
    target_run: String,
    target_slot: String,
    corroborating_seq: Option<u64>,
    consumer_sha256: Option<String>,
    consumer_has_error: bool,
}

/// Resolves every `from` and `triggered_by` reference in `load` according to contracts
/// Tables 1b and 1c.
///
/// Creates no relation from equal digests, and emits nothing for inputs without `from` or runs
/// whose held carriers omit `triggered_by`.
#[must_use]
pub fn resolve_provenance(load: &Load) -> ProvenanceReport {
    let mut held_records: BTreeSet<(String, u64)> = BTreeSet::new();
    let mut conflicting_runs: BTreeSet<String> = BTreeSet::new();
    let mut bindings: BTreeMap<(String, String), SlotBinding> = BTreeMap::new();
    let mut uninterpreted_outputs_runs: BTreeSet<String> = BTreeSet::new();
    let mut output_seqs_by_run: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    let mut pending_from: Vec<PendingFrom> = Vec::new();
    let mut intended_receipt_slots: BTreeMap<(String, u64), BTreeMap<String, String>> =
        BTreeMap::new();
    let mut observed_retentions: Vec<&Map<String, Value>> = Vec::new();

    for bundle in &load.bundles {
        if has_conflicting_heads(bundle) {
            conflicting_runs.insert(bundle.run.clone());
        }
        let conflicting_output_seqs: BTreeSet<u64> = bundle
            .defects
            .iter()
            .filter(|d| {
                d.code == DefectCode::CopiesDisagree && d.problem.contains("disagree on outputs:")
            })
            .filter_map(|d| d.seq)
            .collect();
        for record in &bundle.records {
            held_records.insert((record.run.clone(), record.seq));
            let Some(obj) = record.value.as_object() else {
                continue;
            };
            index_record(
                record,
                obj,
                conflicting_output_seqs.contains(&record.seq),
                &mut bindings,
                &mut uninterpreted_outputs_runs,
                &mut output_seqs_by_run,
                &mut pending_from,
                &mut intended_receipt_slots,
                &mut observed_retentions,
            );
        }
    }

    let not_retained_runs = collect_not_retained(&intended_receipt_slots, &observed_retentions);
    let edges = build_causal_edges(
        &pending_from,
        &bindings,
        &conflicting_runs,
        &output_seqs_by_run,
    );

    let from = pending_from
        .into_iter()
        .map(|req| {
            resolve_one_from(
                req,
                &conflicting_runs,
                &bindings,
                &uninterpreted_outputs_runs,
                &not_retained_runs,
                &edges,
            )
        })
        .collect();

    let triggered_by = load
        .bundles
        .iter()
        .filter_map(|bundle| resolve_triggered_by(bundle, &held_records))
        .collect();

    ProvenanceReport { from, triggered_by }
}

fn has_conflicting_heads(bundle: &Bundle) -> bool {
    let mut first: Option<(Option<&str>, Option<u64>)> = None;
    for record in &bundle.records {
        if record.event.as_deref() != Some("receipt.head") {
            continue;
        }
        if !matches!(record.validation, Validation::Validated { .. }) {
            continue;
        }
        let tool = record.value.get("tool").and_then(Value::as_str);
        let identity = (tool, record.t);
        if let Some(prev) = first {
            if prev != identity {
                return true;
            }
        } else {
            first = Some(identity);
        }
    }
    false
}

fn is_schema_id(record: &LoadedRecord, obj: &Map<String, Value>, expected: &str) -> bool {
    record
        .value
        .get("_schema")
        .and_then(|s| s.get("id"))
        .and_then(Value::as_str)
        == Some(expected)
        || obj
            .get("_schema")
            .and_then(|s| s.get("id"))
            .and_then(Value::as_str)
            == Some(expected)
}

#[allow(
    clippy::too_many_arguments,
    reason = "single pass over loaded records populating the provenance indexes"
)]
fn index_record<'a>(
    record: &'a LoadedRecord,
    obj: &'a Map<String, Value>,
    outputs_copy_disagreed: bool,
    bindings: &mut BTreeMap<(String, String), SlotBinding>,
    uninterpreted_outputs_runs: &mut BTreeSet<String>,
    output_seqs_by_run: &mut BTreeMap<String, Vec<u64>>,
    pending_from: &mut Vec<PendingFrom>,
    intended_receipt_slots: &mut BTreeMap<(String, u64), BTreeMap<String, String>>,
    observed_retentions: &mut Vec<&'a Map<String, Value>>,
) {
    let is_outputs = record.event.as_deref() == Some("receipt.outputs")
        || is_schema_id(record, obj, "parley-vous.receipt.outputs");

    if is_outputs {
        index_outputs(
            record,
            obj,
            outputs_copy_disagreed,
            bindings,
            uninterpreted_outputs_runs,
            output_seqs_by_run,
        );
        return;
    }

    let is_inputs = matches!(
        record.event.as_deref(),
        Some("receipt.head" | "receipt.inputs")
    );
    if is_inputs && matches!(record.validation, Validation::Validated { .. }) {
        index_inputs(record, obj, pending_from);
        return;
    }

    let is_retention = record.event.as_deref() == Some("receipt.retention")
        || is_schema_id(record, obj, "parley-vous.receipt.retention");
    if is_retention && matches!(record.validation, Validation::Validated { .. }) {
        index_retention(record, obj, intended_receipt_slots, observed_retentions);
    }
}

fn index_outputs(
    record: &LoadedRecord,
    obj: &Map<String, Value>,
    outputs_copy_disagreed: bool,
    bindings: &mut BTreeMap<(String, String), SlotBinding>,
    uninterpreted_outputs_runs: &mut BTreeSet<String>,
    output_seqs_by_run: &mut BTreeMap<String, Vec<u64>>,
) {
    match &record.validation {
        Validation::Validated { .. } => {
            output_seqs_by_run
                .entry(record.run.clone())
                .or_default()
                .push(record.seq);
            let Some(outputs) = obj.get("outputs").and_then(Value::as_array) else {
                return;
            };
            for entry in outputs {
                let Some(slot) = entry.get("slot").and_then(Value::as_str) else {
                    continue;
                };
                // Contracts Table 5a: `op: "delete"` must not carry `sha256`.
                if entry.get("op").and_then(Value::as_str) == Some("delete")
                    && entry.get("sha256").is_some()
                {
                    continue;
                }
                let key = (record.run.clone(), slot.to_owned());
                if outputs_copy_disagreed {
                    bindings.insert(key, SlotBinding::Conflicting);
                    continue;
                }
                match bindings.get_mut(&key) {
                    None => {
                        bindings.insert(
                            key,
                            SlotBinding::Single {
                                seq: record.seq,
                                entry: entry.clone(),
                            },
                        );
                    }
                    Some(SlotBinding::Single { entry: prev, .. }) => {
                        if !values_equal(prev, entry) {
                            bindings.insert(key, SlotBinding::Conflicting);
                        }
                    }
                    Some(SlotBinding::Conflicting) => {}
                }
            }
        }
        Validation::Partial { .. } => {
            uninterpreted_outputs_runs.insert(record.run.clone());
        }
        Validation::Invalid { .. } | Validation::Unvalidated { .. } => {}
    }
}

fn index_inputs(
    record: &LoadedRecord,
    obj: &Map<String, Value>,
    pending_from: &mut Vec<PendingFrom>,
) {
    let Some(inputs) = obj.get("inputs").and_then(Value::as_array) else {
        return;
    };
    for (input_index, input) in inputs.iter().enumerate() {
        let Some(from) = input.get("from").and_then(Value::as_object) else {
            continue;
        };
        let (Some(target_run), Some(target_slot)) = (
            from.get("run").and_then(Value::as_str),
            from.get("slot").and_then(Value::as_str),
        ) else {
            continue;
        };
        pending_from.push(PendingFrom {
            consumer_run: record.run.clone(),
            consumer_seq: record.seq,
            consumer_is_head: record.event.as_deref() == Some("receipt.head"),
            input_index,
            target_run: target_run.to_owned(),
            target_slot: target_slot.to_owned(),
            corroborating_seq: from.get("seq").and_then(Value::as_u64),
            consumer_sha256: input
                .get("sha256")
                .and_then(Value::as_str)
                .map(String::from),
            consumer_has_error: input.get("error").is_some(),
        });
    }
}

fn index_retention<'a>(
    record: &LoadedRecord,
    obj: &'a Map<String, Value>,
    intended_receipt_slots: &mut BTreeMap<(String, u64), BTreeMap<String, String>>,
    observed_retentions: &mut Vec<&'a Map<String, Value>>,
) {
    match obj.get("phase").and_then(Value::as_str) {
        Some("intended") => {
            if let Some(custody) = obj.get("custody").and_then(Value::as_str)
                && !matches!(
                    custody,
                    "repository-receipts" | "state-receipts" | "history"
                )
            {
                return;
            }
            let mut slots = BTreeMap::new();
            if let Some(subjects) = obj.get("subjects").and_then(Value::as_array) {
                for subject in subjects {
                    if subject.get("kind").and_then(Value::as_str) != Some("receipt") {
                        continue;
                    }
                    if let (Some(slot), Some(run)) = (
                        subject.get("slot").and_then(Value::as_str),
                        subject.get("run").and_then(Value::as_str),
                    ) {
                        slots.insert(slot.to_owned(), run.to_owned());
                    }
                }
            }
            if !slots.is_empty() {
                intended_receipt_slots.insert((record.run.clone(), record.seq), slots);
            }
        }
        Some("observed") => observed_retentions.push(obj),
        _ => {}
    }
}

fn collect_not_retained(
    intended_receipt_slots: &BTreeMap<(String, u64), BTreeMap<String, String>>,
    observed_retentions: &[&Map<String, Value>],
) -> BTreeSet<String> {
    let mut absent = BTreeSet::new();
    for obs in observed_retentions {
        let Some(of) = obs.get("of").and_then(Value::as_object) else {
            continue;
        };
        let (Some(of_run), Some(of_seq)) = (
            of.get("run").and_then(Value::as_str),
            of.get("seq").and_then(Value::as_u64),
        ) else {
            continue;
        };
        let Some(slots) = intended_receipt_slots.get(&(of_run.to_owned(), of_seq)) else {
            continue;
        };
        let Some(outcomes) = obs.get("outcomes").and_then(Value::as_array) else {
            continue;
        };
        for outcome in outcomes {
            let Some(slot) = outcome.get("slot").and_then(Value::as_str) else {
                continue;
            };
            let Some(subject_run) = slots.get(slot) else {
                continue;
            };
            let receipt_absent =
                outcome
                    .get("parts")
                    .and_then(Value::as_array)
                    .is_some_and(|parts| {
                        parts.iter().any(|part| {
                            part.get("part").and_then(Value::as_str) == Some("receipt")
                                && part.get("outcome").and_then(Value::as_str)
                                    == Some("observed_absent")
                        })
                    });
            if receipt_absent {
                absent.insert(subject_run.clone());
            }
        }
    }
    absent
}

type Node = (String, u64);

fn build_causal_edges(
    pending_from: &[PendingFrom],
    bindings: &BTreeMap<(String, String), SlotBinding>,
    conflicting_runs: &BTreeSet<String>,
    output_seqs_by_run: &BTreeMap<String, Vec<u64>>,
) -> BTreeMap<Node, Vec<Node>> {
    let mut edges: BTreeMap<Node, Vec<Node>> = BTreeMap::new();

    for req in pending_from {
        if conflicting_runs.contains(&req.target_run) {
            continue;
        }
        let consumer = (req.consumer_run.clone(), req.consumer_seq);

        // Intra-run causal ordering applies to `receipt.head` inputs (declared before outputs),
        // not to `receipt.inputs` reports whose `seq` need not order effects (spec §1.3).
        if req.consumer_is_head
            && let Some(out_seqs) = output_seqs_by_run.get(&req.consumer_run)
        {
            for &out_seq in out_seqs {
                if req.consumer_seq < out_seq {
                    edges
                        .entry(consumer.clone())
                        .or_default()
                        .push((req.consumer_run.clone(), out_seq));
                }
            }
        }

        // Cross-run occurrence dependency: binding -> consumer input record.
        if let Some(SlotBinding::Single { seq, .. }) =
            bindings.get(&(req.target_run.clone(), req.target_slot.clone()))
            && req.corroborating_seq.is_none_or(|s| s == *seq)
        {
            let producer = (req.target_run.clone(), *seq);
            edges.entry(producer).or_default().push(consumer);
        }
    }

    edges
}

fn can_reach(start: &Node, target: &Node, edges: &BTreeMap<Node, Vec<Node>>) -> bool {
    let mut stack: Vec<&Node> = match edges.get(start) {
        Some(nexts) => nexts.iter().collect(),
        None => return false,
    };
    let mut visited: BTreeSet<&Node> = BTreeSet::new();
    while let Some(node) = stack.pop() {
        if node == target {
            return true;
        }
        if !visited.insert(node) {
            continue;
        }
        if let Some(nexts) = edges.get(node) {
            stack.extend(nexts.iter());
        }
    }
    false
}

fn resolve_one_from(
    req: PendingFrom,
    conflicting_runs: &BTreeSet<String>,
    bindings: &BTreeMap<(String, String), SlotBinding>,
    uninterpreted_outputs_runs: &BTreeSet<String>,
    not_retained_runs: &BTreeSet<String>,
    edges: &BTreeMap<Node, Vec<Node>>,
) -> FromResolution {
    let key = (req.target_run.clone(), req.target_slot.clone());
    let mut binding_seq = None;
    let mut invalid_reason = None;
    let mut cycle = false;

    let status = if conflicting_runs.contains(&req.target_run) {
        FromStatus::Conflicting
    } else {
        match bindings.get(&key) {
            Some(SlotBinding::Conflicting) => FromStatus::Conflicting,
            Some(SlotBinding::Single { seq, entry }) => {
                binding_seq = Some(*seq);
                if req.corroborating_seq.is_some_and(|s| s != *seq) {
                    invalid_reason = Some(FromInvalidReason::SeqMismatch);
                    FromStatus::Invalid
                } else if can_reach(
                    &(req.consumer_run.clone(), req.consumer_seq),
                    &(req.target_run.clone(), *seq),
                    edges,
                ) {
                    cycle = true;
                    invalid_reason = Some(FromInvalidReason::Cycle);
                    FromStatus::Invalid
                } else {
                    compare_content(&req, entry)
                }
            }
            None => {
                if uninterpreted_outputs_runs.contains(&req.target_run) {
                    FromStatus::BindingNotInterpreted
                } else if not_retained_runs.contains(&req.target_run) {
                    FromStatus::NotRetained
                } else {
                    FromStatus::Unresolved
                }
            }
        }
    };

    FromResolution {
        consumer_run: req.consumer_run,
        consumer_seq: req.consumer_seq,
        input_index: req.input_index,
        target_run: req.target_run,
        target_slot: req.target_slot,
        corroborating_seq: req.corroborating_seq,
        binding_seq,
        status,
        invalid_reason,
        cycle,
    }
}

fn compare_content(req: &PendingFrom, entry: &Value) -> FromStatus {
    let prod_sha = entry.get("sha256").and_then(Value::as_str);
    let prod_state = entry.get("state").and_then(Value::as_str);

    let sha_mismatch = match (req.consumer_sha256.as_deref(), prod_sha) {
        (Some(c), Some(p)) => c != p,
        _ => false,
    };
    if sha_mismatch {
        return FromStatus::ContentMismatch;
    }

    if prod_state == Some("withheld") {
        return FromStatus::Withheld;
    }

    if req.consumer_has_error || prod_state == Some("unknown") {
        return FromStatus::MatchedUnchecked;
    }

    match (req.consumer_sha256.as_deref(), prod_sha) {
        (Some(c), Some(p)) if c == p => FromStatus::Matched,
        _ => FromStatus::MatchedUnchecked,
    }
}

fn resolve_triggered_by(
    bundle: &Bundle,
    held_records: &BTreeSet<(String, u64)>,
) -> Option<TriggeredByResolution> {
    let mut values: BTreeSet<(String, u64)> = BTreeSet::new();
    let mut copy_disagreed = false;

    for record in &bundle.records {
        let is_carrier = matches!(record.event.as_deref(), Some("run" | "receipt.head"))
            || record
                .value
                .get("_schema")
                .and_then(|s| s.get("id"))
                .and_then(Value::as_str)
                .is_some_and(|id| {
                    matches!(id, "parley-vous.run.bootstrap" | "parley-vous.receipt.head")
                });
        if !is_carrier {
            continue;
        }
        if !matches!(record.validation, Validation::Validated { .. }) {
            continue;
        }
        if bundle.defects.iter().any(|d| {
            d.code == DefectCode::CopiesDisagree
                && d.seq == Some(record.seq)
                && d.problem.contains("disagree on triggered_by:")
        }) {
            copy_disagreed = true;
        }
        let Some(tb) = record.value.get("triggered_by").and_then(Value::as_object) else {
            continue;
        };
        let (Some(run), Some(seq)) = (
            tb.get("run").and_then(Value::as_str),
            tb.get("seq").and_then(Value::as_u64),
        ) else {
            continue;
        };
        values.insert((run.to_owned(), seq));
    }

    if copy_disagreed || values.len() > 1 {
        return Some(TriggeredByResolution {
            run: bundle.run.clone(),
            target_run: None,
            target_seq: None,
            status: TriggeredByStatus::Conflicting,
        });
    }

    if values.is_empty() {
        return None;
    }

    let (target_run, target_seq) = values.into_iter().next()?;
    let status = if target_run == bundle.run {
        TriggeredByStatus::Invalid
    } else if held_records.contains(&(target_run.clone(), target_seq)) {
        TriggeredByStatus::Held
    } else {
        TriggeredByStatus::Unresolved
    };

    Some(TriggeredByResolution {
        run: bundle.run.clone(),
        target_run: Some(target_run),
        target_seq: Some(target_seq),
        status,
    })
}
