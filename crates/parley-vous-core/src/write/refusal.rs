//! This module owns what the writer refuses to write, and why.
//!
//! A refusal never carries a value from the record, only where it was and what kind of fault it
//! was: the record may hold a declared secret, and a diagnostic that quoted it would write the
//! secret out (spec §5.3). The one exception is a number that cannot be held, which is named as
//! it was written, except that a number that is a declared secret, or holds one, is counted and
//! not named ([`Refusal::Unrepresentable`]). The `reading` of [`Refusal::ClockOutOfRange`] is the
//! clock's, not the record's, and is as public as `t` is: it is never scrubbed, and it is named
//! even when a declared secret happens to equal it.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::write::withhold::{ScrubbedPointer, Withheld};

/// How an integer field broke spec §1.5 rule 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntegerFault {
    /// Written with a fraction (`1.0`), however whole its value.
    Fraction,
    /// Written with an exponent (`1e2`), however whole its value.
    Exponent,
    /// Written `-0`, `-0.0` or `-0e0`: zero is written `0`.
    NegativeZero,
    /// A whole number outside the field's range, which is inside -(2^53-1) to 2^53-1.
    OutOfRange,
    /// Not a number at all: a field the schema types as an integer holds something else, as when
    /// a declared secret that equalled the integer was replaced by `[redacted]` (spec §5.3 then
    /// requires the record to be withheld with a structured error and status 4, which the part
    /// that checks a redacted record against its schema builds).
    NotAnInteger,
}

/// A rule of spec §1.5 a line breaks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Violation {
    /// Rule 1: the field at `at` (a JSON Pointer) is not an integer written as one, in range.
    Integer {
        /// The JSON Pointer of the field.
        at: String,
        /// What is wrong with it.
        fault: IntegerFault,
    },
    /// The member at `at` is not the kind of value its schema gives it (a string where it says
    /// boolean), as when redaction replaced a declared secret in a typed field with `[redacted]`.
    /// §5.3 then requires the record to be withheld with a structured error and status 4, which
    /// the part that checks a redacted record against its schema builds.
    Type {
        /// The JSON Pointer of the member.
        at: String,
    },
    /// Rule 2: an object names one member twice, once escapes are read. The name is not kept:
    /// it may be a declared secret.
    RepeatedName,
    /// Rule 3: the member at `at` is `null` where its schema does not allow it.
    Null {
        /// The JSON Pointer of the member.
        at: String,
    },
}

