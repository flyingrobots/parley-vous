# Watson first deposition

Case `bs-pr668-572-2026-12-19-r2`. Phase: first deposition only. Frozen after reading completed at 2026-12-19T09:58:00Z (2026-12-19T01:58:00-0800). Target: pull request 668 at sealed head `e62919104c83f00baa8238bac55e3179c31a4f83`. This paper records what an informed reader of the current papers would understand. It issues no case verdict, no Repair Menu, and no probe dispositions. No product tests were run.

I could follow the change readily enough. I could not always tell, from the paper in front of me, whether a schema-valid line was also a line the contract accepts.

## Audience

The assigned audiences are a human merge reviewer, a schema consumer, a writer or reader implementer, a maintainer, and the pull request author. Operator decisions split from those of implementers, so this deposition treats operators separately. Schema consumers split further into readers who validate only the committed JSON Schema, and readers who also apply the contracts file.

The questions asked of each audience were: do I need to change anything, and can I tell from these papers?

## Prior exposure and what was read

This is a fresh context. I did not author the change. Author overlap for the reviewer is none. `gh` on this host is authenticated as `flyingrobots`, who is also the pull request author. That identity was used only to fetch public issue, pull request, and check metadata.

Read for this deposition:

- The Watson packet at `$TMPDIR/…`, including shared rules, records, the Watson brief, and the case header. Packet SHA-256 `869b7a7a283d3f565596d176a6859493739ac0088fe2e09af2d2266ebdfd05b0`.
- Front snapshots: `issue-572.json` SHA-256 `491f9ae7390dfa1e9a555fc51a3bdfd5f6ab8d1cd3fd30817cd1052b3346d16c`; `pr-668.json` SHA-256 `fe6918d2690443de8aa5d86db68738953e48e194b733834c902c55877ca6982e`; `pr-668-body.md` SHA-256 `4781f3af5dba2c5cb2e059d8bb9959c6b0e32168b5bf3ce5e512b84b41a9c126` (the JSON body without the file's trailing newline hashes to the header's `pr_body_sha256` `b1835c94f8e893568a1c91cdd16a31ffe590f9574630e671381c05d9604df389`); `snapshot-time.txt`; `pr-commits.txt`; the round-2 delta file `delta-7f3c054-e629191.diff`.
- Public GitHub issue 572 and pull request 668, saved under `$TMPDIR/…`.
- The sealed worktree `$TMPDIR/…` at `e62919104c83f00baa8238bac55e3179c31a4f83`, status empty: changelog, living READMEs, SDL comments, generated schemas, fixtures, suite, contracts, spec §4.4 and Table 0a, package pins, and the core writer's head construction.
- Workspace memory topic titles matching this repository, then the files those topics name that bore on protocol, architecture, fixtures, and codegen. Those notes were treated as background, then checked against the sealed tree.

Not read, by instruction: `$TMPDIR/…`, `$TMPDIR/…`, `$TMPDIR/…`, `$TMPDIR/…`, sibling packets, and prior Baker Street comments as authority.

Handling notes, not product findings:

- A directory listing of the case store showed the names of prior papers. Their bytes were not opened.
- `gh api` for pull request comments returned truncated comment openings, including the start of a Baker Street comment and a later CI comment. Those comments were not used as authority. Current check status was taken from `gh pr checks`.
- Local checkout `~/git/parley-vous` was not the target.

Not done: no `bun test`, no `generate`, no fixture execution, no edits to `$TMPDIR/…`, no commit, no push, no post.

## Available material a reader actually meets

A merge reviewer meeting the pull request sees the title `feat(schemas): add provenance and invocation members (#572)`, a body that closes issue 572, and a test plan whose CI box is still open. The body states that writers do not emit the new members and that readers do not resolve or refuse them. It states that `from` beside `origin` is invalid under the contract, that wesley-parley-vous 0.1.0-alpha.3 refuses a second `@parley_vous_exclusive` on `InputDescriptor`, and that the generated schema still admits the pair. It states that OG-01 and OG-02 fixtures carry `contract_valid: false` and that `scripts/provenance-members.test.ts` evaluates that expectation. It states that `inv_derivation` with no `inv` is the same kind of contract negative. It states that head `e6291910` is the green repair of Baker Street review 1, that the Wasm pin remains the Linux CI artifact from `7f3c054f`, and that CI on `e6291910` is not claimed until the checks finish. Local `bun test`, typecheck, and `bun run check` results are claimed. Package schema copies are claimed synced to generate commit `1a0d9a87`.

