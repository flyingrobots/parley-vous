//! This module owns a streaming check of a receipt head's line by the reader's line rules and
//! integer rules, in bounded memory whatever its length: retention validates
//! a long head whole without holding it (the `head` module).
//!
//! It holds no value, only the containers open, capped at [`MAX_DEPTH`] (the reader's nesting
//! limit, spec §1.5), and the state of the token it is in. It checks every string (its escapes,
//! its UTF-8, no control character), every number and literal, the commas and colons, that the
//! line is one object, and that nothing but whitespace follows it. And it applies the reader's
//! rules (spec §1.5, `read::scan_line`), so retention never takes as evidence of ownership a line
//! the reader would quarantine or hold back for these:
//!
//! - **Repeated names** (rule 2): no object repeats a member name, at any depth, compared once
//!   its escapes are read, so `"a"` and `"\u0061"` are one name.
//! - **Integers** (rule 1, rule 3 and the schema's bounds, by the reader's table through
//!   `read::keeps_integer_rules`): `t` and `seq` written as plain integers in the range that
//!   binds them whatever the pair; a break of these fails the line. The shipped `receipt.head`
//!   schema's own integer fields (`redacted.argv` and `redacted.inputs` items, and `seq` from 1)
//!   bind only a line whose `_schema` is exactly that pair, which a line names only at its end,
//!   so a break of them is only noted ([`JsonCheck::breaks_shipped_head`]) and the `head` module
//!   applies it once it knows the pair; for any other pair only the envelope's rules count, as
//!   in the reader.
//!
//! It is not schema validation: a member of the wrong type (`"t":"yesterday"`) or one a schema
//! requires and the line lacks is not caught, as the reader's line rules do not catch it.
//! - **Beyond the reader's limits**: nesting deeper than [`MAX_DEPTH`]; a lone surrogate escape
//!   in any string (a high one, `\uD800` to `\uDBFF`, not immediately followed by a low one's
//!   escape, `\uDC00` to `\uDFFF`, or a low one on its own); and an object with the key
//!   `serde_json` reserves for a number it holds as text or for raw JSON (`read::RESERVED_KEYS`).
//!
//! **Memory.** A name is never held: it is hashed as it is decoded, and each open object keeps
//! the 128-bit hashes of its names (the first 128 bits of their SHA-256). Two different names
//! with one hash would read as a repeat, and the line as no head: a collision can only spare a
//! receipt, never delete one. Of the name being read only its first [`NAME_KEPT`] bytes are kept,
//! to know the path and the reserved key; of a number only its first [`NUMBER_KEPT`] bytes, and
//! only at an integer field. A pending high surrogate is one integer. So the check holds a few
//! kilobytes and 16 bytes for each name of the objects open, and it tracks at most
//! [`MAX_MEMBERS`] names at once: a line that needs more is not judged ([`JsonCheck::over_budget`])
//! and its receipt is spared and reported.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use sha2::{Digest, Sha256};

use crate::messages::ReceiptHead;
use crate::read::{RESERVED_KEYS, Seg, binds, keeps_integer_rules};

/// The most member names tracked at once across the open objects (a few megabytes).
pub(super) const MAX_MEMBERS: usize = 1 << 18;

/// The deepest nesting accepted, as the reader accepts it (spec §1.5).
const MAX_DEPTH: usize = 127;

/// How many bytes of a member name are kept: more than any name of a path the rules look at.
const NAME_KEPT: usize = 64;

/// How many bytes of a number at an integer field are kept: a plain integer in range has at most
/// 16 digits and a sign, so a longer one breaks the rules whatever follows.
const NUMBER_KEPT: usize = 24;

/// How deep a path is followed: deeper than any integer field of a shipped schema.
const PATH_KEPT: usize = 6;

/// Where a number is in its grammar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Num {
    Minus,
    Zero,
    Int,
    Dot,
    Frac,
    Exp,
    ExpSign,
    ExpDigit,
}

