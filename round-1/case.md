<!-- case-input-sha256: 24b547f3338babd327a6731d2387731e6d8c055c47d76698318d0e50acdbe5ca -->

# Case baker-street-pr679-r1

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue flyingrobots/parley-vous#466, treated as data: a mixed-defect fixture names the runs with unrepresentable numbers without attributing that defect to unrelated held-back runs.",
    "The number warning must not name a run held back only because a line is beyond the reader limit.",
    "Unrelated held-back runs must keep their own warning where that warning already existed.",
    "The TypeScript package pin, if changed, must name the Linux CI Wasm core that carries the examined reader behavior."
  ],
  "audience": [
    "repository owner deciding merge of flyingrobots/parley-vous#679",
    "maintainers of the TypeScript reader and the Rust core read warnings",
    "callers of queryReceipts who read read.number_unrepresentable and read.beyond_reader_limit"
  ],
  "audience_note": "N/A",
  "author_overlap": "NONE",
  "authorized_actions": [
    "inspect",
    "bounded probes in scratch",
    "write the case under $TMPDIR/…",
    "post the case to pull request 679",
    "file evidence on baker-street/pr-679"
  ],
  "authorized_tools": [
    "git",
    "gh",
    "bun",
    "cargo",
    "python3.13"
  ],
  "budget": "One standard-tier round.",
  "capabilities": {
    "fresh_contexts": "NOT_AVAILABLE",
    "wasm_tools": "NOT_FOUND",
    "wasmtime": "NOT_FOUND"
  },
  "case_id": "baker-street-pr679-r1",
  "evidence_locations": {
    "case": "$TMPDIR/…",
    "subject": "$TMPDIR/…"
  },
  "exclusions": [
    "Merge authorization",
    "Repair implementation",
    "Other open pull requests except as merge-conflict context"
  ],
  "execution": "Scratch copies for package probes; candidate checkout left clean; GitHub reads and authorized filing.",
  "phase": "issue",
  "plain": true,
  "preference_file": "ABSENT: no .bakerstreetrc at $TMPDIR/…",
  "prepare_header": "python3.13 -m scripts.prepare_header --repository $TMPDIR/… --header $TMPDIR/… --case-root $TMPDIR/…",
  "prior_case": "NONE",
  "requested_decision": "Whether pull request 679 is ready to merge",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/679",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 1,
  "scope": "Pull request 679 against origin/main at the sealed base: warning run lists, mixed fixture, docs and changelogs, Wasm pin.",
  "sealed_basis": {
    "base": "8cb135f478d43d732103760c77714a400ac5fa15",
    "dirty": "NONE",
    "github_base_at_issue": "8cb135f478d43d732103760c77714a400ac5fa15",
    "head": "44474dc5d40273a83ff104c4f7803124400628a2",
    "merge_base": "8cb135f478d43d732103760c77714a400ac5fa15",
    "repository": "flyingrobots/parley-vous",
    "untracked_reviewed": "packages/parley-vous/core/parley-vous.wasm, digest 847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f, matching identity.json and the CI artifact",
    "worktree": "$TMPDIR/…"
  },
  "separation": "Sequential labeled passes in one agent. No sibling isolation.",
  "target": "flyingrobots/parley-vous pull request 679, candidate worktree $TMPDIR/…",
  "tier": "standard",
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
      "SOURCE"
    ],
    "decision_relevance": "Does not fail the mixed-fixture acceptance. Quarantine paragraph and changelogs state the corrected contract.",
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "mechanism": "The living surface tables still describe UNREPRESENTABLE_WARNING as the warning reported for the runs a load held a line back from, while heldBackRuns still includes depth-held runs and the number warning now names only number-held runs.",
    "origin": "EXPOSED",
    "severity": "LOW",
    "sources": [
      "docs/topics/parley-read/README.md Surface table",
      "packages/parley-vous/README.md surface table"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Changelog and core-digest.md already name the depth warning's runs. Not the issue 466 bar.",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "The TypeScript README depth section says a query warns read.beyond_reader_limit without saying which runs that warning names, after this change narrowed that run list.",
    "origin": "PRE_EXISTING",
    "severity": "LOW",
    "sources": [
      "docs/topics/parley-read/README.md depth section"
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
      "EXECUTED",
      "SOURCE"
    ],
    "id": "C-1",
    "proposition": "On head 44474dc5d40273a83ff104c4f7803124400628a2, a mixed load with one unrepresentable-number run and one depth-held run emits read.number_unrepresentable naming only the number run, and read.beyond_reader_limit naming only the depth run."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "id": "C-2",
    "proposition": "On base 8cb135f478d43d732103760c77714a400ac5fa15 with the base Wasm pin, the same mixed load named both runs in both warnings."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "id": "C-3",
    "proposition": "The package pin names the CI Wasm artifact of this head."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "EXECUTED"
    ],
    "id": "C-4",
    "proposition": "Issue 466 mixed-fixture acceptance is met on the sealed head."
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
    "contract": "mixed fixture",
    "disposition": "PROMOTE",
    "id": "P-1",
    "note": "Maintained test already present and passing."
  },
  {
    "contract": "nearby mixed shapes",
    "disposition": "ARCHIVE",
    "id": "P-2",
    "note": "Investigative probes retained in the case."
  },
  {
    "contract": "base mixed-list defect",
    "disposition": "ARCHIVE",
    "id": "P-3",
    "note": "Historical reproduction."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "Warning construction reads a completed load once.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No saved warning receipt is reused as a later verdict.",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "M-A-3",
      "M-A-4",
      "M-A-10"
    ],
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "reason": "Native CLI uses the exact profile and does not emit the number warning.",
    "row": "CLI and recovery commands",
    "status": "NOT_EXERCISED"
  },
  {
    "attempts": [
      "M-A-1",
      "M-A-2",
      "M-A-11"
    ],
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"READY is for merge of this pull request's examined contract on the sealed head. Merge authorization remains with the repository owner. Fresh blind pass was not performed because no fresh context was available. Checker basis is SEQUENTIAL_SELF_CHECK. Coverage limits: full local bun test was not re-run; CI reported 2132 pass. Python Wasm suites were not run. Native CLI number-warning path is inapplicable. F-1 and F-2 are open LOW follow-ups and do not withhold READY."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
