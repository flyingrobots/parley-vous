//! The reuse ruling of a bundle (spec §2.3, §5.3, §5.4) and the opening of one record with it.

use alloc::string::ToString;
use alloc::vec::Vec;

use serde_json::Value;

use super::bounds::MAX_INTEGER;
use super::bundle::{Bundle, LoadedRecord, SidecarResolution, SidecarState};
use super::defect::{Defect, DefectCode};
use super::fold::{InvPair, invocation_pair_state};
use super::load::Load;
use super::validate::Validation;
use crate::number::value_key;

/// Why a bundle is unavailable for reuse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReuseReason {
    /// A sidecar is not intact (its state).
    Sidecar(SidecarState),
    /// No newline-terminated `end`: nothing establishes termination.
    NoEnd,
    /// The `end` states a status other than exactly zero.
    StatusNonzero,
    /// The receipt carries `redacted` (§5.3).
    Redacted,
    /// More than one `end` record: the termination is not one event.
    EndMultiple,
    /// The `end` was not verified against its schema: no schema reference, an unknown pair or
    /// version, or an undecided keyword.
    EndUnverified,
    /// A record has a higher `seq` than the `end`: the end is not the run's last record (§3.3).
    EndNotLast,
    /// The `end` does not state `redacted: false`: absent, `null` or not a boolean.
    RedactionUnstated,
    /// An invocation-pair carrier breaks the line-level rule (missing `inv_derivation`, missing
    /// `inv`, or empty/non-string member): the run's `inv` is not established (contracts Table 5).
    InvPairUnestablished,
    /// Two invocation-pair carriers of the same run disagree on `inv` or `inv_derivation`: the
    /// run's `inv` is not established (contracts Table 5).
    InvPairConflict,
    /// A line, a file or a record of the run is missing, malformed or in conflict in what was
    /// read: the defect's code.
    Defect(DefectCode),
}

impl ReuseReason {
    /// The reason as the reader's answers state it.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sidecar(state) => state.reason(),
            Self::NoEnd => "receipt.no_end",
            Self::StatusNonzero => "end.status_nonzero",
            Self::Redacted => "receipt.redacted",
            Self::EndMultiple => "end.multiple",
            Self::EndUnverified => "end.unverified",
            Self::EndNotLast => "end.not_last",
            Self::RedactionUnstated => "end.redaction_unstated",
            Self::InvPairUnestablished => "inv.unestablished",
            Self::InvPairConflict => "inv.conflict",
            Self::Defect(code) => code.as_str(),
        }
    }
}

/// Whether anything rules reuse out.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReuseEligibility {
    /// Something rules reuse out.
    pub unavailable: bool,
    /// What, once each, in the order found.
    pub reasons: Vec<ReuseReason>,
}

/// What a bundle says about its run as a whole.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Ruling {
    /// A newline-terminated `end` was read.
    pub terminated: bool,
    /// `end.status` when a plain integer in range.
    pub status: Option<u64>,
    /// The receipt is partial (§3.3, §5.3).
    pub redacted: bool,
    /// The reuse ruling.
    pub reuse: ReuseEligibility,
}

/// The answer to asking a load for one `(run, seq)`.
#[derive(Debug, Clone, PartialEq)]
pub enum Lookup<'a> {
    /// The record, whole, with its bundle's ruling.
    Opened {
        /// The record.
        record: &'a LoadedRecord,
        /// The ruling of its bundle.
        ruling: Ruling,
    },
    /// No bundle of that run.
    RunNotFound,
    /// The run has no such record.
    SeqNotFound {
        /// The line this reader held back at that `seq`, when there is one.
        held_back: Option<&'a Defect>,
    },
    /// The record is stored in a sidecar that cannot be used.
    SidecarUnavailable {
        /// What was found of it.
        sidecar: &'a SidecarResolution,
        /// The ruling of its bundle.
        ruling: Ruling,
    },
}

impl Bundle {
    /// What this bundle says about its run as a whole.
    pub fn ruling(&self) -> Ruling {
        Ruling {
            terminated: self.terminated,
            status: self.status,
            redacted: self.redacted,
            reuse: self.reuse.clone(),
        }
    }
}

