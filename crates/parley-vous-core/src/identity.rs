//! Reference encoder for the three evidence identity domains (spec §2.4 and §2.5):
//!
//! - `receipt-bytes/1`: committed over the exact bytes of a receipt file that passes the
//!   five-step byte-level framing grammar.
//! - `artifact-bytes/1`: committed over the exact bytes of any file (incomplete receipt,
//!   history segment, projected copy, or any other artifact).
//! - `evidence-set/1`: committed over the canonical UTF-8 JSON manifest of §2.5.
//!
//! This module is the single production reference encoder for Parley-vous. It operates purely on
//! bytes and in-memory structures, performs no I/O, consults no schema catalog, and uses an
//! iterative byte-level RFC 8259 scanner so arbitrary nesting depth and unbounded numbers never
//! overflow the call stack or numeric types.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;

use sha2::{Digest, Sha256};

/// Domain identifier for a complete, framed receipt file (spec §2.4).
pub const DOMAIN_RECEIPT_BYTES_1: &str = "receipt-bytes/1";
/// Domain identifier for any artifact file's exact bytes (spec §2.4).
pub const DOMAIN_ARTIFACT_BYTES_1: &str = "artifact-bytes/1";
/// Domain identifier for the canonical evidence manifest (spec §2.5).
pub const DOMAIN_EVIDENCE_SET_1: &str = "evidence-set/1";

const RECEIPT_HEAD_SCHEMA_ID: &[u32] = &[
    112, 97, 114, 108, 101, 121, 45, 118, 111, 117, 115, 46, 114, 101, 99, 101, 105, 112, 116, 46,
    104, 101, 97, 100,
]; // "parley-vous.receipt.head"

const PROTOCOL_END_SCHEMA_ID: &[u32] = &[
    112, 97, 114, 108, 101, 121, 45, 118, 111, 117, 115, 46, 101, 110, 100,
]; // "parley-vous.end"

const KEY_RUN: &[u32] = &[114, 117, 110]; // "run"
const KEY_SCHEMA: &[u32] = &[95, 115, 99, 104, 101, 109, 97]; // "_schema"
const KEY_ID: &[u32] = &[105, 100]; // "id"
const KEY_VERSION: &[u32] = &[118, 101, 114, 115, 105, 111, 110]; // "version"

/// Computes `lowercase_hex(SHA-256("parley-vous:" || over || 0x00 || bytes))`.
pub fn domain_sha256_hex(over: &str, bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"parley-vous:");
    hasher.update(over.as_bytes());
    hasher.update([0u8]);
    hasher.update(bytes);
    let digest: [u8; 32] = hasher.finalize().into();
    let mut out = String::with_capacity(64);
    for byte in digest {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Computes the `artifact-bytes/1` identity digest over `bytes`.
pub fn artifact_identity_hex(bytes: &[u8]) -> String {
    domain_sha256_hex(DOMAIN_ARTIFACT_BYTES_1, bytes)
}

/// Computes the `evidence-set/1` identity digest over canonical manifest bytes.
pub fn evidence_set_identity_hex(manifest_bytes: &[u8]) -> String {
    domain_sha256_hex(DOMAIN_EVIDENCE_SET_1, manifest_bytes)
}

/// Optional resource limits for a reader evaluating the framing grammar (spec §2.4).
///
/// The reference encoder defaults to [`FramingLimits::unbounded`], which imposes no depth,
/// numeric-range, or lone-surrogate restriction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FramingLimits {
    /// Maximum container nesting depth allowed before reporting [`UndecidedReason::DepthLimit`].
    pub max_depth: Option<usize>,
    /// When `false`, numbers that overflow finite IEEE 754 `f64` report
    /// [`UndecidedReason::NumberRange`].
    pub allow_unbounded_numbers: bool,
    /// When `false`, escaped unpaired UTF-16 surrogates report
    /// [`UndecidedReason::LoneSurrogate`].
    pub allow_lone_surrogates: bool,
}

impl FramingLimits {
    /// Unbounded limits matching the normative byte-level framing grammar.
    pub const fn unbounded() -> Self {
        Self {
            max_depth: None,
            allow_unbounded_numbers: true,
            allow_lone_surrogates: true,
        }
    }
}

/// Reason a limit-bound reader could not decide whether a file is framed (spec §2.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UndecidedReason {
    /// Container nesting exceeded [`FramingLimits::max_depth`].
    DepthLimit,
    /// A JSON number exceeded finite `f64` range while unbounded numbers were disallowed.
    NumberRange,
    /// An escaped unpaired surrogate appeared while lone surrogates were disallowed.
    LoneSurrogate,
}

/// Outcome of the five-step `receipt-bytes/1` framing test (spec §2.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Framing {
    /// The file passed all five framing steps and carries its `receipt-bytes/1` digest.
    Framed {
        /// Lowercase hex SHA-256 commitment under `receipt-bytes/1`.
        receipt_bytes_1: String,
    },
    /// The file failed framing at `failed_step` (`1` through `5`).
    NotFramed {
        /// First framing step (`1`..=`5`) that failed.
        failed_step: u8,
    },
    /// A configured reader limit prevented deciding the file; never reported as `NotFramed`.
    Undecided(UndecidedReason),
}

