//! Reading one line into a message type, without a silent misreading.
//!
//! `serde_json`'s `arbitrary_precision` feature holds a number as text, and spells it as the object
//! `{"$serde_json::private::Number": "12"}` while it moves it between types. Reading that object
//! back yields the number, so a line whose free JSON value (`measured`, `limit`, a step's `detail`,
//! a schema document, any key a type does not name) happens to carry that object is read as a
//! number: the evidence changes type and content, and nothing says so. The schemas allow such an
//! object there. [`from_line`] refuses any line that has one, so the core never misreads a line.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use serde::de::DeserializeOwned;

/// The key `serde_json` reserves for a number it holds as text.
const RESERVED_KEY: &str = "$serde_json::private::Number";

/// Why [`from_line`] did not return a message.
#[derive(Debug)]
pub enum LineError {
    /// An object in the line has the key `serde_json` reserves for a number held as text (spelt
    /// with or without JSON escapes), which `serde_json` would read as a number.
    ReservedKey,
    /// The line is not JSON, or is not the message type asked for.
    Json(serde_json::Error),
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReservedKey => write!(
                f,
                "an object in the line has the key {RESERVED_KEY}, which would be read as a number"
            ),
            Self::Json(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for LineError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::ReservedKey => None,
            Self::Json(e) => Some(e),
        }
    }
}

/// Reads one line of JSON into the message type `T`.
///
/// This is the one entry point for reading a line: it refuses a line that carries the key
/// `serde_json` reserves for numbers ([`LineError::ReservedKey`]), found by decoding every object key
/// of the raw text, and otherwise reads it as `serde_json::from_str` does. Reading with
/// `serde_json::from_str` directly would misread such a line silently.
///
/// # Errors
///
/// [`LineError::ReservedKey`] as above; [`LineError::Json`] when the line is not JSON or does not
/// fit `T`.
pub fn from_line<T: DeserializeOwned>(line: &str) -> Result<T, LineError> {
    if has_reserved_key(line) {
        return Err(LineError::ReservedKey);
    }
    serde_json::from_str(line).map_err(LineError::Json)
}

/// Whether any object key in `text`, once its escapes are decoded, is the reserved key.
///
/// A scan of the raw text, not a parse: it follows the nesting of `{`, `[`, `}` and `]` outside
/// strings, and a string is a key when it opens an object or follows a `,` inside one. A malformed
/// line may scan to either answer; it is then refused by the parse that follows.
fn has_reserved_key(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut in_object: Vec<bool> = Vec::new();
    let mut key_next = false;
    let mut i = 0;
    while let Some(&b) = bytes.get(i) {
        match b {
            b'{' => {
                in_object.push(true);
                key_next = true;
            }
            b'[' => {
                in_object.push(false);
                key_next = false;
            }
            b'}' | b']' => {
                in_object.pop();
                key_next = false;
            }
            b',' => key_next = in_object.last().copied().unwrap_or(false),
            b'"' => {
                let (decoded, next) = read_string(bytes, i + 1);
                if key_next && decoded == RESERVED_KEY {
                    return true;
                }
                key_next = false;
                i = next;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    false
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
