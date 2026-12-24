//! This module owns the `receipt.step` lines retention writes: the decision, and the recovery of
//! what an interrupted pass left aside.

use alloc::string::String;

use serde_json::{Map, Value};

use alloc::vec::Vec;

use super::{
    EligibleBy, NotRetained, Recovery, Retention, RetentionOutcome, Scope, Stop, StopAt,
    StrandCause, Stranded,
};
use crate::messages::{ReceiptStep, SchemaRef};
use crate::port::FsErrorKind;
use crate::write::record::Record;
use crate::write::refusal::Refusal;

/// Why a bundle in `spared` is not deleted, in the step's `because`.
const SPARED_BECAUSE: &str = "; the bundles in spared have something other than a directory at their sidecar name, so neither name is touched";

impl Stranded {
    fn to_value(&self) -> Value {
        let mut entry = Map::new();
        entry.insert(String::from("receipt"), Value::String(self.receipt.clone()));
        entry.insert(
            String::from("quarantined_as"),
            Value::String(self.quarantined_as.clone()),
        );
        entry.insert(
            String::from("cause"),
            Value::String(String::from(cause_name(self.cause))),
        );
        Value::Object(entry)
    }
}

/// A stranded entry's cause, as the step names it.
fn cause_name(cause: StrandCause) -> &'static str {
    match cause {
        StrandCause::NameTaken => "name_taken",
        StrandCause::OwnershipUnconfirmed => "ownership_unconfirmed",
        StrandCause::InspectionFailed => "inspection_failed",
        StrandCause::HostError => "host_error",
        StrandCause::WriterResumed => "writer_resumed",
        StrandCause::ReceiptNotQuarantined => "receipt_not_quarantined",
    }
}

/// What a stranded entry's cause says in the step's `because`.
fn cause_text(cause: StrandCause) -> &'static str {
    match cause {
        StrandCause::NameTaken => "its name was taken meanwhile",
        StrandCause::OwnershipUnconfirmed => {
            "the receipt it would go back behind is not confirmed as its run's"
        }
        StrandCause::InspectionFailed => {
            "it, or the receipt it would go back behind, could not be inspected"
        }
        StrandCause::HostError => "a host error refused to give it its name back",
        StrandCause::ReceiptNotQuarantined => {
            "their receipt was not quarantined with them, so whose they are cannot be proven, and an operator must decide"
        }
        StrandCause::WriterResumed => {
            "its writer resumed (the stem was reoccupied by a new sidecar directory of the same run), so an operator must merge the two"
        }
    }
}

/// The stranded entries' causes, each once, in the order first met, for `because`.
fn stranded_because(stranded: &[Stranded]) -> String {
    let mut causes: Vec<StrandCause> = Vec::new();
    for entry in stranded {
        if !causes.contains(&entry.cause) {
            causes.push(entry.cause);
        }
    }
    let texts: Vec<&str> = causes.into_iter().map(cause_text).collect();
    alloc::format!(
        "; the entries in stranded are left under their quarantine names and not deleted, because {}",
        texts.join(", or ")
    )
}

/// A stop, as the step's `detail.stopped` records it.
fn stop_value(stop: Stop) -> Value {
    let mut entry = Map::new();
    entry.insert(
        String::from("at"),
        Value::String(String::from(at_name(stop.at))),
    );
    entry.insert(
        String::from("kind"),
        Value::String(String::from(kind_name(stop.kind))),
    );
    Value::Object(entry)
}

fn at_name(at: StopAt) -> &'static str {
    match at {
        StopAt::Recovery => "recovery",
        StopAt::Scan => "scan",
        StopAt::Judgment => "judgment",
        StopAt::Quarantine => "quarantine",
        StopAt::Deletion => "deletion",
    }
}

fn kind_name(kind: FsErrorKind) -> &'static str {
    match kind {
        FsErrorKind::NotFound => "not_found",
        FsErrorKind::AlreadyExists => "already_exists",
        FsErrorKind::ShortWrite { .. } => "short_write",
        FsErrorKind::NotUnicode => "not_unicode",
        FsErrorKind::InvalidPath => "invalid_path",
        FsErrorKind::Other => "other",
    }
}

/// What a stop says in the step's `because`.
fn stop_text(stop: Stop) -> String {
    alloc::format!(
        "a host error ({}) at {} stopped the pass: no later scan, judgment or deletion was made",
        kind_name(stop.kind),
        at_name(stop.at)
    )
}

