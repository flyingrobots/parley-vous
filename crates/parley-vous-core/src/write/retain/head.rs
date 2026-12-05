//! This module owns how retention learns whose a receipt is from its first line, in bounded
//! memory whatever the line's length, and the digest that ties a bundle's sidecars to that very
//! line.
//!
//! **The writer's line contract.** Every line this writer renders opens with its envelope
//! (`event`, `t`, `seq`, `run`), then the record's own members in their order, and ends with
//! `_schema` (`write::render_value`'s "a line always opens with its event and ends with its
//! schema"). A receipt head's own members begin with `tool` (`write::build_head`), so `event`,
//! `run` and `tool` come before `argv`, `resolved` and the rest, which may be any size.
//!
//! Every first line is checked whole as one well-formed JSON object that repeats no member name
//! at any depth (spec §1.5 rule 2, names compared as the reader compares them), streamed through
//! a check that holds no value (the `json_check` module), and only a valid line has an identity:
//! a line that repeats a name states no single value, so it is no head, whichever of its values
//! a parse would keep.
//! A line no longer than [`WINDOW`] bytes is then parsed whole. A longer one is read in chunks of
//! [`CHUNK`] bytes, keeping only its first [`WINDOW`] bytes, its last [`TAIL`] bytes and a running
//! SHA-256: the identity comes from the leading scalar members of the first window, and the
//! `_schema` from the last member of the tail. A long line that does not follow the contract
//! (its identity not among the leading scalars, its `_schema` not last) is not this writer's,
//! and is never counted or deleted. A line longer than [`LINE_LIMIT`] (64 MiB) is not read to
//! its end, and is never counted or deleted either.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use super::candidates::Checked;
use super::json_check::JsonCheck;
use crate::port::{ByteWindow, DirHandle, Filesystem, FsErrorKind};
use crate::read::identity::is_protocol_record;

/// How much of a file is read at a time.
const CHUNK: u32 = 8192;

/// The first bytes of a long head line kept, for its identity: 64 KiB.
const WINDOW: usize = 64 * 1024;

/// The last bytes of a long head line kept, for its `_schema`: 4 KiB.
const TAIL: usize = 4 * 1024;

/// The longest first line read to its end: 64 MiB. A longer one is not counted.
const LINE_LIMIT: u64 = 64 * 1024 * 1024;

/// How many hexadecimal digits of the first line's SHA-256 a sidecar quarantine name carries.
pub(super) const DIGEST_DIGITS: usize = 16;

/// Whose a receipt is, from its first line: the protocol's `receipt.head` with string `tool`
/// and `run`, and the digest of the line's exact bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct HeadIdentity {
    pub(super) tool: String,
    pub(super) run: String,
    /// The first [`DIGEST_DIGITS`] lowercase hexadecimal digits of the SHA-256 of the first
    /// line, without its newline: it changes with any byte of the head, so it ties a bundle's
    /// sidecars to this receipt and no other, a run of the same tool and run id included.
    pub(super) digest: String,
}

/// The identity of the receipt `name`, or `None` when its first line is confirmed not a
/// protocol head of this writer's shape (nothing there, empty, no newline, not JSON, a repeated
/// member name, nested deeper than the reader reads, another event or schema, a long line out of
/// contract, too long). A host error is returned.
pub(super) fn read_identity<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    name: &str,
) -> Checked<Option<HeadIdentity>> {
    let Some(line) = scan_line(fs, dir, name)? else {
        return Ok(None);
    };
    let fields = if line.whole {
        let Ok(head) = serde_json::from_slice::<Map<String, Value>>(&line.window) else {
            return Ok(None);
        };
        head
    } else {
        let Some(fields) = long_line_fields(&line.window, &line.tail) else {
            return Ok(None);
        };
        fields
    };
    // The protocol's head by the reader's rule (spec §4.6).
    if !is_protocol_record(&fields, "receipt.head") {
        return Ok(None);
    }
    let field = |key: &str| fields.get(key).and_then(Value::as_str).map(String::from);
    Ok(field("tool")
        .zip(field("run"))
        .map(|(tool, run)| HeadIdentity {
            tool,
            run,
            digest: line.digest,
        }))
}

/// A first line as read: its first bytes, its last bytes, whether `window` is all of it, and
/// its digest.
struct ScannedLine {
    window: Vec<u8>,
    tail: Vec<u8>,
    whole: bool,
    digest: String,
}

