//! This module owns holding a finished line to spec §1.5, whatever wrote it.
//!
//! [`check_line`] takes the text of one line and says whether it breaks a rule of the line: an
//! integer field that is not a whole number written as digits within ±(2^53-1), a member name
//! repeated in any object, a `null` where the schema forbids it. The writer runs it on every line
//! it renders, as the last gate before the line is given a `seq`, so a line of a repository message
//! (every schema in `schemas/` has a row in the writer's table) never needs a reader's refusal; a
//! tool's own pair is held to rule 2 and to `t` and `seq` until the schema check holds it to its own
//! schema; the conformance cases of `conformance/lines` run through it directly.

use alloc::format;
use alloc::string::{String, ToString as _};
use alloc::vec::Vec;

use serde_json::Value;

use crate::messages::{LineError, sorted_value};
use crate::write::refusal::{IntegerFault, Refusal, Violation};
use crate::write::shape::{Kind, Shape, pointer, shape_for};

/// Maps the entry point's refusal of a line's text to the writer's.
pub(crate) fn unreadable(error: LineError) -> Refusal {
    match error {
        LineError::DuplicateKey(_) => Refusal::Invalid(Violation::RepeatedName),
        LineError::ReservedKey => Refusal::Unreadable(String::from(
            "an object has a key serde_json reserves (for a number held as text, or for raw JSON)",
        )),
        LineError::Json(e) => Refusal::Unreadable(format!("{e}")),
    }
}

/// Holds the text of one line to spec §1.5.
///
/// The shape of the rules comes from the line's own `_schema` (`id` and `version`): a pair the core has no shape
/// for is held to the rules that bind without a schema (rule 2 in full, rule 1 for `t` and `seq`,
/// and no `null` in the envelope).
///
/// # Errors
///
/// [`Refusal::Invalid`] with the first rule the line breaks; [`Refusal::Unreadable`] when the
/// text is not JSON the core reads (a line that is not JSON is not a line at all, §1.4).
pub fn check_line(text: &str) -> Result<(), Refusal> {
    let value: Value = sorted_value(text).map_err(unreadable)?;
    let stamp = |name: &str| {
        value
            .get("_schema")
            .and_then(|schema| schema.get(name))
            .and_then(Value::as_str)
            .unwrap_or("")
    };
    let mut path = Vec::new();
    walk(&value, shape_for(stamp("id"), stamp("version")), &mut path)
}

/// The JSON Pointer of every place the line breaks its schema's shape: a forbidden `null`, a typed
/// field of another kind, an integer field that is not a whole number in range. [`check_line`]
/// stops at the first; this keeps going, so a refusal can name them all (spec §5.3). A line that
/// is not readable has none to name.
pub(crate) fn violations_of(text: &str) -> Vec<String> {
    let Ok(value) = sorted_value(text) else {
        return Vec::new();
    };
    let stamp = |name: &str| {
        value
            .get("_schema")
            .and_then(|schema| schema.get(name))
            .and_then(Value::as_str)
            .unwrap_or("")
    };
    let mut found = Vec::new();
    collect(
        &value,
        shape_for(stamp("id"), stamp("version")),
        &mut Vec::new(),
        &mut found,
    );
    found
}

/// The one rule for a node: the way it breaks its shape, if it does. [`walk`] stops at the first
/// node that does, and [`collect`] names them all, so the refusal and the diagnostic that names
/// the fields cannot disagree about which nodes are wrong.
fn node_violation(value: &Value, shape: &Shape, path: &[String]) -> Option<Violation> {
    match value {
        Value::Null if shape.forbids_null(path) => Some(Violation::Null { at: pointer(path) }),
        other
            if !matches!(other, Value::Number(_) | Value::Null)
                && shape.integer_at(path).is_some() =>
        {
            Some(Violation::Integer {
                at: pointer(path),
                fault: IntegerFault::NotAnInteger,
            })
        }
        other
            if value_kind(other)
                .is_some_and(|k| shape.kind_at(path).is_some_and(|want| want != k)) =>
        {
            Some(Violation::Type { at: pointer(path) })
        }
        Value::Number(number) => {
            let field = shape.integer_at(path)?;
            integer_fault(&number.to_string(), field.min, field.max).map(|fault| {
                Violation::Integer {
                    at: pointer(path),
                    fault,
                }
            })
        }
        _ => None,
    }
}

fn collect(value: &Value, shape: &Shape, path: &mut Vec<String>, found: &mut Vec<String>) {
    // A node that breaks its shape is named and not descended into, as `walk` stops there.
    if node_violation(value, shape, path).is_some() {
        found.push(pointer(path));
        return;
    }
    match value {
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                path.push(format!("{index}"));
                collect(item, shape, path, found);
                path.pop();
            }
        }
        Value::Object(members) => {
            for (name, member) in members {
                path.push(name.clone());
                collect(member, shape, path, found);
                path.pop();
            }
        }
        _ => {}
    }
}

fn walk(value: &Value, shape: &Shape, path: &mut Vec<String>) -> Result<(), Refusal> {
    if let Some(violation) = node_violation(value, shape, path) {
        return Err(Refusal::Invalid(violation));
    }
    match value {
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                path.push(format!("{index}"));
                walk(item, shape, path)?;
                path.pop();
            }
            Ok(())
        }
        Value::Object(members) => {
            for (name, member) in members {
                path.push(name.clone());
                walk(member, shape, path)?;
                path.pop();
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// What is wrong with the number written `token` as an integer in `min..=max`, if anything.
pub(crate) fn integer_fault(token: &str, min: i64, max: i64) -> Option<IntegerFault> {
    if token == "-0" {
        return Some(IntegerFault::NegativeZero);
    }
    if token.contains('.') {
        return Some(IntegerFault::Fraction);
    }
    if token.contains(['e', 'E']) {
        return Some(IntegerFault::Exponent);
    }
    let digits = token.strip_prefix('-').unwrap_or(token);
    // 2^53-1 has sixteen digits: a longer integer is out of range without being parsed.
    let in_range = digits.len() <= 16
        && token
            .parse::<i64>()
            .is_ok_and(|value| (min..=max).contains(&value));
    (!in_range).then_some(IntegerFault::OutOfRange)
}

/// The kind of a value that is not `null`, as the table names it. A number is `Number` here and is
/// a kind only for a member the schema calls a `number`; an integer field is held apart.
fn value_kind(value: &Value) -> Option<Kind> {
    match value {
        Value::Null => None,
        Value::Bool(_) => Some(Kind::Boolean),
        Value::Number(_) => Some(Kind::Number),
        Value::String(_) => Some(Kind::String),
        Value::Array(_) => Some(Kind::Array),
        Value::Object(_) => Some(Kind::Object),
    }
}
