//! This module owns how a JSON number is held and written: the rules the numeric corpus
//! (`conformance/numbers`) pins, decided from the token as it was written.
//!
//! - An **integer-valued** number is written as plain digits however it was spelt: `5.0`, `5e0`
//!   and `1e3` are `5`, `5` and `1000`, `-0` is `0`, and `9007199254740993.0` is
//!   `9007199254740993`. Beyond 2^53-1 it is still the integer it states, never a double's
//!   rounding of it.
//! - A number that is **not an integer** is held only when its decimal value equals that of its
//!   standard JSON serialisation (what `JSON.stringify` writes for the double it rounds to), and
//!   is written as that serialisation. `0.1`, `0.10` and `1e-1` are one value and are written
//!   `0.1`; `0.10000000000000001` rounds to the same double and states another decimal, so it
//!   cannot be held, and neither can `1e-400`, which underflows to zero.
//! - An integer of more than [`MAX_EXACT_DIGITS`] digits cannot be held. That is this
//!   implementation's limit, not a property of JSON, and it is the corpus's.
//!
//! Nothing here allocates in proportion to a number's magnitude: `1e1000000000` is classified
//! from its digits and its exponent, found to be past the cap, and never built.

pub(crate) use crate::number::value_key;
pub use crate::number::{
    MAX_EXACT_DIGITS, SAFE_INTEGER_MAX, Unrepresentable, render, unrepresentable_in,
};
