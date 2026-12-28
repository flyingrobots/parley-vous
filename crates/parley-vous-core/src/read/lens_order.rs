//! The npm reader's documented member order in a lens, including fields copied from a head.
use super::Load;
use crate::{
    messages::{Lens, QueryWindow},
    write::MemberOrder,
};
use alloc::{
    borrow::ToOwned,
    collections::BTreeMap,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::cell::RefCell;
use serde_json::{Map, Value};

#[derive(Default)]
pub(crate) struct Sources(RefCell<BTreeMap<(String, usize), MemberOrder>>);
impl Sources {
    pub(super) fn capture(&self, file: &str, line: usize, raw: &str, record: &Map<String, Value>) {
        if record.get("event").and_then(Value::as_str) != Some("receipt.head")
            || !record.get("resolved").is_some_and(Value::is_object)
        {
            return;
        }
        let order = super::scan::resolved_order(raw);
        if !order.is_empty() {
            self.0.borrow_mut().insert((file.to_owned(), line), order);
        }
    }

    pub(super) fn lens(&self, lens: &Lens, load: &Load, window: &QueryWindow) -> MemberOrder {
        let mut order = MemberOrder::new();
        let strings = |names: &[&str]| names.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        for (path, keys) in [
            ("asker", &["tool", "cwd", "task", "on_behalf_of"][..]),
            ("budget", &["records", "bytes", "ms"]),
            ("query", &["run", "seq"]),
            ("window", &["axis", "from", "to"]),
            ("loss", &["bound", "by", "excluded", "folded"]),
        ] {
            order.insert(vec![path.to_owned()], strings(keys));
        }
        for (index, _) in lens.records.iter().enumerate() {
            order.insert(
                vec!["records".to_owned(), index.to_string()],
                strings(&["run", "seq", "event", "t", "code"]),
            );
        }
        let layouts = self.0.borrow();
        let by_run: BTreeMap<_, _> = load.bundles.iter().map(|b| (b.run.as_str(), b)).collect();
        for (i, section) in lens.runs.iter().flatten().enumerate() {
            let prefix = vec!["runs".to_owned(), i.to_string()];
            order.insert(
                prefix.clone(),
                strings(&[
                    "run",
                    "tool",
                    "v",
                    "argv",
                    "resolved",
                    "inv",
                    "reported",
                    "assessment",
                    "head",
                    "folded",
                    "dropped",
                ]),
            );
            let mut folded = prefix.clone();
            folded.push("folded".to_owned());
            order.insert(folded, strings(&["others", "records", "stands_for"]));
            let head = by_run.get(section.run.as_str()).and_then(|b| {
                let (Some(from), Some(to)) = (window.from, window.to) else {
                    return None;
                };
                b.records.iter().find(|r| {
                    r.is_protocol("receipt.head")
                        && r.t
                            .is_some_and(|t| i64::try_from(t).is_ok_and(|t| from <= t && t <= to))
                })
            });
            if section.resolved.is_some()
                && let Some(head) = head
                && let Some(fields) = layouts.get(&(head.file.clone(), head.line))
            {
                for (path, names) in fields {
                    let mut at = prefix.clone();
                    at.push("resolved".to_owned());
                    at.extend(path.iter().cloned());
                    order.insert(at, names.clone());
                }
            }
        }
        order
    }
}