impl Recovery {
    /// The `receipt.step` that records this recovery, or `None` when there was nothing to
    /// recover.
    pub(crate) fn step_record(&self) -> Option<Result<Record, Refusal>> {
        if self.restored.is_empty() && self.stranded.is_empty() {
            return None;
        }
        let mut detail = Map::new();
        detail.insert(String::from("restored"), strings(&self.restored));
        detail.insert(
            String::from("stranded"),
            Value::Array(self.stranded.iter().map(Stranded::to_value).collect()),
        );
        let verb = if self.dry_run {
            "would restore"
        } else {
            "restored"
        };
        Some(step(
            alloc::format!(
                "retention: {verb} {} name(s) an interrupted pass left aside",
                self.restored.len()
            ),
            String::from(
                "an earlier retention pass stopped after moving files to quarantine names; each is given back its own name where that name is free, and the rest, in stranded, are left under their quarantine names and never deleted (§5.1)",
            ),
            detail,
        ))
    }
}

/// A `receipt.step` record.
fn step(decision: String, because: String, detail: Map<String, Value>) -> Result<Record, Refusal> {
    let message = ReceiptStep {
        event: String::from("receipt.step"),
        t: 0,
        seq: 0,
        run: String::new(),
        decision,
        because,
        detail: (!detail.is_empty()).then_some(detail),
        schema: SchemaRef {
            id: String::from(ReceiptStep::SCHEMA_ID),
            version: String::from(ReceiptStep::SCHEMA_VERSION),
        },
        producer: crate::write::placeholder_producer(),
        extra: Map::new(),
    };
    Record::from_message(&message)
}

/// The `receipt.step` that records the receipts whose head retention could not judge, or `None`
/// when it judged them all: those the scan could not judge, never counted, and those it counted
/// and could no longer judge later, which still count.
pub(crate) fn unjudged_step(unjudged: &super::Unjudged) -> Option<Result<Record, Refusal>> {
    let (at_scan, counted) = (&unjudged.at_scan, &unjudged.counted);
    if at_scan.is_empty() && counted.is_empty() {
        return None;
    }
    let mut detail = Map::new();
    detail.insert(String::from("unjudged"), strings(at_scan));
    detail.insert(String::from("unjudged_counted"), strings(counted));
    let beyond = alloc::format!(
        "beyond what retention reads to decide whose a receipt is (longer than 64 MiB, or more than {} member names open at once)",
        super::HEAD_MEMBER_BUDGET
    );
    let mut because = Vec::new();
    if !at_scan.is_empty() {
        because.push(alloc::format!(
            "the first line of each in unjudged was {beyond} at the scan; it may be this tool's, so it is spared, never counted or deleted, and may be removed by hand"
        ));
    }
    if !counted.is_empty() {
        because.push(alloc::format!(
            "each in unjudged_counted was this tool's at the scan, and its first line was {beyond} at the decision or the final check; it is kept, never deleted, and still counted toward the policy"
        ));
    }
    Some(step(
        alloc::format!(
            "retention: {} receipt(s) not judged, and kept",
            at_scan.len().saturating_add(counted.len())
        ),
        alloc::format!("{} (§5.1)", because.join("; ")),
        detail,
    ))
}

impl RetentionOutcome {
    /// The `receipt.step` that records this decision, or `None` when there is none to record.
    /// A reader's pass (the reads scope) says so in `detail.scope`, `"reads"`.
    pub(crate) fn step_record(&self, policy: Retention) -> Option<Result<Record, Refusal>> {
        let count = policy.count().get();
        let scope = policy.scope();
        let mut detail = Map::new();
        let (decision, because) = match self {
            Self::WithinCount { .. } => return None,
            Self::NotPerformed(why) => not_performed(*why),
            Self::Stopped(stop) => {
                detail.insert(String::from("stopped"), stop_value(*stop));
                (
                    String::from("retention: stopped"),
                    alloc::format!("{}; nothing was deleted (§5.1)", stop_text(*stop)),
                )
            }
            Self::InFlight { counted } => {
                counts(&mut detail, *counted, count);
                (
                    String::from("retention: nothing to delete"),
                    alloc::format!(
                        "{} but every receipt past the count is still in flight (no end line yet); only completed bundles, or incomplete ones unmodified for more than 24 hours by the filesystem's clock, are deleted (§5.1)",
                        exceeded(scope, *counted, count)
                    ),
                )
            }
            Self::Deferred {
                counted,
                active,
                receipts,
            } => deferred(&mut detail, (scope, *counted, count), active, receipts),
            Self::NoneConfirmed {
                counted,
                in_flight,
                unconfirmed,
            } => {
                counts(&mut detail, *counted, count);
                detail.insert(String::from("in_flight"), Value::from(*in_flight));
                detail.insert(String::from("unconfirmed"), Value::from(*unconfirmed));
                (
                    String::from("retention: nothing deleted"),
                    alloc::format!(
                        "{} but no receipt past the count was confirmed at the decision: {in_flight} still in flight, and {unconfirmed} changed, went, were no longer this tool's or could no longer be judged after the scan, which retention never deletes (§5.1)",
                        exceeded(scope, *counted, count)
                    ),
                )
            }
            Self::WouldDelete {
                counted,
                receipts,
                routes,
                spared,
                conflicted,
                stopped,
            } => would_delete(
                &mut detail,
                (scope, *counted, count),
                (receipts, routes),
                spared,
                conflicted,
                *stopped,
            ),
            Self::Deleted {
                counted,
                receipts,
                routes,
                unfinished,
                left,
                spared,
                conflicted,
                stopped,
                stranded,
            } => {
                counts(&mut detail, *counted, count);
                detail.insert(String::from("receipts"), strings(receipts));
                let mut because = alloc::format!(
                    "{}; the oldest eligible bundles are deleted with their sidecars (§5.1)",
                    exceeded(scope, *counted, count)
                );
                note_routes(&mut detail, &mut because, receipts, routes);
                note_conflicted(&mut detail, &mut because, conflicted);
                note_unfinished_parts(
                    &mut detail,
                    &mut because,
                    spared,
                    *stopped,
                    (unfinished, left),
                    stranded,
                );
                (
                    alloc::format!("retention: deleted {} receipt bundle(s)", receipts.len()),
                    because,
                )
            }
        };
        if scope == Scope::Reads {
            detail.insert(String::from("scope"), Value::String(String::from("reads")));
        }
        Some(step(decision, because, detail))
    }
}

