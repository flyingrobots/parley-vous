# Current findings

Decision: CHANGES_REQUIRED for head `cb36468ccec584afaaba03ff41de2217839464f4`. Open HIGH findings F-1 and F-3 prevent READY. Path to READY: repair F-1 and F-3.

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.

## Required repairs

### F-1. CON02 producer `loss.bound` contradicts Table 3a-iii

Severity: HIGH. Status: CONFIRMED. Disposition: REQUIRED_REPAIR.

CON02 records `expected_producer.loss_bound` as `count_only` while `lens_input` carries quantity `at_least`. Table 3a-iii maps any quantity that is not `exact` to `loss.bound` `unknown`. RFC OG-58 requires a producer to write the three values Tables 3a-i to 3a-iii give. Issue 565 names a wrong expected value as the risk that binds T8a1. A T8a1 implementer who treats `expected_producer` as the producer oracle would write or accept `count_only` for a non-exact quantity.

The consumer bound `unknown` matches Table 3a-v row 2. The producer field does not. An independent table oracle recorded `stated_producer` bound `count_only` and tables-if-producer bound `unknown`.

Evidence: `conformance/og/OG-58/tables/consumer-table-3a-v.json` lines 22-31 at `cb36468c`; `docs/rfc/0001-contracts.md` lines 266-273; Holmes table oracle output.

Proposed repair W-R-1: set CON02 `expected_producer.loss_bound` to `unknown`. Set `lens_input.loss.bound` to `unknown` if that input is meant to be a lawful producer line. Keep `expected_consumer.loss_bound` as `unknown`. Cite Table 3a-iii row 2 for the producer and Table 3a-v row 2 for the consumer. Add a test that asserts the producer bound.

### F-3. POL04 is not an executable two-store noninterference pair

Severity: HIGH. Status: CONFIRMED. Disposition: REQUIRED_REPAIR.

POL04 describes a noninterference pair and sets `must_produce_identical_ledger_and_posture`, but supplies neither two stores nor two expected lenses. Issue 565 background says the noninterference pair of two stores is among the OG-58 fixtures. RFC case OG-58 says the two stores give identical lenses. T8a1 cannot execute the pair from this corpus and must invent the stores.

The pull request body says POL04 includes the explicit two-store noninterference pair. The file holds descriptions and a boolean.

Evidence: `conformance/og/OG-58/tables/policy-table-3a-iv.json` lines 44-66 at `cb36468c`; RFC OG-58 line 717; issue 565 background.

Proposed repair W-R-3: add two hand-written stores, or two `read.lens` fixtures if a first-release policy can express the pair, that differ only in whether a unit of the forbidden class exists, with identical expected ledger and posture matching POL04. If first-release `local-user` cannot express the policy, record that limit in the OG-58 README and still write the two stores and identical expected lenses.

## Follow-ups

### F-2. Integrity tests do not check producer postures or CON02 values

Severity: MODERATE. Status: CONFIRMED. Disposition: FOLLOW_UP.

`scripts/og-58.test.ts` checks producer tuple completeness and some policy, drill-down and consumer fields, but does not assert producer expected examined or bound, and does not assert CON02 values. Mutants that falsified those values left the suite green. At this head the 30 producer postures matched an independent table oracle. Include a detecting assertion with the F-1 repair so the wrong value cannot return unnoticed.

### F-4. Runner lists four `fixture.json` files, not `tables/*.json`

Severity: MODERATE. Status: CONFIRMED. Disposition: FOLLOW_UP.

The conformance runner discovers `fixture.json` only. Dual-reader execution listed four OG-58 fixtures and did not list the table records. Issue 565's golden test-plan sentence is unmet for those records. T4b does not own the runner. The OG-58 README discloses that those combinations wait for a later adapter. Four runnable fixtures give an OG-58 runner result. Definition of Done asks for the corpus and a runner result for OG-58.

### F-5. No counted `not_permitted` edge

Severity: MODERATE. Status: CONFIRMED. Disposition: FOLLOW_UP.

RFC case OG-58 requires rejection of a `not_permitted` entry with a count. `edges.json` records only count 0. Issue 565 test plan names count 0 and unknown unit. T4c owns negative fixtures for forbidden members.

### F-6. `record.md` omits the fixture-commit run

Severity: LOW. Status: CONFIRMED. Disposition: FOLLOW_UP.

`conformance/og/README.md` item 3 asks for a run at the fixture commit as well as `origin/main`. `record.md` records only `origin/main` `5fb06102`. This case ran the fixture head and matched the 48 committed member verdicts. Issue 565 evidence asks for the runner result on a named `origin/main` commit, which `record.md` supplies.

### F-7. OG-58 runner test can pass without an observed lens

Severity: LOW. Status: CONFIRMED. Disposition: FOLLOW_UP.

The OG-58 runner test asserts four fixtures, OG-58 failing, zero problems and development pass. It passed when the TypeScript adapter failed for a missing wasm module and the Rust reader was unavailable. CI packs wasm before `bun test`. The dual-reader run with wasm and CLI reproduced the intended member failures.

### F-8. CON01 producer `whole` for invented kind `sampled`

Severity: MODERATE. Status: HYPOTHESIS. Disposition: FOLLOW_UP.

CON01 `expected_producer.coverage_examined` is `whole` for invented kind `sampled`. A first-release producer would treat an unknown kind as not classified. The fixture does not name the later kind's group. Consumer values for CON01 match Table 3a-v row 1, which is the issue 565 obligation for that row.

## Checks

Passed in this case: independent producer oracle, 30 combinations, 0 mismatches. Dual-reader run at the fixture head with pinned wasm and CLI: four fixtures, both readers failing, OG-58 failing, 0 problems, development passed, 48 member tuples equal to committed `observed-5fb06102.jsonl`. Claimed suite with wasm and CLI: 53 pass, 0 fail, 1638 expects. `bun run check` pass. `bun run typecheck` pass. GitHub checks at this head succeeded except CodeRabbit skipped.

Failed or absent: the integrity suite stayed green on P01 and CON02 value mutants. The subject worktree lacked the gitignored wasm module until a fair copy used a pinned module.

Unexamined or limited: sequential review by one reviewer; no fresh checker; no fresh blind code pass; the author's historical process on `5fb06102` was not re-executed; full workspace `bun test` was not rerun locally after wasm staging.

## Merge note

This head is not READY. Repair F-1 and F-3. Follow-ups remain visible and do not themselves withhold merge once those repairs are checked. Merging stays with the reviewer or code owner.
