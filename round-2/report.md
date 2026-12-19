# Current findings

Decision: READY for head `fd4b7e6693a274649c574af04aefd45723b2defe`. No open HIGH finding remains. Follow-ups F-4 and F-7 do not withhold READY.

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.

## Earlier repairs now verified

F-1 is repaired. CON02 now sets `lens_input.loss.bound` and `expected_producer.loss_bound` to `unknown` for quantity `at_least`, matching Table 3a-iii row 2. The maintained test asserts those values, and a mutant that restored `count_only` failed the suite.

F-3 is repaired. POL04 now has two stores under `tables/pol04-noninterference/`. The permitted receipt is byte-identical across the stores. The stores differ by one `secret-audit` receipt. Both `expected_lens` objects are identical. The README records that first-release `local-user` cannot execute the pair.

F-2 is repaired. `scripts/og-58.test.ts` now checks producer postures against Tables 3a-i to 3a-iii and asserts CON02 values. Mutants that falsified P01 or CON02 failed the suite.

F-5 is repaired. EDGE02 records a counted `not_permitted` entry as invalid.

F-6 is repaired. `record.md` now claims the fixture-commit run reproduces the 48 committed member verdicts. This case's dual-reader run at this head matched those tuples.

F-8 is repaired as a clarification. CON01 `because` now names a future producer that knows `sampled` in the examined, answer coarser group. Consumer values still match Table 3a-v row 1.

## Follow-ups

### F-4. Runner lists four `fixture.json` files, not `tables/*.json`

Severity: MODERATE. Status: CONFIRMED. Disposition: FOLLOW_UP.

The conformance runner discovers `fixture.json` only. Dual-reader execution listed four OG-58 fixtures and did not list the table records. T4b does not own the runner. The OG-58 README discloses that those combinations wait for a later adapter. Four runnable fixtures give an OG-58 runner result.

### F-7. OG-58 runner test can pass without an observed lens

Severity: LOW. Status: CONFIRMED. Disposition: FOLLOW_UP.

The OG-58 runner test asserts four fixtures, OG-58 failing, zero problems and development pass. It passed when wasm was absent and `PARLEY_VOUS_CLI` was unset. CI packs wasm before `bun test`. The dual-reader run with wasm and CLI reproduced the intended member failures.

## Checks

Passed: independent producer oracle, 30 combinations, 0 mismatches. Dual-reader run at this head with pinned wasm and CLI: four fixtures, both readers failing, OG-58 failing, 0 problems, development passed, 48 member tuples equal to committed `observed-5fb06102.jsonl`. Claimed suite with wasm and CLI: 53 pass, 0 fail. Full `bun test` after native build: 2107 pass, 0 fail. `bun run check` pass. `bun run typecheck` pass. GitHub checks at this head passed, CodeRabbit skipped.

Failed or absent: the OG-58 runner test still passes without wasm. The runner still does not list `tables/*.json`. POL04 stores were not executed by a policy-capable reader.

Unexamined or limited: sequential review by one reviewer; no fresh checker; no fresh blind code pass; the author's historical process on `5fb06102` was not re-executed.

## Merge note

This head is READY for issue 565. Follow-ups F-4 and F-7 remain visible. Merging stays with the reviewer or code owner.
