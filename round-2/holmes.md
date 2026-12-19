# Holmes testimony

Role: Holmes. Manner: plain.
Reading basis: sealed worktree `$TMPDIR/…` at `19734a5c2d722cf866c3e7bf06696e1b6c55359c`. I did not read sibling testimony. I ran the repository gates and `bun run generate:check`. I did not author the change.

## Claims

### H-C-1
Proposition: The sealed worktree HEAD is `19734a5c2d722cf866c3e7bf06696e1b6c55359c` on `feat/570-receipt-outputs-schema`, matching the requested pull-request head, with merge-base `5fb0610292e3b1df5b6cf64ea7dcb258432e4891`.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: `git rev-parse HEAD`; `git merge-base`; GitHub `headRefOid`.
Limits: later remote movement would stale this claim.

### H-C-2
Proposition: `parley-vous.receipt.outputs` exists as a 1.0.0 draft in `spec/parley-vous.graphql`, with generated schema `$id` `https://flyingrobots.dev/parley-vous/schemas/parley-vous.receipt.outputs/1.0.0`, required `outputs`, optional `complete` closed to `claimed_complete`/`known_partial`/`unknown`, and reserved-open `op`.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: SDL lines 376-387; `schemas/parley-vous.receipt.outputs.schema.json`; `scripts/receipt-outputs.test.ts` pass; `complete: null` rejected by Ajv in the Moriarty schema probe.
Limits: Table 5a conditionals are not schema keywords.

### H-C-3
Proposition: Legal Table 5a rows 1-5 and an unknown `op` validate against the generated schema; OG-47 golden fixtures include an entry with no digest and an entry stated `withheld`, distinct from `unknown`.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: `conformance/og/OG-47/records.jsonl` golden records; receipt-outputs tests 2 pass / 77 expects; schema probe legal rows.

### H-C-4
Proposition: Combinations the generator cannot state are recorded as fixtures: `sha256` beside `state`, delete with digest/bytes/`withheld`, produce/modify with bytes and state or neither, and duplicate `slot`.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: eight `table5a_negative` records; test asserts Ajv accepts them and the test-local Table 5a function rejects them.
Limits: the Table 5a function lives in the test, not in a shipped reader or writer.

### H-C-5
Proposition: Generated artifacts match the committed SDL: `bun run generate:check` exited 0 with `ok: true` and empty problems; manifest digests match the committed schema, bundle, Rust, TypeScript, and Python outputs observed in this case.
Assessment: SUPPORTED. Basis: EXECUTED, SOURCE.
Evidence: `evidence/gates/generate-check.stdout`; digest comparison of schema copies and manifest fields.
Limits: generate:check is the byte-for-byte generator check; bun test's offline digest check cannot by itself prove regeneration.

### H-C-6
Proposition: Package copies were synced after the SDL commit: pin `83dd6931ec980e295221e7a9dbbb89fb708fa0bf` holds the same schema bytes as HEAD; `SCHEMA_SOURCE.commit` in both packages names that commit.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: `git show` of the pin path; `packages/parley-vous/src/schemas.ts`; `packages/parley-emit-py/parley_emit.py`.

### H-C-7
Proposition: Named repository gates passed on this head: `bun test` 2110 pass, 11 skip, 0 fail; `bun run check` 63 ok, 0 invalid, passed true; `bun run typecheck` exit 0.
Assessment: SUPPORTED. Basis: EXECUTED.
Evidence: `evidence/gates/`.
Limits: WASM boundary suites skipped because `PARLEY_VOUS_WASM_MODULE` was unset, as AGENTS.md describes for `bun test`. CI `cargo` and `generate` jobs are REPORTED SUCCESS, not re-run in full here. A core subset of Rust tests was EXECUTED and passed.

### H-C-8
Proposition: `CHANGELOG.md` Unreleased records the new draft message; `schemas/released` is absent; draft status is allowed.
Assessment: SUPPORTED. Basis: SOURCE.

### H-C-9
Proposition: No writer stamps or emits `receipt.outputs` in this change; `SCHEMA_IDS` omits it.
Assessment: SUPPORTED. Basis: SOURCE.
Limits: T10b is out of scope.

### H-C-10
Proposition: Several living pages still say the packages ship seventeen schemas, while the tree now has eighteen top-level schema files.
Assessment: SUPPORTED. Basis: SOURCE.
Evidence: `packages/parley-vous/README.md`, `docs/topics/parley-emit/README.md` line 20, `packages/parley-emit-py/README.md`, `docs/topics/parley-read/README.md`, `docs/topics/message-sdl/README.md` "17 messages".
Limits: `schemas/README.md` was updated to 18.

## Findings

### H-F-1
Related: H-C-10. Status: CONFIRMED. Basis: SOURCE.
Evidence: living pages listed above.
Impact: a package consumer reading those pages → under-counts the shipped schema set → may believe `parley-vous.receipt.outputs` is not shipped.
Severity: LOW. Prevalence: the stale sentences remain in unchanged pages and in one changed page's surface table. Origin: INTRODUCED for the count becoming wrong at eighteen; the sentences themselves pre-existed at seventeen. Intentionality: UNKNOWN. Disclosure: the new outputs section and `schemas/README.md` disclose the new message; the count sentences do not.
Disposition: FOLLOW_UP. Decision relevance: does not violate issue 570's schema, fixture, generate, sync, or changelog criteria. Not HIGH.

### H-F-2
Related: H-C-4. Status: CONFIRMED. Basis: SOURCE, EXECUTED.
Evidence: generated schema has no `not`/`if` for Table 5a; checkRecord accepted `sha256` beside `state`, delete with digest, duplicate slot, and withheld with bytes.
Impact: a consumer who treats schema validation as the whole Table 5a contract → accepts records the contracts call invalid → later writer/reader work can still emit or admit them until those checks exist.
Severity: MODERATE if a shipped component claimed Table 5a enforcement; for this T10a change the issue allows fixture enforcement where the generator cannot state the rule, and the SDL comment discloses the limit. I treat the missing schema keywords as a disclosed generator limit, not a T10a contract break.
Disposition: FOLLOW_UP for later reader/writer checks. Decision relevance: issue 570 acceptance is schema where possible and fixture otherwise.

## Omissions and limits

- RFC OG-47 resolution (`matched_unchecked` / `withheld`) was not implemented; issue 570 places that on T12.
- `bun run conformance` reports OG-47 `absent` because the directory has no `fixture.json`. Development phase still passed. OG-06 failed as a pre-existing unit and did not fail the development summary.
- Full `cargo test --workspace` was not run in this case; CI cargo is REPORTED SUCCESS; a local subset passed.
- WASM suites were skipped in local `bun test`.

## Stateful coverage

Identity row: EXERCISED by comparing shipped schema copies, package pins, and identity `schemaSetDigest`. Polling, saved evidence, and recovery commands: INAPPLICABLE to this schema change.
