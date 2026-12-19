# Watson recall: Repair Menu and Probe Triage

Case `bs-pr668-572-2026-12-19-r2`. Phase: RECALL. Written 2026-12-19T10:11:09Z (2026-12-19T02:11:09-0800). Target: pull request 668 at sealed head `e62919104c83f00baa8238bac55e3179c31a4f83`. This paper proposes repairs and probe destinations. It does not issue the Agency decision. No repair has been implemented or checked, so every proposal below remains PROPOSED.

The frozen first deposition at `$TMPDIR/…` is unchanged: SHA-256 `0651e3b4989e983f461835572267796c16146e33e4c8f3603d454d83608bdde2`, 291 lines.

No required repair is proposed. The remaining items are follow-up documentation, changelog, pull-request body, and optional test work, plus investigation that this examination did not execute. Style and a looser reading of a field name do not meet the adverse-consequence rule.

## Reading and execution basis

This recall is a continuation of the same case context. I did not author the change. Author overlap for the reviewer remains none. I am not claiming to be a fresh first reader; the first deposition stays the frozen reader record.

Read for this recall:

- Frozen first deposition `$TMPDIR/…`, SHA-256 as above.
- Holmes testimony `$TMPDIR/…`, SHA-256 `2d6939ed2e2c7f6e7e8a792934f91c0e182cfb342783f2af11dfa301360c09e9`.
- Moriarty testimony `$TMPDIR/…`, SHA-256 `9dffa568e94c4dd21045718ea77900b760c564f5c05860e848f20ce37b2db2a9`.
- Provisional findings `$TMPDIR/…`, SHA-256 `d139d5050953558b605b7cee56c064ca4dcb9bdb7dc52c3c47bd5b5f9a209206`. That paper is reconciliation, not a decision, and is not adopted here.
- Watson packet `$TMPDIR/…`, SHA-256 `869b7a7a283d3f565596d176a6859493739ac0088fe2e09af2d2266ebdfd05b0`, including the records adverse-consequence rule and probe destinations.
- Underlying evidence under `$TMPDIR/…`, `evidence/moriarty`, `evidence/front`, and `evidence/watson`.
- Sealed worktree `$TMPDIR/…` at `e62919104c83f00baa8238bac55e3179c31a4f83`. At recall start and after reading, `git status --porcelain` was empty and HEAD remained that commit. The tree was not edited.

Not done: no product probe was rerun in this recall; no Docker generate; no edit of `$TMPDIR/…`; no commit, push, or post. Investigator runs remain their EXECUTED records. GitHub check status and the saved generate-job log remain REPORTED.

Cite sealed bytes as `repo:path#Lstart-Lend@e62919104c83f00baa8238bac55e3179c31a4f83`.

## The records rule used here

A finding can be REQUIRED_REPAIR only when it is CONFIRMED and its impact chain names at least one of: (a) a violation of a recorded contract or acceptance criterion; (b) a named audience that would take a wrong action because of it; or (c) a loss of integrity, security, compatibility, or essential intended use. Style alone is insufficient. A CONFIRMED finding that fails this rule is FOLLOW_UP by default. A DOC, CHANGELOG, or PR_BODY repair proposed as required must name the reader, the wrong action, and the violated contract or acceptance criterion.

Required repairs are ordered by impact and decision necessity. Follow-ups stay separate. Investigation stays separate from defect repair. Scope THIS_CHANGE or FOLLOW_UP is not authorization to edit.

## Audience check before any "nothing to do"

I checked every assigned audience, and the operator split used in the first deposition, before concluding that this change needs no required repair. An audience may still have a reading duty without this head owing a required edit.

| Audience | Do they need to change anything at this head? | Can they tell from the papers they usually open? |
| --- | --- | --- |
| Operator of current tools | No reconfiguration. Writers do not emit the new members. | Yes if they reach `CHANGELOG.md` Unreleased or the pull request. The root `README.md` is silent. |
| Schema consumer who vendors drafts | They need the new draft members if they intend to accept lines that carry them. Package copies pin generate commit `1a0d9a87`. Drafts under Unreleased may still change. | The JSON Schema constraints admit `from` beside `origin` and `inv_derivation` without `inv`. Spec §4.4 makes those constraints the reader contract. Descriptions and contracts prose state rules the constraints do not encode. Changelog, SDL comments, fixtures, and the writer living page disclose the `from` / `origin` gap. |
| Writer or reader implementer | Do not emit the members, and do not resolve or refuse them, in this task. T7b, T8d, T12, and T18 remain later work. | The writer living page says so. The reader and Python living pages do not mention the vocabulary. Contracts Table 5 still names a both-present-or-both-absent pair that current writers do not yet satisfy. |
| Maintainer | Keep generate-then-sync order, drafts under Unreleased, and a merge commit rather than a squash, as issue 572's definition of done asks. | Changelog, commit list, and package pins show that order. Local Docker regenerate was not rerun in this case. |
| Human merge reviewer | Decide readiness. This paper does not issue that decision. | The sealed body still leaves CI on `e6291910` unclaimed. Live checks observed in this case report the named Actions jobs as pass. |
| Pull request author | The body maps the change. The CI sentence is behind the checks page. | Usable as a map. Updating the CI box is follow-up, not a product defect. |

"Nothing to do" is true for an operator of current tools, and for an implementer who does not start emitting or refusing the new members. It is not true as a blanket sentence for a schema consumer who vendors drafts, or for a reviewer who reads only the sealed pull-request body.

## Findings carried into this recall

No CRITICAL or HIGH finding is open. Prior F-1, F-2, and F-3 are withdrawn at the candidate and keep no active repair. Holmes recorded zero findings. Moriarty recorded only M-F-1. Provisional F-5 through F-10 map to first-deposition W-F-1 through W-F-6. This recall does not renumber those original IDs.

