//! This module owns a run's identity and its lines: the run id, the single sequence, the clock
//! reading each line carries, and the line itself (spec §1.3, §2.1).

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use crate::port::{Clock, Randomness, UnixMillis};
use crate::write::check::{check_line, violations_of};
use crate::write::record::Record;
use crate::write::refusal::Refusal;
use crate::write::render::{LineParts, render_line};
use crate::write::scrub::{Pointer, Scrub, check_publishable, scrub_body_pointers_at};
use crate::write::secrets::SecretSet;
use crate::write::shape::shape_for;
use crate::write::withhold::{Check, judge};
use crate::write::withhold::{ScrubbedPointer, occurs_outside_markers};

/// The latest time a run id's 48 bits hold: 2^48-1 ms, in the year 10889.
pub const MAX_RUN_ID_MILLIS: i64 = (1 << 48) - 1;

/// A reading as the 48-bit time of a run id: clamped to 0 to [`MAX_RUN_ID_MILLIS`]. This is the
/// run id's own timestamp and is never written as a line's `t`, which is the reading itself.
fn run_id_time(reading: UnixMillis) -> u64 {
    u64::try_from(reading.get().clamp(0, MAX_RUN_ID_MILLIS)).unwrap_or(0)
}

/// A reading as a line's `t`: the reading exactly, if it is a time a line can hold (0 to 2^53-1).
pub(crate) fn line_time(reading: UnixMillis) -> Result<u64, Refusal> {
    u64::try_from(reading.get())
        .ok()
        .filter(|t| *t <= MAX_T)
        .ok_or(Refusal::ClockOutOfRange {
            reading: reading.get(),
        })
}

const CROCKFORD: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

const MAX_T: u64 = 9_007_199_254_740_991;

/// The run id of the one `startup.failed` line of a run for which no run id free of a declared
/// secret could be chosen (spec §3.2): twenty-six zeros, a valid ULID of time 0. It is public, so it
/// is named even when a declared secret (`0`) occurs in it: the envelope is never redacted (§5.3).
pub const PLACEHOLDER_RUN_ID: &str = "00000000000000000000000000";

/// The identity of one run: a ULID, 10 characters of millisecond time then 16 of randomness, in
/// Crockford base32, so run ids sort by the time they were made (spec §2.1).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RunId(String);

impl RunId {
    /// A new run id from the clock's reading and 16 bytes of randomness. A reading outside what a
    /// run id holds is clamped (see [`MAX_RUN_ID_MILLIS`]); the clamp is the run id's alone, and
    /// no line's `t` is ever clamped.
    pub fn generate<C: Clock + ?Sized, R: Randomness + ?Sized>(
        clock: &mut C,
        randomness: &mut R,
    ) -> Self {
        let mut time = run_id_time(clock.wall());
        let mut head = [b'0'; 10];
        for slot in head.iter_mut().rev() {
            *slot = CROCKFORD
                .get(usize::try_from(time % 32).unwrap_or(0))
                .copied()
                .unwrap_or(b'0');
            time /= 32;
        }
        let mut bytes = [0_u8; 16];
        randomness.fill(&mut bytes);
        let mut id = String::with_capacity(26);
        id.extend(head.iter().map(|b| char::from(*b)));
        id.extend(
            bytes
                .iter()
                .map(|b| char::from(CROCKFORD.get(usize::from(b & 31)).copied().unwrap_or(b'0'))),
        );
        Self(id)
    }

    /// The placeholder a startup failure names when no candidate id is free of a declared secret
    /// ([`PLACEHOLDER_RUN_ID`]).
    pub fn placeholder() -> Self {
        Self(String::from(PLACEHOLDER_RUN_ID))
    }

    /// `text` as a run id when it has the shape [`RunId::generate`] gives one: a ULID, 26
    /// characters of Crockford base32 in upper case, the first at most `7` (a 48-bit time).
    /// Anything else, a `/`, a `.` or a NUL among them, is `None`, so a run id is always a safe
    /// name for a file.
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        let shaped = bytes.len() == 26
            && bytes.iter().all(|b| CROCKFORD.contains(b))
            && bytes.first().is_some_and(|b| *b <= b'7');
        shaped.then(|| Self(String::from(text)))
    }

    /// The id as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One line the writer wrote: its text, and what it took to write it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    text: String,
    seq: u64,
    t: u64,
    redacted_at: Vec<String>,
}

