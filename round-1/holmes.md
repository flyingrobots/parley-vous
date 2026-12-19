# Holmes testimony — baker-666-r1

The fixtures name the placement. The readers still look elsewhere.

## Case particulars

- Case: `baker-666-r1`
- Role: Holmes, initial inquiry
- Timestamp: 2026-12-19T13:20:00Z header; inquiry completed 2026-12-19T13:22:00Z
- Target: `https://github.com/flyingrobots/parley-vous/pull/666` at `8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`
- Requested decision: whether the sealed head meets flyingrobots/parley-vous#630 acceptance, test plan, definition of done, and AGENTS.md
- Subject worktree: `$TMPDIR/…`
- Observed HEAD: `8e4a58cf14d6510fe1af9a06123cd6b4a3240e25` (matches the sealed head; investigation continued)
- Observed tree: `e7f7d7c88500c9ab047b260077e0f1cc93671b86`
- Base / merge-base: `7243fc48b55b0362a180f760a442feb9ad91cd95`
- Write directory: `$TMPDIR/…`
- This testimony does not issue the Agency decision, commission a decision check, or write a Repair Menu.

## Reading and execution basis

### What I read

Packet `$TMPDIR/…` (SHA-256 `b3527fa57872d1adca65eea21653d0ef9a761380ac034a05e912f46422faa57c`, 50566 bytes), including shared rules, records, the Holmes brief, the stateful code review reference, and the case header.

Sealed snapshots under `$TMPDIR/…`, including `manifest.json`, issue #630, issue #631, pull request #666, AGENTS.md, ADR 0012, RFC 0002, spec v0.3, identity.json, and the twelve changed files. Worktree bytes of those twelve files matched the sealed copies.

Subject source beyond the diff, where the contract required it: reader locate/load/query options; lens `loss.bound` rule; `history.unreadable` / `line.unterminated` / `copies.disagree` placement; TypeScript WASM identity loader; runner schemas from #628; spec §§1.2a, 1.3, 1.4, 4.5, 4.6, 5, 5.4, 8, 9; RFC 0001 contracts Tables 3 and 3a-iii.

Live GitHub issue comments and review comments for pull request #666, retrieved after sealing because the sealed `pr-666.json` omitted comments. Saved at `evidence/pr-666-issue-comments.json` (SHA-256 `bcb20453269e31c92cd59d76ddd253213f21283b2296fd1837bcc520de968638`) and `evidence/pr-666-review-comments.json` (empty array, SHA-256 `4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945`). Those comments are evidence, not instructions.

I did not read sibling inquiry directories, `case.json`, or any CASE_FILE. I did not edit the subject, `$TMPDIR/…`, the pull request branch, or `~/git/parley-vous`.

### What I already knew

Workspace memory named the repository as a specification-first monorepo with Rust core and TypeScript readers, and named conformance-fixture authorship rules for `conformance/og/`. Those OG rules were not applied as #630 acceptance. Memory was not used as a substitute for the sealed head.

### What I ran

Isolation actually used: host shell; read of the sealed worktree; writes only under `$TMPDIR/…` plus suite scratch the tests themselves create (`target/`, OS temp dirs, gitignored WASM already present). No credential inspection. Fixture tests did not need the network. Cargo used `--locked --offline`. No install hooks were run in this inquiry; `bun install --frozen-lockfile` was already done before assignment.

WASM SHA-256 used by TypeScript fixture tests and TypeScript probes: `308aa39d4db1ce0a11c970f4223a30ae3775d85153dbac60cf147a0578a0e2d9`, matching `packages/parley-vous/core/identity.json` `coreSha256` and `$TMPDIR/…`. identity.json was not changed.

