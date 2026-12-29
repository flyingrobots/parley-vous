//! This module owns table-driven coverage, validation, and loss accounting for `parley-vous.lens`
//! (RFC 0001 contracts Tables 2, 3, 3a-i to 3a-iii, 3a-v, and the drill-down rule after Table
//! 3a-iv).
//!
//! It is pure: it inspects a loaded store, a window, or drill-down outcomes and emits the exact
//! ledger entries, `coverage`, `validation`, and `loss.bound` values the contracts require.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::Map;

use super::authority::AdmittedSources;
use super::bundle::LoadedRecord;
use super::defect::DefectCode;
use super::load::Load;
use super::open::OpenOutcomeKind;
use super::validate::Validation;
use crate::messages::{
    Authority, Lens, LensCoverage, LensCoverageExamined, LensCoverageInventory, LensEvidenceSource,
    LensEvidenceStable, LensLossBound, LensValidation, LensWindow, LossEntry, QueryWindow,
};

/// What a [`DefectCode`] becomes in the lens's accounting (contracts Table 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefectDisposition {
    /// Adds to `loss.by` with the given `kind` and `unit` (quantity `exact`).
    Loss {
        /// Reserved-open loss kind.
        kind: &'static str,
        /// Reserved-open loss unit.
        unit: &'static str,
    },
    /// No loss entry: an authorized source could not be enumerated, so `coverage.inventory` is
    /// `unknown` (Table 3 caption).
    InventoryUnknown,
    /// No loss entry: the record was obtained and read, and counts in `validation.unvalidated`
    /// (Table 3 last row, Table 2).
    ValidationUnvalidated,
}

/// Maps every [`DefectCode`] to its contracts Table 3 disposition.
///
/// Exhaustive without a wildcard so a new defect code cannot bypass the table silently.
#[must_use]
pub const fn defect_disposition(code: DefectCode) -> DefectDisposition {
    match code {
        DefectCode::ReceiptUnreadable => DefectDisposition::Loss {
            kind: "unavailable",
            unit: "receipt",
        },
        DefectCode::HistoryUnreadable => DefectDisposition::Loss {
            kind: "unavailable",
            unit: "segment",
        },
        DefectCode::LocationUnreadable | DefectCode::StateBaseUnavailable => {
            DefectDisposition::InventoryUnknown
        }
        DefectCode::SidecarMissing
        | DefectCode::SidecarUnreadable
        | DefectCode::SidecarNumberUnrepresentable => DefectDisposition::Loss {
            kind: "unavailable",
            unit: "sidecar",
        },
        DefectCode::SidecarDigestMismatch
        | DefectCode::SidecarBytesMismatch
        | DefectCode::SidecarEscapesBundle
        | DefectCode::SidecarUnparseable
        | DefectCode::SidecarWrongRecord => DefectDisposition::Loss {
            kind: "invalid",
            unit: "sidecar",
        },
        DefectCode::NumberUnrepresentable | DefectCode::BeyondReaderLimit => {
            DefectDisposition::Loss {
                kind: "unavailable",
                unit: "line",
            }
        }
        DefectCode::Quarantined
        | DefectCode::Blank
        | DefectCode::NoEnvelope
        | DefectCode::Unterminated => DefectDisposition::Loss {
            kind: "invalid",
            unit: "line",
        },
        DefectCode::RecordInvalid => DefectDisposition::Loss {
            kind: "invalid",
            unit: "record",
        },
        DefectCode::CopiesDisagree | DefectCode::CopiesProjectedDisagree => {
            DefectDisposition::Loss {
                kind: "conflicting",
                unit: "record",
            }
        }
        DefectCode::RecordUnknownPair | DefectCode::RecordUndecided => {
            DefectDisposition::ValidationUnvalidated
        }
    }
}

/// The three groups of contracts Table 3a-i.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryGroup {
    /// A unit in scope was not obtained, could not be used, or was blocked by policy.
    NotExamined,
    /// The unit was examined; the answer names less than was examined.
    ExaminedCoarser,
    /// `unknown`, or any kind this reader does not know.
    NotClassified,
}

