<!-- case-input-sha256: 5d7c681f3cfab4f4a83107e171912e6765bc18b3f343ffdf0f850648350209bf -->

# Case baker-street-pr-662-r2

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue 565 Outcome: the conformance corpus holds, under OG-58, one hand-written fixture for every combination and row that contracts Tables 3a-i to 3a-v define, each with its expected values.",
    "Issue 565 Acceptance: the decision-table corpus (OG-58) is built by hand from Tables 3a-i to 3a-v, before either reader is changed.",
    "Issue 565 Acceptance: contents are the list under Fixtures (round 3, R1) in docs/rfc/0001-contracts.md: one fixture for each combination of inventory, a not examined entry present or not, a not classified entry present or not, an examined, answer coarser entry present or not, and an inexact quantity present or not, each with the three values a producer writes; one for each row of Table 3a-iv; one for each drill-down outcome under scope records; and one for each row of Table 3a-v, with the values a consumer reads.",
    "Issue 565 Acceptance: expected values are written into the fixtures and are not produced by a reader.",
    "Issue 565 Acceptance: evidence is the corpus at its commit, with the runner's result for OG-58 on a named origin/main commit.",
    "Issue 565 Test plan: the runner lists every fixture of OG-58 and reports each against both readers.",
    "Issue 565 Test plan edges: an entry with a count of 0; a count in a unit the consumer does not know; each consumer fallback.",
    "Issue 565 Definition of Done: the pull request holds the corpus and the runner's result for OG-58 on the named origin/main commit. Readers' conformance to the corpus is T8a1's.",
    "RFC case OG-58: a producer writes the three values Tables 3a-i to 3a-iii give; a consumer reads Table 3a-v; two stores give identical lenses; zero count and counted not_permitted are rejected.",
    "Repository rule: conformance fixtures in conformance/og/ must be written by hand from the contracts, never generated from the SDL or copied from an implementation's output; every expected field must carry a because citation.",
    "Safe intermediate state: both readers may fail the fixtures; the runner reports OG-58 as failing without failing the build.",
    "Round 1 path to READY: repair F-1 and F-3. Round 2 judges the repaired head against the same criteria, not relative to Round 1."
  ],
  "audience": [
    "submitter",
    "code owner",
    "T8a1 implementers who will bind readers to OG-58",
    "later conformance reviewers"
  ],
  "author_overlap": "The reviewer did not author the change. Commits are attributed to James Ross with Agent-Tool Grok Build; this review is a separate session.",
  "authorized_actions": [
    "inspect",
    "run bounded probes",
    "write case files under $TMPDIR/…",
    "update the existing Baker Street comment on PR 662 in place",
    "push Round 2 exhibits to baker-street/pr-662",
    "submit a formal review for this examination"
  ],
  "authorized_tools": [
    "read",
    "grep",
    "git inspection",
    "bounded bun/cargo/python probes in scratch",
    "gh",
    "baker-street scripts"
  ],
  "budget": "One standard Round 2 review of this head: sequential Watson, Holmes, Moriarty; Watson recall; sequential checker; bounded probes. Stop when the merge-readiness decision is supported or remaining obligations are named.",
  "capabilities": {
    "bounded_execution": "AVAILABLE on this host; probes run in scratch, not as a sandbox",
    "continuation_of_same_agent": "AVAILABLE",
    "fresh_blind_code_pass": "NOT_AVAILABLE as a separate fresh context; record the pass as not performed",
    "fresh_checker_agent": "NOT_AVAILABLE; SEQUENTIAL_SELF_CHECK",
    "fresh_contexts": "NOT_AVAILABLE: this reviewer is a subagent forbidden to spawn additional subagents. Labeled sequential passes will be used. Blindness of later passes is not claimed.",
    "preference_reader": "python3.13 available; default python3 is 3.9.6. .bakerstreetrc ABSENT at worktree root.",
    "remote_operations": "AVAILABLE: gh with login home; evidence branch baker-street/pr-662",
    "separate_worktrees_or_copies": "AVAILABLE: scratch under $TMPDIR/… subject worktree is not to be edited except a temporary gitignored wasm copy with trap cleanup"
  },
  "case_id": "baker-street-pr-662-r2",
  "dirty_untracked": "NONE: worktree $TMPDIR/… remained git-clean. Gitignored native .node and temporary wasm copy are not HEAD inputs.",
  "evidence_locations": [
    "$TMPDIR/… at fd4b7e6693a274649c574af04aefd45723b2defe",
    "$TMPDIR/…",
    "GitHub PR 662, issue 565, and baker-street/pr-662 round-1 papers"
  ],
  "exclusions": [
    "Lens schema changes (T4a, #564)",
    "Making a reader give the corpus values (T8a1, #582)",
    "Negative fixtures for forbidden members beyond the OG-58 edges named by RFC OG-58 (T4c, #566)",
    "Table 3d withheld-run pairs (T8c2, #590)",
    "Merging, editing, committing or pushing the subject branch"
  ],
  "execution": {
    "credentials": "Do not inspect credentials. gh uses login home.",
    "limits": "Bounded test and conformance commands; record command, cwd, exit, stdout, stderr",
    "network": "GitHub API and git remotes for identity and posting; probes otherwise local",
    "subject_mutation": "FORBIDDEN except temporary gitignored wasm copy with trap cleanup",
    "write_locations": "$TMPDIR/… only, plus temporary wasm copy in the worktree"
  },
  "fresh_blind_code_pass": "NOT_PERFORMED: no fresh context was available.",
  "phase": "issued",
  "plain": true,
  "prior_case": {
    "case_id": "baker-street-pr-662-r1",
    "reviewed_head": "cb36468ccec584afaaba03ff41de2217839464f4"
  },
  "requested_decision": "Whether this head is READY to merge.",
  "review_basis": {
    "from_head": "cb36468ccec584afaaba03ff41de2217839464f4",
    "method": "DELTA_ANCESTOR",
    "to_head": "fd4b7e6693a274649c574af04aefd45723b2defe"
  },
  "review_series": "github:flyingrobots/parley-vous/pull/662",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 2,
  "round_budget": 2,
  "scope": "OG-58 decision-table corpus, runnable read.lens fixtures, scripts/og-58.test.ts, record.md, README.md, and the contracts those fixtures cite. Delta from Round 1 head cb36468ccec584afaaba03ff41de2217839464f4 to fd4b7e6693a274649c574af04aefd45723b2defe, plus every prior finding not WITHDRAWN.",
  "sealed_basis": {
    "base": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "dirty_untracked": "NONE at seal",
    "head": "fd4b7e6693a274649c574af04aefd45723b2defe",
    "merge_base": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "pr": 662,
    "repository": "flyingrobots/parley-vous",
    "worktree": "$TMPDIR/…"
  },
  "separation": "Single sequential reviewer. No sibling isolation. Front office did not author the target.",
  "separation_actual": "Fresh contexts were unavailable. One sequential reviewer wrote Watson first, Holmes, Moriarty, recall, and the checker. Blindness is not claimed. The request named Round 1 finding IDs.",
  "target": "flyingrobots/parley-vous PR 662, worktree $TMPDIR/… at fd4b7e6693a274649c574af04aefd45723b2defe",
  "tier": "standard",
  "timestamp": "2026-12-19T07:42:00Z",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 2
