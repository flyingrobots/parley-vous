<!-- case-input-sha256: 8ddedfe710ed6408a0e1a70938a9f6091fb187c074e251687a25f74eff2fa1a8 -->

# Case baker-666-r1

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue #630 Acceptance: Automated tests confirm writing to an explicit project directory writes nothing under `.parley-vous/` and leaves native tools' default placement unchanged.",
    "Issue #630 Acceptance: Rust core reader and TypeScript reader both load receipts containing `parley_runner.started`, `parley_runner.artifact`, and `parley_runner.completed` without failing on unknown tool records.",
    "Issue #630 Acceptance: Missing history segments and unreadable sources surface honest loss/coverage warnings rather than claiming complete coverage.",
    "Issue #630 Test plan Golden, Edges, and Known failure modes.",
    "Issue #630 Definition of Done: Both Rust and Bun fixture test outputs are linked in the PR and summarize any API gaps found for R0-4.",
    "Issue #630 Docs and changelog record reader compatibility results and surfaced placement/query limits.",
    "Issue #630 Out of scope: Git common-dir discovery, `parley-vous history --project`, and reader protocol changes unless a Phase 0 decision rules them necessary.",
    "AGENTS.md specification-first rules."
  ],
  "audience": [
    "maintainer deciding whether #630 acceptance holds",
    "R0-4 ruling author who will consume fixture evidence",
    "Rust and TypeScript reader consumers",
    "reviewer of the pull request"
  ],
  "author_overlap": "Investigators and front office did not author pull request 666.",
  "authorized_actions": [
    "Inspect, probe, write case files, file --post-pr reports, push baker-street/pr-666"
  ],
  "authorized_tools": [
    "git, gh, cargo test, bun test, python3.13 baker-street scripts"
  ],
  "budget": "Standard review with three inquiries, Watson recall, decision check, and bounded fixture execution.",
  "capabilities": {
    "fresh_contexts": "Task generalPurpose agents used for Holmes, Watson, Moriarty, and checker",
    "github": "gh with login profile; --post-pr authorizes baker-street/pr-666",
    "worktrees": "$TMPDIR/… detached at the sealed head"
  },
  "case_id": "baker-666-r1",
  "evidence_locations": {
    "front_office": "$TMPDIR/…",
    "holmes": "$TMPDIR/…",
    "moriarty": "$TMPDIR/…",
    "sealed": "$TMPDIR/…",
    "subject": "$TMPDIR/…",
    "watson": "$TMPDIR/…"
  },
  "exclusions": [
    "Phase 1 runner, Git common-dir discovery, and parley-vous history --project",
    "Reader protocol amendment unless #630 acceptance is unmet",
    "Edits to $TMPDIR/… the pull request branch, or identity.json"
  ],
  "execution": {
    "front_office_rerun": "cargo and bun fixture suites exit 0 on the sealed head",
    "identity_unchanged": true,
    "wasm_sha256": "308aa39d4db1ce0a11c970f4223a30ae3775d85153dbac60cf147a0578a0e2d9"
  },
  "phase": "decision-check",
  "plain": false,
  "prior_case": "NONE",
  "requested_decision": "Decide whether the sealed pull-request head meets flyingrobots/parley-vous#630 acceptance, test plan, and definition of done, and the repository rules in AGENTS.md. Reader protocol is out of scope unless a Phase 0 decision rules otherwise. API gaps are summarized for R0-4 (flyingrobots/parley-vous#631).",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/666",
  "reviewer_basis": "FRESH_AGENT",
  "round": 1,
  "round_budget": 2,
  "scope": "Sealed head versus recorded base and merge-base; issue #630; RFC 0002 and ADR 0012 as cited contracts; fixture tests and the readers they exercise; changelog and fixture README.",
  "sealed_basis": {
    "bakerstreetrc": "ABSENT",
    "base": "7243fc48b55b0362a180f760a442feb9ad91cd95",
    "branch": "feat/630-explicit-project-placement-fixtures",
    "dirty_tracked": "NONE",
    "head": "8e4a58cf14d6510fe1af9a06123cd6b4a3240e25",
    "merge_base": "7243fc48b55b0362a180f760a442feb9ad91cd95",
    "pr_body_sha256": "172adcedbb524e5bf19923edbcb8d55a4e628dbf01360d17c90f447f3ca42aad",
    "pr_title": "test(readers): verify explicit project placement without changing native defaults (#630)",
    "prepare_header": "python3.13 -m scripts.prepare_header --repository $TMPDIR/… --header $TMPDIR/… --case-root $TMPDIR/…",
    "pull_request": 666,
    "repository": "github:flyingrobots/parley-vous",
    "tree": "e7f7d7c88500c9ab047b260077e0f1cc93671b86",
    "untracked_runtime": {
      "path": "packages/parley-vous/core/parley-vous.wasm",
      "sha256": "308aa39d4db1ce0a11c970f4223a30ae3775d85153dbac60cf147a0578a0e2d9"
    },
    "worktree": "$TMPDIR/…"
  },
  "separation": "Initial inquiries used distinct write directories and did not read sibling outputs. Watson recall continued the same Watson context after freeze. Checker is a fresh context.",
  "stop_condition": "Issue the decision once #630 acceptance obligations are assessed from sealed evidence.",
  "target": "https://github.com/flyingrobots/parley-vous/pull/666 at head 8e4a58cf14d6510fe1af9a06123cd6b4a3240e25 on branch feat/630-explicit-project-placement-fixtures; closes flyingrobots/parley-vous#630",
  "tier": "standard",
  "timestamp": "2026-12-19T13:35:00Z",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 2
