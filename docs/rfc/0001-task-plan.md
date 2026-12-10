# RFC 0001: task plan and traceability

Status: **approved by the owner as the planning baseline** on 2026-12-09, with the ratification of [ADR 0010](../adr/0010-observer-geometry-compatibility.md#ratification-2026-12-09); first drafted 2026-12-08 and **amended for the rulings of rounds 2, 3 and 3.5, the third review round, the closure rulings and the final design review of 2026-12-09** (P3: the owner approves the exact drafts before anything is filed). **Nothing here is filed, and no existing issue has been edited.** This is deliverables 5 and 6 of the reconciliation assignment: the original plan (T0 to T14, commit `66840e90`) reconciled against the amended gate F1 to F16 of [RFC 0001](0001-observer-geometry-compatibility-and-evidence-semantics.md), each task with its dependencies, acceptance criteria and required evidence, and a matrix from each gate row to its tasks, cases and evidence.

The owner ratified [ADR 0010](../adr/0010-observer-geometry-compatibility.md#ratification-2026-12-09) on 2026-12-09, which settles T0, and approved this plan as the planning baseline: its 193 hours and 77-hour path "remain estimates, not execution commitments". The owner's rulings of 2026-12-09 on the pull request's review ([decisions](0001-decisions.md#rulings-on-the-pull-requests-review-2026-12-09)) then put #513's work into T3, which makes the estimate about 197 hours. Every choice returned to the owner has been ruled, the last of them (V1, V2) in the [contract closure rulings](0001-decisions.md#contract-closure-rulings) of 2026-12-08. W1 and X1 were ruled on 2026-12-09 ([closure rulings](0001-decisions.md#closure-rulings-of-2026-12-09)). The [final design review](0001-decisions.md#final-design-review-2026-12-09) approved this plan in principle and returned seven amendments, which are applied here: shared resources, one task per outcome, T16's gate, T11 as a container, fixtures written by the task that needs them, T3's sentence on `t`, and the two adapters. Approval as a baseline is not approval to file: T1 prepares the live-issue reconciliation ([Table 2b](#issue-topology)) as a proposal, and the gated tasks are filed, and existing issues changed, only on the owner's further authorization. Nothing in this plan is filed or started. The owner's [rulings on the task drafts](0001-decisions.md#rulings-on-the-task-drafts-2026-12-09) of the same day split nine tasks and correct seven points of execution; Table 2, Figure 1 and the criteria below are amended for them once the redraft is approved, and until then those rulings govern where this plan differs.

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
  T0["T0 Owner ratifies ADR 0010"]
  T1["T1 Reconcile issues, PRs and earlier ADRs"]
  T2["T2 Corpus layout, runner and case index"]
  T3["T3 Spec text"]
  T15["T15 Identity contracts and vectors"]
  T4["T4 Lens and query"]
  T5["T5 cache.hit and the eligibility ruling"]
  T6["T6 history.transform losses"]
  T10["T10 receipt.outputs"]
  T7["T7 from, origin, triggered_by"]
  subgraph T11["T11 Witnessed retention"]
    T11a["T11a The message"]
    T11b["T11b The anchor"]
    T11c["T11c The pass"]
    T11d["T11d Recovery and the invariants"]
    T11e["T11e History segments and cross-custody"]
    T11f["T11f Enable or disable, per writer and custody"]
  end
  T8a["T8a Reader: coverage, loss, evidence"]
  T8b["T8b Reader: authority before acquisition"]
  T8c["T8c Reader: outcomes and fold keys"]
  T8d["T8d Writer: inv_derivation and completeness"]
  T12["T12 Reader: resolving from and triggered_by"]
  T9["T9 Doctor claim model"]
  T13["T13 Extension and capability text"]
  T14["T14 Corpus run on every implementation"]
  T16["T16 Release evidence bound to the candidate"]
  C226["#226 Corpus run on the installed packages (existing)"]
  C313["#313 Installed-artifact integration (existing)"]
  T17["T17 Integration and applicability matrix"]
  A243["#243 TypeScript adapter (existing)"]
  A218["#218 Python adapter (existing)"]
  D436["#436 Doctor on the crate (existing)"]
  G{"Gate: schemas may freeze, PR 363"}
  T0 --> T1 --> T2
  T1 --> T3
  T1 --> T15
  T2 --> T4 & T5 & T6 & T10 & T11a & T11b
  T3 --> T4 & T13 & T9
  T15 --> T4 & T5 & T6 & T11a
  T10 --> T7
  T4 --> T8b --> T8a
  T4 --> T8a
  T4 --> T8c
  T5 --> T8c
  T7 --> T8d & T12
  T10 --> T8d
  T8c & T12 & D436 --> T9
  T11a & T11b --> T11c --> T11d --> T11e
  T11d & T11e --> T11f
  A243 --> A218
  T8a & T8b & T8c & T8d & T12 & T6 & T11f & T9 & T13 & A243 & A218 --> T17 --> T14 --> T16 --> G
  C226 & C313 --> T14
```

_Figure 1. The proposed order. Every edge is a prerequisite, and none stands for a shared file. `from` depends on output slots (T10 before T7); the lens depends on the manifest, and the manifest on the receipt and artifact identities (T15 before T4); retention subjects are commitments (T15 before T11a). The five existing issues are in the graph because the live graph already makes them prerequisites of the release ([Issue topology](#issue-topology))._

The edge from T2 is no longer "every gate fixture exists". T2 is the corpus's layout, runner and index. Each task writes its own failing fixtures as its first commit, and T17 holds the corpus whole (P5 of the [final design review](0001-decisions.md#final-design-review-2026-12-09)).

## Shared resources

The DAG above is the logical order. Several tasks that it leaves free to run together write the same files. That is contention, not precedence, and it is kept out of the graph (P1 of the final design review): no edge is added to keep two tasks apart.

| Resource | Lock key | Tasks that write it | How it is coordinated |
| --- | --- | --- | --- |
| The SDL and everything generated from it: `schemas/`, `generated/`, the generated message types in three languages, and each package's synced copy | `spec/parley-vous.graphql` | T15, T4, T5, T6, T10, T7, T11a | A run-time lock around one section: merge `main`, regenerate, commit, sync each package, commit, merge. A task takes the key with `git locks with` for that section only. The generated files and the manifest digests are whole-file outputs, so two regenerations cannot be merged by hand |
| The normative specification | `spec/parley-vous-v0.3.md` | T3, T15, T5, T6, T13, and T8c's sentence for §3.3 | No order is imposed by this row. Each task edits only the sections its criteria name and takes the key at run time to merge. T3 precedes T4, T13 and T9 by edges of the DAG, for reasons of content; T15, T5 and T6 only contend with it. T8c's sentence is applied in T3's revision, as its criterion says |
| The core reader | `crates/parley-vous-core/src/read/` | T8a, T8b, T8c, T12, and T5's rename of the reader's public names | T8b precedes T8a by a real edge. T8c, T12 and T5 touch other modules; each merges `main` and takes the key at run time to merge its own change. If the first of them finds the modules are not separable, it proposes the edge then |
| The conformance corpus | None | T2, T17, and every task that writes fixtures | No lock. A task writes only under the case directories it owns and its own cases' rows of the index, and the parts Table 2c gives it in another owner's directory. The runner computes each state, and only T2 and T17 change the runner and the index's form |
| `CHANGELOG.md`, the Unreleased section | None | Every task | No lock. Entries are appended |

_Table 2a. Shared write resources. A key is a `git-locks` key. None is declared in `.holds`._

No task declares `.holds`. By Taskalisk's rule a resource belongs in `.holds` only when a task keeps it for its whole duration, and none of these is: the contended section is the regeneration or the merge, which is minutes. Holding the SDL for the whole of each task would serialize T15, T4, T5, T6, T10, T7 and T11a, about 68 of the plan's hours, and would add about 25 hours to the path through T7, T12 and T9. The scheduler therefore plans from the logical DAG, and admission to a contended section is the `git locks with` call. If execution shows that one of these tasks does need a resource throughout, the `.holds` entry is proposed then, with the reason.

## Issue topology

One independently verifiable outcome is one executable task, with its own issue (P2 of the final design review). The earlier plan had several tasks amend one issue. Checked against the live issues on 2026-12-09, that does not hold up, for the reasons in Table 2b.

| Issue | Live state, 2026-12-09 | What the earlier plan did | Now |
| --- | --- | --- | --- |
| #223, the core reader | A container | T8a, T8b and T8c amended it | It stays a container. T8a, T8b, T8c and T12 are new tasks and join its `.children` |
| #222, the core writer | A container | T8d amended it | It stays a container. T8d and T10 are new tasks and join its `.children` |
| #437, "Milestone: make spec §8 and §9 normative" | A task of 2 hours, used as a grouping | T1, T3, T6 and T13 amended it | T1 proposes converting it to a container, since nothing can be done in it that is not one of its parts. T3, T6 and T13 are new tasks and become its children. If another issue names it in `.blocked_by`, T1 moves that edge to the part it needs first |
| #513, corrections to the proposal | A task of 4 hours, no blockers | T3 and T4 amended it | **Ruled 2026-12-09:** T3 absorbs all five of its acceptance checks, with the source review each asks for. T1 records that disposition and does not wait for #513. T3's pull request closes #513, once each of the five has verified evidence |
| #226, the bash and bats corpus | A task of 8 hours, blocked by #243, #218, #120, #121, #123, #220 and #242 | T2, T14 and T17 amended it | It cannot hold T2: T2 precedes every implementation task, and #226 waits for both adapters. T2 and T17 are new tasks. #226 stays the corpus run against the installed packages. It is not T14's issue: T14 is new and #226 blocks it, as #313 does |
| #313, installed-artifact integration | A task of 6 hours, blocked by #242, #243, #218, #220 and #312 | T14 amended it | T14 is a new task that #226 and #313 block. Their own scope is unchanged |
| #224, the release workflow | A task, blocked by thirteen issues, #226, #243, #313 and #436 among them | T16 amended it | T16 is a new task, and #224 gains T16 in its `.blocked_by`. The hold note of T1 stays |
| #440, causal invocation links | A task blocked by #382 and #224 | T7 and T12 amended it | It cannot hold them: #224 blocks it, and T7 and T12 precede the gate that #224 waits for. T7 and T12 are new tasks. #440 keeps what follows the release, and its body says so |
| #435, retention of a reader's own receipts | A task with draft PR #447 open | T11 amended it | T11a to T11f are new tasks under a new workstream container. #435 adds a destructive retention path, so it gains T11d in its `.blocked_by`, and PR #447 holds until then. This edge is the owner's to confirm |
| #436, the doctor on the crate | A task blocked by #554, the decision on the doctor's output lines | T9 amended it | T9 is a new task blocked by #436: the claim model changes the output of a command that #436 builds and that #554 shapes |
| #243 and #218, the adapters | Tasks. #243 has draft PR #404. #218 is blocked by #243 | T11 amended them | Unchanged, and prerequisites of T17: see [The legacy writers](#the-legacy-writers) |

_Table 2b. The live issues and their place in the plan. Nothing here is applied: each row is a proposal for T1, and T1 shows the owner the exact edits before any is made._

T0 is settled by the ratification and is not filed (ruled 2026-12-09), so T1 names no unfiled blocker. T1, T2, T3, T15, T4, T5, T6, T7, T10, T13, T14, T16 and T17 are each a new issue. T11 is a new workstream container, which groups its six tasks and orders nothing.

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
| T0 | Ratify ADR 0010 | Decision | None | 2 | New | All | None (U1 to U5 ruled) |
| T1 | Reconcile the live issues by Table 2b; dated amendment notes on PRs #414, #415, #417; hold note on #224 and PR #363 | Task | T0 | 3 | New | None | None |
| T2 | The corpus's layout, runner and case index; the OG-06 fixture | Task | T1 | 4 | New | All | None |
| T3 | Spec: the Law and the substitution rule (§1.2a), Tables 0, 0a and 0b, §1.3, reuse, §9, §10, the related-work note | Task | T1 | 12 | New, child of #437; absorbs #513 | F7, F8, F9, F10 | None (B3 ruled; Table 0a as the owner approves it) |
| T15 | Identity: the framing grammar, the three domains, the manifest encoding, `EvidenceManifest` in the SDL as a non-message type, the reference encoder in the Rust core, vectors and the hand-built oracle in `conformance/identity/` | Task | T1 | 12 | New | F2, F5, F6 | None (A4, A5 ruled; exact rules as the owner approves them) |
| T4 | SDL: lens and query (`evidence`, `coverage`, `validation`, `loss`, `reported` and `assessment`, `authority` with `narrowing`, `window.axis`); the hand-built decision-table corpus for Table 3a; regenerate; re-sync | Task | T2, T3, T15 | 17 | New | F1, F2, F3, F4, F12 | None (U2 to U4, R1 ruled) |
| T5 | SDL: `cache.hit`; rename the eligibility ruling in the reader's public names; spec text on identification and verification | Task | T2, T15 | 7 | New | F5, F9 | None (B6 ruled) |
| T6 | SDL: `history.transform.losses`; §8 projection text | Task | T2, T15 | 5 | New, child of #437 | F6 | None |
| T10 | New message `parley-vous.receipt.outputs`; run-unique slots; writer emission on success and on handled failure | Task | T2 | 12 | New, child of #222 | F14 | None (A3 ruled) |
| T7 | SDL: `from`, `origin`, `triggered_by`, `inv_derivation`, completeness; transport of `triggered_by` to a child | Task | T10 | 11 | New | F11, F13 | None (A1, A3 ruled) |
| T11 | Witnessed retention: groups T11a to T11f | Container | None | None | New workstream | F15 | None (U1, U5 ruled) |
| T11a | New message `parley-vous.receipt.retention` as a 1.0.0 draft, with the legal members of Table 5d | Task | T2, T15 | 4 | New, child of T11 | F15 | None |
| T11b | The recovery anchor as a versioned internal type: codec, decoder, validator | Task | T2 | 4 | New, child of T11 | F15 | None |
| T11c | The core's pass in six steps over the receipt custodies, with outcomes by part and the failure model | Task | T11a, T11b | 9 | New, child of T11 | F15 | None |
| T11d | Recovery, and the invariants under injected interruption in one custody | Task | T11c | 7 | New, child of T11 | F15 | None |
| T11e | History-segment retention and the cross-custody invariants | Task | T11d | 4 | New, child of T11 | F15 | None |
| T11f | Destructive retention enabled or disabled, per writer and custody, on the evidence of T11d and T11e | Task | T11d, T11e | 3 | New, child of T11 | F15 | None |
| T8a | Reader: load defects reach `loss.by` by Table 3; coverage by Table 3a; the manifest built with source keys over the admitted sources T8b fixes | Task | T4, T8b | 12 | New, child of #223 | F1, F2, F12 | None |
| T8b | Reader and command: sources fixed by the policy before any listing; the open-nothing-outside test; no default authority at any released entry point, with the three typed refusals | Task | T4 | 11 | New, child of #223 | F4 | None (U2, V1, W1 ruled) |
| T8c | Reader: reported outcome and assessment by Table 3b, with `support` and the uninterpreted-record row; the sentence for spec §3.3; the human rendering of coverage; fold and ruling keyed on `(inv_derivation, inv)` | Task | T4, T5 | 13 | New, child of #223 | F3, F9, F13 | None (U3 ruled) |
| T8d | Writer: `inv_derivation`; refuses `inv` for an unbound input; completeness claims | Task | T7, T10 | 8 | New, child of #222 | F13 | None |
| T12 | Reader: `from` and `triggered_by` resolved by Table 1b of the contracts file; no edge from a digest | Task | T7 | 8 | New, child of #223 | F11 | None |
| T9 | Doctor: verdict names the claim, inputs, checked and skipped obligations; reports an `end` that disagrees with the captured exit status | Task | T3, T8c, T12, #436 | 6 | New | F16 | #554, through #436 |
| T13 | Spec: how a reader treats what it cannot fully read; no capability advertised in the first release | Task | T3 | 3 | New, child of #437 | F16 | None |
| T17 | Integration: the case-by-artifact applicability matrix; every package built from one commit; every task's output joined; the corpus whole | Task | T6, T8a, T8b, T8c, T8d, T9, T11f, T12, T13, #243, #218 | 4 | New | F16 | None |
| T14 | Run the gate set against the Rust, TypeScript and Python packages and the bash corpus, by the applicability matrix of T17 | Task | T17, #226, #313 | 8 | New | F16 | None |
| T16 | The release evidence report; the release gate refuses without it, and reruns after the freeze commit and before publication | Task | T14 | 8 | New; #224 gains it as a blocker | All | None |

_Table 2. The proposed tasks, amended through the final design review. The gated set is about 197 hours before review, 193 as the owner approved the baseline and 4 more since T3 absorbed #513 (ruled 2026-12-09): 26 executable tasks and one container, where the plan the review read had 21 tasks. The review's amendments moved hours and added none. T2 fell from 16 to 4, and its 12 hours of fixture writing went to the tasks that now write their own fixtures first: T4 and T10 two each, T11 three, and T5, T6, T7, T8b and T8c one each. T11's 31 hours are divided among T11a to T11f. Earlier totals: 187 after round 3, 176 after round 2, 160 in round 1 and 57 in the original plan._

The longest path through the logical DAG is T0, T1, T15, T4, T8b, T8a, T17, T14, T16, about 77 hours by these estimates (the path through T3 in place of T15 is now as long, both being 12), before review and before any wait for a contended section of Table 2a. It was added up by hand, since nothing is filed for `taskalisk plan` to compile. It leaves out the existing issues that now stand before T17, T14 and T9 (#243, #218, #226, #313, #436 and the decision #554), whose remaining work this plan does not estimate; the real path is longer by whatever they still need.

## Acceptance criteria

Each task is done when every line below holds and the named evidence exists. "A fixture" means a hand-written file under `conformance/`, not generated from the SDL.

**T1.**

- Each row of Table 2b is read against its issue's current body, pull request head and `.blocked_by`, and the exact edit it needs is shown to the owner before it is made. Where a row no longer matches the live issue, the row is corrected first.
- #437 states that the release-critical parts of §8 and §9 now precede the first release, with a link to ADR 0010, and lists the tasks that carry them; its conversion to a container is proposed as Table 2b gives.
- The owner's disposition of #513 is recorded: T3 absorbs its five acceptance checks, and T3's pull request closes it. T1 does not wait for #513 to close.
- The task issues of Table 2 are drafted from the canonical templates, each with one outcome, and are filed only after the owner approves the exact drafts (P3). `taskalisk plan` then compiles the graph, and its critical path replaces the hand-added one.
- A dated amendment note, the text in ADR 0010, is proposed on each of PRs #414, #415 and #417. The earlier rulings are not edited.
- #224 and PR #363 each carry a note that the freeze waits for T16.
- Evidence: links to each edit.

**T2.**

- `conformance/` has its layout, one directory for each case, and a runner that gives one result per case and artifact.
- An index lists every case from OG-01 to OG-64 with its set (gate or capability), the one task that owns its case directory, the fixture's path, and its state: absent, failing or passing. It is seeded from Table 3, whose rows name the tasks that take part in a case and not its owner. Where two tasks take part (OG-01 and OG-55 are in both T7 and T12), the index names one as owner and lists what the other observes in that directory. Every gate case, or named half of one, has exactly one owner, and Table 2c gives the owner of each case that no task's evidence line names alone. The runner computes each case's state. A case's directory and index row have one owner; where Table 2c names a second or third task for a part of a case, that task writes its part's fixtures in the owner's directory and does not change the row.

| Case | Owner | Why that task |
| --- | --- | --- |
| OG-08, OG-20, OG-31, OG-35 | T8a | The lens's `stable`, `basis` and identity as the reader states them |
| OG-21 | T8a | The ledger's counts as the reader writes them |
| OG-09, OG-46 | T4 | The window's axis and the reader's own check of a lens, both stated with the schema |
| OG-13 | T8c | The fold across derivations |
| OG-14, OG-24, OG-25 | T15 | Identities and the manifest's vectors |
| OG-16 | T5 | Reuse |
| OG-23, OG-44, the reduced OG-38 | T8b | Authority before acquisition |
| OG-01, OG-02, OG-55 | T7, with T12 observing the reader's resolution | Both tasks take part |
| OG-18 | T10, with T12 observing | Both tasks take part |
| OG-50 | T10 owns the directory and the index row, and writes the writer's half; T12 writes the reader's half there | Two named halves |
| OG-56 | T11d owns the directory and the index row, and writes the receipts half; T11e writes the history-segment half there | Two named halves |
| OG-64 | T11a owns the directory and the index row, and writes the unknown `persisted` value; T11c writes the failed writes there; T16 adds the inventory of shipped wording | Three named parts |

_Table 2c. The owner of each gate case that no task's evidence line names alone. The earlier T2 held every gate fixture, so these fifteen cases and seven shared ones had an owner only through it. Each owner's evidence includes its cases here._

- The unreadable-receipt fixture (OG-06) is written here, whole, with the expected lens the contracts' Table 3 and Tables 3a-i to 3a-iii give. It is run against a named commit of `origin/main` later than #534, in both the TypeScript and Rust readers, and the result is recorded as observed, member by member. No result is required in advance. The record keeps apart what #534 already corrected (the lens no longer says `loss.bound: none` over an unreadable receipt, and warns) from what F1, F2 and F12 still require (the typed `loss.by` entry, and coverage and inventory as the tables give). #534's own regression tests stay.
- The rule every owning task follows is stated in the corpus's README and checked by T17: the task's first commit adds its fixtures, each with the expected observable result written by hand, and each is run against a named `origin/main` commit as well as at the fixture's own commit. It fails on that `origin/main` commit, or carries a note that it already passes there, with the run that shows it. A fixture that passes on the task's branch only because a prerequisite task implemented the behavior says so, and names that task. A fixture is never produced by the implementation it tests.
- The runner does not fail on an absent fixture before T17. From T17 on, an absent or failing fixture of a gate case fails it.
- Evidence: the test run at the commit that adds the layout, the index and OG-06.

**T3.**

- §1.2a holds the Law as ratified. §1.3 states C7's rule and no more than it: `seq` orders records within a run; `t` records the writer's clock; across runs `t` may define a named display order or a writer-reported temporal window, and establishes neither happens-before nor data dependence. §2.3, §5.3 and §5.4 say "reuse". §9 names asker, principal, view, budget, authority, evidence and scope apart. §10 questions 3 and 4 are closed with a reference to where each is answered.
- The related-work note defers Kairos and holds Table 0.
- #513's five acceptance checks hold, each checked against the cited source and not only reworded (absorbed from #513, ruled 2026-12-09): the proposal and the §9.F2 comparison state both the predicate-robustness condition and the distortion condition; the proposal distinguishes computational effort from answer-size limits and preserves surface selection; the same-answer statement conditions on matching view, scope, budget, window and observed records as applicable; the example marks the loss bound as unknown where only a count is known; the #51 justification names the correct cheap projection direction and preserves the need for a path back to records.
- `bun run check` passes. No schema version moves.
- Evidence: the diff; a reviewer's confirmation that questions 3 and 4 are answered by text that exists; for each of #513's five checks, the passage of the source it was checked against. The pull request closes #513.

**T15.**

- The spec states the framing grammar of `receipt-bytes/1` with contracts Table 7a, the three domains and the manifest encoding with its membership rules, with no rule left to "as the reference implementation does". The grammar names no schema and no schema catalog.
- `conformance/identity/` holds the vectors of the contracts file, plus: a control character, a quote and an unpaired surrogate in a manifest string; a duplicate entry; equal bytes in two sources; receipts swapped between sources; one relative name in two sources; a projected copy; conflicting entries for one unit; a unit name that is not UTF-8; a failed sidecar's entry with its `receipt_unit`, two failed sidecars of one receipt, two receipts of one source that each name the same missing sidecar path (two entries), one receipt that names one missing path twice (one entry), an entry of the inventory that carries `receipt_unit` (refused), and a sidecar whose path leaves the directory; an inventory with a unit never opened, for which no manifest is built; and, for every file of OG-45 and every row of Table 7a, its identity eligibility, digest, structural validity and reuse eligibility; a line that repeats a member the grammar reads, an interior line whose `_schema` repeats `version` among them, each given as raw bytes and each refused by every implementation on the text of the line, so that a JSON parser that keeps the first or the last value of a repeated name cannot make the file pass; the byte-level inputs of the grammar (a line nested 200 deep, a member `1e400`, an escaped unpaired surrogate in `run`, a raw byte `0xFF` in a string, and `run` written `"A"` on one line and `"\u0041"` on another), with an implementation that cannot decide one reporting that and never "not framed"; and one framed file read by two implementations that hold different schemas, which give the same eligibility and digest and may give different validation (M2). V3 to V5 are rebuilt for the round 2 membership.
- The Rust core, the TypeScript package, the Python package and a bash script using only `printf` and `shasum` produce every value. Each builds the manifest bytes itself. The bash script is the hand-built oracle and stays in the corpus after any generated encoder is adopted.
- `EvidenceManifest` is in `spec/parley-vous.graphql` as a type with no `@parley_vous_message`; `bun run generate` and `generate:check` pass with it. If the pinned generator refuses the declaration, the task stops and the owner decides what follows; the task is not closed on a refusal (Codex, round 2).
- The reference encoder is in the Rust core. No generated encoder is adopted in this task. Adopting a generated encoder is a separate, later gate, OG-54: it gives every vector, and no vector changes. The bash oracle is rebuilt by someone other than the author of the other three constructions.
- Evidence: four test runs at one commit; the generator's output or its refusal.

**T4.**

Governing contracts: contracts Table 2 (the lens), the `LossEntry`, `ReportedOutcome`, `OutcomeAssessment` and `RequestedAuthority` shapes, and Tables 3a-i to 3a-v. This task encodes them and does not restate or alter them; where the SDL cannot express one as written, that is reported and not worked around.

- The SDL holds every member of Table 2 and of the four shapes, each classed closed or reserved-open as the contracts file classes it, with its fallback written in the description. `narrowing` is on the lens only (the query's shape has no such member).
- Each legal-combinations rule that the contracts file says the directives cannot state has a reader check and a negative fixture per forbidden member. The cross-member rule on `none_in_scope` is tried as a root guard first, as the contracts file directs.
- The decision-table corpus (OG-58) is built by hand from Tables 3a-i to 3a-v, before either reader is changed. Its contents are the list under "Fixtures" in the contracts file. The expected values are written into the fixtures and are not produced by a reader.
- `bun run generate` and `bun run generate:check` pass; each package is re-synced by the documented two-commit procedure.
- A fixture line for each row of Tables 3a-ii and 3a-iii validates, and a line with `none_in_scope` beside a non-empty `loss.by` does not.
- The changelog's Unreleased entries for `parley-vous.lens` and `parley-vous.query` record each change.
- Evidence: the generated diff; the validation run.

**T5.**

- `cache.hit` requires `receipt_id` and `inv_derivation`; `receipt` is optional.
- Every public name of the reader that says "replay" for the eligibility ruling is renamed in the Rust core and the TypeScript package, with the inventory of names in the pull request. The legacy packages under the former name are not touched.
- No shipped component serves a cached answer; the spec says what the first one that does must check, and that `receipt_id` in this version asserts identification only.
- An inventory of each package's release surface finds no receipt index, no store of expected commitments, no reuse server and no path that emits `cache.hit` (OG-57).
- Evidence: the name inventory; the release-surface inventory; `bun run typecheck`; `cargo test`.

**T6.**

- `history.transform` requires `losses` in the three forms of the contracts file.
- The writer states `unknown` for a transform that declares nothing, and the declared entries for the built-in secret transform.
- §8 says a stream projection is identified by `(run, transform.sha256)`, that its source is unbound, and that it is never eligible for reuse as the original.
- Evidence: fixtures for OG-03 and OG-12.

**T10.**

- The message exists as a 1.0.0 draft with the legal combinations of the contracts file enforced by schema where the generator can state them and by fixture where it cannot.
- A run that fails after a write records the write. A run that emits no record is read as unknown, never as no writes.
- A slot is unique within the run. The writer's interface refuses to bind a slot twice, and allocates a new slot when the same bytes or the same path are produced again.
- Evidence: fixtures for OG-05, OG-18, OG-33, OG-47 and the writer half of OG-50.

**T7.**

- The optional members exist on the descriptor, the bootstrap line and the head, with the exclusions stated.
- The link reaches a child and does not reach a grandchild unchanged: the core clears or replaces it in every child's environment. A stale value in the environment is shown not to be carried.
- The link is outside `inv`, passes the secret check, and the fold rule for two runs of one `inv` with different links is stated and tested.
- The writer emits `triggered_by` only when its caller names the initiating request, writes the same value on the bootstrap line and the head, and omits it when started without one.
- Evidence: fixtures for OG-01, OG-02, OG-17 and OG-55; a test with a three-level process tree.

**T11.**

T11 is a container (P4 of the [final design review](0001-decisions.md#final-design-review-2026-12-09)). Its six tasks carry every criterion the single task had. No invariant, case or provision was dropped or weakened in dividing it, and Table 3's row for F15 is unchanged in what it requires. The container closes when T11f does.

Governing contracts for all six, in the retention section of the contracts file: the pass in order (A2, six steps); Table 5d (legal members by record); Tables 5b and 5b-i (the lookup by part); Table 5c and the paragraph beside it (the failure model, U1); Table 5e (the anchor); and the eleven numbered invariants. The reference procedure is not a criterion: an implementation that meets the invariants another way passes.

**Each of the eleven invariants has a test named for it, and no destructive retention ships while one fails.** The tests inject a stop after every write, rename and removal of the pass and of recovery, repeat recovery, and take the anchors in every order. They record every file opened and every change made. T11d and T11e hold those tests between them, and T11f holds the list of invariants with the test named for each.

**T11a. The message.**

- `parley-vous.receipt.retention` exists as a 1.0.0 draft, with a negative fixture for each member Table 5d forbids.
- A fixture with a `persisted` value no reader knows stays valid (OG-64).
- `bun run generate` and `bun run generate:check` pass; each package is re-synced by the documented two-commit procedure.
- Evidence: the generated diff; the validation run.

**T11b. The anchor.**

- The anchor is Table 5e's type, with a decoder and a validator. Its encoding, and whether its codec is generated, are decided here.
- The decoder tells apart an anchor that decodes, one that does not, and one of an unknown version, and carries the `pass` token.
- A legacy lock is recognized as the anchor section of the contract gives.
- Evidence: the decoder's tests over each of those files.

**T11c. The pass.**

- The core's pass follows the six steps in the contract's order, over the receipt custodies.
- A fault injected at each stop point of Table 5c leaves the state that table gives, and a failed, partial or uncertain write is handled as the contract states beside it (OG-53, OG-64). The anchor is written first and never replaced (invariant 1).
- Each part's outcome is the one Table 5b-i gives over the names of Table 5b, found by the one listing the contract allows (OG-62).
- A second pass by one run over one custody is handled as Table 5e's `pass` token gives, with a fixture.
- Evidence: fixtures for OG-10, OG-53, OG-62 and the write-failure half of OG-64, with a fault injected at each step of the pass; the second-pass fixture.

**T11d. Recovery and the invariants, in one custody.**

- Each of invariants 1 to 6 and 8 to 11 has a test named for it. The fixtures, with the invariant each is for:
  - two abandoned anchors where one pass settled the other's intent, in both orders (5, 6);
  - an anchor removal that fails without a crash (5, 6);
  - an anchor that does not decode, an anchor of an unknown version, and a named receipt that is missing, unreadable or malformed (2);
  - a held lock of any age (3), and recovery of an abandoned anchor (4);
  - a pass that deletes or restores what an interrupted pass left (8), and a settlement written by recovery (9);
  - an intent whose anchor is gone with no settlement held, and the record of files recovery opened (10);
  - a counts-only intent interrupted (11);
  - a legacy lock, handled as the anchor section of the contract gives.
- Evidence: fixtures for OG-11, OG-29 and the receipts half of OG-56, with a fault injected at each step of recovery.

**T11e. History segments and the cross-custody invariants.**

- History-segment retention takes the lock and writes the same records with `kind: segment`. No retention record, counts-only included, is written to a channel on which one of its subjects could not be disclosed (OG-48).
- Invariant 7 has a test named for it: a history pass whose receipt an ordinary receipts pass would otherwise select, and an anchor written in one custody while a pass in another is between its check and its deletion.
- **Cross-custody obstruction (owner's execution obligation, 2026-12-09).** The task demonstrates invariant 2 across custodies: an unreadable anchor in one custody, and a readable anchor in one custody that names an unreadable receipt in another, each stop destructive change in every custody the invariant names. How a pass in one custody learns of an anchor in another, within the bound of invariant 10, is decided here; it is implementation machinery, and the invariants are not changed to fit it.
- Evidence: fixtures for the history half of OG-56 and the writer's half of OG-48; the cross-custody fixtures.

**T11f. Enable or disable.**

- **Where recovery safety cannot be established, destructive retention refuses or stays disabled.** This holds per writer and per custody: an invariant without a passing test, or a cross-custody case T11e could not demonstrate, means that writer performs no destructive managed retention in that custody, and a test asserts no destructive filesystem call. That is a conforming outcome of this task (A2: conform or disable), and the release evidence says which outcome each writer and custody has.
- This task decides for the core's pass, per custody. What each package does is shown at T17, where the packages run the core; this task does not wait for the adapters.
- Until this task merges, nothing built from `main` is released with the new pass: the release evidence of T16 needs this task's table.
- Evidence: the list of the eleven invariants with the test named for each; a table of each custody with the core's outcome, enabled or disabled, and the run that shows it. The same table per package is T17's evidence, not this task's.

**T8a.**

Governing contracts: contracts Table 3 (each load defect's disposition) and the two exclusions stated after Table 3a-iv; Tables 3a-i to 3a-iv; the drill-down paragraph; Table 2 for `validation.unvalidated` and `evidence.identity`; Table 3d rows 3 to 6 for a withheld run's units; Table 1d; Table 8 for the manifest.

- Every row of Table 3 produces its disposition, the no-entry row included, and `coverage` and `loss.bound` are what Tables 3a-i to 3a-iii give. The OG-06 fixture passes in both readers. An empty authorized scope and a scope that could not be listed give different lenses (OG-19).
- The lens states `stable: unknown` and `basis: listing`.
- Both readers give, for every fixture of the decision-table corpus, the values written in the fixture (OG-58), the noninterference pair of Table 3a-iv included.
- Each drill-down outcome reaches the ledger as the drill-down paragraph gives, with a fixture for each.
- `validation.unvalidated` is as Table 2 defines it. Fixtures: one record held in several copies; a read with validation switched off; a rendering of `0`, which is shown nowhere as conformance.
- `evidence.identity` follows Table 2's two modes, with the pair of stores that differ only in whether a manifest could be built (OG-60).
- A withheld run's units are treated as Table 3d rows 3 to 6 give; the fixture pairs are T8c's.
- A reader's output keeps the three positions of Table 1d apart (OG-59).
- The manifest's entries name their source key and unit.
- Evidence: the fixture runs; the manifest identity of a fixed directory equals the vector.

**T8b.**

Governing contract: the U2, V1 and W1 rulings in the `parley-vous.query` section of the contracts file (no default policy; the three typed refusals and their order; what "every read" covers; the authority context the host establishes; the exhaustive list of selection mechanisms; the refusal's instruction).

- The set of sources is fixed from the policy and configuration before the first listing.
- Over the in-memory filesystem, with every list and open recorded, a read opens nothing outside those sources, and two stores that differ only outside them give byte-identical output but for the read's own `run` and `t`.
- Each of the three refusals is given in the contract's order, before anything is listed, opened or probed, shown by the recorded filesystem calls (OG-51). None depends on anything in a source. No code path reads a policy from the environment.
- The boundary is an inventory, made in this task, of every released entry point that lists, opens or probes a source: in TypeScript today `queryReceipts`, `openRecords`, `loadReceipts`, `readReceiptFile`, `readHistorySegment`, `readFileLines` and receipt-location discovery, with the Rust and command equivalents. Each either takes the authority and refuses without it, or leaves the released surface. The OG-51 fixture runs the three refusals against each.
- The reading command is itself a run, and today the writer runs retention before the handler (`write/tool.ts`), which lists the receipt directory. The authority check comes before the run starts, or the run's own writer-side retention is deferred until after it: no list, open or probe of a source precedes a refusal, the run's own bookkeeping included, and the recording says which calls are the writer's.
- **The host authority context (owner's execution obligation, 2026-12-09).** The task demonstrates an authority context that the host establishes independently of the request. Launching the command is not that demonstration, and neither is supplying a path. The task states what the shipped command, which is its own host, checks to establish the local user's context, with at least one positive fixture, in which the check passes and the read proceeds, and negative fixtures, in which it fails and the read is refused: a caller the host does not trust supplying a path, and a launch that satisfies nothing but having been launched. An entry point for which no such check can be demonstrated refuses `local-user`, which is what the contract gives where the context is not established.
- **Source selection (V1, W1).** Refused, each with a fixture: an inherited environment variable with no enabling configuration; built-in discovery (the working directory, `XDG_STATE_HOME`, the home directory) with no source argument and no enabling configuration. Admitted, each with a fixture, within an established context: a caller's explicit source argument; a configuration the host trusts; the same variable and the same discovery where that configuration enables them.
- **The refusal's instruction.** The refusal a local user meets says how to configure sources or select them explicitly. A fixture shows the text is the same over two stores that differ in what they hold.
- Decided here, and not protocol: the configuration's format; the checks that make it trusted; the command's argument syntax; the refusal's wording; and how a refusal is carried (a thrown error, an exit status, a line).
- No shipped text describes `local-user` as multi-tenant authorization (T16's inventory).
- Evidence: the recorded calls of both runs; the fixture for OG-51; the positive and negative host-context fixtures.

**T8c.**

Governing contracts: contracts Tables 3b-i, 3b-ii and 3b-iii (record states, the reported terminal, the assessment and its `support`), the `support` paragraph after Table 3b-iii, Table 3c, Table 3d (a withheld run), the paragraph on the fold and ranking after the spec §3.3 text, and the two U4 obligations (carriage and rendering).

- Tables 3b-i to 3b-iii hold, row by row, in both readers. A fixture exists for every row of each, and for each mixed case the contracts file lists (OG-59), with OG-36 and OG-63; the expected `reported` and `assessment` are written into each fixture by hand from the tables.
- `support` is what Table 3b-iii's row and the `support` paragraph give. Fixtures: a row whose witness may be disclosed; a `succeeded` or `failed` whose witness may not; a row that is already `not_established` whose witness may not. The `support_withheld` fixture states what that value discloses, as the contract does.
- Only records carrying a protocol id count, as the contract states before Table 3b-i. The two defects it names (the TypeScript ranking's test of the event token; the Rust identity rule's fallback) are fixed, with a fixture for each.
- **Table 3d holds, with a fixture pair for each row that two histories could tell apart, each pair giving one lens:** with and without a terminal record (rows 1, 2); an id whose run is not held at all (row 1); an id asked for by drill-down, held and missing, and a receipt of the run present but unreadable, and absent (row 3); with and without a non-terminal unvalidated record, and with records that would and would not cross the budget (row 4); with and without a manifest that could be built (row 5). Every lens under the policy carries row 6's marker. No view counts or ranks a withheld run, or presents the rest as all there is (row 7).
- The approved text for spec §3.3 is applied with the gated specification revision (T3), not alone.
- The human rendering and every carrying component meet the two U4 obligations (OG-61).
- The fold's equality and the ranking use the members the contract names for each. A view that ranks or counts runs by outcome shows `reported` beside the assessment, and no view ranks on `reported.code` alone; this sentence is this task's own obligation and is stated nowhere else.
- Two runs with equal `inv` strings under different derivations do not fold (OG-37).
- Evidence: fixtures for OG-15, OG-36, OG-37, OG-59, OG-61 and OG-63, and the Table 3d pairs.

**T8d.**

- The core names its derivation. What each package carries is shown at T17, where the packages run the core; this task does not wait for the adapters.
- The writer's interface refuses `inv` when told an input is unbound (OG-04).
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
- Evidence: fixtures for OG-28.

**T14.**

- Every cell T17's matrix marks applicable is run against the installed artifact it names; every cell it marks not applicable is recorded so, with the reason.
- A case an implementation does not offer is shown to be reported as unsupported, by that implementation's own observable refusal, not skipped.
- Evidence: one report listing every case, artifact and result.

**T17.**

- A matrix of every gate case against every artifact (Rust crate, TypeScript package, Python package, bash corpus) and role (writer, reader, doctor), each cell marked applicable or not with the reason. Reader cases are not run against a writer-only package.
- Every package is built from one commit; the outputs of T6, T8a, T8b, T8c, T8d, T9, T11f, T12 and T13 are present together at that commit, and the TypeScript and Python packages at that commit run the core (#243, #218), except a package the owner has approved shipping without its adapter, which the next line covers.
- Each shipped writer is shown, per package at this commit, to carry the derivation it uses and to have the retention outcome T11f gives its custody, in a table of each package and custody with the run that shows it. A package the owner has approved shipping without its adapter ([The legacy writers](#the-legacy-writers)) names its own derivation or emits no `inv`, and performs no deletion, with a test that asserts no destructive filesystem call.
- The corpus is whole: T2's index shows a fixture for every gate case, none absent, each written by its owning task before that task's implementation.
- The matrix is run against the installed command and the installed packages, not the source tree, so OG-51's refusals are shown at every released entry point.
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
- The corpus and the gate run again after the commit that freezes the schemas and before publication, on the artifacts to be published.
- OG-49 is checked by a named reviewer against an inventory of every shipped README, package description and `--help`: no shipped text claims more than Table 0. The same inventory lists every shipped sentence about retention, and none calls it durable or power-loss-safe without the U1 qualification (OG-64). It also lists every shipped sentence about `local-user`, and none describes it as multi-tenant authorization (V1).
- Every gate command in the report is recorded with the exit status of the checker itself. A status taken through a pipe, or from a later command in the same line, is not evidence: on 2026-12-08 commit `c50f2ed1` of this branch was pushed with `bun run check` failing, because the status read was that of `tail` ([reconciliation](0001-reconciliation.md#third-review-round)).
- Evidence: the gate refusing each of these candidates: one with a case made to fail; one with an open finding; one with a finding whose amendment is applied and not verified; and one with a scope reduction that lacks the owner's approval. And the gate passing one whose only finding is verified closed.

## Traceability

Each gate row is met when the evidence in its last column exists for the exact candidate. Cases marked **(c)** need a capability or a policy the first release does not ship; before the freeze they are covered only by the reduced test named beside them.

| Row | Obligation | Tasks | Cases | Evidence that closes it |
| --- | --- | --- | --- | --- |
| F1 | `loss.bound` postures | T4, T8a | OG-06, OG-19, OG-21, OG-46, OG-58 | Every fixture of the corpus of Tables 3a-i to 3a-v passes in both readers, every row of Table 3a-iv and the noninterference pair among them; the OG-06 fixture, failing today, passes |
| F2 | `evidence`, `coverage`, the manifest | T15, T4, T8a | OG-08, OG-19, OG-20 (stable half **(c)**), OG-24, OG-25, OG-31, OG-35, OG-60, OG-61 | Manifest vectors agree in four implementations; a fixed directory's lens carries the vector's identity. OG-60: the two-store pair under a withholding policy gives one lens. OG-61: a summary and a rendering of a `whole` listing read each carry the claim's coordinates, a non-zero `unvalidated` included, checked by fixture and not by reading |
| F3 | Reported outcome and assessment | T4, T8c | OG-15 (reduced; verification half **(c)**), OG-36, OG-59, OG-63 | A fixture for every row of Tables 3b-ii and 3b-iii and for each listed mixed case passes in both readers; no fixture finds `reported` rewritten |
| F4 | `authority`, `window.axis` | T4, T8b | OG-09, OG-23, OG-44, OG-51; reduced OG-38; OG-07 **(c)**, OG-22 **(c)**, OG-39 to OG-43 **(c)** | Recorded filesystem calls show nothing opened outside the configured sources; every lens names its axis. OG-51: each of the three refusals, at each entry point of T8b's inventory and from the installed command, with no list, open or probe recorded before it |
| F5 | `cache.hit.receipt_id`, receipt identity | T15, T5 | OG-14, OG-16, OG-24, OG-45, OG-57; OG-26 **(c)** | Receipt vectors agree in four implementations; a tampered file's identity differs; no shipped component serves |
| F6 | `history.transform.losses` | T15, T6 | OG-03, OG-12; OG-27 **(c)**, OG-34 **(c)** | A projected copy is never ruled eligible as an original; each form of `losses` validates |
| F7 | §1.3 | T3 | OG-09, OG-30 | The diff; no reader function orders two runs by `t` to state a relation |
| F8 | The Law | T3, T16 | OG-49, and every case | The diff; T16's report |
| F9 | Reuse; `inv` restricted | T3, T5, T8c, T8d | OG-04, OG-16 | The name inventory; the writer refuses `inv` for an unbound input |
| F10 | §9, §1.2a, §10, related work | T3 | OG-49 | The diff; a reviewer confirms questions 3 and 4 are answered by existing text |
| F11 | `from`, `origin`, `triggered_by` | T7, T10, T12 | OG-01, OG-02, OG-17, OG-18, OG-30, OG-50, OG-55 | Fixtures pass; the stale-environment test passes |
| F12 | `loss.by` | T4, T8a | OG-06, OG-21, OG-46 | One fixture for each row of the defect table |
| F13 | `inv_derivation`; completeness | T7, T8c, T8d, T17 | OG-13, OG-33, OG-37 | T17's per-package table: each shipped writer carries the name of the derivation it uses, or, for a package the owner approved shipping without its adapter, is shown to emit no `inv`; no fold across derivations |
| F14 | `receipt.outputs` | T10 | OG-05, OG-18, OG-33, OG-47 | A failing run's recorded write; an absent record read as unknown |
| F15 | `receipt.retention` | T15, T11a to T11f | OG-10, OG-11, OG-29, OG-53, OG-56, OG-62, OG-64; OG-48 (the writer's channels; the reader's half **(c)**), OG-52 **(c)** | A named test for each of the eleven invariants, with a stop injected after every write, rename and removal; or no destructive call where disabled. OG-64: the unknown-`persisted` fixture, and T16's inventory of shipped retention wording |
| F16 | Support and refusal, extension handling, independent conformance | T9, T13, T17, T14, T16 | OG-28, OG-32, OG-49 | T14's report over every implementation; the gate refusing without it |

_Table 3. The traceability matrix. Every case from OG-01 to OG-64 appears in at least one row except OG-54, which gates adopting a generated encoder after the release (A5), not the freeze._

What the matrix shows that the gate text does not:

- **F4 cannot be shown in full before the freeze.** The first release ships one policy, `local-user`, which excludes nothing. The noninterference cases need a policy that excludes something. The gate can show that a read opens nothing outside its sources, and no more. The schema members are frozen on that evidence.
- **F5's serving obligations have nothing to bind.** No component serves. The gate shows the identity contract and the absence of a serving path.
- **F8 and F10 are closed by review of text**, not by a test. The matrix says so and does not dress it as a fixture.

## What follows the first release

Full causal traversal and slicing (the rest of #440); the Wesley CLI, in the order the owner ruled (A6): Parley-vous releases, the CLI pins the published contract, the command's contract is declared and checked against the Rust parser, a Rust parser target is built, and the hand-written parser is replaced after behavioural parity including refusals and exit statuses; a generated identity encoder, adopted on OG-54; capsules (#438) and attestation (#442), each using the identities T15 defines; a policy that excludes evidence, with OG-07, OG-22, OG-38 to OG-43 and OG-48 as its gate; reproducible observation; a snapshot mechanism that lets `stable` be asserted; the capability declaration's format; a keyed identity domain; alternatives.

## Limits

- No task was checked against its issue's current Test Plan section; T1 does that before anything is amended. Table 2b was made from each issue's frontmatter, state and title on 2026-12-09, not from a reading of every body.
- The sizes are estimates. T10, T7 and the T11 tasks each contain a design question that could double them. The 12 hours moved from T2 to the tasks that write fixtures were divided by judgment.
- The DAG has not been compiled by `taskalisk plan`, because nothing is filed. The longest path was added up by hand.
- The division of T11 into six tasks and of the old T2 into a scaffold and per-task fixtures is this reconciliation's. The final design review asked for both and its proposed structure for T11 did not reach this repository.
- The three run-time lock keys of Table 2a are proposals. No task has yet been run under them, and whether T8c and T12 are separable in the reader is not established.
- The plan takes #243 and #218 as prerequisites of the release because the live graph does. This plan does not estimate what they, #226, #313 and #436 still need.
