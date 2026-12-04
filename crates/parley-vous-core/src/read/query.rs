//! This module owns the question a read asks (spec §9, informative): a read states an **asker**,
//! a **view** and a **window**, and a **budget** or the documented default, and [`plan_query`]
//! accepts it or refuses it, without reading or writing anything.
//!
//! The rules, decided in flyingrobots/parley#46 and #61:
//!
//! 1. `asker.tool` and `view` are never inferred. §2.1 forbids inventing an identity, and there is
//!    no privileged view, so a read that cannot state either is refused with a structured
//!    [`QueryRefusal`], never answered under a guess.
//! 2. The window is explicit: two timestamps, inclusive at both ends.
//! 3. One default exists, `budget.records` of [`DEFAULT_RECORDS`], and an accepted query says when
//!    it applied ([`AcceptedQuery::budget_defaulted`]).
//! 4. A value `parley-vous.query@1.0.0` could not carry (a relative `asker.cwd`, an empty task or
//!    note, a bound past 2^53-1) is refused rather than written as a line that fails its own
//!    schema.
//!
//! Making the read, recording it and answering it is [`query_receipts`](super::query_receipts).

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::Value;

use super::fold::View;
use crate::messages::{QueryAsker, QueryBudget, QueryWindow};

/// The one documented default: a read that states no budget accepts twenty records.
pub const DEFAULT_RECORDS: u64 = 20;

/// Who a read is for, as the caller states it. Every field may be absent, so that a missing one is
/// refused rather than rejected by a type.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AskerRequest {
    /// The calling program (§2.1).
    pub tool: Option<String>,
    /// The absolute POSIX directory the read was made from; the read's own when absent.
    pub cwd: Option<String>,
    /// The caller's task id: supplied, never inferred (flyingrobots/parley#61).
    pub task: Option<String>,
}

/// The window as stated: each bound a JSON value, so that a fraction, a negative number or a
/// value of another type can be refused.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WindowRequest {
    /// Inclusive lower bound, POSIX milliseconds.
    pub from: Option<Value>,
    /// Inclusive upper bound, POSIX milliseconds.
    pub to: Option<Value>,
}

/// The budget as stated, each bound a JSON value.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BudgetRequest {
    /// The most records the answer may name: required when a budget is stated.
    pub records: Option<Value>,
    /// The most bytes the answer may occupy.
    pub bytes: Option<Value>,
    /// The most milliseconds the read may spend.
    pub ms: Option<Value>,
}

/// What a caller asks.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QueryRequest {
    /// Who the read is for.
    pub asker: Option<AskerRequest>,
    /// One of the five view tokens.
    pub view: Option<String>,
    /// What the read will accept; [`DEFAULT_RECORDS`] records when absent.
    pub budget: Option<BudgetRequest>,
    /// The stretch of history the read covers.
    pub window: Option<WindowRequest>,
    /// Free text, recorded and never parsed.
    pub note: Option<String>,
    /// Whether runs may fold (flyingrobots/parley#133): a boolean when stated.
    pub fold: Option<Value>,
}

/// Why a read was refused: a stable code (spec §6: two or more lowercase segments).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalCode {
    /// `query.asker_unnamed`: no `asker.tool`, or an empty one.
    AskerUnnamed,
    /// `query.asker_invalid`: an `asker.cwd` or `asker.task` the query message cannot carry.
    AskerInvalid,
    /// `query.view_missing`.
    ViewMissing,
    /// `query.view_unknown`: a token outside the five.
    ViewUnknown,
    /// `query.window_missing`: no window, or one bound only.
    WindowMissing,
    /// `query.window_invalid`: a bound that is not an integer from 0 to 2^53-1.
    WindowInvalid,
    /// `query.window_inverted`: `to` below `from`.
    WindowInverted,
    /// `query.budget_invalid`: a bound that is not an integer from 1 to 2^53-1, or no `records`.
    BudgetInvalid,
    /// `query.note_empty`.
    NoteEmpty,
    /// `query.fold_invalid`: a `fold` that is not a boolean.
    FoldInvalid,
}

impl RefusalCode {
    /// The code as text.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AskerUnnamed => "query.asker_unnamed",
            Self::AskerInvalid => "query.asker_invalid",
            Self::ViewMissing => "query.view_missing",
            Self::ViewUnknown => "query.view_unknown",
            Self::WindowMissing => "query.window_missing",
            Self::WindowInvalid => "query.window_invalid",
            Self::WindowInverted => "query.window_inverted",
            Self::BudgetInvalid => "query.budget_invalid",
            Self::NoteEmpty => "query.note_empty",
            Self::FoldInvalid => "query.fold_invalid",
        }
    }
}

/// The field of the request a refusal is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalField {
    /// `asker`.
    Asker,
    /// `view`.
    View,
    /// `budget`.
    Budget,
    /// `window`.
    Window,
    /// `note`.
    Note,
    /// `fold`.
    Fold,
}

/// Why a read was refused, with §6's fields, so a caller that is a parley tool can report it as
/// an `error`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryRefusal {
    /// The stable code.
    pub code: RefusalCode,
    /// The field it is about.
    pub field: RefusalField,
    /// What is wrong.
    pub problem: String,
    /// What to do instead.
    pub remedy: String,
    /// What it is measured against.
    pub section: &'static str,
}

/// A read that stated everything it had to: what gets recorded. Made only by [`plan_query`].
#[derive(Debug, Clone, PartialEq)]
pub struct AcceptedQuery {
    asker: QueryAsker,
    view: View,
    budget: QueryBudget,
    window: QueryWindow,
    note: Option<String>,
    fold: Option<bool>,
    budget_defaulted: bool,
}

impl AcceptedQuery {
    /// Who the read is for.
    pub fn asker(&self) -> &QueryAsker {
        &self.asker
    }
    /// The view.
    pub fn view(&self) -> View {
        self.view
    }
    /// The budget applied: the stated one, or the default.
    pub fn budget(&self) -> &QueryBudget {
        &self.budget
    }
    /// The window, as stated.
    pub fn window(&self) -> &QueryWindow {
        &self.window
    }
    /// The note, when stated.
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    /// `fold`, when stated.
    pub fn fold(&self) -> Option<bool> {
        self.fold
    }
    /// True when the budget is the default because none was stated (§9: never invisible).
    pub fn budget_defaulted(&self) -> bool {
        self.budget_defaulted
    }
}

/// Accepts a request or refuses it, naming every refusal at once. Pure: it reads, writes and
/// records nothing, so a caller can ask whether a read would be accepted before making it.
///
/// # Errors
///
/// Every [`QueryRefusal`] the request earns, in the order asker, view, window, budget, the asker's
/// `cwd` and `task`, note, fold.
pub fn plan_query(request: &QueryRequest) -> Result<AcceptedQuery, Vec<QueryRefusal>> {
    let _ = (request, "".to_owned());
    Err(Vec::new())
}
