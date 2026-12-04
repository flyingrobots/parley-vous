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

_Figure 1. The target architecture. Each package implements the same ports and calls the one core, so the rules are decided in one place. This is the agreed design, not what is built: no package calls the core yet, as Figure 2 shows._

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

The core declares five ports, as Rust traits in [`crates/parley-vous-core/src/port/`](../crates/parley-vous-core/src/port/mod.rs): the filesystem, stdout and stderr, the clock, the environment, and randomness. The traits are the ports' definition. Each is shaped so that the Rust adapter can implement it and a WebAssembly host can provide it as an import: every operation is synchronous, takes and returns bytes or plain values, completes before it returns, and holds no file handle, callback or async runtime. A file is opened and closed inside the operation that writes it, so a close error is reported as that operation's error, and a stream write returns only once the bytes have left the host's buffers (§5.4). How each operation crosses the WebAssembly boundary, as an import of the core module, is defined once for every adapter in [The WebAssembly boundary](#the-webassembly-boundary). A path is an absolute POSIX path as UTF-8 text, as the specification's paths are (§5), and the core builds every path it passes, normalised: no empty, `.` or `..` component, no trailing `/`, no NUL. A host refuses any other path before it acts, because on POSIX a trailing `/` follows a symbolic link, and a removal named that way would delete outside the path the core named. No operation follows a final symbolic link to create a file or directory: `append` creates a file only by an exclusive create, appends to an existing file a link points to, refuses a dangling link, and never refuses a file another writer created first; its documentation gives the host's steps. Table 1b lists each port and its operations.

| Port | Trait | Operations | What the core asks it for |
| --- | --- | --- | --- |
| Filesystem | `Filesystem` | `read`, `read_at`, `metadata`, `list_dir`, `canonicalize`, `create_dir_all`, `create_new`, `append`, `hard_link`, `remove_file`, `remove_dir_all` | Receipts, sidecars and the history stream; the `.gitignore` of §5.2, created whole by linking a temporary file into place; declared inputs and trees to digest; the receipt directories a reader lists; the canonical repository path the state directory is keyed by; retention's deletions, and the modification times it compares |
| Streams | `Streams` | `write` to stdout or stderr | Every protocol line on stdout and stderr; a write delivers all its bytes or fails |
| Clock | `Clock` | `wall`, `monotonic` | The run id's time, every line's `t`, the history stream's day file and retention by age; a read's time budget, on the monotonic clock |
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

The boundary between the WebAssembly build of the core and a host is defined once, in [`wit/parley-vous.wit`](../wit/parley-vous.wit), and every adapter other than Rust's implements that one definition (flyingrobots/parley-vous#249). Each port is an imported interface with one function per trait method, 18 in all; the trait method's documentation stays the operation's contract, and the WIT fixes only how its values cross. The crate [`crates/parley-vous-wasm`](../crates/parley-vous-wasm/src/lib.rs) builds the WIT with `wit-bindgen` into a plain core module, not a component, and implements each port trait over the imports, so `wit-bindgen`'s `unsafe` code stays out of `parley-vous-core`. An adapter instantiates the module with its runtime's core-module API (`WebAssembly.Instance` in Bun, `wasmtime.Linker` in Python) and lifts and lowers the [canonical ABI](https://github.com/WebAssembly/component-model/blob/main/design/mvp/CanonicalABI.md) by hand. Table 1d lists the imports.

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
| `parley-vous:core/streams` | `write` | `(stream, bytes, bytes_len, ret)` | `func(stream: stream-name, bytes: list<u8>) -> result<_, string>` |
| `parley-vous:core/clock` | `wall` | `() -> i64` | `func() -> s64` |
| `parley-vous:core/clock` | `monotonic` | `() -> i64` | `func() -> u64` |
| `parley-vous:core/environment` | `var` | `(name, name_len, ret)` | `func(name: string) -> result<option<string>, env-error>` |
| `parley-vous:core/environment` | `current-dir` | `(ret)` | `func() -> result<string, env-error>` |
| `parley-vous:core/environment` | `home-dir` | `(ret)` | `func() -> result<option<string>, env-error>` |
| `parley-vous:core/randomness` | `fill` | `(len, ret)` | `func(len: u32) -> list<u8>` |

_Table 1d. The module's imports, one per port operation. Every core parameter is an `i32` unless marked; a string or list is a pointer and a byte or element count; `ret` is a return area the core provides and the host fills, laid out as Table 1f says. Tests check that the module imports exactly these, with these core signatures._

A value crosses by these rules, which are the canonical ABI's, and an adapter keeps every one:

