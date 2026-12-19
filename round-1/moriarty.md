# Moriarty testimony

Role: Moriarty. Plain voice. Sequential pass. I did not author the change. I saw the sealed target. I did not treat sibling conclusions as evidence.

## Execution basis

Unsandboxed local macOS. Probes ran against the sealed worktree or a scratch crate that depended on it. Writes stayed under `$TMPDIR/…`. Network was not used for probes. Native addon was built only to make the repository gate runnable; that build is recorded as Holmes environment repair, not as a product mutation.

## Attempts

M-A-1. Hypothesis: generated schema rejects Table 5a illegal combinations.
Attacked contract: Table 5a; issue 570 schema-or-fixture rule.
Method: independent Ajv compile of the generated schema over `records.jsonl`.
Oracle: fixture `schema_valid`.
Outcome: NOT_REPRODUCED for schema rejection of table5a negatives. All eight table5a negatives were schema-valid, matching the fixtures.
Artifacts: `probe-validate.ts`, `probe-validate.out`.
Limits: Ajv plus the repository sha256 format; not a second generator run.

M-A-2. Hypothesis: shipped TypeScript reader refuses Table 5a illegal records.
Attacked contract: Table 5a "invalid"; spec §4.5 validation.
Method: `validator()` from `packages/parley-vous/src/read/validate.ts` over the same fixtures and extra probes.
Oracle: Table 5a illegal combinations should not be treated as fully valid if "invalid" means reader-invalid.
Outcome: CONFIRMED_FINDING. Every table5a negative returned `validated`. Extra probes `unknown op` with `sha256` and `state`, and `produce` with `bytes` and no `sha256`, also validated.
Finding: M-F-1.
Limits: TypeScript reader only in this probe.

M-A-3. Hypothesis: Rust core validator refuses a Table 5a illegal record.
Method: scratch crate calling `parley_vous_core::read::{Validation, Validator}`.
Inputs: illegal `sha256` beside `state`; legal withheld; `complete: null`.
Outcome: CONFIRMED_FINDING for the illegal pair. Illegal record `validated`; legal withheld `validated`; `complete: null` invalid.
Artifacts: `core-validate.out`.
Limits: three records, not the full fixture set.

M-A-4. Hypothesis: `complete: null` or required `complete` slipped through generation.
Method: schema inspection and fixture `schema_negative`.
Outcome: NOT_REPRODUCED. `complete` is not required; `null` is schema-invalid.

M-A-5. Hypothesis: `op` was generated as a closed enum.
Method: schema inspection and unknown-`op` golden fixture.
Outcome: NOT_REPRODUCED. `op` is a non-empty string. Unknown `op` validates.

M-A-6. Hypothesis: OG-47 corpus runner executes the new fixtures.
Method: `bun run conformance --human`.
Outcome: CONFIRMED_FINDING that OG-47 is `absent`. Development phase still passed.
Finding: M-F-3.

M-A-7. Hypothesis: local `bun test` failure is a defect of this head.
Method: first `bun test` without native addon; digest probe; native build; second `bun test`.
Outcome: NOT_REPRODUCED as a product defect. Digest of a fresh temp tree returned `input.unreadable` until `darwin-arm64.node` existed. After the build, digest succeeded and `bun test` passed.
Limits: first failure is environment. CI `checks` success remains REPORTED.

M-A-8. Hypothesis: package copies drifted from the generated schema.
Method: hash comparison of root schema, core schema-data copy, manifest digest, TypeScript and Python pins.
Outcome: NOT_REPRODUCED. Digests match `8f24678b...`; pins name `83dd6931`.

## Findings

M-F-1. Table 5a-illegal `receipt.outputs` records are schema-valid and reported validated by the TypeScript reader and the Rust core validator.
Status: CONFIRMED. Basis: EXECUTED, SOURCE. Severity: MODERATE for this T10a merge, because nothing emits the record and §4.5 validation is schema-based. The contract still calls those combinations invalid and names a reader check.
Disclosure: SDL comment and OG-47 README disclose the generator limit; CHANGELOG does not say the schema admits the illegal pairs.

M-F-2. CHANGELOG and the new parley-emit section say `sha256` and `state` are mutually exclusive without saying the shipped schema does not enforce that.
Status: CONFIRMED. Basis: SOURCE. Severity: MODERATE.

M-F-3. Corpus runner leaves OG-47 absent.
Status: CONFIRMED. Basis: EXECUTED. Severity: LOW. The added files are `records.jsonl` and a dedicated suite, not `fixture.json`.

## Faulty probe

The first probe heuristic `exclusive_keywords_present` matched substrings in descriptions. It is retracted. Parsed schema keywords show no exclusivity combinators. The retraction does not change M-F-1.

## Stateful coverage

Polling/retry: INAPPLICABLE. This change adds a draft schema and fixtures; it does not add a loop.
Saved positive evidence: INAPPLICABLE. No saved receipt of this message is produced.
Identity/readiness: EXERCISED for schema-set digest and package pins; Wasm module hash of the worktree file matched `coreSha256`. Linux artifact rebuild NOT_EXERCISED locally.
CLI/recovery: INAPPLICABLE.
Repository conventions: EXERCISED `bun test` after native addon, `bun run check`, `bun run typecheck`, `generate:check`.

## Untried vectors

Writer emission of illegal combinations (T10b). Reader `from` resolution for OG-47 (T12). Integration-phase conformance. Installed-package schema copies beyond the synced sources. Independent Linux Wasm rebuild.
