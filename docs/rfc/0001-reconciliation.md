# RFC 0001: reconciliation report

Status: **report**, 2026-12-07. This is deliverables 1 and 2 of the reconciliation assignment: the Editor's edition of [RFC 0001](0001-observer-geometry-compatibility-and-evidence-semantics.md) and [ADR 0010](../adr/0010-observer-geometry-compatibility.md) checked against the repository and the research sources, and the findings of two independent reviews with a disposition for each. It changes no schema, spec text or code.

Everything was checked at `origin/main` `e0551efa`. The branch `og-compat-rfc` differs from it only in documents.

## Contents

- [Summary](#summary)
- [Release status](#release-status)
- [The unreadable-receipt defect](#the-unreadable-receipt-defect)
- [Where the repository disagrees with the Editor's edition](#where-the-repository-disagrees-with-the-editors-edition)
- [The six editorial interventions](#the-six-editorial-interventions)
- [The gate, row by row](#the-gate-row-by-row)
- [Review findings and dispositions](#review-findings-and-dispositions)
- [What was not checked](#what-was-not-checked)

## Summary

- **The Editor's edition holds up.** Its six interventions are each right against the spec, the SDL and the definitions. None is withdrawn.
- **The suspected defect is real.** A reader with an unreadable receipt in scope writes `loss.bound: none`. It was run in the TypeScript reader and read in the Rust core.
- **Five facts about the repository change what a rule can require.** They are R1 to R5 below. The Editor's edition could not have known them: it says it did not inspect the repository or the earlier ADRs.
- **Two reviews made 49 findings.** 40 are accepted, in whole or in part, into the reconciled text or a named task. 9 rest on a choice only the owner can make. No finding is rejected, though four requested remedies are declined, with reasons, at the end of the findings section. Eleven choices in all are returned to the owner.
- **No normative requirement was weakened.** Where the reconciled text narrows a claim (`stable` must be `unknown`; a stream projection's source is unbound; a listing is not a witness of absence), the wider claim could not be supported by anything the first release ships.
- **The gate cannot be shown in full before the freeze**, in two places: F4's noninterference needs a policy that excludes something, and F5's serving obligations need a component that serves. Neither exists. The [traceability matrix](0001-task-plan.md#traceability) says what can be shown instead.

## Release status

Verified on 2026-12-07, a second time, after the Editor's edition was received.

| Check | Command | Result |
| --- | --- | --- |
| Released schema snapshots | `ls schemas/released` | No such directory |
| Draft schemas | `ls schemas` | 17 `parley-vous.*.schema.json` files, each `1.0.0`, each under Unreleased in `CHANGELOG.md` |
| npm | `npm view parley-vous version` | 404 |
| PyPI | `GET pypi.org/pypi/parley-vous/json`, `…/parley-emit-py/json` | 404, 404 |
| crates.io | `GET crates.io/api/v1/crates/parley-vous`, `…/parley-vous-core` | 404, 404 |
| Tags | `git ls-remote --tags origin` | Only `parley-emit-v0.2.2` to `v0.4.0` and `parley-read-v0.1.0` to `v0.2.0` |
| Former packages | `npm view @flyingrobots/parley-emit version`, `…/parley-read version` | 0.4.0 and 0.2.0, still published |
| Release work | `gh api …/issues/224`, `…/363` | #224 open; PR #363 open, draft |

_Table 1. Release status. Nothing under the name `parley-vous` is public. The two former packages are, and carry `parley.*` schema ids; their contracts are untouched by anything proposed._

Public API surface that the proposals rename or change, all unpublished under the new name: the TypeScript reader's `Replay`, `Bundle.replay`, the `replay` member of an opened record and the `replay_unavailable` detail; the Rust core's `Replay`, `ReplayReason`, `Ruling`, `Load::replay_of` and its `replay_unavailable` count.

## The unreadable-receipt defect

The original RFC inferred this from documentation. It is now shown.

A test run against the TypeScript reader's own entry point (`queryReceipts`), with two well-formed receipts in one repository's receipt directory and the second made unreadable (`chmod 000`), printed:

```text
load.defects: [{"code":"receipt.unreadable","run":"01M81P0Q7R3T5W8Y9Z2B4D6F8H"}]
lens.loss: {"bound":"none","excluded":0,"folded":0}
lens.runs: ["01M81NYC9E28S33150VJB8ZP7E"]
own-run events: ["run","query","lens","end"]
warnings: []
status: 0
```

The load knew. The lens said nothing was left out, the read's own run carried no warning, and the exit status was 0.

- **Cause.** `buildDigest` takes `excluded` as the ranking's length less the entries kept, and writes `none` when that is 0 (`packages/parley-vous/src/read/digest.ts`, the `loss:` line). The ranking is built from the bundles that loaded. A file that did not load is in `load.defects` and nowhere else.
- **The Rust core** computes the bound the same way (`crates/parley-vous-core/src/read/lens.rs`, `LensLossBound::None` when the ranked count less the kept count is 0), and keeps `ReceiptUnreadable` in `Load.defects`. This was read, and confirmed independently by the Codex review; it was not run.
- **Related, and not on the lens either:** a record with no usable `t` is outside every window and is counted only in the API's `undated`; a line held back for a number the reader cannot represent, or for nesting beyond its limit, gets a warning on the read's own run because "the lens has no field for it" (`read/query.ts`).
- **Not done.** The reproduction is a scratch test outside the repository (`/tmp/pv-repro/og06.test.ts`). It is not committed: a failing test on a document-only branch would break the gate, and writing it into the suite is the first acceptance criterion of task T2.

## Where the repository disagrees with the Editor's edition

Each is a fact the Editor's edition did not have, with its source. The mark is the one used in the reconciled RFC.

**R1. ADR 0006's ruling forbids a single `cause` field.** [A1]

- Editor's edition, C7 and D4: adopt "optional `cause` on bootstrap/head per ADR 0006 option C"; "This revises the implementation timing of ADR 0006, not the intended distinction between relations."
- ADR 0006, "The owner's decision", 2026-12-05 (`origin/research-causal-links:docs/adr/0006-causal-invocation-links.md`): "When standardizing, distinguish caused by …, triggered by …, derived from … and correlated with …; do not collapse them into one `cause` field."
- The same record, "Limits": the stale-environment problem, the fold interaction and the member's name "would all need closing before option C".
- Consequence: the ruling is revised in more than timing, and the member cannot be named `cause` without overruling it. Returned to the owner with a proposal (`triggered_by`).

**R2. Retention already ships, in every writer.** [A2]

- Editor's edition, C8 and §9: aligns "#435 / PR #447, reader-receipt retention" and offers "disable destructive protocol-managed retention in the first release".
- Spec §5.1 is normative today: "A conforming program **MUST** state a retention policy and **SHOULD** enforce it by count, age or total size."
- `packages/parley-vous/src/write/tool.ts`, `retain`: deletes the receipt and its sidecar directory, then records one `receipt.step`. `packages/parley-emit-py/parley_emit.py` does the same. `packages/parley-vous/src/write/history.ts` deletes history segments.
- `crates/parley-vous-core/src/write/retain.rs` is much closer to C8 already: a declared `delete` effect, a lock, an atomic move aside, a check under the quarantine name, recovery of an interrupted pass. It also records a `receipt.step` after the fact.
- Spec §5.4 makes no `fsync` or power-loss promise for a receipt, so "durable intent" needs a stated meaning.
- Consequence: F15 changes the default behaviour of every run of every writer. Returned to the owner with a recommendation (conform in the core; the legacy writers run on the core or stop deleting).

**R3. `history.transform` is an opening line, written before what it describes.** [Δ29]

- Editor's edition, C11: the record "MUST carry … an admitted source reference"; the transformed copy is identified separately by its bytes.
- SDL, `HistoryTransform` (lines 638 to 651): "The opening line of a projected copy of a run on the shared history stream … Stream only: the receipt copy is never projected and never carries this line." Its `sha256` is of "the transform's source text".
- Consequence: the source receipt has no identity yet when the line is written; the copy is not one byte sequence; the writer cannot know what an arbitrary function will remove. The reconciled C11 says what an opening line can state.

**R4. The lens already has the three-way outcome, and it is an inference.** [B2]

- Editor's edition, C10 and D8: rename to `reported_succeeded` and `reported_failed`, and add a not-established posture.
- SDL, `RunSection` (lines 550 to 578): `outcome` is `failed`, `undetermined` or `succeeded`, with a required `reason` when undetermined, from a closed set of two. Its description: "What the records in the window establish about the run … It is the window's verdict".
- `packages/parley-vous/src/read/rank.ts`, `runOutcomes`: an `error`, a `startup.failed` or a non-zero `end` makes a run failed, and that wins over an `end` of `0`.
- Consequence: the not-established posture exists; the open questions are the names and what happens when records disagree. Returned to the owner with a mapping table.

**R5. Nothing emits `cache.hit` or serves a cached answer.** [B6]

- Editor's edition, C9 and F5: "verification before serving"; "use the verified bytes or an appropriately pinned handle".
- The repository: `cache.hit` appears in the schemas and in the readers' ranking and folding of records other programs wrote. No writer has a short-circuit. The reader ships a ruling on whether a bundle would be eligible, and opens records by `(run, seq)`.
- Consequence: F5's behavioural half binds nothing that ships, and nothing supplies the "expected commitment" that C9 requires before a reuse. Returned to the owner.

Smaller corrections, each made in the reconciled text:

| Mark | Editor's edition | Repository | Source |
| --- | --- | --- | --- |
| Δ26 | "The spec must explicitly settle the allowed framing before freeze" | Largely settled: only LF ends a line; nothing follows `end`; a final line with no LF is ignored | Spec §1.4, §3.3, §5.1, §5.4 |
| Δ19 | `inv_derivation` on "the head and relevant invocation records" | `inv` has five carriers; the reader folds on the bare value; three writers, three derivations | SDL lines 124, 174, 349, 366, 575; `CHANGELOG.md` on #339 and #293 |
| Δ30 | "Widening a closed set … may require a major version" | It is a major | Spec §4.5 |
| Δ30 | "define extension and capability negotiation behavior" | Every object is already open except `_schema`; §4.5 already says when a new value is a minor | Spec §4.5 |
| Δ28 | The doctor may say `CONFORMS` only for a fully established claim | Today `passed` alone selects the label, with `partial` lines beside it | `scripts/doctor.ts`, line 470 |
| None | C7: "a wall-clock axis" on the window | The window is two inclusive millisecond bounds over `t`, and on a drill-down it "selects nothing" | SDL lines 474 to 479, 510 |

_Table 2. Smaller corrections._

## The six editorial interventions

| # | Intervention | Verdict | Checked against |
| --- | --- | --- | --- |
| 1 | The coverage denominator must not be what loaded | Correct, and it is the confirmed defect. Strengthened: the inventory states its basis, because a listing is not a witness of absence | `digest.ts`; OG III, negative witnesses |
| 2 | Authority: changing evidence outside the authorized surface must not change the disclosed result | Correct. Restated over two stores and every channel so that a test can decide it; `not_permitted` entries made a function of policy alone, since as drafted they broke the rule | OG III, authority-blocked support; adversarial findings 16, 17 |
| 3 | A producer need not finish before its output is consumed | Correct. It has a consequence the edition missed: a streaming consumer cannot know the `seq` of a record not yet written, so the slot's scope is returned (A3) | Spec §1.3 |
| 4 | Typed, domain-separated identities with independent vectors | Correct. The construction is implemented three ways and agrees. One cost is stated: `shasum` alone no longer prints a receipt's identity | [Contracts](0001-contracts.md#test-vectors) |
| 5 | An original and a projection sharing `(run, seq)` do not conflict | Correct, and it matches the reader, which prefers the least-projected copy. For a stream projection the copy's identity is `(run, transform.sha256)`, not a byte commitment | Spec §8; `read/load.ts`, `foldProjections` |
| 6 | A capability that violates the core conforms or is disabled | Correct. It reaches retention in all three writers, not only the reader work named | R2 |

_Table 3. The interventions._

## The gate, row by row

| Row | Finding |
| --- | --- |
| F1 | Sound. Needs the decision table; `none_in_scope` as worded was unreachable or reachable by declaration |
| F2 | Sound. `stable` cannot be asserted by anything that ships; the manifest encoding is proposed and vectored |
| F3 | The posture exists; the names are contested (R4) |
| F4 | Members are sound. The behaviour can be shown only in reduced form before the freeze |
| F5 | The identity contract is settled. The serving half binds nothing, and the expected commitment has no source (R5) |
| F6 | Sound once reshaped to an opening line (R3) |
| F7 | Sound. `seq` orders records, not effects; the existing "ordering across runs MAY use `t`" goes |
| F8 | Sound. An addition is proposed, since the text forbids only a stronger claim and defines no order (B3) |
| F9 | Sound. The rename's reach is inventoried |
| F10 | Sound. Closed by review of text |
| F11 | Sound, but the member's name is contested (R1), and the slot's scope is open (A3) |
| F12 | Sound, and necessary: `loss.by` is not safe to ignore, so it could not be added later as a minor |
| F13 | Sound. A member required when another is present cannot be stated by the generator's `@parley_vous_when`; it is a reader check unless the pinned generator gains a directive |
| F14 | Sound. Completeness does not cover anchors, and says so |
| F15 | Sound, and larger than drafted (R2) |
| F16 | Sound. Needs a pass condition; the task plan gives one (T14, T16) |

_Table 4. The gate._

## Review findings and dispositions

Two reviews were run on the Editor's edition as received, each without sight of the other or of this report. Dispositions: **Accepted** (in the reconciled RFC or contracts file, at the mark shown), **Task** (an acceptance criterion of the named task), **Owner** (returned, with the choice's id).

### Independent Codex review: protocol and implementation

Run with `codex exec` in a read-only sandbox over the repository. Its full text is kept at `/tmp/pv-review/codex-findings.md`.

| # | Severity | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | Major | An unreadable receipt yields `none` in both readers | Accepted, Δ1. Run in TypeScript as well |
| 2 | Blocker | The predicate for assigning a receipt identity is underspecified | Accepted, Δ26: the framing test |
| 3 | Blocker | The manifest has no wire format; copy identity is unresolved | Accepted, Δ9, Δ27; encoding returned as A4 |
| 4 | Blocker | `cache.hit.receipt_id` has no source of trust and no serving path | Owner, B6 |
| 5 | Major | `inv_derivation` must change emission, folding and comparison together | Accepted, Δ19; T8c, T8d |
| 6 | Major | The rename reaches several contracts | Accepted, Δ20; T5 |
| 7 | Blocker | Authority must enter before acquisition | Accepted, Δ12; T8b |
| 8 | Major | Coverage and loss rules do not determine a result | Accepted, Δ8, Δ10 |
| 9 | Major | The occurrence vocabulary lacks legal combinations and a graph contract | Accepted in part, Δ3; the rest is Task T7, T10, T12 |
| 10 | Blocker | The change to ADR 0006 is substantive | Owner, A1; the amendment record is in ADR 0010 |
| 11 | Blocker | Managed retention already deletes before it records | Owner, A2; Δ24, Δ25 |
| 12 | Major | The projection opens before its source or losses are known | Accepted, Δ29 |
| 13 | Major | The old outcome is an inference; a rename would misstate it | Owner, B2 |
| 14 | Major | The doctor needs a claim model | Accepted, Δ28; T9 |
| 15 | Major | §4.5 decides versions, not extension handling | Accepted, Δ30; the extension table |
| 16 | Major | ADR 0005 and 0008 already bind exact bytes | Accepted: the amendment records in ADR 0010 |
| 17 | Major | The gate has no pass condition | Accepted, Δ31; T14, T16; the matrix |

_Table 5. Codex findings._

### Adversarial review: Observer Geometry, epistemics, authority, privacy

Run by a separate agent with no context from this work, given the two documents and the three papers' sources and told to read the definitions first-hand.

| # | Severity | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | Blocker | `none_in_scope` is an absence claim with no negative witness | Accepted, Δ6: `coverage.basis`. The posture's name is kept; it is stated as relative to the basis |
| 2 | Blocker | `reported_*` relabels a reader's verdict as testimony | Owner, B2 |
| 3 | Blocker | The Law forbids only overreport and defines no order | Owner, B3, with the proposed addition and orders |
| 4 | Major | Loss kinds mix four things; "Support" has no carrier | Accepted in part, Δ2 (the mapping); the missing carrier is Owner, B4 |
| 5 | Major | The footprint omits anchors | Accepted, Δ17 |
| 6 | Major | `inv`'s presence is an unlabelled completeness claim | Accepted, Δ18, Δ32 |
| 7 | Major | The window's shape cannot hold a frontier | Accepted, Δ23, Δ9, Δ32 |
| 8 | Major | "Compatibility" is undefined | Accepted, Δ2: Table 0; case OG-49 |
| 9 | Minor | Term drift, six instances | Accepted, Δ5, Δ22, Δ25; the status vocabulary is Task T3 |
| 10 | Blocker | `none_in_scope` contradicts itself; no legal combinations | Accepted, Δ10 |
| 11 | Blocker | A scope narrowed by authority is invisible | Owner, B5 |
| 12 | Major | Unknown and withheld are not representable everywhere | Accepted, Δ10, Δ13, Δ29 and the contracts file |
| 13 | Major | `stable` and the immaterial-defect escape are self-certified | Accepted, Δ7, Δ8 |
| 14 | Major | `identified` identifies the description, not the evidence | Accepted, Δ7, Δ32 |
| 15 | Major | `cache.hit.receipt_id` has no independent supplier | Owner, B6 |
| 16 | Blocker | `not_permitted` contradicts noninterference | Accepted, Δ11 |
| 17 | Major | The noninterference rule is not well-formed | Accepted, Δ12, Δ4 |
| 18 | Major | `budget.ms` turns timing into semantics | Accepted, Δ15 |
| 19 | Major | A reuse lookup is an existence oracle | Accepted, Δ21 |
| 20 | Major | Derived records do not inherit authority | Accepted, Δ14 |
| 21 | Major | `on_behalf_of` is unsafe as specified | Accepted, Δ16 |
| 22 | Major | `local-user` is not a coherent policy identity | Owner, B7 |
| 23 | Major | Tombstones against C4 | Accepted, Δ25 |
| 24 | Minor | Non-disclosing variants must be fixed by policy | Accepted, Δ13 |
| 25 | Major | `receipt_id` is an unsalted commitment to guessable bytes | Accepted, Δ27 (the limit is stated). No domain is reserved: `over` is reserved-open, so a keyed domain is a minor later |
| 26 | Major | Retention records index what was deleted | Accepted, Δ25 (the limit is stated); exact subjects is Owner, B9 |
| 27 | Major | The manifest is an inventory and an activity signal | Accepted, Δ9 |
| 28 | Major | `from` and `cause` have no writer-side rule | Accepted, Δ4 |
| 29 | Major | Output digests have no withheld variant | Accepted, Δ17 |
| 30 | Minor | Query records: inferred `cwd`, verbatim `note`, no case for the default | Accepted in part: OG-44. The `cwd` and `note` questions are Task T4 |
| 31 | Major | Six cases are not decidable as written | Accepted, Δ32, Δ33 |
| 32 | Major | Fourteen obligations have no case | Accepted, Δ33, except three deferred to Task T3 with the status vocabulary: rejected against absent evidence, blocked against unverifiable, and stale as a modifier |

_Table 6. Adversarial findings._

Where the reviews and this report disagree:

- **The adversarial review asks to rename `none_in_scope` or drop it.** Kept, with the basis stated beside it. A reader over an immutable snapshot can one day support the posture, and a closed set that lacks its strongest value would need a major version to gain it.
- **The adversarial review asks to reserve a keyed identity domain now.** Not reserved. The owner's instruction is not to treat a reserved name as a compatible addition, and the proposal makes `over` reserved-open, which is the mechanism that makes a later domain compatible.
- **The adversarial review asks for a discriminator on every loss entry** (coarsening, declared loss, blocked, refuting). Not added: it is a fixed function of `kind`, stated once in Table 0.
- **The Codex review asks that serving be "explicitly disabled" if outside the release.** There is nothing to disable. The reconciled text says that nothing serves, and what the first server must check.

## What was not checked

- The proofs in any paper, and the research beyond the definitions of Observer Geometry I to III.
- Whether the Rust core shows the defect when run. It was read.
- Whether any proposed SDL generates: `bun run generate` needs Docker and was not run, so no directive form in the contracts file is confirmed by the generator.
- The Python and WebAssembly adapters, beyond locating the Python writer's deletion.
- The current Test Plan section of each issue a task would amend.
- The reviews' own claims, except where this report cites a source for the same fact. In particular the adversarial review's line references into the papers were not each re-read.
- Neither review has seen the reconciled text. Owner decision D11 asks for both before ratification; whether a second round on the reconciled text is wanted is the owner's call.
