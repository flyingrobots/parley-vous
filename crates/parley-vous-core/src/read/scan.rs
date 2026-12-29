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
use alloc::string::{String, ToString};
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

/// The keys `serde_json` reserves, for a number it holds as text and for raw JSON (see
/// `messages::from_line`): a line with either, at any depth, is beyond this reader's limits.
pub(crate) use crate::messages::RESERVED_KEYS;

/// One step from the line's own object to a value.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Seg {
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
    /// Its place among the hits, so the order the line wrote them in can be kept.
    pub(super) order: usize,
    pub(super) path: Vec<Seg>,
    pub(super) token: String,
}

/// Whether the top-level object repeated its `run` member.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TopLevelRun {
    /// At most one top-level `run` member was seen.
    Unique,
    /// The top-level object repeated the `run` member.
    Repeated,
}

/// What the text of a line says.
#[derive(Debug)]
pub(super) struct Inspection {
    pub(super) top: Top,
    order: crate::write::MemberOrder,
    /// How many levels it nests, counting its own object as the first.
    pub(super) depth: usize,
    /// The first member names repeated in one object, at any depth.
    pub(super) repeated: Vec<String>,
    pub(super) repeated_total: usize,
    /// Whether the top-level object repeats the `run` member, regardless of diagnostic truncation
    /// or nested duplicate keys.
    pub(super) top_level_run: TopLevelRun,
    /// Shipped integer fields (always within [`TRACKED_DEPTH`]).
    pub(super) hits: Vec<Hit>,
    /// Custom non-integer spellings at any depth. Segment names are kept once in a
    /// prefix tree built incrementally during the walk, so a caller's integer-place
    /// callback sees every path without cloning ancestor segments per hit.
    pub(super) custom: CustomPaths,
    /// The top-level `run`, when it is a string: decoded, or, when it holds a surrogate escape
    /// with no partner, as the line spelt it (`run_is_escaped`).
    pub(super) run: Option<String>,
    pub(super) run_is_escaped: bool,
    /// An object has the key `serde_json` reserves for a number it holds as text.
    pub(super) reserved_key: bool,
    pub(super) schema_id: Option<String>,
    pub(super) schema_version: Option<String>,
    /// A string holds a surrogate escape with no partner, which no Rust string can hold.
    pub(super) lone_surrogate: bool,
}

/// Custom non-integer spellings at any depth, stored as a prefix tree built
/// incrementally during the line walk.
///
/// Each container segment along a path to a custom hit is stored once in `nodes`,
/// bounding memory linearly by the line's size instead of `O(depth * hits)`.
/// Because `Walk` tracks the materialized node prefix for the active path,
/// recording each hit appends only the unmaterialized suffix in `O(1)` amortized
/// time per segment without root-to-leaf re-walks.
#[derive(Debug, Default)]
pub(super) struct CustomPaths {
    nodes: Vec<PathNode>,
    /// Node ids of recorded hits, in document order.
    hits: Vec<usize>,
    /// Segment insertions performed during the walk. Tests read this to verify
    /// linear construction without root-to-leaf re-walks.
    #[cfg(test)]
    steps: usize,
}

#[derive(Debug)]
struct PathNode {
    seg: Seg,
    parent: Option<usize>,
    depth: usize,
    path_bytes: usize,
}

fn seg_bytes(seg: &Seg) -> usize {
    match seg {
        Seg::Key(k) => k.len().saturating_add(1),
        Seg::Item(_) => 16,
        Seg::Deep => 1,
    }
}

impl CustomPaths {
    fn push_child(&mut self, parent: Option<usize>, seg: Seg) -> usize {
        #[cfg(test)]
        {
            self.steps = self.steps.saturating_add(1);
        }
        let weight = seg_bytes(&seg);
        let (depth, path_bytes) = match parent.and_then(|id| self.nodes.get(id)) {
            None => (1, weight),
            Some(node) => (
                node.depth.saturating_add(1),
                node.path_bytes.saturating_add(weight),
            ),
        };
        let id = self.nodes.len();
        self.nodes.push(PathNode {
            seg,
            parent,
            depth,
            path_bytes,
        });
        id
    }

