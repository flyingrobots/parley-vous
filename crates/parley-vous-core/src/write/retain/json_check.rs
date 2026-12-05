//! This module owns a streaming check that a line is one well-formed JSON object, in bounded
//! memory whatever its length: retention validates a long receipt head whole without holding it
//! (the `head` module).
//!
//! It holds no value, only a stack of the containers open, capped at [`MAX_DEPTH`] (the reader's
//! nesting limit, spec §1.5), and the state of the token it is in. It checks every string (its
//! escapes, its UTF-8, no control character), every number and literal, the commas and colons,
//! that the line is one object, and that nothing but whitespace follows it.
//!
//! It also refuses a line in which an object repeats a member name, at any depth (spec §1.5
//! rule 2): such a line states no single value, so it is no head. And it refuses a line the
//! reader holds back as beyond its limits (spec §1.5, `read::scan_line`), so retention never
//! takes for this tool's a line the reader would not read: nesting deeper than [`MAX_DEPTH`], a
//! lone surrogate escape in any string (a high one, `\uD800` to `\uDBFF`, not immediately
//! followed by a low one's escape, `\uDC00` to `\uDFFF`, or a low one on its own), and an
//! object with the key `serde_json` reserves for a number it holds as text
//! (`read::RESERVED_KEY`), compared after its escapes are read. A pending high surrogate is one
//! flag and the escape's value one integer, so that costs constant memory. Names are compared as the
//! reader compares them, by their code points once their escapes are read
//! (`read::name_units`), so `"a"` and `"\u0061"` are one name. For that it keeps, for each
//! object open, the set of names it has seen, and the bytes of the name being read: its memory
//! is proportional to the member names of the open objects, which the line holds, so it is
//! bounded by the line's own length, and retention reads no line longer than 64 MiB (the `head`
//! module). A line of ordinary members holds a few names; it is a line made of names that costs
//! memory, and then no more than its length.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use crate::read::{RESERVED_KEY, name_units};

/// The most member names tracked at once across the open objects.
pub(super) const MAX_MEMBERS: usize = 1 << 18;

/// The deepest nesting accepted, as the reader accepts it (spec §1.5).
const MAX_DEPTH: usize = 127;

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

/// A streaming check of one JSON object.
#[derive(Debug, Clone)]
pub(super) struct JsonCheck {
    state: State,
    stack: Vec<u8>,
    /// For each object open, innermost last, the names of its members so far.
    names: Vec<BTreeSet<Vec<u32>>>,
    /// The bytes of the member name being read, with its quotes.
    key: Vec<u8>,
    /// The value of the `\u` escape being read.
    unit: u32,
    /// The last thing read in the string is a high surrogate escape: only a low one's escape may
    /// come next.
    high: bool,
    valid: bool,
}

impl JsonCheck {
    pub(super) fn new() -> Self {
        Self {
            state: State::Start,
            stack: Vec::new(),
            names: Vec::new(),
            key: Vec::new(),
            unit: 0,
            high: false,
            valid: true,
        }
    }

    /// Takes the next bytes of the line.
    pub(super) fn feed(&mut self, bytes: &[u8]) {
        for byte in bytes {
            if !self.valid {
                return;
            }
            let was_key = self.in_key();
            self.valid = self.step(*byte);
            if was_key || self.in_key() {
                self.key.push(*byte);
                if was_key && !self.in_key() {
                    self.valid = self.valid && self.name_ends();
                }
            }
        }
    }

    /// Whether the check is inside a member name, its quotes included.
    fn in_key(&self) -> bool {
        matches!(
            self.state,
            State::Str { key: true }
                | State::Escape { key: true }
                | State::Unicode { key: true, .. }
                | State::Utf8 { key: true, .. }
        )
    }

    /// A member name has been read whole: records it in its object, and fails when the object
    /// already has it.
    fn name_ends(&mut self) -> bool {
        let units = core::str::from_utf8(&self.key).ok().and_then(name_units);
        self.key.clear();
        if units
            .as_ref()
            .is_some_and(|u| u.iter().copied().eq(RESERVED_KEY.chars().map(u32::from)))
        {
            return false;
        }
        match (units, self.names.last_mut()) {
            (Some(units), Some(names)) => names.insert(units),
            _ => false,
        }
    }

    /// Roughly how many bytes the check holds now, for its memory bound.
    #[cfg(test)]
    fn held_bytes(&self) -> usize {
        self.key.capacity()
            + self
                .names
                .iter()
                .flat_map(|names| names.iter())
                .map(|name| name.capacity() * 4 + 24)
                .sum::<usize>()
    }

