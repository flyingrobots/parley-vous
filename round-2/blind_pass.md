# Blind pass — bs-pr668-572-2026-12-19-r2

Labeled combined Holmes+Moriarty pass. Fresh context. I did not author the change. I have not seen earlier findings. This testimony issues no case verdict, Repair Menu, or probe-graduation decision.

Candidate: sealed worktree `$TMPDIR/…` at `e62919104c83f00baa8238bac55e3179c31a4f83`. Read only. Porcelain empty at seal and again at 2026-12-19T02:18:57-0800.

Voice: the case header has `plain: false`. This record uses exact enums and evidence quotations and omits persona flourish.

## Reading and execution basis

Read, as assigned:

- `~/.cursor/skills/baker-street/references/core.md`
- `~/.cursor/skills/baker-street/references/records.md`
- `~/.cursor/skills/baker-street/roles/holmes.md`
- `~/.cursor/skills/baker-street/roles/moriarty.md`
- `~/.cursor/skills/baker-street/references/stateful-code-review.md`
- `$TMPDIR/…` SHA-256 `5d7ae4cbea8ccc1dfee4047c33c139a4dc02478d773c7746d84d7d1b33f6a7e8`
- `$TMPDIR/…` SHA-256 `491f9ae7390dfa1e9a555fc51a3bdfd5f6ab8d1cd3fd30817cd1052b3346d16c`
- `$TMPDIR/…` SHA-256 `fe6918d2690443de8aa5d86db68738953e48e194b733834c902c55877ca6982e`
- `$TMPDIR/…` SHA-256 `4781f3af5dba2c5cb2e059d8bb9959c6b0e32168b5bf3ce5e512b84b41a9c126`
- packets `$TMPDIR/…` and `moriarty.md` for the shared-rule copy
- `$TMPDIR/…` and the routed files needed for generate, sync, and checks
- `~/.agents/RESOURCES.md` for the Docker free-space floor

Did not read: holmes, watson, or moriarty testimony; `evidence/prior`; `evidence/front/prior-findings-to-recheck.md`; `FINDINGS_PROVISIONAL.md`; `CASE_FILE`; GitHub Baker Street comments; Repair Menus; attack scripts; bot findings.

Already knew: Parley-vous is a specification-first repository; generated schemas are committed; Docker generate is the byte-for-byte check. Live candidate bytes were re-read. Prior-round findings were not used.

Header `pr_body_sha256` is `b1835c94f8e893568a1c91cdd16a31ffe590f9574630e671381c05d9604df389`. The snapshot body digest is `4781f3af5dba2c5cb2e059d8bb9959c6b0e32168b5bf3ce5e512b84b41a9c126`. Later `gh pr view` returned body text matching the snapshot markdown. The snapshot body still says CI on `e6291910` is not claimed and leaves the CI checkbox unchecked. The header's paraphrase that CI is claimed green is not the snapshot claim.

Isolation: candidate worktree read-only. Probes ran on the host against that tree or a scratch fair copy. No credentials inspected. Network used for `gh` status only. Docker was not launched. Scratch copies live under `$TMPDIR/…`. Candidate porcelain stayed empty.

## Claims

### B-C-1

- Proposition: On the sealed head, the input descriptor names optional `from` and optional reserved-open `origin`, and the SDL and schema descriptions state that the two are mutually exclusive.
- Asserting source: issue 572 acceptance; contracts InputDescriptor section.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:spec/parley-vous.graphql#L104-L117@e62919104c83f00baa8238bac55e3179c31a4f83`; `repo:schemas/parley-vous.receipt.head.schema.json#L120-L158@e62919104c83f00baa8238bac55e3179c31a4f83`; `evidence/blind_pass/independent-schema-probe.stdout.json` SHA-256 `f4c32cd2816abde5815c6dcce47f3fa663e33ee24c7db3aef6fee3471fcef92d`; provenance suite `evidence/blind_pass/provenance-members-reconfirm.stderr.txt` SHA-256 `06134057982f2383c4ab771f6453f8112bcf330d61f2141bbebebe0493152d8d`
- Reasoning: `from` and `origin` are present, not required, and described as mutually exclusive. The generated `not` on the descriptor still names only `sha256` and `error`.
- Limits: Statement of the exclusion is present. Schema encoding of the exclusion is B-C-8 and B-F-1.

### B-C-2

- Proposition: `inv_derivation` is an optional string of minimum length 1 on `parley-vous.run.bootstrap`, `parley-vous.receipt.head`, and `parley-vous.receipt.inputs`.
- Asserting source: issue 572 acceptance; contracts Table 5.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:spec/parley-vous.graphql#L162-L164@e62919104c83f00baa8238bac55e3179c31a4f83`, `#L216-L218`, `#L397-L399`; provenance suite reconfirm 4 pass, 197 expects.
- Reasoning: The member is present on all three messages and is not in `required`.
- Limits: Table 5 also names form `<name>/<version>` and “required when `inv` is present”. Those rules are B-C-24.