- MODERATE: 4
- LOW: 2
- INFORMATIONAL: 0
- UNKNOWN: 0

## Why READY is withheld

```json
[]
```

## Findings

```json
[
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Withdrawn after the Round 1 required repair was verified at this head.",
    "disclosure": "DISCLOSED by the repair commit",
    "disposition": "ACCEPTED",
    "id": "F-1",
    "impact": "Repaired. A T8a1 reader of expected_producer now sees unknown for a non-exact quantity.",
    "intentionality": "UNKNOWN",
    "mechanism": "Round 1: CON02 recorded expected_producer.loss_bound as count_only for quantity at_least. At this head CON02 lens_input.loss.bound and expected_producer.loss_bound are unknown.",
    "origin": "INTRODUCED",
    "severity": "HIGH",
    "sources": [
      "repo:conformance/og/OG-58/tables/consumer-table-3a-v.json#L21-L31@fd4b7e6693a274649c574af04aefd45723b2defe",
      "repo:docs/rfc/0001-contracts.md#L266-L273@fd4b7e6693a274649c574af04aefd45723b2defe",
      "evidence/holmes/table-oracle.stdout.txt",
      "evidence/moriarty/mut-con02-wrong-values.stderr.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Withdrawn after the follow-up repair was verified.",
    "disclosure": "DISCLOSED by the repair commit",
    "disposition": "ACCEPTED",
    "id": "F-2",
    "impact": "Repaired. Wrong producer or CON02 values now fail bun test.",
    "intentionality": "UNKNOWN",
    "mechanism": "Round 1: integrity tests did not assert producer postures or CON02 values. At this head scripts/og-58.test.ts asserts the Tables 3a-i to 3a-iii oracle and CON02 producer/consumer values. CON02 and P01 mutants failed the suite.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:scripts/og-58.test.ts#L145-L146@fd4b7e6693a274649c574af04aefd45723b2defe",
      "repo:scripts/og-58.test.ts#L340-L353@fd4b7e6693a274649c574af04aefd45723b2defe",
      "evidence/moriarty/mut-p01-wrong-expected.stderr.txt",
      "evidence/moriarty/mut-con02-wrong-values.stderr.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Withdrawn after the Round 1 required repair was verified. Reader execution of the pair is outside T4b.",
    "disclosure": "DISCLOSED in conformance/og/OG-58/README.md",
    "disposition": "ACCEPTED",
    "id": "F-3",
    "impact": "Repaired as corpus artifacts. T8a1 no longer has to invent the stores. First-release local-user cannot execute the pair; the README discloses that.",
    "intentionality": "UNKNOWN",
    "mechanism": "Round 1: POL04 had descriptions and a boolean, not two stores or two lenses. At this head two stores exist, permitted receipts are byte-identical, stores differ by one secret-audit receipt, and expected_lens objects are identical.",
    "origin": "INTRODUCED",
    "severity": "HIGH",
    "sources": [
      "repo:conformance/og/OG-58/tables/policy-table-3a-iv.json#L44-L91@fd4b7e6693a274649c574af04aefd45723b2defe",
      "repo:conformance/og/OG-58/README.md#L12-L13@fd4b7e6693a274649c574af04aefd45723b2defe",
      "evidence/moriarty/mut-pol04-drop-store.stderr.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Does not withhold this merge: T4b cannot change the runner, and the Definition of Done asks for the corpus and a runner result for OG-58.",
    "disclosure": "DISCLOSED in conformance/og/OG-58/README.md",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "impact": "Issue 565 golden test-plan sentence is unmet for table records. T4b does not own the runner. The README discloses that those combinations wait for a later adapter. Four runnable fixtures give an OG-58 runner result.",
    "intentionality": "YES",
    "mechanism": "The conformance runner discovers fixture.json only. Dual-reader execution listed four OG-58 fixtures and did not list tables/*.json.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:scripts/conformance.ts#L7@fd4b7e6693a274649c574af04aefd45723b2defe",
      "repo:scripts/conformance.ts#L251@fd4b7e6693a274649c574af04aefd45723b2defe",
      "repo:conformance/og/OG-58/README.md#L24-L26@fd4b7e6693a274649c574af04aefd45723b2defe",
      "evidence/holmes/conformance-head-dual.stdout.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Withdrawn after the follow-up repair was verified.",
    "disclosure": "DISCLOSED by the repair commit",
    "disposition": "ACCEPTED",
    "id": "F-5",
    "impact": "Repaired. The counted not_permitted edge is in the corpus.",
    "intentionality": "UNKNOWN",
    "mechanism": "Round 1: edges.json recorded only count 0. At this head EDGE02 records a counted not_permitted entry as invalid.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:conformance/og/OG-58/tables/edges.json#L14-L20@fd4b7e6693a274649c574af04aefd45723b2defe",
      "repo:docs/rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md#L717@fd4b7e6693a274649c574af04aefd45723b2defe"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Withdrawn after the follow-up repair was verified.",
    "disclosure": "DISCLOSED in record.md",
    "disposition": "ACCEPTED",
    "id": "F-6",
    "impact": "Repaired. A reader of record.md can see the fixture-commit claim, and this case reproduced the member verdicts at this head.",
    "intentionality": "UNKNOWN",
    "mechanism": "Round 1: record.md recorded only origin/main 5fb06102. At this head record.md claims the fixture-commit run reproduces the 48 committed member verdicts. This case's dual-reader run at fd4b7e66 matched those tuples.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:conformance/og/OG-58/record.md#L7@fd4b7e6693a274649c574af04aefd45723b2defe",
      "evidence/holmes/conformance-head-dual.stdout.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "decision_relevance": "Does not withhold merge.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "impact": "A missing core module can look like the intended pre-T8a1 failure. CI packs wasm before bun test. The dual-reader run with wasm and CLI reproduced the intended member failures.",
    "intentionality": "UNKNOWN",
    "mechanism": "The OG-58 runner test asserts four fixtures, OG-58 failing, zero problems and development pass. It passed when wasm was absent and PARLEY_VOUS_CLI was unset.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:scripts/og-58.test.ts#L409-L423@fd4b7e6693a274649c574af04aefd45723b2defe",
      "evidence/holmes/bun-test-og58-no-wasm.stderr.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "INFERENCE"
    ],
    "decision_relevance": "Withdrawn after the follow-up clarification was verified. Issue 565 consumer values remain matched.",
    "disclosure": "DISCLOSED in CON01 because",
    "disposition": "ACCEPTED",
    "id": "F-8",
    "impact": "Repaired as a clarification. A first-release producer would still write examined unknown for unknown kind sampled; the fixture now says it is a later producer.",
    "intentionality": "UNKNOWN",
    "mechanism": "Round 1: CON01 did not name the later kind's group. At this head because names a future producer that knows sampled in the examined, answer coarser group. Consumer values still match Table 3a-v row 1.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:conformance/og/OG-58/tables/consumer-table-3a-v.json#L8-L18@fd4b7e6693a274649c574af04aefd45723b2defe",
      "repo:docs/rfc/0001-contracts.md#L288@fd4b7e6693a274649c574af04aefd45723b2defe"
    ],
    "status": "WITHDRAWN"
  }
]
```