/// Reads the first line of `name` in chunks, in bounded memory.
fn scan_line<F: Filesystem>(fs: &F, dir: DirHandle, name: &str) -> Checked<Option<ScannedLine>> {
    let mut window: Vec<u8> = Vec::new();
    let mut tail: Vec<u8> = Vec::new();
    let mut hasher = Sha256::new();
    let mut check = JsonCheck::new();
    let mut offset: u64 = 0;
    loop {
        let chunk = match fs.read_at_in(dir, name, ByteWindow::new(offset, CHUNK)) {
            Ok(chunk) => chunk,
            Err(e) if e.kind() == FsErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.kind()),
        };
        if chunk.is_empty() {
            // No newline: not a whole line, so no head.
            return Ok(None);
        }
        let end = chunk.iter().position(|byte| *byte == b'\n');
        let part = chunk.get(..end.unwrap_or(chunk.len())).unwrap_or_default();
        hasher.update(part);
        check.feed(part);
        let room = WINDOW.saturating_sub(window.len());
        window.extend_from_slice(part.get(..room.min(part.len())).unwrap_or_default());
        tail.extend_from_slice(part);
        if tail.len() > TAIL {
            tail.drain(..tail.len().saturating_sub(TAIL));
        }
        offset = offset.saturating_add(u64::try_from(part.len()).unwrap_or(u64::MAX));
        if offset > LINE_LIMIT {
            return Ok(None);
        }
        if end.is_some() {
            break;
        }
    }
    // Only a line that is one well-formed JSON object, checked whole, is a head.
    if !check.finish() {
        return Ok(None);
    }
    let whole = u64::try_from(window.len()).unwrap_or(u64::MAX) == offset;
    let digest = hex_prefix(&hasher.finalize());
    Ok(Some(ScannedLine {
        window,
        tail,
        whole,
        digest,
    }))
}

/// The first [`DIGEST_DIGITS`] lowercase hexadecimal digits of `bytes`.
fn hex_prefix(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(DIGEST_DIGITS);
    for byte in bytes {
        for nibble in [byte >> 4, byte & 0x0f] {
            if out.len() < DIGEST_DIGITS {
                out.push(char::from(
                    HEX.get(usize::from(nibble)).copied().unwrap_or(b'0'),
                ));
            }
        }
    }
    out
}

/// The members a long line of the writer's contract gives: the leading scalar members of its
/// first window, and the `_schema` that is its last member. `None` when it does not fit.
fn long_line_fields(window: &[u8], tail: &[u8]) -> Option<Map<String, Value>> {
    let mut fields: Map<String, Value> = leading_scalars(window)?.into_iter().collect();
    let schema = last_schema(tail)?;
    fields.insert(String::from("_schema"), schema);
    Some(fields)
}

/// The members at the start of a JSON object whose values are strings, numbers, booleans or
/// `null`, up to the first other value or the end of `bytes`. `None` when `bytes` does not
/// open an object.
fn leading_scalars(bytes: &[u8]) -> Option<BTreeMap<String, Value>> {
    let mut at = skip_space(bytes, 0);
    if bytes.get(at) != Some(&b'{') {
        return None;
    }
    at = at.saturating_add(1);
    let mut found = BTreeMap::new();
    loop {
        at = skip_space(bytes, at);
        if bytes.get(at) != Some(&b'"') {
            return Some(found);
        }
        let key_end = string_end(bytes, at)?;
        let key: String = serde_json::from_slice(bytes.get(at..key_end)?).ok()?;
        at = skip_space(bytes, key_end);
        if bytes.get(at) != Some(&b':') {
            return Some(found);
        }
        at = skip_space(bytes, at.saturating_add(1));
        let value_end = match bytes.get(at) {
            Some(b'"') => string_end(bytes, at)?,
            Some(b'{' | b'[') | None => return Some(found),
            Some(_) => scalar_end(bytes, at),
        };
        let Ok(value) = serde_json::from_slice::<Value>(bytes.get(at..value_end)?) else {
            return Some(found);
        };
        found.insert(key, value);
        at = skip_space(bytes, value_end);
        if bytes.get(at) != Some(&b',') {
            return Some(found);
        }
        at = at.saturating_add(1);
    }
}

/// The `_schema` value of a line that ends `,"_schema":{...}}`, from its last bytes.
fn last_schema(tail: &[u8]) -> Option<Value> {
    const MARK: &[u8] = b",\"_schema\":";
    let start = tail
        .windows(MARK.len())
        .rposition(|window| window == MARK)?
        .saturating_add(MARK.len());
    let body = tail.get(start..)?;
    let body = body.strip_suffix(b"}")?;
    serde_json::from_slice::<Value>(body)
        .ok()
        .filter(Value::is_object)
}

fn skip_space(bytes: &[u8], mut at: usize) -> usize {
    while bytes
        .get(at)
        .is_some_and(|byte| matches!(byte, b' ' | b'\t' | b'\n' | b'\r'))
    {
        at = at.saturating_add(1);
    }
    at
}

/// The index just past the string that opens at `at` (a `"`), or `None` when it does not close.
fn string_end(bytes: &[u8], at: usize) -> Option<usize> {
    let mut i = at.saturating_add(1);
    loop {
        match bytes.get(i)? {
            b'\\' => i = i.saturating_add(2),
            b'"' => return Some(i.saturating_add(1)),
            _ => i = i.saturating_add(1),
        }
    }
}

/// The index just past the number or literal that opens at `at`.
fn scalar_end(bytes: &[u8], at: usize) -> usize {
    let mut i = at;
    while bytes
        .get(i)
        .is_some_and(|byte| !matches!(byte, b',' | b'}' | b']' | b' ' | b'\t' | b'\n' | b'\r'))
    {
        i = i.saturating_add(1);
    }
    i
}
