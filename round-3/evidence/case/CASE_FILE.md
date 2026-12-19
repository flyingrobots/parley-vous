<!-- case-input-sha256: 432639537deab34cd8b351c05049ca45d3578eb973063217d7e86791135509fa -->

# Case bs-2026-12-19-parley-vous-pr663-r2-fresh

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "#580: host establishes local-user context independently of the request; launching and supplying a path are not the demonstration",
    "#580: state what the shipped command checks; at least one positive fixture and negatives for untrusted caller path and launch-only",
    "#580: entry points for which no check can be demonstrated report not established",
    "#580: if a usable host authority context cannot be established, return that result immediately",
    "#580: configuration format and trust checks decided here, not protocol",
    "#580: evidence is the positive and negative host-context fixtures",
    "Safe intermediate: the check exists and nothing consults it yet",
    "RFC 0001 C4 and contracts U2, V1, W1"
  ],
  "audience": [
    "code owner",
    "T8b2 implementers",
    "operators"
  ],
  "author_overlap": "NONE",
  "authorized_actions": [
    "review",
    "bounded probes",
    "run repository gates",
    "post PR #663 case and formal review",
    "push baker-street/pr-663"
  ],
  "authorized_tools": [
    "read",
    "git",
    "gh",
    "cargo",
    "bun",
    "python3",
    "docker"
  ],
  "budget": "Commissioned as round 2 of budget 2. A concurrent filing already occupied public round 2 on the same head. This examination is archived as round 3 so filed testimony is not overwritten. Budget exceeded: no CRITICAL or HIGH finding remained open after Round 1 repairs were rechecked, and the user required this independent examination and posting.",
  "capabilities": "No fresh subagent contexts; sequential labeled passes; gh, git, cargo, bun, python3, docker present",
  "case_id": "bs-2026-12-19-parley-vous-pr663-r2-fresh",
  "evidence_locations": [
    "$TMPDIR/…",
    "$TMPDIR/…"
  ],
  "exclusions": "T8b2 read refusal; merge; branch edits; resolving review threads",
  "execution": "Subject worktree read-only. Builds and probes in a scratch copy. No login-home host.json writes.",
  "notes": "Commissioned review_basis was DELTA_ANCESTOR from Round 1 head 338debe6. Because a concurrent Round 2 already examined e4a8d05, this later examination of the same head uses FULL. Round 1 prior findings were rechecked. Concurrent Round 2 READY was read as data, not proof. Fresh blind code pass was not performed.",
  "phase": "issue",
  "plain": true,
  "prior_case": {
    "case_id": "bs-2026-12-19-parley-vous-pr663-r2",
    "reviewed_head": "e4a8d05f0db17a4d8232dd8b7e128dc398366fd5"
  },
  "requested_decision": "Whether the repair on this head addresses the prior findings and whether the pull request meets issue flyingrobots/parley-vous#580 acceptance",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/663",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 3,
  "round_budget": 2,
  "scope": "Delta from 338debe6c6eacec03debf0c58184502c01cd5136 to e4a8d05f0db17a4d8232dd8b7e128dc398366fd5; T8b1 host authority-context check; prior findings F-1 through F-7; three review threads",
  "sealed_basis": {
    "base": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "dirty": false,
    "head": "e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
    "merge_base": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "pr_body_sha256": "64b188217d668c8e5ce6e626ef624b9006809b5dd76b044bbe4ec94b2ca6bdcd",
    "tree": "9ed353bcfca74893138dc18df58e0ad930948090",
    "worktree": "$TMPDIR/…"
  },
  "separation": "Watson first, then Holmes, then Moriarty, then recall, then sequential self-check. Blindness cannot be claimed.",
  "target": "flyingrobots/parley-vous PR #663 at e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
  "tier": "standard",
  "timestamp": "2026-12-19T09:05:00Z",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 1
