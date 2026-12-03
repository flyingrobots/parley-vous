//! The Parley-vous core: the one implementation of every rule the specification states
//! (`spec/parley-vous-v0.3.md`), shared by every language through an adapter.
//!
//! The core performs no I/O of its own. It asks for everything outside it through its
//! [ports](port): the filesystem, stdout and stderr, the clock, the environment and randomness.
//! It is `no_std`, so it cannot reach the operating system except through a port, and it is built
//! for `wasm32-unknown-unknown`, with no system interface, so that the adapters other than
//! Rust's can load one WebAssembly build of it (flyingrobots/parley-vous#240).
//!
//! [`messages`] holds the message types, generated from the SDL.
//!
//! [`mod@write`] holds the writer's rules, built in parts (flyingrobots/parley-vous#222); so far,
//! writing one line and placing the receipt and starting a run.
//!
//! [`read`] holds the reader's rules, one rule area at a time: the lines of a receipt file and
//! quarantine, and locating receipts in both places a writer may have put them
//! (flyingrobots/parley-vous#223).
//!
//! [`digest`] is SHA-256, over the audited `sha2` crate, for the state directory's key (spec §5).
//!
//! [`format`] decides the seven string formats of spec §4.7, as plain code.
//!
//! [`location`] holds what the reader and the writer share about where receipts are: the two
//! locations, the state key and path normalisation (spec §5).
//!
//! [`memory`] implements every port in memory, so the core's rules are tested without a real
//! filesystem, clock or environment.

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs, clippy::print_stdout, clippy::print_stderr, clippy::exit)]

extern crate alloc;
// WARNING: in this crate, `std::` means `alloc`. The generated message types (`messages`) name
// `::std::string::String` and `::std::vec::Vec`; this crate has no `std`, so that name is made to
// be `alloc`, whose types they are. Nothing here reaches the operating system, and wasm32v1-none,
// which has no std at all, proves it. Write `alloc::` or `core::` in new code, never `std::`: a
// path that `alloc` lacks (`std::fs`, `std::collections::HashMap`) will not resolve, and a
// `#[cfg(test)] extern crate std;` in `src/` will clash with this line (E0259).
extern crate alloc as std;

pub mod digest;
pub mod format;
pub mod location;
pub mod memory;
pub mod messages;
pub mod number;
pub mod port;
pub mod read;
pub mod write;
