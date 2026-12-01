# Architecture

Parley-vous is built as one core that holds every protocol rule, wrapped by a thin adapter in each language. The core is written once; an adapter supplies the outside world through the core's ports and gives its language a native API. This page states that design and, part by part, what exists on `main` today and what does not. The terms used here (core, port, adapter, rewrite) are defined in the [glossary](../GLOSSARY.md).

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
    ts["TypeScript adapter<br/>(npm parley-vous)"]
    py["Python adapter<br/>(PyPI parley-vous)"]
    rs["Rust API and CLI<br/>(crate parley-vous)"]
    core -->|conforms to| spec
    ts -->|implements ports, calls core| core
    py -->|implements ports, calls core| core
    rs -->|implements ports, calls core| core
```

_Figure 1. The target architecture. Each adapter implements the same ports, so every language runs the same rules on the same bytes. This is the agreed design, not what is built: see [What is built](#what-is-built)._

The line between core and adapter is drawn at bytes. An adapter reads and writes bytes, keeps the time and reads the environment; the core turns bytes into records and decides what to write, where and when. Parsing belongs to the core, not the adapter, because a language's own JSON parser decides how a large integer is held, and exact numbers must come out the same in every language (the [numeric corpus](../conformance/numbers/README.md) pins them). The core performs no I/O of its own: it asks for it through a port.

| Part | Owns | Does not own |
| --- | --- | --- |
| Core | Every rule the specification states: parsing, schema validation, exact numbers, `inv`, redaction, where a receipt goes and the ignore-file rule, sidecars, retention, discovery, the exit status, and on the read side locating, folding, validating and ranking receipts | Files, streams, the clock, the environment, a language's API |
| Port | One interface the core declares for something outside it: the filesystem, stdout and stderr, the clock, the environment, randomness for run ids | Any rule |
| Adapter | Implementing the ports for one language and runtime; the API a program in that language calls; capturing what a language's libraries print | Any rule; an adapter that decides something the specification decides is a rewrite |

_Table 1. What each part owns. A rule lives in exactly one place, the core, so a fix to it reaches every language at once._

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

The design exists so that supporting another language costs one adapter, not another implementation of the protocol.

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

_Table 1c. What crosses no port. Each item is either the core's own computation or a value passed through its API, so no adapter can make it differ._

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

_Table 1d. The module's imports, one per port operation. Every core parameter is an `i32` unless marked; a string or list is a pointer and a byte or element count; `ret` is a return area the core provides and the host fills, laid out as Table 1f says. A test checks the module imports exactly these._

A value crosses by these rules, which are the canonical ABI's:

- **Memory:** little-endian. A host re-reads the memory's buffer after every call into the module, `cabi_realloc` included, because a call may grow it.
- **Strings and lists:** a pointer and a count, never NUL-terminated; strings are UTF-8. A string or list the host returns, and each string inside a `list<string>`, is allocated in the module by `cabi_realloc(0, 0, align, size)`, with align 1 for bytes and strings and 4 for the array of a `list<string>`; the core owns it from then on and frees it. An empty one is still allocated that way: `cabi_realloc` returns a non-null, aligned pointer for size 0, and a null pointer is not allowed. What the core passes to an import is lent for the call only.
- **Codes:** an enum, a variant's case and a `result` or `option` discriminant are one byte in memory and an `i32` as a parameter, numbered by position, as Table 1g lists. A `u64` crosses as the `i64` with the same bits.
- **Trust:** the core does not check what a host lowers. `wit-bindgen` lifts a string without checking it is UTF-8, and a code without checking its range, so an adapter lowers only valid values; it is trusted as fully as the memory it can write.
- **A failure no port reports:** a clock or randomness source that fails, a host fault, and a `fill` that returns other than `len` bytes are traps. The host throws out of the import; the call into the module fails with that error, or with a WebAssembly trap; the adapter discards the instance, whose heap may be inconsistent, and reports the failure to its caller as an error of its own language, not as a protocol message.

Table 1e lists the exports. The core has no rules yet (flyingrobots/parley-vous#222, flyingrobots/parley-vous#223), so its one exported interface is `probe`: each function calls the port operation of the same name through the core's port trait, over the imports, and returns what the trait returned. That proves the whole path, from the host's value through the trait to the host again, and lets each adapter test its own port implementations against the real module. A probe function's parameters cross as the import's do, except that a string or list the host passes is allocated with `cabi_realloc` and owned by the core from then on. A function that returns through a return area returns its address; once the host has lifted the result, it calls the function's post-return export with that address, which frees what the result owns.

| Export | Core signature | Post-return |
| --- | --- | --- |
| `memory` | The module's linear memory | none |
| `cabi_realloc` | `(old, old_size, align, new_size) -> ptr`: allocates in the module | none |
| `cabi_realloc_wit_bindgen_0_63_0` | The same allocator under `wit-bindgen`'s versioned name; an adapter does not call it | none |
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
| `parley-vous:core/probe#write` | `(stream, bytes, bytes_len) -> ret`, returning `result<_, stream-error>` | `cabi_post_parley-vous:core/probe#write` |
| `parley-vous:core/probe#wall` | `() -> i64` | none |
| `parley-vous:core/probe#monotonic` | `() -> i64` | none |
| `parley-vous:core/probe#var` | `(name, name_len) -> ret` | `cabi_post_parley-vous:core/probe#var` |
| `parley-vous:core/probe#current-dir` | `() -> ret` | `cabi_post_parley-vous:core/probe#current-dir` |
| `parley-vous:core/probe#home-dir` | `() -> ret` | `cabi_post_parley-vous:core/probe#home-dir` |
| `parley-vous:core/probe#fill` | `(len) -> ret` | `cabi_post_parley-vous:core/probe#fill` |

