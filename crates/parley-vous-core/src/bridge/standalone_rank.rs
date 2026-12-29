//! Pure reader rules for records a caller has already loaded.
use super::{
    Bridge,
    generated::{StandaloneRankOutcome, StandaloneRankRecord, StandaloneRankRequest},
    outcome::{self, Outcome as BridgeOutcome},
    payload,
};
use crate::read::{
    LoadedRecord, Outcome, PairStatus, SchemaRef, UnvalidatedWhy, Validation, Validator, View,
    fold_runs, on_failure_surface, on_view_surface, rank_records, run_outcomes, tool_owned,
};
use alloc::{
    boxed::Box,
    collections::{BTreeMap, BTreeSet},
    format,
    string::String,
    vec,
    vec::Vec,
};
use serde_json::{Map, Value, json};

impl Bridge {
    /// Runs a standalone rank, outcome, fold or surface rule without using any ports.
    pub fn rank_standalone(&self, request: &[u8]) -> Vec<u8> {
        let result =
            payload::read::<StandaloneRankRequest>(request, &payload::STANDALONE_RANK_REQUEST)
                .map_err(Box::new)
                .and_then(decide)
                .unwrap_or_else(|refusal| empty(*refusal));
        payload::write(&result, &[])
    }
}

fn empty(outcome: BridgeOutcome) -> StandaloneRankOutcome {
    StandaloneRankOutcome {
        outcome,
        ranking: None,
        outcomes: None,
        folding: None,
        matches: None,
    }
}

fn invalid(path: impl Into<String>) -> BridgeOutcome {
    outcome::pointing(outcome::PAYLOAD_INVALID, vec![path.into()])
}

fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => Map::new(),
    }
}

fn protocol_schema_id(record: &Map<String, Value>) -> Option<&str> {
    record
        .get("_schema")
        .and_then(Value::as_object)
        .and_then(|s| s.get("id"))
        .and_then(Value::as_str)
        .filter(|id| id.starts_with("parley-vous."))
}

fn standalone_validation(value: &Value, validator: Option<&Validator>) -> Validation {
    let Some(map) = value.as_object() else {
        return Validation::Unvalidated {
            schema: None,
            why: UnvalidatedWhy::NoSchemaRef,
        };
    };
    if protocol_schema_id(map).is_some()
        && let Some(validator) = validator
    {
        return validator.validate(value);
    }
    let pair = map.get("_schema").and_then(Value::as_object).and_then(|s| {
        let id = s
            .get("id")
            .and_then(Value::as_str)
            .filter(|v| !v.is_empty())?;
        let version = s
            .get("version")
            .and_then(Value::as_str)
            .filter(|v| !v.is_empty())?;
        Some(SchemaRef {
            id: String::from(id),
            version: String::from(version),
        })
    });
    match pair {
        Some(schema) => Validation::Unvalidated {
            schema: Some(schema),
            why: UnvalidatedWhy::ToolOwned,
        },
        None => Validation::Unvalidated {
            schema: None,
            why: UnvalidatedWhy::NoSchemaRef,
        },
    }
}

