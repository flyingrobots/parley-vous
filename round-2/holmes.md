# Holmes testimony

Case `bs-pr668-572-2026-12-19-r2`. Round 2. Review basis `DELTA_ANCESTOR` from `7f3c054feef7cf8cac1b6919bb2de47ac9f62cc2` to `e62919104c83f00baa8238bac55e3179c31a4f83`. Fresh context. I did not author the change. I do not issue the Agency decision.

The delta is a fixture, suite, and documentation repair. The unchanged T7a vocabulary still has to stand on its own at the sealed head.

## Reading and execution basis

Read:

- Packet `$TMPDIR/…` (SHA-256 `ae7847ef57f7171452345405bee166cc963e78b9cb2df882817cdf1a5f2d0734`, 47943 bytes).
- Front evidence: `issue-572.json` (`491f9ae7390dfa1e9a555fc51a3bdfd5f6ab8d1cd3fd30817cd1052b3346d16c`), `pr-668.json` (`fe6918d2690443de8aa5d86db68738953e48e194b733834c902c55877ca6982e`), `pr-668-body.md` (`4781f3af5dba2c5cb2e059d8bb9959c6b0e32168b5bf3ce5e512b84b41a9c126`), `delta-7f3c054-e629191.diff` (`22f12d885f1c77f6aa2bd02b1d2b8fafa19c14eeb45135b25e4fbaa6f17b8e85`, identical to the live `git diff`), `prior-findings-to-recheck.md` (`cfb3a15765c6d3e89ac01ac719e42b6ff9a1d3c6e39fb4502b69ee780a9840b7`), `pr-commits.txt`, `snapshot-time.txt`.
- Sealed worktree `$TMPDIR/…` at `e62919104c83f00baa8238bac55e3179c31a4f83`, `git status --porcelain` empty before and after probes.
- Contracts Table 5 and the `InputDescriptor` section; SDL; generated schemas; fixtures; suite; changelog; living README; writers; TypeScript reader validator; package pins.
- Workspace memory notes on architecture, tooling, fixture rules, and the RFC task plan, then the live tree. Memory did not override live bytes.
- `TESTING_STANDARDS.md` and `TYPESCRIPT.md` before judging and running TypeScript tests. `RESOURCES.md` before considering Docker generate.

Did not read: `$TMPDIR/…`, `moriarty`, `evidence/prior`, or sibling papers. A directory listing showed those names; their contents were not opened.

Already knew, from the assignment and repository docs: this is T7a vocabulary work; T7b, T8d, and T12 remain out of scope.

Ran, with outputs under `$TMPDIR/…` and scratch under `$TMPDIR/…`: provenance suite, typecheck, `generate:check --offline`, `bun run check`, schema/reader probe, embedded-schema equality, prior-suite and `contract_valid` mutation witnesses. Command log: `execution-log.md`.

Could not inspect as execution: local Docker `bun run generate` / `generate:check`. Host free space was 25824960512 bytes, below the 50 GiB floor, so the Docker run was not launched. Full `bun test`, the Rust reader, and `bun run conformance` against `fixture.json` were not run. GitHub check status was inspected as REPORTED.

Isolation: probes ran on the host against a read-only sealed tree and scratch copies. No credential inspection. Network used for `gh` only.

## Case particulars

| Field | Value |
| --- | --- |
| Target | `https://github.com/flyingrobots/parley-vous/pull/668` at `e62919104c83f00baa8238bac55e3179c31a4f83` |
| Requested decision | Whether the sealed head meets issue 572 acceptance, definition of done, test plan, and the pull request's own claims, and is ready for a human merge decision. Merge is not requested. Holmes does not issue that decision. |
| Sealed basis | base/merge-base `0507d440ae680ef42aba9169544f0288f15a2a97`; current main recorded `b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb` |
| Dirty inputs | NONE |
| Author overlap | NONE for this reviewer |
| Scope | Delta hunks; contracts, callers, and tests they touch; every prior finding rechecked; enough unchanged T7a surface to judge remaining acceptance |

## Evidence manifest

Repository `flyingrobots/parley-vous`. Sealed HEAD `e62919104c83f00baa8238bac55e3179c31a4f83`. Runtime observed: Bun 1.4.5, Python 3.12.16, Docker 29.8.2 present and unused for generate.

