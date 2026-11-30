//! The Parley-vous core: the one implementation of every rule the specification states
//! (`spec/parley-vous-v0.3.md`), shared by every language through an adapter.
//!
//! The core performs no I/O of its own. It is `no_std`, so it cannot reach the operating system
//! except through a port, and it is built for `wasm32-unknown-unknown`, with no system interface,
//! so that the adapters other than Rust's can load one WebAssembly build of it
//! (flyingrobots/parley-vous#240).

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs, clippy::print_stdout, clippy::print_stderr, clippy::exit)]
