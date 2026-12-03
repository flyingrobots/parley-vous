//! Validating a record against the schema for its exact pair (spec §4.5, §4.6).

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::{Map, Value};

use super::number::values_equal;
use super::shipped::SHIPPED;
use crate::format;
use crate::number::{compare, is_integer, is_multiple_of, value_key};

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

/// A schema's verdict on a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Valid.
    Valid,
    /// Invalid, each failure as `<pointer> <message>`.
    Invalid(Vec<String>),
    /// No conclusive failure, and a keyword that could not be decided.
    Undecided(Vec<String>),
}

/// The keywords the evaluator decides, or reads as annotations: every keyword of a shipped schema
/// is one of these, which a test holds the schemas to.
pub const SUPPORTED_KEYWORDS: &[&str] = &[
    "$id",
    "$schema",
    "title",
    "description",
    "type",
    "const",
    "enum",
    "properties",
    "required",
    "additionalProperties",
    "items",
    "minItems",
    "maxItems",
    "minProperties",
    "minLength",
    "minimum",
    "maximum",
    "format",
    "not",
    "anyOf",
    "if",
    "then",
    "else",
];

/// What evaluating found: the conclusive failures and the keywords that could not be decided.
#[derive(Default)]
struct Outcome {
    errors: Vec<String>,
    undecided: Vec<String>,
}

impl Outcome {
    fn valid(&self) -> bool {
        self.errors.is_empty() && self.undecided.is_empty()
    }

    fn invalid(&self) -> bool {
        !self.errors.is_empty()
    }
}

fn at_of(at: &str) -> &str {
    if at.is_empty() { "/" } else { at }
}

fn child(at: &str, key: &str) -> String {
    format!("{at}/{}", key.replace('~', "~0").replace('/', "~1"))
}

fn type_is(name: &str, value: &Value) -> bool {
    match (name, value) {
        ("string", Value::String(_))
        | ("boolean", Value::Bool(_))
        | ("object", Value::Object(_))
        | ("array", Value::Array(_))
        | ("null", Value::Null)
        | ("number", Value::Number(_)) => true,
        ("integer", Value::Number(n)) => is_integer(&n.to_string()).unwrap_or(false),
        _ => false,
    }
}

/// Reference keywords the evaluator does not resolve: said undecided, never guessed.
const REFERENCE_KEYWORDS: &[&str] = &["$ref", "$dynamicRef", "$recursiveRef"];

fn eval(schema: &Value, value: &Value, at: &str, out: &mut Outcome) {
    let map = match schema {
        Value::Bool(false) => {
            out.errors
                .push(format!("{} boolean schema is false", at_of(at)));
            return;
        }
        Value::Object(map) => map,
        _ => return,
    };
    for keyword in REFERENCE_KEYWORDS {
        if map.contains_key(*keyword) {
            out.undecided.push(format!("{} {keyword}", at_of(at)));
        }
    }
    common(map, value, at, out);
    match value {
        Value::Number(n) => numeric(map, &n.to_string(), at, out),
        Value::String(s) => string(map, s, at, out),
        Value::Array(items) => array(map, items, at, out),
        Value::Object(members) => object(map, members, at, out),
        _ => {}
    }
    for (keyword, _, treatment) in POSITIONS {
        let Some(held) = map.get(*keyword) else {
            continue;
        };
        match treatment {
            Treatment::Descends => descend(keyword, held, map, value, at, out),
            Treatment::Undecided => out.undecided.push(format!("{} {keyword}", at_of(at))),
            Treatment::DefinitionsOnly => {}
        }
    }
}

