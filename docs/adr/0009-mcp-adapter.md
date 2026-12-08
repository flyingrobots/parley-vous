# ADR 0009: Should there be a Parley-vous MCP adapter?

Status: **accepted** by the owner on 2026-12-05: build later, high priority, in a separate repository, read-only at first. Implementation: flyingrobots/parley-vous#443. This record is research; merging it does not build the capability.

## Contents

- [Recommendation](#recommendation)
- [The idea and its users](#the-idea-and-its-users)
- [What exists today](#what-exists-today)
- [What MCP offers](#what-mcp-offers)
- [The sketch](#the-sketch)
- [A client that calls many times](#a-client-that-calls-many-times)
- [What an MCP client may see](#what-an-mcp-client-may-see)
- [Protocol impact](#protocol-impact)
- [Options and cost](#options-and-cost)
- [Limits of this record](#limits-of-this-record)
- [The decision asked of the owner](#the-decision-asked-of-the-owner)
- [The owner's decision](#the-owners-decision)

## Recommendation

**Build it later, as a small Rust MCP server in a separate repository over the `parley-vous` crate, read-only, with no protocol change.** The reading it would serve already exists: the Rust crate calls the core's read and drill-down today (`Adapter::query`, `Adapter::open`), and the core's lens, budget and decline are what an agent's context window needs. Three things make it not worth building yet, and none of them is protocol. First, the crate is not published (#224), so an outside repository cannot depend on it by version. Second, every call would be a recorded read whose receipt nothing deletes, and each loads the whole history; an agent that calls in a loop fills and slows the history it reads, so the core needs a retention option for a reader's own receipts first. Third, the CLI of #138 will give an agent with a shell the same reads as JSON Lines, and MCP only adds value for clients that have no shell or that benefit from typed tool schemas. Settle retention and publish the crate, then build it; until then, the CLI is the cheaper path.

## The idea and its users

An MCP adapter would let a Model Context Protocol client, typically an AI agent's host, discover Parley-vous tools, query a working directory's history, open evidence records and inspect receipts, without MCP becoming a dependency of the protocol (the owner's roadmap review of 2026-12-04, recorded in #383). Its users are agents, not people: an agent about to change a program asks "what ran here, what failed, and what did it emit", reads a bounded digest, and opens the records it needs. That is the reader §9 describes: a read declares who asks and why, is shaped by its purpose, and says what it left out. People are better served by the CLI (#138) or a browser (ADR 0007, #384). The adapter earns its place only where an agent cannot run a command, or where tool schemas the client already understands make the reader easier to use correctly than a command line.

## What exists today

The reading an MCP server needs exists in the core and is already callable from Rust. What does not exist is a published crate, a reader that bounds its own receipts, or any MCP code. Table 1 lists the evidence, from `main` at `6d579a1a`.

| Fact | Source |
| --- | --- |
| The Rust crate `parley-vous` exposes the core's read as `Adapter::query` (returns the digest or a decline) and the drill-down as `Adapter::open`, both on Unix only, plus the bridge's `Adapter::read` | `crates/parley-vous/src/adapter.rs` (`query`, `open`, `read`); `crates/parley-vous/src/lib.rs` (`#[cfg(unix)]`) |
| The crate is not published: `version = "0.0.0"`, `publish = false`, pending #224. The crate ships no command-line executable, and the Rust CLI is planned | `crates/parley-vous/Cargo.toml`; `crates/parley-vous/src/lib.rs` (module comment); `docs/ARCHITECTURE.md` (capability table: "Rust CLI", "Planned", #138) |
| The WebAssembly bridge has one `read` call that takes a `ReadRequest` holding a `parley-vous.query@1.0.0` record: a ranked read returns the lens in `answer`, and a query with `records` returns one outcome per id in `opened`. No package loads the module yet | `wit/parley-vous.wit` (the `read` function's comment); `docs/ARCHITECTURE.md` ("WebAssembly interface" row) |
| A read states an asker (`tool` required; `task` never inferred), a view (`what-ran`, `what-failed`, `what-changed`, `how-it-decided`, `everything`), a window and a budget (`records`, optional `bytes` and `ms`). A malformed question is refused, writes nothing and is not a run | `docs/topics/parley-read/README.md` ("Making a read", "A refused read is not a run"); `docs/topics/parley-read/core-query.md` |
| A read answers with one `parley-vous.lens` record naming the query, asker, view, budget, window, fold, `loss`, per-run sections and the records it names. A run section carries `run`, `tool`, `v`, `argv`, `resolved`, `inv`, `outcome`, `reason`, `head`, `folded`, `dropped`, and no redaction flag | `schemas/parley-vous.lens.schema.json` (`properties`, `runs.items.properties`); `docs/topics/parley-read/core-digest.md` |
| A read or drill-down that cannot meet its budget declines: a `parley-vous.error` with code `query.over_budget` whose `detail` carries `sufficient` or `at_least`, status 2, and no lens. There is no default time budget | `docs/topics/parley-read/core-digest.md` ("The deadline and the decline", Table 2); `docs/topics/parley-read/core-query.md` ("At scale") |
| A drill-down opens records by `(run, seq)` under an optional `budget.bytes`, one outcome per id (`opened`, `sidecar_unavailable`, `run_not_found`, `seq_not_found`, `over_budget`), each with its bundle's ruling (`redacted`, replay) | `docs/topics/parley-read/core-drilldown.md` (Table 2) |
| Every read and every drill-down is a run with its own receipt; a read states no retention, so nothing deletes its receipts; the next read sees them | `docs/topics/parley-read/core-query.md` ("The read", steps 2 to 5); `docs/topics/parley-read/README.md` ("A read never expires the history it reads") |
| There is no index: each read and drill-down loads the whole history. One measurement put a phase at about 40 ms for 1,000 records and 4 to 10 seconds for 100,000 records in many receipts | `docs/topics/parley-read/core-query.md` ("At scale", Table 3); #410 |
| The read's options carry the reader's own identity (`reader`) and a session that is never invented; the working directory read is the environment's | `crates/parley-vous-core/src/read/answer.rs` (`QueryOptions`) |
| Discovery is a run: `app --schema` emits one `command` line per command and one `schema` line per message schema, so a discovery leaves a receipt. A `command` line carries `name`, `intent`, `effects`, `secrets` and `emits`, and no description of the command's arguments | spec §4.1, §4.2; `schemas/parley-vous.command.schema.json` (`properties`) |
| The core embeds the repository's protocol schemas, but the table is `pub(super)`, not part of the crate's public API | `crates/parley-vous-core/src/read/shipped.rs` (`SHIPPED`) |
| Every message schema is still a draft: there is no `schemas/released/` | `schemas/` listing; `CHANGELOG.md` (`[Unreleased]`) |

_Table 1. What an MCP adapter would be built from. The reading is callable from Rust today; publication, bounded retention for a reader and any MCP code are missing._

Every ask in the issue maps onto something the core already returns. The gaps are in packaging and in how an interactive reader records itself.

## What MCP offers

I checked MCP only through the official Rust SDK's README, not the MCP specification itself. Table 2 lists what that README says, from `modelcontextprotocol/rust-sdk` at commit `37257723` (pushed 2026-12-03).

| Fact | Where in the README |
| --- | --- |
| `rmcp` is "an official Rust Model Context Protocol SDK implementation with tokio async runtime"; it implements the MCP `2026-07-28` specification and stays compatible with `2025-11-25`; a 3.x migration guide exists | Opening paragraphs |
| Tools have a name, a description and a JSON Schema for their parameters; clients discover them with `list_tools` and call them with `call_tool`. `outputSchema` may be any JSON Schema type and `structuredContent` any JSON value | "Tools" |
| JSON Schema draft 2020-12 is "the dialect the MCP spec requires" for `inputSchema` and `outputSchema` | "JSON Schema 2020-12" |
| A tool-level error (`CallToolResult::error`) reaches the user; a protocol error (`McpError`) is rendered opaquely | "Tools", "Error handling" |
| Resources are data a client reads, identified by URI, with resource templates for URI patterns | "Resources" |
| A stdio server is normally launched by the client as a child process; Streamable HTTP is the other server transport | "Build a Server", "Transports" |
| Roots, the way a client tells a server which directories it works in, are deprecated (SEP-2577) | "Roots" |
| Long-running tool calls can be materialised as tasks (an extension the client declares) | "Tasks" |

_Table 2. MCP as the Rust SDK's README describes it. Tools with JSON Schema 2020-12 parameters, started over stdio, are the part this adapter needs._

Two of these fit Parley-vous closely. The protocol's own schemas are JSON Schema 2020-12 documents (spec §4.2's example), so the lens and query schemas can be an MCP tool's `outputSchema` and `inputSchema` almost as they are. And a stdio server launched per client is one process per working directory, which matches a reader that reads the environment's working directory (`QueryOptions`, Table 1). One does not fit: `rmcp` is asynchronous on tokio, and the core's read is synchronous and can take seconds, so a server would run each read off the async executor (an inference from the README and the timings, not something I built).

## The sketch

The server is a thin translation: every rule (validation, ranking, folding, budget, decline, redaction ruling) stays in the core, and the server maps MCP calls onto core calls and core outcomes onto MCP results. It exposes three tools and one family of resources, read-only, as Table 3 shows.

| MCP surface | What it does | Core operation | Recorded? |
| --- | --- | --- | --- |
| Tool `parley_read` | Ask one question of the history: view, window, budget, optional note and fold; the asker's `tool` and `task` come from the client | `Adapter::query` (`query_receipts`), returning the lens as `structuredContent`, plus each named run's `Ruling.redacted` beside it | Yes: one run per call |
| Tool `parley_open` | Open records by `(run, seq)`, as a lens names them, under `budget.bytes` | `Adapter::open` (`open_records`), one outcome per id with its ruling | Yes: one run per call |
| Tool `parley_tools` | List the programs whose discovery runs (`--schema`, `--help`) the history holds, with each `command` line's `intent`, `effects`, `secrets` and `emits` | A read, then a drill-down of the `command` records it names; no core function answers "latest discovery per tool" directly | Yes: two runs per call |
| Resource template, one per protocol schema (for example `parley-vous://schema/{id}/{version}`) | Serve a Parley-vous protocol schema document | The core's embedded schemas, once exported (`read/shipped.rs`), or a pinned copy as the packages keep (`bun run sync-schemas`) | No: static, reads no history |

_Table 3. The MCP surface and the core operation behind each part. Everything that reads history is a tool, so every history read is one the client chose to make._

Outcomes map onto MCP results by whose problem they are. A refused question is a tool-level error carrying every refusal's `code`, `problem`, `remedy` and `field`, so the agent can fix the call in one round trip. A decline is a successful result, since "not within your budget" is an answer, carrying the `query.over_budget` error with its `sufficient` or `at_least` so the agent can retry deliberately. A core `QueryError` (a read that could not be located or written) is a tool-level error. Only a malformed MCP request is a protocol error.

Three rules keep the server honest to the reader it wraps. It never answers from `load_receipts` alone, which reads without recording: that would make every MCP read the one read §9 says should not happen silently. It never serves history as MCP resources: a resource listing would need a full load to enumerate runs, and a client may read resources without the agent deciding to, so each would be either an unrecorded read or a receipt nobody asked for. And it never invents a session: spec §2.1 says a program MUST NOT invent one, so the server passes through a session the client states as a tool argument or that the server inherits from its environment.

Tool discovery in the issue's sense can mean three things, and the sketch serves only the first two. Programs the history has seen describe themselves in their recorded discovery runs (§4.1), which `parley_tools` reads. The protocol's own schemas are static resources. Running `app --schema` live on a program the client names would execute an arbitrary binary on the host, and is left out; it could be added later behind an allow-list the operator configures.

## A client that calls many times

ADR 0007 found that every core read and drill-down is a run whose receipt is never deleted, and that each loads the whole history. For a person browsing, that was a reason to record per question rather than per click. For an MCP client it is sharper, because the client is a program: an agent may call `parley_read` and `parley_open` dozens of times in one task, and nothing in MCP stops it from calling in a loop. The consequences, and a mitigation for each, are in Table 4.

| Consequence | Why | Mitigation | Where it lives |
| --- | --- | --- | --- |
| The history fills with the agent's own reads | Each call writes a receipt (head, `query`, two `receipt.step`, the lens or the decline, `end`); only the read that made them excludes them, so the next answer can name the previous calls | A retention policy for the server's own read receipts, by count. Spec §5.1 permits it: a program's policy bounds the receipts it wrote, and the server records reads under its own identity (`QueryOptions::reader`), so it never deletes another tool's receipts | Core: a retention option for a reader (reads state none today) |
| Each call gets slower as the history grows | No index: every call loads every receipt. As an estimate, 1,000 calls add about 6,000 records, about 350 ms a phase at the measured rate for 10,000 records in receipts of five | Retention above; an index or a targeted drill-down load is #410 | Core |
| A call can run with no deadline | The core has no default `budget.ms` | The server states a `budget.ms` and a `budget.bytes` on every call when the client states none, and says so in the result; a decline then comes back as an answer | Server |
| The agent's reads are not grouped | A read carries a session only when one is supplied | Pass through the client's session (tool argument or environment); never invent one (§2.1) | Server |

_Table 4. What follows from recording every MCP call, and where each mitigation belongs. Only reader retention needs core work; the rest is the server's own policy._

Recording each call is right for an agent, more so than for a browser: an MCP tool call is one deliberate question, which is what §9 asks to be recorded. What is wrong is recording it with no bound. The core needs one option, retention of a reader's own receipts, before a server that a program calls in a loop is safe to ship.

## What an MCP client may see

An MCP client is usually a model's host, and whatever the server returns enters the model's context, which may be sent to a hosted model off the machine. So the question is what a receipt holds. Spec §5.3 says receipts are durable and "may contain file contents, resolved paths and prompts". Declared secrets are replaced with `[redacted]` before the receipt head is written, and a program MAY redact more, but name-based redaction misses odd names and pattern-based redaction misses odd values: the declaration is the floor, not the ceiling (§5.3). A lens run section carries `argv` and `resolved`, and a drill-down opens a record, and a sidecar's contents, in full (`core-drilldown.md`, Table 2).

The server therefore needs a stated exposure policy, which is its own, not the protocol's. The sketch proposes four defaults: serve only the working directory the server was started in; always state `budget.bytes`, so no single call returns an unbounded record; return each run's `Ruling.redacted` so the agent knows a record is partial and that replay is ruled out (§5.3: a reader MUST NOT replay from a redacted receipt); and require an explicit `parley_open` for record contents, never inlining them into a read. Narrowing what is served, as the informative history projection of §8 narrows what reaches a shared stream, would be a further option. §8 tells a reader to prefer the least-projected copy, which is right for evidence and means the server serves receipts as written. I did not check whether the core's writer-side transforms (`DeclaredProjection`, `SuspectedSecrets`, `docs/ARCHITECTURE.md`) can be applied on read.

What an MCP client sees is exactly what a receipt holds, less what the budget cuts. The server cannot make a receipt safer than its writer made it, so it should be opt-in per working directory and say so.

## Protocol impact

**None.** The server is a reader and an MCP translation of it. The asker, the views, the window, the budget, the lens, the decline, the drill-down by `(run, seq)`, the session and the discovery runs cover every tool in Table 3, and MCP appears nowhere in a message, a schema or the spec. The work the sketch needs lies outside the protocol:

- in the core, a retention option for a reader's own receipts (spec §5.1 already permits it);
- in the core's public API, an export of the embedded protocol schemas (`read/shipped.rs`), or a pinned copy in the server;
- optionally in the core, a function returning the latest discovery run per tool, so `parley_tools` is one recorded read instead of two;
- publication of the `parley-vous` crate (#224).

One schema change is worth naming because a different idea would need it. Exposing Parley-vous programs as MCP tools that the client can *run* would need each command's arguments as a JSON Schema for MCP's `inputSchema`, and a `parley-vous.command` line has no such field (Table 1). That would be a change to `parley-vous.command`, a draft edit recorded under Unreleased while it is unreleased (§4.5). This record does not propose it: running programs on a client's request is a different adapter with different risks. The lens's missing redaction flag (ADR 0007) does not matter here, since a server that calls the core in process has `Ruling.redacted`.

## Options and cost

The options differ mainly in where the server lives and how it reaches the core. All costs are estimates, not measurements, and each starts after its prerequisites land.

| Option | Where | Reaches the core by | Prerequisites | Cost (estimate) |
| --- | --- | --- | --- | --- |
| A: Rust stdio server over the crate (**recommended**) | A separate repository, such as `flyingrobots/parley-vous-mcp` | The `parley-vous` crate, in process (`Adapter::query`, `Adapter::open`) | #224 (or a pinned git dependency); reader retention in the core | About two to three days for the three tools, the schema resources, outcome mapping and tests against a fixture history; about one day in the core for reader retention and the schema export |
| B: a `mcp` subcommand of the CLI | The CLI of #138, in this repository | Linking the core | #138; reader retention | About the same server work as A. Brings tokio and an MCP SDK, which is on a 3.x migration and tracks dated MCP specifications (Table 2), into the reference CLI's dependencies and release cadence |
| C: a thin crate in this repository | `crates/parley-vous-mcp` | The crate, in process | Reader retention | As A. Puts an application and MCP's dependency tree into the workspace and CI of a repository whose product is the specification (`AGENTS.md`) |
| D: TypeScript server over the WebAssembly bridge | A separate repository | The TypeScript adapter (#243) calling the bridge's `read` | #243; reader retention | About as A once #243 lands; the bridge's single `read` covers both query and drill-down. Waits on the longest prerequisite |
| E: don't build | Nothing | Nothing | None | Nothing now. Agents with a shell run the CLI (#138) and read its JSON Lines; agents without one cannot read the history |

_Table 5. The options. Costs are estimates, not measurements._

A keeps MCP out of this repository entirely, which is the issue's own constraint, and reuses the one Rust adapter that already calls the core. B is the cheapest to install but ties the reference CLI to MCP's churn. E is reasonable if agents are expected to have a shell, which most coding agents do.

## Limits of this record

This record rests on reading files and one README, not on running anything. The limits are:

- No prototype was built, and no MCP client or server was run against real receipts.
- MCP facts rest only on the `rmcp` README at `37257723` (Table 2). I did not read the MCP specification, the TypeScript SDK, `rmcp`'s code, its crates.io version, or its licence (GitHub reports `NOASSERTION` for the repository).
- I did not check how views rank the server's own `query` and `lens` records among others, or whether repeated identical reads fold (`core-fold.md`), so I cannot say how much of an agent's answer its earlier calls would occupy.
- I did not check whether the writer's history transforms can be applied to records on read.
- The timing estimate in Table 4 extrapolates one observation on one loaded machine (`core-query.md`, "At scale"); it is not a bound.
- `core-query.md` ("What is not in this slice") and `core-digest.md` ("What is not in this slice") still say "No adapter calls `query_receipts` yet", which `crates/parley-vous/src/adapter.rs` contradicts. This record follows the code; those two sentences need correcting in their own change.
- Spec §9 is informative and says it expects to change. A change to how reads are recorded would change [A client that calls many times](#a-client-that-calls-many-times).

The recommendation depends most on the first two limits: a prototype against real receipts, and a reading of the MCP specification itself, are what building it would check first.

## The decision asked of the owner

The owner has three decisions to make:

1. **Build, build later or don't build.** Recommended: build later, as option A, blocked by #224 and by reader retention.
2. **Whether the core gains a retention option for a reader's own receipts.** Recommended: yes, as a core task, whether or not the MCP server is built, since the CLI (#138) and a browser (ADR 0007) have the same need.
3. **The server's exposure policy:** whether the defaults in [What an MCP client may see](#what-an-mcp-client-may-see) are enough, or whether serving receipts to a model's context should wait for a read-side projection.

If the answer to 1 is don't build, close #383. Decision 2 still stands as a question for the CLI and the browser.

## The owner's decision

Ruled 2026-12-05: **build later, high priority, in a separate repository, read-only at first**. The capability is built in flyingrobots/parley-vous#443, under these constraints:

- An adapter to Parley-vous, never another implementation: discovery, history queries, evidence retrieval and drill-down.
- Disclose that requests can still produce bookkeeping receipts, though they make no subject-matter mutations.
- Bound query costs and prevent uncontrolled recursive history growth.
- MCP is a distribution surface, never the architectural foundation.
- Direct drill-down (#432) and reader receipt retention (#435) come first.
