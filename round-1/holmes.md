# Holmes verification

Role: Holmes. Phase: verification.

## Exposure and basis

Labeled sequential pass by the same agent that wrote Watson's first deposition. Prior exposure: case opening, Watson first deposition, and the artifacts named below. Fresh context was not available. I did not author the change.

Read: packet `packets/holmes.md`; sealed worktree `$TMPDIR/…` at `cb36468ccec584afaaba03ff41de2217839464f4`; contracts Tables 2, 3, 3a-i to 3a-v and the drill-down paragraph; issue 565; corpus README files; OG-58 tables and runnable fixtures; `scripts/conformance.ts` discovery and fixture validation; `scripts/og-58.test.ts`; committed `observed-5fb06102.jsonl`.

Executed, with artifacts under `evidence/holmes/`:

- Independent table oracle `scratch/holmes/table-oracle.py`
- `bun test scripts/og-58.test.ts` on the subject worktree (wasm absent)
- `bun run check` and `bun run typecheck` on the subject worktree
- `bun run conformance` on the subject worktree without wasm or `PARLEY_VOUS_CLI`
- `cargo build -p parley-vous --bin parley-vous` with `CARGO_TARGET_DIR` in case scratch
- Dual-reader `bun run conformance` and the claimed 53-test suite on a fair copy `scratch/tree-cb36468` with pinned wasm SHA-256 `80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4` and the scratch CLI

The subject worktree remained clean. Wasm was staged only in the fair copy.

## Claims

H-C-1. The sealed head is `cb36468ccec584afaaba03ff41de2217839464f4` on `feat/565-og58-decision-table-corpus`, merge-base and PR base `5fb0610292e3b1df5b6cf64ea7dcb258432e4891`. Assessment: SUPPORTED. Basis: SOURCE. Evidence: `git rev-parse`, `gh pr view`. Limits: identity at seal time.

H-C-2. The change adds OG-58 corpus files and `scripts/og-58.test.ts` and does not modify `packages/`, `crates/`, or `schemas/`. Assessment: SUPPORTED. Basis: SOURCE. Evidence: `git diff --name-only` of the two commits.

H-C-3. The first commit `26c1442e` adds the corpus before any reader change; the second commit adds the baseline record and tests. Assessment: SUPPORTED. Basis: SOURCE.

H-C-4. `producer-combinations.json` holds all 30 existent combinations of the five Fixtures dimensions, excludes the two empty-`loss.by` plus inexact tuples, and each case's expected `coverage.inventory`, `coverage.examined` and `loss.bound` match Tables 3a-i to 3a-iii. Assessment: SUPPORTED. Basis: SOURCE, EXECUTED. Evidence: `evidence/holmes/table-oracle.stdout.txt` (`producer_mismatches 0`). Limits: the oracle implements the published tables; it is not a reader.

H-C-5. Policy rows POL01–POL06, drill-down DD01–DD05, and EDGE01 match the cited contract rows for the values they state. Assessment: SUPPORTED for the stated ledger and posture values. Basis: SOURCE, EXECUTED. Limits: POL01, POL02 and POL06 add `whole`/`none_in_scope` under an assumed otherwise-clean authorized scope; Table 3a-iv rows 1, 2 and 6 do not themselves state those postures.

H-C-6. Table 3a-v consumer expected values match the six fallback rows. Assessment: SUPPORTED. Basis: SOURCE, EXECUTED. Evidence: oracle consumer lines; contracts Table 3a-v.

H-C-7. CON02 `expected_producer.loss_bound` is `count_only` while the lens input carries `quantity: "at_least"`. Table 3a-iii gives `loss.bound: unknown` for any quantity that is not `exact`. Assessment: REFUTED as a producer value from Tables 3a-i to 3a-iii. Basis: SOURCE, EXECUTED. Evidence: `consumer-table-3a-v.json` CON02; contracts lines 266-273; oracle `CON02 ... stated_producer ... count_only ... tables_if_this_reader_is_producer ... bound unknown`.

