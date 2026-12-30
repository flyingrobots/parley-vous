//! This module owns `read`: a `parley-vous.query` record, to a read the core makes, records and
//! answers through its reader ([`query_receipts_authorized`](crate::read::query_receipts_authorized) or [`open_records_authorized`](crate::read::open_records_authorized),
//! spec §9). The core loads the receipt and sidecar bytes itself.
//!
//! The query record is built as an emitted record is: `event` `query`, the `_schema` pair
//! `parley-vous.query@2.0.0`, and no `t`, `seq` or `run`, which the read's own run gives it. Its
//! members are the question [`plan_query`](crate::read::plan_query) or
//! [`plan_open`](crate::read::plan_open) accepts or refuses and the `session` the read's lines
//! carry. Presence of `records` selects a drill-down, including an empty list, which is refused.

mod complete;
mod open;
pub(crate) use open::opened as opened_record;
mod plan;
mod ranked;
mod standalone;
mod validator;

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use super::generated::{
    AuthoritySelectionKind, HostAuthorityKind, ReadAnswer, ReadAuthority, ReadRequest,
};
use super::outcome::{self, Outcome};
use super::payload::{self, READ_REQUEST};
use super::session::{Bridge, Host};
use crate::messages::ReadQuery;
use crate::port::{Clock, Environment, Filesystem, Randomness, Streams};
use crate::read::{
    AdmittedSources, AskerRequest, AuthoritySelection, BudgetRequest, HostAuthorityState,
    HostPolicyConfig, OVER_BUDGET, OpenRequest, QueryError, QueryOptions, QueryOutcome,
    QueryRequest, ReaderIdentity, RefusalField, SourceSelection, WindowRequest, fix_sources,
    query_with_profile,
};
use crate::write::{SINK_FAILED_STATUS, StartError};

/// The members a query record may carry besides its question.
const ENVELOPE: [&str; 4] = ["event", "_schema", "session", "authority"];
/// The members of the question.
const QUESTION: [&str; 5] = ["asker", "view", "budget", "window", "note"];

struct ParsedQuestion {
    question: Question,
    session: Option<String>,
    query_authority: Option<AuthoritySelection>,
}

enum Question {
    Query(QueryRequest),
    Open(OpenRequest),
}

