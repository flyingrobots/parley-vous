<!-- case-input-sha256: e833b6f19b50c1b4d2f72e6c206142945d9e2446f7c9c77ca13ec40898911619 -->

# Case pr-673-2026-12-19

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "A diagnostic test confirms the documented behavior for absent, empty and relative state-directory settings.",
    "The examined head must be exactly 23fa942b4d4c46e5934dce72ea43b0e3509ecd9d."
  ],
  "audience": [
    "human merge reviewer",
    "reader operators",
    "library maintainers"
  ],
  "author_overlap": "NONE. Reviewer did not author the change. PR author is flyingrobots.",
  "authorized_actions": [
    "examine the pull request",
    "run checks in scratch space",
    "post the Baker Street case to the pull request with --post-pr",
    "push evidence branch baker-street/pr-673"
  ],
  "authorized_tools": [
    "git read",
    "gh read/write for PR comments and reviews",
    "cargo test in scratch",
    "python3 baker-street scripts"
  ],
  "budget": "Standard review of a small diagnostic contract; stop when the merge-readiness decision is supported or a decision-critical check cannot run.",
  "capabilities": {
    "bounded_execution": true,
    "continuation": "same sequential agent",
    "fresh_contexts": "Task tool present; host instruction forbids spawning additional subagents from this subagent, so fresh investigator contexts are unavailable",
    "remote_operations": "gh authenticated via login-home prefix; push access to be attempted at filing",
    "separate_worktrees": true
  },
  "case_id": "pr-673-2026-12-19",
  "current_main_at_seal": "b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb",
  "dirty_untracked": "NONE. Worktree clean at seal and at issue recheck.",
  "evidence_locations": [
    "$TMPDIR/…",
    "$TMPDIR/…"
  ],
  "execution": {
    "controls": "Scratch worktrees and copies under $TMPDIR/… no edits to $TMPDIR/… or the subject checkout; network used only for gh GitHub operations with login-home prefix; cargo tests run locally from a fair copy of the sealed head.",
    "limits": "No merge, no branch edit, no PR description change, no repairs."
  },
  "phase": "issue",
  "plain": false,
  "prior_case": "NONE",
  "requested_decision": "Whether examined head 23fa942b4d4c46e5934dce72ea43b0e3509ecd9d meets issue acceptance and is ready for a human merge decision.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/673",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 1,
  "scope": [
    "PR 673 diff against its recorded base",
    "state-directory diagnostic contract in locate.rs, docs, changelog, tests",
    "whether the new diagnostic test distinguishes absent, empty and relative settings",
    "Wasm identity pin as a packaging consequence of the core change"
  ],
  "sealed_basis": {
    "base": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "branch": "feat/455-state-directory-diagnostic",
    "head": "23fa942b4d4c46e5934dce72ea43b0e3509ecd9d",
    "merge_base": "0507d440ae680ef42aba9169544f0288f15a2a97"
  },
  "separation": "Labeled sequential passes in one context. Watson first, then Holmes, then Moriarty. Prior exposure: PR metadata, issue body, file list, and originating CodeRabbit comment were loaded before the first deposition.",
  "target": {
    "issue_as_data": "flyingrobots/parley-vous#455",
    "pull_request": 673,
    "repository": "flyingrobots/parley-vous",
    "url": "https://github.com/flyingrobots/parley-vous/pull/673",
    "worktree_read_only": "$TMPDIR/…"
  },
  "tier": "standard",
  "timestamp": "2026-12-19T09:35:00Z",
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
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "mechanism": "Table 1 of core-locate.md attributes the missing-state diagnostic sentence to state_receipt_dir, but locations_for writes that sentence.",
    "notes": "H-F-1. A maintainer following the function column looks at the wrong function. The documented sentence itself is correct. No REQUIRED_REPAIR.",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-read/core-locate.md#L13@23fa942b4d4c46e5934dce72ea43b0e3509ecd9d",
      "repo:crates/parley-vous-core/src/read/locate.rs#L123-L131@23fa942b4d4c46e5934dce72ea43b0e3509ecd9d"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "Table 1 says that when there is no home directory the state-base problem says XDG_STATE_HOME is not set, empty or not absolute. The environment-error path uses a different sentence.",
    "notes": "H-F-2 / M-F-1. Cited absent, empty and relative settings with no home do use the documented sentence.",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-read/core-locate.md#L13@23fa942b4d4c46e5934dce72ea43b0e3509ecd9d",
      "evidence/moriarty/probe-env.stderr"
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
    "claim": "Acceptance: a diagnostic test confirms documented behaviour for absent, empty and relative state-directory settings.",
    "id": "C-1"
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE"
    ],
    "claim": "The examined head is 23fa942b4d4c46e5934dce72ea43b0e3509ecd9d.",
    "id": "C-2"
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "claim": "The CI Wasm artifact for this head matches the identity pin.",
    "id": "C-3"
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
    "intended_contract": "missing state-base diagnostic for absent, empty and relative settings",
    "originating": "M-A-1 M-A-2 M-A-3",
    "rationale": "Already a maintained test; red on old wording and mutant; green on head.",
    "validation": "VALIDATED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-2",
    "intended_contract": "exact diagnostic sentence",
    "originating": "M-A-2",
    "rationale": "Investigative probe; maintained test carries the contract.",
    "validation": "N/A"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-3",
    "intended_contract": "test detects restored old wording",
    "originating": "M-A-3",
    "rationale": "Mutant calibration of P-1.",
    "validation": "KILLED as mutant; not a product finding"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-4",
    "intended_contract": "env-error sentence remains distinct",
    "originating": "M-A-6",
    "rationale": "Supports F-2.",
    "validation": "EXECUTED"
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "No retry loop in the changed diagnostic.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No saved receipt of a prior success.",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "M-A-2",
      "M-A-4"
    ],
    "outcome": "NOT_REPRODUCED as a defect",
    "property": "state base chosen only for usable XDG_STATE_HOME or home; otherwise the documented problem",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "coverage_limit": true,
    "reason": "No CLI process was run. Load copies located.problems into Load::defects; inspected only.",
    "row": "CLI and recovery commands",
    "status": "NOT_EXERCISED"
  },
  {
    "attempts": [
      "M-A-7"
    ],
    "outcome": "local fmt/clippy/locate passed",
    "property": "fmt, clippy, locate suite; CI jobs reported",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"READY for the recorded acceptance and a human merge decision. Follow-ups F-1 and F-2 do not prevent READY. Coverage limits: CLI not run; bun test and local Wasm rebuild not run; GitHub checks REPORTED; fresh contexts unavailable; sequential self-check. Valid only for the recorded artifacts, environment, and examined scope."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
