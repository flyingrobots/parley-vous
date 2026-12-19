<!-- case-input-sha256: fb0e0b3751132d93179e80fad624f562fa322651869136fe65a0e69940fe7824 -->

# Case bs-2026-12-19-parley-vous-pr663-r2

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "#580: the host establishes the local-user authority context independently of the request. Launching the command is not that demonstration, and neither is supplying a path.",
    "#580: the task states what the shipped command, as its own host, checks; at least one positive fixture where the check passes; negatives for an untrusted caller supplying a path and a launch that satisfies nothing but having been launched.",
    "#580: an entry point for which no such check can be demonstrated reports the context as not established.",
    "#580: if a usable host authority context cannot be established, return that result at once.",
    "#580: configuration format and trust checks are decided here and are not protocol.",
    "#580: evidence is the positive and negative host-context fixtures.",
    "Safe intermediate state: the check exists and nothing consults it yet. Reads behave as before until T8b2.",
    "RFC 0001 C4 and contracts U2, V1, W1: authority context is established by the host independently of the request; a path supplied by an untrusted caller does not establish it; launch does not establish it.",
    "local-user is not multi-tenant authorization."
  ],
  "audience": [
    "code owner",
    "T8b2 implementers",
    "operators",
    "maintainers"
  ],
  "author_overlap": "NONE. The reviewing account is the PR author (flyingrobots); the investigating agent did not author the candidate.",
  "authorized_actions": [
    "review",
    "bounded probes",
    "write case files outside the subject",
    "post PR #663",
    "push baker-street/pr-663 without force"
  ],
  "authorized_tools": [
    "read",
    "git",
    "gh",
    "cargo",
    "bun",
    "python3.13",
    "docker"
  ],
  "budget": "One standard Round 2 examination of the repaired candidate, including recheck of prior findings, bounded probes, decision check, and filing.",
  "capabilities": {
    "bounded_execution": "local cargo, bun, docker; no login-home writes of host.json",
    "continuation": "supported by resume",
    "fresh_contexts": "Task subagents available; initial inquiries commissioned as fresh generalPurpose contexts",
    "remote_operations": "gh and git with login-home prefix; post and evidence-branch push authorized",
    "separate_worktrees": "review uses the named worktree $TMPDIR/… case files written outside it"
  },
  "case_id": "bs-2026-12-19-parley-vous-pr663-r2",
  "evidence_locations": [
    "$TMPDIR/…",
    "$TMPDIR/…",
    "https://github.com/flyingrobots/parley-vous/pull/663",
    "https://github.com/flyingrobots/parley-vous/issues/580",
    "https://github.com/flyingrobots/parley-vous/tree/baker-street/pr-663"
  ],
  "exclusions": [
    "T8b2 (#581) read refusal wiring",
    "source selection within an established context",
    "merge or publish authorization",
    "platforms other than the Unix host check except as the unsupported-platform claim requires"
  ],
  "execution": {
    "forbidden": "do not write ~/.config/parley-vous/host.json or any file in the login home; do not mutate the PR branch",
    "limits": "cargo/docker probes bounded to this crate and the production demonstration script",
    "network": "GitHub and Docker Hub/image already present; no production credentials",
    "scratch": "case directory $TMPDIR/… and docker ephemeral containers",
    "subject": "read-only $TMPDIR/… at e4a8d05f; do not edit the worktree"
  },
  "phase": "decision check after wasm-tools coverage correction",
  "plain": false,
  "prior_case": {
    "case_id": "bs-2026-12-19-parley-vous-pr663-r1",
    "reviewed_head": "338debe6c6eacec03debf0c58184502c01cd5136"
  },
  "requested_decision": "Whether PR #663 at e4a8d05f meets issue #580 / T8b1 acceptance and is ready to merge",
  "review_basis": {
    "from_head": "338debe6c6eacec03debf0c58184502c01cd5136",
    "method": "DELTA_ANCESTOR",
    "to_head": "e4a8d05f0db17a4d8232dd8b7e128dc398366fd5"
  },
  "review_series": "github:flyingrobots/parley-vous/pull/663",
  "reviewer_basis": "FRESH_AGENT",
  "round": 2,
  "round_budget": 2,
  "scope": "T8b1 host authority-context check, host-config/1, Unix trust checks, zero-argument establish_local_user_context, OG-51 host-context fixtures HC01-HC21, production demonstration, docs, changelog, and PR body. Out of scope: T8b2 read refusal, source selection, CLI argument syntax, authentication, merge authorization.",
  "sealed_basis": {
    "base": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "dirty": false,
    "head": "e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
    "issue": 580,
    "merge_base": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "pr": 663,
    "pr_base_oid": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "pr_body_sha256": "64b188217d668c8e5ce6e626ef624b9006809b5dd76b044bbe4ec94b2ca6bdcd",
    "pr_title": "feat(host-context): establish local-user authority context and OG-51 host-context fixtures (#580)",
    "remote_main_at_seal": "9f345ceea1267f71fc5918ce0f306a2a01fb4bb4",
    "repository": "github.com/flyingrobots/parley-vous",
    "sealed_at": "2026-12-19T07:38:46Z",
    "tree": "9ed353bcfca74893138dc18df58e0ad930948090",
    "untracked": [],
    "worktree": "$TMPDIR/…"
  },
  "separation": "Initial Holmes, Watson, and Moriarty run in separate Task contexts with distinct write directories. They must not read sibling reports or Round 1 testimony. Front office has prior-round exposure and authored neither the PR nor the repair.",
  "stop_condition": "Stop when the scoped merge-readiness decision for #580 at this head is supported or a decision-critical check cannot be completed.",
  "target": "flyingrobots/parley-vous PR #663 at e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
  "tier": "standard",
  "tier_reason": "Identity and readiness decisions for local-user authority, filesystem trust, and configuration parsing. Security-sensitive host check.",
  "timestamp": "2026-12-19T08:15:00Z",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 2
