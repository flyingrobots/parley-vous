# Architecture

Parley-vous is designed as one core that holds every protocol rule, wrapped by a thin package in each language. The core is written once; a package supplies the outside world through the core's ports and gives its language a native API. This page states that design and, part by part, what exists on `main` today and what does not: today the core holds part of the rules, and the TypeScript and Python packages still run their own engines (see [What is built](#what-is-built) and [The packages](#the-packages)). The terms used here (core, port, adapter, rewrite) are defined in the [glossary](../GLOSSARY.md).

## The design

The specification defines the protocol, and the core is the one implementation of its rules. Everything a rule decides happens in the core; everything that touches the operating system or a language's idioms happens in an adapter. Figure 1 shows the layers.

```mermaid
flowchart TB
    spec["Specification and schemas<br/>(spec/, schemas/)"]
    subgraph core["Core: written once, in Rust"]
        rules["Parsing, validation, exact numbers,<br/>redaction, receipt placement, ignore-file rule,<br/>sidecars, retention, discovery,<br/>folding and ranking receipts"]
        ports["Ports: filesystem, streams, clock,<br/>environment, randomness"]
        rules --- ports
    end
    ts["TypeScript package<br/>(npm parley-vous)"]
    py["Python package<br/>(PyPI parley-vous-py, proposed)"]
    rs["Rust API and CLI<br/>(crate parley-vous)"]
    core -->|conforms to| spec
    ts -->|implements ports, calls core| core
    py -->|implements ports, calls core| core
    rs -->|implements ports, calls core| core
```

_Figure 1. The target architecture. Each package implements the same ports and calls the one core, so the rules are decided in one place. Figure 2 shows the implemented Rust connection and the two language packages still using their own engines._

