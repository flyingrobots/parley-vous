<!-- case-input-sha256: 727f824e8723a4e67e87e98dbb09e2c0a59d39be0ae2d39c22c68984332be59d -->

# Case bs-2026-12-19-parley-vous-pr657-r2

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue 561: spec/parley-vous-v0.3.md states the receipt-bytes/1 framing grammar with contracts Table 7a, the three identity domains, and the canonical manifest encoding with membership rules, with no rule left to an implementation.",
    "Issue 561: conformance/identity/ holds the required hand-written vectors, including manifest-string, membership, sidecar, unusable path, unopened inventory, OG-45 Table 7a, repeated grammar-read members, byte-level stress inputs, M2 catalog independence, and rebuilt V3 to V5.",
    "Issue 561: three independent test oracles each build manifest bytes themselves and produce every value: Bash using only printf and shasum, TypeScript, and Python. They are test constructions, not production code.",
    "Issue 561: three test runs at one commit, one for each oracle, and the PR names the author of each oracle.",
    "Repository hard rule: libraries do not define the protocol. The spec is the product.",
    "Evidence fidelity: a construction that cannot decide a byte-level input reports that, never not framed or invalid.",
    "Lone-surrogate ruling at this head: corpus expects bytes-unpaired-surrogate-run framed, structural_validity undecided, reuse_eligible false, unless this head changed that expectation.",
    "No schema version moves and no production identity encoder is required by this task.",
    "A merge from main or remaining behind current main must not change an identity encoding, vector expectation, or oracle verdict without a recorded contract change."
  ],
  "audience": [
    "repository maintainer deciding whether to merge PR 657",
    "spec reader implementing receipt, artifact, and evidence-set identities from spec §2.4 and §2.5",
    "later T15c Rust core implementer who will use the independent vectors",
    "conformance corpus maintainer running the three test oracles"
  ],
  "authorized_actions": "Inspect the sealed worktree by reading only. Run bounded probes in scratch copies. Write case files only under $TMPDIR/… If the checked case is complete, post via scripts/file_report.py including evidence branch baker-street/pr-657. Do not edit $TMPDIR/… Do not commit product code. Do not merge. Do not dismiss reviews.",
  "authorized_tools": "Read, Grep, Glob, Shell for git read-only on the subject, bun, python3, bash, shasum, gh with login home; Baker Street prepare_header, build_packet, build_case, file_report.",
  "budget": "One standard-tier delta round. Labeled sequential inquiries because this host context cannot spawn fresh subagents. Watson first, then Holmes, then Moriarty. Identity suite and targeted source rechecks at the sealed head. Decision check by sequential self-check. Fresh blind code pass not available as a separate context.",
  "capabilities": "No fresh Task subagents in this nested context. Sequential labeled passes by one reviewer. Subject worktree readable at the sealed head. Unsandboxed local macOS. gh authenticated as flyingrobots. Fresh checker context unavailable; SEQUENTIAL_SELF_CHECK.",
  "case_id": "bs-2026-12-19-parley-vous-pr657-r2",
  "evidence_locations": {
    "github_snapshots": "$TMPDIR/…",
    "prior_case": "$TMPDIR/…",
    "subject_worktree": "$TMPDIR/…",
    "write_directory": "$TMPDIR/…"
  },
  "execution": "Local macOS Darwin 25.6.0 arm64. Tests and probes run in scratch copies under $TMPDIR/… not in the subject worktree. Network used for gh snapshots and later posting. No sandbox: effects bounded by not writing the subject worktree.",
  "phase": "Decision check",
  "plain": true,
  "prior_case": {
    "case_id": "bs-2026-12-19-parley-vous-pr657-r1",
    "reviewed_head": "259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276"
  },
  "requested_decision": "Whether head 30293426c3f45ed3b59fa49619c1c5886675fa7f is READY to merge, including whether merging older main or remaining behind current main 0507d440ae680ef42aba9169544f0288f15a2a97 changes any identity claim, and whether earlier CodeRabbit CHANGES_REQUESTED findings remain closed.",
  "review_basis": {
    "from_head": "259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276",
    "method": "DELTA_ANCESTOR",
    "to_head": "30293426c3f45ed3b59fa49619c1c5886675fa7f"
  },
  "review_series": "github:flyingrobots/parley-vous/pull/657",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 2,
  "scope": "Delta from prior reviewed head 259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276 to sealed head 30293426c3f45ed3b59fa49619c1c5886675fa7f: merge of origin/main then at 9f345ceea1267f71fc5918ce0f306a2a01fb4bb4, CHANGELOG conflict resolution keeping both Unreleased entries. Also inspect current main 0507d440ae680ef42aba9169544f0288f15a2a97 for identity-claim interaction. Recheck every prior finding not withdrawn, the lone-surrogate corpus expectation, and each earlier CodeRabbit CHANGES_REQUESTED finding from reviews 6421053035, 6421057775 and 6421374807. Exclusions: T15b SDL, T15c Rust encoder, production TypeScript or Python identity engines, schema freeze, merging, dismissing reviews, editing the subject worktree.",
  "sealed_basis": {
    "bakerstreetrc": "absent",
    "branch": "feat/561-identity-encodings-and-vectors",
    "closes": 561,
    "dirty_inputs": "NONE observed: worktree status porcelain empty.",
    "head": "30293426c3f45ed3b59fa49619c1c5886675fa7f",
    "merge_base_with_pr_base": "9f345ceea1267f71fc5918ce0f306a2a01fb4bb4",
    "origin_main_at_examination": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "parents": [
      "259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276",
      "9f345ceea1267f71fc5918ce0f306a2a01fb4bb4"
    ],
    "pr": 657,
    "pr_base_at_examination": "9f345ceea1267f71fc5918ce0f306a2a01fb4bb4",
    "pr_body_sha256": "2d1d6e6c5dc49ff51867f6f2c047c3ab9c09064a6ff692e8961943bed120ded1",
    "pr_title": "spec(identity): fix receipt, artifact and evidence-set identity encodings with independent vectors (#561)",
    "prior_reviewed_head": "259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276",
    "repository": "flyingrobots/parley-vous",
    "retrieved_at": "2026-12-19T07:51:01Z",
    "tree": "4bf409a9e3ec61ce475278229bffd07d6a984e67",
    "worktree": "$TMPDIR/…"
  },
  "separation": "One sequential context. Prior case, CodeRabbit reviews and merge facts were already seen before the first deposition; blindness is not claimed. Sibling outputs are not independent witnesses. Author overlap: this reviewer did not author the change. Filing account flyingrobots is the PR author.",
  "target": "GitHub pull request flyingrobots/parley-vous#657 at head 30293426c3f45ed3b59fa49619c1c5886675fa7f, branch feat/561-identity-encodings-and-vectors, worktree $TMPDIR/… closing issue flyingrobots/parley-vous#561.",
  "tier": "standard",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 0