/// Checks `bytes` against the five-step `receipt-bytes/1` framing grammar (spec §2.4) and
/// computes its commitment when framed.
pub fn frame_receipt(bytes: &[u8], limits: &FramingLimits) -> Framing {
    // Step 1: non-empty, ends with LF (0x0A), at least two LF-terminated lines.
    let Some(last) = bytes.last() else {
        return Framing::NotFramed { failed_step: 1 };
    };
    if *last != b'\n' {
        return Framing::NotFramed { failed_step: 1 };
    }
    let Some(without_last_lf) = bytes.get(..bytes.len().saturating_sub(1)) else {
        return Framing::NotFramed { failed_step: 1 };
    };
    let lines: Vec<&[u8]> = without_last_lf.split(|b| *b == b'\n').collect();
    if lines.len() < 2 {
        return Framing::NotFramed { failed_step: 1 };
    }

    let mut expected_run: Option<Vec<u32>> = None;
    let mut first_schema_id: Option<Vec<u32>> = None;
    let mut first_schema_version_ok = false;
    let mut last_schema_id: Option<Vec<u32>> = None;
    let mut last_schema_version_ok = false;
    let mut earlier_protocol_end = false;

    let last_index = lines.len().saturating_sub(1);

    for (idx, line) in lines.iter().enumerate() {
        let info = match scan_line_object(line, limits) {
            Ok(info) => info,
            Err(LineScanError::NotObject) => {
                return Framing::NotFramed { failed_step: 2 };
            }
            Err(LineScanError::Undecided(reason)) => {
                return Framing::Undecided(reason);
            }
        };

        let Some(run) = info.run else {
            return Framing::NotFramed { failed_step: 2 };
        };

        if let Some(prev) = &expected_run {
            if prev != &run {
                return Framing::NotFramed { failed_step: 2 };
            }
        } else {
            expected_run = Some(run);
        }

        if idx == 0 {
            first_schema_id = info.schema_id;
            first_schema_version_ok = info.schema_version_is_string;
        } else if idx == last_index {
            last_schema_id = info.schema_id;
            last_schema_version_ok = info.schema_version_is_string;
        } else if info.schema_id.as_deref() == Some(PROTOCOL_END_SCHEMA_ID) {
            earlier_protocol_end = true;
        }

        if idx == 0
            && idx != last_index
            && first_schema_id.as_deref() == Some(PROTOCOL_END_SCHEMA_ID)
        {
            earlier_protocol_end = true;
        }
    }

    // Step 3: first line has top-level _schema.id == "parley-vous.receipt.head" and string version.
    if first_schema_id.as_deref() != Some(RECEIPT_HEAD_SCHEMA_ID) || !first_schema_version_ok {
        return Framing::NotFramed { failed_step: 3 };
    }

    // Step 4: last line has top-level _schema.id == "parley-vous.end" and string version.
    if last_schema_id.as_deref() != Some(PROTOCOL_END_SCHEMA_ID) || !last_schema_version_ok {
        return Framing::NotFramed { failed_step: 4 };
    }

    // Step 5: no line before the last has top-level _schema.id == "parley-vous.end".
    if earlier_protocol_end {
        return Framing::NotFramed { failed_step: 5 };
    }

    Framing::Framed {
        receipt_bytes_1: domain_sha256_hex(DOMAIN_RECEIPT_BYTES_1, bytes),
    }
}

struct LineInfo {
    run: Option<Vec<u32>>,
    schema_id: Option<Vec<u32>>,
    schema_version_is_string: bool,
}