### Prior findings

| Original | Recall status | Disposition | Why no required repair |
| --- | --- | --- | --- |
| Prior F-1 HIGH | WITHDRAWN as the missing-oracle mechanism | ACCEPTED | Schema and TypeScript reader still admit `from` beside `origin`. The suite now recomputes `contract_valid` and fails when labels or helpers are broken. Admission is disclosed. Reader refusal is not required by the safe intermediate state. |
| Prior F-2 MODERATE | WITHDRAWN | ACCEPTED | The writer living page now states that the generated schema admits the pair. |
| Prior F-3 MODERATE | WITHDRAWN as the unevaluated-fixture mechanism | ACCEPTED | The suite evaluates `inv_derivation` without `inv`. Reader refusal remains out of T7a scope. |
| Prior F-4 / M-F-1 LOW | CONFIRMED | FOLLOW_UP | Spec v0.3 §2.2 and the §5 head paragraph still omit the new optional members. Issue 572 acceptance did not require a spec prose update. Optional members need not appear in older examples. `bun run check` still accepts those examples. |

Holmes H-C-21 and Moriarty M-F-1 agree that the spec lag remains. That is documentation lag, not a T7a acceptance miss.

### First-deposition findings after investigator execution

The first deposition assigned no dispositions. Recall assigns them now.

**W-F-1 / provisional F-5.** CONFIRMED, LOW, FOLLOW_UP. Generated descriptions still say `from` and `origin` are mutually exclusive, and that `inv_derivation` is required when `inv` is present as a reader check, while the JSON Schema `not` encodes only `sha256` / `error` (`repo:schemas/parley-vous.receipt.head.schema.json#L55-L58@e62919104c83f00baa8238bac55e3179c31a4f83`, `#L143-L164`). Holmes H-A-2 and Moriarty M-A-2 executed that admission: Ajv true, `checkRecord` ok, TypeScript reader `validated`.

The first deposition graded this MODERATE because a schema-only consumer can "wrongly accept" the pair. After execution, that acceptance is the claimed T7a behaviour. Spec §4.4 says the committed JSON Schema is what a reader validates against (`repo:spec/parley-vous-v0.3.md#L625-L629@e62919104c83f00baa8238bac55e3179c31a4f83`). Issue 572's safe intermediate state says no reader resolves the members. The pull request and changelog say the schema admits the pair and no reader refuses it. A schema consumer who validates only the JSON Schema therefore does the documented reader act. Premature refusal of `inv` without `inv_derivation` remains a possible misreading of Table 5; current writers still emit `inv` without `inv_derivation`, T18 owns the later reader pair rule, and the `inv_derivation` description already names a reader check. No named audience is shown to take a wrong T7a action because of the descriptions. The finding fails the required-repair rule.

**W-F-2 / F-6.** CONFIRMED, LOW, FOLLOW_UP. `known-failure-complete-on-descriptor` carries `contract_valid: true` (`repo:conformance/og/OG-01/records.jsonl#L14@e62919104c83f00baa8238bac55e3179c31a4f83`). The suite's `contract_valid` is the narrowed oracle: schema validity, `from` and `origin` apart, and `inv_derivation` not without `inv` (`repo:scripts/provenance-members.test.ts#L11-L16@e62919104c83f00baa8238bac55e3179c31a4f83`). The OG-01 README and the fixture `because` line record the known failure. Misreading the field name is a clarity hazard. It is not a demonstrated wrong product action, and style of a field name is not a required repair.

**W-F-3 / F-7.** CONFIRMED, LOW, FOLLOW_UP. The writer living page says no writer emits the members, then shows an unlabeled `jsonl` block whose lines carry them (`repo:docs/topics/parley-emit/README.md#L5-L7@e62919104c83f00baa8238bac55e3179c31a4f83`, `#L307-L312`). `bun run check` treats that unlabeled fence as complete messages and recorded `example.ok` for lines 310–312 (`$TMPDIR/…`). A reader who copies the block without the paragraph above it could emit members this task leaves unset. The paragraph is adjacent and explicit. The checker accepted the lines as schema-valid vocabulary. That is not an established acceptance violation.

**W-F-4 / F-8.** CONFIRMED, LOW, FOLLOW_UP. The sealed body leaves the CI box unchecked and says CI on `e6291910` is not claimed until the checks finish (`$TMPDIR/…`, SHA-256 `4781f3af5dba2c5cb2e059d8bb9959c6b0e32168b5bf3ce5e512b84b41a9c126`). Live checks observed at deposition and by investigators report the named Actions jobs as pass (`$TMPDIR/…`, SHA-256 `944f032858d8578145f59ab203927853f54749fcfa4271e1d764e0dccaf67ea3`). This is not a product defect. A reviewer who opens the checks page can tell. The body's withheld claim is honest about what the author then knew.

**W-F-5 / F-9.** CONFIRMED, LOW, FOLLOW_UP. `docs/topics/parley-read/README.md`, `docs/topics/parley-emit-py/README.md`, and both package changelogs still have no `inv_derivation` or `OccurrenceRef`. Issue 572 named `CHANGELOG.md` Unreleased, and the root changelog carries the entry (`repo:CHANGELOG.md#L20@e62919104c83f00baa8238bac55e3179c31a4f83`). A reader who never opens that changelog cannot tell from those living pages. The issue's named documentation duty is met.

