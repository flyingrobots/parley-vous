//! Validating a record against the schema for its exact pair (spec §4.5, §4.6).

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::Value;

use super::shipped::SHIPPED;
use crate::number::{compare, is_integer};
use crate::schema::{Verdict, validate_against};

/// The identity a line advertises: `_schema.id` and `_schema.version`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaRef {
    /// `_schema.id`.
    pub id: String,
    /// `_schema.version`.
    pub version: String,
}

/// Why a record was not validated at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnvalidatedWhy {
    /// A tool's own type (§4.6).
    ToolOwned,
    /// The line advertises no pair.
    NoSchemaRef,
}

/// What validating a record found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Validation {
    /// Validated against the schema for this exact pair.
    Validated {
        /// The pair.
        schema: SchemaRef,
    },
    /// The exact pair's schema, or the envelope's bound, refused it.
    Invalid {
        /// The pair.
        schema: SchemaRef,
        /// What is wrong, each as `<pointer> <message>`.
        errors: Vec<String>,
    },
    /// The core checked the envelope and not the contract (§4.5): a `parley-vous.*` pair the core
    /// ships no schema for, or a keyword of a schema it could not decide.
    Partial {
        /// The pair.
        schema: SchemaRef,
        /// The envelope fields that are missing or malformed.
        missing: Vec<String>,
        /// The keywords whose verdict could not be decided; empty for an unshipped pair.
        undecided: Vec<String>,
    },
    /// Not validated: a tool's own type, or a line that advertises no pair.
    Unvalidated {
        /// The pair it advertises, if it does.
        schema: Option<SchemaRef>,
        /// Why.
        why: UnvalidatedWhy,
    },
}

/// The identity of a schema from its `$id`: the name and the version are the last two segments.
fn pair_of_id(schema: &Value) -> Option<(String, String)> {
    let id = schema.get("$id")?.as_str()?;
    let (rest, version) = id.rsplit_once('/')?;
    let name = rest.rsplit('/').next()?;
    Some((name.to_owned(), version.to_owned()))
}

/// The shipped schemas, ready to validate against.
#[derive(Debug)]
pub struct Validator {
    schemas: Vec<(String, String, Value)>,
}

impl Default for Validator {
    fn default() -> Self {
        Self::shipped()
    }
}

/// The fields §1.3 puts on every line.
const ENVELOPE_KEYS: [&str; 6] = ["event", "t", "seq", "run", "producer", "_schema"];

fn envelope_gaps(record: &Value) -> Vec<String> {
    let Some(map) = record.as_object() else {
        return ENVELOPE_KEYS.iter().map(|k| (*k).to_owned()).collect();
    };
    let mut missing: Vec<String> = ENVELOPE_KEYS
        .iter()
        .filter(|k| !map.contains_key(**k))
        .map(|k| (*k).to_owned())
        .collect();
    let count = |key: &str| {
        map.get(key).and_then(Value::as_number).is_some_and(|n| {
            let t = n.to_string();
            is_integer(&t) == Some(true)
                && compare(&t, "0").is_some_and(|o| o != core::cmp::Ordering::Less)
        })
    };
    for key in ["t", "seq"] {
        if map.contains_key(key) && !count(key) {
            missing.push(key.to_owned());
        }
    }
    if map
        .get("run")
        .is_some_and(|r| r.as_str().is_none_or(str::is_empty))
    {
        missing.push("run".to_owned());
    }
    if map.get("producer").is_some_and(|p| {
        p.as_object().is_none_or(|obj| {
            obj.get("tool")
                .and_then(Value::as_str)
                .is_none_or(str::is_empty)
                || obj
                    .get("v")
                    .and_then(Value::as_str)
                    .is_none_or(str::is_empty)
                || obj
                    .get("hostname")
                    .and_then(Value::as_str)
                    .is_none_or(str::is_empty)
                || obj.get("pid").is_some_and(|pid| {
                    pid.as_number().is_none_or(|n| {
                        let t = n.to_string();
                        is_integer(&t) != Some(true)
                            || compare(&t, "0").is_none_or(|o| o == core::cmp::Ordering::Less)
                            || compare(&t, "9007199254740991")
                                .is_none_or(|o| o == core::cmp::Ordering::Greater)
                    })
                })
                || obj
                    .get("instance")
                    .is_some_and(|i| i.as_str().is_none_or(str::is_empty))
        })
    }) {
        missing.push("producer".to_owned());
    }
    if map.get("event").is_some_and(|e| !e.is_string()) {
        missing.push("event".to_owned());
    }
    if let Some(stamp) = map.get("_schema")
        && !(stamp.get("id").is_some_and(Value::is_string)
            && stamp.get("version").is_some_and(Value::is_string))
    {
        missing.push("_schema".to_owned());
    }
    missing.sort();
    missing.dedup();
    missing
}