### B-C-3

- Proposition: `inputs_complete` on the head and `complete` on `receipt.inputs` are optional and closed to `claimed_complete`, `known_partial`, and `unknown`, at the footprint-record level and not as a named descriptor property.
- Asserting source: issue 572 acceptance.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: independent probe `headInputsComplete` and `inputsComplete` enums; `completeOnDescriptor` null; `completeOnHead` null; `inputsCompleteOnBootstrap` null; schema-negative fixtures `neg-schema-inputs-complete-closed` and `neg-schema-complete-closed-on-receipt-inputs` schema-invalid.
- Reasoning: Named properties match the closed set. `complete` is absent from descriptor properties.
- Limits: InputDescriptor is open, so an unnamed `complete` on a descriptor remains schema-valid. See B-C-11.

### B-C-4

- Proposition: `bun run generate` and `bun run generate:check` pass on this head.
- Asserting source: issue 572 acceptance.
- Assessment: UNRESOLVED locally. CI generate job SUCCESS is REPORTED only.
- Basis: EXECUTED for the offline digest check; REPORTED for GitHub; NONE for a local Docker regeneration.
- Evidence: `evidence/blind_pass/generate-check-offline-reconfirm.stdout.txt` SHA-256 `c6c96959180f54fe6a338d427579532cf4315404920b8d4c94d22b16c92b121e` (`docker: false`, `ok: true`); `evidence/blind_pass/gh-pr-checks.txt` SHA-256 `944f032858d8578145f59ab203927853f54749fcfa4271e1d764e0dccaf67ea3` generate pass 1m57s on run 50471898013.
- Reasoning: Host free space was 20171042816 bytes (~18.8 GiB) at 2026-12-19T02:18:57-0800, below the 50 GiB floor. Docker generate and Docker `generate:check` were not launched. The offline check compares recorded digests and cannot show that the files are what the SDL generates.
- Limits: A GitHub generate pass is not an independent regeneration in this pass.

### B-C-5

- Proposition: Generated files were committed with the SDL change, then each package's schema sync was committed, in `Agents.md` order.
- Asserting source: issue 572 acceptance and definition of done; repository instructions.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `git log 0507d440..HEAD` shows `1a0d9a87` adding SDL, schemas, generated bindings, changelog, then `32e335ef` changing `packages/parley-vous/src/schemas.ts` and `packages/parley-emit-py/parley_emit.py`. `git diff --stat 1a0d9a87 HEAD -- schemas generated/manifest.json generated/parley-vous.schema.json` is empty. Package pins name commit `1a0d9a874ced70651d1a247411bb42c92ccdba77`.
- Reasoning: Later commits after the sync did not change schema bytes. Pins name the generate commit.
- Limits: Independent Docker regeneration of those bytes was not executed here. Digest agreement is not generation identity.

### B-C-6

- Proposition: Fixtures for OG-01, OG-02, and OG-17 exist, and this head holds runs of those fixtures.
- Asserting source: issue 572 acceptance and definition of done.
- Assessment: SUPPORTED for hand-written `records.jsonl` and the provenance suite. The corpus runner still reports the three cases `absent`.
- Basis: SOURCE, EXECUTED
- Evidence: OG-01 14 records, OG-02 7, OG-17 8; no `fixture.json` under those directories; `evidence/blind_pass/conformance-human.stdout.txt` SHA-256 `3978c364b7de08c7a182abe6c343cc72373ce3ecabcfe4404fac80f38fe9735d`; provenance suite 4 pass.
- Reasoning: Issue 572 asks for fixtures and runs. The directories hold `records.jsonl`. The suite executed those records. The repository conformance runner discovers `fixture.json`, so `bun run conformance --human` reports OG-01, OG-02, and OG-17 `absent`.
- Limits: Reader resolution of the same cases is T12 and out of T7a scope. OG-17 records are isolated lines, not a live producer-without-end store.

### B-C-7

- Proposition: A descriptor with `from`, and a head with `inv`, `inv_derivation`, `triggered_by`, and `inputs_complete`, each validate.
- Asserting source: issue 572 test plan golden.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: independent cases `golden-descriptor-with-from` and `golden-head-invocation-members` schema-valid and contract-valid; TS reader `golden.state` `validated`; `bun run check` marked `docs/topics/parley-emit/README.md` lines 310–312 `example.ok`.
- Reasoning: The golden records match the committed schemas and the suite contract checker.
- Limits: Validation is schema validation plus the suite's two contract predicates, not T12 resolution.

### B-C-8

- Proposition: `from` beside `origin` is invalid.
- Asserting source: issue 572 test plan edges; contracts InputDescriptor section.
- Assessment: SUPPORTED as a contract-negative recorded by the suite. REFUTED as a schema-invalidity claim.
- Basis: SOURCE, EXECUTED
- Evidence: independent case `from-beside-origin` `schemaValid: true`, `contractValid: false`; TS reader `fromBesideOrigin.state` `validated`; mutant `from-origin-contract-negative-marked-valid` failed the suite.
- Reasoning: The generated schema admits the pair. The suite treats it as `contract_valid: false`. The TypeScript reader returns `validated`.
- Limits: See B-F-1. T7a claims that no reader refuses the pair.

