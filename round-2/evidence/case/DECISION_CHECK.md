# Decision check

Reviewer basis: SEQUENTIAL_SELF_CHECK.

Prior exposure: the same agent opened the case, wrote Watson first, Holmes, Moriarty, Watson recall, and the draft `case.json`. Author overlap: none. Fresh checker agent: unavailable. Fresh blind code pass: not performed.

Checked edition: `papers/CASE_FILE.md` after the CI-complete notes update. Input SHA-256 is the digest in that file's first comment.

Subject identity at check: worktree HEAD `fd4b7e6693a274649c574af04aefd45723b2defe`, git-clean; GitHub PR head the same; state OPEN, not draft.

## Mandatory checks

### Decision obligations

F-1. HOLDS as WITHDRAWN. Reopened CON02: quantity `at_least`, `lens_input.loss.bound` `unknown`, `expected_producer.loss_bound` `unknown`. Table 3a-iii row 2 gives `unknown`. The CON02 mutant failed the repaired suite.

F-3. HOLDS as WITHDRAWN. Reopened POL04: two store paths, identical `expected_lens` objects, permitted receipt bytes identical, stores differ by `01M81NYC9E28S33150VJB58002`. README discloses the `local-user` execution limit. The missing-store mutant failed the suite. Reader execution of the pair was not required of T4b.

F-4. HOLDS as FOLLOW_UP MODERATE. Reopened runner discovery and the dual-reader listing of four fixtures. The test-plan sentence remains unmet for table records. T4b does not own the runner. README discloses the adapter gap. This does not withhold READY.

F-7. HOLDS as FOLLOW_UP LOW. Reopened the no-wasm OG-58 suite: 6 pass. Dual-reader run with wasm and CLI reproduced the intended member failures.

No CRITICAL finding. No open HIGH finding. No demonstrated BLOCKED disqualifier.

### Material reassurances

The claim that all 30 producer combinations match the tables HOLDS on the independent oracle and the maintained suite.

The claim that both readers fail the four runnable fixtures HOLDS on the dual-reader run with pinned wasm and CLI. The 48 member tuples matched committed `observed-5fb06102.jsonl`.

The claim that F-2, F-5, F-6 and F-8 were repaired HOLDS on source and, for F-2, on mutants.

CI SUCCESS is REPORTED: `gh pr checks` at this head passed, CodeRabbit skipped.

Local full `bun test` HOLDS after the native module was built: 2107 pass, 0 fail. An earlier full run failed because the native module was absent; that was setup, not a product regression of this corpus change.

### Required repairs

None remain. Path to READY is empty.

### Probe dispositions

P-1, P-2 and P-3 HOLDS as PROMOTE: the maintained tests failed the corresponding mutants.

P-4 and P-5 HOLDS as ARCHIVE.

### Decision

READY HOLDS for this head against issue 565 and RFC OG-58, with follow-ups F-4 and F-7 and the disclosed coverage limits. Merging stays with the reviewer or code owner.

Recommendation: issue as drafted.