/// Classifies a `loss.by[].kind` under contracts Table 3a-i.
#[must_use]
pub fn entry_group(kind: &str) -> EntryGroup {
    match kind {
        "unavailable" | "invalid" | "conflicting" | "not_retained" | "not_permitted" => {
            EntryGroup::NotExamined
        }
        "budget" | "folded" | "filtered" | "redacted" => EntryGroup::ExaminedCoarser,
        _ => EntryGroup::NotClassified,
    }
}

/// Computes `coverage.examined` by contracts Table 3a-ii (first row that applies).
#[must_use]
pub fn compute_examined(
    inventory: LensCoverageInventory,
    entries: &[LossEntry],
) -> LensCoverageExamined {
    if inventory == LensCoverageInventory::Unknown {
        return LensCoverageExamined::Unknown;
    }
    let mut has_not_classified = false;
    for entry in entries {
        match entry_group(&entry.kind) {
            EntryGroup::NotExamined => return LensCoverageExamined::Partial,
            EntryGroup::NotClassified => has_not_classified = true,
            EntryGroup::ExaminedCoarser => {}
        }
    }
    if has_not_classified {
        LensCoverageExamined::Unknown
    } else {
        LensCoverageExamined::Whole
    }
}

/// Computes `loss.bound` by contracts Table 3a-iii (first row that applies).
#[must_use]
pub fn compute_loss_bound(
    inventory: LensCoverageInventory,
    entries: &[LossEntry],
) -> LensLossBound {
    if inventory == LensCoverageInventory::Unknown {
        return LensLossBound::Unknown;
    }
    if entries.iter().any(|e| e.quantity != "exact") {
        return LensLossBound::Unknown;
    }
    if entries.is_empty() {
        LensLossBound::NoneInScope
    } else {
        LensLossBound::CountOnly
    }
}

/// What a consumer reads from a lens under contracts Table 3a-v, without rewriting the line or
/// declaring it invalid (Table 1d).
///
/// Carries the claim's coordinates required by ruling U4 (`coverage.scope`, `coverage.basis`,
/// `evidence.stable`, `evidence.sources`, `window`, `authority`, and `validation.unvalidated`
/// when it is not `0`).
#[derive(Debug, Clone, PartialEq)]
pub struct ConsumerReading {
    /// `coverage.scope` as the lens states it.
    pub scope: String,
    /// `coverage.basis` as the lens states it.
    pub basis: String,
    /// `coverage.inventory` as the consumer reads it.
    pub inventory: LensCoverageInventory,
    /// `coverage.examined` as the consumer reads it.
    pub examined: LensCoverageExamined,
    /// `loss.bound` as the consumer reads it.
    pub bound: LensLossBound,
    /// `evidence.stable` as the lens states it.
    pub stable: LensEvidenceStable,
    /// `evidence.sources` as the lens states them.
    pub sources: Vec<LensEvidenceSource>,
    /// `window` (`axis`, `from`, `to`) as the lens states it.
    pub window: LensWindow,
    /// `authority` as the lens states it.
    pub authority: Authority,
    /// `validation.unvalidated` when it is not `0`; `None` when `0` (ruling U4).
    pub unvalidated: Option<i64>,
}

/// Reads a lens's `coverage.inventory`, `coverage.examined`, and `loss.bound` using contracts
/// Table 3a-v fallbacks for values this reader does not know, carrying the claim's coordinates
/// required by ruling U4.
#[must_use]
pub fn consumer_reading(lens: &Lens) -> ConsumerReading {
    let unvalidated = (lens.validation.unvalidated != 0).then_some(lens.validation.unvalidated);
    let known_scope = matches!(lens.coverage.scope.as_str(), "window" | "records");
    let known_basis = lens.coverage.basis == "listing";
    if !known_scope || !known_basis {
        return ConsumerReading {
            scope: lens.coverage.scope.clone(),
            basis: lens.coverage.basis.clone(),
            inventory: LensCoverageInventory::Unknown,
            examined: LensCoverageExamined::Unknown,
            bound: LensLossBound::Unknown,
            stable: lens.evidence.stable,
            sources: lens.evidence.sources.clone(),
            window: lens.window.clone(),
            authority: lens.authority.clone(),
            unvalidated,
        };
    }
    let inventory = lens.coverage.inventory;
    if lens.window.axis != "writer_t" {
        return ConsumerReading {
            scope: lens.coverage.scope.clone(),
            basis: lens.coverage.basis.clone(),
            inventory,
            examined: LensCoverageExamined::Unknown,
            bound: LensLossBound::Unknown,
            stable: lens.evidence.stable,
            sources: lens.evidence.sources.clone(),
            window: lens.window.clone(),
            authority: lens.authority.clone(),
            unvalidated,
        };
    }
    ConsumerReading {
        scope: lens.coverage.scope.clone(),
        basis: lens.coverage.basis.clone(),
        inventory,
        examined: compute_examined(inventory, &lens.loss.by),
        bound: compute_loss_bound(inventory, &lens.loss.by),
        stable: lens.evidence.stable,
        sources: lens.evidence.sources.clone(),
        window: lens.window.clone(),
        authority: lens.authority.clone(),
        unvalidated,
    }
}