Issue 572 asks for optional members on the descriptor, the bootstrap line, and the head, with the exclusions stated; `inv_derivation` on the bootstrap line, the head, and `receipt.inputs`; the footprint claim as `inputs_complete` on the head and `complete` on `receipt.inputs`; generate, generate:check, and package sync in `AGENTS.md` order; fixtures for OG-01, OG-02, and OG-17; and a changelog entry under Unreleased. Its safe intermediate state is that members stay optional, schemas stay drafts, no writer emits the members, and no reader resolves them.

On the sealed tree, the papers that carry this change are `CHANGELOG.md` Unreleased, `spec/parley-vous.graphql`, the three generated schemas, `docs/topics/parley-emit/README.md`, the OG-01 / OG-02 / OG-17 directories, and `scripts/provenance-members.test.ts`. The root `README.md`, `docs/topics/parley-read/README.md`, `docs/topics/parley-emit-py/README.md`, and both package changelogs do not mention the new members. `docs/rfc/0001-contracts.md` remains the governing contracts text the issue names. Spec §4.4 still says the committed JSON Schema is the contract a reader validates against.

Hashes of the cited sealed files are in `$TMPDIR/…` (SHA-256 `c81780363e4cd273341fd663272cfb4365a2f7d675dd18dee93c2e4778297a00`).

## Per-perspective answers

### Operator

Do I need to change anything? For a person running current tools, the papers say no. The changelog, the pull request body, and the writer living page all say no writer emits the new members. Core head construction still leaves `inv_derivation`, `triggered_by`, and `inputs_complete` unset (`repo:crates/parley-vous-core/src/write/head.rs#L242-L267@e62919104c83f00baa8238bac55e3179c31a4f83`). Optional members keep earlier lines able to validate against the draft schemas. Issue 572's safe intermediate state matches that story.

Can I tell from this? An operator who starts at the root `README.md` cannot tell that the vocabulary landed, because that page is silent. An operator who reads `CHANGELOG.md` Unreleased can tell that runtime emission and reader resolution are later work. That is enough for "I change nothing in production," provided the operator reaches the changelog or the pull request.

### Schema consumer

Do I need to change anything? A consumer who vendors or copies schemas needs the new draft members if they intend to accept lines that carry them. Both package copies pin generate commit `1a0d9a874ced70651d1a247411bb42c92ccdba77` (`repo:packages/parley-vous/src/schemas.ts#L2@e62919104c83f00baa8238bac55e3179c31a4f83`, `repo:packages/parley-emit-py/parley_emit.py#L158@e62919104c83f00baa8238bac55e3179c31a4f83`). Drafts under Unreleased may still change in place; `schemas/README.md` and spec §4.5 say so. A consumer who only needs today's writers' lines does not need to start emitting or resolving the new members.

Can I tell from this? Spec §4.4 says the committed JSON Schema is what a reader validates against, and that a reader must not need the SDL (`repo:spec/parley-vous-v0.3.md#L625-L629@e62919104c83f00baa8238bac55e3179c31a4f83`). The generated descriptor schema names `from` and `origin`, and its only `not` clause is the `sha256` / `error` pair (`repo:schemas/parley-vous.receipt.head.schema.json#L120-L165@e62919104c83f00baa8238bac55e3179c31a4f83`). The same schema's descriptions say `from` is mutually exclusive with `origin`, and that `inv_derivation` is required when `inv` is present, as a reader check. A consumer who treats "schema-valid" as "the contract accepts this line" will accept `from` beside `origin` and `inv_derivation` without `inv`. The changelog and pull request disclose the first of those two gaps. They do not disclose the second as a schema gap. The SDL comments, fixture `because` lines, and the suite do disclose both.

A schema consumer who reads only the JSON Schema, following §4.4, cannot tell from that schema's constraints that the pair is refused. The description sentences state a rule the constraints do not enforce.

### Writer or reader implementer