- LOW: 9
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
    "mechanism": "Changelog and PR body still inventory 39 receipt vectors while the corpus and identity README hold 40.",
    "severity": "LOW",
    "sources": [
      "repo:CHANGELOG.md#L20@30293426c3f45ed3b59fa49619c1c5886675fa7f",
      "evidence/github/pr-657.json"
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
      "evidence/github/pr-657.json",
      "repo:conformance/identity/oracles/oracle.sh@30293426c3f45ed3b59fa49619c1c5886675fa7f"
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
      "repo:conformance/README.md#L10-L13@30293426c3f45ed3b59fa49619c1c5886675fa7f"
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
      "repo:conformance/og/OG-14/README.md#L9@30293426c3f45ed3b59fa49619c1c5886675fa7f",
      "repo:scripts/identity-vectors.test.ts#L514-L623@30293426c3f45ed3b59fa49619c1c5886675fa7f"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "mechanism": "The Bash command test is a blacklist and does not invoke Bash 3.2, so the issue 561 command and compatibility constraints are incompletely guarded.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/identity-vectors.test.ts#L676-L692@30293426c3f45ed3b59fa49619c1c5886675fa7f",
      "evidence/moriarty/oracle-bash32-receipts.jsonl"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "mechanism": "OG cross-check still ignores nested differs_from and with_catalog_9_9_9 outcomes.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/identity-vectors.test.ts#L541-L596@30293426c3f45ed3b59fa49619c1c5886675fa7f",
      "repo:conformance/og/OG-45/vectors.json@30293426c3f45ed3b59fa49619c1c5886675fa7f"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "mechanism": "OG-14 manifest vector supplies defect code invalid; oracles encode that input rather than deriving the code from sidecar assessment.",
    "severity": "LOW",
    "sources": [
      "repo:conformance/identity/manifest-vectors.jsonl#L26@30293426c3f45ed3b59fa49619c1c5886675fa7f",
      "evidence/moriarty/og14-manifest-code-change.txt"
    ],
    "status": "CONFIRMED"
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
      "evidence/github/pr-657.json",
      "repo:conformance/identity/README.md#L58-L66@30293426c3f45ed3b59fa49619c1c5886675fa7f"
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
    "notes": "Withdrawn as a verdict defect. Corpus and oracles agree: framed, structural_validity undecided, reuse_eligible false. Head 30293426 did not change that expectation.",
    "severity": "LOW",
    "sources": [
      "repo:conformance/identity/receipt-vectors.jsonl#L32@30293426c3f45ed3b59fa49619c1c5886675fa7f",
      "evidence/moriarty/oracle-corpus-compare.txt"
    ],
    "status": "WITHDRAWN"
  }
]
```

## Rulings

```json
[
  {
    "id": "RU-1",
    "text": "Lone-surrogate ruling holds: bytes-unpaired-surrogate-run is framed, structural_validity undecided, reuse_eligible false. The current head did not change that expectation."
  },
  {
    "id": "RU-2",
    "text": "GitHub reviewDecision CHANGES_REQUESTED is not itself a product defect. Thread resolution 47/47. Residuals T10/T24/T25/T44 are F-5/F-6/F-7 FOLLOW_UP. Earlier named identity, reuse and framing defects remain closed in substance at 30293426."
  },
  {
    "id": "RU-3",
    "text": "Merging main at 9f345cee, and remaining behind current main 0507d440, does not change an identity encoding, vector expectation, or oracle verdict on the evidence examined."
  },
  {
    "id": "RU-4",
    "text": "Fresh blind code pass was not performed. Decision check is SEQUENTIAL_SELF_CHECK."
  },
  {
    "id": "RU-5",
    "text": "Cargo CI was still pending at the last snapshot. Identity suite, check and typecheck passed in scratch. Local full bun test was not run."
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
  "F-6",
  "F-7",
  "F-8"
]
```

## Probe triage

```json
[
  {
    "attempt": "M-A-1",
    "disposition": "ARCHIVE",
    "id": "P-1",
    "rationale": "Maintained identity suite already compares oracles to corpus."
  },
  {
    "attempt": "M-A-2",
    "disposition": "ARCHIVE",
    "id": "P-2",
    "rationale": "Corpus and suite pin the lone-surrogate ruling."
  },
  {
    "attempt": "M-A-3",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-3",
    "rationale": "Candidate regression for F-7; not validated here."
  },
  {
    "attempt": "M-A-4",
    "disposition": "ARCHIVE",
    "id": "P-4",
    "rationale": "Byte-preserving checkout already guarded by gitattributes and identity suite."
  },
  {
    "attempt": "M-A-5",
    "disposition": "ARCHIVE",
    "id": "P-5",
    "rationale": "Locale probe."
  },
  {
    "attempt": "M-A-6",
    "disposition": "ARCHIVE",
    "id": "P-6",
    "rationale": "Slashless path probe."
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
      "M-A-3",
      "M-A-8"
    ],
    "outcome": "Tampered sidecar fixture present; F-7 probe shows manifest mode encodes supplied defect codes.",
    "row": "Saved positive evidence",
    "status": "EXERCISED"
  },
  {
    "attempts": [
      "M-A-1",
      "M-A-2",
      "M-A-8"
    ],
    "outcome": "Oracles matched corpus at this head. T15c Rust encoder untested.",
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
      "M-A-8"
    ],
    "outcome": "Scratch check and typecheck passed; identity suite passed; cargo CI pending; full bun test not run.",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
{
  "batched_follow_ups": [
    "F-1",
    "F-2",
    "F-3",
    "F-4",
    "F-5",
    "F-6",
    "F-7",
    "F-8"
  ],
  "coverage_limits": [
    "Sequential labeled passes; blindness not claimed.",
    "Fresh blind code pass not performed.",
    "Decision check is SEQUENTIAL_SELF_CHECK.",
    "Delta basis: identity files unchanged from 259fd6c2; merged main product behaviour was examined only for identity-claim interaction.",
    "Full local bun test not run. Cargo CI pending at last snapshot.",
    "T15c Rust encoder is out of scope."
  ],
  "executive": "Head 30293426c3f45ed3b59fa49619c1c5886675fa7f keeps the identity contract of 259fd6c2. Merging older main and remaining behind current main 0507d440 do not change an identity claim. Open findings remain LOW FOLLOW_UP. Earlier CodeRabbit product defects remain closed in substance.",
  "not_reexamined": [
    "Full product review of merged PRs 658, 659 and 661.",
    "OG-58 corpus correctness on current main, except that those files do not touch identity encodings.",
    "T15b and T15c.",
    "Every historical CodeRabbit probe, beyond identity-suite coverage, targeted rechecks, and unchanged identity files."
  ],
  "prior_findings": "evidence/front/prior-findings-closure.md"
}
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