impl Load {
    /// One record by `(run, seq)`, with its bundle's ruling. A record whose bundle is unavailable
    /// for reuse still opens: the `error` of a failed run is often the record a reader most
    /// needs, and the ruling travels with it instead.
    pub fn lookup(&self, run: &str, seq: u64) -> Lookup<'_> {
        let Some(bundle) = self.bundles.iter().find(|b| b.run == run) else {
            // A run known only by a line this reader held back has no bundle, and its line is
            // still found by its place.
            return if self.held_back_line(run, None).is_some() {
                Lookup::SeqNotFound {
                    held_back: self.held_back_line(run, Some(seq)),
                }
            } else {
                Lookup::RunNotFound
            };
        };
        if let Some(record) = bundle.records.iter().find(|r| r.seq == seq) {
            return Lookup::Opened {
                record,
                ruling: bundle.ruling(),
            };
        }
        if let Some(sidecar) = bundle
            .sidecars
            .iter()
            .find(|s| s.source == Some(seq) && s.state != SidecarState::Intact)
        {
            return Lookup::SidecarUnavailable {
                sidecar,
                ruling: bundle.ruling(),
            };
        }
        Lookup::SeqNotFound {
            held_back: bundle
                .defects
                .iter()
                .find(|d| d.code.is_held_back() && d.seq == Some(seq)),
        }
    }
}

impl Load {
    fn held_back_line(&self, run: &str, seq: Option<u64>) -> Option<&Defect> {
        self.quarantined.iter().find(|d| {
            d.code.is_held_back()
                && d.run.as_deref() == Some(run)
                && (seq.is_none() || d.seq == seq)
        })
    }

    /// The reuse ruling of a run: its bundle's, or, for a run known only by a line this reader
    /// held back (so with no bundle), unavailable for that reason: a load never lets such a run
    /// look reusable. `None` for a run this load knows nothing of.
    pub fn reuse_of(&self, run: &str) -> Option<ReuseEligibility> {
        if let Some(bundle) = self.bundles.iter().find(|b| b.run == run) {
            return Some(bundle.reuse.clone());
        }
        self.held_back_line(run, None).map(|d| ReuseEligibility {
            unavailable: true,
            reasons: alloc::vec![ReuseReason::Defect(d.code)],
        })
    }
}

/// Whether the `status` of an `end` is exactly zero, whatever its spelling: a number, decided by
/// its value and never by a double. Anything else (absent, a string, `null`, any other number)
/// is not a successful outcome.
fn is_success(status: Option<&Value>) -> bool {
    matches!(status, Some(Value::Number(n)) if value_key(&n.to_string()).as_deref() == Some("0"))
}

/// Whether a `sidecar` event that is a record of the bundle has no integrity result: a projection
/// can carry one the whole copies do not, and only the whole copies' are resolved, so it is a
/// reference nothing has checked.
fn has_unchecked_sidecar(bundle: &Bundle, work: &mut u64) -> bool {
    let resolved: alloc::collections::BTreeSet<u64> =
        bundle.sidecars.iter().map(|s| s.seq).collect();
    bundle.records.iter().any(|record| {
        *work += 1;
        record.is_protocol("sidecar") && !resolved.contains(&record.seq)
    })
}

/// The status, redaction and reuse ruling of a bundle that is otherwise built.
///
/// One principle: reuse is cleared only by positive, unambiguous evidence, and anything missing,
/// malformed, conflicting or unattributable blocks it with a named reason. Exactly one `end`, that
/// holds its pair, states the number zero and `redacted: false`; every sidecar is intact; no copy
/// of a record disagrees with another; and no line of the run is missing from what was read. That
/// `end` is validated against its schema and is the last record of the run.
pub(super) fn rule(bundle: &Bundle) -> (Option<u64>, bool, ReuseEligibility) {
    rule_counting(bundle, &mut 0)
}