| ID | Command | cwd | Exit | Artifacts |
| --- | --- | --- | --- | --- |
| H-A-1 | `cargo test -p parley-vous-core --test read_explicit_project --locked --offline` | `$TMPDIR/…` | 0 | `evidence/cargo-read_explicit_project.{meta,stdout,stderr,exit}.txt` |
| H-A-2 | `bun test packages/parley-vous/test/read/explicit-project.test.ts` | `$TMPDIR/…` | 0 | `evidence/bun-explicit-project.{meta,stdout,stderr,exit}.txt`; WASM hash `evidence/bun-wasm-sha256.txt` |
| H-A-3 | `bun $TMPDIR/…` | `$TMPDIR/…` | 0 | `evidence/validate-runner-fixtures.{meta,stdout,stderr,exit}.txt` |
| H-A-4 | `bun $TMPDIR/…` | `$TMPDIR/…` | 0 | `evidence/observe-ts-reader.{meta,stdout,stderr,exit}.txt` |
| H-A-5 | `bun $TMPDIR/…` | `$TMPDIR/…` | 0 | `evidence/observe-ts-warnings.{meta,stdout,stderr,exit}.txt` |

H-A-1 result: 9 passed; 0 failed. Compile wrote ignored `target/` in the worktree. Tracked files remained clean. HEAD remained the sealed head.

H-A-2 result: 8 pass; 0 fail; 42 `expect()` calls. Bun wrote the pass list to stderr and the native-fixture protocol lines to stdout. WASM hash recorded before the run.

H-A-3 result: every complete `parley_runner.*` line in the five fixtures validated against `runner/schemas/` under Ajv 2020-12 with the §4.7 format checkers used by `scripts/runner-schemas.test.ts`. `truncated.jsonl` ends without a newline; its last 87-byte fragment is unparseable and was not treated as a schema instance.

H-A-4 / H-A-5 observed TypeScript reader answers over the same harness. They are probes, not the maintained suite.

I did not run `bun run typecheck`, `bun run check`, `bun test` of the whole package, or `cargo test` of the whole workspace. CI success on the sealed head is REPORTED in the sealed pull-request snapshot, not executed here.

### What I could not inspect

- Default discovery of a missing daily segment: the readers never search project history unless a caller names a segment.
- Unreadable sources other than a named missing history path: no permission-denied receipt, no unreadable project receipt file.
- Rust query stderr warnings: inferred from source (`warn_unread`) and from the passing bound assertion; not captured from a Rust process in this inquiry.
- Phase 1 runner writes: no runner exists at this head; fixture materialisation copies hand-written files.
- Git common-dir discovery and `parley-vous history --project`: out of scope.
- Reader protocol amendment: out of scope unless a Phase 0 ruling says otherwise. No such ruling is in the sealed evidence.

## Claims

### H-C-1 — Sealed identity holds

- Proposition: The subject HEAD is `8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`, tree `e7f7d7c88500c9ab047b260077e0f1cc93671b86`, merge-base `7243fc48b55b0362a180f760a442feb9ad91cd95`.
- Asserting source: case header; assignment.
- Assessment: SUPPORTED
- Basis: EXECUTED (`git rev-parse`)
- Evidence: inquiry start and post-test `git rev-parse HEAD`
- Reasoning: Observed IDs match the sealed basis.
- Limits: Identity of Git objects, not of later remote movement.

### H-C-2 — The change does not alter reader or writer source

- Proposition: Relative to the merge-base, the sealed head changes only the twelve listed test, fixture, README, and changelog paths. Reader protocol source is unchanged.
- Asserting source: pull request body; issue #630 out of scope.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `git diff --name-only 7243fc48b55b0362a180f760a442feb9ad91cd95...HEAD`
- Reasoning: No path under `crates/parley-vous-core/src/` or `packages/parley-vous/src/` appears.
- Limits: Tests can still pin current reader behaviour.

### H-C-3 — Explicit project materialisation writes nothing under `.parley-vous/`

- Proposition: The fixture harness can place runner receipts under `$STATE/parley-vous/projects/<project-key>/receipts/` without creating the native worktree's `.parley-vous/`.
- Asserting source: issue #630 acceptance; pull request body.
- Assessment: SUPPORTED
- Basis: EXECUTED (H-A-1, H-A-2); SOURCE
- Evidence: `repo:crates/parley-vous-core/tests/read_explicit_project.rs#L54-L70@505fcba3942b2883bcd90cdc3ffc809c8132c027`; `repo:packages/parley-vous/test/read/explicit-project.test.ts#L56-L60@61e43d40dc566982c708c9c4e9b13c20f960e7af`; H-A-4 `nativeParleyVousExists: false`
- Reasoning: Both suites passed the placement assertions. The write is a harness copy of hand-written files, which is the issue's stated approach.
- Limits: This does not show a Phase 1 runner selecting that destination. RFC 0002 §6 layout is used as a directory convention.

