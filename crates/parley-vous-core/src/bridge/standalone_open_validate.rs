//! Standalone reader validation and drill-down bridge operations, touching no ports.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use serde_json::{Map, Value, json};

use super::generated::{
    OpenStandaloneOutcome, OpenStandaloneRequest, ValidateRecordOutcome, ValidateRecordRequest,
};
use super::{Bridge, outcome, payload};
use crate::messages::from_ordered_line;
use crate::read::{
    Bundle, Defect, DefectCode, Load, LoadedRecord, Opened, PairStatus, READER_DEPTH_LIMIT,
    RecordKey, ReuseEligibility, ReuseReason, Ruling, SidecarResolution, SidecarState,
    UnvalidatedWhy, Validation, Validator, open_in_order, open_one, record_bytes,
};
use crate::schema::{Verdict, validate_against};

impl Bridge {
    /// Validates a record against shipped schemas, checks whether a schema pair is shipped,
    /// or reports which candidate JSON Pointers require an integer under the record's schema.
    pub fn validate_record(request: &[u8]) -> Vec<u8> {
        let reply = match payload::read::<ValidateRecordRequest>(
            request,
            &payload::VALIDATE_RECORD_REQUEST,
        ) {
            Ok(req) => run_validate(&req),
            Err(outcome) => ValidateRecordOutcome {
                outcome,
                validation: None,
                has: None,
                integer_places: None,
            },
        };
        payload::write(&reply, &[])
    }

    /// Opens records from already-loaded bundles or applies a byte budget to already-opened
    /// outcomes, delegating to `read::open_one`, `read::open_in_order`, and `read::record_bytes`.
    pub fn open_standalone(request: &[u8]) -> Vec<u8> {
        let reply = match payload::read::<OpenStandaloneRequest>(
            request,
            &payload::OPEN_STANDALONE_REQUEST,
        ) {
            Ok(req) => run_open(&req),
            Err(outcome) => OpenStandaloneOutcome {
                outcome,
                opened_json: None,
            },
        };
        payload::write(&reply, &[])
    }
}

fn validate_err(pointer: &str) -> ValidateRecordOutcome {
    ValidateRecordOutcome {
        outcome: outcome::pointing(outcome::PAYLOAD_INVALID, vec![String::from(pointer)]),
        validation: None,
        has: None,
        integer_places: None,
    }
}

fn open_err(pointer: &str) -> OpenStandaloneOutcome {
    OpenStandaloneOutcome {
        outcome: outcome::pointing(outcome::PAYLOAD_INVALID, vec![String::from(pointer)]),
        opened_json: None,
    }
}

fn run_validate(req: &ValidateRecordRequest) -> ValidateRecordOutcome {
    let validator = Validator::shipped();
    match req.operation.as_str() {
        "has" => {
            let Some(id) = req.id.as_deref() else {
                return validate_err("/id");
            };
            let Some(version) = req.version.as_deref() else {
                return validate_err("/version");
            };
            ValidateRecordOutcome {
                outcome: outcome::code("read.validated"),
                validation: None,
                has: Some(validator.has(id, version)),
                integer_places: None,
            }
        }
        "validate" => {
            let Some(record_json) = req.record_json.as_deref() else {
                return validate_err("/recordJson");
            };
            let Ok(record) = from_ordered_line::<Value>(record_json) else {
                return validate_err("/recordJson");
            };
            if !record.is_object() {
                return validate_err("/recordJson");
            }
            let result = validator.validate(&record);
            ValidateRecordOutcome {
                outcome: outcome::code("read.validated"),
                validation: Some(validation_to_map(result)),
                has: None,
                integer_places: None,
            }
        }
        "integer-places" => {
            let Some(record_json) = req.record_json.as_deref() else {
                return validate_err("/recordJson");
            };
            let Ok(record) = from_ordered_line::<Value>(record_json) else {
                return validate_err("/recordJson");
            };
            if !record.is_object() {
                return validate_err("/recordJson");
            }
            let Some(places) = req.places.as_deref() else {
                return validate_err("/places");
            };
            let matched = integer_places_for(&validator, &record, places);
            ValidateRecordOutcome {
                outcome: outcome::code("read.validated"),
                validation: None,
                has: None,
                integer_places: Some(matched),
            }
        }
        _ => validate_err("/operation"),
    }
}

