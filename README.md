# Parley-vous

**Give your tools a voice. Give your agents a memory.**

Parley-vous is a portable protocol for the evidence and history of programs that agents call. A conforming tool announces what it can do, answers in machine-readable lines, records what it did in a receipt on disk, and leaves that receipt where a later agent, one that never saw the run, can reconstruct what happened. It needs no daemon, no database and no other infrastructure. Table 1 gives the three things it does.

| Verb | What the tool does | What carries it |
| --- | --- | --- |
| Speak | Describes its commands, effects and output, and answers in JSON Lines, every line carrying a versioned schema id | Structured contracts: the [specification](spec/parley-vous-v0.3.md) and its [schemas](schemas/README.md) |
| Record | Writes a receipt of every run that starts, announced before the work begins, with its arguments, interpretation, inputs, decisions and outcome | Durable receipts on disk |
| Remember | Lets an agent query receipts and the optional shared history by purpose, and states what each answer left out | Queryable history |

_Table 1. Speak, record, remember. Each layer is useful without the next: a tool that only speaks and records needs nothing else installed._

> **Status on 2026-12-04.** Nothing is released under the Parley-vous name yet. The [specification](spec/parley-vous-v0.3.md) is at `0.3.0` and its nineteen `parley-vous.*` message schemas are drafts at `1.0.0`, both under Unreleased in the [changelog](CHANGELOG.md); §8 and §9, the history layer, stay informative. Most protocol rules are now in a Rust core. Of the language packages, only the Rust crate [`parley-vous`](crates/parley-vous) (not on crates.io) calls it, linking it directly; the TypeScript package [`parley-vous`](packages/parley-vous/README.md) (not on npm) and the Python writer [`parley_emit.py`](packages/parley-emit-py/README.md) still run engines of their own. The last releases are under the former names: `@flyingrobots/parley-emit` 0.4.0 and `@flyingrobots/parley-read` 0.2.0 on npm, and `parley_emit.py` 0.3.0 on GitHub. [What exists](#what-exists-today) lists each capability's state, and the [roadmap](docs/ROADMAP.md) gives the order of the remaining work.

Parley-vous is a protocol first and libraries second: the specification defines it, and every library here is an implementation that conforms to it.

## What it gives a tool and an agent

A tool developer gains a protocol around the tool's own logic, and an agent gains evidence it can query instead of a transcript it never saw. This section shows each side.

A tool that adds the writer library gets structured output, self-describing commands and schemas, a receipt for every run that starts, a content-addressed identity for each invocation whose inputs can be settled, structured errors, redaction of the secrets and credential sources it declares, a record of its inputs, local retention, optional shared history, and human-readable output that does not displace the machine-readable records. The tool owns its domain logic, and Parley-vous owns the execution protocol around it.

An agent can answer questions that are otherwise hard to answer without having taken part in the run or inherited the context window that did. Table 2 lists them; each works today through the TypeScript reader, and the core is taking them over (see [Reader and context recovery](#reader-and-context-recovery)).

| Question | How the agent answers it |
| --- | --- |
| What happened while I was gone? | Query the receipts and the shared history |
| Why was that decision made? | Read the recorded decision (`receipt.step`) and its reason |
| Did we already run this? | Compare invocation identities (`inv`), where both runs carry one |
| Did the answer change? | Compare the results of runs with one `inv`; runs that differ are kept apart, never folded together |
| Did it really finish? | Inspect the run's lifecycle and its `end` record |
| What supports this summary? | Open the records the digest names |
| What am I not seeing? | Read the lens: the view, the exclusions and the budget the answer was bounded by |

_Table 2. Questions an agent can answer from the evidence. None of them needs the earlier conversation, only the receipts._

Parley-vous does not replace a model's context window. It gives the model an external, inspectable source of evidence to build that context from.

## The five products

The repository is one protocol and four things built on it. Table 3 names each and where it stands.

| Product | Purpose | Where it stands |
| --- | --- | --- |
| Protocol | A contract for the output of agent-facing programs | Spec `0.3.0` and 17 draft schemas, unreleased |
| Writer | Instrument a tool so it produces structured execution evidence | Most writer rules are in the Rust core; the TypeScript package and the Python file still run their own |
| Reader | Interpret, validate, fold and query that evidence | The core reads, validates, folds, queries, ranks, digests under a budget or declines, and drills down; the native Rust adapter calls it |
| History | Shared operational memory across tools, agents, repositories and sessions | The core owns the shared stream, declared-value projection and suspected-secret refusal. The legacy TypeScript package supplies its own transforms. |
| Developer SDK and tooling | Make the protocol easy to adopt, generate types and check conformance | SDL generation, release gates and the doctor work; the Rust crate runs on Unix and the CLI is planned |

_Table 3. The five products. The protocol is the product; the other four implement or support it._

Each product's detail is in [What exists today](#what-exists-today).

## Architecture

Parley-vous is built as one Rust core that holds every protocol rule, with a thin package in each language over it. Figure 1 shows that target and which connections exist on `main` today.

```mermaid
flowchart TB
    callers["Humans, agents, applications and CLI tools"]
    ts["TypeScript package parley-vous<br/>(legacy: its own engine)"]
    py["Python writer parley_emit.py<br/>(legacy: its own engine)"]
    rs["Rust crate parley-vous<br/>(native Unix adapter)"]
    others["C# and Go packages<br/>(planned)"]
    wasm["WebAssembly module<br/>(exports bridge, probe and conformance)"]
    subgraph core["Rust core: every protocol rule"]
        areas["Writer and lifecycle, reader and validation,<br/>identity and digests, privacy and redaction,<br/>history stream, queries and folding"]
    end
    out["Streams, receipts and history"]
    callers --> ts
    callers --> py
    ts --> out
    py --> out
    ts -.->|"missing: #243"| wasm
    py -.->|"missing: #218"| wasm
    others -.->|"missing: #316, #317"| wasm
    wasm -->|"bridge calls"| core
    callers --> rs
    rs -->|"native ports and bridge calls"| core
    core --> out
```

_Figure 1. The target architecture and what is connected. A solid arrow exists on `main`; a dashed arrow is missing and names the issue that adds it. The Rust crate links the core. The TypeScript and Python packages produce streams, receipts and history with their own engines._

The core performs no I/O of its own. It reaches files, streams, the clock, the environment and randomness through five ports, which each package implements for its runtime; languages other than Rust reach the core through one WebAssembly module. The [native Rust example](crates/parley-vous/examples/native_tool.rs) runs a handler and reads its receipts through the linked core. The [architecture page](docs/ARCHITECTURE.md) has the design, the ports, the boundary and a call-path map of every capability.

The result is that a rule fixed in the core will reach every language at once, once each package calls it.

## What exists today

Each capability is in one of three states, defined in Table 4. The tables after it go area by area; each state was checked against `main` on 2026-12-04.

| State | Meaning |
| --- | --- |
| Rust core | The rule is in `crates/parley-vous-core`, with tests. The legacy packages still hold their own copy until they migrate. |
| Legacy TypeScript package (migrating) | Only the TypeScript package `parley-vous` has it, in its own engine; the core does not have the rule yet. |
| Planned | No code on `main`; the linked issue owns it. |

_Table 4. The three states. "Rust core" says where the rule is decided, not that a shipped package uses it: none does yet._

The Python writer, `parley_emit.py`, has its own engine for the writer's capabilities in Tables 5 to 8 and the `--human` rendering. It has no shared history stream and no reader; the Python reader is planned ([#220](https://github.com/flyingrobots/parley-vous/issues/220)).

### Protocol and structured communication

An agent can learn what a tool does, what it emits, what effects it declares and how to read its output, without scraping terminal prose. Table 5 lists the parts.

| Capability | State |
| --- | --- |
| JSON Lines on stdout and stderr, every line carrying a schema id and version | Rust core |
| Seventeen versioned message schemas, generated from one SDL | Rust core (drafts at `1.0.0`, unreleased) |
| A fresh run id generated for each execution, and one `seq` counter across every stream of a run | Rust core; checking that no existing evidence already holds the id is planned ([#362](https://github.com/flyingrobots/parley-vous/issues/362)) |
| Structured errors and warnings with stable codes | Rust core |
| Command discovery (`--schema`, `--help`), declared effects and bookkeeping | Rust core |
| Pagination through `page` records | Rust core |
| Listing the file formats a tool reads and writes | Planned ([#238](https://github.com/flyingrobots/parley-vous/issues/238)) |

_Table 5. Protocol and structured communication. The contract is complete enough for a tool to describe itself fully today._

Sections 1 to 7 of the specification define all of this normatively.

### Execution receipts

Every run that starts leaves a receipt on disk, whether anyone asked for it or not. Table 6 lists what the receipt machinery does.

| Capability | State |
| --- | --- |
| A receipt for every run that reaches its bootstrap line, its path announced in that first line, before any work | Rust core |
| A run that cannot start (no usable receipt location, unparseable arguments) normally writes one `startup.failed` line to stderr, exits `3` and leaves no receipt, so captured stderr is its evidence (spec §3.2). A host failure can change that. An empty receipt reserved before the failure may remain when its removal fails or cannot be confirmed; the writer then reports its path as the place to inspect. A clock reading no line can hold leaves stderr empty: a run that fails to start still exits `3`, and a clock that refuses during bootstrap or reservation itself ends the run with status `4` | Rust core |
| The receipt under `.parley-vous/receipts/` in the repository, or under the XDG state directory, with its own ignore file | Rust core |
| Raw arguments beside their resolved interpretation, and decision records (`receipt.step`) | Rust core |
| Fields a record carries in the receipt copy only (`receiptExtra`) | Rust core |
| Sidecar files for records over 64 KiB, named in the receipt with their SHA-256 | Rust core |
| Startup failure, failure and end, with a defined exit status | Rust core |
| Retention by count, recovery of an interrupted retention pass, and a dry run that changes nothing | Rust core ([#282](https://github.com/flyingrobots/parley-vous/issues/282)) |
| Refusing a run id that existing evidence already reserves | Planned ([#362](https://github.com/flyingrobots/parley-vous/issues/362)) |

_Table 6. Execution receipts. Everything but the run-id reservation is in the core._

Spec §5 defines where a receipt goes and what it holds.

### Invocation identity

Two runs can be shown to ask the same question within the inputs they declare, even when the tool is not deterministic. That identity, `inv`, supports repeat detection, change detection and replay eligibility, and two runs with one `inv` and different results are both kept as a divergence. Table 7 lists the parts.

| Capability | State |
| --- | --- |
| `inv`, a SHA-256 fingerprint of the question, with object members in RFC 8785 order | Rust core ([#339](https://github.com/flyingrobots/parley-vous/issues/339)) |
| Digests of files, directory trees and stdin; reading an input and digesting it in one call | Rust core |
| Excluding paths and credentials from an input, and recording an input that could not be read | Rust core |
| A warning for a declared input not read through the writer | Planned ([#333](https://github.com/flyingrobots/parley-vous/issues/333)) |

_Table 7. Invocation identity. The identity is in the core; the warning for an input read around the writer is still to come._

Spec §2.2 defines `inv` and links the derivation the core supplies.

### Privacy and evidence integrity

Secrets a tool declares are kept out of every stream and receipt; a credential the tool does not declare may be written verbatim, so tool authors must declare every secret argument, variable and credential source (spec §5.3). The protocol also keeps apart what a producer reports, what a digest establishes, what schema validation establishes and what independent verification establishes. A receipt is a record of what the program reports it did, not proof that it is true. Table 8 lists the parts.

| Capability | State |
| --- | --- |
| Declared secrets: argument flags, environment variables and logical credential sources | Rust core |
| Redaction of strings, numbers, booleans and member names, with `redaction` events that say where | Rust core |
| Withholding a record that redaction made invalid against its schema | Rust core |
| `end.redacted` true whenever a redacted line may have reached the receipt (fails closed) | Rust core ([#329](https://github.com/flyingrobots/parley-vous/issues/329)); the legacy packages set it on any redaction |
| Refusing duplicate keys; exact numbers beyond a double's range | Rust core |
| Operations beneath a directory handle the writer holds open never follow a link; receipt placement does follow a link that resolves to a directory (spec §5) | Rust core |
| Validating a tool's unchanged records against their schema, with a warning | Planned ([#328](https://github.com/flyingrobots/parley-vous/issues/328)) |

_Table 8. Privacy and evidence integrity. The fail-closed redaction flag is the core's alone: the legacy packages decide it differently._

Spec §5.3 defines the redaction rules.

### Shared history

The shared history stream is an optional, infrastructure-free memory layer: each tool's receipt lines are also appended to one timeline across tools, repositories and agents. The receipt keeps the full record; the stream can carry a reduced one. Table 9 lists the parts.

| Capability | State |
| --- | --- |
| The stream, at `PARLEY_VOUS_HISTORY` or an existing state directory, in daily segments | Rust core ([#283](https://github.com/flyingrobots/parley-vous/issues/283)) |
| Appends from concurrent writers, and retention by whole segments | Rust core ([#283](https://github.com/flyingrobots/parley-vous/issues/283)) |
| Recording a session id that correlates runs across tools and agents, never inventing one | Rust core, given the session already resolved |
| Inheriting the session from `PARLEY_VOUS_SESSION` | Legacy TypeScript package (migrating), and the Python writer |
| Projections and transforms of the stream copy, with their provenance (`history.transform`) and revalidation | Rust core ([#284](https://github.com/flyingrobots/parley-vous/issues/284)); legacy TypeScript package (migrating) |
| The built-in `declaredProjection`, and refusing a line that looks like it carries a credential | Legacy TypeScript package (migrating); core [#285](https://github.com/flyingrobots/parley-vous/issues/285) |

_Table 9. Shared history. The stream and its transform are in the core; the built-in transforms are not yet._

Spec §8 describes the stream, and stays informative.

### Reader and context recovery

The reader rebuilds runs from receipts and answers a query shaped by who is asking and why. Table 10 lists the parts.

| Capability | State |
| --- | --- |
| Locating receipts, parsing lines as a stream, and quarantining malformed lines | Rust core |
| Rebuilding bundles: copies deduplicated by `(run, seq)`, sidecars restored and checked | Rust core |
| Validating each recognised protocol record against its exact schema version; a tool's own record skips schema validation and is reported unvalidated when its envelope's `t` and `seq` are within bounds, and invalid when they are not (Listing 1's `theme-book.count` is one), and a `parley-vous.*` version the core ships no schema for is checked only in part | Rust core |
| Ruling a run in or out for reuse | Rust core |
| Folding runs with one `inv` and one result; runs that diverge stay apart | Rust core |
| A query that names its asker and purpose, is refused with structured reasons or recorded as evidence, and ranks records by one of five views | Rust core ([#289](https://github.com/flyingrobots/parley-vous/issues/289)) |
| A digest bounded by a budget, which accounts for what it left out or declines | Rust core ([#290](https://github.com/flyingrobots/parley-vous/issues/290)) |
| Drill-down: opening records by `(run, seq)` in full, with a byte bound and a deadline, recorded as a query | Rust core ([#292](https://github.com/flyingrobots/parley-vous/issues/292)) |
| An index for large histories, if measurement shows one is needed | Planned ([#140](https://github.com/flyingrobots/parley-vous/issues/140)) |

_Table 10. Reader and context recovery. The core answers queries with a bounded digest and opens records by drill-down; the native Rust adapter calls it._

The five views are `what-ran`, `what-failed`, `what-changed`, `how-it-decided` and `everything`. They are ranking presets, not reasoning engines: each orders the records a query selects.

### Human-facing output

A person can watch a tool while an agent reads its records. Table 11 lists the parts.

| Capability | State |
| --- | --- |
| `--human` rendering, custom renderers and captured console output | Legacy TypeScript package (migrating), and the Python writer; core [#287](https://github.com/flyingrobots/parley-vous/issues/287) |
| Interactive terminal sessions (`mainInteractive`): the display routed away from the protocol streams, raw-mode input and resize events | Legacy TypeScript package (migrating) ([#360](https://github.com/flyingrobots/parley-vous/issues/360), [PR #361](https://github.com/flyingrobots/parley-vous/pull/361)) |

_Table 11. Human-facing output. Both live in the packages today, and the `--human` decision has a core issue._

The [package README](packages/parley-vous/README.md#interactive-terminal-applications) shows how a tool uses the interactive entry point.

### Developer tooling

The repository holds the checks that keep the schemas, the generated types and the packages from drifting apart. These are repository tooling under `scripts/`, not part of either engine, so Table 12 says where each one is instead of using the three states.

| Capability | Where it is |
| --- | --- |
| The SDL as the source of every message shape; JSON Schemas and Rust, TypeScript and Python types generated from it in a hermetic Docker image, with a freshness check | Repository (`bun run generate`, `bun run generate:check`) |
| Python message types and bridge payload types | Generated and checked, not used by any package yet |
| Release eligibility checks and the release gate | Repository (`scripts/release-check.ts`, `bun run release-gate`) |
| The doctor, which checks a captured run against the spec | Repository (`bun run doctor`) |
| Shared conformance data: numbers, string formats, `inv`, lines, receipt locations, the ignore file | [`conformance/`](conformance/README.md), read directly by the Rust, TypeScript and Python tests |
| One conformance suite run against every package | Planned ([#226](https://github.com/flyingrobots/parley-vous/issues/226)) |
| Integration tests of the installed packages | Planned ([#313](https://github.com/flyingrobots/parley-vous/issues/313)) |
| Publishing npm, PyPI and crates.io from one tag | Planned ([#224](https://github.com/flyingrobots/parley-vous/issues/224)) |

_Table 12. Developer tooling. Generation and the release gates work; the cross-package checks are still to come._

The [open issues](https://github.com/flyingrobots/parley-vous/issues) hold the rest of the work, and the [roadmap](docs/ROADMAP.md) orders it.

## Two layers, and the dependency runs one way

The output contract stands alone, and the history stream is built on it, never the reverse. Table 13 shows the two layers.

| Layer | What it is | Requires |
| --- | --- | --- |
| **The output contract** | How a program speaks: JSON Lines, published schemas, a bootstrap line, a durable receipt | **Nothing.** A conforming tool is useful on its own |
| **The history stream** | An optional shared sink where receipt lines from every tool, agent and session collect into one timeline | Opt in by configuring a path: `PARLEY_VOUS_HISTORY`, or the state directory the writer looks for. The reader reads it back (§9, informative) |

_Table 13. The two layers. The stream consumes the format; it is never a prerequisite for it._

This order matters. A tool that conforms is fully useful with no daemon, no database and no setup. Invert the dependency and nobody could use these tools without adopting the whole system.

## What a conforming run looks like

A run announces itself, answers and closes, as Listing 1 shows.

```jsonl
{"event":"run","t":1795326412345,"seq":0,"producer":{"tool":"theme-book","v":"0.2.1","hostname":"mac-desk"},"tool":"theme-book","v":"0.2.1","inv":"inv_7f3a9c1e","run":"01JD3KM4R7S2T9U1V6W3X8Y5Z0","session":"ses_9c4f","paths":{"receipt":"/work/site/.parley-vous/receipts/01JD3KM4R7S2T9U1V6W3X8Y5Z0.jsonl"},"_schema":{"id":"parley-vous.run.bootstrap","version":"1.0.0"}}
{"event":"result","t":1795326412380,"seq":2,"run":"01JD3KM4R7S2T9U1V6W3X8Y5Z0","producer":{"tool":"theme-book","v":"0.2.1","hostname":"mac-desk"},"value":5,"_schema":{"id":"theme-book.count","version":"1.0.0"}}
{"event":"end","t":1795326412381,"seq":3,"run":"01JD3KM4R7S2T9U1V6W3X8Y5Z0","producer":{"tool":"theme-book","v":"0.2.1","hostname":"mac-desk"},"status":0,"receipt":"/work/site/.parley-vous/receipts/01JD3KM4R7S2T9U1V6W3X8Y5Z0.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}
```

_Listing 1. The stdout of a run that answers one number. The bootstrap and `end` lines are validated against their schemas by `bun run check`; the result is the tool's own record._

The result is `seq: 2` because `seq: 1` went to the receipt's first line: a run holds one counter across every stream. The bulk (the argument echo, the resolved interpretation, the input digests) goes in the receipt, because **stdout carries what you need to act and the receipt carries what you need to verify**.

## Why the receipt lives on disk

The moment you want a receipt is after something went wrong, which is exactly when a stream is gone. A receipt on disk can be read tomorrow, by a different agent, in a session that did not run the command; a stream is available only to whoever knew in advance to capture it.

## Reading is an act

A query against history declares who is asking and why, and the answer is shaped by that. There is no view from nowhere: purpose is what makes relevance computable, and a reading carries the lens it came through, so a later reader knows what it was. Purpose selects one of the five views; the asker's identity and free-text notes are recorded and do not change the ranking.

The read is itself evidence. In the core, a query is refused with structured reasons or recorded through the writer. In the TypeScript package's [`parley-vous/read`](packages/parley-vous/README.md#reading-parley-vousread), a bounded digest also names the query that produced it, the records it represents and what it left out, and a drill-down opens the records it names. A [cold resume on real history](docs/topics/reader/cold-resume.md) records what an agent with no other context reconstructed from fifty real receipts, checked against `git log`, and what it missed.

The protocol text is not settled here: spec §8 and §9 stay informative in v0.3. The mechanisms exist and are tested, and making them normative is a decision for a spec version, not a library.

## Documents

The documentation index routes to every page; these are the ones to start with.

- [The specification](spec/parley-vous-v0.3.md): normative, versioned independently of any implementation.
- [Schemas](schemas/README.md): JSON Schema for every message type, each versioned on its own.
- [Architecture](docs/ARCHITECTURE.md): the core, its ports, the WebAssembly boundary and what is built.
- [Roadmap](docs/ROADMAP.md): the milestones, their outcomes and the issues that own them.
- [Related work](docs/topics/related-work/README.md): the neighbouring specifications, what Parley-vous borrows from each, and what is its own.
- [Documentation index](docs/README.md): every other page, by the job it does.
- [`AGENTS.md`](AGENTS.md): the working agreement for this repository.

These pages, like this one, describe `main`.

## License

[Apache-2.0](LICENSE). See [NOTICE](NOTICE).
