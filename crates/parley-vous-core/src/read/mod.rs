//! The reader's rules, implemented once, against the ports.
//!
//! The reader's rules are built one rule area at a time (flyingrobots/parley-vous#223). The first
//! is **lines and quarantine**: a receipt file is read through the
//! [`Filesystem`](crate::port::Filesystem) port, buffered to newlines and split into lines exactly
//! as spec §1.4 and §5.4 say, each line is checked against the rules of spec §1.5, and a line that
//! is not a record is reported as a [`Defect`] — either quarantined (invalid in its text, blank, no
//! envelope, or unterminated) or held back (unreadable by this reader, such as a valid object
//! beyond [`READER_DEPTH_LIMIT`], which [`FileRead::quarantined`] does not return). [`locate_receipt_files_authorized`] and
//! [`read_located_authorized`] find a working directory's receipts, in both locations the writer may have
//! used, and read them (spec §5). [`load_receipts_authorized`] folds what they find into [`Bundle`]s, one per
//! run, validates each record (a recognised protocol pair against its exact schema document; an unknown protocol pair only in part, its envelope; a tool's own record, or one with no schema reference, stays unvalidated: it skips schema validation but still has `t` and `seq` held to the envelope's bounds, so it can come back invalid), rules on reuse
//! (`Bundle::reuse`, [`Load::lookup`]) and [`fold_runs`] folds the runs of one invocation with one
//! result. [`plan_query`] accepts or refuses a read's question, [`query_receipts_authorized`] records an
//! accepted read as a run of its own through the core's writer and answers it, and
//! [`rank_records`] orders a window by the read's view (spec §9; reference
//! `docs/topics/parley-read/core-query.md`); the read answers with a digest ([`digest_for`]) or
//! declines on its budget (reference `docs/topics/parley-read/core-digest.md`). [`open_records_authorized`]
//! is the drill-down: it records a read that names records by `(run, seq)` and answers with each in
//! full, loading only the runs it names when their receipts' names locate them ([`load_runs_authorized`];
//! reference `docs/topics/parley-read/core-drilldown.md`). No package calls these rules yet: `docs/ARCHITECTURE.md` (Table 6) maps each
//! capability to the package code that still decides it.
//!
//! # What a line becomes
//!
//! [`scan_line`] gives each complete line one outcome, in this order:
//!
//! 1. Only JSON whitespace on it: [`DefectCode::Blank`].
//! 2. Not valid UTF-8, or not JSON: [`DefectCode::Quarantined`]. The bytes are kept as they were,
//!    never decoded with replacement characters, because a reader never rewrites a line.
//! 3. JSON but not an object: [`DefectCode::Quarantined`].
//! 4. Wrong in its text for every reader (§1.5): a repeated member name at any depth, an integer
//!    field not written as digits (a fraction, an exponent, `-0`), or a `seq` outside `0` to
//!    2^53-1: [`DefectCode::Quarantined`]. This is decided before any limit of this reader, so a
//!    line nested past [`READER_DEPTH_LIMIT`] that repeats a name is invalid, not merely
//!    unreadable. It is attributed to the run its text names, when it names exactly one.
//! 5. Beyond this reader's limits (nesting deeper than [`READER_DEPTH_LIMIT`] levels, a lone
//!    surrogate escape, an object with the key `serde_json` reserves for its numbers):
//!    [`DefectCode::BeyondReaderLimit`]. Such a line is not invalid, only unreadable by this
//!    reader (§1.5); it names its `run` and `seq` from its text when it can, as spelt when the
//!    run holds a lone surrogate, so that run is never folded into another.
//! 6. No usable `run` and `seq`: [`DefectCode::NoEnvelope`], attributed to the run it names.
//! 7. Otherwise a [`Record`]. An integer outside its bounds, or `null` in an integer field of a
//!    shipped pair, is not a defect of the line but a [`Violation`] of the record, which is then
//!    invalid against its schema (§1.5); [`Record::pair`] says what the core could check.
//!
//! The integer bounds of a pair come from a table of the shipped schemas' integer fields
//! (`bounds.rs`), which a test compares with the schemas themselves so it cannot drift.

mod accounting;
mod answer;
mod authority;
mod bounds;
mod budget;
mod bundle;
mod defect;
mod direct;
mod evidence;
mod file;
mod fold;
pub(crate) mod identity;
pub(crate) mod javascript;
mod lens;
mod lens_order;
mod lines;
mod load;
mod locate;
#[cfg(test)]
mod noninterference_tests;
mod number;
mod open;
mod path;
mod provenance;
mod query;
mod rank;
mod recorded;
pub(crate) use recorded::object;
mod reply;
mod respond;
mod retention;
mod reuse;
mod scan;
mod shipped;
mod validate;