- MODERATE: 6
- LOW: 5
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
    "disposition": "ACCEPTED",
    "id": "F-1",
    "mechanism": "Round 1: zero-argument establish_local_user_context() was not demonstrated without a supplied path, including a positive and a launch-only negative.",
    "notes": "Repaired at e4a8d05f. Three independent Linux demonstrations established a real passwd-home context and refused launch-only ConfigAbsent. Origin INTRODUCED in Round 1; withdrawn after repair check.",
    "severity": "HIGH",
    "sources": [
      "repo:crates/parley-vous/tests/host_context.rs@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "repo:scripts/check-host-context-production.sh@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "evidence/front-office/linux-production.txt",
      "evidence/holmes/05-linux-production-demo.stdout.txt",
      "evidence/moriarty/M-A-3/prod-stdout.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-2",
    "mechanism": "Round 1: HC04 caller-supplied path channels were not exercised on establish_local_user_context().",
    "notes": "Repaired. Production HC04 presents HOME, XDG_CONFIG_HOME, XDG_STATE_HOME, cwd, and a request-path environment name, then calls the zero-argument function. Darwin and Linux ephemeral negative runs passed.",
    "severity": "HIGH",
    "sources": [
      "repo:crates/parley-vous/tests/host_context.rs#L64-L131@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "evidence/holmes/03-darwin-host-context-test.txt",
      "evidence/holmes/05-linux-production-demo.stdout.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-3",
    "mechanism": "Round 1: evaluate_host_identity and HostIdentity were public, allowing a fabricated home path.",
    "notes": "Repaired. External crates cannot import HostIdentity or evaluate_host_identity, and cannot mint LocalUserContext.",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/parley-vous/src/lib.rs#L27-L31@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "evidence/holmes/10-public-api-probe.txt",
      "evidence/moriarty/M-A-2/removed/stderr.txt"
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
    "mechanism": "Round 1: host-config JSON accepted duplicate keys by last-wins decoding.",
    "notes": "Repaired. Unique-key precheck; unit test; production-path duplicate and Unicode-escaped duplicate returned config_malformed.",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/parley-vous/src/host_context/config.rs@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "evidence/moriarty/M-A-4/retry/results.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-5",
    "mechanism": "Round 1: PR body test-plan checkboxes were unchecked.",
    "notes": "Repaired. Live PR body test-plan items are checked.",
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
    "mechanism": "Round 1: host-context.md heading claimed the command already checks.",
    "notes": "Repaired. Heading is 'What the host authority-context check verifies'; T8b2 wiring is named.",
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
    "mechanism": "Round 1: serde_json::Value round-trip could accept a $serde_json::private::Number uid object.",
    "notes": "Repaired. Typed deserialize from original text; unit test and production-path probe rejected the private Number uid object.",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/parley-vous/src/host_context/config.rs#L234-L237@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "evidence/moriarty/M-A-4/retry/results.txt"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "mechanism": "Fixture README, cases.json HC04/HC18/HC19/HC21, and a green conformance summary can be read as the shipped command's production demonstration, while the isolated corpus injects a home into private unix::evaluate.",
    "notes": "Watson first rated HIGH INVESTIGATE. Recalled after the production demonstration entered the case evidence. Remaining harm is later over-reading, not a missing #580 demonstration. record.md now splits production from evaluator.",
    "severity": "MODERATE",
    "sources": [
      "repo:conformance/og/OG-51/host-context/README.md#L7-L10@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "repo:crates/parley-vous/src/host_context/tests.rs#L235-L241@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "watson-first.md W-F-1",
      "holmes.md H-F-3"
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
    "mechanism": "Default cargo test and CI cargo job skip the ignored production positive and do not run scripts/check-host-context-production.sh.",
    "notes": "#580 requires the task to demonstrate the context. This case executed that demonstration. CI omission is regression coverage, not a present missing demonstration. Watson first HIGH INVESTIGATE is reassessed to MODERATE FOLLOW_UP.",
    "severity": "MODERATE",
    "sources": [
      "repo:.github/workflows/checks.yml#L272@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "repo:crates/parley-vous/tests/host_context.rs#L133-L160@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "holmes.md H-F-1",
      "moriarty.md M-F-1"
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
    "mechanism": "Default launch-only and HC04 tests skip or weaken when passwd-home host.json exists, while record.md reports unconditional Darwin ConfigAbsent.",
    "notes": "This examination's Darwin host had no host.json, so the strict ConfigAbsent assertions ran. Test comments disclose the branch; record.md does not.",
    "severity": "LOW",
    "sources": [
      "repo:crates/parley-vous/tests/host_context.rs#L50-L91@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "repo:conformance/og/OG-51/host-context/record.md#L26-L28@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-11",
    "mechanism": "Living host-context.md omits the unique-key rule that the parser, tests, record.md, and PR body now state.",
    "notes": "Format is decided here. Current reads do not consult the check. After T8b2 a later operator following only the living page could miss why a duplicate-key file fails closed.",
    "severity": "MODERATE",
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
    "mechanism": "record.md names RED baseline origin/main 5fb06102, while the sealed PR base and merge-base are b750163d.",
    "notes": "Identity mismatch for a rerun. Does not by itself fail #580. Historical RED was not re-executed.",
    "severity": "LOW",
    "sources": [
      "repo:conformance/og/OG-51/host-context/record.md#L10-L12@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "header.json sealed_basis.base"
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
    "mechanism": "Production HC04 treats PARLEY_VOUS_HC04_REQUEST_PATH as a request-path channel, but the zero-argument check never reads that variable or any argv path.",
    "notes": "HOME/XDG/cwd decoys were executed against the public function. CLI argument syntax is T8b2.",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:crates/parley-vous/tests/host_context.rs#L68-L75@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "moriarty.md M-F-2"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-14",
    "mechanism": "Isolated HC04 harness writes a decoy tree and evaluates a different empty injected home, without presenting HOME/XDG/cwd/request channels.",
    "notes": "Production HC04, not this harness, demonstrated the named channels. Distinct from F-8's README overstatement; related mechanism retained for the harness itself.",
    "severity": "LOW",
    "sources": [
      "repo:crates/parley-vous/src/host_context/tests.rs#L235-L241@e4a8d05f0db17a4d8232dd8b7e128dc398366fd5",
      "holmes.md H-C-9"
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
    "text": "F-1 through F-7 are WITHDRAWN as repaired at e4a8d05f after independent recheck. Disposition ACCEPTED records no remaining repair obligation."
  },
  {
    "id": "RUL-2",
    "text": "Watson first W-F-1 and W-F-3 HIGH severities are not retained. The production demonstration was executed and passed. Remaining reader and CI gaps are F-8 and F-9 at MODERATE FOLLOW_UP."
  },
  {
    "id": "RUL-3",
    "text": "Holmes H-C-20 bun test UNRESOLVED is superseded. The first front-office retry staged packaged Wasm and a native addon and passed 2103 with 0 fail, but skipped Wasm boundary suites because PARLEY_VOUS_WASM_MODULE and PARLEY_VOUS_WIT_JSON were unset. A later front-office run set those variables, PARLEY_VOUS_REQUIRE_WASM=1, and the native addon: evidence/front-office/bun-full/bun-test.txt shows 2580 pass, 2 skip, 0 fail, exit 0; bun-check and bun-typecheck exit 0. Saved CI rollup evidence/front-office/ci/pr-status.json at e4a8d05f shows checks, cargo, and generate SUCCESS. bun-gates.txt remains a failed earlier run: 2019 pass, 84 fail, exit 1. E-4 records the original overstatement."
  },
  {
    "id": "RUL-4",
    "text": "No open CRITICAL or HIGH finding remains. No REQUIRED_REPAIR or INVESTIGATE obligation remains for this scoped decision."
  },
  {
    "id": "RUL-5",
    "text": "Fresh blind code pass: Round 2 Holmes and Moriarty were commissioned without Round 1 findings, sibling testimony, or PR review comments. Front office had prior-round exposure."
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
    "disposition": "RETAIN_IN_SPECIALIZED_SUITE",
    "id": "P-1",
    "notes": "Linux root ephemeral passwd users. Executed three times in this case.",
    "origin": "production demonstration script"
  },
  {
    "disposition": "PROMOTE",
    "id": "P-2",
    "notes": "Already maintained isolated evaluator tests.",
    "origin": "lib host_context corpus tests"
  },
  {
    "disposition": "PROMOTE",
    "id": "P-3",
    "notes": "Already maintained; oracle weakens if host.json exists (F-10).",
    "origin": "default production negative tests"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-4",
    "notes": "PROPOSED trybuild; not validated as a maintained test.",
    "origin": "public API compile-fail probes"
  },
  {
    "disposition": "RETAIN_IN_SPECIALIZED_SUITE",
    "id": "P-5",
    "notes": "Retry passed; first 0700 stage archived.",
    "origin": "Moriarty production-path adversarial probes"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-6",
    "notes": "PROPOSED; sequential lifecycle held.",
    "origin": "Moriarty lifecycle refusal"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-7",
    "notes": "Does not call parley-vous.",
    "origin": "independent serde uniqueness oracle"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-8",
    "notes": "Failed with config_absent as required.",
    "origin": "known-bad ignored positive controls"
  },
  {
    "disposition": "PROMOTE",
    "id": "P-9",
    "notes": "Corpus integrity only; not the host check.",
    "origin": "bun OG-51 corpus tests"
  },
  {
    "disposition": "PROMOTE",
    "id": "P-10",
    "notes": "Front-office bun-full passed 2580/0 fail with Wasm module, WIT JSON and native addon; bun check and typecheck exit 0. Saved CI rollup: checks, cargo, generate SUCCESS at this head. Workspace clippy was not re-run locally; CI cargo SUCCESS is the workspace clippy evidence. The earlier bun-retry skipped Wasm suites; E-4/E-6.",
    "origin": "repository fmt/clippy/crate/bun gates"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-11",
    "notes": "Setup failure, not diagnostic RED. Later bun-retry passed without Wasm env vars; bun-full then ran the Wasm suites.",
    "origin": "bun test without Wasm/native"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-12",
    "notes": "locked missing lockfile; offline rustup; stage 0700; yanked serde pin.",
    "origin": "faulty probe setups"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-13",
    "notes": "BLOCKED in getrandom; UnsupportedPlatform remains SOURCE-only.",
    "origin": "wasm32 check of parley-vous"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-14",
    "notes": "ConfigAbsent with real and poisoned env; not the Linux positive.",
    "origin": "Darwin zero-argument negative call"
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "Host check is a single evaluation.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": "M-A-7",
    "notes": "Later 0644 and enabled=false dominated a prior establishment.",
    "outcome": "NOT_REPRODUCED",
    "row": "Saved positive evidence",
    "status": "EXERCISED"
  },
  {
    "attempts": "H-A-3 H-A-4 H-A-9 M-A-3 M-A-4",
    "notes": "Untested: live setuid, Darwin production positive, Wasm runtime.",
    "outcome": "NOT_REPRODUCED of a contract break",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "attempts": "H-A-6 SOURCE CLI",
    "notes": "T8b2 wiring out of scope.",
    "outcome": "command does not consult the check",
    "row": "CLI and recovery commands",
    "status": "EXERCISED"
  },
  {
    "attempts": "fmt clippy crate tests bun-full CI",
    "notes": "Local bun-full: 2580 pass, 2 skip, 0 fail, with PARLEY_VOUS_WASM_MODULE and PARLEY_VOUS_WIT_JSON set. generate:check not re-run locally; saved CI generate SUCCESS. Saved CI checks and cargo SUCCESS. Local wasm-tools 1.263.0 on Darwin: component new, component targets --world core, and declared/embedded WIT diff all exit 0 against the pinned module. E-7.",
    "outcome": "passed",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
[
  "Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.",
  "READY is scoped to #580 / T8b1 at e4a8d05f. T8b2 wiring is excluded.",
  "Coverage limits: Darwin production positive not executed; live setuid not executed; UnsupportedPlatform SOURCE-only; Linux demonstration is one arm64 container architecture; historical RED not re-executed; CI job logs were not opened line by line; Darwin wasm-tools tarball was not checksum-pinned to a published digest.",
  "Merge authorization remains with the code owner after repository merge-gate requirements.",
  "First decision check recommended revise and recheck of the bun-gate record. Recheck of edition 48a16064 recommended issue as drafted, with a non-blocking note that the local wasm-tools failure sentence lacked a transcript. This edition records E-7 and the later passing local wasm-tools run."
]
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