/// Where the check is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    /// Before the object opens.
    Start,
    /// Just after `{`: a key or `}`.
    ObjectStart,
    /// Just after `,` in an object: a key.
    Key,
    /// After a key: `:`.
    Colon,
    /// After `:` or `,` in an array: a value.
    Value,
    /// Just after `[`: a value or `]`.
    ArrayStart,
    /// After a value: `,` or the close of the innermost container.
    AfterValue,
    /// In a string (a key's when `key`).
    Str { key: bool },
    /// After a backslash in a string.
    Escape { key: bool },
    /// In a `\u` escape, with `left` hexadecimal digits to come.
    Unicode { key: bool, left: u8 },
    /// In a UTF-8 sequence, with `left` continuation bytes to come, the next in `lo..=hi`.
    Utf8 { key: bool, left: u8, lo: u8, hi: u8 },
    /// In a number.
    Number(Num),
    /// In a literal, with `rest` still to come.
    Literal { rest: &'static [u8] },
    /// The object has closed: only whitespace may follow.
    Done,
}

/// A container open.
#[derive(Debug, Clone)]
enum Frame {
    /// An object: the hashes of its names so far, and the step to its current member's value.
    Object { names: BTreeSet<u128>, key: Seg },
    /// An array: the index of its current item.
    Array { index: usize },
}

/// The member name being read, decoded as it comes.
#[derive(Debug, Clone)]
struct Name {
    hash: Sha256,
    kept: Vec<u8>,
    long: bool,
}

impl Name {
    fn new() -> Self {
        Self {
            hash: Sha256::new(),
            kept: Vec::new(),
            long: false,
        }
    }

    fn push(&mut self, bytes: &[u8]) {
        self.hash.update(bytes);
        let room = NAME_KEPT.saturating_sub(self.kept.len());
        if bytes.len() > room {
            self.long = true;
        }
        self.kept
            .extend_from_slice(bytes.get(..room.min(bytes.len())).unwrap_or_default());
    }
}

/// A streaming check of one receipt head's line.
#[derive(Debug, Clone)]
pub(super) struct JsonCheck {
    state: State,
    frames: Vec<Frame>,
    /// How many names the open objects hold.
    members: usize,
    name: Name,
    /// The value of the `\u` escape being read.
    unit: u32,
    /// The high surrogate escape just read, which only a low one's escape may follow.
    high: Option<u32>,
    /// The number being read at an integer field, as written so far, and where it is.
    number: Option<(Vec<u8>, Vec<Seg>)>,
    valid: bool,
    over_budget: bool,
    /// A value breaks an integer field rule of the shipped `receipt.head` schema, which binds
    /// only if the line's `_schema` names that pair.
    breaks_shipped_head: bool,
}

impl JsonCheck {
    pub(super) fn new() -> Self {
        Self {
            state: State::Start,
            frames: Vec::new(),
            members: 0,
            name: Name::new(),
            unit: 0,
            high: None,
            number: None,
            valid: true,
            over_budget: false,
            breaks_shipped_head: false,
        }
    }

    /// Takes the next bytes of the line.
    pub(super) fn feed(&mut self, bytes: &[u8]) {
        for byte in bytes {
            if !self.valid {
                return;
            }
            self.valid = self.step(*byte);
        }
    }

    /// Whether the line so far could still be a head.
    pub(super) fn holds(&self) -> bool {
        self.valid
    }

    /// Whether a value breaks a rule of the shipped `receipt.head` schema's integer fields
    /// beyond the envelope's: it decides only for a line whose `_schema` is that pair.
    pub(super) fn breaks_shipped_head(&self) -> bool {
        self.breaks_shipped_head
    }

    /// Whether the line needed more than [`MAX_MEMBERS`] names tracked at once, so it was not
    /// judged.
    pub(super) fn over_budget(&self) -> bool {
        self.over_budget
    }

    /// Roughly how many bytes the check holds now, for its memory bound.
    #[cfg(test)]
    fn held_bytes(&self) -> usize {
        let frames: usize = self
            .frames
            .iter()
            .map(|frame| match frame {
                Frame::Object { names, key } => {
                    names.len() * 16
                        + match key {
                            Seg::Key(k) => k.capacity(),
                            _ => 0,
                        }
                }
                Frame::Array { .. } => 0,
            })
            .sum();
        frames
            + self.frames.capacity() * core::mem::size_of::<Frame>()
            + self.name.kept.capacity()
            + self
                .number
                .as_ref()
                .map_or(0, |(n, p)| n.capacity() + p.len() * 32)
    }

