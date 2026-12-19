<!-- case-input-sha256: e1332a7466043d03a561a85c3d54f6312df332505976bd45a326f312a902d6e4 -->

# Case 2026-12-19-pr-669-r1

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "The spec holds the extension table of docs/rfc/0001-contracts.md.",
    "The spec says the first release advertises no capability.",
    "The spec says parsing a capability's members is not offering it.",
    "A row's last column is not strengthened in transcription.",
    "Text does not read parsing as offering.",
    "Evidence for this task is the diff."
  ],
  "audience": [
    "specification readers and implementers of Parley-vous",
    "maintainers deciding whether PR 669 meets issue 585",
    "the Taskalisk review gate"
  ],
  "author_overlap": "Reviewer did not write the change. PR author is flyingrobots.",
  "authorized_actions": [
    "review",
    "post-pr",
    "plain"
  ],
  "authorized_tools": [
    "read subject worktree",
    "gh",
    "git",
    "repository gates",
    "Baker Street scripts"
  ],
  "budget": "One sequential standard round: seal, three inquiries, recall, decision check, repository gates, post the case.",
  "capabilities": {
    "bounded_execution": "repository gates and table comparison in scratch copies",
    "continuation": "same agent, labeled phases",
    "fresh_contexts": "unavailable: subagent forbidden to spawn additional subagents; sequential labeled passes used",
    "remote_operations": "gh authenticated as flyingrobots; post-pr authorized",
    "separate_worktrees": "read-only subject at $TMPDIR/… case writes under $TMPDIR/…"
  },
  "case_id": "2026-12-19-pr-669-r1",
  "evidence_locations": [
    "$TMPDIR/…",
    "$TMPDIR/…"
  ],
  "exclusions": [
    "Reader behaviour under the table",
    "OG-28 fixtures",
    "Capability declaration format",
    "Schema changes",
    "Whether shipped readers already conform"
  ],
  "execution": {
    "credentials": "gh login home; no credential inspection",
    "network": "GitHub read, CI artifact download, and post",
    "subject_mount": "read-only",
    "write_locations": "$TMPDIR/… and the baker-street/pr-669 evidence branch plus PR comments"
  },
  "phase": "issue",
  "plain": true,
  "prior_case": "NONE",
  "requested_decision": "Whether the specification change at the sealed head meets issue flyingrobots/parley-vous#585 acceptance: the spec holds the extension table of the contracts file, says the first release advertises no capability, and says parsing a capability's members is not offering it.",
  "review_series": "github:flyingrobots/parley-vous/pull/669",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 1,
  "scope": "Specification text added by PR 669 in spec/parley-vous-v0.3.md and CHANGELOG.md, compared with contracts Table 1a and the issue acceptance. Known failure modes named by the issue are in scope.",
  "sealed_basis": {
    "bakerstreetrc": "absent",
    "base": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "contracts_blob": "b7031b0514d19c2e9227f74945890fba2f830e3d",
    "dirty_untracked": "none observed",
    "head": "4fd72e9b83c6aa71165293650f31c25a1d1483a9",
    "merge_base": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "pr_body_sha256": "46ceb6f4fa4fb5a85a89c9cff33a6df708630c7e86209d13b7172f41b57511c3",
    "pr_title": "spec: state the extension table and that the first release advertises no capability (#585)",
    "repository": "flyingrobots/parley-vous",
    "spec_blob": "4bf5d50bf3c0eabc6d299686c8e7d34a80e266aa",
    "worktree": "$TMPDIR/…"
  },
  "separation": "No sibling agents. Watson first, then Holmes, then Moriarty, then recall and checker as sequential self-check.",
  "target": "https://github.com/flyingrobots/parley-vous/pull/669 at head 4fd72e9b83c6aa71165293650f31c25a1d1483a9",
  "tier": "standard",
  "timestamp": "2026-12-19T08:28:00Z",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 0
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
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "mechanism": "Table 4.5 uses reserved-open and stated fallback, and the specification does not define those terms or list the fallbacks.",
    "severity": "LOW",
    "sources": [
      "repo:spec/parley-vous-v0.3.md#L733@4fd72e9b83c6aa71165293650f31c25a1d1483a9",
      "repo:docs/rfc/0001-contracts.md#L60-L65@4fd72e9b83c6aa71165293650f31c25a1d1483a9"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "Table 4.5 asks whether a reader may fold on a line, and the tool-owned last column says compared for folding as today. The specification does not define fold on a line or today's tool-owned folding.",
    "severity": "LOW",
    "sources": [
      "repo:spec/parley-vous-v0.3.md#L730-L736@4fd72e9b83c6aa71165293650f31c25a1d1483a9"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "id": "C-1",
    "proposition": "The spec holds contracts Table 1a."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "id": "C-2",
    "proposition": "No last column is strengthened in transcription."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE"
    ],
    "id": "C-3",
    "proposition": "The spec says the first release advertises no capability."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "id": "C-4",
    "proposition": "The spec says parsing a capability's members is not offering it, and the added text does not read parsing as offering."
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
  "F-1",
  "F-2"
]
```

## Probe triage

```json
[
  {
    "disposition": "ARCHIVE",
    "id": "P-1",
    "originating_attempt": "M-A-1",
    "rationale": "Review comparison; issue evidence is the diff."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-2",
    "originating_attempt": "M-A-2",
    "rationale": "Faulty first oracle retained with correction."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-3",
    "originating_attempt": "M-A-3",
    "rationale": "Row inventory for this review."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-4",
    "originating_attempt": "M-A-4",
    "rationale": "Status-cell comparison for this review."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-5",
    "originating_attempt": "M-A-5",
    "rationale": "Changed-path evidence."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-6",
    "originating_attempt": "M-A-6",
    "rationale": "Changelog inspection."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-7",
    "originating_attempt": "M-A-7",
    "rationale": "Supports F-1; no maintained test required for this decision."
  }
]
```

## Coverage matrix

```json
[]
```

## Notes

```json
{
  "coverage_limits": [
    "Reader behaviour and OG-28 fixtures were excluded.",
    "Fresh investigator contexts were unavailable; passes were sequential.",
    "Fresh blind code pass was not required as a repair reassessment; none was run.",
    "Local bun test did not reproduce the CI success; CI remains REPORTED.",
    "Whether a shipped artifact advertises a capability was not examined."
  ],
  "decision_statement": "READY for the recorded issue-585 acceptance at head 4fd72e9b83c6aa71165293650f31c25a1d1483a9. Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.",
  "gates": {
    "bun_run_check": "EXECUTED exit 0; 65 files, 185 examples, 63 ok, 122 skipped, 0 invalid",
    "bun_run_typecheck": "EXECUTED exit 0",
    "bun_test_local": "EXECUTED after staging the CI core module: 2380 pass, 3 skip, 89 fail, exit 1. Failures are in reader, writer, native-host and consumer tests, not in the changed spec files.",
    "ci_checks": "REPORTED: checks workflow run 50461954775 concluded success on the sealed head, including the checks job that runs bun test.",
    "focused_tests": "EXECUTED bun test scripts/spec-rfc0001.test.ts scripts/check-examples.test.ts: 29 pass, 0 fail"
  }
}
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