/// Why the writer wrote nothing for a record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The record holds a number that cannot be written exactly (see `number`). Each is named as
    /// written, in document order, unless it is a declared secret or holds one: a number that is
    /// a secret cannot be named, so it is counted in `withheld` instead.
    Unrepresentable {
        /// The numbers, as written, that are not secrets.
        tokens: Vec<String>,
        /// How many were left out of `tokens` because they are secrets.
        withheld: usize,
    },
    /// The line would break a rule of spec §1.5, which a writer must not write.
    Invalid(Violation),
    /// The record carries `name`, which the writer owns: `t`, `seq` or `run` (spec §1.3). The record's
    /// own `_schema` is its stamp and not an owned member; an incomplete one is [`Refusal::NoSchema`].
    /// The members only a receipt's copy carries (`receiptExtra`) carry none of the four, `_schema`
    /// included: the stamp is the record's.
    OwnedMember {
        /// The member.
        name: String,
    },
    /// The record has no `event`, or its `event` is not a non-empty string.
    NoEvent,
    /// The record has no `_schema` of exactly a string `id` and a string `version`.
    NoSchema,
    /// The record's `event` carries a declared secret. The event name is envelope and never
    /// redacted (spec §5.3), so a record whose name is a secret is refused whole.
    EventCarriesSecret,
    /// The clock's reading is not a time a line can hold as `t`: negative, or above 2^53-1. The
    /// core writes `t` exactly as the clock gave it or not at all. The reading is the clock's, not
    /// the record's, so it is safe to name. Nothing is written and no `seq` is taken; the part of
    /// the writer that ends a run (slice 4) treats it as a failed port, exit status 4 (spec §5.4).
    ClockOutOfRange {
        /// What the clock said, in milliseconds since the epoch.
        reading: i64,
    },
    /// The record's event is one the writer owns (`run`, `startup.failed`, `receipt.head`,
    /// `sidecar`, `redaction`, `end`): each has its own method, and a tool's record never takes
    /// its name. Nothing is written and no `seq` is taken.
    ReservedEvent,
    /// A record routed to a stream that is not its own: stderr is for errors and warnings only,
    /// and a result goes to standard output and the receipt, not to the receipt alone
    /// (spec §1.2, §6). Nothing is written and no `seq` is taken.
    WrongRoute,
    /// A call out of order: a line before the head, a second head, or `end` before the head.
    OutOfOrder,
    /// `end` with a status the protocol reserves and the run has not earned: `3` is a startup
    /// failure and no run that bootstrapped has it, `2` is a reported structured error, and `4`
    /// is a failed output, receipt or finalisation, accepted only when the run records a failure
    /// (spec §3.4).
    ReservedStatus,
    /// A JSON Pointer that records where a secret was replaced would itself carry a declared
    /// secret as published: escaped (a member named `token/suffix` is `token~1suffix` in a
    /// pointer, which a secret `token~1suffix` equals) or assembled (a secret `/note` is the pointer
    /// to `note`): an occurrence of a secret that overlaps text the tool chose. An occurrence
    /// inside the writer's own words in a pointer (its member names, separators, indexes) is never
    /// refused. The receipt cannot both record the place and not leak
    /// it, so the record is refused whole: none of it is written and it takes no `seq`.
    ///
    /// From [`Run::emit`](crate::write::Run::emit): a diagnostic that was waiting and was drained
    /// earlier in the same call stays written, in order, and keeps its `seq`, and the withheld
    /// record makes the run end with status 4. From [`Run::write_head`](crate::write::Run::write_head):
    /// nothing is written and the run is unchanged (no status is recorded: no head exists yet), so
    /// the caller builds a corrected head and calls again.
    PointerCarriesSecret,
    /// The run has ended: nothing follows `end`, on any stream, an error included (spec §3.3).
    AfterEnd,
    /// `end` with status 0 after an `error` was reported: a run that reported an error ends 2
    /// (spec §3.4), unless a failure takes precedence: after a recorded sink or port failure the
    /// run still refuses `end(0)`, and `end(2)` closes it with status 4, not 2.
    StatusContradictsError,
    /// The record was built from another supplied-secret state than the one it is written with (a head
    /// built before a credential joined, or before a source supplied a value already known): what was scrubbed
    /// is not what the writer would scrub, so it is not written. Nothing is written and no `seq`
    /// is taken. Rebuild the record with the writer's set.
    SecretsDiffer,
    /// The record was withheld in place of being written: redaction made it invalid under its
    /// declared schema, or the writer holds the schema document and cannot evaluate it (spec
    /// §5.3). No `seq` was taken and nothing was written. The [`Withheld`] builds the structured
    /// error that stands in for it, and the run closes with status 4.
    Withheld(Box<Withheld>),
    /// The receipt's copy of an event would hold another value than the record at a member they
    /// share (`event` included): the copies of one event agree on every field they share (spec
    /// §1.3). `at` names the member, scrubbed. Nothing is written and no `seq` is taken.
    CopiesDisagree {
        /// The shared member, as a JSON Pointer the writer scrubbed.
        at: ScrubbedPointer,
    },
    /// The record nests deeper than the core writes (`write::MAX_DEPTH` levels).
    TooDeep,
    /// The text of a record is not JSON this core reads: not JSON, a lone surrogate, nesting
    /// beyond what it reads, or a key the core's number representation reserves.
    Unreadable(String),
    /// A slot was bound twice in this run (ruling A3, OG-50). The slot's text is not named: it
    /// may be a declared secret. Nothing is written and no `seq` is taken.
    SlotBound,
    /// An output slot or path was empty. Nothing is written and no `seq` is taken.
    EmptyOutputField,
    /// A `triggered_by` run id carries a declared secret. The link cannot be emitted in the clear
    /// or redacted to `[redacted]`, so it is refused whole (RFC 0001 §7).
    TriggeredByCarriesSecret,
    /// The bootstrap line and receipt head disagree on `triggered_by`, or only one carries it
    /// (contracts Table 5, ruling A1, OG-55).
    TriggeredByMismatch,
}

