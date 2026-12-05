//! Pure drill-down planning for packages that expose a preflight separately from recording a read.

use alloc::borrow::ToOwned;
use alloc::vec::Vec;
use serde_json::{Map, Value, json};

use super::{field, open, query_fields};
use crate::bridge::generated::{OpenPlanOutcome, OpenPlanRequest, OpenedId, ReadPlanRefusal};
use crate::bridge::{Bridge, outcome, payload};
use crate::read::{AcceptedQuery, OpenRefusalField, plan_open};

impl Bridge {
    /// Plans the supplied drill-down using the reader's own rules. This operation has no host,
    /// clock, or run handle. A semantic refusal returns every reason, in the reader's order.
    pub fn plan_open(bytes: &[u8]) -> Vec<u8> {
        let result = match payload::read::<OpenPlanRequest>(bytes, &payload::OPEN_PLAN_REQUEST) {
            Ok(input) => plan(&input.request),
            Err(error) => result(error),
        };
        payload::write(&result, &[])
    }
}

fn result(outcome: outcome::Outcome) -> OpenPlanOutcome {
    OpenPlanOutcome {
        outcome,
        query: None,
        records: None,
        refusals: None,
    }
}

fn plan(fields: &Map<alloc::string::String, Value>) -> OpenPlanOutcome {
    // These fields are an unvalidated question, not an already authored query record. Missing
    // and ill-typed ids must reach plan_open so its refusal can sit beside other missing fields.
    let mut shape = Vec::new();
    let common = query_fields(fields, &mut shape);
    let request = open::request(
        common,
        fields.get("records").unwrap_or(&Value::Null),
        &mut shape,
    );
    match plan_open(&request) {
        Ok(_) if !shape.is_empty() => {
            let pointers = shape
                .into_iter()
                .map(|p| p.replacen("/query", "/request", 1))
                .collect();
            result(outcome::pointing(outcome::PAYLOAD_INVALID, pointers))
        }
        Ok(plan) => OpenPlanOutcome {
            query: Some(query(plan.query())),
            records: Some(
                plan.records()
                    .iter()
                    .map(|id| OpenedId {
                        run: id.run.clone(),
                        seq: open::integer(id.seq),
                    })
                    .collect(),
            ),
            ..result(outcome::code("open.planned"))
        },
        Err(reasons) => OpenPlanOutcome {
            refusals: Some(
                reasons
                    .into_iter()
                    .map(|reason| ReadPlanRefusal {
                        code: reason.code.as_str().to_owned(),
                        field: match reason.field {
                            OpenRefusalField::Query(f) => field(f),
                            OpenRefusalField::Records => "records",
                        }
                        .to_owned(),
                        problem: reason.problem,
                        remedy: reason.remedy,
                        section: reason.section.to_owned(),
                    })
                    .collect(),
            ),
            ..result(outcome::code("open.refused"))
        },
    }
}

pub(super) fn query(plan: &AcceptedQuery) -> Map<alloc::string::String, Value> {
    let mut fields = Map::from_iter([
        ("asker".to_owned(), json!(plan.asker())),
        ("view".to_owned(), json!(plan.view().as_str())),
        ("window".to_owned(), json!(plan.window())),
        ("budget".to_owned(), json!(plan.budget())),
        ("budgetDefaulted".to_owned(), json!(plan.budget_defaulted())),
    ]);
    if let Some(note) = plan.note() {
        fields.insert("note".to_owned(), json!(note));
    }
    fields
}
