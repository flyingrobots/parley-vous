<!-- case-input-sha256: 2761979d3fa7fbb41d277f9688f3be9a16f1794fa1845df59e36e8ab08e3b6c9 -->

# Case pr-664-r4-fresh-94338ef9

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue 217: examples/hello/typescript is built, run, and its stdout, stderr and receipt pass the doctor.",
    "Issue 217: the test builds and runs it and the doctor reports conforming.",
    "Issue 217: the tool depends on the migrated package from #243, installed from its packed artifact, not a workspace link.",
    "Issue 217: CHANGELOG under Unreleased documents the example.",
    "Spec 3.2: a program MUST document where it checks its arguments.",
    "Spec 3.2: a usage error found before the bootstrap line is a startup failure, exit 3, one startup.failed line, no receipt; one found after it is a command error, exit 2.",
    "Spec 5: the receipt head records the resolved interpretation after defaults.",
    "Spec 2.2: a program that supplies inv MUST document its derivation and its scope.",
    "Prior findings not WITHDRAWN, repaired findings, and named follow-ups are rechecked at this head."
  ],
  "audience": [
    "repository maintainers deciding merge of PR 664",
    "consumers following examples/hello/typescript/README.md",
    "operators running the hello-typescript greet CLI",
    "readers of a rejected greet's streams and receipts"
  ],
  "author_overlap": "NONE. The front office did not author the candidate.",
  "authorized_actions": [
    "Inspect sealed source and GitHub PR metadata",
    "Run bounded local probes in the case directory",
    "Post the review with scripts/file_report.py onto baker-street/pr-664 and edit the existing case comment in place",
    "Submit one formal review at the examined head"
  ],
  "authorized_tools": [
    "read files",
    "git read-only against the sealed worktree",
    "bun test / bun run check / bun run typecheck in a scratch copy",
    "bounded CLI probes of the packed example",
    "gh with the login home for metadata and filing",
    "python3.13 Baker Street scripts"
  ],
  "budget": "Focused Round 4. Round 4 exceeds the default budget of 2 because Round 3 recorded CRITICAL 0 and HIGH 0 and the requester authorized this examination.",
  "capabilities": {
    "bounded_execution": "local bun and process probes",
    "continuation": "Watson recall continued the first-deposition context",
    "fresh_contexts": "Task tool used for initial inquiries, blind pass, and decision check",
    "remote_operations": "gh authenticated",
    "worktrees_or_copies": "sealed detached worktree and scratch copies"
  },
  "case_id": "pr-664-r4-fresh-94338ef9",
  "evidence_locations": [
    "sealed subject worktree",
    "snapshots/",
    "front/frozen/",
    "front/probes/",
    "investigators/"
  ],
  "execution": {
    "author_worktree": "$TMPDIR/… not modified",
    "credentials": "not inspected",
    "experiments": "scratch copies under the case directory",
    "limits": "directory isolation, not a sandbox",
    "network": "GitHub fetch and local tarball install only",
    "subject_worktree": "read-only"
  },
  "identity_note": "The examined head remains 94338ef983c479c304643a978d9345187210e247. After the draft check, origin/main advanced to merge commit d930bed09d0ff04d64b7b2670d5402d995692472. This case examines the sealed head and does not re-decide the merge commit.",
  "phase": "issue",
  "plain": false,
  "prior_case": {
    "case_id": "pr-664-r3-074d2cec",
    "reviewed_head": "074d2cec515db44add2aae53e4872553f93bcc68"
  },
  "requested_decision": "Whether head 94338ef983c479c304643a978d9345187210e247 of pull request 664 is ready to merge into main for issue 217, after rechecking prior findings at this head.",
  "review_basis": {
    "from_head": "074d2cec515db44add2aae53e4872553f93bcc68",
    "method": "DELTA_ANCESTOR",
    "to_head": "94338ef983c479c304643a978d9345187210e247"
  },
  "review_series": "github:flyingrobots/parley-vous/pull/664",
  "reviewer_basis": "FRESH_AGENT",
  "round": 4,
  "round_budget": 2,
  "round_budget_note": "Before opening, the Round 3 case was read. It recorded CRITICAL 0 and HIGH 0, so no Referral was issued. Round 4 continued because no open CRITICAL or HIGH finding remained and the requester authorized this examination.",
  "scope": {
    "exclusions": [
      "Do not modify $TMPDIR/…",
      "Do not commit to or push the pull request branch",
      "Do not merge"
    ],
    "in": [
      "examples/hello/typescript",
      "scripts/hello-typescript.test.ts",
      "CHANGELOG Unreleased example entry",
      "PR 664 description claims for the example",
      "spec contracts the example claims to follow, especially 2.2, 3.2 and 5",
      "delta 074d2cec515db44add2aae53e4872553f93bcc68..94338ef983c479c304643a978d9345187210e247 and the contracts, callers and tests those hunks touch",
      "recheck of prior findings F-1 through F-8"
    ],
    "not_reexamined_as_full_pr": "DELTA_ANCESTOR: unchanged pull-request files outside the delta and its contracts were not fully re-audited"
  },
  "sealed_basis": {
    "author_worktree": "$TMPDIR/… HEAD 94338ef983c479c304643a978d9345187210e247 dirty 0; not modified",
    "base": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "dirty_tracked": "NONE observed in the sealed worktree",
    "github_baseRefOid": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "head": "94338ef983c479c304643a978d9345187210e247",
    "merge_base": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "merge_commit": "d930bed09d0ff04d64b7b2670d5402d995692472",
    "merged_at": "2026-12-19T09:17:57Z",
    "origin_main_at_issue": "d930bed09d0ff04d64b7b2670d5402d995692472",
    "origin_main_at_seal": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "pr_body_sha256": "4adcbe2e77abdeeb9a0183341c3951d023874bec3403f5ed75c9075320423bbd",
    "pr_state_at_issue": "MERGED",
    "pr_title": "feat(examples): add TypeScript hello-world tool on packed parley-vous (#217)",
    "preferences": ".bakerstreetrc absent at sealed worktree root; prepare_header applied ordinary defaults; plain false; tier focused",
    "runtime": "Darwin 25.6.0 arm64; bun 1.4.5; python 3.13.15",
    "untracked": "NONE observed in the sealed worktree",
    "wasm_pin": "80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4"
  },
  "separation": "Initial Watson was blind to prior findings. Holmes and Moriarty rechecked prior findings. A fresh combined blind pass saw only the pinned candidate, intended behaviour, and repository instructions. The earlier archived Round 4 papers were not used as this case.",
  "target": {
    "branch": "feat/217-hello-typescript-example",
    "github_baseRefOid": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "head": "94338ef983c479c304643a978d9345187210e247",
    "issue": 217,
    "merge_base": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "origin_main": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "pull_request": 664,
    "repository": "flyingrobots/parley-vous"
  },
  "tier": "focused",
  "timestamp": "2026-12-19T09:35:00Z",
  "write_directory": "case directory outside the subject checkout"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 2
