<!-- case-input-sha256: eea8374afe81659b1ac447ff1f90015c66bc2cbf1ca7b15b277dd3eb321c0a12 -->

# Case bs-pr669-4fd72e9-r1-20261219

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "The spec holds the extension table of the contracts file.",
    "The spec says the first release advertises no capability, and that parsing a capability's members is not offering it.",
    "Evidence is the diff. OG-28 fixtures remain with T18.",
    "bun run check passes on the sealed candidate.",
    "No schema, generated file, or package is required to change for this task.",
    "CHANGELOG.md records the draft under Unreleased."
  ],
  "audience": [
    "the pull request submitter",
    "specification readers and implementers",
    "the maintainer deciding merge"
  ],
  "author_overlap": "NONE. This reviewer did not write the change under review.",
  "authorized_actions": [
    "review",
    "post-pr",
    "file evidence branch baker-street/pr-669"
  ],
  "authorized_tools": [
    "read files",
    "git inspection",
    "bun run check",
    "bun test of specification tests if needed",
    "GitHub CLI",
    "Baker Street packet, case, and file_report scripts"
  ],
  "budget": "One examination of the sealed head: source inspection, table comparison, bun run check, and CI observation. Stop when the requested decision is supported or a decision-critical obligation remains unresolved.",
  "capabilities": {
    "bounded_execution": "AVAILABLE",
    "continuation_of_same_agent": "AVAILABLE",
    "fresh_contexts": "UNAVAILABLE: this reviewer is a subagent and must not spawn additional subagents. Sequential labeled passes are used.",
    "required_remote_operations": "AVAILABLE: GitHub CLI authenticated for read; posting and evidence-branch push authorised by the review request",
    "separate_worktrees_or_copies": "AVAILABLE: fresh clone created for this case"
  },
  "case_id": "bs-pr669-4fd72e9-r1-20261219",
  "evidence_locations": [
    "case directory sealed snapshots",
    "fresh clone subject at the sealed head",
    "GitHub pull request 669 and issue 585"
  ],
  "exclusions": [
    "Reader behaviour under the table and OG-28 fixtures (T18).",
    "Capability declaration format after the first release.",
    "Schema changes.",
    "Full repository merge-gate items other than the requested decision, except as coverage limits.",
    "The leftover directory $TMPDIR/… and the existing worktree $TMPDIR/…"
  ],
  "execution": {
    "credentials": "Do not inspect credentials. Use the login home for gh.",
    "network": "GitHub read for snapshots; bun install if dependencies are absent; later evidence-branch push and comment filing.",
    "original_checkout": "Leave the original checkout, $TMPDIR/… and $TMPDIR/… unmodified.",
    "writes": "Case directory only, plus authorised evidence branch baker-street/pr-669 and pull request comments/reviews."
  },
  "phase": "issue",
  "plain": true,
  "prior_case": {
    "case_id": "2026-12-19-pr-669-r1",
    "reviewed_head": "4fd72e9b83c6aa71165293650f31c25a1d1483a9"
  },
  "requested_decision": "Whether specification-only pull request 669 at the sealed head is ready to merge against issue 585 acceptance and bun run check.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/669",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 2,
  "round_note": "Round 2 because a public round-1 case at the same head was posted while this independent examination was in progress. Heads identical: FULL reassessment. Prior findings rechecked. Successor manner is plain, matching the prior case.",
  "scope": "The two-file diff of pull request 669, the governing contracts Table 1a and RFC 0001 section 5, issue 585 acceptance, surrounding spec sections 1.2a, 4.2, 4.5, 4.6 and 4.8, the changelog Unreleased entry, bun run check, and CI status at the sealed head.",
  "sealed_basis": {
    "base": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "dirty_untracked": "NONE",
    "head": "4fd72e9b83c6aa71165293650f31c25a1d1483a9",
    "merge_base": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "repository": "git@github.com:flyingrobots/parley-vous.git",
    "working_tree": "fresh clone at the sealed head, clean"
  },
  "separation": "One reviewer performs sequential labeled Watson, Holmes, and Moriarty passes. No sibling isolation. Prior exposure: GitHub metadata, issue body, and the pull request diff were loaded before Watson's first deposition.",
  "target": {
    "issue": "flyingrobots/parley-vous#585",
    "kind": "github_pull_request",
    "number": 669,
    "repository": "flyingrobots/parley-vous",
    "title": "spec: state the extension table and that the first release advertises no capability (#585)",
    "url": "https://github.com/flyingrobots/parley-vous/pull/669"
  },
  "tier": "standard",
  "tier_reason": "The change is small, but it lands normative protocol text that governs reader compatibility and capability claims. Risk overrides size.",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 0