_Table 1e. The module's exports. Each probe function returns what the import of the same name returned, through the port trait, with the same layout (Table 1f); `write` alone returns the trait's `StreamError`, which names the stream. A test checks the module exports exactly these._

The core's API will be added beside the probe as another exported interface of the same world, by the issues that add the rules: what crosses it (argv, the bytes of stdin, a declared secret's value, captured console text and the exit status) is decided there, and so is how an asynchronous JavaScript handler is awaited between calls into the core, which may split the API into steps. Whether the probe stays in the shipped module, as each adapter's test of its ports, is decided then too. Table 1f gives the layout of every value that crosses through a return area.

| Type | Size, align | Layout from the return area's address |
| --- | --- | --- |
| `result<list<u8>, fs-error>`, `result<string, fs-error>` | 32, 8 | Byte 0: 0 for ok, 1 for an error. Ok: the pointer at 8, the length at 12. Error: the `fs-error-kind` code at 8; `short-write`'s `written`, a `u64`, at 16 (unused otherwise); the message's pointer at 24 and length at 28 |
| `result<file-metadata, fs-error>` | 32, 8 | Ok: the `entry-kind` code at 8, `len` (`u64`) at 16, `modified` (`s64`, nanoseconds since the Unix epoch) at 24. Error: as above |
| `result<list<string>, fs-error>` | 32, 8 | Ok: at 8 a pointer to the strings, each a pointer and a length (8 bytes, align 4), and at 12 their count. Error: as above |
| `result<_, fs-error>` | 32, 8 | Ok: nothing more. Error: as above |
| `result<_, string>` | 12, 4 | Byte 0 as above. Error: the message's pointer at 4 and length at 8 |
| `result<_, stream-error>` | 16, 4 | Error: the `stream-name` code at 4, the message's pointer at 8 and length at 12 |
| `result<option<string>, env-error>` | 16, 4 | Ok: at 4, 0 for none and 1 for some, and the string's pointer at 8 and length at 12. Error: the `env-error-kind` code at 4, the message's pointer at 8 and length at 12 |
| `result<string, env-error>` | 16, 4 | Ok: the string's pointer at 4 and length at 8. Error: as above |
| `list<u8>` | 8, 4 | The pointer at 0, the length at 4 |

_Table 1f. The return areas. They follow from the canonical ABI's layout rules; a wrong offset in a host fails the round-trip tests._

