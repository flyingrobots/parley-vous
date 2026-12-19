<!-- case-input-sha256: 451bd54396d923e8c7aeadd304ad19a9f69a3ee9cb0e8a615f81fd0450c535e5 -->

# Case baker-street-pr-662-r1

Decision: CHANGES_REQUIRED.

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
    "Repository rule: conformance fixtures in conformance/og/ must be written by hand from the contracts, never generated from the SDL or copied from an implementation's output; every expected field must carry a because citation.",
    "Repository rule: adding fixtures under OG-58 does not change the index form; T4b owns OG-58.",
    "Safe intermediate state: both readers may fail the fixtures; the runner reports OG-58 as failing without failing the build."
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
    "if the checked case is complete, post via scripts/file_report.py including evidence branch baker-street/pr-662",
    "if formal APPROVE is refused with HTTP 422, keep the posted case comment and report the refusal"
  ],
  "authorized_tools": [
    "read",
    "grep",
    "git inspection",
    "bounded bun/cargo/python probes in scratch",
    "gh",
    "baker-street scripts"
  ],
  "budget": "One standard review of this head: sequential Watson, Holmes, Moriarty; Watson recall; sequential checker; bounded probes. Stop when the merge-readiness decision is supported or remaining obligations are named.",
  "capabilities": {
    "bounded_execution": "AVAILABLE on this host; probes run in scratch, not as a sandbox",
    "continuation_of_same_agent": "AVAILABLE",
    "fresh_checker_agent": "NOT_AVAILABLE; SEQUENTIAL_SELF_CHECK",
    "fresh_contexts": "NOT_AVAILABLE: this reviewer is a subagent forbidden to spawn additional subagents. Labeled sequential passes will be used. Blindness of later passes is not claimed.",
    "preference_reader": "python3.13 available; default python3 is 3.9.6. .bakerstreetrc ABSENT at worktree root.",
    "remote_operations": "AVAILABLE: gh with login home; evidence branch baker-street/pr-662 if the checked case is complete",
    "separate_worktrees_or_copies": "AVAILABLE: scratch under $TMPDIR/… subject worktree is not to be edited"
  },
  "case_id": "baker-street-pr-662-r1",
  "dirty_untracked": "NONE: worktree $TMPDIR/… was clean at seal and remained clean after probes.",
  "evidence_locations": [
    "$TMPDIR/… at cb36468ccec584afaaba03ff41de2217839464f4",
    "$TMPDIR/…",
    "GitHub PR 662 and issue 565 snapshots under evidence/front"
  ],
  "exclusions": [
    "Lens schema changes (T4a, #564)",
    "Making a reader give the corpus values (T8a1, #582)",
    "Negative fixtures for forbidden members (T4c, #566)",
    "Table 3d withheld-run pairs (T8c2, #590)",
    "Merging, editing, committing or pushing the subject branch"
  ],
  "execution": {
    "credentials": "Do not inspect credentials. gh uses login home.",
    "limits": "Bounded test and conformance commands; record command, cwd, exit, stdout, stderr",
    "network": "GitHub API and git remotes for identity and posting; probes otherwise local",
    "subject_mutation": "FORBIDDEN",
    "write_locations": "$TMPDIR/… only; do not edit the subject worktree"
  },
  "phase": "issued",
  "plain": true,
  "prior_case": "NONE",
  "requested_decision": "Whether this head is READY to merge.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/662",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 1,
  "round_budget": 2,
  "scope": "The OG-58 decision-table corpus and its tests at the sealed head, judged against issue 565, contracts Tables 3a-i to 3a-v and Fixtures (round 3, R1), the OG corpus layout and runner, and the anti-circular fixture rules. Reader conformance after T8a1 is out of scope except as the baseline evidence issue 565 requires.",
  "sealed_basis": {
    "base": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "branch": "feat/565-og58-decision-table-corpus",
    "dirty_or_untracked": "NONE observed at seal",
    "head": "cb36468ccec584afaaba03ff41de2217839464f4",
    "merge_base": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "repository": "flyingrobots/parley-vous",
    "review_basis": "FULL",
    "worktree": "$TMPDIR/…"
  },
  "separation": "One agent performs sequential labeled passes. Front office already retrieved PR metadata, issue 565, CI status, and directory listings. Initial passes must not read sibling testimony. Later passes disclose prior exposure.",
  "separation_actual": "Fresh contexts were unavailable. Watson first ran before Holmes and Moriarty. Later passes disclose prior exposure. Checker is SEQUENTIAL_SELF_CHECK by the same agent.",
  "target": "GitHub pull request flyingrobots/parley-vous#662, branch feat/565-og58-decision-table-corpus, requested head cb36468ccec584afaaba03ff41de2217839464f4. Worktree $TMPDIR/… Issue flyingrobots/parley-vous#565.",
  "tier": "standard",
  "timestamp": "2026-12-19T07:21:20Z",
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
[
  "F-1",
  "F-3"
]
```

## Findings

```json
[
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Issue 565 and RFC OG-58 require expected values written by hand from the tables. A wrong producer value is the risk issue 565 names.",
    "disclosure": "UNDISCLOSED",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "impact": "T8a1 or a later adapter author treating expected_producer as the producer oracle writes or accepts count_only for a non-exact quantity.",
    "intentionality": "UNKNOWN",
    "mechanism": "CON02 records expected_producer.loss_bound as count_only while lens_input carries quantity at_least. Table 3a-iii maps any quantity that is not exact to loss.bound unknown.",
    "origin": "INTRODUCED",
    "severity": "HIGH",
    "sources": [
      "repo:conformance/og/OG-58/tables/consumer-table-3a-v.json#L22-L31@cb36468ccec584afaaba03ff41de2217839464f4",
      "repo:docs/rfc/0001-contracts.md#L266-L273@cb36468ccec584afaaba03ff41de2217839464f4",
      "evidence/holmes/table-oracle.stdout.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Does not by itself withhold merge if F-1 is repaired with a detecting assertion; remains a follow-up for the rest of the table.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "impact": "A later edit can change a correct expected value and still pass bun test. At this head the 30 producer postures matched an independent table oracle.",
    "intentionality": "UNKNOWN",
    "mechanism": "scripts/og-58.test.ts checks producer tuple completeness and some policy, drill-down and consumer fields, but does not assert producer expected examined or bound, and does not assert CON02 values. Mutants that falsified those values left the suite green.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:scripts/og-58.test.ts#L24-L128@cb36468ccec584afaaba03ff41de2217839464f4",
      "repo:scripts/og-58.test.ts#L209-L247@cb36468ccec584afaaba03ff41de2217839464f4",
      "evidence/moriarty/mut-p01-wrong-expected.stderr.txt",
      "evidence/moriarty/mut-con02-wrong-values.stderr.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Issue 565 background and RFC OG-58 require the two-store pair among OG-58 fixtures.",
    "disclosure": "DISCLOSED as a table row with a pair flag; the missing stores are not disclosed as a gap.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-3",
    "impact": "T8a1 cannot execute the Table 3a-iv noninterference pair from this corpus and must invent the stores.",
    "intentionality": "UNKNOWN",
    "mechanism": "POL04 describes a noninterference pair and sets must_produce_identical_ledger_and_posture, but supplies neither two stores nor two expected lenses.",
    "origin": "INTRODUCED",
    "severity": "HIGH",
    "sources": [
      "repo:conformance/og/OG-58/tables/policy-table-3a-iv.json#L44-L66@cb36468ccec584afaaba03ff41de2217839464f4",
      "repo:docs/rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md#L717@cb36468ccec584afaaba03ff41de2217839464f4",
      "evidence/front/issue-565.json"
    ],
    "status": "CONFIRMED"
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
      "repo:scripts/conformance.ts#L7@cb36468ccec584afaaba03ff41de2217839464f4",
      "repo:scripts/conformance.ts#L251@cb36468ccec584afaaba03ff41de2217839464f4",
      "repo:conformance/og/OG-58/README.md#L21-L23@cb36468ccec584afaaba03ff41de2217839464f4",
      "evidence/holmes/conformance-head-dual.stdout.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Follow-up against RFC OG-58; not an issue 565 acceptance item.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "impact": "The counted not_permitted rejection is not in the corpus. Issue 565 test plan names count 0 and unknown unit; T4c owns negative fixtures for forbidden members.",
    "intentionality": "UNKNOWN",
    "mechanism": "RFC case OG-58 requires rejection of a not_permitted entry with a count. edges.json records only count 0.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:conformance/og/OG-58/tables/edges.json@cb36468ccec584afaaba03ff41de2217839464f4",
      "repo:docs/rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md#L717@cb36468ccec584afaaba03ff41de2217839464f4"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Issue 565 evidence asks for the runner result on a named origin/main commit, which record.md supplies.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "impact": "A reader of record.md cannot see the fixture-commit run. This case ran that commit and matched the 48 committed member verdicts.",
    "intentionality": "UNKNOWN",
    "mechanism": "conformance/og/README.md item 3 asks for a run at the fixture commit as well as origin/main. record.md records only origin/main 5fb06102.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:conformance/og/README.md#L78-L79@cb36468ccec584afaaba03ff41de2217839464f4",
      "repo:conformance/og/OG-58/record.md@cb36468ccec584afaaba03ff41de2217839464f4",
      "evidence/holmes/conformance-head-dual.stdout.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "decision_relevance": "Does not withhold merge; the dual-reader run with wasm and CLI reproduced the intended member failures.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "impact": "A missing core module can look like the intended pre-T8a1 failure. CI packs wasm before bun test.",
    "intentionality": "UNKNOWN",
    "mechanism": "The OG-58 runner test asserts four fixtures, OG-58 failing, zero problems and development pass. It passed when the TypeScript adapter failed for a missing wasm module and the Rust reader was unavailable.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:scripts/og-58.test.ts#L259-L273@cb36468ccec584afaaba03ff41de2217839464f4",
      "evidence/holmes/conformance-head-no-cli.stdout.txt",
      "evidence/holmes/bun-test-og58.stderr.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "INFERENCE"
    ],
    "decision_relevance": "Not decision-critical for issue 565 consumer values. Remains a follow-up hypothesis.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "impact": "A later producer oracle could assume the wrong group for sampled. Consumer values for CON01 match Table 3a-v row 1, which is the issue 565 obligation for that row.",
    "intentionality": "UNKNOWN",
    "mechanism": "CON01 expected_producer.coverage_examined is whole for invented kind sampled. A first-release producer would treat an unknown kind as not classified. The fixture does not name the later kind's group.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:conformance/og/OG-58/tables/consumer-table-3a-v.json#L8-L18@cb36468ccec584afaaba03ff41de2217839464f4",
      "repo:docs/rfc/0001-contracts.md#L253@cb36468ccec584afaaba03ff41de2217839464f4",
      "repo:docs/rfc/0001-contracts.md#L288@cb36468ccec584afaaba03ff41de2217839464f4"
    ],
    "status": "HYPOTHESIS"
  }
]
```

## Rulings

```json
[
  {
    "id": "RUL-1",
    "text": "F-1 and F-3 are open HIGH REQUIRED_REPAIR findings and withhold READY."
  },
  {
    "id": "RUL-2",
    "text": "F-4 is confirmed and disclosed. T4b does not own the runner. It is FOLLOW_UP, not a merge blocker for this head."
  },
  {
    "id": "RUL-3",
    "text": "F-8 remains a hypothesis and is not decision-critical for issue 565 consumer values."
  },
  {
    "id": "RUL-4",
    "text": "Producer combinations P01-P30 matched Tables 3a-i to 3a-iii under an independent oracle. Dual-reader member verdicts at the fixture head matched the committed JSONL."
  }
]
```

## Path to READY

```json
[
  "F-1",
  "F-3"
]
```

## Batched follow-ups

```json
[
  "F-2",
  "F-4",
  "F-5",
  "F-6",
  "F-7",
  "F-8"
]
```

## Probe triage

```json
[
  {
    "attempt": "M-A-1",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-1",
    "rationale": "A maintained test should fail when a producer expected posture is wrong. Current suite stayed green."
  },
  {
    "attempt": "M-A-2",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-2",
    "rationale": "A maintained test should fail when CON02 producer or consumer values are wrong."
  },
  {
    "attempt": "M-A-3",
    "disposition": "PROMOTE",
    "id": "P-3",
    "rationale": "Dropping P30 already fails the completeness test."
  },
  {
    "attempt": "M-A-4",
    "disposition": "ARCHIVE",
    "id": "P-4",
    "rationale": "Runner listing behaviour is investigative evidence; a decision-table adapter is later work."
  },
  {
    "attempt": "M-A-5",
    "disposition": "ARCHIVE",
    "id": "P-5",
    "rationale": "Source comparison is the evidence for F-1."
  },
  {
    "attempt": "M-A-6",
    "disposition": "ARCHIVE",
    "id": "P-6",
    "rationale": "After F-3 repair, a maintained test should require two stores."
  },
  {
    "attempt": "M-A-7",
    "disposition": "ARCHIVE",
    "id": "P-7",
    "rationale": "Counted not_permitted follow-up."
  },
  {
    "attempt": "M-A-8",
    "disposition": "ARCHIVE",
    "id": "P-8",
    "rationale": "Supports the baseline member record."
  },
  {
    "attempt": "M-A-9",
    "disposition": "ARCHIVE",
    "id": "P-9",
    "rationale": "Supports the anti-circular spelling claim."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "The change adds static corpus files and a test; no loop.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No saved runtime evidence decides readiness.",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No runtime identity decision in the change. Existing runner state computation was observed, not modified.",
    "row": "Identity, switch, or readiness decisions",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No CLI change.",
    "row": "CLI and recovery commands",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "Read fixture rules; ran bun test, conformance, check and typecheck; mutation probes on the integrity suite.",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
[
  "Valid only for head cb36468ccec584afaaba03ff41de2217839464f4, the recorded environment, and the examined scope.",
  "Fresh blind code pass was not performed: no material repair was applied, and this is the first examination.",
  "Checker basis is SEQUENTIAL_SELF_CHECK because a fresh checker agent was unavailable.",
  "Issued 2026-12-19T07:22:27Z after identity recheck: worktree HEAD and GitHub head cb36468ccec584afaaba03ff41de2217839464f4, OPEN, not draft, worktree clean. Decision check recommended CHANGES_REQUIRED as drafted; findings and decision unchanged from the checked edition."
]
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