impl Bridge {
    /// Makes a read: the payload is a [`ReadRequest`], the result a [`ReadAnswer`]. A read holds no
    /// handle: it is a run of its own that starts and ends within the call.
    ///
    /// | Outcome | When |
    /// | --- | --- |
    /// | `read.recorded` | the read ran as a run of its own, ranked and ended, and its receipt confirmed the query record (`read::QueryAnswer::recorded`): `status` is its exit status and `recorded` true. `answer` is the `parley-vous.lens` line the read wrote, spliced in as its exact text (`read::QueryAnswer::digest_line`). It says nothing of stdout |
    /// | `read.recorded` with `query.records` | the drill-down ended. `opened` carries one outcome per requested id in order. The records and any intact sidecar contents come from the core's merged load |
    /// | an `open.` code | the drill-down refused the requested list of ids before starting a run |
    /// | `read.unrecorded` | as `read.recorded`, including the lens or drill-down results, but the receipt did not confirm the query record: `recorded` is false and `status` 4. A read that fails after its query record was written answers with its failure's code and `recorded` as well |
    /// | a `query.` code | `plan_query` refused the question; the pointers name each field it refused, under `/query`. Nothing is written |
    /// | `query.over_budget` | the read ran and was recorded, and declined on its budget (`read::QueryOutcome::Declined`): `status` is its exit status, 2 or 4, and `recorded` whether the receipt confirmed the query record. It wrote no digest |
    /// | `bridge.callback_unavailable` | a validator slot was requested without a dispatcher. No run has started |
    /// | `read.validator_failed` | validation of a merged record threw or returned an invalid reply. The read reported the diagnostic and settled its run |
    /// | `read.validation_required` | validation was switched off (`load.validate: false`): RFC 0001 Table 2 forbids emitting a `parley-vous.lens` from an unvalidated read, so no run was started and no lens was written |
    /// | `read.receipts_unlocatable` | the receipts could not be located: the read's run reported it and ended with `status` |
    /// | `read.environment_unreadable` | a declared secret's variable could not be read; nothing is written. A working directory that cannot be read is a startup failure, `startup.receipt_unwritable`, with its one line (spec §3.2) |
    /// | a `startup.` code, `port.clock_refused` | the read's own run could not start |
    /// | `run.abandoned` | the read's head could not be built or written: its run was taken back, and `left` names every part of it that remains or may remain |
    /// | a `write.` code | a line of the read's run was refused |
    /// | `bridge.payload_invalid` | the query record names a member it may not carry (`t`, `seq`, `run`, any other), is not a `query`, has no complete `_schema` pair, or holds a question member of the wrong JSON type |
    /// | `bridge.unknown_schema` | its `_schema` is a complete pair other than `parley-vous.query@2.0.0`, which `expected` names beside the pair `given` |
    pub fn read<F, E, C, R, S>(host: &mut Host<'_, F, E, C, R, S>, request: &[u8]) -> Vec<u8>
    where
        F: Filesystem,
        E: Environment,
        C: Clock,
        R: Randomness,
        S: Streams,
    {
        Self::new().read_with_callbacks(host, request)
    }

    /// Makes a recorded read using this instance's synchronous validator registry.
    #[allow(
        clippy::result_large_err,
        reason = "the payload is read in one chain whose error is the call's answer, written once; allowed, not expected: on wasm32 the outcome is small enough not to trigger it"
    )]
    pub fn read_with_callbacks<
        F: Filesystem,
        E: Environment,
        C: Clock,
        R: Randomness,
        S: Streams,
    >(
        &self,
        host: &mut Host<'_, F, E, C, R, S>,
        request: &[u8],
    ) -> Vec<u8> {
        let (answer, lens) =
            match payload::read::<ReadRequest>(request, &READ_REQUEST).and_then(|request| {
                let parsed = question(&request.query)?;
                let reader =
                    request
                        .reader
                        .map_or_else(ReaderIdentity::core, |package| ReaderIdentity {
                            name: package.name,
                            version: package.version,
                        });
                let mut options = QueryOptions {
                    reader,
                    session: parsed.session,
                    ..QueryOptions::default()
                };
                let mut javascript = false;
                let mut custom = None;
                if let Some(load) = request.load {
                    javascript = load.javascript_numbers == Some(true);
                    custom = self
                        .read_callback(load.validator_slot, load.validate != Some(false))
                        .map_err(|e| *e)?;
                    options.history = load.history.unwrap_or_default();
                    options.sidecars = load.sidecars.unwrap_or(options.sidecars);
                    options.validate = load.validate.unwrap_or(options.validate);
                }
                let authority = decode_authority(request.authority)?;
                Ok((
                    parsed.question,
                    parsed.query_authority,
                    options,
                    authority,
                    request.complete.unwrap_or(false),
                    (javascript, custom),
                ))
            }) {
                Ok((
                    question,
                    query_authority,
                    options,
                    authority,
                    complete,
                    (javascript, custom),
                )) => {
                    let numbers = validator::profile(javascript, custom.as_ref());
                    match question {
                        Question::Open(request) => (
                            open::run(
                                host,
                                &request,
                                &options,
                                &authority,
                                query_authority.as_ref(),
                                complete,
                                numbers,
                            ),
                            None,
                        ),
                        Question::Query(query) => ask(
                            host,
                            &query,
                            &options,
                            &authority,
                            query_authority.as_ref(),
                            complete,
                            numbers,
                        ),
                    }
                }
                Err(refused) => (answer(refused), None),
            };
        // The lens is spliced in as the exact text the read wrote (ADR 0001, "Writing a result").
        let messages: Vec<(&str, &str)> = lens.iter().map(|l| ("answer", l.as_str())).collect();
        payload::write(&answer, &messages)
    }
}