Do I need to change anything? For this pull request, the papers say writers still omit the members and readers still neither resolve nor refuse them. T7b, T8d, and T12 are named as later work. An implementer who starts emitting `from` or `inv_derivation` now would be ahead of the stated safe intermediate state. An implementer who starts refusing `from` beside `origin`, or `inv` without `inv_derivation`, would also be ahead of the pull request's "no reader refuses them" statement.

Can I tell from this? The writer living page `docs/topics/parley-emit/README.md` states the vocabulary, the generator limitation, the suite, and that no writer emits the members yet. The reader living page `docs/topics/parley-read/README.md` and the Python writer living page `docs/topics/parley-emit-py/README.md` do not mention the change. An implementer who lives on those pages cannot tell from them.

Two further tensions remain for an implementer who reads the SDL and contracts:

1. Table 5 says `inv_derivation` is required when `inv` is present, and also that `inv_derivation` with no `inv` beside it is invalid (`repo:docs/rfc/0001-contracts.md#L494-L502@e62919104c83f00baa8238bac55e3179c31a4f83`). The task plan assigns the both-present-or-both-absent line rule to T18 (`repo:docs/rfc/0001-task-plan.md#L651@e62919104c83f00baa8238bac55e3179c31a4f83`). Current writers still place `inv` without `inv_derivation`. The pull request says readers do not refuse the new members in this task. An implementer who applies Table 5 immediately would refuse lines current writers still emit.

2. The contracts file still says `from` and `origin` are mutually exclusive by `@parley_vous_exclusive` (`repo:docs/rfc/0001-contracts.md#L508@e62919104c83f00baa8238bac55e3179c31a4f83`). The SDL comments say the pinned generator cannot encode that second pair. An implementer who trusts the contracts sentence alone would expect the generated schema to refuse the pair.

### Maintainer

Do I need to change anything? A maintainer merging this branch needs the SDL change, regenerated files, and package syncs already on the branch, a merge commit rather than a squash (issue 572 definition of done), and a changelog Unreleased entry, which is present. `git merge-tree --write-tree` of the sealed head against sealed `current_main` `b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb` exited 0 and wrote tree `feefae001df734a5eea87bc1d7f9249184c01940`, so this inspection found a clean merge tree. That is source inspection, not a merge.

Can I tell from this? The changelog names the drafts, the members, the `from` / `origin` schema gap, the suite, and the later tasks. `AGENTS.md` order of generate then sync is visible in the commit list: `1a0d9a87` then `32e335ef`. The pull request body names the generate commit the copies were synced to.

### Human merge reviewer

Do I need to change anything? The reviewer is deciding readiness, not changing a library. The papers give the scope, the generator limitation, the suite command, and the claim that writers and readers do not yet act on the members.

Can I tell from this? The pull request body leaves CI on `e6291910` unclaimed and the CI box unchecked. At deposition time, `gh pr checks 668` reported the named GitHub Actions jobs as pass, with CodeRabbit skipping (`$TMPDIR/…`, SHA-256 `944f032858d8578145f59ab203927853f54749fcfa4271e1d764e0dccaf67ea3`). A reviewer who reads only the body cannot tell that those checks finished. A reviewer who opens the checks page can. The body's local `bun test` counts remain the author's report; this deposition did not rerun them.

Issue 572's acceptance boxes are still unchecked. That is ordinary for an open issue and does not by itself tell the reviewer the work is unfinished.

### Pull request author

The body is usable as a map of the change. Two sentences a later reader will lean on are already in it: the schema admits `from` beside `origin`, and readers do not refuse that pair in this task. The body's CI sentence is now behind the checks page.

## Cited observations

### W-C-1 — Optional members are named on the stated carriers

Proposition: At the sealed head, the draft schemas for `parley-vous.run.bootstrap`, `parley-vous.receipt.head`, and `parley-vous.receipt.inputs` 1.0.0 name optional `from` and `origin` on `InputDescriptor`, optional `inv_derivation` on those three messages, optional `triggered_by` on the bootstrap line and the head, optional `inputs_complete` on the head, and optional record-level `complete` on `receipt.inputs`, and `origin` is not a `const`.

Assessment: SUPPORTED. Basis: SOURCE.