impl Line {
    /// The line's text, without its newline: one JSON object.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The line as bytes with its terminating newline, as every stream and the receipt take it.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(self.text.len() + 1);
        bytes.extend_from_slice(self.text.as_bytes());
        bytes.push(b'\n');
        bytes
    }

    /// The line's place in the run's one sequence.
    pub fn seq(&self) -> u64 {
        self.seq
    }

    /// The line's `t`: POSIX time in milliseconds, exactly as the clock gave it.
    pub fn t(&self) -> u64 {
        self.t
    }

    /// This line, naming further places a secret was replaced before the line was built (each
    /// once): a value the caller scrubbed itself, as a withheld record's error does
    /// ([`Withheld::replaced_at`](crate::write::Withheld::replaced_at)).
    #[must_use]
    pub fn with_redacted_at(mut self, places: &[String]) -> Self {
        for place in places {
            if !self.redacted_at.contains(place) {
                self.redacted_at.push(place.clone());
            }
        }
        self
    }

    /// Where a declared secret was replaced in the record, as JSON Pointers into it, each once, in
    /// the order the scrub found them. Each is to be recorded in a `redaction` event naming this
    /// line's `seq` (spec §5.3).
    pub fn redacted_at(&self) -> &[String] {
        &self.redacted_at
    }
}

/// A run's writer of lines: the run id, the one sequence every line takes the next value of, and
/// the secrets every line is scrubbed of.
///
/// A run has one of these. It is not `Clone`, because a copy would repeat `seq` under one run id,
/// and `(run, seq)` names an event uniquely (spec §1.3):
///
/// ```compile_fail
/// fn needs_clone<T: Clone>() {}
/// needs_clone::<parley_vous_core::write::LineWriter>();
/// ```
#[derive(Debug)]
pub struct LineWriter {
    run: RunId,
    next_seq: u64,
    secrets: SecretSet,
    /// Every place the last refused line broke its schema, as JSON Pointers (spec §5.3).
    refused_at: Vec<String>,
}

impl LineWriter {
    /// A writer for the run `run`, whose first line is `seq` 0, that scrubs `secrets`.
    pub fn new(run: RunId, secrets: SecretSet) -> Self {
        Self {
            run,
            next_seq: 0,
            secrets,
            refused_at: Vec::new(),
        }
    }

    /// Every place the last line the writer refused for breaking its schema broke it, as JSON
    /// Pointers, and forgets them.
    pub(crate) fn take_refused_at(&mut self) -> Vec<String> {
        core::mem::take(&mut self.refused_at)
    }

    /// `text` with every declared secret replaced.
    pub(crate) fn scrubbed(&self, text: &str) -> String {
        self.secrets
            .replace(text)
            .unwrap_or_else(|| String::from(text))
    }

    /// The secrets this writer scrubs with.
    pub(crate) fn secrets(&self) -> &SecretSet {
        &self.secrets
    }

    /// `raw`, a JSON Pointer, scrubbed as this writer scrubs.
    pub(crate) fn scrub_pointer(&self, raw: &str) -> ScrubbedPointer {
        ScrubbedPointer::new(raw, &self.secrets)
    }

    /// Whether this writer scrubs with exactly `secrets`.
    pub(crate) fn scrubs_with(&self, secrets: &SecretSet) -> bool {
        self.secrets == *secrets
    }

    /// Whether a declared secret occurs in `text`.
    pub(crate) fn holds_secret_in(&self, text: &str) -> bool {
        self.secrets.occurs_in(text)
    }

    /// The run's identity.
    pub fn run(&self) -> &RunId {
        &self.run
    }

    /// The `seq` the next line will take.
    pub fn next_seq(&self) -> u64 {
        self.next_seq
    }

    /// Writes one line: scrubs the record of declared secrets, reads the clock for `t`, takes the
    /// next `seq`, and renders exactly one JSON line, which it holds to spec §1.5 before it
    /// returns it. The first line of a run takes `seq` 0 whatever it is (see the module's order
    /// of calls).
    ///
    /// A record the writer refuses takes no `seq` and writes nothing, so the sequence has no gap.
    ///
    /// # Errors
    ///
    /// [`Refusal::EventCarriesSecret`] when a tool's record is named by a declared secret;
    /// [`Refusal::Unrepresentable`] for a number that cannot be written exactly;
    /// [`Refusal::Invalid`] for a line that would break a rule of spec §1.5 (an integer field
    /// out of range or not written as an integer, a repeated name, a forbidden `null`);
    /// [`Refusal::TooDeep`] for a record nested beyond what the core writes;
    /// [`Refusal::ClockOutOfRange`] when the clock's reading is not a time a line can hold.
    pub fn line<C: Clock + ?Sized>(
        &mut self,
        clock: &mut C,
        record: &Record,
        scrub: &Scrub<'_>,
    ) -> Result<Line, Refusal> {
        self.line_checked(clock, record, scrub, &Check::NONE)
    }

