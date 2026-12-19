<!-- case-input-sha256: 2dbf870a2a3dd1763cd5bee487a3afd3d5ae72666263c2f9829ef342813fa747 -->

# Case 2026-12-19-pr-667-round-1

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue 571 acceptance: a run that fails after a write records the write; a run that emits no record is read as unknown, never as no writes",
    "Issue 571 acceptance: a slot is unique within the run; the writer refuses to bind a slot twice and allocates a new slot when the same bytes or the same path are produced again",
    "Issue 571 acceptance: output-footprint completeness is the producer's testimony; the writer states complete on a record only when its caller makes a claim; multi-record scope follows the 2026-12-10 ruling",
    "Issue 571 acceptance: claimed_complete is only the claim of the run that calls the writer; the writer does not treat claimed_complete as verified or as a footprint authority",
    "2026-12-10 completeness ruling: the value of optional complete is the caller's statement; claimed_complete, known_partial, unknown, or omitted when the caller makes no claim; never defaulted and never written as null",
    "A test-plan line that says no claim gives complete unknown is superseded by the 2026-12-10 ruling",
    "Issue 571 acceptance: a missing completeness claim never stops the writer recording an output it knows of; a handled failure after a write records that write in a record with no complete",
    "Issue 571 evidence: fixtures for OG-05, OG-18, the writer's portion of OG-33, and the writer half of OG-50",
    "Issue 571 definition of done: the pull request holds the runs of those fixtures on the named origin/main commit and at its own head",
    "Issue 571 docs and changelog: CHANGELOG.md Unreleased records the writer's emission; writer documentation of slots and of what complete does and does not claim",
    "Repository gates for this change: bun test, bun run check, bun run typecheck, and the cargo CI checks that the repository names for core writer changes",
    "No schema change is in scope; reader resolution of slots is out of scope"
  ],
  "audience": [
    "maintainer deciding merge",
    "core writer callers",
    "later reader implementers of receipt.outputs"
  ],
  "author_overlap": "NONE; this reviewer did not author the pull request commits",
  "authorized_actions": "Inspect; run bounded probes in the case clone and scratch space; write case files outside the original checkout; post the Baker Street case, evidence branch baker-street/pr-667, one case comment, and a formal review. Do not push to the pull request branch, merge, or close the issue.",
  "authorized_tools": "git, gh with the login home, cargo/rustc 1.100.1 from rustup, bun, python3.12 for Baker Street scripts, local filesystem reads",
  "budget": "One standard examination of the sealed head: source inspection of the diff and governing contracts, bounded local probes of the writer tests and completeness/slot invariants, repository-gate sampling where feasible, then reconciliation, recall, decision check, and posting. Stop when merge readiness is supported or the remaining questions cannot change the decision within this round.",
  "capabilities": {
    "bounded_execution": "available",
    "continuation": "same agent sequential",
    "fresh_contexts": "unsupported in this host assignment; sequential labeled passes required",
    "remote_operations": "gh authenticated as flyingrobots; post-pr authorized by the request",
    "separate_worktrees": "fresh clone created; existing worktrees not modified"
  },
  "case_id": "2026-12-19-pr-667-round-1",
  "dirty_untracked_inputs": "NONE in the sealed clone",
  "evidence_locations": [
    "~/.grok/agent-host/projects/Users-james-git-parley-vous/cases/2026-12-19-pr-667/subject",
    "~/.grok/agent-host/projects/Users-james-git-parley-vous/cases/2026-12-19-pr-667/evidence"
  ],
  "exclusions": [
    "Reader resolution of a reference to a slot and the reader half of OG-50 (T12)",
    "Message schema and OG-47 (T10a / #570)",
    "Input-footprint completeness and inv_derivation (T8d)",
    "Verifying a completeness claim against an actual footprint",
    "Reader portion of OG-33 (T8c3)",
    "TypeScript and Python package emission (T17)",
    "Merging, closing the issue, or pushing to the pull request branch"
  ],
  "execution": "Probes run in the fresh clone or a separate scratch copy under the case directory. Original checkout ~/git/parley-vous and existing worktrees including $TMPDIR/… are not modified. Network is used for GitHub fetch, gh, and cargo if needed. No sandbox beyond ordinary process isolation. CPU/memory/time limits are the host defaults plus command timeouts recorded with each probe.",
  "phase": "decision-check",
  "plain": false,
  "prior_case": "NONE",
  "requested_decision": "Whether pull request 667 is ready to merge against issue 571 acceptance, the 2026-12-10 completeness ruling, and the repository gates",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/667",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 1,
  "round_budget": 2,
  "scope": "The pull request diff, the writer interface and emission it adds, the hand-written OG fixtures it owns, the tests that observe them, changelog and writer documentation, and the repository gates that bear on merge readiness. Reader resolution, schema changes, TypeScript and Python package emission, and input-footprint completeness are out of scope except as they constrain this writer's contract.",
  "sealed_basis": {
    "bakerstreetrc": "ABSENT at the sealed worktree root",
    "base": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "head": "4e052da48823a0f065128d86e7e18b8da7635638",
    "merge_base": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "pr_body_sha256": "798e39620dd6ccb116e8a89d7717617ef3a74185af4f7d5d9a2a373e9c063ab4",
    "pr_title": "feat(writer): record outputs under run-unique slots (#571)",
    "repository": "github.com/flyingrobots/parley-vous",
    "requested_head": "4e052da48823a0f065128d86e7e18b8da7635638",
    "working_tree": "clean detached clone at the requested head"
  },
  "separation": "One sequential reviewer. Watson first deposition is written before Holmes and Moriarty inspection of sibling testimony, but the same agent already saw truncated PR comments and the Codex rate-limit notice. Blindness is not claimed. Author overlap: this reviewer did not write the change under review.",
  "target": "flyingrobots/parley-vous pull request 667 at head 4e052da48823a0f065128d86e7e18b8da7635638 against origin/main 0507d440ae680ef42aba9169544f0288f15a2a97; issue flyingrobots/parley-vous#571",
  "tier": "standard",
  "write_directory": "~/.grok/agent-host/projects/Users-james-git-parley-vous/cases/2026-12-19-pr-667"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 0
