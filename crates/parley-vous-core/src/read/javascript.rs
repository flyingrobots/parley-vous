//! The JavaScript package returns the complete loaded-record envelope and applies its byte
//! budget to that envelope, including the record payload.
use super::{LoadedRecord, SchemaRef, UnvalidatedWhy, Validation};
use crate::read::object;
use alloc::string::String;
use serde_json::{Value, json};

fn pair(schema: &SchemaRef) -> Value {
    json!({"id":schema.id,"version":schema.version})
}

fn validation(v: &Validation) -> Value {
    match v {
        Validation::Validated { schema } => json!({"state":"validated","schema":pair(schema)}),
        Validation::Invalid { schema, errors } => {
            json!({"state":"invalid","schema":pair(schema),"errors":errors})
        }
        Validation::Partial {
            schema,
            missing,
            undecided,
        } => {
            let mut v = object(json!({"state":"partial","schema":pair(schema),"missing":missing}));
            if !undecided.is_empty() {
                v.insert(String::from("why"), json!("number_undecided"));
            }
            Value::Object(v)
        }
        Validation::Unvalidated { schema, why } => {
            json!({"state":"unvalidated","schema":schema.as_ref().map(pair),
            "why": match why {UnvalidatedWhy::ToolOwned=>"tool_owned",UnvalidatedWhy::NoSchemaRef=>"no_schema_ref"}})
        }
    }
}

fn metadata(r: &LoadedRecord) -> serde_json::Map<String, Value> {
    let mut v = object(json!({
        "run": r.run, "seq": r.seq, "event": r.event, "t": r.t,
        "file": r.file, "line": r.line, "copies": r.copies, "fromSidecar": r.from_sidecar,
        "projected": r.projected, "projectedBy": r.projected_by, "validation": validation(&r.validation)
    }));
    if r.run_held_back {
        v.insert(String::from("runHeldBack"), Value::Bool(true));
    }
    v
}

pub(crate) fn record(r: LoadedRecord) -> Value {
    let mut envelope = metadata(&r);
    if !r.restored_by.is_empty() {
        // Private bridge metadata. The host keeps it separately from a public loaded record.
        envelope.insert(String::from("restoredBy"), json!(r.restored_by));
    }
    envelope.insert(String::from("record"), r.value);
    Value::Object(envelope)
}

pub(super) fn record_bytes(r: &LoadedRecord) -> u64 {
    // The envelope already has fields. Adding its payload contributes a comma, the quoted
    // member name and the colon as well as the compact payload itself.
    let envelope = serde_json::to_string(&metadata(r)).map_or(0, |s| s.len());
    let body = crate::write::render_value(&r.value).map_or(0, |s| s.len());
    u64::try_from(
        envelope
            .saturating_add(body)
            .saturating_add(br#","record":"#.len()),
    )
    .unwrap_or(u64::MAX)
}