enum LineScanError {
    NotObject,
    Undecided(UndecidedReason),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ContainerKind {
    RootObject,
    SchemaObject,
    OtherObject,
    Array,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PendingTopField {
    None,
    Run,
    Schema,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PendingSchemaField {
    None,
    Id,
    Version,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FrameState {
    FirstOrEnd,
    Key,
    Colon,
    Value,
    CommaOrEnd,
}

struct Frame {
    kind: ContainerKind,
    state: FrameState,
    top_field: PendingTopField,
    schema_field: PendingSchemaField,
}

impl Frame {
    const fn new(kind: ContainerKind) -> Self {
        Self {
            kind,
            state: FrameState::FirstOrEnd,
            top_field: PendingTopField::None,
            schema_field: PendingSchemaField::None,
        }
    }
}

fn is_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r')
}

fn skip_ws(bytes: &[u8], pos: &mut usize) {
    while let Some(b) = bytes.get(*pos) {
        if is_ws(*b) {
            *pos = pos.saturating_add(1);
        } else {
            break;
        }
    }
}

fn hex_nibble(b: u8) -> Option<u16> {
    match b {
        b'0'..=b'9' => Some(u16::from(b.saturating_sub(b'0'))),
        b'a'..=b'f' => Some(u16::from(b.saturating_sub(b'a').saturating_add(10))),
        b'A'..=b'F' => Some(u16::from(b.saturating_sub(b'A').saturating_add(10))),
        _ => None,
    }
}

fn parse_u16_hex(bytes: &[u8], pos: usize) -> Option<u16> {
    let b0 = hex_nibble(*bytes.get(pos)?)?;
    let b1 = hex_nibble(*bytes.get(pos.checked_add(1)?)?)?;
    let b2 = hex_nibble(*bytes.get(pos.checked_add(2)?)?)?;
    let b3 = hex_nibble(*bytes.get(pos.checked_add(3)?)?)?;
    Some((b0 << 12) | (b1 << 8) | (b2 << 4) | b3)
}

fn scan_escape(
    bytes: &[u8],
    pos: &mut usize,
    out: Option<&mut Vec<u32>>,
    saw_lone_surrogate: &mut bool,
) -> Result<(), LineScanError> {
    let Some(&esc) = bytes.get(*pos) else {
        return Err(LineScanError::NotObject);
    };
    *pos = pos.saturating_add(1);
    match esc {
        b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => {
            if let Some(buf) = out {
                let cp = match esc {
                    b'"' => 0x22,
                    b'\\' => 0x5c,
                    b'/' => 0x2f,
                    b'b' => 0x08,
                    b'f' => 0x0c,
                    b'n' => 0x0a,
                    b'r' => 0x0d,
                    _ => 0x09,
                };
                buf.push(cp);
            }
        }
        b'u' => {
            let Some(u1) = parse_u16_hex(bytes, *pos) else {
                return Err(LineScanError::NotObject);
            };
            *pos = pos.saturating_add(4);
            if (0xD800..=0xDBFF).contains(&u1) {
                let next_low = if bytes.get(*pos) == Some(&b'\\')
                    && bytes.get(pos.saturating_add(1)) == Some(&b'u')
                {
                    parse_u16_hex(bytes, pos.saturating_add(2))
                        .filter(|u2| (0xDC00..=0xDFFF).contains(u2))
                } else {
                    None
                };
                if let Some(u2) = next_low {
                    *pos = pos.saturating_add(6);
                    if let Some(buf) = out {
                        let hi = u32::from(u1.saturating_sub(0xD800));
                        let lo = u32::from(u2.saturating_sub(0xDC00));
                        buf.push(0x10000u32.saturating_add(hi << 10).saturating_add(lo));
                    }
                } else {
                    *saw_lone_surrogate = true;
                    if let Some(buf) = out {
                        buf.push(u32::from(u1));
                    }
                }
            } else {
                if (0xDC00..=0xDFFF).contains(&u1) {
                    *saw_lone_surrogate = true;
                }
                if let Some(buf) = out {
                    buf.push(u32::from(u1));
                }
            }
        }
        _ => return Err(LineScanError::NotObject),
    }
    Ok(())
}

/// Scans a JSON string starting at the opening `"` at `*pos`.
/// If `capture` is `true`, returns decoded code points in `Some(Vec<u32>)`.
fn scan_string(
    bytes: &[u8],
    pos: &mut usize,
    capture: bool,
    allow_lone_surrogates: bool,
) -> Result<Option<Vec<u32>>, LineScanError> {
    if bytes.get(*pos) != Some(&b'"') {
        return Err(LineScanError::NotObject);
    }
    *pos = pos.saturating_add(1);
    let mut out = if capture { Some(Vec::new()) } else { None };
    let mut saw_lone_surrogate = false;

    loop {
        let Some(&b) = bytes.get(*pos) else {
            return Err(LineScanError::NotObject);
        };
        if b == b'"' {
            *pos = pos.saturating_add(1);
            if saw_lone_surrogate && !allow_lone_surrogates {
                return Err(LineScanError::Undecided(UndecidedReason::LoneSurrogate));
            }
            return Ok(out);
        }
        if b < 0x20 {
            return Err(LineScanError::NotObject);
        }
        if b == b'\\' {
            *pos = pos.saturating_add(1);
            scan_escape(bytes, pos, out.as_mut(), &mut saw_lone_surrogate)?;
        } else if b < 0x80 {
            *pos = pos.saturating_add(1);
            if let Some(buf) = out.as_mut() {
                buf.push(u32::from(b));
            }
        } else {
            let end = bytes.len().min(pos.saturating_add(4));
            let Some(window) = bytes.get(*pos..end) else {
                return Err(LineScanError::NotObject);
            };
            let s = match core::str::from_utf8(window) {
                Ok(s) => s,
                Err(err) if err.valid_up_to() > 0 => {
                    let valid = window
                        .get(..err.valid_up_to())
                        .ok_or(LineScanError::NotObject)?;
                    core::str::from_utf8(valid).map_err(|_| LineScanError::NotObject)?
                }
                Err(_) => return Err(LineScanError::NotObject),
            };
            let Some(ch) = s.chars().next() else {
                return Err(LineScanError::NotObject);
            };
            *pos = pos.saturating_add(ch.len_utf8());
            if let Some(buf) = out.as_mut() {
                buf.push(u32::from(ch));
            }
        }
    }
}

fn scan_number(
    bytes: &[u8],
    pos: &mut usize,
    allow_unbounded_numbers: bool,
) -> Result<(), LineScanError> {
    let start = *pos;
    if bytes.get(*pos) == Some(&b'-') {
        *pos = pos.saturating_add(1);
    }
    match bytes.get(*pos) {
        Some(b'0') => {
            *pos = pos.saturating_add(1);
        }
        Some(b'1'..=b'9') => {
            *pos = pos.saturating_add(1);
            while let Some(b'0'..=b'9') = bytes.get(*pos) {
                *pos = pos.saturating_add(1);
            }
        }
        _ => return Err(LineScanError::NotObject),
    }
    if bytes.get(*pos) == Some(&b'.') {
        *pos = pos.saturating_add(1);
        if !matches!(bytes.get(*pos), Some(b'0'..=b'9')) {
            return Err(LineScanError::NotObject);
        }
        while let Some(b'0'..=b'9') = bytes.get(*pos) {
            *pos = pos.saturating_add(1);
        }
    }
    if matches!(bytes.get(*pos), Some(b'e' | b'E')) {
        *pos = pos.saturating_add(1);
        if matches!(bytes.get(*pos), Some(b'+' | b'-')) {
            *pos = pos.saturating_add(1);
        }
        if !matches!(bytes.get(*pos), Some(b'0'..=b'9')) {
            return Err(LineScanError::NotObject);
        }
        while let Some(b'0'..=b'9') = bytes.get(*pos) {
            *pos = pos.saturating_add(1);
        }
    }
    if !allow_unbounded_numbers {
        let Some(slice) = bytes.get(start..*pos) else {
            return Err(LineScanError::NotObject);
        };
        let finite = core::str::from_utf8(slice)
            .ok()
            .and_then(|s| s.parse::<f64>().ok())
            .is_some_and(f64::is_finite);
        if !finite {
            return Err(LineScanError::Undecided(UndecidedReason::NumberRange));
        }
    }
    Ok(())
}

fn scan_literal(bytes: &[u8], pos: &mut usize, lit: &[u8]) -> Result<(), LineScanError> {
    let end = pos.saturating_add(lit.len());
    if bytes.get(*pos..end) != Some(lit) {
        return Err(LineScanError::NotObject);
    }
    *pos = end;
    Ok(())
}

const SEEN_RUN: u8 = 1 << 0;
const SEEN_SCHEMA: u8 = 1 << 1;
const SEEN_SCHEMA_ID: u8 = 1 << 2;
const SEEN_SCHEMA_VERSION: u8 = 1 << 3;

struct ScanState {
    seen: u8,
    info: LineInfo,
}

impl ScanState {
    const fn new() -> Self {
        Self {
            seen: 0,
            info: LineInfo {
                run: None,
                schema_id: None,
                schema_version_is_string: false,
            },
        }
    }

    fn mark_once(&mut self, bit: u8) -> Result<(), LineScanError> {
        if self.seen & bit != 0 {
            return Err(LineScanError::NotObject);
        }
        self.seen |= bit;
        Ok(())
    }

    fn record_key(&mut self, top: &mut Frame, key: Option<&[u32]>) -> Result<(), LineScanError> {
        if top.kind == ContainerKind::RootObject {
            if key == Some(KEY_RUN) {
                self.mark_once(SEEN_RUN)?;
                top.top_field = PendingTopField::Run;
            } else if key == Some(KEY_SCHEMA) {
                self.mark_once(SEEN_SCHEMA)?;
                top.top_field = PendingTopField::Schema;
            } else {
                top.top_field = PendingTopField::None;
            }
        } else if top.kind == ContainerKind::SchemaObject {
            if key == Some(KEY_ID) {
                self.mark_once(SEEN_SCHEMA_ID)?;
                top.schema_field = PendingSchemaField::Id;
            } else if key == Some(KEY_VERSION) {
                self.mark_once(SEEN_SCHEMA_VERSION)?;
                top.schema_field = PendingSchemaField::Version;
            } else {
                top.schema_field = PendingSchemaField::None;
            }
        }
        Ok(())
    }
}

fn push_container(
    stack: &mut Vec<Frame>,
    kind: ContainerKind,
    limits: &FramingLimits,
) -> Result<(), LineScanError> {
    let next_depth = stack.len().saturating_add(1);
    if let Some(max_depth) = limits.max_depth
        && next_depth > max_depth
    {
        return Err(LineScanError::Undecided(UndecidedReason::DepthLimit));
    }
    stack.push(Frame::new(kind));
    Ok(())
}

fn pop_container(stack: &mut Vec<Frame>) {
    let _ = stack.pop();
    if let Some(parent) = stack.last_mut() {
        parent.state = FrameState::CommaOrEnd;
    }
}

fn scan_scalar_value(
    line: &[u8],
    pos: &mut usize,
    b: u8,
    want_capture: bool,
    limits: &FramingLimits,
) -> Result<Option<Vec<u32>>, LineScanError> {
    match b {
        b'"' => scan_string(line, pos, want_capture, limits.allow_lone_surrogates),
        b't' => scan_literal(line, pos, b"true").map(|()| None),
        b'f' => scan_literal(line, pos, b"false").map(|()| None),
        b'n' => scan_literal(line, pos, b"null").map(|()| None),
        b'-' | b'0'..=b'9' => scan_number(line, pos, limits.allow_unbounded_numbers).map(|()| None),
        _ => Err(LineScanError::NotObject),
    }
}

fn step_value(
    line: &[u8],
    pos: &mut usize,
    b: u8,
    stack: &mut Vec<Frame>,
    state: &mut ScanState,
    limits: &FramingLimits,
    object_context: Option<(ContainerKind, PendingTopField, PendingSchemaField)>,
) -> Result<(), LineScanError> {
    match b {
        b'{' => {
            *pos = pos.saturating_add(1);
            let child_kind = match object_context {
                Some((ContainerKind::RootObject, PendingTopField::Schema, _)) => {
                    ContainerKind::SchemaObject
                }
                _ => ContainerKind::OtherObject,
            };
            push_container(stack, child_kind, limits)
        }
        b'[' => {
            *pos = pos.saturating_add(1);
            push_container(stack, ContainerKind::Array, limits)
        }
        _ => {
            let want_capture = matches!(
                object_context,
                Some(
                    (ContainerKind::RootObject, PendingTopField::Run, _)
                        | (ContainerKind::SchemaObject, _, PendingSchemaField::Id)
                )
            );
            let val = scan_scalar_value(line, pos, b, want_capture, limits)?;
            if b == b'"' {
                match object_context {
                    Some((ContainerKind::RootObject, PendingTopField::Run, _)) => {
                        state.info.run = val;
                    }
                    Some((ContainerKind::SchemaObject, _, PendingSchemaField::Id)) => {
                        state.info.schema_id = val;
                    }
                    Some((ContainerKind::SchemaObject, _, PendingSchemaField::Version)) => {
                        state.info.schema_version_is_string = true;
                    }
                    _ => {}
                }
            }
            if let Some(top) = stack.last_mut() {
                top.state = FrameState::CommaOrEnd;
            }
            Ok(())
        }
    }
}

fn scan_line_object(line: &[u8], limits: &FramingLimits) -> Result<LineInfo, LineScanError> {
    // Reject invalid UTF-8 strictly; never substitute U+FFFD.
    if core::str::from_utf8(line).is_err() {
        return Err(LineScanError::NotObject);
    }

    let mut pos = 0usize;
    skip_ws(line, &mut pos);
    if line.get(pos) != Some(&b'{') {
        return Err(LineScanError::NotObject);
    }
    pos = pos.saturating_add(1);

    let mut stack: Vec<Frame> = Vec::new();
    push_container(&mut stack, ContainerKind::RootObject, limits)?;
    let mut state = ScanState::new();

    while let Some(top) = stack.last_mut() {
        skip_ws(line, &mut pos);
        let Some(&b) = line.get(pos) else {
            return Err(LineScanError::NotObject);
        };

        let is_array = top.kind == ContainerKind::Array;
        let close_byte = if is_array { b']' } else { b'}' };

        match top.state {
            FrameState::FirstOrEnd => {
                if b == close_byte {
                    pos = pos.saturating_add(1);
                    pop_container(&mut stack);
                } else {
                    top.state = if is_array {
                        FrameState::Value
                    } else {
                        FrameState::Key
                    };
                }
            }
            FrameState::CommaOrEnd => {
                if b == close_byte {
                    pos = pos.saturating_add(1);
                    pop_container(&mut stack);
                } else if b == b',' {
                    pos = pos.saturating_add(1);
                    top.state = if is_array {
                        FrameState::Value
                    } else {
                        FrameState::Key
                    };
                } else {
                    return Err(LineScanError::NotObject);
                }
            }
            FrameState::Key => {
                let capture = top.kind == ContainerKind::RootObject
                    || top.kind == ContainerKind::SchemaObject;
                let key = scan_string(line, &mut pos, capture, limits.allow_lone_surrogates)?;
                state.record_key(top, key.as_deref())?;
                top.state = FrameState::Colon;
            }
            FrameState::Colon => {
                if b != b':' {
                    return Err(LineScanError::NotObject);
                }
                pos = pos.saturating_add(1);
                top.state = FrameState::Value;
            }
            FrameState::Value => {
                let ctx = if is_array {
                    None
                } else {
                    let c = (top.kind, top.top_field, top.schema_field);
                    top.top_field = PendingTopField::None;
                    top.schema_field = PendingSchemaField::None;
                    Some(c)
                };
                step_value(line, &mut pos, b, &mut stack, &mut state, limits, ctx)?;
            }
        }
    }

    skip_ws(line, &mut pos);
    if pos != line.len() {
        return Err(LineScanError::NotObject);
    }

    Ok(state.info)
}

/// Logical source entry in the canonical manifest (spec §2.5, Table 2.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestSource {
    /// Logical source key matching the lens's `evidence.sources`.
    pub key: String,
    /// Source kind (for example `"receipts"` or `"history"`).
    pub kind: String,
    /// Source location label (for example `"repository"`, `"state"`, or `"configured"`).
    pub location: String,
}

/// Inventory completeness status in the canonical manifest (spec §2.5, Table 2.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManifestInventory {
    /// The source listing established the full inventory.
    Established,
    /// The inventory could not be established.
    Unknown,
}

impl ManifestInventory {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Established => "established",
            Self::Unknown => "unknown",
        }
    }
}