- LOW: 3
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
      "SOURCE"
    ],
    "decision_relevance": "Does not fail issue 585 acceptance.",
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "mechanism": "Table 4.5 uses reserved-open and stated fallback, and the specification does not define those terms or list the fallbacks.",
    "prior": "Raised in round 1 as F-1. Rechecked at the same head. Still open.",
    "severity": "LOW",
    "sources": [
      "repo:spec/parley-vous-v0.3.md#L733@4fd72e9b83c6aa71165293650f31c25a1d1483a9",
      "repo:docs/rfc/0001-contracts.md#L60-L87@4fd72e9b83c6aa71165293650f31c25a1d1483a9"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Does not fail issue 585 acceptance. Holding Table 1a kept the contracts wording.",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "Table 4.5 asks whether a reader may fold on a line, and the tool-owned last column says compared for folding as today. The specification does not define fold on a line or today's tool-owned folding.",
    "prior": "Raised in round 1 as F-2. Rechecked at the same head. Still open.",
    "severity": "LOW",
    "sources": [
      "repo:spec/parley-vous-v0.3.md#L730-L736@4fd72e9b83c6aa71165293650f31c25a1d1483a9"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Does not fail issue 585 acceptance, which asked the specification to hold the table and say the two sentences.",
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "mechanism": "The new table and §4.8 rules omit the specification's bold RFC 2119 keywords, while the specification binds those keywords only when bold.",
    "prior": "New in round 2.",
    "severity": "LOW",
    "sources": [
      "repo:spec/parley-vous-v0.3.md#L14-L16@4fd72e9b83c6aa71165293650f31c25a1d1483a9",
      "repo:spec/parley-vous-v0.3.md#L726-L827@4fd72e9b83c6aa71165293650f31c25a1d1483a9"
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
    "claim": "Prior F-1 remains confirmed LOW FOLLOW_UP at the same head.",
    "id": "RUL-1"
  },
  {
    "assessment": "SUPPORTED",
    "claim": "Prior F-2 remains confirmed LOW FOLLOW_UP at the same head.",
    "id": "RUL-2"
  },
  {
    "assessment": "SUPPORTED",
    "claim": "Issue 585 acceptance and bun run check still hold at the sealed head.",
    "id": "RUL-3"
  },
  {
    "assessment": "SUPPORTED",
    "claim": "F-3 is a new LOW follow-up and does not withhold READY.",
    "id": "RUL-4"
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
  "F-2",
  "F-3"
]
```

## Probe triage

```json
[
  {
    "disposition": "ARCHIVE",
    "id": "P-1",
    "intended_contract": "specification holds contracts Table 1a",
    "originating_attempt": "M-A-1",
    "rationale": "Investigative cell comparison. Issue evidence is the diff."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-2",
    "intended_contract": "bun run check",
    "originating_attempt": "M-A-4",
    "rationale": "Already the repository checker. It does not oracle the new table."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-3",
    "intended_contract": "T3a specification sentences",
    "originating_attempt": "H-C-12",
    "rationale": "Surrounding suite; does not pin T13."
  }
]
```

## Coverage matrix

```json
[
  {
    "area": "stateful code review",
    "id": "COV-1",
    "reason": "The change is specification prose. No polling, saved evidence, identity/readiness, or recovery commands were in scope.",
    "status": "N/A"
  }
]
```

## Notes

```json
"Round 2 FULL reassessment at unchanged head 4fd72e9b83c6aa71165293650f31c25a1d1483a9. Prior case 2026-12-19-pr-669-r1 also decided READY. READY is scoped to issue 585 acceptance and bun run check. Reader behaviour, OG-28 fixtures, and the full merge gate remain outside this decision. Fresh contexts unavailable. Sequential self-check. Open follow-ups F-1 LOW, F-2 LOW, F-3 LOW do not prevent READY."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