Cite sealed bytes as `repo:path#Lstart-Lend@e62919104c83f00baa8238bac55e3179c31a4f83`. Material digests:

| Path | SHA-256 |
| --- | --- |
| `spec/parley-vous.graphql` | `4d0bea6cba22c48682db030653a618394d32c2fac973ba5ebe0c95ae793ca58c` |
| `schemas/parley-vous.receipt.head.schema.json` | `4e3b83cfee62b5c860b7512f522ae4a2f45c259b599af59c9e9f12d9f43192b4` |
| `schemas/parley-vous.receipt.inputs.schema.json` | `ad3aa8413fa355a502b0bb02b3462dc8c738de12a8a16f5a6ff69ee6df29a704` |
| `schemas/parley-vous.run.bootstrap.schema.json` | `dea68aff1452dc89c4658e7302b57a0b87c8c111fde798ed9a154a8c39996a96` |
| `generated/manifest.json` | `424b3735b48cd3956bf302b65917fe139a0ce4c0c0eea806ab4f65289b04d7b2` |
| `scripts/provenance-members.test.ts` | `c64ff4ac44ce8466fd2ecec1184a6cee7ab20883d8d6deeb68a0f0a04237c0b6` |
| `conformance/og/OG-01/records.jsonl` | `7acda58b19738ca760c85fea86d235144683dd93d931e605f279359119afa802` |
| `conformance/og/OG-02/records.jsonl` | `04b3402ade544fd54e5fe7155d4d95ead469437aea113ab99b418e8b8483e84f` |
| `conformance/og/OG-17/records.jsonl` | `e8f8f85a163b8950b82dc6ddad5a0e27d83f1f653b25a5397d404a272966bdfe` |
| `CHANGELOG.md` | `c0e0c8aa8ed16d4fb89701dfe87a4e4d126b7ccbe71d52034fc95ccb67296d11` |
| `docs/topics/parley-emit/README.md` | `9ed61fd321df5bea2de3f8b45639c86c511ed0bd68853a2dee4ba03665839e54` |

SDL digest matches `generated/manifest.json`. Root schema digests match the manifest, the TypeScript pin, and the Python pin. TypeScript embedded head, inputs, and bootstrap schemas are JSON-equal to the root files.

## Delta examined

`git diff 7f3c054..e629191` changes eight files: `CHANGELOG.md`; OG-01 README and records; OG-02 README and records; OG-17 records; `docs/topics/parley-emit/README.md`; `scripts/provenance-members.test.ts`. Two commits: `ce3aba8e` requires a `contract_valid` expectation; `e6291910` records those values. SDL, generated schemas, package pins, and writers are unchanged in this delta.

The suite now computes `okContract = okAjv && satisfiesProvenanceContract(record)` and compares it with `fx.contract_valid`. The contract helper refuses `from` beside `origin` on one descriptor, and `inv_derivation` without `inv` on the line. `repo:scripts/provenance-members.test.ts#L73-L93@e62919104c83f00baa8238bac55e3179c31a4f83`, `#L198-L200@e62919104c83f00baa8238bac55e3179c31a4f83`.

## Claims

### H-C-1

- Proposition: The sealed worktree is at `e62919104c83f00baa8238bac55e3179c31a4f83`, clean, and `7f3c054feef7cf8cac1b6919bb2de47ac9f62cc2` is an ancestor.
- Asserting source: case header.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: `git rev-parse`, `git status`, ancestor check.
- Limits: Identity of the sealed tree only.

### H-C-2

- Proposition: Optional members exist on the descriptor (`from`, `origin`), the bootstrap line and the head (`inv_derivation`, `triggered_by`), and the head (`inputs_complete`), with `from` and `origin` stated as mutually exclusive and `complete` excluded from the descriptor.
- Asserting source: issue 572 acceptance.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:spec/parley-vous.graphql#L96-L117@e62919104c83f00baa8238bac55e3179c31a4f83`, `#L163-L166`, `#L217-L230`; generated head schema properties; provenance suite tests 2 and 3 passed.
- Reasoning: Members are present and optional. Schema `not` still encodes only `sha256`/`error`. Exclusivity of `from`/`origin` is stated in SDL comments, contracts, fixtures, and the suite's contract helper, not in the generated schema.
- Limits: Presence and stated exclusion. Schema enforcement of `from`/`origin` is a separate claim.