- MODERATE: 4
- LOW: 8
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
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-1",
    "mechanism": "Round 1: fixtures established or refused by evaluating a caller-supplied home; production establish_local_user_context was not observed to return Established.",
    "notes": "Repaired. Linux production demonstration returned Established for an ephemeral passwd user under poisoned HOME/XDG/cwd, and ConfigAbsent for launch-only.",
    "severity": "HIGH",
    "sources": [
      "repo:crates/parley-vous/tests/host_context.rs@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "repo:scripts/check-host-context-production.sh@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "evidence/gates/production-demo.log"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-2",
    "mechanism": "Round 1: HC04 because-text named request, cwd, HOME and XDG_CONFIG_HOME, but the runner evaluated an empty temporary home without presenting those channels to establish_local_user_context.",
    "notes": "Repaired for the required production negative. Isolated corpus HC04 remains F-14.",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/parley-vous/tests/host_context.rs#L64-L131@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "evidence/holmes/darwin-host-context-rerun.log",
      "evidence/gates/production-demo.log"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-3",
    "mechanism": "Round 1: evaluate_host_identity and HostIdentity were public.",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/parley-vous/src/lib.rs#L27-L31@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-4",
    "mechanism": "Round 1: host config parsing accepted duplicate JSON keys.",
    "severity": "LOW",
    "sources": [
      "repo:crates/parley-vous/src/host_context/config.rs@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-5",
    "mechanism": "Round 1: pull request test-plan boxes were unchecked.",
    "severity": "LOW",
    "sources": [
      "PR body SHA-256 64b188217d668c8e5ce6e626ef624b9006809b5dd76b044bbe4ec94b2ca6bdcd"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-6",
    "mechanism": "Round 1: host-context.md heading said What the command checks while the command did not call the check.",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-read/host-context.md#L9-L11@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5"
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
    "mechanism": "Round 1: serde_json::Value round-trip accepted a $serde_json::private::Number uid object.",
    "severity": "LOW",
    "sources": [
      "repo:crates/parley-vous/src/host_context/config.rs#L234-L237@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "mechanism": "Fixture README and several because-lines can still be read as the shipped command's check, while the isolated corpus injects a home into private unix::evaluate.",
    "notes": "record.md now splits production from evaluator. Remaining harm is later over-reading.",
    "severity": "MODERATE",
    "sources": [
      "repo:conformance/og/OG-51/host-context/README.md#L7-L10@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "repo:crates/parley-vous/src/host_context/tests.rs#L235-L241@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-9",
    "mechanism": "Default cargo test and the CI cargo job skip the ignored production positive and negative tests and do not run scripts/check-host-context-production.sh.",
    "notes": "This case executed the demonstration. CI omission is regression coverage, not a missing demonstration on this head.",
    "severity": "MODERATE",
    "sources": [
      "repo:.github/workflows/checks.yml#L272@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "repo:crates/parley-vous/tests/host_context.rs#L133-L160@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "GitHub cargo job 155699513060"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-10",
    "mechanism": "Default launch-only and HC04 tests skip or weaken if passwd-home host.json exists, while record.md reports unconditional Darwin ConfigAbsent.",
    "notes": "This host had no host.json, so the strict assertions ran.",
    "severity": "LOW",
    "sources": [
      "repo:crates/parley-vous/tests/host_context.rs#L50-L91@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "repo:conformance/og/OG-51/host-context/record.md#L26-L28@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-11",
    "mechanism": "Living host-context.md omits the unique-key rule that the parser, tests, record.md, and PR body state.",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-read/host-context.md@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "repo:crates/parley-vous/src/host_context/config.rs@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-12",
    "mechanism": "record.md names RED baseline origin/main 5fb06102, while the sealed PR base is b750163d.",
    "notes": "Historical RED was not re-executed.",
    "severity": "LOW",
    "sources": [
      "repo:conformance/og/OG-51/host-context/record.md#L10-L12@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-13",
    "mechanism": "Production HC04 asserts PARLEY_VOUS_HC04_REQUEST_PATH, which the zero-argument check never reads.",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:crates/parley-vous/tests/host_context.rs#L68-L75@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-14",
    "mechanism": "Isolated HC04 harness writes a decoy tree and evaluates a different empty injected home, without presenting HOME/XDG/cwd/request channels.",
    "notes": "Production HC04 demonstrated the named channels.",
    "severity": "LOW",
    "sources": [
      "repo:crates/parley-vous/src/host_context/tests.rs#L235-L241@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "basis": "SOURCE issue #580 and host-context.md",
    "id": "RU-1",
    "question": "Does T8b1 require the command to consult the check?",
    "ruling": "No. Issue #580 safe intermediate state and T8b2 own read refusal."
  },
  {
    "basis": "EXECUTED production-demo.log and Darwin host_context tests",
    "id": "RU-2",
    "question": "Are Round 1 F-1 and F-2 repaired on this head?",
    "ruling": "Yes. Production Established and HC04 channel presentation were executed."
  },
  {
    "basis": "records severity precedence and adverse-consequence rule",
    "id": "RU-3",
    "question": "Do remaining FOLLOW_UP findings withhold READY?",
    "ruling": "No. None is CRITICAL or HIGH, and none is a REQUIRED_REPAIR for #580 acceptance."
  },
  {
    "basis": "SOURCE config.rs, tests/host_context.rs; EXECUTED production demonstration",
    "id": "RU-4",
    "question": "Do the three review threads remain open defects on this head?",
    "ruling": "No. Each named claim was rechecked against current source and executed tests. Thread state is not evidence."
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
  "F-8",
  "F-9",
  "F-10",
  "F-11",
  "F-12",
  "F-13",
  "F-14"
]
```

## Probe triage

```json
[
  {
    "attempt": "M-A-1",
    "disposition": "RETAIN_IN_SPECIALIZED_SUITE",
    "id": "P-1",
    "rationale": "Linux ephemeral-user production demonstration",
    "validation": "PROPOSED"
  },
  {
    "attempt": "Darwin host_context tests",
    "disposition": "PROMOTE",
    "id": "P-2",
    "rationale": "Maintained launch-only and HC04 production tests",
    "validation": "PROPOSED"
  },
  {
    "attempt": "lib evaluator corpus",
    "disposition": "PROMOTE",
    "id": "P-3",
    "rationale": "Unit coverage of trust and format checks, not the production demonstration",
    "validation": "PROPOSED"
  },
  {
    "attempt": "M-A-4",
    "disposition": "PROMOTE",
    "id": "P-4",
    "rationale": "Duplicate-key and private-Number lib tests already maintained",
    "validation": "PROPOSED"
  },
  {
    "attempt": "M-A-7",
    "disposition": "ARCHIVE",
    "id": "P-5",
    "rationale": "Scratch node_modules symlink caused CONS-3 setup failure",
    "validation": "PROPOSED"
  },
  {
    "attempt": "M-A-2",
    "disposition": "ARCHIVE",
    "id": "P-6",
    "rationale": "Public API inspection",
    "validation": "PROPOSED"
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "The check has no poll or retry",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No saved authority token is consulted in T8b1",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "M-A-1",
      "M-A-3",
      "M-A-4"
    ],
    "notes": "Linux production Established and negatives executed; Darwin negatives executed; Darwin positive not executed",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "reason": "Command does not consult the check; T8b2",
    "row": "CLI and recovery commands",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "cargo fmt",
      "clippy",
      "cargo test",
      "bun test",
      "bun run check",
      "bun run typecheck"
    ],
    "notes": "wasm-tools WIT comparison skipped locally",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"READY for #580 / T8b1 at e4a8d05f0db17a4d8232dd8b7e128dc398366fd5. Round 1 F-1 and F-2 are repaired. Follow-ups F-8 to F-14 remain. Fresh blind code pass was not performed. Valid only for the recorded artifacts, environment, and examined scope."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
