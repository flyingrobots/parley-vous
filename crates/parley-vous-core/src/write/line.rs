//! This module owns a run's identity and its lines: the run id, the single sequence, the clock
//! reading each line carries, and the line itself (spec §1.3, §2.1).

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use crate::port::{Clock, Randomness, UnixMillis};
use crate::write::check::{check_line, violations_of};
use crate::write::copies::Copies;
use crate::write::record::Record;
use crate::write::refusal::{Refusal, Violation};
use crate::write::render::{LineParts, render_line};
use crate::write::scrub::{
    Pointer, Scrub, check_publishable, scrub_body_pointers_at, scrub_body_pointers_with_context,
};
use crate::write::secrets::SecretSet;
use crate::write::shape::{escape, shape_for};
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
///
/// **It is never the placeholder** ([`PLACEHOLDER_RUN_ID`]), which is no run's id (spec §3.2):
/// [`RunId::generate`] never gives it (the one draw that would spell it, time 0 and a random
/// part of zeros, takes the next id, `…0001`, so ids still sort by time) and [`RunId::parse`]
/// refuses it, so nothing that takes a
/// `RunId` (placement, a [`LineWriter`], the bootstrap line) can be handed it. The one line that
/// names the placeholder is written by a [`LineWriter`] the core builds for that line alone, with no
/// `RunId` (flyingrobots/parley-vous#362).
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
        // Time 0 and a random part of zeros would spell the placeholder, which is no run's id:
        // that one draw takes the next id instead. Every other draw is the id it spells.
        if id == PLACEHOLDER_RUN_ID {
            return Self(id).successor();
        }
        Self(id)
    }

    /// `text` as a run id when it has the shape [`RunId::generate`] gives one: a ULID, 26
    /// characters of Crockford base32 in upper case, the first at most `7` (a 48-bit time).
    /// Anything else, a `/`, a `.` or a NUL among them, is `None`, so a run id is always a safe
    /// name for a file; and so is the placeholder, which has that shape and is no run's id.
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        let shaped = bytes.len() == 26
            && bytes.iter().all(|b| CROCKFORD.contains(b))
            && bytes.first().is_some_and(|b| *b <= b'7');
        (shaped && text != PLACEHOLDER_RUN_ID).then(|| Self(String::from(text)))
    }

    /// The next id in a ULID's monotonic order: the same time, the random part plus one (it wraps
    /// to all zeros past its largest value, and the time is never touched). A start whose
    /// candidates were all used up takes its failure line's id from here when its randomness
    /// gives nothing new.
    #[must_use]
    pub(crate) fn successor(&self) -> Self {
        let mut bytes = self.0.clone().into_bytes();
        loop {
            for slot in bytes.iter_mut().skip(10).rev() {
                let digit = CROCKFORD.iter().position(|b| b == slot).unwrap_or(0);
                if digit + 1 < CROCKFORD.len() {
                    *slot = CROCKFORD.get(digit + 1).copied().unwrap_or(b'0');
                    break;
                }
                *slot = b'0';
            }
            // A parsed id of time 0 can wrap to the placeholder, which is no run's id: one more
            // step leaves it.
            if bytes != PLACEHOLDER_RUN_ID.as_bytes() {
                break;
            }
        }
        Self(String::from_utf8(bytes).unwrap_or_else(|_| self.0.clone()))
    }

    /// The id as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One line the writer wrote: its text, and what it took to write it.
#[derive(Debug, Clone)]
pub struct Line {
    /// For projecting the receipt copy. This private routing metadata is outside line equality.
    pub(crate) projection_context: crate::write::ProjectionContext,
    text: String,
    seq: u64,
    t: u64,
    redacted_at: Vec<String>,
}

impl PartialEq for Line {
    fn eq(&self, other: &Self) -> bool {
        (self.text.as_str(), self.seq, self.t, &self.redacted_at)
            == (other.text.as_str(), other.seq, other.t, &other.redacted_at)
    }
}

impl Eq for Line {}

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
    named: Named,
    next_seq: u64,
    secrets: SecretSet,
    producer: crate::messages::Producer,
    /// Every place the last refused line broke its schema, as JSON Pointers (spec §5.3).
    refused_at: Vec<String>,
}

/// Whom a writer's lines name in `run`.
#[derive(Debug)]
enum Named {
    /// A run.
    Run(RunId),
    /// The placeholder, for the one `startup.failed` line of a run for which no run id free of a
    /// declared secret could be chosen (spec §3.2).
    SecretPlaceholder,
}

