//! This module owns one event written as two copies: the stream's and the receipt's, which may
//! carry members the stream's omits (`receiptExtra`, spec §1.3).
//!
//! Spec §1.3: a line written to more than one place is one event, with the same `seq`, `t` and
//! `event` in every copy; a copy may carry fields another omits, and the copies agree on every
//! field they share. So the receipt's extra members are taken in four steps, before the clock is
//! read and before a `seq` is taken, so that a refusal writes nothing and leaves no gap:
//!
//! 1. A member the writer owns (`t`, `seq`, `run`, `_schema`) is refused
//!    ([`Refusal::OwnedMember`]), and so is an extra nested beyond [`MAX_DEPTH`].
//! 2. A member the record also carries (`event` included) must hold an equal JSON value, by
//!    [`values_equal`]: objects whatever their order, numbers by value, arrays in order. One that
//!    does not is [`Refusal::CopiesDisagree`]. Values are compared **as the tool handed them
//!    over**, before any scrub: two values that differ only where a secret is replaced are two
//!    values, and refused.
//! 3. An equal shared member is the record's: it is written once, from the record, so the copies
//!    agree on it byte for byte.
//! 4. The rest are the receipt's own. They are scrubbed in the same pass as the record, so a
//!    pointer to a replacement names its place in the receipt's copy, and the stream's copy is
//!    the scrubbed record without them ([`LineWriter::copies`]). Both copies are held to the
//!    schema document the writer holds for the pair (spec §5.3) and to §1.5; neither is written
//!    when either fails.
//!
//! **The receipt's own members are always a tool's text** (fail safe; the coordinator's ruling on
//! flyingrobots/parley-vous#349, option B). Under [`Scrub::Writer`] the writer's exemptions (the
//! `verbatim` members, the record's verbatim places, its own fixed positions such as `/name` and
//! `/code`, and its numbers, booleans and names) are for the members the record's builder
//! supplied, never for the receipt's: those are scrubbed as [`Scrub::Tool`] scrubs, wherever they
//! sit, and each replacement is recorded. A writer-built record whose receipt member's
//! replacement breaks the schema document is withheld, as a tool's record is; it is judged
//! against its builder's members as scrubbed and the receipt's as handed over. The pointer checks
//! are the line writer's, unchanged.

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value};

use crate::port::Clock;
use crate::schema::values_equal;
use crate::write::line::{Line, LineWriter, Wanted};
use crate::write::record::{Record, nests_beyond};
use crate::write::refusal::Refusal;
use crate::write::render::MAX_DEPTH;
use crate::write::scrub::Scrub;
use crate::write::secrets::SecretSet;
use crate::write::shape::escape;
use crate::write::withhold::{Check, ScrubbedPointer};

/// The members of a receipt's copy the writer owns: a tool never supplies one.
const OWNED: [&str; 5] = ["t", "seq", "run", "_schema", "producer"];

/// The copies of one event: one `seq`, one `t`, one `event`, and the receipt's copy carrying the
/// members only it has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Copies {
    /// The whole record, as the receipt takes it.
    pub(crate) receipt: Line,
    /// The record without the receipt's own members, when it has any; otherwise the copies are
    /// the same line.
    pub(crate) stream: Option<Line>,
}

impl Copies {
    /// The stream's copy: the record without the members only the receipt carries. Its
    /// [`Line::redacted_at`] names only the replacements it holds.
    pub fn stream(&self) -> &Line {
        self.stream.as_ref().unwrap_or(&self.receipt)
    }

    /// The receipt's copy: the whole record. Its [`Line::redacted_at`] names every replacement in
    /// the event, each a place in this copy, for the `redaction` events that follow it (§5.3).
    pub fn receipt(&self) -> &Line {
        &self.receipt
    }

    /// Whether the receipt's copy carries members the stream's does not, so the two differ.
    pub fn differ(&self) -> bool {
        self.stream.is_some()
    }

    pub(crate) fn into_receipt(self) -> Line {
        self.receipt
    }
}

impl LineWriter {
    /// Writes one event as two copies, the stream's and the receipt's, with one `seq` and one `t`
    /// (spec §1.3): `receipt_extra` holds the members only the receipt's copy carries, besides
    /// any it shares with `record`, which must be equal (see the module's steps). The receipt's
    /// copy is `record` with them, the stream's is `record` as it is, both scrubbed as
    /// [`LineWriter::line`] scrubs, and each held to `document`, the schema document the writer
    /// holds for the record's pair, as [`LineWriter::line_checked`] holds a line.
    ///
    /// With no member of its own in `receipt_extra`, the copies are one line. Whatever `scrub`
    /// says, the receipt's own members are scrubbed as a tool's text, with none of the writer's
    /// exemptions (see the module).
    ///
    /// # Errors
    ///
    /// [`Refusal::OwnedMember`] for `t`, `seq`, `run` or `_schema` in `receipt_extra`;
    /// [`Refusal::CopiesDisagree`] for a shared member with another value; [`Refusal::TooDeep`]
    /// for an extra nested beyond [`MAX_DEPTH`]; and those of [`LineWriter::line_checked`], for
    /// either copy. A refusal takes no `seq`.
    pub fn copies<C: Clock + ?Sized>(
        &mut self,
        clock: &mut C,
        record: &Record,
        receipt_extra: &Map<String, Value>,
        scrub: &Scrub<'_>,
        document: Option<&Value>,
    ) -> Result<Copies, Refusal> {
        let (whole, own) = with_receipt_extra(record, receipt_extra, self.secrets())?;
        let own: Vec<&str> = own.iter().map(String::as_str).collect();
        let check = Check {
            document,
            receipt_only: &own,
        };
        self.copies_checked(clock, &whole, scrub, &check, Wanted::StreamAndReceipt, &[])
    }
}

/// `record` with the members of `receipt_extra` it lacks, and their names: the receipt's copy
/// before the scrub (steps 1 to 3 of the module). `secrets` scrub the name of a member a
/// refusal names.
///
/// # Errors
///
/// [`Refusal::TooDeep`], [`Refusal::OwnedMember`] and [`Refusal::CopiesDisagree`], as
/// [`LineWriter::copies`] says.
pub(crate) fn with_receipt_extra(
    record: &Record,
    receipt_extra: &Map<String, Value>,
    secrets: &SecretSet,
) -> Result<(Record, Vec<String>), Refusal> {
    // Measured before anything is cloned or compared: both walk by recursion.
    if nests_beyond(receipt_extra, MAX_DEPTH) {
        return Err(Refusal::TooDeep);
    }
    if let Some(owned) = OWNED.iter().find(|name| receipt_extra.contains_key(**name)) {
        return Err(Refusal::OwnedMember {
            name: String::from(*owned),
        });
    }
    let disagree = |name: &str| Refusal::CopiesDisagree {
        at: ScrubbedPointer::new(&alloc::format!("/{}", escape(name)), secrets),
    };
    let event = Value::String(String::from(record.event()));
    let mut whole = record.clone();
    let mut own = Vec::new();
    for (name, value) in receipt_extra {
        let shared = if name == "event" {
            Some(&event)
        } else {
            record.body().get(name)
        };
        match shared {
            Some(mine) if values_equal(mine, value) => {}
            Some(_) => return Err(disagree(name)),
            None => {
                whole.insert_member(name.clone(), value.clone());
                own.push(name.clone());
            }
        }
    }
    Ok((whole, own))
}
