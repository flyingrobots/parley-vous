//! The integer fields of the shipped schemas, and the range each may take.

use alloc::string::String;

/// The largest integer a line may state, 2^53-1 (spec §1.5).
pub const MAX_INTEGER: i64 = 9_007_199_254_740_991;

/// Every integer field of every shipped schema: its schema id, version, JSON Pointer (`*` for
/// each item of an array) and range.
pub fn integer_places() -> impl Iterator<Item = (&'static str, &'static str, String, i64, i64)> {
    core::iter::empty()
}