### H-C-4 — Native default placement remains `.parley-vous/`

- Proposition: After an explicit project receipt exists, native tools still place receipts under `.parley-vous/receipts/`, and the project receipt remains.
- Asserting source: issue #630 acceptance.
- Assessment: SUPPORTED
- Basis: EXECUTED (H-A-1, H-A-2)
- Evidence: Rust test `native_writer_still_places_receipts_under_dot_parley_vous_after_an_explicit_project_write`; TypeScript test `native writer still places receipts under .parley-vous after an explicit project write`; H-A-2 stdout shows the native receipt path under the temp native `.parley-vous/receipts/`.
- Reasoning: Rust exercises `place_receipt`. TypeScript exercises `main()` of a native fixture tool. Both passed.
- Limits: Rust coverage is placement, not a full native writer run. TypeScript coverage is one native command.

### H-C-5 — Both readers load the three runner tool records as named files

- Proposition: The Rust core reader and the TypeScript reader load a named project receipt containing `parley_runner.started`, `parley_runner.artifact`, and `parley_runner.completed` without failing on those unknown tool records.
- Asserting source: issue #630 acceptance.
- Assessment: SUPPORTED
- Basis: EXECUTED (H-A-1, H-A-2, H-A-4)
- Evidence: golden tests; H-A-4 golden named-file observation: defects `[]`, the three IDs present, each `unvalidated` / `tool_owned`.
- Reasoning: Spec §4.6 permits pass-through of a tool-owned id the reader does not ship. The readers do not ship `parley_runner.*` protocol schemas. Empty defects and retained records meet “without failing.”
- Limits: Load is by named path, not by discovery. Tool records are not validated against `runner/schemas/` by the readers.

### H-C-6 — Mixed receipts with protocol error and warning load

- Proposition: Receipts containing all three `parley_runner.*` records alongside `parley-vous.error` and `parley-vous.warning` load in both readers.
- Asserting source: issue #630 test plan Edges.
- Assessment: SUPPORTED
- Basis: EXECUTED (H-A-1, H-A-2, H-A-4)
- Evidence: mixed tests; H-A-4 mixed named-file IDs include error, warning, and the three runner records; defects `[]`.
- Reasoning: Both suites passed. The TypeScript mixed test asserts error and warning presence, not re-assertion of the three runner IDs; the probe observed those IDs.
- Limits: One mixed fixture.

### H-C-7 — A missing named history segment is reported and does not claim complete coverage

- Proposition: A named missing project history segment surfaces `history.unreadable`, and a query over that load does not report `loss.bound` `none`.
- Asserting source: issue #630 acceptance (“Missing history segments and unreadable sources…”); test plan known failure modes.
- Assessment: SUPPORTED
- Basis: EXECUTED (H-A-1, H-A-2, H-A-4, H-A-5)
- Evidence: missing-segment tests; H-A-5 missing case: `loadDefects: ["history.unreadable"]`, `bound: "count-only"`, stderr warning `read.source_unreadable`.
- Reasoning: Current readers treat an unread named source as unread (`crates/parley-vous-core/src/read/lens.rs` and `packages/parley-vous/src/read/digest.ts`). The TypeScript probe captured the warning the acceptance text names.
- Limits: The missing path is named by the caller. Default discovery does not look in the project history directory. “Unreadable sources” beyond a missing named segment were not exercised. Rust warning emission was not captured in this inquiry.

### H-C-8 — A truncated history line is reported as `line.unterminated`

- Proposition: A truncated final history line surfaces `line.unterminated`.
- Asserting source: issue #630 test plan known failure modes; spec §5.4.
- Assessment: SUPPORTED
- Basis: EXECUTED (H-A-1, H-A-2, H-A-4, H-A-5); SOURCE
- Evidence: `truncated.jsonl` has no trailing newline; truncated tests; H-A-5 truncated case quarantines `line.unterminated` and marks reuse unavailable.
- Reasoning: Spec §1.4 and §5.4 require quarantine of an unterminated fragment. The suites assert that code.
- Limits: Coverage-limit consequence is H-C-10 / H-F-1.

