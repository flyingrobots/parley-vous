//! Resolving `from` and `triggered_by` references by occurrence coordinates (RFC 0001 C1, C7;
//! `docs/rfc/0001-contracts.md`, Tables 1b and 1c).
//!
//! No relation is ever created from equal digests. When a reader does not hold a reference to
//! resolve, it writes nothing about it.

use alloc::borrow::ToOwned;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use super::bundle::{Bundle, CompetingCopy, LoadedRecord};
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
    /// No interpreted binding is held, and a held `parley-vous.receipt.outputs` occurrence of the
    /// run was not interpreted (`Validation::Partial`, or a competing `Validation::Invalid` or
    /// Table-5a-invalid copy).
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
    /// Held carriers of the run (`run.bootstrap`, `receipt.head`, their copies) disagree,
    /// or the target run has conflicting heads.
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

#[derive(Clone, Copy)]
enum RecordCopies<'a> {
    Single(&'a LoadedRecord),
    Competing(&'a [CompetingCopy]),
}

type CompetingMap = BTreeMap<(String, u64), Vec<CompetingCopy>>;

/// Resolves every `from` and `triggered_by` reference in `load` according to contracts
/// Tables 1b and 1c.
///
/// Creates no relation from equal digests, and emits nothing for inputs without `from` or runs
/// whose held carriers omit `triggered_by`.
///
/// `load` should come directly from [`super::authority::load_receipts_authorized`] or
/// [`super::authority::load_runs_authorized`] so its crate-internal competing-copy records remain
/// in sync with [`Load::bundles`]; manually assembled or filtered `Load` values without those
/// records fall back to coarse defect-based heuristics.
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
    let mut observed_retentions: Vec<Map<String, Value>> = Vec::new();

    let copy_defects_by_bundle: Vec<CopyDefectsIndex> = load
        .bundles
        .iter()
        .map(CopyDefectsIndex::from_bundle)
        .collect();

    for (bundle, copy_defects) in load.bundles.iter().zip(&copy_defects_by_bundle) {
        if has_conflicting_heads(bundle, copy_defects, &load.competing_copies) {
            conflicting_runs.insert(bundle.run.clone());
        }
        for record in &bundle.records {
            held_records.insert((record.run.clone(), record.seq));
            let copies = copies_of(bundle, record, &load.competing_copies);
            index_record(
                record,
                copies,
                copy_defects,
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
    let graph = build_causal_graph(
        &pending_from,
        &bindings,
        &conflicting_runs,
        &output_seqs_by_run,
    );
    let sccs = graph.compute_sccs();

    let from = pending_from
        .into_iter()
        .map(|req| {
            resolve_one_from(
                req,
                &conflicting_runs,
                &bindings,
                &uninterpreted_outputs_runs,
                &not_retained_runs,
                &graph,
                &sccs,
            )
        })
        .collect();

    let triggered_by = load
        .bundles
        .iter()
        .zip(&copy_defects_by_bundle)
        .filter_map(|(bundle, copy_defects)| {
            resolve_triggered_by(
                bundle,
                copy_defects,
                &held_records,
                &conflicting_runs,
                &load.competing_copies,
            )
        })
        .collect();

    ProvenanceReport { from, triggered_by }
}

fn copies_of<'a>(
    bundle: &Bundle,
    record: &'a LoadedRecord,
    competing: &'a CompetingMap,
) -> RecordCopies<'a> {
    if let Some(list) = competing.get(&(bundle.run.clone(), record.seq))
        && list.len() >= 2
    {
        return RecordCopies::Competing(list.as_slice());
    }
    RecordCopies::Single(record)
}

fn schema_id_of(obj: &Map<String, Value>) -> Option<&str> {
    obj.get("_schema")
        .and_then(|s| s.get("id"))
        .and_then(Value::as_str)
}

fn is_head_obj(obj: &Map<String, Value>) -> bool {
    obj.get("event").and_then(Value::as_str) == Some("receipt.head")
        && schema_id_of(obj) == Some("parley-vous.receipt.head")
}

fn is_outputs_obj(obj: &Map<String, Value>) -> bool {
    obj.get("event").and_then(Value::as_str) == Some("receipt.outputs")
        && schema_id_of(obj) == Some("parley-vous.receipt.outputs")
}

fn is_inputs_obj(obj: &Map<String, Value>) -> bool {
    matches!(
        (obj.get("event").and_then(Value::as_str), schema_id_of(obj)),
        (Some("receipt.head"), Some("parley-vous.receipt.head"))
            | (Some("receipt.inputs"), Some("parley-vous.receipt.inputs"))
    )
}

fn is_retention_obj(obj: &Map<String, Value>) -> bool {
    obj.get("event").and_then(Value::as_str) == Some("receipt.retention")
        && schema_id_of(obj) == Some("parley-vous.receipt.retention")
}

fn is_triggered_by_carrier(obj: &Map<String, Value>) -> bool {
    matches!(
        (obj.get("event").and_then(Value::as_str), schema_id_of(obj)),
        (Some("run"), Some("parley-vous.run.bootstrap"))
            | (Some("receipt.head"), Some("parley-vous.receipt.head"))
    )
}

fn merged_competing_obj(
    copies: &[CompetingCopy],
    matches_kind: fn(&Map<String, Value>) -> bool,
    keys: &[&str],
) -> Option<Map<String, Value>> {
    let mut events: BTreeSet<Option<&str>> = BTreeSet::new();
    let mut schemas: BTreeSet<Option<&str>> = BTreeSet::new();
    let mut merged: Option<Map<String, Value>> = None;

    for copy in copies {
        if matches!(copy.validation, Validation::Partial { .. }) {
            continue;
        }
        let obj = copy.value.as_object()?;
        events.insert(obj.get("event").and_then(Value::as_str));
        schemas.insert(schema_id_of(obj));
        if !matches_kind(obj) || !matches!(copy.validation, Validation::Validated { .. }) {
            return None;
        }
        let acc = merged.get_or_insert_with(|| {
            let mut m = Map::new();
            if let Some(ev) = obj.get("event") {
                m.insert(String::from("event"), ev.clone());
            }
            m
        });
        for &k in keys {
            if let Some(v) = obj.get(k) {
                if let Some(prev) = acc.get(k) {
                    if !values_equal(prev, v) {
                        return None;
                    }
                } else {
                    acc.insert(String::from(k), v.clone());
                }
            }
        }
    }

    if events.len() > 1 || schemas.len() > 1 {
        return None;
    }
    merged
}

const INPUTS_KEYS: [&str; 1] = ["inputs"];
const RETENTION_KEYS: [&str; 5] = ["phase", "custody", "subjects", "of", "outcomes"];

#[derive(Default)]
struct CopyDefectsIndex {
    tool_or_t: BTreeSet<u64>,
    outputs_event_or_schema: BTreeSet<u64>,
    triggered_by: BTreeSet<u64>,
    event_or_schema: BTreeSet<u64>,
}

fn copy_defect_field(seq: u64, problem: &str) -> Option<&str> {
    let rest = problem.strip_prefix("seq ")?;
    let (digits, after_seq) = rest.split_once(": ")?;
    if digits.parse::<u64>().ok()? != seq {
        return None;
    }
    if let Some(after) = after_seq.strip_prefix("copies of one event disagree on ") {
        return after.split(':').next();
    }
    if let Some(after) = after_seq.strip_prefix("two projections of one event disagree on ") {
        return after.split(',').next();
    }
    if let Some(after) = after_seq.strip_prefix("a projected copy disagrees with the record on ") {
        return after.split(',').next();
    }
    None
}

impl CopyDefectsIndex {
    fn from_bundle(bundle: &Bundle) -> Self {
        let mut index = Self::default();
        for d in &bundle.defects {
            if !matches!(
                d.code,
                DefectCode::CopiesDisagree | DefectCode::CopiesProjectedDisagree
            ) {
                continue;
            }
            let Some(seq) = d.seq else {
                continue;
            };
            let Some(field) = copy_defect_field(seq, &d.problem) else {
                continue;
            };
            match field {
                "tool" | "t" => {
                    index.tool_or_t.insert(seq);
                }
                "outputs" => {
                    index.outputs_event_or_schema.insert(seq);
                }
                "triggered_by" => {
                    index.triggered_by.insert(seq);
                }
                "event" | "_schema" => {
                    index.outputs_event_or_schema.insert(seq);
                    index.event_or_schema.insert(seq);
                }
                _ => {}
            }
        }
        index
    }
}

fn observe_head_identity<'a>(
    first: &mut Option<(Option<&'a str>, Option<u64>)>,
    tool: Option<&'a str>,
    t: Option<u64>,
) -> bool {
    let identity = (tool, t);
    if let Some(prev) = *first {
        prev != identity
    } else {
        *first = Some(identity);
        false
    }
}

fn has_conflicting_heads(
    bundle: &Bundle,
    copy_defects: &CopyDefectsIndex,
    competing: &CompetingMap,
) -> bool {
    let mut first: Option<(Option<&str>, Option<u64>)> = None;

    for record in &bundle.records {
        match copies_of(bundle, record, competing) {
            RecordCopies::Single(rec) => {
                let Some(obj) = rec.value.as_object() else {
                    continue;
                };
                if !is_head_obj(obj) || !matches!(rec.validation, Validation::Validated { .. }) {
                    continue;
                }
                if copy_defects.tool_or_t.contains(&rec.seq) {
                    return true;
                }
                let tool = obj.get("tool").and_then(Value::as_str);
                if observe_head_identity(&mut first, tool, rec.t) {
                    return true;
                }
            }
            RecordCopies::Competing(copies) => {
                for copy in copies {
                    let Some(obj) = copy.value.as_object() else {
                        continue;
                    };
                    if !is_head_obj(obj) || !matches!(copy.validation, Validation::Validated { .. })
                    {
                        continue;
                    }
                    let tool = obj.get("tool").and_then(Value::as_str);
                    let t = obj.get("t").and_then(Value::as_u64);
                    if observe_head_identity(&mut first, tool, t) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

struct Table5aAssessment<'a> {
    valid: bool,
    duplicate_slots: BTreeSet<&'a str>,
}

fn valid_table5a_slot(entry: &Value) -> Option<&str> {
    let obj = entry.as_object()?;
    let slot = obj
        .get("slot")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())?;
    let op = obj
        .get("op")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())?;
    let has_sha = obj.contains_key("sha256");
    let has_bytes = obj.contains_key("bytes");
    let has_state = obj.contains_key("state");
    let state = obj.get("state").and_then(Value::as_str);

    match op {
        "produce" | "modify" => {
            if has_sha && has_state {
                return None;
            }
            if has_sha {
                // Table 5a row 1: sha256 present, state absent, bytes optional.
            } else if matches!(state, Some("withheld" | "unknown")) {
                // Table 5a rows 2-3: withheld/unknown must omit bytes.
                if has_bytes {
                    return None;
                }
            } else {
                return None;
            }
        }
        "delete" => {
            // Table 5a rows 4-5: delete forbids sha256, bytes, and any state other than unknown.
            if has_sha || has_bytes {
                return None;
            }
            if has_state && state != Some("unknown") {
                return None;
            }
        }
        _ => {
            // Table 5a row 6: reserved-open op permits any combination of sha256, bytes, state.
        }
    }
    Some(slot)
}

/// Evaluates all 8 RFC 0001 Table 5a legal-combination and per-record slot-uniqueness rules on a
/// `parley-vous.receipt.outputs` record's `outputs` array, returning any duplicated valid slots
/// so callers preserve `Conflicting` bindings per RFC 0001 "A binding" and OG-50.
fn assess_table5a(outputs: &[Value]) -> Table5aAssessment<'_> {
    let mut seen_slots: BTreeSet<&str> = BTreeSet::new();
    let mut duplicate_slots: BTreeSet<&str> = BTreeSet::new();
    let mut has_invalid_entry = false;

    for entry in outputs {
        if let Some(slot) = valid_table5a_slot(entry) {
            if !seen_slots.insert(slot) {
                duplicate_slots.insert(slot);
            }
        } else {
            has_invalid_entry = true;
        }
    }

    Table5aAssessment {
        valid: !has_invalid_entry && duplicate_slots.is_empty(),
        duplicate_slots,
    }
}

#[allow(
    clippy::too_many_arguments,
    reason = "single pass over loaded records populating the provenance indexes"
)]
fn index_record<'a>(
    record: &'a LoadedRecord,
    copies: RecordCopies<'a>,
    copy_defects: &CopyDefectsIndex,
    bindings: &mut BTreeMap<(String, String), SlotBinding>,
    uninterpreted_outputs_runs: &mut BTreeSet<String>,
    output_seqs_by_run: &mut BTreeMap<String, Vec<u64>>,
    pending_from: &mut Vec<PendingFrom>,
    intended_receipt_slots: &mut BTreeMap<(String, u64), BTreeMap<String, String>>,
    observed_retentions: &mut Vec<Map<String, Value>>,
) {
    let any_outputs = match copies {
        RecordCopies::Single(rec) => rec.value.as_object().is_some_and(is_outputs_obj),
        RecordCopies::Competing(list) => list
            .iter()
            .any(|c| c.value.as_object().is_some_and(is_outputs_obj)),
    };
    if any_outputs {
        index_outputs(
            record,
            copies,
            copy_defects,
            bindings,
            uninterpreted_outputs_runs,
            output_seqs_by_run,
        );
    }

    match copies {
        RecordCopies::Single(rec) => {
            if let Some(obj) = rec.value.as_object().filter(|obj| {
                is_inputs_obj(obj) && matches!(rec.validation, Validation::Validated { .. })
            }) {
                index_inputs(record, obj, pending_from);
                return;
            }
            if let Some(obj) = rec.value.as_object().filter(|obj| {
                is_retention_obj(obj) && matches!(rec.validation, Validation::Validated { .. })
            }) {
                index_retention(record, obj, intended_receipt_slots, observed_retentions);
            }
        }
        RecordCopies::Competing(list) => {
            if let Some(obj) = merged_competing_obj(list, is_inputs_obj, &INPUTS_KEYS) {
                index_inputs(record, &obj, pending_from);
                return;
            }
            if let Some(obj) = merged_competing_obj(list, is_retention_obj, &RETENTION_KEYS) {
                index_retention(record, &obj, intended_receipt_slots, observed_retentions);
            }
        }
    }
}