fn schema_ref(record: &Value) -> Option<SchemaRef> {
    let stamp = record.get("_schema")?;
    let (id, version) = (stamp.get("id")?.as_str()?, stamp.get("version")?.as_str()?);
    (!id.is_empty() && !version.is_empty()).then(|| SchemaRef {
        id: id.to_owned(),
        version: version.to_owned(),
    })
}

/// What spec §1.5 says of `t` and `seq` on any line, whatever its schema: an integer from 0 to 2^53-1.
fn envelope_bound(record: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    for key in ["t", "seq"] {
        if let Some(Value::Number(n)) = record.get(key) {
            let text = n.to_string();
            if compare(&text, "9007199254740991") == Some(core::cmp::Ordering::Greater) {
                errors.push(format!("/{key} must be <= 9007199254740991"));
            } else if compare(&text, "0") == Some(core::cmp::Ordering::Less) {
                errors.push(format!("/{key} must be >= 0"));
            }
        }
    }
    errors
}

/// Checks `loss` and `coverage` legal-combinations rules for `parley-vous.lens` 2.0.0.
fn check_lens_loss_rules(root: &serde_json::Map<String, Value>, errors: &mut Vec<String>) {
    let coverage = root.get("coverage").and_then(Value::as_object);
    let inventory = coverage
        .and_then(|c| c.get("inventory"))
        .and_then(Value::as_str);
    let examined = coverage
        .and_then(|c| c.get("examined"))
        .and_then(Value::as_str);
    let Some(loss) = root.get("loss").and_then(Value::as_object) else {
        return;
    };
    let bound = loss.get("bound").and_then(Value::as_str);

    if bound == Some("none_in_scope") {
        if let Some(by) = loss.get("by").and_then(Value::as_array)
            && !by.is_empty()
        {
            errors.push(String::from(
                "/loss/by must be empty when /loss/bound is \"none_in_scope\"",
            ));
        }
        if examined != Some("whole") {
            errors.push(String::from(
                "/coverage/examined must be \"whole\" when /loss/bound is \"none_in_scope\"",
            ));
        }
        if inventory != Some("established") {
            errors.push(String::from(
                "/coverage/inventory must be \"established\" when /loss/bound is \"none_in_scope\"",
            ));
        }
    }

    if inventory == Some("unknown") && bound.is_some_and(|b| b != "unknown") {
        errors.push(String::from(
            "/loss/bound must be \"unknown\" when /coverage/inventory is \"unknown\"",
        ));
    }

    if let (Some(Value::Number(folded)), Some(Value::Number(excluded))) =
        (loss.get("folded"), loss.get("excluded"))
        && compare(&folded.to_string(), &excluded.to_string()) == Some(core::cmp::Ordering::Greater)
    {
        errors.push(String::from("/loss/folded must be <= /loss/excluded"));
    }

    if let Some(by) = loss.get("by").and_then(Value::as_array) {
        for (i, entry) in by.iter().enumerate() {
            let Some(obj) = entry.as_object() else {
                continue;
            };
            let kind = obj.get("kind").and_then(Value::as_str);
            let quantity = obj.get("quantity").and_then(Value::as_str);
            let has_count = obj.contains_key("count");

            if quantity == Some("unknown") && has_count {
                errors.push(format!(
                    "/loss/by/{i}/count is forbidden when quantity is \"unknown\""
                ));
            }
            if kind == Some("not_permitted") {
                if quantity != Some("unknown") {
                    errors.push(format!(
                        "/loss/by/{i}/quantity must be \"unknown\" when kind is \"not_permitted\""
                    ));
                }
                if has_count {
                    errors.push(format!(
                        "/loss/by/{i}/count is forbidden when kind is \"not_permitted\""
                    ));
                }
            }
        }
    }
}

