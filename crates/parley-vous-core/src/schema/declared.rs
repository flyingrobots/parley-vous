//! The writer's side of the evaluator: the schema a tool declares for its own `(id, version)` pair
//! (spec §4.2, §4.5), which the writer holds a record to before it publishes it.
//!
//! This adds no second evaluator. It adds the one thing the writer needs that the reader does
//! not: a **subset**, decided before any value is walked, so that a schema using a construct the
//! writer will not answer for is "cannot evaluate" ([`Declared::Undecided`]) and never a silent
//! pass. A keyword nested under a member the record does not carry is found as well as one the
//! record reaches, because the claim "we checked what we understood" is the one this refuses to
//! make. The subset is the TypeScript writer's (`packages/parley-vous/src/write/check.ts`): the
//! keywords of [`WRITER_KEYWORDS`], each with the shape it must have, and exactly the subschema
//! positions of the shared table. The decision itself is [`super::run`], the reader's.
//!
//! There is no regular expression anywhere in the core (owner ruling, 2026-12-02), so a `pattern`
//! is always a construct the writer cannot evaluate, including one the TypeScript writer's engine
//! can; the specification wins where they differ.
//!
//! A gap from the subset check is a fixed phrase: it quotes nothing the schema says, a keyword name
//! or a format included (spec §5.3), and a verdict never carries a value from the record. (A gap
//! the evaluator itself finds, in a schema inside the subset, names a keyword of its own table and
//! the RFC 6901 pointer where it arose.)

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::Value;

use super::{POSITIONS, Shape, Verdict, holds, run_in, size_bound};
use crate::format;

/// The keywords the writer decides, or reads as annotations. A keyword outside it is a gap.
pub const WRITER_KEYWORDS: &[&str] = &[
    "$schema",
    "$id",
    "$anchor",
    "$comment",
    "title",
    "description",
    "examples",
    "default",
    "deprecated",
    "readOnly",
    "writeOnly",
    "type",
    "const",
    "enum",
    "required",
    "properties",
    "additionalProperties",
    "items",
    "minItems",
    "maxItems",
    "uniqueItems",
    "minLength",
    "maxLength",
    "minimum",
    "maximum",
    "exclusiveMinimum",
    "exclusiveMaximum",
    "minProperties",
    "maxProperties",
    "format",
    "not",
    "anyOf",
    "allOf",
    "oneOf",
    "if",
    "then",
    "else",
];

/// What a `pattern` is reported as: it names no part of the pattern.
const PATTERN_GAP: &str =
    "pattern, which this writer cannot evaluate: the protocol has no regular expressions";

/// What a keyword outside the subset is reported as: a gap never quotes the schema, a keyword
/// name included (spec §5.3).
const OUTSIDE: &str = "a keyword outside the subset";
/// What a `$schema` this writer does not evaluate is reported as.
const DIALECT: &str = "a dialect this writer does not support";
/// The one dialect the evaluator implements: the protocol's (spec §4.2) and every shipped schema's.
const DIALECT_2020_12: &str = "https://json-schema.org/draft/2020-12/schema";

const TYPE_NAMES: [&str; 7] = [
    "null", "boolean", "object", "array", "number", "string", "integer",
];
const COUNTS: [&str; 6] = [
    "minLength",
    "maxLength",
    "minItems",
    "maxItems",
    "minProperties",
    "maxProperties",
];
const BOUNDS: [&str; 4] = ["minimum", "maximum", "exclusiveMinimum", "exclusiveMaximum"];

/// What the writer found holding a record to a tool's declared schema.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Declared {
    /// The record satisfies the schema.
    Valid,
    /// It does not. `errors` are the sentences (`<pointer> <message>`); `pointers` the RFC 6901
    /// pointer each is about, in the same order: for a missing or disallowed member, that member.
    Invalid {
        /// The failures, in the order found.
        errors: Vec<String>,
        /// Where each is about.
        pointers: Vec<String>,
        /// Where in the schema each failing subschema is (`/allOf/1/properties/value`): with the
        /// pointer and the sentence, which failure it is.
        locations: Vec<String>,
    },
    /// Nothing was established: the schema uses a construct the writer does not evaluate. A caller
    /// that must not guess refuses.
    Undecided {
        /// Each construct, as a keyword or a fixed phrase.
        gaps: Vec<String>,
    },
}

impl Declared {
    /// The reader's three verdicts for the same answer, without the pointers.
    pub fn verdict(&self) -> Verdict {
        match self {
            Self::Valid => Verdict::Valid,
            Self::Invalid { errors, .. } => Verdict::Invalid(errors.clone()),
            Self::Undecided { gaps } => Verdict::Undecided(gaps.clone()),
        }
    }
}

/// The first construct of `schema` the writer does not evaluate, or `None` when the whole
/// document is inside the subset. A property of the schema, not of a record.
pub fn subset_gap(schema: &Value) -> Option<String> {
    gap_in(schema, "")
}