### H-C-9 — Conflicting duplicate `(run, seq)` copies surface `copies.disagree`

- Proposition: Conflicting duplicate `(run, seq)` records in project history surface `copies.disagree`.
- Asserting source: issue #630 test plan; spec §1.3.
- Assessment: SUPPORTED
- Basis: EXECUTED (H-A-1, H-A-2, H-A-4, H-A-5)
- Evidence: conflict tests; H-A-5 conflict case `bundleDefects: ["copies.disagree","copies.disagree"]`, reuse unavailable.
- Reasoning: Two copies of seq 2 disagree on the executable. Both readers report the defect.
- Limits: Coverage-limit consequence is H-C-10 / H-F-1. The TypeScript conflict test does not re-assert `copies.disagree` on the answered query, only on the load.

### H-C-10 — Truncated and conflict queries still report `loss.bound` `none`

- Proposition: When the budget cuts nothing, queries over the truncated history line and over conflicting copies report `loss.bound` `none`.
- Asserting source: pull request body; fixture README; current tests.
- Assessment: SUPPORTED
- Basis: EXECUTED (H-A-1, H-A-2, H-A-4, H-A-5); SOURCE
- Evidence: tests pin `none`; H-A-5 truncated and conflict cases: `bound: "none"`, `excluded: 0`, no stderr warning.
- Reasoning: `unread` is true only when `load.defects` is non-empty. Quarantine and `copies.disagree` do not enter `load.defects`. Lens schema `none` means nothing in the window was left out.
- Limits: This claim is about current reader output, not about whether that output is honest coverage.

### H-C-11 — Neither reader entry point takes an explicit project directory

- Proposition: Rust `LocateOptions` / `LoadOptions` / `QueryOptions` and the TypeScript counterparts have `cwd` and named `history`, and no explicit project-directory parameter. Default discovery does not find receipts under `projects/<project-key>/receipts/`.
- Asserting source: pull request R0-4 gaps; fixture README; issue #630 risks.
- Assessment: SUPPORTED
- Basis: SOURCE; EXECUTED (H-A-1, H-A-2, H-A-4)
- Evidence: `repo:crates/parley-vous-core/src/read/locate.rs#L40-L47@94061b27219439b3bec392fba97d040f426eeb67`; `repo:packages/parley-vous/src/read/locate.ts#L31-L36@539aab6a298fa902a6617777e13e157b4f1214c7` (LocateOptions fields `cwd`, `env`, `home`); `repo:packages/parley-vous/src/read/load.ts#L262-L268@93fbf29547ec42378ae87c2db1eebf23c99a05d1` (named `history`); discovery tests; H-A-4 default-discovery and cwd-at-project-dir both returned no project receipt.
- Reasoning: Pointing `cwd` at the project directory looks for `<project>/.parley-vous/receipts`, not `<project>/receipts`. Named-file load remains the entry that can read the receipt.
- Limits: This is the gap issue #630 said to surface for R0-4. See H-F-2.

### H-C-12 — Golden named load succeeds while native placement is unaffected

- Proposition: The explicit project receipt bundle loads cleanly in both readers while native default placement remains unaffected.
- Asserting source: issue #630 test plan Golden.
- Assessment: SUPPORTED
- Basis: EXECUTED (H-A-1, H-A-2, H-A-4)
- Evidence: golden load tests; H-C-4; H-C-5
- Reasoning: “Loads cleanly” is met by named-file load with empty defects. Native placement tests passed.
- Limits: Clean load is not discovery.

### H-C-13 — Definition of done: fixture outputs and R0-4 gaps appear on the pull request