fn validation_to_map(result: Validation) -> Map<String, Value> {
    let mut map = Map::new();
    match result {
        Validation::Validated { schema } => {
            map.insert(String::from("state"), json!("validated"));
            map.insert(
                String::from("schema"),
                json!({ "id": schema.id, "version": schema.version }),
            );
        }
        Validation::Invalid { schema, errors } => {
            map.insert(String::from("state"), json!("invalid"));
            map.insert(
                String::from("schema"),
                json!({ "id": schema.id, "version": schema.version }),
            );
            map.insert(String::from("errors"), json!(errors));
        }
        Validation::Partial {
            schema,
            missing,
            undecided,
        } => {
            map.insert(String::from("state"), json!("partial"));
            map.insert(
                String::from("schema"),
                json!({ "id": schema.id, "version": schema.version }),
            );
            map.insert(String::from("missing"), json!(missing));
            if !undecided.is_empty() {
                map.insert(String::from("why"), json!("number_undecided"));
            }
        }
        Validation::Unvalidated { schema, why } => {
            map.insert(String::from("state"), json!("unvalidated"));
            map.insert(
                String::from("schema"),
                schema.map_or(Value::Null, |s| json!({ "id": s.id, "version": s.version })),
            );
            let why_str = match why {
                UnvalidatedWhy::ToolOwned => "tool_owned",
                UnvalidatedWhy::NoSchemaRef => "no_schema_ref",
            };
            map.insert(String::from("why"), json!(why_str));
        }
    }
    map
}

fn integer_places_for(validator: &Validator, record: &Value, places: &[String]) -> Vec<String> {
    let Some(stamp) = record.get("_schema").and_then(Value::as_object) else {
        return Vec::new();
    };
    let (Some(id), Some(version)) = (
        stamp.get("id").and_then(Value::as_str),
        stamp.get("version").and_then(Value::as_str),
    ) else {
        return Vec::new();
    };
    let Some(document) = validator.document(id, version) else {
        return Vec::new();
    };
    places
        .iter()
        .filter(|pointer| {
            let Some(steps) = parse_json_pointer(pointer) else {
                return false;
            };
            let Some(probe) = with_fraction(record, &steps) else {
                return false;
            };
            let at = if pointer.is_empty() {
                "/"
            } else {
                pointer.as_str()
            };
            match validate_against(document, &probe) {
                Verdict::Invalid(errors) => errors.iter().any(|e| reports_integer_type(e, at)),
                Verdict::Valid | Verdict::Undecided(_) => false,
            }
        })
        .cloned()
        .collect()
}

fn reports_integer_type(error: &str, at: &str) -> bool {
    let prefix = format!("{at} must be ");
    error
        .strip_prefix(&prefix)
        .is_some_and(|rest| rest.split(',').any(|t| t == "integer"))
}

fn parse_json_pointer(pointer: &str) -> Option<Vec<String>> {
    if pointer.is_empty() {
        return Some(Vec::new());
    }
    let rest = pointer.strip_prefix('/')?;
    let mut steps = Vec::new();
    for seg in rest.split('/') {
        if steps.len() >= READER_DEPTH_LIMIT {
            return None;
        }
        let mut out = String::with_capacity(seg.len());
        let mut chars = seg.chars();
        while let Some(ch) = chars.next() {
            if ch == '~' {
                match chars.next()? {
                    '0' => out.push('~'),
                    '1' => out.push('/'),
                    _ => return None,
                }
            } else {
                out.push(ch);
            }
        }
        steps.push(out);
    }
    Some(steps)
}

fn with_fraction(value: &Value, path: &[String]) -> Option<Value> {
    if path.len() > READER_DEPTH_LIMIT {
        return None;
    }
    let Some((head, rest)) = path.split_first() else {
        return Some(json!(0.5));
    };
    match value {
        Value::Object(map) => {
            let mut copy = map.clone();
            let next = match copy.get(head) {
                Some(child) => with_fraction(child, rest)?,
                None if rest.is_empty() => json!(0.5),
                None => with_fraction(&Value::Object(Map::new()), rest)?,
            };
            copy.insert(head.clone(), next);
            Some(Value::Object(copy))
        }
        Value::Array(items) => {
            let idx = head.parse::<usize>().ok()?;
            let mut copy = items.clone();
            let slot = copy.get_mut(idx)?;
            let next = with_fraction(slot, rest)?;
            *slot = next;
            Some(Value::Array(copy))
        }
        _ => None,
    }
}

