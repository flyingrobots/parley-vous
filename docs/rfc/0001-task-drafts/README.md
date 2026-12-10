# RFC 0001: draft issue bodies, redrafted on the owner's rulings

Status: **second drafts, 2026-12-09. Nothing here is approved, and nothing is filed.** The owner did not approve the first drafts (commit `a6309b2f`) as written and ruled on them. This directory is the one bounded redrafting pass those rulings asked for: thirty-nine task bodies and one workstream body, for the owner to approve before anything is written to GitHub (P3). No issue was created, edited or commented on. No file outside this directory was changed, so the [task plan](../0001-task-plan.md) and [Table T1-2](../0001-t1-live-issue-reconciliation.md#task-identities) still describe the unsplit set of twenty-five; where they and these drafts differ, that is listed under [Concerns](#10-concerns-for-the-owner). T0 is not drafted, because the owner ruled it is not filed.

## Contents

- [How to read a draft](#how-to-read-a-draft)
- [The rulings applied](#the-rulings-applied)
- [1. Index](#1-index)
- [2. The logical DAG](#2-the-logical-dag)
- [3. Where each original obligation went](#3-where-each-original-obligation-went)
- [4. Fixture ownership](#4-fixture-ownership)
- [5. Acceptance traceability](#5-acceptance-traceability)
- [6. Resource requirements](#6-resource-requirements)
- [7. Revised estimates](#7-revised-estimates)
- [8. Checks performed](#8-checks-performed)
- [9. Taskalisk validation](#9-taskalisk-validation)
- [10. Concerns for the owner](#10-concerns-for-the-owner)

## How to read a draft

Each file opens with the draft's id and proposed title, then the proposed labels, then a rule; everything below the rule is the exact issue body, from the canonical template of its `.type`. Three things in a body are placeholders until filing:

- `.id: flyingrobots/parley-vous#NEW` takes the number GitHub assigns.
- `flyingrobots/parley-vous#NEW-T8a1` in `.blocked_by`, in `.children` or in prose stands for the issue that draft will become.
- An existing issue is written with its real number.

No body declares `.holds` or `.meters`. Labels are the first drafts' proposals, kept as ruled: `lane:inbox` with `type:enhancement` for a feature, `lane:inbox` with `type:task` for a task, and `documentation` added on T1, T3a, T3b and T13.

## The rulings applied

Each is quoted where it is applied: here, in the tables of section 3, and in the Background of the draft it changed.

**The test.** "One outcome does not mean one file, one artifact, one acceptance criterion or one test." The test is whether part of the task can be completed, reviewed and accepted independently of the rest without leaving the stated outcome misleadingly satisfied. "Optimize for independently verifiable progress, not the number of issues created." Nothing is split beyond the nine tasks the owner named.

**Kept as one task:** T1, T2, T6, T11b, T11e, T11f, T9; T17 (narrowed) and T16 (corrected). T11a, T11c, T11d, T8d, T12, T13 and T14 keep their boundaries and take the corrections.

**Split, along the owner's boundaries:**

| Original | Parts | The owner's boundary |
| --- | --- | --- |
| T3 | T3a, T3b | "(a) normative specification alignment; (b) related-work corrections including all five #513 obligations" |
| T15 | T15a, T15b, T15c | "(a) normative identity encoding and independent vectors; (b) manifest SDL type; (c) conforming Rust identity implementation" |
| T4 | T4a, T4b, T4c | "(a) lens/query wire contracts; (b) independent decision-table corpus; (c) explicitly assigned enforcement of constraints the generator cannot express" |
| T5 | T5a, T5b | "(a) typed `cache.hit` contract; (b) public reader eligibility terminology migration" |
| T10 | T10a, T10b | "(a) output message schema; (b) writer emission and occurrence-slot behavior" |
| T7 | T7a, T7b | "(a) provenance and invocation wire vocabulary; (b) `triggered_by` transport and emission" |
| T8a | T8a1, T8a2 | "(a) load-defect, coverage, validation and loss accounting; (b) manifest construction" |
| T8b | T8b1, T8b2 | "(a) effective authority-context establishment; (b) enforcement before acquisition at released entry points" |
| T8c | T8c1, T8c2, T8c3, T8c4 | "(a) outcome interpretation and support; (b) withheld-run behavior; (c) fold/ranking semantics; (d) coverage rendering" |

_Table D-0. The nine splits. The parts are decomposition boundaries and add no protocol requirement._

**Dependencies.** "Do not blindly copy every original prerequisite to every child. Each dependency should identify the actual result the downstream task requires." Each part's Prerequisites section says which result it needs and which sibling it does not. Section 2 lists the edges, and section 10 lists every edge that differs from the plan's.

**One rule, one place.** "Do not duplicate rules across workstreams. In particular, the withheld-run admission boundary must have one shared implementation contract, with end-to-end tests covering its effects." T8c2 holds all of contracts Table 3d, including the rows the plan put under T8a.

**Implementation choices.** "Implementation choices within an established contract are not automatically separate owner decisions. Use a bounded spike where a genuine feasibility question prevents a reliable implementation plan. Return any proposed change to governing semantics." The choices the plan marks "decided here" stay inside T11b, T11e, T8b1 and T8b2. No spike is drafted. No change to governing semantics is made; the questions that might need one are in section 10.

**The seven corrections** are mapped in [Table D-10](#the-seven-required-corrections).

### The acceptance line proposed for #224

Correction 1 moves the post-freeze rerun out of T16. This is the exact line proposed for addition to the Acceptance list of flyingrobots/parley-vous#224. It is a proposal only: #224 is not edited, and T1 makes the edit only on the owner's approval of this text.

```markdown
- [ ] The corpus and the gate run again after the commit that freezes the schemas and before publication, on the artifacts to be published, and publication does not proceed unless both pass; each command is recorded with the exit status of the checker itself.
```

The first clause is the plan's criterion for T16, word for word. "Publication does not proceed unless both pass" states what "still mandatory" means for a release workflow. The last clause is T16's own exit-status criterion, carried with the run it applies to.

## 1. Index

| Id | Title | `.type` | Blocked by | Hours | Container | File |
| --- | --- | --- | --- | --- | --- | --- |
| T1 | Reconcile the live issues with the RFC 0001 task plan | task | none | 3 | None | [T1.md](T1.md) |
| T2 | The conformance corpus has a layout, a runner and a case index | feature | T1 | 4 | None | [T2.md](T2.md) |
| T3a | The specification states the Law and the RFC 0001 rules of §1.2a, §1.3, §3.3, §9 and §10 | task | T1 | 8 | #437 | [T3a.md](T3a.md) |
| T3b | The related-work note and proposal agree with their Observer Geometry source | task | T1 | 4 | #437 | [T3b.md](T3b.md) |
| T15a | The specification fixes the receipt, artifact and evidence-set identity encodings, with independent vectors | feature | T1 | 7 | None | [T15a.md](T15a.md) |
| T15b | `EvidenceManifest` is declared in the SDL as a type that is not a message | feature | T15a | 2 | None | [T15b.md](T15b.md) |
| T15c | The Rust core computes the three identities and gives every identity vector | feature | T15a | 4 | None | [T15c.md](T15c.md) |
| T4a | The lens and query schemas carry evidence, coverage, validation, loss and authority | feature | T2, T3a, T15b | 8 | None | [T4a.md](T4a.md) |
| T4b | The decision-table corpus for coverage and loss is built by hand from the contracts' tables | feature | T2 | 5 | None | [T4b.md](T4b.md) |
| T4c | Both readers refuse a lens or query that breaks a rule the schema cannot state | feature | T4a | 4 | None | [T4c.md](T4c.md) |
| T5a | `cache.hit` names its receipt by typed identity | feature | T2, T15b | 4 | None | [T5a.md](T5a.md) |
| T5b | The reader's public names call the eligibility ruling reuse | feature | T1 | 3 | None | [T5b.md](T5b.md) |
| T6 | `history.transform.losses` states what an opening line can state | feature | T2, T15a | 5 | #437 | [T6.md](T6.md) |
| T10a | The message `parley-vous.receipt.outputs` exists as a draft | feature | T2 | 4 | #222 | [T10a.md](T10a.md) |
| T10b | The core writer records its outputs under run-unique slots | feature | T10a | 8 | #222 | [T10b.md](T10b.md) |
| T7a | The schemas carry `from`, `origin`, `triggered_by`, `inv_derivation` and the input-footprint claim | feature | T10a | 5 | None | [T7a.md](T7a.md) |
| T7b | The core carries `triggered_by` to a child and no further | feature | T7a | 6 | None | [T7b.md](T7b.md) |
| T11 | Workstream: witnessed retention | container | not applicable; children T11a to T11f | none | Is one | [T11.md](T11.md) |
| T11a | The message `parley-vous.receipt.retention` exists as a draft | feature | T2, T15b | 4 | T11 | [T11a.md](T11a.md) |
| T11b | The recovery anchor is a versioned internal type | feature | T1 | 4 | T11 | [T11b.md](T11b.md) |
| T11c | The core's retention pass runs in six witnessed steps | feature | T11a, T11b | 9 | T11 | [T11c.md](T11c.md) |
| T11d | Retention recovers from an interruption in one custody | feature | T11c | 7 | T11 | [T11d.md](T11d.md) |
| T11e | History-segment retention holds the cross-custody invariants | feature | T11d | 4 | T11 | [T11e.md](T11e.md) |
| T11f | Destructive retention is enabled or disabled per custody on the evidence | task | T11d, T11e | 3 | T11 | [T11f.md](T11f.md) |
| T8b1 | The host establishes the local user's authority context independently of the request | feature | T2 | 4 | #223 | [T8b1.md](T8b1.md) |
| T8b2 | Every released read entry point fixes its sources by policy before any listing | feature | T4a, T8b1 | 8 | #223 | [T8b2.md](T8b2.md) |
| T8a1 | The reader states coverage, validation and loss by the contracts' tables | feature | T4a, T4b, T8b2 | 8 | #223 | [T8a1.md](T8a1.md) |
| T8a2 | The reader builds the evidence manifest over its admitted sources | feature | T4a, T8b2, T15c | 4 | #223 | [T8a2.md](T8a2.md) |
| T8c1 | The reader states reported outcome and assessment separately | feature | T4a | 6 | #223 | [T8c1.md](T8c1.md) |
| T8c3 | The reader folds and rules on the pair of derivation and `inv` | feature | T5b, T7a, T8c1 | 3 | #223 | [T8c3.md](T8c3.md) |
| T8c4 | Every rendering of coverage carries the claim's coordinates | feature | T8a1 | 2 | #223 | [T8c4.md](T8c4.md) |
| T8c2 | A run withheld by policy leaves no trace in any part of the lens | feature | T8a2, T8c3, T8c4 | 5 | #223 | [T8c2.md](T8c2.md) |
| T8d | The writer names its `inv` derivation | feature | T7a | 8 | #222 | [T8d.md](T8d.md) |
| T12 | The reader resolves `from` and `triggered_by` | feature | T7a | 8 | #223 | [T12.md](T12.md) |
| T18 | The readers treat a line they cannot fully read as the extension table gives | feature | T4a, T13 | 4 | #223, proposed | [T18.md](T18.md) |
| T9 | The doctor's verdict names its claim and its obligations | feature | T3a, T8c1, T12, #436 | 6 | None | [T9.md](T9.md) |
| T13 | The specification says how a reader treats what it cannot fully read | task | T3a | 3 | #437 | [T13.md](T13.md) |
| T17 | Every package is integrated at one commit with the corpus whole | task | T3b, T4c, T5a, T6, T7b, T8c2, T8d, T9, T10b, T11f, T18, #243, #218 | 4 | None | [T17.md](T17.md) |
| T14 | The gate set runs against every implementation | task | T17, #226, #313 | 8 | None | [T14.md](T14.md) |
| T16 | The release gate refuses without the release evidence report | feature | T14 | 8 | None | [T16.md](T16.md) |

_Table D-1. Thirty-nine task drafts and one container draft. The superseded files of the first drafts (`T3.md`, `T15.md`, `T4.md`, `T5.md`, `T10.md`, `T7.md`, `T8a.md`, `T8b.md`, `T8c.md`) are removed. T18 is the one task the rulings add (correction 2)._

The owner ruled: "Where a split task was a child of #222, #223 or #437, its parts are the children." So #437's children are T3a, T3b, T6 and T13; #222's gain T10a, T10b and T8d; #223's gain T8a1, T8a2, T8b1, T8b2, T8c1, T8c2, T8c3, T8c4 and T12. T18 is proposed as a child of #223 because it is reader behavior; that placement is new and is the owner's to confirm. No new container is drafted for the parts of T15, T4, T5 or T7: the owner asked that one be considered "only if it groups nothing else already", and a workstream for two or three tasks that are already ordered by their own edges would add an issue and no information.

## 2. The logical DAG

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
  T8c2["T8c2 Withheld-run boundary"]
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
  T1 --> T15a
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

_Figure D-1. The logical order of the drafts and of the eight existing issues that touch them. Every edge is a prerequisite and none stands for a shared file. #224 has thirteen blockers on GitHub; the figure draws only the four the plan names, with the edge from T16 that T1 proposes. #226 and #313 have further blockers outside this plan (#120, #121, #123, #220, #242, #312), which are not drawn. The edge into #435 is the one T1 proposes._

The same edges as a list, prerequisite first. An edge between two existing issues is live today; every other edge is proposed.

| Prerequisite | Tasks that wait for it |
| --- | --- |
| T1 | T2, T3a, T3b, T15a, T5b, T11b |
| T2 | T4a, T4b, T5a, T6, T10a, T11a, T8b1 |
| T3a | T4a, T13, T9 |
| T3b | T17 |
| T15a | T15b, T15c, T6 |
| T15b | T4a, T5a, T11a |
| T15c | T8a2 |
| T4a | T4c, T8b2, T8a1, T8a2, T8c1, T18 |
| T4b | T8a1 |
| T4c | T17 |
| T5a | T17 |
| T5b | T8c3 |
| T6 | T17 |
| T10a | T10b, T7a |
| T10b | T17 |
| T7a | T7b, T8c3, T8d, T12 |
| T7b | T17 |
| T11a | T11c |
| T11b | T11c |
| T11c | T11d |
| T11d | T11e, T11f, #435 |
| T11e | T11f |
| T11f | T17 |
| T8b1 | T8b2 |
| T8b2 | T8a1, T8a2 |
| T8a1 | T8c4 |
| T8a2 | T8c2 |
| T8c1 | T8c3, T9 |
| T8c3 | T8c2 |
| T8c4 | T8c2 |
| T8c2 | T17 |
| T8d | T17 |
| T12 | T9 |
| T13 | T18 |
| T18 | T17 |
| T9 | T17 |
| T17 | T14 |
| T14 | T16 |
| T16 | #224 |
| #554 | #436 |
| #436 | T9, #224 |
| #243 | #218, #226, #313, T17, #224 |
| #218 | #226, #313, T17 |
| #226 | T14, #224 |
| #313 | T14, #224 |

_Table D-2. The edge list: 84 edges over 47 nodes (39 drafts and 8 existing issues). The container T11 has no edge._

## 3. Where each original obligation went

One table for each split task: every criterion and the Evidence line of the plan's [acceptance criteria](../0001-task-plan.md#acceptance-criteria), in the plan's order, with the draft that now holds it. A criterion is quoted by its opening words.

| T3's criterion | Held by |
| --- | --- |
| "§1.2a holds the Law as ratified. §1.3 states C7's rule … §2.3, §5.3 and §5.4 say 'reuse'. §9 names … §10 questions 3 and 4 are closed" | T3a, as five lines |
| "The related-work note defers Kairos and holds Table 0" | T3b |
| "#513's five acceptance checks hold, each checked against the cited source" | T3b, as five lines |
| "`bun run check` passes. No schema version moves" | T3a and T3b, each for its own files |
| Evidence: "the diff" | T3a and T3b, each its own diff |
| Evidence: "a reviewer's confirmation that questions 3 and 4 are answered by text that exists" | T3a |
| Evidence: "for each of #513's five checks, the passage of the source it was checked against" | T3b |
| "The pull request closes #513" | T3b |

_Table D-3. T3. The owner: "#513 is absorbed here and closed by the part that carries its five checks, not re-implemented elsewhere."_

| T15's criterion | Held by |
| --- | --- |
| "The spec states the framing grammar of `receipt-bytes/1` … The grammar names no schema and no schema catalog" | T15a |
| "`conformance/identity/` holds the vectors of the contracts file, plus: …" (every listed vector, and V3 to V5 rebuilt) | T15a, as ten lines |
| "The Rust core, the TypeScript package, the Python package and a bash script using only `printf` and `shasum` produce every value. Each builds the manifest bytes itself" | The three oracles (TypeScript, Python, bash): T15a. The Rust core: T15c |
| "The bash script is the hand-built oracle and stays in the corpus after any generated encoder is adopted" | T15a |
| "`EvidenceManifest` is in `spec/parley-vous.graphql` as a type with no `@parley_vous_message`; `bun run generate` and `generate:check` pass with it" | T15b |
| "If the pinned generator refuses the declaration, the task stops and the owner decides what follows" | T15b |
| "The reference encoder is in the Rust core" | T15c |
| "No generated encoder is adopted in this task … OG-54" | T15b and T15c, each for itself |
| "The bash oracle is rebuilt by someone other than the author of the other three constructions" | T15c, where the fourth construction first exists |
| Evidence: "four test runs at one commit" | T15c. T15a's own Evidence is three oracle runs at one commit |
| Evidence: "the generator's output or its refusal" | T15b |

_Table D-4. T15. The owner: "Independent language constructions are test oracles, not new production rule engines."_

| T4's criterion | Held by |
| --- | --- |
| "The SDL holds every member of Table 2 and of the four shapes … `narrowing` is on the lens only" | T4a |
| "Each legal-combinations rule that the contracts file says the directives cannot state has a reader check and a negative fixture per forbidden member" | T4c |
| "The cross-member rule on `none_in_scope` is tried as a root guard first" | T4a, which records the result for T4c |
| "The decision-table corpus (OG-58) is built by hand … The expected values are written into the fixtures and are not produced by a reader" | T4b |
| "`bun run generate` and `bun run generate:check` pass; each package is re-synced" | T4a |
| "A fixture line for each row of Tables 3a-ii and 3a-iii validates, and a line with `none_in_scope` beside a non-empty `loss.by` does not" | T4a |
| "The changelog's Unreleased entries for `parley-vous.lens` and `parley-vous.query` record each change" | T4a |
| "where the SDL cannot express one as written, that is reported and not worked around" (governing paragraph) | T4a |
| Evidence: "the generated diff; the validation run" | T4a. T4b's Evidence is the corpus and its run; T4c's is the run of its negative fixtures and OG-46 |

_Table D-5. T4._

| T5's criterion | Held by |
| --- | --- |
| "`cache.hit` requires `receipt_id` and `inv_derivation`; `receipt` is optional" | T5a |
| "Every public name of the reader that says 'replay' … is renamed … The legacy packages under the former name are not touched" | T5b |
| "No shipped component serves a cached answer; the spec says what the first one that does must check, and that `receipt_id` in this version asserts identification only" | T5a |
| "An inventory of each package's release surface finds no receipt index … (OG-57)" | T5a |
| Evidence: "the name inventory" | T5b |
| Evidence: "the release-surface inventory" | T5a |
| Evidence: "`bun run typecheck`; `cargo test`" | T5b |

_Table D-6. T5._

| T10's criterion | Held by |
| --- | --- |
| "The message exists as a 1.0.0 draft with the legal combinations … enforced by schema where the generator can state them and by fixture where it cannot" | T10a |
| "A run that fails after a write records the write. A run that emits no record is read as unknown, never as no writes" | T10b |
| "A slot is unique within the run. The writer's interface refuses to bind a slot twice, and allocates a new slot …" | T10b |
| Evidence: fixtures for OG-05, OG-18, OG-33 and the writer half of OG-50 | T10b |
| Evidence: fixture for OG-47 | T10a |

_Table D-7. T10. The owner's example: T7's schema work "requires the output occurrence vocabulary (T10's schema part), not the whole writer implementation"._

| T7's criterion | Held by |
| --- | --- |
| "The optional members exist on the descriptor, the bootstrap line and the head, with the exclusions stated" | T7a |
| "The link reaches a child and does not reach a grandchild unchanged … A stale value in the environment is shown not to be carried" | T7b |
| "The link is outside `inv`, passes the secret check, and the fold rule for two runs of one `inv` with different links is stated and tested" | T7b |
| "The writer emits `triggered_by` only when its caller names the initiating request …" | T7b |
| Evidence: fixtures for OG-01, OG-02 and OG-17 | T7a |
| Evidence: fixture for OG-55; "a test with a three-level process tree" | T7b |

_Table D-8. T7._

| T8a's criterion | Held by |
| --- | --- |
| "Every row of Table 3 produces its disposition … The OG-06 fixture passes in both readers. An empty authorized scope and a scope that could not be listed give different lenses (OG-19)" | T8a1, as three lines |
| "The lens states `stable: unknown` and `basis: listing`" | T8a1 |
| "Both readers give, for every fixture of the decision-table corpus, the values written in the fixture (OG-58)" | T8a1 |
| "Each drill-down outcome reaches the ledger as the drill-down paragraph gives" | T8a1 |
| "`validation.unvalidated` is as Table 2 defines it. Fixtures: …" | T8a1 |
| "`evidence.identity` follows Table 2's two modes … (OG-60)" | T8a2 |
| "A withheld run's units are treated as Table 3d rows 3 to 6 give; the fixture pairs are T8c's" | T8c2 (one statement of the withheld-run rule) |
| "A reader's output keeps the three positions of Table 1d apart (OG-59)" | T18 (correction 2: reader behavior under Tables 1a and 1d) |
| "The manifest's entries name their source key and unit" | T8a2 |
| "the manifest built with source keys over the admitted sources T8b fixes" (Table 2) | T8a2 |
| Evidence: "the fixture runs" | T8a1 and T8a2, each its own |
| Evidence: "the manifest identity of a fixed directory equals the vector" | T8a2 |

_Table D-9a. T8a._

| T8b's criterion | Held by |
| --- | --- |
| "The set of sources is fixed from the policy and configuration before the first listing" | T8b2 |
| "Over the in-memory filesystem … a read opens nothing outside those sources …" | T8b2 |
| "Each of the three refusals is given in the contract's order … No code path reads a policy from the environment" | T8b2 |
| "The boundary is an inventory … The OG-51 fixture runs the three refusals against each" | T8b2 |
| "The reading command is itself a run … no list, open or probe of a source precedes a refusal" | T8b2 |
| "The host authority context … demonstrates an authority context that the host establishes independently of the request" | T8b1 |
| "states what the shipped command … checks …, with at least one positive fixture … and negative fixtures" | The check, its statement and the fixtures: T8b1. That the read then proceeds or is refused under them: T8b2 |
| "An entry point for which no such check can be demonstrated refuses `local-user`" | T8b1 reports the context not established; T8b2 gives the refusal |
| "Source selection (V1, W1). Refused, each with a fixture … Admitted, each with a fixture …" | T8b2, as two lines |
| "The refusal's instruction …" | T8b2 |
| "Decided here, and not protocol: the configuration's format; the checks that make it trusted; the command's argument syntax; the refusal's wording; and how a refusal is carried" | The first two: T8b1. The last three: T8b2 |
| "No shipped text describes `local-user` as multi-tenant authorization (T16's inventory)" | T8b2 |
| Evidence: "the recorded calls of both runs; the fixture for OG-51" | T8b2 |
| Evidence: "the positive and negative host-context fixtures" | T8b1 |

_Table D-9b. T8b._

| T8c's criterion | Held by |
| --- | --- |
| "Tables 3b-i to 3b-iii hold, row by row, in both readers. A fixture exists for every row … (OG-59), with OG-36 and OG-63" | T8c1 |
| "`support` is what Table 3b-iii's row and the `support` paragraph give. Fixtures: …" | T8c1 |
| "Only records carrying a protocol id count … The two defects it names … are fixed, with a fixture for each" | T8c1 |
| "Table 3d holds, with a fixture pair for each row that two histories could tell apart …" | T8c2 |
| "Every lens under the policy carries row 6's marker. No view counts or ranks a withheld run, or presents the rest as all there is (row 7)" | T8c2 |
| "The approved text for spec §3.3 is applied with the gated specification revision (T3), not alone" | T3a applies the text; T8c1 tests the behavior with OG-63 (correction 7) |
| "The human rendering and every carrying component meet the two U4 obligations (OG-61)" | T8c4 |
| "The fold's equality and the ranking use the members the contract names for each. A view that ranks or counts runs by outcome shows `reported` beside the assessment …" | T8c3 |
| "Two runs with equal `inv` strings under different derivations do not fold (OG-37)" | T8c3 |
| "fold and ruling keyed on `(inv_derivation, inv)`" (Table 2) | T8c3 |
| Evidence: fixtures for OG-15, OG-36, OG-59 and OG-63 | T8c1 |
| Evidence: fixtures for OG-37 (and OG-13, by Table 2c) | T8c3 |
| Evidence: fixture for OG-61 | T8c4 |
| Evidence: "the Table 3d pairs" | T8c2 |

_Table D-9c. T8c._

### The seven required corrections

| # | The owner's correction | Where it is applied |
| --- | --- | --- |
| 1 | "T16 must close before the schema freeze. T16 implements and verifies the evidence gate and establishes the pre-freeze candidate's evidence. The post-freeze rerun of the corpus and gate is an acceptance obligation of #224's release workflow (publication), still mandatory." | T16: the rerun criterion is removed from Acceptance and named under Out of scope; a line for the pre-freeze candidate's report is added; the Definition of Done says the issue closes before the freeze. The line proposed for #224 is [above](#the-acceptance-line-proposed-for-224) |
| 2 | "add one bounded implementation task that owns reader behavior under contracts Tables 1a and 1d, with OG-28 as its acceptance evidence. T13 stays a specification task … T17 depends on it." | T18 is new, with OG-28 and T8a's Table 1d criterion. T13 keeps its two text criteria and its Evidence becomes the diff. T17 names T18 in `.blocked_by` |
| 3 | "T8d owns input-footprint completeness behavior; T10's writer part owns output-footprint completeness; the schema tasks own their vocabulary. Preserve the established distinction between producer testimony and independently verified completeness. Don't add an actual-footprint verification capability." | T8d: three lines, citing contracts Table 5, the `InputDescriptor` section and RFC C5 and C6. T10b: two lines, citing the `parley-vous.receipt.outputs` section, RFC C5 and OG-33. T7a: `inputs_complete` and `complete` on `receipt.inputs`. T10a: `complete` on the outputs record. Each of T8d and T10b puts verification out of scope in the owner's words |
| 4 | "Every SDL-changing task has, in Acceptance (not Approach): `bun run generate` and `bun run generate:check` pass, and each package's `bun run sync-schemas` is run and committed in the order the repository's AGENTS.md gives." | One Acceptance line, in the same words, in each of the seven drafts that edit the SDL: T15b, T4a, T5a, T6, T10a, T7a and T11a. No other draft edits it |
| 5 | "Destructive retention stays disabled in every intermediate state where safety is not yet verified: T11c, T11d and T11e each carry an explicit Acceptance line that the machinery they add is unavailable for destructive operation until T11f decides eligibility per custody; T17 verifies installed-package behavior. No invariant or conform-or-disable provision is weakened." | One Acceptance line in each of T11c, T11d and T11e. T17: a line that no installed package performs destructive retention in a custody T11f left disabled. T11's body states the rule for the workstream. T11f is unchanged |
| 6 | "T17 produces the integrated candidate, the complete corpus, the applicability matrix and the integration evidence. T14 owns the complete installed-artifact conformance run. No two full result sets … The evidence names the exact candidate commit, and any later change that invalidates it requires re-verification." | T17: the criterion that the matrix is run against the installed command and packages moves to T14; a line names the candidate commit and re-verification. T14: gains that criterion and the same line. T16 binds its report to that commit |
| 7 | The smaller defects, each below | |
| 7a | "T1 has no T0 blocker anywhere operative" | T1: `.blocked_by: []`, and Prerequisites says "none". No draft names T0 in frontmatter or as a prerequisite |
| 7b | "invariant 1's pass test is T11c's and its recovery coverage T11d's, stated in both" | T11c and T11d, one line each, and T11's body |
| 7c | "the legacy lock is recognized by T11b and handled by T11d, with no duplicated criterion" | T11b's line says recognized and points to T11d; T11d's says handled and names T11b's decoder |
| 7d | "the §3.3 text edit belongs to T3's normative-spec part and T8c's relevant part tests the behavior" | T3a holds the edit; T8c1 holds a line that the behavior is as the text gives, shown by OG-63 |
| 7e | "keep T11b's edge from T2 only if T11b actually uses corpus infrastructure (decide from the plan and say which)" | Not kept. The plan gives T11b no case (Table 2c and Table 3 name none for it), and its Evidence is "the decoder's tests over each of those files", not fixtures, which the plan defines as files under `conformance/`. T11b is blocked by T1 only. T11c still reaches T2 through T11a |
| 7f | "the oversized count" | Nine in the first drafts, as the reconciliation now also says. One after this redraft: T11c at 9 hours ([section 7](#7-revised-estimates)) |
| 7g | T15's fixture must read `run` written `"A"` on one line and, on another, the six-character escape for the same letter | T15a's Acceptance holds the escape as six raw characters. Checked on disk by bytes ([section 8](#8-checks-performed)) |

_Table D-10. The seven corrections._

## 4. Fixture ownership

Every case of RFC 0001 section 8, with the set the plan's [Table 3](../0001-task-plan.md#traceability) puts it in and the one draft that owns its directory and index row. "Capability" is the plan's **(c)**: the case waits for a capability or a policy the first release does not ship, and no draft owns it.

| Case | Set | Owner | Named parts and observers |
| --- | --- | --- | --- |
| OG-01 | Gate | T7a | T12 observes the reader's resolution |
| OG-02 | Gate | T7a | T12 observes the reader's resolution |
| OG-03 | Gate | T6 | |
| OG-04 | Gate | T8d | |
| OG-05 | Gate | T10b | |
| OG-06 | Gate | T2 | T8a1 makes it pass |
| OG-07 | Capability | None | |
| OG-08 | Gate | T8a1 | |
| OG-09 | Gate | T4a | |
| OG-10 | Gate | T11c | |
| OG-11 | Gate | T11d | |
| OG-12 | Gate | T6 | |
| OG-13 | Gate | T8c3 | |
| OG-14 | Gate | T15a | |
| OG-15 | Gate, reduced | T8c1 | The verification half is capability: an attester's |
| OG-16 | Gate | T5a | |
| OG-17 | Gate | T7a | |
| OG-18 | Gate | T10b | T12 observes |
| OG-19 | Gate | T8a1 | |
| OG-20 | Gate | T8a1 | The stable half is capability |
| OG-21 | Gate | T8a1 | |
| OG-22 | Capability | None | |
| OG-23 | Gate | T8b2 | |
| OG-24 | Gate | T15a | |
| OG-25 | Gate | T15a | |
| OG-26 | Capability | None | |
| OG-27 | Capability | None | |
| OG-28 | Gate | T18 | |
| OG-29 | Gate | T11d | |
| OG-30 | Gate | T12 | |
| OG-31 | Gate | T8a2 | |
| OG-32 | Gate | T9 | |
| OG-33 | Gate | T10b | |
| OG-34 | Capability | None | |
| OG-35 | Gate | T8a1 | |
| OG-36 | Gate | T8c1 | |
| OG-37 | Gate | T8c3 | |
| OG-38 | Gate, reduced | T8b2 | The full case is capability |
| OG-39 to OG-43 | Capability | None | |
| OG-44 | Gate | T8b2 | |
| OG-45 | Gate | T15a | |
| OG-46 | Gate | T4c | |
| OG-47 | Gate | T10a | T12's every-row criterion exercises the resolution |
| OG-48 | Gate, the writer's channels | T11e | The reader's half is capability |
| OG-49 | Gate | T16 | |
| OG-50 | Gate | T10b, the writer's half | T12 writes the reader's half there |
| OG-51 | Gate | T8b2 | T8b1 writes the host-context fixtures there; T14 runs the case against the installed artifacts |
| OG-52 | Capability | None | |
| OG-53 | Gate | T11c | |
| OG-54 | Neither: it gates a generated encoder after the release | None | |
| OG-55 | Gate | T7b | T12 observes the reader's resolution |
| OG-56 | Gate | T11d, the receipts half | T11e writes the history-segment half there |
| OG-57 | Gate | T5a | |
| OG-58 | Gate | T4b | T8a1 makes both readers give its values |
| OG-59 | Gate | T8c1 | T18 writes its observation of Table 1d there |
| OG-60 | Gate | T8a2 | |
| OG-61 | Gate | T8c4 | |
| OG-62 | Gate | T11c | |
| OG-63 | Gate | T8c1 | |
| OG-64 | Gate | T11a, the unknown `persisted` value | T11c writes the failed writes there; T16 adds the inventory of shipped wording |

_Table D-11. One owner for each gate case. Three evidence objects are not numbered cases and each has one owner: the identity vectors under `conformance/identity/` (T15a), the Table 3d fixture pairs (T8c2), and the anchor files of the decoder's tests (T11b, outside the corpus)._

## 5. Acceptance traceability

The plan's Table 3, with its tasks replaced by the drafts that now hold them. The cases and the closing evidence are the plan's.

| Row | Obligation | Drafts | Cases | Evidence that closes it |
| --- | --- | --- | --- | --- |
| F1 | `loss.bound` postures | T4a, T4b, T4c, T8a1 | OG-06, OG-19, OG-21, OG-46, OG-58 | Every fixture of the decision-table corpus passes in both readers (T8a1 over T4b's corpus), the noninterference pair among them; the OG-06 fixture passes |
| F2 | `evidence`, `coverage`, the manifest | T15a, T15b, T15c, T4a, T8a1, T8a2, T8c4 | OG-08, OG-19, OG-20 (stable half capability), OG-24, OG-25, OG-31, OG-35, OG-60, OG-61 | Manifest vectors agree in four constructions (T15c); a fixed directory's lens carries the vector's identity (T8a2); the OG-60 pair gives one lens (T8a2); OG-61 by fixture (T8c4) |
| F3 | Reported outcome and assessment | T4a, T8c1, T8c2 | OG-15 (reduced), OG-36, OG-59, OG-63 | A fixture for every row of Tables 3b-ii and 3b-iii and each mixed case passes in both readers; no fixture finds `reported` rewritten |
| F4 | `authority`, `window.axis` | T4a, T8b1, T8b2, T14 | OG-09, OG-23, OG-44, OG-51; reduced OG-38 | Recorded filesystem calls show nothing opened outside the configured sources (T8b2); every lens names its axis (T4a); OG-51 at each entry point of the inventory (T8b2) and from the installed command (T14) |
| F5 | `cache.hit.receipt_id`, receipt identity | T15a, T15c, T5a | OG-14, OG-16, OG-24, OG-45, OG-57 | Receipt vectors agree in four constructions; a tampered file's identity differs; no shipped component serves (T5a's inventory) |
| F6 | `history.transform.losses` | T15a, T6 | OG-03, OG-12 | A projected copy is never ruled eligible as an original; each form of `losses` validates |
| F7 | §1.3 | T3a | OG-09, OG-30 | The diff; no reader function orders two runs by `t` to state a relation |
| F8 | The Law | T3a, T16 | OG-49, and every case | The diff; T16's report |
| F9 | Reuse; `inv` restricted | T3a, T5b, T8c3, T8d | OG-04, OG-16 | The name inventory (T5b); the writer refuses `inv` for an unbound input (T8d) |
| F10 | §9, §1.2a, §10, related work | T3a, T3b | OG-49 | The diffs; a reviewer confirms questions 3 and 4 are answered by existing text (T3a) |
| F11 | `from`, `origin`, `triggered_by` | T7a, T7b, T10a, T10b, T12 | OG-01, OG-02, OG-17, OG-18, OG-30, OG-50, OG-55 | Fixtures pass; the stale-environment test passes (T7b) |
| F12 | `loss.by` | T4a, T4b, T4c, T8a1 | OG-06, OG-21, OG-46 | One fixture for each row of the defect table |
| F13 | `inv_derivation`; completeness | T7a, T10a, T10b, T8c3, T8d, T17 | OG-13, OG-33, OG-37 | T17's per-package table: each shipped writer carries the name of the derivation it uses; no fold across derivations (T8c3); the two footprint claims stated as testimony (T8d, T10b) |
| F14 | `receipt.outputs` | T10a, T10b | OG-05, OG-18, OG-33, OG-47 | A failing run's recorded write; an absent record read as unknown |
| F15 | `receipt.retention` | T15b, T11a to T11f, T17 | OG-10, OG-11, OG-29, OG-53, OG-56, OG-62, OG-64; OG-48 (the writer's channels) | A named test for each of the eleven invariants, with a stop injected after every write, rename and removal; or no destructive call where disabled, in the core (T11f) and in each installed package (T17). OG-64: the unknown-`persisted` fixture, and T16's inventory |
| F16 | Support and refusal, extension handling, independent conformance | T9, T13, T18, T17, T14, T16 | OG-28, OG-32, OG-49 | T14's report over every implementation at the candidate commit; the gate refusing without it (T16) |

_Table D-12. Gate rows to drafts, cases and evidence. A row is met when its evidence exists for the exact candidate, not when its drafts are closed. The capability cases are left out of the Cases column, as none gates the freeze._

## 6. Resource requirements

The run-time lock keys of the plan's [Table 2a](../0001-task-plan.md#shared-resources), by draft. A key is taken with `git locks with` around one section of work. None is a `.holds` entry.

| Lock key | Drafts that take it | For what section |
| --- | --- | --- |
| `spec/parley-vous.graphql` | T15b, T4a, T5a, T6, T10a, T7a, T11a | Merge `main`, regenerate, commit, sync each package, commit, merge. Regeneration (`bun run generate`) needs Docker |
| `spec/parley-vous-v0.3.md` | T3a, T15a, T5a, T6, T13 | The merge of the draft's own sections |
| `crates/parley-vous-core/src/read/` | T4c, T5b, T8a1, T8a2, T8b2, T8c1, T8c2, T8c3, T12; and T8b1, T8c4, T18 and T15c only if their change lands in that directory | The merge of the draft's own change |
| None | T2, T17 and every draft that writes fixtures | The corpus: each draft writes under the case directories it owns |
| None | Every draft | `CHANGELOG.md`, Unreleased: entries are appended |
| None | T1, T3b, T4b, T7b, T8d, T9, T10b, T11b to T11f, T14, T16 | No contended resource beyond the corpus and the changelog |

_Table D-13. Run-time lock keys. Against the plan's Table 2a: the specification key loses T8c (its sentence is T3a's now), and the reader key gains T4c and T18, which the plan did not have as separate writers._

The `cargo` checks need the pinned toolchain and `wasm-tools`. T14 and T17 need the packages installed from a build, not the source tree. Neither is a contended resource across worktrees.

## 7. Revised estimates

| Original | First drafts | Now | Parts | Why it changed |
| --- | --- | --- | --- | --- |
| T3 | 12 | 12 | T3a 8, T3b 4 | Unchanged: the approved 12, with #513's 4 as T3b |
| T15 | 12 | 13 | T15a 7, T15b 2, T15c 4 | +1: the four-way run and the oracle's rebuild are a step of their own once the Rust encoder is separate |
| T4 | 17 | 17 | T4a 8, T4b 5, T4c 4 | Unchanged in total |
| T5 | 7 | 7 | T5a 4, T5b 3 | Unchanged |
| T10 | 12 | 12 | T10a 4, T10b 8 | Unchanged; the restored completeness lines are within T10b |
| T7 | 11 | 11 | T7a 5, T7b 6 | Unchanged |
| T8a | 12 | 12 | T8a1 8, T8a2 4 | Unchanged in total: two criteria left (to T8c2 and T18) and the manifest's wiring is now counted on its own |
| T8b | 11 | 12 | T8b1 4, T8b2 8 | +1: running T8b1's fixtures through a read is a step the single task hid |
| T8c | 13 | 16 | T8c1 6, T8c2 5, T8c3 3, T8c4 2 | +3: one withheld-run boundary consulted by five components, with end-to-end pairs, is more than the pairs alone |
| None | None | 4 | T18 4 | +4: the task correction 2 adds |
| The sixteen others | 76 | 76 | T1 3, T2 4, T6 5, T11a 4, T11b 4, T11c 9, T11d 7, T11e 4, T11f 3, T8d 8, T12 8, T9 6, T13 3, T17 4, T14 8, T16 8 | Unchanged. T13 lost its fixtures and T8d its edge from T10, and each gained lines; neither estimate was moved |

_Table D-14. Estimates in hours, before review._

**Total: 204 hours for the thirty-nine drafts**, 9 more than the first drafts' 195 (1 + 1 + 3 + 4). With the settled T0's 2 hours the plan's figure of 197 becomes 206. The sum was computed from the `.size_hours` lines of the files by the script of [section 8](#8-checks-performed), and agrees with this arithmetic: 3 + 4 + 8 + 4 + 7 + 2 + 4 + 8 + 5 + 4 + 4 + 3 + 5 + 4 + 8 + 5 + 6 + 4 + 4 + 9 + 7 + 4 + 3 + 4 + 8 + 8 + 4 + 6 + 3 + 2 + 5 + 8 + 8 + 4 + 6 + 3 + 4 + 8 + 8 = 204.

**The longest path is 63 hours:** T1 (3), T15a (7), T15b (2), T4a (8), T8b2 (8), T8a1 (8), T8c4 (2), T8c2 (5), T17 (4), T14 (8), T16 (8). 3 + 7 + 2 + 8 + 8 + 8 + 2 + 5 + 4 + 8 + 8 = 63. The plan's hand-added path was about 77 hours including T0's 2; the comparable figure here is 65. It is shorter although the total rose, because the splits let the long tasks' parts run side by side: T4's corpus and enforcement no longer stand between the schemas and the readers, and T8a's manifest no longer stands before the rendering. The figure leaves out the existing issues before T17, T14 and T9 (#243, #218, #226, #313, #436, #554), which the plan does not estimate, and every wait for a contended section. It is not a `taskalisk plan` critical path.

**Above 8 hours:** one draft, T11c at 9. It was not among the nine the owner split, and its boundary is kept.

## 8. Checks performed

Each check, how it was made, and what it found.

| Check | Method | Result |
| --- | --- | --- |
| Cycles | A TypeScript script, run with `bun` from a scratch directory outside the repository and not committed, read `.blocked_by` and `.children` from every draft, added the existing issues' edges of Table D-2, and ran Kahn's topological sort | 47 nodes, 84 edges, a complete order, no cycle |
| Dangling references | The same script: every name in a `.blocked_by` or `.children` list is a draft or one of the eight existing issues | None missing |
| Every draft precedes the gate | The same script: the set of nodes T17 reaches backwards | Every draft but T17, T14 and T16 is before T17. No draft is left off the path to the gate |
| Redundant edges | The same script: an edge implied by another path | Four among the drafts, all kept because each names a result the task uses directly: T4a to T8a1 and T4a to T8a2 (also through T8b2), T3a to T9 (also through T8c1), T11d to T11f (also through T11e, as in the plan) |
| Total and longest path | The same script, from `.size_hours` | 204 hours; 63 hours, the path of section 7 |
| Missing owners | By hand, against RFC section 8 and the plan's Tables 2c and 3: every gate case in Table D-11 has one owner | None missing among the gate cases. The capability cases and OG-54 have none, as in the plan |
| Each original criterion has a holder | By hand: every bullet and Evidence line of the nine split tasks in the plan was looked up in the parts | All held: Tables D-3 to D-9c. Two are held across two drafts by design (T15's four-construction line; T8b's host-context fixtures and their read-level effect) |
| Hidden prerequisites | By hand: for each draft, each Acceptance line was read for something no blocker provides | Four found: see below |
| Unsafe intermediate states | By hand: each draft's Safe intermediate state was read against what merges before and after it | Two worth the owner's eye: see below |
| Oversized footprints | From `.size_hours`, and by reading each draft's Scope for a second reviewable half | One above 8 hours (T11c). T8b2 and T10b at 8 hours each have the widest scope of the set |
| SDL acceptance line | `grep` for `sync-schemas` in every draft | Present in exactly the seven SDL drafts |
| The escape in T15a | `od -c` over the matched text of the file on disk, with the pattern built from a shell variable so that no tool decoded it | The bytes are backslash, `u`, `0`, `0`, `4`, `1` between the quotes. No other draft holds the sequence |
| No stale ids | `grep` for the nine superseded ids as placeholders | None left |
| Mermaid | `mmdc` rendered the block of section 2 to a PNG, which was looked at; the figure's 84 edges were extracted and compared with the script's edge list by `diff` | Rendered without error, the T11 subgraph and every node drawn; `diff` found no difference |
| `bun run check` | Run before the commit, as a command of its own, its exit status read directly | Exit status 0. It checks the repository's examples, and these files add none |

_Table D-15. The checks._

**Hidden prerequisites found.**

- **T8c3 reads `inv_derivation` from the head, which T7a adds.** The plan blocks T8c on T4 and T5 only, though its fold reads the pair from the bootstrap line, the head and `receipt.inputs`, whose members are T7's. The draft adds the edge T7a to T8c3. It is not in the plan.
- **T15a owns case directories and does not wait for T2.** The plan has T15 blocked by T1 alone, and Table 2c gives it OG-14, OG-24 and OG-25. The draft keeps the plan's edge and says, under Risks, that its index rows are written when the index exists. Adding T2 to T15a would put 4 more hours on the longest path.
- **T4b is not blocked by T4a.** The corpus's fixtures are lens fragments whose member names come from the contracts file. If T4a finds a member cannot be expressed as the contracts spell it, T4b's fixtures need a correction.
- **T12's parts in other owners' directories.** T12 writes its observations in directories that T7a, T7b and T10b own, and waits only for T7a. That holds if an observation is T12's own file in a directory T2 already made. If "observing" means asserting on the owner's fixture, T12 also needs T7b and T10b.

**Intermediate states worth the owner's eye.**

- **Between T11c and T11f.** Correction 5 makes the new machinery unavailable for destructive operation until T11f. The drafts do not say what the retention that ships today does in that interval, because neither the plan nor the ruling says whether the new pass replaces the old code when T11c merges or stands beside it until T11f. If it replaces it, `main` performs no managed retention for the length of T11d and T11e.
- **Between T4a and the reader tasks.** The lens and query drafts change in place, so every lens the readers on `main` write is invalid against the draft schema until T8a1, T8a2, T8b2 and T8c1 have merged. The plan has the same state between T4 and T8a to T8c; the splits make it last across more merges.

## 9. Taskalisk validation

`taskalisk create` was run in preview mode only, once for each of the forty drafts, by a scratch script that is not committed. `--approve` was never passed. No issue was created: after the runs the newest issue in the repository was still #555.

What was previewed: `taskalisk create --repo flyingrobots/parley-vous --title "<the draft's title>" --body-file <scratch copy>`, where the scratch copy is the draft with its title line, labels line and separator removed.

What was altered in each scratch copy so that it could parse, and only there:

- The `.id` line was removed. With it, the preview refuses every draft: `create.draft_invalid`, "the draft must omit .id so the forge can assign the reference".
- Every `#NEW-…` placeholder was removed from `.blocked_by`, leaving only real issue numbers (an empty list for most drafts).
- Every `flyingrobots/parley-vous#NEW-T…` in prose was rewritten as the plain id followed by "(unfiled)".

Findings:

- **Thirty-nine task drafts:** each returned `status: approval_required` with exit status 0 and no error or warning record. The preview reports no title finding and no size finding for any of them, T11c's 9 hours included.
- **T11, the container:** refused, exit status 2: `create.draft_invalid`, "the draft must have .kind: task". `taskalisk create` does not create a container, so T11 is filed another way.
- **The `.id` line.** The canonical templates carry `.id: OWNER/REPO#NEW`, and the drafts follow them as instructed. Filed through `taskalisk create`, each body must have that line removed first, and the tool then gives the issue its own id.

These previews show that each body parses as a task draft with the alterations above. They do not show that the drafts compile as a graph: the edges between drafts were removed to make the bodies parse, so no `taskalisk doctor` or `taskalisk plan` run has seen them, and the drafts did not compile as a live graph.

## 10. Concerns for the owner

### Edges that differ from the plan

Each follows from "each dependency should identify the actual result the downstream task requires", and each is the owner's to strike.

- **Added: T7a to T8c3.** The fold reads `inv_derivation` from carriers T7a adds (section 8). It puts T10a and T7a before the fold.
- **Added, because a part now ends a line of work that the whole task used to pass on:** T3b, T4c, T5a, T7b and T10b each to T17. In the plan T3, T4, T5, T7 and T10 reached T17 through T8a to T8d and T12. T18 to T17 is the ruling's.
- **Dropped: T10 to T8d.** T8d needs T7a's members. The output footprint's claim is T10b's by correction 3, and nothing T8d writes is in the output message.
- **Dropped: T2 and T15 to T5b.** The rename writes no fixture and uses no identity. T5b waits for T1 only, which is a weak reason; it has no real prerequisite.
- **Dropped: T2 to T11b,** by correction 7e, replaced by T1 for the same weak reason.
- **Narrowed:** T15 to T6 is T15a to T6; T15 to T4, T5 and T11a is T15b to each (the `Commitment` shape); T15 to T8a is T15c to T8a2; T5 to T8c is T5b to T8c3; T4 to T8b and T8c is T4a to each; T3 to T4, T13 and T9 is T3a to each.
- **T17's list is the reduced one.** It names the last task of each line of work and says, under Prerequisites, which tasks are reached through each. The plan's list named T8a, T8b and T8c side by side.

### Readings the owner should confirm

- **T15: the TypeScript and Python constructions are test oracles under the corpus.** The plan says "the TypeScript package, the Python package … produce every value". The drafts read the owner's "test oracles, not new production rule engines" as moving both out of the packages. If the packages are to hold them, T15a's Scope changes and nothing else.
- **T8a2: the evidence identity comes from the core's encoder only.** The plan's criteria for T8a speak of "both readers" for the accounting and are silent for the manifest. If the TypeScript reader must state an identity before it runs on the core (#243), it needs a production encoder, which the ruling above seems to exclude.
- **T8b: the host-context criterion is held in two drafts.** T8b1 owns the check and the fixtures; T8b2 shows the read proceeding or refused under them. The fixtures have one owner, but the plan's sentence "the check passes and the read proceeds" is satisfied only when both have merged.
- **T8b1's fixtures are a named part in the OG-51 directory,** which T8b2 owns. Table 2c has no such part.
- **T8c2 comes last among the reader's lens tasks** and waits for five of them, because an end-to-end pair cannot pass before the component it runs through exists. The alternative, the boundary first and each component testing its own row, is what the ruling against duplicated rules excludes.
- **T8c2's fixture pairs have no case number,** so T2's index has no row for them, and T17's check of wholeness does not see them. OG-60's second half and Table 3d row 5 describe the same pair of stores; the drafts give OG-60 to T8a2 and the row 5 pair to T8c2.
- **T8c2 needs a policy that withholds a class of runs, and the first release ships none.** The drafts use a test policy. Whether a test-only policy may exist in the readers' code is not stated in the contracts.
- **Corrections 3 and 5 each needed a way to be shown.** T11c, T11d and T11e say "a test asserts no destructive filesystem call through it in a default build", borrowing the plan's wording for a disabled custody. T8d adds a line that every carrier of `inv` has `inv_derivation` beside it and that carriers agree, from the contracts file; the plan's criterion says only "the core names its derivation". Either can be struck without touching the rest.
- **T8d: what the writer writes when its caller makes no claim.** For the input footprint the members are optional, and the draft has the writer omit them (Table 5: "Absent means unstated"). For the output footprint `complete` is required, and the contracts file does not say which value a writer states when its caller says nothing. T10b says only that `claimed_complete` is never the writer's own. The default is a question for the contract, and the drafts do not answer it.
- **T16's "pre-freeze candidate".** The draft takes it to be the commit T17 names and T14 runs. If a failing cell in T14 moves that commit, T17's evidence is re-verified first, by correction 6.

### Gaps the redraft found and did not fill

- **OG-33 is observed in a reader and owned by a writer task.** RFC C5 says a reader "must not grant reuse eligibility merely because `complete` says `claimed_complete`". The plan gives OG-33 to T10, and T10b keeps it. No reader draft has a criterion for it. Assigning one would be a new obligation.
- **"`inv_derivation` with no `inv` beside it is invalid on that line" is a reader check with no named owner.** The contracts file says the directives cannot state "required when `inv` is present". T8c3 holds OG-13's fail-closed handling in the fold. No draft holds the line-level validity check, and T4c's scope is the lens and the query. The plan does not assign it either.
- **The capability cases have no owner,** and T2's index is to list "the one task that owns its case directory" for every case from OG-01 to OG-64. The index needs a way to say "no owner yet".
- **The plan and Table T1-2 are now behind these drafts.** They give twenty-five tasks, 195 hours, a 77-hour path, lock keys by the old ids, and children lists for #222, #223 and #437 by the old ids. They were not edited, as instructed. T1's body names the new children.
- **`taskalisk create` cannot file T11 and refuses the `.id` line** (section 9). The order of application in the reconciliation does not account for either.

### Feasibility questions that might warrant a spike

None is drafted, and none blocks the plan as written.

- **T8b1: whether the shipped command, as its own host, can establish the local user's context at all on each platform.** The contract's answer where it cannot is to refuse `local-user`, so the task has a conforming outcome either way. But a refusal on every platform would leave the first release with no usable policy, and that would be learned only when T8b1 runs.
- **T15b: whether the pinned generator accepts a type with no `@parley_vous_message`.** T4a, T5a and T11a wait on it. The plan already says the task stops for the owner on a refusal.
- **T11e: whether a pass can learn of an anchor in another custody within invariant 10's bound.** The plan already gives the conforming fallback: T11f disables.

### Proposed changes to governing semantics

None is made or proposed. Two questions above could become one if the owner wants them settled in the contract: the writer's value of `complete` on the outputs record when its caller makes no claim, and whether a test-only withholding policy may exist.

### What was not checked

- No `taskalisk doctor` or `taskalisk plan` run saw these drafts as a graph. Section 9 is the whole of the Taskalisk evidence.
- The contracts file and the RFC were read for the passages the plan and the rulings cite: the extension tables, Table 5 and the paragraphs after it, the `InputDescriptor`, outputs, `cache.hit`, `history.transform` and manifest sections, Table 3d and the text after it, invariants 1 to 4, and the case list. They were not read in full. Invariants 5 to 11 were not read one by one, and no citation was checked beyond the passage it names.
- The live issues were not re-read for this pass. The first pass read #435, #555 and #513, and the titles, states and labels of eight others. Every other statement about a live issue is taken from Table 2b and the reconciliation.
- No code was read. File names such as `write/tool.ts`, `write/retain.rs`, `read/fold.ts` and `read/load.ts`, the entry points listed in T8b2 and the two defects named in T8c1 are copied from the plan and the contracts file. Whether a reader on `main` already meets any criterion is not known, T18's included.
- The specification's section numbers are the plan's and were not checked against `spec/parley-vous-v0.3.md`. The related-work files were not opened.
- Table D-2 was written by hand from the script's edge list and was not compared with it by a tool. The figure was.
- The existing issues' own edges (#554 to #436; #243 and #218 to #226 and #313; the four into #224) are the plan's Table 2b and were not read from GitHub in this pass.
- The sections the plan has no text for (Outcome, Out of scope, Safe intermediate state, Approach, Test plan, Contracts touched, Docs and changelog, Risks, Definition of Done) are this drafting's reading, as in the first drafts. "Breaking" under Contracts touched is a judgment about unreleased drafts and no schema's version or changelog state was read to confirm it. The reasons given for a prerequisite are inferred wherever the plan states none.
- The drafts were not formatted with `wide-md`; each paragraph was written on one line by hand.
