# ADR 0007: Should there be a Parley Explorer, an interactive history browser built on Bijou?

Status: **accepted** by the owner on 2026-12-05: build later, high priority, in a separate Bijou repository. Implementation: flyingrobots/parley-vous#441. This record is research; merging it does not build the capability.

## Contents

- [Recommendation](#recommendation)
- [The idea and its users](#the-idea-and-its-users)
- [What exists today](#what-exists-today)
- [What Bijou is](#what-bijou-is)
- [The sketch](#the-sketch)
- [What browsing would write](#what-browsing-would-write)
- [Protocol impact](#protocol-impact)
- [Options and cost](#options-and-cost)
- [Limits of this record](#limits-of-this-record)
- [The decision asked of the owner](#the-decision-asked-of-the-owner)
- [The owner's decision](#the-owners-decision)

## Recommendation

**Build it later, in a separate repository, as a Bijou app over the TypeScript adapter, with no protocol change.** Every view the issue asks for maps onto something the core reader already does: a timeline is the `everything` view, drill-down is `open_records`, redaction and replay are on each bundle's ruling, and quarantined lines are defects the load keeps. Two things are missing, and neither is protocol. First, there is no way into the core reader from TypeScript, which Bijou is written in (#243). Second, the core has no answer yet for an interactive reader: every read is recorded as a run whose receipt nothing ever deletes, and every read loads the whole history. Settle how a browsing session is recorded (Decision 2 below) before anyone builds the browser. Until then the CLI of #138 covers the same questions without a screen.

## The idea and its users

Parley Explorer would be an interactive browser over a working directory's receipts. It would show run timelines, schema inspection, divergence comparisons and redaction indicators, and let you drill down into evidence (the owner's roadmap review of 2026-12-04, recorded in #384). Its users are people: the owner reviewing what agents did in a repository, and a reviewer following a pull request's evidence back to the runs that produced it. Agents are not its users. An agent asks a bounded question and reads a digest, which the core reader and the planned CLI (#138) already serve. The browser earns its place only where a person wants to wander a history rather than ask one question of it.

## What exists today

Most of the reading the browser needs already exists in the core reader. What is missing is a way to call it from TypeScript, and a way to read interactively. Table 1 lists the evidence, from `main`.

| Fact | Source |
| --- | --- |
| The core loads every receipt in both locations, plus named history segments, into one bundle per run, and keeps every line that is not a record as a `Defect` (quarantined), attributed to its run where it can be | `crates/parley-vous-core/src/read/load.rs` (`Load`: `bundles`, `quarantined`, `defects`, `counts`); `docs/topics/parley-read/core-bundles.md` |
| Each record is validated against the schema for its exact `(id, version)` and carries one of four validation states | `crates/parley-vous-core/src/read/validate.rs`; `docs/topics/parley-read/core-validate.md` |
| A read takes a view (`everything`, `what-ran`, `what-failed`, `how-it-decided`, `what-changed`), a window and a budget. Under `everything` every record is on the surface, so the rank key orders by `t`, then `run`, then `seq`: a timeline | `crates/parley-vous-core/src/read/fold.rs` (`View`); `docs/topics/parley-read/core-query.md`, Tables 2 and 3 |
| A read answers with one `parley-vous.lens` record. It names the query, the view, the window, the budget, the records (`run`, `seq`, `event`, `t`, `code`), one section per run (`tool`, `v`, `argv`, `resolved`, `inv`, `outcome`, `folded`, `dropped`) and what it left out (`loss`) | `schemas/parley-vous.lens.schema.json`; `docs/topics/parley-read/core-digest.md`, Table 1 |
| A drill-down opens records in full by `(run, seq)`, one outcome per id, each with its bundle's ruling | `crates/parley-vous-core/src/read/open.rs`; `docs/topics/parley-read/core-drilldown.md`, Table 2 |
| Each bundle says whether it is redacted, and whether replay is ruled out and why (`receipt.redacted`, `sidecar.missing`, `end.status_nonzero` and the rest) | `crates/parley-vous-core/src/read/replay.rs` (`Ruling { redacted, replay }`); `docs/topics/parley-read/core-replay.md`, Table 1 |
| Runs of one `inv` with one result fold into one; a redacted run never folds. A divergence (same `inv`, different result) is defined by spec §2.3, but no core function reports one: `diverg` occurs nowhere under `crates/parley-vous-core/src/read/` | `docs/topics/parley-read/core-fold.md`; spec §2.3 |
| Every read and every drill-down is a run of its own, with a receipt, and a later read sees it. A read states no retention, so nothing deletes its receipts | `docs/topics/parley-read/core-query.md` ("The read", steps 2 to 5); `crates/parley-vous-core/src/read/recorded.rs` (the `bookkeeping` comment); `docs/topics/parley-read/README.md` ("A read never expires the history it reads") |
| There is no index: each read and each drill-down loads the whole history. At 100,000 records a phase took from under one second to about ten seconds, by the history's shape, in one measurement | `docs/topics/parley-read/core-query.md`, "At scale" and its Table 3; #410 |
| The Rust crate `parley-vous` exposes the core reader as `Adapter::query` and `Adapter::open` on Unix, and is not published (#224). The TypeScript and Python packages still run engines of their own. There is no CLI | `crates/parley-vous/src/adapter.rs`; `docs/ARCHITECTURE.md` (the capability table: TypeScript and Python adapters "Planned", #243 and #218; Rust CLI "Planned", #138) |
| §9 is informative: a read declares who asks and why, is recorded as an event, and carries its lens. §10 asks whether `--human` output should be a separate renderer of the JSON Lines | spec §9, §10 question 4 |

_Table 1. What a history browser would be built from. The reading exists; the way in from TypeScript and an interactive way to read do not._

The core already answers each of the issue's five asks. Divergence is the exception, which the core defines but does not report.

## What Bijou is

Bijou is the owner's TypeScript toolkit for terminal applications. Its own repository describes it; Table 2 lists what I read there. I did not install or run it.

| Fact | Source (`flyingrobots/bijou`, `main` at `5bfd229d`) |
| --- | --- |
| "Themed terminal components for CLIs, loggers, and scripts"; TypeScript; Apache-2.0 | The repository's description, language and licence on GitHub |
| An app is `init`, `update` and `view` over typed messages (an Elm-style model), on Node.js 22.12 or later | `README.md`, "Build your own app" and "Try Bijou" |
| It offers navigable tables, trees, split panes, scrollable viewports, evidence and rationale panels, and plots | `README.md`, "What you can build" |
| One app can run in a terminal or in a browser host, and can be driven by scripted keys with frame diffs for tests | `README.md`, "What you can build" and "Platform support" |
| Packages include `bijou`, `bijou-tui`, `bijou-node`, `bijou-web` and `bijou-mcp`; the latest GitHub release is v7.2.0 (2026-07-05), and `main` previews v8.0.0 | `packages/` listing; the releases page; `README.md`, "What's New in v8.0.0" |

_Table 2. Bijou, from its own repository. It has the widgets a history browser needs, and it is TypeScript, so it reaches the Rust core only through an adapter or a process._

Because Bijou is TypeScript, the browser's way into the core is the TypeScript adapter (#243) or a child process running the CLI (#138). Nothing in this repository offers either yet.

## The sketch

The sketch below maps each of the issue's asks onto the core's existing surface. Every rule (ranking, folding, redaction, replay, validation) stays in the core, and the browser only presents what the core returns.

| Pane | What it shows | From |
| --- | --- | --- |
| Timeline | Runs in time order, each with its tool, `argv`, outcome and fold count | A read under `everything` (or `what-ran`) over a window; the lens's run sections |
| Run | A run's records in `seq` order, the failure surface first under `what-failed` | A read under the chosen view; drill-down for the records in full |
| Record | One record in full, its validation state, a sidecar's contents, and its bundle's ruling | `open_records`, one outcome per id |
| Redaction | A marker on every redacted run and on each `redaction` event's `in` and `at`, and the reason replay is ruled out | `Ruling::redacted` and `replay.reasons`; the `redaction` records themselves (spec §5.3) |
| Schema | The `(id, version)` a record names, its validation state, and the schema document where the history holds one (a discovery run's `schema` line, spec §4.2) or the core ships it | The record's validation; a read of discovery runs |
| Divergence | Runs that share an `inv` and differ in result, side by side, never including a redacted run (spec §2.3) | **Missing.** It needs a core function (see Options) |
| Defects | Quarantined lines and unreadable files, kept verbatim and attributed | `Load::quarantined`, `Load::defects` |

_Table 3. The panes, and where each one's data comes from. Six of the seven read what the core already returns; divergence needs a core function._

The browser must not reimplement any of these rules in TypeScript. In particular, a divergence pane that compared `inv` strings in the UI would be a second, unreviewed copy of the fold's rules on which runs may be compared. That is the "one protocol implementation" principle in `docs/ARCHITECTURE.md`.

## What browsing would write

The design question is how a browser records itself. Under §9 and the core as built, every read is an act. The core records each `query_receipts` and each `open_records` call as a run, with a receipt in the working directory, and nothing deletes those receipts (Table 1). A person browsing might open fifty views and drill into a hundred records in ten minutes. Recording each as its own read has three consequences:

1. **The history fills with the browser's own reads.** Each one leaves a receipt holding a `query` record, and a read's holds a `lens` too. They are excluded only from the read that made them, so the next read's timeline shows the previous clicks.
2. **Nothing bounds that growth.** A read states no retention (`recorded.rs`), which is right for one bounded question and wrong for a session of hundreds.
3. **Each click costs a full load** (no index; #410), which can be seconds at 100,000 records.

The core also exports `load_receipts`, which reads without recording anything. A browser that loaded once with it and ranked in memory would be fast and leave no trace. It would also make browsing the one read that §9 says should not happen silently.

| Model | What is recorded | For | Against |
| --- | --- | --- | --- |
| Per click | Every view and drill-down is a read | §9 as built; no core change | Fills and slows the history it shows (above) |
| Per question (**recommended**) | One read per explicit question (opening a view over a window), and one drill-down per record opened. All of them carry one `session` id, so the session is one thread in the history. Scrolling and switching panes within an answer are not reads | §9's intent: what was asked is recorded, keystrokes are not | Needs a retention policy for the browser's own read receipts (a reader option in the core), and a budget large enough for a timeline |
| Unrecorded | One `load_receipts`, everything in memory | Fastest | Browsing becomes the one read the history cannot see; contrary to §9 |

_Table 4. How a browsing session could be recorded. Per question keeps §9's intent at a bounded cost._

Per-question recording keeps what §9 asks of a read and keeps a session from flooding the history. It needs one core option, retention for an interactive reader's own receipts, which spec §5.1 already permits: a program's policy bounds the receipts it wrote.

## Protocol impact

**None required.** The browser is a reader: the views, the window, the budget, the lens, the drill-down, the session id and the bundle rulings cover every pane in Table 3. The work the sketch needs lies in the core, not the protocol:

- a function that reports divergences (same `inv`, different result, redacted runs excluded) under §2.3's rule, beside the fold;
- a retention option for a reader's own read receipts (§5.1);
- reading by known `(run, seq)` without a full load, which is #410's decision.

One optional change would touch a schema. The lens's run section has no redaction flag (`schemas/parley-vous.lens.schema.json`, `runs.items.properties`). A browser that sees only lens lines, as one driving the CLI would, cannot mark a redacted run without drilling into it. Adding a `redacted` member to the run section would fix that. Because `parley-vous.lens` is still a draft under Unreleased (`README.md` status; no `schemas/released/`), it would be a draft edit recorded in the changelog, not a new version. A browser that calls the core in process has `Ruling::redacted` and does not need it.

## Options and cost

The options below differ mainly in where the browser lives and how it reaches the core. All costs are estimates, not measurements, and each starts after its prerequisite lands.

| Option | Where | Reaches the core by | Prerequisites | Cost (estimate) |
| --- | --- | --- | --- | --- |
| A: Bijou app over the TypeScript adapter (**recommended**) | A separate repository, such as `flyingrobots/parley-explorer` | `parley-vous` on npm, in process | #243; the three core items under [Protocol impact](#protocol-impact) | About one to two weeks for the panes in Table 3, plus about two days in the core for divergence and reader retention |
| B: Bijou app over the CLI | A separate repository | Running the CLI of #138 and parsing its JSON Lines | #138; the lens `redacted` member, or one drill-down per run for redaction | About the same UI work as A; every click is a process and a full load, so it is slower to use, and it depends on what the CLI prints |
| C: a terminal UI inside the CLI | `parley-vous` CLI (#138), in Rust | Linking the core | #138 | Not Bijou: it needs a Rust UI library and grows the CLI's dependencies and surface for a feature only people use. About the same UI work as A |
| D: inside this repository | A package under `packages/` | Either of A or B | As A or B | Puts an application in a repository whose product is the specification (`AGENTS.md`); not recommended |
| E: don't build | Nothing | Nothing | None | Nothing now. People read digests and drill-downs through the CLI (#138) once it exists, or open receipts by hand |

_Table 5. The options. Costs are estimates, not measurements._

A keeps the specification repository free of an application, reuses the adapter every TypeScript consumer will use, and lets Bijou do the work it was built for. B is the fallback if #138 lands well before #243.

## Limits of this record

This record rests on reading files, not on running anything. The limits are:

- No prototype was built, and the sketch was not run against real receipts.
- I did not install or run Bijou. Table 2 rests on its README, package listing and release page, not on its code. Whether its browser host can read receipts depends on the host providing filesystem access, which its README says some apps need (`README.md`, "Platform support"). I did not check this for this use.
- I did not check what `bijou-mcp` does.
- The costs in Table 5 are estimates with no measurement behind them.
- The timings cited from `core-query.md` are one observation on one machine, with other builds running, as that page says. They are not bounds.
- `README.md`'s status note (2026-12-04) says no language package calls the core yet. The Rust crate's `Adapter::query` and `Adapter::open` do (`crates/parley-vous/src/adapter.rs`; #242 is closed). This record follows the code, and the note may need a narrower wording.
- Section 9 is informative and says it expects to change. A change to how reads are recorded would change [What browsing would write](#what-browsing-would-write).

## The decision asked of the owner

The owner has three decisions to make:

1. **Build, build later or don't build.** Recommended: build later, as option A, blocked by #243.
2. **How a browsing session is recorded:** per click, per question or unrecorded (Table 4). Recommended: per question, under one `session`. If the owner chooses this, it implies the core task for a reader's retention of its own receipts.
3. **Whether divergence is a core function.** Recommended: yes, as a core task beside the fold, whether or not the browser is built, since the CLI (#138) can use it too.

If the answer to 1 is don't build, close #384. Decisions 2 and 3 still stand as questions for the CLI.

## The owner's decision

Ruled 2026-12-05: **build later, high priority, in a separate Bijou repository**. The capability is built in flyingrobots/parley-vous#441, under these constraints:

- More than a log viewer: invocations, divergence, incomplete runs, query lenses, evidence loss and the underlying records.
- One browsing session identity; record semantic queries and drill-downs, never keystrokes, mouse movement or incidental UI events.
- No protocol changes solely for Explorer.
- Direct drill-down (#432) and reader receipt retention (#435) come first.
