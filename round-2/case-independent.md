<!-- case-input-sha256: ca2e735e4cf58ff693e5a3089e0cf85e6a0166cf6d6c594a68fa86c98fe70ad2 -->

# Case baker-street-pr-664-round-2

Decision: CHANGES_REQUIRED.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue 217: packed install, build, run, and doctor-conforming artifacts",
    "Round 1 F-1: a consumer following the example README can pack, install, run, and doctor the tool",
    "Spec section 3.2: document where arguments are checked",
    "Spec sections 2.2 and 5: inv and resolved interpretation must match the actual call",
    "Repository pin rule: a local macOS rebuild mismatch is not by itself a product defect",
    "Repository gate: bun test, bun run check and bun run typecheck"
  ],
  "audience": [
    "maintainers deciding whether to merge pull request 664",
    "a consumer following examples/hello/typescript/README.md",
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
  "budget": "One focused Round 2 examination",
  "capabilities": "No fresh subagent contexts; sequential labeled passes",
  "case_id": "baker-street-pr-664-round-2",
  "evidence_locations": [
    "$TMPDIR/…",
    "https://github.com/flyingrobots/parley-vous/pull/664"
  ],
  "execution": "Isolated clone; pin-matching Wasm; subject worktree read only; home paths redacted in exhibits",
  "phase": "decision-check",
  "plain": false,
  "prior_case": {
    "case_id": "baker-street-pr-664-round-1",
    "reviewed_head": "928430e2bf1490a1b3cc74cebe9efb98ea5c4c02"
  },
  "requested_decision": "Whether pull request 664 at the sealed head is ready to merge: issue 217 acceptance, prior findings F-1 and F-2, and the contracts the example still binds.",
  "review_basis": {
    "from_head": "928430e2bf1490a1b3cc74cebe9efb98ea5c4c02",
    "method": "DELTA_ANCESTOR",
    "to_head": "a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad"
  },
  "review_series": "github:flyingrobots/parley-vous/pull/664",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 2,
  "round_budget": 2,
  "scope": "DELTA_ANCESTOR from 928430e2 to a7b13ed8: README hunk, touched contracts, prior findings, and unchanged example-tool contracts that still bind this head.",
  "sealed_basis": {
    "behind_main": "15 behind, 4 ahead; origin/main coreSha256 f71a4ccea7f717cb7b9f0761bfb44b5b7b02caaac12c43b87c00cde9f0508758 differs from this head",
    "dirty_inputs": "NONE",
    "head": "a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad",
    "index_sha256": "c3e51bb0fbcb06dad3b70c2397628f0c77f9008a07eb10473176a2f596ca2657",
    "local_rebuild_sha256": "55b01056082c650cd1953450e8e48f14f8657ddc16654a6c803a785e054237c9",
    "merge_base": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "origin_main": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "prior_head": "928430e2bf1490a1b3cc74cebe9efb98ea5c4c02",
    "pull_request": 664,
    "readme_sha256": "c853bf632db22f209d6d4173cbaf709b8f2282109099019918a7c3876e06cec2",
    "repository": "flyingrobots/parley-vous",
    "wasm_sha256": "80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4",
    "worktree": "$TMPDIR/…"
  },
  "separation": "Sequential exposure disclosed; blindness not claimed",
  "target": "flyingrobots/parley-vous pull request 664 at a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad, closing flyingrobots/parley-vous#217",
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
    "notes": "Withdrawn on this head. Listings 1-4, followed with WASM set to the pin-matching module, exited 0 and the doctor passed. The remaining placeholder does not reopen F-1 because the preceding prose tells the reader to substitute the extracted module. Literal paste of the placeholder still fails.",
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
    "notes": "Current files agree under an independent checklist. A later drift that still accepts the emitted greeting would not fail that first test.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/hello-typescript.test.ts#L76-L87@a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad"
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
    "mechanism": "When parseTarget fails, resolved still records target world, so a rejected greet --nope shares inv with a successful default greet.",
    "notes": "greet --nope exited 2 after the bootstrap line. Receipt argv was [hello-typescript, greet, --nope]. resolved was {command: greet, target: world}. inv was b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b, the same as successful default greet. The doctor still passed that failed run.",
    "severity": "MODERATE",
    "sources": [
      "repo:examples/hello/typescript/src/index.ts#L90-L93@a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad",
      "repo:spec/parley-vous-v0.3.md#L312-L316@a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad",
      "repo:spec/parley-vous-v0.3.md#L868-L870@a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad",
      "evidence/usage-error/greet-nope.receipt.jsonl",
      "evidence/usage-error/greet-default.receipt.jsonl"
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
    "mechanism": "The example program does not document where it checks its arguments, although spec section 3.2 requires that documentation.",
    "notes": "The executed greet --nope run wrote a bootstrap line, then a command error, and exited 2. The README mentions the bootstrap line only as the source of the receipt path.",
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
    "id": "D-1",
    "reason": "The README rewrite supplies the missing pack and install path. Execution of that path succeeded with a pin-matching module. The WASM placeholder is identified as a stand-in by the surrounding prose.",
    "ruling": "WITHDRAWN",
    "subject": "F-1"
  },
  {
    "id": "D-2",
    "reason": "The first test is unchanged. Current SDL and schema agree. The weak oracle is a LOW follow-up.",
    "ruling": "FOLLOW_UP remains",
    "subject": "F-2"
  },
  {
    "id": "D-3",
    "reason": "Listing 1 still prints /path/to/parley_vous_wasm.wasm, and an unsubstituted paste fails. The page tells the reader to set WASM to the extracted module and to download the checks artifact. That is a documented substitution, not the Round 1 missing install path.",
    "ruling": "does not reopen F-1",
    "subject": "WASM placeholder"
  },
  {
    "id": "D-4",
    "reason": "The README reads the checkout pin. origin/main now pins a different core digest. That matters when merging onto current main; it does not falsify the consumer path at a7b13ed8.",
    "ruling": "no claim change at this head",
    "subject": "behind main"
  },
  {
    "id": "D-5",
    "reason": "The local macOS rebuild hash differs from identity.json. pack-core refused it. Architecture records that independent compilations can differ.",
    "ruling": "not a product defect",
    "subject": "local rebuild mismatch"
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
    "disposition": "ARCHIVE",
    "id": "P-1",
    "notes": "README listings 1-4 are investigative evidence of the documentation path."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-2",
    "notes": "Unsubstituted WASM placeholder failure."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-3",
    "notes": "Local rebuild mismatch control."
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-4",
    "notes": "PROPOSED maintained test that a rejected greet does not claim the default resolved target or inv. Not validated in this case."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-5",
    "notes": "F-2 remains a follow-up to strengthen the existing first test; no new suite is proposed as validated."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "The example and README have no polling or retry loop.",
    "row": "polling_or_retry",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No saved-evidence readiness decision is in scope.",
    "row": "saved_positive_evidence",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "Receipt inv and resolved were compared for successful and rejected greets. Attempt M-A-5.",
    "row": "identity_switch_or_readiness",
    "status": "EXERCISED"
  },
  {
    "reason": "README listings and greet invocations were executed.",
    "row": "cli_and_recovery_commands",
    "status": "EXERCISED"
  },
  {
    "reason": "bun test of the example suite, bun run check, and bun run typecheck passed. Full bun test was not rerun.",
    "row": "repository_conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"Path to READY: repair F-3 and F-4. F-2 may remain a follow-up. F-1 is closed. Valid only for the recorded artifacts, environment, and examined scope."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