    /// Whether the whole line, ended here, is one well-formed JSON object that keeps the rules.
    pub(super) fn finish(&self) -> bool {
        self.valid && self.state == State::Done
    }

    fn step(&mut self, byte: u8) -> bool {
        match self.state {
            State::Str { key } => self.in_string(byte, key),
            State::Escape { key } => self.escape(byte, key),
            State::Unicode { key, left } => {
                let Some(digit) = char::from(byte).to_digit(16) else {
                    return false;
                };
                self.unit = self.unit * 16 + digit;
                if left <= 1 {
                    return self.unit_ends(key);
                }
                self.enter(State::Unicode {
                    key,
                    left: left.saturating_sub(1),
                })
            }
            State::Utf8 { key, left, lo, hi } => {
                if !(lo..=hi).contains(&byte) {
                    return false;
                }
                if key {
                    self.name.push(&[byte]);
                }
                self.state = if left <= 1 {
                    State::Str { key }
                } else {
                    State::Utf8 {
                        key,
                        left: left.saturating_sub(1),
                        lo: 0x80,
                        hi: 0xBF,
                    }
                };
                true
            }
            State::Number(num) => self.number(byte, num),
            State::Literal { rest } => match rest.split_first() {
                Some((first, more)) if *first == byte => {
                    self.state = if more.is_empty() {
                        State::AfterValue
                    } else {
                        State::Literal { rest: more }
                    };
                    true
                }
                _ => false,
            },
            _ if is_space(byte) => true,
            State::Start => byte == b'{' && self.open(byte),
            State::ObjectStart => match byte {
                b'"' => self.name_starts(),
                b'}' => self.close(byte),
                _ => false,
            },
            State::Key => byte == b'"' && self.name_starts(),
            State::Colon => byte == b':' && self.enter(State::Value),
            State::Value => self.value(byte),
            State::ArrayStart => {
                if byte == b']' {
                    self.close(byte)
                } else {
                    self.value(byte)
                }
            }
            State::AfterValue => match byte {
                b',' => match self.frames.last_mut() {
                    Some(Frame::Object { .. }) => self.enter(State::Key),
                    Some(Frame::Array { index }) => {
                        *index = index.saturating_add(1);
                        self.enter(State::Value)
                    }
                    None => false,
                },
                b'}' | b']' => self.close(byte),
                _ => false,
            },
            State::Done => false,
        }
    }

    fn enter(&mut self, state: State) -> bool {
        self.state = state;
        true
    }

    /// Opens a container.
    fn open(&mut self, byte: u8) -> bool {
        if self.frames.len() >= MAX_DEPTH {
            return false;
        }
        if byte == b'{' {
            self.frames.push(Frame::Object {
                names: BTreeSet::new(),
                key: Seg::Deep,
            });
            self.state = State::ObjectStart;
        } else {
            self.frames.push(Frame::Array { index: 0 });
            self.state = State::ArrayStart;
        }
        true
    }

    /// Closes the innermost container with `byte`, which must match it.
    fn close(&mut self, byte: u8) -> bool {
        match (self.frames.pop(), byte) {
            (Some(Frame::Object { names, .. }), b'}') => {
                self.members = self.members.saturating_sub(names.len());
            }
            (Some(Frame::Array { .. }), b']') => {}
            _ => return false,
        }
        self.state = if self.frames.is_empty() {
            State::Done
        } else {
            State::AfterValue
        };
        true
    }

    /// The path from the line's object to the value about to be read, when it is short enough to
    /// be an integer field.
    fn path(&self) -> Option<Vec<Seg>> {
        if self.frames.len() > PATH_KEPT {
            return None;
        }
        Some(
            self.frames
                .iter()
                .map(|frame| match frame {
                    Frame::Object { key, .. } => key.clone(),
                    Frame::Array { index } => Seg::Item(*index),
                })
                .collect(),
        )
    }

    /// The pair whose integer fields are checked beside the envelope's.
    const HEAD: Option<(&'static str, &'static str)> =
        Some((ReceiptHead::SCHEMA_ID, ReceiptHead::SCHEMA_VERSION));

    /// Whether an integer rule may bind the value at `path`: the envelope's, or the shipped
    /// head's.
    fn binds(path: &[Seg]) -> bool {
        binds(Self::HEAD, path)
    }

