//! This module owns the in-memory implementation of every port, so the core's rules are tested
//! without a real filesystem, clock, environment or generator. Each one is deterministic: what
//! it returns is what a test set up.
//!
//! Each type implements its port, and adds setup methods a test uses to arrange the world (a
//! symbolic link, a refused stream, a clock reading). The setup methods are not port operations.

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
pub use filesystem::MemoryFilesystem;
pub use randomness::MemoryRandomness;
pub use streams::MemoryStreams;