fn run_open(req: &OpenStandaloneRequest) -> OpenStandaloneOutcome {
    let budget_bytes = match req.budget_bytes {
        Some(n) => {
            let Ok(b) = u64::try_from(n) else {
                return open_err("/budgetBytes");
            };
            Some(b)
        }
        None => None,
    };
    match req.operation.as_str() {
        "open-one" => {
            let Some([only]) = req.ids.as_deref() else {
                return open_err("/ids");
            };
            let Ok(seq) = u64::try_from(only.seq) else {
                return open_err("/ids/0/seq");
            };
            let id = RecordKey {
                run: only.run.clone(),
                seq,
            };
            let Some(bundles_json) = req.bundles_json.as_deref() else {
                return open_err("/bundlesJson");
            };
            let Ok(load) = parse_load(bundles_json) else {
                return open_err("/bundlesJson");
            };
            let own_run = req.own_run.as_deref().unwrap_or("");
            let opened = open_one(&load, own_run, &id);
            let out = json!([opened_to_value(opened)]);
            OpenStandaloneOutcome {
                outcome: outcome::code("read.opened"),
                opened_json: serde_json::to_string(&out).ok(),
            }
        }
        "open-in-order" => {
            let Some(ids_raw) = req.ids.as_deref() else {
                return open_err("/ids");
            };
            let mut ids = Vec::with_capacity(ids_raw.len());
            for (idx, item) in ids_raw.iter().enumerate() {
                let Ok(seq) = u64::try_from(item.seq) else {
                    return OpenStandaloneOutcome {
                        outcome: outcome::pointing(
                            outcome::PAYLOAD_INVALID,
                            vec![format!("/ids/{idx}/seq")],
                        ),
                        opened_json: None,
                    };
                };
                ids.push(RecordKey {
                    run: item.run.clone(),
                    seq,
                });
            }
            let Some(bundles_json) = req.bundles_json.as_deref() else {
                return open_err("/bundlesJson");
            };
            let Ok(load) = parse_load(bundles_json) else {
                return open_err("/bundlesJson");
            };
            let own_run = req.own_run.as_deref().unwrap_or("");
            let opened = open_in_order(&load, own_run, &ids, budget_bytes);
            let out = Value::Array(opened.into_iter().map(opened_to_value).collect());
            OpenStandaloneOutcome {
                outcome: outcome::code("read.opened"),
                opened_json: serde_json::to_string(&out).ok(),
            }
        }
        "apply-budget" => {
            let Some(outcomes_json) = req.outcomes_json.as_deref() else {
                return open_err("/outcomesJson");
            };
            let Ok(Value::Array(items)) = from_ordered_line::<Value>(outcomes_json) else {
                return open_err("/outcomesJson");
            };
            let Some(result) = apply_budget_json(items, budget_bytes) else {
                return open_err("/outcomesJson");
            };
            OpenStandaloneOutcome {
                outcome: outcome::code("read.opened"),
                opened_json: serde_json::to_string(&Value::Array(result)).ok(),
            }
        }
        _ => open_err("/operation"),
    }
}

fn apply_budget_json(items: Vec<Value>, budget_bytes: Option<u64>) -> Option<Vec<Value>> {
    let mut used: u64 = 0;
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let obj = item.as_object()?;
        let outcome_str = obj.get("outcome").and_then(Value::as_str)?;
        if outcome_str != "opened" {
            out.push(item);
            continue;
        }
        let Some(bound) = budget_bytes else {
            if obj.get("record").is_some_and(|v| !v.is_object())
                || obj.get("held").is_some_and(|v| !v.is_object())
            {
                return None;
            }
            out.push(item);
            continue;
        };
        let rec_cost = match obj.get("record") {
            Some(v) => record_object_bytes(v)?,
            None => 0,
        };
        let held_cost = match obj.get("held") {
            Some(v) => record_object_bytes(v)?,
            None => 0,
        };
        let cost = rec_cost.saturating_add(held_cost);
        if cost == 0 || used.saturating_add(cost) <= bound {
            used = used.saturating_add(cost);
            out.push(item);
        } else {
            let mut over = Map::new();
            over.insert(String::from("id"), obj.get("id")?.clone());
            over.insert(String::from("outcome"), json!("over_budget"));
            over.insert(String::from("bytes"), json!(cost));
            if let Some(bundle) = obj.get("bundle") {
                over.insert(String::from("bundle"), bundle.clone());
            }
            over.insert(
                String::from("problem"),
                json!(format!(
                    "the record occupies {cost} bytes and {} of the {bound}-byte budget remain, so it is not returned: a record is whole or absent",
                    bound.saturating_sub(used)
                )),
            );
            over.insert(
                String::from("remedy"),
                json!("ask for it again alone or under a larger budget.bytes; an id past the bound is not lost, and later ids that fit were still opened"),
            );
            out.push(Value::Object(over));
        }
    }
    Some(out)
}