impl Named {
    fn text(&self) -> &str {
        match self {
            Self::Run(run) => run.as_str(),
            Self::SecretPlaceholder => PLACEHOLDER_RUN_ID,
        }
    }
}

impl LineWriter {
    /// A writer for the run `run`, whose first line is `seq` 0, that scrubs `secrets`.
    pub fn new(run: RunId, secrets: SecretSet) -> Self {
        Self::naming(Named::Run(run), secrets)
    }

    /// The writer of the one `startup.failed` line of a run for which no run id free of a
    /// declared secret could be chosen: its line names [`PLACEHOLDER_RUN_ID`] (spec §3.2). The
    /// only way to name the placeholder, and only `reserve_run` builds one, on that path alone.
    pub(crate) fn for_secret_placeholder(secrets: SecretSet) -> Self {
        Self::naming(Named::SecretPlaceholder, secrets)
    }

    fn naming(named: Named, secrets: SecretSet) -> Self {
        Self {
            named,
            next_seq: 0,
            secrets,
            producer: placeholder_producer(),
            refused_at: Vec::new(),
        }
    }

    /// The producer metadata carried on every emitted line's §1.3 envelope.
    pub fn producer(&self) -> &crate::messages::Producer {
        &self.producer
    }

    /// Set the producer metadata carried on every emitted line's §1.3 envelope.
    pub fn set_producer(&mut self, mut producer: crate::messages::Producer) {
        producer.tool = self.scrubbed(&producer.tool);
        producer.v = self.scrubbed(&producer.v);
        producer.hostname = self.scrubbed(&producer.hostname);
        producer.instance = producer.instance.as_deref().map(|s| self.scrubbed(s));
        self.producer = producer;
    }

    /// Return this writer with its `producer` metadata set.
    #[must_use]
    pub fn with_producer(mut self, producer: crate::messages::Producer) -> Self {
        self.set_producer(producer);
        self
    }

    /// Replace `producer` without re-scrubbing (for retries preserving an already-scrubbed value).
    #[must_use]
    pub(crate) fn with_producer_prescrubbed(mut self, producer: crate::messages::Producer) -> Self {
        self.producer = producer;
        self
    }