- LOW: 3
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
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "Issue #630 acceptance bullet 3 names missing history segments and unreadable sources, which do change the bound. The known-failure test plan asks truncated lines and conflicting copies to surface explicit defects/coverage limits. Those defects are surfaced. Reader protocol change is out of scope unless Phase 0 rules otherwise. The remaining coverage-bound interpretation is recorded for #631.",
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "impact": "A caller who names a truncated or conflicting project history segment and looks only at loss.bound none can miss a quarantined fragment or disagreed copies. Defects, quarantine, and reuse unavailability remain on the load. The gap is disclosed for R0-4.",
    "mechanism": "Truncated project history and conflicting (run, seq) copies surface line.unterminated and copies.disagree, while queries still report loss.bound none when the budget cuts nothing.",
    "origin": "PRE_EXISTING",
    "related": "H-F-1, W-F-1, M-F-1, W-INV-1",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/parley-vous-core/tests/read_explicit_project.rs#L382-L477@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25",
      "repo:packages/parley-vous/test/read/explicit-project.test.ts#L155-L184@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25",
      "repo:runner/fixtures/explicit-project/README.md@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25",
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Recorded for #631. #630 acceptance does not require a new reader parameter.",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "impact": "A caller using default discovery does not find runner receipts stored only in the RFC 0002 project directory. Named-file and named-segment load still work. Issue #630 risks asked that this gap be surfaced for R0-4.",
    "mechanism": "Neither reader entry point takes an explicit project directory; default discovery does not find receipts under projects/<project-key>/.",
    "origin": "PRE_EXISTING",
    "related": "H-F-2",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/parley-vous-core/src/read/locate.rs#L40-L47@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25",
      "repo:packages/parley-vous/src/read/locate.ts#L31-L36@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25",
      "repo:crates/parley-vous-core/tests/read_explicit_project.rs#L100-L140@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Definition of done is met by the linked command results, reproduced counts, and R0-4 summary. Full stdout paste is optional packaging.",
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "impact": "A reviewer who wants pasted logs finds command comments and counts. The named commands were independently reproduced on the sealed head. The R0-4 gap summary is present.",
    "mechanism": "The sealed pull-request body quotes the two fixture commands and pass counts rather than pasting full stdout.",
    "origin": "INTRODUCED",
    "related": "W-F-2",
    "severity": "LOW",
    "sources": [
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Acceptance requires the behavior. The probed readers met it. Automating the case is a follow-up.",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "impact": "A maintainer treating the suites as the whole of acceptance bullet 3 lacks an automated present-unreadable case. Moriarty probed chmod 000 and directory-as-segment; both readers reported history.unreadable and did not claim complete coverage.",
    "mechanism": "The sealed suites automate a missing named history segment, not a present unreadable source.",
    "origin": "INTRODUCED",
    "related": "M-F-3",
    "severity": "LOW",
    "sources": [
      "repo:packages/parley-vous/test/read/explicit-project.test.ts#L141-L153@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Does not prevent the #630 decision.",
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "impact": "A TypeScript fixture reader who treats end.receipt as the copy path would look at the wrong filesystem location. Named-file load still succeeded. No identified adverse product consequence.",
    "mechanism": "Fixture end.receipt names the Rust in-memory path, not the TypeScript temporary copy path.",
    "origin": "INTRODUCED",
    "related": "M-F-2",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:runner/fixtures/explicit-project/golden.jsonl@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25",
      "repo:packages/parley-vous/test/read/fixtures/explicit-project.ts@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Ruling-author follow-up. Does not enlarge #630 acceptance.",
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "impact": "An R0-4 author who treats this pull request as the whole of RFC 0002 §8 rows 2 and 3 could over-close the Phase 0 gate. #630 acceptance is narrower and is the bar for this decision.",
    "mechanism": "Issue #630 background can be read as finishing RFC 0002 §8 rows 2 and 3, while this suite tests placement and reader pass-through rather than schema validation after redaction or unsupported views.",
    "origin": "PRE_EXISTING",
    "related": "W-F-3",
    "severity": "LOW",
    "sources": [
      "$TMPDIR/…",
      "repo:docs/rfc/0002-instrumented-command-runner.md#L218-L223@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "basis": "EXECUTED suites and probes; SOURCE of issue #630, spec §5.4, lens schema, and reader bound construction",
    "id": "J-1",
    "question": "Does issue #630 acceptance hold on the sealed head?",
    "ruling": "Yes, on the examined evidence. Bullet 1 is met by passing placement tests. Bullet 2 is met by named-file loads of the three runner records as tool-owned pairs. Bullet 3 is met for missing named history, which reports history.unreadable and does not report loss.bound none, and for unreadable present sources probed by Moriarty. The known-failure test plan is met because truncated lines and conflicting copies surface line.unterminated and copies.disagree. Those queries still report loss.bound none under the current reader rule that an unread source, not a quarantined fragment or disagreed copies, changes the bound. Spec §5.4 says an unterminated fragment is not a line. Issue #630 puts reader protocol change out of scope unless Phase 0 rules otherwise, and asks API gaps to be summarized for R0-4. That summary is present."
  },
  {
    "basis": "Issue text; executed reader answers; lens schema; spec §5.4; issue out-of-scope and risks",
    "id": "J-2",
    "question": "W-INV-1: does the known-failure test plan require a coverage bound other than none?",
    "ruling": "No, not as a #630 acceptance obligation on this head. The test plan asks the three known failure modes to surface explicit defects/coverage limits. Missing history surfaces history.unreadable and a bound other than none. Truncated history surfaces line.unterminated. Conflicting copies surface copies.disagree. Current protocol reports those last two as load defects and reuse unavailability; loss.bound none means no window record was left out. Whether RFC 0002 incomplete-coverage reporting should change that bound is the #631 ruling, which this issue assigned."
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
  "F-3",
  "F-4",
  "F-5",
  "F-6"
]
```

## Probe triage

```json
[
  {
    "destination": "PROMOTE",
    "id": "P-1",
    "origin": "H-A-1, M-A-4, front-office rerun",
    "rationale": "Maintained Rust suite read_explicit_project passed 9 tests on the sealed head."
  },
  {
    "destination": "PROMOTE",
    "id": "P-2",
    "origin": "H-A-2, M-A-5, front-office rerun",
    "rationale": "Maintained TypeScript suite explicit-project.test.ts passed 8 tests with WASM SHA-256 matching identity.json."
  },
  {
    "destination": "RETAIN_IN_SPECIALIZED_SUITE",
    "id": "P-3",
    "origin": "H-A-3, M-A-6",
    "rationale": "Schema validation of fixture runner records belongs with #628 specialized checks, not #630 reader acceptance. PROPOSED."
  },
  {
    "destination": "MINIMIZE_THEN_PROMOTE",
    "id": "P-4",
    "origin": "M-A-9",
    "rationale": "Unreadable present source held. Extract a maintained case. PROPOSED, not validated as a committed test."
  },
  {
    "destination": "ARCHIVE",
    "id": "P-5",
    "origin": "M-A-15, M-A-16, M-A-17",
    "rationale": "Oracle calibration mutants, not historical suite failures."
  },
  {
    "destination": "ARCHIVE",
    "id": "P-6",
    "origin": "H-A-4, H-A-5, M-A-7, M-A-8, M-A-14",
    "rationale": "Independent dumps corroborate the suites."
  },
  {
    "destination": "ARCHIVE",
    "id": "P-7",
    "origin": "M-A-2, M-A-3, M-A-7 coverage, M-A-9 reused world, M-A-10 through M-A-13, probes/src/main.rs",
    "rationale": "Faulty or blocked probes retained with corrections."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "No polling or retry loop in the changed fixture suites.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": "H-A-4, H-A-5, M-A-8, M-A-14",
    "outcome": "Held on the examined cases.",
    "property": "A saved golden project receipt does not make default discovery find it; a missing named segment dominates the bound.",
    "row": "Saved positive evidence",
    "status": "EXERCISED"
  },
  {
    "attempts": "H-A-2, M-A-1, M-A-5",
    "outcome": "Digest matched identity.json. Invalid tool record still loaded as tool_owned.",
    "property": "TypeScript reader acceptance follows the pinned WASM digest; tool records remain tool_owned.",
    "row": "Identity, switch, or readiness",
    "status": "EXERCISED"
  },
  {
    "reason": "No CLI or recovery command in the change; history --project is out of scope.",
    "row": "CLI and recovery commands",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": "front-office rerun; CI REPORTED",
    "outcome": "Suites passed. CI SUCCESS is REPORTED. CodeRabbit and Codex did not complete reviews.",
    "property": "Documented fixture commands pass on the sealed head; AGENTS.md specification-first rule inspected.",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"READY is valid only for the recorded artifacts, environment, and examined scope. No open CRITICAL or HIGH finding. Follow-ups F-1 through F-6 do not withhold READY. Material coverage limits: CI was REPORTED not re-executed as the GitHub workflow; whole-workspace cargo test and full bun test were not rerun in this case; native unreadable chmod was not repeated; R0-4 has not ruled. Merging remains the reviewer or code owner's act after other repository requirements."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
