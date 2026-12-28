//! Refuse a suspected credential on the shared copy and report the location without its value.
use super::project::{ENVELOPE, HistoryTransform, TransformFailed, TransformIdentity};
use super::shapes;
use crate::messages::{TransformLossEntry, TransformLosses, TransformLossesKnown};
use crate::write::shape::escape;
use alloc::{boxed::Box, format, string::String, vec::Vec};
use serde_json::Value;

type Matcher = Box<dyn Fn(&str) -> bool + Send + Sync>;

enum Rules {
    Shipped,
    Custom(Vec<(String, Matcher)>),
}

/// A history transform that withholds a whole record when one body string
/// matches a configured shape. Keys and envelope members are never candidates.
pub struct SuspectedSecrets(Rules);

impl Default for SuspectedSecrets {
    fn default() -> Self {
        Self(Rules::Shipped)
    }
}

impl SuspectedSecrets {
    /// Replace the shipped shapes with a caller's list. The host compiles each
    /// expression once, in its own pattern language, before a run is started.
    /// An empty list is an identity transform.
    ///
    /// # Errors
    ///
    /// Returns the host compiler's first error immediately.
    pub fn compile<F, E>(
        patterns: &[(&str, &str)],
        mut compile: impl FnMut(&str) -> Result<F, E>,
    ) -> Result<Self, E>
    where
        F: Fn(&str) -> bool + Send + Sync + 'static,
    {
        let mut rules: Vec<(String, Matcher)> = Vec::with_capacity(patterns.len());
        for &(name, source) in patterns {
            rules.push((String::from(name), Box::new(compile(source)?)));
        }
        Ok(Self(Rules::Custom(rules)))
    }

    /// Identifies the transform's implementation. Callers may choose their
    /// own name when the configured pattern set needs to be distinguished.
    pub fn identity() -> TransformIdentity {
        TransformIdentity::new(
            "refuseSuspectedSecrets",
            concat!(include_str!("suspected.rs"), include_str!("shapes.rs")),
        )
        .with_losses(TransformLosses {
            known: TransformLossesKnown::Declared,
            entries: Some(alloc::vec![TransformLossEntry {
                pointer: String::from("/*"),
                effect: String::from("removed"),
                extra: serde_json::Map::new(),
            }]),
            extra: serde_json::Map::new(),
        })
    }

    fn matches(&self, text: &str) -> Option<&str> {
        match &self.0 {
            Rules::Shipped => shapes::first(text),
            Rules::Custom(rules) => rules
                .iter()
                .find(|(_, f)| f(text))
                .map(|(name, _)| name.as_str()),
        }
    }

    // Pattern names are caller-supplied. A name matching a configured shape
    // must never migrate to stderr via the explanation of a withheld line.
    fn display_name<'a>(&self, name: &'a str) -> &'a str {
        if self.matches(name).is_some() {
            "configured"
        } else {
            name
        }
    }

    /// Only build and examine the pointer when a match has occurred.
    fn scan<'a>(&'a self, value: &Value, path: &mut Vec<String>) -> Option<(&'a str, String)> {
        match value {
            Value::String(text) => {
                let shape = self.display_name(self.matches(text)?);
                let pointer = format!(
                    "/{}",
                    path.iter().map(|s| escape(s)).collect::<Vec<_>>().join("/")
                );
                let key = path
                    .iter()
                    .find_map(|part| self.matches(part))
                    .or_else(|| self.matches(&pointer));
                let location = key.map_or_else(
                    || format!("at {pointer}"),
                    |other| {
                        let other = self.display_name(other);
                        format!(
                            "under a key this warning omits because it matches the {other} shape"
                        )
                    },
                );
                Some((shape, location))
            }
            Value::Array(items) => {
                for (index, child) in items.iter().enumerate() {
                    path.push(format!("{index}"));
                    let hit = self.scan(child, path);
                    path.pop();
                    if hit.is_some() {
                        return hit;
                    }
                }
                None
            }
            Value::Object(members) => {
                for (key, child) in members {
                    if path.is_empty() && ENVELOPE.contains(&key.as_str()) {
                        continue;
                    }
                    path.push(key.clone());
                    let hit = self.scan(child, path);
                    path.pop();
                    if hit.is_some() {
                        return hit;
                    }
                }
                None
            }
            _ => None,
        }
    }
}

impl HistoryTransform for SuspectedSecrets {
    fn project(&mut self, record: Value) -> Result<Option<Value>, TransformFailed> {
        self.project_with_context(record, super::ProjectionContext::default())
            .map_err(|_| TransformFailed)
    }
    fn project_with_context(
        &mut self,
        record: Value,
        _context: super::ProjectionContext,
    ) -> Result<Option<Value>, super::ProjectionError> {
        if !matches!(&self.0,Rules::Custom(rules) if rules.is_empty())
            && let Some((shape, location)) = self.scan(&record, &mut Vec::new())
        {
            let seq = record
                .get("seq")
                .and_then(Value::as_u64)
                .map_or_else(|| String::from("?"), |n| format!("{n}"));
            let problem = format!(
                "the body of seq {seq} matches the {shape} shape {location}, so that line is not on the shared stream; the receipt is unaffected and still carries the value"
            );
            return Err(super::ProjectionError::refuse(
                "history.suspected_secret",
                &problem,
                Some(
                    "declare the value as a secret so the receipt replaces it too, or keep it out of the record",
                ),
            ));
        }
        Ok(Some(record))
    }
}