fn gap_in(node: &Value, at: &str) -> Option<String> {
    let map = match node {
        Value::Bool(_) => return None,
        Value::Object(map) => map,
        _ => return Some(String::from("a schema that is not an object or a boolean")),
    };
    for key in map.keys() {
        if key == "pattern" {
            return Some(String::from(PATTERN_GAP));
        }
        if !WRITER_KEYWORDS.contains(&key.as_str()) {
            return Some(String::from(OUTSIDE));
        }
    }
    if let Some(held) = map.get("$schema")
        && held.as_str() != Some(DIALECT_2020_12)
    {
        return Some(String::from(DIALECT));
    }
    if let Some(held) = map.get("type") {
        let names = match held {
            Value::Array(list) => list.iter().collect::<Vec<_>>(),
            one => alloc::vec![one],
        };
        let is_name = |v: &Value| v.as_str().is_some_and(|t| TYPE_NAMES.contains(&t));
        if !names.iter().all(|v| is_name(v)) {
            return Some(String::from(
                "type that is not a type name or a list of type names",
            ));
        }
    }
    if map.get("enum").is_some_and(|v| !v.is_array()) {
        return Some(String::from("enum that is not a list"));
    }
    if let Some(held) = map.get("required")
        && !held
            .as_array()
            .is_some_and(|names| names.iter().all(Value::is_string))
    {
        return Some(String::from("required that is not a list of strings"));
    }
    for keyword in COUNTS {
        if map.contains_key(keyword) && size_bound(map, keyword).is_none() {
            return Some(format!("{keyword} that is not a non-negative integer"));
        }
    }
    for keyword in BOUNDS {
        if map.get(keyword).is_some_and(|v| !v.is_number()) {
            return Some(format!("{keyword} that is not a number"));
        }
    }
    if map.get("uniqueItems").is_some_and(|v| !v.is_boolean()) {
        return Some(String::from("uniqueItems that is not a boolean"));
    }
    if let Some(held) = map.get("format") {
        let Some(name) = held.as_str() else {
            return Some(String::from("format that is not a string"));
        };
        if format::check(name, "").is_none() {
            return Some(String::from("a format outside the eight of spec §4.7"));
        }
    }
    // 2020-12 requires each applicator to hold at least one schema: an empty list is malformed,
    // not a vacuous pass.
    for keyword in ["allOf", "anyOf", "oneOf"] {
        if map
            .get(keyword)
            .and_then(Value::as_array)
            .is_some_and(Vec::is_empty)
        {
            return Some(format!("{keyword} that is an empty list"));
        }
    }
    if map.get("items").is_some_and(Value::is_array) {
        return Some(String::from("items as a tuple"));
    }
    for (keyword, shape, _) in POSITIONS {
        let Some(held) = map.get(*keyword) else {
            continue;
        };
        if !holds(*shape, held) {
            return Some(format!("{keyword} that is not {}", shape.describe()));
        }
        let here = format!("{at}/{keyword}");
        let found = match (shape, held) {
            (Shape::Named, Value::Object(members)) => members
                .iter()
                .find_map(|(name, sub)| gap_in(sub, &super::child(&here, name))),
            (_, Value::Array(subs)) => subs.iter().find_map(|sub| gap_in(sub, &here)),
            (_, one) => gap_in(one, &here),
        };
        if found.is_some() {
            return found;
        }
    }
    None
}

/// Holds `value` to the schema a tool declared for its pair: the reader's evaluator, after the
/// subset check. A schema outside the subset is [`Declared::Undecided`] whatever the value is,
/// even when the value would fail: nothing is established either way.
pub fn evaluate_declared(schema: &Value, value: &Value) -> Declared {
    evaluate_with_provenance(schema, value, &[])
}

/// Holds a value to a schema whose host reported loss of precision at the given pointers.
pub(crate) fn evaluate_with_provenance(
    schema: &Value,
    value: &Value,
    inexact: &[String],
) -> Declared {
    if let Some(gap) = subset_gap(schema) {
        return Declared::Undecided {
            gaps: alloc::vec![gap],
        };
    }
    let out = run_in(schema, value, "", String::new(), inexact);
    if out.invalid() {
        let pointers = out.errors.iter().map(|i| i.about.clone()).collect();
        let locations = out.errors.iter().map(|i| i.location.clone()).collect();
        let errors = out.errors.into_iter().map(|i| i.sentence).collect();
        Declared::Invalid {
            errors,
            pointers,
            locations,
        }
    } else if out.undecided.is_empty() {
        Declared::Valid
    } else {
        Declared::Undecided {
            gaps: out.undecided,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_subset_is_a_subset_of_nothing_the_pattern_can_enter() {
        assert!(!WRITER_KEYWORDS.contains(&"pattern"));
        assert!(WRITER_KEYWORDS.contains(&"allOf"));
    }

    #[test]
    fn a_value_is_never_named_in_a_gap() {
        let schema = serde_json::json!({"properties": {"a": {"enum": 5}}});
        assert_eq!(
            subset_gap(&schema).as_deref(),
            Some("enum that is not a list")
        );
    }
    #[test]
    fn host_numeric_provenance_follows_exact_subschema_and_literal_paths() {
        use serde_json::json;
        let big = json!(18_446_744_073_709_551_615u64);
        let candidate = json!({"a/b~": big, "class": "kept"});
        let schema = json!({"anyOf": [
            {"enum": [{"a/b~": big, "class": "kept"}]},
            {"const": 4}
        ]});
        let uncertain = [String::from("/anyOf/0/enum/0/a~1b~0")];
        assert!(matches!(
            evaluate_with_provenance(&schema, &candidate, &uncertain),
            Declared::Undecided { .. }
        ));
        assert_eq!(
            evaluate_with_provenance(&schema, &json!(4), &uncertain),
            Declared::Valid
        );
        assert!(matches!(
            evaluate_with_provenance(
                &schema,
                &json!({"a/b~": big,"class":"different"}),
                &uncertain
            ),
            Declared::Invalid { .. }
        ));
        assert_eq!(evaluate_declared(&schema, &candidate), Declared::Valid);
        let schema = json!({"enum": [[big], [big]]});
        assert_eq!(
            evaluate_with_provenance(&schema, &json!([big]), &[String::from("/enum/0/0")]),
            Declared::Valid
        );
    }
}