**W-F-6 / F-10.** CONFIRMED, LOW for this T7a decision, FOLLOW_UP. The first deposition graded this MODERATE because the contracts file is governing. Contracts still say `from` and `origin` are mutually exclusive by `@parley_vous_exclusive` (`repo:docs/rfc/0001-contracts.md#L508@e62919104c83f00baa8238bac55e3179c31a4f83`). The SDL comment states that wesley-parley-vous 0.1.0-alpha.3 refuses a second exclusive on `InputDescriptor` (`repo:spec/parley-vous.graphql#L104-L107@e62919104c83f00baa8238bac55e3179c31a4f83`). Issue 572 asks that the exclusions be stated. Mutual exclusion is stated in the contracts, SDL comments, changelog, fixtures, suite, and pull request. Schema encoding of that second pair is a disclosed generator limitation, not a T7a acceptance item. An implementer who stops at the contracts sentence can expect schema refusal; a reader who continues to the SDL comment or changelog is corrected. That remaining one-paper expectation does not, at this disclosed T7a head, establish a required repair.

### Observations that did not become findings

The suite's second test title still says "mutually exclusive" while that test asserts schema shape, not pair exclusion (`repo:scripts/provenance-members.test.ts#L115@e62919104c83f00baa8238bac55e3179c31a4f83`). The later fixture test evaluates `contract_valid`. Holmes and Moriarty recorded this as a reading hazard, not a finding. It stays an optional follow-up, not a required repair.

`inv` without `inv_derivation` remains schema-valid and reader-validated. That is the T7a safe intermediate state. T18 owns the both-present-or-both-absent rule. It is not a T7a defect.

## Required repairs

None.

No DOC, CHANGELOG, or PR_BODY repair is proposed as required. For completeness, the readers who could be named, and why the required-repair rule is not met:

- Schema consumer validating only the JSON Schema: accepting `from` beside `origin` is the §4.4 reader contract and the stated T7a safe intermediate state. The wrong action would be treating that acceptance as a defect of this task.
- Reader implementer: starting to refuse the pair, or `inv` without `inv_derivation`, would leave the safe intermediate state. The repaired papers tell that reader not to do so in this task.
- Merge reviewer reading only the body: GitHub still shows the checks. The body withholds a CI claim rather than asserting a false one.
- Operator: current writers emit none of the new members.

Issue 572 acceptance items examined by Holmes and Moriarty are not, on this evidence, left with an unrepaired product miss that this head must close before a human merge decision. Local Docker generate remains unexecuted here; that is investigation, recorded below, not a defect repair.

## Proposed follow-up repairs

These are optional improvements. Each remains PROPOSED. None is a path-to-READY obligation from this recall.

### W-R-1 — Qualify generated schema descriptions so a schema-only reader can tell which rules the constraints encode

- Finding IDs: W-F-1, provisional F-5
- Type: DOC
- Concrete edit: In `spec/parley-vous.graphql`, keep the contract sentences on `from`, `origin`, and `inv_derivation`, and add that the generated JSON Schema does not encode `from`/`origin` exclusivity or the `inv` / `inv_derivation` presence rule. Then regenerate and sync in `AGENTS.md` order so the committed schema descriptions match. Do not add a second `@parley_vous_exclusive` while the pinned generator refuses it.
- Audience: schema consumer; writer or reader implementer
- Rationale: Descriptions currently read as enforced constraints. Spec §4.5 treats normative description text as part of a field's meaning, while §4.4 makes the JSON Schema the reader contract. Saying both the contract rule and the missing constraint lets a schema-only reader tell what validation establishes.
- Effort: small to medium. SDL comment or description edit is small; generate needs Docker and then package sync.
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP. Drafts under Unreleased may change in place.
- Dependencies: Docker generate available; `bun run generate` then `bun run sync-schemas` in each package.
- Acceptance: committed descriptions state the contract rule and that the JSON Schema constraints do not encode it; `from` beside `origin` remains schema-valid; `bun run generate:check` passes; package copies match the new generate commit.
- Validation: PROPOSED. Not implemented. No replacement text has been checked.
- Limits: This does not make the schema refuse the pair. Encoding the second exclusive pair is generator work, not this description repair.

### W-R-2 — Tell the contracts `InputDescriptor` sentence that the generated schema does not yet encode the second exclusive pair

- Finding IDs: W-F-6, provisional F-10
- Type: DOC
- Concrete edit: In `docs/rfc/0001-contracts.md` at the `InputDescriptor` sentence, keep mutual exclusion as the contract rule, and add that the pinned generator cannot place a second `@parley_vous_exclusive` beside `sha256` and `error`, so the generated schema currently admits the pair. Point to the SDL comment and the T7a suite.
- Audience: writer or reader implementer; schema consumer who treats the contracts file as governing
- Rationale: Issue 572 names this file as governing. The exclusion is stated; the encoding claim is now stale relative to the generated schema.
- Effort: small. One paragraph. No generate.
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none beyond an ordinary docs edit
- Acceptance: a reader of that section can tell both the contract exclusion and the current schema admission, without needing another file to learn that the directive was not encoded.
- Validation: PROPOSED
- Limits: This does not change schema bytes or reader behaviour.

### W-R-3 — Name the `inv_derivation` schema gap in the root changelog Unreleased entry

- Finding IDs: W-F-1, provisional F-5
- Type: CHANGELOG
- Concrete edit: In `CHANGELOG.md` Unreleased, beside the existing `from` / `origin` generator sentence, add that `inv_derivation` without `inv` is schema-valid and `contract_valid: false`, that the T7a suite evaluates that expectation, and that no reader refuses it in this task.
- Audience: schema consumer; maintainer; merge reviewer who starts at the changelog
- Rationale: The changelog already discloses the `from` / `origin` schema gap. The matching `inv_derivation` gap is on the SDL description, fixtures, and suite, not in that paragraph.
- Effort: small
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP. Issue 572 asked for an Unreleased entry for each message changed, which the current paragraph already supplies.
- Dependencies: none
- Acceptance: the Unreleased entry names both contract negatives and both schema admissions.
- Validation: PROPOSED
- Limits: Package changelogs are a separate follow-up, W-R-7.

