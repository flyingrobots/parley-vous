//! An exact JSON Schema evaluator, written once and shared by the reader (a record against the
//! schema for its exact pair, spec §4.5, §4.6) and the writer (a record against the pair a tool
//! declares, §4.2, §4.5), the way [`crate::location`] is shared.
//!
//! It has three verdicts: [`Verdict::Valid`], [`Verdict::Invalid`] and [`Verdict::Undecided`], the
//! last for a construct it does not decide, which it says and never guesses. Every number is
//! compared by its exact value, and a `format` is one of the eight names of spec §4.7, decided by
//! plain code: there is no regular expression anywhere (owner ruling, 2026-12-02), so a schema
//! with a `pattern` is a fault of the schema for the reader and "cannot evaluate" for the writer.
//! `declared` holds the writer's side: the subset a tool's declared schema may use.

mod declared;

pub(crate) use declared::evaluate_with_provenance;
pub use declared::{Declared, WRITER_KEYWORDS, evaluate_declared, subset_gap};

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::{Map, Value};

use crate::format;
use crate::number::{compare, is_integer, is_multiple_of, value_key};

/// A held schema and the numeric literals its declaring host could not represent precisely.
#[derive(Clone, Default)]
pub(crate) struct HeldSchema {
    pub(crate) document: Value,
    pub(crate) inexact_numbers: Vec<String>,
}

impl HeldSchema {
    pub(crate) fn evaluate(&self, value: &Value) -> Declared {
        evaluate_with_provenance(&self.document, value, &self.inexact_numbers)
    }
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
    "uniqueItems",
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

/// One conclusive failure: the sentence (`<pointer> <message>`) and the place it is about, as an
/// RFC 6901 pointer: the member itself for a missing or disallowed one, else where the value is.
/// A pointer is a location and nothing else, so it is safe to say where a sentence is not.
struct Issue {
    sentence: String,
    about: String,
    /// Where in the schema the failing subschema is, as a pointer through its keywords
    /// (`/allOf/1/properties/value`): with `about`, which failure this is, so that two failures of
    /// two keywords in the same words are not one.
    location: String,
}

/// What evaluating found: the conclusive failures and the keywords that could not be decided.
#[derive(Default)]
struct Outcome<'a> {
    inexact: &'a [String],
    errors: Vec<Issue>,
    undecided: Vec<String>,
    /// The location in the schema of the subschema being evaluated.
    location: String,
}

impl Outcome<'_> {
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

/// One RFC 6901 reference token: `~` and `/` in a name are escaped, so a pointer names one place.
fn token(key: &str) -> String {
    key.replace('~', "~0").replace('/', "~1")
}