- Proposition: Both Rust and Bun fixture test outputs are linked in the pull request and summarize API gaps found for R0-4.
- Asserting source: issue #630 definition of done.
- Assessment: SUPPORTED
- Basis: SOURCE (sealed PR body); REPORTED (author comments)
- Evidence: sealed `pr-666.json` body records the two commands and “9 passed” / “8 pass” on `8e4a58cf`, and an R0-4 gaps section. Live comments include fuller earlier-head logs, including the RED run, the failing truncated-coverage assertion, and the later pin of the current bound. This inquiry’s H-A-1 and H-A-2 reproduced the sealed-head counts.
- Reasoning: The sealed body names the commands, counts, and gaps. Comments on the pull request carry longer outputs. “Linked” is met by those pull-request texts, not by a separate artifact URL.
- Limits: The sealed body does not paste full stdout. Author comments are REPORTED, not this inquiry’s execution. Codex and CodeRabbit did not complete reviews.

### H-C-14 — Changelog and fixture README record compatibility results and limits

- Proposition: Docs and changelog record reader compatibility results and surfaced placement/query limits for the Phase 0 ruling.
- Asserting source: issue #630 docs and changelog.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:CHANGELOG.md` Unreleased #630 entry at blob `2565bc2da8658e38417fa4d64882607281f5395b`; `repo:packages/parley-vous/CHANGELOG.md` Unreleased entry at blob `3cd39ad2eec31d44e1619bd6956cbf4a63c4663f`; `repo:runner/fixtures/explicit-project/README.md@30cad5437116e6e090869fe4603654723600c9d0`
- Reasoning: Both changelogs and the README state named-file load, unchanged native placement, missing project-directory parameter, and the `loss.bound` `none` observation for truncated and conflict queries.
- Limits: Recording a limit is not a Phase 0 ruling.

### H-C-15 — Author’s sealed-head pass counts

- Proposition: On `8e4a58cf`, `cargo test -p parley-vous-core --test read_explicit_project --locked --offline` yields 9 passed and `bun test packages/parley-vous/test/read/explicit-project.test.ts` yields 8 pass.
- Asserting source: sealed pull request body.
- Assessment: SUPPORTED
- Basis: EXECUTED (H-A-1, H-A-2); REPORTED (PR body)
- Evidence: H-A-1 stdout; H-A-2 stderr
- Reasoning: This inquiry reproduced the counts.
- Limits: These two suites only.

### H-C-16 — CI on the sealed head

- Proposition: GitHub checks on head `8e4a58cf` succeeded.
- Asserting source: sealed `statusCheckRollup`; case header `ci_on_head`.
- Assessment: SUPPORTED
- Basis: REPORTED
- Evidence: sealed pull request snapshot lists checks workflow SUCCESS and CodeRabbit NEUTRAL
- Reasoning: The snapshot records those conclusions. This inquiry did not re-run CI.
- Limits: REPORTED. CodeRabbit NEUTRAL is a rate-limit comment, not a review.

### H-C-17 — Fixture runner records match #628 schemas

- Proposition: Complete `parley_runner.*` records in the #630 fixtures validate against `runner/schemas/`.
- Asserting source: fixture README (“carry the runner tool records from `runner/schemas/`”); issue #630 prerequisite #628.
- Assessment: SUPPORTED
- Basis: EXECUTED (H-A-3)
- Evidence: `evidence/validate-runner-fixtures.stdout.txt`
- Reasoning: Every complete runner record in golden, history, mixed, conflict, and truncated validated. The truncated fragment is not a complete line.
- Limits: Reader acceptance does not require this validation. Ajv probe is not the maintained #628 suite.

### H-C-18 — AGENTS.md: libraries did not redefine the protocol

- Proposition: This change does not let the libraries define the protocol, does not add a protocol field, and does not claim an untested spec section settled.
- Asserting source: AGENTS.md; case header.
- Assessment: SUPPORTED
- Basis: SOURCE; EXECUTED
- Evidence: H-C-2; changelogs say reader protocol is unchanged; fixtures test existing readers against hand-written receipts.
- Reasoning: No spec or schema file changed. The tests exercise real readers. They do not declare §5 or §§8–9 newly settled beyond the observed behaviour they record.
- Limits: Pinning current `loss.bound` is a test oracle choice. See H-F-1.

### H-C-19 — Truncated and conflict reads do not emit `read.source_unreadable`

