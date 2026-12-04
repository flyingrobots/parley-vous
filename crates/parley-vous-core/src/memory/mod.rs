//! This module owns the in-memory implementation of every port, so the core's rules are tested
//! without a real filesystem, clock, environment or generator. Each one is deterministic: what
//! it returns is what a test set up.
//!
//! Each type implements its port, and adds setup methods a test uses to arrange the world (a
//! symbolic link, a refused stream, a clock reading). The setup methods are not port operations.
//!
//! Every documented failure can be arranged, so a core test reaches each failure path a rule
//! has: [`MemoryFilesystem::inject`] attaches a [`Fault`] (a refusal, a short write, a failure
//! after the effect) to an [`Op`] on some [`Paths`], for a count of calls;
//! [`MemoryFilesystem::make_read_only`], [`MemoryFilesystem::add_name_not_unicode`] and
//! [`MemoryFilesystem::add_other`] arrange the common cases; [`MemoryStreams::refuse`] closes a
//! stream; [`MemoryEnvironment`] can lose its working directory or hold values that are not
//! UTF-8.

mod clock;
mod environment;
mod fault;
mod filesystem;
mod path;
mod randomness;
mod streams;

pub use clock::MemoryClock;
pub use environment::MemoryEnvironment;
pub use fault::{Fault, FaultId, Op, Paths};
pub use filesystem::{MemoryFilesystem, Owner, STICKY};
pub use randomness::MemoryRandomness;
pub use streams::MemoryStreams;
