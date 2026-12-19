<!-- case-input-sha256: cfdfc89c7e79971ea01e28a3a371af8d8096eafcec0b32a8fecb591468c8b5dd -->

# Case bs-2026-12-19-parley-vous-pr657-r3-9c1ff385

Decision: CHANGES_REQUIRED.

## Case header

```json
{
  "acceptance_criteria": [
    "Spec framing: a line the reader cannot decide is undecided, never not framed",
    "Spec section 1.3: every line must carry a non-empty string event",
    "Spec section 4.5: partial means the reader did not fully check; a coverage gap must not override partial",
    "Spec section 2.5 and contracts Table 3: missing or unreadable sidecar is unavailable; digest or bytes mismatch is invalid; a resolved sidecar does not enter the manifest; sidecar resolution is independent of reuse and scoped to the named receipt",
    "A file-backed receipt entry must use the live framing identity, not a stored commitment, when live framing fails",
    "T15a Bash oracle may use only printf, shasum, and Bash builtins, and must be Bash 3.2+",
    "The default test must not require /bin/bash to be 3.2; PARLEY_VOUS_REQUIRE_BASH32=1 is the macOS assertion",
    "No unresolved CRITICAL or HIGH finding; required repairs closed"
  ],
  "audience": [
    "coordinator",
    "pull request reviewer",
    "code owner"
  ],
  "author_overlap": "Filing account flyingrobots is the pull request author. Formal APPROVE or REQUEST_CHANGES may be refused.",
  "authorized_actions": "review, post-pr, plain",
  "authorized_tools": "git read, gh, bun test identity-vectors, python3, bash oracles",
  "budget": "One examination of the sealed head. Round 3 exceeds default budget 2 because the prior filed case had no open CRITICAL or HIGH finding and the coordinator requested this examination.",
  "capabilities": "Fresh contexts unavailable: this worker is a subagent. Separate scratch space available. Bounded local execution available. Remote GitHub operations available.",
  "case_id": "bs-2026-12-19-parley-vous-pr657-r3-9c1ff385",
  "dirty_untracked_inputs": "NONE",
  "evidence_locations": {
    "subject_worktree": "$TMPDIR/…",
    "write_directory": "$TMPDIR/…"
  },
  "exclusions": [
    "Production Rust identity encoder (T15c)",
    "Docker generate, wasm rebuild, cargo compile",
    "Local full bun test, bun run check, and bun run typecheck",
    "Merge, push of the PR branch, dismissal of reviews"
  ],
  "execution": "Local macOS. Tests and probes ran in scratch space. Subject worktree read-only. Disk about 28 GiB; no Docker, wasm rebuild, or large compile. No sandbox.",
  "phase": "Decision check",
  "plain": true,
  "prior_case": {
    "case_id": "bs-2026-12-19-parley-vous-pr657-r2",
    "reviewed_head": "30293426c3f45ed3b59fa49619c1c5886675fa7f"
  },
  "requested_decision": "Whether head 9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6 is ready to merge",
  "review_basis": {
    "from_head": "30293426c3f45ed3b59fa49619c1c5886675fa7f",
    "method": "DELTA_ANCESTOR",
    "to_head": "9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6"
  },
  "review_series": "github:flyingrobots/parley-vous/pull/657",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 3,
  "round_budget": 2,
  "scope": "DELTA_ANCESTOR from 30293426c3f45ed3b59fa49619c1c5886675fa7f to 9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6. Recheck every prior finding not withdrawn. Examine repair commits 53c7729a, 1b33d60f, e3976fa0 and 9c1ff385. Verify the five named CodeRabbit items and the remaining TypeScript and Python sidecar fallback.",
  "sealed_basis": {
    "bakerstreetrc": "absent",
    "base": "b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb",
    "dirty_inputs": "NONE: git status --porcelain empty at seal and after probes",
    "head": "9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6",
    "merge_base": "9f345ceea1267f71fc5918ce0f306a2a01fb4bb4",
    "pr_base": "9f345ceea1267f71fc5918ce0f306a2a01fb4bb4",
    "pr_body_sha256": "2d1d6e6c5dc49ff51867f6f2c047c3ab9c09064a6ff692e8961943bed120ded1",
    "pr_title": "spec(identity): fix receipt, artifact and evidence-set identity encodings with independent vectors (#561)"
  },
  "separation": "Sequential labeled passes in one worker. Watson first is not blind. Fresh blind code pass not performed.",
  "stop_condition": "READY only if no unresolved acceptance obligation remains in examined scope",
  "target": "GitHub pull request flyingrobots/parley-vous#657 at head 9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6, branch feat/561-identity-encodings-and-vectors, worktree $TMPDIR/… closing issue flyingrobots/parley-vous#561.",
  "tier": "standard",
  "tier_reason": "Identity, persistence of evidence commitments, compatibility of framing and sidecar resolution, and a merge decision",
  "timestamp": "2026-12-19T09:38:52Z",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 1
- MODERATE: 0
- LOW: 10
- INFORMATIONAL: 0
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-10"
]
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
    "mechanism": "Changelog and PR body still inventory 39 receipt vectors while the corpus and identity README hold 40.",
    "severity": "LOW",
    "sources": [
      "repo:CHANGELOG.md#L20@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6",
      "repo:conformance/identity/README.md#L10@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "PR body still names cat among Bash oracle commands after oracle.sh stopped using cat.",
    "severity": "LOW",
    "sources": [
      "evidence/github/pr-body.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "mechanism": "conformance/README.md still says every case-file value is a string or a boolean after adding identity vectors that carry other JSON types.",
    "severity": "LOW",
    "sources": [
      "repo:conformance/README.md#L10-L12@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "mechanism": "OG-14/24/25/45 READMEs claim the identity test cross-checks every expectation against the corpus and all three oracles; that test compares OG expected objects to corpus rows and does not invoke the oracles.",
    "severity": "LOW",
    "sources": [
      "repo:conformance/og/OG-14/README.md#L9@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-5",
    "mechanism": "The Bash command test is a blacklist and does not invoke Bash 3.2, so the issue 561 command and compatibility constraints are incompletely guarded.",
    "notes": "Repaired at this head. The guard is a permitted-command check. The default suite runs /bin/bash without requiring version 3.2. PARLEY_VOUS_REQUIRE_BASH32=1 is the macOS assertion. Local identity suite passed, including the Bash 3.2 receipts and manifests test.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/identity-vectors.test.ts#L586-L594@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6",
      "repo:scripts/identity-vectors.test.ts#L1973-L1987@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-6",
    "mechanism": "OG cross-check still ignores nested differs_from and with_catalog_9_9_9 outcomes.",
    "notes": "Repaired for present nested values. Residual omission of a whole collection is F-11.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/identity-vectors.test.ts#L1893-L1925@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6",
      "repo:scripts/identity-vectors.test.ts#L1989-L2023@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-7",
    "mechanism": "OG-14 manifest vector supplies defect code invalid; oracles encode that input rather than deriving the code from sidecar assessment.",
    "notes": "Repaired. A missing sidecar now emits unavailable on all three oracles.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/identity-vectors.test.ts#L2254-L2268@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "mechanism": "PR body does not name oracle authors or hold current three-way GREEN output; the identity README names authors and the identity suite runs all three oracles.",
    "severity": "LOW",
    "sources": [
      "evidence/github/pr-body.txt",
      "repo:conformance/identity/README.md#L58-L63@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-9",
    "mechanism": "First-read concern that the unpaired-surrogate default verdict was unpinned as a product defect.",
    "notes": "Remains withdrawn. The maintained identity suite, which includes the corpus comparison, passed at this head.",
    "severity": "LOW",
    "sources": [
      "repo:conformance/identity/receipt-vectors.jsonl@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-10",
    "mechanism": "TypeScript and Python skip a sidecar defect when that (source, receipt_unit) was not file-observed and some other named receipt resolved. TypeScript also skips an unusable-path refusal in that condition. Bash keeps the defect and refuses the missing path. Spec section 2.5 scopes a failed sidecar to the naming receipt and requires no manifest when a path is unusable.",
    "severity": "HIGH",
    "sources": [
      "repo:conformance/identity/oracles/oracle.ts#L1600-L1605@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6",
      "repo:conformance/identity/oracles/oracle.py#L1710-L1712@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6",
      "repo:conformance/identity/oracles/oracle.sh#L3264-L3273@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6",
      "probes/sidecar-fallback/summary.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-11",
    "mechanism": "crossCheckOgFixtures iterates receipt_vectors and manifest_vectors only when those members are arrays, so omitting a whole collection still lets the OG cross-check pass.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/identity-vectors.test.ts#L1863-L1867@9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "id": "RU-1",
    "text": "The five named CodeRabbit items: 1, 3, 4 and 5 are closed at this head. Item 2 is closed for reuse independence and for two file-backed receipts, and remains open for an unobserved coordinate beside a resolved sidecar."
  },
  {
    "id": "RU-2",
    "text": "The remaining TypeScript and Python fallback can hide a sidecar defect the review required to stay visible. It does hide that defect in the executed probe."
  },
  {
    "id": "RU-3",
    "text": "F-5, F-6 and F-7 from the prior READY case are repaired. F-1, F-2, F-3, F-4 and F-8 remain LOW follow-ups. F-9 remains withdrawn."
  },
  {
    "id": "RU-4",
    "text": "An unfiled local examination of 1b33d60f recorded HIGH findings that this head repairs in the executed cases: two-file live digests, resolved sidecar independent of reuse, stored hex on unframed files, Bash 3.2 gate, and Python undecided after a later blank line."
  },
  {
    "id": "RU-5",
    "text": "Fresh blind code pass was not performed. Decision check is SEQUENTIAL_SELF_CHECK. GitHub reviewDecision is not itself a product defect."
  }
]
```

