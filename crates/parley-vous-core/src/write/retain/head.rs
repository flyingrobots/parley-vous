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
//! A head is evidence of ownership only when it passes the reader's line rules and integer rules
//! (spec §1.5); this is not schema validation. Every first line is checked whole, streamed
//! through a check that holds no value (the `json_check` module: one object, no repeated member
//! name, nothing beyond the reader's limits, the envelope's integers, and the shipped head's
//! integer fields, which bind only when `_schema` is exactly that pair), and only a line that
//! passes has an identity. A line no longer than [`WINDOW`] bytes is then judged by the reader
//! itself (`read::scan_line`), whose verdict is taken as it is: it must be a record with no
//! violation. A longer one is read in chunks of
//! [`CHUNK`] bytes, keeping only its first [`WINDOW`] bytes, its last [`TAIL`] bytes and a running
//! SHA-256: the identity comes from the leading scalar members of the first window, and the
//! `_schema` from the last member of the tail. A long line that does not follow the contract
//! (its identity or `seq` not among the leading scalars, its `_schema` not last) is not this
//! writer's, and is never counted or deleted. A line longer than [`LINE_LIMIT`] (64 MiB), or one
//! that needs more names tracked at once than the check's budget, is not judged
//! ([`HeadRead::Unjudged`]): never counted or deleted, and reported.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use super::candidates::Checked;
use super::json_check::JsonCheck;
use crate::messages::ReceiptHead;
use crate::port::{ByteWindow, DirHandle, Filesystem, FsErrorKind};
use crate::read::LineOutcome;
use crate::read::identity::is_protocol_record;

/// How much of a file is read at a time.
const CHUNK: u32 = 8192;

/// The first bytes of a long head line kept, for its identity: 64 KiB.
const WINDOW: usize = 64 * 1024;

/// The last bytes of a long head line kept, for its `_schema`: 4 KiB.
const TAIL: usize = 4 * 1024;

/// The longest first line read to its end: 64 MiB. A longer one is not judged.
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
    /// Whether the head is a recorded read's, of any reader (`read::is_recorded_read`): a long
    /// head, of which only the leading members are kept, is never proven one for deletion.
    pub(super) read: bool,
    /// Whether the head was too long to check whole against `read::is_recorded_read`, so
    /// active-read protection treats it as potentially a read in flight (never for deletion).
    pub(super) read_unverified: bool,
}

/// What retention can say of a receipt's first line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum HeadRead {
    /// A protocol head the reader reads as a record with nothing wrong in it: whose it is.
    Head(HeadIdentity),
    /// Confirmed no such head: nothing there, empty, no newline, a line the reader would
    /// quarantine or hold back (not JSON, a repeated member name, an integer that breaks its
    /// rules, beyond its limits), another event or schema, no string `run` or no `seq`, or a long
    /// line out of the writer's contract.
    NotHead,
    /// Not judged: longer than [`LINE_LIMIT`], or needing more names tracked at once than the
    /// check's budget. It may be anyone's, this tool's included.
    Unjudged,
}

/// The identity of the receipt `name`, or `None` when its first line is not a head retention can
/// take as evidence of ownership, or was not judged. A host error is returned.
pub(super) fn read_identity<F: Filesystem>(
    fs: &F,
    dir: DirHandle,
    name: &str,
) -> Checked<Option<HeadIdentity>> {
    Ok(match read_head(fs, dir, name)? {
        HeadRead::Head(identity) => Some(identity),
        HeadRead::NotHead | HeadRead::Unjudged => None,
    })
}

