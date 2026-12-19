<!-- case-input-sha256: f08a2f7a28f4259d43da2bdf6cc511e5aa0ca691611e25a54c5fe9186eccd709 -->

# Case bs-2026-12-19-parley-vous-pr663-r1

Decision: CHANGES_REQUIRED.

## Case header

```json
{
  "acceptance_criteria": [
    "#580: host establishes local-user context independently of the request; launching and supplying a path are not the demonstration",
    "#580: state what the shipped command checks; positive fixture and negatives for untrusted path and launch-only",
    "#580: undemonstrable entry points report not established",
    "#580: configuration format and trust checks decided here, not protocol",
    "Safe intermediate: check exists and nothing consults it yet",
    "RFC 0001 C4, U2, V1, W1"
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
    "post PR #663"
  ],
  "authorized_tools": [
    "read",
    "git",
    "gh",
    "cargo",
    "bun",
    "python3.13"
  ],
  "budget": "One standard round",
  "capabilities": "Sequential labeled passes; no fresh subagents",
  "case_id": "bs-2026-12-19-parley-vous-pr663-r1",
  "evidence_locations": [
    "$TMPDIR/…",
    "$TMPDIR/…"
  ],
  "execution": "Worktree read-only; probes in $TMPDIR/… no login-home writes",
  "notes": "Head advanced during the case by merge of origin/main (PR #661). Host-context implementation, fixtures, tests and host-context.md were unchanged. Historical full examination was bd6e8e48.",
  "phase": "issue",
  "plain": false,
  "prior_case": "NONE",
  "requested_decision": "Whether PR #663 meets issue #580 / T8b1 acceptance and is ready to merge",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/663",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 1,
  "scope": "T8b1 host authority-context check, host-config/1, trust checks, OG-51 host-context fixtures, docs and changelog",
  "sealed_basis": {
    "base": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "dirty": false,
    "head": "338debe6c6eacec03debf0c58184502c01cd5136",
    "historical_examined_head": "bd6e8e480a8ac4806fbe2afe1b9a5d8d5478dbd8",
    "merge_base": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "tree": "735ee2617a0e82691ae4ac5ff10318d26b2995be",
    "worktree": "$TMPDIR/…"
  },
  "separation": "Watson first, then Holmes, Moriarty, recall, sequential self-check",
  "target": "flyingrobots/parley-vous PR #663 at 338debe6c6eacec03debf0c58184502c01cd5136",
  "tier": "standard",
  "timestamp": "2026-12-19T07:30:00Z",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 1
- MODERATE: 2
- LOW: 4
- INFORMATIONAL: 0
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-1",
  "F-2"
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
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "impact": "Merge of T8b1 -> owner and T8b2 treat the authority context as demonstrated -> dependent enforcement proceeds without the required production demonstration",
    "mechanism": "The 21 host-context fixtures and the corpus test establish or refuse a verdict by calling evaluate_host_identity with a caller-supplied HostIdentity.home_dir. Issue #580 requires a demonstration that the host establishes the context independently of the request, and states that supplying a path is not that demonstration. The only production call, establish_local_user_context, is a subprocess test that succeeds on NotEstablished without observing Established.",
    "notes": "Production establish on this host ignored a spoofed HOME/cwd decoy and returned config_absent. Positive production establishment was not executed.",
    "origin": "INTRODUCED",
    "severity": "HIGH",
    "sources": [
      "repo:crates/parley-vous/tests/host_context.rs#L86-L95@338debe6c6eacec03debf0c58184502c01cd5136",
      "repo:crates/parley-vous/tests/host_context.rs#L346-L376@338debe6c6eacec03debf0c58184502c01cd5136",
      "repo:crates/parley-vous/tests/host_context.rs#L469-L513@338debe6c6eacec03debf0c58184502c01cd5136",
      "https://github.com/flyingrobots/parley-vous/issues/580"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-2",
    "impact": "Fixture readers and T8b2 treat HC04 as the untrusted-path negative -> the required #580 negative is not the case that ran",
    "mechanism": "HC04's because text says a caller-supplied path via request, cwd, $HOME or $XDG_CONFIG_HOME does not establish the context. The runner writes a decoy tree and then evaluates an empty temporary home. It never presents those channels to establish_local_user_context.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:conformance/og/OG-51/host-context/cases.json#L68-L81@338debe6c6eacec03debf0c58184502c01cd5136",
      "repo:crates/parley-vous/tests/host_context.rs#L229-L235@338debe6c6eacec03debf0c58184502c01cd5136"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "impact": "T8b2 could treat the verdict as authority -> a supplied path would appear to establish local-user",
    "mechanism": "evaluate_host_identity and HostIdentity are public. A caller can supply home_dir and receive HostContextVerdict::Established. LocalUserContext is not minted.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/parley-vous/src/host_context/mod.rs#L259-L273@338debe6c6eacec03debf0c58184502c01cd5136",
      "repo:crates/parley-vous/src/lib.rs#L27-L31@338debe6c6eacec03debf0c58184502c01cd5136"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "impact": "Ambiguous host-owned file -> context may establish against an earlier disabled field",
    "mechanism": "Host config parsing accepts duplicate JSON keys. A payload with enabled false then true established.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:crates/parley-vous/src/host_context/config.rs#L32-L58@338debe6c6eacec03debf0c58184502c01cd5136"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "impact": "A reviewer who stops at the body may think the implementation is absent",
    "mechanism": "The pull request body test plan still shows implementation and local checks unchecked, while a later comment reports GREEN at the same head.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "https://github.com/flyingrobots/parley-vous/pull/663"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "impact": "A command reader may think query already refuses without host context",
    "mechanism": "host-context.md section heading is What the command checks, while the command does not call the check. The same page later discloses T8b2.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-read/host-context.md#L9-L11@338debe6c6eacec03debf0c58184502c01cd5136",
      "repo:crates/parley-vous/src/bin/parley-vous/main.rs#L14-L18@338debe6c6eacec03debf0c58184502c01cd5136"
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
    "impact": "Host-owned host.json with an object-shaped uid -> parser treats the claim as a number -> strict typed decoding is not what actually ran",
    "mechanism": "parse_and_validate deserializes serde_json::Value after from_str. The crate enables serde_json arbitrary_precision, so a uid object {$serde_json::private::Number: \"<n>\"} is accepted as u32. A matching object established; a mismatched object failed claimed_identity_mismatch rather than config_malformed. A plain object and a string uid were rejected.",
    "notes": "No authority bypass was demonstrated. The trusted-file checks still required an owner-only host.json. A writer who can place that file can already supply a numeric uid.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:crates/parley-vous/src/host_context/config.rs#L37-L51@338debe6c6eacec03debf0c58184502c01cd5136",
      "repo:crates/parley-vous/Cargo.toml#L19@338debe6c6eacec03debf0c58184502c01cd5136",
      "evidence/case/uid-object-number.txt"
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
    "ruling": "No. Issue #580 safe intermediate state and T8b2 own read refusal. The command not calling the check is not a defect of this PR."
  },
  {
    "basis": "Issue #580 acceptance and owner's 2026-12-09 execution obligation",
    "id": "RU-2",
    "question": "Is F-1 HIGH?",
    "ruling": "Yes. The finding is a serious integrity gap in the authority-context gate: the acceptance demonstration is not the host check, and supplying a path is the method the owner excluded. Open HIGH prevents READY."
  },
  {
    "basis": "SOURCE tests; EXECUTED production probes were negative only",
    "id": "RU-3",
    "question": "Does a correct-looking production check make F-1 only a test nit?",
    "ruling": "No. #580's product is the demonstration. Positive production establishment remains unobserved in tests and in this review."
  },
  {
    "basis": "SOURCE delta and EXECUTED host_context tests at 338debe6",
    "id": "RU-4",
    "question": "Does merge 338debe6 change the T8b1 findings?",
    "ruling": "No. The merge brought PR #661 CLI --human work. Host-context sources, fixtures, tests and host-context.md are identical to bd6e8e48. host_context tests still 5/5. Command still does not call the check. F-1 and F-2 remain."
  },
  {
    "basis": "EXECUTED uid-object-number probe; records adverse-consequence and severity rules",
    "id": "RU-5",
    "question": "Does F-7 change the decision or the path to READY?",
    "ruling": "No. F-7 is a confirmed LOW follow-up. It does not demonstrate a trust-path bypass. Open HIGH F-1 and required repair F-2 still decide CHANGES_REQUIRED."
  }
]
```