/// Evaluates the subschemas of a keyword the table says the evaluator descends into. A keyword the
/// table lists as descending and this does not handle is reported undecided: the table and the
/// evaluator cannot drift into a silent pass (and a test holds each one to a failing case).
fn descend(
    keyword: &str,
    held: &Value,
    map: &Map<String, Value>,
    value: &Value,
    at: &str,
    out: &mut Outcome,
) {
    match keyword {
        "properties" => {
            if let (Value::Object(properties), Value::Object(members)) = (held, value) {
                for (name, sub) in properties {
                    if let Some(member) = members.get(name) {
                        eval(sub, member, &child(at, name), out);
                    }
                }
            }
        }
        "additionalProperties" => additional_properties(held, map, value, at, out),
        "items" => items(held, map, value, at, out),
        "prefixItems" => {
            if let (Value::Array(subs), Value::Array(elements)) = (held, value) {
                for (i, (sub, element)) in subs.iter().zip(elements).enumerate() {
                    eval(sub, element, &child(at, &i.to_string()), out);
                }
            }
        }
        "allOf" => {
            for sub in held.as_array().into_iter().flatten() {
                let r = run(sub, value, at);
                out.errors.extend(r.errors);
                out.undecided.extend(r.undecided);
            }
        }
        "anyOf" => any_of(held, value, at, out),
        "oneOf" => one_of(held, value, at, out),
        "not" => {
            let r = run(held, value, at);
            if r.valid() {
                fail(out, at, "must NOT be valid");
            } else if !r.invalid() {
                out.undecided.push(format!("{} not", at_of(at)));
            }
        }
        "if" => conditional(held, map, value, at, out),
        // `then` and `else` are evaluated with the `if` that selects them, and ignored without one.
        "then" | "else" => {}
        other => out.undecided.push(format!("{} {other}", at_of(at))),
    }
}

fn items(held: &Value, map: &Map<String, Value>, value: &Value, at: &str, out: &mut Outcome) {
    match (held, value) {
        // The list form (a tuple) is not decided here.
        (Value::Array(_), _) => out.undecided.push(format!("{} items", at_of(at))),
        (sub @ (Value::Object(_) | Value::Bool(_)), Value::Array(elements)) => {
            // `items` applies only after the prefix `prefixItems` declares (2020-12).
            let prefix = map
                .get("prefixItems")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            for (i, element) in elements.iter().enumerate().skip(prefix) {
                eval(sub, element, &child(at, &i.to_string()), out);
            }
        }
        _ => {}
    }
}

fn additional_properties(
    held: &Value,
    map: &Map<String, Value>,
    value: &Value,
    at: &str,
    out: &mut Outcome,
) {
    let Value::Object(members) = value else {
        return;
    };
    let properties = map.get("properties").and_then(Value::as_object);
    let extra = |k: &String| !properties.is_some_and(|p| p.contains_key(k));
    match held {
        // Which members `patternProperties` covers is not decided here, so neither is which are
        // additional: it stays undecided, whatever the other members say.
        Value::Bool(false) | Value::Object(_) if map.contains_key("patternProperties") => {
            if members.keys().any(extra) {
                out.undecided
                    .push(format!("{} additionalProperties", at_of(at)));
            }
        }
        Value::Bool(false) if members.keys().any(extra) => {
            fail(out, at, "must NOT have additional properties");
        }
        sub @ Value::Object(_) => {
            for (name, member) in members {
                if extra(name) {
                    eval(sub, member, &child(at, name), out);
                }
            }
        }
        _ => {}
    }
}

fn any_of(held: &Value, value: &Value, at: &str, out: &mut Outcome) {
    let results: Vec<Outcome> = held
        .as_array()
        .into_iter()
        .flatten()
        .map(|s| run(s, value, at))
        .collect();
    if !results.iter().any(Outcome::valid) {
        if results.iter().any(|r| !r.invalid()) {
            out.undecided.push(format!("{} anyOf", at_of(at)));
        } else {
            fail(out, at, "must match a schema in anyOf");
        }
    }
}

fn one_of(held: &Value, value: &Value, at: &str, out: &mut Outcome) {
    let results: Vec<Outcome> = held
        .as_array()
        .into_iter()
        .flatten()
        .map(|s| run(s, value, at))
        .collect();
    let valid = results.iter().filter(|r| r.valid()).count();
    let open = results
        .iter()
        .filter(|r| !r.invalid() && !r.valid())
        .count();
    if valid > 1 {
        fail(out, at, "must match exactly one schema in oneOf");
    } else if open > 0 {
        out.undecided.push(format!("{} oneOf", at_of(at)));
    } else if valid == 0 {
        fail(out, at, "must match exactly one schema in oneOf");
    }
}