fn record_object_bytes(value: &Value) -> Option<u64> {
    if !value.is_object() {
        return None;
    }
    let loaded = LoadedRecord {
        run: String::new(),
        seq: 0,
        event: None,
        t: None,
        file: String::new(),
        line: 0,
        copies: 1,
        from_sidecar: false,
        restored_by: Vec::new(),
        projected: false,
        projected_by: Vec::new(),
        value: value.clone(),
        violations: Vec::new(),
        pair: PairStatus::NoSchemaRef,
        run_held_back: false,
        opener_only: false,
        validation: Validation::Unvalidated {
            schema: None,
            why: UnvalidatedWhy::NoSchemaRef,
        },
        copies_disagree: false,
    };
    Some(record_bytes(&loaded))
}

fn parse_load(bundles_json: &str) -> Result<Load, ()> {
    let Value::Array(raw_bundles) = from_ordered_line::<Value>(bundles_json).map_err(|_| ())?
    else {
        return Err(());
    };
    let mut bundles = Vec::with_capacity(raw_bundles.len());
    for raw in raw_bundles {
        bundles.push(parse_bundle(&raw).ok_or(())?);
    }
    Ok(Load {
        bundles,
        ..Load::default()
    })
}

fn parse_bundle(value: &Value) -> Option<Bundle> {
    let obj = value.as_object()?;
    let run = obj.get("run")?.as_str()?.to_owned();
    let records = match obj.get("records") {
        None => Vec::new(),
        Some(Value::Array(arr)) => arr
            .iter()
            .map(parse_loaded_record)
            .collect::<Option<Vec<_>>>()?,
        Some(_) => return None,
    };
    let sidecars = match obj.get("sidecars") {
        None => Vec::new(),
        Some(Value::Array(arr)) => arr.iter().map(parse_sidecar).collect::<Option<Vec<_>>>()?,
        Some(_) => return None,
    };
    let defects = match obj.get("defects") {
        None => Vec::new(),
        Some(Value::Array(arr)) => arr.iter().map(parse_defect).collect::<Option<Vec<_>>>()?,
        Some(_) => return None,
    };
    let terminated = obj
        .get("terminated")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let status = match obj.get("status") {
        None | Some(Value::Null) => None,
        Some(v) => Some(value_to_u64(v)?),
    };
    let redacted = obj
        .get("redacted")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let reuse = match obj.get("reuse") {
        None => ReuseEligibility::default(),
        Some(v) => parse_reuse(v)?,
    };
    Some(Bundle {
        run,
        sources: Vec::new(),
        records,
        sidecars,
        projections: Vec::new(),
        defects,
        duplicates: 0,
        terminated,
        status,
        redacted,
        reuse,
        fold_refusals: Vec::new(),
    })
}

