//! This module owns the core's ports: the interfaces through which it asks for everything outside
//! it. An adapter implements each one for its language and runtime.
//!
//! Each port is expressible both as a Rust trait, which the Rust adapter implements, and as a
//! host import, which a WebAssembly host provides. So every operation takes and returns bytes or
//! plain values: no file handles, no callbacks and no async runtime. Parsing stays in the core,
//! so exact numbers come out the same in every language. A path is an absolute, normalised POSIX
//! path as UTF-8 text, as the specification's paths are (§5); the core builds every path it
//! passes, and a host refuses any other (see the filesystem port).
//!
//! What is not a port, and why, is recorded in `docs/ARCHITECTURE.md`.

mod clock;
mod environment;
mod filesystem;
mod randomness;
mod streams;

pub use clock::{Clock, MonotonicNanos, UnixMillis, UnixNanos};
pub use environment::{EnvError, EnvErrorKind, Environment};
pub use filesystem::{
    Access, ByteWindow, CreateInError, DirHandle, EntryKind, Filesystem, FsError, FsErrorKind,
    IfAbsent, Metadata,
};
pub use randomness::Randomness;
pub use streams::{StreamError, StreamName, Streams};
