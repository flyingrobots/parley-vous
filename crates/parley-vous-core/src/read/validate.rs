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
/// already enforce it (`parley-vous.cache.hit` requires both members in its schema).
fn invocation_pair_errors(id: &str, record: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    match id {
        "parley-vous.run.bootstrap" | "parley-vous.receipt.head" | "parley-vous.receipt.inputs" => {
            check_inv_pair(record, "", &mut errors);
        }
        "parley-vous.lens" => {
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

    /// Loads one embedded schema by its exact pair, without parsing the other documents.
    pub(crate) fn load_document(id: &str, version: &str) -> Option<Value> {
        let (_, text) = SHIPPED.iter().find(|(name, _)| *name == id)?;
        let schema: Value = serde_json::from_str(text).ok()?;
        let (found_id, found_version) = pair_of_id(&schema)?;
        (found_id == id && found_version == version).then_some(schema)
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
                let errors = invocation_pair_errors(&schema.id, record);
                if errors.is_empty() {
                    Validation::Validated { schema }
                } else {
                    Validation::Invalid { schema, errors }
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