/// Stability status in the canonical manifest (spec §2.5, Table 2.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManifestStable {
    /// Evidence is stable.
    Stable,
    /// Evidence changed or is unstable.
    Unstable,
    /// Stability is unknown.
    Unknown,
}

impl ManifestStable {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Unstable => "unstable",
            Self::Unknown => "unknown",
        }
    }
}

/// Identity commitment object carried by `receipt` and `artifact` manifest entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestId {
    /// Identity domain (`"receipt-bytes/1"` or `"artifact-bytes/1"`).
    pub over: String,
    /// Hash algorithm (`"sha256"`).
    pub alg: String,
    /// Lowercase hexadecimal digest.
    pub hex: String,
}

/// Copy classification for `artifact` entries in the canonical manifest (Table 2.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManifestArtifactCopy {
    /// An incomplete receipt file.
    Incomplete,
    /// A history segment as acquired.
    Segment,
    /// A projected copy.
    Projected,
}

impl ManifestArtifactCopy {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Incomplete => "incomplete",
            Self::Segment => "segment",
            Self::Projected => "projected",
        }
    }
}

/// Defect code for `defect` entries in the canonical manifest (Table 2.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ManifestDefectCode {
    /// The unit or sidecar could not be read or resolved.
    Unavailable,
    /// The unit or sidecar was invalid or failed verification.
    Invalid,
}

