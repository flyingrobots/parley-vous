//! This module owns rule R6: one run, one counter, and copies of one event that agree (spec §1.3).
//!
//! A copy is the same event, the same `(run, seq)`; only a line whose `run` is a string and whose
//! `seq` is an integer can be a copy of another, and a line of another run is never compared with
//! the named run's. Values are compared by the core's [`values_agree`](crate::read::values_agree):
//! objects by their members, numbers by value.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::Value;

use super::lines::{Findings, Line, describe, same};
use super::start::Named;

/// R6 over every protocol line, in the order they were read.
pub(super) fn one_run(all: &[&Line], named: &Named<'_>, out: &mut Findings) {
    if named.run.is_none() && !named.unbootstrapped {
        return;
    }
    let mut order: Vec<(String, u64)> = Vec::new();
    let mut groups: BTreeMap<(String, u64), Vec<&Line>> = BTreeMap::new();
    for line in all {
        if let Some(run) = &named.run
            && line.run() != Some(run.as_str())
        {
            out.add(
                ("R6.run", "§1.3"),
                line.source,
                line.n,
                format!("run {} is not this run's {run}", describe(line.get("run"))),
            );
        }
        let Some(key) = line.key() else { continue };
        let group = groups.entry(key.clone()).or_default();
        if group.is_empty() {
            order.push(key);
        }
        group.push(line);
    }
    for key in &order {
        if let Some(group) = groups.get(key) {
            agree(key.1, group, out);
        }
    }
}

/// Any two copies that both carry a field agree on it: each field is compared with the first value
/// any copy in the group gave it, not only with the first copy's.
fn agree(seq: u64, group: &[&Line], out: &mut Findings) {
    let Some((first, rest)) = group.split_first() else {
        return;
    };
    let mut fields: Vec<(&String, &Value)> = first.value.iter().collect();
    for line in rest {
        if !same(line.get("event"), first.get("event")) || !same(line.get("t"), first.get("t")) {
            out.add(
                ("R6.copies_disagree", "§1.3"),
                line.source,
                line.n,
                format!(
                    "seq {seq} appears with different event or t on {}:{}",
                    first.source.as_str(),
                    first.n
                ),
            );
            continue;
        }
        for (name, value) in &line.value {
            match fields.iter().find(|(k, _)| *k == name) {
                None => fields.push((name, value)),
                Some((_, seen)) if !crate::read::values_agree(value, seen) => out.add(
                    ("R6.copies_disagree", "§1.3"),
                    line.source,
                    line.n,
                    format!("seq {seq}: copies disagree on {name}"),
                ),
                Some(_) => {}
            }
        }
        if group
            .iter()
            .any(|other| other.source == line.source && !core::ptr::eq(*other, *line))
        {
            out.add(
                ("R6.duplicate", "§1.3"),
                line.source,
                line.n,
                format!("seq {seq} appears twice on {}", line.source.as_str()),
            );
        }
    }
}