### W-R-4 — Label the writer living-page example as vocabulary, not current writer output

- Finding IDs: W-F-3, provisional F-7
- Type: DOC
- Concrete edit: On `docs/topics/parley-emit/README.md`, keep the sentence that no writer emits the members, and mark the following `jsonl` fence so a copier cannot take it as what the package writes on `main`. If the fence remains a complete schema-valid message, keep it unlabeled only if the surrounding sentence names it as a vocabulary illustration of later emission. Do not present it as a captured run.
- Audience: writer implementer
- Rationale: The page's opening says it is the reference for what the package does on `main`. The later paragraph says writers do not emit the members yet. The unlabeled block then shows those members. `docs/workflows/check-examples/README.md` treats an unlabeled `jsonl` fence as complete messages.
- Effort: small
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: if the fence label changes, `bun run check` must still pass
- Acceptance: a writer implementer can tell, from the fence and the adjacent sentence, that the lines are vocabulary ahead of emission, not current writer output. `bun run check` passes.
- Validation: PROPOSED
- Limits: The current paragraph already discloses non-emission to a reader who reads it.

### W-R-5 — Make fixture `contract_valid` harder to read as a full-contracts verdict

- Finding IDs: W-F-2, provisional F-6
- Type: TEST
- Concrete edit: Keep the narrowed oracle. Either rename the field to a T7a-specific name in the fixtures and suite, or add one sentence on each OG-01 / OG-02 README and on the known-failure `because` line that `contract_valid` is not Table 5 in full, and that `complete` on an open descriptor is the known failure even when this field is true. Prefer the README sentence over a rename unless the suite is already being edited.
- Audience: fixture reader; maintainer
- Rationale: The field name reads as a full-contract verdict. The suite comments define the narrower meaning.
- Effort: small for the README sentence; medium if the field is renamed across fixtures and the suite
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: suite and fixtures move together if the field is renamed
- Acceptance: a reader of `records.jsonl` and the case README can tell that `contract_valid: true` on the known-failure line does not mean C5 accepted `complete` on the descriptor. `bun test scripts/provenance-members.test.ts` still passes.
- Validation: PROPOSED
- Limits: A rename is not required to keep the current suite honest. The suite already states the narrowed definition.

### W-R-6 — Point the reader and Python living pages at the draft vocabulary and the non-resolution rule

- Finding IDs: W-F-5, provisional F-9
- Type: DOC
- Concrete edit: Add a short section to `docs/topics/parley-read/README.md` and `docs/topics/parley-emit-py/README.md` stating that the draft schemas now name the T7a members, that no writer emits them, and that no reader resolves or refuses them yet. Link the root changelog and the writer living page. Do not describe T12 resolution as if it shipped.
- Audience: reader implementer; Python writer consumer
- Rationale: Those pages call themselves the reference for what the package or file does on `main`, and they do not mention the vocabulary. The root changelog does.
- Effort: small
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP. Issue 572 named the root changelog, not these pages.
- Dependencies: none
- Acceptance: a reader who starts on either living page can tell that the drafts carry the members and that readers still do not resolve or refuse them.
- Validation: PROPOSED
- Limits: Living pages must describe what exists. Draft schema presence exists; reader resolution does not.

### W-R-7 — Optional package changelog pointers

- Finding IDs: W-F-5, provisional F-9
- Type: CHANGELOG
- Concrete edit: In `packages/parley-vous/CHANGELOG.md` and `packages/parley-emit-py/CHANGELOG.md`, add an Unreleased note that the packages' synced schema copies now carry the draft T7a members, with a pointer to the root changelog. Do not claim writer emission or reader resolution.
- Audience: package consumer; maintainer
- Rationale: Package changelogs are what some consumers open. The issue named the root changelog.
- Effort: small
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance: each package Unreleased section names the draft members and states that writers still do not emit them.
- Validation: PROPOSED
- Limits: Absence of these notes is not an issue 572 docs miss.

### W-R-8 — Carry the optional members into spec v0.3 §2.2 and the §5 head paragraph when a spec task owns that prose

- Finding IDs: prior F-4, M-F-1, Holmes H-C-21
- Type: DOC
- Concrete edit: When a spec task is assigned, update §2.2 descriptor prose and the §5 head example paragraph so they name optional `from`, `origin`, `inv_derivation`, `triggered_by`, and `inputs_complete`, and name `inv_derivation` and `complete` on `receipt.inputs`. Keep older examples valid by leaving the new members absent unless a new example is added and labelled.
- Audience: schema consumer; reader implementer who starts at the spec
- Rationale: Spec prose still describes descriptors as path, role, digest, and error. Changelog, SDL, and contracts name the members.
- Effort: medium if examples change and `bun run check` must be rerun
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP. Issue 572 did not require a spec prose update. Drafts may change in place.
- Dependencies: a spec task assignment; `bun run check` if examples change
- Acceptance: a spec reader can tell that the draft descriptors and invocation lines may carry the optional members. Existing examples still validate.
- Validation: PROPOSED
- Limits: This recall does not assign that spec task.

### W-R-9 — Update the pull-request body CI box after the checks finished

