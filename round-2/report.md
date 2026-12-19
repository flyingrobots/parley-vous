# Current findings

No finding requires a repair before merge.

## Follow-ups

F-1, LOW, CONFIRMED. Several living pages still say the packages ship seventeen schemas or seventeen messages. This change added an eighteenth. A consumer who counts from those pages can under-count the shipped set. `SCHEMAS` and `schemas/` hold eighteen. Update the stale counts.

F-2, MODERATE, CONFIRMED. The generated schema and `checkRecord` admit Table 5a combinations the contracts call invalid, including `sha256` beside `state`, a delete with a digest, `withheld` with `bytes`, and a duplicate `slot`. Issue 570 allows fixture enforcement where the generator cannot state those rules. The OG-47 fixtures record the exclusions. Later writer and reader work still need to enforce them.

## Checks

`bun test`: 2110 pass, 11 skip, 0 fail.
`bun run check`: 63 ok, 0 invalid, passed true.
`bun run typecheck`: exit 0.
`bun run generate:check`: exit 0, `ok: true`, no problems.
`scripts/receipt-outputs.test.ts`: 2 pass.
WASM boundary suites in `bun test` were skipped because `PARLEY_VOUS_WASM_MODULE` was unset.

## Decision

READY to merge head `19734a5c2d722cf866c3e7bf06696e1b6c55359c` against issue 570. Draft status under Unreleased is allowed. Follow-ups F-1 and F-2 do not withhold READY.
