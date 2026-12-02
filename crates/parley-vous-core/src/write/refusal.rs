//! This module owns what the writer refuses to write, and why.
//!
//! A refusal never carries a value from the record, only where it was and what kind of fault it
//! was: the record may hold a declared secret, and a diagnostic that quoted it would write the
//! secret out (spec §5.3). The one exception is a number that cannot be held, which is named as
//! it was written: it is numeric text, scrubbed like any other value before it was judged.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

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
    /// The record holds a number that cannot be written exactly (see `number`): each is named as
    /// written, in document order.
    Unrepresentable {
        /// The numbers, as written.
        tokens: Vec<String>,
    },
    /// The line would break a rule of spec §1.5, which a writer must not write.
    Invalid(Violation),
    /// The record carries `name`, which the writer owns (`t`, `seq`, `run` and `_schema`, spec §1.3).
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
    /// The record nests deeper than the core writes (`write::MAX_DEPTH` levels).
    TooDeep,
    /// The text of a record is not JSON this core reads: not JSON, a lone surrogate, nesting
    /// beyond what it reads, or a key the core's number representation reserves.
    Unreadable(String),
}

impl fmt::Display for IntegerFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Fraction => "written with a fraction",
            Self::Exponent => "written with an exponent",
            Self::NegativeZero => "written as negative zero",
            Self::OutOfRange => "outside the range of its field",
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
            Self::Unrepresentable { tokens } => write!(
                f,
                "the record holds {} number(s) that cannot be written exactly",
                tokens.len()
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
            Self::TooDeep => f.write_str("the record nests deeper than the core writes"),
            Self::Unreadable(why) => write!(f, "the record is not JSON the core reads: {why}"),
        }
    }
}

impl core::error::Error for Refusal {}
