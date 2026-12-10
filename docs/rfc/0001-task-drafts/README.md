# RFC 0001: draft issue bodies, as approved and amended

Status: **approved as a decomposition on 2026-12-09, with targeted amendments applied here; filing authorized on 2026-12-10 on conditions ([decisions, Table 14](../0001-decisions.md#final-filing-authorization-2026-12-10)), with the edge T8d to T18 and the rulings on T16, deferral reasons and references in prose applied here. Nothing is filed.** The owner's [execution gate rulings](../0001-decisions.md#execution-gate-rulings-2026-12-09) (Table 13) approved the decomposition into thirty-nine tasks, the T11 container and T18 as a child of #223, and resolved the redraft's concerns by amendment. This directory holds the thirty-nine task bodies and one workstream body with those amendments made. "Gated task filing and existing-issue reconciliation beyond the specifically approved #537 amendment require the final filing authorization." No issue was created, edited or commented on. The owner reviews the [delta](#10-delta-from-b752bd29) and the [filing manifest](#11-filing-manifest). T0 is not drafted, because the owner ruled it is not filed. The task plan and Table T1-2 are synchronized with this set on the branch `rfc-0001-plan-sync`.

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
- [10. Delta from b752bd29](#10-delta-from-b752bd29)
- [11. Filing manifest](#11-filing-manifest)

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

**Dependencies.** "Do not blindly copy every original prerequisite to every child. Each dependency should identify the actual result the downstream task requires." Each part's Prerequisites section says which result it needs and which sibling it does not. Section 2 lists the edges. The owner approved the edge changes on 2026-12-09 and added four, listed in section 10.

**One rule, one place.** "Do not duplicate rules across workstreams. In particular, the withheld-run admission boundary must have one shared implementation contract, with end-to-end tests covering its effects." T8c2 holds all of contracts Table 3d, including the rows the plan put under T8a.

**Implementation choices.** "Implementation choices within an established contract are not automatically separate owner decisions. Use a bounded spike where a genuine feasibility question prevents a reliable implementation plan. Return any proposed change to governing semantics." The choices the plan marks "decided here" stay inside T11b, T11e, T8b1 and T8b2. No spike is drafted. No change to governing semantics is made.

**The seven corrections** are mapped in [Table D-10](#the-seven-required-corrections).

### The acceptance line approved for #224

Correction 1 moved the post-freeze rerun out of T16. The owner approved this line "exactly as written" on 2026-12-09 for addition to the Acceptance list of flyingrobots/parley-vous#224. #224 is not edited yet: the edit is row 45 of the [filing manifest](#11-filing-manifest) and waits for the final filing authorization.

```markdown
- [ ] The corpus and the gate run again after the commit that freezes the schemas and before publication, on the artifacts to be published, and publication does not proceed unless both pass; each command is recorded with the exit status of the checker itself.
```

The first clause is the plan's criterion for T16, word for word.

## 1. Index

| Id | Title | `.type` | Blocked by | Hours | Container | File |
| --- | --- | --- | --- | --- | --- | --- |
| T1 | Reconcile the live issues with the RFC 0001 task plan | task | none | 3 | None | [T1.md](T1.md) |
| T2 | The conformance corpus has a layout, a runner and a case index | feature | T1 | 4 | None | [T2.md](T2.md) |
| T3a | The specification states the Law and the RFC 0001 rules of §1.2a, §1.3, §3.3, §9 and §10 | task | T1 | 8 | #437 | [T3a.md](T3a.md) |
| T3b | The related-work note and proposal agree with their Observer Geometry source | task | T1 | 4 | #437 | [T3b.md](T3b.md) |
| T15a | The specification fixes the receipt, artifact and evidence-set identity encodings, with independent vectors | feature | T2 | 7 | None | [T15a.md](T15a.md) |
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
| T8c3 | The reader folds and rules on the pair of derivation and `inv` | feature | T5b, T7a, T8c1, T18 | 5 | #223 | [T8c3.md](T8c3.md) |
| T8c4 | Every rendering of coverage carries the claim's coordinates | feature | T8a1 | 2 | #223 | [T8c4.md](T8c4.md) |
| T8c2 | The reader preserves noninterference for policy-withheld runs | feature | T8a2, T8c3, T8c4 | 6 | #223 | [T8c2.md](T8c2.md) |
| T8d | The writer names its `inv` derivation | feature | T7a | 8 | #222 | [T8d.md](T8d.md) |
| T12 | The reader resolves `from` and `triggered_by` | feature | T7a | 8 | #223 | [T12.md](T12.md) |
| T18 | The readers treat a line they cannot fully read as the extension table gives | feature | T4a, T5a, T7a, T8d, T13 | 7 | #223 | [T18.md](T18.md) |
| T9 | The doctor's verdict names its claim and its obligations | feature | T3a, T8c1, T12, #436 | 6 | None | [T9.md](T9.md) |
| T13 | The specification says how a reader treats what it cannot fully read | task | T3a | 3 | #437 | [T13.md](T13.md) |
| T17 | Every package is integrated at one commit with the corpus whole | task | T3b, T4c, T5a, T6, T7b, T8c2, T8d, T9, T10b, T11f, T18, #243, #218 | 4 | None | [T17.md](T17.md) |
| T14 | The gate set runs against every implementation | task | T17, #226, #313 | 8 | None | [T14.md](T14.md) |
| T16 | The release gate refuses without the release evidence report | feature | T14 | 8 | None | [T16.md](T16.md) |

_Table D-1. Thirty-nine task drafts and one container draft. The superseded files of the first drafts (`T3.md`, `T15.md`, `T4.md`, `T5.md`, `T10.md`, `T7.md`, `T8a.md`, `T8b.md`, `T8c.md`) are removed. T18 is the one task the rulings add (correction 2)._

The owner ruled: "Where a split task was a child of #222, #223 or #437, its parts are the children." So #437's children are T3a, T3b, T6 and T13; #222's gain T10a, T10b and T8d; #223's gain T8a1, T8a2, T8b1, T8b2, T8c1, T8c2, T8c3, T8c4 and T12. T18 is a child of #223, as the owner approved on 2026-12-09. No new container is drafted for the parts of T15, T4, T5 or T7: the owner asked that one be considered "only if it groups nothing else already", and a workstream for two or three tasks that are already ordered by their own edges would add an issue and no information.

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

_Figure D-1. The logical order of the drafts and of the eight existing issues that touch them. Every edge is a prerequisite and none stands for a shared file. #224 has thirteen blockers on GitHub; the figure draws only the four the plan names, with the edge from T16 that T1 proposes. #226 and #313 have further blockers outside this plan (#120, #121, #123, #220, #242, #312), which are not drawn. The edge into #435 is the one T1 proposes._

The same edges as a list, prerequisite first. An edge between two existing issues is live today; every other edge is proposed.

| Prerequisite | Tasks that wait for it |
| --- | --- |
| T1 | T2, T3a, T3b, T5b, T11b |
| T2 | T15a, T4a, T4b, T5a, T6, T10a, T11a, T8b1 |
| T3a | T4a, T13, T9 |
| T3b | T17 |
| T15a | T15b, T15c, T6 |
| T15b | T4a, T5a, T11a |
| T15c | T8a2 |
| T4a | T4c, T8b2, T8a1, T8a2, T8c1, T18 |
| T4b | T8a1 |
| T4c | T17 |
| T5a | T18, T17 |
| T5b | T8c3 |
| T6 | T17 |
| T10a | T10b, T7a |
| T10b | T17 |
| T7a | T7b, T18, T8c3, T8d, T12 |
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
| T8d | T18, T17 |
| T12 | T9 |
| T13 | T18 |
| T18 | T8c3, T17 |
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

_Table D-2. The edge list: 88 edges over 47 nodes (39 drafts and 8 existing issues). The container T11 has no edge._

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
| Evidence: fixtures for OG-05, OG-18, OG-33 and the writer half of OG-50 | T10b; the reader's portion of OG-33 is T8c3's (ruled 2026-12-09) |
| Evidence: fixture for OG-47 | T10a |

_Table D-7. T10. The owner's example: T7's schema work "requires the output occurrence vocabulary (T10's schema part), not the whole writer implementation"._

| T7's criterion | Held by |
| --- | --- |
| "The optional members exist on the descriptor, the bootstrap line and the head, with the exclusions stated" | T7a |
| "The link reaches a child and does not reach a grandchild unchanged … A stale value in the environment is shown not to be carried" | T7b |
| "The link is outside `inv`, passes the secret check, and the fold rule for two runs of one `inv` with different links is stated and tested" | T7b for the place outside `inv` and the secret check; T8c3 for the fold rule and its test (ruled 2026-12-09) |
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

Every case of RFC 0001 section 8, with the set the plan's [Table 3](../0001-task-plan.md#traceability) puts it in and the one draft that owns its directory and index row. "Capability" is the plan's **(c)**: the case waits for a capability or a policy the first release does not ship, and no draft owns it. Each deferral reason and activation condition below is proposed planning context, drawn from the case row, RFC section 8 and the plan, and not a normative requirement: the accepted RFC governs when a capability may be implemented or advertised. The owner approved them on 2026-12-10 "as planning metadata. Inferred conditions are not new normative requirements."

| Case | Set | Owner | Named parts and observers |
| --- | --- | --- | --- |
| OG-01 | Gate | T7a | T12 observes the reader's resolution |
| OG-02 | Gate | T7a | T12 observes the reader's resolution |
| OG-03 | Gate | T6 | |
| OG-04 | Gate | T8d | |
| OG-05 | Gate | T10b | |
| OG-06 | Gate | T2 | T8a1 makes it pass |
| OG-07 | Capability | unassigned (deferred) | Reason: needs a policy that excludes evidence, and the first release ships only `local-user`, which excludes nothing. Activation: before a policy that excludes evidence is advertised |
| OG-08 | Gate | T8a1 | |
| OG-09 | Gate | T4a | |
| OG-10 | Gate | T11c | |
| OG-11 | Gate | T11d | |
| OG-12 | Gate | T6 | |
| OG-13 | Gate | T8c3 | |
| OG-14 | Gate | T15a | |
| OG-15 | Gate, reduced | T8c1 | The reduced portion (the lens's `reported` is unchanged by any other record) is T8c1's. The verification half is unassigned (deferred): it is an attester's (ADR 0008), activated before attestation is advertised |
| OG-16 | Gate | T5a | |
| OG-17 | Gate | T7a | |
| OG-18 | Gate | T10b | T12 observes |
| OG-19 | Gate | T8a1 | |
| OG-20 | Gate | T8a1 | The stable half is unassigned (deferred): no snapshot mechanism lets `stable` be asserted; activated before one is advertised |
| OG-21 | Gate | T8a1 | |
| OG-22 | Capability | unassigned (deferred) | Reason: needs a policy that excludes evidence. Activation: before such a policy is advertised |
| OG-23 | Gate | T8b2 | |
| OG-24 | Gate | T15a | |
| OG-25 | Gate | T15a | |
| OG-26 | Capability | unassigned (deferred) | Reason: no shipped component serves a cached answer, so nothing consumes a locator after verification. Activation: before any component serves reuse |
| OG-27 | Capability | unassigned (deferred) | Reason: needs a policy that withholds a loss explanation or a source reference. Activation: before such a policy is advertised |
| OG-28 | Gate | T18 | |
| OG-29 | Gate | T11d | |
| OG-30 | Gate | T12 | |
| OG-31 | Gate | T8a2 | |
| OG-32 | Gate | T9 | |
| OG-33 | Gate | T10b, the writer's portion, with the directory and index row | T8c3 owns the reader's portion, written there over receipts authored independently of T10b's writer. T10b does not wait for T8c3; both portions are mandatory at T17 and T14 |
| OG-34 | Capability | unassigned (deferred) | Reason: needs evidence that a policy forbids disclosing. Activation: before a policy that excludes evidence is advertised |
| OG-35 | Gate | T8a1 | |
| OG-36 | Gate | T8c1 | |
| OG-37 | Gate | T8c3 | |
| OG-38 | Gate, reduced | T8b2 | The reduced portion (nothing outside the admitted sources is opened) is T8b2's. T8c2 owns the named portions for Table 3d rows 1 to 4, 6 and 7, written in this directory: terminal record present and absent; run not held; drill-down id held and missing, receipt unreadable and absent; unvalidated record and budget; the marker; derived views. The full case under a shipped excluding policy is unassigned (deferred), activated before such a policy is advertised |
| OG-39 to OG-42 | Capability | unassigned (deferred) | Reason: each needs a policy that excludes or blocks evidence, or an unauthorized reuse candidate or principal. Activation: before a policy that excludes evidence is advertised |
| OG-43 | Capability, with a first-release portion | T8b2 for the first-release portion; the rest unassigned (deferred) | First-release portion, shown in T8b2's OG-23 fixture: under `local-user` an asserted `on_behalf_of` widens neither the admitted sources nor the disclosure, and is never copied into `authority`. Deferred: refusal on a mismatch where a policy requires an authenticated principal; activated before such a policy is advertised |
| OG-44 | Gate | T8b2 | |
| OG-45 | Gate | T15a | |
| OG-46 | Gate | T4c | |
| OG-47 | Gate | T10a | T12's every-row criterion exercises the resolution |
| OG-48 | Gate, the writer's channels | T11e | The reader's half is unassigned (deferred): needs a policy under which a reader is not authorized for a retention subject; activated before such a policy is advertised |
| OG-49 | Gate | T16 | |
| OG-50 | Gate | T10b, the writer's half | T12 writes the reader's half there |
| OG-51 | Gate | T8b2 | T8b1 writes the host-context fixtures there; T14 runs the case against the installed artifacts |
| OG-52 | Capability | unassigned (deferred) | Reason: needs a reader that discloses a retention record to an observer as a count, which the first release does not offer. Activation: before that disclosure is advertised |
| OG-53 | Gate | T11c | |
| OG-54 | Neither gate nor capability | unassigned (deferred) | Deferred until generated encoder adoption: it gates adopting a generated identity encoder after the release, not the freeze |
| OG-55 | Gate | T7b | T12 observes the reader's resolution |
| OG-56 | Gate | T11d, the receipts half | T11e writes the history-segment half there |
| OG-57 | Gate | T5a | |
| OG-58 | Gate | T4b | T8a1 makes both readers give its values |
| OG-59 | Gate | T8c1 | T18 writes its observation of Table 1d there |
| OG-60 | Gate | T8a2, with the directory, the index row, the two stores and the disclosing-policy expectation | T8c2 owns the named portion for Table 3d row 5: the expectation under the withholding policy, over the same two stores. The pair is built once |
| OG-61 | Gate | T8c4 | |
| OG-62 | Gate | T11c | |
| OG-63 | Gate | T8c1 | |
| OG-64 | Gate | T11a, the unknown `persisted` value | T11c writes the failed writes there; T16 adds the inventory of shipped wording |

_Table D-11. One named owner for each gate case and each reduced gate portion. A capability-only case, and OG-54, is `unassigned (deferred)` with its reason and its activation condition, on the owner's ruling: "Capability-only cases may have an explicitly unassigned owner, with their deferral reason and activation condition. Every gate case and reduced gate portion requires an owner. Do not create speculative capability tasks." The reasons and conditions are drawn from the RFC's case rows, its section 8 ("Capability-only cases must be satisfied before that capability is advertised") and the plan's "What follows the first release". Two evidence objects are not numbered cases and each has one owner: the identity vectors under `conformance/identity/` (T15a) and the anchor files of the decoder's tests (T11b, outside the corpus). The Table 3d pairs are now named portions of the reduced OG-38 and of OG-60._

## 5. Acceptance traceability

The plan's Table 3, with its tasks replaced by the drafts that now hold them. The cases and the closing evidence are the plan's.

| Row | Obligation | Drafts | Cases | Evidence that closes it |
| --- | --- | --- | --- | --- |
| F1 | `loss.bound` postures | T4a, T4b, T4c, T8a1 | OG-06, OG-19, OG-21, OG-46, OG-58 | Every fixture of the decision-table corpus passes in both readers (T8a1 over T4b's corpus), the noninterference pair among them; the OG-06 fixture passes |
| F2 | `evidence`, `coverage`, the manifest | T15a, T15b, T15c, T4a, T8a1, T8a2, T8c4 | OG-08, OG-19, OG-20 (stable half capability), OG-24, OG-25, OG-31, OG-35, OG-60, OG-61 | Manifest vectors agree in four constructions (T15c); a fixed directory's lens carries the vector's identity (T8a2); the OG-60 pair gives one lens (T8a2); OG-61 by fixture (T8c4) |
| F3 | Reported outcome and assessment | T4a, T8c1, T8c2 | OG-15 (reduced), OG-36, OG-59, OG-63; the Table 3d portions of the reduced OG-38 and of OG-60 | A fixture for every row of Tables 3b-ii and 3b-iii and each mixed case passes in both readers; no fixture finds `reported` rewritten |
| F4 | `authority`, `window.axis` | T4a, T8b1, T8b2, T8c2, T14 | OG-09, OG-23, OG-44, OG-51; reduced OG-38 with its Table 3d portions; the first-release portion of OG-43 | Recorded filesystem calls show nothing opened outside the configured sources (T8b2); every lens names its axis (T4a); OG-51 at each entry point of the inventory (T8b2) and from the installed command (T14) |
| F5 | `cache.hit.receipt_id`, receipt identity | T15a, T15c, T5a | OG-14, OG-16, OG-24, OG-45, OG-57 | Receipt vectors agree in four constructions; a tampered file's identity differs; no shipped component serves (T5a's inventory) |
| F6 | `history.transform.losses` | T15a, T6 | OG-03, OG-12 | A projected copy is never ruled eligible as an original; each form of `losses` validates |
| F7 | §1.3 | T3a | OG-09, OG-30 | The diff; no reader function orders two runs by `t` to state a relation |
| F8 | The Law | T3a, T16 | OG-49, and every case | The diff; T16's report |
| F9 | Reuse; `inv` restricted | T3a, T5b, T8c3, T8d | OG-04, OG-16 | The name inventory (T5b); the writer refuses `inv` for an unbound input (T8d) |
| F10 | §9, §1.2a, §10, related work | T3a, T3b | OG-49 | The diffs; a reviewer confirms questions 3 and 4 are answered by existing text (T3a) |
| F11 | `from`, `origin`, `triggered_by` | T7a, T7b, T10a, T10b, T12 | OG-01, OG-02, OG-17, OG-18, OG-30, OG-50, OG-55 | Fixtures pass; the stale-environment test passes (T7b) |
| F12 | `loss.by` | T4a, T4b, T4c, T8a1 | OG-06, OG-21, OG-46 | One fixture for each row of the defect table |
| F13 | `inv_derivation`; completeness | T7a, T10a, T10b, T8c3, T8d, T18, T17 | OG-13, OG-33 (writer's portion T10b, reader's portion T8c3), OG-37; the invocation-pair negative fixtures (T18) | T17's per-package table: each shipped writer carries the name of the derivation it uses; no fold across derivations (T8c3); the two footprint claims stated as testimony (T8d, T10b) |
| F14 | `receipt.outputs` | T10a, T10b | OG-05, OG-18, OG-33, OG-47 | A failing run's recorded write; an absent record read as unknown |
| F15 | `receipt.retention` | T15b, T11a to T11f, T17 | OG-10, OG-11, OG-29, OG-53, OG-56, OG-62, OG-64; OG-48 (the writer's channels) | A named test for each of the eleven invariants, with a stop injected after every write, rename and removal; or no destructive call where disabled, in the core (T11f) and in each installed package (T17). OG-64: the unknown-`persisted` fixture, and T16's inventory |
| F16 | Support and refusal, extension handling, independent conformance | T9, T13, T18, T17, T14, T16 | OG-28, OG-32, OG-49 | T14's report over every implementation at the candidate commit; the gate refusing without it (T16) |

_Table D-12. Gate rows to drafts, cases and evidence. A row is met when its evidence exists for the exact candidate, not when its drafts are closed. The deferred capability cases are left out of the Cases column, as none gates the freeze._

## 6. Resource requirements

The run-time lock keys of the plan's [Table 2a](../0001-task-plan.md#shared-resources), by draft. A key is taken with `git locks with` around one section of work. None is a `.holds` entry.

| Lock key | Drafts that take it | For what section |
| --- | --- | --- |
| `spec/parley-vous.graphql` | T15b, T4a, T5a, T6, T10a, T7a, T11a | Merge `main`, regenerate, commit, sync each package, commit, merge. Regeneration (`bun run generate`) needs Docker |
| `spec/parley-vous-v0.3.md` | T3a, T15a, T5a, T6, T13 | The merge of the draft's own sections |
| `crates/parley-vous-core/src/read/` | T4c, T5b, T8a1, T8a2, T8b2, T8c1, T8c2, T8c3, T12, T18; and T8b1, T8c4 and T15c only if their change lands in that directory | The merge of the draft's own change |
| None | T2, T17 and every draft that writes fixtures | The corpus: each draft writes under the case directories it owns |
| None | Every draft | `CHANGELOG.md`, Unreleased: entries are appended |
| None | T1, T3b, T4b, T7b, T8d, T9, T10b, T11b to T11f, T14, T16 | No contended resource beyond the corpus and the changelog |

_Table D-13. Run-time lock keys. Against the plan's Table 2a: the specification key loses T8c (its sentence is T3a's now), and the reader key gains T4c and T18, which the plan did not have as separate writers._

The `cargo` checks need the pinned toolchain and `wasm-tools`. T14 and T17 need the packages installed from a build, not the source tree. Neither is a contended resource across worktrees.

## 7. Revised estimates

| Original | First drafts | At `b752bd29` | Now | Parts | Why it changed |
| --- | --- | --- | --- | --- | --- |
| T3 | 12 | 12 | 12 | T3a 8, T3b 4 | Unchanged: the approved 12, with #513's 4 as T3b |
| T15 | 12 | 13 | 13 | T15a 7, T15b 2, T15c 4 | The redraft's +1 stands. The three sidecar vectors each state "no manifest" and the receipt's existing identity, which is within T15a's 7 |
| T4 | 17 | 17 | 17 | T4a 8, T4b 5, T4c 4 | Unchanged |
| T5 | 7 | 7 | 7 | T5a 4, T5b 3 | Unchanged |
| T10 | 12 | 12 | 12 | T10a 4, T10b 8 | Unchanged: the four-row `complete` table is a test within T10b |
| T7 | 11 | 11 | 11 | T7a 5, T7b 6 | Unchanged: the fold test that left T7b was small |
| T8a | 12 | 12 | 12 | T8a1 8, T8a2 4 | Unchanged |
| T8b | 11 | 12 | 12 | T8b1 4, T8b2 8 | The redraft's +1 stands |
| T8c | 13 | 16 | 19 | T8c1 6, T8c2 6, T8c3 5, T8c4 2 | +3 on the rulings: T8c3 +2 for the reader's portion of OG-33 and the fold test from T7b; T8c2 +1 for the internal testing boundary and the proof that the test policy is not selectable |
| None | None | 4 | 7 | T18 7 | +3 on the rulings: the invocation-pair rule in two readers, with ten negative fixtures |
| The sixteen others | 76 | 76 | 76 | T1 3, T2 4, T6 5, T11a 4, T11b 4, T11c 9, T11d 7, T11e 4, T11f 3, T8d 8, T12 8, T9 6, T13 3, T17 4, T14 8, T16 8 | Unchanged. T11c is kept "intact at nine hours" by the ruling, although it now also disables the old path |

_Table D-14. Estimates in hours, before review._

**Total: 210 hours for the thirty-nine drafts.** The owner approved 204 "subject to honest re-estimation of the changes below"; the re-estimation adds 6 (T18 +3, T8c3 +2, T8c2 +1). With the settled T0's 2 hours the figure is 212. The script of [section 8](#8-checks-performed) computed the sum from the `.size_hours` lines, and it agrees with this arithmetic in the filing order: 3 + 4 + 8 + 4 + 7 + 2 + 4 + 8 + 5 + 4 + 4 + 3 + 5 + 4 + 8 + 5 + 6 + 4 + 4 + 9 + 7 + 4 + 3 + 4 + 8 + 8 + 4 + 6 + 3 + 7 + 5 + 2 + 6 + 8 + 8 + 6 + 4 + 8 + 8 = 210.

**The longest path is 68 hours:** T1 (3), T2 (4), T15a (7), T15b (2), T4a (8), T8b2 (8), T8a1 (8), T8c4 (2), T8c2 (6), T17 (4), T14 (8), T16 (8). 3 + 4 + 7 + 2 + 8 + 8 + 8 + 2 + 6 + 4 + 8 + 8 = 68. The owner computed 67 over the same twelve tasks with T8c2 at 5. The script gives 68 for one reason: T8c2 is re-estimated at 6. The new edges into and out of T18 do not lengthen the path: the route through T18 and T8c3 reaches T8c2 at 36 hours, and the route through T8c4 reaches it at 42. The figure leaves out the existing issues before T17, T14 and T9, which the plan does not estimate, and every wait for a contended section. It is not a `taskalisk plan` critical path.

**Above 8 hours:** one draft, T11c at 9, kept whole by the ruling.

## 8. Checks performed

| Check | Method | Result |
| --- | --- | --- |
| Cycles | A TypeScript script, run with `bun` from a scratch directory outside the repository and not committed, read `.blocked_by` and `.children` from every draft, added the existing issues' edges of Table D-2, and ran Kahn's topological sort. Rerun after the amendments | 47 nodes, 88 edges with T8d to T18 (2026-12-10), a complete order, no cycle; the Mermaid edges equal the frontmatter edges into every draft; 210 hours; longest path 68 hours, unchanged |
| Dangling references | The same script | None missing |
| Every draft precedes the gate | The same script: the set of nodes T17 reaches backwards | Every draft but T17, T14 and T16 is before T17 |
| Redundant edges | The same script: an edge implied by another path | Ten among the drafts, each kept because it names a result the task uses directly: T2 to T4a, T5a, T6 and T11a (each also through T15a now); T4a to T8a1 and T8a2; T3a to T9; T7a to T8c3 (also through T18); T11d to T11f; T5a and T18 to T17 (also through T8c2). Taskalisk reduces them when it compiles |
| Total and longest path | The same script, from `.size_hours` | 210 hours; 68 hours, the path of section 7 |
| Filing order | A second scratch script printed the thirty-nine tasks in an order in which every blocker precedes its dependent, and refused to continue if none was ready | Thirty-nine rows, 210 hours; the rows of section 11 are its output |
| Owners | By hand, against RFC section 8 and Table 13: every gate case and reduced gate portion in Table D-11 has a named owner; every capability-only case and OG-54 reads `unassigned (deferred)` with a reason and a condition | None missing |
| SDL acceptance line | `grep` for `sync-schemas` in every draft | Present in exactly the seven SDL drafts |
| The escape in T15a | `od -c` over the matched text of the file on disk, after the amendments, with the pattern built from a shell variable | The bytes are backslash, `u`, `0`, `0`, `4`, `1` between the quotes. No other draft holds the sequence |
| The #224 sentence | `grep` for the approved sentence in T16 and here | Present, word for word |
| Mermaid | `mmdc` rendered the amended block of section 2 to a PNG, which was looked at; the figure's edges were extracted and compared with the script's edge list by `diff` | Rendered without error; 88 edges; `diff` found no difference |
| `bun run check` | Run before the commit, as a command of its own, its exit status read directly | Exit status 0 |

_Table D-15. The checks._

## 9. Taskalisk validation

`taskalisk create` was run in preview mode only, once for each of the forty amended drafts, by a scratch script that is not committed. `--approve` was never passed. No issue was created: after the runs the newest issue in the repository was still #555.

What was altered in each scratch copy so that it could parse, and only there: the title line, labels line and separator were removed; the `.id` line was removed; every `#NEW-…` placeholder was removed from `.blocked_by`; every placeholder in prose was rewritten as the plain id followed by "(unfiled)".

- **Thirty-nine task drafts:** each returned `status: approval_required` with exit status 0 and no error or warning record.
- **T11, the container:** refused, exit status 2: `create.draft_invalid`, "the draft must have .kind: task".

The owner's ruling on this evidence stands over it: "A preview with edges stripped is not evidence of DAG conformance. Recheck existing issue state and the complete proposed graph before filing." These previews show only that each body parses as a task draft. The drafts did not compile as a live graph.

### Filing mechanics

Ruled on 2026-12-09: "These are legitimate administrative adaptations, not permission to bypass graph validation."

- **The `.id` line.** The placeholder line `.id: flyingrobots/parley-vous#NEW` is stripped from a body before `taskalisk create`, which assigns the identity. The assigned identity is verified afterwards: the issue's `.id` reads `flyingrobots/parley-vous#N` for the number GitHub gave.
- **The container.** T11 is created through `gh issue create`, since `taskalisk create` makes only tasks, and is then validated with `taskalisk doctor`.
- **Order.** A prerequisite is filed before its dependent, so that every `.blocked_by` names an existing number. Section 11 is such an order.
- **Substitution.** `.blocked_by` and `.children` name assigned issue numbers only; a placeholder there is never filed. In prose, a reference to a task already filed is written as its assigned number, and a forward reference to a task not yet filed is written as its stable RFC 0001 task identifier (for example "T8a1"). No second pass rewrites prose: the complete mapping from task identifier to issue is published with T1's settlement evidence, which is how a reader resolves an identifier. "Never fabricate an issue number." No other text of an approved body changes at filing (final filing authorization, 2026-12-10).
- **The write ledger.** Each row of section 11 is recorded when its write completes, with the issue number or comment it produced, so that an interrupted filing resumes at the next row without a duplicate issue or a repeated edit. A write whose outcome is unknown is checked on GitHub before it is retried.
- **After every graph mutation,** `taskalisk doctor` runs, and a new material validation failure stops the filing until it is resolved.
- **Before the first write,** the state of each existing issue named in section 11 is read again, and a row whose issue changed since 2026-12-09 is corrected and returned to the owner before it is written.

## 10. Delta from b752bd29

What changed, by ruling of [Table 13](../0001-decisions.md#execution-gate-rulings-2026-12-09). Only these drafts changed: T1, T2, T4c, T7b, T8a2, T8b1, T8c2, T8c3, T8d, T10b, T11, T11a, T11c, T11d, T11e, T15a, T15c, T16, T17, T18.

| Ruling | Change |
| --- | --- |
| The decomposition | No structural change. T18 is stated as a child of #223, no longer as proposed |
| #224 | T16 and T1 quote the approved sentence. The #224 edit is row 45 of section 11 |
| T16's candidate | T16: the report is for the actual final pre-freeze candidate; if that differs from the commit T17 named and T14 ran, as it does once T16's own gate change merges, the invalidated evidence is re-obtained against the final candidate; evidence from an earlier commit is never attached to a later one |
| Retention between T11c and T11f | T11c: the old destructive path is disabled at its merge, with no fallback, and its Safe intermediate state, Scope, Contracts touched and Risks say so. T11c, T11d, T11e: the default-build line now reads "no destructive managed-retention filesystem call through any applicable production entry point while eligibility is unestablished". Each states that evidence accumulates meanwhile. T11c stays at 9 hours. T11 and T11a agree |
| Capability cases | Table D-11: OG-07, 22, 26, 27, 34, 39 to 42, 52 and OG-54 read `unassigned (deferred)` with reason and activation condition; OG-43's first-release portion is T8b2's, in OG-23; the deferred halves of OG-15, OG-20, OG-38 and OG-48 are marked. T2's index criterion and T17's wholeness criterion: a missing gate fixture is refused, a deferred capability fixture is not |
| OG-33 | T10b owns the writer's portion and the directory and index row and does not wait. T8c3 owns the reader's portion, over independently authored receipts |
| The invocation pair | T18 owns the line-level rule, both directions, on the five carriers, with ten negative fixtures and one implementation per reader. T8d points to it for emission, T8c3 for fail-closed fold and lookup. T4c's line now says it holds no copy |
| Output completeness with no claim | T10b: the four-row table, with no claim giving `complete: "unknown"`, superseded on 2026-12-10: no claim leaves the member out (see the amendments of 2026-12-10). T8d is unchanged: optional input members stay omitted |
| A withholding policy for tests | T8c2: a test-only policy through an internal testing boundary, exercising the real reader, with an Acceptance line that shows it refused at every released entry point by every selection mechanism |
| Table 3d's pairs | T8c2 is retitled "The reader preserves noninterference for policy-withheld runs", with its Outcome. Rows 1 to 4, 6 and 7 are named portions of the reduced OG-38 (directory T8b2's); row 5 is a named portion of OG-60, over T8a2's two stores, built once |
| Readings confirmed | T15a, T15c and T8a2 state that the TypeScript and Python constructions are corpus oracles and the production encoder is the Rust core's alone. T8b1: an unusable host context is returned to the owner at once, before the dependent reader tasks proceed |
| Edges | Added: T2 to T15a (T15a's blocker is now T2, which carries T1), T7a to T18, T5a to T18, T18 to T8c3. T18 keeps T4a and T13. T5b and T11b stay on T1 alone. T7b's reader-side fold test is T8c3's; T7b shows transport, disclosure-safe emission and exclusion from `inv` |
| A sidecar with no usable path | T15a: three vectors (`path` missing, empty, not a string): no manifest, the defect keeps its loss entry, the receipt keeps its `receipt-bytes/1` identity. T15c and T8a2 each hold a line for the behavior |
| OG-59 and Table 1d | T18: unchanged carriage or lawful omission with the limitation stated are both accepted; a required member that cannot be carried means the dependent record is not emitted; never `unknown`, never a hidden limitation |
| Filing mechanics | Section 9, and the manifest of section 11 |
| Estimates | T18 4 to 7, T8c3 3 to 5, T8c2 5 to 6. Total 204 to 210. Longest path 63 to 68 |

_Table D-16. The amendments, by ruling._

### Amendments of 2026-12-10

On the owner's [final filing authorization](../0001-decisions.md#final-filing-authorization-2026-12-10), with no other change:

- **T8d to T18.** T18 is blocked by T8d, so the core writer emits the invocation pair before the readers enforce it; T8d's filing row moves before T18's (rows 30 and 31). T18 adds that older evidence and legacy writers are read under the contracts as they stand, with no derivation name made up. 88 edges; the longest path stays 68 hours and the total 210.
- **T16.** The final pre-freeze candidate gets the complete applicable conformance run, not a selection, and the report is kept outside the revision it identifies.
- **Deferral reasons** are labelled proposed planning context (section 4).
- **References in prose and the write ledger** (Filing mechanics and section 11).

- **A2, outputs completeness** ([decisions, Table 16](../0001-decisions.md#a2-superseding-ruling-2026-12-10)). `complete` on `parley-vous.receipt.outputs` is optional: T10a declares it so and refuses `null`; T10b leaves it out when the caller makes no claim, records known outputs without a claim, and keeps a claim at the scope it was given; T8c3 tells explicit `unknown` from absence and reports absence as its own reading. No edge, task or hour changes.

### Still unresolved

- **T18 may merge before T8d.** From T18's merge a line with `inv` and no `inv_derivation` is invalid to both readers, and every writer on `main` writes such lines until T8d and the adapters land. That is what the contract says of such a line, and it is the weaker reading. If the owner wants the readers on `main` not to regress in that interval, the remedy is an edge from T8d to T18, which the rulings did not add.
- **Where Table 3d's portions are registered is the drafter's reading** of "the existing noninterference cases": the reduced OG-38 for rows 1 to 4, 6 and 7, and OG-60 for row 5. T8c2 therefore writes into directories T8b2 and T8a2 own.
- **T16 re-obtains evidence after its own merge.** The draft has T16 re-obtain what its gate change invalidates. Whether that is a rerun of T14's whole report or of the cells the change touches is left to the applicability matrix; the draft does not fix it.
- **The existing issues were not re-read.** The filing manifest takes #222's seventeen children, #223's six, and the blockers of #224, #226, #313 and #436 from the T1 proposal as read on 2026-12-09.
- **Not checked:** no `taskalisk doctor` or `taskalisk plan` run has seen these drafts as a graph; no code was read; the contracts and the RFC were read for the passages the rulings cite and not in full; the drafts were not formatted with `wide-md`.

## 11. Filing manifest

The exact ordered list of writes for the final filing authorization. Nothing in it has been written. Each `taskalisk create` row files the body of the named draft with its `.id` line stripped, its frontmatter placeholders replaced by assigned numbers and its prose placeholders by assigned numbers or, for a task not yet filed, by the plain task identifier (see Filing mechanics), applies the labels shown, and is followed by `taskalisk doctor`. Authorized by the owner on 2026-12-10: "The amended 54-row filing manifest is authorized." "Blockers" are plan ids, or existing issue numbers. "Container" is the container whose `.children` gains the task, in the row that writes that container.

| # | Write | Plan id | Exact title | Labels | Draft | Blockers | Container |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `taskalisk create` | T1 | Reconcile the live issues with the RFC 0001 task plan | `lane:inbox`, `type:task`, `documentation` | [T1.md](T1.md) | none | None |
| 2 | `taskalisk create` | T2 | The conformance corpus has a layout, a runner and a case index | `lane:inbox`, `type:enhancement` | [T2.md](T2.md) | T1 | None |
| 3 | `taskalisk create` | T3a | The specification states the Law and the RFC 0001 rules of §1.2a, §1.3, §3.3, §9 and §10 | `lane:inbox`, `type:task`, `documentation` | [T3a.md](T3a.md) | T1 | #437 |
| 4 | `taskalisk create` | T3b | The related-work note and proposal agree with their Observer Geometry source | `lane:inbox`, `type:task`, `documentation` | [T3b.md](T3b.md) | T1 | #437 |
| 5 | `taskalisk create` | T15a | The specification fixes the receipt, artifact and evidence-set identity encodings, with independent vectors | `lane:inbox`, `type:enhancement` | [T15a.md](T15a.md) | T2 | None |
| 6 | `taskalisk create` | T15b | `EvidenceManifest` is declared in the SDL as a type that is not a message | `lane:inbox`, `type:enhancement` | [T15b.md](T15b.md) | T15a | None |
| 7 | `taskalisk create` | T15c | The Rust core computes the three identities and gives every identity vector | `lane:inbox`, `type:enhancement` | [T15c.md](T15c.md) | T15a | None |
| 8 | `taskalisk create` | T4a | The lens and query schemas carry evidence, coverage, validation, loss and authority | `lane:inbox`, `type:enhancement` | [T4a.md](T4a.md) | T2, T3a, T15b | None |
| 9 | `taskalisk create` | T4b | The decision-table corpus for coverage and loss is built by hand from the contracts' tables | `lane:inbox`, `type:enhancement` | [T4b.md](T4b.md) | T2 | None |
| 10 | `taskalisk create` | T4c | Both readers refuse a lens or query that breaks a rule the schema cannot state | `lane:inbox`, `type:enhancement` | [T4c.md](T4c.md) | T4a | None |
| 11 | `taskalisk create` | T5a | `cache.hit` names its receipt by typed identity | `lane:inbox`, `type:enhancement` | [T5a.md](T5a.md) | T2, T15b | None |
| 12 | `taskalisk create` | T5b | The reader's public names call the eligibility ruling reuse | `lane:inbox`, `type:enhancement` | [T5b.md](T5b.md) | T1 | None |
| 13 | `taskalisk create` | T6 | `history.transform.losses` states what an opening line can state | `lane:inbox`, `type:enhancement` | [T6.md](T6.md) | T2, T15a | #437 |
| 14 | `taskalisk create` | T10a | The message `parley-vous.receipt.outputs` exists as a draft | `lane:inbox`, `type:enhancement` | [T10a.md](T10a.md) | T2 | #222 |
| 15 | `taskalisk create` | T10b | The core writer records its outputs under run-unique slots | `lane:inbox`, `type:enhancement` | [T10b.md](T10b.md) | T10a | #222 |
| 16 | `taskalisk create` | T7a | The schemas carry `from`, `origin`, `triggered_by`, `inv_derivation` and the input-footprint claim | `lane:inbox`, `type:enhancement` | [T7a.md](T7a.md) | T10a | None |
| 17 | `taskalisk create` | T7b | The core carries `triggered_by` to a child and no further | `lane:inbox`, `type:enhancement` | [T7b.md](T7b.md) | T7a | None |
| 18 | `taskalisk create` | T11a | The message `parley-vous.receipt.retention` exists as a draft | `lane:inbox`, `type:enhancement` | [T11a.md](T11a.md) | T2, T15b | T11 |
| 19 | `taskalisk create` | T11b | The recovery anchor is a versioned internal type | `lane:inbox`, `type:enhancement` | [T11b.md](T11b.md) | T1 | T11 |
| 20 | `taskalisk create` | T11c | The core's retention pass runs in six witnessed steps | `lane:inbox`, `type:enhancement` | [T11c.md](T11c.md) | T11a, T11b | T11 |
| 21 | `taskalisk create` | T11d | Retention recovers from an interruption in one custody | `lane:inbox`, `type:enhancement` | [T11d.md](T11d.md) | T11c | T11 |
| 22 | `taskalisk create` | T11e | History-segment retention holds the cross-custody invariants | `lane:inbox`, `type:enhancement` | [T11e.md](T11e.md) | T11d | T11 |
| 23 | `taskalisk create` | T11f | Destructive retention is enabled or disabled per custody on the evidence | `lane:inbox`, `type:task` | [T11f.md](T11f.md) | T11d, T11e | T11 |
| 24 | `taskalisk create` | T8b1 | The host establishes the local user's authority context independently of the request | `lane:inbox`, `type:enhancement` | [T8b1.md](T8b1.md) | T2 | #223 |
| 25 | `taskalisk create` | T8b2 | Every released read entry point fixes its sources by policy before any listing | `lane:inbox`, `type:enhancement` | [T8b2.md](T8b2.md) | T4a, T8b1 | #223 |
| 26 | `taskalisk create` | T8a1 | The reader states coverage, validation and loss by the contracts' tables | `lane:inbox`, `type:enhancement` | [T8a1.md](T8a1.md) | T4a, T4b, T8b2 | #223 |
| 27 | `taskalisk create` | T8a2 | The reader builds the evidence manifest over its admitted sources | `lane:inbox`, `type:enhancement` | [T8a2.md](T8a2.md) | T4a, T8b2, T15c | #223 |
| 28 | `taskalisk create` | T8c1 | The reader states reported outcome and assessment separately | `lane:inbox`, `type:enhancement` | [T8c1.md](T8c1.md) | T4a | #223 |
| 29 | `taskalisk create` | T13 | The specification says how a reader treats what it cannot fully read | `lane:inbox`, `type:task`, `documentation` | [T13.md](T13.md) | T3a | #437 |
| 30 | `taskalisk create` | T8d | The writer names its `inv` derivation | `lane:inbox`, `type:enhancement` | [T8d.md](T8d.md) | T7a | #222 |
| 31 | `taskalisk create` | T18 | The readers treat a line they cannot fully read as the extension table gives | `lane:inbox`, `type:enhancement` | [T18.md](T18.md) | T4a, T5a, T7a, T8d, T13 | #223 |
| 32 | `taskalisk create` | T8c3 | The reader folds and rules on the pair of derivation and `inv` | `lane:inbox`, `type:enhancement` | [T8c3.md](T8c3.md) | T5b, T7a, T8c1, T18 | #223 |
| 33 | `taskalisk create` | T8c4 | Every rendering of coverage carries the claim's coordinates | `lane:inbox`, `type:enhancement` | [T8c4.md](T8c4.md) | T8a1 | #223 |
| 34 | `taskalisk create` | T8c2 | The reader preserves noninterference for policy-withheld runs | `lane:inbox`, `type:enhancement` | [T8c2.md](T8c2.md) | T8a2, T8c3, T8c4 | #223 |
| 35 | `taskalisk create` | T12 | The reader resolves `from` and `triggered_by` | `lane:inbox`, `type:enhancement` | [T12.md](T12.md) | T7a | #223 |
| 36 | `taskalisk create` | T9 | The doctor's verdict names its claim and its obligations | `lane:inbox`, `type:enhancement` | [T9.md](T9.md) | T3a, T8c1, T12, #436 | None |
| 37 | `taskalisk create` | T17 | Every package is integrated at one commit with the corpus whole | `lane:inbox`, `type:task` | [T17.md](T17.md) | T3b, T4c, T5a, T6, T7b, T8c2, T8d, T9, T10b, T11f, T18, #243, #218 | None |
| 38 | `taskalisk create` | T14 | The gate set runs against every implementation | `lane:inbox`, `type:task` | [T14.md](T14.md) | T17, #226, #313 | None |
| 39 | `taskalisk create` | T16 | The release gate refuses without the release evidence report | `lane:inbox`, `type:enhancement` | [T16.md](T16.md) | T14 | None |

_Table D-17. The thirty-nine task filings, in an order in which every blocker precedes its dependent._

Then the container and the writes to existing issues and pull requests. The exact text of each is in the [T1 proposal](../0001-t1-live-issue-reconciliation.md#changes-to-existing-issues), as synchronized on the branch `rfc-0001-plan-sync`.

| # | Write | Target | What is written |
| --- | --- | --- | --- |
| 40 | `gh issue create`, then `taskalisk doctor` | New issue, T11 | Title "Workstream: witnessed retention", no labels, body of [T11.md](T11.md) with `.children` the assigned numbers of T11a, T11b, T11c, T11d, T11e and T11f |
| 41 | `gh issue edit`, then `taskalisk doctor` | #437 | Retitled "Workstream: make spec §8 and §9 normative"; `.kind: container`; `.children` the assigned numbers of T3a, T3b, T6 and T13; the "Out of scope" line on #224 replaced by the proposal's text, naming those four children |
| 42 | `gh issue edit`, then `taskalisk doctor` | #222 | `.children` gains T10a, T10b and T8d at the end of its list of seventeen |
| 43 | `gh issue edit`, then `taskalisk doctor` | #223 | `.children` becomes #288, #289, #290, #291, #292, #299, then T8a1, T8a2, T8b1, T8b2, T8c1, T8c2, T8c3, T8c4, T12 and T18 |
| 44 | `taskalisk edit --add-edge` | T16 to #224 | #224 gains T16 in its `.blocked_by` |
| 45 | `gh issue edit`, then `taskalisk doctor` | #224 | The approved line is added to Acceptance: "The corpus and the gate run again after the commit that freezes the schemas and before publication, on the artifacts to be published, and publication does not proceed unless both pass; each command is recorded with the exit status of the checker itself." |
| 46 | `gh issue comment` | #224 | The hold note of the proposal |
| 47 | `taskalisk edit --add-edge` | T11d to #435 | #435 gains T11d in its `.blocked_by` |
| 48 | `gh issue edit`, then `taskalisk doctor` | #440 | The scope line of the proposal, naming T7a, T7b and T12 |
| 49 | `gh pr comment` | PR #414 | The amendment note for ADR 0005 |
| 50 | `gh pr comment` | PR #415 | The amendment note for ADR 0006 |
| 51 | `gh pr comment` | PR #417 | The amendment note for ADR 0008 |
| 52 | `gh pr comment` | PR #363 | The hold note |
| 53 | `gh pr comment` | PR #447 | The hold note |
| 54 | `taskalisk plan` | The whole graph | Compiles the graph; its findings are returned to the owner, and its critical path replaces the hand-computed one |

_Table D-18. The container, the existing-issue writes and the final compile. Fifty-four writes in all. #513 is not written: T3b's pull request closes it. #226, #313, #436, #243 and #218 are not written: each becomes a prerequisite through a new task's own `.blocked_by`._
