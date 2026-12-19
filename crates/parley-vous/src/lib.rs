//! Native Rust access to the Parley-vous writer and reader.
//!
//! On Unix, [`Adapter::new`] checks the core version and both schema digests against the
//! adapter’s packaged `core-identity.json`, then connects the linked bridge to the OS.
//! [`bridge`] contains its generated declaration, configuration, request and result types.
//! [`messages::from_line`] reads external JSON text without losing the core's exact numbers.
//! Use [`Adapter::wire`] when the original request bytes, including a refused number's
//! spelling, are the input. The crate also builds the `parley-vous` command, whose `query` and
//! `open` make this read from a shell (`docs/topics/parley-read/core-cli.md`).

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

pub mod host_context;
pub use host_context::{
    HostAuthorityContext, HostContextVerdict, HostIdentity, LocalUserContext, NotEstablishedReason,
    TrustedHostConfig, establish_local_user_context, evaluate_host_identity,
};

#[cfg(unix)]
mod adapter;
#[cfg(unix)]
pub use adapter::{Adapter, AdapterError, HandledRun, NativeHost};