### H-C-3

- Proposition: `inv_derivation` is on the bootstrap line, the head, and `receipt.inputs`.
- Asserting source: issue 572 acceptance; contracts Table 5 and the `InputDescriptor` section.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: SDL fields; generated schemas; suite test 3; OG-01 golden bootstrap, head, and `receipt.inputs` records.
- Limits: Vocabulary presence. The presence pair with `inv` is H-C-12 and H-C-13.

### H-C-4

- Proposition: `inputs_complete` on the head and `complete` on `receipt.inputs` are optional and closed to `claimed_complete`, `known_partial`, and `unknown`, at the footprint-record level and on no input descriptor as a named property.
- Asserting source: issue 572 acceptance.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: generated enums; suite assertions; `complete` absent from descriptor properties; probe `complete-on-descriptor` still schema-valid because descriptors are open (`additionalProperties` absent).
- Limits: Named-property exclusion. An unknown `complete` key on a descriptor still validates, which the known-failure fixture records.

### H-C-5

- Proposition: Generated files were committed with the SDL change, then both packages were synced and committed, in `AGENTS.md` order, and the copies at the sealed head still match the generate commit `1a0d9a874ced70651d1a247411bb42c92ccdba77`.
- Asserting source: issue 572 acceptance; PR body.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: commit order `1a0d9a87` then `32e335ef`; `git diff --quiet 1a0d9a87 e629191 -- schemas generated spec/parley-vous.graphql`; pin commit and file digests in `packages/parley-vous/src/schemas.ts` and `packages/parley-emit-py/parley_emit.py`; embedded-schema equality probe.
- Limits: Byte identity of committed generated files and pins. This does not re-run the Docker generator.

### H-C-6

- Proposition: `bun run generate` and `bun run generate:check` pass at the sealed head.
- Asserting source: issue 572 acceptance.
- Assessment: UNRESOLVED
- Basis: EXECUTED, REPORTED
- Evidence: offline `generate:check --offline` exit 0, `ok: true`. GitHub job `generate` on run 50471898013 SUCCESS for head `e6291910`, REPORTED. Local Docker generate was not launched.
- Reasoning: Offline check proves committed outputs match the manifest digests. It cannot prove the files are what the SDL generates. CI generate is the repository's Docker comparison, observed only as a GitHub check.
- Limits: Local Docker generate remains unexecuted in this examination.

### H-C-7

- Proposition: OG-01, OG-02, and OG-17 fixtures exist, and the pull request holds runs of those fixtures.
- Asserting source: issue 572 acceptance and definition of done.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: 14, 7, and 8 hand-written `records.jsonl` lines, each with `because` and `contract_valid`. `bun test scripts/provenance-members.test.ts` exit 0, 4 pass, 197 expects, matching the PR body count.
- Limits: These records are not corpus `fixture.json` files. `bun run conformance` was not run. T12 reader observation is out of scope.

### H-C-8

- Proposition: A descriptor with `from`, and a head with `inv`, `inv_derivation`, `triggered_by`, and `inputs_complete`, each validate.
- Asserting source: issue 572 test plan golden.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: OG-01 golden records; suite schema and contract expectations true; probe `golden-from-only` Ajv true and reader `validated`.
- Limits: Schema and T7a contract helper. Reader resolution of `from` is T12.

### H-C-9

- Proposition: `from` beside `origin` is `schema_valid: true` and `contract_valid: false`, and the suite evaluates that expectation.
- Asserting source: PR body; issue 572 test plan edge that the pair is invalid.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: OG-01 `neg-contract-from-beside-origin` and OG-02 `neg-contract-from-beside-origin-external`; probe Ajv true, `checkRecord.ok` true, TypeScript reader `validated`; mutation flipping OG-01 `contract_valid` to true failed the suite with `contract=false`.
- Reasoning: The test-plan word "invalid" is met as a contract negative, not as a schema refusal. The candidate states that distinction.
- Limits: No shipped reader refuses the pair. Safe intermediate state requires that.