    /// Judges `token` at `path`: a break of the envelope's rules, which bind whatever the pair,
    /// fails the line; a break of the shipped head's alone is noted, for the `head` module to
    /// apply once the line's `_schema` is known.
    fn keeps(&mut self, path: &[Seg], token: &str) -> bool {
        if !keeps_integer_rules(None, path, token) {
            return false;
        }
        if !keeps_integer_rules(Self::HEAD, path, token) {
            self.breaks_shipped_head = true;
        }
        true
    }

    /// The first byte of a value.
    fn value(&mut self, byte: u8) -> bool {
        match byte {
            b'{' | b'[' => self.open(byte),
            b'"' => self.enter(State::Str { key: false }),
            b'-' | b'0'..=b'9' => {
                // A number is kept only where a rule may bind it.
                self.number = self
                    .path()
                    .filter(|path| Self::binds(path))
                    .map(|path| (alloc::vec![byte], path));
                self.enter(State::Number(match byte {
                    b'-' => Num::Minus,
                    b'0' => Num::Zero,
                    _ => Num::Int,
                }))
            }
            b't' => self.enter(State::Literal { rest: b"rue" }),
            b'f' => self.enter(State::Literal { rest: b"alse" }),
            b'n' => {
                let kept = match self.path() {
                    Some(path) => self.keeps(&path, "null"),
                    None => true,
                };
                kept && self.enter(State::Literal { rest: b"ull" })
            }
            _ => false,
        }
    }

    /// A member name begins: it is decoded and hashed as it comes.
    fn name_starts(&mut self) -> bool {
        self.name = Name::new();
        self.enter(State::Str { key: true })
    }

    /// A member name has been read whole: it is recorded in its object, and fails when the
    /// object already has it, when it is the reserved key, or when the names open exceed the
    /// budget.
    fn name_ends(&mut self) -> bool {
        let name = core::mem::replace(&mut self.name, Name::new());
        if !name.long && RESERVED_KEYS.iter().any(|key| name.kept == key.as_bytes()) {
            return false;
        }
        let digest = name.hash.finalize();
        let mut first = [0_u8; 16];
        first.copy_from_slice(digest.get(..16).unwrap_or(&[0; 16]));
        let hash = u128::from_be_bytes(first);
        let depth = self.frames.len();
        let Some(Frame::Object { names, key }) = self.frames.last_mut() else {
            return false;
        };
        if !names.insert(hash) {
            return false;
        }
        self.members = self.members.saturating_add(1);
        if self.members > MAX_MEMBERS {
            self.over_budget = true;
            return false;
        }
        *key = if name.long || depth > PATH_KEPT {
            Seg::Deep
        } else {
            String::from_utf8(name.kept).map_or(Seg::Deep, Seg::Key)
        };
        true
    }

    /// A `\u` escape has been read whole: a surrogate must pair, high then low at once, as the
    /// reader joins them; a lone one is beyond the reader's limits.
    fn unit_ends(&mut self, key: bool) -> bool {
        let unit = core::mem::take(&mut self.unit);
        let low = (0xDC00..0xE000).contains(&unit);
        let point = match self.high.take() {
            Some(high) if low => 0x10000 + ((high - 0xD800) << 10) + (unit - 0xDC00),
            Some(_) => return false,
            None if low => return false,
            None if (0xD800..0xDC00).contains(&unit) => {
                self.high = Some(unit);
                return self.enter(State::Str { key });
            }
            None => unit,
        };
        if key {
            let Some(c) = char::from_u32(point) else {
                return false;
            };
            self.name.push(c.encode_utf8(&mut [0; 4]).as_bytes());
        }
        self.enter(State::Str { key })
    }

