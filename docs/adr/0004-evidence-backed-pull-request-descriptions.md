# ADR 0004: Should Parley-vous generate a pull request's evidence section from receipts?

Status: **accepted** by the owner on 2026-12-05: build later, high priority, shortly after #224. Implementation: flyingrobots/parley-vous#439. This record is research; merging it does not build the capability.

## Contents

- [Recommendation](#recommendation)
- [The idea](#the-idea)
- [What exists today](#what-exists-today)
- [The sketch](#the-sketch)
- [Protocol impact](#protocol-impact)
- [Options and cost](#options-and-cost)
- [Limits of this record](#limits-of-this-record)
- [The decision asked of the owner](#the-decision-asked-of-the-owner)
- [The owner's decision](#the-owners-decision)

## Recommendation

**Build it later, as a consumer, with no protocol change.** An evidence section is a read of the history: a query over the runs a branch's checks produced, rendered as Markdown with each claim pointing at the record that supports it. Everything it needs exists in the core reader (query, digest with its `lens`, drill-down). What does not exist yet is a way to run it outside the core: the thin packages and the standalone CLI (#243, #218, #242, #138). Build it after one of those lands, as a small command or a Taskalisk step; do not grow the protocol for it.

## The idea

A pull request description says "the tests pass, the review found nothing, Footprint reports this blast radius". Today each of those is prose a person or agent typed. If the tools that produced them write receipts, the description can instead be generated from the receipts, and each statement can name the run and record that supports it, so a reviewer can open the evidence rather than trust the summary (the owner's roadmap review, 2026-12-04).

## What exists today

Evidence, from `main`:

| Fact | Source |
| --- | --- |
| The core reader answers a query with a view, a window and a budget, and ranks records by view: `what-ran`, `what-failed`, `what-changed`, `how-it-decided`, `everything` | `crates/parley-vous-core/src/read/rank.rs` (the `View` names); `docs/topics/parley-read/core-query.md` |
| Every read records a `parley-vous.lens` naming the query, the view, the window, the budget, the records it represents (`records`, `runs`) and what it left out (`loss`) | `schemas/parley-vous.lens.schema.json` (properties); `docs/topics/parley-read/core-digest.md` |
| A drill-down opens the exact records a lens names, by `(run, seq)`, with each one's outcome and its bundle's replay ruling | `docs/topics/parley-read/core-drilldown.md` |
| The reader separates what a producer reports from what a digest or validation establishes; a receipt is not proof its claims are true | `README.md`; spec §5.3 and §9 (informative) |
| No package runs the core reader yet, and there is no standalone CLI | `README.md` status; #243, #218, #242, #138 |

_Table 1. What an evidence section would be built from._

## The sketch

1. **Select the runs.** The branch's checks (tests, Footprint, the review loop, verification tools) each write receipts as they run, under one `session` (spec: the optional session id, supplied by the caller). The generator reads with `view: what-ran` and `what-failed` over that session's window.
2. **Summarise with provenance.** Each line of the section is one claim with the run that supports it: "`cargo test` ran and ended with status 0" names that run's `end`; "Footprint reports 3 touched modules" names Footprint's result record. The `lens` of the read is kept, so the summary says what it left out.
3. **Link to the evidence.** Each claim carries the `(run, seq)` a reader can drill down to. On a host that can publish receipts (an artifact, an attached file), the link opens the record; otherwise the section names the ids and where the receipts are.
4. **Say what is not established.** A `startup.failed`, a status-4 run, a withheld record or a `loss` entry is shown as a gap, never omitted.

## Protocol impact

**None.** The generator is a reader. It needs no new message, field or schema version: the session id, the views, the lens and drill-down cover it. A tool whose results should be summarised already emits its own typed records. A convention for a "check summary" record (one line per check run with its verdict) would make summaries uniform, but it is a tool-owned type, not protocol, and is not needed for a first version.

## Options and cost

| Option | What | Cost (estimate) |
| --- | --- | --- |
| A: build later, as a consumer (**recommended**) | A command (in the CLI of #138, or a Taskalisk step) that reads a session and renders Markdown with `(run, seq)` links | About one task of four to six hours after a package or the CLI runs the core reader; most of the work is rendering and choosing what a section shows |
| B: build now, inside the core | A rendering function in the core reader | Puts presentation into the core, which owns protocol rules; nothing can call it yet without a package |
| C: don't build | PR descriptions stay hand-written | Nothing; the evidence stays in receipts that nobody links to |

_Table 2. The options. Costs are estimates, not measurements._

## Limits of this record

- It assumes the branch's checks write Parley-vous receipts. Today Footprint and Taskalisk are the known producers; the test runners and the Codex review loop do not, so a first version would summarise less than the sketch shows.
- It does not decide how receipts reach a reviewer who is not on the machine that produced them; "portable evidence capsules" (#380) is that question.
- No prototype was built; the sketch was not run against real receipts.

## The decision asked of the owner

Choose one:

- **Build A later:** file a task blocked by the first package or the CLI that runs the core reader (#243, #218, #242 or #138).
- **Build B now:** file a core task (not recommended: see Table 2).
- **Don't build:** close #381.

## The owner's decision

Ruled 2026-12-05: **build later, high priority, shortly after #224**. The capability is built in flyingrobots/parley-vous#439, under these constraints:

- Integrate with Taskalisk and Footprint as an early real-world demonstration.
- The Markdown is a projection: every factual claim carries a resolvable evidence reference or says it is an inference.
- A generated description is never a verification authority.