### H-C-10

- Proposition: OG-01 identical bytes from different origins, OG-02 missing producer and declared external root, OG-17 output referred to before the producer's `end`, and an unlisted `origin` value, each validate as the test plan states.
- Asserting source: issue 572 test plan edges.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: corresponding golden fixtures; suite pass; probe `origin-vendor-mirror` Ajv true.
- Limits: Vocabulary validation. Unresolved versus external reading is T12.

### H-C-11

- Proposition: `origin` is not generated as a `const`, and `complete` is not placed on the descriptor as a named property.
- Asserting source: issue 572 known failure modes.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: generated `origin` is `type: string`, `minLength: 1`, no `const`, no `enum`; descriptor properties have no `complete`; suite test 2.
- Limits: Open descriptors still admit an unknown `complete` member.

### H-C-12

- Proposition: `inv_derivation` without `inv` is `schema_valid: true` and `contract_valid: false`, and the suite evaluates that expectation. No reader refuses it in this task.
- Asserting source: PR body.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: OG-01 `neg-contract-inv-derivation-without-inv`; probe Ajv true and reader `validated`; mutation flipping `contract_valid` to true failed the suite.
- Limits: The fixture is on the head. Bootstrap and `receipt.inputs` carry the same helper, but those carriers have no dedicated negative fixture.

### H-C-13

- Proposition: Writers do not emit the new members, and readers do not resolve or refuse them, in this pull request.
- Asserting source: issue 572 safe intermediate state; PR body.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: core head construction sets `inv_derivation`, `triggered_by`, and `inputs_complete` to `None`; `base()` sets descriptor `from` and `origin` to `None`; serde skips `None`; Python `_descriptor` emits `path`, optional `role`, `sha256` or `error` only; TypeScript writer sources under `packages/parley-vous/src/write` do not name the new members. Reader `validate.ts` validates against shipped schemas. Probe records with `from` beside `origin`, and with `inv_derivation` without `inv`, returned reader state `validated`.
- Limits: Source inspection of writers plus TypeScript reader execution. Rust reader process was not run. Schema admission is what the TypeScript reader uses.

### H-C-14

- Proposition: `CHANGELOG.md` Unreleased records each message changed.
- Asserting source: issue 572 docs.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:CHANGELOG.md#L20@e62919104c83f00baa8238bac55e3179c31a4f83` names head, inputs, and bootstrap drafts, the generator limitation, `contract_valid: false`, suite evaluation, and writer/reader non-emission and non-refusal.
- Limits: Root changelog. Package changelogs were not the issue's named surface.

### H-C-15

- Proposition: The committed JSON Schema is the contract readers validate against.
- Asserting source: repository rule, spec §4.4.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: spec §4.4 and SDL header; TypeScript reader compiles shipped schemas; probe showed schema-valid contract-invalid records as `validated`.
- Limits: Reader contract here is schema validation. Contract rules the schema does not encode are not reader refusals in T7a.

### H-C-16

- Proposition: Schemas under Unreleased may change in place.
- Asserting source: repository rule.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: changelog and spec §4.5 draft rule; the three messages remain 1.0.0 drafts.
- Limits: Draft status only.

### H-C-17

- Proposition: The living README `docs/topics/parley-emit/README.md` states that `from` and `origin` are mutually exclusive and that the generated schema admits the pair.
- Asserting source: prior F-2 allegation; current README.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:docs/topics/parley-emit/README.md#L307@e62919104c83f00baa8238bac55e3179c31a4f83`.
- Limits: That paragraph. It names exclusivity evaluation; it does not separately name the `inv_derivation` rule, which OG-01 README and the suite do.

### H-C-18

- Proposition: CI on `e6291910` is green.
- Asserting source: header's pull-request claims list; live GitHub, not the snapshot body.
- Assessment: SUPPORTED
- Basis: REPORTED
- Evidence: `gh pr checks 668` all listed CI jobs pass, including `generate` and `checks`. Snapshot PR body says CI is not claimed until checks finish.
- Limits: REPORTED GitHub status. Not executed here. CodeRabbit skipped.

### H-C-19

