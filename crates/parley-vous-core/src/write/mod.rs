//! The writer's rules, written once (flyingrobots/parley-vous#222).
//!
//! The writer is built in parts, one pull request each, so that every rule has its tests when it
//! lands. This module holds the first: writing one line.
//!
//! - A [`Record`] is what to write: an event, its schema pair and its body, with no envelope.
//! - A [`LineWriter`] gives it one: `t` from the clock port, the next `seq` of the run's single
//!   sequence, and the run id ([`RunId`], from the clock and randomness ports); scrubs it of
//!   declared secrets ([`SecretSet`], [`Scrub`]); and renders exactly one JSON line ([`Line`]).
//! - [`number`] decides how a number is written, as the numeric corpus pins, and [`render_value`]
//!   writes any JSON value with it.
//! - [`check_line`] holds a finished line to spec §1.5. The writer runs it on every line, so a
//!   line it writes never needs a reader's refusal, and a record it cannot write is a
//!   [`Refusal`], with no `seq` taken.
//!
//! The core performs no I/O of its own: nothing here touches a port except what [`RunId::generate`]
//! and [`LineWriter::line`] read from the clock and randomness they are handed.

pub mod number;

mod check;
mod line;
mod record;
mod refusal;
mod render;
mod scrub;
mod secrets;
mod shape;
mod shape_table;

pub use check::check_line;
pub use line::{Line, LineWriter, MAX_RUN_ID_MILLIS, RunId};
pub use record::Record;
pub use refusal::{IntegerFault, Refusal, Violation};
pub use render::{MAX_DEPTH, render_value};
pub use scrub::Scrub;
pub use secrets::{REDACTED, SecretSet};
