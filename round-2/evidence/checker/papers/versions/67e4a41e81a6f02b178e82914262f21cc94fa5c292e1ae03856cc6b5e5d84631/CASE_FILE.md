<!-- case-input-sha256: 67e4a41e81a6f02b178e82914262f21cc94fa5c292e1ae03856cc6b5e5d84631 -->

# Case baker-street-pr679-r2

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue 466 acceptance, treated as data: a mixed-defect fixture names the runs with unrepresentable numbers without attributing that defect to unrelated held-back runs.",
    "The number warning names only the runs whose lines hold a number this reader cannot represent exactly. A run held back only because a line is beyond the reader limit is not named in that warning.",
    "Ordinary behavior elsewhere is preserved.",
    "A check must observe the reported behavior; a witness must distinguish the expected outcome.",
    "The TypeScript package pin, if changed, must name the Linux CI Wasm core built for this change, not a local macOS build.",
    "Repository instructions in Agents.md at the sealed head apply, including changelog recording of verified behavior changes and the rule that libraries do not define the protocol."
  ],
  "audience": [
    "repository owner deciding whether the pull request may proceed",
    "reader consumers who interpret read.number_unrepresentable and read.beyond_reader_limit warnings",
    "maintainers of the TypeScript package pin packages/parley-vous/core/identity.json"
  ],
  "author_overlap": "NONE",
  "authorized_actions": [
    "inspect",
    "bounded probes in scratch",
    "write the case under $TMPDIR/…",
    "file evidence on baker-street/pr-679",
    "update the existing Baker Street case comment on pull request 679 in place",
    "submit one formal review if GitHub allows it"
  ],
  "authorized_tools": [
    "git",
    "gh",
    "bun",
    "cargo 1.100.1",
    "python3.12"
  ],
  "budget": "Round 2 of 2. Stop when the scoped merge-consideration decision is supported or remaining obligations are recorded as coverage limits.",
  "capabilities": {
    "bounded_execution": "host shell",
    "continuation": "Watson recall resumed the first-deposition context",
    "fresh_contexts": "Task tool present; initial inquiries and the blind pass ran in fresh contexts",
    "remote_operations": "gh authenticated as flyingrobots",
    "separate_worktrees": "scratch copies used; subject worktree read-only"
  },
  "case_id": "baker-street-pr679-r2",
  "evidence_locations": {
    "case": "$TMPDIR/…",
    "subject": "$TMPDIR/…"
  },
  "exclusions": [
    "Merge, push, branch edits, issue closure",
    "Repair implementation",
    "Other open pull requests except as merge-conflict context",
    "A local macOS Wasm rebuild as the pin oracle"
  ],
  "execution": "Scratch probes outside the worktree; candidate left clean; GitHub reads and authorized filing. Pin oracle is the Linux CI artifact.",
  "material_change": "The heads are identical. The prior examination recorded SEQUENTIAL_SELF_CHECK and did not perform a fresh blind pass. This round is the fresh-context examination.",
  "phase": "draft for decision check",
  "plain": true,
  "preference_file": "ABSENT: no .bakerstreetrc at $TMPDIR/…",
  "prepare_header": "python3.12 -m scripts.prepare_header --repository $TMPDIR/… --header $TMPDIR/… --case-root $TMPDIR/…",
  "prior_case": {
    "case_id": "baker-street-pr679-r1",
    "reviewed_head": "44474dc5d40273a83ff104c4f7803124400628a2"
  },
  "requested_decision": "Whether pull request 679 at the sealed head may be treated as READY for merge consideration under the repository merge gate, or whether CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED applies. This case does not merge.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/679",
  "reviewer_basis": "FRESH_AGENT",
  "round": 2,
  "round_budget": 2,
  "scope": "Pull request 679 against origin/main at the sealed base: warning run lists, mixed fixture, docs and changelogs, Wasm pin, and callers of those warnings.",
  "sealed_basis": {
    "base": "8cb135f478d43d732103760c77714a400ac5fa15",
    "dirty": "NONE: porcelain empty at seal and after inquiries",
    "head": "44474dc5d40273a83ff104c4f7803124400628a2",
    "merge_base": "8cb135f478d43d732103760c77714a400ac5fa15",
    "repository": "flyingrobots/parley-vous",
    "tree": "f94128368897bba32a98aa7ed9509584c294cceb",
    "untracked_reviewed": "gitignored packages/parley-vous/core/parley-vous.wasm is present on disk; pin oracle was the Linux CI artifact, not that local file",
    "worktree": "$TMPDIR/…"
  },
  "separation": "Holmes, Watson first deposition, Moriarty, and the combined blind pass ran in distinct Task contexts. Sibling isolation was by instruction. Front office later read the prior case only after the blind pass was frozen.",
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
    "decision_relevance": "Does not fail the mixed-fixture acceptance. The numbers paragraph and changelogs state the corrected contract. Warning payloads on the exercised mixtures were correct.",
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "mechanism": "The living surface tables still describe UNREPRESENTABLE_WARNING as the warning reported for the runs a load held a line back from, while heldBackRuns still includes depth-held runs and the number warning now names only number-held runs.",
    "origin": "EXPOSED",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-read/README.md#L47@44474dc5d40273a83ff104c4f7803124400628a2",
      "repo:packages/parley-vous/README.md#L1617@44474dc5d40273a83ff104c4f7803124400628a2",
      "repo:docs/topics/parley-read/README.md#L303@44474dc5d40273a83ff104c4f7803124400628a2"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Changelog and core-digest.md already name the depth warning's runs. Not the issue 466 mixed-fixture bar.",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "The living depth section says a query warns read.beyond_reader_limit without saying which runs that warning names, after this change narrowed that run list.",
    "origin": "PRE_EXISTING",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-read/README.md#L238@44474dc5d40273a83ff104c4f7803124400628a2",
      "repo:docs/topics/parley-read/core-digest.md#L67@44474dc5d40273a83ff104c4f7803124400628a2"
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
    "proposition": "On base 8cb135f478d43d732103760c77714a400ac5fa15 with the base Wasm pin, the same mixed load named both runs in both warnings, and the maintained mixed test failed."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "id": "C-3",
    "proposition": "The package pin coreSha256 847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f is the SHA-256 of the Linux CI parley-vous-core-wasm artifact from run 50478166605 at the sealed head."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "EXECUTED"
    ],
    "id": "C-4",
    "proposition": "Issue 466 mixed-fixture acceptance is met on the sealed head."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "EXECUTED"
    ],
    "id": "C-5",
    "proposition": "Ordinary number-only, depth-only, exact, and focused exact/depth suites held on the exercised paths."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "id": "C-6",
    "proposition": "TypeScript queryReceipts loads the identity-checked Wasm JavaScript profile, so the core warning change is the path the mixed test observes."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE"
    ],
    "id": "C-7",
    "proposition": "Both changelogs record the warning-attribution change under Unreleased."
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
    "contract": "issue 466 mixed-defect acceptance",
    "disposition": "PROMOTE",
    "id": "P-1",
    "originating": "maintained mixed test; Holmes H-A-1/H-A-2; Moriarty M-A-4; blind pass M-A-3/M-A-4",
    "rationale": "The maintained test already expresses the contract. Base core failed with the extra depth run; head passed. Setup failures were distinguished from that RED.",
    "validation": "VALIDATED as a maintained test that distinguished base from head on saved logs. Mutation of respond.rs in a fair copy was not run."
  },
  {
    "contract": "nearby attribution mixtures",
    "disposition": "ARCHIVE",
    "id": "P-2",
    "originating": "independent mixed and related warning probes",
    "rationale": "Investigative corroboration. The maintained mixed fixture already covers the acceptance witness.",
    "validation": "PROPOSED as archive only"
  },
  {
    "contract": "pin equals Linux CI artifact; loader refuses mismatch",
    "disposition": "ARCHIVE",
    "id": "P-3",
    "originating": "identity and loader probes",
    "rationale": "One-time identity check for this head. Maintained loader tests already exist.",
    "validation": "PROPOSED as archive only"
  },
  {
    "contract": "mixed witness distinguishes extra runs",
    "disposition": "ARCHIVE",
    "id": "P-4",
    "originating": "matcher-oracle checks",
    "rationale": "Matcher behavior is not a product test.",
    "validation": "PROPOSED as archive only"
  },
  {
    "contract": "ordinary behavior elsewhere",
    "disposition": "ARCHIVE",
    "id": "P-5",
    "originating": "ordinary suite and native held-back reruns",
    "rationale": "Reruns of maintained suites, not new probes to graduate.",
    "validation": "PROPOSED as archive only"
  },
  {
    "contract": "none; setup only",
    "disposition": "ARCHIVE",
    "id": "P-6",
    "originating": "failed setup probes",
    "rationale": "Failed imports are not diagnostic RED.",
    "validation": "ARCHIVE with correction"
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "No polling or retry loop in the changed warning or pin path.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No saved warning receipt is reused as a later verdict. Historical receipts keep old text.",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "asserted_property": "Loader accepts only a completed digest match; pin equals Linux CI artifact of the sealed head.",
    "attempts": [
      "blind pass M-A-1",
      "Holmes H-A-7",
      "Moriarty M-A-2"
    ],
    "outcome": "NOT_REPRODUCED as a pin defect",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED",
    "untested": "Packed published tarball"
  },
  {
    "attempts": [
      "Holmes H-A-6",
      "Moriarty M-A-7"
    ],
    "reason": "Native CLI query process was not executed. Native exact profile does not emit the number warning. Native held-back cargo tests passed.",
    "row": "CLI and recovery commands",
    "status": "NOT_EXERCISED"
  },
  {
    "asserted_property": "Behavior change is recorded; libraries consume the core rather than defining the protocol.",
    "attempts": [
      "focused exact/depth suites",
      "changelog and living-reference inspection",
      "REPORTED CI"
    ],
    "outcome": "Changelogs updated; leftover table wording is F-1 FOLLOW_UP",
    "row": "Repository conventions",
    "status": "EXERCISED",
    "untested": "Full local bun test, bun run check, and cargo workspace were not re-run; CI success is REPORTED"
  }
]
```

## Notes

```json
"READY is for merge consideration of this pull request's examined contract on the sealed head. Merge authorization remains with the repository owner. Fresh blind pass ran in a fresh context and was frozen before prior findings were read. Initial Holmes, Watson, and Moriarty inquiries also ran in fresh contexts. Checker is commissioned as a fresh agent. Coverage limits: full local repository gate not re-run; CI success is REPORTED; native CLI query process not executed; packed tarball not opened; escaped number-warning run spellings not required by issue 466. F-1 and F-2 are open LOW follow-ups and do not withhold READY. Valid only for the recorded artifacts, environment, and examined scope."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
