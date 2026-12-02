//! Looking at the text of a line without building a value.
//!
//! Spec §1.5 asks of the text what a parsed value cannot show: a repeated member name (rule 2)
//! and the spelling of each integer (rule 1). [`inspect`] walks a line, checks that it is JSON,
//! and reports both, without building a value, so no repeated name is ever resolved to one of
//! its values and no number is ever read back from a double. It keeps no recursion, so a line of
//! any depth is walked the same way and says how deep it was; the reader's limit is applied to
//! that answer, never to the walk (spec §1.5: a reader MUST NOT crash on any line).

use alloc::borrow::ToOwned;
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use super::bounds;

/// How deeply a line may nest for this reader to read it, counting the line's own object as the
/// first level: `serde_json`'s recursion limit, which reads the line into a value. Spec §1.5
/// asks every reader for at least 64.
pub const READER_DEPTH_LIMIT: usize = 127;

/// How many levels of a path are kept: the deepest integer field of a shipped schema is four
/// below the line's own object, so a path deeper than this is never one.
const TRACKED_DEPTH: usize = 6;

/// How many repeated names are kept to say what was repeated.
const REPEATS_KEPT: usize = 3;

/// One step from the line's own object to a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Seg {
    Key(String),
    Item(usize),
    /// A step below [`TRACKED_DEPTH`], whose name is not kept.
    Deep,
}

/// What the line is at its top.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Top {
    Object,
    Array,
    Other,
}

/// A number the scan kept: where it is and how it is written.
#[derive(Debug)]
pub(super) struct Hit {
    pub(super) path: Vec<Seg>,
    pub(super) token: String,
}

/// What the text of a line says.
#[derive(Debug)]
pub(super) struct Inspection {
    pub(super) top: Top,
    /// How many levels it nests, counting its own object as the first.
    pub(super) depth: usize,
    /// The first member names repeated in one object, at any depth.
    pub(super) repeated: Vec<String>,
    pub(super) repeated_total: usize,
    /// The numbers that are an integer field of some shipped pair, or the envelope's.
    pub(super) hits: Vec<Hit>,
    /// The top-level `run`, when it is a string.
    pub(super) run: Option<String>,
    pub(super) schema_id: Option<String>,
    pub(super) schema_version: Option<String>,
    /// A string holds a surrogate escape with no partner, which no Rust string can hold.
    pub(super) lone_surrogate: bool,
}

/// The text is not JSON.
#[derive(Debug)]
pub(super) struct NotJson;

enum Frame {
    Object(BTreeSet<String>),
    Array,
}

enum Slot {
    Run,
    SchemaId,
    SchemaVersion,
}

fn slot_of(path: &[Seg]) -> Option<Slot> {
    match path {
        [Seg::Key(k)] if k == "run" => Some(Slot::Run),
        [Seg::Key(s), Seg::Key(k)] if s == "_schema" && k == "id" => Some(Slot::SchemaId),
        [Seg::Key(s), Seg::Key(k)] if s == "_schema" && k == "version" => Some(Slot::SchemaVersion),
        _ => None,
    }
}

struct Scanner<'a> {
    bytes: &'a [u8],
    at: usize,
    lone_surrogate: bool,
}

