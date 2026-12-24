//! Reading one line into a message type, without a silent misreading.
//!
//! `serde_json`'s `arbitrary_precision` feature holds a number as text, and spells it as the object
//! `{"$serde_json::private::Number": "12"}` while it moves it between types. Reading that object
//! back yields the number, so a line whose free JSON value (`measured`, `limit`, a step's `detail`,
//! a schema document, any key a type does not name) happens to carry that object is read as a
//! number: the evidence changes type and content, and nothing says so. The schemas allow such an
//! object there. [`from_line`] refuses any line that has one, so the core never misreads a line.
//!
//! It also refuses a line in which an object names the same member twice, at any depth: JSON
//! text allows it, but which value is meant is undefined, and the core keeps neither silently
//! (owner ruling, 2026-12-02).

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use serde::de::DeserializeOwned;

/// The keys `serde_json` reserves: the first for a number it holds as text
/// (`arbitrary_precision`), the second for raw JSON (`raw_value`). Either feature may be on in a
/// build that links the core, since Cargo unifies a dependency's features across the build, and
/// each makes an object whose key is its token read as something else. So the core refuses both
/// keys, whatever features are on, and never changes a tool's evidence silently.
pub(crate) const RESERVED_KEYS: [&str; 2] = [
    "$serde_json::private::Number",
    "$serde_json::private::RawValue",
];

/// Why [`from_line`] did not return a message.
#[derive(Debug)]
pub enum LineError {
    /// An object in the line has a key `serde_json` reserves (spelt with or without JSON escapes):
    /// the one for a number held as text, which it would read as a number, or the one for raw JSON,
    /// which it would read as the JSON its string holds when its `raw_value` feature is on.
    ReservedKey,
    /// An object in the line names the same member twice (compared once escapes are decoded), at
    /// any depth. A line with a repeated member name is invalid, so no value is kept; the key is
    /// the first one repeated.
    DuplicateKey(String),
    /// The line is not JSON, or is not the message type asked for.
    Json(serde_json::Error),
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReservedKey => write!(
                f,
                "an object in the line has a key serde_json reserves ({} or {}): the first can make the object read as a number, and the second, in a build with serde_json's raw_value feature enabled, as the JSON its string holds (serde_json checks only an object's first member name); the core refuses both, wherever they stand, so every build answers alike",
                RESERVED_KEYS[0], RESERVED_KEYS[1]
            ),
            Self::DuplicateKey(key) => {
                write!(f, "an object in the line names the member {key:?} twice")
            }
            Self::Json(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for LineError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::ReservedKey | Self::DuplicateKey(_) => None,
            Self::Json(e) => Some(e),
        }
    }
}

/// Reads one line of JSON into the message type `T`.
///
/// This is the one entry point for reading a line: it refuses a line in which an object repeats a
/// member name, and a line that carries the key
/// `serde_json` reserves for numbers ([`LineError::ReservedKey`]), found by decoding every object key
/// of the raw text, and otherwise reads it as `serde_json::from_str` does. Reading with
/// `serde_json::from_str` directly would misread such a line silently.
///
/// # Errors
///
/// [`LineError::ReservedKey`] as above; [`LineError::DuplicateKey`] when an object repeats a
/// member name, which no type reads; [`LineError::Json`] when the line is not JSON or does not
/// fit `T`.
pub fn from_line<T: DeserializeOwned>(line: &str) -> Result<T, LineError> {
    let sorted = serde_json::to_string(&sorted_value(line)?).map_err(LineError::Json)?;
    serde_json::from_str(&sorted).map_err(LineError::Json)
}

/// Reads a free JSON value with the lexical ordering used by native messages.
pub(crate) fn sorted_value(line: &str) -> Result<serde_json::Value, LineError> {
    let mut value: serde_json::Value = from_ordered_line(line)?;
    value.sort_all_objects();
    Ok(value)
}

/// Reads an object whose caller exposes source member order, with the same key checks.
pub(crate) fn from_ordered_line<T: DeserializeOwned>(line: &str) -> Result<T, LineError> {
    match first_fault(line) {
        Some(Fault::Reserved) => return Err(LineError::ReservedKey),
        Some(Fault::Duplicate(key)) => return Err(LineError::DuplicateKey(key)),
        None => {}
    }
    serde_json::from_str(line).map_err(LineError::Json)
}