- Proposition: Local `bun test` on the green tree with the pinned Wasm module: 2473 pass, 3 skip, 0 fail.
- Asserting source: PR body.
- Assessment: UNRESOLVED
- Basis: NONE
- Evidence: not run in this examination.
- Limits: Provenance suite, typecheck, and example check were run. The full count was not.

### H-C-20

- Proposition: `bun run typecheck` and `bun run check` passed.
- Asserting source: PR body.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: typecheck exit 0; `bun run check` exit 0, summary `invalid: 0`, `passed: true`.
- Limits: Those two commands at the sealed head.

### H-C-21

- Proposition: Spec v0.3 §2.2 still describes input descriptors without the new optional members.
- Asserting source: prior F-4 allegation.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:spec/parley-vous-v0.3.md#L336-L347@e62919104c83f00baa8238bac55e3179c31a4f83` and the head example at `#L878-L884` still show path, role, digest, and error. Optional members may be absent.
- Limits: Spec prose was not in issue 572's acceptance list. Examples remain schema-valid (`bun run check`).

### H-C-22

- Proposition: The T7a suite's `contract_valid` encodes every Table 5 presence rule, including `inv_derivation` required when `inv` is present.
- Asserting source: inference from contracts Table 5 versus the suite comment.
- Assessment: REFUTED
- Basis: SOURCE, EXECUTED
- Evidence: suite comment and helper check only `from`/`origin` separation and `inv_derivation` without `inv`. Probe `inv-without-inv-derivation` is Ajv true and reader `validated`. Current writers still emit `inv` without `inv_derivation`.
- Reasoning: T7a safe intermediate keeps members optional. T18 owns the line-level invocation-pair rule. The suite states the narrower contract it evaluates.
- Limits: This refutes a broader reading of `contract_valid`. It is not a T7a acceptance miss on the claims the PR actually makes.

## Prior findings rechecked

These were allegations. None is adopted as a current verdict.

### Prior F-1 (alleged HIGH): `from` beside `origin` claimed refused; suite only inspected keys; schema and TypeScript reader admitted the pair

At the candidate, the schema and TypeScript reader still admit the pair (H-C-9, H-C-13). That admission is now stated in the fixtures, suite, changelog, and living README. The suite evaluates `contract_valid: false` from the record, not from the fixture name. At `7f3c054` the suite did inspect descriptor keys for names containing `from-beside-origin`, and it did not compare a `contract_valid` field. The prior suite still passes on the candidate fixtures (153 expects) and would not catch a flipped `contract_valid`. The candidate suite fails that flip.

The remaining schema and reader admission is the disclosed generator limitation and the safe intermediate state. The test-plan edge is now labeled honestly. I do not raise a current finding that T7a failed because the generated schema admits the pair.

### Prior F-2 (alleged MODERATE): living README said the pair was mutually exclusive and that schema and fixtures pin the vocabulary, without saying the schema admits the pair

The candidate README states mutual exclusion, schema admission, the generator cause, `contract_valid: false`, and suite evaluation (H-C-17). The alleged omission is not present at the candidate.

### Prior F-3 (alleged MODERATE): `inv_derivation` without `inv` validated; fixture claimed a reader check the pull request did not evaluate

Contracts still call this a reader check. The candidate fixture says the schema admits the line, `contract_valid` is false, the T7a suite evaluates that expectation, and no reader refuses it. The suite does evaluate it (H-C-12). The alleged unevaluated reader-check claim is not present.

### Prior F-4 (alleged LOW): spec v0.3 §2.2 still described input descriptors without the new optional members

Still true (H-C-21). Issue 572 acceptance did not require a spec prose update. Optional members need not appear in older examples. I do not raise this as a T7a acceptance finding.

## Findings

None. Zero findings is the result of this examination.

Material observations that do not meet the adverse-consequence rule for a finding: the schema-inspection test title still says "mutually exclusive" while that test checks schema shape, not `from`/`origin` exclusion; the later fixture test evaluates exclusion. `known-failure-complete-on-descriptor` carries `contract_valid: true` under the suite's stated definition of `contract_valid`. Corpus `records.jsonl` files are not `fixture.json` files; OG-47 uses the same vocabulary-fixture layout. The corpus two-run record is not in these directories or the PR body; the definition of done asks for the fixture runs, which the suite supplies.

## Attempts