impl Scanner<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn skip_whitespace(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    fn expect(&mut self, byte: u8) -> Result<(), NotJson> {
        if self.peek() == Some(byte) {
            self.at += 1;
            Ok(())
        } else {
            Err(NotJson)
        }
    }

    fn literal(&mut self, word: &[u8]) -> Result<(), NotJson> {
        let end = self.at + word.len();
        if self.bytes.get(self.at..end) == Some(word) {
            self.at = end;
            Ok(())
        } else {
            Err(NotJson)
        }
    }

    fn digits(&mut self) -> Result<(), NotJson> {
        let start = self.at;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.at += 1;
        }
        if self.at > start {
            Ok(())
        } else {
            Err(NotJson)
        }
    }

    /// A number, by the grammar of RFC 8259: returns where it starts.
    fn number(&mut self) -> Result<usize, NotJson> {
        let start = self.at;
        if self.peek() == Some(b'-') {
            self.at += 1;
        }
        match self.peek() {
            Some(b'0') => self.at += 1,
            Some(b'1'..=b'9') => self.digits()?,
            _ => return Err(NotJson),
        }
        if self.peek() == Some(b'.') {
            self.at += 1;
            self.digits()?;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.at += 1;
            }
            self.digits()?;
        }
        Ok(start)
    }

    fn hex4(&self, from: usize) -> Option<u32> {
        let digits = self.bytes.get(from..from + 4)?;
        digits
            .iter()
            .try_fold(0_u32, |v, &d| Some(v * 16 + char::from(d).to_digit(16)?))
    }

    /// A string, from its opening quote; its decoded text when `want`, else empty. Escapes are
    /// read, so `"a"` and `"a"` are one name (spec §1.5 rule 2).
    fn string(&mut self, want: bool) -> Result<String, NotJson> {
        self.expect(b'"')?;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let byte = self.peek().ok_or(NotJson)?;
            self.at += 1;
            match byte {
                b'"' => break,
                0x00..=0x1f => return Err(NotJson),
                b'\\' => {
                    let escape = self.peek().ok_or(NotJson)?;
                    self.at += 1;
                    let plain = match escape {
                        b'"' | b'\\' | b'/' => Some(escape),
                        b'b' => Some(0x08),
                        b'f' => Some(0x0c),
                        b'n' => Some(b'\n'),
                        b'r' => Some(b'\r'),
                        b't' => Some(b'\t'),
                        b'u' => None,
                        _ => return Err(NotJson),
                    };
                    if let Some(byte) = plain {
                        out.push(byte);
                    } else {
                        let c = self.unicode()?;
                        let mut buf = [0_u8; 4];
                        out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
                    }
                }
                other => out.push(other),
            }
        }
        if want {
            Ok(String::from_utf8(out).unwrap_or_default())
        } else {
            Ok(String::new())
        }
    }

    /// The character of a `\u` escape, whose `\u` is read; joins a surrogate pair.
    fn unicode(&mut self) -> Result<char, NotJson> {
        let first = self.hex4(self.at).ok_or(NotJson)?;
        self.at += 4;
        if (0xD800..0xDC00).contains(&first) {
            let low = (self.bytes.get(self.at) == Some(&b'\\')
                && self.bytes.get(self.at + 1) == Some(&b'u'))
            .then(|| self.hex4(self.at + 2))
            .flatten()
            .filter(|low| (0xDC00..0xE000).contains(low));
            if let Some(low) = low {
                self.at += 6;
                let c = 0x10000 + ((first - 0xD800) << 10) + (low - 0xDC00);
                return Ok(char::from_u32(c).unwrap_or(char::REPLACEMENT_CHARACTER));
            }
        }
        char::from_u32(first).map_or_else(
            || {
                self.lone_surrogate = true;
                Ok(char::REPLACEMENT_CHARACTER)
            },
            Ok,
        )
    }
}

fn step_for(key: String, tracked: usize) -> Seg {
    if tracked < TRACKED_DEPTH {
        Seg::Key(key)
    } else {
        Seg::Deep
    }
}

/// The walk of one line: the scanner, the containers open, the path to the value being read and
/// what has been found.
struct Walk<'a> {
    s: Scanner<'a>,
    text: &'a str,
    frames: Vec<Frame>,
    path: Vec<Seg>,
    out: Inspection,
}