### B-C-9

- Proposition: OG-01 identical bytes from different origins, OG-02 missing producer and declared external root, and OG-17 output referred to before the producer's end, each have golden fixtures that validate.
- Asserting source: issue 572 test plan edges.
- Assessment: SUPPORTED for vocabulary records. Reader distinction of unresolved versus external, and live end-ordering, are out of this task.
- Basis: SOURCE, EXECUTED
- Evidence: fixture replay of `og01-identical-bytes-from-producer-a/b`, `og02-missing-producer-from-unresolved-reference`, `og02-declared-external-root`, `og17-from-without-seq-before-producer-end`; independent probe skipped `og17-producer-outputs-without-end` because that probe compiled no `receipt.outputs` schema. The repository suite compiled that record and passed.
- Reasoning: The golden lines validate as records. The cases' reader observations remain for T12.
- Limits: No live store was built for OG-17.

### B-C-10

- Proposition: An `origin` value the schema does not list validates, and `origin` was not generated as a `const`.
- Asserting source: issue 572 test plan edges and known failure modes.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: independent inspection `originConst` null, `originEnum` null, `originType` `string`; case `unlisted-origin` schema-valid; TS reader `unlistedOrigin.state` `validated`; fixture `og02-unknown-origin-validates`.
- Reasoning: `origin` is `string` with `minLength` 1. The known failure mode did not occur.
- Limits: Empty `origin` is schema-invalid, as the fixtures record.

### B-C-11

- Proposition: `complete` was not placed on the descriptor as a named property.
- Asserting source: issue 572 known failure modes.
- Assessment: SUPPORTED for the named-property check. An open descriptor still schema-admits an unknown `complete`.
- Basis: SOURCE, EXECUTED
- Evidence: independent inspection `completeOnDescriptor` null; fixture `known-failure-complete-on-descriptor` `schema_valid: true`, `contract_valid: true`; OG-01 README states that open descriptors still validate an unknown member.
- Reasoning: The known failure mode, as the suite defines it, did not occur. Openness still admits the extra member.
- Limits: This pass did not treat open-descriptor admission as a T7a schema defect, because C5 placement is a named-member rule and the descriptor remains `@parley_vous_open`.

### B-C-12

- Proposition: The new members are optional; the changed schemas remain drafts under Unreleased; no writer emits the members; no reader resolves them.
- Asserting source: issue 572 safe intermediate state.
- Assessment: SUPPORTED for optionality, Unreleased drafts, writer non-emission, and no resolution code in the examined readers. Reader non-refusal is SUPPORTED for the TypeScript validator. Rust reader execution was not run.
- Basis: SOURCE, EXECUTED
- Evidence: required arrays omit the new members; `CHANGELOG.md` Unreleased entry at line 20; core writer sets `inv_derivation`, `triggered_by`, `inputs_complete`, `from`, and `origin` to `None`; Python and TypeScript count-example receipts contain none of those keys; TS reader validates contract-negative lines.
- Reasoning: Members can be absent. Executed writers omitted them. The TypeScript validator is schema-only and returned `validated` for lines the contract calls invalid.
- Limits: Finite writer runs. Core writer non-emission is SOURCE plus earlier Wasm identity digest match; the Wasm suites were skipped in the host `bun test` rerun.

### B-C-13

- Proposition: `CHANGELOG.md` Unreleased records each message changed.
- Asserting source: issue 572 docs.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:CHANGELOG.md#L20@e62919104c83f00baa8238bac55e3179c31a4f83` names draft `parley-vous.receipt.head`, `parley-vous.receipt.inputs`, and `parley-vous.run.bootstrap` 1.0.0.
- Reasoning: One Unreleased bullet covers the three messages and states the schema/contract split.
- Limits: Package changelogs do not mention the sync. Issue 572 names `CHANGELOG.md`.

### B-C-14

- Proposition: Writers do not emit the new members.
- Asserting source: pull request claims.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:crates/parley-vous-core/src/write/head.rs#L260-L267@e62919104c83f00baa8238bac55e3179c31a4f83`; `repo:crates/parley-vous-core/src/write/inputs.rs#L184-L185@e62919104c83f00baa8238bac55e3179c31a4f83`; `evidence/blind_pass/python-writer-members.json` SHA-256 `283e0c07ae055be1c3e5f466a27eba1d98e865acc5adfaed00565f107c9b67a1`; `evidence/blind_pass/ts-writer-members.json` SHA-256 `05fd3a5e488206b90eb09c29a3e7d5f98538c3a64bf094b26e4e9dd2a9711ae5`. Both searches returned empty `hits`. Executed heads carried `inv` and omitted `inv_derivation`, `triggered_by`, and `inputs_complete`. Descriptors omitted `from` and `origin`.
- Reasoning: Source omits the members. Two executed writers omitted them on the count example.
- Limits: Other writer programs were not executed. Wasm writer suites were skipped.