impl ManifestDefectCode {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Unavailable => "unavailable",
            Self::Invalid => "invalid",
        }
    }
}

/// Representation of a unit coordinate prior to canonical UTF-8 validation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManifestUnit {
    /// A valid UTF-8 string.
    Utf8(String),
    /// Raw bytes that may fail UTF-8 validation.
    RawBytes(Vec<u8>),
    /// UTF-16 code units that may contain an unpaired surrogate.
    Utf16CodeUnits(Vec<u16>),
    /// A sidecar record missing its `path` member.
    Missing,
    /// A sidecar record whose `path` member is not a string.
    NotString,
}

/// A unit observed in a source's inventory listing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestInventoryUnit {
    /// Logical source key.
    pub source: String,
    /// Relative unit name.
    pub unit: ManifestUnit,
}

/// An acquisition evidence entry for the canonical manifest (Table 2.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManifestEntry {
    /// A complete, framed receipt.
    Receipt {
        /// Logical source key.
        source: String,
        /// Must be `None` for receipt entries; rejected if `Some`.
        receipt_unit: Option<ManifestUnit>,
        /// Relative unit name.
        unit: ManifestUnit,
        /// `receipt-bytes/1` commitment.
        id: ManifestId,
    },
    /// Another acquired file (incomplete, segment, or projected).
    Artifact {
        /// Logical source key.
        source: String,
        /// Must be `None` for artifact entries; rejected if `Some`.
        receipt_unit: Option<ManifestUnit>,
        /// Relative unit name.
        unit: ManifestUnit,
        /// Artifact copy kind.
        copy: ManifestArtifactCopy,
        /// `artifact-bytes/1` commitment.
        id: ManifestId,
    },
    /// An inventory defect or a failed sidecar defect.
    Defect {
        /// Logical source key.
        source: String,
        /// `true` for a failed sidecar record; `false` for an inventory unit defect.
        origin_is_sidecar: bool,
        /// Required for sidecar defects; forbidden for inventory defects.
        receipt_unit: Option<ManifestUnit>,
        /// Relative unit name (or sidecar `path`).
        unit: ManifestUnit,
        /// Defect code.
        code: ManifestDefectCode,
    },
}