/// An answer that is its outcome alone.
fn answer(outcome: Outcome) -> ReadAnswer {
    ReadAnswer {
        outcome,
        answer: None,
        opened: None,
        complete: None,
        ranked: None,
        status: None,
        recorded: None,
        left: None,
        refusals: None,
    }
}

pub(super) struct DecodedAuthority {
    pub selection: AuthoritySelection,
    pub host: HostAuthorityState,
    pub sources: SourceSelection,
}

#[allow(
    clippy::result_large_err,
    reason = "the outcome is the call's answer, built once and written once; allowed, not expected: on wasm32 the outcome is small enough not to trigger it"
)]
pub(super) fn decode_authority(raw: Option<ReadAuthority>) -> Result<DecodedAuthority, Outcome> {
    let Some(auth) = raw else {
        return Ok(DecodedAuthority {
            selection: AuthoritySelection::None,
            host: HostAuthorityState::NotEstablished {
                reason: String::from("host_context_not_supplied"),
            },
            sources: SourceSelection::none(),
        });
    };
    let selection = match auth.selection.kind {
        AuthoritySelectionKind::None => AuthoritySelection::None,
        AuthoritySelectionKind::Named => match (auth.selection.id, auth.selection.version) {
            (Some(id), Some(version)) => AuthoritySelection::Named { id, version },
            (id, version) => {
                let mut wrong = Vec::new();
                if id.is_none() {
                    wrong.push("/authority/selection/id".to_owned());
                }
                if version.is_none() {
                    wrong.push("/authority/selection/version".to_owned());
                }
                return Err(outcome::pointing(outcome::PAYLOAD_INVALID, wrong));
            }
        },
        AuthoritySelectionKind::Unknown => {
            AuthoritySelection::Unknown(auth.selection.id.unwrap_or_default())
        }
    };
    let host = match auth.host.kind {
        HostAuthorityKind::Established => HostAuthorityState::Established(HostPolicyConfig {
            sources: auth.host.sources.unwrap_or_default(),
            allow_env_vars: auth.host.allow_env_vars.unwrap_or_default(),
            allow_builtin_discovery: auth.host.allow_builtin_discovery.unwrap_or(false),
        }),
        HostAuthorityKind::NotEstablished => HostAuthorityState::NotEstablished {
            reason: auth
                .host
                .reason
                .unwrap_or_else(|| "host_context_not_established".to_owned()),
        },
    };
    let sources = SourceSelection {
        explicit_sources: auth.sources.explicit_sources.unwrap_or_default(),
        env_var: auth.sources.env_var,
        builtin_discovery: auth.sources.builtin_discovery.unwrap_or(false),
    };
    Ok(DecodedAuthority {
        selection,
        host,
        sources,
    })
}

/// Admits sources exclusively from the host-verified `ReadRequest.authority`, then checks that an
/// optional embedded `query.authority` does not contradict `ReadRequest.authority.selection`.
///
/// `query.authority` never feeds `fix_sources` and can never override or widen `ReadRequest.authority`.
#[allow(
    clippy::result_large_err,
    reason = "ReadAnswer is the single bridge reply returned directly on refusal; allowed, not expected: on wasm32 it is small enough not to trigger it"
)]
pub(super) fn admit_read_authority<E: Environment>(
    env: &E,
    authority: &DecodedAuthority,
    query_authority: Option<&AuthoritySelection>,
) -> Result<AdmittedSources, ReadAnswer> {
    let admitted = fix_sources(
        env,
        &authority.selection,
        &authority.host,
        &authority.sources,
    )
    .map_err(|refusal| {
        let code = refusal.code.as_str();
        ReadAnswer {
            refusals: Some(vec![plan::authority_refusal(refusal)]),
            ..answer(outcome::pointing(code, vec![String::from("/authority")]))
        }
    })?;
    if let Some(requested) = query_authority
        && requested != &authority.selection
    {
        return Err(answer(outcome::pointing(
            outcome::PAYLOAD_INVALID,
            vec![String::from("/query/authority")],
        )));
    }
    Ok(admitted)
}