fn forbid_members(
    prefix: &str,
    obj: &serde_json::Map<String, Value>,
    terminal: &str,
    keys: &[&str],
    errors: &mut Vec<String>,
) {
    for key in keys {
        if obj.contains_key(*key) {
            errors.push(format!(
                "{prefix}/{key} is forbidden when terminal is \"{terminal}\""
            ));
        }
    }
}

/// Checks `runs[].reported` legal-combinations rules for `parley-vous.lens` 2.0.0.
fn check_lens_reported_rules(
    i: usize,
    reported: &serde_json::Map<String, Value>,
    errors: &mut Vec<String>,
) {
    let prefix = format!("/runs/{i}/reported");
    let terminal = reported.get("terminal").and_then(Value::as_str);
    let require_source = |errs: &mut Vec<String>, t: &str| {
        if !reported.contains_key("source") {
            errs.push(format!(
                "{prefix}/source is required when terminal is \"{t}\""
            ));
        }
    };

    match terminal {
        Some("end") => {
            match reported.get("code") {
                None => errors.push(format!(
                    "{prefix}/code is required when terminal is \"end\""
                )),
                Some(Value::Number(n))
                    if compare(&n.to_string(), "3") == Some(core::cmp::Ordering::Equal) =>
                {
                    errors.push(format!("{prefix}/code must not be 3 (spec §3.4)"));
                }
                _ => {}
            }
            require_source(errors, "end");
            forbid_members(&prefix, reported, "end", &["codes"], errors);
        }
        Some("conflicting") => {
            match reported.get("codes").and_then(Value::as_array) {
                None => errors.push(format!(
                    "{prefix}/codes is required when terminal is \"conflicting\""
                )),
                Some(codes) => {
                    let mut prev: Option<String> = None;
                    for (j, code_val) in codes.iter().enumerate() {
                        let Some(n) = code_val.as_number() else {
                            continue;
                        };
                        let cur = n.to_string();
                        if let Some(p) = prev.as_deref()
                            && compare(&cur, p).is_none_or(|o| o != core::cmp::Ordering::Greater)
                        {
                            errors.push(format!(
                                "{prefix}/codes/{j} must be strictly ascending and distinct"
                            ));
                        }
                        prev = Some(cur);
                    }
                }
            }
            forbid_members(
                &prefix,
                reported,
                "conflicting",
                &["code", "source"],
                errors,
            );
        }
        Some(t @ ("end_unusable" | "startup_failed")) => {
            require_source(errors, t);
            forbid_members(&prefix, reported, t, &["code", "codes"], errors);
        }
        Some(t @ ("not_interpreted" | "none_in_window")) => {
            if t == "not_interpreted" && !reported.contains_key("unread") {
                errors.push(format!(
                    "{prefix}/unread is required when terminal is \"not_interpreted\""
                ));
            }
            forbid_members(&prefix, reported, t, &["code", "codes", "source"], errors);
        }
        _ => {}
    }
}

