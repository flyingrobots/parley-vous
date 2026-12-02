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
//! [`memory`] implements every port in memory, so the core's rules are tested without a real
//! filesystem, clock or environment.

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs, clippy::print_stdout, clippy::print_stderr, clippy::exit)]

extern crate alloc;
// The generated message types (`messages`) name `::std::string::String` and `::std::vec::Vec`.
// This crate has no `std`, so that name is `alloc`: these are the same types, and nothing here
// reaches the operating system. wasm32v1-none, which has no std at all, proves it.
extern crate alloc as std;

pub mod memory;
pub mod messages;
pub mod port;