    /// The `run` its lines carry: the run id's text, or the placeholder.
    pub fn id(&self) -> &str {
        self.named.text()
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

    /// The run's identity: `None` only for the writer of a `startup.failed` line that names the
    /// placeholder, which is no run's ([`LineWriter::id`] gives the text either way).
    pub fn run(&self) -> Option<&RunId> {
        match &self.named {
            Named::Run(run) => Some(run),
            Named::SecretPlaceholder => None,
        }
    }

    /// The `seq` the next line will take.
    pub fn next_seq(&self) -> u64 {
        self.next_seq
    }

    /// Gives back every `seq` from `seq` on, for lines built and staged that no sink will ever
    /// receive (the history stream's opening line, when the head after it is refused). A `seq`
    /// any sink was handed must never be given back: one event, one `seq`. Nothing happens
    /// unless `seq` is at most the next one.
    pub(crate) fn rewind_to(&mut self, seq: u64) {
        if seq <= self.next_seq {
            self.next_seq = seq;
        }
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
    /// writer-built record are written as `line` writes them, with one exception: the members
    /// [`Check::receipt_only`] names are the receipt's own and are always scrubbed as a tool's
    /// text, even under [`Scrub::Writer`], so a writer-built record whose receipt member the
    /// scrub changed is held to the document too, against its builder's members as scrubbed and
    /// its receipt members as handed over. It is then withheld in either of two cases: that
    /// replacement made either copy invalid ([`Withheld::Conflict`](crate::write::Withheld::Conflict)), or either copy cannot be
    /// evaluated against the document ([`Withheld::Unchecked`](crate::write::Withheld::Unchecked)), even when the replacement
    /// introduced no violation. The line returned is the receipt's copy (the whole record).
    ///
    /// # Errors
    ///
    /// Those of [`LineWriter::line`], and [`Refusal::Withheld`]: for a tool's record the scrub
    /// changed, and for a writer-built record whose `receipt_only` member the scrub changed.
    pub fn line_checked<C: Clock + ?Sized>(
        &mut self,
        clock: &mut C,
        record: &Record,
        scrub: &Scrub<'_>,
        check: &Check<'_>,
    ) -> Result<Line, Refusal> {
        self.copies_checked(clock, record, scrub, check, Wanted::StreamAndReceipt, &[])
            .map(Copies::into_receipt)
    }

    /// The record's verbatim places this writer honours. They were decided by whoever built the
    /// record, possibly for another writer: one is honoured only if this writer's secrets are
    /// absent from the text there outside a marker. Any other position is scrubbed like the rest.
    fn honoured_places(&self, record: &Record) -> Vec<String> {
        let whole = Value::Object(record.body().clone());
        record
            .verbatim_places()
            .iter()
            .filter(|place| match whole.pointer(place) {
                Some(Value::String(text)) => !occurs_outside_markers(&self.secrets, text),
                _ => true,
            })
            .cloned()
            .collect()
    }

    /// The envelope a line of `record` at `t` and `seq` carries, for checking a copy as a whole
    /// line, as a reader would.
    fn envelope_head(&self, record: &Record, t: u64, seq: u64) -> Map<String, Value> {
        let mut head = Map::new();
        head.insert(
            String::from("event"),
            Value::String(String::from(record.event())),
        );
        head.insert(String::from("t"), Value::from(t));
        head.insert(String::from("seq"), Value::from(seq));
        head.insert(
            String::from("run"),
            Value::String(String::from(self.named.text())),
        );
        head.insert(String::from("producer"), producer_value(&self.producer));
        head.insert(String::from("_schema"), stamp_of(record));
        head
    }

    /// One event as the copies its sinks receive, with one `seq` and one `t`: the receipt's, the
    /// whole record, and, when `check.receipt_only` names members the record has and `wanted`
    /// asks for it, the stream's, the record without them (spec §1.3). The record is scrubbed
    /// once, so a member holds the same text in both copies.
    ///
    /// The members `check.receipt_only` names are the receipt's own, never the builder's: they
    /// are always scrubbed as a tool's text (strings, scalars and names, with no verbatim place
    /// and none of the writer's own positions), whatever `scrub` says of the rest, so a secret in
    /// one is replaced and recorded wherever it sits. Each copy is held to the schema document
    /// (§5.3: a tool's record when the scrub changed it, a writer-built one when the scrub changed
    /// a receipt member, judged against what the builder handed over) and to §1.5: when either
    /// fails, neither is returned and no `seq` is taken.
    ///
    /// # Errors
    ///
    /// Those of [`LineWriter::line_checked`], for either copy.
    #[allow(
        clippy::too_many_lines,
        reason = "keeps receipt and stream line rendering synchronized"
    )]
    pub(crate) fn copies_checked<C: Clock + ?Sized>(
        &mut self,
        clock: &mut C,
        record: &Record,
        scrub: &Scrub<'_>,
        check: &Check<'_>,
        wanted: Wanted,
        inexact: &[String],
    ) -> Result<Copies, Refusal> {
        self.refused_at.clear();
        if matches!(scrub, Scrub::Tool) && self.secrets.occurs_in(record.event()) {
            return Err(Refusal::EventCarriesSecret);
        }
        let projection_context =
            crate::write::ProjectionContext::for_line(record, scrub, check.receipt_only);
        let parts_scrubbed = self.scrub_parts(record, scrub, check, wanted, projection_context)?;
        let Scrubbed {
            body,
            found,
            own,
            receipt_found,
            before,
        } = parts_scrubbed;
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
        // With no stream copy, the receipt's is the only one to hold to the document.
        let judged = Check {
            document: check.document,
            receipt_only: match wanted {
                Wanted::StreamAndReceipt | Wanted::WithCapturedTrace => check.receipt_only,
                Wanted::ReceiptAlone => &[],
            },
        };
        let changed = match scrub {
            Scrub::Tool => !redacted_at.is_empty(),
            Scrub::Writer { .. } => !receipt_found.is_empty(),
        };
        if check.document.is_some() && changed {
            let (original, redacted) = match &before {
                Some(before) => (before, &receipt_found),
                None => (record.body(), &scrubbed_found),
            };
            judge(
                &self.secrets,
                (&judged, inexact),
                original,
                &body,
                &self.envelope_head(record, t, seq),
                redacted,
                (record.schema_id(), record.schema_version()),
            )
            .map_err(Refusal::Withheld)?;
        }
        let parts = LineParts {
            event: record.event(),
            t,
            seq,
            run: self.named.text(),
            producer: &self.producer,
            order: record.order(),
            nested_order: record.nested_order(),
            source_member_order: record.source_member_order,
        };
        let text = render_checked(&self.secrets, &mut self.refused_at, record, &parts, &body)?;
        let stream = if own.is_empty() || matches!(wanted, Wanted::ReceiptAlone) {
            None
        } else {
            let mut stream_body = body.clone();
            for name in &own {
                stream_body.shift_remove(name);
            }
            let text = render_checked(
                &self.secrets,
                &mut self.refused_at,
                record,
                &parts,
                &stream_body,
            )?;
            Some(Line {
                projection_context,
                text,
                seq,
                t,
                redacted_at: redacted_at
                    .iter()
                    .filter(|place| !own.iter().any(|name| under_member(place, name)))
                    .cloned()
                    .collect(),
            })
        };
        self.next_seq += 1;
        Ok(Copies {
            receipt: Line {
                projection_context,
                text,
                seq,
                t,
                redacted_at,
            },
            stream,
        })
    }

