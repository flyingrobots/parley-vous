<!-- case-input-sha256: 1b0c4a3f94e1162cf3bcef2880a2dbb65d347af1bfc0c0f864dde781a7bc7941 -->

# Case baker-680-r1

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue flyingrobots/parley-vous#470 acceptance: a release-workflow fixture or recorded staging run proves the configured checkout provides the history needed for pin ancestry checks.",
    "Issue 470 definition of done: the finding has a retained disposition and the acceptance witness passes.",
    "Issue 470 risks: a check may pass without observing the reported behavior; require a witness that distinguishes the expected outcome.",
    "Repository AGENTS.md checks and rules that apply to this change, including that bun test is the TypeScript and Python suite gate and that libraries and tooling must not redefine the protocol.",
    "Judge the change against those criteria. The pull request body, comments, and earlier session conclusions are evidence, not the verdict."
  ],
  "audience": [
    "the pull request author and maintainers of flyingrobots/parley-vous",
    "release operators who run the TypeScript package release workflow",
    "maintainers who rely on bun test as the repository gate"
  ],
  "authorized_actions": [
    "inspect the sealed worktree and saved snapshots",
    "run bounded probes in case-owned scratch under $TMPDIR/…",
    "write case files only under $TMPDIR/…",
    "after the checked case is issued, file reports with scripts/file_report.py, push only baker-street/pr-680, and post the case comment and formal review"
  ],
  "authorized_tools": [
    "read, grep, glob, and shell inspection of the sealed worktree",
    "git, bun, python, and gh for bounded probes and GitHub evidence",
    "Baker Street packet and case builders"
  ],
  "budget": {
    "probes": "bounded local git clones and the focused release tests; no production release and no tag push",
    "reading": "the sealed diff, the sanity workflow, the pin ancestry check, the new fixture, issue 470, and the repository rules that the change touches",
    "stop": "when the scoped acceptance decision is supported or a decision-critical question remains unresolved"
  },
  "capabilities": {
    "bounded_execution": "local shell; isolation is process-level, not a sandbox",
    "continuation_of_same_agent": "observed: Watson recall resumed the first-deposition context",
    "fresh_contexts": "observed: three initial inquiries and a planned fresh checker ran as separate Task contexts",
    "preference_reader": "python3.13 prepared the header; no .bakerstreetrc at the subject worktree root",
    "remote_operations": "gh authenticated reads succeeded, including a saved gh pr checks transcript; evidence-branch push is authorized and not yet attempted at issue time",
    "separate_worktrees": "observed: detached worktree at $TMPDIR/… on the sealed head"
  },
  "case_id": "baker-680-r1",
  "evidence_locations": {
    "holmes": "$TMPDIR/…",
    "moriarty": "$TMPDIR/…",
    "papers": "$TMPDIR/…",
    "snapshots": "$TMPDIR/…",
    "subject": "$TMPDIR/…",
    "watson": "$TMPDIR/…"
  },
  "execution": {
    "cleanup": "case files left in place",
    "credentials": "not inspected; GitHub commands used the login profile",
    "forbidden_writes": [
      "$TMPDIR/…",
      "~/git/parley-vous",
      "the feature branch feat/470-sanity-fetch-depth"
    ],
    "limits": "bounded local commands; sibling inquiries preserved command, cwd, stdout, stderr, and exit status",
    "network": "GitHub reads for snapshots and later identity rechecks; probes stayed local. No tag, release, or package publish.",
    "read_mounts": [
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "write_mounts": [
      "$TMPDIR/…"
    ]
  },
  "phase": "issued case",
  "plain": false,
  "preference_preparation": "python3.13 -m scripts.prepare_header --repository $TMPDIR/… --header $TMPDIR/… --case-root $TMPDIR/… .bakerstreetrc absent; explicit header tier focused and write_directory $TMPDIR/…",
  "prior_case": "NONE",
  "requested_decision": "Whether pull request 680 at the sealed head meets issue 470 acceptance and the repository rules in AGENTS.md, issued as exactly one canonical Baker Street decision.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/680",
  "round": 1,
  "round_budget": 2,
  "scope": {
    "exclude": [
      "merging, closing the issue, editing the feature branch, or repairing the change",
      "unrelated open review findings outside issue 470",
      "a reader or bun test failure caused only by a missing packages/parley-vous/core/parley-vous.wasm in a fresh worktree"
    ],
    "include": [
      "the pull request diff at the sealed head against the recorded base",
      "the TypeScript release workflow sanity checkout and the pin ancestry check it must support",
      "scripts/release.test.ts and related pin-ancestry tests and workflow fixtures",
      "issue 470 acceptance and the cited original finding",
      "repository checks named in AGENTS.md that this change can affect"
    ]
  },
  "sealed_basis": {
    "base": "7243fc48b55b0362a180f760a442feb9ad91cd95",
    "base_ref": "main",
    "dirty_or_untracked": [],
    "head": "76e5d1f225f0d9edd623205c69a1d2e9f92f3177",
    "merge_base": "7243fc48b55b0362a180f760a442feb9ad91cd95",
    "origin_main_at_review": "d5349b9d5e1d354f8a35958bc67d0f75b7cc28ae",
    "origin_main_merge_base": "7243fc48b55b0362a180f760a442feb9ad91cd95",
    "requested_commit_matches_worktree": true,
    "review_basis": "FULL",
    "worktree": "$TMPDIR/…"
  },
  "separation": {
    "actual": "Holmes, Watson, and Moriarty ran in separate contexts and were instructed not to read sibling testimony. Watson recall then received the frozen first deposition, both other testimonies, and provisional findings. The front office reconciled after those returns.",
    "author_overlap": "the front office did not author the change",
    "prior_exposure": "investigators declared workspace-memory exposure; they re-read sealed evidence and did not adopt earlier notes as the verdict"
  },
  "target": {
    "branch": "feat/470-sanity-fetch-depth",
    "closes": "flyingrobots/parley-vous#470",
    "kind": "github_pull_request",
    "pull_request": 680,
    "repository": "flyingrobots/parley-vous",
    "requested_head": "76e5d1f225f0d9edd623205c69a1d2e9f92f3177",
    "url": "https://github.com/flyingrobots/parley-vous/pull/680"
  },
  "tier": "focused",
  "timestamp": "2026-12-19T13:36:00Z",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 0
- LOW: 3
- INFORMATIONAL: 2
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
    "decision_relevance": "Does not by itself fail issue 470 acceptance after C-11 is supported. Naming remains a follow-up.",
    "disclosure": "DISCLOSED in part by the pull request body; the fixture name itself over-reads the steps",
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "impact": "A maintainer who reads only the test name may treat a green fixture as proof that the runner checkout contained the pin objects. The YAML assertion still distinguishes omitted or non-zero fetch-depth. The pull request body states that the checkout already fetches full history and that the test asserts the toy-clone pair.",
    "intentionality": "UNKNOWN",
    "mechanism": "The new fixture's name can be read as proving that the configured sanity checkout provided pin history, while the fixture inspects YAML fetch-depth and a separate toy clone.",
    "origin": "INTRODUCED",
    "prevalence": "this fixture",
    "raised_by": "watson",
    "related": [
      "W-F-1",
      "H-C-11",
      "C-10",
      "C-11"
    ],
    "severity": "LOW",
    "severity_rationale": "The over-read is real, but no live checkout defect is shown, and issue 470 allows a release-workflow fixture. REL-8 holds workflow shape because a workflow cannot be run from a pull request.",
    "sources": [
      "repo:scripts/release.test.ts#L346-L378@76e5d1f225f0d9edd623205c69a1d2e9f92f3177",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Does not show that the sealed configured checkout lacks pin history.",
    "disclosure": "UNDISCLOSED in the fixture text",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "impact": "At a later edit that adds a second sanity checkout with the action default, bun test could again see a shallow tree while this fixture still reports fetch-depth 0 on the first checkout. At the sealed head sanity has one checkout, so the trigger is absent.",
    "intentionality": "UNKNOWN",
    "mechanism": "The new fixture inspects only the first sanity actions/checkout@ step. A later default checkout can replace the tree while the fixture still passes.",
    "origin": "INTRODUCED",
    "prevalence": "sealed sanity job has one checkout; the later-checkout trigger was observed only in a scratch mutant",
    "raised_by": "moriarty",
    "related": [
      "M-F-1"
    ],
    "severity": "INFORMATIONAL",
    "severity_rationale": "No adverse consequence is present in the sealed workflow. The hole is completeness under a later edit.",
    "sources": [
      "repo:scripts/release.test.ts#L354-L355@76e5d1f225f0d9edd623205c69a1d2e9f92f3177",
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Does not fail a reader who has the body.",
    "disclosure": "DISCLOSED to pull-request readers by the body; the issue snapshot still states the original outcome",
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "impact": "A reader who starts from the issue title and Closes #470, without the pull request body, may look for a fetch-depth edit that is not in the diff.",
    "intentionality": "UNKNOWN",
    "mechanism": "Issue 470's title and outcome still say to fetch history, while this pull request does not fetch more history than the sealed base.",
    "origin": "EXPOSED",
    "prevalence": "this issue and pull request",
    "raised_by": "watson",
    "related": [
      "W-F-2"
    ],
    "severity": "LOW",
    "severity_rationale": "The body and head commit disclose the actual change. The live fetch setting was already on the base.",
    "sources": [
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Not an issue 470 acceptance failure.",
    "disclosure": "DISCLOSED to anyone reading the workflow",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "impact": "A later editor who follows only the new comment might think full history is required only while sanity runs bun test. The older generate-history fixture would still fail if fetch-depth were dropped while generate:check remained.",
    "intentionality": "UNKNOWN",
    "mechanism": "The new sanity comment names bun test and pin ancestry, and does not name generate:check, which already required the same fetch-depth.",
    "origin": "INTRODUCED",
    "prevalence": "this workflow comment",
    "raised_by": "watson",
    "related": [
      "W-F-3"
    ],
    "severity": "LOW",
    "severity_rationale": "The comment is incomplete, not false. Pin ancestry is a true reason for the depth.",
    "sources": [
      "repo:.github/workflows/release-parley-vous.yml#L82-L83@76e5d1f225f0d9edd623205c69a1d2e9f92f3177",
      "repo:.github/workflows/release-parley-vous.yml#L154@76e5d1f225f0d9edd623205c69a1d2e9f92f3177",
      "repo:scripts/release.test.ts#L330-L343@76e5d1f225f0d9edd623205c69a1d2e9f92f3177"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Does not fail issue 470 acceptance.",
    "disclosure": "UNDISCLOSED on the test-plan page",
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "impact": "A maintainer of the release test plan cannot find the new case in that table. No identified wrong release or merge action follows from the omission.",
    "intentionality": "UNKNOWN",
    "mechanism": "docs/topics/release/test-plan.md does not name the new test. The older generate:check history test is also absent from that table.",
    "origin": "INTRODUCED for the new test; PRE_EXISTING for the older generate-history test",
    "prevalence": "the release test-plan table",
    "raised_by": "watson",
    "related": [
      "F-5 recall"
    ],
    "severity": "INFORMATIONAL",
    "severity_rationale": "No documentation contract in the examined issue or AGENTS.md required the row for this change. Operator-visible release procedure did not change.",
    "sources": [
      "repo:docs/topics/release/test-plan.md@76e5d1f225f0d9edd623205c69a1d2e9f92f3177",
      "$TMPDIR/…"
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
      "SOURCE",
      "EXECUTED"
    ],
    "evidence": "workflow lines 76-86 and 149; Holmes YAML parse; Moriarty M-A-2",
    "id": "C-1",
    "proposition": "At the sealed head, TypeScript sanity checks out with actions/checkout@v4 and fetch-depth 0, and runs bun test."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE"
    ],
    "evidence": "base workflow blob dde86592; sealed diff",
    "id": "C-2",
    "proposition": "The sealed base already configured that sanity checkout with fetch-depth 0. This pull request adds a comment and a fixture and does not change the depth."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "evidence": "scripts/release-check.test.ts RLC-18b; full-clone RLC-18b passed",
    "id": "C-3",
    "proposition": "bun test includes RLC-18b, which requires each package pin to name a present ancestral commit."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "evidence": "SCHEMA_SOURCE.commit in both packages; git merge-base --is-ancestor exit 0",
    "id": "C-4",
    "proposition": "Both packages pin 83dd6931ec980e295221e7a9dbbb89fb708fa0bf, an ancestor of the sealed head."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "EXECUTED"
    ],
    "evidence": "Holmes and Moriarty shallow RLC-18b failed with pin.commit_missing; full clones passed",
    "id": "C-5",
    "proposition": "A depth-1 clone of the sealed head cannot satisfy RLC-18b; a full clone can."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "evidence": "scripts/release.test.ts lines 346-378; focused test passed",
    "id": "C-6",
    "proposition": "The new fixture asserts YAML fetch-depth 0 and separately demonstrates toy-clone shallow versus full ancestry."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "EXECUTED"
    ],
    "evidence": "Holmes outputs/release-test.exit 0; Moriarty focused-release-test",
    "id": "C-7",
    "proposition": "bun test scripts/release.test.ts passed 21 tests, including the new fixture, on a full-history scratch clone of the sealed head."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "EXECUTED"
    ],
    "evidence": "Holmes outputs/mut-omit-pin-test.stderr; Moriarty logs/mut-omit-new-test.stderr",
    "id": "C-8",
    "proposition": "Omitting sanity fetch-depth fails the new fixture with Expected: 0 and Received: undefined."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "evidence": "release.test.ts generate-history test; omit-depth mutant failed that older test",
    "id": "C-9",
    "proposition": "The older generate:check history fixture already required sanity fetch-depth 0, because sanity runs generate:check."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "evidence": "fixture source; Moriarty M-A-11 and M-A-12",
    "id": "C-10",
    "proposition": "The new fixture does not execute actions/checkout, RLC-18b, or inspect this repository's pin objects."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE",
      "EXECUTED",
      "INFERENCE"
    ],
    "evidence": "Issue 470 allows a fixture or a recorded staging run. REL-8 and the release test plan record that a workflow cannot be run from a pull request, so release.test.ts holds workflow shape. The configured sanity checkout is fetch-depth 0. The new fixture fails when that depth is omitted or set to 1. Case probes independently showed that a depth-1 clone of this head fails RLC-18b and a full clone passes it.",
    "id": "C-11",
    "limits": "The fixture does not itself observe the resulting Git history of the configured checkout. No recorded staging run is in the change. Local clones are analogues of actions/checkout, not a GitHub Actions run. Those limits stay visible. They do not leave acceptance unresolved, because the issue named a fixture as sufficient and the repository's release-workflow tests hold shape.",
    "proposition": "Issue 470 acceptance is met at this head by a release-workflow fixture that proves the configured checkout provides the history needed for pin ancestry checks."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "EXECUTED",
      "REPORTED"
    ],
    "evidence": "Holmes and Moriarty focused runs; saved front-office transcript evidence/front/gh-pr-checks.txt; checker re-read of GitHub checks; bun test logs showing missing bundled module",
    "id": "C-12",
    "proposition": "The AGENTS.md focused gates this change can affect passed: scripts/release.test.ts, bun run check, and bun run typecheck. Full bun test on a fresh clone failed for the missing Wasm module, which this case excludes as a defect of this change. CI on the sealed head was observed passing by the front office's GitHub checks read."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE"
    ],
    "evidence": "diff of two files only",
    "id": "C-13",
    "proposition": "The change does not alter protocol schemas, libraries, or generated message types."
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
  "F-5"
]
```

## Probe triage

```json
[
  {
    "contract": "omit sanity fetch-depth fails the new fixture",
    "disposition": "ARCHIVE",
    "id": "P-1",
    "originating": "H-A-6 / M-A-7",
    "rationale": "The maintained fixture already failed this mutation. The probe is case evidence."
  },
  {
    "contract": "fetch-depth 1 fails the new fixture",
    "disposition": "ARCHIVE",
    "id": "P-2",
    "originating": "H-A-7 / M-A-8",
    "rationale": "The maintained fixture already failed with Received: 1."
  },
  {
    "contract": "omit depth fails the older generate-history fixture",
    "disposition": "ARCHIVE",
    "id": "P-3",
    "originating": "H-C-9 / M-A-9",
    "rationale": "The older maintained test already holds that YAML key for generate:check."
  },
  {
    "contract": "RLC-18b needs the pin commit present and ancestral",
    "disposition": "ARCHIVE",
    "id": "P-4",
    "originating": "H-A-3 / M-A-5 / M-A-6",
    "rationale": "RLC-18b is already maintained. Case clones are investigative evidence. A second shallow-clone suite is not justified."
  },
  {
    "contract": "toy depth-1 clone cannot answer parent ancestry; full clone can",
    "disposition": "ARCHIVE",
    "id": "P-5",
    "originating": "H-C-10 / M-A-4",
    "rationale": "The new fixture already contains this demonstration. The file:// control stays archived."
  },
  {
    "contract": "a later default sanity checkout should not leave the witness green",
    "disposition": "ARCHIVE",
    "id": "P-6",
    "originating": "M-A-10",
    "rationale": "The mutant showed a hole. A maintained-test repair is FOLLOW_UP and PROPOSED, not validated. The mutant stays archived."
  },
  {
    "contract": "the Git half does not observe the workflow",
    "disposition": "ARCHIVE",
    "id": "P-7",
    "originating": "M-A-11",
    "rationale": "This mutates the test to record a limit. It is not a product regression."
  },
  {
    "contract": "the fixture requires exact bun test and does not execute RLC-18b",
    "disposition": "ARCHIVE",
    "id": "P-8",
    "originating": "M-A-12",
    "rationale": "The maintained fixture already asserts bun test. RLC-18b non-execution is a recorded limit."
  },
  {
    "contract": "scripts/release.test.ts passes on the sealed head",
    "disposition": "ARCHIVE",
    "id": "P-9",
    "originating": "Holmes focused tests / M-A-3",
    "rationale": "That file is already the maintained suite."
  },
  {
    "contract": "sanity shape: one checkout, fetch-depth 0, bun test",
    "disposition": "ARCHIVE",
    "id": "P-10",
    "originating": "Holmes YAML parse / M-A-2",
    "rationale": "Source inspection and the maintained fixture already hold this shape."
  },
  {
    "contract": "bun run typecheck and bun run check",
    "disposition": "ARCHIVE",
    "id": "P-11",
    "originating": "H-A-5 / M-A-13",
    "rationale": "Both exited 0. These commands are already maintained gates."
  },
  {
    "contract": "full bun test",
    "disposition": "ARCHIVE",
    "id": "P-12",
    "originating": "H-C-15 / M-A-14",
    "rationale": "Runs exited 1 for the excluded missing Wasm module. Not a graduation."
  },
  {
    "contract": "pin-equals-HEAD can answer ancestry in a shallow clone",
    "disposition": "ARCHIVE",
    "id": "P-13",
    "originating": "M-A-15",
    "rationale": "Current pins are not HEAD. Limit recorded, not a current-head escape."
  },
  {
    "contract": "recorded staging sanity run",
    "disposition": "ARCHIVE",
    "id": "P-14",
    "originating": "M-A-17",
    "rationale": "NOT_ATTEMPTED. Tag push and release were forbidden. Issue 470 allows a fixture instead."
  },
  {
    "contract": "sealed identity",
    "disposition": "ARCHIVE",
    "id": "P-15",
    "originating": "M-A-1",
    "rationale": "Case setup evidence."
  },
  {
    "contract": "N/A faulty setup",
    "disposition": "ARCHIVE",
    "id": "P-16",
    "originating": "Moriarty missing node_modules RLC-18b",
    "rationale": "BLOCKED import of ajv is not diagnostic RED. Corrected by copying node_modules."
  },
  {
    "contract": "N/A faulty setup",
    "disposition": "ARCHIVE",
    "id": "P-17",
    "originating": "Moriarty typecheck before bun install",
    "rationale": "Missing secret-shapes after copying node_modules. Corrected by bun install."
  },
  {
    "contract": "N/A instrument limit",
    "disposition": "ARCHIVE",
    "id": "P-18",
    "originating": "M-A-16 run_mutant.py",
    "rationale": "BLOCKED on LICENSE/NOTICE symlinks. Scratch git apply was the corrected method."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "the change adds no poll, retry, clock, or collector loop",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "no saved receipt, revocation, or generation invalidation",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "H-A-3",
      "M-A-2",
      "M-A-5",
      "M-A-6",
      "M-A-15"
    ],
    "outcome": "full clone passed; depth-1 clone failed with pin.commit_missing",
    "property": "RLC-18b succeeds only when the pin commit is present and ancestral",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED",
    "untested": "GitHub Actions checkout of a real tag; a future pin equal to HEAD"
  },
  {
    "reason": "no CLI or recovery-command change",
    "row": "CLI and recovery commands",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "H-A-5",
      "M-A-3",
      "M-A-13",
      "M-A-14"
    ],
    "outcome": "those three passed; full bun test failed for missing Wasm",
    "property": "focused release tests, check, and typecheck pass; libraries do not redefine the protocol",
    "row": "Repository conventions",
    "status": "EXERCISED",
    "untested": "full bun test with the Wasm module present; generate:check Docker image"
  }
]
```

## Notes

```json
"Draft decision READY. Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change. Coverage limits: actions/checkout was not executed; no staging tag was run; full bun test with Wasm present was not repeated; origin/main later moved to d5349b9d and merge cleanliness with that later main was not re-executed in the inquiries. Follow-ups F-1 through F-5 are batched and do not withhold READY. No CRITICAL or HIGH finding is open. Path to READY is empty because the draft decision is READY. Investigator papers: evidence/holmes/HOLMES.md, evidence/watson/WATSON_FIRST.md, evidence/watson/WATSON_REPAIRS.md, evidence/moriarty/MORIARTY.md. ID map: W-F-1/H-C-11 -> F-1; M-F-1 -> F-2; W-F-2 -> F-3; W-F-3 -> F-4. Decision check: FRESH_AGENT recommended issue as drafted. Errata E-1 and E-2 appended; decision value unchanged. Issued READY."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