    fn in_string(&mut self, byte: u8, key: bool) -> bool {
        // After a high surrogate's escape only a low one's may come.
        if self.high.is_some() && byte != b'\\' {
            return false;
        }
        // The second byte's range rules out overlong forms, surrogates and code points past
        // U+10FFFF (RFC 3629).
        let (left, lo, hi) = match byte {
            b'"' => {
                if key {
                    self.state = State::Colon;
                    return self.name_ends();
                }
                return self.enter(State::AfterValue);
            }
            b'\\' => return self.enter(State::Escape { key }),
            0x00..=0x1F | 0x80..=0xC1 | 0xF5..=0xFF => return false,
            0x20..=0x7F => {
                if key {
                    self.name.push(&[byte]);
                }
                return true;
            }
            0xC2..=0xDF => (1, 0x80, 0xBF),
            0xE0 => (2, 0xA0, 0xBF),
            0xED => (2, 0x80, 0x9F),
            0xE1..=0xEF => (2, 0x80, 0xBF),
            0xF0 => (3, 0x90, 0xBF),
            0xF4 => (3, 0x80, 0x8F),
            0xF1..=0xF3 => (3, 0x80, 0xBF),
        };
        if key {
            self.name.push(&[byte]);
        }
        self.enter(State::Utf8 { key, left, lo, hi })
    }

    fn escape(&mut self, byte: u8, key: bool) -> bool {
        if self.high.is_some() && byte != b'u' {
            return false;
        }
        let plain = match byte {
            b'"' | b'\\' | b'/' => byte,
            b'b' => 0x08,
            b'f' => 0x0C,
            b'n' => b'\n',
            b'r' => b'\r',
            b't' => b'\t',
            b'u' => return self.enter(State::Unicode { key, left: 4 }),
            _ => return false,
        };
        if key {
            self.name.push(&[plain]);
        }
        self.enter(State::Str { key })
    }

    fn number(&mut self, byte: u8, num: Num) -> bool {
        let next = match (num, byte) {
            (Num::Minus, b'0') => Some(Num::Zero),
            (Num::Minus, b'1'..=b'9') | (Num::Int, b'0'..=b'9') => Some(Num::Int),
            (Num::Zero | Num::Int, b'.') => Some(Num::Dot),
            (Num::Dot | Num::Frac, b'0'..=b'9') => Some(Num::Frac),
            (Num::Zero | Num::Int | Num::Frac, b'e' | b'E') => Some(Num::Exp),
            (Num::Exp, b'+' | b'-') => Some(Num::ExpSign),
            (Num::Exp | Num::ExpSign | Num::ExpDigit, b'0'..=b'9') => Some(Num::ExpDigit),
            _ => None,
        };
        if let Some(next) = next {
            if let Some((token, path)) = self.number.as_mut() {
                if token.len() < NUMBER_KEPT {
                    token.push(byte);
                } else {
                    // Longer than any plain integer in range, it breaks the rule that binds it:
                    // the envelope's, which fails the line, or the shipped head's alone.
                    if !binds(None, path) {
                        self.breaks_shipped_head = true;
                        self.number = None;
                        return self.enter(State::Number(next));
                    }
                    return false;
                }
            }
            return self.enter(State::Number(next));
        }
        // The number ends here, if it may: the byte is then the next token's.
        if !matches!(num, Num::Zero | Num::Int | Num::Frac | Num::ExpDigit) {
            return false;
        }
        if let Some((token, path)) = self.number.take() {
            let Ok(token) = core::str::from_utf8(&token) else {
                return false;
            };
            if !self.keeps(&path, token) {
                return false;
            }
        }
        self.state = State::AfterValue;
        self.step(byte)
    }
}

fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r')
}

#[cfg(test)]
mod tests {
    use super::JsonCheck;

    fn valid(text: &[u8]) -> bool {
        let mut check = JsonCheck::new();
        // In pieces, as a long line is read.
        for piece in text.chunks(3) {
            check.feed(piece);
        }
        check.finish()
    }

    #[test]
    fn well_formed_objects_pass() {
        for text in [
            &b"{}"[..],
            br#"{"a":1,"b":[true,false,null,-0.5e+3,"x\u00e9\n"],"c":{"d":[]}} "#,
            "{\"k\":\"caf\u{e9} \u{1F600}\"}".as_bytes(),
        ] {
            assert!(
                valid(text),
                "{}",
                alloc::string::String::from_utf8_lossy(text)
            );
        }
    }

