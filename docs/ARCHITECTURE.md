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

Two questions are open and are not decided by this page. The first is how an adapter reaches the core: a native library per platform, or one WebAssembly build that every runtime loads. The second is the exact list of ports, which is settled when the core is written against them.

The design exists so that supporting another language costs one adapter, not another implementation of the protocol.

## What is built

Most of the protocol's logic exists today, but as rewrites rather than as a core: the writer's rules in both TypeScript and Python, the reader's in TypeScript only. No Rust code exists. Table 2 lists each part and its state on `main`, checked on 2026-11-29.

| Part | State | Where | Tracking |
| --- | --- | --- | --- |
| Specification v0.3 | Built | [`spec/parley-vous-v0.3.md`](../spec/parley-vous-v0.3.md) | |
| Message schemas | Built as 17 drafts at `1.0.0`; none released, so `schemas/released/` does not exist | [`schemas/`](../schemas/README.md) | [Releasing the spec](workflows/release-spec/README.md) |
| Message SDL | Built, checked against the schemas, not yet their source | [`spec/parley-vous.graphql`](../spec/parley-vous.graphql) | flyingrobots/parley-vous#116 |
| Generated message types | Not built | | flyingrobots/parley-vous#120, flyingrobots/parley-vous#121, flyingrobots/parley-vous#123 |
| Core | Not built | | |
| Ports | Not defined | | |
| TypeScript writer and reader | Built, as a rewrite: rules and Bun I/O together, about 7,200 lines excluding the generated schema bundle; not published as `parley-vous`, while its predecessors `@flyingrobots/parley-emit` and `@flyingrobots/parley-read` are still on npm and not deprecated | [`packages/parley-vous`](../packages/parley-vous/README.md) | flyingrobots/parley-vous#224, flyingrobots/parley-vous#225 |
| Python writer | Built, as a rewrite: one standard-library file, about 2,500 lines including its embedded schemas; not on PyPI. Its latest GitHub release, 0.3.0, predates the rename to Parley-vous; the file on `main` is unreleased | [`packages/parley-emit-py`](../packages/parley-emit-py/README.md) | flyingrobots/parley-vous#218 |
| Python reader | Not built | | flyingrobots/parley-vous#220 |
| TypeScript adapter | Not built | | |
| Python adapter | Not built | | |
| Rust API and CLI | Not built | | flyingrobots/parley-vous#222, flyingrobots/parley-vous#223, flyingrobots/parley-vous#138 |
| Doctor | Built; repository tooling, not a conforming program | [`scripts/doctor.ts`](../scripts/doctor.ts), [Conformance checking](topics/conformance/README.md) | |
| Numeric corpus | Built: 50 cases | [`conformance/numbers`](../conformance/numbers/README.md) | |
| Conformance suite for every package | Not built | | flyingrobots/parley-vous#226 |
| Release eligibility checker and gate | Built; refuses both `parley-vous` and `parley-emit-py` today, because the 17 schemas they carry are drafts | [`scripts/release-check.ts`](../scripts/release-check.ts), [`scripts/release-gate.ts`](../scripts/release-gate.ts) | |
| Release workflows | Built for `parley-vous` on npm and for the Python file | [`.github/workflows/`](../.github/workflows/) | flyingrobots/parley-vous#224 |
| Schemas served at their `$id` | Not built | | flyingrobots/parley-vous#215 |

_Table 2. Each part and its state on `main`. The writer's rules exist twice, in the TypeScript and Python rewrites, the reader's once, and the core that would hold them all once does not exist yet._

The specification is what the core must conform to, not the rewrites. Their test plans ([writer](topics/parley-emit/test-plan.md), [Python writer](topics/parley-emit-py/test-plan.md), [reader](topics/parley-read/test-plan.md)) and tests are evidence of how the specification has been read so far, and a useful starting suite for the core. Where a rewrite and the specification disagree, the specification wins, or is changed deliberately and versioned.

## What the design changes in the existing plan

The open issues were written for a rewrite in each language, so several of them describe work this design replaces. Table 3 names them; each is to be rewritten to match, and none has been yet.

| Issue | As written | Under this design |
| --- | --- | --- |
| flyingrobots/parley-vous#220 | A Python reader ported from the TypeScript reader | The read side of the Python adapter |
| flyingrobots/parley-vous#222, flyingrobots/parley-vous#223 | A Rust crate equivalent to the npm writer and reader | The core, plus the Rust adapter |
| flyingrobots/parley-vous#218 | `parley_emit.py` becomes the PyPI package, still one vendorable standard-library file | The Python adapter; whether a standard-library-only file survives depends on how adapters reach the core |
| flyingrobots/parley-vous#224 | One workflow publishes npm, PyPI and crates.io in lockstep | Unchanged in aim; each package's version still moves on its own |
| flyingrobots/parley-vous#226 | A conformance suite with "a thin adapter per package" that runs a case | Unchanged in aim, but its per-package runner is a test harness, not an adapter in this page's sense; the issue should use another word |

_Table 3. Open issues the design changes. Until they are rewritten, they describe rewrites the design is meant to avoid._

The existing packages keep working while the core is built. The aim is that replacing a rewrite with an adapter changes no message and no public API; that is a goal to test, not a guarantee, and the Python distribution may change if the standard-library-only file cannot reach the core.
