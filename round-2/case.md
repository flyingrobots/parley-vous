<!-- case-input-sha256: 369b811dfe7f39dfb54093d8c8c3a5eb18ee3a6d8cd741b04f514f0d4855a394 -->

# Case baker-street-pr-664-round-2

Decision: CHANGES_REQUIRED.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue 217: packed install, build, run, and doctor-conforming artifacts",
    "Spec section 3.2: document where arguments are checked",
    "Spec sections 2.2 and 5: inv and resolved interpretation must match the actual call",
    "Repository gate: bun test, bun run check and bun run typecheck"
  ],
  "audience": [
    "maintainers deciding whether to merge pull request 664",
    "readers of examples/hello/typescript",
    "contributors running bun test"
  ],
  "author_overlap": "NONE",
  "authorized_actions": [
    "inspect",
    "run bounded probes",
    "write case files outside the subject",
    "post the Baker Street report comment and formal review on pull request 664",
    "push exhibits to baker-street/pr-664"
  ],
  "authorized_tools": [
    "git",
    "gh",
    "bun",
    "npm",
    "python3.13",
    "baker-street scripts"
  ],
  "budget": "One focused delta round",
  "capabilities": "No fresh subagent contexts; sequential labeled passes",
  "case_id": "baker-street-pr-664-round-2",
  "evidence_locations": [
    "$TMPDIR/…",
    "https://github.com/flyingrobots/parley-vous/pull/664"
  ],
  "execution": "Scratch consumer directories; worktree kept clean; Wasm pin matched identity.json",
  "phase": "decision-check",
  "plain": false,
  "prior_case": {
    "case_id": "baker-street-pr-664-round-1",
    "reviewed_head": "928430e2bf1490a1b3cc74cebe9efb98ea5c4c02"
  },
  "requested_decision": "Whether pull request 664 at the current sealed head meets issue 217 acceptance and the applicable protocol and repository contracts, and is ready to merge.",
  "review_basis": {
    "from_head": "928430e2bf1490a1b3cc74cebe9efb98ea5c4c02",
    "method": "DELTA_ANCESTOR",
    "to_head": "a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad"
  },
  "review_series": "github:flyingrobots/parley-vous/pull/664",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 2,
  "scope": "Delta from 928430e2bf1490a1b3cc74cebe9efb98ea5c4c02 to a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad, prior findings, and the unchanged example-tool contracts that still bind this head.",
  "sealed_basis": {
    "base": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "dirty_inputs": "NONE at current-head seal",
    "head": "a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad",
    "index_sha256": "c3e51bb0fbcb06dad3b70c2397628f0c77f9008a07eb10473176a2f596ca2657",
    "merge_base": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "pull_request": 664,
    "readme_sha256": "c853bf632db22f209d6d4173cbaf709b8f2282109099019918a7c3876e06cec2",
    "repository": "flyingrobots/parley-vous",
    "requested_head": "928430e2bf1490a1b3cc74cebe9efb98ea5c4c02",
    "wasm_sha256": "80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4"
  },
  "separation": "Sequential exposure disclosed; blindness not claimed",
  "target": "flyingrobots/parley-vous pull request 664, closing issue 217. Requested head 928430e2bf1490a1b3cc74cebe9efb98ea5c4c02; pull request advanced during examination to a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad.",
  "tier": "focused",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 3
- LOW: 1
- INFORMATIONAL: 0
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-3",
  "F-4"
]
```

## Findings

```json
[
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-1",
    "mechanism": "The example README told a consumer to install the packed artifact, then printed only build and run commands that do not install the package.",
    "notes": "Withdrawn on the current head. Listings 1-4 exited 0 and the doctor passed. Round 1 raised this finding against 928430e2.",
    "severity": "MODERATE",
    "sources": [
      "repo:examples/hello/typescript/README.md@a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad",
      "evidence/readme-listings/"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "The first maintained test checks SDL and JSON Schema by substring and property presence rather than locking their agreement.",
    "notes": "Current files agree. A later drift that still accepts the emitted greeting would not fail that first test.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/hello-typescript.test.ts@a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-3",
    "mechanism": "When parseTarget fails, the resolved callback returns target world, so a rejected greet --nope writes the same resolved interpretation and inv as a successful default greet.",
    "notes": "greet --nope exited 2, recorded resolved.target world, and reused inv b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b. Spec §5 and §2.2.",
    "severity": "MODERATE",
    "sources": [
      "repo:examples/hello/typescript/src/index.ts#L90-L92@a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad",
      "evidence/usage-error/notes.json",
      "evidence/usage-error/greet-nope.receipt.jsonl"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-4",
    "mechanism": "The example README does not document where the program checks its arguments, which spec §3.2 requires.",
    "notes": "Executed greet --nope exited 2 after the bootstrap line. The page does not say that.",
    "severity": "MODERATE",
    "sources": [
      "repo:examples/hello/typescript/README.md@a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad",
      "repo:spec/parley-vous-v0.3.md#L469-L473@a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad",
      "evidence/usage-error/greet-nope.stdout.txt"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "id": "RUL-1",
    "ruling": "WITHDRAWN on a7b13ed8. The rewritten README listings produced a doctor-passing greet.",
    "subject": "F-1"
  },
  {
    "id": "RUL-2",
    "ruling": "The request named 928430e2. The pull request advanced to a7b13ed8 before issue. The filed decision is for a7b13ed8 after delta reassessment.",
    "subject": "requested head"
  }
]
```

## Path to READY

```json
[
  "F-3",
  "F-4"
]
```

## Batched follow-ups

```json
[
  "F-2"
]
```

## Probe triage

```json
[
  {
    "disposition": "PROMOTE",
    "id": "P-1",
    "notes": "Maintained hello test already expresses the packed-run contract."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-2",
    "notes": "README listing probe retained as investigative evidence."
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-3",
    "notes": "Usage-error receipt probe; proposed after F-3 is repaired; not validated as a maintained test here."
  }
]
```

## Coverage matrix

```json
[]
```

## Notes

```json
"Valid only for the recorded artifacts, environment, and examined scope. Path to READY: repair F-3 and F-4. F-2 remains a batched follow-up. Fresh blind code pass not performed. CI on the current head was still pending when the case record was written."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