- Finding IDs: W-F-4, provisional F-8
- Type: PR_BODY
- Concrete edit: Tick the CI box for `e6291910` and replace "CI on `e6291910` is not claimed here until the checks finish" with a sentence that names the observed checks page, without converting the author's local `bun test` count into a claim this case independently reproduced.
- Audience: human merge reviewer; pull request author
- Rationale: The body is behind the checks page. Live named Actions jobs were observed as pass.
- Effort: small
- Disposition: FOLLOW_UP
- Scope: THIS_CHANGE only as author hygiene. It is not a product repair.
- Dependencies: the author updates the live pull-request body. This case does not post.
- Acceptance: a reviewer reading the body can tell that CI on the sealed head finished, or can still open the checks page. The body does not claim a local Wasm-enabled count that this case did not rerun, unless the author restates that count as the author's report.
- Validation: PROPOSED
- Limits: Updating the body does not execute CI. CodeRabbit remained skipping.

### W-R-10 — Retitle the suite's schema-shape test so "mutually exclusive" is not read as a schema assertion

- Finding IDs: Holmes and Moriarty reading-hazard observation; no finding ID
- Type: TEST
- Concrete edit: Rename the test now titled `descriptor names optional from and reserved-open origin, mutually exclusive; complete is not a descriptor member` so it names schema shape, reserved-open `origin`, and the absence of a named `complete` property. Leave exclusivity evaluation on the fixture test.
- Audience: maintainer; merge reviewer running the suite
- Rationale: The title claims mutual exclusion. The assertions check presence, optionality, `origin` not a `const`, and `complete` not a named property.
- Effort: small
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP. Style of a test title is insufficient for a required repair.
- Dependencies: none
- Acceptance: the title matches the assertions. `bun test scripts/provenance-members.test.ts` still reports 4 pass.
- Validation: PROPOSED
- Limits: The fixture test already evaluates the contract negatives.

### W-R-11 — Optional carrier fixtures for `inv_derivation` without `inv`

- Finding IDs: Holmes H-C-12 limits; Moriarty M-C-3 limits
- Type: TEST
- Concrete edit: Add hand-written contract-negative fixtures for `inv_derivation` without `inv` on the bootstrap line and on `receipt.inputs`, with `schema_valid: true` and `contract_valid: false`. Keep the existing head fixture.
- Audience: maintainer
- Rationale: The suite helper already applies to any fixture that appears. Those two carriers have no dedicated negative fixture. Moriarty's constructed records were schema-admitted.
- Effort: small
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP. Issue 572 asked for OG-01, OG-02, and OG-17 fixtures, which exist. T18 asks for a negative fixture for each carrier and each direction of the later reader pair rule.
- Dependencies: suite still evaluates `contract_valid`
- Acceptance: the new fixtures fail `contract_valid` in the T7a suite and remain schema-valid. No reader refuses them in this task.
- Validation: PROPOSED
- Limits: This does not implement T18 reader refusal.

### W-R-12 — Optional maintained assertion that the TypeScript reader still validates the contract-negative fixtures

- Finding IDs: Holmes H-C-13; Moriarty M-C-5
- Type: TEST
- Concrete edit: In `scripts/provenance-members.test.ts`, for each schema-valid fixture, assert that the TypeScript reader `validator()` returns `validated`, including the contract-negative lines. Keep the oracle as schema admission plus non-refusal, not as contract refusal.
- Audience: maintainer; reader implementer
- Rationale: The current suite uses Ajv and `checkRecord`. Reader non-refusal is a pull-request claim that investigators executed outside the suite.
- Effort: small
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP. Safe intermediate state requires non-resolution, which source and the investigator probes support. The suite is not required to call the reader for T7a acceptance as written.
- Dependencies: none
- Acceptance: contract-negative fixtures remain reader-`validated`. A later reader refusal of those lines would fail this assertion, which is the intended T7a oracle until T12 or T18.
- Validation: PROPOSED. Mutation of this new assertion was not demonstrated.
- Limits: TypeScript reader only. Core reader execution remains investigation W-I-3.

## Investigation remaining

These are missing executions, not defect repairs. This recall does not decide whether GitHub's generate job is enough for the requested merge-readiness decision.

### W-I-1 — Local Docker `generate` / `generate:check`

Holmes H-A-4 and Moriarty M-A-8 were NOT_ATTEMPTED because host free space was below the 50 GiB floor. Offline digest checks passed. The saved GitHub generate-job log reports `{"event":"generate.result","mode":"check","docker":true,"ok":true,"problems":[]}` (`$TMPDIR/…`, SHA-256 `3289abed6db15dd66dd3cbd861f3df2be50f37bd9cb89ca6223d09ed8e761e35`). Issue 572 acceptance asks that `bun run generate` and `bun run generate:check` pass. Front office decides whether the REPORTED CI job satisfies that item. Local regeneration remains unexecuted in this case.

### W-I-2 — Wasm-enabled `bun test` count 2473 pass, 3 skip, 0 fail

Holmes H-C-19 is UNRESOLVED. Moriarty ran `bun test` with Wasm env unset: 2131 pass, 11 skip, 0 fail. That is a different count. The pull-request body still claims the Wasm-enabled count. GitHub `checks` is REPORTED pass. This case did not independently reproduce 2473.

### W-I-3 — Core reader on the contract-negative records

Moriarty M-A-9 was NOT_ATTEMPTED as execution. Holmes and Moriarty executed the TypeScript reader only. Source inspection of `crates/parley-vous-core/src/read/validate.rs` supports schema validation. Executing the core reader on `from` beside `origin` and `inv_derivation` without `inv` remains open.

### W-I-4 — Native CLI writer emission

Moriarty M-A-9 did not build or run the native `parley-vous` CLI. TypeScript/core-routed and Python count tools emitted no T7a member names. Core constructors leave the members unset. Native CLI execution remains open as a coverage limit, not as a confirmed emission.

## Probe triage

