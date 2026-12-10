# RFC 0001: task plan and traceability

Status: **approved by the owner as the planning baseline** on 2026-12-09, with the ratification of [ADR 0010](../adr/0010-observer-geometry-compatibility.md#ratification-2026-12-09); first drafted 2026-12-08 and **amended for the rulings of rounds 2, 3 and 3.5, the third review round, the closure rulings and the final design review of 2026-12-09** (P3: the owner approves the exact drafts before anything is filed). **The decomposition into 39 tasks was approved on 2026-12-09 by the [execution gate rulings](0001-decisions.md#execution-gate-rulings-2026-12-09), and Table 2, Figure 1 and the acceptance criteria below are synchronized with it: 210 hours excluding the settled T0, and a longest path of 68 hours.** **Filed on 2026-12-10 as flyingrobots/parley-vous#557 to #596** under the [final filing authorization](0001-decisions.md#final-filing-authorization-2026-12-10); the existing-issue reconciliation of Table 2b is applied, and the settlement evidence with the mapping from task to issue is on #557. This is deliverables 5 and 6 of the reconciliation assignment: the original plan (T0 to T14, commit `66840e90`) reconciled against the amended gate F1 to F16 of [RFC 0001](0001-observer-geometry-compatibility-and-evidence-semantics.md), each task with its dependencies, acceptance criteria and required evidence, and a matrix from each gate row to its tasks, cases and evidence.

The owner ratified [ADR 0010](../adr/0010-observer-geometry-compatibility.md#ratification-2026-12-09) on 2026-12-09, which settles T0, and approved this plan as the planning baseline: its 193 hours and 77-hour path "remain estimates, not execution commitments". The owner's rulings of 2026-12-09 on the pull request's review ([decisions](0001-decisions.md#rulings-on-the-pull-requests-review-2026-12-09)) then put #513's work into T3, which makes the estimate about 197 hours. Every choice returned to the owner has been ruled, the last of them (V1, V2) in the [contract closure rulings](0001-decisions.md#contract-closure-rulings) of 2026-12-08. W1 and X1 were ruled on 2026-12-09 ([closure rulings](0001-decisions.md#closure-rulings-of-2026-12-09)). The [final design review](0001-decisions.md#final-design-review-2026-12-09) approved this plan in principle and returned seven amendments, which are applied here: shared resources, one task per outcome, T16's gate, T11 as a container, fixtures written by the task that needs them, T3's sentence on `t`, and the two adapters. Approval as a baseline is not approval to file: T1 prepares the live-issue reconciliation ([Table 2b](#issue-topology)) as a proposal, and the gated tasks are filed, and existing issues changed, only on the owner's further authorization. The tasks were filed on 2026-12-10 as flyingrobots/parley-vous#557 to #596, and none is started. The owner's [rulings on the task drafts](0001-decisions.md#rulings-on-the-task-drafts-2026-12-09) of the same day split nine tasks and corrected seven points of execution, and the [execution gate rulings](0001-decisions.md#execution-gate-rulings-2026-12-09) then approved the decomposition into 39 tasks, the T11 container and T18, with targeted amendments. This plan now states that set: 210 hours excluding T0 (212 with it), the 204 the owner approved and 6 from the re-estimation those rulings asked for, with a longest path of 68 hours computed from the graph. The estimates remain estimates. The owner gave the [final filing authorization](0001-decisions.md#final-filing-authorization-2026-12-10) on 2026-12-10, on conditions that held before the first write; the ordered list of writes was the filing manifest in the README of `docs/rfc/0001-task-drafts/` on the branch `rfc-0001-task-drafts`, and every row of it was applied that day (settlement evidence on #557).

## Contents

- [What changed from the original plan](#what-changed-from-the-original-plan)
- [Order](#order)
- [Shared resources](#shared-resources)
- [Issue topology](#issue-topology)
- [Tasks](#tasks)
- [Acceptance criteria](#acceptance-criteria)
- [Traceability](#traceability)
- [What follows the first release](#what-follows-the-first-release)
- [Limits](#limits)

## What changed from the original plan

| Original | Now | Why |
| --- | --- | --- |
| T0 Accept ADR 0010 | T0, ratification alone: every returned choice is ruled (round 3) | The reviews raised choices the tasks cannot make |
| T1 Reconcile issues and PRs | T1, unchanged in purpose | Adds the dated amendment notes for ADR 0005, 0006, 0008 |
| T2 Sixteen negative fixtures | T2, the layout, runner and index of sixty-four cases in a gate and a capability set; each fixture is written by the task that owns its case | OG-17 to OG-34 from the Editor's edition; OG-35 to OG-49 from the reviews; OG-50 to OG-57 from round 2; OG-58 to OG-64 from round 3 |
| T3 Spec text | T3, plus the extension table and the trace table | F16; reviews |
| T4 Lens and query SDL | T4, plus `loss.by`, `coverage.basis`, the decision table | F12; `loss.by` was in T4 already but not gated on a ledger contract |
| T5 Receipt identity and `cache.hit` | Split: **T15** identity contracts and vectors; T5 `cache.hit` and the ruling's rename | The manifest depends on the receipt and artifact contracts, and the lens depends on the manifest |
| T6 `history.transform.losses` | T6, reshaped to what an opening line can state | The message is written before the lines it projects |
| T7 Reserve four names in prose | **Replaced.** T7 is now the actual optional members | D4; F11: a name reserved in prose is not a compatible addition |
| T8 Core reader and writer | Split into T8a to T8d | It was marked "to be split" |
| T9 Doctor | T9, a claim model in place of one field per dimension | Codex finding 14 |
| T10 `receipt.outputs` | T10, moved **before** the gate | F14 |
| T11 `receipt.retention` | T11, moved **before** the gate, widened to the three writers, and divided into T11a to T11f under a container | F15; retention already ships in every writer |
| T12 `from` and `cause` | The members moved to T7; T12 is the reader's resolution, before the gate in its minimal form | D4; F11 |
| T13 Capability declaration | T13, narrowed to what the first release must say; the declaration format follows | RFC §5 |
| T14 Cross-implementation run | T14, moved before the gate, producing the release evidence | F16 |
| None | **T16** release evidence bound to the candidate | Codex finding 17 |

_Table 1. Every task of the original plan and what became of it. T15 and T16 are new._

No competing issue is proposed where one exists, and no existing issue is made to hold several tasks: [Issue topology](#issue-topology) gives each live issue its place.

## Order

```mermaid
flowchart TD
  T1["T1 Reconcile the live issues"]
  T2["T2 Corpus layout, runner, index"]
  T3a["T3a Spec: the Law and the rules"]
  T3b["T3b Related work and #513"]
  T15a["T15a Identity encoding and vectors"]
  T15b["T15b Manifest SDL type"]
  T15c["T15c Rust identity encoder"]
  T4a["T4a Lens and query schemas"]
  T4b["T4b Decision-table corpus"]
  T4c["T4c Reader checks the schema cannot state"]
  T5a["T5a Typed cache.hit"]
  T5b["T5b Reuse terminology in the reader"]
  T6["T6 history.transform losses"]
  T10a["T10a receipt.outputs schema"]
  T10b["T10b Writer emission and slots"]
  T7a["T7a Provenance vocabulary"]
  T7b["T7b triggered_by transport"]
  subgraph T11["T11 Workstream: witnessed retention"]
    T11a["T11a The message"]
    T11b["T11b The anchor"]
    T11c["T11c The pass"]
    T11d["T11d Recovery"]
    T11e["T11e History segments"]
    T11f["T11f Enable or disable"]
  end
  T8b1["T8b1 Host authority context"]
  T8b2["T8b2 Enforcement at entry points"]
  T8a1["T8a1 Coverage, validation, loss"]
  T8a2["T8a2 Manifest construction"]
  T8c1["T8c1 Outcome and support"]
  T8c2["T8c2 Noninterference for withheld runs"]
  T8c3["T8c3 Fold and ranking"]
  T8c4["T8c4 Coverage rendering"]
  T8d["T8d Writer: derivation, input claim"]
  T12["T12 Reader: from, triggered_by"]
  T18["T18 Readers under Tables 1a, 1d"]
  T9["T9 Doctor claim model"]
  T13["T13 Spec: extension table"]
  T17["T17 Integrated candidate"]
  T14["T14 Installed-artifact run"]
  T16["T16 Evidence gate"]
  I243["#243 TypeScript adapter (existing)"]
  I218["#218 Python adapter (existing)"]
  I226["#226 Corpus on installed packages (existing)"]
  I313["#313 Installed-artifact integration (existing)"]
  I554["#554 Doctor output lines (existing)"]
  I436["#436 Doctor on the crate (existing)"]
  I224["#224 Release workflow (existing)"]
  I435["#435 Reader receipt retention (existing)"]
  T1 --> T2
  T1 --> T3a
  T1 --> T3b
  T2 --> T15a
  T1 --> T5b
  T1 --> T11b
  T15a --> T15b
  T15a --> T15c
  T15a --> T6
  T15b --> T4a
  T15b --> T5a
  T15b --> T11a
  T15c --> T8a2
  T2 --> T4a
  T2 --> T4b
  T2 --> T5a
  T2 --> T6
  T2 --> T10a
  T2 --> T11a
  T2 --> T8b1
  T3a --> T4a
  T3a --> T13
  T3a --> T9
  T4a --> T4c
  T4a --> T8b2
  T4a --> T8a1
  T4a --> T8a2
  T4a --> T8c1
  T4a --> T18
  T4b --> T8a1
  T8b1 --> T8b2
  T8b2 --> T8a1
  T8b2 --> T8a2
  T8a1 --> T8c4
  T8a2 --> T8c2
  T8c1 --> T8c3
  T8c1 --> T9
  T8c3 --> T8c2
  T8c4 --> T8c2
  T5b --> T8c3
  T10a --> T10b
  T10a --> T7a
  T7a --> T7b
  T7a --> T8c3
  T7a --> T8d
  T7a --> T12
  T12 --> T9
  T13 --> T18
  T5a --> T18
  T7a --> T18
  T8d --> T18
  T18 --> T8c3
  T11a --> T11c
  T11b --> T11c
  T11c --> T11d
  T11d --> T11e
  T11d --> T11f
  T11e --> T11f
  T11d --> I435
  I554 --> I436
  I436 --> T9
  I243 --> I218
  I243 --> I226
  I218 --> I226
  I243 --> I313
  I218 --> I313
  T3b --> T17
  T4c --> T17
  T5a --> T17
  T6 --> T17
  T7b --> T17
  T8c2 --> T17
  T8d --> T17
  T9 --> T17
  T10b --> T17
  T11f --> T17
  T18 --> T17
  I243 --> T17
  I218 --> T17
  T17 --> T14
  I226 --> T14
  I313 --> T14
  T14 --> T16
  T16 --> I224
  I226 --> I224
  I243 --> I224
  I313 --> I224
  I436 --> I224
```

_Figure 1. The approved order: the thirty-nine tasks, the T11 container and the eight existing issues that touch them. Every edge is a prerequisite, and none stands for a shared file. `from` depends on output slots (T10a before T7a); the lens depends on the manifest, and the manifest on the receipt and artifact identities (T15a before T15b before T4a); retention subjects are commitments (T15b before T11a); the fold meets only lines whose invocation pair is valid (T18 before T8c3). The existing issues are in the graph because the live graph already makes them prerequisites of the release ([Issue topology](#issue-topology)); the edges into #224 and #435 from T16 and T11d are the ones T1 proposes. T0 is settled and not drawn._

The edge from T2 is no longer "every gate fixture exists". T2 is the corpus's layout, runner and index. Each task writes its own failing fixtures as its first commit, and T17 holds the corpus whole (P5 of the [final design review](0001-decisions.md#final-design-review-2026-12-09)).

## Shared resources

The DAG above is the logical order. Several tasks that it leaves free to run together write the same files. That is contention, not precedence, and it is kept out of the graph (P1 of the final design review): no edge is added to keep two tasks apart.

| Resource | Lock key | Tasks that write it | How it is coordinated |
| --- | --- | --- | --- |
| The SDL and everything generated from it: `schemas/`, `generated/`, the generated message types in three languages, and each package's synced copy | `spec/parley-vous.graphql` | T15b, T4a, T5a, T6, T10a, T7a, T11a | A run-time lock around one section: merge `main`, regenerate, commit, sync each package, commit, merge. A task takes the key with `git locks with` for that section only. The generated files and the manifest digests are whole-file outputs, so two regenerations cannot be merged by hand |
| The normative specification | `spec/parley-vous-v0.3.md` | T3a, T15a, T5a, T6, T13 | No order is imposed by this row. Each task edits only the sections its criteria name and takes the key at run time to merge. T3a precedes T4a, T13 and T9 by edges of the DAG, for reasons of content; T15a, T5a and T6 only contend with it. The sentence for §3.3 is T3a's |
| The core reader | `crates/parley-vous-core/src/read/` | T4c, T5b, T8a1, T8a2, T8b2, T8c1, T8c2, T8c3, T12 and T18; and T8b1, T8c4 and T15c only if their change lands in that directory | T8b2 precedes T8a1 and T8a2 by real edges. The parts of T8c, T12, T18 and T5b touch other modules; each merges `main` and takes the key at run time to merge its own change. If the first of them finds the modules are not separable, it proposes the edge then |
| The conformance corpus | None | T2, T17, and every task that writes fixtures | No lock. A task writes only under the case directories it owns and its own cases' rows of the index, and the parts Table 2c gives it in another owner's directory. The runner computes each state, and only T2 and T17 change the runner and the index's form |
| `CHANGELOG.md`, the Unreleased section | None | Every task | No lock. Entries are appended |

_Table 2a. Shared write resources. A key is a `git-locks` key. None is declared in `.holds`._

No task declares `.holds`. By Taskalisk's rule a resource belongs in `.holds` only when a task keeps it for its whole duration, and none of these is: the contended section is the regeneration or the merge, which is minutes. Holding the SDL for the whole of each task would serialize T15b, T4a, T5a, T6, T10a, T7a and T11a, about 32 of the plan's hours, and would lengthen the paths through T7a, T12 and T9. The scheduler therefore plans from the logical DAG, and admission to a contended section is the `git locks with` call. If execution shows that one of these tasks does need a resource throughout, the `.holds` entry is proposed then, with the reason.

## Issue topology

One independently verifiable outcome is one executable task, with its own issue (P2 of the final design review). The earlier plan had several tasks amend one issue. Checked against the live issues on 2026-12-09, that does not hold up, for the reasons in Table 2b.

| Issue | Live state, 2026-12-09 | What the earlier plan did | Now |
| --- | --- | --- | --- |
| #223, the core reader | A container | T8a, T8b and T8c amended it | It stays a container. T8a1, T8a2, T8b1, T8b2, T8c1, T8c2, T8c3, T8c4, T12 and T18 are new tasks and join its `.children` |
| #222, the core writer | A container | T8d amended it | It stays a container. T10a, T10b and T8d are new tasks and join its `.children` |
| #437, "Milestone: make spec §8 and §9 normative" | A task of 2 hours, used as a grouping | T1, T3, T6 and T13 amended it | T1 proposes converting it to a container, since nothing can be done in it that is not one of its parts. T3a, T3b, T6 and T13 are new tasks and become its children. If another issue names it in `.blocked_by`, T1 moves that edge to the part it needs first |
| #513, corrections to the proposal | A task of 4 hours, no blockers | T3 and T4 amended it | **Ruled 2026-12-09:** T3 absorbs all five of its acceptance checks, with the source review each asks for; in the approved decomposition that part is T3b. T1 records that disposition and does not wait for #513. T3b's pull request closes #513, once each of the five has verified evidence |
| #226, the bash and bats corpus | A task of 8 hours, blocked by #243, #218, #120, #121, #123, #220 and #242 | T2, T14 and T17 amended it | It cannot hold T2: T2 precedes every implementation task, and #226 waits for both adapters. T2 and T17 are new tasks. #226 stays the corpus run against the installed packages. It is not T14's issue: T14 is new and #226 blocks it, as #313 does |
| #313, installed-artifact integration | A task of 6 hours, blocked by #242, #243, #218, #220 and #312 | T14 amended it | T14 is a new task that #226 and #313 block. Their own scope is unchanged |
| #224, the release workflow | A task, blocked by thirteen issues, #226, #243, #313 and #436 among them | T16 amended it | T16 is a new task, and #224 gains T16 in its `.blocked_by`, and the acceptance line for the run after the freeze that the owner approved on 2026-12-09. The hold note of T1 stays |
| #440, causal invocation links | A task blocked by #382 and #224 | T7 and T12 amended it | It cannot hold them: #224 blocks it, and T7a, T7b and T12 precede the gate that #224 waits for. They are new tasks. #440 keeps what follows the release, and its body says so |
| #435, retention of a reader's own receipts | A task with draft PR #447 open | T11 amended it | T11a to T11f are new tasks under a new workstream container. #435 adds a destructive retention path, so it gains T11d in its `.blocked_by`, and PR #447 holds until then. The owner confirmed this edge on 2026-12-09 |
| #436, the doctor on the crate | A task blocked by #554, the decision on the doctor's output lines | T9 amended it | T9 is a new task blocked by #436: the claim model changes the output of a command that #436 builds and that #554 shapes |
| #243 and #218, the adapters | Tasks. #243 has draft PR #404. #218 is blocked by #243 | T11 amended them | Unchanged, and prerequisites of T17: see [The legacy writers](#the-legacy-writers) |

_Table 2b. The live issues and their place in the plan. Each row was applied on 2026-12-10 under the owner's [final filing authorization](0001-decisions.md#final-filing-authorization-2026-12-10), as the filing manifest listed it; the plan ids map to issues as the settlement evidence on #557 gives._

T0 is settled by the ratification and is not filed (ruled 2026-12-09), so T1 names no unfiled blocker. Each of the thirty-nine tasks of Table 2 is a new issue. T11 is a new workstream container, which groups its six tasks and orders nothing.

### The legacy writers

The earlier plan assumed, in its limits, that the TypeScript and Python writers become thin over the core before the release, and gave T11 and T8d an alternative for each writer if they did not. The live graph has already decided it (P7 of the final design review): #224 is blocked by #243, #226 by #243 and #218, and #313 by both. A release cannot be cut before both adapters land.

The plan therefore takes #243 and #218 as prerequisites of T17, and the integration commit is one at which the TypeScript and Python packages run the core. Three things follow:

- T8d's "each legacy writer names its own derivation" and T11f's "passes the same fixtures on its own" are no longer planned outcomes. A writer over the core has the core's derivation and the core's pass.
- The conform-or-disable provision (A2) stays. T11f still decides, per writer and custody, whether destructive retention is enabled, and still accepts "disabled" with a test that asserts no destructive call.
- If an adapter slips, the alternative is a scope reduction: that package ships with the affected feature disabled or does not ship. It needs the owner's explicit approval and its own verified conformance, and T16 records it as one. It is not taken by default. An approved reduction does not remove an edge by itself (ruled 2026-12-09). It needs, each separately approved by the owner: the release artifacts and capabilities it affects; the exact changes to issue scope and to the edges of T17, #226, #313 and #224 as they apply; a revised applicability matrix with the conformance obligations that remain; and a Taskalisk plan recompiled and valid. T16 records the approved revision of the graph and the verified behavior at the reduced scope. No adapter edge is removed now.

Keeping the adapters as prerequisites follows from edges the owner set on #224 and #226 and not from this RFC. The owner confirmed it on 2026-12-09 ([confirmations](0001-decisions.md#owner-confirmations-of-2026-12-09)).

## Tasks

Sizes are first-pass estimates in hours and exclude review rounds. They are guesses made before any of the work, and the larger ones will be wrong.

| Id | Task | Kind | Blocked by | Size | Issue | Gate rows | Needs choice |
| --- | --- | --- | --- | --- | --- | --- | --- |
| T0 | Ratify ADR 0010 | Decision | None | 2 | Settled by the ratification; not filed (ruled 2026-12-09) | All | None (U1 to U5 ruled) |
| T1 | Reconcile the live issues by Table 2b; dated amendment notes on PRs #414, #415, #417; hold note on #224 and PR #363 | Task | None | 3 | New | None | None |
| T2 | The corpus's layout, runner and case index; the OG-06 fixture | Task | T1 | 4 | New | All | None |
| T3a | Spec: the Law and the substitution rule (§1.2a), Tables 0a and 0b, §1.3, reuse, the §3.3 text, §9, §10 | Task | T1 | 8 | New, child of #437 | F7, F8, F9, F10 | None (B3 ruled; Table 0a as the owner approves it) |
| T3b | The related-work note with Table 0, and #513's five checks against their source | Task | T1 | 4 | New, child of #437; absorbs #513 | F10 | None |
| T15a | Identity: the framing grammar, the three domains and the manifest encoding in the specification; vectors and three oracles (the hand-built bash oracle, TypeScript, Python) in `conformance/identity/` | Task | T2 | 7 | New | F2, F5, F6 | None (A4, A5 ruled; exact rules as the owner approves them) |
| T15b | `EvidenceManifest` in the SDL as a non-message type; regenerate; re-sync | Task | T15a | 2 | New | F2, F5 | None |
| T15c | The reference encoder in the Rust core, the only production encoder; the run of the four constructions | Task | T15a | 4 | New | F2, F5, F6 | None |
| T4a | SDL: lens and query (`evidence`, `coverage`, `validation`, `loss`, `reported` and `assessment`, `authority` with `narrowing`, `window.axis`); regenerate; re-sync | Task | T2, T3a, T15b | 8 | New | F1, F2, F3, F4, F12 | None (U2 to U4, R1 ruled) |
| T4b | The hand-built decision-table corpus for Table 3a (OG-58) | Task | T2 | 5 | New | F1, F12 | None |
| T4c | Reader checks for the legal-combinations rules the schema cannot state (OG-46) | Task | T4a | 4 | New | F1, F12 | None |
| T5a | SDL: `cache.hit`; spec text on identification and verification; the release-surface inventory; regenerate; re-sync | Task | T2, T15b | 4 | New | F5 | None (B6 ruled) |
| T5b | Rename the eligibility ruling in the reader's public names | Task | T1 | 3 | New | F9 | None |
| T6 | SDL: `history.transform.losses`; §8 projection text; regenerate; re-sync | Task | T2, T15a | 5 | New, child of #437 | F6 | None |
| T10a | New message `parley-vous.receipt.outputs` as a 1.0.0 draft (OG-47); regenerate; re-sync | Task | T2 | 4 | New, child of #222 | F14, F13 | None (A3 ruled) |
| T10b | Writer: run-unique slots; emission on success and on handled failure; the output-footprint completeness claim | Task | T10a | 8 | New, child of #222 | F14, F13, F11 | None |
| T7a | SDL: `from`, `origin`, `triggered_by`, `inv_derivation`, the input-footprint claim; regenerate; re-sync | Task | T10a | 5 | New | F11, F13 | None (A1, A3 ruled) |
| T7b | Transport of `triggered_by` to a child, and its emission | Task | T7a | 6 | New | F11 | None |
| T11 | Witnessed retention: groups T11a to T11f | Container | None | None | New workstream | F15 | None (U1, U5 ruled) |
| T11a | New message `parley-vous.receipt.retention` as a 1.0.0 draft, with the legal members of Table 5d; regenerate; re-sync | Task | T2, T15b | 4 | New, child of T11 | F15 | None |
| T11b | The recovery anchor as a versioned internal type: codec, decoder, validator | Task | T1 | 4 | New, child of T11 | F15 | None |
| T11c | The core's pass in six steps over the receipt custodies, with outcomes by part and the failure model; the old destructive path disabled | Task | T11a, T11b | 9 | New, child of T11 | F15 | None |
| T11d | Recovery, and the invariants under injected interruption in one custody | Task | T11c | 7 | New, child of T11 | F15 | None |
| T11e | History-segment retention and the cross-custody invariants | Task | T11d | 4 | New, child of T11 | F15 | None |
| T11f | Destructive retention enabled or disabled, per writer and custody, on the evidence of T11d and T11e | Task | T11d, T11e | 3 | New, child of T11 | F15 | None |
| T8b1 | Host: the local user's authority context, established independently of the request | Task | T2 | 4 | New, child of #223 | F4 | None (U2, V1, W1 ruled) |
| T8b2 | Reader and command: sources fixed by the policy before any listing; the open-nothing-outside test; no default authority at any released entry point, with the three typed refusals | Task | T4a, T8b1 | 8 | New, child of #223 | F4 | None (U2, V1, W1 ruled) |
| T8a1 | Reader: load defects reach `loss.by` by Table 3; coverage by Table 3a; `validation.unvalidated` | Task | T4a, T4b, T8b2 | 8 | New, child of #223 | F1, F2, F12 | None |
| T8a2 | Reader: the manifest built with source keys over the admitted sources T8b2 fixes; `evidence.identity` | Task | T4a, T8b2, T15c | 4 | New, child of #223 | F2 | None |
| T8c1 | Reader: reported outcome and assessment by Table 3b, with `support` and the uninterpreted-record row | Task | T4a | 6 | New, child of #223 | F3 | None (U3 ruled) |
| T8c2 | Reader: noninterference for policy-withheld runs (Table 3d), through one admission boundary | Task | T8a2, T8c3, T8c4 | 6 | New, child of #223 | F2, F3, F4 | None |
| T8c3 | Reader: fold and ruling keyed on `(inv_derivation, inv)`, failing closed; the reader's portion of OG-33 | Task | T5b, T7a, T8c1, T18 | 5 | New, child of #223 | F9, F13 | None |
| T8c4 | Reader: the human rendering of coverage (OG-61) | Task | T8a1 | 2 | New, child of #223 | F2 | None |
| T8d | Writer: `inv_derivation`; refuses `inv` for an unbound input; the input-footprint completeness claim | Task | T7a | 8 | New, child of #222 | F13 | None |
| T12 | Reader: `from` and `triggered_by` resolved by Table 1b of the contracts file; no edge from a digest | Task | T7a | 8 | New, child of #223 | F11 | None |
| T18 | Readers: behavior under the extension table (Tables 1a and 1d, OG-28); the line-level invocation-pair rule on the five carriers | Task | T4a, T5a, T7a, T8d, T13 | 7 | New, child of #223 | F16, F13 | None |
| T9 | Doctor: verdict names the claim, inputs, checked and skipped obligations; reports an `end` that disagrees with the captured exit status | Task | T3a, T8c1, T12, #436 | 6 | New | F16 | #554, through #436 |
| T13 | Spec: how a reader treats what it cannot fully read; no capability advertised in the first release | Task | T3a | 3 | New, child of #437 | F16 | None |
| T17 | Integration: the case-by-artifact applicability matrix; every package built from one named candidate commit; every task's output joined; the corpus whole | Task | T3b, T4c, T5a, T6, T7b, T8c2, T8d, T9, T10b, T11f, T18, #243, #218 | 4 | New | F16, F13 | None |
| T14 | Run the gate set against the installed Rust, TypeScript and Python packages and the bash corpus, by the applicability matrix of T17: the one full result set | Task | T17, #226, #313 | 8 | New | F16 | None |
| T16 | The release evidence report for the final pre-freeze candidate; the release gate refuses without it. The rerun after the freeze commit is #224's | Task | T14 | 8 | New; #224 gains it as a blocker | All | None |

_Table 2. The approved tasks: thirty-nine executable tasks and the T11 container, with T0 settled and not filed. The gated set is 210 hours before review, excluding T0's 2: the 204 the owner approved on 2026-12-09 and 6 from the re-estimation the execution gate rulings asked for (T18 from 4 to 7, T8c3 from 3 to 5, T8c2 from 5 to 6). The sum was checked by a script over this table's rows against the `.size_hours` of the drafts. Earlier totals: 204 at the redraft, 197 with T0 at the baseline as amended for #513 (25 executable tasks and T0), 193 as the owner approved the baseline, 187 after round 3, 176 after round 2, 160 in round 1 and 57 in the original plan. The final design review's amendments moved hours and added none: T2 fell from 16 to 4, and its 12 hours of fixture writing went to the tasks that write their own fixtures first; T11's 31 hours are divided among T11a to T11f._

**The compiled critical path replaces the hand-computed one.** The tasks were filed on 2026-12-10 as flyingrobots/parley-vous#557 to #596, and `taskalisk plan --profile taskalisk/weighted-critical-path/1` (run `01M9G5PVACDH9RP6Y6W1J25V9F`, ok) compiles the live graph. Its weighted critical path is #557 (T1), #558 (T2), #561 (T15a), #562 (T15b), #564 (T4a), #581 (T8b2), #582 (T8a1), #589 (T8c4), #590 (T8c2), #593 (T17), #594 (T14), #595 (T16), then #224 and #443: 77 hours by `.size_hours`, before review and before any wait for a contended section of Table 2a. Its first twelve tasks are the 68 hours the drafts' topological sort found (3 + 4 + 7 + 2 + 8 + 8 + 8 + 2 + 6 + 4 + 8 + 8); the other 9 are #224 and #443, which the earlier figure left out. The existing issues that stand before T17, T14 and T9 (#243, #218, #226, #313, #436 and the decision #554) are not on this compiled path; they may lengthen it if they finish later than the other prerequisites of the task they block. The baseline's hand-added path was about 77 hours with T0, a coincidence of totals and not the same path.

## Acceptance criteria

Each task is done when every line below holds and the named evidence exists. "A fixture" means a hand-written file under `conformance/`, not generated from the SDL.

**T1.**

- Each row of Table 2b is read against its issue's current body, pull request head and `.blocked_by`, and the exact edit it needs is shown to the owner before it is made. Where a row no longer matches the live issue, the row is corrected first.
- #437 states that the release-critical parts of §8 and §9 now precede the first release, with a link to ADR 0010, and lists the tasks that carry them; its conversion to a container is proposed as Table 2b gives.
- The owner's disposition of #513 is recorded: T3b absorbs its five acceptance checks, and T3b's pull request closes it. T1 does not wait for #513 to close.
- The task issues of Table 2 are drafted from the canonical templates, each with one outcome, and are filed only after the owner approves the exact drafts (P3). `taskalisk plan` then compiles the graph, and its critical path replaces the hand-added one.
- A dated amendment note, the text in ADR 0010, is proposed on each of PRs #414, #415 and #417. The earlier rulings are not edited.
- #224 gains the acceptance line the owner approved on 2026-12-09, exactly as written: "The corpus and the gate run again after the commit that freezes the schemas and before publication, on the artifacts to be published, and publication does not proceed unless both pass; each command is recorded with the exit status of the checker itself."
- #224 and PR #363 each carry a note that the freeze waits for T16.
- Evidence: links to each edit.

**T2.**

- `conformance/` has its layout, one directory for each case, and a runner that gives one result per case and artifact.
- An index lists every case from OG-01 to OG-64 with its set (gate or capability), the one task that owns its case directory (or, for a capability-only case and for OG-54, the owner `unassigned (deferred)` with its deferral reason and activation condition; ruled 2026-12-09), the fixture's path, and its state: absent, failing or passing. It is seeded from Table 3, whose rows name the tasks that take part in a case and not its owner. Where two tasks take part (OG-01 is in both T7a and T12, and OG-55 in both T7b and T12), the index names one as owner and lists what the other observes in that directory. Every gate case, or named half of one, has exactly one owner, and Table 2c gives the owner of each case that no task's evidence line names alone. The runner computes each case's state. A case's directory and index row have one owner; where Table 2c names a second or third task for a part of a case, that task writes its part's fixtures in the owner's directory and does not change the row.

| Case | Owner | Why that task |
| --- | --- | --- |
| OG-08, OG-20, OG-35 | T8a1 | The lens's `stable` and `basis` as the reader states them |
| OG-31, OG-60 | T8a2 | The lens's identity as the reader states it. For OG-60, T8a2 writes the two stores and the disclosing expectation; T8c2 writes the withholding expectation there (Table 3d row 5), and the pair is built once |
| OG-21 | T8a1 | The ledger's counts as the reader writes them |
| OG-09 | T4a | The window's axis, stated with the schema |
| OG-46 | T4c | The reader's own check of a lens |
| OG-58 | T4b | The decision-table corpus |
| OG-13 | T8c3 | The fold across derivations |
| OG-14, OG-24, OG-25 | T15a | Identities and the manifest's vectors |
| OG-16 | T5a | Reuse |
| OG-23, OG-44, the reduced OG-38 | T8b2 | Authority before acquisition. T8c2 writes the Table 3d pairs of rows 1 to 4, 6 and 7 in the reduced OG-38's directory, as named gate portions. The first-release portion of OG-43 (an asserted `on_behalf_of` widens nothing under `local-user`) is shown in OG-23 |
| OG-51 | T8b2 | The three refusals. T8b1 writes the host-context fixtures there |
| OG-01, OG-02 | T7a, with T12 observing the reader's resolution | Both tasks take part |
| OG-55 | T7b, with T12 observing the reader's resolution | Both tasks take part |
| OG-18 | T10b, with T12 observing | Both tasks take part |
| OG-50 | T10b owns the directory and the index row, and writes the writer's half; T12 writes the reader's half there | Two named halves |
| OG-33 | T10b owns the directory and the index row, and writes the writer's portion; T8c3 writes the reader's portion there, over receipts authored independently of the writer. T10b does not wait for T8c3 | Two named portions (ruled 2026-12-09) |
| OG-47 | T10a | The message's legal combinations |
| OG-56 | T11d owns the directory and the index row, and writes the receipts half; T11e writes the history-segment half there | Two named halves |
| OG-64 | T11a owns the directory and the index row, and writes the unknown `persisted` value; T11c writes the failed writes there; T16 adds the inventory of shipped wording | Three named parts |
| OG-28 | T18 | Reader behavior under the extension table |
| OG-59 | T8c1, with T18 writing its observation of Table 1d there | Both tasks take part |
| OG-15, OG-36, OG-63 | T8c1 | Reported outcome and assessment |
| OG-37 | T8c3 | The fold across derivations |
| OG-61 | T8c4 | The rendering of coverage |
| OG-07, OG-22, OG-39 to OG-42 | unassigned (deferred) | Each needs a policy that excludes evidence, and the first release ships only `local-user`. Activated before such a policy is advertised |
| OG-43 beyond its first-release portion | unassigned (deferred) | Refusal on a mismatch where a policy requires an authenticated principal. Activated before such a policy is advertised |
| OG-26 | unassigned (deferred) | No shipped component serves reuse. Activated before any component does |
| OG-27, OG-34 | unassigned (deferred) | Each needs a policy that withholds a loss explanation, a source reference or evidence. Activated before such a policy is advertised |
| OG-52 | unassigned (deferred) | Needs a reader that discloses a retention record to an observer as a count. Activated before that disclosure is advertised |
| OG-54 | unassigned (deferred) | Deferred until generated encoder adoption |

_Table 2c. The owner of each gate case and named gate portion that no single task's evidence line settles, and the deferred cases. The earlier T2 held every gate fixture, so these cases had an owner only through it. Each owner's evidence includes its cases here. A capability-only case has no task: "Capability-only cases may have an explicitly unassigned owner, with their deferral reason and activation condition. Every gate case and reduced gate portion requires an owner. Do not create speculative capability tasks" (ruled 2026-12-09). The deferred halves of OG-15 (verification), OG-20 (the stable half), OG-38 (the full case) and OG-48 (the reader's half) are unassigned in the same way._

- The unreadable-receipt fixture (OG-06) is written here, whole, with the expected lens the contracts' Table 3 and Tables 3a-i to 3a-iii give. It is run against a named commit of `origin/main` later than #534, in both the TypeScript and Rust readers, and the result is recorded as observed, member by member. No result is required in advance. The record keeps apart what #534 already corrected (the lens no longer says `loss.bound: none` over an unreadable receipt, and warns) from what F1, F2 and F12 still require (the typed `loss.by` entry, and coverage and inventory as the tables give). #534's own regression tests stay.
- The rule every owning task follows is stated in the corpus's README and checked by T17: the task's first commit adds its fixtures, each with the expected observable result written by hand, and each is run against a named `origin/main` commit as well as at the fixture's own commit. It fails on that `origin/main` commit, or carries a note that it already passes there, with the run that shows it. A fixture that passes on the task's branch only because a prerequisite task implemented the behavior says so, and names that task. A fixture is never produced by the implementation it tests.
- The runner does not fail on an absent fixture before T17. From T17 on, an absent or failing fixture of a gate case or reduced gate portion fails it; an absent fixture of a deferred capability case does not (ruled 2026-12-09).
- Evidence: the test run at the commit that adds the layout, the index and OG-06.

**T3** is divided into T3a and T3b ([execution gate rulings](0001-decisions.md#execution-gate-rulings-2026-12-09)).

**T3a. The normative specification.**

- §1.2a holds the Law as ratified. §1.3 states C7's rule and no more than it: `seq` orders records within a run; `t` records the writer's clock; across runs `t` may define a named display order or a writer-reported temporal window, and establishes neither happens-before nor data dependence. §2.3, §5.3 and §5.4 say "reuse". §9 names asker, principal, view, budget, authority, evidence and scope apart. §10 questions 3 and 4 are closed with a reference to where each is answered.
- The approved text for spec §3.3 is applied with this revision, not alone (the criterion formerly under T8c; ownership ruled 2026-12-09). T8c1 tests the behavior.
- `bun run check` passes. No schema version moves.
- Evidence: the diff; a reviewer's confirmation that questions 3 and 4 are answered by text that exists.

**T3b. The related work and #513.**

- The related-work note defers Kairos and holds Table 0.
- #513's five acceptance checks hold, each checked against the cited source and not only reworded (absorbed from #513, ruled 2026-12-09): the proposal and the §9.F2 comparison state both the predicate-robustness condition and the distortion condition; the proposal distinguishes computational effort from answer-size limits and preserves surface selection; the same-answer statement conditions on matching view, scope, budget, window and observed records as applicable; the example marks the loss bound as unknown where only a count is known; the #51 justification names the correct cheap projection direction and preserves the need for a path back to records.
- `bun run check` passes. No schema version moves.
- Evidence: the diff; for each of #513's five checks, the passage of the source it was checked against. The pull request closes #513.

**T15** is divided into T15a, T15b and T15c. The TypeScript and Python constructions are corpus oracles, and the production encoder is the Rust core's alone (ruled 2026-12-09).

**T15a. The encoding and the vectors.**

- The spec states the framing grammar of `receipt-bytes/1` with contracts Table 7a, the three domains and the manifest encoding with its membership rules, with no rule left to "as the reference implementation does". The grammar names no schema and no schema catalog.
- `conformance/identity/` holds the vectors of the contracts file, plus: a control character, a quote and an unpaired surrogate in a manifest string; a duplicate entry; equal bytes in two sources; receipts swapped between sources; one relative name in two sources; a projected copy; conflicting entries for one unit; a unit name that is not UTF-8; a failed sidecar's entry with its `receipt_unit`, two failed sidecars of one receipt, two receipts of one source that each name the same missing sidecar path (two entries), one receipt that names one missing path twice (one entry), an entry of the inventory that carries `receipt_unit` (refused), and a sidecar whose path leaves the directory; an inventory with a unit never opened, for which no manifest is built; and, for every file of OG-45 and every row of Table 7a, its identity eligibility, digest, structural validity and reuse eligibility; a line that repeats a member the grammar reads, an interior line whose `_schema` repeats `version` among them, each given as raw bytes and each refused by every implementation on the text of the line, so that a JSON parser that keeps the first or the last value of a repeated name cannot make the file pass; the byte-level inputs of the grammar (a line nested 200 deep, a member `1e400`, an escaped unpaired surrogate in `run`, a raw byte `0xFF` in a string, and `run` written `"A"` on one line and `"\u0041"` on another), with an implementation that cannot decide one reporting that and never "not framed"; and one framed file read by two implementations that hold different schemas, which give the same eligibility and digest and may give different validation (M2). V3 to V5 are rebuilt for the round 2 membership.
- Plus, for a `sidecar` record with no usable `path`, three vectors: the `path` missing, empty, and not a string. In each no manifest is built and no coordinate is made up; the defect keeps its entry in `loss.by`, except where the sidecar is a unit of a withheld run, which has no loss entry of its own (contracts Table 3d, row 3); and the receipt keeps its `receipt-bytes/1` identity (ruled 2026-12-09).
- The TypeScript oracle, the Python oracle and a bash script using only `printf` and `shasum` produce every value. Each builds the manifest bytes itself. The bash script is the hand-built oracle and stays in the corpus after any generated encoder is adopted.
- Evidence: three test runs at one commit, one for each oracle.

**T15b. The manifest's SDL type.**

- `EvidenceManifest` is in `spec/parley-vous.graphql` as a type with no `@parley_vous_message`; `bun run generate` and `generate:check` pass with it. If the pinned generator refuses the declaration, the task stops and the owner decides what follows; the task is not closed on a refusal (Codex, round 2).
- The generated files are committed with the SDL change, and then `bun run sync-schemas` is run in each package and committed, in the order the repository's `AGENTS.md` gives.
- Evidence: the generator's output or its refusal.

**T15c. The Rust encoder.**

- The Rust core produces every value, and builds the manifest bytes itself. For a `sidecar` record with no usable `path` it builds no manifest and gives the receipt's identity unchanged.
- The reference encoder is in the Rust core. No generated encoder is adopted in this task. Adopting a generated encoder is a separate, later gate, OG-54: it gives every vector, and no vector changes. The bash oracle is rebuilt by someone other than the author of the other three constructions.
- Evidence: four test runs at one commit.

**T4** is divided into T4a, T4b and T4c.

Governing contracts: contracts Table 2 (the lens), the `LossEntry`, `ReportedOutcome`, `OutcomeAssessment` and `RequestedAuthority` shapes, and Tables 3a-i to 3a-v. This task encodes them and does not restate or alter them; where the SDL cannot express one as written, that is reported and not worked around.

**T4a. The lens and query schemas.**

- The SDL holds every member of Table 2 and of the four shapes, each classed closed or reserved-open as the contracts file classes it, with its fallback written in the description. `narrowing` is on the lens only (the query's shape has no such member).
- The cross-member rule on `none_in_scope` is tried as a root guard first, as the contracts file directs, and the result is recorded for T4c.
- `bun run generate` and `bun run generate:check` pass; each package is re-synced by the documented two-commit procedure.
- A fixture line for each row of Tables 3a-ii and 3a-iii validates, and a line with `none_in_scope` beside a non-empty `loss.by` does not.
- The changelog's Unreleased entries for `parley-vous.lens` and `parley-vous.query` record each change.
- Evidence: the generated diff; the validation run.

**T4b. The decision-table corpus.**

- The decision-table corpus (OG-58) is built by hand from Tables 3a-i to 3a-v, before either reader is changed. Its contents are the list under "Fixtures" in the contracts file. The expected values are written into the fixtures and are not produced by a reader.
- Evidence: the corpus and its run.

**T4c. The reader checks the schema cannot state.**

- Each legal-combinations rule that the contracts file says the directives cannot state has a reader check and a negative fixture per forbidden member. The cross-member rule on `none_in_scope` is tried as a root guard first, as the contracts file directs.
- An empty `loss.by` beside an unknown inventory, and exact counts beside an unknown inventory, are each rejected by the reader's own check (OG-46).
- The line-level rule for the invocation pair is not checked here: its one home is T18 (ruled 2026-12-09).
- Evidence: the run of the negative fixtures and of OG-46 in both readers.

**T5** is divided into T5a and T5b.

**T5a. The typed `cache.hit` contract.**

- `cache.hit` requires `receipt_id` and `inv_derivation`; `receipt` is optional.
- No shipped component serves a cached answer; the spec says what the first one that does must check, and that `receipt_id` in this version asserts identification only.
- An inventory of each package's release surface finds no receipt index, no store of expected commitments, no reuse server and no path that emits `cache.hit` (OG-57).
- `bun run generate` and `bun run generate:check` pass; the generated files are committed with the SDL change, and then `bun run sync-schemas` is run in each package and committed, in the order the repository's `AGENTS.md` gives.
- Evidence: the release-surface inventory.

**T5b. The reader's terminology.**

- Every public name of the reader that says "replay" for the eligibility ruling is renamed in the Rust core and the TypeScript package, with the inventory of names in the pull request. The legacy packages under the former name are not touched.
- Evidence: the name inventory; `bun run typecheck`; `cargo test`.

**T6.**

- `history.transform` requires `losses` in the three forms of the contracts file.
- The writer states `unknown` for a transform that declares nothing, and the declared entries for the built-in secret transform.
- §8 says a stream projection is identified by `(run, transform.sha256)`, that its source is unbound, and that it is never eligible for reuse as the original.
- `bun run generate` and `bun run generate:check` pass; the generated files are committed with the SDL change, and then `bun run sync-schemas` is run in each package and committed, in the order the repository's `AGENTS.md` gives.
- Evidence: fixtures for OG-03 and OG-12.

**T10** is divided into T10a and T10b.

**T10a. The message.**

- The message exists as a 1.0.0 draft with the legal combinations of the contracts file enforced by schema where the generator can state them and by fixture where it cannot.
- `complete` is an optional member of the record, from the closed set the contracts file gives (F13's vocabulary), absent when the run makes no claim; a record without it validates, and `null` in its place does not (ruled 2026-12-10, superseding the required member).
- `bun run generate` and `bun run generate:check` pass; the generated files are committed with the SDL change, and then `bun run sync-schemas` is run in each package and committed, in the order the repository's `AGENTS.md` gives.
- Evidence: the fixture for OG-47.

**T10b. The writer.**

- A run that fails after a write records the write, with or without a completeness claim: a missing claim never stops the writer recording an output it knows of. A run that emits no record is read as unknown, as the reader's own reading, never as no writes.
- A slot is unique within the run. The writer's interface refuses to bind a slot twice, and allocates a new slot when the same bytes or the same path are produced again.
- **Output-footprint completeness (F13, ruled 2026-12-09 and superseded in part 2026-12-10).** `complete` is the producer's testimony and never the writer's own conclusion: the caller states the footprint complete, the writer writes `claimed_complete`; partial, `known_partial`; uncertain, `unknown`; no claim, the member is left out, with no default and no `null`. A record's `complete`, where present, speaks for every output stated in that record and the ones before it and for none stated after; a later record without it neither withdraws nor extends an earlier claim. OG-33's writer fixtures include a record with explicit `unknown` and a record with the member absent, and a handled failure that records a known output with no claim. Nothing the writer does treats `claimed_complete` as verified. No capability to verify a claim against the actual footprint is added.
- This task owns the writer's portion of OG-33 and its directory and index row; the reader's portion is T8c3's, and this task does not wait for it.
- Evidence: fixtures for OG-05, OG-18, the writer's portion of OG-33, and the writer half of OG-50.

**T7** is divided into T7a and T7b.

**T7a. The vocabulary.**

- The optional members exist on the descriptor, the bootstrap line and the head, with the exclusions stated.
- `inv_derivation` is beside `inv` on the bootstrap line, the head and `receipt.inputs`; `inputs_complete` is on the head and `complete` on `receipt.inputs`, as the contracts file gives (F13's vocabulary).
- `bun run generate` and `bun run generate:check` pass; the generated files are committed with the SDL change, and then `bun run sync-schemas` is run in each package and committed, in the order the repository's `AGENTS.md` gives.
- Evidence: fixtures for OG-01, OG-02 and OG-17.

**T7b. The transport.**

- The link reaches a child and does not reach a grandchild unchanged: the core clears or replaces it in every child's environment. A stale value in the environment is shown not to be carried.
- The link is outside `inv` and passes the secret check. The fold rule for two runs of one `inv` with different links is stated and tested in T8c3 (moved there, ruled 2026-12-09).
- The writer emits `triggered_by` only when its caller names the initiating request, writes the same value on the bootstrap line and the head, and omits it when started without one.
- Evidence: the fixture for OG-55; a test with a three-level process tree.

**T11.**

T11 is a container (P4 of the [final design review](0001-decisions.md#final-design-review-2026-12-09)). Its six tasks carry every criterion the single task had. No invariant, case or provision was dropped or weakened in dividing it, and Table 3's row for F15 is unchanged in what it requires. The container closes when T11f does.

Governing contracts for all six, in the retention section of the contracts file: the pass in order (A2, six steps); Table 5d (legal members by record); Tables 5b and 5b-i (the lookup by part); Table 5c and the paragraph beside it (the failure model, U1); Table 5e (the anchor); and the eleven numbered invariants. The reference procedure is not a criterion: an implementation that meets the invariants another way passes.

**Each of the eleven invariants has a test named for it, and no destructive retention ships while one fails.** The tests inject a stop after every write, rename and removal of the pass and of recovery, repeat recovery, and take the anchors in every order. They record every file opened and every change made. T11d and T11e hold those tests between them, and T11f holds the list of invariants with the test named for each.

Destructive retention stays disabled in every intermediate state where safety is not yet verified (ruled 2026-12-09). At T11c the old destructive managed-retention path is disabled; the new pass is unavailable for destructive production operation until T11f establishes eligibility per custody; there is no fallback to the old pass. Evidence accumulates meanwhile, which the owner accepted as a temporary cost. T17 verifies the behavior of the installed packages.

**T11a. The message.**

- `parley-vous.receipt.retention` exists as a 1.0.0 draft, with a negative fixture for each member Table 5d forbids.
- A fixture with a `persisted` value no reader knows stays valid (OG-64).
- `bun run generate` and `bun run generate:check` pass; each package is re-synced by the documented two-commit procedure.
- Evidence: the generated diff; the validation run.

**T11b. The anchor.**

- The anchor is Table 5e's type, with a decoder and a validator. Its encoding, and whether its codec is generated, are decided here.
- The decoder tells apart an anchor that decodes, one that does not, and one of an unknown version, and carries the `pass` token.
- A legacy lock is recognized as the anchor section of the contract gives. What a pass or recovery then does with one is T11d's criterion.
- Evidence: the decoder's tests over each of those files.

**T11c. The pass.**

- The core's pass follows the six steps in the contract's order, over the receipt custodies.
- A fault injected at each stop point of Table 5c leaves the state that table gives, and a failed, partial or uncertain write is handled as the contract states beside it (OG-53, OG-64). The anchor is written first and never replaced (invariant 1).
- Each part's outcome is the one Table 5b-i gives over the names of Table 5b, found by the one listing the contract allows (OG-62).
- A second pass by one run over one custody is handled as Table 5e's `pass` token gives, with a fixture.
- Invariant 1 has a test named for it over the pass; its coverage under recovery is T11d's.
- At this task's merge the old destructive managed-retention path is disabled, and the new pass is unavailable for destructive production operation until T11f establishes eligibility per custody. There is no fallback to the old pass. A test in a default build asserts no destructive managed-retention filesystem call through any applicable production entry point while eligibility is unestablished.
- Evidence: fixtures for OG-10, OG-53, OG-62 and the write-failure half of OG-64, with a fault injected at each step of the pass; the second-pass fixture.

**T11d. Recovery and the invariants, in one custody.**

- Each of invariants 1 to 6 and 8 to 11 has a test named for it. For invariant 1 the test over the pass is T11c's, and this task holds its coverage under recovery. The fixtures, with the invariant each is for:
  - two abandoned anchors where one pass settled the other's intent, in both orders (5, 6);
  - an anchor removal that fails without a crash (5, 6);
  - an anchor that does not decode, an anchor of an unknown version, and a named receipt that is missing, unreadable or malformed (2);
  - a held lock of any age (3), and recovery of an abandoned anchor (4);
  - a pass that deletes or restores what an interrupted pass left (8), and a settlement written by recovery (9);
  - an intent whose anchor is gone with no settlement held, and the record of files recovery opened (10);
  - a counts-only intent interrupted (11);
  - a legacy lock, which T11b's decoder recognizes, handled as the anchor section of the contract gives.
- The recovery this task adds is unavailable for destructive production operation until T11f establishes eligibility per custody, and the old path stays disabled. A test in a default build asserts no destructive managed-retention filesystem call through any applicable production entry point while eligibility is unestablished.
- Evidence: fixtures for OG-11, OG-29 and the receipts half of OG-56, with a fault injected at each step of recovery.

**T11e. History segments and the cross-custody invariants.**

- History-segment retention takes the lock and writes the same records with `kind: segment`. No retention record, counts-only included, is written to a channel on which one of its subjects could not be disclosed (OG-48).
- Invariant 7 has a test named for it: a history pass whose receipt an ordinary receipts pass would otherwise select, and an anchor written in one custody while a pass in another is between its check and its deletion.
- **Cross-custody obstruction (owner's execution obligation, 2026-12-09).** The task demonstrates invariant 2 across custodies: an unreadable anchor in one custody, and a readable anchor in one custody that names an unreadable receipt in another, each stop destructive change in every custody the invariant names. How a pass in one custody learns of an anchor in another, within the bound of invariant 10, is decided here; it is implementation machinery, and the invariants are not changed to fit it.
- The history-segment retention this task adds is unavailable for destructive production operation until T11f establishes eligibility per custody, and the old path stays disabled. A test in a default build asserts no destructive managed-retention filesystem call through any applicable production entry point while eligibility is unestablished.
- Evidence: fixtures for the history half of OG-56 and the writer's half of OG-48; the cross-custody fixtures.

**T11f. Enable or disable.**

- **Where recovery safety cannot be established, destructive retention refuses or stays disabled.** This holds per writer and per custody: an invariant without a passing test, or a cross-custody case T11e could not demonstrate, means that writer performs no destructive managed retention in that custody, and a test asserts no destructive filesystem call. That is a conforming outcome of this task (A2: conform or disable), and the release evidence says which outcome each writer and custody has.
- This task decides for the core's pass, per custody. What each package does is shown at T17, where the packages run the core; this task does not wait for the adapters.
- Until this task merges, nothing built from `main` is released with the new pass: the release evidence of T16 needs this task's table.
- Evidence: the list of the eleven invariants with the test named for each; a table of each custody with the core's outcome, enabled or disabled, and the run that shows it. The same table per package is T17's evidence, not this task's.

**T8a** is divided into T8a1 and T8a2.

Governing contracts: contracts Table 3 (each load defect's disposition) and the two exclusions stated after Table 3a-iv; Tables 3a-i to 3a-iv; the drill-down paragraph; Table 2 for `validation.unvalidated` and `evidence.identity`; Table 3d rows 3 to 6 for a withheld run's units; Table 1d; Table 8 for the manifest.

**T8a1. Coverage, validation and loss.**

- Every row of Table 3 produces its disposition, the no-entry row included, and `coverage` and `loss.bound` are what Tables 3a-i to 3a-iii give. The OG-06 fixture passes in both readers. An empty authorized scope and a scope that could not be listed give different lenses (OG-19).
- The lens states `stable: unknown` and `basis: listing`.
- Both readers give, for every fixture of the decision-table corpus, the values written in the fixture (OG-58), the noninterference pair of Table 3a-iv included.
- Each drill-down outcome reaches the ledger as the drill-down paragraph gives, with a fixture for each.
- `validation.unvalidated` is as Table 2 defines it. Fixtures: one record held in several copies; a read with validation switched off; a rendering of `0`, which is shown nowhere as conformance.
- Evidence: the fixture runs.

**T8a2. The manifest.**

- `evidence.identity` follows Table 2's two modes, with the pair of stores that differ only in whether a manifest could be built (OG-60).
- For OG-60 this task writes the two stores and the expectation under a disclosing policy; the expectation under the withholding policy is T8c2's portion, over the same stores.
- The manifest's entries name their source key and unit.
- The manifest is built with source keys over the admitted sources T8b2 fixes, through the Rust core's encoder.
- A loaded receipt whose `sidecar` record states no usable `path` builds no manifest: the lens says `identity: unidentified`, the defect keeps its entry in `loss.by`, except where the sidecar is a unit of a withheld run, which has no loss entry of its own (contracts Table 3d, row 3), and the receipt's own identity is unchanged (ruled 2026-12-09).
- Evidence: the fixture runs; the manifest identity of a fixed directory equals the vector.

**T8b** is divided into T8b1 and T8b2.

Governing contract: the U2, V1 and W1 rulings in the `parley-vous.query` section of the contracts file (no default policy; the three typed refusals and their order; what "every read" covers; the authority context the host establishes; the exhaustive list of selection mechanisms; the refusal's instruction).

**T8b1. The host's authority context.**

- **The host authority context (owner's execution obligation, 2026-12-09).** The task demonstrates an authority context that the host establishes independently of the request. Launching the command is not that demonstration, and neither is supplying a path. The task states what the shipped command, which is its own host, checks to establish the local user's context, with at least one positive fixture, in which the check passes and the read proceeds, and negative fixtures, in which it fails and the read is refused: a caller the host does not trust supplying a path, and a launch that satisfies nothing but having been launched. An entry point for which no such check can be demonstrated refuses `local-user`, which is what the contract gives where the context is not established.
- That the read then proceeds or is refused under these fixtures is shown by T8b2.
- If a usable host authority context cannot be established, that result is returned to the owner at once, before the dependent reader tasks proceed (ruled 2026-12-09).
- Decided here, and not protocol: the configuration's format; the checks that make it trusted.
- Evidence: the positive and negative host-context fixtures.

**T8b2. Enforcement before acquisition.**

- The set of sources is fixed from the policy and configuration before the first listing.
- Over the in-memory filesystem, with every list and open recorded, a read opens nothing outside those sources, and two stores that differ only outside them give byte-identical output but for the read's own `run` and `t`.
- Each of the three refusals is given in the contract's order, before anything is listed, opened or probed, shown by the recorded filesystem calls (OG-51). None depends on anything in a source. No code path reads a policy from the environment.
- The boundary is an inventory, made in this task, of every released entry point that lists, opens or probes a source: in TypeScript today `queryReceipts`, `openRecords`, `loadReceipts`, `readReceiptFile`, `readHistorySegment`, `readFileLines` and receipt-location discovery, with the Rust and command equivalents. Each either takes the authority and refuses without it, or leaves the released surface. The OG-51 fixture runs the three refusals against each.
- The reading command is itself a run, and today the writer runs retention before the handler (`write/tool.ts`), which lists the receipt directory. The authority check comes before the run starts, or the run's own writer-side retention is deferred until after it: no list, open or probe of a source precedes a refusal, the run's own bookkeeping included, and the recording says which calls are the writer's.
- **Source selection (V1, W1).** Refused, each with a fixture: an inherited environment variable with no enabling configuration; built-in discovery (the working directory, `XDG_STATE_HOME`, the home directory) with no source argument and no enabling configuration. Admitted, each with a fixture, within an established context: a caller's explicit source argument; a configuration the host trusts; the same variable and the same discovery where that configuration enables them.
- **The refusal's instruction.** The refusal a local user meets says how to configure sources or select them explicitly. A fixture shows the text is the same over two stores that differ in what they hold.
- Decided here, and not protocol: the command's argument syntax; the refusal's wording; and how a refusal is carried (a thrown error, an exit status, a line).
- Under `local-user` an asserted `on_behalf_of` widens neither the admitted sources nor the disclosure, and is never copied into `authority` (the first-release portion of OG-43, shown in the OG-23 fixture).
- No shipped text describes `local-user` as multi-tenant authorization (T16's inventory).
- Evidence: the recorded calls of both runs; the fixture for OG-51.

**T8c** is divided into T8c1, T8c2, T8c3 and T8c4.

Governing contracts: contracts Tables 3b-i, 3b-ii and 3b-iii (record states, the reported terminal, the assessment and its `support`), the `support` paragraph after Table 3b-iii, Table 3c, Table 3d (a withheld run), the paragraph on the fold and ranking after the spec §3.3 text, and the two U4 obligations (carriage and rendering).

**T8c1. Reported outcome and assessment.**

- Tables 3b-i to 3b-iii hold, row by row, in both readers. A fixture exists for every row of each, and for each mixed case the contracts file lists (OG-59), with OG-36 and OG-63; the expected `reported` and `assessment` are written into each fixture by hand from the tables.
- `support` is what Table 3b-iii's row and the `support` paragraph give. Fixtures: a row whose witness may be disclosed; a `succeeded` or `failed` whose witness may not; a row that is already `not_established` whose witness may not. The `support_withheld` fixture states what that value discloses, as the contract does.
- Only records carrying a protocol id count, as the contract states before Table 3b-i. The two defects it names (the TypeScript ranking's test of the event token; the Rust identity rule's fallback) are fixed, with a fixture for each.
- The behavior the approved text for spec §3.3 gives is shown by the OG-63 fixture; the text itself is T3a's.
- Evidence: fixtures for OG-15, OG-36, OG-59 and OG-63.

**T8c2. The reader preserves noninterference for policy-withheld runs.**

- **Table 3d holds, with a fixture pair for each row that two histories could tell apart, each pair giving one lens:** with and without a terminal record (rows 1, 2); an id whose run is not held at all (row 1); an id asked for by drill-down, held and missing, and a receipt of the run present but unreadable, and absent (row 3); with and without a non-terminal unvalidated record, and with records that would and would not cross the budget (row 4); with and without a manifest that could be built (row 5). Every lens under the policy carries row 6's marker. No view counts or ranks a withheld run, or presents the rest as all there is (row 7).
- A withheld run's units are treated as Table 3d rows 3 to 6 give (the criterion formerly under T8a).
- The decision of row 1 is made in one place in each reader, and every component consults it: the run entries, the accounting, the evidence identity, the fold, the ranking and the rendering.
- The pairs run against the real reader implementation, under a test-only withholding policy injected through an internal testing boundary. The test policy is shown not to be selectable through the command line, the environment, configuration, a public policy registry or any released entry point (ruled 2026-12-09).
- The pairs are named gate portions of the existing noninterference cases: rows 1 to 4, 6 and 7 in the reduced OG-38, whose directory is T8b2's; row 5 in OG-60, over the two stores T8a2 writes, built once (ruled 2026-12-09).
- Evidence: the Table 3d pairs; the run that shows the test policy refused at every released entry point.

**T8c3. The fold and the ranking.**

- The fold's equality and the ranking use the members the contract names for each. A view that ranks or counts runs by outcome shows `reported` beside the assessment, and no view ranks on `reported.code` alone; this sentence is this task's own obligation and is stated nowhere else.
- The fold and the eligibility ruling key on `(inv_derivation, inv)`, never on `inv` alone.
- Two runs with equal `inv` strings under different derivations do not fold (OG-37).
- A missing or inconsistent derivation is handled fail closed in the fold and in any lookup (OG-13). The line-level validity of the pair is T18's.
- The reader does not promote the producer's completeness testimony into verified completeness or into reuse eligibility (OG-33, the reader's portion, over receipts authored independently of T10b's writer; ruled 2026-12-09). It tells an explicit `unknown` from an absent member, reports an absent claim as its own reading and never as the producer's, and keeps an earlier record's claim at the scope it was given, not extending it to outputs first stated later (ruled 2026-12-10).
- The fold rule for two runs of one `inv` with different `triggered_by` links is stated and tested (moved from T7, ruled 2026-12-09).
- Evidence: fixtures for OG-13 and OG-37; the reader's portion of OG-33; the fold test for runs with different links.

**T8c4. The rendering of coverage.**

- The human rendering and every carrying component meet the two U4 obligations (OG-61).
- Evidence: the fixture for OG-61.

**T8d.**

- The core names its derivation. What each package carries is shown at T17, where the packages run the core; this task does not wait for the adapters.
- The writer's interface refuses `inv` when told an input is unbound (OG-04).
- Every carrier of `inv` the core writer emits has `inv_derivation` beside it, and the carriers of one run agree. This task owns correct emission of the pair; the readers' line-level rule is T18's (ruled 2026-12-09).
- **Input-footprint completeness (F13, ruled 2026-12-09).** The writer states the run's claim from the closed set `claimed_complete`, `known_partial`, `unknown`, as `inputs_complete` on the head and as `complete` on `receipt.inputs`, stated there once. Where the caller makes no claim the member is omitted. The writer never writes `claimed_complete` on its own account, and nothing in this task verifies a claim.
- Evidence: the fixture; the core's derivation name in the changelog.

**T12.**

- A `from` to a missing target is unresolved; to a target whose digest differs, a contradiction; a cycle of occurrences is not admitted; two runs that stream to each other are.
- No relation is ever created from equal digests.
- Every row of Tables 1b and 1c of the contracts file, with the precedence they state. A reader that did not resolve a reference writes nothing about it.
- Evidence: fixtures for OG-01, OG-02, OG-18, OG-30, the reader half of OG-50, and OG-55.

**T9.**

- The doctor's JSON names the claim checked, the inputs given, and the obligations checked and skipped. `CONFORMS` is printed only for a claim whose obligations were all checked on the inputs given. A narrowly named claim can pass where a broader one on the same inputs refuses, and a fixture shows both (Codex, round 2).
- When the doctor holds both a delivered `end` and the captured exit status of the process and they differ, it reports the disagreement (spec §3.3).
- The JSON and `--human` outputs of one run state the same claim and limitations.
- Evidence: fixtures for OG-32, on a receipt-only capture and on a capture with a tool-owned line; a capture whose exit status differs from its `end`.

**T13.**

- The spec holds the extension table of the contracts file.
- The spec says the first release advertises no capability, and that parsing a capability's members is not offering it.
- Evidence: the diff. The fixtures for OG-28 are T18's (ruled 2026-12-09).

**T18. The readers under the extension table, and the invocation pair.**

- For each row of contracts Table 1a, both readers give the validation status of spec §4.5 and draw or refuse the conclusions the row's last column gives. No unsupported full-validation, provenance or reuse claim is made from such a line (OG-28).
- A reader's output keeps the three positions of Table 1d apart (OG-59) (the criterion formerly under T8a). Either conforming behavior is accepted: the unknown value is carried through unchanged, or the member is left out and the limitation is stated. Where a required member cannot be carried, the dependent record is not emitted. The value is never replaced by `unknown` or a fallback, and the limitation is never hidden (ruled 2026-12-09).
- The invocation pair is valid on a line only when `inv` and `inv_derivation` are both present or both absent, on each of the five carriers: the bootstrap line, the receipt head, `receipt.inputs`, `cache.hit` and a lens's run section. A negative fixture exists for each carrier and each direction, and the rule has one implementation in each reader (ruled 2026-12-09).
- Where a reader already conforms on a row, the fixture's run on a named `origin/main` commit shows it, and no code is changed for that row.
- Evidence: fixtures for OG-28; the runs of the invocation-pair negative fixtures in both readers.

**T14.**

- Every cell T17's matrix marks applicable is run against the installed artifact it names; every cell it marks not applicable is recorded so, with the reason.
- The run is made against the installed command and the installed packages, not the source tree, so OG-51's refusals are shown at every released entry point (the criterion formerly under T17, ruled 2026-12-09). This is the one full result set.
- A case an implementation does not offer is shown to be reported as unsupported, by that implementation's own observable refusal, not skipped.
- The report names the exact candidate commit, and any later change that invalidates a result requires that result to be re-verified.
- Evidence: one report listing every case, artifact and result.

**T17.**

- A matrix of every gate case against every artifact (Rust crate, TypeScript package, Python package, bash corpus) and role (writer, reader, doctor), each cell marked applicable or not with the reason. Reader cases are not run against a writer-only package.
- Every package is built from one commit; the outputs of T3b, T4c, T5a, T6, T7b, T8c2, T8d, T9, T10b, T11f and T18, and of the tasks reached through them, are present together at that commit, and the TypeScript and Python packages at that commit run the core (#243, #218), except a package the owner has approved shipping without its adapter, which the next line covers.
- Each shipped writer is shown, per package at this commit, to carry the derivation it uses and to have the retention outcome T11f gives its custody, in a table of each package and custody with the run that shows it. A package the owner has approved shipping without its adapter ([The legacy writers](#the-legacy-writers)) names its own derivation or emits no `inv`, and performs no deletion, with a test that asserts no destructive filesystem call.
- No installed package performs destructive retention in a custody T11f left disabled.
- The corpus is whole: T2's index shows a fixture for every gate case and every reduced gate portion, none absent, each written by its owning task before that task's implementation. A capability-only case, and OG-54, is listed as `unassigned (deferred)`, and its absent fixture is not a missing gate fixture (ruled 2026-12-09).
- This task does not run the full gate set against the installed artifacts: that is T14's. The evidence names the exact candidate commit, and any later change that invalidates it requires re-verification.
- Evidence: the matrix; the build of all packages at one commit.

**T16.**

- The report names the commit, the schema and fixture revisions, the toolchain, the digest of every artifact tested, each result, each limitation and each review finding with its state.
- A material review finding is in one of five states, and only two let a candidate through (P3 of the [final design review](0001-decisions.md#final-design-review-2026-12-09)):

  | State | The gate |
  | --- | --- |
  | Open | Refuses |
  | Amendment applied, not yet verified | Refuses |
  | Verification pending | Refuses |
  | Verified closed: the report names who verified it, on which commit, and by what evidence | Eligible |
  | Scope reduction, approved explicitly by the owner, with the reduced behavior verified to conform | Eligible |

  A proposed disposition is not closure, and a finding that has only one is open. A scope reduction is eligible only where what remains still meets the mandatory core, as disabling destructive retention does under T11f. No row of F1 to F16 is waived by a disposition, and none is waived silently.
- `bun run release-gate` refuses a candidate whose report is absent, is for another commit or other artifact digests, lacks a result for an applicable cell of T17's matrix, holds a failing gate case, lists a material review finding in a refusing state, or records a scope reduction without the owner's approval and its verification.
- The complete applicable conformance gate, every applicable cell of T17's matrix over every implementation, is run against the actual final pre-freeze candidate, which holds this task's own change to the release gate, and the evidence report binds those results. A selection of cases does not substitute for it: "T16 requires a complete applicable conformance run against the actual final pre-freeze candidate. Selective testing during development is permitted but does not substitute for final-candidate evidence" (ruled 2026-12-10). Evidence from an earlier commit is never attached to a later one, and the report is kept outside the revision it identifies, bound to its commit id and artifact digests (ruled 2026-12-09 and 2026-12-10).
- This task closes before the schema freeze. The rerun after the freeze is #224's, by the acceptance line the owner approved: "The corpus and the gate run again after the commit that freezes the schemas and before publication, on the artifacts to be published, and publication does not proceed unless both pass; each command is recorded with the exit status of the checker itself."
- OG-49 is checked by a named reviewer against an inventory of every shipped README, package description and `--help`: no shipped text claims more than Table 0. The same inventory lists every shipped sentence about retention, and none calls it durable or power-loss-safe without the U1 qualification (OG-64). It also lists every shipped sentence about `local-user`, and none describes it as multi-tenant authorization (V1).
- Every gate command in the report is recorded with the exit status of the checker itself. A status taken through a pipe, or from a later command in the same line, is not evidence: on 2026-12-08 commit `c50f2ed1` of this branch was pushed with `bun run check` failing, because the status read was that of `tail` ([reconciliation](0001-reconciliation.md#third-review-round)).
- Evidence: the gate refusing each of these candidates: one with a case made to fail; one with an open finding; one with a finding whose amendment is applied and not verified; and one with a scope reduction that lacks the owner's approval. And the gate passing one whose only finding is verified closed.

## Traceability

Each gate row is met when the evidence in its last column exists for the exact candidate. Cases marked **(c)** need a capability or a policy the first release does not ship; before the freeze they are covered only by the reduced test named beside them.

| Row | Obligation | Tasks | Cases | Evidence that closes it |
| --- | --- | --- | --- | --- |
| F1 | `loss.bound` postures | T4a, T4b, T4c, T8a1 | OG-06, OG-19, OG-21, OG-46, OG-58 | Every fixture of the corpus of Tables 3a-i to 3a-v passes in both readers, every row of Table 3a-iv and the noninterference pair among them; the OG-06 fixture, failing today, passes |
| F2 | `evidence`, `coverage`, the manifest | T15a, T15b, T15c, T4a, T8a1, T8a2, T8c2, T8c4 | OG-08, OG-19, OG-20 (stable half **(c)**), OG-24, OG-25, OG-31, OG-35, OG-60, OG-61 | Manifest vectors agree in four constructions (the Rust core and three corpus oracles); a fixed directory's lens carries the vector's identity. OG-60: the two-store pair under a withholding policy gives one lens. OG-61: a summary and a rendering of a `whole` listing read each carry the claim's coordinates, a non-zero `unvalidated` included, checked by fixture and not by reading |
| F3 | Reported outcome and assessment | T4a, T8c1, T8c2 | OG-15 (reduced; verification half **(c)**), OG-36, OG-59, OG-63; the Table 3d portions of the reduced OG-38 and of OG-60 | A fixture for every row of Tables 3b-ii and 3b-iii and for each listed mixed case passes in both readers; no fixture finds `reported` rewritten |
| F4 | `authority`, `window.axis` | T4a, T8b1, T8b2, T8c2, T14 | OG-09, OG-23, OG-44, OG-51; reduced OG-38 with its Table 3d portions; the first-release portion of OG-43; OG-07 **(c)**, OG-22 **(c)**, OG-39 to OG-43 **(c)** | Recorded filesystem calls show nothing opened outside the configured sources; every lens names its axis. OG-51: each of the three refusals, at each entry point of T8b2's inventory and from the installed command, with no list, open or probe recorded before it |
| F5 | `cache.hit.receipt_id`, receipt identity | T15a, T15c, T5a | OG-14, OG-16, OG-24, OG-45, OG-57; OG-26 **(c)** | Receipt vectors agree in four constructions; a tampered file's identity differs; no shipped component serves |
| F6 | `history.transform.losses` | T15a, T6 | OG-03, OG-12; OG-27 **(c)**, OG-34 **(c)** | A projected copy is never ruled eligible as an original; each form of `losses` validates |
| F7 | §1.3 | T3a | OG-09, OG-30 | The diff; no reader function orders two runs by `t` to state a relation |
| F8 | The Law | T3a, T16 | OG-49, and every case | The diff; T16's report |
| F9 | Reuse; `inv` restricted | T3a, T5b, T8c3, T8d | OG-04, OG-16 | The name inventory; the writer refuses `inv` for an unbound input |
| F10 | §9, §1.2a, §10, related work | T3a, T3b | OG-49 | The diff; a reviewer confirms questions 3 and 4 are answered by existing text |
| F11 | `from`, `origin`, `triggered_by` | T7a, T7b, T10a, T10b, T12 | OG-01, OG-02, OG-17, OG-18, OG-30, OG-50, OG-55 | Fixtures pass; the stale-environment test passes |
| F12 | `loss.by` | T4a, T4b, T4c, T8a1 | OG-06, OG-21, OG-46 | One fixture for each row of the defect table |
| F13 | `inv_derivation`; completeness | T7a, T10a, T10b, T8c3, T8d, T18, T17 | OG-13, OG-33 (the writer's portion T10b's, the reader's T8c3's), OG-37; the invocation-pair negative fixtures (T18) | T17's per-package table: each shipped writer carries the name of the derivation it uses, or, for a package the owner approved shipping without its adapter, is shown to emit no `inv`; no fold across derivations; the input and output footprint claims stated as testimony (T8d, T10b), and not promoted by a reader (T8c3) |
| F14 | `receipt.outputs` | T10a, T10b | OG-05, OG-18, OG-33, OG-47 | A failing run's recorded write; an absent record read as unknown |
| F15 | `receipt.retention` | T15b, T11a to T11f, T17 | OG-10, OG-11, OG-29, OG-53, OG-56, OG-62, OG-64; OG-48 (the writer's channels; the reader's half **(c)**), OG-52 **(c)** | A named test for each of the eleven invariants, with a stop injected after every write, rename and removal; or no destructive call where disabled, in the core (T11f) and in each installed package (T17); no destructive managed-retention call through any production entry point between T11c and T11f. OG-64: the unknown-`persisted` fixture, and T16's inventory of shipped retention wording |
| F16 | Support and refusal, extension handling, independent conformance | T9, T13, T18, T17, T14, T16 | OG-28, OG-32, OG-49 | T14's report over every implementation at the candidate commit; the gate refusing without it |

_Table 3. The traceability matrix. Every case from OG-01 to OG-64 appears in at least one row except OG-54, which gates adopting a generated encoder after the release (A5), not the freeze. Cases marked **(c)** and OG-54 have the owner `unassigned (deferred)` in [Table 2c](#acceptance-criteria)._

What the matrix shows that the gate text does not:

- **F4 cannot be shown in full before the freeze.** The first release ships one policy, `local-user`, which excludes nothing. The noninterference cases need a policy that excludes something. The gate can show that a read opens nothing outside its sources, and no more. The schema members are frozen on that evidence.
- **F5's serving obligations have nothing to bind.** No component serves. The gate shows the identity contract and the absence of a serving path.
- **F8 and F10 are closed by review of text**, not by a test. The matrix says so and does not dress it as a fixture.

## What follows the first release

Full causal traversal and slicing (the rest of #440); the Wesley CLI, in the order the owner ruled (A6): Parley-vous releases, the CLI pins the published contract, the command's contract is declared and checked against the Rust parser, a Rust parser target is built, and the hand-written parser is replaced after behavioural parity including refusals and exit statuses; a generated identity encoder, adopted on OG-54; capsules (#438) and attestation (#442), each using the identities T15a defines; a policy that excludes evidence, with OG-07, OG-22, OG-38 to OG-43 and OG-48 as its gate; reproducible observation; a snapshot mechanism that lets `stable` be asserted; the capability declaration's format; a keyed identity domain; alternatives.

## Limits

- No task was checked against its issue's current Test Plan section; T1 does that before anything is amended. Table 2b was made from each issue's frontmatter, state and title on 2026-12-09, not from a reading of every body.
- The sizes are estimates. T10b, T7b and the T11 tasks each contain a design question that could double them. The 12 hours moved from T2 to the tasks that write fixtures were divided by judgment.
- The DAG was compiled by `taskalisk plan` after filing on 2026-12-10 (run `01M9G5PVACDH9RP6Y6W1J25V9F`, ok; `taskalisk doctor` run `01M9G5P8FZNSBBCYZ703PPBXK0`, 0 errors). Before filing, the longest path came from a script over the drafts' frontmatter.
- The division of T11 into six tasks and of the old T2 into a scaffold and per-task fixtures is this reconciliation's. The final design review asked for both and its proposed structure for T11 did not reach this repository.
- The three run-time lock keys of Table 2a are proposals. No task has yet been run under them, and whether the parts of T8c and T12 are separable in the reader is not established.
- The plan takes #243 and #218 as prerequisites of the release because the live graph does. This plan does not estimate what they, #226, #313 and #436 still need.