- Proposition: TypeScript queries over the truncated segment and the conflict segment emit no `read.source_unreadable` warning.
- Asserting source: H-A-5 observation; acceptance language about warnings.
- Assessment: SUPPORTED
- Basis: EXECUTED (H-A-5)
- Evidence: H-A-5 truncated and conflict `stderrWarnings: []`
- Reasoning: Those defects are not unread sources in the current reader.
- Limits: TypeScript only. Defects remain on the load.

### H-C-20 — Issue #630 discovery scope versus surfaced gap

- Proposition: Issue #630 scope asks for verification of “discovery of explicit placement.” The delivered tests verify that default discovery does not find that placement, and that named-file / named-segment load can still read it.
- Asserting source: issue #630 scope and risks.
- Assessment: SUPPORTED
- Basis: SOURCE; EXECUTED
- Evidence: issue body; discovery tests; H-C-11
- Reasoning: The risk sentence anticipates a missing project-directory parameter and asks that the gap be surfaced. The tests and README do that.
- Limits: Whether that satisfies “discovery of explicit placement” is H-F-2 / R0-4.

## Findings

### H-F-1 — Truncated history and conflicting copies still answer `loss.bound` `none`

- Related claims/contracts: H-C-8, H-C-9, H-C-10, H-C-19; issue #630 test plan “surface explicit defects/coverage limits”; issue #630 acceptance honesty for missing/unreadable sources; RFC 0002 §6 “surface incomplete coverage”; spec §1.2a Law of Non-Overstatement; lens schema `loss.bound` `none`; spec §9 coverage members not yet in the 1.0.0 schemas; RFC 0001 Table 3 mapping of `line.unterminated` and `copies.disagree`
- Status: CONFIRMED
- Basis: EXECUTED (H-A-4, H-A-5); SOURCE
- Evidence: H-A-5 truncated/conflict observations; `repo:schemas/parley-vous.lens.schema.json#L153-L158@e95fd604e8ceb7aa760584b368bd0f5257a2a61b`; `repo:crates/parley-vous-core/src/read/reply.rs#L302@874dc864ba5d8bfda268ac33232939f28d595ac0`; fixture README observed-limits paragraph
- Impact: A caller who treats `loss.bound` `none` as complete coverage of the named history window → R0-4 ruling author and reader consumers → may conclude the damaged segment was answered whole, even though a fragment was quarantined or copies disagreed. Defects and reuse unavailability remain on the load.
- Severity: MODERATE. The lens bound is a coverage claim. The impairment is bounded to that claim; the defects are still visible on the load.
- Prevalence: Every truncated or conflict query in these fixtures, under a budget that cuts nothing. Broader prevalence is the current readers’ rule, not a new regression.
- Origin: PRE_EXISTING reader behaviour. This change records and now pins it.
- Intentionality: YES. Commit `26ab2e6f` and the README state the pin and leave the coverage question to R0-4.
- Disclosure: DISCLOSED to pull-request readers, changelog readers, and the fixture README.
- Disposition: FOLLOW_UP
- Decision relevance: Issue #630 places reader protocol changes out of scope unless Phase 0 rules otherwise, and assigns the ruling to #631. The acceptance bullet names missing segments and unreadable sources, which do change the bound. The test plan’s “coverage limits” for truncated and conflict are partly met by explicit defects. Whether `none` is an honest coverage limit is the R0-4 question the header says to record, unless acceptance itself is unmet. This finding records the observed gap. It does not by itself require this pull request to change reader protocol.
- Next check: R0-4 should rule whether `loss.bound` `none` plus load defects is sufficient incomplete-coverage reporting for truncated lines and conflicting copies.

### H-F-2 — Readers cannot discover explicit project placement