The integer codes are fixed by the order of the cases in the WIT, so reordering a case is a breaking change to every adapter. Table 1g lists them.

| WIT type | Port type | Codes |
| --- | --- | --- |
| `stream-name` | `StreamName` | 0 `stdout`, 1 `stderr` |
| `access` | `Access` | 0 `default`, 1 `owner-only` |
| `if-absent` | `IfAbsent` | 0 `fail`, 1 `create`, whose `access` code is the next parameter |
| `entry-kind` | `EntryKind` | 0 `file`, 1 `directory`, 2 `other` |
| `fs-error-kind` | `FsErrorKind` | 0 `not-found`, 1 `already-exists`, 2 `short-write` (with `written`), 3 `not-unicode`, 4 `invalid-path`, 5 `other` |
| `env-error-kind` | `EnvErrorKind` | 0 `not-unicode`, 1 `unavailable` |

_Table 1g. The integer codes of the enums and variants that cross. They are the cases' positions in the WIT._

CI builds the module with `cargo build -p parley-vous-wasm --target wasm32-unknown-unknown --profile wasm` and checks it against the WIT two ways: `wasm-tools component new` wraps it as a component, which refuses an import or export the module's embedded world does not declare, and `wasm-tools component targets` refuses a component whose types differ from the checked-in world; the WIT the module embeds is also compared with the checked-in file. A Bun test ([`crates/parley-vous-wasm/test/boundary.test.ts`](../crates/parley-vous-wasm/test/boundary.test.ts)) and a Python test under `wasmtime` ([`crates/parley-vous-wasm/test/test_boundary.py`](../crates/parley-vous-wasm/test/test_boundary.py)) instantiate it with a stub host and round-trip every operation, each error kind, and an empty, a large and a non-ASCII value. So every adapter implements one boundary, and a change to it fails CI before it reaches one.

## What is built

Most of the protocol's logic exists today, but as rewrites rather than as a core: the writer's rules in both TypeScript and Python, the reader's in TypeScript only. The only Rust code is the core crate's ports, their in-memory implementation, and the WebAssembly module that carries the ports to a host. Table 2 lists each part and its state on `main`, checked on 2026-11-30.

