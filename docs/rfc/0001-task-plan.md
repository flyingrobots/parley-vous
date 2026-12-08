# RFC 0001: task plan and traceability

Status: **draft for the owner's review**, 2026-12-08, **amended for the rulings of rounds 2, 3 and 3.5, the third review round and the contract closure rulings** (P3: the owner approves the exact drafts before anything is filed). **Nothing here is filed, and no existing issue has been edited.** This is deliverables 5 and 6 of the reconciliation assignment: the original plan (T0 to T14, commit `66840e90`) reconciled against the amended gate F1 to F16 of [RFC 0001](0001-observer-geometry-compatibility-and-evidence-semantics.md), each task with its dependencies, acceptance criteria and required evidence, and a matrix from each gate row to its tasks, cases and evidence.

The plan assumes the owner ratifies [ADR 0010](../adr/0010-observer-geometry-compatibility.md). Every choice returned to the owner has been ruled, the last of them (V1, V2) in the [contract closure rulings](0001-decisions.md#contract-closure-rulings) of 2026-12-08. One reading of V1 is with the owner for confirmation ([W1](0001-decisions.md#one-reading-returned-after-the-closure-review)); T8b's built-in-discovery fixture rests on it. Nothing in this plan is filed or started.

## Contents

- [What changed from the original plan](#what-changed-from-the-original-plan)
- [Order](#order)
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
| T2 Sixteen negative fixtures | T2, sixty-four cases, split into gate and capability sets | OG-17 to OG-34 from the Editor's edition; OG-35 to OG-49 from the reviews; OG-50 to OG-57 from round 2; OG-58 to OG-64 from round 3 |
| T3 Spec text | T3, plus the extension table and the trace table | F16; reviews |
| T4 Lens and query SDL | T4, plus `loss.by`, `coverage.basis`, the decision table | F12; `loss.by` was in T4 already but not gated on a ledger contract |
| T5 Receipt identity and `cache.hit` | Split: **T15** identity contracts and vectors; T5 `cache.hit` and the ruling's rename | The manifest depends on the receipt and artifact contracts, and the lens depends on the manifest |
| T6 `history.transform.losses` | T6, reshaped to what an opening line can state | The message is written before the lines it projects |
| T7 Reserve four names in prose | **Replaced.** T7 is now the actual optional members | D4; F11: a name reserved in prose is not a compatible addition |
| T8 Core reader and writer | Split into T8a to T8d | It was marked "to be split" |
| T9 Doctor | T9, a claim model in place of one field per dimension | Codex finding 14 |
| T10 `receipt.outputs` | T10, moved **before** the gate | F14 |
| T11 `receipt.retention` | T11, moved **before** the gate, and widened to the three writers | F15; retention already ships in every writer |
| T12 `from` and `cause` | The members moved to T7; T12 is the reader's resolution, before the gate in its minimal form | D4; F11 |
| T13 Capability declaration | T13, narrowed to what the first release must say; the declaration format follows | RFC §5 |
| T14 Cross-implementation run | T14, moved before the gate, producing the release evidence | F16 |
| None | **T16** release evidence bound to the candidate | Codex finding 17 |

_Table 1. Every task of the original plan and what became of it. T15 and T16 are new._

No competing issue is proposed where one exists: the last column of Table 2 names the issue each task would amend.

## Order

```mermaid
flowchart TD
  T0["T0 Owner ratifies ADR 0010"]
  T1["T1 Reconcile issues, PRs and earlier ADRs"]
  T2["T2 Fixtures, gate set"]
  T3["T3 Spec text"]
  T15["T15 Identity contracts and vectors"]
  T4["T4 Lens and query"]
  T5["T5 cache.hit and the eligibility ruling"]
  T6["T6 history.transform losses"]
  T10["T10 receipt.outputs"]
  T7["T7 from, origin, triggered_by"]
  T11["T11 receipt.retention, all writers"]
  T8a["T8a Reader: coverage, loss, evidence"]
  T8b["T8b Reader: authority before acquisition"]
  T8c["T8c Reader: outcomes and fold keys"]
  T8d["T8d Writer: inv_derivation and completeness"]
  T12["T12 Reader: resolving from and triggered_by"]
  T9["T9 Doctor claim model"]
  T13["T13 Extension and capability text"]
  T14["T14 Corpus run on every implementation"]
  T16["T16 Release evidence bound to the candidate"]
  T17["T17 Integration and applicability matrix"]
  G{"Gate: schemas may freeze, PR 363"}
  T0 --> T1 --> T2
  T1 --> T3
  T1 --> T15
  T2 --> T4 & T5 & T6 & T10 & T11
  T3 --> T4 & T13 & T9
  T15 --> T4 & T5 & T6 & T11
  T10 --> T7
  T4 --> T8b --> T8a
  T4 --> T8c
  T5 --> T8c
  T7 --> T8d & T12
  T10 --> T8d
  T8c & T12 --> T9
  T8a & T8b & T8c & T8d & T12 & T6 & T11 & T9 & T13 --> T17 --> T14 --> T16 --> G
```

_Figure 1. The proposed order. Every edge is a prerequisite. `from` depends on output slots (T10 before T7); the lens depends on the manifest, and the manifest on the receipt and artifact identities (T15 before T4); retention subjects are commitments (T15 before T11)._

## Tasks

Sizes are first-pass estimates in hours and exclude review rounds. They are guesses made before any of the work, and the larger ones will be wrong.

| Id | Task | Kind | Blocked by | Size | Amends | Gate rows | Needs choice |
| --- | --- | --- | --- | --- | --- | --- | --- |
| T0 | Ratify ADR 0010 | Decision | None | 2 | New | All | None (U1 to U5 ruled) |
| T1 | Re-scope #437 and #513; dated amendment notes on PRs #414, #415, #417; hold note on #224 and PR #363 | Task | T0 | 3 | #437, #513, #224 | None | None |
| T2 | Hand-written fixtures for the gate set of cases, each failing or shown already passing | Task | T1 | 16 | #226 | All | None |
| T3 | Spec: the Law and the substitution rule (§1.2a), Tables 0, 0a and 0b, §1.3, reuse, §9, §10, the related-work note | Task | T1 | 8 | #437, #513 | F7, F8, F9, F10 | None (B3 ruled; Table 0a as the owner approves it) |
| T15 | Identity: the framing test, the three domains, the manifest encoding, `EvidenceManifest` in the SDL as a non-message type, the reference encoder in the Rust core, vectors and the hand-built oracle in `conformance/identity/` | Task | T1 | 12 | New | F2, F5, F6 | None (A4, A5 ruled; exact rules as the owner approves them) |
| T4 | SDL: lens and query (`evidence`, `coverage`, `validation`, `loss`, `reported` and `assessment`, `authority` with `narrowing`, `window.axis`); the hand-built decision-table corpus for Table 3a; regenerate; re-sync | Task | T2, T3, T15 | 15 | #513 | F1, F2, F3, F4, F12 | None (U2 to U4, R1 ruled) |
| T5 | SDL: `cache.hit`; rename the eligibility ruling in the reader's public names; spec text on identification and verification | Task | T2, T15 | 6 | New | F5, F9 | None (B6 ruled) |
| T6 | SDL: `history.transform.losses`; §8 projection text | Task | T2, T15 | 4 | #437 | F6 | None |
| T10 | New message `parley-vous.receipt.outputs`; run-unique slots; writer emission on success and on handled failure | Task | T2 | 10 | New | F14 | None (A3 ruled) |
| T7 | SDL: `from`, `origin`, `triggered_by`, `inv_derivation`, completeness; transport of `triggered_by` to a child | Task | T10 | 10 | #440 | F11, F13 | None (A1, A3 ruled) |
| T11 | New message `parley-vous.receipt.retention`; the core's pass in six steps; the recovery anchor as a versioned internal type; the eleven invariants under injected interruption; outcomes by part; legacy writers delegate, show equivalence, or stop deleting | Task | T2, T15 | 28 | #435, #243, #218 | F15 | None (U1, U5 ruled) |
| T8a | Reader: load defects reach `loss.by` by Table 3; coverage by Table 3a; the manifest built with source keys over the admitted sources T8b fixes | Task | T4, T8b | 12 | #223 | F1, F2, F12 | None |
| T8b | Reader and command: sources fixed by the policy before any listing; the open-nothing-outside test; no default authority at any released entry point, with the three typed refusals | Task | T4 | 10 | #223 | F4 | None (U2, V1 ruled) |
| T8c | Reader: reported outcome and assessment by Table 3b, with `support` and the uninterpreted-record row; the sentence for spec §3.3; the human rendering of coverage; fold and ruling keyed on `(inv_derivation, inv)` | Task | T4, T5 | 12 | #223 | F3, F9, F13 | None (U3 ruled) |
| T8d | Writer: `inv_derivation`; refuses `inv` for an unbound input; completeness claims | Task | T7, T10 | 8 | #222 | F13 | None |
| T12 | Reader: `from` and `triggered_by` resolved by Table 1b of the contracts file; no edge from a digest | Task | T7 | 8 | #440 | F11 | None |
| T9 | Doctor: verdict names the claim, inputs, checked and skipped obligations; reports an `end` that disagrees with the captured exit status | Task | T3, T8c, T12 | 6 | #436 | F16 | None |
| T13 | Spec: how a reader treats what it cannot fully read; no capability advertised in the first release | Task | T3 | 3 | #437 | F16 | None |
| T14 | Run the gate set against the Rust, TypeScript and Python packages and the bash corpus, by the applicability matrix of T17 | Task | T17 | 8 | #226, #313 | F16 | None |
| T17 | Integration: the case-by-artifact applicability matrix; every package built from one commit; every task's output joined | Task | T6, T8a, T8b, T8c, T8d, T9, T11, T12, T13 | 4 | #226 | F16 | None |
| T16 | The release evidence report; the release gate refuses without it, and reruns after the freeze commit and before publication | Task | T14 | 8 | #224 | All | None |

_Table 2. The proposed tasks, amended through round 3.5. The gated set is about 193 hours before review, against 187 after round 3, 176 after round 2, 160 in round 1 and 57 in the original plan. Round 3 added 11: the decision-table corpus and `validation` (T4, 3), the recovery anchor, recovery and part outcomes (T11, 6), and the uninterpreted-record row, `support` and the rendering (T8c, 2). Round 3.5 and the third review added 6: the invariant tests in every anchor order (T11, 4) and the entry-point inventory (T8b, 2). Round 2 added the manifest's SDL declaration and the core's reference encoder (T15), the second outcome member (T4, T8c) and the ordered retention pass (T11)._

## Acceptance criteria

Each task is done when every line below holds and the named evidence exists. "A fixture" means a hand-written file under `conformance/`, not generated from the SDL.

**T1.**

- #437's body states that the release-critical parts of §8 and §9 now precede the first release, with a link to ADR 0010, and lists the tasks that carry them.
- #513's body lists the terminology changes of RFC 0001 Table 0.
- A dated amendment note, the text in ADR 0010, is proposed on each of PRs #414, #415 and #417. The earlier rulings are not edited.
- #224 and PR #363 each carry a note that the freeze waits for T16.
- Evidence: links to each edit.

**T2.**

- One fixture for every case marked "gate" in Table 3, with the expected observable result written in the fixture.
- Each fixture either fails on `origin/main` or carries a note that it already passes, with the run that shows it.
- The unreadable-receipt fixture (OG-06) fails on `origin/main` in both the TypeScript and Rust readers.
- Evidence: the test run at the commit that adds them.

**T3.**

- §1.2a holds the Law as ratified. §1.3 says `seq` orders records within a run and `t` orders nothing across runs. §2.3, §5.3 and §5.4 say "reuse". §9 names asker, principal, view, budget, authority, evidence and scope apart. §10 questions 3 and 4 are closed with a reference to where each is answered.
- The related-work note defers Kairos and holds Table 0.
- `bun run check` passes. No schema version moves.
- Evidence: the diff; a reviewer's confirmation that questions 3 and 4 are answered by text that exists.

**T15.**

- The spec states the framing test, the three domains and the manifest encoding, with no rule left to "as the reference implementation does".
- `conformance/identity/` holds the vectors of the contracts file, plus: a control character, a quote and an unpaired surrogate in a manifest string; a duplicate entry; equal bytes in two sources; receipts swapped between sources; one relative name in two sources; a projected copy; conflicting entries for one unit; a unit name that is not UTF-8; and, for every file of OG-45, its identity eligibility, digest, structural validity and reuse eligibility. V3 to V5 are rebuilt for the round 2 membership.
- The Rust core, the TypeScript package, the Python package and a bash script using only `printf` and `shasum` produce every value. Each builds the manifest bytes itself. The bash script is the hand-built oracle and stays in the corpus after any generated encoder is adopted.
- `EvidenceManifest` is in `spec/parley-vous.graphql` as a type with no `@parley_vous_message`; `bun run generate` and `generate:check` pass with it. If the pinned generator refuses the declaration, the task stops and the owner decides what follows; the task is not closed on a refusal (Codex, round 2).
- The reference encoder is in the Rust core. No generated encoder is adopted in this task. Adopting a generated encoder is a separate, later gate, OG-54: it gives every vector, and no vector changes. The bash oracle is rebuilt by someone other than the author of the other three constructions.
- Evidence: four test runs at one commit; the generator's output or its refusal.

**T4.**

- The SDL holds the members of the contracts file's lens and query tables, each classed closed or reserved-open with its fallback written in the description. The query carries `RequestedAuthority`; `narrowing` is on the lens only. `examined: whole` is reachable under `listing` while `stable` is `unknown` (U4). The lens carries `validation.unvalidated`. `not_assessed` is a status. `RequestedAuthority.source` is reserved-open with the known values `named` and `none`. A `LossEntry` requires `count` with `quantity: exact` and nothing else of it in the schema; `count` is at least 1, and a `count` beside `unknown` or on a `not_permitted` entry is refused by a reader check. `ReportedOutcome` carries `unread`, and `codes` may be empty. The decision-table corpus of Tables 3a-i to 3a-v is built by hand from the tables, before either reader is changed, and holds every combination, every row of Table 3a-iv, the noninterference pair, and every consumer fallback of Table 3a-v (OG-58). Each legal-combinations rule the directives cannot state has a reader check and a negative fixture per forbidden member.
- `bun run generate` and `bun run generate:check` pass; each package is re-synced by the documented two-commit procedure.
- A fixture line for each row of the decision table validates, and a line with `none_in_scope` beside a non-empty `loss.by` does not.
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

- The message exists as a 1.0.0 draft.
- The core's pass follows the six steps of the contracts file in order: lock, intended record written through, transition, look, observed record written through, unlock. The lock file is the recovery anchor, an internal versioned type (Table 5e) with a decoder and a validator; its encoding, and whether its codec is generated, are decided here. It is written whole before anything else and never rewritten. The intended record carries the anchor's `pass` token and states `persisted: written`, which claims process-crash consistency and nothing more (Table 5c). A failed, partial or uncertain write of the anchor or append at step 2 stops the pass with no change and status `4`. A fixture with a `persisted` value no reader knows stays valid and is read as `unknown` (OG-64). The `observed` record precedes releasing the lock.
- A fault injected at each step leaves a state the next pass recovers or reports, with an `observed` record naming the earlier intention and `unknown` for what it cannot settle. A state with no intended record is never reported as a witnessed removal.
- The lookup covers every name the custody holds for a subject, quarantine names included. Outcomes are observed part by part (Table 5b), and a bundle whose receipt is gone and whose sidecars remain is `observed_present` (OG-62). Parts are found by one listing of the custody directory for the quarantine-name patterns, history quarantine names included; a part whose copies differ is `unknown` (Table 5b-i).
- Each of the eleven invariants of the contracts file has a named test, and no destructive retention ships while one fails. The reference procedure is not the criterion: an implementation that meets the invariants another way passes. The tests inject a stop after every write, rename and removal of the pass and of recovery, repeat recovery, and take the anchors in every order. They include: two abandoned anchors where one pass settled the other's intent (at most one settlement, in either order); an anchor that does not decode, an unknown anchor version, and a named receipt that is missing, unreadable or malformed (each an obstruction: nothing retired, nothing deleted, a typed finding naming the anchor); a held lock of any age (nothing done); a second pass by one run over one custody (the `pass` token finds the right intent); a history pass whose receipt an ordinary receipts pass would otherwise select (not a subject, in any custody); a counts-only intent interrupted (settled with every subject `unknown`, never an exact outcome); and a legacy lock (handled as today, with `unknown` custody for what is missing); an anchor removal that fails without a crash (the anchor stays and no later pass settles its intent again); an unreadable anchor in one custody (no destructive change in any custody whose receipts it could name); a readable anchor in one custody that names an unreadable receipt in another (the obstruction holds in both custodies; how a pass in one learns of an anchor in the other, within invariant 10, is decided here); an anchor written in one custody while a pass in another is between checking invariant 7 and deleting (the receipt it names is not deleted); and an intent whose anchor is gone with no settlement held (`unknown` custody, and its receipt is not protected). Recovery changes no subject. The test records every file opened and shows that recovery opens only receipts that anchors name (OG-56). A pass that deletes or restores what an interrupted pass left writes its own intended record first.
- History-segment retention takes the lock and writes the same records with `kind: segment`. No retention record, counts-only included, is written to a channel on which one of its subjects could not be disclosed (OG-48).
- The TypeScript and Python writers call the core, or pass the same fixtures on their own, or perform no deletion; in the last case a test asserts no destructive filesystem call.
- Evidence: fixtures for OG-10, OG-11, OG-29, OG-53, OG-56, OG-62 and OG-64, with a fault injected at each step of the pass and of recovery.

**T8a.**

- Every row of Table 3 of the contracts file produces its disposition, the no-entry row included. Every row of Table 3a holds. The manifest's entries name their source key and unit.
- The OG-06 fixture passes in both readers. An empty authorized scope and a scope that could not be listed give different lenses (OG-19).
- The lens states `stable: unknown` and `basis: listing`.
- Both readers give the stated values for every fixture of the Table 3a decision-table corpus (OG-58). `validation.unvalidated` counts each `(run, seq)` once however many copies were acquired, is written only by a validating read, and at `0` is rendered nowhere as conformance. A drill-down's `over_budget`, `run_not_found` and `seq_not_found` each give their Table 3 disposition and never `whole`, other than an id of a run withheld under V2, which gets the marker only. Under a policy that permits disclosure a reader writes `identified` or `unidentified` by fact, and one that builds no manifest writes `unidentified`; under a policy that withholds it writes `withheld` in both cases, with two stores that differ only in whether a manifest could be built giving the same lens (OG-60). The noninterference pair of Table 3a-iv passes: two stores that differ only in facts the policy forbids disclosing give the same ledger. A reader's output tells a member the source did not state from one it stated in a vocabulary the reader does not know, and writes neither as the source's `unknown` (OG-59).
- Evidence: the fixture runs; the manifest identity of a fixed directory equals the vector.

**T8b.**

- The set of sources is fixed from the policy and configuration before the first listing.
- Over the in-memory filesystem, with every list and open recorded, a read opens nothing outside those sources, and two stores that differ only outside them give byte-identical output but for the read's own `run` and `t`.
- Neither the library nor the command has a default authority. A read that names no policy, names one the reader does not implement, or names one whose authority context or source selection the host does not establish is refused with its typed refusal (`authority.policy_required`, `authority.policy_unsupported`, `authority.policy_not_applicable`, checked in that order) before anything is listed, opened or probed, shown by the recorded filesystem calls (OG-51). None of the three depends on anything in a source. No code path reads a policy from the environment.
- The boundary is an inventory, made in this task, of every released entry point that lists, opens or probes a source: in TypeScript today `queryReceipts`, `openRecords`, `loadReceipts`, `readReceiptFile`, `readHistorySegment`, `readFileLines` and receipt-location discovery, with the Rust and command equivalents. Each either takes the authority and refuses without it, or leaves the released surface. The OG-51 fixture runs the three refusals against each.
- The reading command is itself a run, and today the writer runs retention before the handler (`write/tool.ts`), which lists the receipt directory. The authority check comes before the run starts, or the run's own writer-side retention is deferred until after it: no list, open or probe of a source precedes a refusal, the run's own bookkeeping included, and the recording says which calls are the writer's.
- `local-user` applies only where the host establishes the authority context independently of the request, and the sources come from a permitted selection mechanism within it: a caller's argument, a configuration the host trusts, or an environment variable that configuration enables (V1). Fixtures for the third refusal: a path from a caller the host does not trust; an inherited environment variable with no enabling configuration; built-in discovery (the working directory, `XDG_STATE_HOME`, the home directory) with no source argument and no enabling configuration; and the same variable and the same discovery enabled, which are admitted. This task states what the shipped command, which is its own host, checks to establish the local user's context, with a fixture in which the check passes and one in which it fails and the read is refused; launching it is not that check (U2). The configuration's format, the checks that make it trusted, and the argument syntax are decided here. No shipped text describes `local-user` as multi-tenant authorization (T16's inventory). How a refusal is carried (a thrown error, an exit status, a line) is decided here and is not protocol.
- Evidence: the recorded calls of both runs; the fixture for OG-51.

**T8c.**

- Tables 3b-ii and 3b-iii hold, row by row, in both readers, and a fixture exists for every row and for each mixed case the contracts file lists: a conflict beside an unread terminal stays a conflict; a usable `end` beside an unread terminal is transcribed and named `unread`; an `end` with an invalid status, its copies agreeing, is `end_unusable` and not `not_interpreted`; copies of one record that disagree are not interpreted, decided first; terminals that conflict with no usable numeric status give `conflicting` with empty `codes`; an `end` of `2` or `4` is `failed` whatever the error records are. The error-without-terminal row gives `none_in_window` with `failed`, and `support` names the error record, or under a policy that forbids disclosing it the assessment is `not_established` with `support_withheld` (OG-63). `support` is a sufficient witness for the assessment, not every related record, and where it may not be disclosed a `succeeded` or `failed` becomes `not_established` with `support_withheld`, while a row that is already `not_established` keeps its own reason with the witness left out. A terminal or error record the reader could not interpret is never read as absent (OG-59). The approved text for spec §3.3, which replaces its "did not finalise" sentence, is applied with the gated specification revision (T3), not alone. Under a policy that withholds a class of runs' terminal references no `runs[]` entry is written for any run of the class, and two histories that differ only in whether such a run has a terminal record give the same lens (V2); the lens under such a policy carries the fixed marker of Table 3a-iv row 4 with unit `run` and never reads `whole` with `none_in_scope`; no view counts or ranks a withheld run. The V2 fixtures are pairs that give one lens: with and without a terminal record; with and without a non-terminal unvalidated record; with records that would and would not cross the budget; an id asked for by drill-down, held and missing; a receipt of the run present but unreadable, and absent; and an id whose run is not held, showing that the class is decided without the evidence. The fixture for `support_withheld` states that it discloses that a witness exists. The human rendering of a `whole` read under `listing` says that all enumerated records were examined and that a stable snapshot was not established (OG-61). Only protocol records by `_schema.id` count; a tool's own `error` or `end` counts for nothing in both readers (today the TypeScript ranking tests the event token, and the Rust identity rule falls back to it). `reported` is never rewritten to match `assessment`; a conflict names no winning copy.
- The fold's equality uses `reported` and `assessment` without `source`, `unread` and `support`. A view that ranks or counts runs by outcome uses `assessment`, and shows `reported` beside it; no view ranks on `reported.code` alone.
- Two runs with equal `inv` strings under different derivations do not fold (OG-37).
- Evidence: fixtures for OG-15, OG-36 and OG-37.

**T8d.**

- The core names its derivation; each legacy writer names its own or emits no `inv`.
- The writer's interface refuses `inv` when told an input is unbound (OG-04).
- Evidence: the fixture; the three derivation names in the changelog.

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
- Every package is built from one commit; the outputs of T6, T8a, T8b, T8c, T8d, T9, T11, T12 and T13 are present together at that commit. The matrix is run against the installed command and the installed packages, not the source tree, so OG-51's refusals are shown at every released entry point.
- Evidence: the matrix; the build of all packages at one commit.

**T16.**

- The report names the commit, the schema and fixture revisions, the toolchain, the digest of every artifact tested, each result, each limitation and each review finding with its disposition.
- `bun run release-gate` refuses a candidate whose report is absent, is for another commit or other artifact digests, lacks a result for an applicable cell of T17's matrix, holds a failing gate case, or lists a material review finding without a disposition.
- The corpus and the gate run again after the commit that freezes the schemas and before publication, on the artifacts to be published.
- OG-49 is checked by a named reviewer against an inventory of every shipped README, package description and `--help`: no shipped text claims more than Table 0. The same inventory lists every shipped sentence about retention, and none calls it durable or power-loss-safe without the U1 qualification (OG-64). It also lists every shipped sentence about `local-user`, and none describes it as multi-tenant authorization (V1).
- Every gate command in the report is recorded with the exit status of the checker itself. A status taken through a pipe, or from a later command in the same line, is not evidence: on 2026-12-08 commit `c50f2ed1` of this branch was pushed with `bun run check` failing, because the status read was that of `tail` ([reconciliation](0001-reconciliation.md#third-review-round)).
- Evidence: the gate refusing a candidate with one case made to fail, and one with an undisposed finding.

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
| F13 | `inv_derivation`; completeness | T7, T8c, T8d | OG-13, OG-33, OG-37 | Three derivation names; no fold across derivations |
| F14 | `receipt.outputs` | T10 | OG-05, OG-18, OG-33, OG-47 | A failing run's recorded write; an absent record read as unknown |
| F15 | `receipt.retention` | T15, T11 | OG-10, OG-11, OG-29, OG-53, OG-56, OG-62, OG-64; OG-48 (the writer's channels; the reader's half **(c)**), OG-52 **(c)** | A named test for each of the eleven invariants, with a stop injected after every write, rename and removal; or no destructive call where disabled. OG-64: the unknown-`persisted` fixture, and T16's inventory of shipped retention wording |
| F16 | Support and refusal, extension handling, independent conformance | T9, T13, T17, T14, T16 | OG-28, OG-32, OG-49 | T14's report over every implementation; the gate refusing without it |

_Table 3. The traceability matrix. Every case from OG-01 to OG-64 appears in at least one row except OG-54, which gates adopting a generated encoder after the release (A5), not the freeze._

What the matrix shows that the gate text does not:

- **F4 cannot be shown in full before the freeze.** The first release ships one policy, `local-user`, which excludes nothing. The noninterference cases need a policy that excludes something. The gate can show that a read opens nothing outside its sources, and no more. The schema members are frozen on that evidence.
- **F5's serving obligations have nothing to bind.** No component serves. The gate shows the identity contract and the absence of a serving path.
- **F8 and F10 are closed by review of text**, not by a test. The matrix says so and does not dress it as a fixture.

## What follows the first release

Full causal traversal and slicing (the rest of #440); the Wesley CLI, in the order the owner ruled (A6): Parley-vous releases, the CLI pins the published contract, the command's contract is declared and checked against the Rust parser, a Rust parser target is built, and the hand-written parser is replaced after behavioural parity including refusals and exit statuses; a generated identity encoder, adopted on OG-54; capsules (#438) and attestation (#442), each using the identities T15 defines; a policy that excludes evidence, with OG-07, OG-22, OG-38 to OG-43 and OG-48 as its gate; reproducible observation; a snapshot mechanism that lets `stable` be asserted; the capability declaration's format; a keyed identity domain; alternatives.

## Limits

- No task was checked against its issue's current Test Plan section; T1 does that before anything is amended.
- The sizes are estimates. T10, T11 and T7 each contain a design question that could double them.
- The DAG has not been compiled by `taskalisk plan`, because nothing is filed.
- The plan assumes the legacy TypeScript and Python writers become thin over the core before the release (#243, #218). If they do not, T11 and T8d apply to each of them separately.