## Rulings

```json
[
  {
    "id": "RUL-1",
    "text": "F-1 and F-3 are WITHDRAWN after verified repair. No open HIGH finding remains."
  },
  {
    "id": "RUL-2",
    "text": "F-4 remains FOLLOW_UP MODERATE. T4b does not own the runner. It does not withhold READY."
  },
  {
    "id": "RUL-3",
    "text": "F-7 remains FOLLOW_UP LOW and does not withhold READY."
  },
  {
    "id": "RUL-4",
    "text": "F-2, F-5, F-6 and F-8 are WITHDRAWN after verified repair or clarification."
  },
  {
    "id": "RUL-5",
    "text": "Producer combinations P01-P30 matched Tables 3a-i to 3a-iii. Dual-reader member verdicts at this head matched the committed JSONL."
  },
  {
    "id": "RUL-6",
    "text": "Fresh blind code pass was not performed. That coverage limit stays visible and does not by itself withhold READY after targeted repair checks."
  }
]
```

## Path to READY

```json
[]
```

## Batched follow-ups

```json
[
  "F-4",
  "F-7"
]
```

## Probe triage

```json
[
  {
    "attempt": "M-A-1",
    "disposition": "PROMOTE",
    "id": "P-1",
    "rationale": "Maintained CON02 assertion failed the Round 1 CON02 mutant."
  },
  {
    "attempt": "M-A-2",
    "disposition": "PROMOTE",
    "id": "P-2",
    "rationale": "Maintained producer oracle failed a wrong P01 posture."
  },
  {
    "attempt": "M-A-3",
    "disposition": "PROMOTE",
    "id": "P-3",
    "rationale": "Maintained POL04 store test failed a missing store file."
  },
  {
    "attempt": "M-A-4",
    "disposition": "ARCHIVE",
    "id": "P-4",
    "rationale": "Investigative evidence of remaining F-7."
  },
  {
    "attempt": "M-A-5",
    "disposition": "ARCHIVE",
    "id": "P-5",
    "rationale": "Dual-reader comparison is recorded in this case."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "The change adds corpus files and integrity tests, not a poll or retry loop.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No saved receipt or readiness token is introduced.",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No identity or readiness decision is changed.",
    "row": "Identity, switch, or readiness decisions",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No CLI recovery command is changed.",
    "row": "CLI and recovery commands",
    "status": "INAPPLICABLE"
  },
  {
    "attempt": "H-C-11",
    "outcome": "full bun test 2107 pass 0 fail after native build; check and typecheck passed",
    "property": "bun test, bun run check, and bun run typecheck",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"Valid only for the recorded artifacts, environment, and examined scope. Follow-ups F-4 and F-7 remain open. Fresh blind code pass was not performed. POL04 stores were not executed by a policy-capable reader. GitHub checks at fd4b7e66 passed, CodeRabbit skipped. Local full bun test passed after the gitignored native module was built."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