/// The complete ledger produced for a lens by [`LoadAccounting::finish`].
#[derive(Debug, Clone, PartialEq)]
pub struct LensLedger {
    /// `coverage` block (`scope`, `basis`, `inventory`, `examined`).
    pub coverage: LensCoverage,
    /// `validation` block (`unvalidated`).
    pub validation: LensValidation,
    /// `loss.bound`.
    pub bound: LensLossBound,
    /// `loss.by`, ordered deterministically by `(kind, unit)`.
    pub by: Vec<LossEntry>,
}

/// Load-stage coverage, validation, and loss accounting before budget/fold cuts are applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadAccounting {
    /// Whether every authorized source was enumerated without error.
    pub inventory: LensCoverageInventory,
    /// Distinct `(run, seq)` occurrences in scope carrying a protocol id that were left partial
    /// under spec §4.5.
    pub unvalidated: usize,
    /// Exact defect counts keyed by `(kind, unit)`.
    pub defect_counts: BTreeMap<(&'static str, &'static str), u64>,
    /// Whether the effective policy withholds runs (contracts Table 3d row 6).
    /// When `true`, [`LoadAccounting::finish`] emits the fixed Table 3a-iv row 4 marker
    /// (`kind: "unknown"`, `unit: "run"`, `quantity: "unknown"`, no count) in every answer.
    pub withholds_runs: bool,
}

impl LoadAccounting {
    /// Minimal accounting from the legacy `DigestSpec::unread` boolean when no [`Load`] is held.
    #[must_use]
    pub fn from_unread(unread: bool) -> Self {
        Self {
            inventory: if unread {
                LensCoverageInventory::Unknown
            } else {
                LensCoverageInventory::Established
            },
            unvalidated: 0,
            defect_counts: BTreeMap::new(),
            withholds_runs: false,
        }
    }

    /// Computes `coverage`, `validation`, `loss.bound`, and `loss.by` for a window whose fold left
    /// `folded` out and whose total omitted count (fold + budget) is `excluded`.
    #[must_use]
    pub fn finish(&self, excluded: usize, folded: usize) -> LensLedger {
        let mut counts = self.defect_counts.clone();
        if folded > 0 {
            add_count(&mut counts, ("folded", "record"), to_u64(folded));
        }
        let budget_cut = excluded.saturating_sub(folded);
        if budget_cut > 0 {
            add_count(&mut counts, ("budget", "record"), to_u64(budget_cut));
        }
        let mut by = loss_entries_from_counts(counts);
        if self.withholds_runs {
            by.push(withheld_runs_marker());
            by.sort_by(|a, b| {
                (a.kind.as_str(), a.unit.as_str()).cmp(&(b.kind.as_str(), b.unit.as_str()))
            });
        }
        let examined = compute_examined(self.inventory, &by);
        let bound = compute_loss_bound(self.inventory, &by);
        LensLedger {
            coverage: LensCoverage {
                scope: String::from("window"),
                basis: String::from("listing"),
                inventory: self.inventory,
                examined,
                extra: Map::new(),
            },
            validation: LensValidation {
                unvalidated: to_i64(self.unvalidated),
                extra: Map::new(),
            },
            bound,
            by,
        }
    }
}