### B-C-15

- Proposition: Readers do not resolve or refuse the new members.
- Asserting source: pull request claims; safe intermediate state.
- Assessment: SUPPORTED for the TypeScript validator on the probed lines. UNRESOLVED for a full Rust reader execution.
- Basis: SOURCE, EXECUTED
- Evidence: `repo:packages/parley-vous/src/read/validate.ts#L154-L171@e62919104c83f00baa8238bac55e3179c31a4f83` validates against the shipped schema; `evidence/blind_pass/reader-validate.stdout.json` SHA-256 `87005fb1f86fb755916f8fecc919a547d9eb4315d20cb7d2a580deaa27a7ec89`.
- Reasoning: Golden, `from` beside `origin`, `inv_derivation` without `inv`, and unlisted `origin` all returned `validated`. No resolution of `from` or `triggered_by` was observed in that call.
- Limits: `reader-validate-probe.ts` constructed records in process. It did not load a store. Rust CLI validation of those lines was not run.

### B-C-16

- Proposition: `from` beside `origin` is `schema_valid: true` and `contract_valid: false`, and the suite evaluates that expectation.
- Asserting source: pull request claims.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: provenance suite reconfirm; independent replay of `neg-contract-from-beside-origin` and `neg-contract-from-beside-origin-external`; mutant output `evidence/blind_pass/mutant-from-origin-marked-valid.stderr.txt` SHA-256 `8acab1792a027c8f9562f0ca126a48803ffb6edd34f4ad497cf69f06eb009b55`.
- Reasoning: Unmutated suite passed. Flipping that one fixture's `contract_valid` from false to true made the suite fail with `contract=false` against expected true.
- Limits: Mutation calibration, not a historical RED of the candidate.

### B-C-17

- Proposition: `inv_derivation` without `inv` is the same kind of contract negative: schema-valid, contract-invalid, evaluated by the suite, not refused by a reader in this task.
- Asserting source: pull request claims.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: independent case `inv-derivation-without-inv`; fixture `neg-contract-inv-derivation-without-inv`; TS reader `derivationWithoutInv.state` `validated`.
- Reasoning: The suite predicate `derivationKeepsInv` fails when `inv_derivation` is present and `inv` is absent. The schema still admits the line.
- Limits: The suite does not check Table 5's converse or the `<name>/<version>` form.

### B-C-18

- Proposition: The committed JSON Schema is the contract readers validate against.
- Asserting source: spec §4.4; case header repository rule.
- Assessment: SUPPORTED as the repository rule and as the behavior of the TypeScript validator. The provenance contract predicates are additional suite checks, not reader refusals.
- Basis: SOURCE, EXECUTED
- Evidence: `repo:spec/parley-vous-v0.3.md#L625-L629@e62919104c83f00baa8238bac55e3179c31a4f83`; reader-validate probe.
- Reasoning: A reader that validates only the committed schema accepts `from` beside `origin`.
- Limits: This is the live reader contract for T7a. Later reader checks are out of scope.

### B-C-19

- Proposition: Schemas under Unreleased may change in place.
- Asserting source: case header; repository rules for draft schemas.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: changed messages remain version `1.0.0`; changelog marks them drafts under Unreleased.
- Reasoning: The change did not bump the message versions.
- Limits: Released snapshots were not re-examined beyond the Unreleased placement.

### B-C-20

- Proposition: Package schema copies were synced to generate commit `1a0d9a87`.
- Asserting source: pull request test plan.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `evidence/blind_pass/package-schema-pin-check.json` SHA-256 `9822465f42be4305835d1f7b38c5333798e00378fe28eb6a8eb4a36a51ec2dae`; core copies of the three schemas equal the root schema bytes and digests.
- Reasoning: Pins and digests match the current schema files.
- Limits: Pin identity is not an independent Docker regeneration.

### B-C-21

- Proposition: Local `bun test` on the green tree with the pinned Wasm module is 2473 pass, 3 skip, 0 fail.
- Asserting source: pull request test plan.
- Assessment: UNRESOLVED
- Basis: EXECUTED for a host `bun test` without Wasm variables; NONE for the claimed Wasm-enabled count.
- Evidence: `evidence/blind_pass/bun-test-rerun.stderr.txt` SHA-256 `6f410f79c1ca968abe8bf8d8e8a627a80db4576dcc03dcce8c4ab1fa9280dff0`: 2131 pass, 11 skip, 0 fail.
- Reasoning: This pass's valid rerun skipped Wasm suites because `PARLEY_VOUS_WASM_MODULE` and `PARLEY_VOUS_WIT_JSON` were unset. The claimed 2473/3 count was not reproduced.
- Limits: Skip of Wasm is explained by missing variables, not by a product failure in that rerun.