    #[test]
    fn malformed_lines_fail() {
        for text in [
            &b"[]"[..],
            br#"{"a":1,}"#,
            br#"{"a" 1}"#,
            br#"{"a":01}"#,
            br#"{"a":1.}"#,
            br#"{"a":"\q"}"#,
            br#"{"a":tru}"#,
            br#"{"a":1} x"#,
            br#"{"a":[1}"#,
            b"{\"a\":\"\x01\"}",
            b"{\"a\":\"\xC0\x80\"}",
            b"{\"a\":\"\xED\xA0\x80\"}",
            br#"{"a":1"#,
        ] {
            assert!(
                !valid(text),
                "{}",
                alloc::string::String::from_utf8_lossy(text)
            );
        }
    }

    #[test]
    fn nesting_past_the_limit_fails() {
        let deep = |n: usize| {
            let mut text = alloc::vec::Vec::new();
            text.extend_from_slice(b"{\"a\":");
            text.extend(core::iter::repeat_n(b'[', n.saturating_sub(1)));
            text.extend(core::iter::repeat_n(b']', n.saturating_sub(1)));
            text.push(b'}');
            text
        };
        assert!(valid(&deep(127)));
        assert!(!valid(&deep(128)));
    }

    /// Spec §1.5 rule 2: a member name repeated in one object, once its escapes are read and at
    /// any depth, makes the line state no single value. Names in different objects may match. (A
    /// name with a lone surrogate escape is beyond the reader's limits whatever it repeats:
    /// `surrogate_escapes_pair_or_fail`.)
    #[test]
    fn repeated_member_names_fail() {
        for text in [
            &br#"{"a":1,"a":1}"#[..],
            br#"{"a":1,"\u0061":2}"#,
            br#"{"\ud83d\ude00":1,"\ud83d\ude00":2}"#,
            "{\"\u{1F600}\":1,\"\\ud83d\\ude00\":2}".as_bytes(),
            br#"{"x":[{"b":1},{"c":{"d":1,"d":2}}]}"#,
            br#"{"a\nb":1,"a\u000ab":2}"#,
        ] {
            assert!(
                !valid(text),
                "{}",
                alloc::string::String::from_utf8_lossy(text)
            );
        }
        for text in [
            &br#"{"a":{"a":1},"b":[{"a":1},{"a":2}]}"#[..],
            br#"{"ab":1,"a":2,"b":3}"#,
        ] {
            assert!(
                valid(text),
                "{}",
                alloc::string::String::from_utf8_lossy(text)
            );
        }
    }

    /// A surrogate escape is read as the reader reads it: a high one immediately followed by a
    /// low one is one code point; any other is a lone surrogate, beyond the reader's limits
    /// (spec §1.5), in a name or a value alike.
    #[test]
    fn surrogate_escapes_pair_or_fail() {
        for text in [
            &br#"{"a":"BSud83dBSude00"}"#[..],
            br#"{"BSud83dBSude00":1}"#,
            br#"{"a":"xBSuDBFFBSuDFFFy","b":"BSuD7FFBSuE000"}"#,
        ] {
            let text = text_of(text);
            assert!(
                valid(&text),
                "{}",
                alloc::string::String::from_utf8_lossy(&text)
            );
        }
        for text in [
            &br#"{"a":"BSud800"}"#[..],
            br#"{"a":"BSud800x"}"#,
            br#"{"a":"BSud800BSn"}"#,
            br#"{"a":"BSud800BSud800"}"#,
            br#"{"a":"BSud800BSu0041"}"#,
            br#"{"a":"BSudc00"}"#,
            br#"{"a":"BSudfffBSud800"}"#,
            br#"{"BSud800":1}"#,
            br#"{"a":[{"b":"xBSudbffy"}]}"#,
        ] {
            let text = text_of(text);
            assert!(
                !valid(&text),
                "{}",
                alloc::string::String::from_utf8_lossy(&text)
            );
        }
    }