/// A reader's pass that deferred to a read in flight (rule 15): the reads, and what it deleted
/// before it found one.
fn deferred(
    detail: &mut Map<String, Value>,
    (scope, counted, count): (Scope, u64, u64),
    active: &[String],
    receipts: &[String],
) -> (String, String) {
    counts(detail, counted, count);
    detail.insert(String::from("active"), strings(active));
    let mut because = alloc::format!(
        "{}; the reads in active are in flight in the receipt directory (no end line yet, and modified within the last 24 hours by the filesystem's clock) and may have listed what this pass would delete, so reader retention deletes nothing beneath them, and the next read's pass tries again (§5.1, flyingrobots/parley-vous#435)",
        exceeded(scope, counted, count)
    );
    if !receipts.is_empty() {
        detail.insert(String::from("receipts"), strings(receipts));
        because
            .push_str("; the bundles in receipts were deleted before a read in flight was found");
    }
    (String::from("retention: deferred"), because)
}

/// A dry run's decision: what it would delete and spare, and where a host error stopped it.
fn would_delete(
    detail: &mut Map<String, Value>,
    (scope, counted, count): (Scope, u64, u64),
    (receipts, routes): (&[String], &[EligibleBy]),
    spared: &[String],
    conflicted: &[String],
    stopped: Option<Stop>,
) -> (String, String) {
    counts(detail, counted, count);
    detail.insert(String::from("receipts"), strings(receipts));
    let mut because = alloc::format!(
        "{}; a dry run performs no retention deletion (§4.3)",
        exceeded(scope, counted, count)
    );
    note_routes(detail, &mut because, receipts, routes);
    if !spared.is_empty() {
        detail.insert(String::from("spared"), strings(spared));
        because.push_str(SPARED_BECAUSE);
    }
    note_conflicted(detail, &mut because, conflicted);
    if let Some(stop) = stopped {
        detail.insert(String::from("stopped"), stop_value(stop));
        because.push_str("; could not determine what else it would do: ");
        because.push_str(&stop_text(stop));
    }
    (
        alloc::format!(
            "retention: would delete {} receipt bundle(s)",
            receipts.len()
        ),
        because,
    )
}

/// Adds to a step both routes by which a bundle may be deleted, and which applied to each.
fn note_routes(
    detail: &mut Map<String, Value>,
    because: &mut String,
    receipts: &[String],
    routes: &[EligibleBy],
) {
    because.push_str(
        "; a bundle may be deleted when its receipt is completed (its last line is a verified end), or unmodified for more than 24 hours by the filesystem's clock, by its modification time (idle: its last line is not a valid end; idle_completion_unverified: its last line could not be verified either way, because it is longer than the 8 KiB retention reads or beyond what the reader reads, as when it nests deeper than 127 levels); routes says which, for each",
    );
    let each = receipts
        .iter()
        .zip(routes)
        .map(|(receipt, route)| {
            let mut entry = Map::new();
            entry.insert(String::from("receipt"), Value::String(receipt.clone()));
            let name = match route {
                EligibleBy::Completed => "completed",
                EligibleBy::Idle => "idle",
                EligibleBy::IdleCompletionUnverified => "idle_completion_unverified",
            };
            entry.insert(
                String::from("eligible_by"),
                Value::String(String::from(name)),
            );
            Value::Object(entry)
        })
        .collect();
    detail.insert(String::from("routes"), Value::Array(each));
}