- LOW: 12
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
    "notes": "Rechecked at this head. Listings 1 and 2 now pack both unpublished packages and install the tarballs outside the workspace. Front-office packed install recorded a non-symlink realpath outside the repository. The focused test asserts the same packed-artifact properties and passed. Listing 1's unmerged-head Wasm identity is F-13, not a reopening of the missing-install mechanism. No active obligation.",
    "severity": "LOW",
    "sources": [
      "repo:examples/hello/typescript/README.md#L12-L45@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "front/probes/cli/work-20261219T0905/tool/node_modules/parley-vous",
      "front/probes/hello-test.stderr"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "REPORTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "The first maintained test checks SDL and JSON Schema by substring and property presence rather than locking their agreement.",
    "notes": "Rechecked. Current SDL and JSON Schema agree under Holmes inspection and Moriarty's corrected oracle. A greeting minLength 1 to 0 mutation still left the first test passing, as Holmes reported. Issue 217 does not require a lowering lock. Current files agree, so the adverse-consequence rule does not make this a required repair. Origin PRE_EXISTING.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/hello-typescript.test.ts#L76-L87@4d6812ca2b60265b6623d483823a3d0b69eef5df"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-3",
    "mechanism": "When parseTarget fails, resolved still records target world, so a rejected greet --nope shares inv with a successful default greet.",
    "notes": "Front-office packed greet --nope exited 3, wrote empty stdout, one startup.failed line with startup.arguments_invalid, no receipt, and no inv. interpretGreet throws on parse failure and is the resolved callback. No active obligation.",
    "severity": "LOW",
    "sources": [
      "front/probes/cli/cases/greet-nope/summary via front/probes/cli/matrix.json",
      "repo:examples/hello/typescript/src/index.ts#L68-L75@26f4da9551d0157544a2ddbbb8a136553d1fcb57"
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
    "mechanism": "The example program does not document where it checks its arguments, although spec section 3.2 requires that documentation.",
    "notes": "The page now states that the tool checks greet arguments before the bootstrap line, unless the call is discovery. The remaining omission of the writer alias -h is F-8, not a missing location statement.",
    "severity": "LOW",
    "sources": [
      "repo:examples/hello/typescript/README.md#L62-L62@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "repo:spec/parley-vous-v0.3.md#L469-L473@a9ac831a9ae58556018c8062dd0b73b75208680f"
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
    "mechanism": "The hello program supplies inv and does not document its derivation or scope on the program page a consumer keeps.",
    "notes": "The Invocation identity section documents SHA-256 over canonical JSON of { tool, v, command, resolved, inputs: [{ path, role?, sha256 }] }, scope hello-typescript 0.1.0, and no declared inputs. Front office recomputed the three printed preimages and matched the published hashes. Live packed receipts recorded greet b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b, help a902fd00143f7f973a542c9751bb256699e89f8417d5a1e5cbf4af65fffa1aca, and schema 3a5f4c7d51c921d36c6c26eb433aa9b8fb93761a2055143b93ffba268bbcb354. Spec 2.2 documentation duty is met on the copied page. The weak substring lock is F-10, not an open F-5.",
    "severity": "MODERATE",
    "sources": [
      "repo:examples/hello/typescript/README.md#L64-L76@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "front/probes/inv-preimage-hashes.txt",
      "front/probes/cli/matrix.json"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-6",
    "mechanism": "README closing sentence said the focused test runs greet and --schema; the test also runs greet --nope.",
    "notes": "The closing sentence now names greet, greet --nope, and --schema. The test runs those argv.",
    "severity": "LOW",
    "sources": [
      "repo:examples/hello/typescript/README.md#L92-L92@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "repo:scripts/hello-typescript.test.ts#L245-L273@4d6812ca2b60265b6623d483823a3d0b69eef5df"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-7",
    "mechanism": "PR 664 description described the original packed-install plan and did not mention rejection, exit 3, or inv.",
    "notes": "The snapshotted body now names inv derivation and scope, and says a rejected greet exits 3 before the bootstrap line unless --help or --schema is present. The remaining -h omission is tracked with F-8. The overstatement of the documentation test is F-11.",
    "severity": "LOW",
    "sources": [
      "snapshots/pr-664.json body sha256 4adcbe2e77abdeeb9a0183341c3951d023874bec3403f5ed75c9075320423bbd"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "mechanism": "The discovery exception on the example page, changelog, and pull-request body names --help and --schema and omits the writer alias -h, while greet --nope -h is help discovery.",
    "notes": "Round 3 F-8 was an unqualified exit-3 sentence. The delta named --help and --schema. A token search found no flag -h on the example page or Unreleased changelog sentence; --help containing the letters -h is not that flag. Front-office packed greet --nope -h and greet -h exited 0 and wrote help inv a902fd00143f7f973a542c9751bb256699e89f8417d5a1e5cbf4af65fffa1aca. greet -- --help still exited 3. Disagreement preserved: Moriarty M-F-1 and Watson recall W-F-4 asked REQUIRED_REPAIR MODERATE under adverse-consequence clause (b); Holmes H-F-1 and the fresh blind pass treated the omission as not a merge-blocking contract break. Front office: spec 3.2 MUST is the location of the check, which is documented; spec 4.2 names --help and --schema, both named; issue 217 acceptance does not require enumerating writer aliases; typing -h yields help, the conventional result. Clause (a) is not met. Clause (c) is not met: the documented greet, rejection, --help and --schema paths work. Clause (b) is not established for this merge decision: the documented consumer path does not use -h, and an operator who types -h receives help rather than a failed greet. Default FOLLOW_UP. Severity LOW: incomplete alias list, documented primary flags work. Origin EXPOSED.",
    "severity": "LOW",
    "sources": [
      "repo:examples/hello/typescript/README.md#L62-L62@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "repo:CHANGELOG.md#L12-L12@52a31b3b2e67f5ac630bd3ee4530a71750e27271",
      "repo:crates/parley-vous-core/src/write/discovery.rs#L257-L262@e155d8c64cdcdb34a1a79983ec4325f06a886d33",
      "front/probes/cli/matrix.json",
      "front/probes/cli/cases/greet-nope-h/exit"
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
    "mechanism": "README line 62 still says a rejected call does not share the successful greet's inv, after stating that the rejected call leaves no receipt.",
    "notes": "Line 76 states that a rejected greet writes no receipt and omits inv. Front-office greet --nope omitted inv. A reader of the page as a whole can tell there is no receipt and no inv. Inconsistent leftover sentence, not a current false identity in the identity section. FOLLOW_UP.",
    "severity": "LOW",
    "sources": [
      "repo:examples/hello/typescript/README.md#L62-L62@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "repo:examples/hello/typescript/README.md#L76-L76@ce25cc7e312228f074ebafc6d1f75cb1235301a0"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "REPORTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-10",
    "mechanism": "The new spec 2.2 documentation test asserts four README substrings and does not lock the published inv hashes or a live receipt.",
    "notes": "Current published hashes matched independent recomputation and live receipts. Holmes reported that a wrong-hash mutation still passed the first test. Oracle-strength gap, not a present false identity. FOLLOW_UP.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/hello-typescript.test.ts#L102-L108@4d6812ca2b60265b6623d483823a3d0b69eef5df"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-11",
    "mechanism": "The pull-request body says the test requires the example page to state the inv derivation and scope; the test requires four substrings.",
    "notes": "A maintainer can still read the page. Bounded review impairment. FOLLOW_UP.",
    "severity": "LOW",
    "sources": [
      "snapshots/pr-664.json",
      "repo:scripts/hello-typescript.test.ts#L102-L108@4d6812ca2b60265b6623d483823a3d0b69eef5df"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-12",
    "mechanism": "The maintained example test does not run --help or -h. The page states --help and --schema, not -h.",
    "notes": "The test runs greet, greet --nope, and --schema. Front-office probes showed greet --nope --help and greet --nope --schema exit 0. Coverage gap, not a current failure of the named flags. FOLLOW_UP.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/hello-typescript.test.ts#L245-L284@4d6812ca2b60265b6623d483823a3d0b69eef5df",
      "front/probes/cli/matrix.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "REPORTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-13",
    "mechanism": "Listing 1 tells a consumer to download the checks-run Wasm for the checkout commit; on this unmerged head that pull-request artifact is the merge-commit module and does not match this head's pin.",
    "notes": "Investigators saved the PR checks module as f71a4ccea7f717cb7b9f0761bfb44b5b7b02caaac12c43b87c00cde9f0508758 and recorded pack-core refusing the mismatch. Front office staged a module matching this head's pin and the focused test and packed probes succeeded. At seal, merge into origin/main 0507d440 would have taken main's pin. At issue, origin/main is the merge commit. Listing 1 text was not changed in this delta. Unmerged-head consumers are not told they have nothing to do. For the merge decision, FOLLOW_UP. Origin PRE_EXISTING listing wording, exposed by main's pin moving after the merge-base. At issue, origin/main is merge commit d930bed0 and its identity.json coreSha256 is f71a4ccea7f717cb7b9f0761bfb44b5b7b02caaac12c43b87c00cde9f0508758. Post-merge packing was not executed.",
    "severity": "MODERATE",
    "sources": [
      "repo:examples/hello/typescript/README.md#L16-L16@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "repo:packages/parley-vous/core/identity.json coreSha256 80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-14",
    "mechanism": "The copied example page uses repository-relative links to the spec, package README, and Architecture; Listing 2 copies only examples/hello/typescript, so those links do not resolve in the consumer directory.",
    "notes": "The derivation and scope text is on the copied page itself, so spec 2.2 documentation still travels with the copy. Broken relative links are a follow-up for copied-page navigation. Not introduced as a new required repair of F-5.",
    "severity": "LOW",
    "sources": [
      "repo:examples/hello/typescript/README.md#L16-L16@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "repo:examples/hello/typescript/README.md#L37-L43@ce25cc7e312228f074ebafc6d1f75cb1235301a0",
      "repo:examples/hello/typescript/README.md#L66-L67@ce25cc7e312228f074ebafc6d1f75cb1235301a0"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "ruling": "WITHDRAWN. Derivation and scope are documented on the copied page; published hashes match recomputation and live receipts.",
    "subject": "F-5"
  },
  {
    "ruling": "CONFIRMED FOLLOW_UP LOW. The -h omission is real. It does not meet the required-repair bar for this merge decision. Moriarty and Watson recall dissent is preserved.",
    "subject": "F-8"
  },
  {
    "ruling": "An earlier Round 4 paper on the evidence branch is not this case. This examination used fresh contexts, rechecked F-5 and F-8, and performed the required blind pass.",
    "subject": "prior archive"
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
    "contract": "Issue 217 packed install, build, run, doctor",
    "disposition": "PROMOTE",
    "id": "P-1",
    "originating": "front/probes/hello-test; investigator and blind-pass focused tests",
    "rationale": "The maintained test already expresses this contract and passed 2/0 in front-office, investigator, and blind-pass runs.",
    "validation": "Already maintained. Node 22 not re-executed in this case."
  },
  {
    "contract": "Repository example checker and typecheck",
    "disposition": "PROMOTE",
    "id": "P-2",
    "originating": "front/probes/check and typecheck",
    "rationale": "Already maintained gates; both exited 0.",
    "validation": "Full bun test was not run by this front office."
  },
  {
    "contract": "Discovery versus rejection, including -h",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-3",
    "originating": "front/probes/cli/matrix.json and investigator CLI matrices",
    "rationale": "Extract greet --nope --help, greet --nope -h, greet --nope --schema, greet -h, and greet -- --help.",
    "validation": "PROPOSED. Extracted maintained test not landed."
  },
  {
    "contract": "Published inv identities",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-4",
    "originating": "front/probes/inv-preimage-hashes.txt",
    "rationale": "A three-hash or live-receipt assertion is the lock the current substring test lacks.",
    "validation": "Current hashes match. Proposed test not landed."
  },
  {
    "contract": "SDL and JSON Schema agreement",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-5",
    "originating": "F-2 oracle mutations",
    "rationale": "Current agreement inspected; maintained test does not lock constraints.",
    "validation": "PROPOSED"
  },
  {
    "contract": "SDL agreement",
    "disposition": "ARCHIVE",
    "id": "P-6",
    "originating": "Moriarty faulty SDL v1",
    "rationale": "Faulty oracle. Cannot support an accusation.",
    "validation": "Archived with E-1."
  },
  {
    "contract": "Listing 1 pin identity",
    "disposition": "ARCHIVE",
    "id": "P-7",
    "originating": "PR checks Wasm download and pack-core mismatch",
    "rationale": "Examination-setup fact for this unmerged head.",
    "validation": "Post-merge packing not executed."
  },
  {
    "contract": "Packed install",
    "disposition": "ARCHIVE",
    "id": "P-8",
    "originating": "Listing 1 to 3 consumer path",
    "rationale": "Investigative replay of F-1. Isolated front-office pack is the identity witness used here.",
    "validation": "Moriarty listing isolation was faulty; see E-2."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "The example CLI has no poll or retry loop in the examined change.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No saved-receipt reuse decision is in this change.",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "asserted": "Installed core bytes match identity.json coreSha256",
    "attempts": "P-1, packed install pin check",
    "outcome": "Pin match on staged module 80884d75. PR checks artifact mismatch is F-13.",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "asserted": "Parser-to-result wiring for greet, rejection, and discovery",
    "attempts": "front/probes/cli/matrix.json; blind pass B-A-2 through B-A-5",
    "outcome": "Examined argv matched the recorded contracts, including -h as help.",
    "row": "CLI and recovery commands",
    "status": "EXERCISED"
  },
  {
    "asserted": "Focused gates",
    "attempts": "hello test, bun run check, bun run typecheck",
    "notes": "Focused hello test, bun run check, and bun run typecheck exited 0. Full bun test was not run by this front office.",
    "outcome": "Those three exited 0. Full bun test was not run by this front office. CI on the sealed head was observed green on GitHub; that is REPORTED.",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
{
  "blind_pass": "Fresh combined blind pass performed. SHA-256 6d61745b4ff66af3adf1f6e03ac65da4c3c81481785edc5897d5f2dc791f28f4. Zero B-F findings. It observed -h discovery and did not raise a finding. Front office still records F-8 as FOLLOW_UP because the omission is confirmed.",
  "budget": "Round 4 exceeded the default budget of 2. Round 3 recorded CRITICAL 0 and HIGH 0. The requester authorized this examination.",
  "coverage_limits": [
    "DELTA_ANCESTOR did not fully re-audit unchanged files outside the delta and its contracts.",
    "Full local bun test was not run by this front office.",
    "Node 22 packed-writer execution was not probed.",
    "Post-merge packing of the merge tree was not executed.",
    "One macOS host. Directory isolation is not a sandbox.",
    "GitHub checks on the sealed head were observed green; that observation is not proof of these findings.",
    "CI Wasm from the pull-request checks run does not match this unmerged head's pin; packed probes used a pin-matching module."
  ],
  "decision_check": {
    "paper": "investigators/checker/DECISION_CHECK.md",
    "recommendation": "Issue as drafted.",
    "result": "No FAILS or UNRESOLVED among checked IDs. Front office applied CE-1 through CE-3 and recorded the later merge as E-7. Those edits do not change the READY conclusion for the examined head.",
    "reviewer_basis": "FRESH_AGENT",
    "sha256": "f74363e2bdcafeb7f3753f2d9e5025ce1b9fe850acecdd4534ee4c79ec982811"
  },
  "disagreement": "Moriarty and Watson recall would require a documentation repair naming -h. Holmes, the blind pass, and this adjudication keep F-8 as FOLLOW_UP under the adverse-consequence rule.",
  "executive": "READY for examined head 94338ef983c479c304643a978d9345187210e247. Issue 217 packed-install, test, and doctor acceptance holds. Spec 2.2 and 3.2 documentation duties named in this case hold. Open findings are follow-ups. The pull request merged before this case was issued; this decision does not re-decide the merge commit.",
  "historical": "The pull request merged before this case was issued. The decision is for examined head 94338ef983c479c304643a978d9345187210e247.",
  "qualification": "Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.",
  "review_basis": "DELTA_ANCESTOR from 074d2cec515db44add2aae53e4872553f93bcc68 to 94338ef983c479c304643a978d9345187210e247. Delta files: CHANGELOG.md, examples/hello/typescript/README.md, scripts/hello-typescript.test.ts.",
  "verified_repairs": "F-5 is repaired on this head. F-1, F-3, F-4, F-6 and F-7 remain withdrawn after recheck."
}
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
