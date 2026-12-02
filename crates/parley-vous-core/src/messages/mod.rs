//! The Parley-vous message types, one Rust type per message the specification defines.
//!
//! They are generated from the SDL (`spec/parley-vous.graphql`, spec §4.4) by
//! `wesley-parley-vous rust`, inside the hermetic image `bun run generate` builds, and written to
//! `generated.rs` beside this file. Nothing here edits that file: `generated/manifest.json`
//! records its digest, and `bun test` fails when it is not the one the pipeline wrote.
//!
//! Each message type carries its schema's identity as [`SCHEMA_ID`](generated::End::SCHEMA_ID)
//! and `SCHEMA_VERSION`, keeps the fields it does not name (`extra`) so a line survives a round
//! trip, and holds a free JSON value as [`serde_json::Value`]. With `arbitrary_precision`, that
//! value keeps a number as it was written (see the tests), so the core can apply the spec's rule (A):
//! numbers by mathematical value.
//!
//! The generated code names `::std::string::String` and `::std::vec::Vec`. The core is
//! `no_std`, so `::std` is the `alloc` crate under that name (`extern crate alloc as std` in
//! `lib.rs`, which warns that `std::` means `alloc` in this crate); it is `alloc`'s `String` and
//! `Vec` that these types hold.
//!
//! # Read a line with [`from_line`]
//!
//! [`from_line`] is the one entry point for reading a line into a message type. It refuses a line
//! one of whose objects has the key `$serde_json::private::Number`, however the key is spelt:
//! with `arbitrary_precision`, `serde_json` reads that object as a number, so reading the line any
//! other way would silently replace an object with a number. It also refuses a line in which an
//! object names the same member twice, at any depth and however the name is spelt
//! ([`LineError::DuplicateKey`]): the owner ruled on 2026-12-02 that such a line is invalid, and
//! `serde_json` alone would keep the last value of a repeat in `extra`, a free value or `resolved`
//! without a word.
//!
//! # What these types do not guarantee
//!
//! A type is a shape to read a line into and write it from. It is not a validator and it is not
//! its schema. Each behaviour below is pinned by a test in `tests/messages_limits.rs`, so a change
//! shows; the core's rules must enforce what the schemas say and the types do not. The owner
//! decides what is not already ruled.
//!
//! Where a type refuses a line the schema accepts:
//!
//! - **Integers beyond `i64`.** Every integer field is an `i64`. `t`, `seq`, `bytes` and the rest
//!   have no maximum (only `end.status` has one, 255), so a value of 2^63 or more is valid to the
//!   schema and refused here.
//! - **Integer spellings.** `1.0` and `1e2` are integers to JSON Schema 2020-12 and refused here.
//! - **Negative zero.** `-0` (and `-0e0`) is an integer to the schema, has no fraction or exponent,
//!   and is refused here. Whether the spec forbids it or the core must read it as 0 is for
//!   flyingrobots/parley-vous#256 to decide.
//! - **A repeated member name**, anywhere: refused by `from_line` ([`LineError::DuplicateKey`]), as
//!   the owner ruled; JSON text allows it, and plain `serde_json` keeps the last value.
//! - **A lone surrogate escape** (`\ud800`) in a string or a key is refused, though JSON text
//!   allows it.
//! - **Nesting.** A free value nested 127 deep or more is refused (`serde_json`'s recursion limit).
//!
//! Where a type accepts a line the schema refuses:
//!
//! - **Null in an optional field** whose schema says `type: string` (and so on): read as absent,
//!   and not written back. A null in a free JSON field (`measured`, `limit`, `extra`) is kept.
//! - **Bounds.** `minimum` (`t` of 0, `seq` of 1) and `maximum` (`status` of 255) are not checked.
//! - **Constants.** `event`, `_schema.id` and `_schema.version` may be any string, so a type does
//!   not check that a line is the message it is read as.
//! - **`pattern` and `minLength`**: a `code` of any text, an empty `run`, a relative `receipt`.
//! - **Conditions.** `if`/`then` (a page with `has_more` and no `cursor`) and `not` (an input with
//!   both `sha256` and `error`).
//!
//! What a write changes (the value is kept, not the bytes):
//!
//! - **Key order.** An object is written with its keys sorted, and a line in field order, then
//!   the keys the type does not name, sorted.
//! - **Spelling.** An escape is written as its character, and an exponent is respelt (`1E5` is
//!   `1e+5`). Other number text is kept as written.
//! - **`extra` is a public map** and a write does not check it against the fields: an entry named
//!   like a field is written as a second copy of the key, which these types then refuse to read.
//!
//! Equality:
//!
//! - **`PartialEq` is by what is held.** A number is held as its text, so `0.1` and `0.10`, `1`
//!   and `1.0`, and `100` and `1e2` are different values to `==`, though one number by the spec's
//!   rule (A), numbers by mathematical value. Rule (A), and the comparison of two numbers it
//!   needs, belong to the core's rules, not to these types.
//!
//! Decided by the owner (2026-12-02) and owned elsewhere, so the behaviour above stays until it lands:
//!
//! - **Integers** are bounded by the spec: at most 2^63-1, written without a fraction or an
//!   exponent. The coordinator files the spec issue; the `i64` refusals will then match the protocol.
//! - **Null** is refused where the schema forbids it. That needs the generator to emit `Option`
//!   fields that refuse null; the coordinator files the `wesley-parley-vous` issue.
//!
//! Where a field belongs to the message but its schema does not declare it, the type keeps it in
//! `extra`: `bookkeeping` in a head's `effects` and `detail` on an `error` or a `warning`.

#[rustfmt::skip]
#[allow(
    missing_docs,
    clippy::doc_markdown,
    clippy::struct_excessive_bools,
    reason = "generated by wesley-parley-vous; the file is not edited, and the schemas' own descriptions are its documentation"
)]
mod generated;

mod line;

pub use generated::*;
pub use line::{LineError, from_line};
