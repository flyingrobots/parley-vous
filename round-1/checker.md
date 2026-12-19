# Decision check

Reviewer basis: SEQUENTIAL_SELF_CHECK.

Prior exposure: the same agent opened the case, wrote Watson first, Holmes, Moriarty, Watson recall, and the draft `case.json`. Author overlap: none. Fresh checker agent: unavailable.

Checked edition: `papers/CASE_FILE.md` input SHA-256 `be719b4e590b27dc7a68dc81221b7d6a5e4f65d218987e8991dd9b7d8b36e150`.

Subject identity at check: worktree HEAD `cb36468ccec584afaaba03ff41de2217839464f4`, clean; GitHub PR head the same; state OPEN, not draft.

## Mandatory checks

### Decision obligations

F-1. HOLDS. Reopened `consumer-table-3a-v.json` CON02: `quantity` is `at_least`, `expected_producer.loss_bound` is `count_only`. Reopened Table 3a-iii row 2: any quantity that is not `exact` gives `loss.bound` `unknown`. RFC OG-58 requires a producer to write the three values Tables 3a-i to 3a-iii give. Issue 565 names a wrong expected value as the risk that binds T8a1. HIGH and REQUIRED_REPAIR hold. Adverse consequence: contract violation and a named later implementer taking a wrong action.

F-3. HOLDS. Reopened POL04: descriptions and a boolean, no store files, no two lenses. Issue 565 background: the noninterference pair of two stores is among the fixtures. RFC OG-58: the two stores give identical lenses. HIGH and REQUIRED_REPAIR hold. Adverse consequence: T8a1 must invent the stores.

F-4. HOLDS as FOLLOW_UP MODERATE. Reopened runner discovery and the dual-reader listing of four fixtures. The test-plan sentence is unmet for table records. T4b does not own the runner. The README discloses the adapter gap. Definition of Done asks for the corpus and a runner result for OG-58. This does not convert the decision to READY, because F-1 and F-3 remain open. It also does not by itself force a different non-READY value.

F-8. HOLDS as a non-blocking hypothesis. CON01 consumer values match Table 3a-v row 1. The producer-group assumption is unresolved and not required to decide this merge.

No CRITICAL finding. No demonstrated BLOCKED disqualifier: the corpus is usable as a partial baseline, and the defects are repairable.

### Material reassurances

The claim that all 30 producer combinations match the tables HOLDS for this head, on the independent oracle. It is not a claim that the integrity test checks those values.

The claim that both readers fail the four runnable fixtures HOLDS on the fair-copy dual-reader run with pinned wasm and CLI. The committed JSONL member tuples matched that run.

The claim that expected values were copied from readers is not made; the spelling difference HOLDS as evidence against copying for those four fixtures.

The pull request claim that corpus integrity tests verify RFC verdict derivations FAILS for producer postures and CON02; that failure is F-2.

CI SUCCESS is REPORTED. Local `bun run check` and `typecheck` HOLDS. Local claimed suite HOLDS only with wasm and CLI present.

### Required repairs

W-R-1 HOLDS as a proposed repair for F-1. Setting producer bound to `unknown` follows Table 3a-iii. It does not invent a guarantee.

W-R-3 HOLDS as a proposed repair for F-3. Two stores and identical expected lenses follow the RFC pair. If first-release policy cannot express the class, the corpus can still hold the two stores and expected identical lenses; that limit must be stated.

W-R-2 is FOLLOW_UP except as the detecting assertion that should accompany W-R-1.

No repair wording was applied to the subject.

### Probe dispositions

P-1 and P-2 MINIMIZE_THEN_PROMOTE: HOLDS. The mutants stayed green; promotion is proposed, not validated in tree.

P-3 PROMOTE: HOLDS. Dropping P30 failed the existing completeness test.

P-4 to P-9 ARCHIVE: HOLDS as investigative evidence.

### Decision

Draft decision CHANGES_REQUIRED HOLDS. Open HIGH findings F-1 and F-3 prevent READY. Path to READY is repair of F-1 and F-3. INVESTIGATION_REQUIRED is not required: the merge question is decided by those confirmed findings. BLOCKED does not apply.

Coverage limits that remain visible: sequential rather than fresh inquiries; sequential self-check; no fresh blind pass because this is the first examination and no repair was applied; historical author process on `5fb06102` was not re-executed, though fixture-head member tuples matched the committed JSONL; full workspace `bun test` was not rerun locally after wasm staging, and CI reported SUCCESS.

## Recommendation

Issue CHANGES_REQUIRED as drafted. No errata to original testimony.

## Sampling

Cross-examination was not assigned. No seed sample was drawn.