fn parse_loaded_record(value: &Value) -> Option<LoadedRecord> {
    let obj = value.as_object()?;
    let run = obj.get("run")?.as_str()?.to_owned();
    let seq = value_to_u64(obj.get("seq")?)?;
    let event = obj.get("event").and_then(Value::as_str).map(str::to_owned);
    let t = match obj.get("t") {
        None | Some(Value::Null) => None,
        Some(v) => Some(value_to_u64(v)?),
    };
    let file = obj
        .get("file")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let line = obj
        .get("line")
        .and_then(value_to_u64)
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or(0);
    let copies = obj
        .get("copies")
        .and_then(value_to_u64)
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or(1);
    let from_sidecar = obj
        .get("fromSidecar")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let restored_by = match obj.get("restoredBy") {
        None => Vec::new(),
        Some(Value::Array(arr)) => arr.iter().map(value_to_u64).collect::<Option<Vec<_>>>()?,
        Some(_) => return None,
    };
    let projected = obj
        .get("projected")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let record_val = obj.get("record")?.clone();
    if !record_val.is_object() {
        return None;
    }
    Some(LoadedRecord {
        run,
        seq,
        event,
        t,
        file,
        line,
        copies,
        from_sidecar,
        restored_by,
        projected,
        projected_by: Vec::new(),
        value: record_val,
        violations: Vec::new(),
        pair: PairStatus::NoSchemaRef,
        run_held_back: obj
            .get("runHeldBack")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        opener_only: false,
        validation: Validation::Unvalidated {
            schema: None,
            why: UnvalidatedWhy::NoSchemaRef,
        },
        copies_disagree: false,
    })
}

fn parse_sidecar(value: &Value) -> Option<SidecarResolution> {
    let obj = value.as_object()?;
    let source = match obj.get("source") {
        None | Some(Value::Null) => None,
        Some(v) => value_to_u64(v),
    };
    let seq = value_to_u64(obj.get("seq")?)?;
    let path = obj.get("path")?.as_str()?.to_owned();
    let resolved = obj
        .get("resolved")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let state = parse_sidecar_state(obj.get("state")?.as_str()?)?;
    let (declared_bytes, declared_sha256) = match obj.get("declared").and_then(Value::as_object) {
        Some(decl) => (
            match decl.get("bytes") {
                None | Some(Value::Null) => None,
                Some(v) => value_to_u64(v),
            },
            decl.get("sha256")
                .and_then(Value::as_str)
                .map(str::to_owned),
        ),
        None => (
            match obj.get("declaredBytes") {
                None | Some(Value::Null) => None,
                Some(v) => value_to_u64(v),
            },
            obj.get("declaredSha256")
                .and_then(Value::as_str)
                .map(str::to_owned),
        ),
    };
    let actual = match obj.get("actual").and_then(Value::as_object) {
        Some(act) => match (
            act.get("bytes").and_then(value_to_u64),
            act.get("sha256").and_then(Value::as_str),
        ) {
            (Some(b), Some(s)) => Some((b, s.to_owned())),
            _ => None,
        },
        None => match (
            obj.get("actualBytes").and_then(value_to_u64),
            obj.get("actualSha256").and_then(Value::as_str),
        ) {
            (Some(b), Some(s)) => Some((b, s.to_owned())),
            _ => None,
        },
    };
    let matches_record = obj
        .get("matchesRecord")
        .and_then(Value::as_bool)
        .unwrap_or(state == SidecarState::Intact);
    let disagrees = obj
        .get("disagrees")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    Some(SidecarResolution {
        source,
        seq,
        path,
        resolved,
        state,
        declared_bytes,
        declared_sha256,
        actual,
        matches_record,
        disagrees,
        receipt_file: None,
        path_state: crate::read::SidecarPathState::Present,
    })
}

fn parse_sidecar_state(s: &str) -> Option<SidecarState> {
    Some(match s {
        "intact" => SidecarState::Intact,
        "missing" => SidecarState::Missing,
        "unreadable" => SidecarState::Unreadable,
        "digest_mismatch" => SidecarState::DigestMismatch,
        "bytes_mismatch" => SidecarState::BytesMismatch,
        "escapes_bundle" => SidecarState::EscapesBundle,
        "number_unrepresentable" => SidecarState::NumberUnrepresentable,
        "unparseable" => SidecarState::Unparseable,
        "wrong_record" => SidecarState::WrongRecord,
        "unchecked" => SidecarState::Unchecked,
        _ => return None,
    })
}

fn parse_defect(value: &Value) -> Option<Defect> {
    let obj = value.as_object()?;
    let code = parse_defect_code(obj.get("code")?.as_str()?)?;
    let file = obj
        .get("file")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let line = obj
        .get("line")
        .and_then(value_to_u64)
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or(0);
    let seq = match obj.get("seq") {
        None | Some(Value::Null) => None,
        Some(v) => value_to_u64(v),
    };
    let problem = obj
        .get("problem")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let raw = obj.get("raw").and_then(Value::as_str).map_or_else(
        || alloc::sync::Arc::from([]),
        |s| alloc::sync::Arc::from(s.as_bytes()),
    );
    Some(Defect {
        code,
        section: "§1.4",
        file,
        line,
        problem,
        run: obj.get("run").and_then(Value::as_str).map(str::to_owned),
        seq,
        raw,
        run_is_escaped: obj
            .get("runIsEscaped")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    })
}

