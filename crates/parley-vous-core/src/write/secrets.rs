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
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SecretSet {
    values: Vec<String>,
    /// Every spelling a secret that is a number can be found in: as given, with the exponent
    /// normalised, and as the writer writes it.
    number_forms: Vec<String>,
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
        let mut number_forms: Vec<String> = Vec::new();
        for value in &all {
            if value.parse::<serde_json::Number>().is_ok() {
                number_forms.extend(number_spellings(value));
            }
        }
        number_forms.sort();
        number_forms.dedup();
        Self {
            values: all,
            number_forms,
        }
    }

    /// Whether the set holds no value to replace.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Whether any value occurs in `text`.
    pub fn occurs_in(&self, text: &str) -> bool {
        self.values.iter().any(|v| text.contains(v.as_str()))
    }

    /// Whether the number written `token` is a declared secret, in any spelling of either: a PIN
    /// of `1.50` is found as `1.5`, `1.50` or `15e-1`, and `100` as `1e2`.
    pub(crate) fn is_number(&self, token: &str) -> bool {
        !self.number_forms.is_empty()
            && number_spellings(token)
                .iter()
                .any(|form| self.number_forms.binary_search(form).is_ok())
    }

    /// Whether `text` is exactly one of the values.
    pub(crate) fn is_value(&self, text: &str) -> bool {
        self.values.iter().any(|v| v == text)
    }

    /// `text` with every secret replaced, or `None` when none occurs.
    pub(crate) fn replace(&self, text: &str) -> Option<String> {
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

/// The spellings by which a number token can be recognised: as written, with `E` and `+` in the
/// exponent normalised, and as the writer would write it (when it can).
fn number_spellings(token: &str) -> Vec<String> {
    let mut forms = Vec::new();
    forms.push(String::from(token));
    forms.push(token.replace('E', "e").replace("e+", "e"));
    if let Ok(written) = crate::write::number::render(token) {
        forms.push(written);
    }
    forms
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
