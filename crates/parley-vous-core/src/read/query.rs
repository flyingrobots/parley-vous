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
//! Making the read, recording it and answering it is [`query_receipts_authorized`](super::query_receipts_authorized).

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::{Map, Value};

use super::bounds::MAX_INTEGER;
use super::fold::View;
use crate::format;
use crate::messages::{QueryAsker, QueryBudget, QueryWindow};
use crate::number::{compare, is_integer, value_key};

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
    /// An asserted, unauthenticated principal: recorded on the query and lens, never copied into
    /// authority.
    pub on_behalf_of: Option<String>,
}

/// The window as stated: the axis and each bound are JSON values, so that an unsupported axis,
/// a fraction, a negative number or a value of another type can be refused.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WindowRequest {
    /// The axis the window is cut on (`"writer_t"` when omitted).
    pub axis: Option<Value>,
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

    /// The query with `budget.ms` replaced by `ms`: the question a retry under the `ms` a decline
    /// names would ask, which a digest's size is measured against (its line states the budget).
    pub(super) fn with_ms(&self, ms: u64) -> Self {
        let mut retry = self.clone();
        retry.budget.ms = Some(i64::try_from(ms).unwrap_or(i64::MAX));
        retry
    }

    /// Records `cwd` as `asker.cwd` when the request stated none (§9's inference,
    /// flyingrobots/parley#46): the directory the read was made against. A directory the query
    /// message cannot carry (`/`, shorter than its two characters) is not recorded: the field is
    /// omitted when it is not meaningful.
    pub(super) fn infer_cwd(&mut self, cwd: &str) {
        if self.asker.cwd.is_none() && absolute_path(cwd) {
            self.asker.cwd = Some(cwd.to_owned());
        }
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
    let mut refusals = Vec::new();
    let asker = request.asker.clone().unwrap_or_default();
    let tool = asker.tool.filter(|t| !t.is_empty());
    if tool.is_none() {
        refusals.push(refusal(
            RefusalCode::AskerUnnamed,
            RefusalField::Asker,
            String::from("the read names no asker: asker.tool is absent or empty"),
            "name the calling program in asker.tool; it is one argument and it is never inferred, because §2.1 forbids inventing an identity",
            "§2.1, §9",
        ));
    }
    let view = plan_view(request.view.as_deref(), &mut refusals);
    let window = plan_window(request.window.as_ref(), &mut refusals);
    let (budget, budget_defaulted) = plan_budget(request.budget.as_ref(), &mut refusals);
    if asker.cwd.as_deref().is_some_and(|c| !absolute_path(c)) {
        refusals.push(refusal(
            RefusalCode::AskerInvalid,
            RefusalField::Asker,
            format!("asker.cwd {} is not an absolute POSIX path", quoted(asker.cwd.as_deref().unwrap_or_default())),
            "give asker.cwd as an absolute path, or omit it and let the read record the directory it read; v0.2 of the spec is POSIX-only",
            "§4.5",
        ));
    }
    if asker.task.as_deref() == Some("") {
        refusals.push(refusal(
            RefusalCode::AskerInvalid,
            RefusalField::Asker,
            String::from("asker.task is an empty string, which parley-vous.query does not carry"),
            "omit the task, or give it the caller's task id",
            "§4.5",
        ));
    }
    if asker.on_behalf_of.as_deref() == Some("") {
        refusals.push(refusal(
            RefusalCode::AskerInvalid,
            RefusalField::Asker,
            String::from(
                "asker.on_behalf_of is an empty string, which parley-vous.query does not carry",
            ),
            "omit on_behalf_of, or give it a non-empty principal identifier",
            "§4.5",
        ));
    }
    if request.note.as_deref() == Some("") {
        refusals.push(refusal(
            RefusalCode::NoteEmpty,
            RefusalField::Note,
            String::from("the note is an empty string, which parley-vous.query does not carry"),
            "omit the note, or give it text; it is recorded and never parsed",
            "§4.5",
        ));
    }
    let fold = match &request.fold {
        None => None,
        Some(Value::Bool(b)) => Some(*b),
        Some(other) => {
            refusals.push(refusal(
                RefusalCode::FoldInvalid,
                RefusalField::Fold,
                format!("fold {other} is not a boolean"),
                "state fold: false to fold nothing, or omit it and let runs of one invocation with one result fold",
                "§9",
            ));
            None
        }
    };
    match (tool, view, window, budget) {
        (Some(tool), Some(view), Some(window), Some(budget)) if refusals.is_empty() => {
            Ok(AcceptedQuery {
                asker: QueryAsker {
                    tool,
                    cwd: asker.cwd,
                    task: asker.task,
                    on_behalf_of: asker.on_behalf_of,
                    extra: Map::new(),
                },
                view,
                budget,
                window,
                note: request.note.clone(),
                fold,
                budget_defaulted,
            })
        }
        _ => Err(refusals),
    }
}