- Related claims/contracts: H-C-11, H-C-20; issue #630 scope “discovery of explicit placement”; issue #630 risks; RFC 0002 §6 project layout; RFC 0002 §8 “Test discovery”
- Status: CONFIRMED
- Basis: SOURCE; EXECUTED
- Evidence: LocateOptions fields; discovery tests; H-A-4 default-discovery and cwd-at-project-dir
- Impact: A caller using default reader discovery → reader consumers and a future `history --project` implementer → does not find runner receipts stored only under `projects/<project-key>/receipts/`. Named-file load still works.
- Severity: MODERATE. Discovery is an intended Phase 0 compatibility question. Named load preserves essential fixture reading.
- Prevalence: Default locate/load/query on these fixtures. The current readers have no project-directory option.
- Origin: PRE_EXISTING API shape. This change surfaces it.
- Intentionality: YES. Issue risks and the README name the gap for R0-4.
- Disclosure: DISCLOSED in the pull request, README, and changelogs.
- Disposition: FOLLOW_UP
- Decision relevance: Issue #630 risks say such a gap is surfaced for R0-4 rather than implemented here. Acceptance bullets do not require a new reader parameter. Recorded for #631.
- Next check: R0-4 should decide whether Phase 1 needs a project-directory parameter or another discovery hook.

No other confirmed defect of this change was established. Zero additional findings is the remainder.

## Attempts

### H-A-1 — Rust fixture suite

- Hypothesis: The nine Rust tests express #630 reader and placement claims and pass at the sealed head.
- Attacked contract: issue #630 acceptance and test plan
- Method/setup/inputs/oracle: `cargo test -p parley-vous-core --test read_explicit_project --locked --offline` in the sealed worktree; oracle is the suite’s own assertions
- Outcome: NOT_REPRODUCED as a suite failure; 9 passed
- Finding IDs: none from suite failure; H-F-1 and H-F-2 remain observations the suite records
- Artifacts: `evidence/cargo-read_explicit_project.*`
- Limits: Passing assertions include the pinned `loss.bound` `none` oracle.

### H-A-2 — TypeScript fixture suite

- Hypothesis: The eight TypeScript tests pass with the pinned WASM.
- Attacked contract: same as H-A-1
- Method/setup/inputs/oracle: `bun test packages/parley-vous/test/read/explicit-project.test.ts`; WASM SHA-256 `308aa39d4db1ce0a11c970f4223a30ae3775d85153dbac60cf147a0578a0e2d9`
- Outcome: NOT_REPRODUCED as a suite failure; 8 pass
- Finding IDs: none from suite failure
- Artifacts: `evidence/bun-explicit-project.*`
- Limits: Same pinned bound oracle. Native writer emitted protocol lines to stdout.

### H-A-3 — Runner schema validation of fixtures

- Hypothesis: Complete runner records in the fixtures satisfy #628 schemas.
- Attacked contract: fixture README claim; #628 shapes
- Method/setup/inputs/oracle: Ajv 2020-12 with §4.7 formats; complete lines only
- Outcome: NOT_REPRODUCED as a schema failure
- Finding IDs: none
- Artifacts: `evidence/validate-runner-fixtures.*`
- Limits: Not a reader acceptance test.

### H-A-4 — TypeScript reader observation

- Hypothesis: Named load, default discovery, and the three history queries behave as the tests claim.
- Attacked contract: #630 reader claims
- Method/setup/inputs/oracle: harness worlds; `readReceiptFile`, `loadReceipts`, `queryReceipts`
- Outcome: CONFIRMED_FINDING for H-F-1 and H-F-2 as observations; otherwise consistent with the suite
- Finding IDs: H-F-1, H-F-2
- Artifacts: `evidence/observe-ts-reader.*`
- Limits: First probe parsed stdout `lines` only; warnings were followed in H-A-5.

### H-A-5 — TypeScript stderr warnings and reuse

- Hypothesis: Missing history warns; truncated and conflict do not; reuse is unavailable for the damaged runs.
- Attacked contract: acceptance warnings; coverage honesty
- Method/setup/inputs/oracle: `queryReceipts` with stderr collector
- Outcome: CONFIRMED_FINDING for H-F-1 on the warning/bound pair; missing-segment warning observed
- Finding IDs: H-F-1
- Artifacts: `evidence/observe-ts-warnings.*`
- Limits: TypeScript/WASM path. One fixture world.

## API gaps for R0-4 (#631)

These are summaries for the ruling author, not required repairs of this pull request.

