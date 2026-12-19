<!-- case-input-sha256: 4aa99745ae53a615d5a7bfd1ff70b260970a2c9f2e76efddf30cca51b68a4f94 -->

# Case bs-pr678-r1

Decision: BLOCKED.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue 462: bound strict-reader inspection allocation before applying depth limits.",
    "Issue 462: a bounded defensive fixture verifies the intended resource limit is applied early and ordinary valid records are still recognized.",
    "Issue 462: ordinary behavior elsewhere is preserved; the change is independently verifiable.",
    "Issue 462: verified behavior changes are recorded as the repository requires.",
    "Issue 462: a witness distinguishes the expected outcome; a check that does not observe the reported behavior is insufficient.",
    "Repository: libraries must not define the protocol; conforming implementations follow the spec and documented reader contracts.",
    "Repository: living documentation describes behavior that exists; the changelog records verified behavior changes.",
    "Repository: a package pin of the Wasm core must name the Linux CI artifact, not a local or macOS build. Independent macOS and Linux compilations can produce different module bytes.",
    "Repository gate: bun test, bun run check, and bun run typecheck; Rust/Wasm checks belong to the cargo job.",
    "Draft status is out of scope. Review the code and the issue acceptance."
  ],
  "audience": [
    "repository maintainers deciding whether this pull request may merge",
    "reader-library consumers who rely on strict inspection, depth refusal, quarantine, and resource bounds",
    "package consumers who load the pinned Wasm core"
  ],
  "author_overlap": "NONE: this reviewer did not write pull request 678",
  "authorized_actions": [
    "inspect the sealed worktree and GitHub metadata",
    "run bounded probes in scratch outside $TMPDIR/…",
    "write case records under $TMPDIR/…",
    "file evidence on baker-street/pr-678",
    "post the Baker Street case comment and one formal review on pull request 678"
  ],
  "authorized_tools": [
    "read-only git and filesystem inspection of $TMPDIR/…",
    "gh with login HOME=~",
    "bounded local execution in case scratch",
    "scripts under the baker-street skill"
  ],
  "budget": "Standard round-1 review. Reserve time for reconciliation, Watson recall, decision check, and a fresh blind code pass. Stop when the scoped decision is supported or budget is exhausted. Unexamined contracts remain coverage limits.",
  "capabilities": {
    "bounded_execution": "local shell is available",
    "continuation": "Task resume is available",
    "fresh_contexts": "Task tool is available for fresh investigator contexts",
    "remote_operations": "gh is authenticated as flyingrobots",
    "separate_worktrees": "git worktrees and copies are available; worktrees share Git metadata and are not process isolation"
  },
  "case_id": "bs-pr678-r1",
  "check_result": "Checker e0b28876 recommended issue as drafted. Decision check SHA-256 7e4f6d02442a2b856f37572123e148a841a902518b35796870a2d28952a45f65. No FAILS. No UNRESOLVED. Errata E-1 and E-2 were appended after the check; they name a validator beside a cost and the repair IDs. They do not change findings, dispositions, or the decision.",
  "dirty_untracked_inputs": "NONE",
  "evidence_locations": [
    "$TMPDIR/… at c11c50fa7410cdcd807ee6572d44bf907262fedd",
    "$TMPDIR/…",
    "https://github.com/flyingrobots/parley-vous/issues/462",
    "https://github.com/flyingrobots/parley-vous/pull/678",
    "https://github.com/flyingrobots/parley-vous/actions/runs/50480282634"
  ],
  "execution": {
    "compile_note": "If compiling, put $HOME/.rustup/toolchains/1.100.1-aarch64-apple-darwin/bin first on PATH. Check package pin against Linux CI artifact, not a macOS build.",
    "credentials": "do not inspect credentials; gh uses the login profile",
    "forbidden": [
      "edit $TMPDIR/…",
      "commit or push feat/462-strict-inspection-bound",
      "merge",
      "change issue 462 state",
      "commit a local Wasm build"
    ],
    "isolation": "Scratch is not a sandbox. Inspect inputs before running. Bound time, output, and writes.",
    "network": "GitHub API and artifact download permitted for identity checks",
    "read_mounts": [
      "$TMPDIR/… read-only",
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "write_locations": [
      "$TMPDIR/… and assigned role subdirectories",
      "scratch outside the subject worktree"
    ]
  },
  "phase": "issued",
  "plain": true,
  "prior_case": "NONE",
  "requested_decision": "Decide whether pull request 678 at the sealed head meets issue 462 acceptance and the repository's reader, documentation, changelog, and package-pin contracts, and whether it is READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/678",
  "reviewer_basis": "FRESH_AGENT",
  "round": 1,
  "round_budget": 2,
  "scope": {
    "exclude": [
      "changing the original review-thread state from pull request 257",
      "other review findings named out of scope by issue 462",
      "merge, commit, push of the pull request branch, issue-state changes",
      "edits to $TMPDIR/…"
    ],
    "include": [
      "pull request 678 diff against origin/main at the sealed head",
      "strict TypeScript reader inspection and related tests",
      "Rust core scan/file reader changes if they implement the same contract",
      "documentation, changelog, and package identity pin",
      "issue 462 acceptance and intended behavior",
      "whether ordinary valid records at the depth limit remain records and whether past-limit lines are refused/quarantined as the contract requires"
    ]
  },
  "sealed_basis": {
    "bakerstreetrc": "ABSENT at the sealed worktree root",
    "base": "8cb135f478d43d732103760c77714a400ac5fa15",
    "base_ci_run": "50475570159",
    "base_linux_wasm_sha256": "8451bc5b0fcd281d66dc569f01786f4398664193aad4261ec8f6f9492a6c85aa",
    "ci_head": "c11c50fa7410cdcd807ee6572d44bf907262fedd",
    "ci_run": "50480282634",
    "dirty_untracked": "NONE: git status --porcelain was empty at seal",
    "head": "c11c50fa7410cdcd807ee6572d44bf907262fedd",
    "head_rechecked_at": "2026-12-19T12:15:00Z",
    "linux_wasm_artifact": "parley-vous-core-wasm",
    "linux_wasm_sha256": "80074c7a41795b4afdd03a18c418b43475e3ee64a2e5679c1679e2af7f7504d5",
    "merge_base": "8cb135f478d43d732103760c77714a400ac5fa15",
    "pr_body_sha256": "a270b8d75c0e9aec45dcf8af6f28de65b3e707f07fa1416dde6cba3771ab18e4",
    "pr_state_at_seal": "OPEN, not draft",
    "pr_title": "fix(reader): bound strict inspection before the depth limit (#462)",
    "retrieved_at": "2026-12-19T11:26:56Z",
    "worktree": "$TMPDIR/…",
    "worktree_head": "c11c50fa7410cdcd807ee6572d44bf907262fedd",
    "worktree_wasm": "packages/parley-vous/core/parley-vous.wasm",
    "worktree_wasm_sha256": "80074c7a41795b4afdd03a18c418b43475e3ee64a2e5679c1679e2af7f7504d5"
  },
  "separation": "Initial inquiries ran in fresh Task contexts with distinct write directories. Watson first deposition was frozen before Holmes and Moriarty papers were read by the front office. Watson recall continued the original Watson context. Holmes, Watson, and Moriarty papers were frozen as returned. The front office did not author the pull request. A fresh blind combined Holmes/Moriarty pass ran in a fresh Task context and received only the pinned candidate, issue intended behavior, and repository instructions. Blind isolation scan: transcript hits for HOLMES.md, MORIARTY.md, WATSON_FIRST, PROVISIONAL, case.json, H-F-1, and M-F-1 were 0. Hits for /holmes and /moriarty were the assigned role-brief paths. Hits for F-1 were B-F-1. Hits for CHANGES_REQUIRED were the assignment prohibition and the blind paper's own refusal to issue a decision. The blind pass did not re-fetch the GitHub pull-request head.",
  "target": {
    "issue": "flyingrobots/parley-vous#462",
    "kind": "pull_request_review",
    "pull_request": 678,
    "repository": "flyingrobots/parley-vous",
    "url": "https://github.com/flyingrobots/parley-vous/pull/678",
    "worktree": "$TMPDIR/…"
  },
  "tier": "standard",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 2
- MODERATE: 2
- LOW: 2
- INFORMATIONAL: 0
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-1",
  "F-2",
  "F-3",
  "F-6"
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
    "mechanism": "When a caller supplies validate, scan_for rebuilds every deep custom non-integer path from DeepPaths and passes those paths to integer_places before the depth refusal. The live TypeScript reader uses that custom scan. A 2,000-wrap fraction nest still presents 2,001 places, 2,005,001 segments, and max path 2,001.",
    "notes": "Raised as H-F-1 and M-F-1. Blind B-F-1 corroborates the rematerialization: deep_entries 1,994,872 at 2,000 and 32,003,872 at 8,000 while hit_entries stayed 8,128. Impact: caller supplies validate and reads a line nested far past 127 with a non-integer at each level -> the reader materializes every deep path and walks integerPlaces before hold-back -> 2,000-level validate reads took about 10 to 16 seconds and about 1.6 to 2.1 GB RSS; 4,000-level cheap-validator reads took about 15 to 27 seconds and about 4.4 to 4.6 GB RSS on head and base; a shipped-validator 4,000-level read took 201,986 ms and RSS delta 6,900,683,528; 5,000-level validate read took 361 seconds. Default reads of the same lines stayed under 100 ms. At 4,000 wraps the line was still quarantined. The 8,000-wrap throw is F-6. Origin PRE_EXISTING for the callback inputs, which match base native counts; EXPOSED by this change's bound claim. Decision relevance: issue 462 asks to bound inspection allocation before depth limits, and validate is a public read option. Open HIGH finding prevents READY.",
    "severity": "HIGH",
    "sources": [
      "repo:crates/parley-vous-core/src/read/file.rs#L543-L560@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "repo:crates/parley-vous-core/src/read/scan.rs#L145-L180@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "repo:packages/parley-vous/src/core/reader-standalone.ts#L25-L38@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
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
    "disposition": "REQUIRED_REPAIR",
    "id": "F-2",
    "mechanism": "The Unreleased changelog says the custom walk now copies a path only within the limit. RD-128b bounds retained hits path entries and tree segments. Neither records that scan_for rebuilds those deep paths for integer_places. The four RD-128b tests passed while the live callback still received the unbounded path list.",
    "notes": "Raised as H-F-2 and M-F-2. Blind B-C-16 independently refuted the changelog/RD-128b custom-bound sentence. Impact: a maintainer or consumer reads the changelog or RD-128b -> treats the custom bound as observed -> the live custom scan still presents 2,005,001 path segments at 2,000 wraps. Origin INTRODUCED. Issue 462 requires verified behavior changes to be recorded and a witness that observes the reported behavior.",
    "severity": "MODERATE",
    "sources": [
      "repo:packages/parley-vous/CHANGELOG.md#L86@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "repo:docs/topics/parley-read/test-plan.md#L272@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "repo:crates/parley-vous-core/src/read/scan.rs#L763-L791@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "$TMPDIR/…",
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
    "disposition": "REQUIRED_REPAIR",
    "id": "F-3",
    "mechanism": "docs/topics/parley-read/README.md says a line beyond the 127-level limit is never line.quarantined. core-lines.md Table 2 still says the TypeScript reader holds a deep invalid line back as line.beyond_reader_limit. Executed readReceiptFile of the RD-128a deep-repeat fixture returned line.quarantined.",
    "notes": "Raised as W-F-1. The first deposition left execution open; later probes closed that check. Impact: a reader-library consumer who classifies a deep repeated-name line from the living TypeScript page -> treats the line as this reader's limit -> records the wrong defect code. Origin PRE_EXISTING; EXPOSED by this change's changelog and RD-128a, which now state quarantine. Repository acceptance: living documentation describes behavior that exists.",
    "severity": "MODERATE",
    "sources": [
      "repo:docs/topics/parley-read/README.md#L238@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "repo:docs/topics/parley-read/core-lines.md#L39@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "repo:spec/parley-vous-v0.3.md#L247-L269@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "repo:packages/parley-vous/test/read/strict-bound.test.ts#L78-L86@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "$TMPDIR/…",
      "$TMPDIR/…"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED",
      "REPORTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "mechanism": "bun test does not run the Rust workspace. The pull-request Evidence list names TypeScript tests and a bun test count, and does not name the four RD-128b cargo tests. Those four tests passed in cargo run 50480282634 and in local core lib tests.",
    "notes": "Raised as W-F-2. After the cargo logs were read, the missing cargo execution is not established. The remaining false witness of the live custom bound is F-2. FOLLOW_UP because AGENTS.md already discloses the bun/cargo split and the cargo job did run the named tests.",
    "severity": "LOW",
    "sources": [
      "repo:AGENTS.md#L34-L40@c11c50fa7410cdcd807ee6572d44bf907262fedd",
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
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "mechanism": "packages/parley-vous/core/identity.json now pins coreSha256 80074c7a41795b4afdd03a18c418b43475e3ee64a2e5679c1679e2af7f7504d5. The #462 changelog entry does not mention the pin. Existing packing pages already say the pin is the Linux CI module, and the loader refuses a digest mismatch.",
    "notes": "Raised as W-F-3. The sealed-head pin matches the Linux CI artifact. Restage guidance is a placement follow-up, not a pin correction. A later core repair will move the digest again.",
    "severity": "LOW",
    "sources": [
      "repo:packages/parley-vous/core/identity.json#L1-L6@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "repo:packages/parley-vous/CHANGELOG.md#L86@c11c50fa7410cdcd807ee6572d44bf907262fedd",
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
    "disposition": "REQUIRED_REPAIR",
    "id": "F-6",
    "mechanism": "readReceiptFile with a caller validator throws RuntimeError: Unreachable code should not be executed on an 8,000-wrap fraction nest. The same nest without a validator is held back as line.beyond_reader_limit. Native custom scan of 8,000 wraps completed. The TypeScript/Wasm callback serializes every rematerialized deep path for integer_places_v1.",
    "notes": "Raised as B-F-2. Front office independently reproduced the throw on head and on base. Head custom 8,000: threw in 12,369 ms, RSS after 9,881,739,400. Base custom 8,000: threw the same RuntimeError in 27,721 ms, RSS after 10,014,417,224. Head default 8,000 held back in 110 ms. Base default 8,000 held back in 83 ms. Custom 4,000 quarantined on head and base. Impact: a caller supplies validate and reads an 8,000-wrap fraction nest -> readReceiptFile throws instead of returning a defect -> spec §1.5 MUST NOT crash on any line, however deeply nested, is violated. Severity HIGH: the library throws on a deeply nested line; default reads of the same nest still hold back; no data corruption was observed. Not CRITICAL. Prevalence: observed on the TypeScript/Wasm validate path at 8,000 wraps; not observed at 4,000 wraps; not observed on the default path. Origin PRE_EXISTING: base Linux Wasm SHA-256 8451bc5b0fcd281d66dc569f01786f4398664193aad4261ec8f6f9492a6c85aa from cargo run 50475570159 also threw. Intentionality UNKNOWN. Disclosure UNDISCLOSED in the candidate changelog and RD-128b. Decision relevance: the header requires conforming implementations to follow the spec. Spec §1.5 is an explicit non-negotiable reader bar. The crash is a disqualifier for this head. Repairing F-1's live custom expansion is the likely way to stop the throw; the repair still needs a witness that the 8,000-wrap validate read does not throw.",
    "severity": "HIGH",
    "sources": [
      "repo:spec/parley-vous-v0.3.md#L261-L269@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "repo:crates/parley-vous-core/src/read/file.rs#L543-L560@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "repo:crates/parley-vous-core/src/bridge/read/validator.rs#L170-L198@c11c50fa7410cdcd807ee6572d44bf907262fedd",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
      "$TMPDIR/…",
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
    "id": "MAP-1",
    "text": "F-1 = H-F-1, M-F-1, and B-F-1. F-2 = H-F-2, M-F-2, and B-C-16. F-3 = W-F-1. F-4 = W-F-2. F-5 = W-F-3. F-6 = B-F-2. Testimony IDs stay as returned."
  },
  {
    "id": "R-MAP",
    "text": "Required repairs, all PROPOSED and unimplemented: R-1 CODE bound live custom callback (W-R-1, F-1 F-6). R-2 TEST witness of integer_places inputs (W-R-2, F-1 F-2). R-3 CHANGELOG rewrite the custom-walk sentence after R-1 and R-2 (W-R-3, F-2). R-4 DOC RD-128b and core-lines Table 4 name the live custom observation (W-R-4, F-2). R-5 DOC living depth paragraph and Table 2 (W-R-5, F-3). R-6 PR_BODY name the live custom witness (W-R-6, F-1 F-2). R-9 TEST/CODE: a live validate read of the 8,000-wrap fraction nest does not throw and returns a defect (F-6). Follow-ups: R-7 PR_BODY cargo witnesses (W-R-7, F-4). R-8 CHANGELOG pin restage (W-R-8, F-5)."
  },
  {
    "id": "REASSURE",
    "text": "Supported on this head for the examined fixtures: TypeScript inspect of a 2,000-level fraction nest keeps a bounded set of paths; default live reads keep an at-limit valid line as one record, hold back an otherwise valid past-limit line, including an 8,000-wrap nest, and quarantine a deep repeated name; a custom 4,000-wrap fraction nest is quarantined; the pin matches the Linux CI artifact from run 50480282634. Not supported: that the issue 462 bound holds for every supported live read, including validate; that a validate read of an 8,000-wrap nest does not throw."
  },
  {
    "id": "BLOCKED-CRASH",
    "text": "BLOCKED is used. Spec §1.5 says a reader MUST NOT crash on any line, however deeply nested. On this head, readReceiptFile with a caller validator threw RuntimeError on an 8,000-wrap fraction nest. The same throw occurred on base with the base Linux Wasm, so origin is PRE_EXISTING. A pre-existing crash still leaves this head non-conforming. Default reads of the same nest held back and did not throw; that limits prevalence and does not retire the MUST. F-1, F-2, and F-3 remain required repairs."
  },
  {
    "id": "BLIND",
    "text": "The fresh blind pass ran in a fresh Task context. B-F-1 corroborates F-1. B-F-2 is F-6. The blind paper left origin UNKNOWN because it lacked a matching base Wasm. The front office later downloaded the base Linux artifact, matched it to the base pin, and reproduced the throw on base. Origin of F-6 is PRE_EXISTING."
  }
]
```

## Path to READY

```json
[
  "F-1",
  "F-2",
  "F-3",
  "F-6"
]
```

## Batched follow-ups

```json
[
  "F-4",
  "F-5"
]
```

## Probe triage

```json
[
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-1",
    "notes": "W-P-1 live integerPlaces path count. Oracle distinguishes this head. Not yet a maintained test."
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-2",
    "notes": "W-P-2 rebuilt deep-path entries. Investigative panic, not a shipped-suite failure."
  },
  {
    "disposition": "RETAIN_IN_SPECIALIZED_SUITE",
    "id": "P-3",
    "notes": "W-P-3 validate-read time and RSS. One host, few trials, no justified unit threshold."
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-4",
    "notes": "W-P-4 custom integer fraction past 127 quarantines on a live TypeScript caller schema."
  },
  {
    "disposition": "PROMOTE",
    "id": "P-5",
    "notes": "W-P-5 maintained strict-bound inspect tests already express the TypeScript helper bound."
  },
  {
    "disposition": "PROMOTE",
    "id": "P-6",
    "notes": "W-P-6 maintained default-read depth and deep-repeat tests already express those outcomes."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-7",
    "notes": "W-P-7 pin identity hashes for this head."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-8",
    "notes": "W-P-8 repository gate and CI log reads. They do not observe F-1."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-9",
    "notes": "W-P-9 default-read corroboration. levels in that script is wrap count."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-10",
    "notes": "W-P-10 faulty schema that did not name nested n."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-11",
    "notes": "W-P-11 faulty schema that marked /value integer."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-12",
    "notes": "W-P-12 inspect-bound setup failure."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-13",
    "notes": "W-P-13 native count setup failure under no_std."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-14",
    "notes": "W-P-14 incomplete 8,000-level validate read, not used as a measurement."
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-15",
    "notes": "Blind B-A-5 rematerialized deep_entries. Same missing observation as P-2. Not a maintained test."
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-16",
    "notes": "Blind B-A-9 and front-office 8,000-wrap validate throw. Oracle: readReceiptFile must not throw on a deeply nested line. Not yet a maintained test."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-17",
    "notes": "Front-office origin replay of the 8,000-wrap throw on base with the matching Linux Wasm. Identity of that artifact is a case check."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-18",
    "notes": "Blind B-A-13 interrupted AJV 2,000/5,000 custom read. Incomplete; not used as a crash measurement."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-19",
    "notes": "Blind failed setups: no_std compile of the rematerialization probe, empty native binary path, overwritten first stderr."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "This change has no poll or retry loop.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "The change does not keep a prior positive receipt across a later refusal.",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "M-A-1",
      "H-A-5"
    ],
    "notes": "Pin, Linux artifact, and bundled bytes name one module. Loader hashes bytes against the pin. Published tarball not examined.",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "reason": "Reader library change; no recovery command is generated.",
    "row": "CLI and recovery commands",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "H-A-6",
      "M-A-8"
    ],
    "notes": "Holmes ran bun test, bun run check, bun run typecheck, cargo fmt, and core clippy. Cargo job logs show the RD-128b tests. Full local cargo workspace, Wasm clippy, and Wasm-boundary Bun suites were not re-run. generate:check was not re-run.",
    "row": "Repository conventions",
    "status": "EXERCISED"
  }
]
```

## Notes

```json
"BLOCKED for pull request 678 at c11c50fa7410cdcd807ee6572d44bf907262fedd. Spec §1.5 says a reader MUST NOT crash on any line, however deeply nested. A caller-validated read of an 8,000-wrap fraction nest threw on this head and on base. Path to READY: R-1 (F-1 F-6), R-2 (F-1 F-2), R-3 (F-2), R-4 (F-2), R-5 (F-3), R-6 (F-1 F-2), R-9 (F-6). F-1 and F-6 are open HIGH findings. Default-read and pin identity claims hold for the examined fixtures. Local front-office bun test once failed RD-19 under suite load and passed in isolation; Holmes later recorded 2136 pass, 11 skip, 0 fail; CI checks job recorded 2136 pass and 0 fail. The fresh blind pass ran in a fresh context. Checker basis FRESH_AGENT; recommendation issue as drafted. Coverage limits: Python reader, native CLI, recorded queryReceipts timing, 50,000-level validate reads, Linux rebuild of the module, generate:check, local Wasm-boundary suites, the exact Wasm trap site inside the module, and published tarball. Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