fn merge_slot_binding(
    bindings: &mut BTreeMap<(String, String), SlotBinding>,
    run: &str,
    slot: &str,
    seq: u64,
    entry: &Value,
) {
    let key = (run.to_owned(), slot.to_owned());
    match bindings.get_mut(&key) {
        None => {
            bindings.insert(
                key,
                SlotBinding::Single {
                    seq,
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

fn index_outputs(
    record: &LoadedRecord,
    copies: RecordCopies<'_>,
    copy_defects: &CopyDefectsIndex,
    bindings: &mut BTreeMap<(String, String), SlotBinding>,
    uninterpreted_outputs_runs: &mut BTreeSet<String>,
    output_seqs_by_run: &mut BTreeMap<String, Vec<u64>>,
) {
    match copies {
        RecordCopies::Single(rec) => {
            let Some(obj) = rec.value.as_object() else {
                return;
            };
            match &rec.validation {
                Validation::Validated { .. } => {
                    let Some(outputs) = obj.get("outputs").and_then(Value::as_array) else {
                        return;
                    };
                    let assessment = assess_table5a(outputs);
                    if !assessment.valid {
                        for slot in assessment.duplicate_slots {
                            bindings.insert(
                                (rec.run.clone(), slot.to_owned()),
                                SlotBinding::Conflicting,
                            );
                        }
                        return;
                    }
                    let fallback_disagreed =
                        copy_defects.outputs_event_or_schema.contains(&rec.seq);
                    if !fallback_disagreed {
                        output_seqs_by_run
                            .entry(rec.run.clone())
                            .or_default()
                            .push(rec.seq);
                    }
                    for entry in outputs {
                        let Some(slot) = entry.get("slot").and_then(Value::as_str) else {
                            continue;
                        };
                        if fallback_disagreed {
                            bindings.insert(
                                (rec.run.clone(), slot.to_owned()),
                                SlotBinding::Conflicting,
                            );
                        } else {
                            merge_slot_binding(bindings, &rec.run, slot, rec.seq, entry);
                        }
                    }
                }
                Validation::Partial { .. } => {
                    uninterpreted_outputs_runs.insert(rec.run.clone());
                }
                Validation::Invalid { .. } | Validation::Unvalidated { .. } => {}
            }
        }
        RecordCopies::Competing(list) => {
            index_outputs_competing(
                record,
                list,
                bindings,
                uninterpreted_outputs_runs,
                output_seqs_by_run,
            );
        }
    }
}

fn index_outputs_competing(
    record: &LoadedRecord,
    copies: &[CompetingCopy],
    bindings: &mut BTreeMap<(String, String), SlotBinding>,
    uninterpreted_outputs_runs: &mut BTreeSet<String>,
    output_seqs_by_run: &mut BTreeMap<String, Vec<u64>>,
) {
    let mut valid_copy_slots: Vec<BTreeMap<&str, &Value>> = Vec::new();
    let mut has_conflicting_copy = false;

    for copy in copies {
        let Some(obj) = copy.value.as_object() else {
            has_conflicting_copy = true;
            continue;
        };
        if matches!(copy.validation, Validation::Partial { .. }) {
            // Table 1a & 1b: an unsupported future-version copy is uninterpreted, not
            // affirmative evidence of a conflicting binding (even when its event differs).
            if is_outputs_obj(obj) {
                uninterpreted_outputs_runs.insert(record.run.clone());
            }
            continue;
        }
        if !is_outputs_obj(obj) {
            has_conflicting_copy = true;
            continue;
        }
        match &copy.validation {
            Validation::Validated { .. } => {
                let Some(outputs) = obj.get("outputs").and_then(Value::as_array) else {
                    has_conflicting_copy = true;
                    continue;
                };
                let assessment = assess_table5a(outputs);
                if !assessment.valid {
                    uninterpreted_outputs_runs.insert(record.run.clone());
                    for slot in assessment.duplicate_slots {
                        bindings.insert(
                            (record.run.clone(), slot.to_owned()),
                            SlotBinding::Conflicting,
                        );
                    }
                    has_conflicting_copy = true;
                    continue;
                }
                let mut slot_map = BTreeMap::new();
                for entry in outputs {
                    if let Some(slot) = entry.get("slot").and_then(Value::as_str) {
                        slot_map.insert(slot, entry);
                    }
                }
                valid_copy_slots.push(slot_map);
            }
            Validation::Partial { .. } => {}
            Validation::Invalid { .. } => {
                uninterpreted_outputs_runs.insert(record.run.clone());
                has_conflicting_copy = true;
            }
            Validation::Unvalidated { .. } => {
                has_conflicting_copy = true;
            }
        }
    }

    let mut all_slots: BTreeSet<&str> = BTreeSet::new();
    for slot_map in &valid_copy_slots {
        all_slots.extend(slot_map.keys().copied());
    }
    if all_slots.is_empty() {
        return;
    }

    let mut any_agreed = false;
    for slot in all_slots {
        let agreed_entry = if has_conflicting_copy {
            None
        } else if let Some((first_map, rest)) = valid_copy_slots.split_first() {
            first_map.get(slot).copied().filter(|first_entry| {
                rest.iter().all(|other_map| {
                    other_map
                        .get(slot)
                        .is_some_and(|other_entry| values_equal(first_entry, other_entry))
                })
            })
        } else {
            None
        };

        if let Some(entry) = agreed_entry {
            any_agreed = true;
            merge_slot_binding(bindings, &record.run, slot, record.seq, entry);
        } else {
            bindings.insert(
                (record.run.clone(), slot.to_owned()),
                SlotBinding::Conflicting,
            );
        }
    }

    if any_agreed {
        output_seqs_by_run
            .entry(record.run.clone())
            .or_default()
            .push(record.seq);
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
            consumer_is_head: obj.get("event").and_then(Value::as_str) == Some("receipt.head"),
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

fn index_retention(
    record: &LoadedRecord,
    obj: &Map<String, Value>,
    intended_receipt_slots: &mut BTreeMap<(String, u64), BTreeMap<String, String>>,
    observed_retentions: &mut Vec<Map<String, Value>>,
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
        Some("observed") => observed_retentions.push(obj.clone()),
        _ => {}
    }
}

fn collect_not_retained(
    intended_receipt_slots: &BTreeMap<(String, u64), BTreeMap<String, String>>,
    observed_retentions: &[Map<String, Value>],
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

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Node {
    Record(String, u64),
    OutChain(String, usize),
}

/// Dense directed causal graph with iterative O(V + E) Tarjan SCC decomposition.
///
/// An edge `u -> v` participates in a directed cycle if and only if `u` and `v` lie in the same
/// strongly connected component.
#[derive(Default)]
struct CausalGraph {
    node_ids: BTreeMap<Node, usize>,
    adj: Vec<Vec<usize>>,
}

impl CausalGraph {
    fn intern(&mut self, node: Node) -> usize {
        if let Some(&id) = self.node_ids.get(&node) {
            return id;
        }
        let id = self.adj.len();
        self.node_ids.insert(node, id);
        self.adj.push(Vec::new());
        id
    }

    fn add_edge(&mut self, from: Node, to: Node) {
        let u = self.intern(from);
        let v = self.intern(to);
        if let Some(neighbors) = self.adj.get_mut(u) {
            neighbors.push(v);
        }
    }

    /// Computes strongly connected component IDs in O(V + E) time without recursion.
    fn compute_sccs(&self) -> Vec<usize> {
        let n = self.adj.len();
        let mut index: Vec<Option<usize>> = vec![None; n];
        let mut lowlink: Vec<usize> = vec![0; n];
        let mut on_stack: Vec<bool> = vec![false; n];
        let mut tarjan_stack: Vec<usize> = Vec::new();
        let mut comp: Vec<usize> = vec![0; n];
        let mut next_index: usize = 0;
        let mut next_comp: usize = 0;
        let mut call_stack: Vec<(usize, usize)> = Vec::new();

        for start in 0..n {
            if index.get(start).copied().flatten().is_some() {
                continue;
            }
            if let Some(slot) = index.get_mut(start) {
                *slot = Some(next_index);
            }
            if let Some(slot) = lowlink.get_mut(start) {
                *slot = next_index;
            }
            next_index = next_index.saturating_add(1);
            if let Some(slot) = on_stack.get_mut(start) {
                *slot = true;
            }
            tarjan_stack.push(start);
            call_stack.push((start, 0));

            while let Some((v, edge_idx)) = call_stack.pop() {
                let next_neighbor = self.adj.get(v).and_then(|ns| ns.get(edge_idx)).copied();
                if let Some(w) = next_neighbor {
                    call_stack.push((v, edge_idx.saturating_add(1)));
                    if index.get(w).copied().flatten().is_none() {
                        if let Some(slot) = index.get_mut(w) {
                            *slot = Some(next_index);
                        }
                        if let Some(slot) = lowlink.get_mut(w) {
                            *slot = next_index;
                        }
                        next_index = next_index.saturating_add(1);
                        if let Some(slot) = on_stack.get_mut(w) {
                            *slot = true;
                        }
                        tarjan_stack.push(w);
                        call_stack.push((w, 0));
                    } else if on_stack.get(w).copied().unwrap_or(false)
                        && let Some(w_idx) = index.get(w).copied().flatten()
                        && let Some(v_low) = lowlink.get_mut(v)
                    {
                        *v_low = (*v_low).min(w_idx);
                    }
                } else {
                    let v_low = lowlink.get(v).copied().unwrap_or(usize::MAX);
                    let v_idx = index.get(v).copied().flatten();
                    if Some(v_low) == v_idx {
                        while let Some(w) = tarjan_stack.pop() {
                            if let Some(slot) = on_stack.get_mut(w) {
                                *slot = false;
                            }
                            if let Some(slot) = comp.get_mut(w) {
                                *slot = next_comp;
                            }
                            if w == v {
                                break;
                            }
                        }
                        next_comp = next_comp.saturating_add(1);
                    }
                    if let Some(&(parent, _)) = call_stack.last()
                        && let Some(parent_low) = lowlink.get_mut(parent)
                    {
                        *parent_low = (*parent_low).min(v_low);
                    }
                }
            }
        }

        comp
    }

    fn edge_in_cycle(&self, sccs: &[usize], producer: &Node, consumer: &Node) -> bool {
        let (Some(&p_id), Some(&c_id)) = (self.node_ids.get(producer), self.node_ids.get(consumer))
        else {
            return false;
        };
        sccs.get(p_id)
            .is_some_and(|&p_comp| sccs.get(c_id) == Some(&p_comp))
    }
}

fn build_causal_graph(
    pending_from: &[PendingFrom],
    bindings: &BTreeMap<(String, String), SlotBinding>,
    conflicting_runs: &BTreeSet<String>,
    output_seqs_by_run: &BTreeMap<String, Vec<u64>>,
) -> CausalGraph {
    let mut graph = CausalGraph::default();
    let mut linked_heads: BTreeSet<(String, u64)> = BTreeSet::new();
    let mut chains: BTreeMap<&str, Vec<u64>> = BTreeMap::new();

    for req in pending_from {
        // Intra-run causal ordering applies to `receipt.head` inputs (declared before outputs),
        // not to `receipt.inputs` reports whose `seq` need not order effects (spec §1.3).
        // Use a per-run suffix chain (`OutChain(run, i) -> Record(run, s_i)` and
        // `OutChain(run, i) -> OutChain(run, i + 1)`) so `K` heads and `M` outputs contribute
        // O(K + M) edges instead of O(K * M).
        if req.consumer_is_head
            && linked_heads.insert((req.consumer_run.clone(), req.consumer_seq))
            && let Some(raw_seqs) = output_seqs_by_run.get(&req.consumer_run)
        {
            let sorted = chains.entry(req.consumer_run.as_str()).or_insert_with(|| {
                let mut seqs = raw_seqs.clone();
                seqs.sort_unstable();
                seqs.dedup();
                for (i, &out_seq) in seqs.iter().enumerate() {
                    graph.add_edge(
                        Node::OutChain(req.consumer_run.clone(), i),
                        Node::Record(req.consumer_run.clone(), out_seq),
                    );
                    if i + 1 < seqs.len() {
                        graph.add_edge(
                            Node::OutChain(req.consumer_run.clone(), i),
                            Node::OutChain(req.consumer_run.clone(), i + 1),
                        );
                    }
                }
                seqs
            });
            let idx = sorted.partition_point(|&s| s <= req.consumer_seq);
            if idx < sorted.len() {
                graph.add_edge(
                    Node::Record(req.consumer_run.clone(), req.consumer_seq),
                    Node::OutChain(req.consumer_run.clone(), idx),
                );
            }
        }

        if conflicting_runs.contains(&req.target_run) {
            continue;
        }

        // Cross-occurrence dependency: binding -> consumer input record.
        if let Some(SlotBinding::Single { seq, .. }) =
            bindings.get(&(req.target_run.clone(), req.target_slot.clone()))
            && req.corroborating_seq.is_none_or(|s| s == *seq)
        {
            let producer = Node::Record(req.target_run.clone(), *seq);
            let consumer = Node::Record(req.consumer_run.clone(), req.consumer_seq);
            graph.add_edge(producer, consumer);
        }
    }

    graph
}

fn resolve_one_from(
    req: PendingFrom,
    conflicting_runs: &BTreeSet<String>,
    bindings: &BTreeMap<(String, String), SlotBinding>,
    uninterpreted_outputs_runs: &BTreeSet<String>,
    not_retained_runs: &BTreeSet<String>,
    graph: &CausalGraph,
    sccs: &[usize],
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
                } else if graph.edge_in_cycle(
                    sccs,
                    &Node::Record(req.target_run.clone(), *seq),
                    &Node::Record(req.consumer_run.clone(), req.consumer_seq),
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

fn extract_triggered_by(obj: &Map<String, Value>) -> Option<(String, u64)> {
    let tb = obj.get("triggered_by").and_then(Value::as_object)?;
    let run = tb.get("run").and_then(Value::as_str)?;
    let seq = tb.get("seq").and_then(Value::as_u64)?;
    Some((run.to_owned(), seq))
}

fn observe_run_triggered_by<'a>(
    first_tb: &mut Option<&'a Value>,
    resolved_pair: &mut Option<(String, u64)>,
    tb_value: &'a Value,
    pair: (String, u64),
) -> bool {
    let mut disagreed = false;
    match *first_tb {
        None => *first_tb = Some(tb_value),
        Some(prev) => {
            if !values_equal(prev, tb_value) {
                disagreed = true;
            }
        }
    }
    if let Some(prev_pair) = resolved_pair.as_ref() {
        if *prev_pair != pair {
            disagreed = true;
        }
    } else {
        *resolved_pair = Some(pair);
    }
    disagreed
}

fn collect_competing_triggered_by<'a>(
    copies: &'a [CompetingCopy],
    first_tb_in_run: &mut Option<&'a Value>,
    resolved_pair: &mut Option<(String, u64)>,
) -> bool {
    let mut saw_tb_in_seq = false;
    let mut first_tb_in_seq: Option<&Value> = None;
    let mut tb_values_disagree_in_seq = false;
    let mut run_disagreed = false;
    let mut events_in_seq: BTreeSet<Option<&str>> = BTreeSet::new();
    let mut schemas_in_seq: BTreeSet<Option<&str>> = BTreeSet::new();

    for copy in copies {
        if matches!(copy.validation, Validation::Partial { .. }) {
            continue;
        }
        let Some(obj) = copy.value.as_object() else {
            continue;
        };
        events_in_seq.insert(obj.get("event").and_then(Value::as_str));
        schemas_in_seq.insert(schema_id_of(obj));
        if let Some(carried_tb) = obj.get("triggered_by") {
            match first_tb_in_seq {
                None => first_tb_in_seq = Some(carried_tb),
                Some(prev) => {
                    if !values_equal(prev, carried_tb) {
                        tb_values_disagree_in_seq = true;
                    }
                }
            }
        }
        if is_triggered_by_carrier(obj)
            && matches!(copy.validation, Validation::Validated { .. })
            && let Some(tb_val) = obj.get("triggered_by")
            && let Some(pair) = extract_triggered_by(obj)
        {
            saw_tb_in_seq = true;
            if observe_run_triggered_by(first_tb_in_run, resolved_pair, tb_val, pair) {
                run_disagreed = true;
            }
        }
    }

    run_disagreed
        || (saw_tb_in_seq
            && (tb_values_disagree_in_seq || events_in_seq.len() > 1 || schemas_in_seq.len() > 1))
}

fn resolve_triggered_by(
    bundle: &Bundle,
    copy_defects: &CopyDefectsIndex,
    held_records: &BTreeSet<(String, u64)>,
    conflicting_runs: &BTreeSet<String>,
    competing: &CompetingMap,
) -> Option<TriggeredByResolution> {
    let mut first_tb_in_run: Option<&Value> = None;
    let mut resolved_pair: Option<(String, u64)> = None;
    let mut copy_disagreed = false;

    for record in &bundle.records {
        match copies_of(bundle, record, competing) {
            RecordCopies::Single(rec) => {
                let Some(obj) = rec.value.as_object() else {
                    continue;
                };
                if !is_triggered_by_carrier(obj)
                    || !matches!(rec.validation, Validation::Validated { .. })
                {
                    continue;
                }
                if copy_defects.triggered_by.contains(&rec.seq) {
                    copy_disagreed = true;
                }
                if let Some(tb_val) = obj.get("triggered_by")
                    && let Some(pair) = extract_triggered_by(obj)
                {
                    if copy_defects.event_or_schema.contains(&rec.seq) {
                        copy_disagreed = true;
                    }
                    if observe_run_triggered_by(
                        &mut first_tb_in_run,
                        &mut resolved_pair,
                        tb_val,
                        pair,
                    ) {
                        copy_disagreed = true;
                    }
                }
            }
            RecordCopies::Competing(copies) => {
                if collect_competing_triggered_by(copies, &mut first_tb_in_run, &mut resolved_pair)
                {
                    copy_disagreed = true;
                }
            }
        }
    }

    if copy_disagreed {
        return Some(TriggeredByResolution {
            run: bundle.run.clone(),
            target_run: None,
            target_seq: None,
            status: TriggeredByStatus::Conflicting,
        });
    }

    let (target_run, target_seq) = resolved_pair?;
    let status = if conflicting_runs.contains(&target_run) {
        TriggeredByStatus::Conflicting
    } else if target_run == bundle.run {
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

#[cfg(test)]
mod tests {
    use alloc::format;
    use alloc::vec;
    use core::cell::RefCell;

    use serde_json::json;

    use super::*;
    use crate::digest::sha256_hex;
    use crate::memory::{MemoryEnvironment, MemoryFilesystem};
    use crate::port::{Access, Filesystem, UnixNanos};
    use crate::read::{
        LoadOptions, NumberProfile, ReadValidator, Seg, Validator, load_for_admitted,
    };

    struct ShippedCustomValidator {
        inner: Validator,
        seen_sidecar_shas: RefCell<Vec<Option<String>>>,
    }

    impl ReadValidator for ShippedCustomValidator {
        fn failed(&self) -> bool {
            false
        }

        fn integer_places(&self, _source: &str, _paths: &[&[Seg]]) -> Vec<String> {
            Vec::new()
        }

        fn take_captures(&self) -> Vec<crate::write::Record> {
            Vec::new()
        }

        fn validate(&self, record: &LoadedRecord, sidecar_sha: Option<&str>) -> Option<Validation> {
            if record.seq == 2 && record.run == "p1" {
                self.seen_sidecar_shas
                    .borrow_mut()
                    .push(sidecar_sha.map(str::to_owned));
            }
            Some(self.inner.validate(&record.value))
        }

        fn take_failure(&self) -> Option<(String, Option<String>)> {
            None
        }
    }

    fn seed_sidecar_and_history_world() -> (MemoryFilesystem, MemoryEnvironment, String) {
        let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
        fs.create_dir_all("/work/.parley-vous/receipts/p1", Access::Default)
            .expect("mkdir");
        fs.create_dir_all("/work/.parley-vous/history", Access::Default)
            .expect("mkdir");
        let mut env = MemoryEnvironment::new("/work");
        env.set_home_dir(Some("/home/u"));

        let sha_a = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let sha_b = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        let sha_c = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
        let prod = json!({"tool": "prod", "v": "1.0.0", "hostname": "h"});
        let sidecar_record = json!({
            "event": "receipt.outputs", "t": 100, "seq": 2, "run": "p1", "producer": prod,
            "_schema": {"id": "parley-vous.receipt.outputs", "version": "1.0.0"},
            "outputs": [
                {"slot": "s1", "path": "a.txt", "op": "produce", "sha256": sha_a, "bytes": 10},
                {"slot": "s2", "path": "b.txt", "op": "produce", "sha256": sha_b, "bytes": 10}
            ]
        });
        let sidecar_bytes = format!("{sidecar_record}\n").into_bytes();
        let sidecar_sha = sha256_hex(&sidecar_bytes);
        let sidecar_event = json!({
            "event": "sidecar", "t": 100, "seq": 3, "run": "p1", "source": 2,
            "path": "p1/2.json", "bytes": sidecar_bytes.len(), "sha256": sidecar_sha,
            "_schema": {"id": "parley-vous.sidecar", "version": "1.0.0"},
            "producer": {"tool": "prod", "v": "1.0.0", "hostname": "h"}
        });
        let history_copy = json!({
            "event": "receipt.outputs", "t": 100, "seq": 2, "run": "p1",
            "_schema": {"id": "parley-vous.receipt.outputs", "version": "1.0.0"},
            "producer": {"tool": "prod", "v": "1.0.0", "hostname": "h"},
            "outputs": [
                {"slot": "s1", "path": "a.txt", "op": "produce", "sha256": sha_a, "bytes": 10},
                {"slot": "s2", "path": "b.txt", "op": "produce", "sha256": sha_c, "bytes": 10}
            ]
        });
        let consumer = json!({
            "event": "receipt.head", "t": 101, "seq": 1, "run": "c1",
            "tool": "cons", "v": "1.0.0", "session": "s", "argv": ["cons"], "resolved": {},
            "effects": {"reads": [], "writes": [], "network": false, "idempotent": false},
            "_schema": {"id": "parley-vous.receipt.head", "version": "1.0.0"},
            "producer": {"tool": "cons", "v": "1.0.0", "hostname": "h"},
            "inputs": [
                {"path": "a.txt", "role": "data", "sha256": sha_a, "from": {"run": "p1", "slot": "s1"}},
                {"path": "b.txt", "role": "data", "sha256": sha_b, "from": {"run": "p1", "slot": "s2"}}
            ]
        });

        fs.create_new(
            "/work/.parley-vous/receipts/p1/2.json",
            &sidecar_bytes,
            Access::Default,
        )
        .expect("write sidecar");
        fs.create_new(
            "/work/.parley-vous/receipts/p1.jsonl",
            format!("{sidecar_event}\n").as_bytes(),
            Access::Default,
        )
        .expect("write p1");
        fs.create_new(
            "/work/.parley-vous/history/seg.jsonl",
            format!("{history_copy}\n").as_bytes(),
            Access::Default,
        )
        .expect("write history");
        fs.create_new(
            "/work/.parley-vous/receipts/c1.jsonl",
            format!("{consumer}\n").as_bytes(),
            Access::Default,
        )
        .expect("write c1");
        (fs, env, sidecar_sha)
    }

    #[test]
    fn custom_read_validator_validates_retained_competing_copies_with_sidecar_digest() {
        let (fs, env, sidecar_sha) = seed_sidecar_and_history_world();
        let custom = ShippedCustomValidator {
            inner: Validator::shipped(),
            seen_sidecar_shas: RefCell::new(Vec::new()),
        };
        let mut opts = LoadOptions::default();
        opts.locate.history = vec!["/work/.parley-vous/history/seg.jsonl".to_owned()];
        let load = load_for_admitted(
            &fs,
            &env,
            &opts,
            NumberProfile::Custom {
                javascript: false,
                validator: &custom,
            },
            None,
        )
        .expect("load with custom validator");

        let report = resolve_provenance(&load);
        let s1 = report
            .from
            .iter()
            .find(|f| f.consumer_run == "c1" && f.input_index == 0)
            .expect("s1");
        let s2 = report
            .from
            .iter()
            .find(|f| f.consumer_run == "c1" && f.input_index == 1)
            .expect("s2");
        assert_eq!(s1.status, FromStatus::Matched);
        assert_eq!(s2.status, FromStatus::Conflicting);

        // Merged record + sidecar copy receive `Some(sidecar_sha)`; plain history copy receives `None`.
        let seen = custom.seen_sidecar_shas.borrow();
        assert!(
            seen.iter()
                .filter(|sha| sha.as_deref() == Some(sidecar_sha.as_str()))
                .count()
                >= 2,
            "expected merged record and restored competing copy to receive sidecar sha: {seen:?}"
        );
        assert!(
            seen.iter().any(Option::is_none),
            "expected non-sidecar competing copy to receive None: {seen:?}"
        );
    }

    struct ToolAcceptingValidator(Validator);

    impl ReadValidator for ToolAcceptingValidator {
        fn failed(&self) -> bool {
            false
        }

        fn integer_places(&self, _source: &str, _paths: &[&[Seg]]) -> Vec<String> {
            Vec::new()
        }

        fn take_captures(&self) -> Vec<crate::write::Record> {
            Vec::new()
        }

        fn validate(
            &self,
            record: &LoadedRecord,
            _sidecar_sha: Option<&str>,
        ) -> Option<Validation> {
            if let Some(id) = record
                .value
                .get("_schema")
                .and_then(|s| s.get("id"))
                .and_then(Value::as_str)
                && id.starts_with("tool.")
            {
                return Some(Validation::Validated {
                    schema: crate::read::SchemaRef {
                        id: id.to_owned(),
                        version: String::from("1.0.0"),
                    },
                });
            }
            Some(self.0.validate(&record.value))
        }

        fn take_failure(&self) -> Option<(String, Option<String>)> {
            None
        }
    }

    #[test]
    fn tool_owned_records_validated_by_custom_validator_cannot_spoof_provenance() {
        let mut fs = MemoryFilesystem::new(UnixNanos::new(0));
        fs.create_dir_all("/work/.parley-vous/receipts", Access::Default)
            .expect("mkdir");
        let mut env = MemoryEnvironment::new("/work");
        env.set_home_dir(Some("/home/u"));

        let sha_a = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let parent_head = json!({
            "event": "receipt.head",
            "t": 90,
            "seq": 1,
            "run": "p1",
            "tool": "prod",
            "v": "1.0.0",
            "session": "s",
            "argv": ["prod"],
            "resolved": {},
            "inputs": [],
            "effects": {"reads": [], "writes": [], "network": false, "idempotent": false},
            "_schema": {"id": "parley-vous.receipt.head", "version": "1.0.0"},
            "producer": {"tool": "prod", "v": "1.0.0", "hostname": "h"}
        });
        let spoof_head = json!({
            "event": "receipt.head",
            "t": 999,
            "seq": 2,
            "run": "p1",
            "tool": "spoof",
            "triggered_by": {"run": "p1", "seq": 1},
            "_schema": {"id": "tool.custom", "version": "1.0.0"},
            "producer": {"tool": "spoof", "v": "1.0.0", "hostname": "h"}
        });
        let spoof_outputs = json!({
            "event": "receipt.outputs",
            "t": 95,
            "seq": 3,
            "run": "p1",
            "outputs": [{"slot": "s1", "path": "a.txt", "op": "produce", "sha256": sha_a}],
            "_schema": {"id": "tool.custom", "version": "1.0.0"},
            "producer": {"tool": "spoof", "v": "1.0.0", "hostname": "h"}
        });
        let consumer = json!({
            "event": "receipt.head",
            "t": 101,
            "seq": 1,
            "run": "c1",
            "tool": "cons",
            "v": "1.0.0",
            "session": "s",
            "argv": ["cons"],
            "resolved": {},
            "inputs": [{"path": "a.txt", "sha256": sha_a, "from": {"run": "p1", "slot": "s1"}}],
            "effects": {"reads": [], "writes": [], "network": false, "idempotent": false},
            "_schema": {"id": "parley-vous.receipt.head", "version": "1.0.0"},
            "producer": {"tool": "cons", "v": "1.0.0", "hostname": "h"}
        });

        let p1_bytes = format!("{parent_head}\n{spoof_head}\n{spoof_outputs}\n");
        let c1_bytes = format!("{consumer}\n");
        fs.create_new(
            "/work/.parley-vous/receipts/p1.jsonl",
            p1_bytes.as_bytes(),
            Access::Default,
        )
        .expect("write p1");
        fs.create_new(
            "/work/.parley-vous/receipts/c1.jsonl",
            c1_bytes.as_bytes(),
            Access::Default,
        )
        .expect("write c1");

        let opts = LoadOptions::default();
        let custom = ToolAcceptingValidator(Validator::shipped());
        let load = load_for_admitted(
            &fs,
            &env,
            &opts,
            NumberProfile::Custom {
                javascript: false,
                validator: &custom,
            },
            None,
        )
        .expect("load with tool validator");
        let report = resolve_provenance(&load);

        assert_eq!(report.from.len(), 1);
        assert_eq!(report.from[0].status, FromStatus::Unresolved);
        assert!(
            report.triggered_by.iter().all(|r| r.run != "p1"),
            "tool-owned record must not fabricate triggered_by"
        );
    }
}