H-C-8. CON01 `expected_producer.coverage_examined` is `whole` for invented kind `sampled`. A first-release producer that does not know `sampled` would classify it as not classified and write `examined: unknown`. The contracts caption allows a later producer that knows the kind to write `whole`. The fixture does not name the later kind's group. Assessment: UNRESOLVED as a producer value; the consumer values match Table 3a-v row 1. Basis: SOURCE, INFERENCE.

H-C-9. The runner discovers `fixture.json` only. It listed four OG-58 fixtures and did not list `tables/*.json`. Assessment: SUPPORTED. Basis: SOURCE, EXECUTED. Evidence: `scripts/conformance.ts` lines 7 and 251; dual-reader run `listed_og58_fixtures`.

H-C-10. Issue 565 test plan requires the runner to list every fixture of OG-58 and report each against both readers. Assessment: REFUTED for the table cases if those records are the fixtures; SUPPORTED only for the four runnable `read.lens` fixtures. Basis: SOURCE, EXECUTED. The OG-58 README discloses that the other combinations wait for a later adapter.

H-C-11. On a fair copy of this head, with the pinned wasm and a built CLI, both readers fail all four runnable fixtures, OG-58 is `failing`, `problems: 0`, development `passed: true`, and the 48 member verdicts match the committed `observed-5fb06102.jsonl`. Assessment: SUPPORTED. Basis: EXECUTED. Evidence: `conformance-head-dual.stdout.txt`. Limits: this run is at the fixture head, not a re-execution of the author's historical `5fb06102` process. The member comparison supports the committed record's member results.

H-C-12. `record.md` records a run on named `origin/main` `5fb06102` and does not record a run at the fixture commit. Assessment: SUPPORTED as a description of `record.md`. Basis: SOURCE. Corpus README item 3 asks for both runs. This case executed the fixture-head run.

H-C-13. Expected values in the runnable fixtures use contract spellings `none_in_scope` and `count_only`; current readers emit `none` and `count-only`. Assessment: SUPPORTED that the fixtures were not copied from current reader output. Basis: SOURCE, EXECUTED.

H-C-14. RFC case OG-58 requires a counted `not_permitted` rejection and two stores that differ only in whether a forbidden unit exists, giving identical lenses. `edges.json` has only `count: 0`. POL04 has descriptions and a boolean, not two stores or two lenses. Assessment: SUPPORTED as a completeness gap against RFC OG-58; issue 565's Fixtures list does not name the counted `not_permitted` edge, and its background names the noninterference pair. Basis: SOURCE.

H-C-15. `scripts/og-58.test.ts` checks producer tuple completeness and input/dimension agreement. It does not assert producer `expected.coverage_examined` or `expected.loss_bound`. Assessment: SUPPORTED. Basis: SOURCE. The independent oracle found those values correct at this head.

H-C-16. The OG-58 runner test asserts four fixtures, OG-58 `failing`, zero problems, and development pass. It passed on the subject worktree when the TypeScript adapter failed with "The bundled module is missing or unreadable" and the Rust reader was unavailable. Assessment: SUPPORTED. Basis: EXECUTED. Evidence: `conformance-head-no-cli.stdout.txt`; `bun-test-og58.stderr.txt`.

H-C-17. With wasm and CLI present, `bun test scripts/og-58.test.ts scripts/conformance.test.ts` gave 53 pass, 0 fail, 1638 expects. The pull request comment reported 1634 expects. Assessment: SUPPORTED that the suite passed in that environment. Basis: EXECUTED. The expect-count difference is recorded and not explained.

H-C-18. `bun run check` and `bun run typecheck` passed on the subject worktree. Assessment: SUPPORTED. Basis: EXECUTED.

H-C-19. GitHub checks at this head, except CodeRabbit skipped, completed SUCCESS. Assessment: SUPPORTED as REPORTED by `gh pr checks`. CI `checks` packs wasm before `bun test`.

## Findings