### B-C-22

- Proposition: `bun run typecheck` and `bun run check` passed.
- Asserting source: pull request test plan.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: typecheck reconfirm exit 0, stderr SHA-256 `01751a2b8d6de0241b4aca91ca3c5f155bb7668b9bfdf7ed7be19800de5a8d04`; earlier `bun run check` stdout SHA-256 `29796ab9799557fa5ab28ec8fdc1fc9ce9fee1c2d5687ccdfc14e1ecb468594a`, including the provenance README examples.
- Reasoning: Both commands completed successfully in this pass.
- Limits: `check` is the example checker, not Docker generate.

### B-C-23

- Proposition: CI on this head is claimed green by the author after the repair.
- Asserting source: case header acceptance criterion.
- Assessment: REFUTED as a statement about the snapshot pull-request body. GitHub checks on the head are REPORTED successful, except CodeRabbit skipping/NEUTRAL.
- Basis: SOURCE for the body; REPORTED for checks.
- Evidence: snapshot body lines 9 and 18; `evidence/blind_pass/gh-pr-view.json` SHA-256 `93ef1f791d347ef07e2e7e5d4830df9920441aac7694e5c56dc7169322707465`; `gh-pr-checks.txt`.
- Reasoning: The body says CI on `e6291910` is not claimed until the checks finish, and the CI checkbox is unchecked. Later `gh pr checks` listed cargo, checks, generate, and the other listed jobs as pass.
- Limits: This pass did not re-run those GitHub jobs.

### B-C-24

- Proposition: Table 5's `inv_derivation` form is `<name>/<version>`, and `inv_derivation` is required when `inv` is present.
- Asserting source: contracts Table 5; issue 572 acceptance “as contracts Table 5 … give it”.
- Assessment: SUPPORTED as prose and SDL description. REFUTED as a schema or current-reader enforcement claim. Current writers emit `inv` without `inv_derivation`, which the optional draft schema still admits.
- Basis: SOURCE, EXECUTED
- Evidence: Table 5 row; SDL descriptions; independent cases `inv-without-inv-derivation` and `inv-derivation-not-name-slash-version` both schema-valid and suite-contract-valid; executed writer heads carried `inv` and omitted `inv_derivation`.
- Reasoning: Safe intermediate keeps the member optional so lines written before the merge stay valid. Table 5 itself says the presence rule is a reader check. T8d owns writer emission of the derivation. T18 owns the line-level pair rule.
- Limits: This is a T7a vocabulary change. Later writer and reader tasks are out of scope.

## Attempts

### B-A-1

- Hypothesis: The committed schemas and the suite's contract predicates disagree with the 29 provenance fixtures, or with independently built golden and negative lines.
- Attacked contract: issue 572 golden, edges, known failure modes; pull request schema/contract split.
- Method: Independent Ajv 2020 probe `blind_pass/scratch/independent-schema-probe.ts` SHA-256 `62770b726f8a676182a89de148fe9056da4bfecf8db4545590e3fa2b028a211b`, cwd candidate schemas, oracle committed schemas plus from/origin and derivation-without-inv rules. Control: fixture `schema_valid` and `contract_valid` fields.
- Outcome: NOT_REPRODUCED
- Finding IDs: none for fixture mismatch. B-F-1 and B-F-2 rest on the probe's independent cases, not on fixture disagreement.
- Artifacts: `evidence/blind_pass/independent-schema-probe.stdout.json`
- Limits: Probe skipped `og17-producer-outputs-without-end`. Finite cases only.
- Exercised sequence: load schemas, compile, validate independent lines and fixture records.
- Asserted property: fixture expectations match independent evaluation.
- Executable witness: the probe script and stdout.
- Untested boundary: Rust schema evaluation; Docker regeneration.

### B-A-2

- Hypothesis: The repository provenance suite fails on the sealed head.
- Attacked contract: PR claim of 4 pass, 197 expects; fixture schema and contract expectations.
- Method: `bun test scripts/provenance-members.test.ts` in `$TMPDIR/…`. Oracle: suite exit and counts.
- Outcome: NOT_REPRODUCED
- Finding IDs: none
- Artifacts: first run `provenance-members.stderr.txt` SHA-256 `c51fef7834ca115d891bb6aae6bb042b233dfd12f5f4feb2977e914e925047cb`; reconfirm `provenance-members-reconfirm.stderr.txt`
- Limits: Passing the suite certifies only that suite under this host.
- Exercised sequence: load schemas and `records.jsonl`; Ajv; `checkRecord`; contract predicates.
- Asserted property: 4 pass, 0 fail, 197 expects.
- Executable witness: the two stderr files.
- Untested boundary: mutation of schema bytes; Docker regeneration.

### B-A-3