    fn record_hit(&mut self, id: usize) {
        self.hits.push(id);
    }

    /// Each custom hit's node id, in the order the line wrote it. The path is
    /// not rebuilt here: a caller that needs one path asks for that path alone.
    pub(super) fn hit_nodes(&self) -> &[usize] {
        &self.hits
    }

    /// Number of segments in the path to `id`.
    pub(super) fn path_len(&self, id: usize) -> usize {
        self.nodes.get(id).map_or(0, |node| node.depth)
    }

    /// Estimated byte weight of the path to `id`.
    pub(super) fn path_bytes(&self, id: usize) -> usize {
        self.nodes.get(id).map_or(0, |node| node.path_bytes)
    }

    /// The path to one node, rebuilt from its parents.
    pub(super) fn path_at(&self, mut id: usize) -> Vec<Seg> {
        let mut rev = Vec::with_capacity(self.path_len(id));
        while let Some(node) = self.nodes.get(id) {
            rev.push(node.seg.clone());
            let Some(parent) = node.parent else {
                break;
            };
            id = parent;
        }
        rev.reverse();
        rev
    }

    #[cfg(test)]
    fn segments(&self) -> usize {
        self.nodes.len()
    }

    #[cfg(test)]
    fn steps(&self) -> usize {
        self.steps
    }

    #[cfg(test)]
    fn key_bytes(&self) -> usize {
        self.nodes
            .iter()
            .map(|node| match &node.seg {
                Seg::Key(k) => k.len(),
                Seg::Item(_) | Seg::Deep => 0,
            })
            .sum()
    }
}

fn is_top_level_envelope(path: &[Seg]) -> bool {
    matches!(path, [Seg::Key(k)] if k == "t" || k == "seq")
}

/// The text is not JSON.
#[derive(Debug)]
pub(super) struct NotJson;

enum Frame {
    /// The names seen so far, as code points, with a surrogate escape with no partner kept as
    /// its own unit, so it is neither the replacement character nor another surrogate.
    Object(BTreeSet<Vec<u32>>),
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
    text: &'a str,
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

    /// A string, from its opening quote. Escapes are read, so `"a"` and `"\u0061"` are one name
    /// (spec §1.5 rule 2). The code points are kept when `want`, a surrogate escape with no
    /// partner as its own unit; a string that holds one has as its text what the line spelt.
    fn string(&mut self, want: bool) -> Result<Decoded, NotJson> {
        self.expect(b'"')?;
        let start = self.at;
        let mut units: Vec<u32> = Vec::new();
        let mut pending: Vec<u8> = Vec::new();
        let mut lone = false;
        loop {
            let byte = self.peek().ok_or(NotJson)?;
            self.at += 1;
            match byte {
                b'"' => break,
                0x00..=0x1f => return Err(NotJson),
                b'\\' => {
                    flush(&mut units, &mut pending, want);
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
                        if want {
                            units.push(u32::from(byte));
                        }
                    } else {
                        let (unit, alone) = self.unicode()?;
                        lone |= alone;
                        if want {
                            units.push(unit);
                        }
                    }
                }
                other => {
                    if want {
                        pending.push(other);
                    }
                }
            }
        }
        flush(&mut units, &mut pending, want);
        let end = self.at - 1;
        if lone {
            self.lone_surrogate = true;
        }
        let spelt = self.text.get(start..end).unwrap_or_default();
        let text = if lone || !want {
            spelt.to_owned()
        } else {
            units.iter().filter_map(|&u| char::from_u32(u)).collect()
        };
        Ok(Decoded { units, text, lone })
    }

    /// The unit of a `\u` escape, whose `\u` is read, and whether it is a surrogate with no
    /// partner. Joins a pair into one code point.
    fn unicode(&mut self) -> Result<(u32, bool), NotJson> {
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
                return Ok((0x10000 + ((first - 0xD800) << 10) + (low - 0xDC00), false));
            }
        }
        Ok((first, (0xD800..0xE000).contains(&first)))
    }
}