/// What the first line of the receipt `name` is ([`HeadRead`]). A host error is returned.
pub(super) fn read_head<F: Filesystem>(fs: &F, dir: DirHandle, name: &str) -> Checked<HeadRead> {
    let line = match scan_line(fs, dir, name)? {
        Scanned::Line(line) => line,
        Scanned::NotHead => return Ok(HeadRead::NotHead),
        Scanned::Unjudged => return Ok(HeadRead::Unjudged),
    };
    let fields = if line.whole {
        // The reader's own judgement of the line (spec §1.5): a record, with no violation.
        match crate::read::scan_line("", 1, &line.window) {
            LineOutcome::Record(record) if record.violations.is_empty() => match record.value {
                Value::Object(fields) => fields,
                _ => return Ok(HeadRead::NotHead),
            },
            _ => return Ok(HeadRead::NotHead),
        }
    } else {
        // The check applied the reader's line rules and the envelope's integer rules to the
        // whole line; the shipped head's integer fields bind only when `_schema` names exactly
        // that pair, as the reader binds them. The envelope's `seq` must be there, as the reader
        // needs it to place the line.
        match long_line_fields(&line.window, &line.tail) {
            Some(fields)
                if fields.get("seq").is_some_and(Value::is_number)
                    && !(line.breaks_shipped_head && names_shipped_head(&fields)) =>
            {
                fields
            }
            _ => return Ok(HeadRead::NotHead),
        }
    };
    // The protocol's head by the reader's rule (spec §4.6).
    if !is_protocol_record(&fields, "receipt.head") {
        return Ok(HeadRead::NotHead);
    }
    let field = |key: &str| fields.get(key).and_then(Value::as_str).map(String::from);
    let read = crate::read::is_recorded_read(&fields);
    let read_unverified = !line.whole;
    Ok(field("tool")
        .zip(field("run").filter(|run| !run.is_empty()))
        .map_or(HeadRead::NotHead, |(tool, run)| {
            HeadRead::Head(HeadIdentity {
                tool,
                run,
                digest: line.digest,
                read,
                read_unverified,
            })
        }))
}

/// Whether `fields` name exactly the shipped `receipt.head` pair in their `_schema`.
fn names_shipped_head(fields: &Map<String, Value>) -> bool {
    let schema = |key: &str| {
        fields
            .get("_schema")
            .and_then(|s| s.get(key))
            .and_then(Value::as_str)
    };
    schema("id") == Some(ReceiptHead::SCHEMA_ID)
        && schema("version") == Some(ReceiptHead::SCHEMA_VERSION)
}

/// A first line as read: its first bytes, its last bytes, whether `window` is all of it, its
/// digest, and whether it breaks the shipped head's integer fields.
struct ScannedLine {
    window: Vec<u8>,
    tail: Vec<u8>,
    whole: bool,
    digest: String,
    breaks_shipped_head: bool,
}

/// A first line as the scan found it.
enum Scanned {
    Line(ScannedLine),
    NotHead,
    Unjudged,
}