H-F-1. Wrong producer bound in CON02. Related: H-C-7, RFC OG-58, Tables 3a-iii and 3a-v. Status: CONFIRMED. Basis: SOURCE, EXECUTED. Impact: T8a1 or a later consumer-adapter author who treats `expected_producer` as the producer oracle would write or accept `count_only` for a non-exact quantity, which Table 3a-iii forbids. Audience: T8a1, corpus reviewers. Severity: HIGH, because a wrong expected value in this corpus is the risk issue 565 names, and RFC OG-58 requires producer values from Tables 3a-i to 3a-iii for every fixture. Prevalence: one of six consumer rows. Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: UNDISCLOSED in the pull request body. Disposition: REQUIRED_REPAIR. Decision relevance: issue 565 and RFC OG-58 require hand-written expected values from the tables.

H-F-2. The runner does not list the table cases. Related: H-C-9, H-C-10, issue 565 test plan. Status: CONFIRMED. Basis: SOURCE, EXECUTED. Impact: a merge that closes issue 565 on the test-plan sentence would be wrong; T8a1 cannot obtain runner verdicts for 26 producer combinations, policy, drill-down, or consumer rows from this head. Severity: HIGH if issue 565's test plan is an acceptance obligation; otherwise MODERATE as a disclosed adapter gap. I treat the issue test plan as part of the requested merge question because the issue lists it as a load-bearing section and the requested decision is merge of a PR that closes 565. Disposition: REQUIRED_REPAIR or INVESTIGATE depending on whether table JSON counts as a fixture the current runner was never required to list. The OG-58 README discloses the gap. Decision relevance: merge readiness for closing 565.

H-F-3. POL04 is not an executable two-store pair. Related: H-C-14, RFC OG-58, issue 565 background. Status: CONFIRMED. Basis: SOURCE. Impact: T8a1 cannot run the noninterference pair from the corpus; a later implementer must invent the stores. Severity: HIGH against RFC OG-58 and the issue background; the Fixtures paragraph requires one fixture for each Table 3a-iv row, which POL04 is as a table row. Disposition: REQUIRED_REPAIR if the pair must be two stores; otherwise FOLLOW_UP for T8a1 to supply stores. I record the missing stores as CONFIRMED incompleteness of the RFC obligation.

H-F-4. Counted `not_permitted` edge is absent. Related: H-C-14. Status: CONFIRMED against RFC OG-58. Issue 565 test plan names `count: 0` and unknown unit, not this edge. Severity: MODERATE. Disposition: FOLLOW_UP unless the RFC case is treated as closing criteria.

H-F-5. Producer integrity test does not check derived producer postures. Related: H-C-15. Status: CONFIRMED. Severity: MODERATE. A later edit could change a correct value to a wrong one and still pass. At this head the values match. Disposition: FOLLOW_UP.

H-F-6. Two-run rule: `record.md` omits the fixture-commit run. Related: H-C-12. Status: CONFIRMED as a record gap. This case's fixture-head run matched the committed member results. Severity: LOW. Disposition: FOLLOW_UP.

H-F-7. OG-58 runner test does not require an observed lens. Related: H-C-16. Status: CONFIRMED. Severity: LOW for this environment-sensitive check; CI packs wasm. Disposition: FOLLOW_UP.

## Coverage limits

I did not re-run the historical author process on a checkout of `5fb06102`. I compared member verdicts from a fixture-head dual-reader run to the committed JSONL. I did not run the full `bun test` workspace suite in this pass; CI reported SUCCESS. I did not inspect every receipt JSONL against the receipt schemas beyond reading the files. Stateful polling, saved-evidence, identity and CLI-recovery rows are inapplicable to this corpus change; repository conventions were checked by reading Agents.md fixture rules and running the native `bun test` / `conformance` / `check` / `typecheck` commands.

## Next checks

Moriarty should mutate producer expected values and CON02 in a copy to see whether the committed tests fail, and should try to treat table files as runner fixtures.