/// Full input to the canonical manifest encoder (spec §2.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestInput {
    /// Authorized sources that produced the inventory.
    pub sources: Vec<ManifestSource>,
    /// Whether the inventory was established.
    pub inventory: ManifestInventory,
    /// Whether the evidence set was stable.
    pub stable: ManifestStable,
    /// Every unit listed by the authorized sources.
    pub inventory_units: Vec<ManifestInventoryUnit>,
    /// Acquisition evidence entries.
    pub entries: Vec<ManifestEntry>,
}

/// A successfully built canonical manifest and its `evidence-set/1` digest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuiltManifest {
    /// Canonical UTF-8 JSON manifest string (no BOM, no whitespace outside strings, no trailing LF).
    pub bytes: String,
    /// Lowercase hex SHA-256 commitment under `evidence-set/1`.
    pub evidence_set_1_hex: String,
}

/// Reasons the encoder refuses to build a canonical manifest (spec §2.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ManifestRefusal {
    /// A string contained an unpaired UTF-16 surrogate.
    UnpairedSurrogate,
    /// Two non-deduplicated entries encoded to identical bytes.
    DuplicateEntryBytes,
    /// A unit name was not valid UTF-8.
    UnitNotUtf8,
    /// At least one inventory unit was never covered by an inventory entry.
    InventoryUnitUnopened,
    /// A non-sidecar manifest entry named a `(source, unit)` not in `inventory_units`.
    UnlistedInventoryUnit,
    /// An inventory, receipt, or artifact entry illegally carried `receipt_unit`.
    InventoryEntryForbidsReceiptUnit,
    /// A sidecar `path` was absolute, contained a control character, had a `.`, `..`, or empty
    /// segment, or escaped the receipt directory.
    SidecarPathEscapes,
    /// A sidecar record lacked a `path` member.
    SidecarPathMissing,
    /// A sidecar record had an empty `path`.
    SidecarPathEmpty,
    /// A sidecar record had a non-string `path`.
    SidecarPathNotString,
    /// The manifest input listed no sources.
    EmptySources,
    /// A source entry had an empty `key`, `kind`, or `location`.
    InvalidSource,
    /// Two sources shared the same logical key.
    DuplicateSourceKey,
    /// An inventory unit or non-sidecar entry carried an undeclared source or non-relative path.
    InvalidInventoryUnit,
    /// A non-sidecar entry referenced an undeclared source key.
    InvalidDefect,
    /// A `receipt` entry carried a malformed `receipt-bytes/1` commitment.
    InvalidCommitment,
    /// An `artifact` entry carried a malformed `artifact-bytes/1` commitment.
    InvalidArtifact,
    /// A sidecar defect entry referenced an undeclared source or lacked a non-empty `receipt_unit`.
    InvalidSidecarDefect,
    /// A sidecar defect entry named a `(source, receipt_unit)` with no matching `receipt` entry.
    UnknownSidecarReceipt,
}

impl ManifestRefusal {
    /// Returns the canonical corpus reason string for this refusal.
    pub const fn as_reason_str(self) -> &'static str {
        match self {
            Self::UnpairedSurrogate => "unpaired_surrogate",
            Self::DuplicateEntryBytes => "duplicate_entry_bytes",
            Self::UnitNotUtf8 => "unit_not_utf8",
            Self::InventoryUnitUnopened => "inventory_unit_unopened",
            Self::UnlistedInventoryUnit => "unlisted_inventory_unit",
            Self::InventoryEntryForbidsReceiptUnit => "inventory_entry_forbids_receipt_unit",
            Self::SidecarPathEscapes => "sidecar_path_escapes",
            Self::SidecarPathMissing => "sidecar_path_missing",
            Self::SidecarPathEmpty => "sidecar_path_empty",
            Self::SidecarPathNotString => "sidecar_path_not_string",
            Self::EmptySources => "empty_sources",
            Self::InvalidSource => "invalid_source",
            Self::DuplicateSourceKey => "duplicate_source_key",
            Self::InvalidInventoryUnit => "invalid_inventory_unit",
            Self::InvalidDefect => "invalid_defect",
            Self::InvalidCommitment => "invalid_commitment",
            Self::InvalidArtifact => "invalid_artifact",
            Self::InvalidSidecarDefect => "invalid_sidecar_defect",
            Self::UnknownSidecarReceipt => "unknown_sidecar_receipt",
        }
    }
}

fn decode_unit_str(
    unit: &ManifestUnit,
    missing_err: ManifestRefusal,
    not_string_err: ManifestRefusal,
) -> Result<String, ManifestRefusal> {
    match unit {
        ManifestUnit::Utf8(s) => Ok(s.clone()),
        ManifestUnit::RawBytes(bytes) => core::str::from_utf8(bytes)
            .map(String::from)
            .map_err(|_| ManifestRefusal::UnitNotUtf8),
        ManifestUnit::Utf16CodeUnits(units) => {
            String::from_utf16(units).map_err(|_| ManifestRefusal::UnpairedSurrogate)
        }
        ManifestUnit::Missing => Err(missing_err),
        ManifestUnit::NotString => Err(not_string_err),
    }
}

/// Validates a relative logical inventory unit coordinate (spec §2.5: no absolute path,
/// Windows drive prefix, or `.`/`..`/empty segment).
fn is_valid_inventory_unit(unit: &str) -> bool {
    if unit.is_empty() || unit.starts_with('/') {
        return false;
    }
    let bytes = unit.as_bytes();
    if bytes.len() >= 3
        && bytes.first().is_some_and(u8::is_ascii_alphabetic)
        && bytes.get(1) == Some(&b':')
        && matches!(bytes.get(2), Some(b'/' | b'\\'))
    {
        return false;
    }
    unit.split('/').all(|seg| !matches!(seg, "" | "." | ".."))
}