Evidence: `repo:spec/parley-vous.graphql#L96-L117@e62919104c83f00baa8238bac55e3179c31a4f83`, `#L163-L166`, `#L217-L230`, `#L386-L401`; `repo:schemas/parley-vous.receipt.head.schema.json#L50-L59@e62919104c83f00baa8238bac55e3179c31a4f83`, `#L120-L149`, `#L192-L199`; suite comments at `repo:scripts/provenance-members.test.ts#L5-L10@e62919104c83f00baa8238bac55e3179c31a4f83`.

Limits: This is inspection of committed bytes. Generation was not rerun.

### W-C-2 — The generated schema admits `from` beside `origin`

Proposition: The committed JSON Schema for the head and for `receipt.inputs` admits a descriptor that carries both `from` and `origin`.

Assessment: SUPPORTED. Basis: SOURCE.

Evidence: descriptor `not.required` is `sha256` and `error` only (`repo:schemas/parley-vous.receipt.head.schema.json#L151-L164@e62919104c83f00baa8238bac55e3179c31a4f83`). The OG-01 fixture `neg-contract-from-beside-origin` records `schema_valid: true` (`repo:conformance/og/OG-01/records.jsonl#L7@e62919104c83f00baa8238bac55e3179c31a4f83`). The pull request body and changelog state the same admission.

Limits: Ajv was not executed in this deposition. The fixture expectation is the author's recorded oracle, not a run observed here.

### W-C-3 — Papers that a careful reader can follow say writers and readers do not yet act

Proposition: The changelog, pull request body, OG-01 and OG-02 READMEs, the suite, and the writer living page all say that no writer emits the members and no reader resolves or refuses them in this task.

Assessment: SUPPORTED. Basis: SOURCE.

Evidence: `repo:CHANGELOG.md#L20@e62919104c83f00baa8238bac55e3179c31a4f83`; pull request body; `repo:conformance/og/OG-01/README.md#L9@e62919104c83f00baa8238bac55e3179c31a4f83`; `repo:docs/topics/parley-emit/README.md#L307@e62919104c83f00baa8238bac55e3179c31a4f83`; `repo:scripts/provenance-members.test.ts#L16@e62919104c83f00baa8238bac55e3179c31a4f83`.

Limits: Runtime emission was not executed. Source of the core head builder matches the claim.

### W-C-4 — `contract_valid` is a narrowed oracle

Proposition: In this suite, `contract_valid` means schema validity together with two rules: `from` and `origin` stay apart, and `inv_derivation` does not appear without `inv`.

Assessment: SUPPORTED. Basis: SOURCE.

Evidence: `repo:scripts/provenance-members.test.ts#L11-L16@e62919104c83f00baa8238bac55e3179c31a4f83`, `#L90-L93`, `#L198-L200`.

Limits: The suite was not run.

### W-F-1 — Schema descriptions state rules the JSON Schema constraints do not enforce

Related claims: W-C-2. Contracts: spec §4.4; issue 572 "exclusions stated"; contracts Table 5 and `InputDescriptor`.

Status: CONFIRMED. Basis: SOURCE.

Evidence: descriptor descriptions "Mutually exclusive with origin" / "Mutually exclusive with from" (`repo:schemas/parley-vous.receipt.head.schema.json#L143-L148@e62919104c83f00baa8238bac55e3179c31a4f83`); `inv_derivation` description "Required when inv is present; that presence rule is a reader check" (`repo:schemas/parley-vous.receipt.head.schema.json#L55-L58@e62919104c83f00baa8238bac55e3179c31a4f83`, and the matching bootstrap and `receipt.inputs` descriptions); schema `not` only for `sha256` and `error`.

Impact: A schema consumer validating only the committed JSON Schema, as §4.4 directs, can accept `from` beside `origin` or `inv_derivation` without `inv`. A human who reads the description and treats it as an enforced constraint can believe the validator already refuses those lines. A reader implementer who treats the description as a present duty can start refusing `inv` without `inv_derivation` on lines current writers still emit.

Severity: MODERATE. The consequence is a wrong acceptance or a premature refusal, bounded to these draft members, and several other papers disclose the generator limitation for `from` / `origin`.

Prevalence: Any consumer who validates only the JSON Schema, which is the documented reader path.