fn child(at: &str, key: &str) -> String {
    format!("{at}/{}", token(key))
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

fn eval(schema: &Value, value: &Value, at: &str, out: &mut Outcome<'_>) {
    let map = match schema {
        Value::Bool(false) => {
            fail(out, at, "boolean schema is false");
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
    out: &mut Outcome<'_>,
) {
    match keyword {
        "properties" => {
            if let (Value::Object(properties), Value::Object(members)) = (held, value) {
                // Report invalid properties in lexical order, independent of the schema source.
                let mut properties: Vec<_> = properties.iter().collect();
                properties.sort_unstable_by_key(|(name, _)| *name);
                for (name, sub) in properties {
                    if let Some(member) = members.get(name) {
                        within(out, &format!("properties/{}", token(name)), |o| {
                            eval(sub, member, &child(at, name), o);
                        });
                    }
                }
            }
        }
        "additionalProperties" => additional_properties(held, map, value, at, out),
        "items" => items(held, map, value, at, out),
        "prefixItems" => {
            if let (Value::Array(subs), Value::Array(elements)) = (held, value) {
                for (i, (sub, element)) in subs.iter().zip(elements).enumerate() {
                    within(out, &format!("prefixItems/{i}"), |o| {
                        eval(sub, element, &child(at, &i.to_string()), o);
                    });
                }
            }
        }
        "allOf" => {
            for (i, sub) in held.as_array().into_iter().flatten().enumerate() {
                let r = run_in(
                    sub,
                    value,
                    at,
                    below_here(out, &format!("allOf/{i}")),
                    out.inexact,
                );
                out.errors.extend(r.errors);
                out.undecided.extend(r.undecided);
            }
        }
        "anyOf" => any_of(held, value, at, out),
        "oneOf" => one_of(held, value, at, out),
        "not" => {
            let r = run_in(held, value, at, below_here(out, "not"), out.inexact);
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

fn items(held: &Value, map: &Map<String, Value>, value: &Value, at: &str, out: &mut Outcome<'_>) {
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
                within(out, "items", |o| {
                    eval(sub, element, &child(at, &i.to_string()), o);
                });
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
    out: &mut Outcome<'_>,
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
            for name in members.keys().filter(|k| extra(k)) {
                fail_about(
                    out,
                    at,
                    &child(at, name),
                    "must NOT have additional properties",
                );
            }
        }
        sub @ Value::Object(_) => {
            for (name, member) in members {
                if extra(name) {
                    within(out, "additionalProperties", |o| {
                        eval(sub, member, &child(at, name), o);
                    });
                }
            }
        }
        _ => {}
    }
}

fn any_of(held: &Value, value: &Value, at: &str, out: &mut Outcome<'_>) {
    let results: Vec<Outcome<'_>> = held
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(i, s)| {
            run_in(
                s,
                value,
                at,
                below_here(out, &format!("anyOf/{i}")),
                out.inexact,
            )
        })
        .collect();
    if !results.iter().any(Outcome::valid) {
        if results.iter().any(|r| !r.invalid()) {
            out.undecided.push(format!("{} anyOf", at_of(at)));
        } else {
            fail(out, at, "must match a schema in anyOf");
        }
    }
}

fn one_of(held: &Value, value: &Value, at: &str, out: &mut Outcome<'_>) {
    let results: Vec<Outcome<'_>> = held
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(i, s)| {
            run_in(
                s,
                value,
                at,
                below_here(out, &format!("oneOf/{i}")),
                out.inexact,
            )
        })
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
    out: &mut Outcome<'_>,
) {
    let c = run_in(condition, value, at, below_here(out, "if"), out.inexact);
    let then =
        branch("then", map).map(|s| run_in(s, value, at, below_here(out, "then"), out.inexact));
    let otherwise =
        branch("else", map).map(|s| run_in(s, value, at, below_here(out, "else"), out.inexact));
    let take = |branch: Option<Outcome<'_>>, out: &mut Outcome<'_>, which: &str| {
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
        let fails = |b: &Option<Outcome<'_>>| b.as_ref().is_some_and(Outcome::invalid);
        let sound = |b: &Option<Outcome<'_>>| b.as_ref().is_none_or(Outcome::valid);
        if fails(&then) && fails(&otherwise) {
            fail(out, at, "must match \"then\" and \"else\" schemas");
        } else if !(sound(&then) && sound(&otherwise)) {
            out.undecided.push(format!("{} if", at_of(at)));
        }
    }
}

fn fail(out: &mut Outcome<'_>, at: &str, message: &str) {
    fail_about(out, at, at, message);
}

fn fail_about(out: &mut Outcome<'_>, at: &str, about: &str, message: &str) {
    out.errors.push(Issue {
        sentence: format!("{} {message}", at_of(at)),
        about: String::from(about),
        location: out.location.clone(),
    });
}

fn common(map: &Map<String, Value>, value: &Value, at: &str, out: &mut Outcome<'_>) {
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
    if let Some(expected) = map.get("const") {
        match literal_equal(expected, value, &below_here(out, "const"), out.inexact) {
            Some(false) => fail(out, at, "must be equal to constant"),
            None => out.undecided.push(format!("{} const", at_of(at))),
            Some(true) => {}
        }
    }
    if let Some(Value::Array(allowed)) = map.get("enum") {
        let mut uncertain = false;
        for (i, candidate) in allowed.iter().enumerate() {
            match literal_equal(
                candidate,
                value,
                &below_here(out, &format!("enum/{i}")),
                out.inexact,
            ) {
                Some(true) => return,
                None => uncertain = true,
                Some(false) => {}
            }
        }
        if uncertain {
            out.undecided.push(format!("{} enum", at_of(at)));
        } else {
            fail(out, at, "must be equal to one of the allowed values");
        }
    }
}

/// A host-rounded schema literal cannot attest to an integer outside the binary64 safe range.
fn unsafe_integer(text: &str) -> bool {
    is_integer(text) == Some(true)
        && (compare(text, "9007199254740991") == Some(core::cmp::Ordering::Greater)
            || compare(text, "-9007199254740991") == Some(core::cmp::Ordering::Less))
}

fn literal_equal(expected: &Value, value: &Value, path: &str, inexact: &[String]) -> Option<bool> {
    if inexact.is_empty() {
        return Some(values_equal(expected, value));
    }
    match (expected, value) {
        (Value::Number(_), Value::Number(n))
            if inexact.iter().any(|p| p == path) && unsafe_integer(&n.to_string()) =>
        {
            None
        }
        (Value::Object(a), Value::Object(b)) if a.len() == b.len() => {
            all_equal(a.iter().map(|(k, v)| match b.get(k) {
                Some(actual) => literal_equal(v, actual, &child(path, k), inexact),
                None => Some(false),
            }))
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => all_equal(
            a.iter()
                .zip(b)
                .enumerate()
                .map(|(i, (v, w))| literal_equal(v, w, &child(path, &i.to_string()), inexact)),
        ),
        _ => Some(values_equal(expected, value)),
    }
}

fn all_equal(results: impl Iterator<Item = Option<bool>>) -> Option<bool> {
    let mut result = Some(true);
    for equality in results {
        match equality {
            Some(false) => return Some(false),
            None => result = None,
            Some(true) => {}
        }
    }
    result
}

fn numeric(map: &Map<String, Value>, text: &str, at: &str, out: &mut Outcome<'_>) {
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
            if !out.inexact.is_empty()
                && out.inexact.contains(&below_here(out, keyword))
                && unsafe_integer(text)
            {
                out.undecided.push(format!("{} {keyword}", at_of(at)));
                continue;
            }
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

fn string(map: &Map<String, Value>, s: &str, at: &str, out: &mut Outcome<'_>) {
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

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum CanonicalValue<'a> {
    Null,
    Bool(bool),
    Number(String),
    String(&'a str),
    Array(Vec<Self>),
    Object(BTreeMap<&'a str, Self>),
}

impl<'a> CanonicalValue<'a> {
    fn from_value(v: &'a Value) -> Self {
        match v {
            Value::Null => Self::Null,
            Value::Bool(b) => Self::Bool(*b),
            Value::Number(n) => {
                let raw = n.to_string();
                Self::Number(value_key(&raw).unwrap_or(raw))
            }
            Value::String(s) => Self::String(s.as_str()),
            Value::Array(arr) => Self::Array(arr.iter().map(Self::from_value).collect()),
            Value::Object(map) => Self::Object(
                map.iter()
                    .map(|(k, val)| (k.as_str(), Self::from_value(val)))
                    .collect(),
            ),
        }
    }
}

fn first_duplicate_pair(items: &[Value]) -> Option<(usize, usize)> {
    let mut seen: BTreeMap<CanonicalValue<'_>, usize> = BTreeMap::new();
    for (j, item) in items.iter().enumerate() {
        let key = CanonicalValue::from_value(item);
        if let Some(&i) = seen.get(&key) {
            return Some((j, i));
        }
        seen.insert(key, j);
    }
    None
}

fn array(map: &Map<String, Value>, items: &[Value], at: &str, out: &mut Outcome<'_>) {
    let count = u64::try_from(items.len()).unwrap_or(u64::MAX);
    if let Some(min) = below(map, "minItems", count) {
        fail(out, at, &format!("must NOT have fewer than {min} items"));
    }
    if let Some(max) = above(map, "maxItems", count) {
        fail(out, at, &format!("must NOT have more than {max} items"));
    }
    if map.get("uniqueItems") == Some(&Value::Bool(true))
        && let Some((j, i)) = first_duplicate_pair(items)
    {
        fail(
            out,
            at,
            &format!("must NOT have duplicate items (items ## {j} and {i} are identical)"),
        );
    }
}

fn object(map: &Map<String, Value>, members: &Map<String, Value>, at: &str, out: &mut Outcome<'_>) {
    if let Some(Value::Array(required)) = map.get("required") {
        for name in required.iter().filter_map(Value::as_str) {
            // Only a member the object has: no name is inherited.
            if !members.contains_key(name) {
                fail_about(
                    out,
                    at,
                    &child(at, name),
                    &format!("must have required property '{name}'"),
                );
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

fn run(schema: &Value, value: &Value, at: &str) -> Outcome<'static> {
    run_in(schema, value, at, String::new(), &[])
}

/// A fresh outcome for the subschema at `location` of the schema.
fn run_in<'a>(
    schema: &Value,
    value: &Value,
    at: &str,
    location: String,
    inexact: &'a [String],
) -> Outcome<'a> {
    let mut out = Outcome {
        inexact,
        location,
        ..Outcome::default()
    };
    eval(schema, value, at, &mut out);
    out
}

/// Evaluates `f` with the location in the schema moved into `segment`.
fn within<R>(out: &mut Outcome<'_>, segment: &str, f: impl FnOnce(&mut Outcome<'_>) -> R) -> R {
    let kept = out.location.len();
    out.location.push('/');
    out.location.push_str(segment);
    let result = f(out);
    out.location.truncate(kept);
    result
}

/// The location of a subschema one segment below the one `out` is evaluating.
fn below_here(out: &Outcome<'_>, segment: &str) -> String {
    format!("{}/{segment}", out.location)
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

fn position(keyword: &str) -> Option<Shape> {
    POSITIONS
        .iter()
        .find(|(k, _, _)| *k == keyword)
        .map(|(_, shape, _)| *shape)
}

/// What the schema itself gets wrong, found before any instance is evaluated so that no combinator
/// (`not`, `anyOf`, `if`) can invert or hide it: a `pattern` (the protocol has no regular
/// expression) and a `format` name outside the eight of spec §4.7.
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

/// The items with each repeat dropped, in the order first seen.
fn first_seen<T: Ord + Clone>(items: Vec<T>) -> Vec<T> {
    let mut seen: BTreeSet<T> = BTreeSet::new();
    let mut kept: Vec<T> = Vec::new();
    for item in items {
        if seen.insert(item.clone()) {
            kept.push(item);
        }
    }
    kept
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
        // One sentence per failure of the reader's: members that fail the same way say it once.
        Verdict::Invalid(first_seen(
            out.errors.into_iter().map(|i| i.sentence).collect(),
        ))
    } else if out.undecided.is_empty() {
        Verdict::Valid
    } else {
        Verdict::Undecided(out.undecided)
    }
}

/// Whether two numbers, as written, are one number: by the exact key of `number::value_key`, of
/// any size, with no threshold. Text that is not a number is compared as text.
fn numbers_equal(a: &str, b: &str) -> bool {
    match (value_key(a), value_key(b)) {
        (Some(x), Some(y)) => x == y,
        _ => a == b,
    }
}

/// Whether two values state the same thing: objects by their members whatever their order,
/// numbers by value, everything else as it is.
pub fn values_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => numbers_equal(&x.to_string(), &y.to_string()),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(k, v)| y.get(k).is_some_and(|w| values_equal(v, w)))
        }
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(v, w)| values_equal(v, w))
        }
        _ => a == b,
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

    use core::cmp::Ordering;
    use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

    static COMPARISONS: AtomicU64 = AtomicU64::new(0);

    #[derive(Clone, Debug)]
    struct Counted(u64);

    impl PartialEq for Counted {
        fn eq(&self, other: &Self) -> bool {
            self.cmp(other) == Ordering::Equal
        }
    }
    impl Eq for Counted {}
    impl PartialOrd for Counted {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }
    impl Ord for Counted {
        fn cmp(&self, other: &Self) -> Ordering {
            COMPARISONS.fetch_add(1, Relaxed);
            self.0.cmp(&other.0)
        }
    }

    #[test]
    fn dropping_repeats_costs_n_log_n_comparisons_and_keeps_first_seen_order() {
        let n = 4096_u64;
        // A fixed scramble of 0..n (2749 is odd, so coprime to 4096): not ascending, not descending.
        let first: Vec<u64> = (0..n).map(|i| i * 2749 % n).collect();
        assert!(first.windows(2).any(|w| w[0] > w[1]) && first.windows(2).any(|w| w[0] < w[1]));
        // Every value twice, the second run in reverse: n distinct, 2n items.
        let items: Vec<Counted> = first
            .iter()
            .chain(first.iter().rev())
            .copied()
            .map(Counted)
            .collect();
        COMPARISONS.store(0, Relaxed);
        let kept = first_seen(items);
        let spent = COMPARISONS.load(Relaxed);
        assert_eq!(
            kept.iter().map(|c| c.0).collect::<Vec<_>>(),
            first,
            "first-seen order, not the set's sorted order"
        );
        // 2n items, each a lookup and at most one insert in a tree of at most n: about 4 * n * log2(n).
        let bound = 6 * n * 12;
        assert!(
            spent <= bound,
            "{spent} comparisons for {n} distinct items (bound {bound})"
        );
    }

    #[test]
    fn unique_items_handles_large_arrays_and_reports_first_duplicate_indices() {
        let mut items: Vec<Value> = (0..10_000_u64).map(|i| json!(i)).collect();
        assert_eq!(first_duplicate_pair(&items), None);
        // Duplicate at the end matching index 42, plus a second duplicate later.
        items.push(json!(42.0));
        items.push(json!(7));
        assert_eq!(first_duplicate_pair(&items), Some((10_000, 42)));
    }
}