/// Checks legal-combinations rules for `parley-vous.lens` 2.0.0 that the SDL's JSON Schema
/// directives cannot state (issue #566, OG-46).
fn check_lens_rules(record: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    let Some(root) = record.as_object() else {
        return errors;
    };
    check_lens_loss_rules(root, &mut errors);
    if let Some(runs) = root.get("runs").and_then(Value::as_array) {
        for (i, run_entry) in runs.iter().enumerate() {
            let Some(obj) = run_entry.as_object() else {
                continue;
            };
            if let Some(reported) = obj.get("reported").and_then(Value::as_object) {
                check_lens_reported_rules(i, reported, &mut errors);
            }
            if let Some(assessment) = obj.get("assessment").and_then(Value::as_object)
                && assessment.get("status").and_then(Value::as_str) == Some("not_assessed")
                && assessment.contains_key("support")
            {
                errors.push(format!(
                    "/runs/{i}/assessment/support is forbidden when status is \"not_assessed\""
                ));
            }
        }
    }
    errors
}

fn check_record_rules(schema: &SchemaRef, record: &Value) -> Vec<String> {
    let mut errors = invocation_pair_errors(schema, record);
    if schema.id == "parley-vous.lens" && schema.version == "2.0.0" {
        errors.extend(check_lens_rules(record));
    }
    errors
}

/// Checks the invocation-pair rule (contracts Table 5): on a carrier object, `inv` and
/// `inv_derivation` are either both present or both absent.
fn check_inv_pair(obj: &Value, pointer_prefix: &str, errors: &mut Vec<String>) {
    let has_inv = obj.get("inv").is_some();
    let has_derivation = obj.get("inv_derivation").is_some();
    if has_inv && !has_derivation {
        errors.push(format!(
            "{pointer_prefix}/inv_derivation is required when inv is present"
        ));
    } else if has_derivation && !has_inv {
        errors.push(format!(
            "{pointer_prefix}/inv_derivation is invalid without inv"
        ));
    }
}

/// Checks the line-level invocation-pair rule on every carrier whose generated schema does not
/// already enforce it (`parley-vous.cache.hit@2.0.0` requires both members in its schema).
///
/// Frozen `parley-vous.lens@1.0.0` predates `inv_derivation`, so lens run sections are checked
/// only on `parley-vous.lens@2.0.0`. `parley-vous.run.bootstrap`, `parley-vous.receipt.head`,
/// and `parley-vous.receipt.inputs` already declare `inv_derivation` and the Table 5 pair rule
/// at `1.0.0`.
fn invocation_pair_errors(schema: &SchemaRef, record: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    match (schema.id.as_str(), schema.version.as_str()) {
        (
            "parley-vous.run.bootstrap" | "parley-vous.receipt.head" | "parley-vous.receipt.inputs",
            "1.0.0",
        ) => {
            check_inv_pair(record, "", &mut errors);
        }
        ("parley-vous.lens", "2.0.0") => {
            if let Some(runs) = record.get("runs").and_then(Value::as_array) {
                for (i, run) in runs.iter().enumerate() {
                    check_inv_pair(run, &format!("/runs/{i}"), &mut errors);
                }
            }
        }
        _ => {}
    }
    errors
}

impl Validator {
    /// A validator over the schemas the core ships.
    pub fn shipped() -> Self {
        let schemas = SHIPPED
            .iter()
            .filter_map(|(_, text)| {
                let schema: Value = serde_json::from_str(text).ok()?;
                let (id, version) = pair_of_id(&schema)?;
                Some((id, version, schema))
            })
            .collect();
        Self { schemas }
    }