    /// `record`'s body scrubbed: the builder's members as `scrub` says, honouring the verbatim
    /// places this writer accepts, and the receipt's own members (`check.receipt_only`, those the
    /// record has) always as a tool's text.
    fn scrub_parts(
        &self,
        record: &Record,
        scrub: &Scrub<'_>,
        check: &Check<'_>,
        wanted: Wanted,
        projection_context: crate::write::ProjectionContext,
    ) -> Result<Scrubbed, Refusal> {
        let places = self.honoured_places(record);
        let is_own = |name: &str| check.receipt_only.contains(&name);
        if !record.body().keys().any(|name| is_own(name)) {
            let (body, found) = scrub_body_pointers_with_context(
                record.body(),
                &self.secrets,
                scrub,
                &places,
                projection_context,
            )?;
            check_publishable(&self.secrets, &found)?;
            return Ok(Scrubbed {
                body,
                found,
                own: Vec::new(),
                receipt_found: Vec::new(),
                before: None,
            });
        }
        let (mut builders, mut receipts) = (Map::new(), Map::new());
        for (name, member) in record.body() {
            let part = if is_own(name) {
                &mut receipts
            } else {
                &mut builders
            };
            part.insert(name.clone(), member.clone());
        }
        let (mut body, mut found) = scrub_body_pointers_with_context(
            &builders,
            &self.secrets,
            scrub,
            &places,
            projection_context,
        )?;
        // Only the core can supply this trace object. Its string is untrusted, while the fixed
        // detail and stack/traceback keys remain writer-owned. Caller extras always use Tool.
        let receipt_scrub = if wanted == Wanted::WithCapturedTrace {
            scrub
        } else {
            &Scrub::Tool
        };
        let (theirs, their_found) =
            scrub_body_pointers_at(&receipts, &self.secrets, receipt_scrub, &[])?;
        // A writer-built record is judged against its builder's members as scrubbed and the
        // receipt's as handed over, so only what the receipt's scrub changed can withhold it.
        let before = match scrub {
            Scrub::Tool => None,
            Scrub::Writer { .. } => {
                let mut before = body.clone();
                before.extend(receipts);
                Some(before)
            }
        };
        let own: Vec<String> = theirs.keys().cloned().collect();
        for (name, member) in theirs {
            if body.insert(name, member).is_some() {
                return Err(Refusal::Invalid(Violation::RepeatedName));
            }
        }
        let receipt_found: Vec<ScrubbedPointer> = their_found
            .iter()
            .map(|p| ScrubbedPointer::from_found(p, &self.secrets))
            .collect();
        found.extend(their_found);
        check_publishable(&self.secrets, &found)?;
        Ok(Scrubbed {
            body,
            found,
            own,
            receipt_found,
            before,
        })
    }
}

/// The text the writer gives `record` as a line at `t`, `seq` and `run`, without its newline, when
/// the run declares no secret, so its scrub changes nothing: the envelope, the body in the order
/// [`Record::ordered`] and the map give it, then `_schema`, each number as the line holds it. A
/// reader measures a line it is about to write by this, before the writer takes a `seq` (a
/// digest's byte bound, spec §9), so the size measured is the size written.
///
/// The text is held to spec §1.5 as the writer holds every line it writes ([`check_line`]), so a
/// line the writer would refuse (a `seq` or `t` out of range among them) is refused here too.
///
/// # Errors
///
/// [`Refusal::Unrepresentable`] for a number that cannot be written exactly,
/// [`Refusal::TooDeep`] for a record nested beyond [`MAX_DEPTH`](super::MAX_DEPTH), and every
/// refusal of [`check_line`].
pub(crate) fn render_record_with_producer(
    record: &Record,
    t: u64,
    seq: u64,
    run: &str,
    producer: &crate::messages::Producer,
) -> Result<String, Refusal> {
    let text = render_record_unchecked_with_producer(record, t, seq, run, producer)?;
    check_line(&text)?;
    Ok(text)
}