## Path to READY

```json
[
  "F-1",
  "F-2"
]
```

## Batched follow-ups

```json
[
  "F-3",
  "F-4",
  "F-5",
  "F-6",
  "F-7"
]
```

## Probe triage

```json
[
  {
    "attempt": "M-A-2",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-1",
    "rationale": "Production decoy probe matches V1 independence; extract a maintained test after R-1",
    "validation": "PROPOSED"
  },
  {
    "attempt": "M-A-3",
    "disposition": "ARCHIVE",
    "id": "P-2",
    "rationale": "Investigative evidence of the public evaluator seam",
    "validation": "PROPOSED"
  },
  {
    "attempt": "M-A-9",
    "disposition": "ARCHIVE",
    "id": "P-3",
    "rationale": "Duplicate-key behaviour recorded; graduation waits on a declared key rule",
    "validation": "PROPOSED"
  },
  {
    "attempt": "corpus cargo test",
    "disposition": "PROMOTE",
    "id": "P-4",
    "rationale": "Keep the 21-case runner only after its oracle is the production demonstration contract",
    "validation": "PROPOSED"
  },
  {
    "attempt": "M-A-11",
    "disposition": "RETAIN_IN_SPECIALIZED_SUITE",
    "id": "P-5",
    "rationale": "Positive production establishment needs a host layout the passwd home actually uses",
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
      "M-A-2",
      "M-A-3",
      "M-A-4",
      "M-A-11"
    ],
    "notes": "Positive production establishment not executed",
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
      "M-A-12"
    ],
    "notes": "crate tests and clippy on parley-vous; workspace clippy and GitHub cargo job not fully re-run",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"CHANGES_REQUIRED because F-1 is an open HIGH required repair and F-2 is a required repair. Path to READY: repair F-1 and F-2. Follow-ups F-3 to F-7 do not by themselves withhold READY. Coverage limits: positive production establishment, Linux, non-Unix runtime, GitHub cargo job pending at last observation. Valid only for the recorded artifacts, environment, and examined scope. Current head 338debe6 is a merge of main; T8b1 artifacts unchanged. GitHub cargo passed at bd6e8e48; checks for 338debe6 were restarting at issue time. E-1 records F-7, found after the first local edition and before public filing."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
