//! This module owns rules R2 and R3: the envelope every protocol line carries (spec §1.3, §1.5)
//! and validation against the schema for a line's exact pair (spec §4.5, §4.6), which is the core
//! reader's [`Validator`].

use alloc::format;

use serde_json::Value;

use super::lines::{Findings, Line, count};
use crate::read::{Validation, Validator};

/// The fields §1.3 puts on every line.
const ENVELOPE: [&str; 6] = ["event", "t", "seq", "run", "producer", "_schema"];

/// R2: the envelope of every protocol line.
pub(super) fn envelope(all: &[&Line], out: &mut Findings) {
    for line in all {
        for key in ENVELOPE {
            if line.get(key).is_none() {
                out.add(
                    ("R2.envelope", "§1.3"),
                    line.source,
                    line.n,
                    format!("missing {key}"),
                );
            }
        }
        // §1.3 and §1.5: an integer from 0 to 2^53-1, whatever the line's schema.
        for (key, rule) in [("t", "R2.t"), ("seq", "R2.seq")] {
            if line.get(key).is_some() && count(line.get(key)).is_none() {
                out.add(
                    (rule, "§1.3"),
                    line.source,
                    line.n,
                    format!("{key} is not an integer from 0 to 9007199254740991"),
                );
            }
        }
        if let Some(stamp) = line.get("_schema")
            && pair(stamp).is_none()
        {
            out.add(
                ("R2.schema_shape", "§1.3"),
                line.source,
                line.n,
                "_schema needs string id and version",
            );
        }
        if let Some(producer) = line.get("producer")
            && !producer_ok(producer)
        {
            out.add(
                ("R2.producer_shape", "§1.3"),
                line.source,
                line.n,
                "producer needs nonempty string tool, v, and hostname, optional integer pid in 0..=9007199254740991, and optional nonempty string instance",
            );
        }
    }
}

/// Whether `producer` has the required §1.3 shape.
fn producer_ok(producer: &Value) -> bool {
    let Some(obj) = producer.as_object() else {
        return false;
    };
    let nonempty = |key: &str| {
        obj.get(key)
            .and_then(Value::as_str)
            .is_some_and(|s| !s.is_empty())
    };
    let pid_ok = obj.get("pid").is_none_or(|p| count(Some(p)).is_some());
    let instance_ok = obj
        .get("instance")
        .is_none_or(|i| i.as_str().is_some_and(|s| !s.is_empty()));
    nonempty("tool") && nonempty("v") && nonempty("hostname") && pid_ok && instance_ok
}

/// The `_schema` pair, when it is a pair of strings.
fn pair(stamp: &Value) -> Option<(&str, &str)> {
    Some((stamp.get("id")?.as_str()?, stamp.get("version")?.as_str()?))
}

/// R3: each line of a repository pair against the schema for exactly that pair. Returns how many
/// lines were not validated in full: a tool's own pair, or a repository pair with no schema.
pub(super) fn exact_pairs(all: &[&Line], out: &mut Findings) -> usize {
    let validator = Validator::shipped();
    let mut partial = 0;
    for line in all {
        let Some((id, version)) = line.get("_schema").and_then(pair) else {
            continue;
        };
        if !id.starts_with("parley-vous.") {
            partial += 1;
            continue;
        }
        if !validator.has(id, version) {
            out.add(
                ("R3.unknown_pair", "§4.5"),
                line.source,
                line.n,
                format!(
                    "no schema for {id}@{version}; reported as unvalidated, never as validated"
                ),
            );
            partial += 1;
            continue;
        }
        match validator.validate(&Value::Object(line.value.clone())) {
            Validation::Invalid { errors, .. } => out.add(
                ("R3.invalid", "§4.5"),
                line.source,
                line.n,
                format!("{id}@{version}: {}", errors.join("; ")),
            ),
            Validation::Partial { .. } => partial += 1,
            Validation::Validated { .. } | Validation::Unvalidated { .. } => {}
        }
    }
    partial
}