fn conditional(
    condition: &Value,
    map: &Map<String, Value>,
    value: &Value,
    at: &str,
    out: &mut Outcome,
) {
    let c = run(condition, value, at);
    let then = branch("then", map).map(|s| run(s, value, at));
    let otherwise = branch("else", map).map(|s| run(s, value, at));
    let take = |branch: Option<Outcome>, out: &mut Outcome, which: &str| {
        if let Some(r) = branch {
            if r.invalid() {
                fail(out, at, &format!("must match \"{which}\" schema"));
                out.errors.extend(r.errors);
            }
            out.undecided.extend(r.undecided);
        }
    };
    if c.valid() {
        take(then, out, "then");
    } else if c.invalid() {
        take(otherwise, out, "else");
    } else {
        // The condition cannot be decided: the record is invalid only when both branches fail.
        let fails = |b: &Option<Outcome>| b.as_ref().is_some_and(Outcome::invalid);
        let sound = |b: &Option<Outcome>| b.as_ref().is_none_or(Outcome::valid);
        if fails(&then) && fails(&otherwise) {
            fail(out, at, "must match \"then\" and \"else\" schemas");
        } else if !(sound(&then) && sound(&otherwise)) {
            out.undecided.push(format!("{} if", at_of(at)));
        }
    }
}

fn fail(out: &mut Outcome, at: &str, message: &str) {
    out.errors.push(format!("{} {message}", at_of(at)));
}

fn common(map: &Map<String, Value>, value: &Value, at: &str, out: &mut Outcome) {
    match map.get("type") {
        Some(Value::String(t)) if !type_is(t, value) => fail(out, at, &format!("must be {t}")),
        Some(Value::Array(types)) => {
            let names: Vec<&str> = types.iter().filter_map(Value::as_str).collect();
            if !names.iter().any(|t| type_is(t, value)) {
                fail(out, at, &format!("must be {}", names.join(",")));
            }
        }
        _ => {}
    }
    if let Some(expected) = map.get("const")
        && !values_equal(expected, value)
    {
        fail(out, at, "must be equal to constant");
    }
    if let Some(Value::Array(allowed)) = map.get("enum")
        && !allowed.iter().any(|a| values_equal(a, value))
    {
        fail(out, at, "must be equal to one of the allowed values");
    }
}

fn numeric(map: &Map<String, Value>, text: &str, at: &str, out: &mut Outcome) {
    use core::cmp::Ordering::{Equal, Greater, Less};
    type Bound = (&'static str, &'static str, fn(core::cmp::Ordering) -> bool);
    let bounds: [Bound; 4] = [
        ("minimum", ">=", |o| o != Less),
        ("maximum", "<=", |o| o != Greater),
        ("exclusiveMinimum", ">", |o| o == Greater),
        ("exclusiveMaximum", "<", |o| o == Less),
    ];
    for (keyword, symbol, holds) in bounds {
        if let Some(Value::Number(limit)) = map.get(keyword) {
            let limit = limit.to_string();
            match compare(text, &limit) {
                Some(order) if !holds(order) => {
                    fail(out, at, &format!("must be {symbol} {limit}"));
                }
                Some(_) => {}
                None => out.undecided.push(format!("{} {keyword}", at_of(at))),
            }
        }
    }
    let _ = Equal;
    if let Some(Value::Number(divisor)) = map.get("multipleOf") {
        let divisor = divisor.to_string();
        match is_multiple_of(text, &divisor) {
            Some(false) => fail(out, at, &format!("must be multiple of {divisor}")),
            Some(true) => {}
            None => out.undecided.push(format!("{} multipleOf", at_of(at))),
        }
    }
}

/// A size bound that is a whole number: one that fits a `u64`, or one beyond any size an instance
/// can have.
#[derive(Clone, Copy)]
enum SizeBound {
    Exact(u64),
    Beyond,
}