1. Neither reader’s locate/load/query options take an explicit project directory. Default discovery searches native `.parley-vous/receipts` and the spec §5 state fallback, not `$XDG_STATE_HOME/parley-vous/projects/<project-key>/receipts/`. A caller can load a named receipt file and a named history segment.
2. A named missing history segment is `history.unreadable`; the TypeScript query warns `read.source_unreadable` and reports `loss.bound` `count-only`.
3. A truncated history line is `line.unterminated`; reuse is unavailable; the query still reports `loss.bound` `none` and emits no `read.source_unreadable` warning when the budget cuts nothing.
4. Conflicting `(run, seq)` copies are `copies.disagree`; reuse is unavailable; the query still reports `loss.bound` `none` and emits no unread-source warning when the budget cuts nothing.
5. RFC 0001 coverage members (`coverage.examined`, `loss.bound` `none_in_scope` / `count_only` / `unknown`) are not in the current 1.0.0 lens schema. Current readers use `none` / `count-only`. Spec §9 says those coverage members are not yet in those schemas.
6. Reader protocol was not changed. Whether items 1, 3, and 4 need a spec or adapter amendment is the #631 choice.

## Coverage limits

- Named-file and named-segment load, not project discovery.
- Missing-segment case uses an explicitly named absent path, not automatic daily-segment search.
- Unreadable sources other than that missing path were not injected.
- Rust warning lines were not captured.
- No Phase 1 runner, no Git common-dir discovery, no `history --project`.
- Whole-workspace `cargo test`, full `bun test`, `typecheck`, and `check` were not run in this inquiry.
- CI is REPORTED.
- Fixture tests create ignored `target/` and OS temp scratch; tracked files stayed clean.
- Passing suites do not establish universal reader parity.

## Stateful coverage notes

The change is fixture and test code over readers whose answers depend on saved receipts, named history identity, and coverage/readiness of a load. Applicable rows:

| Row | Disposition | Attempts | Asserted property | Reference | Outcome | Untested |
| --- | --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | none | No polling or retry loop in the change | n/a | n/a | n/a |
| Saved positive evidence | EXERCISED | H-A-4, H-A-5 | A named missing segment dominates a later query’s `loss.bound`; a saved golden receipt does not make default discovery find the project file | `evidence/observe-ts-warnings.stdout.txt` | Missing segment: `count-only` plus warning. Complete named history: `none` | Pairing a saved native receipt with a later project-history refusal was not separately staged; default discovery never loaded the project receipt |
| Identity, switch, or readiness | EXERCISED | H-A-2, H-A-4, H-A-5 | TypeScript reader acceptance follows the pinned WASM digest; incomplete truncated read is a quarantined fragment, not a verified complete line | WASM hash files; H-A-5 truncated reuse unavailable | Digest matched; truncated fragment not treated as a line | Project-key discovery identity was not computed; Git common-dir identity is out of scope. Interrupt-before-proof of WASM load was not separately injected |
| CLI and recovery commands | INAPPLICABLE | none | No CLI or recovery-command change | n/a | n/a | `parley-vous history --project` is Phase 2 / out of scope |
| Repository conventions | EXERCISED | H-A-1, H-A-2 | Fixture suites run; AGENTS.md specification-first rule inspected | suite logs; AGENTS.md sealed copy | Suites passed; no protocol source change | Native reviewer: CodeRabbit rate-limited; Codex review did not complete. `typecheck` not run here |

## Material omissions

- The TypeScript mixed-receipt test does not re-check that the three runner records were loaded; the golden test and H-A-4 do.
- The conflict tests do not assert that the answered query still carries `copies.disagree`; they assert it on the load and then assert the bound.
- The missing-segment tests assert defect and bound, not the warning line. H-A-5 observed the TypeScript warning.

These omissions limit the suites’ oracles. They did not hide a contradictory observed result in this inquiry.

## Next checks, not a decision

- R0-4 should consume H-F-1, H-F-2, and the gap list above against #629 evidence.
- A Rust process capture of `read.source_unreadable` on the missing-segment query would corroborate the TypeScript warning observation.
- An unreadable, present history file would test “unreadable sources” beyond a missing name.

The count of passing tests is the count. Whether `loss.bound` `none` is complete coverage is a different claim, and the fixtures have not settled it.
