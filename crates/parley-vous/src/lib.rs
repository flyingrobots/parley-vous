//! Native Rust access to the Parley-vous writer and reader.
//!
//! On Unix, [`Adapter`] connects the shared bridge directly to the operating system.
//! [`bridge`] contains its generated declaration, configuration, request and result types.
//! [`messages::from_line`] reads external JSON text without losing the core's exact numbers.
//! Use [`Adapter::wire`] when the original request bytes, including a refused number's
//! spelling, are the input. The crate ships no command-line executable.

#![forbid(unsafe_code)]

pub use parley_vous_core::read::digest_for as digest;
pub use parley_vous_core::{bridge, messages, port, read};

#[cfg(unix)]
mod filesystem;
#[cfg(unix)]
pub use filesystem::NativeFilesystem;

mod ports;
pub use ports::{
    NativeClock, NativeEnvironment, NativeRandomness, NativeStreams, NonUnicodeArgument,
    process_arguments,
};

#[cfg(unix)]
mod adapter;
#[cfg(unix)]
pub use adapter::{Adapter, AdapterError, HandledRun, NativeHost};