Every material probe is given one destination. All four destinations were considered for each. ARCHIVE is used for investigative evidence, calibration, unexecuted attempts, and probes whose contract is already expressed by a maintained test. A proposed maintained-test destination remains PROPOSED until a minimized test is written and shown to fail on the intended defect. Mutation calibration is labelled as calibration, not as historical reproduction.

The four destinations, applied throughout: PROMOTE to a maintained test already expressing the intended contract; MINIMIZE_THEN_PROMOTE when a larger experiment should become a regression; RETAIN_IN_SPECIALIZED_SUITE for dedicated compatibility, migration, property, fuzz, or performance coverage; ARCHIVE for investigative evidence.

### W-P-1 — Holmes provenance suite run (H-A-1)

- Originating attempt: H-A-1; `evidence/holmes/provenance-suite.stdout.txt`, `provenance-suite.stderr.txt` SHA-256 `71f7a9e49da030a865380861d2590ad1c1f1175c22f5ffaa20fb5bd4c3f77345`
- Intended contract: issue 572 fixture runs; pull-request count 4 pass, 197 expects
- Disposition: PROMOTE
- Four destinations: PROMOTE, because `scripts/provenance-members.test.ts` already expresses schema and `contract_valid` expectations for OG-01, OG-02, and OG-17. MINIMIZE_THEN_PROMOTE is unnecessary: the suite is already the maintained test. RETAIN_IN_SPECIALIZED_SUITE is the wrong home: this is the repository's T7a suite, not a side compatibility harness. ARCHIVE would hide a maintained gate that `bun test` already runs.
- Rationale: Exit 0, 4 pass, 197 expects. The probe is a run of the maintained test.
- Proposed suite/budget: keep the existing suite in `bun test`
- Linked repairs: none required. Optional W-R-10, W-R-11, W-R-12
- Validation: the maintained test exists and passed. Mutation calibration is W-P-3 and W-P-13, not this run alone.
- Remaining work: none for this destination

### W-P-2 — Holmes schema, `checkRecord`, and TypeScript reader probe (H-A-2)

- Originating attempt: H-A-2; `evidence/holmes/schema-reader-probe.ts`, `schema-reader-probe.stdout.txt` SHA-256 `05b73b8dbcb607d1f275260fa400b8b656330f775184c3e0c6c7ff81bed6afaa`
- Intended contract: generator limitation; reserved-open `origin`; reader non-refusal
- Disposition: ARCHIVE
- Four destinations: PROMOTE rejected: the suite already asserts Ajv and `checkRecord` on the fixtures; this probe adds reader `validated`, which W-R-12 may later add. MINIMIZE_THEN_PROMOTE is available only if W-R-12 is taken; the constructed records are not yet a maintained test. RETAIN_IN_SPECIALIZED_SUITE rejected: this is ordinary schema and reader validation, not a specialized compatibility suite. ARCHIVE keeps the constructed-record witness, including `bootstrap-inv-derivation-without-inv` and `inv-without-inv-derivation`.
- Rationale: Investigative confirmation of admission. The intended T7a reader contract is non-refusal, which the suite does not currently call.
- Proposed suite/budget: optional W-R-12
- Linked repairs: W-R-12 optional
- Validation: PROPOSED if graduated. The probe itself is not a maintained test.
- Remaining work: core reader is W-I-3

### W-P-3 — Holmes `contract_valid` flip mutations and prior-suite witness (H-A-3)

- Originating attempt: H-A-3; `mutation-from-beside-origin-true.stderr.txt` SHA-256 `64359c1f7244a190a1cb49d1d7f5ccc4d75be5d14d6e5a7e054cb0b98e1912ec`; `mutation-inv-derivation-true.stderr.txt` SHA-256 `b2f067fb2f0ddef2f592cb1c931d322166007f0c65c6bdb79d2ca6ef1304f6ce`; `prior-suite-on-candidate-fixtures.*`
- Intended contract: suite evaluation of contract expectations
- Disposition: ARCHIVE
- Four destinations: PROMOTE rejected: mutations are calibration, not a standing test. MINIMIZE_THEN_PROMOTE rejected: there is no product defect to extract; the candidate suite already fails a flipped expectation. RETAIN_IN_SPECIALIZED_SUITE rejected: the repository has no mutation programme this case was asked to operate. ARCHIVE as calibration evidence.
- Rationale: Candidate flips exited 1 with `contract=false`. Prior suite on candidate fixtures exited 0 with 153 expects. That shows the new oracle, not a remaining defect.
- Linked repairs: none
- Validation: calibration of the existing suite. Not a historical reproduction of a shipped failure.
- Remaining work: none

### W-P-4 — Holmes Docker generate not launched (H-A-4)

- Originating attempt: H-A-4; `evidence/holmes/execution-log.md`
- Intended contract: issue 572 generate acceptance
- Disposition: ARCHIVE
- Four destinations: PROMOTE, MINIMIZE_THEN_PROMOTE, and RETAIN_IN_SPECIALIZED_SUITE all rejected: nothing was executed. ARCHIVE as a NOT_ATTEMPTED record, with remaining investigation W-I-1.
- Rationale: Disk floor. Offline digest check ran instead.
- Linked repairs: none
- Validation: N/A, not executed
- Remaining work: W-I-1

### W-P-5 — Holmes typecheck

- Originating attempt: execution log command 3; `typecheck.stdout.txt`
- Intended contract: pull-request claim that `bun run typecheck` passed
- Disposition: ARCHIVE
- Four destinations: PROMOTE rejected as a case probe: typecheck is already a repository gate. MINIMIZE_THEN_PROMOTE and RETAIN_IN_SPECIALIZED_SUITE rejected. ARCHIVE as gate evidence.
- Remaining work: none