/// Each unfinished bundle, with the paths of what remains of it: each path names its stem.
fn unfinished_value(unfinished: &[String], left: &[String]) -> Value {
    Value::Array(
        unfinished
            .iter()
            .map(|receipt| {
                let stem = receipt.strip_suffix(".jsonl").unwrap_or(receipt);
                let paths: Vec<String> = left
                    .iter()
                    .filter(|path| {
                        path.rsplit('/')
                            .next()
                            .is_some_and(|last| last.contains(stem))
                    })
                    .cloned()
                    .collect();
                let mut entry = Map::new();
                entry.insert(String::from("receipt"), Value::String(receipt.clone()));
                entry.insert(String::from("left"), strings(&paths));
                Value::Object(entry)
            })
            .collect(),
    )
}

/// Adds to a step the bundles spared for a recovery conflict at their stem.
fn note_conflicted(detail: &mut Map<String, Value>, because: &mut String, conflicted: &[String]) {
    if !conflicted.is_empty() {
        detail.insert(String::from("conflicted"), strings(conflicted));
        because.push_str(
            "; the bundles in conflicted are spared, since recovery left something at their stem unresolved and what is there may not be their sidecars",
        );
    }
}

/// Adds to a deletion's step what it did not finish, and why: the bundles spared, a stop on a
/// host error, the bundles not wholly removed, and the entries stranded.
fn note_unfinished_parts(
    detail: &mut Map<String, Value>,
    because: &mut String,
    spared: &[String],
    stopped: Option<Stop>,
    (unfinished, left): (&[String], &[String]),
    stranded: &[Stranded],
) {
    if !spared.is_empty() {
        detail.insert(String::from("spared"), strings(spared));
        because.push_str(SPARED_BECAUSE);
    }
    if let Some(stop) = stopped {
        detail.insert(String::from("stopped"), stop_value(stop));
        because.push_str("; ");
        because.push_str(&stop_text(stop));
    }
    if !unfinished.is_empty() {
        detail.insert(
            String::from("unfinished"),
            unfinished_value(unfinished, left),
        );
        because.push_str(
            "; the bundles in unfinished could not be wholly removed, and what remains of each is left in place",
        );
    }
    if !stranded.is_empty() {
        detail.insert(
            String::from("stranded"),
            Value::Array(stranded.iter().map(Stranded::to_value).collect()),
        );
        because.push_str(&stranded_because(stranded));
    }
}

fn not_performed(why: NotRetained) -> (String, String) {
    let because = match why {
        NotRetained::NoHeldDirectory => {
            "this host cannot hold the receipt directory open, and retention deletes only beneath a directory it holds (§5.1)"
        }
        NotRetained::Undeclared => {
            "the run declares no delete bookkeeping whose scope covers the receipt directory, and a deletion is a declared effect (§4.3)"
        }
        NotRetained::Locked => {
            "another retention pass holds the lock (.retention.lock in the receipt directory); a lock is never broken or aged out, so one left by a pass that stopped disables retention here until a person removes it, which is safe only once no retention pass is running: the lock names the receipt of the run that took it, so confirm that run is over (its receipt ends with an end line, or its program is no longer running) and that no other program with receipts here is running, then remove the file (§5.1)"
        }
        NotRetained::Unsupported => {
            "the host does not support an atomic rename, or a removal of a directory, beneath the receipt directory, which retention needs to delete only what it checked (§5.1)"
        }
        NotRetained::LockFailed => {
            "the retention lock (.retention.lock in the receipt directory) could not be taken, and no pass runs without it (§5.1)"
        }
        NotRetained::HeadNotInReceipt => {
            "the head did not reach the receipt whole, so the receipt declares no deletion (§4.3)"
        }
    };
    (
        String::from("retention: not performed"),
        String::from(because),
    )
}

fn exceeded(scope: Scope, counted: u64, count: u64) -> String {
    let over = counted.saturating_sub(count);
    match scope {
        Scope::Tool => alloc::format!(
            "this tool has {counted} receipts here, {over} over the retention count of {count}"
        ),
        Scope::Reads => alloc::format!(
            "this reader has {counted} receipts of its reads here, {over} over its reader retention count of {count}; only its recorded reads count, never a tool's receipt or another reader's"
        ),
    }
}

fn counts(detail: &mut Map<String, Value>, counted: u64, count: u64) {
    detail.insert(String::from("counted"), Value::from(counted));
    detail.insert(String::from("count"), Value::from(count));
}

fn strings(items: &[String]) -> Value {
    Value::Array(items.iter().cloned().map(Value::String).collect())
}