fn sidecar_path_escapes(path: &str) -> bool {
    if !crate::format::relative_path(path) || path.starts_with('\\') {
        return true;
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 2
        && bytes.first().is_some_and(u8::is_ascii_alphabetic)
        && bytes.get(1) == Some(&b':')
    {
        return true;
    }
    path.split(['/', '\\']).any(|seg| matches!(seg, "." | ".."))
}

fn validate_manifest_id(
    id: &ManifestId,
    expected_over: &str,
    err: ManifestRefusal,
) -> Result<(), ManifestRefusal> {
    if id.over != expected_over || id.alg != "sha256" || !crate::format::sha256(&id.hex) {
        return Err(err);
    }
    Ok(())
}

/// Escapes a valid UTF-8 string according to spec §2.5 canonical encoding rule 4.
fn push_canonical_string(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{0009}' => out.push_str("\\t"),
            '\u{000a}' => out.push_str("\\n"),
            '\u{000c}' => out.push_str("\\f"),
            '\u{000d}' => out.push_str("\\r"),
            c if c < '\u{0020}' => {
                let code = u32::from(c);
                let _ = write!(out, "\\u{code:04x}");
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn encode_source(src: &ManifestSource) -> String {
    let mut out = String::new();
    out.push_str("{\"key\":");
    push_canonical_string(&mut out, &src.key);
    out.push_str(",\"kind\":");
    push_canonical_string(&mut out, &src.kind);
    out.push_str(",\"location\":");
    push_canonical_string(&mut out, &src.location);
    out.push('}');
    out
}

fn encode_id(out: &mut String, id: &ManifestId) {
    out.push_str("{\"over\":");
    push_canonical_string(out, &id.over);
    out.push_str(",\"alg\":");
    push_canonical_string(out, &id.alg);
    out.push_str(",\"hex\":");
    push_canonical_string(out, &id.hex);
    out.push('}');
}

struct ManifestBuildState<'a> {
    source_keys: &'a BTreeSet<&'a str>,
    required_inventory: &'a BTreeSet<(String, String)>,
    covered_inventory: BTreeSet<(String, String)>,
    receipt_pairs: BTreeSet<(String, String)>,
    sidecar_receipt_refs: Vec<(String, String)>,
    seen_sidecar_defects: BTreeSet<(String, String, String, ManifestDefectCode)>,
}

fn validate_inventory_entry_coord(
    source: &str,
    receipt_unit: Option<&ManifestUnit>,
    unit: &ManifestUnit,
    state: &mut ManifestBuildState<'_>,
) -> Result<String, ManifestRefusal> {
    if receipt_unit.is_some() {
        return Err(ManifestRefusal::InventoryEntryForbidsReceiptUnit);
    }
    if !state.source_keys.contains(source) {
        return Err(ManifestRefusal::InvalidDefect);
    }
    let unit_str = decode_unit_str(
        unit,
        ManifestRefusal::InvalidInventoryUnit,
        ManifestRefusal::InvalidInventoryUnit,
    )?;
    if !is_valid_inventory_unit(&unit_str) {
        return Err(ManifestRefusal::InvalidInventoryUnit);
    }
    let pair = (String::from(source), unit_str.clone());
    if !state.required_inventory.contains(&pair) {
        return Err(ManifestRefusal::UnlistedInventoryUnit);
    }
    state.covered_inventory.insert(pair);
    Ok(unit_str)
}

fn encode_sidecar_defect(
    source: &str,
    receipt_unit: Option<&ManifestUnit>,
    unit: &ManifestUnit,
    code: ManifestDefectCode,
    state: &mut ManifestBuildState<'_>,
) -> Result<Option<String>, ManifestRefusal> {
    if !state.source_keys.contains(source) {
        return Err(ManifestRefusal::InvalidSidecarDefect);
    }
    let Some(ru) = receipt_unit else {
        return Err(ManifestRefusal::InvalidSidecarDefect);
    };
    let ru_str = decode_unit_str(
        ru,
        ManifestRefusal::InvalidSidecarDefect,
        ManifestRefusal::InvalidSidecarDefect,
    )?;
    if ru_str.is_empty() {
        return Err(ManifestRefusal::InvalidSidecarDefect);
    }
    let unit_str = decode_unit_str(
        unit,
        ManifestRefusal::SidecarPathMissing,
        ManifestRefusal::SidecarPathNotString,
    )?;
    if unit_str.is_empty() {
        return Err(ManifestRefusal::SidecarPathEmpty);
    }
    if sidecar_path_escapes(&unit_str) {
        return Err(ManifestRefusal::SidecarPathEscapes);
    }
    state
        .sidecar_receipt_refs
        .push((String::from(source), ru_str.clone()));
    // Deduplicate per (source, receipt_unit, unit, code) per spec §2.5.
    if !state.seen_sidecar_defects.insert((
        String::from(source),
        ru_str.clone(),
        unit_str.clone(),
        code,
    )) {
        return Ok(None);
    }
    let mut out = String::new();
    out.push_str("{\"kind\":\"defect\",\"source\":");
    push_canonical_string(&mut out, source);
    out.push_str(",\"receipt_unit\":");
    push_canonical_string(&mut out, &ru_str);
    out.push_str(",\"unit\":");
    push_canonical_string(&mut out, &unit_str);
    out.push_str(",\"code\":");
    push_canonical_string(&mut out, code.as_str());
    out.push('}');
    Ok(Some(out))
}

fn encode_entry(
    entry: &ManifestEntry,
    state: &mut ManifestBuildState<'_>,
) -> Result<Option<String>, ManifestRefusal> {
    match entry {
        ManifestEntry::Receipt {
            source,
            receipt_unit,
            unit,
            id,
        } => {
            let unit_str =
                validate_inventory_entry_coord(source, receipt_unit.as_ref(), unit, state)?;
            validate_manifest_id(
                id,
                DOMAIN_RECEIPT_BYTES_1,
                ManifestRefusal::InvalidCommitment,
            )?;
            state
                .receipt_pairs
                .insert((source.clone(), unit_str.clone()));
            let mut out = String::new();
            out.push_str("{\"kind\":\"receipt\",\"source\":");
            push_canonical_string(&mut out, source);
            out.push_str(",\"unit\":");
            push_canonical_string(&mut out, &unit_str);
            out.push_str(",\"id\":");
            encode_id(&mut out, id);
            out.push('}');
            Ok(Some(out))
        }
        ManifestEntry::Artifact {
            source,
            receipt_unit,
            unit,
            copy,
            id,
        } => {
            let unit_str =
                validate_inventory_entry_coord(source, receipt_unit.as_ref(), unit, state)?;
            validate_manifest_id(
                id,
                DOMAIN_ARTIFACT_BYTES_1,
                ManifestRefusal::InvalidArtifact,
            )?;
            let mut out = String::new();
            out.push_str("{\"kind\":\"artifact\",\"source\":");
            push_canonical_string(&mut out, source);
            out.push_str(",\"unit\":");
            push_canonical_string(&mut out, &unit_str);
            out.push_str(",\"copy\":");
            push_canonical_string(&mut out, copy.as_str());
            out.push_str(",\"id\":");
            encode_id(&mut out, id);
            out.push('}');
            Ok(Some(out))
        }
        ManifestEntry::Defect {
            source,
            origin_is_sidecar,
            receipt_unit,
            unit,
            code,
        } => {
            if *origin_is_sidecar {
                encode_sidecar_defect(source, receipt_unit.as_ref(), unit, *code, state)
            } else {
                let unit_str =
                    validate_inventory_entry_coord(source, receipt_unit.as_ref(), unit, state)?;
                let mut out = String::new();
                out.push_str("{\"kind\":\"defect\",\"source\":");
                push_canonical_string(&mut out, source);
                out.push_str(",\"unit\":");
                push_canonical_string(&mut out, &unit_str);
                out.push_str(",\"code\":");
                push_canonical_string(&mut out, code.as_str());
                out.push('}');
                Ok(Some(out))
            }
        }
    }
}

/// Builds the canonical `evidence-set/1` manifest and computes its commitment digest (spec §2.5).
///
/// # Errors
///
/// Returns a [`ManifestRefusal`] when sources are empty, malformed, or duplicated, any source key
/// on an inventory unit or entry is undeclared, any unit name is invalid UTF-8, holds an unpaired
/// surrogate, or is not a valid relative coordinate, any commitment fails domain/digest checks, an
/// inventory unit is unopened or unlisted, a sidecar defect violates path or `receipt_unit` rules
/// or references no receipt entry, or two non-deduplicated entries encode to identical bytes.
pub fn build_manifest(input: &ManifestInput) -> Result<BuiltManifest, ManifestRefusal> {
    if input.sources.is_empty() {
        return Err(ManifestRefusal::EmptySources);
    }

    let mut source_keys = BTreeSet::new();
    let mut encoded_sources = Vec::with_capacity(input.sources.len());
    for src in &input.sources {
        if src.key.is_empty() || src.kind.is_empty() || src.location.is_empty() {
            return Err(ManifestRefusal::InvalidSource);
        }
        if !source_keys.insert(src.key.as_str()) {
            return Err(ManifestRefusal::DuplicateSourceKey);
        }
        encoded_sources.push(encode_source(src));
    }
    encoded_sources.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));

    let mut required_inventory = BTreeSet::new();
    for inv in &input.inventory_units {
        if !source_keys.contains(inv.source.as_str()) {
            return Err(ManifestRefusal::InvalidInventoryUnit);
        }
        let unit_str = decode_unit_str(
            &inv.unit,
            ManifestRefusal::InvalidInventoryUnit,
            ManifestRefusal::InvalidInventoryUnit,
        )?;
        if !is_valid_inventory_unit(&unit_str) {
            return Err(ManifestRefusal::InvalidInventoryUnit);
        }
        required_inventory.insert((inv.source.clone(), unit_str));
    }

    let mut state = ManifestBuildState {
        source_keys: &source_keys,
        required_inventory: &required_inventory,
        covered_inventory: BTreeSet::new(),
        receipt_pairs: BTreeSet::new(),
        sidecar_receipt_refs: Vec::new(),
        seen_sidecar_defects: BTreeSet::new(),
    };
    let mut encoded_entries: Vec<String> = Vec::with_capacity(input.entries.len());

    for entry in &input.entries {
        if let Some(encoded) = encode_entry(entry, &mut state)? {
            encoded_entries.push(encoded);
        }
    }

    for key in &required_inventory {
        if !state.covered_inventory.contains(key) {
            return Err(ManifestRefusal::InventoryUnitUnopened);
        }
    }
    for ref_pair in &state.sidecar_receipt_refs {
        if !state.receipt_pairs.contains(ref_pair) {
            return Err(ManifestRefusal::UnknownSidecarReceipt);
        }
    }

    encoded_entries.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    for pair in encoded_entries.windows(2) {
        if let (Some(a), Some(b)) = (pair.first(), pair.get(1))
            && a == b
        {
            return Err(ManifestRefusal::DuplicateEntryBytes);
        }
    }

    let mut bytes = String::new();
    bytes.push_str("{\"manifest\":\"evidence-set/1\",\"sources\":[");
    for (i, src) in encoded_sources.iter().enumerate() {
        if i > 0 {
            bytes.push(',');
        }
        bytes.push_str(src);
    }
    bytes.push_str("],\"inventory\":");
    push_canonical_string(&mut bytes, input.inventory.as_str());
    bytes.push_str(",\"stable\":");
    push_canonical_string(&mut bytes, input.stable.as_str());
    bytes.push_str(",\"entries\":[");
    for (i, entry) in encoded_entries.iter().enumerate() {
        if i > 0 {
            bytes.push(',');
        }
        bytes.push_str(entry);
    }
    bytes.push_str("]}");

    let evidence_set_1_hex = evidence_set_identity_hex(bytes.as_bytes());
    Ok(BuiltManifest {
        bytes,
        evidence_set_1_hex,
    })
}