/// A size bound (`minLength`, `maxItems`, ...) decided by its exact value: `Some(SizeBound::Exact(n))` when it
/// fits a `u64`, `Some(SizeBound::Beyond)` when it is a whole number beyond any size an instance can have, and
/// `None` when it is absent or not a non-negative whole number (a fault of the schema, reported by
/// the schema pass, never an ignored bound).
fn size_bound(map: &Map<String, Value>, keyword: &str) -> Option<SizeBound> {
    let Some(Value::Number(n)) = map.get(keyword) else {
        return None;
    };
    let key = value_key(&n.to_string())?;
    if key == "0" {
        return Some(SizeBound::Exact(0));
    }
    if key.starts_with('-') || is_integer(&key) != Some(true) {
        return None;
    }
    let (digits, exponent) = key.split_once('e')?;
    // A whole number's key has no negative exponent, since its trailing zeros are stripped.
    let exponent = exponent.parse::<u32>().ok();
    let width = exponent.and_then(|e| u32::try_from(digits.len()).ok()?.checked_add(e));
    let exact = width
        .filter(|w| *w <= 20)
        .and_then(|_| digits.parse::<u128>().ok())
        .and_then(|d| d.checked_mul(10u128.checked_pow(exponent?)?))
        .and_then(|v| u64::try_from(v).ok());
    Some(exact.map_or(SizeBound::Beyond, SizeBound::Exact))
}

/// Whether `count` is below the `minimum` bound named `keyword`, and the bound as written.
fn below(map: &Map<String, Value>, keyword: &str, count: u64) -> Option<String> {
    let bound = size_bound(map, keyword)?;
    match bound {
        SizeBound::Exact(min) if count >= min => None,
        _ => map.get(keyword).map(ToString::to_string),
    }
}

/// Whether `count` is above the `maximum` bound named `keyword`, and the bound as written.
fn above(map: &Map<String, Value>, keyword: &str, count: u64) -> Option<String> {
    match size_bound(map, keyword)? {
        SizeBound::Exact(max) if count > max => map.get(keyword).map(ToString::to_string),
        _ => None,
    }
}

fn string(map: &Map<String, Value>, s: &str, at: &str, out: &mut Outcome) {
    let length = s.chars().count();
    let length = u64::try_from(length).unwrap_or(u64::MAX);
    if let Some(min) = below(map, "minLength", length) {
        fail(
            out,
            at,
            &format!("must NOT have fewer than {min} characters"),
        );
    }
    if let Some(max) = above(map, "maxLength", length) {
        fail(
            out,
            at,
            &format!("must NOT have more than {max} characters"),
        );
    }
    if let Some(name) = map.get("format").and_then(Value::as_str) {
        // An unknown name is a schema error, found before any instance is evaluated.
        if format::check(name, s) == Some(false) {
            fail(out, at, &format!("must match format \"{name}\""));
        }
    }
}

fn array(map: &Map<String, Value>, items: &[Value], at: &str, out: &mut Outcome) {
    let count = u64::try_from(items.len()).unwrap_or(u64::MAX);
    if let Some(min) = below(map, "minItems", count) {
        fail(out, at, &format!("must NOT have fewer than {min} items"));
    }
    if let Some(max) = above(map, "maxItems", count) {
        fail(out, at, &format!("must NOT have more than {max} items"));
    }
    if map.get("uniqueItems") == Some(&Value::Bool(true)) {
        'outer: for (j, b) in items.iter().enumerate() {
            for (i, a) in items.iter().enumerate().take(j) {
                if values_equal(a, b) {
                    fail(
                        out,
                        at,
                        &format!(
                            "must NOT have duplicate items (items ## {j} and {i} are identical)"
                        ),
                    );
                    break 'outer;
                }
            }
        }
    }
}

fn object(map: &Map<String, Value>, members: &Map<String, Value>, at: &str, out: &mut Outcome) {
    if let Some(Value::Array(required)) = map.get("required") {
        for name in required.iter().filter_map(Value::as_str) {
            // Only a member the object has: no name is inherited.
            if !members.contains_key(name) {
                fail(out, at, &format!("must have required property '{name}'"));
            }
        }
    }
    let count = u64::try_from(members.len()).unwrap_or(u64::MAX);
    if let Some(min) = below(map, "minProperties", count) {
        fail(
            out,
            at,
            &format!("must NOT have fewer than {min} properties"),
        );
    }
    if let Some(max) = above(map, "maxProperties", count) {
        fail(
            out,
            at,
            &format!("must NOT have more than {max} properties"),
        );
    }
    if let Some(Value::Object(dependent)) = map.get("dependentRequired") {
        for (name, needs) in dependent {
            if members.contains_key(name) {
                for need in needs
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                {
                    if !members.contains_key(need) {
                        fail(
                            out,
                            at,
                            &format!("must have property {need} when property {name} is present"),
                        );
                    }
                }
            }
        }
    }
}