### W-P-6 — Holmes offline `generate:check`

- Originating attempt: execution log command 4; `generate-offline.stdout.txt` SHA-256 `d5370f7f8e1b0032bac5f44bd23d6308b50d8ec73270dddbafc780fe27191dd0`
- Intended contract: committed generated files match the manifest digests
- Disposition: ARCHIVE
- Four destinations: PROMOTE rejected: offline check is already a cheap repository command, and it cannot prove SDL regeneration. MINIMIZE_THEN_PROMOTE rejected. RETAIN_IN_SPECIALIZED_SUITE rejected: Docker `generate:check` is the existing generate job. ARCHIVE as digest-agreement evidence.
- Remaining work: W-I-1 for local Docker regeneration

### W-P-7 — Holmes `bun run check`

- Originating attempt: execution log command 7; `check-examples.stdout.txt`, `check-examples.stderr.txt`
- Intended contract: example checker, including spec examples and the writer living-page fence
- Disposition: ARCHIVE
- Four destinations: PROMOTE rejected: `scripts/check-examples.ts` is already maintained and `bun test` runs it. MINIMIZE_THEN_PROMOTE and RETAIN_IN_SPECIALIZED_SUITE rejected. ARCHIVE as this case's run.
- Rationale: Exit 0. Writer-page lines 310–312 recorded `example.ok`. Spec §2.2 and §5 examples recorded `example.ok`.
- Linked repairs: W-R-4 if the fence label changes
- Remaining work: none for the probe itself

### W-P-8 — Holmes embedded-schema equality probe

- Originating attempt: execution log command 8; `embedded-schema-equality.ts`, `embedded-schema-equality.stdout.txt`
- Intended contract: package copies match root schemas at generate commit `1a0d9a87`
- Disposition: ARCHIVE
- Four destinations: PROMOTE rejected: package tests already fail when the copy is stale, per repository rules. MINIMIZE_THEN_PROMOTE rejected: the probe is a one-shot equality check. RETAIN_IN_SPECIALIZED_SUITE rejected. ARCHIVE as pin evidence.
- Remaining work: none

### W-P-9 — Holmes GitHub check inspection

- Originating attempt: execution log command 9; `gh-pr-668-checks.txt`
- Intended contract: CI on the sealed head
- Disposition: ARCHIVE
- Four destinations: all maintained-test destinations rejected: this is REPORTED GitHub metadata, not a test. ARCHIVE.
- Remaining work: W-I-2 for the local Wasm-enabled count; W-R-9 for the body

### W-P-10 — Moriarty suite run (M-A-1)

- Originating attempt: M-A-1; `evidence/moriarty/A-suite/` stderr SHA-256 `650b7743c4299ac9054ef400f9f36b2e41d3e44bb0eaffa04769d3b621bb6e0e`
- Intended contract: same as W-P-1, independent scratch copy
- Disposition: PROMOTE
- Four destinations: same as W-P-1. Distinct execution, same maintained test.
- Remaining work: none

### W-P-11 — Moriarty independent fixture probe (M-A-2)

- Originating attempt: M-A-2; `independent-probe.ts`, `A-independent-probe/stdout.txt` SHA-256 `b45e1bef5a43872931029064ee3fde1b1e23e28ea21d1ce5be0557704eae6a44`
- Intended contract: schema, `checkRecord`, and TypeScript reader versus fixture `schema_valid`; shipped `SCHEMAS` digest match
- Disposition: ARCHIVE
- Four destinations: PROMOTE rejected: the suite already walks the 29 fixtures for Ajv and `checkRecord`. MINIMIZE_THEN_PROMOTE only if W-R-12 takes the reader assertions. RETAIN_IN_SPECIALIZED_SUITE rejected. ARCHIVE as independent corroboration, including `shippedDigestMatch` all true.
- Remaining work: optional W-R-12

### W-P-12 — Moriarty constructed records and schema mutants (M-A-3)

- Originating attempt: M-A-3; same independent-probe stdout, `extraResults` and `origin_const_mutant_rejects_vendor_mirror`
- Intended contract: admission is not confined to the named fixtures; origin-as-const would be detectable; Table 5 inverse is a separate rule
- Disposition: ARCHIVE
- Four destinations: PROMOTE rejected: constructed records are not fixtures. MINIMIZE_THEN_PROMOTE considered for `inputs-inv-derivation-without-inv` and `bootstrap-inv-derivation-without-inv`; that graduation is optional W-R-11, not required. The `origin.const` mutant is a detection witness for a known failure mode the suite already asserts by `origin.const` undefined. RETAIN_IN_SPECIALIZED_SUITE rejected: no fuzz or property programme was run. ARCHIVE.
- Linked repairs: optional W-R-11
- Remaining work: T18 still owns reader refusal of the pair and of `inv` without `inv_derivation`

### W-P-13 — Moriarty helper and label mutations (M-A-4)

- Originating attempt: M-A-4; `A-mut-flip-from-beside-origin-contract-valid`, `A-mut-always-true-contract`, `A-mut-skip-exclusivity-rule`, `A-mut-skip-derivation-rule`; each exit 1
- Intended contract: suite evaluation is not cosmetic
- Disposition: ARCHIVE
- Four destinations: same as W-P-3. Calibration, not a standing suite.
- Rationale: Each mutant failed on the named fixture with a contract mismatch, not an import failure. `skip-exclusivity-rule` reported `contract=true` on `neg-contract-from-beside-origin`. `skip-derivation-rule` reported `contract=true` on `neg-contract-inv-derivation-without-inv`.
- Remaining work: none

### W-P-14 — Moriarty writer count-tool scans (M-A-5)