Origin: INTRODUCED with the new members and their generated descriptions.

Intentionality: YES for the generator limitation, which the SDL comments state. UNKNOWN for leaving the descriptions as if the constraints enforced the rules.

Disclosure: DISCLOSED to a reader of the changelog, pull request, SDL comments, and OG-01 / OG-02 READMEs for `from` beside `origin`. UNDISCLOSED on the root README, reader living page, Python living page, and package changelogs. The `inv_derivation` schema gap is disclosed on the SDL, the schema description's "reader check" clause, the suite, and the OG-01 fixture; it is not named in the changelog paragraph.

Disposition: N/A. First deposition assigns no repairs.

Decision relevance: Bears on whether a schema consumer can tell what validation establishes. Merge readiness is for the front office.

Next check: Holmes or Moriarty may compare a schema-only validator's verdict on the two contract-negative fixtures with the recorded `schema_valid` / `contract_valid` pair. This deposition did not run that check.

### W-F-2 — `known_failure` carries `contract_valid: true`

Related claims: W-C-4.

Status: CONFIRMED. Basis: SOURCE.

Evidence: `repo:conformance/og/OG-01/records.jsonl#L14@e62919104c83f00baa8238bac55e3179c31a4f83` records `known-failure-complete-on-descriptor` with `schema_valid: true` and `contract_valid: true`. The OG-01 README still calls that group a known failure because C5 places `complete` at the footprint-record level only (`repo:conformance/og/OG-01/README.md#L10@e62919104c83f00baa8238bac55e3179c31a4f83`). The suite pins that `complete` is not a named descriptor property.

Impact: A fixture reader who takes `contract_valid` to mean the full contracts file can treat a descriptor carrying `complete` as contract-accepted. The README and the suite's narrower definition are available to a reader who opens them. The field name itself reads as a full-contract verdict.

Severity: LOW. The README states the known failure. The wrong action is misreading the new field.

Prevalence: Readers of `records.jsonl` who do not read the suite comments.

Origin: INTRODUCED when `contract_valid` was added to every fixture.

Intentionality: UNKNOWN.

Disclosure: DISCLOSED in the suite comments and the OG-01 README's known-failure sentence. The fixture's own `because` line also explains C5. The `contract_valid: true` value remains easy to misread.

Disposition: N/A.

Decision relevance: Reader clarity of the fixture oracle. Not by itself a merge disqualifier from this deposition.

Next check: None required for this deposition.

### W-F-3 — Writer living page examples show members the page says writers do not emit

Status: CONFIRMED. Basis: SOURCE.

Evidence: `repo:docs/topics/parley-emit/README.md#L5-L7@e62919104c83f00baa8238bac55e3179c31a4f83` calls the page the reference for what the package does on `main`. Lines 307–312 say no writer emits the members yet, then give an unlabeled `jsonl` block whose lines carry `inv_derivation`, `triggered_by`, `from`, `origin`, `inputs_complete`, and `complete`. `docs/workflows/check-examples/README.md` treats an unlabeled `jsonl` fence as complete messages to validate.

Impact: A writer implementer who copies the block as current writer output would emit members this task says writers leave unset. The preceding paragraph is enough for a reader who reads it. A reader who copies the block without that paragraph can take the wrong action.

Severity: LOW. The paragraph is adjacent and explicit.

Prevalence: Readers of the writer living page.

Origin: INTRODUCED with the examples.

Intentionality: UNKNOWN.

Disclosure: DISCLOSED in the paragraph immediately above the block.

Disposition: N/A.

Decision relevance: Writer-implementer clarity.

Next check: None.

### W-F-4 — Pull request body does not tell a reviewer that CI on this head finished

Status: CONFIRMED. Basis: SOURCE for the body; REPORTED for the checks page.

Evidence: pull request body, CI box unchecked, "CI on `e6291910` is not claimed here until the checks finish." `$TMPDIR/…`.

Impact: A merge reviewer who stops at the body cannot tell whether CI on the sealed head finished. The checks page at deposition time showed the Actions jobs as pass.

Severity: LOW. The missing sentence is on the body; GitHub still shows the checks.

Prevalence: Reviewers who read the body only.

Origin: INTRODUCED in the current body text.