- LOW: 1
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
    "notes": "Raised as H-F-1 and M-F-1. Origin EXPOSED. Issue 571 named CHANGELOG and writer documentation of slots and complete, which are present. Not REQUIRED_REPAIR.",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-emit/README.md#L236-L238@4e052da48823a0f065128d86e7e18b8da7635638",
      "repo:CHANGELOG.md Unreleased core writer entry@4e052da48823a0f065128d86e7e18b8da7635638",
      "repo:crates/parley-vous-core/src/write/mod.rs#L144-L164@4e052da48823a0f065128d86e7e18b8da7635638"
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
    "text": "When the caller makes no claim, omit complete; never default it and never write null. A test-plan line that silence gives complete unknown is superseded."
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
  "F-1"
]
```

## Probe triage

```json
[
  {
    "disposition": "ARCHIVE",
    "id": "P-1",
    "notes": "Independent writer probes; maintained write_outputs already covers acceptance fixtures."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-2",
    "notes": "Ajv2020 validation of two dumped records and null rejection."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-3",
    "notes": "First bun test without packed Wasm was failed setup."
  },
  {
    "disposition": "PROMOTE",
    "id": "P-4",
    "notes": "write_outputs is already maintained. RED at f89fe9e3; baseline compile RED exit 101."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "No poll loop in this change.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "M-A-3",
      "M-A-13"
    ],
    "notes": "Second bind refused; rebind after emit refused.",
    "row": "Saved positive evidence",
    "status": "EXERCISED"
  },
  {
    "attempts": [
      "M-A-3"
    ],
    "notes": "Slot identity is per run, not digest.",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "reason": "No CLI surface in this change.",
    "row": "CLI and recovery commands",
    "status": "INAPPLICABLE"
  },
  {
    "notes": "Packed bun test, check, typecheck, cargo fmt/clippy/test/doc/wasm builds.",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"READY is for merge of PR 667 at the examined head against issue 571 acceptance, the 2026-12-10 completeness ruling, and repository gates. F-1 is a LOW follow-up. Fresh blind code pass was not performed: this host assignment has no fresh context. wasm-tools and Python wasmtime suites were not run locally; CI cargo success is REPORTED. bun run conformance absence of these cases is disclosed and is not a writer verdict. Valid only for the recorded artifacts, environment, and examined scope."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
