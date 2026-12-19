<!-- case-input-sha256: e793090f23229bfa0c36ed517701cbad36b48b60d073408b5a3b703ab277e016 -->

# Case pr-664-r4-94338ef9

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue 217: examples/hello/typescript is built, run, and its stdout, stderr and receipt pass the doctor",
    "Issue 217: the test builds and runs it and the doctor reports conforming",
    "Issue 217: the tool depends on the migrated package from #243, installed from its packed artifact, not a workspace link",
    "Issue 217: CHANGELOG under Unreleased documents the example",
    "Spec 3.2: a program MUST document where it checks its arguments",
    "Spec 2.2: a program that supplies inv MUST document its derivation and its scope",
    "Prior CHANGES_REQUIRED findings are rechecked on the examined head"
  ],
  "audience": [
    "pull request author and reviewers",
    "maintainers deciding merge",
    "consumers following examples/hello/typescript/README.md",
    "operators running hello-typescript"
  ],
  "author_overlap": "NONE",
  "authorized_actions": [
    "inspect",
    "run bounded probes and repository gates",
    "write case files outside the subject",
    "post the Baker Street report and formal review on pull request 664"
  ],
  "authorized_tools": [
    "git",
    "gh",
    "bun",
    "npm",
    "python3.13",
    "baker-street scripts"
  ],
  "budget": "Round 4 exceeds the default budget of 2. Round 3 left no open CRITICAL or HIGH finding. The requester asked for this examination. The commissioned head advanced, so the current head was reassessed before a current decision.",
  "capabilities": "No fresh contexts. Sequential labeled passes. Fresh blind pass not performed.",
  "case_id": "pr-664-r4-94338ef9",
  "evidence_locations": [
    "$TMPDIR/…",
    "https://github.com/flyingrobots/parley-vous/pull/664"
  ],
  "exclusions": [
    "Do not merge, push commits to the PR branch, edit the branch, or resolve review threads",
    "Wesley lowering of hello.graphql was not run"
  ],
  "execution": "Read-only subject worktree. Scratch clone and consumer directories. Network for GitHub metadata and npm pack/install as the repository test requires.",
  "phase": "decision-check",
  "plain": true,
  "prior_case": {
    "case_id": "pr-664-r3-074d2cec",
    "reviewed_head": "074d2cec515db44add2aae53e4872553f93bcc68"
  },
  "requested_decision": "Whether the repair addresses the prior CHANGES_REQUIRED findings and whether the pull request meets issue 217 acceptance.",
  "review_basis": {
    "from_head": "074d2cec515db44add2aae53e4872553f93bcc68",
    "method": "DELTA_ANCESTOR",
    "to_head": "94338ef983c479c304643a978d9345187210e247"
  },
  "review_series": "github:flyingrobots/parley-vous/pull/664",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 4,
  "round_budget": 2,
  "scope": "DELTA_ANCESTOR from 074d2cec515db44add2aae53e4872553f93bcc68 to 94338ef983c479c304643a978d9345187210e247; changed hunks; contracts, callers and tests they touch; every prior finding rechecked; issue 217 acceptance.",
  "sealed_basis": {
    "base": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "commissioned_head": "074d2cec515db44add2aae53e4872553f93bcc68",
    "dirty_inputs": "NONE on the worktree at issue preparation",
    "head": "94338ef983c479c304643a978d9345187210e247",
    "merge_base": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "origin_main_observed": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "pr": 664,
    "pr_body_sha256": "1bb9e0bd27db46d546ab7c73bd790f3594338a5fda5faaf7c5a2607bd808bbf2",
    "pr_title": "feat(examples): add TypeScript hello-world tool on packed parley-vous (#217)",
    "repository": "flyingrobots/parley-vous",
    "runtime": {
      "bun": "1.4.5",
      "host": "Darwin 25.6.0 arm64",
      "python": "3.13.15"
    },
    "wasm_sha256": "80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4"
  },
  "separation": "Watson first was not blind. Later passes saw earlier papers. Prior public cases were read as data, not as proof.",
  "target": "flyingrobots/parley-vous pull request 664. Commissioned seal 074d2cec515db44add2aae53e4872553f93bcc68. Current examined head 94338ef983c479c304643a978d9345187210e247. Closes flyingrobots/parley-vous#217.",
  "tier": "focused",
  "timestamp": "2026-12-19T08:45:00Z",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 4