### H-A-1

- Hypothesis: The candidate provenance suite passes at the sealed head.
- Attacked contract: issue 572 fixture runs; PR test-plan count.
- Method: `bun test scripts/provenance-members.test.ts` in `$TMPDIR/…`.
- Outcome: NOT_REPRODUCED as a failure. 4 pass, 197 expects, exit 0.
- Finding IDs: none
- Artifacts: `provenance-suite.stdout.txt`, `provenance-suite.stderr.txt`
- Limits: this suite only.
- NOT_REPRODUCED record: sequence was the four suite tests; asserted property was schema and contract expectations; witness is the command and stderr; untested boundary is full `bun test` and reader resolution.

### H-A-2

- Hypothesis: The generated schema, `checkRecord`, and TypeScript reader admit `from` beside `origin` and `inv_derivation` without `inv`.
- Attacked contract: generator limitation; reader non-refusal.
- Method: Ajv, `checkRecord`, and `validator()` on constructed records. Oracle: schema_valid true and reader `validated`.
- Outcome: CONFIRMED as admission, not as a product defect under T7a claims. Probe exit 0.
- Finding IDs: none
- Artifacts: `schema-reader-probe.ts`, `schema-reader-probe.stdout.txt`
- Limits: TypeScript reader only. Constructed records, not a full receipt load.

### H-A-3

- Hypothesis: Flipping a contract-negative `contract_valid` to true fails the candidate suite, and the prior suite does not.
- Attacked contract: suite evaluation of contract expectations.
- Method: scratch copies; mutate OG-01 lines; restore.
- Outcome: CONFIRMED_FINDING is not used; this is a regression witness. Candidate mutations exit 1 with `contract=false`. Prior suite on candidate fixtures exit 0. Restored candidate exit 0.
- Finding IDs: none
- Artifacts: mutation stdout/stderr files; `prior-suite-on-candidate-fixtures.*`; `scratch-candidate-suite.*`
- Limits: two flipped expectations. Not a mutation of the helper itself.

### H-A-4

- Hypothesis: Local Docker `generate:check` can be run.
- Attacked contract: issue 572 generate acceptance.
- Method: measure free space; do not launch below the 50 GiB floor.
- Outcome: NOT_ATTEMPTED
- Finding IDs: none
- Artifacts: execution log disk figures; GitHub generate job REPORTED
- Limits: resource floor. Offline digest check executed instead.

## Stateful code review coverage

| Row | Status | Reason / attempts |
| --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | T7a delta and vocabulary surface have no poll or retry loop. |
| Saved positive evidence | INAPPLICABLE | No saved receipt, revocation, or generation invalidation in this change. |
| Identity, switch, or readiness decisions | INAPPLICABLE | No runtime identity or readiness switch. `from`/`origin` are schema vocabulary; reader resolution is T12, out of scope. Schema versus contract admission was still probed in H-A-2. |
| CLI and recovery commands | INAPPLICABLE | No CLI or recovery-command change. |
| Repository conventions | EXERCISED | Read `AGENTS.md` generate/sync order, spec §4.4, corpus README. Ran provenance suite, typecheck, offline generate check, and example check. Native generate Docker job inspected as REPORTED. H-A-1, H-A-4. |

## Coverage limits

- Local Docker `generate` / `generate:check` not executed.
- Full `bun test` count in the PR body not reproduced.
- Rust reader not executed on the contract-negative records.
- `bun run conformance` not run; OG-01/02/17 have no `fixture.json`.
- Wasm-module suites not run.
- T7b, T8d, T12, cache.hit, lens `inv_derivation`, and merge remain out of scope.
- CI green is REPORTED.

## What the evidence establishes for the requested decision

At `e6291910`, the T7a vocabulary, fixtures, suite evaluation of the two contract negatives, living README disclosure, changelog, package pins, writer non-emission, and TypeScript reader non-refusal are supported by source and by the executed suite and probes. The prior allegations that the suite did not evaluate those negatives, and that the living README hid schema admission, are not sustained at this head. Local Docker generate remains an unexecuted check in this examination; GitHub reports the generate job successful. Holmes does not issue READY or any other Agency decision.

The pair still validates. The record now says so, and the suite now asks the record.
