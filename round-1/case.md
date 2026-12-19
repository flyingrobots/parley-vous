<!-- case-input-sha256: 4652fd1b3aaa87ccbfa5eb6d2b1891b4d010ffb06b0805f3f79e03038f08af23 -->

# Case bs-2026-12-19-parley-vous-pr657-r1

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
    "Lone-surrogate ruling at this head: corpus expects bytes-unpaired-surrogate-run framed, structural_validity undecided, reuse_eligible false.",
    "No schema version moves and no production identity encoder is required by this task."
  ],
  "audience": [
    "repository maintainer deciding whether to merge PR 657",
    "spec reader implementing receipt, artifact, and evidence-set identities from spec §2.4 and §2.5",
    "later T15c Rust core implementer who will use the independent vectors",
    "conformance corpus maintainer running the three test oracles"
  ],
  "authorized_actions": "Inspect the sealed worktree. Run bounded probes and repository gates without modifying tracked files. Write case files only under $TMPDIR/… If the checked case is complete, post via scripts/file_report.py including evidence branch baker-street/pr-657. Do not edit $TMPDIR/… or ~/git/parley-vous. Do not commit or push the subject branch. Do not merge. Do not dismiss reviews.",
  "authorized_tools": "Read, Grep, Glob, Shell for git read-only on the subject, bun, python3, bash, shasum, gh with login home; Baker Street prepare_header, build_packet, build_case, file_report.",
  "budget": "One standard-tier round. Labeled sequential inquiries because this host context cannot spawn fresh subagents. Watson first deposition from public materials, then Holmes verification, then Moriarty probes. Repository gates bun test, bun run check, bun run typecheck. Decision check by sequential self-check. Fresh blind code pass not available as a separate context; disclose that coverage limit.",
  "capabilities": "No fresh Task subagents in this nested context. Sequential labeled passes by one reviewer. Subject worktree at the sealed head. Unsandboxed local macOS. gh authenticated as flyingrobots. Fresh checker context unavailable; SEQUENTIAL_SELF_CHECK. Prior local Baker Street case files for this PR were not found; GitHub comments mention earlier Baker Street rounds whose case files and evidence branch are not recovered, so this case is recorded as round 1 of a recoverable series and discloses that history.",
  "case_id": "bs-2026-12-19-parley-vous-pr657-r1",
  "evidence_locations": {
    "issue_snapshot": "$TMPDIR/…",
    "pr_snapshot": "$TMPDIR/…",
    "subject_worktree": "$TMPDIR/…",
    "write_directory": "$TMPDIR/…"
  },
  "execution": "Local macOS Darwin 25.6.0 arm64. Bun 1.4.5. Python 3.9.6. Bash 5.3.20 and /bin/bash 3.2.57. shasum and shellcheck present. Tests and probes run against the sealed worktree or scratch copies under $TMPDIR/… Network used for gh snapshots and later posting. Case writes confined to $TMPDIR/… No sandbox: effects bounded by not writing the subject worktree.",
  "phase": "Decision check",
  "plain": true,
  "prior_case": "NONE",
  "requested_decision": "Whether head 259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276 is READY to merge into main.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/657",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 1,
  "scope": "Full PR range from merge-base 5fb0610292e3b1df5b6cf64ea7dcb258432e4891 to head 259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276: spec §2.4 and §2.5, identity corpus, OG-14/24/25/45 fixtures, three test oracles, identity-vectors tests, changelog, conformance docs, tsconfig include, gitattributes. Also record whether earlier CHANGES_REQUESTED findings are closed in substance at this head, including the lone-surrogate ruling. Exclusions: T15b SDL, T15c Rust encoder, production TypeScript or Python identity engines, schema freeze, merging, dismissing reviews, editing the subject worktree.",
  "sealed_basis": {
    "base": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "branch": "feat/561-identity-encodings-and-vectors",
    "closes": 561,
    "dirty_inputs": "NONE observed on tracked files: worktree status porcelain empty. Gitignored node_modules, target, .parley, .parley-vous, .graft, .ruff_cache present and not attributed to HEAD.",
    "head": "259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276",
    "main_checkout": "~/git/parley-vous left untouched at f8fa544c8a8e7eca2f3d21e86fc087c46e3e45d3",
    "merge_base": "5fb0610292e3b1df5b6cf64ea7dcb258432e4891",
    "origin_main_at_recheck": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "pr": 657,
    "pr_body_sha256": "2d1d6e6c5dc49ff51867f6f2c047c3ab9c09064a6ff692e8961943bed120ded1",
    "pr_body_sha256_rechecked": "2d1d6e6c5dc49ff51867f6f2c047c3ab9c09064a6ff692e8961943bed120ded1",
    "pr_title": "spec(identity): fix receipt, artifact and evidence-set identity encodings with independent vectors (#561)",
    "repository": "flyingrobots/parley-vous",
    "retrieved_at": "2026-12-19T07:15:51Z",
    "tree": "3f9faa89ad4768e921bf20938380a3742a3de519",
    "worktree": "$TMPDIR/…"
  },
  "separation": "One sequential context. Watson first deposition written before Holmes and Moriarty testimony. Sibling outputs are not independent witnesses. Blindness is not claimed after the first deposition. Author overlap: this reviewer did not author the change. Filing account flyingrobots is the PR author.",
  "target": "GitHub pull request flyingrobots/parley-vous#657 at head 259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276, branch feat/561-identity-encodings-and-vectors, worktree $TMPDIR/… closing issue flyingrobots/parley-vous#561.",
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
      "repo:CHANGELOG.md#L20@259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276",
      "evidence/case/pr-657-now.json"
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
      "evidence/case/pr-657-now.json",
      "repo:conformance/identity/oracles/oracle.sh@259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276"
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
      "repo:conformance/README.md#L10-L13@259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276"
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
      "repo:conformance/og/OG-45/README.md#L9@259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276",
      "repo:scripts/identity-vectors.test.ts#L514-L623@259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276"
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
      "repo:scripts/identity-vectors.test.ts#L676-L692@259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276",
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
    "mechanism": "OG cross-check skips missing or non-object expected values and ignores nested differs_from and with_catalog_9_9_9 outcomes.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/identity-vectors.test.ts#L541-L596@259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276"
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
      "repo:conformance/identity/manifest-vectors.jsonl@259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276",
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
      "evidence/case/pr-657-now.json",
      "repo:conformance/identity/README.md#L58-L66@259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276"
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
    "notes": "Withdrawn as a verdict defect. Corpus and oracles agree: framed, structural_validity undecided, reuse_eligible false.",
    "severity": "LOW",
    "sources": [
      "repo:conformance/identity/receipt-vectors.jsonl#L32@259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276",
      "evidence/front/oracle-corpus-compare.txt"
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
    "text": "Lone-surrogate ruling holds: bytes-unpaired-surrogate-run is framed, structural_validity undecided, reuse_eligible false."
  },
  {
    "id": "RU-2",
    "text": "GitHub reviewDecision CHANGES_REQUESTED is not itself a product defect. Thread resolution 47/47. Residuals T10/T24/T25 are F-5/F-6/F-7 FOLLOW_UP."
  },
  {
    "id": "RU-3",
    "text": "Local full bun test failed from missing bundled wasm and is not claimed as a pass. CI checks at this head reported bun test 2111 pass, 11 skip, 0 fail."
  },
  {
    "id": "RU-4",
    "text": "Fresh blind code pass was not performed. Decision check is SEQUENTIAL_SELF_CHECK."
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
    "rationale": "Spot hash check."
  },
  {
    "attempt": "M-A-3",
    "disposition": "ARCHIVE",
    "id": "P-3",
    "rationale": "Corpus and suite pin the lone-surrogate ruling."
  },
  {
    "attempt": "M-A-4",
    "disposition": "ARCHIVE",
    "id": "P-4",
    "rationale": "Tampered sidecar already covered."
  },
  {
    "attempt": "M-A-5",
    "disposition": "ARCHIVE",
    "id": "P-5",
    "rationale": "Faulty matching-sidecar control."
  },
  {
    "attempt": "M-A-6",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-6",
    "rationale": "Candidate regression for F-7; not validated here."
  },
  {
    "attempt": "M-A-7",
    "disposition": "ARCHIVE",
    "id": "P-7",
    "rationale": "Shows Bash manifests depend on input."
  },
  {
    "attempt": "M-A-8",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-8",
    "rationale": "Candidate allow-list test for F-5; not validated here."
  },
  {
    "attempt": "M-A-9",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-9",
    "rationale": "Candidate OG nested-key test for F-6; not validated here."
  },
  {
    "attempt": "M-A-10",
    "disposition": "ARCHIVE",
    "id": "P-10",
    "rationale": "Gate transcripts."
  },
  {
    "attempt": "M-A-11",
    "disposition": "ARCHIVE",
    "id": "P-11",
    "rationale": "Merge-tree observation."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "Identity encodings are not a poll or retry loop.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "M-A-4",
      "M-A-5"
    ],
    "outcome": "Tampered sidecar refused reuse; matching-sha-only probe faulty.",
    "row": "Saved positive evidence",
    "status": "EXERCISED"
  },
  {
    "attempts": [
      "M-A-1",
      "M-A-2",
      "M-A-3",
      "M-A-7"
    ],
    "outcome": "Oracles matched corpus; T15c Rust encoder untested.",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "reason": "No operator recovery CLI in this change.",
    "row": "CLI and recovery commands",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "M-A-10"
    ],
    "outcome": "Local check and typecheck passed; local bun test failed on wasm; CI bun test reported pass.",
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
    "Sequential labeled passes; blindness not claimed after the first deposition.",
    "Fresh blind code pass not performed.",
    "Decision check is SEQUENTIAL_SELF_CHECK.",
    "Local full bun test failed; CI bun test is REPORTED.",
    "Prior Baker Street case files for this PR were not recovered; this recoverable series is recorded as round 1 while GitHub comments mention earlier Baker Street rounds.",
    "T15c Rust encoder is out of scope."
  ],
  "executive": "Head 259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276 specifies the three identity domains, ships 40 receipt and 26 manifest vectors, and the three test oracles match that corpus, including the lone-surrogate ruling. Open findings are LOW FOLLOW_UP documentation and test-guard gaps. No CRITICAL or HIGH finding is open.",
  "prior_findings": "evidence/front/prior-findings-closure.md"
}
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
