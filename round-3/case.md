<!-- case-input-sha256: ef0d36be6ea770963fd17701619e217f642e38eabd2c031b9a055706b4baf0a8 -->

# Case pr-664-r3-074d2cec

Decision: CHANGES_REQUIRED.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue #217: examples/hello/typescript is built, run, and its stdout, stderr and receipt pass the doctor.",
    "Issue #217: the test builds and runs it and the doctor reports conforming.",
    "Issue #217: the tool depends on the migrated package from #243, installed from its packed artifact, not a workspace link.",
    "Issue #217: CHANGELOG under Unreleased documents the example.",
    "Spec §3.2: a program MUST document where it checks its arguments.",
    "Spec §3.2: a usage error found before the bootstrap line is a startup failure, exit 3, one startup.failed line, no receipt; one found after it is a command error, exit 2.",
    "Spec §5: the receipt head records the resolved interpretation after defaults.",
    "Spec §2.2: a supplied inv is derived from the normalised interpretation and documented."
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
    "Run bounded local probes in $TMPDIR/…",
    "Write case files under $TMPDIR/…",
    "Post the round with scripts/file_report.py onto baker-street/pr-664 and edit the existing case comment in place",
    "Attempt the formal review"
  ],
  "authorized_tools": [
    "read files",
    "git read-only against the subject",
    "bun test / bun run check / bun run typecheck in the scratch clone",
    "gh with the login home for metadata and filing",
    "python3.13 Baker Street scripts"
  ],
  "budget": "Focused Round 3: inspect the delta and the contracts it touches; run the focused example test, bun run check, bun run typecheck, and bounded CLI probes of greet success and rejection; stop when the merge decision is supported or a required repair is established.",
  "capabilities": {
    "bounded_execution": "local bun and process probes succeeded",
    "continuation": "Watson recall continued the first-deposition context.",
    "fresh_contexts": "Task tool present. Initial Holmes, Watson, Moriarty, the blind pass, and the decision check ran in fresh contexts.",
    "preference_reader": "python3.13 and POSIX admission available; .bakerstreetrc absent",
    "remote_operations": "gh authenticated for flyingrobots/parley-vous; filing not yet attempted at draft time",
    "worktrees_or_copies": "sealed git archive and scratch clone under the case directory"
  },
  "case_id": "pr-664-r3-074d2cec",
  "evidence_locations": [
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "$TMPDIR/…",
    "https://github.com/flyingrobots/parley-vous/pull/664",
    "https://github.com/flyingrobots/parley-vous/issues/217"
  ],
  "execution": {
    "credentials": "do not inspect credentials; gh uses the login home only for metadata and filing",
    "experiments": "scratch clone and copies under $TMPDIR/…",
    "limits": "process probes bounded; isolation is directory and environment isolation, not a sandbox",
    "network": "GitHub metadata and filing; local probes used the repository lockfile and already packed tarballs",
    "subject_worktree": "read-only; do not write"
  },
  "phase": "issued",
  "plain": false,
  "prior_case": {
    "case_id": "baker-street-pr-664-round-2",
    "reviewed_head": "a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad"
  },
  "requested_decision": "Whether head 074d2cec515db44add2aae53e4872553f93bcc68 of branch feat/217-hello-typescript-example is READY to merge into main for issue #217, the TypeScript hello-world example.",
  "review_basis": {
    "from_head": "a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad",
    "method": "DELTA_ANCESTOR",
    "to_head": "074d2cec515db44add2aae53e4872553f93bcc68"
  },
  "review_series": "github:flyingrobots/parley-vous/pull/664",
  "reviewer_basis": "FRESH_AGENT",
  "round": 3,
  "round_budget": 2,
  "round_budget_note": "Round 3 exceeds the default budget of 2. Round 2 left no open CRITICAL or HIGH finding. The user authorized this round. Recorded after reading the Round 2 case.",
  "scope": {
    "exclusions": [
      "Do not modify $TMPDIR/… tracked files, index, or branch",
      "Do not merge the PR, push to the PR branch, or dismiss reviews",
      "CI logs are observed as GitHub status only",
      "Unrelated repository packages except as callers or contracts of the example"
    ],
    "in": [
      "examples/hello/typescript",
      "scripts/hello-typescript.test.ts",
      "CHANGELOG Unreleased example entry",
      "PR 664 description claims for the example",
      "spec contracts the example claims to follow, especially §2.2, §3.2 and §5",
      "delta a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad..074d2cec515db44add2aae53e4872553f93bcc68 and the contracts, callers and tests those hunks touch"
    ],
    "not_reexamined_as_full_pr": "DELTA_ANCESTOR: unchanged PR files outside the delta and its contracts are not fully re-audited; that is a coverage limit"
  },
  "sealed_basis": {
    "base": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "dirty_tracked": "NONE observed in the subject worktree at seal time and again at issue preparation",
    "head": "074d2cec515db44add2aae53e4872553f93bcc68",
    "ignored_reviewed_separately": [
      "packages/parley-vous/core/parley-vous.wasm sha256 80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4 matching identity.json coreSha256"
    ],
    "merge_base": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "pr_snapshot": {
      "body_sha256": "50b0e729ee3403d4baed68ec33e6815795eac1e5f1801b5eaacec49c80ab59f7",
      "title": "feat(examples): add TypeScript hello-world tool on packed parley-vous (#217)"
    },
    "runtime": {
      "bun": "1.4.5",
      "git": "2.56.1",
      "host": "Darwin 25.6.0 arm64",
      "python_preference_reader": "3.13.15"
    },
    "untracked": "NONE observed in the subject worktree at seal time and again at issue preparation"
  },
  "separation": "Initial investigators received separate write directories. Holmes, Moriarty and the blind pass reported not reading sibling testimony. Watson first deposition saw public commit messages that named earlier findings; reports were not opened. Front office had read Round 2 findings before this round.",
  "target": {
    "base": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "branch": "feat/217-hello-typescript-example",
    "head": "074d2cec515db44add2aae53e4872553f93bcc68",
    "issue": 217,
    "merge_base": "b750163d0d185560352795f8d2fdf2c2d7791e2d",
    "pull_request": 664,
    "repository": "flyingrobots/parley-vous",
    "scratch_clone": "$TMPDIR/…",
    "sealed_export": "$TMPDIR/…",
    "worktree": "$TMPDIR/…"
  },
  "tier": "focused",
  "tier_reason": "Narrow example CLI behaviour change needing multiple perspectives and probes. Not a security, persistence, migration or compatibility review, so standard was not required.",
  "timestamp": "2026-12-19T08:16:11Z",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 4