fn record_at(
    index: usize,
    input: StandaloneRankRecord,
    validator: Option<&Validator>,
) -> Result<LoadedRecord, Box<BridgeOutcome>> {
    let seq =
        u64::try_from(input.seq).map_err(|_| Box::new(invalid(format!("/records/{index}/seq"))))?;
    let t = input
        .t
        .map(u64::try_from)
        .transpose()
        .map_err(|_| Box::new(invalid(format!("/records/{index}/t"))))?;
    let restored_by = input
        .restored_by
        .unwrap_or_default()
        .into_iter()
        .map(|seq| {
            u64::try_from(seq)
                .map_err(|_| Box::new(invalid(format!("/records/{index}/restoredBy"))))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let value = Value::Object(input.record);
    let validation = standalone_validation(&value, validator);
    // No rule in this operation uses physical file metadata. These synthetic source lines
    // retain the input position through ranking's clones without changing record identity.
    Ok(LoadedRecord {
        run: input.run,
        seq,
        event: input.event,
        t,
        file: String::new(),
        line: index + 1,
        copies: 1,
        from_sidecar: !restored_by.is_empty(),
        restored_by,
        projected: false,
        projected_by: Vec::new(),
        value,
        violations: Vec::new(),
        pair: PairStatus::NoSchemaRef,
        run_held_back: input.run_held_back.unwrap_or(false),
        opener_only: false,
        validation,
        copies_disagree: false,
    })
}

fn outcome_values(outcomes: BTreeMap<String, Outcome>) -> Map<String, Value> {
    outcomes
        .into_iter()
        .map(|(run, outcome)| (run, json!(outcome.as_str())))
        .collect()
}

fn input_outcomes(
    raw: Map<String, Value>,
) -> Result<BTreeMap<String, Outcome>, Box<BridgeOutcome>> {
    raw.into_iter()
        .map(|(run, token)| {
            let outcome = match token.as_str() {
                Some("failed") => Outcome::Failed,
                Some("succeeded") => Outcome::Succeeded,
                Some("undetermined") => Outcome::Undetermined,
                _ => return Err(Box::new(invalid("/outcomes"))),
            };
            Ok((run, outcome))
        })
        .collect()
}

fn decide(request: StandaloneRankRequest) -> Result<StandaloneRankOutcome, Box<BridgeOutcome>> {
    let mut result = empty(outcome::code("read.rule_applied"));
    let view = request
        .view
        .as_deref()
        .map(|token| View::parse(token).ok_or_else(|| Box::new(invalid("/view"))))
        .transpose()?;
    let require_view = || view.ok_or_else(|| Box::new(invalid("/view")));
    let validator = matches!(request.operation.as_str(), "rank" | "outcomes" | "fold").then(|| {
        Validator::shipped_for_ids(
            request
                .records
                .iter()
                .filter_map(|r| protocol_schema_id(&r.record)),
        )
    });
    let records = request
        .records
        .into_iter()
        .enumerate()
        .map(|(index, input)| record_at(index, input, validator.as_ref()))
        .collect::<Result<Vec<_>, _>>()?;
    let refs: Vec<_> = records.iter().collect();
    let one = || match records.as_slice() {
        [record] => Ok(record),
        _ => Err(Box::new(invalid("/records"))),
    };

    match request.operation.as_str() {
        "rank" => result.ranking = Some(ranking(require_view()?, &refs)),
        "outcomes" => result.outcomes = Some(outcome_values(run_outcomes(&refs))),
        "fold" => {
            let outcomes = request.outcomes.map(input_outcomes).transpose()?;
            let held_back: BTreeSet<String> =
                request.held_back.unwrap_or_default().into_iter().collect();
            result.folding = Some(folding(&refs, outcomes.as_ref(), view, &held_back));
        }
        "tool-owned" => result.matches = Some(tool_owned(one()?)),
        "failure-surface" => result.matches = Some(on_failure_surface(one()?)),
        "view-surface" => result.matches = Some(on_view_surface(require_view()?, one()?)),
        "implies-change" => result.matches = Some(require_view()?.implies_change()),
        _ => return Err(Box::new(invalid("/operation"))),
    }
    Ok(result)
}

fn ranking(view: View, records: &[&LoadedRecord]) -> Map<String, Value> {
    let result = rank_records(view, records);
    let ranked: Vec<_> = result
        .ranked
        .into_iter()
        .map(|ranked| {
            json!({
                "index": ranked.record.line - 1,
                "rank": ranked.rank,
                "tier": ranked.tier.as_str(),
                "outcome": ranked.outcome.as_str(),
                "why": ranked.why,
            })
        })
        .collect();
    object(json!({
        "view": result.view.as_str(),
        "impliesChange": result.implies_change,
        "ranked": ranked,
        "outcomes": outcome_values(result.outcomes),
        "counts": {
            "failure": result.counts.failure,
            "surface": result.counts.surface,
            "other": result.counts.other,
            "failedRuns": result.counts.failed_runs,
            "undeterminedRuns": result.counts.undetermined_runs,
            "succeededRuns": result.counts.succeeded_runs,
        }
    }))
}

fn folding(
    records: &[&LoadedRecord],
    outcomes: Option<&BTreeMap<String, Outcome>>,
    view: Option<View>,
    held_back: &BTreeSet<String>,
) -> Map<String, Value> {
    let result = fold_runs(records, outcomes, view, held_back);
    let indices: Vec<_> = result
        .records
        .iter()
        .map(|record| record.line - 1)
        .collect();
    let folds: Map<String, Value> = result
        .folds
        .into_iter()
        .map(|(run, fold)| {
            (
                run,
                json!({
                    "others": fold.others, "records": fold.records, "stands_for": fold.stands_for,
                }),
            )
        })
        .collect();
    object(json!({ "indices": indices, "folds": folds, "folded": result.folded }))
}