    /// Whether the whole line, ended here, is one well-formed JSON object.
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
                b'"' => self.enter(State::Str { key: true }),
                b'}' => self.close(byte),
                _ => false,
            },
            State::Key => byte == b'"' && self.enter(State::Str { key: true }),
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
                b',' => match self.stack.last() {
                    Some(b'{') => self.enter(State::Key),
                    Some(_) => self.enter(State::Value),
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
        if self.stack.len() >= MAX_DEPTH {
            return false;
        }
        self.stack.push(byte);
        if byte == b'{' {
            self.names.push(BTreeSet::new());
        }
        self.state = if byte == b'{' {
            State::ObjectStart
        } else {
            State::ArrayStart
        };
        true
    }

    /// Closes the innermost container with `byte`, which must match it.
    fn close(&mut self, byte: u8) -> bool {
        let opener = if byte == b'}' { b'{' } else { b'[' };
        if self.stack.pop() != Some(opener) {
            return false;
        }
        if opener == b'{' {
            self.names.pop();
        }
        self.state = if self.stack.is_empty() {
            State::Done
        } else {
            State::AfterValue
        };
        true
    }

    /// The first byte of a value.
    fn value(&mut self, byte: u8) -> bool {
        match byte {
            b'{' | b'[' => self.open(byte),
            b'"' => self.enter(State::Str { key: false }),
            b'-' => self.enter(State::Number(Num::Minus)),
            b'0' => self.enter(State::Number(Num::Zero)),
            b'1'..=b'9' => self.enter(State::Number(Num::Int)),
            b't' => self.enter(State::Literal { rest: b"rue" }),
            b'f' => self.enter(State::Literal { rest: b"alse" }),
            b'n' => self.enter(State::Literal { rest: b"ull" }),
            _ => false,
        }
    }

    /// A `\u` escape has been read whole: a surrogate must pair, high then low at once
    /// (`read::scan`'s rule); a lone one is beyond the reader's limits.
    fn unit_ends(&mut self, key: bool) -> bool {
        let unit = core::mem::take(&mut self.unit);
        let low = (0xDC00..0xE000).contains(&unit);
        let paired = if self.high { low } else { !low };
        self.high = !self.high && (0xD800..0xDC00).contains(&unit);
        self.state = State::Str { key };
        paired
    }

    fn in_string(&mut self, byte: u8, key: bool) -> bool {
        // After a high surrogate's escape only a low one's may come.
        if self.high && byte != b'\\' {
            return false;
        }
        // The second byte's range rules out overlong forms, surrogates and code points past
        // U+10FFFF (RFC 3629).
        let (left, lo, hi) = match byte {
            b'"' => {
                self.state = if key { State::Colon } else { State::AfterValue };
                return true;
            }
            b'\\' => return self.enter(State::Escape { key }),
            0x00..=0x1F | 0x80..=0xC1 | 0xF5..=0xFF => return false,
            0x20..=0x7F => return true,
            0xC2..=0xDF => (1, 0x80, 0xBF),
            0xE0 => (2, 0xA0, 0xBF),
            0xED => (2, 0x80, 0x9F),
            0xE1..=0xEF => (2, 0x80, 0xBF),
            0xF0 => (3, 0x90, 0xBF),
            0xF4 => (3, 0x80, 0x8F),
            0xF1..=0xF3 => (3, 0x80, 0xBF),
        };
        self.enter(State::Utf8 { key, left, lo, hi })
    }

    fn escape(&mut self, byte: u8, key: bool) -> bool {
        if self.high && byte != b'u' {
            return false;
        }
        match byte {
            b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => {
                self.enter(State::Str { key })
            }
            b'u' => self.enter(State::Unicode { key, left: 4 }),
            _ => false,
        }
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
            return self.enter(State::Number(next));
        }
        // The number ends here, if it may: the byte is then the next token's.
        if !matches!(num, Num::Zero | Num::Int | Num::Frac | Num::ExpDigit) {
            return false;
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

    /// The key `serde_json` reserves for a number it holds as text is beyond the reader's limits at
    /// any depth, spelt plainly or with escapes; as a value it is an ordinary string.
    #[test]
    fn the_reserved_number_key_fails() {
        for text in [
            &br#"{"$serde_json::private::Number":"1"}"#[..],
            br#"{"a":[{"b":{"$serde_json::private::Number":"1"}}]}"#,
            br#"{"BSu0024serde_json::private::Number":"1"}"#,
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
    }

    /// `BS` stands for a backslash, so the cases read without doubled escapes.
    fn text_of(text: &[u8]) -> alloc::vec::Vec<u8> {
        alloc::string::String::from_utf8_lossy(text)
            .replace("BS", "\\")
            .into_bytes()
    }

    /// Spec §1.5 rule 1 and the `receipt.head` schema's bounds, as the reader applies them: `t`
    /// and `seq` written as plain integers in range, and each integer field of the schema at its
    /// path. A number elsewhere is not judged.
    #[test]
    fn the_integer_rules_of_a_head_hold() {
        for text in [
            &br#"{"seq":1.0}"#[..],
            br#"{"t":1e3}"#,
            br#"{"t":-0}"#,
            br#"{"seq":0}"#,
            br#"{"seq":9007199254740992}"#,
            br#"{"seq":123456789012345678901234567890}"#,
            br#"{"redacted":{"argv":[0,-1]}}"#,
            br#"{"redacted":{"inputs":[1.5]}}"#,
            br#"{"redacted":{"argv":[null]}}"#,
        ] {
            assert!(
                !valid(text),
                "{}",
                alloc::string::String::from_utf8_lossy(text)
            );
        }
        for text in [
            &br#"{"t":0,"seq":9007199254740991}"#[..],
            br#"{"x":1.5,"a":{"seq":1.0,"t":-1},"redacted":{"argv":[0,7],"other":[-1]}}"#,
            br#"{"redacted":{"argv":[]},"argv":[-1.5]}"#,
        ] {
            assert!(
                valid(text),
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