    /// [`LineWriter::line`], holding a tool's record the scrub changed to the schema document the
    /// writer holds for its pair (spec §5.3, [`Check`]). When redaction made it invalid, or the
    /// document cannot be evaluated, nothing is written, no `seq` is taken, and the refusal is
    /// [`Refusal::Withheld`]. A record the scrub did not change, a pair with no document and a
    /// writer-built record are written as `line` writes them.
    ///
    /// # Errors
    ///
    /// Those of [`LineWriter::line`], and [`Refusal::Withheld`].
    pub fn line_checked<C: Clock + ?Sized>(
        &mut self,
        clock: &mut C,
        record: &Record,
        scrub: &Scrub<'_>,
        check: &Check<'_>,
    ) -> Result<Line, Refusal> {
        self.refused_at.clear();
        if matches!(scrub, Scrub::Tool) && self.secrets.occurs_in(record.event()) {
            return Err(Refusal::EventCarriesSecret);
        }
        // A record's verbatim positions were decided by whoever built it, possibly for another
        // writer: this writer honours one only if its own secrets are absent from the text there
        // outside a marker. Any other position is scrubbed like the rest.
        let whole = Value::Object(record.body().clone());
        let places: Vec<String> = record
            .verbatim_places()
            .iter()
            .filter(|place| match whole.pointer(place) {
                Some(Value::String(text)) => !occurs_outside_markers(&self.secrets, text),
                _ => true,
            })
            .cloned()
            .collect();
        let (body, found) = scrub_body_pointers_at(record.body(), &self.secrets, scrub, &places)?;
        check_publishable(&self.secrets, &found)?;
        let scrubbed_found: Vec<ScrubbedPointer> = found
            .iter()
            .map(|p| ScrubbedPointer::from_found(p, &self.secrets))
            .collect();
        let mut redacted_at: Vec<String> = found.into_iter().map(Pointer::into_text).collect();
        // Places the record's builder redacted before the writer saw it are redactions of this
        // line too, though the scrub found only a marker there.
        for place in record.redacted_places() {
            if !redacted_at.contains(place) {
                redacted_at.push(place.clone());
            }
        }
        let t = line_time(clock.wall())?;
        let seq = self.next_seq;
        if matches!(scrub, Scrub::Tool) && check.document.is_some() && !redacted_at.is_empty() {
            let mut head = Map::new();
            head.insert(
                String::from("event"),
                Value::String(String::from(record.event())),
            );
            head.insert(String::from("t"), Value::from(t));
            head.insert(String::from("seq"), Value::from(seq));
            head.insert(
                String::from("run"),
                Value::String(String::from(self.run.as_str())),
            );
            let mut stamp = Map::new();
            stamp.insert(
                String::from("id"),
                Value::String(String::from(record.schema_id())),
            );
            stamp.insert(
                String::from("version"),
                Value::String(String::from(record.schema_version())),
            );
            head.insert(String::from("_schema"), Value::Object(stamp));
            judge(
                &self.secrets,
                check,
                record.body(),
                &body,
                &head,
                &scrubbed_found,
                (record.schema_id(), record.schema_version()),
            )
            .map_err(Refusal::Withheld)?;
        }
        let mut stamp = Map::new();
        stamp.insert(
            String::from("id"),
            Value::String(String::from(record.schema_id())),
        );
        stamp.insert(
            String::from("version"),
            Value::String(String::from(record.schema_version())),
        );
        let parts = LineParts {
            event: record.event(),
            t,
            seq,
            run: self.run.as_str(),
            order: record.order(),
        };
        let text = match render_line(
            &parts,
            &body,
            &Value::Object(stamp),
            shape_for(record.schema_id(), record.schema_version()),
        ) {
            Ok(text) => text,
            Err(Refusal::Unrepresentable { tokens, .. }) => {
                return Err(self.name_unrepresentable(record, tokens));
            }
            Err(other) => return Err(other),
        };
        if let Err(refusal) = check_line(&text) {
            self.refused_at = violations_of(&text);
            return Err(refusal);
        }
        self.next_seq += 1;
        Ok(Line {
            text,
            seq,
            t,
            redacted_at,
        })
    }

    /// The refusal for numbers that cannot be written: each named as the source text spelt it
    /// when the record came from text, and left out, counted, when it is a secret or holds one.
    fn name_unrepresentable(&self, record: &Record, held: Vec<String>) -> Refusal {
        let norm = |t: &str| t.replace('E', "e").replace("e+", "e");
        let mut sources: Vec<Option<&String>> = record.unrepresentable().iter().map(Some).collect();
        let mut tokens = Vec::new();
        let mut withheld = 0;
        for token in held {
            let spelt = sources
                .iter_mut()
                .find(|s| s.is_some_and(|s| norm(s) == norm(&token)))
                .and_then(Option::take)
                .map_or(token, Clone::clone);
            if self.secrets.occurs_in(&spelt) || self.secrets.is_number(&spelt) {
                withheld += 1;
            } else {
                tokens.push(spelt);
            }
        }
        Refusal::Unrepresentable { tokens, withheld }
    }
}