| Part | State | Where | Tracking |
| --- | --- | --- | --- |
| Specification v0.3 | Built | [`spec/parley-vous-v0.3.md`](../spec/parley-vous-v0.3.md) | |
| Message schemas | Built as 17 drafts at `1.0.0`; none released, so `schemas/released/` does not exist | [`schemas/`](../schemas/README.md) | [Releasing the spec](workflows/release-spec/README.md) |
| Message SDL | Built; the source of every message shape by spec §4.4, but nothing is generated from it yet (flyingrobots/parley-vous#119): the schemas are hand-written and a test holds them to it | [`spec/parley-vous.graphql`](../spec/parley-vous.graphql) | flyingrobots/parley-vous#116 |
| Generated message types | Not built | | flyingrobots/parley-vous#120, flyingrobots/parley-vous#121, flyingrobots/parley-vous#123 |
| Core | Not built: the crate exists and holds the ports, but no rule | [`crates/parley-vous-core`](../crates/parley-vous-core/src/lib.rs) | flyingrobots/parley-vous#222, flyingrobots/parley-vous#223 |
| Ports | Built: five ports as Rust traits, each with an in-memory implementation, a test of each operation, and failure injection for every documented error; nothing calls them yet | [`crates/parley-vous-core/src/port`](../crates/parley-vous-core/src/port/mod.rs), [The ports](#the-ports) | flyingrobots/parley-vous#241 |
| WebAssembly interface | Built: the ports as 18 imports of one WIT world and a probe as the only export, in a module CI builds and checks against the WIT; a Bun and a Python stub host round-trip every operation through it. No adapter loads it yet, and the core's API is not in it | [`wit/parley-vous.wit`](../wit/parley-vous.wit), [`crates/parley-vous-wasm`](../crates/parley-vous-wasm/src/lib.rs), [The WebAssembly boundary](#the-webassembly-boundary) | flyingrobots/parley-vous#249 |
| TypeScript writer and reader | Built, as a rewrite: rules and Bun I/O together, about 7,200 lines excluding the generated schema bundle; not published as `parley-vous`, while its predecessors `@flyingrobots/parley-emit` and `@flyingrobots/parley-read` are still on npm and not deprecated | [`packages/parley-vous`](../packages/parley-vous/README.md) | flyingrobots/parley-vous#224, flyingrobots/parley-vous#225 |
| Python writer | Built, as a rewrite: one standard-library file, about 2,500 lines including its embedded schemas; not on PyPI. Its latest GitHub release, 0.3.0, predates the rename to Parley-vous; the file on `main` is unreleased | [`packages/parley-emit-py`](../packages/parley-emit-py/README.md) | flyingrobots/parley-vous#218 |
| Python reader | Not built | | flyingrobots/parley-vous#220 |
| TypeScript adapter | Not built | | flyingrobots/parley-vous#243 |
| Python adapter | Not built | | flyingrobots/parley-vous#218 |
| Rust API and CLI | Not built | | flyingrobots/parley-vous#242, flyingrobots/parley-vous#138 |
| Doctor | Built; repository tooling, not a conforming program | [`scripts/doctor.ts`](../scripts/doctor.ts), [Conformance checking](topics/conformance/README.md) | |
| Numeric corpus | Built: 50 cases | [`conformance/numbers`](../conformance/numbers/README.md) | |
| Conformance suite for every package | Not built | | flyingrobots/parley-vous#226 |
| Release eligibility checker and gate | Built; refuses both `parley-vous` and `parley-emit-py` today, because the 17 schemas they carry are drafts | [`scripts/release-check.ts`](../scripts/release-check.ts), [`scripts/release-gate.ts`](../scripts/release-gate.ts) | |
| Release workflows | Built for `parley-vous` on npm and for the Python file | [`.github/workflows/`](../.github/workflows/) | flyingrobots/parley-vous#224 |
| Schemas served at their `$id` | Not built | | flyingrobots/parley-vous#215 |

_Table 2. Each part and its state on `main`. The writer's rules exist twice, in the TypeScript and Python rewrites, the reader's once, and the core that would hold them all once does not exist yet._

The specification is what the core must conform to, not the rewrites. Their test plans ([writer](topics/parley-emit/test-plan.md), [Python writer](topics/parley-emit-py/test-plan.md), [reader](topics/parley-read/test-plan.md)) and tests are evidence of how the specification has been read so far, and a useful starting suite for the core. Where a rewrite and the specification disagree, the specification wins, or is changed deliberately and versioned.

## The plan

The work is tracked in issues that follow this design, rewritten to it on 2026-11-29. The npm package is not published on its TypeScript rules: it ships once it runs on the core, so that every package carries one implementation of the rules (owner's decision, 2026-11-29). Table 3 lists the issues by layer.

| Layer | Issues |
| --- | --- |
| Decision | flyingrobots/parley-vous#240: adapters other than Rust's reach the core through WebAssembly; the Rust adapter links it directly (decided above) |
| Core | flyingrobots/parley-vous#241 the ports; flyingrobots/parley-vous#249 the WebAssembly interface; flyingrobots/parley-vous#222 the writer's rules; flyingrobots/parley-vous#223 the reader's rules |
| Adapters | flyingrobots/parley-vous#242 Rust; flyingrobots/parley-vous#243 TypeScript; flyingrobots/parley-vous#218 and flyingrobots/parley-vous#220 Python |
| Release | flyingrobots/parley-vous#224: one tag publishes npm, PyPI and crates.io in lockstep, all three at one package version; the package version still moves apart from the spec and schema versions |
| Conformance | flyingrobots/parley-vous#226: one corpus run against every package, through a thin per-package runner, which is a test harness and not an adapter |

_Table 3. The plan by layer. Every rule lands in a core issue; an adapter issue that finds a missing rule adds it to the core._

The defects and test gaps found in the TypeScript and Python rewrites are carried into the core and adapter issues as cases that need a test, failing first, before those issues close. The aim is that replacing a rewrite with an adapter changes no message and no public API; that is a goal to test, not a guarantee.
