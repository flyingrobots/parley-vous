//! Pure reader rules for records a caller has already loaded.
use super::{
    Bridge,
    generated::{StandaloneRankOutcome, StandaloneRankRecord, StandaloneRankRequest},
    outcome::{self, Outcome as BridgeOutcome},
    payload,
};
use crate::read::{
    LoadedRecord, Outcome, PairStatus, SchemaRef, UnvalidatedWhy, Validation, View, fold_runs,
    is_shipped_pair, on_failure_surface, on_view_surface, rank_records, run_outcomes, tool_owned,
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

fn standalone_validation(record: &Map<String, Value>) -> Validation {
    let pair = record
        .get("_schema")
        .and_then(Value::as_object)
        .and_then(|s| {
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
        Some(schema) if is_shipped_pair(&schema.id, &schema.version) => {
            Validation::Validated { schema }
        }
        Some(schema) if schema.id.starts_with("parley-vous.") => Validation::Partial {
            schema,
            missing: Vec::new(),
            undecided: Vec::new(),
        },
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
    let validation = standalone_validation(&input.record);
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
        value: Value::Object(input.record),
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
    let records = request
        .records
        .into_iter()
        .enumerate()
        .map(|(index, input)| record_at(index, input))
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