fn ask<F, E, C, R, S>(
    host: &mut Host<'_, F, E, C, R, S>,
    question: &QueryRequest,
    options: &QueryOptions,
    authority: &DecodedAuthority,
    query_authority: Option<&AuthoritySelection>,
    complete: bool,
    numbers: crate::read::NumberProfile<'_>,
) -> (ReadAnswer, Option<String>)
where
    F: Filesystem,
    E: Environment,
    C: Clock,
    R: Randomness,
    S: Streams,
{
    let admitted = match admit_read_authority(host.env, authority, query_authority) {
        Ok(admitted) => admitted,
        Err(refused) => return (refused, None),
    };
    match query_with_profile(
        host.fs,
        host.env,
        host.clock,
        host.randomness,
        host.streams,
        question,
        (options, numbers, complete),
        Some(&admitted),
    ) {
        // The lens the read wrote goes out beside the answer, to be spliced in as written.
        Ok(QueryOutcome::Answered(answered)) if complete => ranked::answered(*answered),
        Ok(QueryOutcome::Answered(answered)) => (
            ReadAnswer {
                status: Some(i64::from(answered.status)),
                recorded: Some(answered.recorded),
                ..answer(outcome::code(if answered.recorded {
                    outcome::READ_RECORDED
                } else {
                    outcome::READ_UNRECORDED
                }))
            },
            Some(answered.digest_line),
        ),
        // A read past its budget ran and was recorded, and wrote no digest (spec §9).
        Ok(QueryOutcome::Declined(declined)) if complete => (ranked::declined(*declined), None),
        Ok(QueryOutcome::Declined(declined)) => (
            ReadAnswer {
                status: Some(i64::from(declined.status)),
                recorded: Some(declined.recorded),
                ..answer(outcome::code(OVER_BUDGET))
            },
            None,
        ),
        Ok(QueryOutcome::Refused(refusals)) => {
            let code = refusals
                .first()
                .map_or("query.refused", |refusal| refusal.code.as_str());
            let pointers = refusals
                .iter()
                .map(|refusal| format!("/query/{}", field(refusal.field)))
                .collect();
            let structured = refusals.into_iter().map(plan::refusal).collect();
            (
                ReadAnswer {
                    refusals: Some(structured),
                    ..answer(outcome::pointing(code, pointers))
                },
                None,
            )
        }
        Err(error) => (failure(error), None),
    }
}

/// The answer of a read that failed: what failed, with what the read still knows of itself.
fn failure(error: QueryError) -> ReadAnswer {
    match error {
        // Whether the receipt took the query, when it was written, and the status of the `end` that
        // closed the run, when one did, are still known.
        QueryError::Unfinished {
            recorded,
            status,
            error,
        } => {
            let answer = failure(*error);
            ReadAnswer {
                recorded,
                status: status.map(i64::from).or(answer.status),
                ..answer
            }
        }
        QueryError::Abandoned { left, .. } => ReadAnswer {
            left: Some(left),
            ..answer(outcome::code(outcome::RUN_ABANDONED))
        },
        QueryError::Validator { status } => ReadAnswer {
            status: Some(i64::from(status)),
            ..answer(outcome::code("read.validator_failed"))
        },
        // A read whose run could not start ended there (spec §3.2), with status 3; a startup line
        // stderr refused makes it 4, which outranks it (§3.4, flyingrobots/parley-vous#425).
        QueryError::Start(StartError::Failed(failed)) => ReadAnswer {
            status: Some(i64::from(if failed.stderr_failure.is_some() {
                SINK_FAILED_STATUS
            } else {
                failed.status
            })),
            ..answer(outcome::code(failed.failure.code.as_str()))
        },
        QueryError::Load { status, .. } => ReadAnswer {
            status: Some(i64::from(status)),
            ..answer(outcome::code("read.receipts_unlocatable"))
        },
        other => answer(failed(&other)),
    }
}