fn run(schema: &Value, value: &Value, at: &str) -> Outcome {
    let mut out = Outcome::default();
    eval(schema, value, at, &mut out);
    out
}

/// How a keyword holds subschemas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// A map from names to subschemas (`properties`).
    Named,
    /// One subschema (`not`, `if`).
    Single,
    /// One subschema, or a list of them (`items`).
    SingleOrListed,
    /// A list of subschemas (`allOf`).
    Listed,
}

/// What the evaluator does with the subschemas of a keyword.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Treatment {
    /// It evaluates them against the value.
    Descends,
    /// It does not evaluate them and says so: the verdict is undecided.
    Undecided,
    /// They are definitions for a `$ref` to name, evaluated only through one, so never here.
    DefinitionsOnly,
}

/// Every keyword whose value holds subschemas, how, and what the evaluator does with it. It is the
/// one table the evaluator and the pass that finds a schema's faults both read: the evaluator
/// dispatches each keyword of a schema through it (a keyword it descends into reaches `descend`, a
/// keyword it does not decide is reported undecided, definitions are never evaluated), and the
/// pass searches exactly these positions for a `pattern` or an unknown `format`, so a keyword added
/// here is searched and a position the evaluator treats some other way cannot be missed. Anything
/// not in it (an annotation, `const`, `default`, `examples`, an unknown keyword) is data.
const POSITIONS: &[(&str, Shape, Treatment)] = &[
    ("properties", Shape::Named, Treatment::Descends),
    ("additionalProperties", Shape::Single, Treatment::Descends),
    ("items", Shape::SingleOrListed, Treatment::Descends),
    ("allOf", Shape::Listed, Treatment::Descends),
    ("anyOf", Shape::Listed, Treatment::Descends),
    ("oneOf", Shape::Listed, Treatment::Descends),
    ("not", Shape::Single, Treatment::Descends),
    ("if", Shape::Single, Treatment::Descends),
    ("then", Shape::Single, Treatment::Descends),
    ("else", Shape::Single, Treatment::Descends),
    ("patternProperties", Shape::Named, Treatment::Undecided),
    ("dependentSchemas", Shape::Named, Treatment::Undecided),
    ("additionalItems", Shape::Single, Treatment::Undecided),
    ("contains", Shape::Single, Treatment::Undecided),
    ("propertyNames", Shape::Single, Treatment::Undecided),
    ("unevaluatedProperties", Shape::Single, Treatment::Undecided),
    ("unevaluatedItems", Shape::Single, Treatment::Undecided),
    ("prefixItems", Shape::Listed, Treatment::Descends),
    ("$defs", Shape::Named, Treatment::DefinitionsOnly),
    ("definitions", Shape::Named, Treatment::DefinitionsOnly),
];

/// The table of subschema keywords: each keyword, how it holds subschemas and what the evaluator
/// does with them.
pub fn positions() -> impl Iterator<Item = (&'static str, Shape, Treatment)> {
    POSITIONS.iter().copied()
}

/// The subschema a branch keyword (`then`, `else`) holds, only when the table says the evaluator
/// descends into it.
fn branch<'a>(keyword: &str, map: &'a Map<String, Value>) -> Option<&'a Value> {
    branch_in(POSITIONS, keyword, map)
}

fn branch_in<'a>(
    table: &[(&str, Shape, Treatment)],
    keyword: &str,
    map: &'a Map<String, Value>,
) -> Option<&'a Value> {
    let listed = table.iter().find(|(k, _, _)| *k == keyword);
    match listed {
        Some((_, _, Treatment::Descends)) => map.get(keyword),
        _ => None,
    }
}

#[cfg(test)]
mod table_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_branch_is_evaluated_only_where_the_table_says_it_descends() {
        let schema = json!({"if": true, "then": {"type": "string"}});
        let Value::Object(map) = &schema else {
            panic!()
        };
        for treatment in [Treatment::Undecided, Treatment::DefinitionsOnly] {
            let table = [("then", Shape::Single, treatment)];
            assert!(branch_in(&table, "then", map).is_none());
        }
        assert!(branch_in(&[], "then", map).is_none());
        let table = [("then", Shape::Single, Treatment::Descends)];
        assert!(branch_in(&table, "then", map).is_some());
        assert!(branch("then", map).is_some());
    }
}