impl fmt::Display for IntegerFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Fraction => "written with a fraction",
            Self::Exponent => "written with an exponent",
            Self::NegativeZero => "written as negative zero",
            Self::OutOfRange => "outside the range of its field",
            Self::NotAnInteger => "not a number",
        })
    }
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Integer { at, fault } => {
                write!(f, "the integer at {at} is {fault} (spec §1.5, rule 1)")
            }
            Self::RepeatedName => {
                f.write_str("an object names one member twice (spec §1.5, rule 2)")
            }
            Self::Type { at } => write!(
                f,
                "the member at {at} is not the kind of value its schema gives it"
            ),
            Self::Null { at } => write!(
                f,
                "the member at {at} is null where its schema forbids it (spec §1.5, rule 3)"
            ),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unrepresentable { tokens, withheld } => write!(
                f,
                "the record holds {} number(s) that cannot be written exactly",
                tokens.len() + withheld
            ),
            Self::Invalid(violation) => violation.fmt(f),
            Self::OwnedMember { name } => {
                write!(f, "a record must not carry {name}; the writer owns it")
            }
            Self::NoEvent => f.write_str("a record needs an event name"),
            Self::NoSchema => f.write_str("a record needs a _schema of an id and a version"),
            Self::EventCarriesSecret => {
                f.write_str("an event name must not carry a declared secret (spec §5.3)")
            }
            Self::ClockOutOfRange { reading } => write!(
                f,
                "the clock read {reading} ms, which a line cannot hold as t (0 to 2^53-1)"
            ),
            Self::WrongRoute => f.write_str("only errors and warnings go to standard error, and a result is not for the receipt alone"),
            Self::ReservedEvent => f.write_str("the event is one the writer owns"),
            Self::OutOfOrder => f.write_str("the run's head must be written once, before any line"),
            Self::ReservedStatus => f.write_str("the status is reserved by spec §3.4"),
            Self::PointerCarriesSecret => f.write_str(
                "the pointer to a replaced value would carry a declared secret",
            ),
            Self::AfterEnd => f.write_str("the run has ended; nothing follows end (spec §3.3)"),
            Self::StatusContradictsError => {
                f.write_str("a run that reported an error cannot end with status 0 (spec §3.4)")
            }
            Self::SecretsDiffer => f.write_str(
                "the record was built from another supplied-secret state than the one it is written with",
            ),
            Self::Withheld(withheld) => withheld.fmt(f),
            Self::CopiesDisagree { at } => write!(
                f,
                "the receipt's copy holds another value than the record at {} (spec §1.3)",
                at.text().unwrap_or("a member whose name cannot be written")
            ),
            Self::TooDeep => f.write_str("the record nests deeper than the core writes"),
            Self::Unreadable(why) => write!(f, "the record is not JSON the core reads: {why}"),
            Self::SlotBound => f.write_str("a slot is bound at most once in a run"),
            Self::EmptyOutputField => f.write_str("an output slot and path must be non-empty"),
            Self::TriggeredByCarriesSecret => {
                f.write_str("triggered_by run id must not carry a declared secret (RFC 0001 §7)")
            }
            Self::TriggeredByMismatch => f.write_str(
                "bootstrap line and receipt head must carry the same triggered_by (OG-55)",
            ),
        }
    }
}

impl core::error::Error for Refusal {}
