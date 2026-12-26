//! This module owns declared secrets and replacing them (spec §5.3).
//!
//! A [`SecretSet`] holds the values of the declared secrets a run was handed. Replacing them in a
//! string finds every occurrence of every value, joins the occurrences that overlap into one span,
//! and puts the literal `[redacted]` in place of each span. One pass over the original text:
//!
//! - a secret that contains another is replaced whole, and one that overlaps another leaves no
//!   tail of either;
//! - what a replacement wrote is never searched again, so a secret that is a piece of the marker
//!   (`red`) cannot eat it;
//! - two occurrences side by side stay two replacements.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;

/// The literal that stands where a secret was (spec §5.3).
pub const REDACTED: &str = "[redacted]";

/// The values of a run's declared secrets.
///
/// An empty value is dropped: it was supplied and the head records that, but it has nothing to
/// replace, and the empty string occurs everywhere. A value that holds a character JSON escapes
/// (a quote, a backslash, a control character) also holds the spelling it takes inside JSON text,
/// because the writer sometimes encodes a value as text before it scrubs it as text.
///
/// Its `Debug` output counts the values and never prints one.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct SecretSet {
    values: Vec<String>,
    /// The exact value of each secret that is a number (`number::value_key`), so a number is
    /// found whatever way it is spelt and whether or not the writer can hold it.
    number_keys: Vec<String>,
}

impl core::fmt::Debug for SecretSet {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SecretSet")
            .field("values", &self.values.len())
            .finish_non_exhaustive()
    }
}

impl SecretSet {
    /// No secrets: nothing is replaced.
    pub fn none() -> Self {
        Self::default()
    }

    /// The set of these values.
    pub fn new<'a>(values: impl IntoIterator<Item = &'a str>) -> Self {
        let mut all: Vec<String> = Vec::new();
        for value in values {
            if value.is_empty() {
                continue;
            }
            all.push(String::from(value));
            let escaped = json_spelling(value);
            if escaped != value {
                all.push(escaped);
            }
        }
        // Longest first, then by bytes, so the set does not depend on the order it was given.
        all.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
        all.dedup();
        let mut number_keys: Vec<String> = all
            .iter()
            .filter(|value| value.parse::<serde_json::Number>().is_ok())
            .filter_map(|value| crate::write::number::value_key(value))
            .collect();
        number_keys.sort();
        number_keys.dedup();
        Self {
            values: all,
            number_keys,
        }
    }

    /// Whether the set holds no value to replace.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// The secret values in replacement order (longest first, deduplicated, with JSON-escaped
    /// spellings included and empty values omitted).
    pub(crate) fn values(&self) -> &[String] {
        &self.values
    }

    /// Whether any value occurs in `text`.
    pub fn occurs_in(&self, text: &str) -> bool {
        self.values.iter().any(|v| text.contains(v.as_str()))
    }

    /// Whether the number written `token` has the value of a declared secret that is a number,
    /// in whatever spelling either is written: a PIN of `1.50` is found as `1.5` or `15e-1`, `100`
    /// as `1e2`, and `1e-400`, which the writer cannot hold, as `10e-401`. Exact, by decimal value.
    pub(crate) fn is_number(&self, token: &str) -> bool {
        !self.number_keys.is_empty()
            && crate::write::number::value_key(token)
                .is_some_and(|key| self.number_keys.binary_search(&key).is_ok())
    }

    /// Whether any value has fewer than `chars` characters (Unicode scalar values). A value's JSON
    /// spelling is never shorter than the value, which the set also holds.
    pub(crate) fn has_shorter_than(&self, chars: usize) -> bool {
        self.values.iter().any(|v| v.chars().count() < chars)
    }

    /// Whether `text` is exactly one of the values.
    pub(crate) fn is_value(&self, text: &str) -> bool {
        self.values.iter().any(|v| v == text)
    }

    /// Every occurrence of every value in `text`, as byte ranges, overlapping ones included.
    pub(crate) fn spans(&self, text: &str) -> Vec<(usize, usize)> {
        let mut spans: Vec<(usize, usize)> = Vec::new();
        for value in &self.values {
            let mut from = 0;
            while let Some(rest) = text.get(from..)
                && let Some(at) = rest.find(value.as_str())
            {
                let start = from + at;
                spans.push((start, start + value.len()));
                // The next occurrence may overlap this one: step one character on.
                from = start
                    + rest
                        .get(at..)
                        .and_then(|s| s.chars().next())
                        .map_or(1, char::len_utf8);
            }
        }
        spans
    }

    /// `text` with every secret replaced, or `None` when none occurs.
    pub(crate) fn replace(&self, text: &str) -> Option<String> {
        let mut spans = self.spans(text);
        if spans.is_empty() {
            return None;
        }
        spans.sort_unstable();
        let mut out = String::with_capacity(text.len());
        let mut copied = 0;
        let mut merged: Option<(usize, usize)> = None;
        for (start, end) in spans {
            match merged {
                Some((s, e)) if start < e => merged = Some((s, e.max(end))),
                Some((s, e)) => {
                    out.push_str(text.get(copied..s).unwrap_or(""));
                    out.push_str(REDACTED);
                    copied = e;
                    merged = Some((start, end));
                }
                None => merged = Some((start, end)),
            }
        }
        if let Some((s, e)) = merged {
            out.push_str(text.get(copied..s).unwrap_or(""));
            out.push_str(REDACTED);
            copied = e;
        }
        out.push_str(text.get(copied..).unwrap_or(""));
        Some(out)
    }
}

/// `value` as it is spelt inside a JSON string, without the quotes.
fn json_spelling(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < ' ' => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out
}
