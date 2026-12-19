<!-- case-input-sha256: fdba1d763f4875d38df8a138cb3e5f9504a8abb9fc0d476b1512d6b08cdb226e -->

# Case baker-street-pr-664-round-1

Decision: CHANGES_REQUIRED.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue 217: examples/hello/typescript is built, run, and its stdout, stderr and receipt pass the doctor in CI",
    "Issue 217: a minimal tool with one result message declared in SDL; build, run, and examine the artifacts in bun test",
    "Issue 217: the test builds and runs it and the doctor reports conforming",
    "Issue 217: the tool depends on the migrated package from flyingrobots/parley-vous#243, installed from its packed artifact (not a workspace link)",
    "Issue 217: CHANGELOG under Unreleased",
    "A consumer following the example README can install, run, and doctor the tool",
    "No confirmed finding that violates evidence fidelity, privacy, identity or a published contract"
  ],
  "audience": [
    "PR author and reviewers",
    "maintainers merging to main",
    "consumers of examples/hello/typescript",
    "CI operators"
  ],
  "authorized_actions": "Review, bounded probes, case files, post Baker Street case to PR 664",
  "authorized_tools": "Read, search, shell, gh, bun, python3.12, baker-street scripts",
  "budget": "One focused sequential review",
  "capabilities": "No fresh subagent contexts; sequential labeled passes",
  "case_id": "baker-street-pr-664-round-1",
  "evidence_locations": [
    "$TMPDIR/…",
    "https://github.com/flyingrobots/parley-vous/pull/664"
  ],
  "execution": "Scratch exports and a temporary worktree staging of Wasm and native addon, later removed",
  "phase": "decision-check",
  "plain": false,
  "prior_case": "NONE",
  "requested_decision": "Whether PR 664 at the current head satisfies issue 217 acceptance and is ready to merge",
  "review_series": "github:flyingrobots/parley-vous/pull/664",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 1,
  "scope": [
    "PR 664 example, test, changelog, README, packed install path, doctor examination, CI checks job"
  ],
  "sealed_basis": {
    "base": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "dirty_inputs": "NONE on the worktree after staged Wasm and native files were removed",
    "head": "928430e2bf1490a1b3cc74cebe9efb98ea5c4c02",
    "merge_base": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "originally_requested_head": "fdfa3911fb0c7f0e0cce8a8022cafe3c8a47009a",
    "pr": 664,
    "repository": "flyingrobots/parley-vous",
    "wasm_sha256": "80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4"
  },
  "separation": "Watson first disclosed prior sealing exposure; later passes saw earlier papers",
  "target": "flyingrobots/parley-vous pull request 664 at head 928430e2bf1490a1b3cc74cebe9efb98ea5c4c02, closes flyingrobots/parley-vous#217",
  "tier": "focused",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 1
- LOW: 1
- INFORMATIONAL: 0
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-1"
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
    "decision_relevance": "The example exists to be run. Issue 217 requires the tool to be built, run, and doctored. The maintained test does that; the example's own instructions do not let a consumer repeat it.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "impact": "A consumer following the example page builds successfully, then fails to import parley-vous/write, or npm-installs unpublished parley-vous@0.1.0 and receives 404. The same reader cannot tell how to capture stdout, stderr, and the receipt for the doctor command the page names.",
    "mechanism": "The example README tells the consumer to install the packed parley-vous artifact, then prints only bun run build and bun run dist/hello.js, and a doctor command that assumes captured files at the repository root.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:examples/hello/typescript/README.md#L15-L28@928430e2bf1490a1b3cc74cebe9efb98ea5c4c02",
      "evidence/moriarty/readme-build.stdout",
      "evidence/moriarty/run-in-tree/stderr.jsonl",
      "evidence/moriarty/npm-install-registry.stderr.redacted"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Does not prevent this decision: current artifacts match, and issue 217's runtime acceptance is met by the packed-run test.",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "impact": "A later SDL/schema drift that still accepts the emitted greeting would not fail the first test. Current files agree under an independent checklist. The second test fails if the emitted greeting violates the schema.",
    "mechanism": "The first maintained test checks the SDL and JSON Schema by substring and property presence, not by agreement of constraints.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:scripts/hello-typescript.test.ts#L76-L87@928430e2bf1490a1b3cc74cebe9efb98ea5c4c02",
      "evidence/moriarty/mutant-schema.stderr",
      "evidence/moriarty/schema-sdl-compare.json"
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
      "REPORTED"
    ],
    "id": "C-1",
    "proposition": "The packed-artifact hello test builds, runs, and the doctor reports conforming"
  },
  {
    "assessment": "REFUTED",
    "basis": [
      "EXECUTED"
    ],
    "id": "C-2",
    "proposition": "A consumer can follow the example README to a working run"
  }
]
```

## Path to READY

```json
[
  "F-1"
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
    "attempt": "M-A-1 README build/run",
    "disposition": "ARCHIVE",
    "id": "P-1",
    "rationale": "Review evidence of the documentation defect"
  },
  {
    "attempt": "M-A-2 registry install",
    "disposition": "ARCHIVE",
    "id": "P-2",
    "rationale": "Unpublished package is already stated on the library README"
  },
  {
    "attempt": "M-A-3 packed greet and schema",
    "disposition": "PROMOTE",
    "id": "P-3",
    "rationale": "Already expressed by scripts/hello-typescript.test.ts for --name world and --schema"
  },
  {
    "attempt": "M-A-4 argument errors",
    "disposition": "ARCHIVE",
    "id": "P-4",
    "rationale": "Conforming error runs; not required by issue 217"
  },
  {
    "attempt": "M-A-5 schema minLength mutant",
    "disposition": "ARCHIVE",
    "id": "P-5",
    "rationale": "Calibration of the existing stderr oracle"
  },
  {
    "attempt": "M-A-6 relative entry path",
    "disposition": "ARCHIVE",
    "id": "P-6",
    "rationale": "Faulty probe"
  },
  {
    "attempt": "git-less export full bun test",
    "disposition": "ARCHIVE",
    "id": "P-7",
    "rationale": "Faulty setup: no .git and no native addon"
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "The example has no retry loop",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No saved-evidence identity decision",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "maintained packed-install test"
    ],
    "property": "installed package is the packed tarball and Wasm pin matches",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "attempts": [
      "M-A-3",
      "M-A-4"
    ],
    "property": "greet, --schema, invalid arguments",
    "row": "CLI and recovery commands",
    "status": "EXERCISED"
  },
  {
    "attempts": [
      "bun test",
      "bun run check",
      "bun run typecheck",
      "CI checks"
    ],
    "property": "repository gate",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"Required repair R-1: rewrite examples/hello/typescript/README.md so a consumer can pack/install parley-vous, build, run, capture stdout/stderr/receipt, and run the doctor. Follow-up R-2: lock SDL/schema agreement in the test. Fresh blind code pass not performed: no fresh context was available. Valid only for the recorded artifacts, environment, and examined scope."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