- Hypothesis: The suite would still pass if the from-beside-origin fixture claimed `contract_valid: true`.
- Attacked contract: PR claim that the suite evaluates `contract_valid: false`.
- Method: Fair copy by `git archive` of the sealed head under `blind_pass/scratch/mutant-from-origin-marked-valid`. Mutant name `from-origin-contract-negative-marked-valid`. Original `records.jsonl` SHA-256 `7acda58b19738ca760c85fea86d235144683dd93d931e605f279359119afa802`; mutated `154425640a8723c640194214fd3d3dfb7c58624c8209ebdcb3d781a55a159a91`. Command: `bun test scripts/provenance-members.test.ts` in the fair copy. Expected red: suite fails because evaluated contract is false while the fixture now expects true.
- Outcome: CONFIRMED_FINDING of suite sensitivity, not of a product defect. The unmutated suite still passes.
- Finding IDs: none as a product finding. Supports B-C-16.
- Artifacts: mutant stderr, patch-meta JSON SHA-256 `4c1512447f08762d5bbed849bfd8b062e90e24e15c1261d35a55ed61dc1f7a51`
- Limits: `scripts/run_mutant.py` was not used. The fair copy was a local archive. Calibration only.

### B-A-4

- Hypothesis: The TypeScript reader refuses `from` beside `origin` or `inv_derivation` without `inv`.
- Attacked contract: PR claim that readers do not refuse; spec §4.4 schema validation.
- Method: `blind_pass/scratch/reader-validate-probe.ts` SHA-256 `841d810e4e005c2682a8c313e051321057f613d12181d946544db10a2064a2e1`, importing `$TMPDIR/…` `validator()`. Oracle: `validated` versus `invalid`.
- Outcome: NOT_REPRODUCED. The reader did not refuse.
- Finding IDs: B-F-1 records the schema-reader acceptance of the contract-invalid pair.
- Artifacts: `reader-validate.stdout.json`
- Limits: In-process records, not a store read. Rust reader not executed.
- Exercised sequence: validate golden, from-beside-origin, derivation-without-inv, unlisted origin.
- Asserted property: reader state `validated` for all four.
- Executable witness: probe and stdout.
- Untested boundary: store load, Rust CLI, T12 resolution.

### B-A-5

- Hypothesis: The Python or TypeScript writer emits a new provenance or invocation member on an ordinary count run.
- Attacked contract: writer non-emission.
- Method: Run each writer in scratch directories `py-writer-run` and `ts-writer-run`. Search emitted receipts for `from`, `origin`, `inv_derivation`, `triggered_by`, `inputs_complete`, and `complete`.
- Outcome: NOT_REPRODUCED
- Finding IDs: none
- Artifacts: writer member JSON files and stdout jsonl
- Limits: One example program each. Core writer checked by source.
- Exercised sequence: writer start, input digest, end; parse receipt lines.
- Asserted property: no new-member keys.
- Executable witness: member JSON `hits: []` and receipt inspection.
- Untested boundary: other commands, redaction paths, Wasm writer.

### B-A-6

- Hypothesis: Host `bun test` fails on the sealed head.
- Attacked contract: repository gate; PR typecheck/test claims.
- Method: First run used `TMPDIR=$TMPDIR/…`. That path contains `tree` inside `street`. Python `scratch_free("tree")` failed.
- Outcome: INCONCLUSIVE. Faulty probe. Retracted as product evidence.
- Finding IDs: none
- Artifacts: `bun-test.stderr.txt` SHA-256 `0cb1620db61ffea9e5619dcf804d7316b34402c70d1c18c04a46c77a54d7530f` (2126 pass, 11 skip, 5 fail); retraction `bun-test-first-run-invalid.txt` SHA-256 `01cf2a57f38f48c8b4fb0e79073b96ad9ff29ddfcfc740ed023a43acfbbb4e67`
- Limits: Setup fault. Not diagnostic RED.

### B-A-7

- Hypothesis: Host `bun test` fails on the sealed head when TMPDIR avoids the substring `tree`.
- Attacked contract: repository gate.
- Method: Rerun with `TMPDIR=$TMPDIR/…`. Wasm variables unset.
- Outcome: NOT_REPRODUCED. 2131 pass, 11 skip, 0 fail.
- Finding IDs: none
- Artifacts: `bun-test-rerun.stderr.txt`
- Limits: Not the PR's Wasm-enabled count. Rust workspace is not run by `bun test`.
- Exercised sequence: full host `bun test`.
- Asserted property: 0 fail.
- Executable witness: rerun stderr summary.
- Untested boundary: Wasm boundary suites; cargo test.

### B-A-8

- Hypothesis: Local Docker `generate` or `generate:check` can be launched.
- Attacked contract: issue 572 generate acceptance; `Agents.md` generate:check.
- Method: Measure host free space against the 50 GiB `RESOURCES.md` floor. If below, do not launch Docker.
- Outcome: BLOCKED
- Finding IDs: none. Coverage limit, not a product defect.
- Artifacts: free-space measurements in this record; offline check outputs
- Limits: Offline digest check passed and is not Docker regeneration.

### B-A-9

