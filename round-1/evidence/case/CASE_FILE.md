<!-- case-input-sha256: 989913bc7638997670c44596254ef752411ceefcd42512cabe005aad756838d5 -->

# Case baker-2026-12-19-pr672-receipt-location

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue 452 as written: fixtures confirm when a known run receives a receipt failure and when an unresolved location remains a load-only defect. Document both outcomes.",
    "A named location-stage receipt failure reaches the run when another readable source names that run.",
    "The same failure stays in Load::defects and builds no bundle when no readable source names the run.",
    "A location failure that names no run stays load-only.",
    "Docs and changelog agree with the code.",
    "The core identity pin matches the Linux CI artifact of the reviewed head, not a local build."
  ],
  "audience": [
    "the pull request reviewer",
    "the repository owner",
    "reader-library callers",
    "maintainers of core reader load and locate"
  ],
  "author_overlap": "none",
  "authorized_actions": "Inspect, probe, file the case and formal review. No merge, no PR branch push, no issue close.",
  "authorized_tools": [
    "git",
    "gh",
    "cargo",
    "python3",
    "shasum"
  ],
  "budget": "One focused round.",
  "capabilities": "Sequential labeled passes; no nested fresh investigators. gh authenticated. cargo 1.100.1.",
  "case_id": "baker-2026-12-19-pr672-receipt-location",
  "evidence_locations": [
    "sealed worktree",
    "case directory"
  ],
  "exclusions": "Merge, PR branch edits, closing the issue. TypeScript reader rewrite. Local Wasm rebuild as pin evidence.",
  "execution": "Local cargo tests and scratch probes. Linux CI artifact downloaded for hash only.",
  "phase": "issue",
  "plain": false,
  "prior_case": "NONE",
  "requested_decision": "Whether PR 672 at the sealed head satisfies issue 452 acceptance and is ready to accept as a review of that head.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/672",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 1,
  "scope": "PR 672: load.rs attribution, three fixtures, core-bundles.md, CHANGELOG.md, identity pin against Linux CI Wasm.",
  "sealed_basis": {
    "bakerstreetrc": "absent",
    "dirty": "none",
    "github_pr_base": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "head": "0c7817a861d8028eb97e5d8529291aa1c13cbd62",
    "issue": "flyingrobots/parley-vous#452",
    "merge_base": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "origin_main_at_issue": "d930bed09d0ff04d64b7b2670d5402d995692472",
    "origin_main_at_open": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "prepare_header": "python3.13 -m scripts.prepare_header; absent .bakerstreetrc; explicit tier focused and write_directory",
    "repository": "flyingrobots/parley-vous",
    "worktree": "sealed review worktree at the requested head"
  },
  "separation": "Watson first, then Holmes, then Moriarty, then recall, then sequential self-check.",
  "target": "https://github.com/flyingrobots/parley-vous/pull/672",
  "tier": "focused",
  "timestamp": "2026-12-19T09:20:00Z",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 0
- LOW: 1
- INFORMATIONAL: 1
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
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "mechanism": "Load::defects rustdoc still says the defects belong to no bundle, while a named unreadable receipt is also placed in its bundle when a readable source names the run.",
    "notes": "Origin PRE_EXISTING for read-stage failures, EXPOSED further here. Issue documentation acceptance is met by core-bundles.md.",
    "severity": "LOW",
    "sources": [
      "repo:crates/parley-vous-core/src/read/load.rs#L62-L63@0c7817a861d8028eb97e5d8529291aa1c13cbd62",
      "repo:docs/topics/parley-read/core-bundles.md#L52@0c7817a861d8028eb97e5d8529291aa1c13cbd62"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "Table 1 of core-bundles.md still lists bundle defects without receipt.unreadable.",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:docs/topics/parley-read/core-bundles.md#L15@0c7817a861d8028eb97e5d8529291aa1c13cbd62"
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
    "claim": "A named location-stage receipt failure reaches the run when another readable source names that run, stays in Load::defects, and refuses the fold.",
    "id": "C-1"
  },
  {
    "assessment": "SUPPORTED",
    "claim": "The same failure stays in Load::defects and builds no bundle when no readable source names the run.",
    "id": "C-2"
  },
  {
    "assessment": "SUPPORTED",
    "claim": "A location failure that names no run stays load-only.",
    "id": "C-3"
  },
  {
    "assessment": "SUPPORTED",
    "claim": "The core identity pin matches the Linux CI Wasm artifact of the reviewed head.",
    "id": "C-4"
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
    "disposition": "PROMOTE",
    "id": "P-1",
    "notes": "The three maintained fixtures already express the acceptance outcomes. Mutant calibration killed the first fixture when attribution was removed."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-2",
    "notes": "Extra probes and the scratch mutant remain investigative evidence."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "The change has no polling or retry loop.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No saved receipt or revocation decision is in this change.",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "asserted_property": "Named location-stage receipt failure refuses the run when a readable source names it; unnamed location failure stays load-only.",
    "attempts": [
      "M-A-1",
      "M-A-2",
      "M-A-3",
      "M-A-4",
      "M-A-5",
      "M-A-6",
      "M-A-7"
    ],
    "outcome": "NOT_REPRODUCED for the repaired head; mutant restored the old foldable outcome.",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "reason": "No CLI or recovery command changed.",
    "row": "CLI and recovery commands",
    "status": "INAPPLICABLE"
  },
  {
    "notes": "Local cargo tests of read_bundles passed. Full CI is REPORTED green on the reviewed head.",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
[
  "Fresh blind code pass was not performed: no material repair was made after investigation, and nested fresh contexts were not used.",
  "origin/main advanced during the review to d930bed09d0ff04d64b7b2670d5402d995692472; merge-base unchanged; merge-tree clean.",
  "Valid only for the recorded artifacts, environment, and examined scope."
]
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
