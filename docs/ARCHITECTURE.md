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

Adapters other than Rust's reach the core through one WebAssembly build, decided by the owner on 2026-11-29 (flyingrobots/parley-vous#240). The Rust adapter links the core as an ordinary Rust library. Table 1a records the choice and the option rejected.

| Option | For | Against | Outcome |
| --- | --- | --- | --- |
| One WebAssembly build | One artifact for every runtime and no per-platform build matrix. Bun loads WebAssembly with no dependency. The core does no I/O of its own, so every port becomes a host import and nothing in the core needs a system interface | A call into the core crosses the WebAssembly boundary, and data is copied across it. Python needs a WebAssembly runtime, in practice a compiled package such as `wasmtime` | Chosen |
| A native library per platform | The fastest calls, and the adapter can hand the core native handles | A build and a published artifact per platform and per runtime (napi for Bun and Node, PyO3 for Python), and every new platform is a new release artifact | Rejected: the build and release matrix costs more than the call overhead saves, for a writer that emits a handful of lines per run. The reader also copies every receipt it reads across the boundary, a cost proportional to the history read; this decision did not weigh that cost, and it has not been measured |

_Table 1a. How adapters reach the core. Either way the core's source and its ports are the same, so the choice can be revisited without rewriting the core: its source is rebuilt for the other target, once per platform for native libraries, and the adapters are rebuilt._

Neither option keeps a Python writer that runs on the standard library alone: a WebAssembly runtime is a dependency too. So `parley_emit.py` is retired once the Python adapter passes its suite (flyingrobots/parley-vous#218); keeping it as a separate distribution would be a rewrite, and would need the owner's decision.

The design exists so that supporting another language costs one adapter, not another implementation of the protocol.

## The ports

The core declares five ports, as Rust traits in [`crates/parley-vous-core/src/port/`](../crates/parley-vous-core/src/port/mod.rs): the filesystem, stdout and stderr, the clock, the environment, and randomness. The traits are the ports' definition. Each is shaped so that the Rust adapter can implement it and a WebAssembly host can provide it as an import: every operation is synchronous, takes and returns bytes or plain values, completes before it returns, and holds no file handle, callback or async runtime. A file is opened and closed inside the operation that writes it, so a close error is reported as that operation's error, and a stream write returns only once the bytes have left the host's buffers (§5.4). How each operation crosses the WebAssembly boundary is not defined yet: the import names, the encoding of strings, lists, options and errors, who allocates a returned buffer, and what a host does with a failure it cannot report. flyingrobots/parley-vous#249 defines it once for every adapter, before the TypeScript and Python adapters implement it. A path is an absolute POSIX path as UTF-8 text, as the specification's paths are (§5), and the core builds every path it passes, normalised: no empty, `.` or `..` component, no trailing `/`, no NUL. A host refuses any other path before it acts, because on POSIX a trailing `/` follows a symbolic link, and a removal named that way would delete outside the path the core named. No operation follows a final symbolic link to create a file or directory: `append` creates a file only by an exclusive create, appends to an existing file a link points to, refuses a dangling link, and never refuses a file another writer created first; its documentation gives the host's steps. Table 1b lists each port and its operations.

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

A port is added only when a rule in the specification needs something none of these give, and removed when no rule needs it. The core crate is `no_std`, so it cannot reach the operating system except through a port. CI checks that by building it for `wasm32v1-none`, a target with no `std` at all, and compiles it for `wasm32-unknown-unknown`, the adapters' target. That is a compile check of the library; the loadable module the adapters will instantiate is built under flyingrobots/parley-vous#249.

## What is built

Most of the protocol's logic exists today, but as rewrites rather than as a core: the writer's rules in both TypeScript and Python, the reader's in TypeScript only. The only Rust code is the core crate's ports and their in-memory implementation. Table 2 lists each part and its state on `main`, checked on 2026-11-30.

| Part | State | Where | Tracking |
| --- | --- | --- | --- |
| Specification v0.3 | Built | [`spec/parley-vous-v0.3.md`](../spec/parley-vous-v0.3.md) | |
| Message schemas | Built as 17 drafts at `1.0.0`; none released, so `schemas/released/` does not exist | [`schemas/`](../schemas/README.md) | [Releasing the spec](workflows/release-spec/README.md) |
| Message SDL | Built; the source of every message shape by spec §4.4, but nothing is generated from it yet (flyingrobots/parley-vous#119): the schemas are hand-written and a test holds them to it | [`spec/parley-vous.graphql`](../spec/parley-vous.graphql) | flyingrobots/parley-vous#116 |
| Generated message types | Not built | | flyingrobots/parley-vous#120, flyingrobots/parley-vous#121, flyingrobots/parley-vous#123 |
| Core | Not built: the crate exists and holds the ports, but no rule | [`crates/parley-vous-core`](../crates/parley-vous-core/src/lib.rs) | flyingrobots/parley-vous#222, flyingrobots/parley-vous#223 |
| Ports | Built: five ports as Rust traits, each with an in-memory implementation, a test of each operation, and failure injection for every documented error; nothing calls them yet | [`crates/parley-vous-core/src/port`](../crates/parley-vous-core/src/port/mod.rs), [The ports](#the-ports) | flyingrobots/parley-vous#241 |
| Ports as WebAssembly imports | Not defined | | flyingrobots/parley-vous#249 |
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