fn position(keyword: &str) -> Option<Shape> {
    POSITIONS
        .iter()
        .find(|(k, _, _)| *k == keyword)
        .map(|(_, shape, _)| *shape)
}

/// What the schema itself gets wrong, found before any instance is evaluated so that no combinator
/// (`not`, `anyOf`, `if`) can invert or hide it: a `pattern` (the protocol has no regular
/// expression) and a `format` name outside the seven of spec §4.7.
const SIZE_BOUNDS: [&str; 6] = [
    "minLength",
    "maxLength",
    "minItems",
    "maxItems",
    "minProperties",
    "maxProperties",
];

fn schema_faults(schema: &Value, at: &str, out: &mut Vec<String>) {
    let Value::Object(map) = schema else {
        return;
    };
    for keyword in SIZE_BOUNDS {
        if let Some(held) = map.get(keyword)
            && size_bound(map, keyword).is_none()
        {
            out.push(format!(
                "{} has {keyword} {held}, which is not a non-negative integer",
                at_of(at)
            ));
        }
    }
    for (key, value) in map {
        let here = child(at, key);
        if key == "pattern" {
            out.push(format!(
                "{} uses pattern, which is not supported: the protocol has no regular expressions",
                at_of(at)
            ));
        } else if key == "format" {
            if let Some(name) = value.as_str()
                && format::check(name, "").is_none()
            {
                out.push(format!("{} uses the unknown format \"{name}\"", at_of(at)));
            }
        } else if let Some(shape) = position(key) {
            if !holds(shape, value) {
                out.push(format!(
                    "{} has {key} that is not {}",
                    at_of(at),
                    shape.describe()
                ));
                continue;
            }
            match (shape, value) {
                (Shape::Named, Value::Object(members)) => {
                    for (name, sub) in members {
                        schema_faults(sub, &child(&here, name), out);
                    }
                }
                (_, Value::Array(subs)) => {
                    for (i, sub) in subs.iter().enumerate() {
                        schema_faults(sub, &child(&here, &i.to_string()), out);
                    }
                }
                (_, other) => schema_faults(other, &here, out),
            }
        }
    }
}

/// Whether `value` is a schema: an object or a boolean.
fn is_schema(value: &Value) -> bool {
    matches!(value, Value::Object(_) | Value::Bool(_))
}

/// Whether `value` has the shape the table declares for the position, checked once, for every
/// position, from the table.
fn holds(shape: Shape, value: &Value) -> bool {
    match (shape, value) {
        (Shape::Named, Value::Object(members)) => members.values().all(is_schema),
        (Shape::Listed | Shape::SingleOrListed, Value::Array(subs)) => subs.iter().all(is_schema),
        (Shape::Single | Shape::SingleOrListed, other) => is_schema(other),
        _ => false,
    }
}

impl Shape {
    fn describe(self) -> &'static str {
        match self {
            Self::Named => "an object whose members are schemas",
            Self::Single => "a schema",
            Self::SingleOrListed => "a schema or an array of schemas",
            Self::Listed => "an array of schemas",
        }
    }
}

/// Validates `value` against `schema`, exactly: an integer of any size is compared by its value,
/// never by a double. A keyword the evaluator does not decide (`$ref`, `contains`, ...) makes the
/// verdict [`Verdict::Undecided`] unless a conclusive failure is found, which always wins.
pub fn validate_against(schema: &Value, value: &Value) -> Verdict {
    let mut faults = Vec::new();
    schema_faults(schema, "", &mut faults);
    if !faults.is_empty() {
        return Verdict::Invalid(faults);
    }
    let out = run(schema, value, "");
    if out.invalid() {
        Verdict::Invalid(out.errors)
    } else if out.undecided.is_empty() {
        Verdict::Valid
    } else {
        Verdict::Undecided(out.undecided)
    }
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
const ENVELOPE_KEYS: [&str; 5] = ["event", "t", "seq", "run", "_schema"];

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
            Verdict::Valid => Validation::Validated { schema },
            Verdict::Invalid(errors) => Validation::Invalid { schema, errors },
            Verdict::Undecided(undecided) => Validation::Partial {
                missing: envelope_gaps(record),
                schema,
                undecided,
            },
        }
    }
}