fn parse_defect_code(s: &str) -> Option<DefectCode> {
    Some(match s {
        "line.quarantined" => DefectCode::Quarantined,
        "line.blank" => DefectCode::Blank,
        "line.no_envelope" => DefectCode::NoEnvelope,
        "line.unterminated" => DefectCode::Unterminated,
        "line.number_unrepresentable" => DefectCode::NumberUnrepresentable,
        "line.beyond_reader_limit" => DefectCode::BeyondReaderLimit,
        "receipt.unreadable" => DefectCode::ReceiptUnreadable,
        "history.unreadable" => DefectCode::HistoryUnreadable,
        "receipt.location_unreadable" => DefectCode::LocationUnreadable,
        "receipt.state_base_unavailable" => DefectCode::StateBaseUnavailable,
        "copies.disagree" => DefectCode::CopiesDisagree,
        "copies.projected_disagree" => DefectCode::CopiesProjectedDisagree,
        "sidecar.missing" => DefectCode::SidecarMissing,
        "sidecar.unreadable" => DefectCode::SidecarUnreadable,
        "sidecar.digest_mismatch" => DefectCode::SidecarDigestMismatch,
        "sidecar.bytes_mismatch" => DefectCode::SidecarBytesMismatch,
        "sidecar.escapes_bundle" => DefectCode::SidecarEscapesBundle,
        "sidecar.unparseable" => DefectCode::SidecarUnparseable,
        "sidecar.number_unrepresentable" => DefectCode::SidecarNumberUnrepresentable,
        "sidecar.wrong_record" => DefectCode::SidecarWrongRecord,
        "record.invalid" => DefectCode::RecordInvalid,
        "record.unknown_pair" => DefectCode::RecordUnknownPair,
        "record.number_undecided" => DefectCode::RecordUndecided,
        _ => return None,
    })
}

fn parse_reuse(value: &Value) -> Option<ReuseEligibility> {
    let obj = value.as_object()?;
    let unavailable = obj
        .get("unavailable")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let reasons = obj
        .get("reasons")
        .and_then(Value::as_array)
        .map_or_default(|arr| {
            arr.iter()
                .filter_map(|r| parse_reuse_reason(r.as_str()?))
                .collect::<Vec<_>>()
        });
    Some(ReuseEligibility {
        unavailable,
        reasons,
    })
}

fn parse_reuse_reason(s: &str) -> Option<ReuseReason> {
    match s {
        "receipt.no_end" => Some(ReuseReason::NoEnd),
        "end.status_nonzero" => Some(ReuseReason::StatusNonzero),
        "receipt.redacted" => Some(ReuseReason::Redacted),
        "end.multiple" => Some(ReuseReason::EndMultiple),
        "end.unverified" => Some(ReuseReason::EndUnverified),
        "end.not_last" => Some(ReuseReason::EndNotLast),
        "end.redaction_unstated" => Some(ReuseReason::RedactionUnstated),
        "inv.unestablished" => Some(ReuseReason::InvPairUnestablished),
        "inv.conflict" => Some(ReuseReason::InvPairConflict),
        other => {
            if let Some(state) = other.strip_prefix("sidecar.").and_then(parse_sidecar_state) {
                Some(ReuseReason::Sidecar(state))
            } else {
                parse_defect_code(other).map(ReuseReason::Defect)
            }
        }
    }
}

fn value_to_u64(v: &Value) -> Option<u64> {
    v.as_number()?.to_string().parse::<u64>().ok()
}

