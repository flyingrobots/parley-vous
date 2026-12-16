# RFC 0001: reconciliation report

Status: **report**, 2026-12-07, with rounds 2 and 3 and the [third review round](#third-review-round) (2026-12-08) appended. This is deliverables 1 and 2 of the reconciliation assignment: the Editor's edition of [RFC 0001](0001-observer-geometry-compatibility-and-evidence-semantics.md) and [ADR 0010](../adr/0010-observer-geometry-compatibility.md) checked against the repository and the research sources, and the findings of two independent reviews with a disposition for each. It changes no schema, spec text or code.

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
- [Round 2 reviews](#round-2-reviews)
- [Round 3](#round-3)
- [Third review round](#third-review-round)
- [The closure review](#the-closure-review)
- [The final design review](#the-final-design-review), with [the ratification](#the-ratification)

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

## Round 2 reviews

The owner ruled P1 yes: both reviews again, on the exact amended revision. Both read commit `3c154ff5` on 2026-12-07, which holds the round 2 rulings applied to the RFC, the contracts file, ADR 0010, the decisions file and the task plan.

- **Codex** (`codex exec`, read-only sandbox, prompt in the session's scratch directory): 21 findings, 4 blockers. Its verdict: "Hold ratification and schema freeze."
- **Adversarial review** of Observer Geometry fidelity, epistemics, authority and privacy, by a separate agent given the code and the documents and none of this report's conclusions: 17 findings, 2 blockers.

Both recomputed the identity vectors they checked and got the published values. Neither has read the text as changed in response, which is the commit that adds this section.

### A correction to round 1

The summary above says "No normative requirement was weakened." That was false in two places, both found by Codex in this round:

- **The framing test.** The Editor's edition says in C9: "Reject trailing bytes or extra records for this identity contract." Round 1's test read only the first and last lines and gave an identity to a file with a second run's records or a second `end` between them. The test now reads every line.
- **`whole` without a snapshot.** The Editor's edition says in C2 that "an unestablished snapshot prevents a whole-scope claim". Round 1's decision table allowed `whole`, and so `none_in_scope`, while every first-release lens says `stable: unknown`. That is now returned to the owner as U4, not decided.

### Codex: protocol and implementation

| # | Severity | Finding, in brief | Disposition |
| --- | --- | --- | --- |
| 1 | Blocker | Recovery cannot find an intent whose pass deleted every part; an abandoned lock stops every pass; the writer records after unlocking; history retention takes no lock | Accepted. Contracts: the ordered pass, the order fixed, history retention locked, recovery writes its own intent. How the next pass finds an unsettled intent is returned as **U5**. OG-56 added. ADR's "conform or disabled" made precise |
| 2 | Major | `persisted` outside the phase guards; append failure unspecified | Accepted. Failed or uncertain append stops the pass with status `4`; `persisted` reserved-open, absence `unknown`, describes the procedure. Level still **U1** |
| 3 | Blocker | Retention subjects underdefined; counts promised where the policy may forbid them; RFC examples disagree with the contract | Accepted in part. Subject coordinates per kind, slot unique per intent, one outcome per slot, presence of partial bundles defined, counts only where the policy permits. The RFC's examples keep the Editor's spellings under Δ37's note |
| 4 | Blocker | "Status is a number" admits values the `end` schema forbids; tool-owned `end`/`error` affect the verdict today; missing lifecycle rows; U3 against §3.3; actual exit status | Accepted. Only protocol records by `_schema.id` count (a defect in both readers today, fixed by T8c); `end_unusable` by schema; rows for two terminal records and for a tool-owned status; U3 now names the §3.3 sentence it needs; the exit-status comparison assigned to the doctor (T9) |
| 5 | Major | `reported` classifies; "first copy" not portable; fold on `source` breaks folding; ranking claim wrong; support references after budget | Accepted. `reported.terminal` transcribes; conflict gives every status and no winner; fold names its members and excludes `source`; ranking as today. The support-references point is accepted in part: the lens names records up to its budget and the manifest beyond it; a fuller rule is left to T4 |
| 6 | Major | `forbid` undeclared; `forbidOtherwise` negates the whole list; directive not `repeatable`; a sibling rule may be expressible | Accepted. Every such rule is a named reader check with a negative fixture per member until T4 shows a lowering. The claim that the sibling rule is inexpressible is withdrawn |
| 7 | Major | Second binding versus mirrored copy versus restatement; illegal output combinations; several `complete`; run-id collision | Accepted. Binding defined; Table 5a of legal combinations; `complete` per record, last record's for the run; colliding heads are a conflict |
| 8 | Major | One resolution table cannot serve `from` and `triggered_by`; one-sided presence; OG-55 needs stdout | Accepted. Tables 1b and 1c; one-sided presence is not a conflict, as the A1 ruling binds carriers that both carry it; OG-55's fixture holds captured stdout |
| 9 | Blocker | Manifest entries have no source; equal receipts in two sources block encoding; swaps undetected; population undefined | Accepted. Entries name `source` key and `unit`; sources have keys; population fixed before loading; non-UTF-8 names leave the manifest unbuilt. V3 to V5 are of the old shape and are to be rebuilt in T15 |
| 10 | Major | ADR omits the declaration and interim encoder; `closed` does not change a digest; T15 may close on a refusal; OG-54 in F2 | Accepted. ADR states both; the manifest is a canonical format outside §4.5's message rule, with a new domain for a new shape; a refusal stops T15 for the owner; OG-54 moved out of F2 to a later gate |
| 11 | Major | Framing disagrees with C9; retention's check is not the same test | Accepted. Full-read framing test; retention's check kept separate. See the correction above |
| 12 | Major | Requested and effective authority conflated; `narrowing` on the query; C4 required authentication beyond D9; U2 | Accepted. `RequestedAuthority` on the query, `narrowing` on the lens only, Δ16 narrowed to "where the policy requires". U2 revised and returned |
| 13 | Major | The no-index ruling is lost in F5, the ADR and T5 | Accepted. Stated in C9, the contracts, D5's note and T5, with a release-surface inventory (OG-57) |
| 14 | Major | `whole` without a snapshot; contradictory `not_permitted` rows; aggregates; reader limits labelled invalid; two defects missing; OG-06 against the no-entry row | Accepted. **U4** returned; Table 3a rebuilt; `excluded` and `folded` pinned; reader limits `unavailable`; `line.blank` and `copies.projected_disagree` placed; OG-06 tests the no-entry row |
| 15 | Major | Table 0a's last column is false as a wire rule | Accepted. Rebuilt: every value written only when its rule yields it. Returned to the owner for exact review |
| 16 | Major | Closed sets a foreseeable value would widen; `alg` against a sha256-only format; Table 1a's blanket yes | Accepted in part. `quantity` and `origin` made reserved-open; `hex` generalised; Table 1a narrowed; per-field fallbacks added for scope, unit, kind and custody. Not done: a written decision per field on snapshot and axis semantics beyond the fallback, left to T13 |
| 17 | Major | Window semantics unpinned; "last statement wins" against §2.2; derivation without `inv`; T8d missing from F9 | Accepted. `writer_t` carries today's `QueryWindow` meaning; one finalisation; orphan and disagreeing derivations defined; T8d added to F9 |
| 18 | Major | Cases with no observable result in the first release; doctor claim scoping | Accepted. OG-15 and OG-20 split into reduced and capability halves; OG-49 has a named reviewer and an inventory; T9 shows a narrow claim passing where a broad one refuses. OG-23, OG-43 and OG-44 were already in the gate set |
| 19 | Major | Missing prerequisites; T14 runs every case everywhere; T16 binds no artifact digests and no rerun | Accepted. Edges T15 to T6, T8b to T8a, T8c and T12 to T9; new T17 (integration and applicability matrix); T16 binds artifact digests, refuses undisposed findings, reruns after the freeze commit |
| 20 | Major | The review record ran ahead of the evidence; options table reads as accepted | Accepted. This section is the record; the ADR's option row says proposed |
| 21 | Minor | A3 names the wrong sentence; `T-ID`; stale counts | Accepted. The superseded sentences of the Editor's edition stay in place, marked, by this document's convention; the rest fixed |

### Adversarial: Observer Geometry, epistemics, authority, privacy

| # | Severity | Finding, in brief | Disposition |
| --- | --- | --- | --- |
| 1 | Blocker | A retention count shown to an observer depends on unauthorized subjects | Accepted. Counts only where every subject is authorized and only disclosure is restricted; otherwise nothing; OG-48 tests two stores |
| 2 | Blocker | `not_permitted` makes every narrowed answer `partial` and substitutes scopes | Accepted. Narrowing is `authority.narrowing` alone (Δ40); `not_permitted` kept for an operation inside the scope; OG-39 reworded |
| 3 | Major | `reported` classifies tool-owned statuses; "absent" swaps "not in the window" | Accepted. `terminal` transcribes with `code`; a tool-owned status is `not_established`, `tool_defined_status`, a behaviour change from today; `none_in_window` |
| 4 | Major | Conflicting copies: the reader picks a winner | Accepted. `codes` lists every status; ledger kind `conflicting`, never `invalid` |
| 5 | Major | `supported` claims too much and collides with an Observer Geometry term | Accepted. Renamed `matched`, scoped to holdings; `matched_unchecked` for no digest; `triggered_by` resolves only to `held` |
| 6 | Major | The closed four-value set cannot carry custody or withholding | Accepted. Reserved-open, with `not_retained` and `withheld`; `invalid` narrowed to a `seq` disagreement |
| 7 | Major | Table 0a's weakenings are not weakenings | Accepted, with Codex 15. `not_assessed` added as a reason |
| 8 | Major | A retention record leaks when queries ran | Accepted. Written only to channels on which every subject could be disclosed, never to the stream otherwise; counts-only where that cannot hold. Declined in part: the keyed or salted identifier, as round 1 declined a keyed domain before the release |
| 9 | Major | `observed_absent` ignores quarantine names and copies | Accepted. The lookup rule covers every name in the custody and the commitment |
| 10 | Major | A default is recorded as a request; the library enforces nothing | Accepted, with Codex 12. `source: defaulted`; the library refuses a policy it does not implement |
| 11 | Major | U2 is neither checkable nor safe | Accepted. U2 revised to checkable facts and returned with three options; refusing `on_behalf_of` under a default is offered as option b, because it would amend B7(ii) |
| 12 | Major | `cache.hit.receipt_id` does not say it is unverified | Accepted. Identification only in this version, normatively; a verified variant is a later member; OG-57 |
| 13 | Minor | `persisted` vouches for itself | Accepted, with Codex 2 |
| 14 | Minor | A tool's own `error` drives the assessment | Accepted, with Codex 4 |
| 15 | Minor | Slot rules disagree about restatement | Accepted, with Codex 7 |
| 16 | Minor | Stale "small orders"; Δ7 overstated | Accepted. Both fixed; OG-25 reworded |
| 17 | Minor | The record claims reviews and independence not yet established | Accepted. The vectors are now called corroborating, not independent, until T15 commits them and someone else rebuilds them |

The adversarial reviewer wrote one scratch file outside the repository to check the vectors; it changed nothing in the repository.

### What this round leaves

- **Two new questions for the owner**, U4 and U5, beside U1 to U3, in the [decisions file](0001-decisions.md#open-after-round-2). U2's options changed.
- **Table 0a**, rebuilt for the second time, is again for the owner's exact review.
- **No reviewer has read the changes made in response.** They touch most of the contracts file. A third round, at least on the contracts file's Tables 1b, 1c, 3, 3a, 3b and 5a, the retention record and the manifest, is advisable before ratification; whether to run one is the owner's.
- **Not checked in this round:** the generator (still not run); the Python and Rust readers' outcome logic beyond the lines cited; the Observer Geometry papers beyond Table 0; whether the U5 proposal survives a concurrent pass.

## Round 3

The owner ruled on U1 to U5 and R1 to R3 on 2026-12-08, having read the RFC and the contracts file at `a6a04ba6`. The rulings are recorded in the [decisions file](0001-decisions.md#round-3-rulings). This section says what was done with them and what that raised.

### Where the recommendation was wrong

- **U2.** The recommendation was a default `local-user` read bounded by configuration files the user owns. The owner overruled it: no component can infer a trusted context from a command having been launched, so there is no default at all. The recommendation rested on ergonomics and had no answer to the relay case it had itself described.
- **U1.** The recommendation's rationale said that no test can establish persistence across power loss, as though that were a reason not to sync. The owner corrected it: the order of calls and the handling of a failed sync can be tested. The ruling keeps the recommended option for a different reason, that the first release does not need the wider contract.
- **Retention lookup.** The contracts file matched a bundle by a commitment that covers only the receipt file. The owner found it. The lookup is now by part.
- **`evidence.identity`.** The contracts file said the choice among the three values was "fixed by the policy, never by what was found", which let a policy decide that an identity had been computed. The owner found it.
- **Table 3a.** The table had no row for a loss of unknown kind with an exact count. The owner found it.

### What applying the rulings changed beyond their words

The rulings say what each contract must achieve. These are the shapes written to achieve it. None was ruled, and each is listed in the decisions file for the owner:

| Ruling | Shape | Why this one |
| --- | --- | --- |
| R1, limitations of unsupported records must survive | `validation.unvalidated` on the lens; terminal `not_interpreted`; reason `records_not_interpreted` | Round 2 let a terminal record at an unknown version read as `none_in_window`, which states that the window holds no terminal record. That is the silent discard the ruling forbids |
| R1, reconcile `not_assessed` | A status | "Applied and yields neither" and "not applied" are different acts of the reader; a reason under `not_established` would report an examination that did not happen |
| R1, Table 3a total | Two rules, one for `examined` and one for `loss.bound`, over three groups of kinds | One first-match table could not keep quantity, kind and examination independent |
| R1, Table 3a total | `not_permitted` moved to the kinds that leave a unit unexamined | A unit the policy forbade opening was not examined; leaving it with `redacted` let `whole` stand over it |
| U3, preserve the error reference | `support` on the assessment | `reported.source` names terminal records only, and this row has none |
| U2, typed refusal | Three error codes | The ruling requires a typed refusal and does not name it |
| U5, anchor | The anchor names the run and its receipt, not the intent's `seq` | A recovering pass appends settlements before its own intent and the anchor is never rewritten |
| U5, part identity | `parts` required on every outcome | A subject's outcome is derived, and a reader must be able to see from what |

_Table R3-1. Shapes proposed in applying round 3._

### What was not done

- **The spec was not edited.** The ruling says to add the clarification to §3.3. The sentence is written in the contracts file and assigned to T8c. Editing `spec/parley-vous-v0.3.md` is a protocol change with a version, and the same ruling says no gated implementation is authorized; the two were read together as "specify it now, apply it with the gated work". If the owner meant the spec edit to happen now, that is one sentence and a spec version decision.
- **No command-line syntax was chosen** for naming the policy. The ruling leaves it open.
- **No SDL was generated.** The round 3 shapes are checked by reading, as every shape in the contracts file is.

## Third review round

Both reviewers read commit `22732d5b` on 2026-12-08, under the exit criterion the owner set in round 3 (R3): a finding blocks ratification when it is a contradiction between normative requirements, an unspecified legal wire state, an unsupported guarantee, an authority or privacy violation, or a missing release-critical verification mechanism. Implementation detail with established semantics goes to its execution task; editorial preference does not block; an optional future capability is deferred.

**Neither reviewer found that revision ready.** Codex returned 16 findings, 15 marked blocking and 1 execution. The adversarial review returned 15, 13 marked blocking, 1 execution, and 1 holding three blocking contradictions and five editorial items. The reviewers were right. The defects were in what this reconciliation wrote to apply round 3, not in the rulings.

While those reviews ran, the owner read the same commit and ruled on the eight shapes round 3 had added ([round 3.5](0001-decisions.md#round-35-rulings)), and directed that the rulings be folded into these dispositions, that F1 to F16 not be expanded, and that implementation detail be classed under its execution task. The dispositions below do both at once. Where the owner's ruling and a reviewer's proposed remedy differ, the ruling was followed and the difference is stated.

The text that carries the dispositions was written after both reviews and has been read by neither reviewer as a whole. The focused re-review the owner asked for, of the contracts that changed materially, is recorded [below](#the-focused-re-review).

### Codex: protocol and implementation

| # | Finding | Class | Disposition |
| --- | --- | --- | --- |
| 1 | Superseded instructions still sat in operative text: unqualified "durable" in C8, F15 and OG-11; C8's example with `removed` and a bare `of`; C4's "a function of the effective policy alone"; ADR 0010's opening | Contradiction | **Fixed.** Each is rewritten or marked with the ruling that changed it; C8's example follows the U1 and U5 contract; C4's fixed-variant rule is limited to the withholding decision; the ADR's opening is corrected |
| 2 | Table 3a's producer rule and the surrounding prose gave different results (`not_permitted` with unknown inventory; a future quantity) | Contradiction | **Fixed.** Table 3a-iv gives the four policy cases the owner ruled (round 3.5, 7); Table 3a-v gives a consumer's fallbacks; the prose that disagreed is removed |
| 3 | The ledger could state a known gap of zero, carry a count on `not_permitted`, and overlook a quarantined bundle | Unspecified wire state | **Fixed.** `count` is at least 1; a count beside `unknown` or on `not_permitted` is refused by a reader check; a quarantined bundle is `unavailable`, unit `receipt` |
| 4 | U4's carry rule could keep a scope label and drop the scope | Unsupported guarantee | **Fixed.** The claim travels with its coordinates: scope, basis, `stable`, sources, the window or the ids, the authority, a non-zero `unvalidated`; or a reference to the lens record that holds them |
| 5 | Table 3b conflated unsupported with invalid evidence and suppressed independent testimony | Contradiction | **Fixed**, as the owner required (round 3.5, 2). Table 3b-i names four states of a record; Tables 3b-ii and 3b-iii are each total. An unread terminal is named in `unread` beside whatever else is reported |
| 6 | The outcome matrix was incomplete (conflicts with no usable status; `code: 3`; `support` cardinality); the plan's ranking line disagreed with the contract; the sentence for §3.3 leaves "did not finalise" standing; lifecycle contradictions unchecked | Unspecified wire state; one part not taken | **Fixed** for the matrix: `codes` may be empty, `3` is refused by a reader check, `support` is the records the applied row names. The plan's ranking line now follows the contract. **Returned to the gated specification revision:** Codex's point that §3.3's existing "did not finalise" claims more than a partial capture supports. The owner approved the new sentence as it is, so this is noted beside it and not decided. **Not taken:** a check for a record after `end`. That is a defect of the capture against §3.3, and belongs to the doctor's verdict (T9), not to the outcome rule |
| 7 | `validation.unvalidated` did not define what it counts | Unspecified wire state | **Fixed**, as the owner required (round 3.5, 1): distinct `(run, seq)` occurrences among protocol-id records left partial under §4.5; written only by a validating read; `0` is not conformance |
| 8 | Recovery could write two settlements | Contradiction | **Fixed.** Invariants 5 and 6: a settlement that exists is recognized wherever an anchor present can lead to it, and an anchor is not retired while another's settlement is reachable only through it |
| 9 | The anchor did not identify one pass, and `recovers` could not be known when the anchor was written | Contradiction | **Fixed.** `recovers` is gone. The anchor carries a `pass` token that the intent repeats; invariant 7 keeps the receipts recovery depends on |
| 10 | Table 5c promised states that cannot exist at its stop points | Unsupported guarantee | **Fixed.** The table is rewritten by what is held after the stop, and a held complete line counts whatever the append reported |
| 11 | Table 5b could not find every quarantined part | Missing verification mechanism | **Fixed.** Parts are found by one listing of the custody directory for the quarantine-name patterns, history's included; differing copies give `unknown` |
| 12 | Counts-only retention could not recover by the stated algorithm; wire acceptance rules incomplete | Unsupported guarantee | **Fixed**, by the second of the owner's two lawful options (round 3.5, 6). Invariant 11: a count is never recovered into subjects; the settlement is every subject `unknown`. Table 5d states the legal members of each record. The first option, a protected exact plan, would be a new storage subsystem, which the ruling excludes |
| 13 | U2's release boundary and refusal form were open | Authority | **Fixed** for the boundary (every released entry point that lists, opens or probes) and the order of the three refusals. The carrier is **execution** (T8b); round 3's "an ordinary protocol `error`" went past the ruling and is withdrawn. What establishes that `local-user` applies is **returned to the owner** (V1) |
| 14 | Extension promises needed a decision before freeze (`quantity` and `count`; `stable`; `origin`, `effect`) | Contradiction | **Fixed.** The guard requires `count` with `exact` and forbids nothing; `stable: unknown` is tied to the absence of a mechanism, not to the release; the two fallbacks follow Table 1d; Table 1e states what each closed set costs later |
| 15 | Matrix rows did not require the evidence their cases claim | Missing verification mechanism | **Fixed** in the task plan: a named witness for OG-51, OG-60, OG-61 and OG-64; T17 depends on T8b and runs the installed command; T16 inventories shipped retention wording |
| 16 | The ranking, doctor and retention code paths need the planned changes | Execution | **T8c, T9, T11**, as the reviewer classed it. The contracts cite the paths |

_Table R4-1. Codex, third round._

### Adversarial: Observer Geometry, epistemics, authority, privacy

| # | Finding | Class | Disposition |
| --- | --- | --- | --- |
| 1 | Ordering anchors by run age lets two settlements be written | Contradiction | **Fixed.** Invariants 5 and 6 hold in any order of anchors; the T11 test takes them in every order |
| 2 | `recovers` cannot be known at creation; an empty or partial anchor is undefined | Contradiction; unspecified state | **Fixed.** `recovers` is gone. An anchor that does not decode is an obstruction (invariant 2): nothing is retired and nothing deleted. How the anchor is created whole is T11's |
| 3 | `evidence.identity` under a withholding policy leaked or had no legal value | Privacy | **Fixed.** Two policy modes: disclosure gives `identified` or `unidentified` by fact; withholding gives `withheld` always. The surviving sentences are qualified |
| 4 | `not_permitted` asserts a known gap where no unit may have been affected | Non-substitution | **Fixed by the owner's ruling**, which differs from the reviewer's remedy. The reviewer proposed `unknown` always. The owner ruled four cases (round 3.5, 7): `not_permitted`, and so `partial`, only for an established in-scope examination that policy blocked; the unknown posture where that cannot be established; never an entry that depends on a forbidden fact. The reviewer's scenario is the fourth case |
| 5 | Drill-down outcomes had no ledger rows, so an unopened or missing record could read `whole` | Unspecified wire state | **Fixed.** `over_budget`, `run_not_found` and `seq_not_found` are `unavailable`, unit `record` |
| 6 | An invalid terminal record read as no terminal | Unspecified state | **Fixed.** Table 3b-i's recognized-unusable state; an invalid error record is not read as absent |
| 7 | An unread record beside a usable `end` degraded an established failure | Retreat to unknown | **Fixed.** A usable `end` is transcribed with the unread record named beside it; an `end` of `2` or `4` is `failed` whatever the error records are |
| 8 | Reference resolution: `unknown` named where the vocabulary has none; an uninterpreted binding read as `unresolved`; `not_retained` undefined | Unspecified wire state | **Fixed.** `binding_not_interpreted` is added; B9 and OG-52 say `unresolved`; `not_retained` is an `observed` record whose receipt part is `observed_absent` |
| 9 | A counts-only retention record on a shared channel discloses the count that was withheld | Privacy | **Fixed.** No retention record goes, in any form, to a channel where a subject could not be disclosed |
| 10 | A summary could drop a non-zero `unvalidated` | Conservation of limitations | **Fixed.** It is in the carry set and the rendering |
| 11 | Nothing says what establishes that `local-user` applies | Authority | **Returned to the owner (V1).** It is the owner's to rule; a recommendation is recorded |
| 12 | A receipts pass could delete the receipt a history anchor names | Unsupported guarantee | **Fixed.** Invariant 7, in any custody the writer manages |
| 13 | Recovery of a counts-only intent | Execution | **Fixed as a rule, tested in T11.** Invariant 11 |
| 14 | `origin`'s fallback contradicted Table 1d | Contradiction | **Fixed** |
| 15 | Superseded statements: Δ3, Δ26, OG-43; unqualified "durable"; stale headers | Contradiction; editorial | **Fixed**, the editorial items included |

_Table R4-2. Adversarial, third round._

### What the dispositions rest on

- **Retention is now eleven invariants, not a procedure.** The owner's direction was to stop arguing the machinery in prose once the invariants are unambiguous and to let interruption-injected tests exercise it. The contracts file states the invariants as the contract and keeps one procedure as a reference design. Whether the invariants are complete is a claim no test has examined; T11's tests are where it is decided.
- **Nothing here was generated or run.** The shapes are checked by reading. Tables 3a-iv, 3a-v and 3b-i to 3b-iii are claimed total by enumeration on paper, and the decision-table corpus (OG-58, T4) is what will show it.
- **F1 to F16 did not grow.** No case was added in this round; OG-06, OG-48, OG-51, OG-52, OG-56 and OG-58 to OG-62 were reworded to carry the fixtures the dispositions need.

### A failing check that was pushed

On 2026-12-08 commit `c50f2ed1`, which applied the round 3 rulings, was committed and pushed with `bun run check` failing. The contracts file held a JSON fragment in a fence without the `illustrative` label, and the example checker rejects that. The check had been run as `bun run check | tail`, and the status read was the status of `tail`, which was `0`. The failure was found on the next run, and commit `22732d5b` labelled the fragment; that commit, with the check passing, is the one both reviewers and the owner read. No reviewer read `c50f2ed1`.

What changed: the checker is run with its own status captured (`bun run check > log 2>&1; echo $?`), never through a pipe, and the task plan's T16 now requires every gate command in a release evidence report to be recorded with the checker's own exit status.

### The focused re-review

Both reviewers read commit `39899847` on 2026-12-08, scoped to the five contracts that changed materially: retention, outcome, loss and coverage, `evidence.identity`, and the authority refusals. **Both returned NOT READY**, on defects much narrower than the third round's: Codex 11, all marked blocking; the adversarial review 3 blocking and 6 execution. Neither found a way to settle an intent twice or lose a locator while every invariant is obeyed, given their fixes; neither found a gap in Tables 3b-ii, 3b-iii, 3a-ii or 3a-iii; both found the refusals sound; and the adversarial review confirmed that the claimed fix for each of its fifteen earlier findings is in the text, V1 apart.

Codex also read back its own earlier findings and judged seven of them (1, 2, 5, 8, 10, 11, 12) only partly closed, each by one of the findings below. Table R4-1's "Fixed" for those seven was therefore too strong at `39899847`, and is true only with the changes of this section.

| # | Finding | Class | Disposition |
| --- | --- | --- | --- |
| Codex R1 | Nothing required a recovery settlement to be written where invariant 5 searches | Unsupported guarantee | **Fixed.** A settlement is appended only to the receipt the settling pass's own anchor names |
| Codex R2 | Invariant 6, read literally, forbade retiring an anchor whose own settlement is in its own receipt | Contradiction | **Fixed.** The guard is stated as what must still be reachable after the anchor is gone |
| Codex R3; adversarial E3 | Table 5b-i could match two rows or none | Unspecified state | **Fixed.** First match over the whole listing; a differing copy or an uncheckable commitment gives `unknown` before presence is considered |
| Codex R4 | C8 and OG-11 disagreed with Table 5c on when custody is settled | Contradiction | **Fixed.** Both follow the held-record test |
| Codex R5 | `persisted` both required and "absent reads as unknown"; an `observed` naming a held record of the wrong kind | Contradiction | **Fixed.** Required; only an unknown present value falls back. The orphan reading is for an unheld record; a held record that is not an intent makes the line invalid |
| Codex O1; adversarial B2 | A record whose copies disagree, one of them invalid, met two states | Unspecified wire state | **Fixed.** Copy disagreement is decided first |
| Codex O2 | A policy that forbids disclosing `reported.source` left no legal `reported` | Privacy; unspecified state | **Fixed, with a shape the owner has not seen.** No `runs[]` entry is written for that run under that policy, in every answer, whatever the records hold. `support_withheld` stays for `support` alone |
| Codex L1 | A source that cannot be listed had no ledger disposition | Unspecified wire state | **Fixed.** No entry; `coverage.inventory: unknown` is the whole disposition |
| Codex L2 | The fixed policy marker contradicted "an entry states that something was affected"; C3's superseded Δ11 sentence stood | Contradiction | **Fixed.** The count description is qualified; Δ11 is marked superseded by Table 3a-iv |
| Codex L3 | OG-58 rejected a result Table 3a-v allows | Contradiction | **Fixed.** OG-58 states examination and bound separately |
| Codex I1 | Table 0a still admitted a status-only mode for `unidentified` | Privacy | **Fixed** |
| Adversarial B1 | Carriage "by a reference to the lens record" contradicted U4's "accompany": the recipient may not hold the record | Contradiction; conservation | **Fixed.** A reference counts only when the record is delivered in the same artifact. The reference alternative was this reconciliation's addition in answer to Codex 4, not the owner's |
| Adversarial B3 | "A receipt holding an unsettled intent" cannot be decided once anchors are retired | Unsupported guarantee | **Fixed.** Protection is decided from the anchors present, with no scan. An intent with no anchor and no held settlement is `unknown` custody and does not protect its receipt |
| Adversarial E1 | An unreadable anchor in one custody did not stop a pass in another that could delete the receipt it names | Execution (T11) | **Fixed in the invariant**, since it is one clause, and tested in T11 |
| Adversarial E2 | Step 6 removed the anchor unconditionally | Execution (T11) | **Fixed.** Step 6 is subject to invariant 6; a failed removal is in T11's tests |
| Adversarial E4 | The reading command is a run whose own retention lists the receipt directory before any refusal could fire | Execution (T8b) | **T8b**, as a criterion: the check precedes the run, or the run's retention is deferred |
| Adversarial E5 | `support_withheld` on a row already `not_established` | Execution (T8c) | **Fixed.** It replaces only `succeeded` or `failed`; another row keeps its reason |
| Adversarial E6 | Table 3a-iv's fourth row joined "may not be stated" with "not established" | Execution (T4) | **Fixed.** Rows 5 and 6 separate them; only the may-not-be-stated marker is a function of the policy alone |

_Table R4-3. The focused re-review. Editorial items from both reviews were applied and are not listed._

**The text with these fixes has been read by no reviewer.** Each fix is a clause or a row, and each was the reviewer's own proposed smallest change or narrower, except Codex O2, where the reviewer said to withhold "the enclosing result" and this reconciliation chose the `runs[]` entry as that result. Three rounds have each found defects in the text written to close the round before, at a falling rate and a narrowing scope: 31 findings across the whole design, then 20 confined to clauses of five contracts. That trend is an observation, not evidence that the next reading would find none.

## The closure review

The owner ruled V1, V2 and the correction to spec §3.3 on 2026-12-08 ([closure rulings](0001-decisions.md#contract-closure-rulings)) and authorized a closure review: both reviewers, one commit, the diff from `39899847`, the mandate being closure of material findings and regressions from their corrections. The rulings were applied in commit `45a6551e` and both reviewers read it.

### The commit under review was corrupted

Commit `45a6551e` damaged the RFC. A `sed` command took its line address from a search for a pattern that matched nothing; the address was empty, so the substitution applied to every line, and the V1 and V2 sentences were appended to all 906. The formatter then joined the lines, leaving 234. Every table in the RFC, Table 0a, the gate F1 to F16 and the cases included, was run into prose. It was committed and pushed without the diff being read. `bun run check` exited 0 on it: the example checker does not detect this damage.

Both reviewers found it. Commit `c175374c` restored the RFC from `0d9aac2b` and reapplied the rulings by exact match; the file is 906 lines and each ruling sentence appears once. Only the RFC was affected. What changed in practice: an address computed from a search is checked for being non-empty before it is used, and the diff and line counts are read before a commit.

A second failure of the same kind is recorded here. Table R4-3 said of adversarial E5 "Fixed. It replaces only `succeeded` or `failed`". The sentence was not in the contracts file at `0d9aac2b` or at `45a6551e`: the substitution that should have added it matched nothing, and nothing checked. Both closure reviewers found the disposition untrue of the text. The sentence is in the text now.

The consequence for the review: `c175374c` landed while the adversarial reviewer was still reading, and that reviewer saw its diff before finishing and says so. The two reviews are therefore of `45a6551e`, one of them not fully independent of the repair, and **no reviewer has read the repaired text**. The closure review the owner asked for, of one commit by both reviewers, has not yet happened in the form asked.

### Findings at `45a6551e`

Codex returned 9 blocking findings; the adversarial review 7 blocking and 4 execution. Of the 18 earlier dispositions Codex found 11 closed, 6 partly closed and 1 not closed; the adversarial review 14 closed, 3 partly closed and 1 not closed. Both found V1 and the §3.3 text implemented as ruled, and V2 implemented for the entry only.

| # | Finding | Class by the owner's criterion | Disposition |
| --- | --- | --- | --- |
| Codex 1; adversarial B1 | The RFC was corrupted | Blocks: the document offered is not the reviewed text | **Repaired** in `c175374c` |
| Codex 2 | C3 still mandated the marker where Table 3a-iv rows 5 and 6 say otherwise | Contradiction | **Fixed.** C3 defers to the table |
| Codex 3 | OG-58 rejected `count_only` for an unknown kind with an exact count, which the tables require | Contradiction | **Fixed.** The bound prohibition is for an unknown quantity |
| Codex 4; adversarial B7 | The fixed marker's required `unit` was unstated | Ambiguous wire state | **Fixed.** The unit the policy names for the class it forbids |
| Codex 5; adversarial B3 | V2's same-answer guarantee failed through `validation.unvalidated`, loss entries, `loss.excluded` and the manifest identity | Unsupported guarantee; privacy | **Fixed.** The boundary is carried to each of those members, and identity is `withheld` where it would differ |
| Adversarial B4 | "Does not present the rest as all there is" had no wire expression, so its fixture had no expected value | Unverifiable acceptance obligation | **Fixed** with an existing mechanism: such a policy is a class of Table 3a-iv row 4, unit `run`. No state was added |
| Codex 6; adversarial X1 | `support_withheld` could replace an established conflict's reason; the claimed fix was absent | Contradiction (Codex); execution (adversarial) | **Fixed**, in the contracts and in T8c. Classed as blocking here: the plan and the contract disagreed |
| Codex 7; adversarial B6 | Table 5b-i's uncheckable-commitment row covered `alg` and not `over`, and read two ways when nothing was found | Ambiguous state | **Fixed.** An uncheckable commitment gives `unknown` whether or not anything is found |
| Codex 8; adversarial B2 | Invariant 6 counted a locator in another directory, outside invariant 5's search, so an intent could be settled twice | Unsupported guarantee | **Fixed.** Only an anchor in the same directory counts |
| Codex 9 | C8's step 6 released the lock unconditionally | Contradiction | **Fixed.** Subject to invariant 6 |
| Adversarial B5 | V1's three mechanisms do not cover the reader's built-in discovery, so `local-user` with no source argument is decided differently by different implementations | Authority; ambiguous refusal | **Applied as a reading and returned to the owner (W1).** The list is read as complete: discovery needs an enabling configuration |
| Adversarial X2 | Nothing names what the shipped command checks to establish the local user's context | Execution (T8b); an unverified assumption | **T8b criterion.** Launching the command is not the check |
| Adversarial X3 | Invariant 7 across custodies is checked without the other directories' locks | Execution (T11) | **T11 test** |
| Adversarial X4 | `support_withheld` discloses that a witness exists | Execution (T8c) | **Stated** in the contract and the fixture; accepted by round 3.5, 4 |

_Table R5-1. The closure review of `45a6551e`. Editorial items were applied._

### Where this leaves closure

Not closed. No finding above is left without a change, but every change is unread, and this round is the fourth in which the text written to close one review produced findings in the next. Two of this round's defects were mechanical failures of this reconciliation's own editing, not of the design. The findings that concern the design are narrower again: the invariants hold in the interleavings both reviewers tried once the locator scope is fixed, the outcome tables are total, and the refusals are sound. One reading is with the owner (W1).

### The clean read of `e1e245b3`

Both reviewers then read one commit, `e1e245b3`, with no commit landing during the read. Both confirmed the RFC intact (906 lines, 332 table rows, each ruling sentence once), V1 and the §3.3 text implemented as ruled, and V2 implemented for the entry. **Both returned NOT READY**: Codex 5 blocking, the adversarial review 2 blocking and 3 execution. Of the 31 earlier dispositions, Codex found 25 closed and 6 partly closed; the adversarial review found all closed but two partly closed. Neither found one not closed. Neither could break the retention invariants, Table 5b-i, Table 3b-i or Table 3a-iv.

Every blocking finding is a place where a standing sentence was not brought into line with a clause corrected in the round before. Five of the seven follow from V2.

| # | Finding | Class | Disposition |
| --- | --- | --- | --- |
| Codex 1 | C3's restatement said examination is `unknown` beside the policy marker, where Table 3a-ii gives `partial` if another entry is a known gap | Contradiction | **Fixed.** C3 gives what the table gives |
| Codex 2; adversarial B2 | V2's exclusions contradicted three standing rules: every defect on a unit in scope gets an entry; `validation.unvalidated` and `loss.excluded` are exact over records in scope; a drill-down id not found is `unavailable` | Contradiction; privacy | **Fixed.** A record of a withheld run is the second permitted exclusion, on a window read or by id, held or missing alike; the two counts exclude such records in their definitions |
| Adversarial B1 | V2's identity clause read as `withheld` only where such records are held, which is a third identity mode and shows that none is held | Unsupported guarantee | **Fixed.** A policy that withholds any run's entry is a withholding policy for identity: `withheld` in every answer |
| Codex 3 | The `support` and `not_established` descriptions predated the disclosure rule | Contradiction | **Fixed.** Both state it |
| Codex 4 | A receipt part with an uncheckable commitment was `unknown` by Table 5b-i and `observed_absent` by the OG-62 sentence | Ambiguous wire state | **Fixed.** The sentence and OG-62 defer to the table's earlier rows |
| Codex 5 | Invariant 6's illustration said a pass "therefore retires its anchor" with no guard | Contradiction with the operative guard | **Fixed.** The illustration carries the guard |
| Adversarial X1 | T8b's context check had no pass standard | Execution (T8b) | **T8b criterion:** a passing and a refusing fixture |
| Adversarial X2 | An obstruction in another custody may be visible only through a receipt invariant 10 does not let the pass open | Execution (T11) | **T11**, which decides how a pass learns of it within invariant 10 |
| Adversarial X3 | T8b cited an inventory T16 did not hold | Execution (T16) | **Fixed** in T16 |

_Table R5-2. The clean read of `e1e245b3`. Editorial items from both were applied._

### The confirmation read of `6bac9ff9`

Both reviewers read the diff from `e1e245b3` to `6bac9ff9`. **Both returned NOT READY**: Codex 5 blocking, the adversarial review 2 blocking (one at lower confidence) and 2 execution. Both confirmed the RFC intact. Of Table R5-2's nine rows Codex found six closed and three partly closed; the adversarial review eight closed and one partly closed.

| # | Finding | Class | Disposition |
| --- | --- | --- | --- |
| Codex 1 | Three restatements gave `partial` beside a known gap without the table's condition that the inventory is established | Contradiction | **Fixed.** Each now says "what Table 3a-ii gives" and states no value of its own |
| Codex 2; adversarial B2 | The drill-down paragraph, C2 and T8a still gave `unavailable` for a missing record of a withheld run; "the one exclusion" stood beside a second | Contradiction; privacy | **Fixed.** The two exclusions are stated together, and the exception is in each of the three places |
| Adversarial B1 | The V2 exclusion said "record", while Table 3 also writes entries for a receipt, a line and a sidecar, so an unreadable receipt of a withheld run showed that the run's evidence is held | Unsupported guarantee; privacy | **Fixed.** The exclusion is of any unit that coordinates readable without its content attribute to the run |
| Codex 3 | Table 3 and Table 0a still counted a withheld run's unvalidated record | Contradiction | **Fixed** in both |
| Codex 4 | The RFC's U3 paragraph, OG-63 and T8c said the error reference "is kept" with no disclosure condition | Contradiction | **Fixed** in the three |
| Codex 5 | The guard added to invariant 6's illustration tested who wrote the settlement, not whether a locator would be lost | Contradiction with the operative guard | **Fixed.** The illustration states the guard's own test |
| Adversarial X-a, X-b | V2's fixtures covered only a terminal record | Execution (T8c) | **T8c**: six pairs, listed in the criterion |

_Table R5-3. The confirmation read of `6bac9ff9`._

### What the rounds show, and what is proposed

Five reads on 2026-12-08, by blocking findings: 31 across the whole design (third round), 14 (focused re-review), 16 (first closure read, two of them the corrupted file), 7 (clean read), 7 (confirmation read). Since the focused re-review no reviewer has found a defect in a table, a typed shape or an invariant that survived its fix, with one exception: invariant 6's locator scope, found once and closed. What each round has found is a sentence that restates a corrected rule and still gives the old answer. V2 accounts for most of the last two rounds, because it is an exception to rules that are restated in many places.

That is a property of how these documents are written, not something another round removes: the same rule is stated in a table, in the prose beside it, in the RFC, in a case's expected result and in a task criterion. So the contracts file now says which text governs ([Which text governs](0001-contracts.md#which-text-governs)), and that is returned to the owner as X1. It is a proposal. If the owner adopts it, a restatement that drifts is a defect in the restatement and not an ambiguity in the contract.

**Not established:** that the text at the commit carrying this section is free of blocking findings. The fixes of this section are unread. By the reviewers' own verdicts no commit of this branch has been found ready.

## The final design review

On 2026-12-09 the owner ruled W1 and X1 ([decisions](0001-decisions.md#closure-rulings-of-2026-12-09)), and the documents were brought under X1 in commit `32f9f06f`. A final design review then read the RFC, the contracts file and the task plan. It was given their text and named no commit. The text is what `32f9f06f` holds: the working tree it was taken from was committed unchanged afterwards. Nothing in the repository binds the review to those blobs. Its verdict was to approve the architecture, approve the execution plan in principle, and require a small contract correction before ratification. It asked for no further open-ended review cycle: apply the corrections, and return the focused review evidence for the exact resulting revision.

What it found, and what was done:

| Point | Finding | Class | Disposition |
| --- | --- | --- | --- |
| M1 | Step 4 of the framing test required every interior line to be a JSON object of the head's run; the next paragraph gave a file with a blank or non-object line an identity | Contradiction in a governing contract | **Fixed.** One grammar, in which such a line fails; Table 7a gives each file's two identities |
| M2 | Steps 2 and 3 required the head and the `end` at versions the reader holds schemas for, so two readers could disagree on the identity of the same bytes | Illegal dependence in a governing contract | **Fixed.** The grammar reads four member names and no schema. OG-45 and T15 gain a file read by two implementations with different schemas |
| M3 | The manifest's population was "fixed before loading" and yet included sidecars found unresolved during loading; rule 6 kept two entries for one unit; Table 8 said one entry per unit | Ambiguity in a governing contract | **Fixed.** The listing fixes the inventory; the entries are the acquisition evidence; Table 8 refers to the rule |
| Editorial | Operative sections of the RFC stated superseded rules before saying they were superseded; status notes were stale, W1's among them | Editorial, under X1 | **Fixed** in C1, C4, C7, C9 and C10 and in the status notes of the five documents. The removed sentences are quoted in the RFC's section 13 |
| Plan 1 | The DAG is logical; several free tasks write the same files | Execution governance | **Task plan, Table 2a:** three run-time lock keys; no `.holds`; no added edge |
| Plan 2 | Several tasks amended one issue | Execution governance | **Task plan, Table 2b:** each task its own issue; each live issue's place, checked against GitHub on 2026-12-09 |
| Plan 3 | T16 refused a finding "without a disposition"; a disposition is not closure | Unverifiable acceptance obligation | **Fixed in T16:** five states, two eligible |
| Plan 4 | T11 was 28 hours and several outcomes | Task boundary | **Divided** into T11a to T11f under a container; every invariant and case kept |
| Plan 5 | T2 required all 64 case groups before unrelated work began | Task boundary | **T2 is the layout, runner and index;** each task writes its fixtures first; T17 holds the corpus whole |
| Plan 6 | T3 said `t` orders nothing across runs, which is stronger than C7 | Restatement that differs from its rule | **Fixed in T3** to state C7's rule |
| Plan 7 | #243 and #218 were not reconciled with the release graph | Execution governance | **Task plan, The legacy writers:** the live graph makes both prerequisites of the release; the plan follows it, and the owner confirms |

_Table R6-1. The final design review's findings._

Two things this reconciliation found while applying it, which the review did not raise:

- **The closure rulings of 2026-12-09 had no entry in the decisions file.** The contracts file and the RFC linked to a section that did not exist, and W1 and X1 still showed an empty answer there. The section is written now, from the text the two files applied.
- **Four of the plan's issue assignments could not have been filed as written.** #222 and #223 are containers, so no task can amend them as a task. #226 is blocked by both adapters, so it cannot hold the fixtures that precede every implementation task. #440 is blocked by the release issue #224, so it cannot hold T7 and T12, which precede the gate #224 waits for. Table 2b records each.

What the review itself said it did not do: it did not have the latest reviewer reports, the ADR, or a verified commit naming the three documents, and it ran no generator, no corpus and no `taskalisk plan`. Nothing in this section was executed either: no SDL was generated, no fixture written, and no issue filed or edited for the plan.

### The two reads of `c9b1c21b`

Two reviewers read the one commit `c9b1c21b` against its parent `32f9f06f`, on one prompt, without sight of each other: Codex (`codex exec`, read-only sandbox) and an adversarial reviewer in a fresh context. Each was told the architecture, C1 to C12 and F1 to F16 were settled and not under review. **Both returned NOT READY.** Neither found a defect in the architecture, a field or gate row added, or a rule lost by the editorial removals.

The state of every finding below is **amendment applied, verification pending** unless its row says otherwise. An amendment applied is not a finding verified closed; the verification, and who made it on which commit, is recorded under the tables once it exists.

| Finding | What was found | Class, by the reviewer | Disposition |
| --- | --- | --- | --- |
| Codex 1 | A repeated `version` in an interior line's `_schema` was refused by the decisions file's wording and accepted by the numbered steps | Blocking: ambiguous wire state | **Fixed.** A repeat of any of the four names where the grammar reads it fails step 2 on every line; Table 7a has the row; T15 has the case as raw bytes, refused on the text of the line |
| Codex 2 | "A record that fails its own schema … has an identity" lacked the condition that the file is framed | Editorial | **Fixed.** The sentence begins "For a file that passes all five steps" |
| Codex 3 | F13's closing evidence was "three derivation names", which adapters over the core cannot supply | Blocking: unverifiable acceptance obligation | **Fixed.** The evidence is the derivation each shipped writer uses, per package |
| Codex 4 | Table 2a told two tasks to rebase on `main`, which the repository's agreement forbids | Blocking: authority violation | **Fixed.** "merges `main`" |
| Codex 5 | Figure 1 lacked #226 and #313 before T14 and the direct edge T4 to T8a; Table 2b named #226 both T14's issue and its blocker; Table 2a's "T3 merges first" imposed an order on tasks that only contend | Execution | **Fixed** in the figure, Table 2b and Table 2a |
| Codex 6 | T2 let a fixture be judged at its own commit only, not on `origin/main`; Table 3 names participating tasks and not one owner; the decisions file cited "T2a to T2g", which do not exist | Execution | **Fixed.** Each fixture is run against a named `origin/main` commit; one owner per case or named half (Table 2c); the citation is corrected |
| Codex 7 | C9 still offered a length-framed encoding beside the ruling that chose canonical JSON; section 13 quoted only the word "`cause`" for A1 | Editorial | **Fixed.** The open choice is removed from C9 and quoted whole in Table 14, with C7's first sentence |
| Codex 8 | The ADR said the review of the exact revision was recorded where it was not | Editorial | **Fixed.** The ADR says what was read and that both reads returned not ready, and claims no closure |

_Table R6-2. Codex's read of `c9b1c21b`: 8 findings, 3 blocking by its own classing._

| Finding | What was found | Class, by the reviewer | Disposition |
| --- | --- | --- | --- |
| Adversarial 1 | "A JSON object" was not fixed at the level of bytes, so a parser's nesting limit, numeric range, surrogate handling and UTF-8 decoding could each change eligibility; and equality of `run` was undefined across escapes | Blocking: ambiguous wire state; unsupported guarantee | **Fixed.** The grammar says what a JSON object is in bytes, how names and `run` compare, and that an implementation which cannot decide a line says so and never "not framed". T15 has each input |
| Adversarial 2a | A failed sidecar's manifest entry had no stated `unit` or `code`; two failing sidecars of one receipt could be equal entries, which rule 6 refuses | Blocking: ambiguous wire state. Not a regression: the earlier text was as silent | **Fixed.** `source` is the receipt's, `unit` is the sidecar record's `path`, `code` is by Table 3; a path that leaves the directory builds no manifest |
| Adversarial 2b | A listed unit whose acquisition was never attempted had either no entry or a defect entry | Blocking, at lower confidence | **Fixed, by a choice returned to the owner.** No manifest is built over part of its inventory |
| Adversarial 3 | The same as Codex 3 | Blocking: unverifiable acceptance obligation | **Fixed** with Codex 3 |
| Adversarial 4 | T8d and T11f had criteria that need the adapters and no edge to them | Execution | **Fixed.** Those criteria moved to T17, which the adapters already precede |
| Adversarial 5 | Dividing T2 left fifteen gate cases named by no task, and seven cases had two owners against "exactly one" | Execution | **Fixed.** Table 2c names each owner, by case or named half |
| Adversarial 6, 7 | The same as Codex 5 | Editorial | **Fixed** with Codex 5 |
| Adversarial 8 | Table 2a omitted T5 from the core reader's writers, and said only T2 and T17 write an index whose state changes with every fixture | Editorial | **Fixed.** T5 is listed; the runner computes each state |
| Adversarial 9 | The second-pass case lost its fixture in the division of T11 | Editorial | **Fixed.** T11c names the fixture and its evidence |
| Adversarial 10 | The same as Codex 8 | Editorial | **Fixed** with Codex 8 |

_Table R6-3. The adversarial read of `c9b1c21b`: 10 findings, 3 blocking by its own classing, one of those at lower confidence._

What the two reads established, in the reviewers' words and not this report's: Table 7a agrees with the numbered steps row by row; no schema or `version` lookup enters the grammar; the membership bullets, rule 6 and Tables 8 and 9 no longer contradict each other; nothing was added to the protocol and F1 to F16 are unchanged apart from F15's list of tasks; no editorial removal deleted a rule in force; Table 2 sums to 193 hours and its longest path is 77; and every invariant, case and provision of the old T11 is in T11a to T11f, the second-pass fixture excepted, which is restored.

One outcome did change inside M2, and the adversarial reviewer named it: a head or `end` that breaks a rule of spec §1.5 (an integer written `1.0`, for one) was not framed under the old "valid by the line rules", and is now framed and invalid. That is what M2 asks for, since rule 1 of §1.5 cannot be applied without a schema.

What neither reviewer checked: the live GitHub state behind Table 2b; the "about 25 hours" of Table 2a's reasoning; and anything that needs a generator, a parser, the corpus or `taskalisk plan` to run.

### The verification of `a3fd0397`

The amendments above were committed as `a3fd0397`. A focused verification of that commit was then made by Codex (`codex exec`, read-only sandbox), told to decide each of the eighteen findings from the text and to check only the governing contracts and execution criteria the commit changed. **Its verdict was NOT VERIFIED.** It found the framing grammar sound, the manifest's five cases determinate, Figure 1 equal to Table 2 in both directions, the hours unchanged at 193 and 77, and nothing added to the protocol. It did not verify everything.

| Finding | State at `a3fd0397`, by the verifier |
| --- | --- |
| Codex 1, 2, 4, 5, 7 | **Verified closed** |
| Adversarial 1, 6, 7, 8, 9 | **Verified closed** |
| Codex 3, Adversarial 3 | Closed, with a new defect: F13 could not record a package that emits no `inv` under the approved exception |
| Codex 8, Adversarial 10 | Closed, with a new defect: the ADR credited both reviewers with the manifest findings, which were the adversarial reviewer's alone |
| Adversarial 2a, 2b | Closed, with a new defect: a sentence said building the manifest means hashing every unit, and an unreadable unit has no bytes to hash |
| Codex 6, Adversarial 5 | **Not closed:** the cases split between tasks had part owners and no one owner of the directory and the index row |
| Adversarial 4 | **Not closed:** T11f's evidence still asked for a table of each writer, which needs the adapters the task does not wait for |

_Table R6-4. The verification of `a3fd0397`. "Verified closed" is the verifier's statement about that commit, on the text it quotes._

It raised six defects, two of them blocking by its classing. Each is amended in the commit that carries this section, and each is **amendment applied, verification pending** until the next table says otherwise:

| Defect | Class, by the verifier | Amendment |
| --- | --- | --- |
| "Building the manifest means hashing every unit of the inventory" contradicts Table 9's entry for a unit that could not be acquired | Blocking: contradictory contracts | Building means attempting every unit, and hashing what was acquired; an attempted unit that failed has its `defect` entry |
| T11f's evidence needs package runs before the adapters | Blocking: unverifiable acceptance obligation | T11f's table is the core's, per custody; the per-package table is T17's evidence |
| T17's unconditional "run the core" beside the approved exception; F13 with no way to record a package that emits no `inv` | Execution | T17's line names the exception; F13 takes T17's per-package table, with either outcome |
| OG-50, OG-56 and OG-64 had part owners and no one owner of the directory and index row | Execution | Table 2c names one owner of each, and the other tasks write their part there |
| The ADR and the decisions file credited both reviewers with the manifest findings | Editorial | Attributed to the adversarial reviewer |
| The documents said the final design review read commit `32f9f06f`; it was given text and named no commit | Editorial: unsupported provenance | Each mention now says so. The text it was given is what `32f9f06f` holds, and nothing in the repository binds the review to those blobs |

_Table R6-5. The verifier's six defects._

The verifier also noticed that the grammar's example of equal `run` values showed `"A"` on both sides. The escape had been lost in editing; it is restored.

### The verification of `f4f5e1e5`

The six amendments were committed as `f4f5e1e5`, and Codex verified that one commit against its parent, told to decide only the six defects of Table R6-5 and the nine findings Table R6-4 had not marked verified closed. **Its verdict was VERIFIED.**

| Item | State at `f4f5e1e5`, by the verifier |
| --- | --- |
| The six defects of Table R6-5 | **Verified closed**, each on text it quotes |
| Codex 3, 6, 8 | **Verified closed** |
| Adversarial 2a, 2b, 3, 4, 5, 10 | **Verified closed** |
| New defects | None found in scope |

_Table R6-6. The verification of `f4f5e1e5`._

With Table R6-4, every one of the eighteen findings of the two reads of `c9b1c21b` is verified closed by an independent verifier: ten at `a3fd0397` and eight at `f4f5e1e5`. The verifier also found that the commit introduced no contradiction with a governing table, shape or invariant, changed no estimate, added no field, capability, closed-set value or gate row, and changed no row of F1 to F16 and no C-rule.

What this does and does not establish:

- **It is one verifier's reading of documents.** The verification was made by Codex alone. The adversarial reviewer read `c9b1c21b` and has not read the commits after it.
- **It is a verification of findings, not a fresh review.** The verifier was asked about the eighteen findings, the six defects and the sentences those changed. Nobody has re-read the whole of the three documents at `f4f5e1e5`, and by the owner's instruction nobody was asked to.
- **Nothing was executed.** No SDL was generated, no fixture written or run, no parser tried against the grammar, no `taskalisk plan` compiled, and the live issues behind Table 2b were read once on 2026-12-09 and not re-checked.
- **The choices made in applying the reviews were the owner's to confirm**, and the owner has since confirmed them ([below](#the-owners-confirmations)). They are listed in the [decisions file](0001-decisions.md#final-design-review-2026-12-09). The verifier checked that the text is consistent with them, not that they are the right choices.
- **The commit that carries this section changes only this section and one sentence of ADR 0010.** The contracts file, the RFC, the task plan and the decisions file are, at that commit (`5bad2cf4`), byte for byte what `f4f5e1e5` holds, which `git diff f4f5e1e5 5bad2cf4 -- docs/rfc/0001-contracts.md docs/rfc/0001-task-plan.md docs/rfc/0001-decisions.md docs/rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md` shows by printing nothing.

### The owner's confirmations

On 2026-12-09 the owner confirmed every choice returned by this review, having inspected the decisions file, the contracts file and the task plan at `a3fd0397` ([decisions, Table 9](0001-decisions.md#owner-confirmations-of-2026-12-09)). The owner requested no further architectural amendment, and said the owner's own review covered that commit and not the verification results, with no generator or conformance test run.

Two things are stated so that the record is not read for more than it holds:

- **The confirmations and the first verification crossed.** The owner's message asked that no further review-and-repair cycle be started automatically, and that any remaining material defect be returned for disposition. Before that message was read, the verification of `a3fd0397` had returned not verified, its six defects had been amended in `f4f5e1e5`, and that commit had been verified. So one cycle the owner did not order was run. Its six amendments are in Table R6-5, two of them blocking by the verifier's classing, and they are returned here for the owner's disposition rather than taken as accepted.
- **The owner read `a3fd0397`; the candidate's governing text is `f4f5e1e5`'s.** The difference between them is those six amendments and nothing else.

The commit that carries this section records the confirmations. It changes no governing contract: the contracts file and the RFC are byte for byte what `f4f5e1e5` holds; the task plan differs by one sentence that now cites the confirmation of the adapters; the decisions file gains Table 9 and two sentences that point to it.

### The ratification

The owner ratified RFC 0001 and ADR 0010 on 2026-12-09, as presented at commit `d21920cf`, and approved each of the six amendments of Table R6-5 and the restored example ([decisions, Table 10](0001-decisions.md#ratification-of-2026-12-09)). The six are therefore **amended, verified closed by one verifier at `f4f5e1e5`, and approved by the owner**.

The owner accepted the closure evidence as it stands, as a narrow amendment to the review procedure for this RFC and not as a claim that both reviewers approved the final revision. This report keeps the distinction:

| Fact | Where it is recorded |
| --- | --- |
| Both reviewers examined `c9b1c21b`, and each returned not ready | Tables R6-2 and R6-3 |
| Codex verified all eighteen findings closed, ten at `a3fd0397` and eight at `f4f5e1e5`, and the six defects of its first verification | Tables R6-4 and R6-6 |
| The adversarial reviewer examined no revision after `c9b1c21b` | The verification of `f4f5e1e5`, above |
| The final verification was focused, and was not a complete fresh review | The same |
| The RFC and the contracts file at `d21920cf` are unchanged from `f4f5e1e5` | `git diff f4f5e1e5 d21920cf` over those two files prints nothing |
| No implementation's conformance has been established | Nothing was generated, built or run in this review |

_Table R6-7. The limits of the evidence on which the RFC was ratified._

The review-and-repair cycle that produced `f4f5e1e5` stays recorded as run without the owner's authorization. The owner's approval of its amendments does not authorize it after the fact.

The commit that carries this section records the ratification. It changes the status lines of the ADR, the RFC, the contracts file, the decisions file and the task plan, the sentences of the ADR that said the decision was not yet made, and these records. It changes no rule, shape, case, gate row or task criterion.

T1's reconciliation of the live issues, which the owner asked for at the ratification, is prepared as a proposal in [its own file](0001-t1-live-issue-reconciliation.md). Nothing in it is applied.

### The pull request's review

CodeRabbit reviewed pull request #538 at `ef3257c5` and requested changes in six threads. This was the repository's ordinary review, which the deadline exception had kept from this branch until `main` was merged in. It found two defects in ratified contracts that five earlier reads and two verifications had not: Table 3b-iii gave a tool-owned status beside an unread error the reason `tool_defined_status` and named the error nowhere, and two receipts naming one missing sidecar path gave equal manifest entries, which rule 6 refuses.

The owner ruled on all of it ([decisions, Table 11](0001-decisions.md#rulings-on-the-pull-requests-review-2026-12-09)). The amendments are applied in the commit that carries this section. As elsewhere in this report, each is **amendment applied, verification pending** until a verification of that commit is recorded below.

Codex verified the commit that applied the rulings, `b55506b0`, against `6bed97ee`, on the two contract amendments and the plan criteria they touch. **Its verdict was NOT VERIFIED, on one defect.** It passed row 8a against every combination of a tool-owned status with a usable error, an unread error, both and neither; the construction and encoding of the sidecar entry in all four entry forms; T15's and T8c's fixtures; #513, the estimates (197 hours, longest path 77) and OG-06; and it found nothing added to the protocol and the ratified revision still stated as `d21920cf`. The defect, blocking by its classing as contradictory contracts: rule 6 still called any two differing entries for one `(source, unit)` "conflicting evidence", which would name two receipts that each report the same missing relative path a conflict, while the membership rule correctly keeps both as distinct. The correction is its own smallest one: rule 6's second sentence and the membership cross-reference now speak of two observations of one unit of the inventory, and say that sidecar entries differing in `receipt_unit` are not a conflict. That correction is **applied, verification pending**.

Codex then verified `70ff31d8` against `b55506b0`, on that one defect. **Its verdict was VERIFIED**: the defect is closed; rule 6, the membership rule, the member order, the entry type and Table 9 agree for an inventory unit observed twice with different bytes, two receipts naming one missing path, one receipt naming one path twice with one code and with two codes, and two entries with equal bytes; and nothing else of substance changed. Both contract amendments of the owner's rulings are therefore verified by one independent verifier: row 8a at `b55506b0`, and `receipt_unit` at `70ff31d8`. As before, this is one verifier's focused reading of the amended text. Nothing was executed, and the commit that carries this paragraph changes only this paragraph.
