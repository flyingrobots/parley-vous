<!-- case-input-sha256: 6dbf73282a648c6dd4317f5809bbad4f8486591abd853ba3502a15e2c78eb7ff -->

# Case pr-665-f71a1db7-r1

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue flyingrobots/parley-vous#629 acceptance: cargo test runs the wrapper-to-recorder compatibility fixture suite and passes on host.",
    "Issue #629 acceptance: fixture asserts zero recorder bytes on child stdout/stderr buffers across start, emit, warning, error, and end.",
    "Issue #629 acceptance: fixture asserts child exit 3 produces parley_runner.completed with child code 3, a parley-vous.error, and parley-vous.end with status 2.",
    "Issue #629 acceptance: fixture asserts invalid tool records trigger the writer's post-redaction validation warning output.record_invalid and late sink failure obeys section 3.4 precedence without amending end.",
    "Issue #629 risk and out-of-scope: if Adapter cannot bind dedicated non-stdio protocol sinks without a new constructor, the task must surface that gap for R0-4 rather than hacking around it; spawning real children or PTYs is out of scope; spec and parley-vous-core change only if the Phase 0 ruling requires it.",
    "Issue #629 definition of done: fixture test run output and a short list of confirmed-clean vs gap items are posted on the PR so R0-4 can rule from direct evidence.",
    "The requested decision includes whether the suite's contracts are correctly verified, and whether the claimed adapter gap for R0-4 is real and correctly left unfixed."
  ],
  "audience": [
    "Taskalisk review gate for flyingrobots/parley-vous#665",
    "R0-4 / issue flyingrobots/parley-vous#631 as the consumer of the gap record",
    "Maintainers of parley-vous-core writer and native Adapter"
  ],
  "author_overlap": "This reviewer did not write the change under review. Pull request author is flyingrobots.",
  "authorized_actions": [
    "Inspect the sealed worktree and GitHub issue/PR as data",
    "Run the repository's own gates",
    "Write case files outside the subject checkout",
    "Post the case to pull request 665 with scripts/file_report.py, including the evidence branch baker-street/pr-665",
    "Do not merge, push commits to the subject branch, or edit the subject branch"
  ],
  "authorized_tools": [
    "Read, Grep, Glob, Shell for inspection and repository gates",
    "gh with login home for GitHub reads and posting",
    "Baker Street scripts prepare_header, build_packet, build_case, file_report, run_mutant"
  ],
  "bakerstreetrc": "ABSENT at the subject worktree root",
  "budget": "One focused round: seal, sequential labeled inquiries, repository gates, decision check, public case post.",
  "capabilities": {
    "bounded_execution": "Host cargo/bun available; no extra sandbox",
    "continuation": "Same reviewer context only",
    "fresh_contexts": "Unsupported for nested subagents in this reviewer session; sequential labeled passes were used",
    "remote_operations": "gh authenticated as flyingrobots; posting authorised; merge not authorised",
    "separate_worktrees": "Subject is $TMPDIR/… scratch copies under $TMPDIR/…"
  },
  "case_id": "pr-665-f71a1db7-r1",
  "evidence_locations": [
    "$TMPDIR/… at f71a1db779ae6d7027b6e673ee763e71656aed3e",
    "GitHub flyingrobots/parley-vous pull 665 and issues 629, 628, 631",
    "$TMPDIR/…",
    "$TMPDIR/…"
  ],
  "exclusions": "Real child processes, PTYs, artifact byte filtering, project placement, reader behaviour, and R0-3 evidence. bun test and cargo test --workspace were not run locally.",
  "execution": {
    "credentials": "gh uses login home; credentials not inspected",
    "limits": "Repository gates plus bounded inspection; subject worktree not mutated",
    "network": "GitHub reads and later authorised case filing; cargo/bun gates used local caches",
    "read_mounts": "$TMPDIR/… read-only for this reviewer",
    "write_locations": "$TMPDIR/…"
  },
  "phase": "decision",
  "plain": true,
  "preferences": "prepare_header applied plain true, tier focused, write_directory $TMPDIR/…",
  "prior_case": "NONE",
  "requested_decision": "Whether pull request flyingrobots/parley-vous#665 at f71a1db779ae6d7027b6e673ee763e71656aed3e meets issue #629 acceptance and definition of done, and whether the implementation is correct for the contracts it claims to verify, including whether the adapter gap for R0-4 is real and correctly left unfixed.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/665",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 1,
  "scope": "Changed files of PR 665; issue 629 acceptance and DoD; RFC 0002 sections claimed by the suite; native Adapter constructor and Streams binding; core writer Host/Streams path used by the fixtures; posted PR evidence required by the definition of done.",
  "sealed_basis": {
    "base": "9f345ceea1267f71fc5918ce0f306a2a01fb4bb4",
    "dirty": "none observed",
    "head": "f71a1db779ae6d7027b6e673ee763e71656aed3e",
    "merge_base": "9f345ceea1267f71fc5918ce0f306a2a01fb4bb4",
    "origin_main_at_seal": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "rechecked_head": "f71a1db779ae6d7027b6e673ee763e71656aed3e",
    "repository": "flyingrobots/parley-vous",
    "worktree": "$TMPDIR/…"
  },
  "separation": "Sequential labeled passes in one reviewer context. Watson first, then Holmes, then Moriarty, then Watson recall, then sequential self-check. Fresh blind code pass not performed.",
  "target": "https://github.com/flyingrobots/parley-vous/pull/665 at f71a1db779ae6d7027b6e673ee763e71656aed3e",
  "tier": "focused",
  "tier_reason": "Narrow fixture and documentation change, but the requested decision needs multiple perspectives, adapter source inspection, and probes.",
  "timestamp": "2026-12-19T08:40:00Z",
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
    "decision_relevance": "Does not defeat issue 629 acceptance. The writer observations required by the acceptance bullet hold. Issue 629 allows a simulated wrapper.",
    "disclosure": "Partial: simulation is disclosed; harness assignment of outer exit is not named in Table 1.",
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "impact": "An R0-4 reader of Table 1 can treat outer exit 3 as a writer-observed wrapper return. The page opening already says the wrapper is simulated.",
    "intentionality": "UNKNOWN",
    "mechanism": "Living texts and the child-exit-3 assertion present the harness-assigned outer exit as a fixture observation of the outer wrapper.",
    "next_check": "W-R-1 wording, if taken up later.",
    "origin": "INTRODUCED",
    "prevalence": "Present in the living page, changelog, test plan, and one assertion message on this head.",
    "related_claims": [
      "H-C-3",
      "H-C-8",
      "W-F-1",
      "M-F-2"
    ],
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/runner-boundary/README.md#L24-L25@f71a1db779ae6d7027b6e673ee763e71656aed3e",
      "repo:crates/parley-vous-core/tests/wrapper_recorder/harness.rs#L338-L370@f71a1db779ae6d7027b6e673ee763e71656aed3e",
      "repo:crates/parley-vous-core/tests/wrapper_recorder.rs#L82-L87@f71a1db779ae6d7027b6e673ee763e71656aed3e",
      "evidence/moriarty/dump.stdout",
      "evidence/mutants/child-exit-3-outer-exit-set-to-2-manual/stderr.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Acceptance bullets do not name metadata. Current writer output meets the stronger claim. The suite does not fully pin it.",
    "disclosure": "UNDISCLOSED in the test plan, which states the stronger oracle.",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "impact": "A writer that dropped the note field would still pass WR-5b. The dump of this head shows note present and redacted.",
    "intentionality": "UNKNOWN",
    "mechanism": "WR-5b asserts only that runner metadata does not contain the secret, while the test plan requires the metadata field to contain [redacted].",
    "next_check": "W-R-2, if taken up later.",
    "origin": "INTRODUCED",
    "prevalence": "One named test on this head.",
    "related_claims": [
      "H-C-9",
      "M-F-1"
    ],
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/runner-boundary/test-plan.md#L28@f71a1db779ae6d7027b6e673ee763e71656aed3e",
      "repo:crates/parley-vous-core/tests/wrapper_recorder.rs#L200-L227@f71a1db779ae6d7027b6e673ee763e71656aed3e",
      "evidence/moriarty/dump.stdout"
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
    "basis": "SOURCE of adapter.rs and ports.rs. No constructor takes another Streams implementation. NativeStreams writes to process stdout and stderr.",
    "id": "RUL-1",
    "proposition": "The native Adapter cannot bind dedicated non-stdio protocol sinks without a new constructor."
  },
  {
    "assessment": "SUPPORTED",
    "basis": "Issue 629 risk clause requires surfacing the gap rather than hacking around it. The seven changed paths add no adapter constructor.",
    "id": "RUL-2",
    "proposition": "This pull request correctly left that adapter gap unfixed."
  },
  {
    "assessment": "SUPPORTED",
    "basis": "EXECUTED suite pass; SOURCE of isolation, exit-split, invalid-record, and late-sink tests; dump of writer outputs; posted GREEN and docs comments.",
    "id": "RUL-3",
    "proposition": "Issue 629 acceptance and definition of done hold on this head."
  },
  {
    "assessment": "SUPPORTED",
    "basis": "SOURCE of finish() and child_exit_3; EXECUTED dump. Writer observations on the exit-3 path are the recorded child code, the structured error, and end status 2.",
    "id": "RUL-4",
    "proposition": "Outer exit 0 or 3 on the simulated paths is a harness assignment, not a process observation."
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
    "intended_contract": "Recorder bytes stay off simulated child stdout",
    "originating_attempt": "M-A-1",
    "rationale": "The maintained lifecycle test already expresses isolation. The mutant calibrated that check."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-2",
    "intended_contract": "Child-exit-3 path records outer exit 3 as the harness assigned it",
    "originating_attempt": "M-A-2",
    "rationale": "The mutant calibrates the existing assertion. It does not add a process observation."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-3",
    "intended_contract": "Child exit 3 closes with end status 2",
    "originating_attempt": "M-A-3",
    "rationale": "The suite failed. The observed panic was not the named status assertion. Optional later hardening is FOLLOW_UP with F-1's neighbours, not a maintained new test from this probe."
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-4",
    "intended_contract": "Declared secret in runner metadata is redacted",
    "originating_attempt": "M-A-4",
    "rationale": "Proposed only: assert note is present and [redacted]. Not validated in this case. Does not block READY."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-5",
    "intended_contract": "Writer outputs on each fixture path",
    "originating_attempt": "dump probe",
    "rationale": "Investigative evidence."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-6",
    "intended_contract": "Fair-copy mutant execution",
    "originating_attempt": "run_mutant.py",
    "rationale": "BLOCKED by archive symlinks. Manual archive trials replaced it."
  }
]
```

## Coverage matrix

```json
[
  {
    "id": "CM-1",
    "reason": "The target is a fixture suite and living documentation. It has no polling, saved operational evidence, identity or readiness decision, or recovery command.",
    "result": "N/A",
    "subject": "Stateful code review reference"
  }
]
```

## Notes

```json
"READY is scoped to issue 629 acceptance, definition of done, and the claimed contracts. Coverage limits: fresh blind code pass not performed; bun test and cargo test --workspace not run locally; CI cargo and checks reported success; run_mutant.py BLOCKED and replaced by manual archive trials. F-1 and F-2 are open FOLLOW_UP findings below HIGH and do not withhold READY. Valid only for the recorded artifacts, environment, and examined scope."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