fn opened_to_value(entry: Opened) -> Value {
    let mut map = Map::new();
    map.insert(
        String::from("id"),
        json!({ "run": entry.id.run, "seq": entry.id.seq }),
    );
    map.insert(String::from("outcome"), json!(entry.outcome.as_str()));
    if let Some(record) = entry.record {
        map.insert(String::from("record"), record.value);
    }
    if let Some(held) = entry.held {
        map.insert(String::from("held"), held.value);
    }
    if let Some(sidecar) = entry.sidecar {
        map.insert(String::from("sidecar"), sidecar_to_value(sidecar));
    }
    if let Some(bytes) = entry.bytes {
        map.insert(String::from("bytes"), json!(bytes));
    }
    if let Some(bundle) = entry.bundle {
        map.insert(String::from("bundle"), ruling_to_value(bundle));
    }
    if let Some(problem) = entry.problem {
        map.insert(String::from("problem"), json!(problem));
    }
    if let Some(remedy) = entry.remedy {
        map.insert(String::from("remedy"), json!(remedy));
    }
    Value::Object(map)
}

fn sidecar_to_value(s: SidecarResolution) -> Value {
    let state = match s.state {
        SidecarState::Intact => "intact",
        SidecarState::Missing => "missing",
        SidecarState::Unreadable => "unreadable",
        SidecarState::DigestMismatch => "digest_mismatch",
        SidecarState::BytesMismatch => "bytes_mismatch",
        SidecarState::EscapesBundle => "escapes_bundle",
        SidecarState::NumberUnrepresentable => "number_unrepresentable",
        SidecarState::Unparseable => "unparseable",
        SidecarState::WrongRecord => "wrong_record",
        SidecarState::Unchecked => "unchecked",
    };
    let mut map = Map::new();
    if let Some(source) = s.source {
        map.insert(String::from("source"), json!(source));
    }
    map.insert(String::from("seq"), json!(s.seq));
    map.insert(String::from("path"), json!(s.path));
    if let Some(resolved) = s.resolved {
        map.insert(String::from("resolved"), json!(resolved));
    }
    map.insert(String::from("state"), json!(state));
    if let Some(declared_bytes) = s.declared_bytes {
        map.insert(String::from("declaredBytes"), json!(declared_bytes));
    }
    if let Some(declared_sha256) = s.declared_sha256 {
        map.insert(String::from("declaredSha256"), json!(declared_sha256));
    }
    if let Some((actual_bytes, actual_sha256)) = s.actual {
        map.insert(String::from("actualBytes"), json!(actual_bytes));
        map.insert(String::from("actualSha256"), json!(actual_sha256));
    }
    map.insert(String::from("matchesRecord"), json!(s.matches_record));
    map.insert(String::from("disagrees"), json!(s.disagrees));
    Value::Object(map)
}

fn ruling_to_value(r: Ruling) -> Value {
    let mut map = Map::new();
    map.insert(String::from("terminated"), json!(r.terminated));
    if let Some(status) = r.status {
        map.insert(String::from("status"), json!(status));
    }
    map.insert(String::from("redacted"), json!(r.redacted));
    map.insert(
        String::from("reuse"),
        json!({
            "unavailable": r.reuse.unavailable,
            "reasons": r.reuse.reasons.into_iter().map(ReuseReason::as_str).collect::<Vec<_>>(),
        }),
    );
    Value::Object(map)
}

#[cfg(test)]
mod tests {
    use super::{parse_json_pointer, with_fraction};
    use crate::read::READER_DEPTH_LIMIT;
    use alloc::string::String;
    use alloc::vec;
    use alloc::vec::Vec;
    use serde_json::json;

    #[test]
    fn with_fraction_rejects_pointer_deeper_than_reader_depth_limit() {
        let root = json!({});
        let too_deep: Vec<String> = vec![String::from("a"); READER_DEPTH_LIMIT + 1];
        assert!(with_fraction(&root, &too_deep).is_none());

        let ptr_too_deep = "/a".repeat(READER_DEPTH_LIMIT + 1);
        assert!(parse_json_pointer(&ptr_too_deep).is_none());

        let at_limit = "/a".repeat(READER_DEPTH_LIMIT);
        let parsed = parse_json_pointer(&at_limit);
        assert!(
            parsed
                .as_ref()
                .is_some_and(|s| s.len() == READER_DEPTH_LIMIT)
        );

        let Some(normal) = parse_json_pointer("/missing/nested/leaf") else {
            panic!("valid pointer should parse");
        };
        assert_eq!(
            with_fraction(&root, &normal),
            Some(json!({ "missing": { "nested": { "leaf": 0.5 } } }))
        );
    }
}