Intentionality: YES, the body says the claim waits on the checks.

Disclosure: DISCLOSED that the claim is withheld.

Disposition: N/A.

Decision relevance: Whether the reviewer can tell CI status from the papers named in the body. Live checks were fetched; this is not a product-test result.

Next check: Front office may treat current checks as public evidence. This deposition does not convert the author's local test counts into observed runs.

### W-F-5 — Reader and Python living pages, and package changelogs, do not mention the vocabulary

Status: CONFIRMED. Basis: SOURCE.

Evidence: no match for `inv_derivation` or `OccurrenceRef` in `docs/topics/parley-read/README.md`, `docs/topics/parley-emit-py/README.md`, `packages/parley-vous/CHANGELOG.md`, or `packages/parley-emit-py/CHANGELOG.md`. Root `CHANGELOG.md` Unreleased does carry the entry. Issue 572 asks for `CHANGELOG.md`, which the repository changelog satisfies.

Impact: A reader implementer or Python writer consumer who starts at those living pages cannot tell that the draft schemas now carry the members, or that readers still do not resolve them. They can tell from the root changelog and the TypeScript writer living page.

Severity: LOW. The root changelog is the issue's named documentation duty.

Prevalence: Readers who never open the root changelog.

Origin: INTRODUCED by omission on those pages.

Intentionality: UNKNOWN.

Disclosure: UNDISCLOSED on those pages; DISCLOSED on the root changelog.

Disposition: N/A.

Decision relevance: Whether every assigned audience can tell from the paper they usually open.

Next check: None.

### W-F-6 — Contracts still say exclusivity is by `@parley_vous_exclusive`

Status: CONFIRMED. Basis: SOURCE.

Evidence: `repo:docs/rfc/0001-contracts.md#L508@e62919104c83f00baa8238bac55e3179c31a4f83`. SDL comment at `repo:spec/parley-vous.graphql#L104-L107@e62919104c83f00baa8238bac55e3179c31a4f83`.

Impact: An implementer who treats the contracts sentence as a description of the generated schema will expect the schema to refuse `from` beside `origin`. The sealed schema does not. The SDL comment and changelog correct that expectation for a reader who continues.

Severity: MODERATE. Issue 572 names the contracts file as governing, and "exclusions stated" is an acceptance line. The exclusion is stated in the SDL comments, changelog, fixtures, and pull request. It is stated in the contracts as a directive encoding that the generator did not produce.

Prevalence: Readers who stop at the contracts `InputDescriptor` section.

Origin: PRE_EXISTING in the contracts file; EXPOSED by this schema landing without the directive.

Intentionality: UNKNOWN for leaving the contracts sentence unchanged.

Disclosure: DISCLOSED on the SDL, changelog, and pull request. UNDISCLOSED in the contracts sentence itself.

Disposition: N/A.

Decision relevance: Whether "exclusions stated" is tellable from the governing contracts text alone.

Next check: None for this deposition.

## What a reader can already tell

The vocabulary, the optional draft status, the later emission and resolution tasks, the `from` / `origin` generator limitation, the suite command, and the hand-written OG fixtures are tellable from the pull request, the changelog, the SDL comments, and the fixture READMEs taken together. An operator of current tools has nothing to reconfigure if those papers are believed. A maintainer can see the generate commit the package copies name.

The remaining reader difficulty is concentrated where one paper is treated as the whole contract: the JSON Schema constraints, the schema descriptions, the contracts directive sentence, or the fixture field `contract_valid`.

## Limits

This is a simulated reader assessment, not a usability study. Fixture and suite behaviour was read, not executed. Author test counts and CI claims in comments were not adopted. Current GitHub checks were observed as public metadata only. Merge-tree cleanliness against sealed `current_main` is one inspection, not a merge. Round-2 delta bytes were read as the case supplied them; prior findings were withheld. Unexamined: WebAssembly pin bytes, `generate:check` regeneration, package schema-copy digests beyond the recorded commit string, and whether `bun run check` currently accepts the writer-page examples. Those remain coverage limits, not findings.

Mapping: local IDs W-C-1 through W-C-4 and W-F-1 through W-F-6 await front-office allocation. No repairs are proposed in this frozen deposition.