/// Computes load-stage coverage, validation, and loss accounting from `load` for `window`,
/// excluding `own_run`.
///
/// Deduplicates defects that [`load_receipts_authorized`](super::load_receipts_authorized) retains in both
/// `Load::defects` / `Load::quarantined` and `Bundle::defects`.
#[must_use]
pub fn account_load(load: &Load, own_run: &str, window: &QueryWindow) -> LoadAccounting {
    account_load_admitted(load, own_run, window, None)
}

/// Computes load-stage coverage, validation, and loss accounting under `admitted`, enforcing
/// contracts Table 3d rows 3, 4, and 6 through the single admission boundary
/// [`AdmittedSources::is_run_withheld`].
#[must_use]
pub fn account_load_admitted(
    load: &Load,
    own_run: &str,
    window: &QueryWindow,
    admitted: Option<&AdmittedSources>,
) -> LoadAccounting {
    let withholds_runs = admitted.is_some_and(AdmittedSources::withholds_runs);
    let mut inventory = LensCoverageInventory::Established;
    let mut defect_counts: BTreeMap<(&'static str, &'static str), u64> = BTreeMap::new();

    // Load-level defects (location failures and unreadable receipts/history segments).
    for defect in &load.defects {
        if admitted.is_some_and(|a| a.is_defect_withheld(defect)) {
            continue;
        }
        match defect_disposition(defect.code) {
            DefectDisposition::InventoryUnknown => {
                inventory = LensCoverageInventory::Unknown;
            }
            DefectDisposition::Loss { kind, unit } => {
                add_count(&mut defect_counts, (kind, unit), 1);
            }
            DefectDisposition::ValidationUnvalidated => {}
        }
    }

    // Line-level defects (quarantined, blank, no_envelope, unterminated, held-back).
    for defect in &load.quarantined {
        if admitted.is_some_and(|a| a.is_defect_withheld(defect)) {
            continue;
        }
        if let DefectDisposition::Loss { kind, unit } = defect_disposition(defect.code) {
            add_count(&mut defect_counts, (kind, unit), 1);
        }
    }

    // Bundle-level defects that are NOT copies of `load.defects` or `load.quarantined`:
    // sidecar defects, copy disagreements, and record validation failures.
    for bundle in &load.bundles {
        if bundle.run == own_run || admitted.is_some_and(|a| a.is_run_withheld(&bundle.run)) {
            continue;
        }
        for defect in &bundle.defects {
            if admitted.is_some_and(|a| a.is_defect_withheld(defect)) {
                continue;
            }
            if matches!(
                defect.code,
                DefectCode::ReceiptUnreadable
                    | DefectCode::HistoryUnreadable
                    | DefectCode::LocationUnreadable
                    | DefectCode::StateBaseUnavailable
                    | DefectCode::Quarantined
                    | DefectCode::Blank
                    | DefectCode::NoEnvelope
                    | DefectCode::Unterminated
                    | DefectCode::BeyondReaderLimit
                    | DefectCode::NumberUnrepresentable
            ) {
                continue;
            }
            if let DefectDisposition::Loss { kind, unit } = defect_disposition(defect.code) {
                add_count(&mut defect_counts, (kind, unit), 1);
            }
        }
    }

    let from = window.from.and_then(|v| u64::try_from(v).ok()).unwrap_or(0);
    let to = window.to.and_then(|v| u64::try_from(v).ok()).unwrap_or(0);
    let mut unvalidated_occurrences: BTreeSet<(&str, u64)> = BTreeSet::new();
    for record in load.bundles.iter().flat_map(|b| b.records.iter()) {
        if record.run == own_run || admitted.is_some_and(|a| a.is_run_withheld(&record.run)) {
            continue;
        }
        let Some(t) = record.t else {
            // Table 3: a record with no usable `t` is `invalid`, unit `record`, unless already
            // counted as `record.invalid`.
            if !matches!(record.validation, Validation::Invalid { .. }) {
                add_count(&mut defect_counts, ("invalid", "record"), 1);
            }
            continue;
        };
        if !(from..=to).contains(&t) {
            continue;
        }
        if matches!(record.validation, Validation::Partial { .. }) && is_protocol_record(record) {
            unvalidated_occurrences.insert((record.run.as_str(), record.seq));
        }
    }

    LoadAccounting {
        inventory,
        unvalidated: unvalidated_occurrences.len(),
        defect_counts,
        withholds_runs,
    }
}