- LOW: 4
- INFORMATIONAL: 0
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-5"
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
    "notes": "Re-checked on this head. Round 2 already withdrew F-1. Front office listings 1-4 exited 0; listing 4 doctor passed true, violations 0. This issue preparation replayed listing 3 and listing 4 against the already packed README consumer; both exited 0 and the doctor passed. Blind pass independently followed the README packed path. Literal paste of the WASM placeholder still fails; the preceding prose tells the reader to substitute the extracted module. No active obligation.",
    "severity": "MODERATE",
    "sources": [
      "repo:examples/hello/typescript/README.md#L12-L76@02dce49d50a6f0f4ff511cb1f5a1856e96987a62",
      "evidence/front/readme-listings/",
      "evidence/front/reverify/listings/",
      "evidence/blind/probes/readme-path/"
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
    "notes": "Delta did not change this first test. Source re-read on this head. The second test covers packed install, run and doctor. F-2 does not prevent READY by itself.",
    "severity": "LOW",
    "sources": [
      "repo:scripts/hello-typescript.test.ts#L76-L87@13a4019c6fdf97f6dc2f5aed2b73d98ae805c3f4"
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
    "mechanism": "When parseTarget fails, resolved still records target world, so a rejected greet --nope shares inv with a successful default greet.",
    "notes": "Repaired on this head. interpretGreet throws on parse failure and is the resolved callback. Issue-preparation replay: greet --nope exited 3, empty stdout, one startup.failed with startup.arguments_invalid, no receipt, no inv. Successful default greet and greet --name world still share inv b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b. Withdrawn because the Round 2 mechanism no longer holds.",
    "severity": "MODERATE",
    "sources": [
      "repo:examples/hello/typescript/src/index.ts#L68-L91@26f4da9551d0157544a2ddbbb8a136553d1fcb57",
      "evidence/front/reverify/cli/greet-nope/",
      "evidence/front/cli-probes/greet-nope/",
      "evidence/blind/probes/matrix/greet-nope/"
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
    "notes": "Repaired on this head. README line 62 says the tool checks greet arguments before the bootstrap line and that a rejected greet exits 3. CHANGELOG Unreleased says the same. Execution of greet --nope matched. The unqualified usage-error sentence when writer flags are also present is F-8, not a reopening of F-4: the page now names the check location.",
    "severity": "MODERATE",
    "sources": [
      "repo:examples/hello/typescript/README.md#L62@02dce49d50a6f0f4ff511cb1f5a1856e96987a62",
      "repo:CHANGELOG.md#L12@f09525035687826c67239d0a5f9270edf8ca5f32",
      "evidence/front/reverify/cli/greet-nope/"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-5",
    "mechanism": "The hello program supplies inv and does not document its derivation or scope on the program page a consumer keeps.",
    "notes": "Successful greet supplies inv. Spec §2.2: a program that supplies inv MUST document its derivation and its scope. The example README mentions inv and does not state SHA-256, the preimage, or this tool's scope, and does not cite the writer derivation. Listing 2 copies only examples/hello/typescript, so the copied consumer page does not carry packages/parley-vous/README.md. Runtime inv matched an independent SHA-256 of canonical {tool,v,command,resolved,inputs}; the defect is documentation, not a wrong digest. Impact: a receipt reader following the example page cannot reconstruct inv from the program's documentation. Adverse-consequence clause (a): recorded contract and case acceptance criterion. Severity MODERATE: meaningful bounded impairment of identity evidence; not HIGH because probed digests were consistent. Blind pass H-F-1 agreed the documentation gap is confirmed and dissented: LOW FOLLOW_UP, because identity bytes were consistent. Front office keeps REQUIRED_REPAIR because the adverse-consequence rule keys off the confirmed contract violation, not off digest correctness. Origin PRE_EXISTING as to supplying inv without example derivation docs; EXPOSED by the delta sentence that now names inv. Mapping: W-F-1, H-F-1, M-F-1, blind H-F-1.",
    "severity": "MODERATE",
    "sources": [
      "repo:spec/parley-vous-v0.3.md#L295-L301@a9ac831a9ae58556018c8062dd0b73b75208680f",
      "repo:examples/hello/typescript/README.md#L37-L62@02dce49d50a6f0f4ff511cb1f5a1856e96987a62",
      "repo:packages/parley-vous/README.md#L237-L257@cf297257275855203ffcb2bf17d48b80ac7a068d",
      "evidence/front/reverify/cli/inv-recompute.json",
      "evidence/front/reverify/cli/greet-world/receipt.head.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "mechanism": "README line 78 still says the focused test runs greet and --schema; the test also runs greet --nope.",
    "notes": "The same page's earlier paragraph documents the CLI rejection. No recorded contract requires that closing sentence to inventory every assertion. Mapping: W-F-2, Holmes H-F-2.",
    "severity": "LOW",
    "sources": [
      "repo:examples/hello/typescript/README.md#L78@02dce49d50a6f0f4ff511cb1f5a1856e96987a62",
      "repo:scripts/hello-typescript.test.ts#L237-L262@13a4019c6fdf97f6dc2f5aed2b73d98ae805c3f4"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "mechanism": "PR 664 description still describes the original packed-install plan and does not mention rejection, exit 3, or inv.",
    "notes": "CHANGELOG and the example page carry the rejection contract. The PR body is incomplete rather than contradictory. Mapping: W-F-3.",
    "severity": "LOW",
    "sources": [
      "config/pr-snapshot.json",
      "repo:CHANGELOG.md#L12@f09525035687826c67239d0a5f9270edf8ca5f32",
      "repo:examples/hello/typescript/README.md#L62@02dce49d50a6f0f4ff511cb1f5a1856e96987a62"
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
    "mechanism": "README line 62 states without qualification that an unrecognised argument or --name with no target exits 3 with no receipt; writer flags --help, -h or --schema before -- make those argv discovery runs that exit 0 and write a receipt.",
    "notes": "Raised by the blind pass as H-F-2. Issue-preparation replay: greet --nope exited 3 with no receipt; greet --nope --help, greet --name --help, greet --help and greet --nope --schema exited 0, emitted discovery schema lines, and wrote receipts. Discovery is writer-conformant. The hello sentence overstates. Adverse-consequence rule: no recorded MUST requires the hello page to restate the writer's flag rule; essential greet use holds. FOLLOW_UP LOW. Mapping: blind H-F-2.",
    "severity": "LOW",
    "sources": [
      "repo:examples/hello/typescript/README.md#L62@02dce49d50a6f0f4ff511cb1f5a1856e96987a62",
      "repo:packages/parley-vous/README.md#L209-L214@cf297257275855203ffcb2bf17d48b80ac7a068d",
      "evidence/front/reverify/cli/greet-nope-help/",
      "evidence/front/reverify/cli/greet-name-help/",
      "evidence/blind/probes/matrix/greet-nope-help/"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "ruling": "WITHDRAWN remains. Listings remain followable on this head.",
    "subject": "F-1"
  },
  {
    "ruling": "CONFIRMED FOLLOW_UP LOW. Unchanged by the delta.",
    "subject": "F-2"
  },
  {
    "ruling": "WITHDRAWN. Rejected greet now fails at startup and supplies no inv.",
    "subject": "F-3"
  },
  {
    "ruling": "WITHDRAWN. The page documents the pre-bootstrap check and exit 3.",
    "subject": "F-4"
  },
  {
    "ruling": "CONFIRMED MODERATE REQUIRED_REPAIR. Package README documents the writer derivation and does not discharge this program's §2.2 MUST for the copied example page. Blind-pass dissent recorded: LOW FOLLOW_UP.",
    "subject": "F-5"
  },
  {
    "ruling": "CONFIRMED FOLLOW_UP LOW.",
    "subject": "F-6"
  },
  {
    "ruling": "CONFIRMED FOLLOW_UP LOW.",
    "subject": "F-7"
  },
  {
    "ruling": "CONFIRMED FOLLOW_UP LOW. Unqualified README sentence; writer discovery remains conformant.",
    "subject": "F-8"
  },
  {
    "ruling": "F-3 and F-4 repairs from Round 2 are verified on 074d2cec. F-1 remains withdrawn.",
    "subject": "Round 2 repairs"
  }
]
```

## Path to READY

```json
[
  "F-5"
]
```

## Batched follow-ups

```json
[
  "F-2",
  "F-6",
  "F-7",
  "F-8"
]
```

## Probe triage

```json
[
  {
    "disposition": "PROMOTE",
    "id": "P-1",
    "intended_contract": "Issue #217 packed build, run, doctor; delta rejection assertions",
    "originating": "Focused packed-artifact test replay; evidence/front/reverify/hello-typescript.test.stderr",
    "rationale": "scripts/hello-typescript.test.ts is already the maintained test. Case replays are evidence. Not mutation-calibrated in this case.",
    "validation": "Already maintained; re-run 2 pass, 0 fail, 58 expects, exit 0"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-2",
    "intended_contract": "Spec §3.2 and README: --name with no target is a startup failure",
    "originating": "greet --name with no target probes",
    "rationale": "Maintained test currently uses only greet --nope. The README names this second case. Proposed addition remains unvalidated.",
    "validation": "PROPOSED"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-3",
    "intended_contract": "Spec §5 resolved after defaults; spec §2.2 inv from the normalised interpretation",
    "originating": "Default greet vs greet --name world inv equality",
    "rationale": "Maintained test checks resolved.target world only for greet --name world. Proposed equality assertion remains unvalidated.",
    "validation": "PROPOSED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-4",
    "intended_contract": "Spec §3.2 startup-failure shape",
    "originating": "Doctor on rejected streams",
    "rationale": "Issue #217 doctor acceptance is the successful run, already maintained. Investigative doctor of a receipt-less startup failure passed.",
    "validation": "N/A"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-5",
    "intended_contract": "A consumer can follow the example page",
    "originating": "README listings 1-4",
    "rationale": "One-shot consumer replay for F-1, not a new suite.",
    "validation": "N/A"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-6",
    "intended_contract": "Repository local gate named in the case budget",
    "originating": "bun run check and bun run typecheck",
    "rationale": "Already maintained commands. Neither walks examples/hello/typescript.",
    "validation": "N/A"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-7",
    "intended_contract": "Spec §§4.1-4.2 discovery; README qualification",
    "originating": "Discovery --schema / --help, including F-8 combinations",
    "rationale": "The maintained test already covers --schema. Help-override probes are investigative evidence for F-8. No new suite is required for this decision.",
    "validation": "N/A"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-8",
    "intended_contract": "Example TypeScript compiles; focused test exit capture",
    "originating": "Faulty example tsc probes and Holmes zsh status wrapper",
    "rationale": "Faulty setup is not diagnostic RED. Blind pass later compiled the packed consumer after adding bun-types.",
    "validation": "N/A"
  }
]
```

## Coverage matrix

```json
[
  {
    "notes": "Hello CLI has no poll or retry loop.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "notes": "Retention and revocation are outside this example's intended path.",
    "row": "Saved positive evidence",
    "status": "NOT_EXERCISED"
  },
  {
    "notes": "inv recomputed; default greet and greet --name world share inv; rejected greet supplies none; discovery help has a different inv.",
    "row": "Identity, switch, or readiness",
    "status": "EXERCISED"
  },
  {
    "notes": "Packed greet success, rejection, discovery flags, listings, and doctor. Recovery commands N/A.",
    "row": "CLI and recovery commands",
    "status": "EXERCISED"
  },
  {
    "notes": "hello test, bun run check, and bun run typecheck passed. Full bun test not rerun in this case.",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
{
  "batched_followups": [
    "F-2: lock SDL and JSON Schema agreement in the first test",
    "F-6: update README line 78 to mention the rejected greet assertion",
    "F-7: update the PR description with the rejection contract",
    "F-8: qualify README line 62 for writer flags --help, -h and --schema before --",
    "Optional test additions for --name with no target and default-versus-explicit inv"
  ],
  "checks_passed": [
    "bun test scripts/hello-typescript.test.ts: 2 pass, 0 fail, 58 expects, exit 0, re-run at issue preparation",
    "bun run check: exit 0, 64 files, 181 examples, 0 invalid, re-run at issue preparation",
    "bun run typecheck: exit 0, re-run at issue preparation",
    "Packed greet --nope: exit 3, startup.arguments_invalid, no receipt",
    "README listing 3 and 4 replay: exit 0, doctor passed",
    "Independent inv recompute matched b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b"
  ],
  "ci": "Observed on 074d2cec: cargo, checks, directory-build ubuntu/macos, directory-package, generate, installed-directories ubuntu/macos, oldest-bun, oldest-bun macOS, packed-node-writer, packed-node-writer macOS all pass. CodeRabbit skipping. CI logs were not read line by line.",
  "coverage_limits": [
    "DELTA_ANCESTOR: unchanged PR files outside the delta and its contracts were not fully re-audited",
    "Full local bun test was not rerun",
    "CI status observed; logs not read line by line",
    "Wesley lowering of hello.graphql was not run",
    "Identity interrupt was not attempted",
    "bun run check and bun run typecheck do not walk examples/",
    "One macOS host; Linux and oldest Bun were not run locally",
    "Scratch isolation is not a sandbox",
    "Round 3 exceeded the default round budget because Rounds 1 and 2 already ran and no CRITICAL or HIGH finding was open",
    "Blind pass listed sibling scratch names once; contents unread",
    "Watson first deposition saw public commit messages naming earlier findings"
  ],
  "decision_check": {
    "fails": "None",
    "note": "The draft header named SEQUENTIAL_SELF_CHECK before the fresh check ran. The issued record names the actual FRESH_AGENT basis. Findings and the draft decision were not changed after the check.",
    "recommendation": "Issue the decision as drafted.",
    "report": "investigators/checker/frozen/DECISION_CHECK.md",
    "reviewer_basis": "FRESH_AGENT",
    "sha256": "731623e41b22522dfe64f6f27344ee71ea23fc1e82b51b99e24b896671c97798",
    "unresolved": "None that block issuing the draft decision"
  },
  "executive": "CHANGES_REQUIRED. Head 074d2cec repaired Round 2 F-3 and F-4: a rejected greet now fails at startup, and the page says where arguments are checked. The hello program still supplies inv without documenting derivation and scope on the example page, which spec §2.2 requires.",
  "path_to_ready": "Repair F-5 by documenting inv derivation and this tool's scope on examples/hello/typescript/README.md, then re-review the repaired head. F-2, F-6, F-7 and F-8 may remain follow-ups.",
  "required_repair": {
    "acceptance": "The copied example page states derivation and this tool's greet scope without requiring another file; a successful greet --name world inv recomputes from the documented preimage; greet and greet --name world share that inv; a rejected greet still has no inv.",
    "edit": "On examples/hello/typescript/README.md, state that successful greet runs supply inv as SHA-256, hex, over canonical JSON of { tool, v, command, resolved, inputs } as the parley-vous writer computes it; that for this tool tool is hello-typescript, v is 0.1.0, command is greet, resolved is { command: greet, target } after default world, and inputs is empty; that greet and greet --name world share one inv; and that a rejected call writes no receipt and supplies no inv. Replace the current line 62 'so' clause so rejection is not explained as a consequence of applying the default. A pointer to packages/parley-vous/README.md may accompany the self-contained paragraph and cannot replace it, because Listing 2 copies only the example directory.",
    "finding": "F-5",
    "id": "R-1",
    "scope": "THIS_CHANGE",
    "type": "DOC",
    "validation": "PROPOSED. Wording source-checked against writer README and recomputed receipts on this head. Not applied. Not executed on a repaired head."
  },
  "testimony": {
    "blind_pass": "investigators/blind/frozen/BLIND_PASS.md sha256 4369fa1fb94d84018996d280f01e556612e69092a826cb03a31a1ea42b442478",
    "holmes": "investigators/holmes/frozen/HOLMES.md sha256 180cf65e70516d5b5ea0dedae5f68be98b51c7640aa8d117e7ec25a03c13bf32",
    "moriarty": "investigators/moriarty/frozen/MORIARTY.md sha256 f883812190d3b078513b83315fda04f271f43f389aaef96465077c9a8a5dc2c9",
    "watson_first": "investigators/watson/frozen/WATSON_FIRST.md sha256 d345672be74bafbaa44bc4362d18bdc4cab814a98146edee4edc928be904c9cb",
    "watson_repairs": "investigators/watson/frozen/WATSON_REPAIRS.md sha256 082b969367666fd6359e0bddaad5abf7d81caa1e4da6c92f39f9f5695a571e18"
  },
  "verified_repairs": "Round 2 F-3 and F-4 are repaired on this head. F-1 remains withdrawn."
}
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