- LOW: 6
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
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-1",
    "mechanism": "The example README told a consumer to install the packed artifact, then printed only build and run commands that do not install the package.",
    "notes": "Rechecked on the current head. Listings 1-3 and 5, with WASM set to the pin-matching module, exited 0 and the doctor passed.",
    "severity": "MODERATE",
    "sources": [
      "repo:examples/hello/typescript/README.md#L12-L90@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "evidence/listings/"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "The first maintained test checks SDL, JSON Schema, and now the README derivation strings, by substring or property presence.",
    "notes": "Current files agree, and this case independently recomputed the documented hashes. The weak oracle does not prevent READY.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/hello-typescript.test.ts#L76-L108@4d6812ca2b60265b6623d483823a3d0b69eef5df"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-3",
    "mechanism": "A rejected greet recorded the successful default interpretation and reused the default inv.",
    "notes": "Rechecked. greet --nope exited 3 with startup.arguments_invalid, no stdout, no receipt, and no inv.",
    "severity": "MODERATE",
    "sources": [
      "repo:examples/hello/typescript/src/index.ts#L68-L91@26f4da9551d0157544a2ddbbb8a136553d1fcb57",
      "evidence/cli/greet-nope/"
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
    "mechanism": "The example program did not document where it checks its arguments.",
    "notes": "Rechecked. The page names the pre-bootstrap check, exit 3, and the discovery exception. Executed rejection matched.",
    "severity": "MODERATE",
    "sources": [
      "repo:examples/hello/typescript/README.md#L62@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "repo:CHANGELOG.md#L12@52a31b3b2e67f5ac630bd3ee4530a71750e27271"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-5",
    "mechanism": "The hello program supplied inv without documenting derivation or scope on the example page.",
    "notes": "Open at commissioned head 074d2cec, where the README blob was 02dce49d50a6f0f4ff511cb1f5a1856e96987a62 and had no derivation section. On 94338ef the page states SHA-256, the preimage, tool scope, empty inputs, and hashes that matched receipts. Listing 2 copies that page.",
    "severity": "MODERATE",
    "sources": [
      "repo:examples/hello/typescript/README.md#L64-L76@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "repo:spec/parley-vous-v0.3.md#L299-L301@a9ac831a9ae58556018c8062dd0b73b75208680f",
      "evidence/cli/matrix.json"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-6",
    "mechanism": "The README closing sentence said the test runs greet and --schema, omitting greet --nope.",
    "notes": "The current closing sentence names greet, greet --nope, and --schema.",
    "severity": "LOW",
    "sources": [
      "repo:examples/hello/typescript/README.md#L92@ce25cc7e312228f074ebafc6d1f75cb1235301a0"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-7",
    "mechanism": "The pull request description omitted rejection, exit 3, and inv.",
    "notes": "The current description names packed install, inv derivation and scope, rejected greet exit 3, and the discovery exception.",
    "severity": "LOW",
    "sources": [
      "pr-body sha256 1bb9e0bd27db46d546ab7c73bd790f3594338a5fda5faaf7c5a2607bd808bbf2"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-8",
    "mechanism": "The README said without qualification that an unrecognised argument exits 3, although --help or --schema makes the call discovery.",
    "notes": "The page now says --help and --schema are read first. Those two calls exited 0 and wrote receipts.",
    "severity": "LOW",
    "sources": [
      "repo:examples/hello/typescript/README.md#L62@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "evidence/cli/greet-nope-help/",
      "evidence/cli/greet-nope-schema/"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-9",
    "mechanism": "After Listing 2 copies only the example directory, the page's relative links to the spec, package README, and Architecture do not resolve.",
    "notes": "A copied reader who clicks those links cannot open the files. The derivation and install steps remain on the copied page, so spec 2.2 documentation is still present. Not REQUIRED_REPAIR.",
    "severity": "LOW",
    "sources": [
      "repo:examples/hello/typescript/README.md#L16-L66@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "copied consumer README link resolution"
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
    "mechanism": "The example page names --help and --schema as discovery flags and does not name -h, which the writer also treats as help.",
    "notes": "-h exited 0 as help. The package README names -h. The omission does not make the documented --help or --schema claims false.",
    "severity": "LOW",
    "sources": [
      "repo:examples/hello/typescript/README.md#L62@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "evidence/cli/h/"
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
    "ruling": "Round 4 exceeds the default budget of 2. The posted Round 3 case had CRITICAL 0 and HIGH 0. No Referral is required. The requester authorized this examination.",
    "subject": "round budget and referral"
  },
  {
    "id": "RUL-2",
    "ruling": "The commissioned head 074d2cec is historical. F-5 was open there. The current decision is for 94338ef after reassessment of the delta and prior findings.",
    "subject": "subject identity"
  },
  {
    "id": "RUL-3",
    "ruling": "F-1, F-3, F-4, F-5, F-6, F-7 and F-8 are withdrawn on the current head after independent recheck. F-2 remains FOLLOW_UP LOW.",
    "subject": "prior findings"
  },
  {
    "id": "RUL-4",
    "ruling": "Local packed build, run, doctor, non-link install, and Unreleased CHANGELOG hold on this head. CI is observed separately and is not treated as proof of the findings.",
    "subject": "issue 217 acceptance"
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
  "F-2",
  "F-9",
  "F-10"
]
```

## Probe triage

```json
[
  {
    "disposition": "ARCHIVE",
    "id": "P-1",
    "notes": "CLI matrix retained as investigative evidence."
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-2",
    "notes": "Optional hash lock with F-2; proposed, not validated as a maintained test."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-3",
    "notes": "c24f9282 RED for the documentation assertion."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-4",
    "notes": "Placeholder Wasm control."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-5",
    "notes": "Full local bun test host-limited."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "The example has no poll or retry loop",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "M-A-1"
    ],
    "notes": "Successful receipts compared with later rejected calls",
    "row": "Saved positive evidence",
    "status": "EXERCISED"
  },
  {
    "attempts": [
      "M-A-3",
      "M-A-4"
    ],
    "notes": "Receipt inv compared with independent hashes",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "attempts": [
      "M-A-1",
      "M-A-5",
      "M-A-6"
    ],
    "notes": "Packed CLI, listings, discovery, dry-run",
    "row": "CLI and recovery commands",
    "status": "EXERCISED"
  },
  {
    "attempts": [
      "gates"
    ],
    "notes": "hello test, bun run check, and bun run typecheck exited 0. Full local bun test exited 1 on host-capability failures.",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change. Fresh blind pass not performed. Commissioned head 074d2cec remains historical CHANGES_REQUIRED for F-5. Current head 94338ef meets the examined acceptance. Follow-ups F-2, F-9 and F-10 do not withhold READY. GitHub checks on this head later completed success, including the checks job. That observation is not proof of the findings."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