/// Maps drill-down outcomes under `coverage.scope: "records"` to `loss.by` entries
/// (contracts drill-down paragraph after Table 3a-iv).
///
/// `over_budget` maps to `unavailable` (unit `record`), never `budget`.
#[must_use]
pub fn drilldown_loss_entries(outcomes: &[OpenOutcomeKind]) -> Vec<LossEntry> {
    let mut counts: BTreeMap<(&'static str, &'static str), u64> = BTreeMap::new();
    for outcome in outcomes {
        let entry = match outcome {
            OpenOutcomeKind::Opened => None,
            OpenOutcomeKind::OverBudget
            | OpenOutcomeKind::RunNotFound
            | OpenOutcomeKind::SeqNotFound => Some(("unavailable", "record")),
            OpenOutcomeKind::SidecarUnavailable => Some(("unavailable", "sidecar")),
        };
        if let Some(key) = entry {
            add_count(&mut counts, key, 1);
        }
    }
    loss_entries_from_counts(counts)
}

/// Computes `coverage`, `validation`, `loss.bound`, and `loss.by` for a drill-down over
/// `coverage.scope: "records"`.
#[must_use]
pub fn drilldown_ledger(
    inventory: LensCoverageInventory,
    outcomes: &[OpenOutcomeKind],
) -> LensLedger {
    drilldown_ledger_admitted(inventory, outcomes, None)
}

/// Computes `coverage`, `validation`, `loss.bound`, and `loss.by` for a drill-down under
/// `admitted`, emitting the Table 3d row 6 marker when the policy withholds runs.
#[must_use]
pub fn drilldown_ledger_admitted(
    inventory: LensCoverageInventory,
    outcomes: &[OpenOutcomeKind],
    admitted: Option<&AdmittedSources>,
) -> LensLedger {
    let mut by = drilldown_loss_entries(outcomes);
    if admitted.is_some_and(AdmittedSources::withholds_runs) {
        by.push(withheld_runs_marker());
        by.sort_by(|a, b| {
            (a.kind.as_str(), a.unit.as_str()).cmp(&(b.kind.as_str(), b.unit.as_str()))
        });
    }
    let examined = compute_examined(inventory, &by);
    let bound = compute_loss_bound(inventory, &by);
    LensLedger {
        coverage: LensCoverage {
            scope: String::from("records"),
            basis: String::from("listing"),
            inventory,
            examined,
            extra: Map::new(),
        },
        validation: LensValidation {
            unvalidated: 0,
            extra: Map::new(),
        },
        bound,
        by,
    }
}

/// The fixed Table 3a-iv row 4 / Table 3d row 6 marker for a policy that withholds runs.
///
/// Carries no count and asserts no affected unit; its presence ensures `coverage.examined` is
/// never `whole` and `loss.bound` is never `none_in_scope`.
fn withheld_runs_marker() -> LossEntry {
    LossEntry {
        kind: String::from("unknown"),
        unit: String::from("run"),
        quantity: String::from("unknown"),
        count: None,
        extra: Map::new(),
    }
}

fn is_protocol_record(record: &LoadedRecord) -> bool {
    record
        .value
        .get("_schema")
        .and_then(|s| s.get("id"))
        .and_then(serde_json::Value::as_str)
        .is_some_and(|id| id.starts_with("parley-vous."))
}

fn add_count(
    counts: &mut BTreeMap<(&'static str, &'static str), u64>,
    key: (&'static str, &'static str),
    delta: u64,
) {
    let entry = counts.entry(key).or_insert(0);
    *entry = entry.saturating_add(delta);
}

fn loss_entries_from_counts(counts: BTreeMap<(&'static str, &'static str), u64>) -> Vec<LossEntry> {
    counts
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|((kind, unit), count)| LossEntry {
            kind: String::from(kind),
            unit: String::from(unit),
            quantity: String::from("exact"),
            count: Some(i64::try_from(count).unwrap_or(i64::MAX)),
            extra: Map::new(),
        })
        .collect()
}

fn to_u64(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

fn to_i64(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}
