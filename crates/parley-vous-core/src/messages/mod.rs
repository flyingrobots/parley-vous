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
//! The generated code names `::alloc::` and `::core::` paths, and never `::std::`; the crate root
//! declares `extern crate alloc;`, and the core is `no_std`, so it is `alloc`'s `String` and `Vec`
//! that these types hold.
//!
//! # Read a line with [`from_line`]
//!
//! [`from_line`] is the one entry point for reading a line into a message type. It refuses a line
//! one of whose objects has the key `$serde_json::private::Number` or
//! `$serde_json::private::RawValue`, however the key is spelt: with `arbitrary_precision`,
//! `serde_json` reads the first object as a number, and with `raw_value`, which a build linking
//! the core may turn on (Cargo unifies features), the second as the JSON its string holds, so
//! reading the line any other way would silently replace an object. The writer, the bridge and
//! the reader hold both keys to the same rule: a record with either is refused, and a line is
//! beyond the reader's limits. It also refuses a line in which an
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
//! - **Integer spellings and the `i64` range.** Spec §1.5 makes an integer at most 2^53-1 with no
//!   fraction or exponent, so `1.0` and `1e2` are refused here and invalid on a line; JSON Schema
//!   alone cannot say the spelling. `i64` holds every valid integer, and a value of 2^63 or more is
//!   refused here as it is invalid.
//! - **Negative zero.** `-0` (and `-0e0`) is an integer to the schema and refused here, and spec
//!   §1.5 forbids it in an integer field (written `0`), as the owner confirmed on 2026-12-02.
//! - **A repeated member name**, anywhere: refused by `from_line` ([`LineError::DuplicateKey`]), as
//!   the owner ruled; JSON text allows it, and plain `serde_json` keeps the last value.
//! - **A lone surrogate escape** (`\ud800`) in a string or a key is refused, though JSON text
//!   allows it.
//! - **Nesting: this reader's own limit, not a rule of the line.** `from_line` reads a line that nests
//!   at most 127 levels (the line's own object is the first), and refuses a deeper one with a JSON
//!   error; that is `serde_json`'s recursion limit. Spec §1.5 does not make depth a rule: such a line
//!   is not invalid, only beyond this reader, and the spec asks of every reader at least 64 levels. The
//!   core's rules must report it as unreadable by the core, not as invalid
//!   (`tests/line_vectors.rs` reads the 64-level cases; `messages_limits.rs` pins the limit).
//!
//! **Null** in an optional field whose schema says `type: string` (and so on) is refused, as spec
//! §1.5 rule 3 says (wesley-parley-vous 0.1.0-alpha.2 generates the refusal), so it is no gap. A
//! null in a free JSON field (`measured`, `limit`, `extra`) is kept, which is as the schemas have it.
//!
//! Where a type accepts a line the schema refuses:
//!
//! - **Bounds.** `minimum` (`t` of 0, `seq` of 1) and `maximum` (`status` of 255, and 2^53-1 on
//!   every other integer, so `t`, `seq` and an `argv` item of 2^53 to 2^63-1) are not checked;
//!   only the `i64` range is. [`crate::read::scan_line`] enforces them, from a table of the schemas'
//!   integer fields, and reports a record that breaks one as having a violation.
//! - **Constants.** `event`, `_schema.id` and `_schema.version` may be any string, so a type does
//!   not check that a line is the message it is read as.
//! - **`format` and `minLength`** (the formats are in [`crate::format`], spec §4.7): a `code` of any text, an empty `run`, a relative `receipt`.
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
pub(crate) use line::{RESERVED_KEYS, from_ordered_line, sorted_value};
