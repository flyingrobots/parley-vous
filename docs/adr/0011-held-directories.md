# ADR 0011. Held directories for the TypeScript host

Status is proposed for the first release under [#619](https://github.com/flyingrobots/parley-vous/issues/619).

## Why a native binding

A tree read or cleanup can outlive the pathname that selected the directory.
The host must keep working in the original directory if another process replaces
that name. The Node and Bun adapter needs the equivalent of opening a child
relative to a directory descriptor. Opening individual files by their full
path does not provide that guarantee.

## Boundary

Keep [the bridge contract](0001-the-bridge-contract.md) and the single Wasm
protocol core. Only the filesystem port uses a platform build. The
`parley-vous-node` crate exposes the Rust adapter's `NativeFilesystem` through
Node-API 6. The binding neither interprets messages nor selects data for
retention. The TypeScript cutover connects one session per host to the Wasm
imports. A handle belongs to its session. Closing it removes the descriptor
from the table. Dropping the session releases any descriptors left in it.

The binding uses napi-rs for argument conversion, object lifetime and runtime
symbol lookup. This confines the foreign interface to a host crate. The
trade-off is a native build per target and generated foreign calls in the
binding. The core has no Node dependency.

## Packaging and checks

Build each target with `node scripts/build-native-filesystem.mjs` at the
repository root before packing. The npm package includes a loader and a
`.node` file with its SHA-256 sidecar per staged target. One local build
stages only the current platform. A release candidate needs both Linux x64
with glibc and macOS arm64. CI tests a separate local package on each runner
with Node 22, Bun 1.2.0 and current Bun. Each job checks the same installation
on all three runtimes. These checks alone do not verify a combined release
archive or its pinned Wasm module.

The loader checks the runtime ABI and file digest before loading and then
checks the binding revision, OS and CPU before creating a session. The
sidecar detects mismatched files. Package integrity still depends on the
checked archive. An unsupported runtime, missing file, digest mismatch or
incompatible module leaves the directory operations unavailable. The host
must refuse them and preserve evidence. A release stays blocked while
required cleanup is unavailable on either supported platform.
