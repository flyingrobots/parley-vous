# Moriarty — Under what conditions it fails

Phase: initial inquiry, sequential labeled pass. Prior exposure: same context as the rest of this case, including Watson's first deposition and Holmes's executed checks. Blindness is not claimed. I did not treat Review 1's posted verdict as evidence.

A schema that admits a golden is not yet a schema that refuses the forgery beside it.

## Execution and isolation

Subject worktree `$TMPDIR/…` at `19734a5c2d722cf866c3e7bf06696e1b6c55359c`, tracked files clean. Scratch and outputs under `$TMPDIR/…`. Unsandboxed local macOS. Network used for GitHub inspection and for building the generate image; generator probes then ran with `--network none`. The subject checkout was not modified. Docker generate-stage image `baker-pr659-fresh-generate` id `sha256:63f3fcb0d0bd8e6177213715aec006b228d417dc2b60063ee5d9ab5e32b23abd`, pinned wesley 0.3.0-alpha.4 and wesley-parley-vous 0.1.0-alpha.3.

Stateful rows: polling, saved receipts, recovery commands — inapplicable. Identity of shipped schemas and pins was inspected. Repository checks were run.

## Attempts

M-A-1. Hypothesis: shipped TypeScript schema validators accept Table 5a-illegal records.
Attacked contract: contracts Table 5a; issue 570 fixture-where-cannot.
Method: `scratch/probe-validate.ts` against OG-47 records, Ajv 2020-12 with `parley-vous-sha256`, TypeScript `validator()`, writer `checkRecord`.
Oracle: fixture `schema_valid` / `table5a_valid`; independent Ajv compile of the shipped schema.
Outcome: CONFIRMED_FINDING for schema admission of Table 5a negatives.
Artifacts: `evidence/moriarty/probe-validate.ts`, `evidence/moriarty/probe-validate.out`.
Observed: golden withheld/unknown Ajv true, reader `validated`, writer ok. `neg-table5a-sha256-beside-state`, `neg-table5a-delete-with-digest`, `neg-table5a-produce-neither-digest-nor-state`: fixture schema_valid true, table5a_valid false, Ajv true, reader `validated`, writer ok. `complete: null` Ajv false, reader `invalid`, writer not ok. Item keywords `properties,required,type`; no `not`/`allOf`/`if`.
Limits: six named fixtures, not every Table 5a negative. Probe oracle agrees with the dedicated suite.

M-A-2. Hypothesis: the Rust shipped validator likewise validates a Table 5a-illegal record and refuses `complete: null`.
Method: scratch crate depending on `$TMPDIR/…`, `Validator::shipped()`.
Outcome: CONFIRMED_FINDING for the same schema-only behavior.
Artifacts: `evidence/moriarty/core-validate.rs`, `evidence/moriarty/core-validate.out`.
Observed: golden Validated; `sha256-beside-state` Validated; `complete-null` Invalid `/complete must be equal to one of the allowed values`.
Limits: three records.

M-A-3. Hypothesis: the pinned generator can emit `@parley_vous_exclusive` for `sha256` and `state` if `state` is a GraphQL enum, as the PR SDL uses.
Method: lower and render `scratch/genprobe/graphql-enum-exclusive.graphql` in the generate image, network none.
Oracle: generator success and a `not` exclusivity clause, as `receipt.inputs` already has for `sha256`/`error`.
Outcome: NOT_REPRODUCED as a successful encoding; the generator refused.
Observed: `LOWER:0`; `SCHEMA:1`; `Parley-vous vocabulary: @parley_vous_exclusive names OutputDescriptor.state, which has no single JSON type`.
Artifacts: `evidence/moriarty/generator-exclusive-probe.txt`, `evidence/moriarty/genprobe/graphql-enum-exclusive.graphql`.
Limits: one synthetic message, same directives as the repository SDL.

M-A-4. Hypothesis: the contracts spelling, `state: String @parley_vous_enum(...)` plus exclusive, lets the generator state exclusivity while keeping the closed set.
Method: `scratch/genprobe/string-enum-exclusive.graphql`.
Outcome: NOT_REPRODUCED. Same refusal: `state` has no single JSON type.
Artifacts: `evidence/moriarty/generator-exclusive-probe.txt`.
Limits: this is the contracts GraphQL, not a claim about a future generator.

M-A-5. Control: exclusive works when both named fields are unconstrained strings.
Method: `plain-string-exclusive.graphql`.
Outcome: NOT_REPRODUCED as a generator failure. SCHEMA:0; item schema contains `not.required: ["sha256","state"]`.
Limits: dropping the closed set would encode exclusivity and violate T10a's closed `state`.

M-A-6. Control: `String` plus `@parley_vous_enum` without exclusive renders a closed `enum`, including record-level `complete`.
Method: `string-enum-no-exclusive.graphql`.
Outcome: SCHEMA:0; `state.enum` `unknown`/`withheld`; `complete.enum` the three claim values. The PR GraphQL enums produce the same closed JSON Schema sets.
Limits: rendering only.

M-A-7. Hypothesis: `bun run conformance` executes the new OG-47 fixtures.
Method: Holmes/front-office `bun run conformance -- --human` at the sealed worktree.
Outcome: NOT_REPRODUCED as execution of OG-47. Table line: OG-47 absent. Development phase passed.
Limits: dedicated `scripts/receipt-outputs.test.ts` did run the fixtures.

M-A-8. Source: TypeScript reader validation is schema-only.
Basis: SOURCE. `packages/parley-vous/src/read/validate.ts` lines 154-171 compile the schema for the exact pair and return `validated` on success. No Table 5a branch.
Outcome: CONFIRMED_FINDING as the mechanism of M-A-1.

## Findings

M-F-1. Table 5a-illegal records validate against the shipped schema in Ajv, the TypeScript reader, the writer check, and the Rust shipped validator.
Status: CONFIRMED. Basis: EXECUTED.
Conditional impact: if a later writer or reader treats `validated` as Table 5a compliance, an entry with `sha256` beside `state` is accepted.
Severity: MODERATE. T10a allows fixtures where the generator cannot state the rule. M-A-3 and M-A-4 show this generator cannot keep `state` closed and exclusive.
Disposition candidate: FOLLOW_UP for T10b/T12, not a missing T10a schema encoding.

M-F-2. The contracts exclusive directive cannot be rendered by wesley-parley-vous 0.1.0-alpha.3 while `state` remains a closed set, whether spelled as a GraphQL enum or as `@parley_vous_enum`.
Status: CONFIRMED. Basis: EXECUTED.
This supports the fixture path. It is not itself a product defect.

M-F-3. OG-47 remains absent from the corpus runner.
Status: CONFIRMED. Basis: EXECUTED, SOURCE.
Severity: LOW. Dedicated suite covers the fixtures.

## Faulty probes

None retracted. The first generator `--version` call failed because `wesley-parley-vous` has no `--version`; lowering and rendering still ran. That usage error is not a product result.

## Untried vectors

I did not fuzz Table 5a. I did not attempt `@parley_vous_when` encodings of delete/bytes rules. I did not run the Wasm validator. I did not mutate the dedicated suite. Slot uniqueness across records is T10b, not this schema task.
