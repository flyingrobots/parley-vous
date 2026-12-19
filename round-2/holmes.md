# Holmes verification

Role: Holmes. Phase: verification.

## Exposure and basis

Labeled sequential pass after Watson's first deposition. Fresh context was not available. Prior exposure includes the review request's Round 1 summary and the Round 1 case papers, read after the candidate corpus was inspected. I did not author the change.

Read: sealed worktree `$TMPDIR/…` at `fd4b7e6693a274649c574af04aefd45723b2defe`; contracts Tables 2, 3, 3a-i to 3a-v; issue 565; OG-58 corpus; `scripts/og-58.test.ts`; `scripts/conformance.ts` discovery; Round 1 papers on `baker-street/pr-662`.

Executed, artifacts under `evidence/holmes/`:

- Independent table oracle
- `bun test scripts/og-58.test.ts scripts/conformance.test.ts` with pinned wasm SHA-256 `80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4` and a scratch-built CLI
- `bun test scripts/og-58.test.ts` without wasm or `PARLEY_VOUS_CLI`
- `bun run check`, `bun run typecheck`
- Dual-reader `bun run conformance` at this head
- `cargo build -p parley-vous --bin parley-vous` with `CARGO_TARGET_DIR` in case scratch
- `node scripts/build-native-filesystem.mjs` after an initial full `bun test` failed for a missing native module
- Full `bun test` after the native build: 2107 pass, 11 skip, 0 fail

The subject worktree remained git-clean. Wasm was copied in only for test runs and removed afterwards. Native `.node` output is gitignored.

## Claims

H-C-1. The sealed head is `fd4b7e6693a274649c574af04aefd45723b2defe`. PR base and merge-base are `5fb0610292e3b1df5b6cf64ea7dcb258432e4891`. Round 1 head `cb36468ccec584afaaba03ff41de2217839464f4` is an ancestor. Assessment: SUPPORTED. Basis: SOURCE.

H-C-2. The delta from Round 1 changes nine paths: OG-58 README, `record.md`, CON02/CON01 consumer table, EDGE02, POL04 stores, POL04 table row, and `scripts/og-58.test.ts`. `packages/` and `crates/` are unchanged versus the PR base. Assessment: SUPPORTED. Basis: SOURCE.

H-C-3. All 30 producer combinations match Tables 3a-i to 3a-iii. Assessment: SUPPORTED. Basis: SOURCE, EXECUTED. Evidence: `evidence/holmes/table-oracle.stdout.txt` (`producer_mismatches 0`).

H-C-4. CON02 `lens_input.loss.bound` and `expected_producer.loss_bound` are `unknown`. Table 3a-iii row 2 gives that producer bound for quantity `at_least`. Assessment: SUPPORTED. Basis: SOURCE, EXECUTED. This repairs Round 1 F-1.

H-C-5. POL04 now has two stores. The permitted receipt bytes are identical. The stores differ by one `secret-audit` receipt. Both `expected_lens` objects are identical and match Tables 3a-ii and 3a-iii for the fixed marker. Assessment: SUPPORTED. Basis: SOURCE, EXECUTED. This repairs Round 1 F-3 as a corpus pair. The stores were not executed by a policy-capable reader.

H-C-6. CON01 through CON06 consumer values match Table 3a-v. CON01 `because` names the later producer's group for `sampled`. Assessment: SUPPORTED for consumer values and the disclosed later-producer assumption. Basis: SOURCE.

H-C-7. EDGE02 records a counted `not_permitted` entry as invalid. Assessment: SUPPORTED. Basis: SOURCE. This repairs Round 1 F-5.

H-C-8. `record.md` now claims the fixture-commit run reproduces the 48 committed member verdicts. This case's dual-reader run at `fd4b7e66` matched those 48 tuples. Assessment: SUPPORTED. Basis: SOURCE, EXECUTED. This repairs Round 1 F-6 for the recorded claim. The author's historical `5fb06102` process was not re-executed.

H-C-9. The runner still discovers only `fixture.json` and listed four OG-58 fixtures. Assessment: SUPPORTED. Basis: SOURCE, EXECUTED. Round 1 F-4 remains.

H-C-10. `bun test scripts/og-58.test.ts` passed 6/6 without wasm or CLI. Assessment: SUPPORTED. Basis: EXECUTED. Round 1 F-7 remains.

H-C-11. With wasm, CLI and native module present, full `bun test` passed. Assessment: SUPPORTED. Basis: EXECUTED.

H-C-12. GitHub checks at this head were still in progress when this paper was written: generate and directory-build succeeded; cargo was in progress; the `checks` workflow had not finished. Assessment: REPORTED, incomplete.

## Findings

H-F-4. Runner lists four `fixture.json` files, not `tables/*.json`. CONFIRMED, MODERATE, FOLLOW_UP. Same mechanism as Round 1 F-4.

H-F-7. OG-58 runner test can pass without an observed lens. CONFIRMED, LOW, FOLLOW_UP. Same mechanism as Round 1 F-7.

No HIGH finding remains open on the inspected corpus values.

## Coverage limits

Sequential review. POL04 stores not executed. Table records not executed by the runner. Fresh blind code pass not performed. CI incomplete at the time of this paper.