- Hypothesis: The corpus runner treats OG-01, OG-02, and OG-17 as present fixtures.
- Attacked contract: issue definition of done “runs of those fixtures”; corpus README fixture discovery.
- Method: `bun run scripts/conformance.ts --human` in the sealed tree.
- Outcome: CONFIRMED_FINDING B-F-3 for runner visibility. The provenance suite still ran the records.
- Finding IDs: B-F-3
- Artifacts: `conformance-human.stdout.txt`
- Limits: Development-phase conformance also reported unrelated OG-06/OG-58 failures. Those cases are outside T7a and were not investigated as this change's defects.

### B-A-10

- Hypothesis: `origin` was generated as a `const`, or `complete` was added as a descriptor property.
- Attacked contract: issue 572 known failure modes.
- Method: Source inspection of generated descriptor properties; independent probe; provenance suite named-property assertions.
- Outcome: NOT_REPRODUCED
- Finding IDs: none
- Artifacts: independent inspection; suite reconfirm
- Limits: Open-descriptor admission of unknown `complete` remains, as B-C-11 records.

### B-A-11

- Hypothesis: Table 5 form and “required when `inv` is present” are enforced by the schema or the T7a suite.
- Attacked contract: Table 5; issue acceptance wording “as contracts Table 5 give it”.
- Method: Independent lines with `inv` and no `inv_derivation`, and with `inv_derivation: "core"`. Inspect schema `inv_derivation` and suite predicates.
- Outcome: CONFIRMED_FINDING B-F-2 for missing form constraint. The converse presence gap is recorded under B-C-24 as deferred reader/writer work, not as a T7a writer-emission defect.
- Finding IDs: B-F-2
- Artifacts: independent-schema-probe stdout
- Limits: No writer is supposed to emit `inv_derivation` in this task.

### B-A-12

- Hypothesis: GitHub checks on the sealed head failed.
- Attacked contract: repository CI, inspected as REPORTED.
- Method: `gh pr checks 668` and `gh pr view 668`.
- Outcome: NOT_REPRODUCED as a failed listed CI job. CodeRabbit skipping/NEUTRAL.
- Finding IDs: none
- Artifacts: `gh-pr-checks.txt`, `gh-pr-view.json`
- Limits: REPORTED. Snapshot PR body did not claim those checks.

### B-A-13

- Hypothesis: An accidental `--help` of a stale `parley-vous` binary is a HEAD witness.
- Attacked contract: execution honesty.
- Method: Earlier in this pass, `$TMPDIR/… --help` ran with cwd `~/git/parley-vous` and wrote receipt `01MA6WCK3V2ZXGGKARM8B9ZGTR.jsonl` into the main checkout. Binary mtime predates later HEAD commits. That run is not used as a HEAD witness.
- Outcome: INCONCLUSIVE as a candidate probe. Handling event. Sealed worktree remained clean. Receipt still present in the main checkout at this write.
- Finding IDs: none
- Artifacts: main-checkout receipt path named above. Not copied into case evidence.
- Limits: Wrong tree, stale binary.

## Findings

### B-F-1

- Related claims: B-C-8, B-C-16, B-C-18
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: SDL comment that the second exclusive pair cannot be rendered; schema `not` limited to `sha256` and `error`; independent from-beside-origin case; TS reader `validated`; changelog and PR disclosure.
- Impact: A schema consumer or reader that follows spec §4.4 validates only the committed JSON Schema → a descriptor carrying both `from` and `origin` is accepted as schema-valid → the line the contracts file and issue 572 test plan call invalid remains admissible until a later reader check refuses it.
- Severity: MODERATE. Bounded compatibility impairment of the exclusive rule for schema-only consumers. Current writers do not emit either member.
- Prevalence: Any future line that carries both members. Not observed in executed writers.
- Origin: INTRODUCED
- Intentionality: YES, disclosed as a generator limitation.
- Disclosure: DISCLOSED to pull-request, changelog, SDL, and OG README readers.
- Disposition: FOLLOW_UP. The T7a safe intermediate and the pull request's own claim keep reader refusal out of this task. The finding still records the gap between spec §4.4 and the exclusive rule.
- Decision relevance: Issue acceptance asks that the exclusions be stated, which they are. The test-plan edge “invalid” is met at the suite contract layer and not at the schema layer. Adjudication of whether that split is enough for merge belongs to the front office.
- Next check: After a generator that can encode a second exclusive pair, or a reader check assigned to refuse the pair, re-validate a from-beside-origin line as schema-invalid or reader-invalid.

### B-F-2