The message types are part of the core, not of an adapter: the core holds every rule and the types the rules use, so the generated Rust types live in `crates/parley-vous-core/src/messages` (flyingrobots/parley-vous#123), and the Rust adapter re-exports them. This is where the architecture departs from the wording of #123, which put them in the adapter crate `parley-vous`.

The line between core and adapter is drawn at bytes. An adapter reads and writes bytes, keeps the time and reads the environment; the core turns bytes into records and decides what to write, where and when. Parsing belongs to the core, not the adapter, because a language's own JSON parser decides how a large integer is held, and exact numbers must come out the same in every language (the [numeric corpus](../conformance/numbers/README.md) pins them). The core performs no I/O of its own: it asks for it through a port.

| Part | Owns | Does not own |
| --- | --- | --- |
| Core | Every rule the specification states: parsing, schema validation, exact numbers, `inv`, redaction, where a receipt goes and the ignore-file rule, sidecars, retention, discovery, the exit status, and on the read side locating, folding, validating and ranking receipts | Files, streams, the clock, the environment, a language's API |
| Port | One interface the core declares for something outside it: the filesystem, stdout and stderr, the clock, the environment, randomness for run ids | Any rule |
| Adapter | Implementing the ports for one language and runtime; the API a program in that language calls; capturing what a language's libraries print | Any rule; an adapter that decides something the specification decides is a rewrite |

_Table 1. What each part owns. In the design a rule lives in exactly one place, the core, so a fix to it reaches every package that calls it; Table 8 says which rules that is true of today._

Adapters other than Rust's reach the core through one WebAssembly build, decided by the owner on 2026-11-29 (flyingrobots/parley-vous#240). The Rust adapter links the core as an ordinary Rust library. How that build meets its host was decided by the owner on 2026-12-01 (flyingrobots/parley-vous#249): the boundary is defined once in WIT and built with `wit-bindgen`, and what ships is the plain core module. Table 1a records both choices and the options rejected.

| Option | For | Against | Outcome |
| --- | --- | --- | --- |
| One WebAssembly build | One artifact for every runtime and no per-platform build matrix. Bun loads WebAssembly with no dependency. The core does no I/O of its own, so every port becomes a host import and nothing in the core needs a system interface | A call into the core crosses the WebAssembly boundary, and data is copied across it. Python needs a WebAssembly runtime, in practice a compiled package such as `wasmtime` | Chosen |
| A native library per platform | The fastest calls, and the adapter can hand the core native handles | A build and a published artifact per platform and per runtime (napi for Bun and Node, PyO3 for Python), and every new platform is a new release artifact | Rejected: the build and release matrix costs more than the call overhead saves, for a writer that emits a handful of lines per run. The reader also copies every receipt it reads across the boundary, a cost proportional to the history read; this decision did not weigh that cost. It was measured since, under flyingrobots/parley-vous#249, at about 0.1 ms per MiB round trip (the row below) |
| The boundary as a WIT world, built with `wit-bindgen`, shipped as a plain core module | The interface is defined once, in [`wit/parley-vous.wit`](../wit/parley-vous.wit), and `wit-bindgen` generates the core's side of the canonical ABI, so we specify no encoding of our own; CI checks the module against the WIT with `wasm-tools`. Each adapter loads it with its runtime's core-module API and no other dependency. In a spike on macOS arm64, an empty call cost 2 ns in Bun and 3.4 to 5.3 µs in Python, and a round trip 0.10 ms per MiB in Bun and 0.11 ms in Python; empty, 16 MiB and non-ASCII values, errors with payloads and host failures all crossed | Each adapter lifts and lowers the canonical ABI by hand and must get every offset right; the round-trip tests check them ([The WebAssembly boundary](#the-webassembly-boundary)). `wit-bindgen`'s generated code is `unsafe`, so it lives in its own crate | Chosen |
| A hand-written core-module ABI | As fast as the chosen option, with no generator | We would specify and maintain the encoding ourselves, and nothing would check it beyond the import names. The spike's own ABI broke on an empty value | Rejected |
| Shipping a component | The runtime lifts and lowers for the adapter | wasmtime-py 50.0.1's component path copied about 1.1 s per MiB round trip, and failed above 2 to 4 MiB with "fuel allocated for hostcalls has been exhausted". Bun would need `jco`, a 340 MB build-time dependency, at about 8 times the per-call cost | Rejected |

_Table 1a. How adapters reach the core (the first two rows, flyingrobots/parley-vous#240) and how the WebAssembly build meets its host (the last three, flyingrobots/parley-vous#249). Either way the core's source and its ports are the same, so the choice can be revisited without rewriting the core: its source is rebuilt for the other target, once per platform for native libraries, and the adapters are rebuilt._

Neither option keeps a Python writer that runs on the standard library alone: a WebAssembly runtime is a dependency too. So `parley_emit.py` is retired once the Python adapter passes its suite (flyingrobots/parley-vous#218); keeping it as a separate distribution would be a rewrite, and would need the owner's decision.

The design exists so that supporting another language costs one package over the core, not another implementation of the protocol. That is a goal: C# and Go are planned, not supported (Table 4).

## The ports

The core declares five ports, as Rust traits in [`crates/parley-vous-core/src/port/`](../crates/parley-vous-core/src/port/mod.rs): the filesystem, stdout and stderr, the clock, the environment, and randomness. The traits are the ports' definition. Each is shaped so that the Rust adapter can implement it and a WebAssembly host can provide it as an import: every operation is synchronous, takes and returns bytes or plain values, completes before it returns, and holds no callback or async runtime. No operation keeps a file open past its return; the one handle that outlives a call is a directory the host holds open for the core, described below. A file is opened and closed inside the operation that writes it, so a close error is reported as that operation's error, and a stream write returns only once the bytes have left the host's buffers (§5.4). How each operation crosses the WebAssembly boundary, as an import of the core module, is defined once for every adapter in [The WebAssembly boundary](#the-webassembly-boundary). A path is an absolute POSIX path as UTF-8 text, as the specification's paths are (§5), and the core builds every path it passes, normalised: no empty, `.` or `..` component, no trailing `/`, no NUL. A host refuses any other path before it acts, because on POSIX a trailing `/` follows a symbolic link, and a removal named that way would delete outside the path the core named. No operation follows a final symbolic link to create a file or directory: `append` creates a file only by an exclusive create, appends to an existing file a link points to, refuses a dangling link, and never refuses a file another writer created first; its documentation gives the host's steps. Table 1b lists each port and its operations, and every operation of the filesystem port, as its trait in [`crates/parley-vous-core/src/port/filesystem.rs`](../crates/parley-vous-core/src/port/filesystem.rs) declares them.

The filesystem port has two kinds of operation. A path operation names its file by a normalised absolute path. A directory-handle operation (its name ends in `_in`, with `open_dir`, `open_dir_to_read` and `close_dir` around them) names its file by a `relative` path beneath a directory the host holds open, identified by a `DirHandle` that the host numbers. The handle names the directory that was opened, not its pathname, so a link swapped into the path afterwards cannot redirect a write, a read or a removal; the host enforces containment on every component of `relative` and follows no link. The core holds two kinds of handle: the receipt's directory, opened once at placement on a host whose `creates_anchored` is true and held until the run ends or is abandoned, through which it creates, appends to and removes the receipt, stores and removes sidecars, and runs retention (spec §5.1); and a declared `tree` input, opened to read on any host and held only while it is digested (spec §2.2). Retention also needs an atomic no-replace rename and a contained recursive removal, which a host reports apart with `supports_rename_in` and `supports_remove_dir_all_in`; a host that answers false to either has no retention, and a host that does not hold directories open has none either, since retention never works by path. Every filesystem operation is an import of the WIT's `filesystem` interface; retention's five (`read_at_in`, `rename_in`, `remove_dir_all_in`, `supports_rename_in` and `supports_remove_dir_all_in`) were carried across by flyingrobots/parley-vous#358, so a WebAssembly host whose answers allow it has retention.

| Port | Trait | Operations | What the core asks it for |
| --- | --- | --- | --- |
| Filesystem | `Filesystem` | `read`, `read_at`, `metadata`, `list_dir`, `canonicalize`, `create_dir_all`, `create_new`, `append`, `hard_link`, `remove_file`, `remove_dir_all` | By path: receipts, sidecars and the history stream; the `.gitignore` of §5.2, created whole by linking a temporary file into place; declared files to digest; the receipt directories a reader lists, and, on a host that does not hold directories open, the one placement lists to see that no evidence already holds the run id; the canonical repository path the state directory is keyed by; on a host that does not hold directories open, the receipt's creation, every append to it and its removal |
| Filesystem | `Filesystem` | `creates_anchored` | Whether the host holds directories open to write beneath them. Placement asks it before creating the receipt: true means the receipt is created, appended to and removed only through `open_dir`'s handle, and sidecars and retention are possible; false means the receipt is written by path under the secure-path rule and large records stay inline |
| Filesystem | `Filesystem` | `open_dir` | Opens a directory and returns a handle to that directory, after the secure-path rule passes on it and everything above it. Placement calls it once, with the canonical path of the receipt directory, before the receipt exists; a host that cannot open it fails that location |
| Filesystem | `Filesystem` | `close_dir` | Releases a handle; one already closed or unknown is ignored. The core closes the receipt directory once, when the run ends or is abandoned, its placement fails, or a caller releases a placement it went no further with, and a tree's handle as soon as the tree is digested |
| Filesystem | `Filesystem` | `create_new_in` | Creates a file beneath the handle, with any missing directories of `relative`, only if nothing is there, and makes it appear whole or not at all. The core creates the receipt through it at placement, each sidecar as `<run>/<seq>.json`, and retention's lock file |
| Filesystem | `Filesystem` | `append_in` | Appends to an existing file beneath the handle in one write, and never creates it. Every receipt line on an anchored host is written through it |
| Filesystem | `Filesystem` | `remove_in` | Removes a file beneath the handle, not following a link. The core removes the receipt of a run whose start is refused or abandoned or that is aborted, the sidecars of an aborted run, a sidecar it takes back, retention's lock file and the receipt retention has moved aside |
| Filesystem | `Filesystem` | `metadata_in` | What is at `relative` beneath the handle, reporting a link as itself, never what it leads to. The core uses it to see whether a sidecar of an aborted run is gone, to look at each entry of a declared tree, and in retention to see that a candidate is a file and when it last changed, what is at a bundle's sidecar name, and what it moved aside |
| Filesystem | `Filesystem` | `open_dir_to_read` | Opens a directory to read beneath it, on any host whatever `creates_anchored` says. The core opens each declared `tree` input with it; a handle it issued refuses every write. A host that refuses it leaves the tree, and so the run's `inv`, without a digest |
| Filesystem | `Filesystem` | `list_dir_in` | The names in a directory beneath the handle (the empty `relative` is the held directory itself). Placement lists the receipt directory with it once the receipt is created, so a run id a sidecar directory or a retention quarantine name already holds is not used (a host that holds directories open must implement it); the core lists a declared tree with it, and retention lists the receipt directory for candidates and for an interrupted pass's quarantined bundles to recover |
| Filesystem | `Filesystem` | `read_in` | The whole content of a file beneath the handle, not following a link. The core reads each included regular file of a declared tree with it: an excluded path is skipped before it is looked at, and a `.parley-vous` directory is not descended into, so an excluded credential is never read |
| Filesystem | `Filesystem` | `read_at_in` | A window of a file beneath the handle, not following a link. Retention reads a candidate receipt's first line and its last line with it, in windows of bounded size: windows from the first byte until the head's newline is found, where head processing stops (or earlier: when the head is rejected as not a head, for example beyond the reader's nesting limit, and so is not counted; or when it passes retention's own scan limits, a first line over 64 MiB or more member names than the checker tracks, and is reported as unjudged), and, only for a candidate that proceeds to the last-line check, one window at the end for the last line. The windows can overlap and, for a small receipt, cover it whole; a larger receipt is not read between them. |
| Filesystem | `Filesystem` | `rename_in` | Renames an entry beneath the handle in one atomic step that never replaces anything. Retention moves a chosen receipt and its sidecar directory to quarantine names before deleting them, so it deletes the files it checked. A later pass's recovery renames a quarantined receipt back when its name is free, and its sidecar directory only alongside it, when that name is free too and the restored receipt's first line has the digest the quarantine name records. An entry left aside by a transient failure (a host error during the restore, with both parts still quarantined) is grouped again by the next pass and can be restored then. Sidecars with no matching quarantined receipt, because the receipt was never moved aside (a pass stopped between the two moves) or is gone, always stay stranded for an operator: no retry recovers them. |
| Filesystem | `Filesystem` | `remove_dir_all_in` | Removes a directory beneath the handle and everything under it, following no link. Retention removes a quarantined bundle's sidecar directory with it. |
| Filesystem | `Filesystem` | `supports_rename_in` | Whether `rename_in` is implemented as its contract says. Retention checks it, with `supports_remove_dir_all_in`, before it takes the lock, and does nothing, live or dry, when either is false. |
| Filesystem | `Filesystem` | `supports_remove_dir_all_in` | Whether `remove_dir_all_in` is implemented under its containment obligation; read as `supports_rename_in` is. |
| Streams | `Streams` | `write` to stdout or stderr | Every protocol line on stdout and stderr; a write delivers all its bytes or fails |
| Clock | `Clock` | `wall`, `monotonic` | The run id's time, every line's `t` and the history stream's day file; a read's time budget, on the monotonic clock. Not retention's age: that is judged by the filesystem's own times, the run's receipt's against the candidate's, so a believed clock cannot expire a receipt still being written (flyingrobots/parley-vous#208) |
| Environment | `Environment` | `var`, `current_dir`, `home_dir` | Variables by name (`XDG_STATE_HOME`, `PARLEY_VOUS_SESSION`, `PARLEY_VOUS_HISTORY`, `PARLEY_VOUS_HISTORY_DAYS` and declared secrets named by an environment variable); the initial working directory; the home directory under which `~/.local/state` lies |
| Randomness | `Randomness` | `fill` | The random part of a run id |

_Table 1b. The core's ports. Each operation's contract, and every error it can report, is documented on its trait method; the in-memory implementation in [`crates/parley-vous-core/src/memory/`](../crates/parley-vous-core/src/memory/mod.rs) passes a test of each, and a test can make any operation fail in each documented way._

Some of what the TypeScript writer and reader do outside their rules is not a port, because the core does it itself or because it is a value rather than a request to the outside world. Table 1c lists them, so that a reader who looks for a port that is not there finds why.

| Not a port | Why |
| --- | --- |
| SHA-256, JSON parsing, path joining and lexical resolution (`.` and `..`; resolving symbolic links is the filesystem port's `canonicalize`), date formatting | Computation, which the core does itself, so the result is the same in every language |
| `argv`, the bytes of stdin, a declared secret's value, the exit status | Values that pass between the program and the core through the core's API, not requests the core makes |
| Capturing what a library prints to the console | An adapter's job (Table 1): the adapter hands the captured text to the core as a value |
| Telling whether a stream is a terminal | Forbidden: a program must not change its output contract on a TTY (§1.1) |
| Locks between runs | None is defined: retention's window is accepted (§5.1), and an append to the history stream is one write, so a concurrent writer cannot split a line |

_Table 1c. What crosses no port. Each item is either the core's own computation or a value passed through its API, so the adapter has no choice to make about it in the design; Table 8 says where that already holds._

A port is added only when a rule in the specification needs something none of these give, and removed when no rule needs it. The core crate is `no_std`, so it cannot reach the operating system except through a port. CI checks that by building it for `wasm32v1-none`, a target with no `std` at all, and compiles it for `wasm32-unknown-unknown`, the adapters' target. That is a compile check of the library; the loadable module the adapters instantiate is `crates/parley-vous-wasm`, built and checked as [The WebAssembly boundary](#the-webassembly-boundary) describes.

## The WebAssembly boundary

The boundary between the WebAssembly build of the core and a host is defined once, in [`wit/parley-vous.wit`](../wit/parley-vous.wit), and every adapter other than Rust's implements that one definition (flyingrobots/parley-vous#249). Each port is an imported interface with one function per trait method, 33 in all; the trait method's documentation stays the operation's contract, and the WIT fixes only how its values cross. The crate [`crates/parley-vous-wasm`](../crates/parley-vous-wasm/src/lib.rs) builds the WIT with `wit-bindgen` into a plain core module, not a component, and implements each port trait over the imports, so `wit-bindgen`'s `unsafe` code stays out of `parley-vous-core`. An adapter instantiates the module with its runtime's core-module API (`WebAssembly.Instance` in Bun, `wasmtime.Linker` in Python) and lifts and lowers the [canonical ABI](https://github.com/WebAssembly/component-model/blob/main/design/mvp/CanonicalABI.md) by hand. Table 1d lists the imports.

| Import module | Function | Core signature | WIT signature |
| --- | --- | --- | --- |
| `parley-vous:core/filesystem` | `read` | `(path, path_len, ret)` | `func(path: string) -> result<list<u8>, fs-error>` |
| `parley-vous:core/filesystem` | `read-at` | `(path, path_len, offset: i64, max_len, ret)` | `func(path: string, window: byte-window) -> result<list<u8>, fs-error>` |
| `parley-vous:core/filesystem` | `metadata` | `(path, path_len, ret)` | `func(path: string) -> result<file-metadata, fs-error>` |
| `parley-vous:core/filesystem` | `list-dir` | `(path, path_len, ret)` | `func(path: string) -> result<list<string>, fs-error>` |
| `parley-vous:core/filesystem` | `canonicalize` | `(path, path_len, ret)` | `func(path: string) -> result<string, fs-error>` |
| `parley-vous:core/filesystem` | `create-dir-all` | `(path, path_len, access, ret)` | `func(path: string, access: access) -> result<_, fs-error>` |
| `parley-vous:core/filesystem` | `create-new` | `(path, path_len, bytes, bytes_len, access, ret)` | `func(path: string, bytes: list<u8>, access: access) -> result<_, fs-error>` |
| `parley-vous:core/filesystem` | `append` | `(path, path_len, bytes, bytes_len, if_absent, if_absent_access, ret)` | `func(path: string, bytes: list<u8>, if-absent: if-absent) -> result<_, fs-error>` |
| `parley-vous:core/filesystem` | `hard-link` | `(existing, existing_len, new, new_len, ret)` | `func(existing: string, new: string) -> result<_, fs-error>` |
| `parley-vous:core/filesystem` | `remove-file` | `(path, path_len, ret)` | `func(path: string) -> result<_, fs-error>` |
| `parley-vous:core/filesystem` | `remove-dir-all` | `(path, path_len, ret)` | `func(path: string) -> result<_, fs-error>` |
| `parley-vous:core/filesystem` | `creates-anchored` | `() -> i32` | `func() -> bool` |
| `parley-vous:core/filesystem` | `open-dir` | `(path, path_len, ret)` | `func(path: string) -> result<dir-handle, fs-error>` |
| `parley-vous:core/filesystem` | `close-dir` | `(dir)` | `func(dir: dir-handle)` |
| `parley-vous:core/filesystem` | `create-new-in` | `(dir, relative, relative_len, bytes, bytes_len, access, ret)` | `func(dir: dir-handle, relative: string, bytes: list<u8>, access: access) -> result<_, fs-error>` |
| `parley-vous:core/filesystem` | `remove-in` | `(dir, relative, relative_len, ret)` | `func(dir: dir-handle, relative: string) -> result<_, fs-error>` |
| `parley-vous:core/filesystem` | `metadata-in` | `(dir, relative, relative_len, ret)` | `func(dir: dir-handle, relative: string) -> result<entry-metadata, fs-error>` |
| `parley-vous:core/filesystem` | `open-dir-to-read` | `(path, path_len, ret)` | `func(path: string) -> result<dir-handle, fs-error>` |
| `parley-vous:core/filesystem` | `list-dir-in` | `(dir, relative, relative_len, ret)` | `func(dir: dir-handle, relative: string) -> result<list<string>, fs-error>` |
| `parley-vous:core/filesystem` | `read-in` | `(dir, relative, relative_len, ret)` | `func(dir: dir-handle, relative: string) -> result<list<u8>, fs-error>` |
| `parley-vous:core/filesystem` | `append-in` | `(dir, relative, relative_len, bytes, bytes_len, ret)` | `func(dir: dir-handle, relative: string, bytes: list<u8>) -> result<_, fs-error>` |
| `parley-vous:core/filesystem` | `read-at-in` | `(dir, relative, relative_len, offset: i64, max_len, ret)` | `func(dir: dir-handle, relative: string, window: byte-window) -> result<list<u8>, fs-error>` |
| `parley-vous:core/filesystem` | `rename-in` | `(dir, from, from_len, to, to_len, ret)` | `func(dir: dir-handle, from: string, to: string) -> result<_, fs-error>` |
| `parley-vous:core/filesystem` | `remove-dir-all-in` | `(dir, relative, relative_len, ret)` | `func(dir: dir-handle, relative: string) -> result<_, fs-error>` |
| `parley-vous:core/filesystem` | `supports-rename-in` | `() -> i32` | `func() -> bool` |
| `parley-vous:core/filesystem` | `supports-remove-dir-all-in` | `() -> i32` | `func() -> bool` |
| `parley-vous:core/streams` | `write` | `(stream, bytes, bytes_len, ret)` | `func(stream: stream-name, bytes: list<u8>) -> result<_, string>` |
| `parley-vous:core/clock` | `wall` | `() -> i64` | `func() -> s64` |
| `parley-vous:core/clock` | `monotonic` | `() -> i64` | `func() -> u64` |
| `parley-vous:core/environment` | `var` | `(name, name_len, ret)` | `func(name: string) -> result<option<string>, env-error>` |
| `parley-vous:core/environment` | `current-dir` | `(ret)` | `func() -> result<string, env-error>` |
| `parley-vous:core/environment` | `home-dir` | `(ret)` | `func() -> result<option<string>, env-error>` |
| `parley-vous:core/randomness` | `fill` | `(len, ret)` | `func(len: u32) -> list<u8>` |
| `parley-vous:core/callbacks` | `invoke` | `(slot, request, request_len, ret)` | `func(slot: u32, request: list<u8>) -> list<u8>` |

_Table 1d. The module's imports, one per port operation. Every core parameter is an `i32` unless marked; a string or list is a pointer and a byte or element count; `ret` is a return area the core provides and the host fills, laid out as Table 1f says. `creates-anchored`, `supports-rename-in` and `supports-remove-dir-all-in` return their `bool` directly, as 0 or 1. Tests check that the module imports exactly these, with these core signatures._

The imports from `creates-anchored` on are the filesystem port's directory-handle operations (flyingrobots/parley-vous#309). The core reaches a run's receipt through them on a host that holds directories open ([`Filesystem::creates_anchored`](../crates/parley-vous-core/src/port/filesystem.rs)), and every declared `tree` input on any host ([`Filesystem::open_dir_to_read`](../crates/parley-vous-core/src/port/filesystem.rs)); each trait method's documentation is the operation's contract, its containment and secure-path obligations included. Three rules are the boundary's own, following [ADR 0001](adr/0001-the-bridge-contract.md)'s calling rules:

- **Handles:** a `dir-handle` is a `u32` the host issues from `open-dir` or `open-dir-to-read`. The host never issues 0 and never issues a number twice in one instance, so a closed handle stays refused and a stale one cannot name a newer directory. A handle the host did not issue or has closed is refused with `other` by every `-in` operation; `close-dir` ignores one. A handle is valid until `close-dir` or the run's end, whichever comes first.
- **Outcomes, not traps:** every refusal, a read-only handle asked to write included, is the operation's `fs-error`, returned as a value. A host that returns handle 0 has lowered a value the contract forbids, and the core traps.
- **Capabilities, reported apart:** writing beneath a held directory, and reading beneath one; and, for retention, an atomic no-replace rename and a contained recursive removal beneath one. `creates-anchored` reports only the first. A host that answers true implements `open-dir`, `create-new-in`, `append-in`, `remove-in`, `metadata-in` and `close-dir` under the trait's obligations (containment on every component of `relative` with no link followed, the secure-path rule on `open-dir`'s directory and everything above it, this user's own directories with no group or other write beneath it), and the core reaches the receipt only through them, releasing the directory with `close-dir` once, when the run ends or is abandoned. A host that answers false is never asked for them for a receipt: the core creates and appends to the receipt by path, which the host guards with the secure-path rule, and keeps every large record inline. Reading a declared tree goes through `open-dir-to-read`, `list-dir-in`, `metadata-in` and `read-in` whatever `creates-anchored` says, and the core releases that handle with `close-dir` as soon as the tree is digested, whether or not that succeeded; a host that cannot hold a directory open to read refuses `open-dir-to-read` with `other`, and the tree has no digest, so the run has no `inv` (spec §2.2). A handle `open-dir-to-read` issued refuses `create-new-in`, `append-in` and `remove-in`. Retention (spec §5.1) also needs `read-at-in`, `rename-in` and `remove-dir-all-in`, each under the trait's containment with no link followed: `rename-in` moves an entry, a link itself included, in one step that never replaces anything at the new name (Linux `renameat2` with `RENAME_NOREPLACE`, macOS `renameatx_np` with `RENAME_EXCL`; never plain `renameat`), and `remove-dir-all-in` walks the directory through descriptors, removing a link rather than following it. `supports-rename-in` and `supports-remove-dir-all-in` say whether the host keeps those two obligations; each is a capability query, answered without touching the filesystem, never learned by trying an operation and reading its error. The core asks both before a retention pass takes its lock, and a host that answers false to either has no retention, live or dry: the core never asks it to rename or remove a directory. A handle `open-dir-to-read` issued refuses both. A host that can do none of these refuses every directory-handle operation with `other`, and answers both queries false, as the trait's defaults do.

The two stub hosts show both answers on a real filesystem. [`posix_host.py`](../crates/parley-vous-wasm/test/posix_host.py) holds directories open with Python's `dir_fd` family (`openat`, `mkdirat`, `fstatat`, `unlinkat`, `linkat`), and reaches the platform's no-replace rename through `ctypes`, so it has every capability and answers true (a platform without that rename gets false from `supports-rename-in`); [`node-host.ts`](../crates/parley-vous-wasm/test/node-host.ts) runs on Bun's `node:fs`, which has no `openat`, so it has none: it answers all three queries false, refuses `open-dir-to-read`, and applies the secure-path rule in `create-new` and `append`, resolving the path one name at a time and judging each link in the directory that holds it before following it.

A value crosses by these rules, which are the canonical ABI's, and an adapter keeps every one:

- **Memory:** little-endian. A host re-reads the memory's buffer after every call into the module, `cabi_realloc` included, because a call may grow it.
- **Integers:** a `u32` (`max-len`, `fill`'s `len`, and every pointer and length) crosses as the `i32` with the same bits, so from 2^31 it arrives negative: read it as `x >>> 0` in JavaScript and `x & 0xFFFFFFFF` in Python. A `u64` crosses as the `i64` with the same bits.
- **Strings and lists:** a pointer and a count, never NUL-terminated; strings are UTF-8. A string or list the host returns, and each string inside a `list<string>`, is allocated in the module by `cabi_realloc(0, 0, align, size)`, with align 1 for bytes and strings and 4 for the array of a `list<string>`; the core owns it from then on and frees it. An empty one is still allocated that way: `cabi_realloc` returns a non-null, aligned pointer for size 0, and a null pointer is not allowed. What the core passes to an import is lent for the call only.
- **Codes:** an enum, a variant's case and a `result` or `option` discriminant are one byte in memory and an `i32` as a parameter, numbered by position, as Table 1g lists. When `append`'s `if-absent` is 0 `fail`, the core passes 0 as the access parameter, and the host ignores it.
- **Return areas and post-return:** an export that returns through a return area returns the address of one static buffer in the module, which the next such call overwrites. The host lifts the result, then calls that function's post-return export with the address, exactly once, before it calls any other export; a second call frees twice, and the module does not detect it.
- **Re-entry:** while an import is running, the host calls no export except `cabi_realloc`. The bridge holds its runs across calls, so a bridge function called from inside an import finds them in use and traps; calling `probe` or `conformance` there works today, but it is not part of the contract.
- **Trust:** the core does not check what a host lowers. In the shipped build, `wit-bindgen` lifts a string without checking it is UTF-8, and a code or discriminant without checking its range, so an invalid value is undefined behaviour: it is silently misread, not trapped (an `entry-kind` of 7 is accepted; an option discriminant of 2 reads as some). An adapter validates every value before it lowers it, and it is trusted as fully as the memory it can write, since a host that can write the module's memory can corrupt it anyway. A host that holds a name that is not UTF-8, such as a directory entry for `list-dir` or the value of an environment variable (in Python, a `str` decoded with `surrogateescape`), must return the `not-unicode` error of that operation (`fs-error-kind` or `env-error-kind`) and must not lower the bytes; the core defines no other result for it. An error message is lowered as text, with any invalid byte replaced. Stated plainly: a code out of range, an option discriminant other than 0 or 1, and invalid UTF-8 from a host are undefined, and are silently misread, not trapped. Only the failures in the next rule trap.
- **A failure no port reports:** a clock or randomness source that fails, a host fault, and a `fill` that returns other than `len` bytes are traps. The host throws out of the import; the call into the module fails with that error, or with a WebAssembly trap; the adapter reports the failure to its caller as an error of its own language, not as a protocol message. The module does not refuse calls after a failure, and its heap may be inconsistent, so the adapter itself stops using the instance and creates a new one.

Two runtime notes are for the adapters to keep. A wasmtime-py host sets `Config().macos_use_mach_ports = False` on its engine, as [`stub_host.py`](../crates/parley-vous-wasm/test/stub_host.py) does: without it, Apple's Python 3.9.6 is killed on the first call into the module (the owner's decision on flyingrobots/parley-vous#249). What else the setting changes for the host process is for the Python adapter (flyingrobots/parley-vous#218) to establish. Where the boundary has run: macOS arm64, in the spike and locally, and Linux only on CI's ubuntu runner; Windows is untested. The owner left Linux and Windows behaviour open.

> **Interface version: none, by the owner's decision of 2026-12-01 (flyingrobots/parley-vous#249).** The WIT package is `parley-vous:core`, with no version, so the import and export names carry none. The module is never shipped or swapped on its own: it is always bundled inside each adapter's package, built from the same commit as that adapter's lifting and lowering, so a mismatched pair cannot occur and the interface needs no version of its own. If a separate distribution of the module is ever proposed (a separate artifact, a cached download, a module the user supplies), a WIT package version (`parley-vous:core@X.Y.Z`) is required first. It would be a fourth version, kept apart from the spec, schema and package versions, and adding it renames every import and export.

How payloads beyond the ports cross this boundary, how operations are called and how exact values survive it is fixed by [ADR 0001: the bridge contract](adr/0001-the-bridge-contract.md), accepted by the owner on 2026-12-04 (flyingrobots/parley-vous#307). The payload types are generated from the bridge SDL (flyingrobots/parley-vous#330), and the `bridge` interface exports the writer's and reader's operations over them (flyingrobots/parley-vous#311, [The bridge](#the-bridge)); each package's migration onto it is pending, so no package calls it yet.

Table 1e lists the exports: three interfaces. `bridge` is the core's API, which a package calls; [The bridge](#the-bridge) gives each of its functions' contract. `probe` and `conformance` are the boundary's own checks. In `probe`, each function calls the port operation of the same name through the core's port trait, over the imports, and returns what the trait returned. A probe round trip proves transport and ownership, from the host's value through the trait to the host again, but not codes or field order: a host that lowers the import's answer and lifts the probe's result with the same wrong table gets its own value back. `conformance` checks those, against values fixed in the core (Tables 1h to 1j, below). A probe function's parameters cross as the import's do, except that a string or list the host passes is allocated with `cabi_realloc` and owned by the core from then on.

| Export | Core signature | Post-return |
| --- | --- | --- |
| `memory` | `memory` | none |
| `cabi_realloc` | `(old, old_size, align, new_size) -> ptr` | none |
| `cabi_realloc_wit_bindgen_0_63_0` | `(old, old_size, align, new_size) -> ptr` | none |
| `parley-vous:core/probe#read` | `(path, path_len) -> ret` | `cabi_post_parley-vous:core/probe#read` |
| `parley-vous:core/probe#read-at` | `(path, path_len, offset: i64, max_len) -> ret` | `cabi_post_parley-vous:core/probe#read-at` |
| `parley-vous:core/probe#metadata` | `(path, path_len) -> ret` | `cabi_post_parley-vous:core/probe#metadata` |
| `parley-vous:core/probe#list-dir` | `(path, path_len) -> ret` | `cabi_post_parley-vous:core/probe#list-dir` |
| `parley-vous:core/probe#canonicalize` | `(path, path_len) -> ret` | `cabi_post_parley-vous:core/probe#canonicalize` |
| `parley-vous:core/probe#create-dir-all` | `(path, path_len, access) -> ret` | `cabi_post_parley-vous:core/probe#create-dir-all` |
| `parley-vous:core/probe#create-new` | `(path, path_len, bytes, bytes_len, access) -> ret` | `cabi_post_parley-vous:core/probe#create-new` |
| `parley-vous:core/probe#append` | `(path, path_len, bytes, bytes_len, if_absent, if_absent_access) -> ret` | `cabi_post_parley-vous:core/probe#append` |
| `parley-vous:core/probe#hard-link` | `(existing, existing_len, new, new_len) -> ret` | `cabi_post_parley-vous:core/probe#hard-link` |
| `parley-vous:core/probe#remove-file` | `(path, path_len) -> ret` | `cabi_post_parley-vous:core/probe#remove-file` |
| `parley-vous:core/probe#remove-dir-all` | `(path, path_len) -> ret` | `cabi_post_parley-vous:core/probe#remove-dir-all` |
| `parley-vous:core/probe#write` | `(stream, bytes, bytes_len) -> ret` | `cabi_post_parley-vous:core/probe#write` |
| `parley-vous:core/probe#wall` | `() -> i64` | none |
| `parley-vous:core/probe#monotonic` | `() -> i64` | none |
| `parley-vous:core/probe#var` | `(name, name_len) -> ret` | `cabi_post_parley-vous:core/probe#var` |
| `parley-vous:core/probe#current-dir` | `() -> ret` | `cabi_post_parley-vous:core/probe#current-dir` |
| `parley-vous:core/probe#home-dir` | `() -> ret` | `cabi_post_parley-vous:core/probe#home-dir` |
| `parley-vous:core/probe#fill` | `(len) -> ret` | `cabi_post_parley-vous:core/probe#fill` |
| `parley-vous:core/probe#creates-anchored` | `() -> i32` | none |
| `parley-vous:core/probe#open-dir` | `(path, path_len) -> ret` | `cabi_post_parley-vous:core/probe#open-dir` |
| `parley-vous:core/probe#close-dir` | `(dir)` | none |
| `parley-vous:core/probe#create-new-in` | `(dir, relative, relative_len, bytes, bytes_len, access) -> ret` | `cabi_post_parley-vous:core/probe#create-new-in` |
| `parley-vous:core/probe#remove-in` | `(dir, relative, relative_len) -> ret` | `cabi_post_parley-vous:core/probe#remove-in` |
| `parley-vous:core/probe#metadata-in` | `(dir, relative, relative_len) -> ret` | `cabi_post_parley-vous:core/probe#metadata-in` |
| `parley-vous:core/probe#open-dir-to-read` | `(path, path_len) -> ret` | `cabi_post_parley-vous:core/probe#open-dir-to-read` |
| `parley-vous:core/probe#list-dir-in` | `(dir, relative, relative_len) -> ret` | `cabi_post_parley-vous:core/probe#list-dir-in` |
| `parley-vous:core/probe#read-in` | `(dir, relative, relative_len) -> ret` | `cabi_post_parley-vous:core/probe#read-in` |
| `parley-vous:core/probe#append-in` | `(dir, relative, relative_len, bytes, bytes_len) -> ret` | `cabi_post_parley-vous:core/probe#append-in` |
| `parley-vous:core/probe#read-at-in` | `(dir, relative, relative_len, offset: i64, max_len) -> ret` | `cabi_post_parley-vous:core/probe#read-at-in` |
| `parley-vous:core/probe#rename-in` | `(dir, from, from_len, to, to_len) -> ret` | `cabi_post_parley-vous:core/probe#rename-in` |
| `parley-vous:core/probe#remove-dir-all-in` | `(dir, relative, relative_len) -> ret` | `cabi_post_parley-vous:core/probe#remove-dir-all-in` |
| `parley-vous:core/probe#supports-rename-in` | `() -> i32` | none |
| `parley-vous:core/probe#supports-remove-dir-all-in` | `() -> i32` | none |
| `parley-vous:core/probe#digest-tree` | `(root, root_len) -> ret` | `cabi_post_parley-vous:core/probe#digest-tree` |
| `parley-vous:core/probe#place-receipt` | `(run, run_len) -> ret` | `cabi_post_parley-vous:core/probe#place-receipt` |
| `parley-vous:core/probe#retain` | `(tool, tool_len, keep: i64, dry_run) -> ret` | `cabi_post_parley-vous:core/probe#retain` |
| `parley-vous:core/conformance#send-known` | `()` | none |
| `parley-vous:core/conformance#expect-known` | `() -> ret` | `cabi_post_parley-vous:core/conformance#expect-known` |
| `parley-vous:core/conformance#known-fs-error` | `(kind, kind_len) -> ret` | `cabi_post_parley-vous:core/conformance#known-fs-error` |
| `parley-vous:core/conformance#known-metadata` | `(kind, kind_len) -> ret` | `cabi_post_parley-vous:core/conformance#known-metadata` |
| `parley-vous:core/conformance#known-entry-metadata` | `(kind, kind_len) -> ret` | `cabi_post_parley-vous:core/conformance#known-entry-metadata` |
| `parley-vous:core/conformance#known-var` | `(name, name_len) -> ret` | `cabi_post_parley-vous:core/conformance#known-var` |
| `parley-vous:core/conformance#known-stream-error` | `(stream, stream_len) -> ret` | `cabi_post_parley-vous:core/conformance#known-stream-error` |
| `parley-vous:core/bridge#direct-run` | `(request, request_len) -> ret` | `cabi_post_parley-vous:core/bridge#direct-run` |
| `parley-vous:core/bridge#writer-operation` | `(run, request, request_len) -> ret` | `cabi_post_parley-vous:core/bridge#writer-operation` |
| `parley-vous:core/bridge#rank-standalone` | `(request, request_len) -> ret` | `cabi_post_parley-vous:core/bridge#rank-standalone` |
| `parley-vous:core/bridge#canonical` | `(request, request_len) -> ret` | `cabi_post_parley-vous:core/bridge#canonical` |
| `parley-vous:core/bridge#compute-inv` | `(request, request_len) -> ret` | `cabi_post_parley-vous:core/bridge#compute-inv` |
| `parley-vous:core/bridge#scrub` | `(request, request_len) -> ret` | `cabi_post_parley-vous:core/bridge#scrub` |
| `parley-vous:core/bridge#redact-secrets` | `(request, request_len) -> ret` | `cabi_post_parley-vous:core/bridge#redact-secrets` |
| `parley-vous:core/bridge#validate-record` | `(request, request_len) -> ret` | `cabi_post_parley-vous:core/bridge#validate-record` |
| `parley-vous:core/bridge#open-standalone` | `(request, request_len) -> ret` | `cabi_post_parley-vous:core/bridge#open-standalone` |
| `parley-vous:core/bridge#digest-tree` | `(request, request_len) -> ret` | `cabi_post_parley-vous:core/bridge#digest-tree` |
| `parley-vous:core/bridge#retain-history` | `(request, request_len) -> ret` | `cabi_post_parley-vous:core/bridge#retain-history` |
| `parley-vous:core/bridge#identity` | `() -> ret` | `cabi_post_parley-vous:core/bridge#identity` |
| `parley-vous:core/bridge#plan-invocation` | `(declaration, declaration_len, configuration, configuration_len) -> ret` | `cabi_post_parley-vous:core/bridge#plan-invocation` |
| `parley-vous:core/bridge#identify-start` | `(declaration, declaration_len, configuration, configuration_len) -> ret` | `cabi_post_parley-vous:core/bridge#identify-start` |
| `parley-vous:core/bridge#reserve-start` | `(run) -> ret` | `cabi_post_parley-vous:core/bridge#reserve-start` |
| `parley-vous:core/bridge#complete-start` | `(run, resolution, resolution_len) -> ret` | `cabi_post_parley-vous:core/bridge#complete-start` |
| `parley-vous:core/bridge#run-state` | `(run) -> ret` | `cabi_post_parley-vous:core/bridge#run-state` |
| `parley-vous:core/bridge#start` | `(declaration, declaration_len, configuration, configuration_len) -> ret` | `cabi_post_parley-vous:core/bridge#start` |
| `parley-vous:core/bridge#emit` | `(run, request, request_len) -> ret` | `cabi_post_parley-vous:core/bridge#emit` |
| `parley-vous:core/bridge#capture` | `(run, request, request_len) -> ret` | `cabi_post_parley-vous:core/bridge#capture` |
| `parley-vous:core/bridge#uncaught` | `(run, request, request_len) -> ret` | `cabi_post_parley-vous:core/bridge#uncaught` |
| `parley-vous:core/bridge#input` | `(run, request, request_len) -> ret` | `cabi_post_parley-vous:core/bridge#input` |
| `parley-vous:core/bridge#end` | `(run, status) -> ret` | `cabi_post_parley-vous:core/bridge#end` |
| `parley-vous:core/bridge#abort` | `(run) -> ret` | `cabi_post_parley-vous:core/bridge#abort` |
| `parley-vous:core/bridge#close` | `(run) -> ret` | `cabi_post_parley-vous:core/bridge#close` |
| `parley-vous:core/bridge#read` | `(request, request_len) -> ret` | `cabi_post_parley-vous:core/bridge#read` |
| `parley-vous:core/bridge#load-receipts` | `(request, request_len) -> ret` | `cabi_post_parley-vous:core/bridge#load-receipts` |
| `parley-vous:core/bridge#plan-open` | `(request, request_len) -> ret` | `cabi_post_parley-vous:core/bridge#plan-open` |
| `parley-vous:core/bridge#plan-query` | `(request, request_len) -> ret` | `cabi_post_parley-vous:core/bridge#plan-query` |

_Table 1e. The module's exports. `cabi_realloc` allocates in the module; `cabi_realloc_wit_bindgen_0_63_0` is the same allocator under `wit-bindgen`'s versioned name, which an adapter does not call. Each probe function up to `supports-remove-dir-all-in` returns what the import of the same name returned, through the port trait, with the same layout (Table 1f); `write` alone returns the trait's `StreamError`, which names the stream. `digest-tree`, `place-receipt` and `retain` run a rule of the core over the imports: `write::digest_tree` with nothing excluded and no secret; `write::place_receipt` with no secret, which lets go of the directory it held before it returns (`placed.anchored` says whether it held one); and `Run::retain` for one run of the tool named, which declares `delete` bookkeeping over its receipt directory, keeps the `keep` newest receipts (0 is refused before any import is called) and ends, returning the retention outcome as the core's `Debug` prints it, for a test to read. Tests check that the module exports exactly these, with these core signatures, and the interface exports' parameter names, results and post-return functions are computed from the WIT._

Each bridge function returns a `list<u8>` through a return area (Table 1f's last row), and takes its payloads as `list<u8>` parameters, which the host allocates with `cabi_realloc` and the core owns from then on; `run` is a `u32` and `status` a `u8`, each one `i32` parameter. Whether `probe` and `conformance` stay in the shipped module, where each adapter can run them, is decided by the packages' migrations (flyingrobots/parley-vous#243, flyingrobots/parley-vous#218). Table 1f gives the layout of every value that crosses through a return area.

| Type | Size | Align | Offsets |
| --- | --- | --- | --- |
| `result<list<u8>, fs-error>`, `result<string, fs-error>`, `result<list<string>, fs-error>` | 32 | 8 | `case 0, ok.ptr 8, ok.len 12, err.kind.case 8, err.kind.short-write 16, err.message.ptr 24, err.message.len 28` |
| `result<file-metadata, fs-error>` | 32 | 8 | `case 0, ok.kind 8, ok.len 16, ok.modified 24, err.kind.case 8, err.kind.short-write 16, err.message.ptr 24, err.message.len 28` |
| `result<_, fs-error>` | 32 | 8 | `case 0, err.kind.case 8, err.kind.short-write 16, err.message.ptr 24, err.message.len 28` |
| `result<dir-handle, fs-error>` | 32 | 8 | `case 0, ok 8, err.kind.case 8, err.kind.short-write 16, err.message.ptr 24, err.message.len 28` |
| `result<entry-metadata, fs-error>` | 40 | 8 | `case 0, ok.case 8, ok.entry.kind 16, ok.entry.len 24, ok.entry.modified 32, ok.link 16, err.kind.case 8, err.kind.short-write 16, err.message.ptr 24, err.message.len 28` |
| `result<placed, string>` | 16 | 4 | `case 0, ok.path.ptr 4, ok.path.len 8, ok.anchored 12, err.ptr 4, err.len 8` |
| `result<_, string>` | 12 | 4 | `case 0, err.ptr 4, err.len 8` |
| `result<string, string>` | 12 | 4 | `case 0, ok.ptr 4, ok.len 8, err.ptr 4, err.len 8` |
| `result<_, stream-error>` | 16 | 4 | `case 0, err.stream 4, err.message.ptr 8, err.message.len 12` |
| `result<option<string>, env-error>` | 16 | 4 | `case 0, ok.case 4, ok.some.ptr 8, ok.some.len 12, err.kind 4, err.message.ptr 8, err.message.len 12` |
| `result<string, env-error>` | 16 | 4 | `case 0, ok.ptr 4, ok.len 8, err.kind 4, err.message.ptr 8, err.message.len 12` |
| `list<u8>`, `list<string>`, `string` | 8 | 4 | `ptr 0, len 4` |

_Table 1f. The return areas, and a string inside a `list<string>`, each an 8-byte (pointer, length) pair at align 4. Each offset is a byte from the area's address, named by its path through the type: `case` is a variant's, `result`'s or `option`'s discriminant (0 for ok or none), a field or case name leads to what it holds, and an enum's code is at its own name. `short-write` is the `u64` `written`, unused for the other kinds; `modified`, and `link`'s `s64`, are nanoseconds since the Unix epoch; a `dir-handle` is a `u32` and a `bool` one byte. A test computes these from the WIT by the canonical ABI's rules and fails on any difference._

The integer codes are fixed by the order of the cases in the WIT, so reordering a case is a breaking change to every adapter. Table 1g lists them.

| WIT type | Port type | Codes |
| --- | --- | --- |
| `stream-name` | `StreamName` | 0 `stdout`, 1 `stderr` |
| `access` | `Access` | 0 `default`, 1 `owner-only` |
| `if-absent` | `IfAbsent` | 0 `fail`, 1 `create`, whose access code is the next parameter |
| `entry-kind` | `EntryKind` | 0 `file`, 1 `directory`, 2 `other` |
| `entry-metadata` | `Metadata`, as `metadata-in` reports it | 0 `entry` (with its `file-metadata`), 1 `link` (with when it was made) |
| `fs-error-kind` | `FsErrorKind` | 0 `not-found`, 1 `already-exists`, 2 `short-write` (with `written`), 3 `not-unicode`, 4 `invalid-path`, 5 `other` |
| `env-error-kind` | `EnvErrorKind` | 0 `not-unicode`, 1 `unavailable` |

_Table 1g. The integer codes of the enums and variants that cross. They are the cases' positions in the WIT, and a test holds this table to them._

Every adapter runs the conformance exports through its own lifting and lowering code, with a recording implementation of the ports in place of its operating-system one, never its real filesystem: `send-known` names paths under `/known`. Each check compares with a value fixed somewhere other than the host's own tables: the core matches by Rust variant and field name, and the host by literals from Tables 1h to 1j. It fails even when it lowers and lifts with the same wrong table. The conformance exports call all 33 operating-system port imports. The shared bridge transcript separately exercises the callback import using exact request and response bytes. The port checks detect these mistakes: permutes the codes of an enum, a variant or an option's or result's discriminant (Table 1g); swaps two same-sized fields, such as `file-metadata`'s `len` and `modified`; passes `hard-link`'s `existing` and `new`, or `rename-in`'s `from` and `to`, the wrong way round; binds an import to another import, such as `remove-file` to the recursive removal or `read-in` to `list-dir-in`; never returns a value from `home-dir`; reads `max-len`, `wall`, `monotonic` or a `dir-handle` with the wrong signedness; or lowers the ok or the error branch of any result shape at the wrong offsets (Table 1f). The checks do not show that a host acts on its filesystem as the trait documents, that it returns every error kind from every operation, or that it refuses an invalid value, which is why an adapter also tests each operation with its own recording host. `send-known` calls imports with the arguments of Table 1h, each path naming the value it carries; the host records them and compares.

| Import called | Arguments, in order |
| --- | --- |
| `create-dir-all` | `/known/access/default`, `default`; then `/known/access/owner-only`, `owner-only` |
| `create-new` | `/known/access/default`, the bytes `default`, `default`; then `/known/access/owner-only`, the bytes `owner-only`, `owner-only` |
| `append` | `/known/if-absent/fail`, the bytes `fail`, `fail`; then `/known/if-absent/create-default`, the bytes `create-default`, `create(default)`; then `/known/if-absent/create-owner-only`, the bytes `create-owner-only`, `create(owner-only)` |
| `hard-link` | `/known/link/existing`, `/known/link/new` |
| `remove-file` | `/known/remove/file` |
| `remove-dir-all` | `/known/remove/dir-all` |
| `write` | `stdout`, the bytes `stdout`; then `stderr`, the bytes `stderr` |
| `read-at` | `/known/window`, offset 0x0102030405060708, max-len 0x80000001 |
| `fill` | 33; the host returns 33 bytes |
| `open-dir` | `/known/open-dir` |
| `open-dir-to-read` | `/known/open-dir-to-read` |
| `close-dir` | 0x80000001 |
| `create-new-in` | 0x80000002, `access/default`, the bytes `default`, `default`; then 0x80000002, `access/owner-only`, the bytes `owner-only`, `owner-only` |
| `append-in` | 0x80000003, `append-in`, the bytes `append-in` |
| `remove-in` | 0x80000004, `remove-in` |
| `metadata-in` | 0x80000005, `metadata-in` |
| `list-dir-in` | 0x80000006, `list-dir-in` |
| `read-in` | 0x80000007, `read-in` |
| `read-at-in` | 0x80000009, `read-at-in`, offset 0x0102030405060708, max-len 0x80000001 |
| `rename-in` | 0x8000000A, `rename-in/from`, `rename-in/to` |
| `remove-dir-all-in` | 0x8000000B, `remove-dir-all-in` |

_Table 1h. What `send-known` sends, in this order; it ignores the answers, so a host answers ok, with any handle but 0 for `open-dir` and `open-dir-to-read`. Each handle names the import it is sent to, and each is above 2^31. The max-len is above 2^31, so it also checks that the host reads a `u32` unsigned. `hard-link`'s two names are the same type and size, so the order shows only in what they name; `remove-file` and `remove-dir-all` take one path each, so the import they land on is what the recording shows._

`expect-known` calls imports and compares each answer with the core's own value. The host answers from the fixture of Table 1i; the core returns one line per mismatch, naming the call and the field (`metadata /known/file: len`), and an empty list when every answer matched. It asks every import that has an error branch for that branch, once for each result shape the host lowers (`result<_, fs-error>`, `result<list<u8>, fs-error>`, `result<file-metadata, fs-error>`, `result<list<string>, fs-error>`, `result<string, fs-error>`, `result<_, string>`, `result<option<string>, env-error>` and `result<string, env-error>`), so a host that lowers an error at the wrong offsets fails. It makes its calls in the order of Table 1i, row by row and left to right, except that the `list-dir` and `canonicalize` rows come before the `/known/ok` row and the `var` row after the `remove-file` row. A test holds the core to that order (`EXPECTED` in [`crates/parley-vous-wasm/test/known.ts`](../crates/parley-vous-wasm/test/known.ts)), because `current-dir` and `home-dir` take no argument: the host answers them by the position of the call.

| Import called | With | The host answers |
| --- | --- | --- |
| `metadata` | `/known/file`; `/known/directory`; `/known/other` | `file`, len 0x0102030405060708, modified -2; `directory`, len 0x1112131415161718, modified -3; `other`, len 7, modified 9 |
| `read` | `/known/bytes` | The bytes 00 01 02 ff |
| `read` | `/known/err/<kind>`, for each kind in Table 1g's order | An error of that kind with the message `<kind>`; `short-write`'s `written` is 0x1122334455667788 |
| `create-dir-all`, `create-new`, `append`, `hard-link`, `remove-file`, `remove-dir-all` | `/known/ok` | Ok |
| `list-dir` | `/known/names` | `a`, the empty string, `é` |
| `canonicalize` | `/known/canonical` | `/canonical/é` |
| `var` | `UNSET`; `SET`; `NOT-UNICODE`; `UNAVAILABLE` | none; some `v — é`; a `not-unicode` error with the message `not-unicode`; an `unavailable` error with the message `unavailable` |
| `read-at`, `metadata`, `list-dir`, `canonicalize`, `create-dir-all`, `create-new`, `append`, `hard-link` (this path is its `existing`), `remove-dir-all` | `/known/err/short-write` | An error of kind `short-write` with the message `short-write`; `written` is 0x1122334455667788 |
| `remove-file` | `/known/err/<kind>`, for each kind in Table 1g's order | An error of that kind with the message `<kind>`; `short-write`'s `written` is 0x1122334455667788 |
| `creates-anchored`, called twice | Nothing | true; then false |
| `supports-rename-in`; `supports-remove-dir-all-in` | Nothing | true; false |
| `open-dir`; `open-dir-to-read` | `/known/handle` | 0xF0000001; 0xF0000002 |
| `metadata-in` | 0x80000008, `file`; then `link` | An `entry`: `file`, len 0x3132333435363738, modified -6; then a `link` made at -7 |
| `list-dir-in` | 0x80000008, `names` | `a`, the empty string, `é` |
| `read-in` | 0x80000008, `bytes` | The bytes 00 01 02 ff |
| `read-at-in` | 0x80000008, `bytes`, offset 0, max-len 4 | The bytes 00 01 02 ff |
| `create-new-in`, `append-in`, `remove-in`, `remove-dir-all-in` | 0x80000008, `ok` | Ok |
| `rename-in` | 0x80000008, `ok`, `to` | Ok |
| `open-dir`, `open-dir-to-read` | `/known/err/short-write` | An error of kind `short-write` with the message `short-write`; `written` is 0x1122334455667788 |
| `metadata-in`, `list-dir-in`, `read-in`, `create-new-in`, `append-in`, `remove-in`, `read-at-in`, `remove-dir-all-in`, `rename-in` (this name is its `from`) | 0x80000008, `err/short-write` | An error of kind `short-write` with the message `short-write`; `written` is 0x1122334455667788 |
| `current-dir`, called three times | Nothing | `/cwd/é`; then a `not-unicode` error with the message `not-unicode`; then an `unavailable` error with the message `unavailable` |
| `home-dir`, called four times | Nothing | none; then some `/home/é`; then a `not-unicode` error with the message `not-unicode`; then an `unavailable` error with the message `unavailable` |
| `write` | `stdout` with the bytes `accept`; `stderr` with the bytes `refuse` | Ok; refused with the message `refused` |
| `wall`, `monotonic` | Nothing | -9223372036854775807 (i64's minimum plus one); 18446744073709551614 (u64's maximum less one) |
| `fill` | 4 | The bytes 01 02 03 04 |

_Table 1i. The fixture a host gives `expect-known`: a path under `/known/err/` is answered by every filesystem operation with an error of the kind it names, and a path under `/known/ok` with ok; beneath a handle, a `relative` under `err/` and `ok` are answered the same way, `rename-in` by its `from` (its `to` is `to`, and `read-at-in` in the error row asks for offset 0, max-len 1). Every same-sized field holds a different value, so two swapped fields show as a mismatch._

The `known-*` exports go the other way: each returns a value the core builds by name, and the host lifts it and compares with Table 1j.

| Export | Called with | Returns |
| --- | --- | --- |
| `known-fs-error` | Each `fs-error-kind` name | An error of that kind with the message `known <kind>`; `short-write`'s `written` is 0x1122334455667788 |
| `known-metadata` | `file`; `directory`; `other` | `file`, len 0x0A0B0C0D0E0F1011, modified -4; `directory`, len 0x2122232425262728, modified -5; `other`, len 11, modified 13 |
| `known-entry-metadata` | `file`; `link` | An `entry`: `file`, len 0x4142434445464748, modified -8; a `link` made at -9 |
| `known-var` | `unset`; `set`; `not-unicode`; `unavailable` | Ok none; ok some `known — é`; a `not-unicode` error with the message `known not-unicode`; an `unavailable` error with the message `known unavailable` |
| `known-stream-error` | `stdout`; `stderr` | A `stream-error` for that stream with the message `known <stream>` |

_Table 1j. What the `known-*` exports return. A name the core does not know gives an `other` error, or an `unavailable` one for `known-var`, with the message `unknown name`._

CI's `cargo` job builds the module with `cargo build -p parley-vous-wasm --target wasm32-unknown-unknown --profile wasm` and checks it in these ways. `wasm-tools component new` wraps it as a component, which refuses an import the module's embedded world does not declare, a missing export and a wrong core signature, but not an extra export; the export tests refuse that. `wasm-tools component targets` refuses a component whose types differ from the checked-in world. The world the module embeds is compared with the checked-in file too, which shows only that the build used it. Tests hold Tables 1d to 1j to the WIT, the module and the known values: the codes of Table 1g are the cases' positions, the layouts of Table 1f are computed by the canonical ABI's rules from `wasm-tools component wit wit/ --json`, the names and core signatures of Tables 1d and 1e are the module's, Table 1d's parameter names, their order and its WIT signatures are computed from the WIT, and every value in Tables 1h to 1j is the one the conformance tests run the module against. In CI, where `PARLEY_VOUS_REQUIRE_WASM=1`, a suite whose module or WIT JSON is missing fails rather than skips. A Bun test ([`crates/parley-vous-wasm/test/`](../crates/parley-vous-wasm/test/)) and a Python test under `wasmtime` run the conformance checks, round-trip every operation through a stub host (each error kind, and an empty, a large and a non-ASCII value), and compare each stub's lowering with byte images from Tables 1f and 1g. So every adapter implements one boundary, and a change to it fails CI before it reaches one.

### The bridge

The `bridge` interface is the core's API for a package ([ADR 0001](adr/0001-the-bridge-contract.md), flyingrobots/parley-vous#311). The core implements it once, in [`parley_vous_core::bridge`](../crates/parley-vous-core/src/bridge/mod.rs), whose `Bridge` the Rust facade calls directly; [`crates/parley-vous-wasm`](../crates/parley-vous-wasm/src/bridge.rs) only hands each function's bytes to it over the imports and returns its bytes unaltered. Every payload is the bytes of one UTF-8 JSON object of a type generated from [`spec/parley-vous-bridge.graphql`](../spec/parley-vous-bridge.graphql), whose schema is `generated/bridge/<Type>.schema.json`.

| Function | Takes | Returns | What it does |
| --- | --- | --- | --- |
| `identity` | nothing | `Identity` | The core's package version and the `schemaSetDigest` and `bridgeSetDigest` of `generated/manifest.json` it was built with. A package checks them, and the SHA-256 of the module's bytes it pins, before any other call. It touches no port |
| `direct-run` | `DirectRunRequest` | `StartOutcome` | Attach a writer to a receipt the caller has already opened. |
| `writer-operation` | run, `WriterOperationRequest` | `EmitOutcome` | Apply a writer operation to the open run and return its delivery status. |
| `rank-standalone` | `StandaloneRankRequest` | `StandaloneRankOutcome` | Rank or fold loaded records without opening a new read. |
| `digest-tree` | `DigestTreeRequest` | `DigestTreeOutcome` | Digest the included tree entries relative to a held directory. |
| `retain-history` | `RetainHistoryRequest` | `RetainHistoryOutcome` | Apply the history retention policy to an explicit directory. |
| `plan-invocation` | `ToolDeclaration`, `StartConfiguration` | `InvocationPlan` | Selects the command, arguments, credential source names and writer flags using the same parser as start. It touches no port and issues no handle. The package runs its callbacks and passes the resulting data or argument failure to start. |
| `identify-start` | `ToolDeclaration`, `StartConfiguration` | `StartOutcome` | Checks the run identity and early startup failures before credentials are resolved. Success issues a pending handle. |
| `reserve-start` | pending handle | `StartOutcome` | Places the receipt and opens history before the host resolves arguments and inputs. |
| `complete-start` | pending handle, `StartupResolution` | `StartOutcome` | Bootstraps from the same reservation, or abandons it and reports startup failure. The host may abort a pending handle to release it. |
| `run-state` | run handle | `RunState` | Observes sink failures, records refused after redaction, and the count withheld from history. Available until close. |
| `start` | `ToolDeclaration`, `StartConfiguration` | `StartOutcome` | Starts a run by the writer's rules in order: the writer's flags and the command, the declared secrets' values from `argv` and the environment, for a discovery run a check that the declaration can be described, then the run id, the receipt, the bootstrap line and the head; the run holds every schema document the tool declared. Before discovery or handler entry it applies the optional receipt retention count, then the active history stream’s retention, under the head’s declared bookkeeping. `argv` is the arguments after the program's name; the head's `argv` puts the tool's name first. A package can attest the names of logical credential sources resolved for the selected command and pass buffered captures for the core to record after its head, before retention and discovery. An ordinary run accepts resolved arguments and input declarations. With inputs, `inv` is deferred until settlement, including when the caller supplies an early hint. Discovery uses its own resolved question, declares no inputs, writes its lines and ends here |
| `emit` | a run handle, `EmitRequest` | `EmitOutcome` | Writes one record of an open run, which states a complete `_schema` pair and no `t`, `seq` or `run`, through `Run::emit_with_receipt_extra`. Optional `receiptExtra` supplies members for the receipt alone. The answer carries the line as written, `receiptCopy` when the core constructed a distinct receipt copy, and the `sidecar` line when stored beside the receipt |
| `capture` | a run handle, `CaptureRequest` | `EmitOutcome` | Writes console or Python stream text as a receipt-only `receipt.step`. The core chooses the fields, scrubs their values and leaves both protocol streams untouched. |
| `uncaught` | a run handle, `UncaughtRequest` | `EmitOutcome` | Reports a handler exception, an outer writer failure or an intercepted exit as `uncaught.exception`, `uncaught.writer_failure` or `uncaught.exit`. The core scrubs the supplied problem, remedy and optional receipt-only `detail.stack` or `detail.traceback`. A reported outer fault ends with 2. A lost original diagnosis fixes status at 4, whether the outer error can be written (`reporting_failure_v1`) or only the loss can be recorded (`unreported_v1`). |
| `input` | a run handle, `InputRequest` | `InputOutcome` | Reads or supplies exact input bytes, marks a path unreadable, opts a declared file into end-time digesting, or settles all descriptors before end. The native ledger owns the digest and warning policy. |
| `end` | a run handle, the tool's status (`u8`) | `EndOutcome` | Ends the run (`Run::end`): the status the process exits with and the `end` line. The handle stays open until `close` |
| `abort` | a run handle | `AbortOutcome` | Gives the run up without an `end` (`Run::abort`), its receipt first, and closes the handle; `left` names every part of the bundle that remains or may remain. An ended run is only closed |
| `close` | a run handle | `CloseOutcome` | Closes the handle of an ended run. A run that has not ended stays open |
| `load-receipts` | `ReadLoadRequest` | `ReadLoadOutcome` | Reads one named receipt or history file, or discovers and merges receipts. Uses the filesystem, environment and optional validator and writes no stream or receipt. |
| `plan-open` | `OpenPlanRequest` | `OpenPlanOutcome` | Plans the supplied question and record ids, without a run or any port access. An accepted plan includes its derived budget and ordered ids. A refused plan includes every reason, remedy and governing section. |
| `plan-query` | `QueryPlanRequest` | `QueryPlanOutcome` | Plans a ranked question and reports all refusals, without accessing any host port. |
| `read` | `ReadRequest` | `ReadAnswer` | The optional `reader` names the package and version that record the read. When omitted, the core uses its own identity. A ranked query returns the exact emitted lens line in `answer`. A query with `records` uses `read::open_records` and returns one outcome per requested ID in `opened`, preserving order and repeated IDs. Both paths record the query in the read’s own run. A drill-down with `complete: true` returns its recorded identity, requested IDs, outcome counts or deadline decline, and the load it actually used. Opened results refer into that load by sequence. The caller can supply history segments, sidecar and validation settings, and the JavaScript number profile in `load`. The `recorded` field reports whether the receipt confirmed the query record. |

_Table 1k. The bridge's functions. The WIT documents each beside its signature, and `parley_vous_core::bridge` documents each in full._

A package that migrates to the Wasm core stages the build with `bun scripts/pack-core.ts <module.wasm> <package-core-directory>`. The packer calls the actual module's `identity` export with host ports that refuse every operation. It checks the core version and the two schema digests against the release tree, then writes `parley-vous.wasm` and `identity.json`. Keep the identity file in the release tree so the gate has an independent record of the expected module bytes. The npm package declares `"parleyVousCore": "core"` in its manifest and includes the directory in `files`. The wheel carries both resources under `parley_vous/core/`.

The Linux Cargo job produces the distribution module with the repository's pinned toolchain. Both packed writer jobs download its `parley-vous-core-wasm` artifact. To reproduce the package on another host, download the artifact from the checks run for that commit and set `PARLEY_VOUS_WASM_MODULE` to its extracted `parley_vous_wasm.wasm` before running the package build. The build verifies the file against the digest in the release tree. Independent macOS and Linux compilations can produce different module bytes.

At load time the package hashes the module bytes, instantiates that same snapshot, and compares the core's first response with its recorded version, protocol schema digest and bridge schema digest. A byte mismatch gives `bridge.core_digest_mismatch`. A disagreement in the exported identity gives `bridge.schema_set_mismatch`. The Rust adapter links the core directly and records its version and schema digests in `core-identity.json` inside the crate.

From the release checkout, `bun run release-gate -- verify-core <packed-file>` checks the identity in an npm tarball, PyPI wheel or Rust crate against the appropriate package's release-tree pins. The npm publication gate also runs the identity check when packing a migrated package. The `verify-core` subcommand checks identity alone. The coordinated release workflow runs its other eligibility and consumer checks before it publishes any package.

The calling rules are ADR 0001's:

- **Handles:** a run handle is a `u32` the core issues from 1, never 0 and never twice in one instance, so a closed handle stays refused and a stale one cannot name a newer run. At most 2^31-1 are issued; then `start` answers `bridge.handles_exhausted` and starts nothing. A run is held from `start` until `close` after its `end`, or `abort`.
- **Outcomes, not traps:** every answer the protocol defines is a value in the result, with a stable `code` and, where it names members, sorted JSON Pointers and never a value; no function returns a WIT error. A trap is a host or runtime failure (an import that throws, a panic, memory exhausted, a host that re-enters an export from an import), after which the adapter discards the instance and every run it held; a run's receipt stays as the core last wrote it.
- **Reading a payload:** the bytes must be UTF-8 with no byte-order mark and one JSON value with no repeated member name and no key `serde_json` reserves (for a number held as text or for raw JSON) at any depth, read by `messages::from_line` (`bridge.payload_unreadable` otherwise); the value must be an object (`bridge.payload_invalid` naming `""`); a payload is not a message, so a `_schema` member that is a complete pair is `bridge.unknown_schema`, naming the payload type in `expected` and the pair as written in `given`, and any other is `bridge.payload_invalid` naming `/_schema`, `/_schema/id` or `/_schema/version`; and it must be valid against its generated schema, evaluated by the core's own evaluator, which compares numbers exactly (`bridge.payload_invalid` naming every member that fails). An embedded protocol message is a JSON object carried as it is: its numbers keep their text, `null` stays apart from absence, and its `_schema` pair is the operation's to judge.
- **Writing a result:** the generated type, with each protocol message it carries spliced in as the exact text the run wrote, so a line in a result is byte for byte the line the stream and the receipt took. An adapter compares a result, or reads it with a reader that keeps every number exact; never with a lossy JSON parser.

| Code | From | Meaning |
| --- | --- | --- |
| `invocation.planned` | `plan-invocation` | The selection is ready for argument and credential resolvers. A startup refusal is reported by calling start with the original arguments. |
| `run.started` | `direct-run` | The core attached to the open receipt. The caller writes the bootstrap explicitly. |
| `read.rule_applied` | `rank-standalone` | The reader applied the requested rule to the supplied records. |
| `tree.digested` | `digest-tree` | The digest covers the included entries. |
| `input.unreadable` | `digest-tree` | The core could not complete the tree walk. No digest is available. |
| `history.retained` | `retain-history` | The names identify the segments removed. |
| `history.planned` | `retain-history` | The names identify the segments selected by a dry run. |
| `history.not_performed` | `retain-history` | The core declined to run retention. |
| `run.started` | `start` | The run started and is open: `run` is its handle and `line` its bootstrap line. `left` lists every path placement may have left, or is empty. Keep these paths even after `abort`: their owner may be unknown and callers must never delete them. |
| `run.discovered` | `start` | `--schema` or `--help`: the bootstrap, `command` and `schema` lines and `end` were written; `status` is 0, or 4 when a sink failed. `left` reports placement paths as for `run.started`. |
| a `startup.` code | `start` | The run could not start (spec §3.2): `status` 3, and the `startup.failed` line once stderr took it; when stderr refused it, no line and `stderrRefused` true. Nothing on stdout and no receipt. `start` refuses this way a declaration with two documents for one tool-owned pair (`startup.declaration_invalid`, as discovery does) and a declared variable that is not text (`startup.arguments_invalid`); every secret value already known stays secret in that line. One start reads each environment variable, the working directory and the home directory once, so the declared secrets and placement agree on every value |
| a `startup.` code | `read` | The read's own run could not start (spec §3.2): the code alone, with no `status`, no line and no `stderrRefused` |
| `run.abandoned` | `start`, `read` | The run bootstrapped and its head could not be built or written: it was taken back, and `left` names every part of it that remains or may remain (`start` also gives `status` 4 and appends the paths placement may have left) |
| `port.clock_refused` | `start`, `emit`, `end`, `read` | The clock read a time no line can hold (spec §5.4) |
| `input.read`, `input.supplied`, `input.marked_unreadable`, `input.marked_at_end` | `input` | Records the observation for a declared path. A read returns exact bytes in lowercase hex. |
| `input.finalised` | `input` | Returns scrubbed descriptors in declaration order on first settlement and an empty array on subsequent calls. End settles automatically. |
| `input.read_failed` | `input` | Records an unreadable input and returns the filesystem port error kind. |
| `input.not_declared`, `input.is_stdin`, `input.is_tree`, `input.bad_code`, `input.ambiguous`, `input.settled` | `input` | The native ledger refused the observation. |
| `write.failure_recorded` | `uncaught` | The package reported lost diagnostic output through `unreported_v1`. The run stays open, and end records status 4. No diagnostic line was delivered. |
| `bridge.callback_unavailable` | `start`, `read` | A callback slot was requested without a package dispatcher. No run has started. |
| `write.written` | `emit` | The record was written, and the receipt confirmed its copy |
| `write.unconfirmed` | `emit` | The receipt did not confirm the record's copy (`write::Emitted::receipt` false, spec §5.4): the receipt may or may not hold it, and the run ends with status 4. `line` is the line the run constructed for the record; the code says nothing of whether a stream took it |
| a `write.` refusal | `emit`, `end`, `read` | The writer refused: `write.unrepresentable`, `write.invalid`, `write.owned_member`, `write.no_event`, `write.no_schema`, `write.event_carries_secret`, `write.reserved_event`, `write.wrong_route`, `write.out_of_order`, `write.reserved_status`, `write.pointer_carries_secret`, `write.after_end`, `write.status_contradicts_error`, `write.secrets_differ`, `write.copies_disagree`, `write.too_deep`, `write.slot_bound`, `write.empty_output_field`, one per `write::Refusal`, with pointers under `/record` or the `/receiptExtra` input that supplied the field. A disagreement names the conflicting receipt member. `write.unrepresentable` also carries `tokens`, each number no double states as written, and `withheld`, how many more were left out because each is or holds a declared secret. What the run does about it is `Run::emit`'s or `Run::end`'s |
| `redaction.schema_conflict`, `redaction.schema_unchecked` | `emit` | The record was withheld in place (spec §5.3): the run ends with status 4 |
| `run.ended` | `end` | The run ended: `status` is the exit status and `line` the `end` line |
| `run.aborted` | `abort` | The run was given up and its handle closed |
| `run.closed` | `close` | The handle was closed |
| `read.recorded` | `read` | The read ended and its receipt confirmed the query record. A ranked read returns its emitted lens line in `answer`. A drill-down returns ordered outcomes in `opened`. Both return `status` and `recorded` |
| `read.unrecorded` | `read` | As `read.recorded`, but the receipt did not confirm the query record: `recorded` false and `status` 4; the next read may not find it. A read that fails after its query was written answers its failure's code with `recorded` too |
| a `query.` code | `read` | `read::plan_query` refused the question, naming each field it refused under `/query`; nothing is written |
| `query.planned`, `query.refused` | `plan-query` | The planner returns the accepted question with its defaulted-budget flag, or every refusal in order. |
| `open.planned`, `open.refused` | `plan-open` | The pure planner returns the accepted question and record IDs, or every refusal in order. |
| `open.records_missing`, `open.records_invalid` | `read` | The drill-down refused the requested IDs before opening a receipt |
| `query.over_budget` | `read` | The read ran and was recorded, and declined on its budget (spec §9): `status` 2, or 4 when a sink failed, and `recorded`. It wrote no digest |
| `read.validator_failed` | `read` | Validation of a merged record threw or returned an invalid reply. The read reports the failure on its own run and returns its terminal status. |
| `read.receipts_unlocatable` | `read` | The receipts could not be located: the read's run said so and ended with `status` |
| `read.environment_unreadable` | `read` | A declared secret's variable could not be read; nothing is written. A working directory that cannot be read is a startup failure (`startup.receipt_unwritable`, one `startup.failed` line, spec §3.2) |
| `bridge.payload_unreadable`, `bridge.payload_invalid` | every function that takes a payload | The payload is not one; the pointers name what does not match, never a value. `emit` also refuses a record with no complete `_schema` pair, and `read` a query record that is not a `query`, has a member it may not carry, or holds a question member of the wrong JSON type |
| `bridge.unknown_schema` | every function that takes a payload | A complete `_schema` pair the operation does not take (ADR 0001 Table 7): on a payload itself, or on `read`'s query record when it is not `parley-vous.query@1.0.0`. The pointer names the member; `expected` is what the operation takes there (the payload type's name, such as `StartConfiguration`, or the `id@version` of the message it expects), and `given` the pair as written, two strings and no other value |
| `bridge.unknown_handle` | `emit`, `end`, `abort`, `close` | The handle names no run this instance holds; after a `close`, an adapter takes it as success |
| `bridge.run_open` | `close` | The run has not ended; it stays open, for `end` or `abort` |
| `bridge.handles_exhausted` | `start` | Every handle has been issued; nothing was started |

_Table 1l. The bridge's outcome codes, each in the format `parley-vous-code`; the operations' and the `bridge.` codes are constants of `parley_vous_core::bridge`. An adapter passes a code it does not know through under that code, and never maps it to success. A `bridge.` code is never a line in a receipt._

A package registers synchronous slots for human rendering or history projection before starting a run. The core invokes a slot with a `HookRequest` and expects a `HookReply` for the same versioned contract. The package passes exact UTF-8 JSON bytes in both directions. A tool callback exception returns `failed`; a host import failure traps and the instance is discarded. A callback cannot re-enter its bridge instance.

A drill-down can register a synchronous validator in `ReadLoadOptions.validatorSlot`. The core sends a `ReaderValidationRequest` and reads a `ReaderValidationReply`. It asks about non-envelope numeric spellings before merging. If this callback fails, the load reports that source as unreadable and continues with the other files. The core then asks the validator about each merged record. An exception in this phase ends the read with `uncaught.exception` and a receipt-only stack. Console output from either callback becomes a receipt step.

- `human_v1` receives a redacted record and returns `render` with text or `default_prose`. The core scrubs returned text again. Malformed replies and failed callbacks disable the custom renderer and trigger the writer’s fallback warning.
- `history_v1` receives a copy and returns `project` with a record, `withhold`, or `refuse` with a diagnostic. The core restores the envelope, validates the result for the original schema, checks secret values and handles withheld lines. The source and name supplied at start identify the transform. The built-in declared-value and suspected-secret transforms run inside Rust.


`crates/parley-vous-core/tests/bridge_api.rs` holds the core to these, natively, and runs the call script [`fixtures/bridge/calls.jsonl`](../crates/parley-vous-core/tests/fixtures/bridge/calls.jsonl) against an in-memory, path-based host whose clock is fixed and whose randomness is xorshift32 from a fixed state; its results, streams and files are the fixtures beside it. The Bun and Python stub hosts ([`bridge.test.ts`](../crates/parley-vous-wasm/test/bridge.test.ts), [`test_bridge.py`](../crates/parley-vous-wasm/test/test_bridge.py)) give the module the same host and get the same bytes.

## What is built

The core holds part of the protocol's rules, and the TypeScript and Python packages still run their own engines. Table 2 lists each part with its state, checked on 2026-12-04 against `main` at commit `5767fd7`; Table 3 defines the four state words it uses. Where this page and the code disagree, the code is right and this page is the defect.

| Part | State | Where | Tracking |
| --- | --- | --- | --- |
| Architecture: one core, thin packages, WebAssembly for the languages other than Rust | Adopted (owner decisions of 2026-11-29, 2026-12-01 and 2026-12-04) | This page | flyingrobots/parley-vous#240, flyingrobots/parley-vous#249, flyingrobots/parley-vous#318 |
| Specification v0.3 | Working | [`spec/parley-vous-v0.3.md`](../spec/parley-vous-v0.3.md) | |
| Message schemas | Working, as 19 drafts at `1.0.0`; none released, so `schemas/released/` does not exist | [`schemas/`](../schemas/README.md) | [Releasing the spec](workflows/release-spec/README.md) |
| Message SDL and generation | Working: the SDL is the source of every message shape (spec §4.4). `bun run generate` writes the schemas, the bundle and the Rust, TypeScript and Python message types from it in a hermetic Docker image, and a freshness check fails when a generated file is stale. `parley-vous` uses the TypeScript types, and no package uses the Python ones yet. The bridge's payloads have an SDL of their own and are generated the same way, with their own digest (`bridgeSetDigest`); the core's bridge reads and writes them, and the native Rust adapter uses them (Figure 3) | [`spec/parley-vous.graphql`](../spec/parley-vous.graphql), [`spec/parley-vous-bridge.graphql`](../spec/parley-vous-bridge.graphql), [Message SDL](topics/message-sdl/README.md) | flyingrobots/parley-vous#116, flyingrobots/parley-vous#310, flyingrobots/parley-vous#330 |
| Generated message types | Working in Rust: one type per message, generated from the SDL and held by the core (`no_std`, `alloc`, serde), and `messages::from_line` is the one way a line is read into one. Round-trip tests run over the writer's lines, the doctor's fixtures and the spec's examples; the integer fields are `i64` and free JSON values keep numbers a double cannot hold. Generated for TypeScript (`packages/parley-vous/src/messages.generated.ts`) and Python (`packages/parley-emit-py/parley_vous_messages.py`) and checked for staleness; `parley-vous` uses the TypeScript module (exported as `Messages`, and the source of its message-shaped types), and no package uses the Python one yet | [`crates/parley-vous-core/src/messages`](../crates/parley-vous-core/src/messages/mod.rs) | flyingrobots/parley-vous#120, flyingrobots/parley-vous#121, flyingrobots/parley-vous#310 |
| Core: ports | Working: five ports as Rust traits, each with an in-memory implementation, a test of each operation, and failure injection for every documented error | [`crates/parley-vous-core/src/port`](../crates/parley-vous-core/src/port/mod.rs), [The ports](#the-ports) | flyingrobots/parley-vous#241 |
| Core: the reader's rules | Working in part: lines and quarantine, locating receipts, bundles (copies folded by `(run, seq)`, history projections, sidecars), validation of each record (a recognised protocol pair against its exact schema, an unknown protocol pair only in part, and a tool's own record or one with no schema reference skips schema validation but still has `t` and `seq` held to the envelope's bounds), the reuse ruling and the opening of one record with it, the folding of runs, and a read's query (refused, or recorded through the core's writer), ranking, digest, `budget.ms` and decline, and the drill-down (records opened by `(run, seq)` under an optional byte bound and the read's deadline, recorded as a query) | [`crates/parley-vous-core/src/read`](../crates/parley-vous-core/src/read/mod.rs), [reader reference](topics/parley-read/README.md) | flyingrobots/parley-vous#223, flyingrobots/parley-vous#289, flyingrobots/parley-vous#290, flyingrobots/parley-vous#292 |
| Core: the writer's rules | Working in part: writing one line, placing the receipt and starting a run, the secrets of a run and the receipt head, a run after its bootstrap line (`Run`: the head, routing to stdout, stderr and the receipt, sidecars, `redaction` events, `end` and the exit status, and `receiptExtra`), the schema evaluator with redaction against the declared schema, discovery and command selection, declared inputs and `inv`, output slots and `receipt.outputs` (`Run::record_output`, `Run::bind_slot`, `Run::emit_outputs`), retention (`Run::retain`), and the history stream (`Run::retain_history`, the appends, its warnings, and its transform, `Run::project_history`, including the built-ins `DeclaredProjection` and `SuspectedSecrets`). Human stream rendering is implemented in `write::OutputMode` | [`crates/parley-vous-core/src/write`](../crates/parley-vous-core/src/write/mod.rs), [`src/schema`](../crates/parley-vous-core/src/schema/mod.rs) | flyingrobots/parley-vous#222, flyingrobots/parley-vous#279, flyingrobots/parley-vous#280, flyingrobots/parley-vous#281, flyingrobots/parley-vous#282, flyingrobots/parley-vous#283, flyingrobots/parley-vous#284, flyingrobots/parley-vous#285, flyingrobots/parley-vous#287 |
| Core: shared computation | Working: exact numbers (`number`), SHA-256 over the audited `sha2` crate (`digest`), the seven string formats of spec §4.7 (`format`), the two receipt locations and the state key (`location`) | [`crates/parley-vous-core/src`](../crates/parley-vous-core/src/lib.rs) | |
| WebAssembly interface | Working: 33 operating-system port imports and a synchronous callback import in one WIT world, the directory-handle operations and retention's among them, and three exports: the bridge, the core's API a package calls (`identity`, `start`, `emit`, `capture`, `uncaught`, `input`, `end`, `abort`, `close` and `read`, [The bridge](#the-bridge)), a probe and the known-answer conformance checks, in a module CI builds and checks against the WIT; a Bun and a Python stub host round-trip every operation through it and run the bridge's call script with the core's native bytes. The probe runs three of the core's rules, the tree digest, receipt placement and retention, for the boundary's tests. No package loads the module yet; a read answers with the `lens` line it wrote, and with no `page` line, which the core does not build yet | [`wit/parley-vous.wit`](../wit/parley-vous.wit), [`crates/parley-vous-wasm`](../crates/parley-vous-wasm/src/lib.rs), [The WebAssembly boundary](#the-webassembly-boundary) | flyingrobots/parley-vous#249, flyingrobots/parley-vous#311 |
| TypeScript writer and reader | Legacy: a package with its own protocol engine (rules and Bun I/O together), not published as `parley-vous` (Table 4) | [`packages/parley-vous`](../packages/parley-vous/README.md) | flyingrobots/parley-vous#243, flyingrobots/parley-vous#224, flyingrobots/parley-vous#225 |
| Python writer | Legacy: a package with its own protocol engine in one standard-library file, not on PyPI (Table 4) | [`packages/parley-emit-py`](../packages/parley-emit-py/README.md) | flyingrobots/parley-vous#218 |
| Python reader | Planned | | flyingrobots/parley-vous#220 |
| TypeScript and Python adapters over the core | Planned | | flyingrobots/parley-vous#243, flyingrobots/parley-vous#218 |
| Rust public crate | Working on Unix, including an installed example checked by the doctor | [Native adapter](../crates/parley-vous/src/lib.rs) | flyingrobots/parley-vous#242 |
| Rust CLI | Working in part on Unix: `parley-vous query` and `open` make the core's read under the command's own name, `doctor` checks a captured run, and `--schema` and `--help` are the core's discovery; `--human` is not built | [The `parley-vous` command](topics/parley-read/core-cli.md) | flyingrobots/parley-vous#138, flyingrobots/parley-vous#436 |
| C# and Go packages | Planned: no code, no claim of support | | flyingrobots/parley-vous#316, flyingrobots/parley-vous#317 |
| Doctor | Working. The core's `doctor::check` is held to the TypeScript script's verdicts on 56 captured runs, and `parley-vous doctor` prints those findings as `parley-vous.doctor.violation` and `parley-vous.doctor.summary`. `scripts/doctor.ts` remains the doctor a release runs until the command ships | [`scripts/doctor.ts`](../scripts/doctor.ts), [Conformance checking](topics/conformance/README.md), [The core's doctor](topics/parley-read/core-doctor.md) | flyingrobots/parley-vous#436 |
| Numeric corpus | Working: 50 cases; the TypeScript and Python writers, the TypeScript reader and the core's writer run it | [`conformance/numbers`](../conformance/numbers/README.md) | |
| Conformance suite for every package | Planned | | flyingrobots/parley-vous#226 |
| Installed-artifact integration and the enforcement check | Planned | | flyingrobots/parley-vous#313, flyingrobots/parley-vous#314 |
| Release eligibility checker and gate | Working; refuses both `parley-vous` and `parley-emit-py` today, because the 20 schemas they carry are drafts | [`scripts/release-check.ts`](../scripts/release-check.ts), [`scripts/release-gate.ts`](../scripts/release-gate.ts) | |
| Release workflows | Working for `parley-vous` on npm and for the Python file | [`.github/workflows/`](../.github/workflows/) | flyingrobots/parley-vous#224 |
| Schemas served at their `$id` | Planned | | flyingrobots/parley-vous#215 |

_Table 2. Each part and its state on `main`. The core holds the rules named in its two rows; every rule a package still decides itself is held twice, once in the package and once in the core when the core has it, and Table 5 says which._

| State word | Meaning | Evidence it is true |
| --- | --- | --- |
| Adopted | A decision of the owner that fixes the design; no code is claimed | The decision's record: an issue or this page |
| Working | Code on `main` that does its job and has tests | The suite named in the row, run by CI |
| Legacy | Working code that holds its own protocol engine and is to be replaced by a thin package over the core | Its own suite; its engine is the code Table 5 marks as the local engine |
| Planned | No code on `main`; a task owns it, and no support is claimed | The task |

_Table 3. The state words. "Working" says the code does its job, never that it reaches the core: that is a separate column in Table 5._

The specification is what the core must conform to, not the rewrites. Their test plans ([writer](topics/parley-emit/test-plan.md), [Python writer](topics/parley-emit-py/test-plan.md), [reader](topics/parley-read/test-plan.md)) and tests are evidence of how the specification has been read so far, and a useful starting suite for the core. Where a rewrite and the specification disagree, the specification wins, or is changed deliberately and versioned.

## The packages

The repository holds one Rust core, one WebAssembly module and two language packages that each run their own engine; the native Rust adapter links the core directly. C# and Go remain planned. This section is the inventory (Table 4), what each package's relation to the core is (Table 5), and the call paths from each public capability to the core (Table 6). Each row was checked against the code at commit `5767fd7`, and a package that does not reach the core is marked so.

| Package | Source directory | Artifact | Runtimes | State | Task |
| --- | --- | --- | --- | --- | --- |
| Rust core | `crates/parley-vous-core` | Crate `parley-vous-core` 0.0.0, `publish = false`: not published | Native Rust (edition 2024, Rust 1.100); CI builds it for `wasm32v1-none` and `wasm32-unknown-unknown` | Working in part | flyingrobots/parley-vous#222, flyingrobots/parley-vous#223 |
| Rust WebAssembly module | `crates/parley-vous-wasm` | Crate `parley-vous-wasm` 0.0.0, `publish = false`; a `cdylib` CI builds and checks, not shipped | `wasm32-unknown-unknown` | Working; exports `bridge`, `probe` and `conformance` | flyingrobots/parley-vous#249 |
| Rust public crate | `crates/parley-vous` | Crate `parley-vous`, publication disabled pending #224 | Native Rust on Unix | Workspace library | flyingrobots/parley-vous#242 |
| Rust CLI | `crates/parley-vous/src/bin/parley-vous` | The `parley-vous` binary of the crate `parley-vous`, not published | Native Rust on Unix | Working in part: `query` and `open` | flyingrobots/parley-vous#138 |
| TypeScript | `packages/parley-vous` | npm `parley-vous` 0.1.0 in its `package.json`, not published (the registry has no such package on 2026-12-04); its predecessors `@flyingrobots/parley-emit` 0.4.0 and `@flyingrobots/parley-read` 0.2.0 are on npm | Bun 1.2.5 or later (`engines.bun`); it ships its TypeScript source (`main` is `./src/index.ts`) | Legacy | flyingrobots/parley-vous#243, flyingrobots/parley-vous#224, flyingrobots/parley-vous#225 |
| Python | `packages/parley-emit-py` | Proposed PyPI `parley-vous-py` (the rename of `parley-emit-py`); today one vendored file, `parley_emit.py`, not on PyPI, and its latest GitHub release, 0.3.0, predates the rename to Parley-vous | Python 3.9 or later, standard library only | Legacy | flyingrobots/parley-vous#218, flyingrobots/parley-vous#220 |
| C# | None | Proposed; no name yet | Not decided | Planned | flyingrobots/parley-vous#316 |
| Go | None | Proposed; no name yet | Not decided | Planned | flyingrobots/parley-vous#317 |

_Table 4. The inventory. The repository's own checks (`scripts/`) are tooling, not a package; `shared/secret-shapes` is a small TypeScript data package (`@flyingrobots/secret-shapes` 0.1.0) the TypeScript package depends on._

| Package | Reaches the core by | Generated files it consumes | Handwritten files, and why | Capabilities that work through the core |
| --- | --- | --- | --- | --- |
| Rust core | It is the core | `src/messages/generated.rs` (Rust types); the schemas, embedded as they are with `include_str!` for validation | Every rule and the ports: the core is where the rules are written | All of Table 2's core rows |
| Rust adapter | Links `parley-vous-core` | Re-exports the core’s generated message and bridge payload types | `filesystem` and `ports` implement the five host traits. `adapter` calls the bridge and native reader APIs. The `parley-vous` binary parses its own flags into a query record and prints nothing the core did not write. | Start, emit, end, abort, close, identity, read, query and open. The `digest` re-export calls the core’s digest builder. The binary's `query` and `open` call `read`, its `--schema` and `--help` call `start`, and its refusals are the core's `startup.failed` through `write::reserve_run`. |
| Rust WebAssembly module | It is the module a host loads | `src/bindings.rs` expands `wit-bindgen`'s bindings of `wit/parley-vous.wit` at build time | The ports over the imports, the probe and the conformance exports: they connect the host to the core and hold no rule | The five ports' operations, as `probe`; the known-answer checks, as `conformance` |
| TypeScript | Loads the bundled `parley-vous.wasm` verified against `core/identity.json` (`src/core-loader.ts`) and binds the five host ports (`src/core/node-host.ts`, with optional Node-API held-directory bindings) | `src/schemas.ts` (`SCHEMAS`, `SCHEMA_SOURCE`), `src/messages.generated.ts` (`Messages`), and `src/bridge.generated.ts` (bridge payload types) | `src/core/` (Wasm ABI, bridge session, Node/Bun host ports, writer and reader adapters), `src/write/interactive.ts`, and remaining standalone local helpers (`checkRecord`, `schemaSubsetGap`, `validator`, `digestFor`, `chooseLocation`, `bookkeepingFor`, `openHistory`, `resolveHistory`, `scrub`, `canonical`, `computeInv`, `openOne`, `applyBudget`, `receiptLocations`, `splitLines`, `LineBuffer`) | `main`, `mainInteractive`, direct `Run`, `digestTree`, `retainHistory`, `loadReceipts`, `readReceiptFile`, `readHistorySegment`, `planQuery`, `queryReceipts`, `rankRecords`, `foldRuns`, `planOpen`, `openRecords`, `classifySecrets`, `collectSecretValues`, and `redactArgv` |
| Python | Nothing: the file loads no WebAssembly and calls no core | The schemas embedded as text in `parley_emit.py` between marker lines by `scripts/sync_schemas.py`, with `SCHEMA_SOURCE` (the commit and each file's digest); the module parses them at import into `SCHEMAS`, one entry per message with its parsed schema; a test fails when the copy is stale. No generated types | `parley_emit.py`, 2,693 lines: the whole writer, with the schema subset checker and the redaction rules | None |
| C# and Go | Planned: a host that implements the five ports over the WIT world, plus the shared bridge exports (flyingrobots/parley-vous#311) | Planned: types generated from the SDL (not among the generated outputs yet) | Planned: the idiomatic API and the host's ports only | None; no support is claimed |

_Table 5. How each package relates to the core. "Nothing" means the package runs its own protocol engine today; this page claims no capability for it through the core._

In short, the Rust and TypeScript packages now route their writer and reader workflows through the shared core, while Python still runs its own local engine (and TypeScript retains standalone local utility helpers).

### Call paths

The call-path map lists, for each public capability, the package symbols that expose it, the core entry point that has its rule, and what joins the two. The Rust adapter binds the bridge to native ports, and the TypeScript adapter binds the WebAssembly module's bridge exports to Node/Bun ports (with optional Node-API held directories). Python still uses its own writer engine. Figure 2 shows the layers and which links exist.

```mermaid
flowchart LR
    tsapi["TypeScript public API<br/>(parley-vous, parley-vous/write, parley-vous/read)"]
    pyapi["Python public API<br/>(parley_emit.py)"]
    rsapi["Rust public crate parley-vous"]
    tseng["TypeScript standalone helpers<br/>(packages/parley-vous/src)"]
    pyeng["Python local engine<br/>(parley_emit.py)"]
    bridge["WebAssembly module exports<br/>bridge, probe, conformance"]
    core["Core entry points<br/>(crates/parley-vous-core)"]
    tsapi -->|"Wasm core adapter (#243)"| bridge
    tsapi -->|"standalone helpers"| tseng
    pyapi --> pyeng
    pyapi -.->|"missing: #218"| bridge
    bridge -->|"bridge operations"| core
    rsapi -->|"native ports and typed calls"| core
```

_Figure 2. The call paths. A solid arrow exists; a dashed arrow is missing and names the task that adds it. Rust and TypeScript reach the shared core; Python still runs its own local engine._

| Capability | TypeScript symbols | Python symbols | Core entry point | Path today |
| --- | --- | --- | --- | --- |
| Write one line: envelope, single `seq`, scrub, §1.5 checks | `Run` (`result`, `page`, `step`, `error`), `scrub` | `Run`, `scrub` | `write::LineWriter::line`, `write::check_line` | Bridge `emit` serves `main`, `mainInteractive`, and direct `Run` in TypeScript. Standalone `scrub` and Python still use local engines. |
| Start a run: run id, receipt placement, ignore file, bootstrap, startup failure | `main`, `mainInteractive`, `chooseLocation`, `bookkeepingFor`, `ulid` | `main`, `ulid`, `repo_root`, `state_base` | `write::reserve_run`, `write::place_receipt`, `write::ignore_verdict` | Bridge `start` serves TypeScript `main` and `mainInteractive`. Standalone `chooseLocation`/`bookkeepingFor` and Python still use local engines. |
| Declared secrets and the receipt head | `classifySecrets`, `collectSecretValues`, `redactArgv` | `classify_secrets`, `collect_secret_values`, `redact_argv` | `write::DeclaredSecrets::classify`, `write::collect_secret_values`, `write::redact_argv`, `write::build_head` | Bridge `start` serves TypeScript runs, and standalone bridge `redact-secrets` serves TypeScript `classifySecrets`, `collectSecretValues`, and `redactArgv`. Python still uses its local engine. |
| Check a record against its declared schema; withhold what redaction broke | `checkRecord`, `schemaSubsetGap` | `check_record`, `schema_subset_gap` | `schema::evaluate_declared`, `write::LineWriter::line_checked` | Bridge `emit` validates records during TypeScript runs (including direct `Run`). Standalone `checkRecord`/`schemaSubsetGap` and Python still use local engines. |
| Discovery and command selection (`--schema`, `--help`, the command by position) | `defineTool`, `main` | `define_tool`, `main` | `write::parse_invocation`, `write::discovery_records` | Bridge `start` serves TypeScript discovery. Python still uses its local engine. |
| Exact numbers | `exactJson`, `exactText`, `parseExact` | No separate symbol: the writer uses Python's own `int` and `float`, and the numeric corpus runs against it | `number::value_key`, `number::compare`, `write::render_value` | Core rules run inside all core-backed TypeScript operations; standalone `exactJson`, `exactText`, `parseExact` and Python use local implementations tested against the shared numeric corpus. |
| Sinks, sidecars, `redaction` events, `end`, exit status | `Run.end`, `SIDECAR_THRESHOLD` | `Run.end`, `SIDECAR_THRESHOLD` | `write::Run` (`write_head`, `emit`, `uncaught`, `end`, `abort`, `hold_schema`), `write::Place::release` | Bridge operations serve both Rust and TypeScript (`main`, `mainInteractive`, direct `Run`). Python still uses its local engine. |
| `receiptExtra`: fields a record carries in the receipt copy only (§1.3) | The `receiptExtra` argument of `Run.result`, `Run.page`, `Run.error` and `Run.writerError` | The `receipt_extra` argument of `Run.result`, `Run.page`, `Run.error` and `Run.writer_error` | `write::Run::emit_with_receipt_extra`, `write::LineWriter::copies` | Bridge `emit` serves Rust and TypeScript. Python still uses its local engine. |
| Inputs and `inv` | `computeInv`, `digestTree`, `Run.input`, `Run.readInput`, `Run.digestAtEnd` | `compute_inv`, `digest_tree`, `Run.input` | `write::Inputs`, `write::Question::inv`, `write::digest_input`, `write::digest_tree` | Bridge serves TypeScript run inputs and `digestTree`. Standalone `computeInv`/`canonical` and Python still use local engines. |
| Output slots and `receipt.outputs` | None | None | `write::Run::record_output`, `write::Run::bind_slot`, `write::Run::emit_outputs` | The core writer records each occurrence under a run-unique slot and writes `complete` only as the caller's claim. Packages do not call this yet. |
| Retention | Inside `main` | Inside `main` | `write::Run::retain`, `write::Retention` | Bridge `start` applies receipt retention for Rust and TypeScript. Python still uses its local engine. |
| The shared history stream: where it is, its daily segments, appends, retention by day | `openHistory`, `resolveHistory`, `retainHistory` | None | `write::reserve_run` (resolves it), `write::Started::history_bookkeeping`, `write::Run::retain_history`, `write::history_days` | Bridge `start` and `retain-history` serve TypeScript runs and `retainHistory`. Standalone `openHistory`/`resolveHistory` still use local helpers. |
| The history stream's transform: the opening line, the envelope, re-validation, the secret check, the warnings | `historyProjection` | None | `write::Run::project_history`, `write::HistoryTransform`, `write::TransformIdentity` | Bridge `start` configures registered JS transforms via host callback slot 2 for TypeScript runs. |
| The built-in history transforms | `declaredProjection`, `refuseSuspectedSecrets` | None | `write::DeclaredProjection`, `write::SuspectedSecrets` | TypeScript runs invoke `declaredProjection` and `refuseSuspectedSecrets` through host callback slot 2 (`kind: "host"`); Rust runs call `write::DeclaredProjection` and `write::SuspectedSecrets` directly. |
| The `--human` rendering decision | `main` with `ToolSpec.human` | `main` | `write::OutputMode`, `reserve_run_with_output` | Bridge serves TypeScript `--human` and `--humanize` with default prose or a registered JS renderer. Python still uses its local engine. |
| Read receipts: lines and quarantine, locating, bundles, validation, reuse ruling, folding | `readReceiptFile`, `readHistorySegment`, `loadReceipts`, `foldRuns`, `splitLines`, `LineBuffer`, `receiptLocations`, `validator` | None: the Python reader is not built | `read::scan_line`, `read::locate_receipt_files`, `read::load_receipts`, `read::Validator`, `read::fold_runs` | Bridge `load-receipts` serves `loadReceipts`, `readReceiptFile`, and `readHistorySegment`, and bridge `rank-standalone` serves `foldRuns` in TypeScript. Standalone `splitLines`, `LineBuffer`, `receiptLocations`, and `validator` remain local helpers. |
| Read receipts: query and ranking | `planQuery`, `queryReceipts`, `rankRecords` | None | `read::plan_query`, `read::query_receipts`, `read::rank_records` | TypeScript calls bridge `plan-query`, `read` (`complete`) for `queryReceipts`, and `rank-standalone` for standalone `rankRecords`. |
| Read receipts: drill-down | `planOpen`, `openRecords`, `openOne`, `applyBudget` | None | `read::plan_open`, `read::open_records`, `read::open_one` | TypeScript calls bridge `plan-open` and `read` (`query.records`, `complete`) for `openRecords`. Standalone `openOne` and `applyBudget` remain local helpers. |
| Read receipts: digest, decline | `digestFor`, `queryReceipts` | None | `read::digest_for`, `read::query_receipts` | Bridge `read` computes the digest and decline for `queryReceipts` in Rust and TypeScript; standalone `digestFor` remains a local helper. |
| Message types | `Messages` (generated, `messages.generated.ts`): the package's message-shaped types are imported from it, and the parsed schemas (`SCHEMAS`) validate | None: only the parsed schemas (`SCHEMAS`); generated types exist (`parley_vous_messages.py`) and are not used | `messages` (generated), `messages::from_line` | Generated for both; types only in TypeScript, so nothing is checked at run time by them; **unused** by Python until flyingrobots/parley-vous#121 |
| Ports: filesystem, streams, clock, environment, randomness | `nodePorts` / `pathPorts` (`node:fs`, optional Node-API held directories, `process`, `Date`) | The standard library's | `port::Filesystem`, `port::Streams`, `port::Clock`, `port::Environment`, `port::Randomness` | TypeScript supplies all five ports to the WebAssembly core (`src/core/node-host.ts`); Rust supplies native ports; Python does not call the core yet. |

_Table 6. The call-path map. "Local engine" / "local helper" means the capability is decided by code in the package, not by the core; "missing" means the path does not exist yet, and the task that adds it is named._

The Rust package calls the core directly, and the TypeScript package reaches the core through the bundled WebAssembly module for all primary writer and reader entry points (retaining standalone local utility helpers). Python still runs its local engine.

### Generation

Generation writes the JSON Schemas, a bundle of them, a manifest of digests, and the Rust, TypeScript and Python message types, all from the protocol SDL; and, from the bridge SDL, one JSON Schema per bridge payload and the payload types in the same three languages (ADR 0001, Decision 1; flyingrobots/parley-vous#330). The TypeScript and Python packages copy the JSON Schemas, `parley-vous` uses the generated TypeScript message types, no package uses the Python ones yet, and the native Rust adapter uses the payload types of the linked core. Figure 3 shows the links that exist and the ones that do not.

```mermaid
flowchart TB
    sdl["SDL<br/>spec/parley-vous.graphql"]
    bridgesdl["Bridge SDL<br/>spec/parley-vous-bridge.graphql"]
    wesley["Pinned Wesley, in a hermetic Docker image<br/>(config.wesley, config.wesleyParleyVous, config.wesleyParleyVousPy, config.wesleyPython in package.json)"]
    schemas["schemas/*.schema.json<br/>generated/parley-vous.schema.json<br/>generated/manifest.json"]
    rstypes["Rust message types<br/>crates/parley-vous-core/src/messages/generated.rs"]
    tsschemas["packages/parley-vous/src/schemas.ts<br/>(SCHEMAS objects and SCHEMA_SOURCE, synced)"]
    pyschemas["parley_emit.py<br/>(schemas embedded as text, parsed into SCHEMAS; synced)"]
    tstypes["TypeScript message types<br/>packages/parley-vous/src/messages.generated.ts"]
    pytypes["Python message types<br/>packages/parley-emit-py/parley_vous_messages.py"]
    tspkg["parley-vous's message-shaped types<br/>(imported; exported as Messages)"]
    bridge["Bridge payload schemas and types<br/>generated/bridge/*.schema.json<br/>crates/parley-vous-core/src/bridge/generated.rs<br/>packages/parley-vous/src/bridge.generated.ts<br/>packages/parley-emit-py/parley_vous_bridge.py"]
    exports["The core's bridge exports"]
    sdl --> wesley
    bridgesdl --> wesley
    wesley --> schemas
    wesley --> rstypes
    wesley --> tstypes
    wesley --> pytypes
    schemas --> tsschemas
    schemas --> pyschemas
    tstypes --> tspkg
    wesley --> bridge
    bridge --> exports
```

_Figure 3. The generation graph. Solid arrows exist: `bun run generate` writes the first five outputs and the bridge's, from the two SDLs lowered separately, and `bun run generate:check` fails when any is stale; `parley-vous` imports the TypeScript types; each package's `sync-schemas` script copies the schemas (the TypeScript package as parsed objects with their digests, the Python file as embedded text) and a test fails when the copy is stale. Dashed arrows do not exist._

So the protocol SDL feeds the schemas and the Rust, TypeScript and Python message types today, and the bridge SDL the payload schemas and types, which the bridge exports use (flyingrobots/parley-vous#311); the packages use the schemas (copies), `parley-vous` uses the generated TypeScript types, and no package uses the Python ones yet.

### The package rule

A package is a thin, idiomatic API over the core plus the host's side of the ports, and nothing else. Table 7 says what a package may own and what it may not. The rule is the design's, adopted on 2026-12-04. The check is [`scripts/package-responsibility.ts`](../scripts/package-responsibility.ts) (flyingrobots/parley-vous#314). It walks a migrated package's production modules from its entry points and fails when a module decides a protocol rule, or falls back to a local rule when the core cannot be loaded. Unmigrated packages stay out of scope. The TypeScript package still fails that check, because the standalone helpers in Table 5 still decide protocol rules, and the Python package is unmigrated.

| A package may own | A package must not |
| --- | --- |
| The shape of its public API in its language: names, types, errors, async or blocking calls | Decide anything the specification decides: that is the core's, and a package that does is a rewrite |
| The host's side of the five ports: files, streams, clock, environment, randomness | Keep an independent protocol engine beside the core |
| What is a language's own: capturing console output, awaiting an asynchronous handler, loading the core artifact | Fall back to its own engine when the core cannot be loaded or called: it fails with an error instead |
| The generated types and bindings it consumes, and its packaging and loader | Change a message's bytes: the core decides them |
| A compatibility facade, which delegates every call to the core and adds nothing the core does not decide | Hold a second copy of a rule behind a facade |

_Table 7. The package responsibility rule. The right column is what makes a package thin in fact: a rule lives in the core, and a package that decides one has stopped being an adapter._

The rule is the standard the migration tasks are held to. [`scripts/package-responsibility.ts`](../scripts/package-responsibility.ts) is the check, and `bun test scripts/package-responsibility.test.ts` runs it.

### What is guaranteed

The design's guarantee is narrower than "the languages cannot disagree", and Table 8 says what it is, what holds today, and what would make it hold. Read it before relying on any sentence of this page that says "every language".

| Guarantee | What it means | Holds today? | What makes it hold |
| --- | --- | --- | --- |
| One protocol implementation | Every rule is decided by the one core, which every package calls | In part: Rust and TypeScript run their writer and reader workflows through the shared core (with standalone local utility helpers remaining in TypeScript); Python still runs its local engine | Python migration (flyingrobots/parley-vous#218, flyingrobots/parley-vous#220) and the enforcement check (flyingrobots/parley-vous#314) |
| Generated schema-owned representations | A message's schema and type come from the SDL, and a check fails when a generated file is stale | In part: the schemas and the Rust, TypeScript and Python types are generated and checked; the packages' copies of the schemas are checked for staleness; `parley-vous` uses the TypeScript types and no package uses the Python ones yet | flyingrobots/parley-vous#121 and the bridge payloads, flyingrobots/parley-vous#330 |
| Tested adapter conformance | A shared corpus and an installed-artifact test show each package gives the core's results | In part: the numeric corpus runs in the TypeScript and Python packages and the core's writer | The conformance suite (flyingrobots/parley-vous#226), the boundary fidelity suite (flyingrobots/parley-vous#312) and the installed-artifact integration (flyingrobots/parley-vous#313) |

_Table 8. What the architecture guarantees. Each guarantee is a goal until its row says "Holds today", and a check, not this page, is what makes it true._

Until each row holds, say "the core decides" only of a rule Table 6 shows reaching the core.

## The plan

The work is tracked in issues that follow this design, rewritten to it on 2026-11-29. The npm package is not published on its TypeScript rules: it ships once it runs on the core, so that every package carries one implementation of the rules (owner's decision, 2026-11-29). Table 9 lists the issues by layer.

| Layer | Issues |
| --- | --- |
| Decision | flyingrobots/parley-vous#240: adapters other than Rust's reach the core through WebAssembly; the Rust adapter links it directly (decided above) |
| Core | flyingrobots/parley-vous#241 the ports; flyingrobots/parley-vous#249 the WebAssembly interface; flyingrobots/parley-vous#222 the writer's rules; flyingrobots/parley-vous#223 the reader's rules |
| Adapters | flyingrobots/parley-vous#242 Rust; flyingrobots/parley-vous#243 TypeScript; flyingrobots/parley-vous#218 and flyingrobots/parley-vous#220 Python |
| Release | flyingrobots/parley-vous#224: one tag publishes npm, PyPI and crates.io in lockstep, all three at one package version; the package version still moves apart from the spec and schema versions |
| Alignment | flyingrobots/parley-vous#318 (container): the bridge decision flyingrobots/parley-vous#307, directory handles over WIT flyingrobots/parley-vous#309, generated protocol message types flyingrobots/parley-vous#310 and generated bridge payload types flyingrobots/parley-vous#330, the shared bridge exports flyingrobots/parley-vous#311, value fidelity flyingrobots/parley-vous#312, installed-artifact integration flyingrobots/parley-vous#313, enforcement of the package rule flyingrobots/parley-vous#314, core and schema-set identity in distributables flyingrobots/parley-vous#315, planned C# and Go packages flyingrobots/parley-vous#316 and flyingrobots/parley-vous#317, and this page flyingrobots/parley-vous#308 |
| Conformance | flyingrobots/parley-vous#226: one corpus run against every package, through a thin per-package runner, which is a test harness and not an adapter |

_Table 9. The plan by layer. Every rule lands in a core issue; an adapter issue that finds a missing rule adds it to the core._

The defects and test gaps found in the TypeScript and Python rewrites are carried into the core and adapter issues as cases that need a test, failing first, before those issues close. The aim is that replacing a rewrite with an adapter changes no message and no public API; that is a goal to test, not a guarantee (Table 8).