/// [`render_record_with_producer`] without the final check of spec §1.5: the same text, for measuring the
/// length of candidate lines that differ from a checked one only in how many records they name.
///
/// # Errors
///
/// [`Refusal::Unrepresentable`] and [`Refusal::TooDeep`], as [`render_record_with_producer`].
pub(crate) fn render_record_unchecked_with_producer(
    record: &Record,
    t: u64,
    seq: u64,
    run: &str,
    producer: &crate::messages::Producer,
) -> Result<String, Refusal> {
    let parts = LineParts {
        event: record.event(),
        t,
        seq,
        run,
        producer,
        order: record.order(),
        nested_order: record.nested_order(),
        source_member_order: record.source_member_order,
    };
    render_line(
        &parts,
        record.body(),
        &stamp_of(record),
        shape_for(record.schema_id(), record.schema_version()),
    )
}

/// The record's `_schema` stamp: its `id` and `version`.
fn producer_value(producer: &crate::messages::Producer) -> Value {
    let mut map = Map::new();
    map.insert(String::from("tool"), Value::String(producer.tool.clone()));
    map.insert(String::from("v"), Value::String(producer.v.clone()));
    map.insert(
        String::from("hostname"),
        Value::String(producer.hostname.clone()),
    );
    if let Some(pid) = producer.pid {
        map.insert(String::from("pid"), Value::from(pid));
    }
    if let Some(instance) = &producer.instance {
        map.insert(String::from("instance"), Value::String(instance.clone()));
    }
    Value::Object(map)
}

pub(crate) fn placeholder_producer() -> crate::messages::Producer {
    crate::messages::Producer {
        tool: String::from("unknown"),
        v: String::from("0.0.0"),
        hostname: String::from("unknown"),
        pid: None,
        instance: None,
    }
}

fn stamp_of(record: &Record) -> Value {
    let mut stamp = Map::new();
    stamp.insert(
        String::from("id"),
        Value::String(String::from(record.schema_id())),
    );
    stamp.insert(
        String::from("version"),
        Value::String(String::from(record.schema_version())),
    );
    Value::Object(stamp)
}

/// Which copies of an event to render.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Wanted {
    /// The receipt's and, when the receipt has members of its own, the stream's.
    StreamAndReceipt,
    /// Only the receipt carries the core-built exception trace.
    WithCapturedTrace,
    /// The receipt's alone: the event goes to no stream.
    ReceiptAlone,
}

/// A record's body as scrubbed for its copies.
struct Scrubbed {
    /// The whole body, scrubbed.
    body: Map<String, Value>,
    /// Every place a secret was replaced, the receipt's members' included.
    found: Vec<Pointer>,
    /// The receipt's own members, by the names the scrub gave them.
    own: Vec<String>,
    /// The places a secret was replaced in the receipt's own members.
    receipt_found: Vec<ScrubbedPointer>,
    /// For a writer-built record with members of the receipt's own: the builder's members as
    /// scrubbed and the receipt's as handed over, what the record is judged against.
    before: Option<Map<String, Value>>,
}

/// Whether the JSON Pointer `place` is the top-level member `name` or inside it.
fn under_member(place: &str, name: &str) -> bool {
    let member = alloc::format!("/{}", escape(name));
    place
        .strip_prefix(member.as_str())
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// The text of a line of `record` with `body`, held to spec §1.5. A number that cannot be
/// written is named as `record`'s source spelt it; a broken rule leaves its places in
/// `refused_at`.
fn render_checked(
    secrets: &SecretSet,
    refused_at: &mut Vec<String>,
    record: &Record,
    parts: &LineParts<'_>,
    body: &Map<String, Value>,
) -> Result<String, Refusal> {
    let text = match render_line(
        parts,
        body,
        &stamp_of(record),
        shape_for(record.schema_id(), record.schema_version()),
    ) {
        Ok(text) => text,
        Err(Refusal::Unrepresentable { tokens, .. }) => {
            return Err(name_unrepresentable(secrets, record, tokens));
        }
        Err(other) => return Err(other),
    };
    if let Err(refusal) = check_line(&text) {
        *refused_at = violations_of(&text);
        return Err(refusal);
    }
    Ok(text)
}

/// The refusal for numbers that cannot be written: each named as the source text spelt it
/// when the record came from text, and left out, counted, when it is a secret or holds one.
fn name_unrepresentable(secrets: &SecretSet, record: &Record, held: Vec<String>) -> Refusal {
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
        if secrets.occurs_in(&spelt) || secrets.is_number(&spelt) {
            withheld += 1;
        } else {
            tokens.push(spelt);
        }
    }
    Refusal::Unrepresentable { tokens, withheld }
}
