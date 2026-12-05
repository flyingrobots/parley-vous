//! The WebAssembly boundary of the Parley-vous core (flyingrobots/parley-vous#249).
//!
//! Built for `wasm32-unknown-unknown`, this crate is the core module an adapter other than Rust's
//! instantiates. It holds wit-bindgen's bindings for `wit/parley-vous.wit`, which are `unsafe`,
//! so that `parley-vous-core` keeps `forbid(unsafe_code)`. On any other target it is empty.

#![cfg_attr(target_family = "wasm", no_std)]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs, clippy::print_stdout, clippy::print_stderr, clippy::exit)]

#[cfg(target_family = "wasm")]
extern crate alloc;

#[cfg(target_family = "wasm")]
mod bindings;
#[cfg(target_family = "wasm")]
mod bridge;
#[cfg(target_family = "wasm")]
mod conformance;
#[cfg(target_family = "wasm")]
mod convert;
#[cfg(target_family = "wasm")]
mod instance;
#[cfg(target_family = "wasm")]
mod ports;
#[cfg(target_family = "wasm")]
mod probe;
#[cfg(target_family = "wasm")]
mod runtime;

/// The type the module's exported interfaces are implemented on: `probe` in [`probe`],
/// `conformance` in [`conformance`] and `bridge` in [`bridge`].
#[cfg(target_family = "wasm")]
pub(crate) struct Exports;