- Originating attempt: M-A-5; `A-writer-ts/scan.json` and `A-writer-py/scan.json`, both SHA-256 `fd3c00719718304ca31ea392344eb7df6acc6446e5c9bf98253bf2c262d9253d`
- Intended contract: issue 572 safe intermediate state, no writer emits the members
- Disposition: ARCHIVE
- Four destinations: PROMOTE rejected: these example runs are not the repository's emission tests, and the count tools declare no inputs, so descriptor `from` / `origin` non-emission is not exercised by this stdout. MINIMIZE_THEN_PROMOTE considered as a writer non-emission assertion; that would be a new specialized test, not a minimized form of this scan, and T8d owns emission. RETAIN_IN_SPECIALIZED_SUITE considered for a later T8d emission suite; out of T7a scope. ARCHIVE. Isolation weakness: the TypeScript run wrote history bookkeeping under the login state directory; those lines are not T7a emission evidence.
- Remaining work: W-I-4 native CLI

### W-P-15 — Moriarty offline generate, `check`, and `typecheck` (M-A-6)

- Originating attempt: M-A-6; `A-generate-offline/`, `A-check/`, `A-typecheck/`
- Intended contract: cheap gates at the sealed head
- Disposition: ARCHIVE
- Four destinations: same as W-P-5, W-P-6, and W-P-7. Already maintained gates. ARCHIVE as this case's runs. All exited 0. Check summary `invalid: 0`, `passed: true`.
- Remaining work: W-I-1

### W-P-16 — Moriarty full local `bun test` without Wasm (M-A-7)

- Originating attempt: M-A-7; `A-bun-test/stderr.txt` 2131 pass, 11 skip, 0 fail
- Intended contract: repository gate; not the pull-request Wasm-enabled count
- Disposition: ARCHIVE
- Four destinations: PROMOTE rejected: `bun test` is already the gate. MINIMIZE_THEN_PROMOTE rejected. RETAIN_IN_SPECIALIZED_SUITE rejected: Wasm-boundary suites are skipped here, not a new specialized suite to keep this run in. ARCHIVE. The skip lines record missing `PARLEY_VOUS_WASM_MODULE` and `PARLEY_VOUS_WIT_JSON`.
- Remaining work: W-I-2

### W-P-17 — Moriarty Docker `generate:check` (M-A-8)

- Originating attempt: M-A-8; NOT_ATTEMPTED
- Disposition: ARCHIVE
- Four destinations: nothing executed. ARCHIVE with W-I-1.
- Remaining work: W-I-1

### W-P-18 — Moriarty core reader and native CLI (M-A-9)

- Originating attempt: M-A-9; NOT_ATTEMPTED as execution; SOURCE inspection only
- Disposition: ARCHIVE
- Four destinations: no executed probe to promote. ARCHIVE. Remaining investigation W-I-3 and W-I-4.
- Remaining work: W-I-3, W-I-4

### W-P-19 — Front-office provenance suite run

- Originating attempt: front evidence `provenance-suite.stderr.txt` SHA-256 `786543aea9a166877028cfe0b654c6f142b1ff97037643442697d1418b2fe04d`
- Intended contract: same maintained suite
- Disposition: PROMOTE
- Four destinations: same as W-P-1
- Remaining work: none

### W-P-20 — Front-office generate-job log

- Originating attempt: `evidence/front/generate-job.log`, `generate-job.stderr.txt` empty
- Intended contract: issue 572 `generate:check` with Docker
- Disposition: ARCHIVE
- Four destinations: PROMOTE rejected: this is a REPORTED CI log, not a new test. The generate job already exists. MINIMIZE_THEN_PROMOTE and RETAIN_IN_SPECIALIZED_SUITE rejected. ARCHIVE as REPORTED evidence that the job printed `ok: true` with Docker.
- Remaining work: W-I-1 if local regeneration is still required by the decision check
- Limits: REPORTED. This recall did not re-run GitHub Actions.

### W-P-21 — Watson first deposition

- Originating attempt: none. The first deposition ran no probes.
- Disposition: ARCHIVE
- Four destinations: N/A as a product probe. ARCHIVE the deposition as the frozen reader record.
- Remaining work: none

### Faulty probes

Moriarty recorded one corrected probe: the independent probe's first write used imports relative to the evidence directory and was corrected before execution. The uncorrected script was not run. ARCHIVE the corrected probe with that correction, per W-P-11. No other probe was retracted.

## Mapping

Local IDs in this paper: W-R-1 through W-R-12, W-P-1 through W-P-21, W-I-1 through W-I-4. Original testimony IDs W-C-n, W-F-n, H-C-n, H-A-n, M-C-n, M-A-n, M-F-1, and provisional F-4 through F-10 are preserved. Global IDs were not assigned.

Provisional F-5 maps to W-F-1; F-6 to W-F-2; F-7 to W-F-3; F-8 to W-F-4; F-9 to W-F-5; F-10 to W-F-6. Prior F-4 maps to M-F-1.

## What this recall does not decide

This paper does not issue READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED. It does not accept residual risk on the user's behalf. Optional follow-ups do not, by the records rule, create a required-repair path. Missing local Docker generate, the Wasm-enabled test count, and core reader execution remain visible as investigation.

The pair still validates. The repaired papers say so. The remaining work is to keep later readers from treating one silent or one over-claiming paper as the whole contract, and to close the executions this case did not run.

## Limits

Recall read investigator papers and saved evidence. It did not rerun probes. Finite investigator experiments do not establish universal writer non-emission or core-reader behaviour. GitHub checks and the generate-job log remain REPORTED. Replacement text in the proposed repairs has not been written or checked. The sealed worktree was read only.