- **Memory:** little-endian. A host re-reads the memory's buffer after every call into the module, `cabi_realloc` included, because a call may grow it.
- **Integers:** a `u32` (`max-len`, `fill`'s `len`, and every pointer and length) crosses as the `i32` with the same bits, so from 2^31 it arrives negative: read it as `x >>> 0` in JavaScript and `x & 0xFFFFFFFF` in Python. A `u64` crosses as the `i64` with the same bits.
- **Strings and lists:** a pointer and a count, never NUL-terminated; strings are UTF-8. A string or list the host returns, and each string inside a `list<string>`, is allocated in the module by `cabi_realloc(0, 0, align, size)`, with align 1 for bytes and strings and 4 for the array of a `list<string>`; the core owns it from then on and frees it. An empty one is still allocated that way: `cabi_realloc` returns a non-null, aligned pointer for size 0, and a null pointer is not allowed. What the core passes to an import is lent for the call only.
- **Codes:** an enum, a variant's case and a `result` or `option` discriminant are one byte in memory and an `i32` as a parameter, numbered by position, as Table 1g lists. When `append`'s `if-absent` is 0 `fail`, the core passes 0 as the access parameter, and the host ignores it.
- **Return areas and post-return:** an export that returns through a return area returns the address of one static buffer in the module, which the next such call overwrites. The host lifts the result, then calls that function's post-return export with the address, exactly once, before it calls any other export; a second call frees twice, and the module does not detect it.
- **Re-entry:** while an import is running, the host calls no export except `cabi_realloc`. Calling another works today, but it is not part of the contract, and the core may hold state across an import once it has rules (flyingrobots/parley-vous#222).
- **Trust:** the core does not check what a host lowers. In the shipped build, `wit-bindgen` lifts a string without checking it is UTF-8, and a code or discriminant without checking its range, so an invalid value is undefined behaviour: it is silently misread, not trapped (an `entry-kind` of 7 is accepted; an option discriminant of 2 reads as some). An adapter validates every value before it lowers it, and it is trusted as fully as the memory it can write, since a host that can write the module's memory can corrupt it anyway. A host that holds a name that is not UTF-8, such as a directory entry for `list-dir` or the value of an environment variable (in Python, a `str` decoded with `surrogateescape`), must return the `not-unicode` error of that operation (`fs-error-kind` or `env-error-kind`) and must not lower the bytes; the core defines no other result for it. An error message is lowered as text, with any invalid byte replaced. Stated plainly: a code out of range, an option discriminant other than 0 or 1, and invalid UTF-8 from a host are undefined, and are silently misread, not trapped. Only the failures in the next rule trap.
- **A failure no port reports:** a clock or randomness source that fails, a host fault, and a `fill` that returns other than `len` bytes are traps. The host throws out of the import; the call into the module fails with that error, or with a WebAssembly trap; the adapter reports the failure to its caller as an error of its own language, not as a protocol message. The module does not refuse calls after a failure, and its heap may be inconsistent, so the adapter itself stops using the instance and creates a new one.

Two runtime notes are for the adapters to keep. A wasmtime-py host sets `Config().macos_use_mach_ports = False` on its engine, as [`stub_host.py`](../crates/parley-vous-wasm/test/stub_host.py) does: without it, Apple's Python 3.9.6 is killed on the first call into the module (the owner's decision on flyingrobots/parley-vous#249). What else the setting changes for the host process is for the Python adapter (flyingrobots/parley-vous#218) to establish. Where the boundary has run: macOS arm64, in the spike and locally, and Linux only on CI's ubuntu runner; Windows is untested. The owner left Linux and Windows behaviour open.

> **Interface version: none, by the owner's decision of 2026-12-01 (flyingrobots/parley-vous#249).** The WIT package is `parley-vous:core`, with no version, so the import and export names carry none. The module is never shipped or swapped on its own: it is always bundled inside each adapter's package, built from the same commit as that adapter's lifting and lowering, so a mismatched pair cannot occur and the interface needs no version of its own. If a separate distribution of the module is ever proposed (a separate artifact, a cached download, a module the user supplies), a WIT package version (`parley-vous:core@X.Y.Z`) is required first. It would be a fourth version, kept apart from the spec, schema and package versions, and adding it renames every import and export.

Table 1e lists the exports. The core has rules in part (the writer's first, flyingrobots/parley-vous#222, and the reader's, flyingrobots/parley-vous#223, are being built) and none of them is exported yet, so the module exports two interfaces. In `probe`, each function calls the port operation of the same name through the core's port trait, over the imports, and returns what the trait returned. A probe round trip proves transport and ownership, from the host's value through the trait to the host again, but not codes or field order: a host that lowers the import's answer and lifts the probe's result with the same wrong table gets its own value back. `conformance` checks those, against values fixed in the core (Tables 1h to 1j, below). A probe function's parameters cross as the import's do, except that a string or list the host passes is allocated with `cabi_realloc` and owned by the core from then on.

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
| `parley-vous:core/conformance#send-known` | `()` | none |
| `parley-vous:core/conformance#expect-known` | `() -> ret` | `cabi_post_parley-vous:core/conformance#expect-known` |
| `parley-vous:core/conformance#known-fs-error` | `(kind, kind_len) -> ret` | `cabi_post_parley-vous:core/conformance#known-fs-error` |
| `parley-vous:core/conformance#known-metadata` | `(kind, kind_len) -> ret` | `cabi_post_parley-vous:core/conformance#known-metadata` |
| `parley-vous:core/conformance#known-var` | `(name, name_len) -> ret` | `cabi_post_parley-vous:core/conformance#known-var` |
| `parley-vous:core/conformance#known-stream-error` | `(stream, stream_len) -> ret` | `cabi_post_parley-vous:core/conformance#known-stream-error` |

_Table 1e. The module's exports. `cabi_realloc` allocates in the module; `cabi_realloc_wit_bindgen_0_63_0` is the same allocator under `wit-bindgen`'s versioned name, which an adapter does not call. Each probe function returns what the import of the same name returned, through the port trait, with the same layout (Table 1f); `write` alone returns the trait's `StreamError`, which names the stream. Tests check that the module exports exactly these, with these core signatures, and the interface exports' parameter names, results and post-return functions are computed from the WIT._

The core's API will be added beside these as another exported interface of the same world, by the issues that add the rules: what crosses it (argv, the bytes of stdin, a declared secret's value, captured console text and the exit status) is decided there, and so is how an asynchronous JavaScript handler is awaited between calls into the core, which may split the API into steps. Whether `probe` and `conformance` stay in the shipped module, where each adapter can run them, is decided then too. Table 1f gives the layout of every value that crosses through a return area.

| Type | Size | Align | Offsets |
| --- | --- | --- | --- |
| `result<list<u8>, fs-error>`, `result<string, fs-error>`, `result<list<string>, fs-error>` | 32 | 8 | `case 0, ok.ptr 8, ok.len 12, err.kind.case 8, err.kind.short-write 16, err.message.ptr 24, err.message.len 28` |
| `result<file-metadata, fs-error>` | 32 | 8 | `case 0, ok.kind 8, ok.len 16, ok.modified 24, err.kind.case 8, err.kind.short-write 16, err.message.ptr 24, err.message.len 28` |
| `result<_, fs-error>` | 32 | 8 | `case 0, err.kind.case 8, err.kind.short-write 16, err.message.ptr 24, err.message.len 28` |
| `result<_, string>` | 12 | 4 | `case 0, err.ptr 4, err.len 8` |
| `result<_, stream-error>` | 16 | 4 | `case 0, err.stream 4, err.message.ptr 8, err.message.len 12` |
| `result<option<string>, env-error>` | 16 | 4 | `case 0, ok.case 4, ok.some.ptr 8, ok.some.len 12, err.kind 4, err.message.ptr 8, err.message.len 12` |
| `result<string, env-error>` | 16 | 4 | `case 0, ok.ptr 4, ok.len 8, err.kind 4, err.message.ptr 8, err.message.len 12` |
| `list<u8>`, `list<string>`, `string` | 8 | 4 | `ptr 0, len 4` |

_Table 1f. The return areas, and a string inside a `list<string>`, each an 8-byte (pointer, length) pair at align 4. Each offset is a byte from the area's address, named by its path through the type: `case` is a variant's, `result`'s or `option`'s discriminant (0 for ok or none), a field or case name leads to what it holds, and an enum's code is at its own name. `short-write` is the `u64` `written`, unused for the other kinds; `modified` is nanoseconds since the Unix epoch. A test computes these from the WIT by the canonical ABI's rules and fails on any difference._

The integer codes are fixed by the order of the cases in the WIT, so reordering a case is a breaking change to every adapter. Table 1g lists them.

| WIT type | Port type | Codes |
| --- | --- | --- |
| `stream-name` | `StreamName` | 0 `stdout`, 1 `stderr` |
| `access` | `Access` | 0 `default`, 1 `owner-only` |
| `if-absent` | `IfAbsent` | 0 `fail`, 1 `create`, whose access code is the next parameter |
| `entry-kind` | `EntryKind` | 0 `file`, 1 `directory`, 2 `other` |
| `fs-error-kind` | `FsErrorKind` | 0 `not-found`, 1 `already-exists`, 2 `short-write` (with `written`), 3 `not-unicode`, 4 `invalid-path`, 5 `other` |
| `env-error-kind` | `EnvErrorKind` | 0 `not-unicode`, 1 `unavailable` |

_Table 1g. The integer codes of the enums and variants that cross. They are the cases' positions in the WIT, and a test holds this table to them._

Every adapter runs the conformance exports through its own lifting and lowering code, with a recording implementation of the ports in place of its operating-system one, never its real filesystem: `send-known` names paths under `/known`. Each check compares with a value fixed somewhere other than the host's own tables: the core matches by Rust variant and field name, and the host by literals from Tables 1h to 1j. It fails even when it lowers and lifts with the same wrong table. The checks call all 18 imports, so a host that fails them is one that does any of these: permutes the codes of an enum, a variant or an option's or result's discriminant (Table 1g); swaps two same-sized fields, such as `file-metadata`'s `len` and `modified`; passes `hard-link`'s `existing` and `new` the wrong way round; binds an import to another import, such as `remove-file` to the recursive removal; never returns a value from `home-dir`; reads `max-len`, `wall` or `monotonic` with the wrong signedness; or lowers the ok or the error branch of any result shape at the wrong offsets (Table 1f). The checks do not show that a host acts on its filesystem as the trait documents, that it returns every error kind from every operation, or that it refuses an invalid value, which is why an adapter also tests each operation with its own recording host. `send-known` calls imports with the arguments of Table 1h, each path naming the value it carries; the host records them and compares.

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

_Table 1h. What `send-known` sends, in this order; it ignores the answers, so a host answers ok. The max-len is above 2^31, so it also checks that the host reads a `u32` unsigned. `hard-link`'s two names are the same type and size, so the order shows only in what they name; `remove-file` and `remove-dir-all` take one path each, so the import they land on is what the recording shows._

`expect-known` calls imports and compares each answer with the core's own value. The host answers from the fixture of Table 1i; the core returns one line per mismatch, naming the call and the field (`metadata /known/file: len`), and an empty list when every answer matched. It asks every import that has an error branch for that branch, once for each result shape the host lowers (`result<_, fs-error>`, `result<list<u8>, fs-error>`, `result<file-metadata, fs-error>`, `result<list<string>, fs-error>`, `result<string, fs-error>`, `result<_, string>`, `result<option<string>, env-error>` and `result<string, env-error>`), so a host that lowers an error at the wrong offsets fails. It makes its calls in the order of Table 1i, row by row and left to right, and a test holds the core to that order, because `current-dir` and `home-dir` take no argument: the host answers them by the position of the call.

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
| `current-dir`, called three times | Nothing | `/cwd/é`; then a `not-unicode` error with the message `not-unicode`; then an `unavailable` error with the message `unavailable` |
| `home-dir`, called four times | Nothing | none; then some `/home/é`; then a `not-unicode` error with the message `not-unicode`; then an `unavailable` error with the message `unavailable` |
| `write` | `stdout` with the bytes `accept`; `stderr` with the bytes `refuse` | Ok; refused with the message `refused` |
| `wall`, `monotonic` | Nothing | -9223372036854775807 (i64's minimum plus one); 18446744073709551614 (u64's maximum less one) |
| `fill` | 4 | The bytes 01 02 03 04 |

_Table 1i. The fixture a host gives `expect-known`: a path under `/known/err/` is answered by every filesystem operation with an error of the kind it names, and a path under `/known/ok` with ok. Every same-sized field holds a different value, so two swapped fields show as a mismatch._

The `known-*` exports go the other way: each returns a value the core builds by name, and the host lifts it and compares with Table 1j.

| Export | Called with | Returns |
| --- | --- | --- |
| `known-fs-error` | Each `fs-error-kind` name | An error of that kind with the message `known <kind>`; `short-write`'s `written` is 0x1122334455667788 |
| `known-metadata` | `file`; `directory`; `other` | `file`, len 0x0A0B0C0D0E0F1011, modified -4; `directory`, len 0x2122232425262728, modified -5; `other`, len 11, modified 13 |
| `known-var` | `unset`; `set`; `not-unicode`; `unavailable` | Ok none; ok some `known — é`; a `not-unicode` error with the message `known not-unicode`; an `unavailable` error with the message `known unavailable` |
| `known-stream-error` | `stdout`; `stderr` | A `stream-error` for that stream with the message `known <stream>` |

_Table 1j. What the `known-*` exports return. A name the core does not know gives an `other` error, or an `unavailable` one for `known-var`, with the message `unknown name`._

CI's `cargo` job builds the module with `cargo build -p parley-vous-wasm --target wasm32-unknown-unknown --profile wasm` and checks it in these ways. `wasm-tools component new` wraps it as a component, which refuses an import the module's embedded world does not declare, a missing export and a wrong core signature, but not an extra export; the export tests refuse that. `wasm-tools component targets` refuses a component whose types differ from the checked-in world. The world the module embeds is compared with the checked-in file too, which shows only that the build used it. Tests hold Tables 1d to 1j to the WIT, the module and the known values: the codes of Table 1g are the cases' positions, the layouts of Table 1f are computed by the canonical ABI's rules from `wasm-tools component wit wit/ --json`, the names and core signatures of Tables 1d and 1e are the module's, Table 1d's parameter names, their order and its WIT signatures are computed from the WIT, and every value in Tables 1h to 1j is the one the conformance tests run the module against. In CI, where `PARLEY_VOUS_REQUIRE_WASM=1`, a suite whose module or WIT JSON is missing fails rather than skips. A Bun test ([`crates/parley-vous-wasm/test/`](../crates/parley-vous-wasm/test/)) and a Python test under `wasmtime` run the conformance checks, round-trip every operation through a stub host (each error kind, and an empty, a large and a non-ASCII value), and compare each stub's lowering with byte images from Tables 1f and 1g. So every adapter implements one boundary, and a change to it fails CI before it reaches one.

## What is built

The core holds part of the protocol's rules, and the TypeScript and Python packages still run their own engines. Table 2 lists each part with its state, checked on 2026-12-04 against `main` at commit `5767fd7`; Table 3 defines the four state words it uses. Where this page and the code disagree, the code is right and this page is the defect.

| Part | State | Where | Tracking |
| --- | --- | --- | --- |
<<<<<<< HEAD
| Specification v0.3 | Built | [`spec/parley-vous-v0.3.md`](../spec/parley-vous-v0.3.md) | |
| Message schemas | Built as 17 drafts at `1.0.0`; none released, so `schemas/released/` does not exist | [`schemas/`](../schemas/README.md) | [Releasing the spec](workflows/release-spec/README.md) |
| Message SDL | Built; the source of every message shape by spec §4.4. `bun run generate` writes the schemas, the bundle and the core's Rust message types from it in a hermetic Docker image (flyingrobots/parley-vous#119, flyingrobots/parley-vous#123), and a freshness check fails when a generated file is stale | [`spec/parley-vous.graphql`](../spec/parley-vous.graphql) | flyingrobots/parley-vous#116 |
| Generated message types | Rust: built. One type per message, generated from the SDL in the same hermetic image as the schemas and held by the core (`no_std`, `alloc`, serde), so every rule uses them and `messages::from_line` is the one way a line is read into one; the Rust adapter (flyingrobots/parley-vous#242) will re-export them. The other adapters do not share them: the WIT carries the ports, not messages, so the TypeScript and Python types are generated from the same SDL by their own tasks (flyingrobots/parley-vous#120, flyingrobots/parley-vous#121). Round-trip tests over the writer's lines, the doctor's fixtures and the spec's examples; free JSON values keep numbers a double cannot hold; the integer fields are `i64`. TypeScript and Python types: not built | [`crates/parley-vous-core/src/messages`](../crates/parley-vous-core/src/messages/mod.rs) | flyingrobots/parley-vous#120, flyingrobots/parley-vous#121 |
| Core | Partly built: the crate holds the ports, the generated message types, the reader's first six rule areas (`read`): lines and quarantine (buffering, §1.5 line validity, quarantine, path normalisation), locating receipts (both locations, the state key over the audited `sha2` crate, listing, named history segments) and bundles (grouping by run, folding copies by `(run, seq)`, history projections, sidecars) and validation of each record against the schema for its exact pair, exactly (`Validator`), and the replay ruling of each bundle and the opening of one record with it (`Bundle::replay`, `Load::lookup`) and the folding of runs of one invocation with one result (`fold_runs`), with the exact value and order of a number in a module the reader and the writer share (`number`), and the writer's first three rule areas (`write`): writing one line (the envelope from the clock and randomness ports, the single `seq`, numbers as the corpus pins, redaction of declared secrets, the §1.5 refusals) and placing the receipt and starting a run (the repository location and the ignore-file rule, the state fallback with the key the reader shares, a warning for every fallback, the bootstrap line, startup failure) and the secrets of a run and the receipt head (declared names, values collected from `argv` and the environment, `argv` redaction, the head's `redacted`) and a run after its bootstrap line (`Run`: the head and the relocation warning, routing to stdout, stderr and the receipt, sidecars, `redaction` events, `end` and the exit status) and discovery and command selection (the writer's flags, `--`, the command by position, the `command` and `schema` lines of `--schema` and `--help`), and the schema evaluator the reader and the writer share (`schema`), with the subset a tool's declared schema may use, and redaction against the declared schema (`LineWriter::line_checked`: a changed record is withheld, with a structured error and status 4, when redaction made it invalid or its schema document cannot be evaluated). The reader's query, ranking and digest and the writer's other rules are not built | [`crates/parley-vous-core`](../crates/parley-vous-core/src/lib.rs) | flyingrobots/parley-vous#222, flyingrobots/parley-vous#223 |
| Ports | Built: five ports as Rust traits, each with an in-memory implementation, a test of each operation, and failure injection for every documented error; the writer's line calls the clock and randomness, the writer's placement and start call the filesystem, environment and streams, and the reader's locating calls the filesystem and environment | [`crates/parley-vous-core/src/port`](../crates/parley-vous-core/src/port/mod.rs), [The ports](#the-ports) | flyingrobots/parley-vous#241 |
| WebAssembly interface | Built: the ports as 18 imports of one WIT world and a probe and the known-answer conformance checks as its two exports, in a module CI builds and checks against the WIT; a Bun and a Python stub host round-trip every operation through it. No adapter loads it yet, and the core's API is not in it | [`wit/parley-vous.wit`](../wit/parley-vous.wit), [`crates/parley-vous-wasm`](../crates/parley-vous-wasm/src/lib.rs), [The WebAssembly boundary](#the-webassembly-boundary) | flyingrobots/parley-vous#249 |
| TypeScript writer and reader | Built, as a rewrite: rules and Bun I/O together, about 7,200 lines excluding the generated schema bundle; not published as `parley-vous`, while its predecessors `@flyingrobots/parley-emit` and `@flyingrobots/parley-read` are still on npm and not deprecated | [`packages/parley-vous`](../packages/parley-vous/README.md) | flyingrobots/parley-vous#224, flyingrobots/parley-vous#225 |
| Python writer | Built, as a rewrite: one standard-library file, about 2,500 lines including its embedded schemas; not on PyPI. Its latest GitHub release, 0.3.0, predates the rename to Parley-vous; the file on `main` is unreleased | [`packages/parley-emit-py`](../packages/parley-emit-py/README.md) | flyingrobots/parley-vous#218 |
| Python reader | Not built | | flyingrobots/parley-vous#220 |
| TypeScript adapter | Not built | | flyingrobots/parley-vous#243 |
| Python adapter | Not built | | flyingrobots/parley-vous#218 |
| Rust API and CLI | Not built | | flyingrobots/parley-vous#242, flyingrobots/parley-vous#138 |
| Doctor | Built; repository tooling, not a conforming program | [`scripts/doctor.ts`](../scripts/doctor.ts), [Conformance checking](topics/conformance/README.md) | |
| Numeric corpus | Built: 50 cases; the TypeScript and Python writers and the core's writer run it | [`conformance/numbers`](../conformance/numbers/README.md) | |
| Conformance suite for every package | Not built | | flyingrobots/parley-vous#226 |
| Release eligibility checker and gate | Built; refuses both `parley-vous` and `parley-emit-py` today, because the 17 schemas they carry are drafts | [`scripts/release-check.ts`](../scripts/release-check.ts), [`scripts/release-gate.ts`](../scripts/release-gate.ts) | |
| Release workflows | Built for `parley-vous` on npm and for the Python file | [`.github/workflows/`](../.github/workflows/) | flyingrobots/parley-vous#224 |
| Schemas served at their `$id` | Not built | | flyingrobots/parley-vous#215 |
||||||| 24c973b
| Specification v0.3 | Built | [`spec/parley-vous-v0.3.md`](../spec/parley-vous-v0.3.md) | |
| Message schemas | Built as 17 drafts at `1.0.0`; none released, so `schemas/released/` does not exist | [`schemas/`](../schemas/README.md) | [Releasing the spec](workflows/release-spec/README.md) |
| Message SDL | Built; the source of every message shape by spec §4.4. `bun run generate` writes the schemas, the bundle and the core's Rust message types from it in a hermetic Docker image (flyingrobots/parley-vous#119, flyingrobots/parley-vous#123), and a freshness check fails when a generated file is stale | [`spec/parley-vous.graphql`](../spec/parley-vous.graphql) | flyingrobots/parley-vous#116 |
| Generated message types | Rust: built. One type per message, generated from the SDL in the same hermetic image as the schemas and held by the core (`no_std`, `alloc`, serde), so every rule uses them and `messages::from_line` is the one way a line is read into one; the Rust adapter (flyingrobots/parley-vous#242) will re-export them. The other adapters do not share them: the WIT carries the ports, not messages, so the TypeScript and Python types are generated from the same SDL by their own tasks (flyingrobots/parley-vous#120, flyingrobots/parley-vous#121). Round-trip tests over the writer's lines, the doctor's fixtures and the spec's examples; free JSON values keep numbers a double cannot hold; the integer fields are `i64`. TypeScript and Python types: not built | [`crates/parley-vous-core/src/messages`](../crates/parley-vous-core/src/messages/mod.rs) | flyingrobots/parley-vous#120, flyingrobots/parley-vous#121 |
| Core | Partly built: the crate holds the ports, the generated message types, the reader's first six rule areas (`read`): lines and quarantine (buffering, §1.5 line validity, quarantine, path normalisation), locating receipts (both locations, the state key over the audited `sha2` crate, listing, named history segments) and bundles (grouping by run, folding copies by `(run, seq)`, history projections, sidecars) and validation of each record against the schema for its exact pair, exactly (`Validator`), and the replay ruling of each bundle and the opening of one record with it (`Bundle::replay`, `Load::lookup`) and the folding of runs of one invocation with one result (`fold_runs`), with the exact value and order of a number in a module the reader and the writer share (`number`), and the writer's first three rule areas (`write`): writing one line (the envelope from the clock and randomness ports, the single `seq`, numbers as the corpus pins, redaction of declared secrets, the §1.5 refusals) and placing the receipt and starting a run (the repository location and the ignore-file rule, the state fallback with the key the reader shares, a warning for every fallback, the bootstrap line, startup failure) and the secrets of a run and the receipt head (declared names, values collected from `argv` and the environment, `argv` redaction, the head's `redacted`) and discovery and command selection (the writer's flags, `--`, the command by position, the `command` and `schema` lines of `--schema` and `--help`), and the schema evaluator the reader and the writer share (`schema`), with the subset a tool's declared schema may use, and redaction against the declared schema (`LineWriter::line_checked`: a changed record is withheld, with a structured error and status 4, when redaction made it invalid or its schema document cannot be evaluated). The reader's query, ranking and digest and the writer's other rules are not built | [`crates/parley-vous-core`](../crates/parley-vous-core/src/lib.rs) | flyingrobots/parley-vous#222, flyingrobots/parley-vous#223 |
| Ports | Built: five ports as Rust traits, each with an in-memory implementation, a test of each operation, and failure injection for every documented error; the writer's line calls the clock and randomness, the writer's placement and start call the filesystem, environment and streams, and the reader's locating calls the filesystem and environment | [`crates/parley-vous-core/src/port`](../crates/parley-vous-core/src/port/mod.rs), [The ports](#the-ports) | flyingrobots/parley-vous#241 |
| WebAssembly interface | Built: the ports as 18 imports of one WIT world and a probe and the known-answer conformance checks as its two exports, in a module CI builds and checks against the WIT; a Bun and a Python stub host round-trip every operation through it. No adapter loads it yet, and the core's API is not in it | [`wit/parley-vous.wit`](../wit/parley-vous.wit), [`crates/parley-vous-wasm`](../crates/parley-vous-wasm/src/lib.rs), [The WebAssembly boundary](#the-webassembly-boundary) | flyingrobots/parley-vous#249 |
| TypeScript writer and reader | Built, as a rewrite: rules and Bun I/O together, about 7,200 lines excluding the generated schema bundle; not published as `parley-vous`, while its predecessors `@flyingrobots/parley-emit` and `@flyingrobots/parley-read` are still on npm and not deprecated | [`packages/parley-vous`](../packages/parley-vous/README.md) | flyingrobots/parley-vous#224, flyingrobots/parley-vous#225 |
| Python writer | Built, as a rewrite: one standard-library file, about 2,500 lines including its embedded schemas; not on PyPI. Its latest GitHub release, 0.3.0, predates the rename to Parley-vous; the file on `main` is unreleased | [`packages/parley-emit-py`](../packages/parley-emit-py/README.md) | flyingrobots/parley-vous#218 |
| Python reader | Not built | | flyingrobots/parley-vous#220 |
| TypeScript adapter | Not built | | flyingrobots/parley-vous#243 |
| Python adapter | Not built | | flyingrobots/parley-vous#218 |
| Rust API and CLI | Not built | | flyingrobots/parley-vous#242, flyingrobots/parley-vous#138 |
| Doctor | Built; repository tooling, not a conforming program | [`scripts/doctor.ts`](../scripts/doctor.ts), [Conformance checking](topics/conformance/README.md) | |
| Numeric corpus | Built: 50 cases; the TypeScript and Python writers and the core's writer run it | [`conformance/numbers`](../conformance/numbers/README.md) | |
| Conformance suite for every package | Not built | | flyingrobots/parley-vous#226 |
| Release eligibility checker and gate | Built; refuses both `parley-vous` and `parley-emit-py` today, because the 17 schemas they carry are drafts | [`scripts/release-check.ts`](../scripts/release-check.ts), [`scripts/release-gate.ts`](../scripts/release-gate.ts) | |
| Release workflows | Built for `parley-vous` on npm and for the Python file | [`.github/workflows/`](../.github/workflows/) | flyingrobots/parley-vous#224 |
| Schemas served at their `$id` | Not built | | flyingrobots/parley-vous#215 |
=======
| Architecture: one core, thin packages, WebAssembly for the languages other than Rust | Adopted (owner decisions of 2026-11-29, 2026-12-01 and 2026-12-04) | This page | flyingrobots/parley-vous#240, flyingrobots/parley-vous#249, flyingrobots/parley-vous#318 |
| Specification v0.3 | Working | [`spec/parley-vous-v0.3.md`](../spec/parley-vous-v0.3.md) | |
| Message schemas | Working, as 17 drafts at `1.0.0`; none released, so `schemas/released/` does not exist | [`schemas/`](../schemas/README.md) | [Releasing the spec](workflows/release-spec/README.md) |
| Message SDL and generation | Working: the SDL is the source of every message shape (spec §4.4). `bun run generate` writes the schemas, the bundle and the core's Rust message types from it in a hermetic Docker image, and a freshness check fails when a generated file is stale. No TypeScript or Python types are generated (Figure 3) | [`spec/parley-vous.graphql`](../spec/parley-vous.graphql), [Message SDL](topics/message-sdl/README.md) | flyingrobots/parley-vous#116, flyingrobots/parley-vous#310 |
| Generated message types | Working in Rust: one type per message, generated from the SDL and held by the core (`no_std`, `alloc`, serde), and `messages::from_line` is the one way a line is read into one. Round-trip tests run over the writer's lines, the doctor's fixtures and the spec's examples; the integer fields are `i64` and free JSON values keep numbers a double cannot hold. Planned for TypeScript and Python | [`crates/parley-vous-core/src/messages`](../crates/parley-vous-core/src/messages/mod.rs) | flyingrobots/parley-vous#120, flyingrobots/parley-vous#121, flyingrobots/parley-vous#310 |
| Core: ports | Working: five ports as Rust traits, each with an in-memory implementation, a test of each operation, and failure injection for every documented error | [`crates/parley-vous-core/src/port`](../crates/parley-vous-core/src/port/mod.rs), [The ports](#the-ports) | flyingrobots/parley-vous#241 |
| Core: the reader's rules | Working in part: lines and quarantine, locating receipts, bundles (copies folded by `(run, seq)`, history projections, sidecars), validation of each record (a recognised protocol pair against its exact schema, an unknown protocol pair only in part, and a tool's own record or one with no schema reference skips schema validation but still has `t` and `seq` held to the envelope's bounds), the replay ruling and the opening of one record with it, and the folding of runs. Not built: query and ranking, the digest, drill-down | [`crates/parley-vous-core/src/read`](../crates/parley-vous-core/src/read/mod.rs), [reader reference](topics/parley-read/README.md) | flyingrobots/parley-vous#223, flyingrobots/parley-vous#289, flyingrobots/parley-vous#290, flyingrobots/parley-vous#292 |
| Core: the writer's rules | Working in part: writing one line, placing the receipt and starting a run, the secrets of a run and the receipt head, the schema evaluator with redaction against the declared schema, and discovery and command selection. Not built: sinks, sidecars, `end` and the exit status; `receiptExtra`; inputs and `inv`; retention; the history stream and its transforms; the `--human` rendering decision | [`crates/parley-vous-core/src/write`](../crates/parley-vous-core/src/write/mod.rs), [`src/schema`](../crates/parley-vous-core/src/schema/mod.rs) | flyingrobots/parley-vous#222, flyingrobots/parley-vous#279, flyingrobots/parley-vous#280, flyingrobots/parley-vous#281, flyingrobots/parley-vous#282, flyingrobots/parley-vous#283, flyingrobots/parley-vous#287 |
| Core: shared computation | Working: exact numbers (`number`), SHA-256 over the audited `sha2` crate (`digest`), the seven string formats of spec §4.7 (`format`), the two receipt locations and the state key (`location`) | [`crates/parley-vous-core/src`](../crates/parley-vous-core/src/lib.rs) | |
| WebAssembly interface | Working, and exporting no rule: the ports as 18 imports of one WIT world, and a probe and the known-answer conformance checks as its two exports, in a module CI builds and checks against the WIT; a Bun and a Python stub host round-trip every operation through it. No package loads it, and none of the core's rules is exported | [`wit/parley-vous.wit`](../wit/parley-vous.wit), [`crates/parley-vous-wasm`](../crates/parley-vous-wasm/src/lib.rs), [The WebAssembly boundary](#the-webassembly-boundary) | flyingrobots/parley-vous#249, flyingrobots/parley-vous#311 |
| TypeScript writer and reader | Legacy: a package with its own protocol engine (rules and Bun I/O together), not published as `parley-vous` (Table 4) | [`packages/parley-vous`](../packages/parley-vous/README.md) | flyingrobots/parley-vous#243, flyingrobots/parley-vous#224, flyingrobots/parley-vous#225 |
| Python writer | Legacy: a package with its own protocol engine in one standard-library file, not on PyPI (Table 4) | [`packages/parley-emit-py`](../packages/parley-emit-py/README.md) | flyingrobots/parley-vous#218 |
| Python reader | Planned | | flyingrobots/parley-vous#220 |
| TypeScript and Python adapters over the core | Planned | | flyingrobots/parley-vous#243, flyingrobots/parley-vous#218 |
| Rust public crate and CLI | Planned | | flyingrobots/parley-vous#242, flyingrobots/parley-vous#138 |
| C# and Go packages | Planned: no code, no claim of support | | flyingrobots/parley-vous#316, flyingrobots/parley-vous#317 |
| Doctor | Working; repository tooling, not a conforming program | [`scripts/doctor.ts`](../scripts/doctor.ts), [Conformance checking](topics/conformance/README.md) | |
| Numeric corpus | Working: 50 cases; the TypeScript and Python writers, the TypeScript reader and the core's writer run it | [`conformance/numbers`](../conformance/numbers/README.md) | |
| Conformance suite for every package | Planned | | flyingrobots/parley-vous#226 |
| Installed-artifact integration and the enforcement check | Planned | | flyingrobots/parley-vous#313, flyingrobots/parley-vous#314 |
| Release eligibility checker and gate | Working; refuses both `parley-vous` and `parley-emit-py` today, because the 17 schemas they carry are drafts | [`scripts/release-check.ts`](../scripts/release-check.ts), [`scripts/release-gate.ts`](../scripts/release-gate.ts) | |
| Release workflows | Working for `parley-vous` on npm and for the Python file | [`.github/workflows/`](../.github/workflows/) | flyingrobots/parley-vous#224 |
| Schemas served at their `$id` | Planned | | flyingrobots/parley-vous#215 |
>>>>>>> origin/main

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

The repository holds one Rust core, one WebAssembly module and two language packages that each run their own engine; a Rust public crate, C# and Go do not exist yet. This section is the inventory (Table 4), what each package's relation to the core is (Table 5), and the call paths from each public capability to the core (Table 6). Each row was checked against the code at commit `5767fd7`, and a package that does not reach the core is marked so.

| Package | Source directory | Artifact | Runtimes | State | Task |
| --- | --- | --- | --- | --- | --- |
| Rust core | `crates/parley-vous-core` | Crate `parley-vous-core` 0.0.0, `publish = false`: not published | Native Rust (edition 2024, Rust 1.100); CI builds it for `wasm32v1-none` and `wasm32-unknown-unknown` | Working in part | flyingrobots/parley-vous#222, flyingrobots/parley-vous#223 |
| Rust WebAssembly module | `crates/parley-vous-wasm` | Crate `parley-vous-wasm` 0.0.0, `publish = false`; a `cdylib` CI builds and checks, not shipped | `wasm32-unknown-unknown` | Working; exports `probe` and `conformance` only | flyingrobots/parley-vous#249 |
| Rust public crate and CLI | None | Crate `parley-vous` (proposed) | Native Rust | Planned | flyingrobots/parley-vous#242, flyingrobots/parley-vous#138 |
| TypeScript | `packages/parley-vous` | npm `parley-vous` 0.1.0 in its `package.json`, not published (the registry has no such package on 2026-12-04); its predecessors `@flyingrobots/parley-emit` 0.4.0 and `@flyingrobots/parley-read` 0.2.0 are on npm | Bun 1.2 or later (`engines.bun`); it ships its TypeScript source (`main` is `./src/index.ts`) | Legacy | flyingrobots/parley-vous#243, flyingrobots/parley-vous#224, flyingrobots/parley-vous#225 |
| Python | `packages/parley-emit-py` | Proposed PyPI `parley-vous-py` (the rename of `parley-emit-py`); today one vendored file, `parley_emit.py`, not on PyPI, and its latest GitHub release, 0.3.0, predates the rename to Parley-vous | Python 3.9 or later, standard library only | Legacy | flyingrobots/parley-vous#218, flyingrobots/parley-vous#220 |
| C# | None | Proposed; no name yet | Not decided | Planned | flyingrobots/parley-vous#316 |
| Go | None | Proposed; no name yet | Not decided | Planned | flyingrobots/parley-vous#317 |

_Table 4. The inventory. The repository's own checks (`scripts/`) are tooling, not a package; `shared/secret-shapes` is a small TypeScript data package (`@flyingrobots/secret-shapes` 0.1.0) the TypeScript package depends on._

| Package | Reaches the core by | Generated files it consumes | Handwritten files, and why | Capabilities that work through the core |
| --- | --- | --- | --- | --- |
| Rust core | It is the core | `src/messages/generated.rs` (Rust types); the schemas, embedded as they are with `include_str!` for validation | Every rule and the ports: the core is where the rules are written | All of Table 2's core rows |
| Rust WebAssembly module | It is the module a host loads | `src/bindings.rs` expands `wit-bindgen`'s bindings of `wit/parley-vous.wit` at build time | The ports over the imports, the probe and the conformance exports: they connect the host to the core and hold no rule | The five ports' operations, as `probe`; the known-answer checks, as `conformance` |
| TypeScript | Nothing: no file in the package loads WebAssembly or calls the core | `src/schemas.ts`, written by `scripts/sync-schemas.ts`: `SCHEMAS`, one entry per message with its id, version and the parsed schema object, and `SCHEMA_SOURCE`, the commit and each file's digest; a test fails when the copy is stale. No generated TypeScript types | All of `src/write` and `src/read`, about 7,400 lines besides `schemas.ts`: the package was written before the core, and each rule in it is its own | None |
| Python | Nothing: the file loads no WebAssembly and calls no core | The schemas embedded as text in `parley_emit.py` between marker lines by `scripts/sync_schemas.py`, with `SCHEMA_SOURCE` (the commit and each file's digest); the module parses them at import into `SCHEMAS`, one entry per message with its parsed schema; a test fails when the copy is stale. No generated types | `parley_emit.py`, 2,693 lines: the whole writer, with the schema subset checker and the redaction rules | None |
| C# and Go | Planned: a host that implements the five ports over the WIT world, plus the shared bridge exports (flyingrobots/parley-vous#311) | Planned: types generated from the SDL (flyingrobots/parley-vous#310) | Planned: the idiomatic API and the host's ports only | None; no support is claimed |

_Table 5. How each package relates to the core. "Nothing" means the package runs its own protocol engine today; this page claims no capability for it through the core._

In short, the inventory has one place where rules are decided (the core) and two packages that decide their own.

### Call paths

The call-path map lists, for each public capability, the package symbols that expose it, the core entry point that has its rule, and what joins the two. Today nothing joins them: the WebAssembly module exports no rule (it exports `probe` and `conformance`, [`wit/parley-vous.wit`](../wit/parley-vous.wit)), so every package capability runs in the package's own engine. Figure 2 shows the layers and which links exist.

```mermaid
flowchart LR
    tsapi["TypeScript public API<br/>(parley-vous, parley-vous/write, parley-vous/read)"]
    pyapi["Python public API<br/>(parley_emit.py)"]
    rsapi["Rust public crate parley-vous"]
    tseng["TypeScript local engine<br/>(packages/parley-vous/src)"]
    pyeng["Python local engine<br/>(parley_emit.py)"]
    bridge["WebAssembly module exports<br/>probe, conformance"]
    core["Core entry points<br/>(crates/parley-vous-core)"]
    tsapi --> tseng
    pyapi --> pyeng
    tsapi -.->|"missing: #243, #311"| bridge
    pyapi -.->|"missing: #218, #311"| bridge
    bridge -.->|"no rule exported: #311"| core
    rsapi -.->|"missing: #242"| core
```

_Figure 2. The call paths on `main`. A solid arrow exists; a dashed arrow is missing and names the task that adds it. The TypeScript and Python packages reach their own engines only._

| Capability | TypeScript symbols | Python symbols | Core entry point | Path today |
| --- | --- | --- | --- | --- |
| Write one line: envelope, single `seq`, scrub, §1.5 checks | `Run` (`result`, `page`, `step`, `error`), `scrub` | `Run`, `scrub` | `write::LineWriter::line`, `write::check_line` | Local engine; the core rule exists, no bridge export |
| Start a run: run id, receipt placement, ignore file, bootstrap, startup failure | `main`, `chooseLocation`, `ulid` | `main`, `ulid`, `repo_root`, `state_base` | `write::reserve_run`, `write::place_receipt`, `write::ignore_verdict` | Local engine; the core rule exists, no bridge export |
| Declared secrets and the receipt head | `classifySecrets`, `collectSecretValues`, `redactArgv` | `classify_secrets`, `collect_secret_values`, `redact_argv` | `write::DeclaredSecrets::classify`, `write::collect_secret_values`, `write::build_head` | Local engine; the core rule exists, no bridge export |
| Check a record against its declared schema; withhold what redaction broke | `checkRecord`, `schemaSubsetGap` | `check_record`, `schema_subset_gap` | `schema::evaluate_declared`, `write::LineWriter::line_checked` | Local engine; the core rule exists, no bridge export |
| Discovery and command selection (`--schema`, `--help`, the command by position) | `defineTool`, `main` | `define_tool`, `main` | `write::parse_invocation`, `write::discovery_records` | Local engine; the core rule exists, no bridge export |
| Exact numbers | `exactJson`, `exactText`, `parseExact` | No separate symbol: the writer uses Python's own `int` and `float`, and the numeric corpus runs against it | `number::value_key`, `number::compare`, `write::render_value` | Local engine; the core rule exists, no bridge export |
| Sinks, sidecars, `redaction` events, `end`, exit status | `Run.end`, `SIDECAR_THRESHOLD` | `Run.end`, `SIDECAR_THRESHOLD` | None | Local engine; **missing in the core** (flyingrobots/parley-vous#279) |
| `receiptExtra`: fields a record carries in the receipt copy only (§1.3) | The `receiptExtra` argument of `Run.result`, `Run.page`, `Run.error` and `Run.writerError` | The `receipt_extra` argument of `Run.result`, `Run.page`, `Run.error` and `Run.writer_error` | None | Local engine; **missing in the core** (flyingrobots/parley-vous#280) |
| Inputs and `inv` | `computeInv`, `digestTree`, `Run.input` | `compute_inv`, `digest_tree`, `Run.input` | None | Local engine; **missing in the core** (flyingrobots/parley-vous#281) |
| Retention | Inside `main` | Inside `main` | None | Local engine; **missing in the core** (flyingrobots/parley-vous#282) |
| The shared history stream and its transforms | `openHistory`, `resolveHistory`, `retainHistory`, `historyProjection`, `declaredProjection`, `refuseSuspectedSecrets` | None | None | Local engine (TypeScript only); **missing in the core** (flyingrobots/parley-vous#283, flyingrobots/parley-vous#284, flyingrobots/parley-vous#285) |
| The `--human` rendering decision | `main` with `ToolSpec.human` | `main` | None | Local engine; **missing in the core** (flyingrobots/parley-vous#287) |
| Read receipts: lines and quarantine, locating, bundles, validation, replay ruling, folding | `readReceiptFile`, `splitLines`, `receiptLocations`, `loadReceipts`, `validator`, `foldRuns` | None: the Python reader is not built | `read::scan_line`, `read::locate_receipt_files`, `read::load_receipts`, `read::Validator`, `read::fold_runs` | Local engine (TypeScript); **missing for Python**; the core rule exists, no bridge export |
| Read receipts: query, ranking, digest, drill-down | `queryReceipts`, `rankRecords`, `digestFor`, `openRecords` | None | None | Local engine (TypeScript); **missing in the core** (flyingrobots/parley-vous#289, flyingrobots/parley-vous#290, flyingrobots/parley-vous#292) |
| Message types | None: only the parsed schemas (`SCHEMAS`) | None: only the parsed schemas (`SCHEMAS`) | `messages` (generated), `messages::from_line` | Core only; **missing** for TypeScript and Python (flyingrobots/parley-vous#120, flyingrobots/parley-vous#121, flyingrobots/parley-vous#310) |
| Ports: filesystem, streams, clock, environment, randomness | The runtime's own (`node:fs`, `process`, `Date`) | The standard library's | `port::Filesystem`, `port::Streams`, `port::Clock`, `port::Environment`, `port::Randomness` | The WebAssembly module imports all five and a test host provides them; no package supplies them to the core |

_Table 6. The call-path map. "Local engine" means the capability is decided by code in the package, not by the core; "missing" means the path does not exist yet, and the task that adds it is named. Where the core rule exists, only the bridge export and the package's use of it are absent._

So the core holds the rule for the capabilities marked "the core rule exists", no package calls it, and for the rest the core has no rule yet.

### Generation

Generation writes the JSON Schemas, a bundle of them, a manifest of digests, and the Rust message types, all from the one SDL; the TypeScript and Python packages copy the JSON Schemas, and nothing yet generates their types or the bridge's payloads. Figure 3 shows the links that exist and the ones that do not.

```mermaid
flowchart TB
    sdl["SDL<br/>spec/parley-vous.graphql"]
    wesley["Pinned Wesley, in a hermetic Docker image<br/>(config.wesley, config.wesleyParleyVous in package.json)"]
    schemas["schemas/*.schema.json<br/>generated/parley-vous.schema.json<br/>generated/manifest.json"]
    rstypes["Rust message types<br/>crates/parley-vous-core/src/messages/generated.rs"]
    tsschemas["packages/parley-vous/src/schemas.ts<br/>(SCHEMAS objects and SCHEMA_SOURCE, synced)"]
    pyschemas["parley_emit.py<br/>(schemas embedded as text, parsed into SCHEMAS; synced)"]
    tstypes["TypeScript types"]
    pytypes["Python types"]
    bridge["Bridge payload types"]
    sdl --> wesley
    wesley --> schemas
    wesley --> rstypes
    schemas --> tsschemas
    schemas --> pyschemas
    wesley -.->|"missing: #120, #310"| tstypes
    wesley -.->|"missing: #121, #310"| pytypes
    wesley -.->|"missing: #307, #310"| bridge
```

_Figure 3. The generation graph. Solid arrows exist: `bun run generate` writes the first three outputs and `bun run generate:check` fails when any is stale; each package's `sync-schemas` script copies the schemas (the TypeScript package as parsed objects with their digests, the Python file as embedded text) and a test fails when the copy is stale. Dashed arrows do not exist._

So the one SDL feeds the schemas and the Rust types today, and the other targets are copies of the schemas, not generated code.

### The package rule

A package is a thin, idiomatic API over the core plus the host's side of the ports, and nothing else. Table 7 says what a package may own and what it may not. The rule is the design's, adopted on 2026-12-04; it is not yet enforced by a check (flyingrobots/parley-vous#314), and the two packages today break it, which is why Table 2 calls them legacy.

| A package may own | A package must not |
| --- | --- |
| The shape of its public API in its language: names, types, errors, async or blocking calls | Decide anything the specification decides: that is the core's, and a package that does is a rewrite |
| The host's side of the five ports: files, streams, clock, environment, randomness | Keep an independent protocol engine beside the core |
| What is a language's own: capturing console output, awaiting an asynchronous handler, loading the core artifact | Fall back to its own engine when the core cannot be loaded or called: it fails with an error instead |
| The generated types and bindings it consumes, and its packaging and loader | Change a message's bytes: the core decides them |
| A compatibility facade, which delegates every call to the core and adds nothing the core does not decide | Hold a second copy of a rule behind a facade |

_Table 7. The package responsibility rule. The right column is what makes a package thin in fact: a rule lives in the core, and a package that decides one has stopped being an adapter._

The rule is simple to state and not yet checked: it is the standard the migration tasks are held to.

### What is guaranteed

The design's guarantee is narrower than "the languages cannot disagree", and Table 8 says what it is, what holds today, and what would make it hold. Read it before relying on any sentence of this page that says "every language".

| Guarantee | What it means | Holds today? | What makes it hold |
| --- | --- | --- | --- |
| One protocol implementation | Every rule is decided by the one core, which every package calls | No: the core holds the rules of Table 2; the TypeScript and Python packages still decide theirs | Each package's migration task (flyingrobots/parley-vous#243, flyingrobots/parley-vous#218, flyingrobots/parley-vous#220) and the enforcement check (flyingrobots/parley-vous#314) |
| Generated schema-owned representations | A message's schema and type come from the SDL, and a check fails when a generated file is stale | In part: the schemas and the Rust types are generated and checked; the packages' copies of the schemas are checked for staleness; their types are not generated | Flyingrobots/parley-vous#310, and the freshness check on every consumed generated file |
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
| Alignment | flyingrobots/parley-vous#318 (container): the bridge decision flyingrobots/parley-vous#307, directory handles over WIT flyingrobots/parley-vous#309, generated payload and message types flyingrobots/parley-vous#310, the shared bridge exports flyingrobots/parley-vous#311, value fidelity flyingrobots/parley-vous#312, installed-artifact integration flyingrobots/parley-vous#313, enforcement of the package rule flyingrobots/parley-vous#314, core and schema-set identity in distributables flyingrobots/parley-vous#315, planned C# and Go packages flyingrobots/parley-vous#316 and flyingrobots/parley-vous#317, and this page flyingrobots/parley-vous#308 |
| Conformance | flyingrobots/parley-vous#226: one corpus run against every package, through a thin per-package runner, which is a test harness and not an adapter |

_Table 9. The plan by layer. Every rule lands in a core issue; an adapter issue that finds a missing rule adds it to the core._

The defects and test gaps found in the TypeScript and Python rewrites are carried into the core and adapter issues as cases that need a test, failing first, before those issues close. The aim is that replacing a rewrite with an adapter changes no message and no public API; that is a goal to test, not a guarantee (Table 8).