/// What the scan of a line found wrong with its keys.
enum Fault {
    Reserved,
    Duplicate(String),
}

/// The first key of `text` that is the reserved key or repeats a key of its own object, once its
/// escapes are decoded (so `"a"` and `"\u0061"` are one key).
///
/// A scan of the raw text, not a parse: it follows the nesting of `{`, `[`, `}` and `]` outside
/// strings, and a string is a key when it opens an object or follows a `,` inside one. A malformed
/// line may scan to either answer; it is then refused by the parse that follows.
fn first_fault(text: &str) -> Option<Fault> {
    let bytes = text.as_bytes();
    // One entry per open container: the keys seen so far for an object, `None` for an array.
    let mut open: Vec<Option<BTreeSet<String>>> = Vec::new();
    let mut key_next = false;
    let mut i = 0;
    while let Some(&b) = bytes.get(i) {
        match b {
            b'{' => {
                open.push(Some(BTreeSet::new()));
                key_next = true;
            }
            b'[' => {
                open.push(None);
                key_next = false;
            }
            b'}' | b']' => {
                open.pop();
                key_next = false;
            }
            b',' => key_next = matches!(open.last(), Some(Some(_))),
            b'"' => {
                let (decoded, next) = read_string(bytes, i + 1);
                if key_next {
                    if RESERVED_KEYS.contains(&decoded.as_str()) {
                        return Some(Fault::Reserved);
                    }
                    let repeated = open
                        .last_mut()
                        .and_then(Option::as_mut)
                        .is_some_and(|seen| !seen.insert(decoded.clone()));
                    if repeated {
                        return Some(Fault::Duplicate(decoded));
                    }
                }
                key_next = false;
                i = next;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Decodes the string whose contents start at `from`; returns it and the index after its closing
/// quote (or the end of the text, for an unterminated one). A lone surrogate escape decodes to
/// U+FFFD, which cannot be part of the reserved key.
fn read_string(bytes: &[u8], from: usize) -> (String, usize) {
    let mut raw: Vec<u8> = Vec::new();
    let mut i = from;
    while let Some(&b) = bytes.get(i) {
        match b {
            b'"' => return (String::from_utf8_lossy(&raw).into_owned(), i + 1),
            b'\\' => {
                i += 1;
                match bytes.get(i) {
                    Some(b'n') => raw.push(b'\n'),
                    Some(b't') => raw.push(b'\t'),
                    Some(b'r') => raw.push(b'\r'),
                    Some(b'b') => raw.push(0x08),
                    Some(b'f') => raw.push(0x0c),
                    Some(b'u') => {
                        let (c, used) = read_unicode(bytes, i + 1);
                        let mut buf = [0_u8; 4];
                        raw.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
                        i += used;
                    }
                    Some(&other) => raw.push(other),
                    None => break,
                }
                i += 1;
            }
            other => {
                raw.push(other);
                i += 1;
            }
        }
    }
    (String::from_utf8_lossy(&raw).into_owned(), bytes.len())
}

/// Reads the four hex digits after `\u` (and a second `\uXXXX` when the first is a high
/// surrogate); returns the character and how many bytes were used after the `u`.
fn read_unicode(bytes: &[u8], from: usize) -> (char, usize) {
    let Some(first) = hex4(bytes, from) else {
        return (char::REPLACEMENT_CHARACTER, 0);
    };
    let low = hex4(bytes, from + 6).filter(|second| {
        (0xD800..0xDC00).contains(&first)
            && bytes.get(from + 4) == Some(&b'\\')
            && bytes.get(from + 5) == Some(&b'u')
            && (0xDC00..0xE000).contains(second)
    });
    if let Some(second) = low {
        let c = 0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00);
        return (char::from_u32(c).unwrap_or(char::REPLACEMENT_CHARACTER), 10);
    }
    (
        char::from_u32(first).unwrap_or(char::REPLACEMENT_CHARACTER),
        4,
    )
}

fn hex4(bytes: &[u8], from: usize) -> Option<u32> {
    let digits = bytes.get(from..from + 4)?;
    let mut value = 0_u32;
    for &d in digits {
        value = value * 16 + char::from(d).to_digit(16)?;
    }
    Some(value)
}