/// [`rule`], counting in `work` each time it looks at a record, so a test can hold its cost to a
/// bound that does not depend on the speed of the machine.
fn rule_counting(bundle: &Bundle, work: &mut u64) -> (Option<u64>, bool, ReuseEligibility) {
    let ends: Vec<&LoadedRecord> = bundle
        .records
        .iter()
        .filter(|r| r.is_protocol("end"))
        .collect();
    let status = ends
        .first()
        .and_then(|e| e.value.get("status"))
        .and_then(Value::as_u64)
        .filter(|s| i64::try_from(*s).is_ok_and(|s| s <= MAX_INTEGER));
    // A claim of redaction blocks reuse by event token, whoever's the record is: a record that
    // says it was redacted can only make the ruling more careful.
    let redacted = bundle.records.iter().any(|r| match r.event.as_deref() {
        Some("end") => r.value.get("redacted") == Some(&Value::Bool(true)),
        Some("receipt.head") => r.value.get("redacted").is_some(),
        Some("redaction") => true,
        _ => false,
    });
    // The highest `seq` of the run, once: each end is compared with it, not with every record.
    // A projection's opening transform line names the projection, not the run's sequence; the
    // loader says which records are only that, from the provenance of every copy.
    let last_seq = bundle
        .records
        .iter()
        .filter(|r| !r.opener_only)
        .map(|r| {
            *work += 1;
            r.seq
        })
        .max()
        .unwrap_or(0);
    let mut reasons: Vec<ReuseReason> = Vec::new();
    let mut add = |reason: ReuseReason| {
        if !reasons.contains(&reason) {
            reasons.push(reason);
        }
    };
    for sidecar in &bundle.sidecars {
        if sidecar.state != SidecarState::Intact {
            add(ReuseReason::Sidecar(sidecar.state));
        }
    }
    if has_unchecked_sidecar(bundle, work) {
        add(ReuseReason::Sidecar(SidecarState::Unchecked));
    }
    if !bundle.terminated {
        add(ReuseReason::NoEnd);
    }
    if ends.len() > 1 {
        add(ReuseReason::EndMultiple);
    }
    for end in &ends {
        if !is_success(end.value.get("status")) {
            add(ReuseReason::StatusNonzero);
        }
        match end.value.get("redacted") {
            Some(Value::Bool(false)) => {}
            Some(Value::Bool(true)) => add(ReuseReason::Redacted),
            _ => add(ReuseReason::RedactionUnstated),
        }
        match end.validation {
            Validation::Validated { .. } => {}
            Validation::Invalid { .. } => add(ReuseReason::Defect(DefectCode::RecordInvalid)),
            // Not verified against its schema: no reference, an unknown pair or version, an
            // undecided keyword, or validation off. Nothing positive was shown.
            Validation::Partial { .. } | Validation::Unvalidated { .. } => {
                add(ReuseReason::EndUnverified);
            }
        }
        // The end is the last record of the run (§3.3): a record after it is not what the run
        // reported as its termination.
        *work += 1;
        if end.seq < last_seq {
            add(ReuseReason::EndNotLast);
        }
    }
    if redacted {
        add(ReuseReason::Redacted);
    }
    match invocation_pair_state(bundle.records.iter()) {
        InvPair::Absent | InvPair::Established { .. } => {}
        InvPair::Invalid => add(ReuseReason::InvPairUnestablished),
        InvPair::Conflict => add(ReuseReason::InvPairConflict),
    }
    // A line or a file this reader could not use leaves records reuse would need out of the
    // bundle (a quarantined line, a line with no envelope, a fragment, a line held back, a receipt
    // that could not be read); copies that disagree leave it not knowing what a record says.
    // A sidecar that cannot be used is already a reason of its own, above.
    for refusal in &bundle.fold_refusals {
        if !refusal.code.as_str().starts_with("sidecar.") {
            add(ReuseReason::Defect(refusal.code));
        }
    }
    for d in &bundle.defects {
        if d.code.is_held_back()
            || matches!(
                d.code,
                DefectCode::ReceiptUnreadable
                    | DefectCode::CopiesDisagree
                    | DefectCode::CopiesProjectedDisagree
            )
        {
            add(ReuseReason::Defect(d.code));
        }
    }
    (
        status,
        redacted,
        ReuseEligibility {
            unavailable: !reasons.is_empty(),
            reasons,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::{Bundle, ReuseReason, has_unchecked_sidecar, is_success, rule_counting};
    use crate::read::bundle::LoadedRecord;
    use crate::read::file::PairStatus;
    use crate::read::validate::{UnvalidatedWhy, Validation};
    use alloc::borrow::ToOwned;
    use alloc::vec::Vec;
    use serde_json::{Value, json};

    #[test]
    fn a_tool_s_own_sidecar_event_is_not_an_unchecked_protocol_sidecar() {
        let mut tool = record(2, "sidecar");
        tool.value =
            json!({"event": "sidecar", "_schema": {"id": "t.sidecar", "version": "1.0.0"}});
        let mut protocol = record(3, "sidecar");
        protocol.value = json!({"event": "sidecar", "_schema": {"id": "parley-vous.sidecar", "version": "1.0.0"}});
        let mut work = 0;
        let only_tool = Bundle {
            records: alloc::vec![tool.clone()],
            ..Bundle::default()
        };
        assert!(!has_unchecked_sidecar(&only_tool, &mut work));
        // An event named `sidecar` under another protocol pair is that pair's record, not a
        // sidecar reference: the ruling does not call it unchecked.
        let mut page = record(4, "sidecar");
        page.value =
            json!({"event": "sidecar", "_schema": {"id": "parley-vous.page", "version": "1.0.0"}});
        let only_page = Bundle {
            records: alloc::vec![page],
            ..Bundle::default()
        };
        assert!(!has_unchecked_sidecar(&only_page, &mut work));
        let both = Bundle {
            records: alloc::vec![tool, protocol],
            ..Bundle::default()
        };
        assert!(has_unchecked_sidecar(&both, &mut work));
    }

    fn record(seq: u64, event: &str) -> LoadedRecord {
        LoadedRecord {
            run: "r".to_owned(),
            seq,
            event: Some(event.to_owned()),
            t: Some(1),
            file: "f".to_owned(),
            line: 1,
            copies: 1,
            from_sidecar: false,
            restored_by: Vec::new(),
            projected: false,
            projected_by: Vec::new(),
            value: json!({
                "event": event,
                "status": 0,
                "redacted": false,
                "_schema": {"id": alloc::format!("parley-vous.{event}"), "version": "1.0.0"}
            }),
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

    /// A hostile run of `n` `end` records: the ruling looks at each record a constant number of
    /// times, so the work is linear in the run and not quadratic. Counted, not timed.
    #[test]
    fn the_ruling_costs_a_constant_number_of_looks_per_record_however_many_ends() {
        for n in [1_000_u64, 100_000] {
            let bundle = Bundle {
                records: (1..=n).map(|seq| record(seq, "end")).collect(),
                terminated: true,
                ..Bundle::default()
            };
            let mut work = 0;
            let (_, _, reuse) = rule_counting(&bundle, &mut work);
            assert!(reuse.reasons.contains(&ReuseReason::EndMultiple));
            assert!(work <= 4 * n, "{work} looks for {n} records");
        }
    }

    fn number(text: &str) -> Value {
        serde_json::from_str(text).unwrap()
    }

    /// The status is a number decided by its value. A line cannot carry an integer field written
    /// with an exponent (§1.5, the line is quarantined first), so this is the rule itself, held
    /// for any number a caller of the ruling could pass.
    #[test]
    fn exact_zero_is_a_success_in_every_spelling_and_nothing_else_is() {
        for zero in ["0", "0.0", "-0", "0e1000", "0e-1000", "0.000e5"] {
            assert!(is_success(Some(&number(zero))), "{zero}");
        }
        for other in [
            "1e-1000",
            "-1e-1000",
            "1e1000",
            "1",
            "-1",
            "0.5",
            "9007199254740993",
        ] {
            assert!(!is_success(Some(&number(other))), "{other}");
        }
        for not_a_number in [json!("0"), json!(null), json!(false), json!([0])] {
            assert!(!is_success(Some(&not_a_number)), "{not_a_number}");
        }
        assert!(!is_success(None));
    }
}