impl Walk<'_> {
    /// Reads a member name and its colon, records a repeat, and says which step it is.
    fn key(&mut self, tracked: usize) -> Result<Seg, NotJson> {
        self.s.skip_whitespace();
        let name = self.s.string(true)?;
        self.s.skip_whitespace();
        self.s.expect(b':')?;
        if let Some(Frame::Object(seen)) = self.frames.last_mut()
            && !seen.insert(name.clone())
        {
            self.out.repeated_total += 1;
            if self.out.repeated.len() < REPEATS_KEPT {
                self.out.repeated.push(name.clone());
            }
        }
        Ok(step_for(name, tracked))
    }

    /// Past an opening `{` or `[`: an empty container is a complete value; otherwise a frame is
    /// opened and the first member or item is next. Returns whether the value is complete.
    fn open(&mut self, object: bool) -> Result<bool, NotJson> {
        if self.frames.is_empty() {
            self.out.top = if object { Top::Object } else { Top::Array };
        }
        self.s.at += 1;
        self.s.skip_whitespace();
        if self.s.peek() == Some(if object { b'}' } else { b']' }) {
            self.s.at += 1;
            self.out.depth = self.out.depth.max(self.frames.len() + 1);
            return Ok(true);
        }
        if object {
            self.frames.push(Frame::Object(BTreeSet::new()));
            self.out.depth = self.out.depth.max(self.frames.len());
            let seg = self.key(self.path.len())?;
            self.path.push(seg);
        } else {
            self.frames.push(Frame::Array);
            self.out.depth = self.out.depth.max(self.frames.len());
            let seg = if self.path.len() < TRACKED_DEPTH {
                Seg::Item(0)
            } else {
                Seg::Deep
            };
            self.path.push(seg);
        }
        Ok(false)
    }

    /// A string value: kept when it is one the scan captures.
    fn string_value(&mut self) -> Result<(), NotJson> {
        let slot = slot_of(&self.path);
        let value = self.s.string(slot.is_some())?;
        match slot {
            Some(Slot::Run) => self.out.run = Some(value),
            Some(Slot::SchemaId) => self.out.schema_id = Some(value),
            Some(Slot::SchemaVersion) => self.out.schema_version = Some(value),
            None => {}
        }
        Ok(())
    }

    fn number_value(&mut self) -> Result<(), NotJson> {
        let start = self.s.number()?;
        if bounds::is_place_anywhere(&self.path)
            && let Some(token) = self.text.get(start..self.s.at)
        {
            self.out.hits.push(Hit {
                path: self.path.clone(),
                token: token.to_owned(),
            });
        }
        Ok(())
    }

    /// One value, from its first byte. Returns whether it is complete (a scalar or an empty
    /// container) or has opened a container whose members follow.
    fn value(&mut self) -> Result<bool, NotJson> {
        self.s.skip_whitespace();
        match self.s.peek().ok_or(NotJson)? {
            b'{' => return self.open(true),
            b'[' => return self.open(false),
            b'"' => self.string_value()?,
            b't' => self.s.literal(b"true")?,
            b'f' => self.s.literal(b"false")?,
            b'n' => self.s.literal(b"null")?,
            b'-' | b'0'..=b'9' => self.number_value()?,
            _ => return Err(NotJson),
        }
        Ok(true)
    }

    /// After a complete value: closes every container it ends, or moves to the next member or
    /// item. Returns true when the whole line is read.
    fn after_value(&mut self) -> Result<bool, NotJson> {
        loop {
            self.s.skip_whitespace();
            let Some(frame) = self.frames.last() else {
                return if self.s.at == self.s.bytes.len() {
                    Ok(true)
                } else {
                    Err(NotJson)
                };
            };
            let is_array = matches!(frame, Frame::Array);
            let separator = self.s.peek().ok_or(NotJson)?;
            self.s.at += 1;
            match (is_array, separator) {
                (true, b',') => {
                    if let Some(Seg::Item(n)) = self.path.last_mut() {
                        *n += 1;
                    }
                    return Ok(false);
                }
                (false, b',') => {
                    let seg = self.key(self.path.len().saturating_sub(1))?;
                    if let Some(last) = self.path.last_mut() {
                        *last = seg;
                    }
                    return Ok(false);
                }
                (true, b']') | (false, b'}') => {
                    self.frames.pop();
                    self.path.pop();
                }
                _ => return Err(NotJson),
            }
        }
    }
}

/// Checks that `text` is JSON and reports what its text says. Walks the text once and keeps no
/// recursion.
///
/// # Errors
///
/// [`NotJson`] when it is not one JSON value.
pub(super) fn inspect(text: &str) -> Result<Inspection, NotJson> {
    let mut walk = Walk {
        s: Scanner {
            bytes: text.as_bytes(),
            at: 0,
            lone_surrogate: false,
        },
        text,
        frames: Vec::new(),
        path: Vec::new(),
        out: Inspection {
            top: Top::Other,
            depth: 0,
            repeated: Vec::new(),
            repeated_total: 0,
            hits: Vec::new(),
            run: None,
            schema_id: None,
            schema_version: None,
            lone_surrogate: false,
        },
    };
    loop {
        if walk.value()? && walk.after_value()? {
            walk.out.lone_surrogate = walk.s.lone_surrogate;
            return Ok(walk.out);
        }
    }
}