fn refusal(
    code: RefusalCode,
    field: RefusalField,
    problem: String,
    remedy: &str,
    section: &'static str,
) -> QueryRefusal {
    QueryRefusal {
        code,
        field,
        problem,
        remedy: remedy.to_owned(),
        section,
    }
}

/// A string as JSON text, so a refusal quotes it unambiguously.
fn quoted(text: &str) -> String {
    Value::String(text.to_owned()).to_string()
}

/// What `parley-vous.query` holds an `asker.cwd` to: the `parley-vous-absolute-path` format (§4.7),
/// which accepts POSIX root `/` and rejects empty and relative paths.
fn absolute_path(text: &str) -> bool {
    format::absolute_path(text)
}

fn plan_view(view: Option<&str>, refusals: &mut Vec<QueryRefusal>) -> Option<View> {
    let tokens = View::ALL.map(View::as_str).join(", ");
    let Some(token) = view else {
        refusals.push(refusal(
            RefusalCode::ViewMissing,
            RefusalField::View,
            String::from("the read states no view, and there is no privileged view to fall back on"),
            &format!("state one of: {tokens}; a guessed view is a different answer to a different question, and the caller cannot see it"),
            "§9",
        ));
        return None;
    };
    let parsed = View::parse(token);
    if parsed.is_none() {
        refusals.push(refusal(
            RefusalCode::ViewUnknown,
            RefusalField::View,
            format!("{} is not a view: the vocabulary is closed", quoted(token)),
            &format!("state one of: {tokens}; extending the vocabulary moves the parley-vous.query and parley-vous.lens schema versions"),
            "§9",
        ));
    }
    parsed
}

/// A JSON number that is an integer from `least` to 2^53-1, by its exact value whatever its
/// spelling (`1.0` is 1); `None` for anything else.
pub(super) fn bounded_integer(value: &Value, least: i64) -> Option<i64> {
    use core::cmp::Ordering::{Equal, Greater, Less};
    let Value::Number(n) = value else { return None };
    let text = n.to_string();
    let within = |bound: i64, wanted: [core::cmp::Ordering; 2]| {
        compare(&text, &bound.to_string()).is_some_and(|o| wanted.contains(&o))
    };
    if is_integer(&text) != Some(true)
        || !within(least, [Equal, Greater])
        || !within(MAX_INTEGER, [Equal, Less])
    {
        return None;
    }
    // In range and whole: its key is `0`, or its digits and a power of ten that is not negative.
    let key = value_key(&text)?;
    let Some((digits, exponent)) = key.split_once('e') else {
        return key.parse().ok();
    };
    let zeros: usize = exponent.parse().ok()?;
    format!("{digits}{}", "0".repeat(zeros)).parse().ok()
}