    /// A validator over only the shipped schemas whose message id is in `ids`, avoiding parsing
    /// unrelated schema documents while producing identical verdicts for those ids.
    pub(crate) fn shipped_for_ids<'a>(ids: impl IntoIterator<Item = &'a str>) -> Self {
        let wanted: alloc::collections::BTreeSet<&'a str> = ids.into_iter().collect();
        if wanted.is_empty() {
            return Self {
                schemas: Vec::new(),
            };
        }
        let schemas = SHIPPED
            .iter()
            .filter(|(name, _)| wanted.contains(*name))
            .filter_map(|(_, text)| {
                let schema: Value = serde_json::from_str(text).ok()?;
                let (id, version) = pair_of_id(&schema)?;
                Some((id, version, schema))
            })
            .collect();
        Self { schemas }
    }

    /// Loads one embedded schema by its exact pair, without parsing the other documents.
    pub(crate) fn load_document(id: &str, version: &str) -> Option<Value> {
        for (name, text) in SHIPPED {
            if *name != id {
                continue;
            }
            let Some(schema) = serde_json::from_str::<Value>(text).ok() else {
                continue;
            };
            let Some((found_id, found_version)) = pair_of_id(&schema) else {
                continue;
            };
            if found_id == id && found_version == version {
                return Some(schema);
            }
        }
        None
    }

    /// The `(id, version)` of each schema shipped.
    pub fn pairs(&self) -> Vec<(String, String)> {
        self.schemas
            .iter()
            .map(|(i, v, _)| (i.clone(), v.clone()))
            .collect()
    }

    /// The JSON Schema document the core ships for exactly this pair.
    pub(crate) fn document(&self, id: &str, version: &str) -> Option<&Value> {
        self.schemas
            .iter()
            .find(|(i, v, _)| i == id && v == version)
            .map(|(_, _, schema)| schema)
    }

    /// Whether the core ships the schema for exactly this pair.
    pub fn has(&self, id: &str, version: &str) -> bool {
        self.schemas.iter().any(|(i, v, _)| i == id && v == version)
    }

    /// Validates `record`, as a record the loader holds (spec §4.5, §4.6).
    ///
    /// Full validation is against the schema for the *exact* pair. With none shipped, the envelope
    /// is checked and the result is [`Validation::Partial`]; a tool's own pair, or no pair, is
    /// [`Validation::Unvalidated`]. On every line `t` and `seq` are bound to 0 to 2^53-1 (§1.5).
    pub fn validate(&self, record: &Value) -> Validation {
        let outside = envelope_bound(record);
        let Some(schema) = schema_ref(record) else {
            return if outside.is_empty() {
                Validation::Unvalidated {
                    schema: None,
                    why: UnvalidatedWhy::NoSchemaRef,
                }
            } else {
                Validation::Invalid {
                    schema: SchemaRef {
                        id: String::new(),
                        version: String::new(),
                    },
                    errors: outside,
                }
            };
        };
        if !schema.id.starts_with("parley-vous.") {
            return if outside.is_empty() {
                Validation::Unvalidated {
                    schema: Some(schema),
                    why: UnvalidatedWhy::ToolOwned,
                }
            } else {
                Validation::Invalid {
                    schema,
                    errors: outside,
                }
            };
        }
        let Some((_, _, document)) = self
            .schemas
            .iter()
            .find(|(i, v, _)| *i == schema.id && *v == schema.version)
        else {
            return if outside.is_empty() {
                Validation::Partial {
                    missing: envelope_gaps(record),
                    schema,
                    undecided: Vec::new(),
                }
            } else {
                Validation::Invalid {
                    schema,
                    errors: outside,
                }
            };
        };
        match validate_against(document, record) {
            Verdict::Valid => {
                let rule_errors = check_record_rules(&schema, record);
                if rule_errors.is_empty() {
                    Validation::Validated { schema }
                } else {
                    Validation::Invalid {
                        schema,
                        errors: rule_errors,
                    }
                }
            }
            Verdict::Invalid(errors) => Validation::Invalid { schema, errors },
            Verdict::Undecided(undecided) => Validation::Partial {
                missing: envelope_gaps(record),
                schema,
                undecided,
            },
        }
    }
}