    /// The keys `serde_json` reserves (for a number it holds as text, and for raw JSON) are beyond
    /// the reader's limits at any depth, spelt plainly or with escapes; as a value each is an
    /// ordinary string.
    #[test]
    fn the_reserved_number_key_fails() {
        for text in [
            &br#"{"$serde_json::private::Number":"1"}"#[..],
            br#"{"a":[{"b":{"$serde_json::private::Number":"1"}}]}"#,
            br#"{"BSu0024serde_json::private::Number":"1"}"#,
            br#"{"$serde_json::private::RawValue":"[1]"}"#,
            br#"{"a":[{"b":{"BSu0024serde_json::private::RawValue":"1"}}]}"#,
        ] {
            let text = text_of(text);
            assert!(
                !valid(&text),
                "{}",
                alloc::string::String::from_utf8_lossy(&text)
            );
        }
        assert!(valid(br#"{"a":"$serde_json::private::Number"}"#));
        assert!(valid(br#"{"$serde_json::private::Numbers":"1"}"#));
        assert!(valid(br#"{"a":"$serde_json::private::RawValue"}"#));
    }

    /// `BS` stands for a backslash, so the cases read without doubled escapes.
    fn text_of(text: &[u8]) -> alloc::vec::Vec<u8> {
        alloc::string::String::from_utf8_lossy(text)
            .replace("BS", "\\")
            .into_bytes()
    }

    /// Spec §1.5 rule 1, as the reader applies it: `t` and `seq` written as plain integers in
    /// range fail the line whatever its pair. The shipped `receipt.head` schema's own bounds
    /// (`seq` from 1, `redacted.argv` and `redacted.inputs` items) are only noted, since they
    /// bind only a line whose `_schema` is that pair. A number elsewhere is not judged.
    #[test]
    fn the_integer_rules_of_a_head_hold() {
        for text in [
            &br#"{"seq":1.0}"#[..],
            br#"{"t":1e3}"#,
            br#"{"t":-0}"#,
            br#"{"t":-1}"#,
            br#"{"seq":9007199254740992}"#,
            br#"{"seq":123456789012345678901234567890}"#,
        ] {
            assert!(
                !valid(text),
                "{}",
                alloc::string::String::from_utf8_lossy(text)
            );
        }
        for text in [
            &br#"{"seq":0}"#[..],
            br#"{"redacted":{"argv":[0,-1]}}"#,
            br#"{"redacted":{"inputs":[1.5]}}"#,
            br#"{"redacted":{"argv":[null]}}"#,
            br#"{"redacted":{"argv":[1.00000000000000000000000000001]}}"#,
        ] {
            let mut check = JsonCheck::new();
            check.feed(text);
            assert!(
                check.finish() && check.breaks_shipped_head(),
                "{}",
                alloc::string::String::from_utf8_lossy(text)
            );
        }
        for text in [
            &br#"{"t":0,"seq":9007199254740991}"#[..],
            br#"{"x":1.5,"a":{"seq":1.0,"t":-1},"redacted":{"argv":[0,7],"other":[-1]}}"#,
            br#"{"redacted":{"argv":[]},"argv":[-1.5]}"#,
        ] {
            let mut check = JsonCheck::new();
            check.feed(text);
            assert!(
                check.finish() && !check.breaks_shipped_head(),
                "{}",
                alloc::string::String::from_utf8_lossy(text)
            );
        }
    }

    /// The check's memory does not grow with a long name or a long value: a 32 MiB member name
    /// and a 32 MiB string value are read in a few kilobytes.
    #[test]
    fn a_long_name_and_a_long_value_hold_little_memory() {
        let mut check = JsonCheck::new();
        let big = alloc::vec![b'a'; 32 * 1024 * 1024];
        let mut peak = 0;
        let mut feed = |check: &mut JsonCheck, bytes: &[u8]| {
            for piece in bytes.chunks(8192) {
                check.feed(piece);
                peak = peak.max(check.held_bytes());
            }
        };
        feed(&mut check, b"{\"");
        feed(&mut check, &big);
        feed(&mut check, b"\":\"");
        feed(&mut check, &big);
        feed(&mut check, b"\"}");
        assert!(check.finish());
        assert!(peak < 64 * 1024, "{peak}");
    }

    /// More member names than the budget, open at once, are not judged.
    #[test]
    fn more_members_than_the_budget_fail() {
        use alloc::string::ToString;
        let members = |n: usize| {
            let mut text = alloc::string::String::from("{");
            for i in 0..n {
                if i > 0 {
                    text.push(',');
                }
                text.push_str("\"k");
                text.push_str(&i.to_string());
                text.push_str("\":0");
            }
            text.push('}');
            text
        };
        assert!(valid(members(super::MAX_MEMBERS).as_bytes()));
        assert!(!valid(members(super::MAX_MEMBERS + 1).as_bytes()));
    }
}