fn field(field: RefusalField) -> &'static str {
    match field {
        RefusalField::Asker => "asker",
        RefusalField::View => "view",
        RefusalField::Budget => "budget",
        RefusalField::Window => "window",
        RefusalField::Note => "note",
        RefusalField::Fold => "fold",
    }
}

fn failed(error: &QueryError) -> Outcome {
    match error {
        QueryError::Secrets(_) => outcome::code("read.environment_unreadable"),
        QueryError::Start(StartError::Failed(failed)) => {
            outcome::code(failed.failure.code.as_str())
        }
        QueryError::Start(StartError::Refused { .. }) => outcome::code(outcome::CLOCK_REFUSED),
        QueryError::Write(refusal) => outcome::refusal(refusal, ""),
        QueryError::Abandoned { .. } => outcome::code(outcome::RUN_ABANDONED),
        QueryError::Validator { .. } => outcome::code("read.validator_failed"),
        QueryError::ValidationRequired => outcome::code("read.validation_required"),
        QueryError::Load { .. } => outcome::code("read.receipts_unlocatable"),
        QueryError::Unfinished { error, .. } => failed(error),
    }
}

/// The question a query record asks, its session, and optional embedded `authority`; or the
/// outcome that refuses the record.
#[allow(
    clippy::result_large_err,
    reason = "the outcome is the call's answer, built once and written once; a box would only move it; allowed, not expected: on wasm32 the outcome is small enough not to trigger it"
)]
fn question(query: &Map<String, Value>) -> Result<ParsedQuestion, Outcome> {
    let invalid = |pointers: Vec<String>| outcome::pointing(outcome::PAYLOAD_INVALID, pointers);
    let Some(member) = query.get("_schema") else {
        return Err(invalid(vec!["/query/_schema".to_owned()]));
    };
    let (id, version) = payload::pair(member, "/query/_schema").map_err(invalid)?;
    if (id, version) != (ReadQuery::SCHEMA_ID, ReadQuery::SCHEMA_VERSION) {
        let expected = format!("{}@{}", ReadQuery::SCHEMA_ID, ReadQuery::SCHEMA_VERSION);
        return Err(outcome::unknown_schema(
            "/query/_schema",
            &expected,
            (id, version),
        ));
    }
    let records = query.get("records");
    let selector = if records.is_some() { "records" } else { "fold" };
    let mut wrong: Vec<String> = query
        .keys()
        .filter(|name| {
            *name != selector
                && !ENVELOPE.contains(&name.as_str())
                && !QUESTION.contains(&name.as_str())
        })
        .map(|name| pointer("/query", name))
        .collect();
    if query.get("event").and_then(Value::as_str) != Some("query") {
        wrong.push("/query/event".to_owned());
    }
    let session = optional_string(query, "session", "/query", &mut wrong);
    let query_authority = query
        .get("authority")
        .and_then(|authority| authority_of(authority, &mut wrong));
    let request = query_fields(query, &mut wrong);
    let question = match records {
        Some(ids) => Question::Open(open::request(request, ids, &mut wrong)),
        None => Question::Query(request),
    };
    if wrong.is_empty() {
        Ok(ParsedQuestion {
            question,
            session,
            query_authority,
        })
    } else {
        Err(invalid(wrong))
    }
}

