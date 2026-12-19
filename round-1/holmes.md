# Holmes — verification

Case `bs-pr668-572-2026-12-19`. Role: Holmes. Sequential labeled pass after Watson’s first deposition. Not an independent context. I did not issue a decision.

> The count of members is correct. The claim that a check refuses the forbidden pair has taken a liberty.

## Reading and execution basis

Sealed worktree `$TMPDIR/…` at `7f3c054feef7cf8cac1b6919bb2de47ac9f62cc2`, base and merge-base `0507d440ae680ef42aba9169544f0288f15a2a97`. Dirty inputs: none at seal and at recheck. I inspected SDL, schemas, generated bindings, package pins, changelog, fixtures, the T7a suite, writers, the TypeScript reader, contracts, spec §4.4, and the OG-47 suite as precedent. I executed `bun test scripts/provenance-members.test.ts`, `bun run generate:check`, `bun run check`, `bun run typecheck`, a RED replay of commit `92f9a460`, and `bun test` after staging the CI Wasm whose SHA-256 matches `packages/parley-vous/core/identity.json`. An earlier unstaged `bun test` failed because a leftover local Wasm did not match that pin; that failure is an environment mismatch, not a product result. CI on the sealed head is REPORTED green, including `generate`. I did not independently run `cargo test`.

## Claims

**H-C-1.** Optional members `from` and reserved-open `origin` exist on `InputDescriptor` in the SDL and generated head and inputs schemas; `origin` is not a `const` or closed enum. Assessment: SUPPORTED. Basis: SOURCE, EXECUTED. Evidence: `spec/parley-vous.graphql` InputDescriptor; `schemas/parley-vous.receipt.head.schema.json`; `scripts/provenance-members.test.ts` lines 99–123; suite 4 pass.

**H-C-2.** `inv_derivation` is optional on bootstrap, head and `receipt.inputs`; `triggered_by` is optional on bootstrap and head; `inputs_complete` is optional and closed on the head; `complete` is optional and closed on `receipt.inputs` and is not a named descriptor property. Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.

**H-C-3.** `bun run generate:check` passed in Docker; schema blobs at the generate commit `1a0d9a874ced70651d1a247411bb42c92ccdba77` match head; both packages pin `SCHEMA_SOURCE.commit` to that generate commit. Assessment: SUPPORTED. Basis: EXECUTED, SOURCE. Evidence: `evidence/holmes/generate-check.stdout`; blob equality of the three changed schemas.

**H-C-4.** Generated head `inputs.items.not` requires `sha256` and `error` only. There is no schema `not` for `from` and `origin`. Assessment: SUPPORTED. Basis: SOURCE.

**H-C-5.** Independent Ajv 2020 validation admits a head and a `receipt.inputs` record with `from` beside `origin`, and admits `inv_derivation` without `inv`. The same validator rejects `sha256` beside `error`. Assessment: SUPPORTED. Basis: EXECUTED. Evidence: `evidence/moriarty/ajv-probe.json`. Holmes relies on that executed probe and on source inspection of the schema `not`.

**H-C-6.** The TypeScript reader `validator()` reports a head with `from` beside `origin` as `validated`, and reports `sha256` beside `error` as `invalid`. `checkRecord` accepts the from-beside-origin record. Assessment: SUPPORTED. Basis: EXECUTED. Evidence: `evidence/moriarty/reader-validate-probe.json`, `evidence/moriarty/checkrecord-probe.json`.

**H-C-7.** `scripts/provenance-members.test.ts` asserts `schema_valid` with Ajv. For names containing `from-beside-origin` it asserts that the fixture record itself holds both keys. It does not ask a reader, `checkRecord`, or schema to refuse the pair. The test name says `from` and `origin` are mutually exclusive; the exclusive assertion expects `["error","sha256"]`. Assessment: SUPPORTED. Basis: SOURCE, EXECUTED. The suite passed 4 tests at head.

**H-C-8.** OG-01 fixture `neg-contract-from-beside-origin` has `schema_valid: true` and `because` text: “the schema admits the pair and the contract check refuses it.” The RED commit `92f9a460` named the same record `neg-schema-from-beside-origin` with `schema_valid: false`; the RED suite failed because Ajv returned true. Assessment: SUPPORTED. Basis: SOURCE, EXECUTED. Evidence: `evidence/holmes/red-provenance-test.stderr`.

**H-C-9.** OG-47’s suite evaluates `table5a_valid` through `satisfiesTable5a` for schema-admitted Table 5a negatives. The T7a suite has no corresponding `contract_valid` expectation. Assessment: SUPPORTED. Basis: SOURCE. Evidence: `scripts/receipt-outputs.test.ts`; `scripts/provenance-members.test.ts`.

**H-C-10.** Core writers leave `from`, `origin`, `inv_derivation`, `triggered_by`, `inputs_complete` and `complete` unset (`None`). Assessment: SUPPORTED. Basis: SOURCE. Evidence: `crates/parley-vous-core/src/write/head.rs`, `inputs.rs`, `start.rs`.

**H-C-11.** `CHANGELOG.md` Unreleased records the new members and states that `from` beside `origin` is a contract check because the generator refuses a second `@parley_vous_exclusive`. Assessment: SUPPORTED. Basis: SOURCE.

**H-C-12.** `docs/topics/parley-emit/README.md` says `from` and `origin` are mutually exclusive and that the schema and fixtures pin the vocabulary. It does not say the schema admits the pair. Assessment: SUPPORTED. Basis: SOURCE.

**H-C-13.** Commit order is RED fixtures, then SDL and generate, then package sync. Assessment: SUPPORTED. Basis: SOURCE.

**H-C-14.** Staged `bun test` with the CI Wasm pin: 2131 pass, 11 skip, 0 fail. Assessment: SUPPORTED. Basis: EXECUTED. Limits: this is the local suite after staging a downloaded CI artifact; it is not a re-run of GitHub Actions.

**H-C-15.** Issue 572 test plan edge “`from` beside `origin` is invalid” is not demonstrated by schema rejection or by a product contract check at this head. Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.

## Findings

**H-F-1.** The T7a fixtures and pull request state that a contract check refuses `from` beside `origin`, while the suite only inspects fixture keys and the shipped schema and TypeScript reader admit the pair. Status: CONFIRMED. Severity: HIGH. Impact: a schema consumer or TypeScript reader presented with the pair → treats the record as validated → accepts a combination issue 572’s test plan calls invalid and contracts call mutually exclusive. Disposition candidate: REQUIRED_REPAIR. Disclosure: the generator limitation is disclosed; the missing refusal is not disclosed to a reader of the fixture `because` text or the living README.

**H-F-2.** The living README states mutual exclusion without the schema-admits qualification. Status: CONFIRMED. Severity: MODERATE. A package reader may expect schema rejection that does not occur.

**H-F-3.** `inv_derivation` without `inv` is recorded as a contract negative and is schema-valid and reader-validated. Contracts already name this a reader check. Safe intermediate state says no reader resolves the members. Status: CONFIRMED as schema admission. Whether T7a must ship the reader check is a scope question for adjudication.

## Coverage limits

No independent `cargo test`. Fresh investigator contexts unavailable. Conformance runner looks for `fixture.json`, so OG-01/OG-02/OG-17 `records.jsonl` are not loaded by `bun run conformance`; OG-47 has the same layout. Spec v0.3 §2.2 was not updated; issue 572 scope lists SDL, schemas, fixtures and changelog.

> The members are present. The refusal is not.