## Path to READY

```json
[
  "F-10"
]
```

## Batched follow-ups

```json
[
  "F-1",
  "F-2",
  "F-3",
  "F-4",
  "F-8",
  "F-11"
]
```

## Probe triage

```json
[
  {
    "attempt": "M-A-1",
    "disposition": "ARCHIVE",
    "id": "P-1",
    "rationale": "Two file-backed receipts kept the missing defect. Investigative control."
  },
  {
    "attempt": "M-A-2",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-2",
    "rationale": "The unobserved sidecar defect beside a resolved sidecar should become a maintained three-oracle regression."
  },
  {
    "attempt": "M-A-3",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-3",
    "rationale": "The unobserved missing path beside a resolved sidecar should become a maintained refusal regression."
  },
  {
    "attempt": "M-A-4",
    "disposition": "ARCHIVE",
    "id": "P-4",
    "rationale": "Undecided-then-blank is investigative evidence beside the maintained undecided framing test."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "Identity oracles are batch corpus evaluators.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "M-A-1",
      "M-A-2"
    ],
    "outcome": "A resolved sidecar stays out of the manifest on the two-file-backed control. An unobserved coordinate is treated as resolved by TypeScript and Python when another sidecar resolved.",
    "row": "Saved positive evidence",
    "status": "EXERCISED"
  },
  {
    "attempts": [
      "M-A-2",
      "M-A-3",
      "M-A-4",
      "M-A-5"
    ],
    "outcome": "Live framing failure refuses the stored hex in the maintained test. Fallback hide confirmed. Undecided and empty-event probes agreed across oracles.",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "reason": "Test oracles, not a production CLI.",
    "row": "CLI and recovery commands",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "M-A-6"
    ],
    "outcome": "Local identity suite passed. CI checks including identity-bash32 succeeded. Full local bun test, check and typecheck not run this round.",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
{
  "coverage_limits": [
    "DELTA_ANCESTOR: unchanged identity files were inspected as contracts, callers, prior-finding locations, and corpus, not as a full re-audit.",
    "Fresh blind code pass not performed.",
    "Local full bun test, bun run check, and bun run typecheck not run this round because free disk is below the 50 GiB floor.",
    "T15c and production identity engines are out of scope.",
    "Non-string event was not executed."
  ],
  "executive": "Head 9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6 is not ready. Four of the five named CodeRabbit items are closed. Sidecar membership is still not fully scoped to the named receipt: TypeScript and Python drop an unobserved sidecar defect when another sidecar resolved. That fallback hid a defect the review required to stay visible.",
  "repairs": [
    "R-10: Omit a sidecar defect only when that exact coordinate resolved. Do not treat an unobserved coordinate as resolved because another sidecar resolved. Refuse an unusable path in that case. Add a three-oracle regression."
  ]
}
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