pub use crate::schema::{
    SUPPORTED_KEYWORDS, Shape, Treatment, Verdict, positions, validate_against,
};
pub use accounting::{
    ConsumerReading, DefectDisposition, EntryGroup, LensLedger, LoadAccounting, account_load,
    account_load_admitted, compute_examined, compute_loss_bound, consumer_reading,
    defect_disposition, drilldown_ledger, drilldown_ledger_admitted, drilldown_loss_entries,
    entry_group,
};
pub(crate) use answer::query_with_profile;
pub use answer::{
    AnswerCounts, QueryAnswer, QueryDeclined, QueryError, QueryId, QueryOptions, QueryOutcome,
    ReaderIdentity,
};
pub use authority::{
    AdmittedSources, AuthorityRefusal, AuthorityRefusalCode, AuthoritySelection,
    HostAuthorityState, HostPolicyConfig, LOCAL_USER_DISCLOSURE, LOCAL_USER_NARROWING,
    LOCAL_USER_POLICY_ID, LOCAL_USER_POLICY_VERSION, SourceSelection, fix_sources,
    load_receipts_authorized, load_runs_authorized, locate_receipt_files_authorized,
    open_records_authorized, query_receipts_authorized, read_lines_authorized,
    read_located_authorized, read_receipt_file_authorized, receipt_locations_authorized,
};
pub use bounds::{MAX_INTEGER, integer_places};
pub(crate) use bounds::{binds, keeps_integer_rules};
pub(crate) fn is_shipped_pair(id: &str, version: &str) -> bool {
    bounds::shipped(id, version).is_some()
}
pub use budget::{BudgetBound, BudgetDecline, BudgetFigures, BudgetPhase, OVER_BUDGET};
pub(crate) use bundle::SidecarPathState;
pub use bundle::{
    Bundle, BundleSource, FoldRefusal, LoadedRecord, Projection, SidecarResolution, SidecarState,
};
pub use defect::{Defect, DefectCode};
pub use direct::{Resolution, RunsLoad, Unlocated, UnlocatedWhy};
pub use evidence::{EvidenceOutcome, IdentityMode, build_evidence, build_load_evidence};
pub use file::{
    FileRead, LineOutcome, PairStatus, ReadError, ReadOptions, Record, Source, Violation, scan_line,
};
pub use fold::{Coverage, Folding, Outcome, RunFold, View, coverage, fold_bundles, fold_runs};
pub use lens::{
    DigestSpec, Digested, LineEnvelope, RUN_SECTION_BYTES, apply_support_disclosure, digest_for,
    lens_entry, lens_line, run_section, sufficient_bytes,
};
pub use lines::{CHUNK_BYTES, LineBuffer, RawLine, Split, split_lines};
pub use load::{Counts, FileSummary, Load, LoadOptions};
pub(crate) use load::{load_for_admitted, load_one_for};
pub use locate::{
    Loaded, LocateError, LocateOptions, Located, LocatedFile, Placed, Presence, ReceiptLocation,
    Where, repo_receipt_dir, resolve_cwd, resolve_named, state_receipt_dir,
};
pub use number::values_agree;

/// Number values the consuming reader can hand to its caller.
#[derive(Clone, Copy)]
pub(crate) enum NumberProfile<'a> {
    Exact,
    JavaScript,
    Ordered {
        javascript: bool,
        validator: Option<&'a dyn ReadValidator>,
        order: &'a lens_order::Sources,
    },
    Custom {
        javascript: bool,
        validator: &'a dyn ReadValidator,
    },
}

impl<'a> NumberProfile<'a> {
    pub(crate) fn javascript(self) -> bool {
        matches!(
            self,
            Self::JavaScript
                | Self::Ordered {
                    javascript: true,
                    ..
                }
                | Self::Custom {
                    javascript: true,
                    ..
                }
        )
    }

    fn capture_order(
        self,
        file: &str,
        line: usize,
        text: &str,
        value: &serde_json::Map<alloc::string::String, serde_json::Value>,
    ) {
        if let Self::Ordered { order, .. } = self {
            order.capture(file, line, text, value);
        }
    }
    fn validator(self) -> Option<&'a dyn ReadValidator> {
        match self {
            Self::Custom { validator, .. } => Some(validator),
            Self::Ordered { validator, .. } => validator,
            _ => None,
        }
    }
}

pub(crate) trait ReadValidator {
    fn failed(&self) -> bool;
    fn integer_places(
        &self,
        source: &str,
        paths: &[&[Seg]],
    ) -> alloc::vec::Vec<alloc::string::String>;
    fn take_captures(&self) -> alloc::vec::Vec<crate::write::Record>;
    fn validate(&self, record: &LoadedRecord, sidecar_sha: Option<&str>) -> Option<Validation>;
    fn take_failure(&self) -> Option<(alloc::string::String, Option<alloc::string::String>)>;
}

pub(crate) use open::open_records_with_profile;
pub use open::{
    AcceptedOpen, OpenAnswer, OpenBudgetRequest, OpenCounts, OpenDeclined, OpenOutcome,
    OpenOutcomeKind, OpenRefusal, OpenRefusalCode, OpenRefusalField, OpenRequest, Opened,
    RecordKey, RecordRequest, open_in_order, open_one, plan_open, record_bytes,
};
pub use path::{PathError, normalise};
pub use provenance::{
    FromInvalidReason, FromResolution, FromStatus, ProvenanceReport, TriggeredByResolution,
    TriggeredByStatus, resolve_provenance,
};
pub use query::{
    AcceptedQuery, AskerRequest, BudgetRequest, DEFAULT_RECORDS, QueryRefusal, QueryRequest,
    RefusalCode, RefusalField, WindowRequest, plan_query,
};
pub use rank::{
    Ranked, Ranking, Tier, TierCounts, on_failure_surface, on_view_surface, rank_records,
    run_outcomes, tool_owned,
};
pub use respond::{BEYOND_LIMIT_WARNING, SOURCE_UNREADABLE_WARNING};
pub(crate) use retention::is_recorded_read;
pub use retention::{DEFAULT_READ_RECEIPTS_KEPT, ReaderRetention};
pub use reuse::{Lookup, ReuseEligibility, ReuseReason, Ruling};
pub use scan::READER_DEPTH_LIMIT;
pub(crate) use scan::{RESERVED_KEYS, Seg};
pub use validate::{SchemaRef, UnvalidatedWhy, Validation, Validator};