fn plan_window(
    window: Option<&WindowRequest>,
    refusals: &mut Vec<QueryRefusal>,
) -> Option<QueryWindow> {
    let Some(window) = window else {
        refusals.push(refusal(
            RefusalCode::WindowMissing,
            RefusalField::Window,
            String::from("the read states no window, or only one of its two bounds"),
            "state window.from and window.to as POSIX milliseconds, inclusive at both ends; 0 means the start of the history",
            "§9",
        ));
        return None;
    };
    let axis = match &window.axis {
        None => "writer_t",
        Some(Value::String(axis)) if axis == "writer_t" => "writer_t",
        Some(Value::String(other)) => {
            refusals.push(refusal(
                RefusalCode::WindowInvalid,
                RefusalField::Window,
                format!(
                    "window.axis {} is not supported: this reader supports only \"writer_t\"",
                    quoted(other)
                ),
                "state window.axis as \"writer_t\" with integer window.from and window.to POSIX milliseconds",
                "§9",
            ));
            return None;
        }
        Some(other) => {
            refusals.push(refusal(
                RefusalCode::WindowInvalid,
                RefusalField::Window,
                format!("window.axis {other} is not a string"),
                "state window.axis as \"writer_t\" with integer window.from and window.to POSIX milliseconds",
                "§9",
            ));
            return None;
        }
    };
    let (Some(from), Some(to)) = (window.from.as_ref(), window.to.as_ref()) else {
        refusals.push(refusal(
            RefusalCode::WindowMissing,
            RefusalField::Window,
            String::from("the read states no window, or only one of its two bounds"),
            "state window.from and window.to as POSIX milliseconds, inclusive at both ends; 0 means the start of the history",
            "§9",
        ));
        return None;
    };
    let (Some(from), Some(to)) = (bounded_integer(from, 0), bounded_integer(to, 0)) else {
        refusals.push(refusal(
            RefusalCode::WindowInvalid,
            RefusalField::Window,
            String::from(
                "a window bound is not an integer number of POSIX milliseconds from 0 to 2^53-1",
            ),
            "state window.from and window.to as integers from 0 to 9007199254740991",
            "§1.3, §1.5, §9",
        ));
        return None;
    };
    if to < from {
        refusals.push(refusal(
            RefusalCode::WindowInverted,
            RefusalField::Window,
            format!("the window ends before it begins: to {to} is below from {from}"),
            "state a window whose to is at or after its from; a window that covers nothing is not a window",
            "§9",
        ));
        return None;
    }
    Some(QueryWindow {
        axis: String::from(axis),
        from: Some(from),
        to: Some(to),
        extra: Map::new(),
    })
}

fn plan_budget(
    budget: Option<&BudgetRequest>,
    refusals: &mut Vec<QueryRefusal>,
) -> (Option<QueryBudget>, bool) {
    let Some(b) = budget else {
        let records = i64::try_from(DEFAULT_RECORDS).ok();
        return (
            records.map(|records| QueryBudget {
                records,
                bytes: None,
                ms: None,
                extra: Map::new(),
            }),
            true,
        );
    };
    let optional = |v: Option<&Value>| match v {
        None => Some(None),
        Some(v) => bounded_integer(v, 1).map(Some),
    };
    let records = b.records.as_ref().and_then(|v| bounded_integer(v, 1));
    if let (Some(records), Some(bytes), Some(ms)) =
        (records, optional(b.bytes.as_ref()), optional(b.ms.as_ref()))
    {
        let budget = QueryBudget {
            records,
            bytes,
            ms,
            extra: Map::new(),
        };
        return (Some(budget), false);
    }
    refusals.push(refusal(
        RefusalCode::BudgetInvalid,
        RefusalField::Budget,
        String::from("a budget bound is not an integer from 1 to 2^53-1: records is required, and a bound that admits nothing is not a bound"),
        "state budget.records as an integer of 1 or more, with bytes and ms optional and positive, or state no budget at all and take the documented default of 20 records",
        "§9",
    ));
    (None, false)
}