/// A string read from a line.
struct Decoded {
    /// Its code points, when asked for.
    units: Vec<u32>,
    /// Its text; what the line spelt, escapes unread, when it holds a lone surrogate.
    text: String,
    lone: bool,
}

/// Moves the plain bytes read so far into `units` as code points.
fn flush(units: &mut Vec<u32>, pending: &mut Vec<u8>, want: bool) {
    if want {
        units.extend(
            core::str::from_utf8(pending)
                .unwrap_or_default()
                .chars()
                .map(u32::from),
        );
    }
    pending.clear();
}

fn step_for(key: String, tracked: usize, limit: usize) -> Seg {
    if tracked < limit {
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
    custom: bool,
    keep_order: bool,
    order_bytes: usize,
    path_limit: usize,
    path: Vec<Seg>,
    /// Node ids in `out.custom` for the already-materialized prefix of `self.path`.
    path_nodes: Vec<usize>,
    next_hit: usize,
    out: Inspection,
}

impl Walk<'_> {
    /// Reads a member name and its colon, records a repeat, and says which step it is.
    fn key(&mut self, tracked: usize) -> Result<Seg, NotJson> {
        self.s.skip_whitespace();
        let name = self.s.string(true)?;
        self.s.skip_whitespace();
        self.s.expect(b':')?;
        if !name.lone && RESERVED_KEYS.contains(&name.text.as_str()) {
            self.out.reserved_key = true;
        }
        let is_top_level_run = self.frames.len() == 1 && !name.lone && name.text == "run";
        if let Some(Frame::Object(seen)) = self.frames.last_mut()
            && !seen.insert(name.units)
        {
            self.out.repeated_total += 1;
            if is_top_level_run {
                self.out.top_level_run = TopLevelRun::Repeated;
            }
            if self.out.repeated.len() < REPEATS_KEPT {
                self.out.repeated.push(name.text.clone());
            }
        }
        if self.keep_order
            && matches!(self.path.first(),Some(Seg::Key(k)) if k=="resolved")
            && tracked > 0
        {
            // Every written key needs two quotes and a colon. Once these alone exceed
            // the section budget, the whole resolved field will be dropped.
            self.order_bytes = self.order_bytes.saturating_add(name.text.len() + 3);
            if self.order_bytes > super::RUN_SECTION_BYTES {
                self.keep_order = false;
                self.out.order.clear();
            } else {
                let parent = self
                    .path
                    .iter()
                    .take(tracked)
                    .skip(1)
                    .map(|s| match s {
                        Seg::Key(k) => k.clone(),
                        Seg::Item(i) => alloc::format!("{i}"),
                        Seg::Deep => String::new(),
                    })
                    .collect();
                self.out
                    .order
                    .entry(parent)
                    .or_default()
                    .push(name.text.clone());
            }
        }
        Ok(step_for(name.text, tracked, self.path_limit))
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
            let seg = if self.path.len() < self.path_limit {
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
            Some(Slot::Run) => {
                self.out.run = Some(value.text);
                self.out.run_is_escaped = value.lone;
            }
            Some(Slot::SchemaId) => self.out.schema_id = Some(value.text),
            Some(Slot::SchemaVersion) => self.out.schema_version = Some(value.text),
            None => {}
        }
        Ok(())
    }

    fn record_custom_hit(&mut self) {
        if self.path.is_empty() {
            return;
        }
        let already = self.path_nodes.len();
        let mut parent = self.path_nodes.last().copied();
        if let Some(suffix) = self.path.get(already..) {
            for seg in suffix {
                let id = self.out.custom.push_child(parent, seg.clone());
                self.path_nodes.push(id);
                parent = Some(id);
            }
        }
        if let Some(leaf) = parent {
            self.out.custom.record_hit(leaf);
        }
    }

    fn number_value(&mut self) -> Result<(), NotJson> {
        let start = self.s.number()?;
        let Some(token) = self.text.get(start..self.s.at) else {
            return Ok(());
        };
        if bounds::is_place_anywhere(&self.path) {
            let order = self.next_hit;
            self.next_hit = self.next_hit.saturating_add(1);
            self.out.hits.push(Hit {
                order,
                path: self.path.clone(),
                token: token.to_owned(),
            });
        }
        if self.custom && !bounds::is_plain_integer(token) && !is_top_level_envelope(&self.path) {
            self.record_custom_hit();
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
            b'n' => {
                self.s.literal(b"null")?;
                if self.path.len() <= READER_DEPTH_LIMIT && bounds::is_place_anywhere(&self.path) {
                    let order = self.next_hit;
                    self.next_hit = self.next_hit.saturating_add(1);
                    self.out.hits.push(Hit {
                        order,
                        path: self.path.clone(),
                        token: String::from("null"),
                    });
                }
            }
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
                    self.path_nodes.truncate(self.path.len().saturating_sub(1));
                    return Ok(false);
                }
                (false, b',') => {
                    let seg = self.key(self.path.len().saturating_sub(1))?;
                    if let Some(last) = self.path.last_mut() {
                        *last = seg;
                    }
                    self.path_nodes.truncate(self.path.len().saturating_sub(1));
                    return Ok(false);
                }
                (true, b']') | (false, b'}') => {
                    self.frames.pop();
                    self.path.pop();
                    self.path_nodes.truncate(self.path.len());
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
pub(super) fn inspect(text: &str, custom: bool) -> Result<Inspection, NotJson> {
    inspect_with_order(text, custom, false)
}

pub(super) fn resolved_order(text: &str) -> crate::write::MemberOrder {
    inspect_with_order(text, false, true).map_or_else(
        |_| crate::write::MemberOrder::new(),
        |mut ins| {
            for keys in ins.order.values_mut() {
                // ECMAScript enumerates array-index property names first in ascending order.
                keys.sort_by_key(|key| {
                    key.parse::<u32>()
                        .ok()
                        .filter(|n| n.to_string() == *key)
                        .unwrap_or(u32::MAX)
                });
            }
            ins.order
        },
    )
}

fn inspect_with_order(text: &str, custom: bool, keep_order: bool) -> Result<Inspection, NotJson> {
    let mut walk = Walk {
        s: Scanner {
            text,
            bytes: text.as_bytes(),
            at: 0,
            lone_surrogate: false,
        },
        text,
        custom,
        keep_order,
        order_bytes: 0,
        // The shipped schemas bind only shallow paths. A caller's integer-place callback
        // can name any depth, including on a line the reader will not return, so a custom
        // walk keeps the names in a shared prefix tree built incrementally during the walk.
        path_limit: if custom || keep_order {
            usize::MAX
        } else {
            TRACKED_DEPTH
        },
        frames: Vec::new(),
        path: Vec::new(),
        path_nodes: Vec::new(),
        next_hit: 0,
        out: Inspection {
            top: Top::Other,
            order: crate::write::MemberOrder::new(),
            depth: 0,
            repeated: Vec::new(),
            repeated_total: 0,
            top_level_run: TopLevelRun::Unique,
            hits: Vec::new(),
            custom: CustomPaths::default(),
            run: None,
            run_is_escaped: false,
            reserved_key: false,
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

/// The string value of the top-level member `key` of a line that may be torn or not JSON, read as
/// far as it goes: `None` unless the line begins with a root object and shows exactly one root
/// object member named `key` with a complete, unescaped-surrogate-free string value. One pass with
/// a depth counter and member-key state and no recursion, so a torn tail of a line names the run
/// it was writing when it can (spec §1.4, §1.5: "attributed to the run when it can be").
pub(super) fn lenient_top_level_string(text: &str, key: &str) -> Option<String> {
    let mut s = Scanner {
        text,
        bytes: text.as_bytes(),
        at: 0,
        lone_surrogate: false,
    };
    s.skip_whitespace();
    if s.peek() != Some(b'{') {
        return None;
    }
    s.at += 1;
    let mut depth = 1_usize;
    let mut expecting_key = true;
    let mut found: Option<String> = None;
    let mut seen = 0_usize;
    while let Some(byte) = s.peek() {
        match byte {
            b'{' | b'[' => {
                depth += 1;
                expecting_key = false;
                s.at += 1;
            }
            b'}' | b']' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
                s.at += 1;
            }
            b',' => {
                if depth == 1 {
                    expecting_key = true;
                }
                s.at += 1;
            }
            b'"' => {
                let Ok(name) = s.string(true) else {
                    break;
                };
                if depth != 1 || !expecting_key {
                    continue;
                }
                expecting_key = false;
                s.skip_whitespace();
                if s.peek() != Some(b':') {
                    continue;
                }
                s.at += 1;
                s.skip_whitespace();
                if !name.lone && name.text == key {
                    seen += 1;
                    if s.peek() == Some(b'"')
                        && let Ok(value) = s.string(true)
                        && !value.lone
                    {
                        found = Some(value.text);
                    }
                }
            }
            _ => s.at += 1,
        }
    }
    if seen == 1 { found } else { None }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, reason = "test code fails loudly")]

    use super::{READER_DEPTH_LIMIT, Seg, inspect, lenient_top_level_string};
    use alloc::string::String;

    /// An object nested `levels` deep, with a fractional number at every level.
    /// `levels` counts the line's own object as the first.
    fn nested_fractions(levels: usize) -> String {
        let mut text = String::from("0.5");
        for _ in 0..levels {
            text = alloc::format!("{{\"a\":0.5,\"k\":{text}}}");
        }
        text
    }

    fn retained_path_entries(text: &str, custom: bool) -> usize {
        inspect(text, custom)
            .expect("the nested line is JSON")
            .hits
            .iter()
            .map(|hit| hit.path.len())
            .sum()
    }

    #[test]
    fn custom_inspection_keeps_a_bounded_set_of_paths_once_a_line_nests_past_the_reader_limit() {
        // A caller's validator makes the scan keep every non-integer spelling. Nested 2,000
        // levels, copying each path per hit would grow with the square of the depth before
        // the reader's depth limit is applied. Keeping custom hits in a shared prefix tree
        // keeps retained path entries and segments linear in the line's nesting.
        let text = nested_fractions(2_000);
        let seen = inspect(&text, true).expect("the nested line is JSON");
        assert!(
            seen.depth > READER_DEPTH_LIMIT,
            "depth {} is not past the reader limit",
            seen.depth
        );
        assert!(
            !seen.custom.hit_nodes().is_empty(),
            "custom inspection must still record fractional hits"
        );
        let retained = retained_path_entries(&text, true);
        assert!(
            retained <= READER_DEPTH_LIMIT * READER_DEPTH_LIMIT,
            "custom inspection retained {retained} path entries, more than the square of the reader limit"
        );
        let kept = seen.custom.segments();
        assert!(
            kept <= 2_000 * 4,
            "custom inspection kept {kept} path segments, more than the line's own nesting"
        );
    }

    #[test]
    fn a_deep_prefix_tree_does_not_rescan_earlier_siblings() {
        // A wide array of fractions must not rescan earlier siblings while building the
        // prefix tree.
        let width = 2_000;
        let mut items = String::from("0.5");
        for _ in 1..width {
            items.push_str(",0.5");
        }
        let text = alloc::format!("{{\"x\":[{items}]}}");
        let seen = inspect(&text, true).expect("the wide array line is JSON");
        let steps = seen.custom.steps();
        assert!(
            steps <= width * 4,
            "prefix-tree construction took {steps} steps for {width} siblings, more than a linear bound"
        );
        let hits = seen.custom.hit_nodes();
        assert_eq!(hits.len(), width);
        let last = seen.custom.path_at(hits[width - 1]);
        assert_eq!(last, [Seg::Key(String::from("x")), Seg::Item(width - 1)]);
    }

    #[test]
    fn a_fraction_at_the_reader_limit_is_still_a_custom_inspection_hit() {
        let text = nested_fractions(READER_DEPTH_LIMIT);
        let seen = inspect(&text, true).expect("the nested line is JSON");
        assert_eq!(seen.depth, READER_DEPTH_LIMIT);
        assert!(
            seen.custom
                .hit_nodes()
                .iter()
                .any(|&id| seen.custom.path_len(id) == READER_DEPTH_LIMIT),
            "the fraction at the reader limit was not kept"
        );
    }

    fn depth_126_large_keys_fractions(leaves: usize) -> String {
        let mut text = String::new();
        for i in 0..125 {
            let prefix = alloc::format!("k{i:03}_");
            let pad = "a".repeat(1024 - prefix.len());
            let _ = core::fmt::Write::write_fmt(&mut text, format_args!("{{\"{prefix}{pad}\":"));
        }
        text.push('[');
        for i in 0..leaves {
            if i > 0 {
                text.push(',');
            }
            text.push_str("0.5");
        }
        text.push(']');
        for _ in 0..125 {
            text.push('}');
        }
        text
    }

    #[test]
    fn depth_126_large_keys_and_many_leaf_fractions_do_not_amplify_retained_path_bytes() {
        // Issue #819: 125 1-KiB keys x 10,000 leaf fractions is ~168 KiB of JSON at depth 126.
        // Shared prefix-tree storage keeps retained key bytes linear in the input rather than
        // amplifying to ~1.28 GB.
        let text = depth_126_large_keys_fractions(10_000);
        let seen = inspect(&text, true).expect("the line is JSON");
        assert_eq!(seen.depth, 126);
        let retained_hit_bytes: usize = seen
            .hits
            .iter()
            .flat_map(|hit| hit.path.iter())
            .map(|seg| match seg {
                Seg::Key(k) => k.len(),
                Seg::Item(_) | Seg::Deep => 0,
            })
            .sum();
        let total_retained_key_bytes = retained_hit_bytes.saturating_add(seen.custom.key_bytes());
        assert!(
            total_retained_key_bytes <= text.len() * 4,
            "retained key bytes ({total_retained_key_bytes}) amplified past linear bound of input ({})",
            text.len()
        );
        let hits = seen.custom.hit_nodes();
        assert_eq!(hits.len(), 10_000);
        assert_eq!(seen.custom.path_at(hits[0]).last(), Some(&Seg::Item(0)));
        assert_eq!(
            seen.custom.path_at(hits[9_999]).last(),
            Some(&Seg::Item(9_999))
        );
    }

    #[test]
    fn deep_nested_fractions_build_prefix_tree_in_linear_steps() {
        // Issue #819: incremental cursor materialization avoids O(N^2) root-to-leaf re-walks.
        let levels = 8_000;
        let text = nested_fractions(levels);
        let seen = inspect(&text, true).expect("the nested line is JSON");
        assert_eq!(seen.depth, levels);
        let work = seen.custom.steps();
        assert!(
            work <= levels * 4,
            "prefix-tree construction performed {work} steps for {levels} levels, exceeding a linear bound"
        );
        let hits = seen.custom.hit_nodes();
        assert_eq!(hits.len(), levels + 1);
        assert_eq!(seen.custom.path_at(hits[0]), [Seg::Key(String::from("a"))]);
        assert_eq!(seen.custom.path_len(hits[levels]), levels);
    }

    #[test]
    fn lenient_top_level_string_requires_a_unique_root_object_member() {
        // Valid recoverable names from torn or malformed root objects.
        assert_eq!(
            lenient_top_level_string(r#"{"run":"A","#, "run").as_deref(),
            Some("A")
        );
        assert_eq!(
            lenient_top_level_string(r#"  { "seq": 1, "run" : "A" ,"#, "run").as_deref(),
            Some("A")
        );
        assert_eq!(
            lenient_top_level_string(r#"{"a":broken,"run":"A"}"#, "run").as_deref(),
            Some("A")
        );
        // Reject non-object roots and non-member tokens.
        for rejected in [
            r#"["run":"A""#,
            r#"["run":"A"]"#,
            r#""run":"A""#,
            r#"{"a":"run":"A"}"#,
            r#"{"a":{"run":"A"}}"#,
            r#"{"a":["run":"A"]}"#,
            r#"{"a":1}{"run":"A"}"#,
            r#"{"run":"A","run":"B","#,
            r#"{"run":"A","run":"#,
            r#"{"run":"A\ud800B","#,
        ] {
            assert_eq!(
                lenient_top_level_string(rejected, "run"),
                None,
                "must not recover run from {rejected}"
            );
        }
    }
}
