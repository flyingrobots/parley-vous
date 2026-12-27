//! The Parley-vous core: where every rule the specification states
//! (`spec/parley-vous-v0.3.md`) is implemented once, so that each language reaches it through a thin
//! package. It holds part of the rules today and no package calls it yet: `docs/ARCHITECTURE.md`
//! lists what is built (Table 2), which package reaches the core and how (Tables 4 to 6), and
//! what the design does and does not guarantee (Table 8).
//!
//! The core performs no I/O of its own. It asks for everything outside it through its
//! [ports](port): the filesystem, stdout and stderr, the clock, the environment and randomness.
//! It is `no_std`, so it cannot reach the operating system except through a port, and it is built
//! for `wasm32-unknown-unknown`, with no system interface, so that the packages other than
//! Rust's can load one WebAssembly build of it (flyingrobots/parley-vous#240). That build, in the
//! `parley-vous-wasm` crate, exports [`bridge::Bridge`] as its `bridge` interface, beside the
//! ports' probe and conformance checks.
//!
//! [`messages`] holds the message types, generated from the SDL.
//!
//! [`bridge`] is the API a language package calls (ADR 0001, flyingrobots/parley-vous#311):
//! [`Bridge`](bridge::Bridge) starts, writes, ends and gives up runs it holds by handle, and makes
//! reads, each over bridge JSON, the payload types generated from the bridge SDL.
//!
//! [`mod@write`] holds the writer's rules, built in parts (flyingrobots/parley-vous#222): writing
//! one line, placing the receipt and starting a run, the secrets of a run and the receipt head,
//! redaction against the declared schema, discovery and command selection, sinks, sidecars, `end`
//! and the exit status, the declared inputs and `inv`, output slots and `receipt.outputs`,
//! retention, and the history stream with its transform. Not
//! built: the built-in history transforms and the `--human` rendering decision.
//!
//! [`read`] holds the reader's rules, one rule area at a time (flyingrobots/parley-vous#223): the
//! lines of a receipt file and quarantine, locating receipts in both places a writer may have put
//! them, bundles, validation of each record (a recognised protocol pair in full, an unknown protocol pair in part, a tool's own record not against a schema, though its `t` and `seq` are still bounded), the reuse ruling, the folding of runs, and a read's query and ranking. Not
//! built: the digest and drill-down.
//!
//! [`schema`] is the schema evaluator the reader and the writer share.
//!
//! [`doctor`] holds the doctor's rules: what a captured run's stdout, stderr and receipt say
//! about whether its program conforms, each violation by rule, section and line
//! (flyingrobots/parley-vous#436; reference `docs/topics/parley-read/core-doctor.md`).
//!
//! [`number`] decides the exact value and order of a number, and [`digest`] is SHA-256, over the
//! audited `sha2` crate, for the state directory's key (spec §5).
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

pub mod bridge;
mod contain;
pub mod digest;
pub mod doctor;
pub mod format;
pub mod identity;
pub mod location;
pub mod memory;
pub mod messages;
pub mod number;
pub mod port;
pub mod read;
pub mod schema;
pub mod write;