- Related claims: B-C-2, B-C-24
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: Table 5 form `<name>/<version>`; schema `inv_derivation` is string `minLength` 1 with no pattern; independent line `inv_derivation: "core"` schema-valid and suite-contract-valid.
- Impact: A later writer or third party emits `inv_derivation` that is not `<name>/<version>` → a schema-only reader accepts the line → Table 5 form is not enforced by the committed contract readers validate against.
- Severity: LOW. No current writer emits the member. T7a is vocabulary. Form is currently a description.
- Prevalence: UNKNOWN for future emitters. Absent from executed current writers.
- Origin: INTRODUCED
- Intentionality: UNKNOWN. Table 5 names the form; SDL description repeats it; schema does not constrain it. No statement was found that the form is intentionally unconstrained.
- Disclosure: UNDISCLOSED as a schema limitation in the pull request body, which discusses the exclusive-pair generator limit and the derivation-without-inv contract negative, not the form.
- Disposition: FOLLOW_UP
- Decision relevance: Does not falsify T7a optionality or non-emission. It remains a Table 5 gap for later emission.
- Next check: When T8d emits `inv_derivation`, require the form in schema or in the writer and a reader check.

### B-F-3

- Related claims: B-C-6
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: corpus README runner discovers `fixture.json`; OG-01/02/17 directories have `records.jsonl` and no `fixture.json`; conformance human table reports the three cases `absent`.
- Impact: A reviewer or later gate that reads only `bun run conformance` → sees OG-01, OG-02, and OG-17 `absent` → may treat T7a evidence as missing even though the provenance suite ran the records.
- Severity: INFORMATIONAL. No identified adverse product consequence for T7a vocabulary. The issue's fixture-and-run obligation is met by `records.jsonl` plus the provenance suite. T12 still owns reader observation in OG-01 and OG-02.
- Prevalence: Current runner on this head.
- Origin: INTRODUCED
- Intentionality: YES as to using `records.jsonl`; OG-01 README names the provenance suite as the validator. The corpus README still defines a fixture as `fixture.json`.
- Disclosure: DISCLOSED in the OG READMEs that the suite validates `records.jsonl`. The runner absence is visible in conformance output.
- Disposition: FOLLOW_UP
- Decision relevance: Does not by itself show missing fixtures. It is a corpus-runner visibility gap.
- Next check: Either add `fixture.json` cases the runner can execute, or record that T7a evidence is the provenance suite until T12 writes reader fixtures.

## Coverage

Stateful-code-review matrix:

| Row | Status | Attempts | Notes |
| --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | none | T7a change is schema vocabulary, fixtures, and non-emitting writers. No retry loop was changed. |
| Saved positive evidence | INAPPLICABLE | none | No saved-receipt invalidation path was changed. |
| Identity, switch, or readiness decisions | EXERCISED | B-A-4 | Canonical TypeScript reader accepted schema-valid contract-negative lines. Wire format is the committed schema. Untested: Rust reader process; interrupted schema read. |
| CLI and recovery commands | NOT_EXERCISED | B-A-13 faulty | No recovery-command change in scope. Accidental stale CLI help is not a HEAD witness. |
| Repository conventions | EXERCISED | B-A-2, B-A-7, B-A-8, B-C-22 | `Agents.md` read. Ran provenance suite, host `bun test` without Wasm, `bun run check`, `bun run typecheck`, offline generate check. Docker generate blocked by disk floor. GitHub checks REPORTED. |

Other coverage:

- Examined SDL, generated schemas, changelog, contracts Table 5, OG READMEs and records, provenance suite, package pins, core writer `None` assignments, Python and TypeScript writer receipts, TypeScript validator.
- Did not run Docker generate, cargo test, Wasm suites, or Rust reader validation of the contract-negative lines.
- Did not inspect `cache.hit` or lens `inv_derivation`, T7b transport, T8d emission, or T12 resolution, which the header places out of scope.
- Did not recheck prior-round findings; this pass was withheld from them.

## Limits and handling

- Local Docker generate and Docker `generate:check` were not launched. Host free space remained below 50 GiB.
- Offline generate check is digest agreement, not SDL-to-schema identity.
- First `bun test` is retracted as a TMPDIR setup fault.
- Accidental stale CLI `--help` wrote a receipt into `~/git/parley-vous`. Sealed worktree was not edited.
- Header body digest disagrees with the snapshot body digest. The snapshot text matches later `gh pr view` body text.
- Finite writer and reader probes do not establish universal non-emission or non-refusal.
- This pass does not decide merge readiness.

## What was run

Commands and preserved outputs under `$TMPDIR/…`:

- independent schema probe
- `bun test scripts/provenance-members.test.ts` (original and reconfirm)
- mutant provenance suite on a fair copy
- TypeScript reader validate probe
- Python and TypeScript writer example runs
- first `bun test` (invalid setup) and rerun with `TMPDIR=$TMPDIR/…`
- `bun run check`
- `bun run typecheck` (original and reconfirm, exit 0)
- `bun run generate:check -- --offline` (original and reconfirm)
- `bun run scripts/conformance.ts --human`
- package pin and digest inspection
- `gh pr checks 668` and `gh pr view 668` as REPORTED

Worktree HEAD remained `e62919104c83f00baa8238bac55e3179c31a4f83` with empty porcelain. No commit, push, or post was made.