/// Reads the first line of `name` in chunks, in bounded memory, checking it as it goes.
fn scan_line<F: Filesystem>(fs: &F, dir: DirHandle, name: &str) -> Checked<Scanned> {
    let mut window: Vec<u8> = Vec::new();
    let mut tail: Vec<u8> = Vec::new();
    let mut hasher = Sha256::new();
    let mut check = JsonCheck::new();
    let mut offset: u64 = 0;
    loop {
        let chunk = match fs.read_at_in(dir, name, ByteWindow::new(offset, CHUNK)) {
            Ok(chunk) => chunk,
            Err(e) if e.kind() == FsErrorKind::NotFound => return Ok(Scanned::NotHead),
            Err(e) => return Err(e.kind()),
        };
        if chunk.is_empty() {
            // No newline: not a whole line, so no head.
            return Ok(Scanned::NotHead);
        }
        let end = chunk.iter().position(|byte| *byte == b'\n');
        let part = chunk.get(..end.unwrap_or(chunk.len())).unwrap_or_default();
        // Only the line's first LINE_LIMIT bytes are ever checked: a byte past them, whatever
        // it is, makes the line too long to judge. A newline right at the limit is the next
        // chunk's first byte, so a line of exactly LINE_LIMIT bytes is judged whole.
        let room = usize::try_from(LINE_LIMIT.saturating_sub(offset)).unwrap_or(usize::MAX);
        if part.len() > room {
            return Ok(Scanned::Unjudged);
        }
        hasher.update(part);
        check.feed(part);
        if !check.holds() {
            // No need to read on: the line is no head, or was not judged.
            return Ok(if check.over_budget() {
                Scanned::Unjudged
            } else {
                Scanned::NotHead
            });
        }
        let room = WINDOW.saturating_sub(window.len());
        window.extend_from_slice(part.get(..room.min(part.len())).unwrap_or_default());
        tail.extend_from_slice(part);
        if tail.len() > TAIL {
            tail.drain(..tail.len().saturating_sub(TAIL));
        }
        offset = offset.saturating_add(u64::try_from(part.len()).unwrap_or(u64::MAX));
        if end.is_some() {
            break;
        }
    }
    // Only a line that is one well-formed JSON object, checked whole, is a head.
    if !check.finish() {
        return Ok(Scanned::NotHead);
    }
    let whole = u64::try_from(window.len()).unwrap_or(u64::MAX) == offset;
    let digest = hex_prefix(&hasher.finalize());
    Ok(Scanned::Line(ScannedLine {
        window,
        tail,
        whole,
        digest,
        breaks_shipped_head: check.breaks_shipped_head(),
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

/// The members a long head's identity needs: once they are read, nothing after them is.
const IDENTITY: [&str; 4] = ["event", "run", "seq", "tool"];

/// The members at the start of a JSON object whose values are strings, numbers, booleans or
/// `null`, up to the first other value, the first member that does not end within `bytes` (a
/// member cut by the window is never taken in part), or the point where every member of
/// [`IDENTITY`] is read. `None` when `bytes` does not open an object.
fn leading_scalars(bytes: &[u8]) -> Option<BTreeMap<String, Value>> {
    let mut at = skip_space(bytes, 0);
    if bytes.get(at) != Some(&b'{') {
        return None;
    }
    at = at.saturating_add(1);
    let mut found = BTreeMap::new();
    loop {
        if IDENTITY.iter().all(|key| found.contains_key(*key)) {
            return Some(found);
        }
        at = skip_space(bytes, at);
        if bytes.get(at) != Some(&b'"') {
            return Some(found);
        }
        let Some(key_end) = string_end(bytes, at) else {
            return Some(found);
        };
        let Ok(key) = serde_json::from_slice::<String>(bytes.get(at..key_end)?) else {
            return Some(found);
        };
        at = skip_space(bytes, key_end);
        if bytes.get(at) != Some(&b':') {
            return Some(found);
        }
        at = skip_space(bytes, at.saturating_add(1));
        let value_end = match bytes.get(at) {
            // A string closed within the window is whole, even by its last byte.
            Some(b'"') => match string_end(bytes, at) {
                Some(end) => end,
                None => return Some(found),
            },
            Some(b'{') if key == "producer" => match object_end(bytes, at) {
                Some(end) => end,
                None => return Some(found),
            },
            Some(b'{' | b'[') | None => return Some(found),
            Some(_) => {
                // A number or literal that runs to the window's end may go on past it.
                let end = scalar_end(bytes, at);
                if end >= bytes.len() {
                    return Some(found);
                }
                end
            }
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

/// The index just past the object that opens at `at` (a `{`), or `None` when it does not close.
fn object_end(bytes: &[u8], at: usize) -> Option<usize> {
    let mut i = at;
    let mut depth: usize = 0;
    loop {
        match bytes.get(i)? {
            b'"' => i = string_end(bytes, i)?,
            b'{' => {
                depth = depth.saturating_add(1);
                i = i.saturating_add(1);
            }
            b'}' => {
                depth = depth.saturating_sub(1);
                i = i.saturating_add(1);
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => i = i.saturating_add(1),
        }
    }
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
