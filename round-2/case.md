<!-- case-input-sha256: 9d694fb88eaf0acce7b80dd8880e2c4f5245481bb105798f9c7fed5520bf53e2 -->

# Case 2026-12-19-pr-667-round-2

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue 571 acceptance remains the writer contract: run-unique slots, second bind refused, complete as the caller's statement with no default and no null, missing claim does not stop recording, handled failure records known writes",
    "The merge of main must not silently change the reviewed writer behaviour",
    "CHANGELOG Unreleased keeps both the wrapper-to-recorder entry and the run-unique output-slot entry",
    "Prior F-1 is rechecked at the new head",
    "Repository gates that bear on merge readiness, within the disk and rebuild limits of this assignment"
  ],
  "audience": [
    "coordinator deciding merge readiness",
    "maintainer",
    "core writer callers"
  ],
  "author_overlap": "NONE; this reviewer did not author the pull request commits",
  "authorized_actions": "Inspect; bounded probes in scratch; case files outside the subject; post Baker Street case and formal review. Do not merge or push the pull request branch.",
  "authorized_tools": "git, gh with the login home, cargo/rustc, python3.12 for Baker Street scripts",
  "budget": "One standard delta examination of the merge, prior findings, writer identity, and focused cargo tests.",
  "capabilities": {
    "bounded_execution": "available",
    "continuation": "same agent sequential",
    "fresh_contexts": "Task tool available; sequential labeled passes used",
    "remote_operations": "gh authenticated as flyingrobots; post-pr authorized",
    "separate_worktrees": "read-only sealed worktree; scratch archive for execution"
  },
  "case_id": "2026-12-19-pr-667-round-2",
  "dirty_untracked_inputs": "NONE",
  "evidence_locations": [
    "$TMPDIR/…",
    "$TMPDIR/…"
  ],
  "exclusions": [
    "Reader resolution of slots (T12)",
    "Schema change and OG-47 (T10a)",
    "Package emission (T17)",
    "Docker, Wasm rebuild, and large workspace compile",
    "Merging or pushing the pull request branch"
  ],
  "execution": "Scratch git-archive of the sealed head. Worktree not modified. No Docker, Wasm rebuild, or large compile.",
  "phase": "issue",
  "plain": false,
  "prior_case": {
    "case_id": "2026-12-19-pr-667-round-1",
    "reviewed_head": "4e052da48823a0f065128d86e7e18b8da7635638"
  },
  "requested_decision": "Whether head 5c5d9b10c9a85e0046e33c4b07905bc0155989da is ready to merge against issue 571 acceptance, the 2026-12-10 completeness ruling, the prior READY examination, and the repository gates",
  "review_basis": {
    "from_head": "4e052da48823a0f065128d86e7e18b8da7635638",
    "method": "DELTA_ANCESTOR",
    "to_head": "5c5d9b10c9a85e0046e33c4b07905bc0155989da"
  },
  "review_series": "github:flyingrobots/parley-vous/pull/667",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 2,
  "round_budget": 2,
  "scope": "DELTA_ANCESTOR examination of git diff 4e052da48823a0f065128d86e7e18b8da7635638..5c5d9b10c9a85e0046e33c4b07905bc0155989da; the contracts that merge touches; every prior finding not WITHDRAWN; and whether the reviewed writer behaviour still holds at the new head.",
  "sealed_basis": {
    "bakerstreetrc": "ABSENT at the sealed worktree root; prepare_header applied ordinary defaults",
    "base": "b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb",
    "branch": "feat/571-core-writer-outputs",
    "cargo_lock_sha256": "6897e9db01e352196dcab424b2d7a9e8ea4fa0bfa57474baffae09f2f7be4b36",
    "head": "5c5d9b10c9a85e0046e33c4b07905bc0155989da",
    "identity_json_sha256": "7987a99036151eab2fbdeb0a2ff941056ccee4b8582da5b124cba8fe3a759192",
    "merge_base": "b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb",
    "pr_body_sha256": "22457fdb2021cb9d2e2b4a0e371cfa1dfedba9fc318b7d0ebd46ae108869b615",
    "pr_title": "feat(writer): record outputs under run-unique slots (#571)",
    "repository": "github.com/flyingrobots/parley-vous",
    "rustc": "1.100.1 Homebrew, matching rust-toolchain.toml channel",
    "working_tree": "clean; HEAD matches the requested commit",
    "worktree": "$TMPDIR/…"
  },
  "separation": "One sequential reviewer. Watson first written before Holmes and Moriarty. Blindness is not claimed.",
  "target": "flyingrobots/parley-vous pull request 667 at head 5c5d9b10c9a85e0046e33c4b07905bc0155989da against origin/main b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb; issue flyingrobots/parley-vous#571",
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
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "mechanism": "docs/topics/parley-emit/README.md still says no writer emits parley-vous.receipt.outputs and that the contract is pinned ahead of T10b writer emission, while the core writer at the examined head emits that record.",
    "notes": "Rechecked from round 1. Not repaired. CHANGELOG, rustdoc, and ARCHITECTURE remain current. Not REQUIRED_REPAIR.",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-emit/README.md#L236-L238@5c5d9b10c9a85e0046e33c4b07905bc0155989da"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "The pull-request body still names 4e052da48823a0f065128d86e7e18b8da7635638 as the current head after merge 5c5d9b10c9a85e0046e33c4b07905bc0155989da.",
    "notes": "GitHub head and later comments name 5c5d9b10. Not REQUIRED_REPAIR.",
    "severity": "LOW",
    "sources": [
      "pull request 667 body sha256 22457fdb2021cb9d2e2b4a0e371cfa1dfedba9fc318b7d0ebd46ae108869b615"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "id": "RULING-A2-2026-12-10",
    "text": "When the caller makes no claim, omit complete; never default it and never write null."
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
    "notes": "write_outputs is already maintained; re-run at 5c5d9b10, 8 passed."
  },
  {
    "disposition": "PROMOTE",
    "id": "P-2",
    "notes": "wrapper_recorder is already maintained; 12 passed on the merged head."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-3",
    "notes": "Identity and changelog checks for this delta."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "No poll loop in this change or the merge.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "M-A-4"
    ],
    "notes": "Slot binding sources unchanged; write_outputs OG-50 fixtures passed.",
    "row": "Saved positive evidence",
    "status": "EXERCISED"
  },
  {
    "attempts": [
      "M-A-1"
    ],
    "notes": "Slot identity sources identical to the prior READY head.",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "reason": "No CLI surface in this delta.",
    "row": "CLI and recovery commands",
    "status": "INAPPLICABLE"
  },
  {
    "notes": "Focused cargo tests ran. Full Bun gates and Wasm suites were not re-run; CI SUCCESS is REPORTED.",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"READY is for merge of PR 667 at 5c5d9b10 against issue 571, the 2026-12-10 ruling, and the examined delta. The merge did not change writer sources, fixtures, or identity.json. F-1 and F-2 are LOW follow-ups. Fresh blind code pass was not performed. Local Bun and Wasm suites were not re-run. Valid only for the recorded artifacts, environment, and examined scope."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