/// Parses and validates an embedded `parley-vous.query@2.0.0` `authority` member against the
/// `RequestedAuthority` schema (`source` required non-empty string; `policy` with non-empty `id`
/// and `version` required iff `source == "named"`).
fn authority_of(value: &Value, wrong: &mut Vec<String>) -> Option<AuthoritySelection> {
    let at = "/query/authority";
    let object = members(value, at, &["source", "policy"], wrong)?;
    let source = match object.get("source") {
        Some(Value::String(text)) if !text.is_empty() => Some(text.as_str()),
        _ => {
            wrong.push(pointer(at, "source"));
            None
        }
    };
    match (source, object.get("policy")) {
        (Some("named"), Some(policy_val)) => {
            let policy_at = "/query/authority/policy";
            let policy_obj = members(policy_val, policy_at, &["id", "version"], wrong)?;
            let id = match policy_obj.get("id") {
                Some(Value::String(text)) if !text.is_empty() => Some(text.clone()),
                _ => {
                    wrong.push(pointer(policy_at, "id"));
                    None
                }
            };
            let version = match policy_obj.get("version") {
                Some(Value::String(text)) if !text.is_empty() => Some(text.clone()),
                _ => {
                    wrong.push(pointer(policy_at, "version"));
                    None
                }
            };
            match (id, version) {
                (Some(id), Some(version)) => Some(AuthoritySelection::Named { id, version }),
                _ => None,
            }
        }
        (Some("named"), None) => {
            wrong.push(pointer(at, "policy"));
            None
        }
        (Some(other), Some(_)) => {
            let _ = other;
            wrong.push(pointer(at, "policy"));
            None
        }
        (Some("none"), None) => Some(AuthoritySelection::None),
        (Some(other), None) => Some(AuthoritySelection::Unknown(other.to_owned())),
        (None, _) => None,
    }
}

fn query_fields(query: &Map<String, Value>, wrong: &mut Vec<String>) -> QueryRequest {
    QueryRequest {
        asker: query.get("asker").map(|asker| asker_of(asker, wrong)),
        view: optional_string(query, "view", "/query", wrong),
        budget: query.get("budget").map(|budget| budget_of(budget, wrong)),
        window: query.get("window").map(|window| window_of(window, wrong)),
        note: optional_string(query, "note", "/query", wrong),
        fold: query.get("fold").cloned(),
    }
}

fn optional_string(
    object: &Map<String, Value>,
    name: &str,
    at: &str,
    wrong: &mut Vec<String>,
) -> Option<String> {
    match object.get(name) {
        None => None,
        Some(Value::String(text)) => Some(text.clone()),
        Some(_) => {
            wrong.push(pointer(at, name));
            None
        }
    }
}

/// The members of `value`, an object, at `at`, refusing any member not in `names`.
fn members<'v>(
    value: &'v Value,
    at: &str,
    names: &[&str],
    wrong: &mut Vec<String>,
) -> Option<&'v Map<String, Value>> {
    let Value::Object(object) = value else {
        wrong.push(at.to_owned());
        return None;
    };
    for name in object.keys() {
        if !names.contains(&name.as_str()) {
            wrong.push(pointer(at, name));
        }
    }
    Some(object)
}

fn asker_of(value: &Value, wrong: &mut Vec<String>) -> AskerRequest {
    let at = "/query/asker";
    let Some(object) = members(value, at, &["tool", "cwd", "task", "on_behalf_of"], wrong) else {
        return AskerRequest::default();
    };
    AskerRequest {
        tool: optional_string(object, "tool", at, wrong),
        cwd: optional_string(object, "cwd", at, wrong),
        task: optional_string(object, "task", at, wrong),
        on_behalf_of: optional_string(object, "on_behalf_of", at, wrong),
    }
}

fn budget_of(value: &Value, wrong: &mut Vec<String>) -> BudgetRequest {
    let Some(object) = members(value, "/query/budget", &["records", "bytes", "ms"], wrong) else {
        return BudgetRequest::default();
    };
    BudgetRequest {
        records: object.get("records").cloned(),
        bytes: object.get("bytes").cloned(),
        ms: object.get("ms").cloned(),
    }
}

fn window_of(value: &Value, wrong: &mut Vec<String>) -> WindowRequest {
    let Some(object) = members(value, "/query/window", &["axis", "from", "to"], wrong) else {
        return WindowRequest::default();
    };
    WindowRequest {
        axis: object.get("axis").cloned(),
        from: object.get("from").cloned(),
        to: object.get("to").cloned(),
    }
}

/// The JSON Pointer of the member `name` of the object at `at` (RFC 6901).
fn pointer(at: &str, name: &str) -> String {
    format!("{at}/{}", name.replace('~', "~0").replace('/', "~1"))
}
