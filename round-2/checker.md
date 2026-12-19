# Decision check: baker-street-pr679-r2

This paper is a decision check of the draft case. It does not issue READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED. It does not implement repairs, edit original testimony, or change `$TMPDIR/…`.

## Reviewer basis

- Actual reviewer basis: FRESH_AGENT
- Prior exposure: this checker had not seen pull request 679, case `baker-street-pr679-r2`, or case `baker-street-pr679` before this assignment. After the r2 papers and original testimony were read, the prior case was opened only as historical record. Round 1 recorded Decision READY, findings F-1 and F-2, and a SEQUENTIAL_SELF_CHECK. Those prior verdicts were not treated as authority.
- Author overlap: none. This checker did not write pull request 679, the investigator testimony, or the draft case papers. Live GitHub author of pull request 679 is `flyingrobots`.
- Phase: decision check of draft case, round 2 of 2
- Voice: plain
- Timestamp: 2026-12-19T11:33:28Z, with HEAD rechecked at that time
- Sampling: not assigned. Optional seeded cross-examination was not used.

## Sealed identity

The sealed head is still `44474dc5d40273a83ff104c4f7803124400628a2`.

Checked at the start of this assignment and again at 2026-12-19T11:33:28Z:

- `$TMPDIR/…` HEAD `44474dc5d40273a83ff104c4f7803124400628a2`
- tree `f94128368897bba32a98aa7ed9509584c294cceb`
- merge-base and sealed base `8cb135f478d43d732103760c77714a400ac5fa15`
- `git status --porcelain` empty
- live pull request 679 head `44474dc5d40273a83ff104c4f7803124400628a2`, base `8cb135f478d43d732103760c77714a400ac5fa15`, state open
- Actions run 50478166605 `head_sha` `44474dc5d40273a83ff104c4f7803124400628a2`, conclusion success

If the head had moved, this check would have stopped. It did not.

## What was read and run

Read:

- packet `$TMPDIR/…`
- draft papers `CASE_FILE.md`, `ERRATA.md`, `FINDINGS_PROVISIONAL.md`
- authoritative record `$TMPDIR/…`
- original testimony: `BLIND_PASS.md`, `HOLMES.md`, `WATSON_FIRST.md`, `MORIARTY.md`, `WATSON_REPAIRS.md`
- issue snapshot, intended-behavior reading aid, pull request snapshot, CI snapshots, and the sealed diff
- candidate source, docs, changelogs, pin, loader, mixed test, and native held-back tests at the sealed head
- saved scratch logs and extracted Wasm modules named below
- prior case `$TMPDIR/…` only after the r2 record, as historical record

Reopened citations, not taken from testimony alone:

- `repo:crates/parley-vous-core/src/read/respond.rs#L42-L63@44474dc5d40273a83ff104c4f7803124400628a2`
- `repo:crates/parley-vous-core/src/read/respond.rs#L129-L167@44474dc5d40273a83ff104c4f7803124400628a2`
- `repo:packages/parley-vous/test/read/exact.test.ts#L625-L651@44474dc5d40273a83ff104c4f7803124400628a2`
- `repo:packages/parley-vous/core/identity.json@44474dc5d40273a83ff104c4f7803124400628a2`
- `repo:docs/topics/parley-read/README.md#L47@44474dc5d40273a83ff104c4f7803124400628a2`
- `repo:docs/topics/parley-read/README.md#L238@44474dc5d40273a83ff104c4f7803124400628a2`
- `repo:docs/topics/parley-read/README.md#L303@44474dc5d40273a83ff104c4f7803124400628a2`
- `repo:packages/parley-vous/README.md#L1617@44474dc5d40273a83ff104c4f7803124400628a2`
- `repo:docs/topics/parley-read/core-digest.md#L31@44474dc5d40273a83ff104c4f7803124400628a2`
- `repo:docs/topics/parley-read/core-digest.md#L67@44474dc5d40273a83ff104c4f7803124400628a2`
- both Unreleased changelog entries
- `heldBackRuns` in `packages/parley-vous/src/read/load.ts`
- `queryReceipts` / `rankedWithCore` / `recordRead` JavaScript-profile path
- base copies of the two API-table rows and the depth paragraph

This checker hashed saved extracted Wasm files, frozen testimony, and the draft papers. This checker queried live GitHub for the pull request head, run 50478166605, artifact 17306515289, and `coderabbitai[bot]` comments and reviews. This checker did not re-download the Linux CI zip, did not re-run the mixed fixture, and did not edit the worktree.

Frozen testimony hashes still match `evidence/front/frozen-testimony-sha256.txt`. Draft paper hashes match `papers/manifest.json`. `WATSON_REPAIRS.md` SHA-256 is `dac0aa778daa23c00f6f487d108ba9bcba086907f7f4e2c3db70267cab49b714`.

`coderabbitai[bot]` is not used as evidence of the product contract. Its comment, updated 2026-12-19T11:09:08Z, said: "No actionable comments were generated in the recent review." and "The warnings now identify only runs containing the matching number or reader-limit defect. A focused regression covers the mixed-defect case, and no concrete merge-blocking risk is established." The same comment also said: "I did not run the test" and "I could not verify from the repository that the pinned digest 847bf6c2... matches a build of this head." A later review by `coderabbitai[bot]` was APPROVED at commit `44474dc5d40273a83ff104c4f7803124400628a2`. Those bot statements do not replace the case probes.

## Checked IDs

Mandatory IDs: sealed head; F-1; F-2; C-1 through C-7; material reassurances; absence of REQUIRED_REPAIR; proposed follow-up repairs W-R-1 and W-R-2; P-1 through P-6; coverage-matrix rows; path to READY; draft decision READY; acceptance criteria.

No REQUIRED_REPAIR findings exist. No repair IDs are in `case.json`. Follow-up repairs live in Watson recall as W-R-1 and W-R-2 and remain PROPOSED.

## Per-ID results

### Sealed head

- Result: HOLDS
- Evidence: git identity above; live GitHub head matches.

### C-1 Mixed fixture on the sealed head

- Proposition: on head `44474dc5...`, a mixed load with one unrepresentable-number run and one depth-held run emits `read.number_unrepresentable` naming only the number run, and `read.beyond_reader_limit` naming only the depth run.
- Result: HOLDS
- Assessment check: SUPPORTED remains supported.
- Evidence: SOURCE of HEAD `warn_numbers` and `held_back` filters; saved logs `scratch/holmes/probes/warning-runs-head.stdout` (SHA-256 `230fb45f92dc190c40b16c349cd6833b798508fdcf101963de05817eb01a2d05`), `scratch/moriarty/logs/probe-head.stdout` (SHA-256 `9c08929d451992b29d9bc0a7a8f428f3907cddc430fa5f8b5f1240e834c26ab1`), `scratch/blind_pass/logs/mixed-head.stdout`. Number warning named `01M81NYC9E28S33150VJB00001` only, `runs_total` 1. Depth warning named `01M81NYC9E28S33150VJB00002` only, `runs_total` 1.
- Limits: JavaScript profile through the TypeScript host; finite mixed pairing. This checker inspected those logs and did not re-execute them.

### C-2 Base mixed fixture and maintained-test RED

- Proposition: on base `8cb135f4...` with the base Wasm pin, the same mixed load named both runs in both warnings, and the maintained mixed test failed.
- Result: HOLDS
- Evidence: base `respond.rs` collected every held-back bundle. Saved logs `warning-runs-base.stdout`, `probe-base-ws2.stdout` (SHA-256 `e7211b0f2cddf25044a9d6f0e9ca40c469569fb9324f328042bbf8b3babd9c6f`), `mixed-red.stdout`, and `exact-mixed-test-base.stderr` (SHA-256 `30ee67b81ed393431c8676e3766a3eb2c1606574a2ff451fdf2e85bf68e26b72`). The maintained test failed at the number-warning detail: received both runs and `runs_total` 2. Setup failures were recorded separately and are not that RED.
- Limits: RED used HEAD TypeScript sources with the base Linux CI module.

### C-3 Pin equals the Linux CI artifact

- Proposition: `coreSha256` `847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f` is the SHA-256 of the Linux CI `parley-vous-core-wasm` artifact from run 50478166605 at the sealed head.
- Result: HOLDS
- Evidence: committed pin; live run and artifact metadata; this checker's SHA-256 of saved extracted modules at `scratch/holmes/wasm/extracted/parley_vous_wasm.wasm`, `scratch/moriarty/wasm-artifact/parley_vous_wasm.wasm`, and `scratch/front/wasm-artifact/parley_vous_wasm.wasm`, all `847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f`. Holmes `head-artifact-meta.json` binds artifact 17306515289 to run 50478166605 and head `44474dc5...`. Live zip digest remains `sha256:bd7e8b19565787ed79350f462e0c4fd5169bdb4dd1b4f8fa48a517c5ac9ac120`. The gitignored worktree module has the same digest and was not the oracle. A local macOS rebuild was not used.
- Limits: this checker did not re-download the zip. Provenance of the saved extracted bytes as the Linux CI product remains the investigators' download plus matching live artifact identity.

### C-4 Issue 466 mixed-fixture acceptance

- Result: HOLDS
- Evidence: C-1, C-2, and the maintained witness. Issue 466 acceptance text requires a mixed-defect fixture that names unrepresentable-number runs without attributing that defect to unrelated held-back runs.
- Note: `case.json` lists C-4 basis as EXECUTED only. The issue text is SOURCE. That is a labeling erratum, not a failed claim.

### C-5 Ordinary behavior on the exercised paths

- Result: HOLDS for the scoped proposition.
- Evidence: Holmes exact suite 109 pass, 0 fail; depth suite 5 pass, 0 fail; Moriarty exact+depth 114 pass, 0 fail; blind-pass exact suite 109 pass, 0 fail; native `read_budget` held-back tests 3 passed in Holmes and Moriarty logs; Moriarty number-only, depth-only, fold, and related mixtures in `probe-head.stdout`.
- Limits: full local `bun test`, `bun run check`, and cargo workspace were not re-run. CI success remains REPORTED. The proposition is limited to exercised paths, which matches the draft wording.

### C-6 TypeScript path observes the core change

- Result: HOLDS
- Evidence: SOURCE of `queryReceipts` calling `rankedWithCore`, `recordRead` loading the bundled core with `javascriptNumbers: true`, and `warn_numbers` running only when that profile is on. EXECUTED HEAD and base Wasm produced different mixed warnings under the same TypeScript host.

### C-7 Both changelogs record the change under Unreleased

- Result: HOLDS
- Evidence: `CHANGELOG.md` Unreleased "Fixed in the core" and `packages/parley-vous/CHANGELOG.md` Unreleased "Fixed" both describe the narrowed number-warning and depth-warning run lists for `#466`.

### Acceptance criteria

1. Issue 466 mixed-defect fixture: HOLDS, via C-1 and C-4.
2. Number warning names only unrepresentable-number runs; a depth-only run is not named: HOLDS on the exercised JavaScript-profile mixtures, including two number runs plus one depth run, unsafe `seq` plus depth, same-run dual defects, nameless depth lines, history-segment mix, and a 21-run cap case that kept the depth run out of the number warning.
3. Ordinary behavior elsewhere preserved: HOLDS for the exercised paths, with the recorded coverage limits.
4. A check observes the reported behavior and a witness distinguishes the expected outcome: HOLDS. The maintained test asserts `runs: [numberRun]`, `runs_total: 1`, absence of the depth run, and depth `runs: [depthRun]`. Base execution failed that assertion. Bun `toMatchObject` rejected an extra run in the saved oracle logs.
5. Changed TypeScript pin names the Linux CI Wasm core, not a local macOS build: HOLDS, via C-3.
6. `Agents.md` changelog recording and libraries do not define the protocol: HOLDS. Both changelogs record the verified behavior change. The diff does not edit `spec/` or message schemas. Spec `parley-vous-v0.3.md` does not name these warning codes. `spec/parley-vous-bridge.graphql` has a `number_unrepresentable` token; that is not a schema move in this diff.

### Material reassurances

- Mixed warning payloads on the sealed head are correct for the acceptance fixture: HOLDS.
- The pin names the Linux CI artifact of this head: HOLDS, with the provenance limit above.
- Changelogs and the living-reference numbers paragraph state the corrected number-warning run list: HOLDS. `README.md` line 303 says the warning names which runs hold such lines, not a run held back only for another reason.
- `core-digest.md` line 67 names the narrowed depth-warning runs and the JavaScript-profile number-warning runs: HOLDS.
- No REQUIRED_REPAIR is needed for merge consideration: HOLDS, after the adverse-consequence check below.
- F-1 and F-2 are open LOW follow-ups and do not withhold READY: HOLDS. Severity precedence withholds READY for open CRITICAL or HIGH findings. These findings are LOW.
- Coverage limits are named in the draft notes: HOLDS. Full local repository gate not re-run; CI success is REPORTED; native CLI query process not executed; packed tarball not opened; escaped number-warning run spellings not required by issue 466.

### F-1 Living API tables still pair `UNREPRESENTABLE_WARNING` with every held-back run

- Result: HOLDS as CONFIRMED, LOW, FOLLOW_UP.
- Reopened source: `docs/topics/parley-read/README.md` line 47 and `packages/parley-vous/README.md` line 1617 still say `UNREPRESENTABLE_WARNING` is the warning a read reports for "them", where "them" is the runs a load held a line back from. The same sentences exist at base `8cb135f4...`. `heldBackRuns` still collects every `isHeldBack` code, including depth-held runs. HEAD `warn_numbers` no longer names those depth-only runs. Line 303 of the living reference now states the narrowed rule.
- Adverse-consequence rule for REQUIRED_REPAIR: FAILS, so FOLLOW_UP is the correct disposition.
  - Status is CONFIRMED.
  - (a) Recorded contract or acceptance criterion: the mixed-fixture bar is behavioral and was met. Changelog recording of the verified change was done. The leftover table is a documentation inconsistency, not a failed mixed-fixture or changelog obligation.
  - (b) Named audience taking a wrong action: a table-only reader could keep the old full held-back reading. A demonstrated wrong operational action is not established. Live warning payloads on the exercised mixtures were correct. The numbers paragraph and both changelogs state the new rule.
  - (c) Integrity, security, compatibility, or essential intended use: not established. Severity LOW is a bounded documentation impairment.
- A CONFIRMED finding that fails the adverse-consequence rule is FOLLOW_UP by default. That is what the draft records. No REQUIRED_REPAIR should be created from F-1 on this evidence.
- Decision relevance: does not fail issue 466 mixed-fixture acceptance. HOLDS.

### F-2 Living depth section does not say which runs `read.beyond_reader_limit` names

- Result: HOLDS as CONFIRMED, LOW, FOLLOW_UP.
- Reopened source: `docs/topics/parley-read/README.md` line 238 still says only that a query warns `read.beyond_reader_limit`. The same sentence exists at base. The paragraph does say the held-back line's run is named, but it does not say the warning's run list is only the runs of lines beyond the reader limit after this change narrowed that list. That is incomplete, not a contradictory run-list claim.
- `case.json` also cites `core-digest.md` line 67. That line now correctly names the depth-warning runs. It is contrast evidence, not the incomplete sentence. See proposed errata.
- Adverse-consequence rule for REQUIRED_REPAIR: FAILS. Incomplete living wording, with the narrowed list already named in the changelogs and `core-digest.md` line 67. Not the issue 466 mixed-fixture bar. FOLLOW_UP is correct. No REQUIRED_REPAIR should be created from F-2 on this evidence.

### Absence of REQUIRED_REPAIR

- Result: HOLDS
- There are currently no REQUIRED_REPAIR findings. F-1 and F-2 fail the adverse-consequence rule for REQUIRED_REPAIR and are correctly FOLLOW_UP. This check did not find a behavioral, pin, witness, or changelog defect that would require a REQUIRED_REPAIR.

### New factual claims in proposed follow-up repairs

There is no required-repair wording in `case.json`. Watson recall proposes two FOLLOW_UP documentation repairs. They remain PROPOSED and unvalidated.

#### W-R-1 Correct the API-table description of `UNREPRESENTABLE_WARNING`

- Result: HOLDS as a proposed follow-up, not a required repair.
- Proposed claim: split the combined cell so `heldBackRuns` remains the fold set, and `UNREPRESENTABLE_WARNING` is the warning for lines with a number this reader cannot represent, naming those runs, not every held-back run.
- Source check: that wording matches HEAD `warn_numbers`, `heldBackRuns`, and the exercised mixed payloads. It does not tell the reader that nothing else on the page needs reading. It does not invent a guarantee beyond the examined contract.
- Completing W-R-1 is not a path-to-READY obligation for this scoped decision.

#### W-R-2 Name the depth-warning runs in the living depth paragraph

- Result: HOLDS as a proposed follow-up, not a required repair.
- Proposed claim: say that `read.beyond_reader_limit` names the runs of the lines beyond the reader limit, not a run held back only for another reason.
- Source check: that wording matches HEAD `held_back`, the changelogs, `core-digest.md` line 67, and the exercised mixed depth payloads.
- Completing W-R-2 is not a path-to-READY obligation for this scoped decision.

### Probe dispositions

#### P-1 Maintained mixed-defect witness, PROMOTE

- Result: HOLDS
- Four-way check: PROMOTE is the right destination because the maintained test already expresses the contract. MINIMIZE_THEN_PROMOTE does not apply. RETAIN_IN_SPECIALIZED_SUITE does not apply. ARCHIVE is not the destination of the maintained test.
- Oracle: follows from issue 466 and RD-122e, independent of the implementation: number warning names only the number run; depth warning names the depth run.
- Validation: VALIDATED as a maintained test that distinguished base from head on saved logs. Mutation of `respond.rs` in a fair copy was not run. Records require demonstration of the intended defect or a deliberate mutation before calling a test validated. Base RED is detection of the intended old attribution. Remaining mutation work is recorded and is not decision-critical, because the maintained test already failed on the old core and passed on the sealed head.

#### P-2 Independent mixed and related probes, ARCHIVE

- Result: HOLDS
- These are investigative corroboration. The maintained fixture already covers the acceptance witness. Extra mixtures do not need graduation for this merge bar.

#### P-3 Identity and loader probes, ARCHIVE

- Result: HOLDS
- Pin equality is a one-time identity check for this head. Maintained loader tests already exist in `packages/parley-vous/test/core-loader.test.ts`. Packed tarball load remains a coverage limit.

#### P-4 Matcher-oracle checks, ARCHIVE

- Result: HOLDS
- Matcher behavior is not a product test. Saved logs show extra arrays fail `toMatchObject`.

#### P-5 Ordinary-suite and native held-back reruns, ARCHIVE

- Result: HOLDS
- These are reruns of maintained suites, not new probes to graduate.

#### P-6 Failed setup probes, ARCHIVE

- Result: HOLDS
- Failed imports (`ajv`, workspace links, native files) are not diagnostic RED. Archiving them with that correction is required.

### Coverage matrix

Stateful code review applies because the change retargets a Wasm identity pin and changes warning identity of held-back runs.

- Polling or retry loops, INAPPLICABLE: HOLDS. No poll or retry loop in the changed warning or pin path.
- Saved positive evidence, INAPPLICABLE: HOLDS for the recorded reason. No saved warning receipt is reused as a later verdict. Historical receipts keep old text. Moriarty also exercised later mixed loads; that does not make the row a saved-readiness decision.
- Identity, switch, or readiness decisions, EXERCISED: HOLDS. Loader accepts a completed digest match and refuses mismatch or incomplete proof in the saved identity logs. Pin equals the Linux CI artifact of the sealed head. Untested packed tarball remains visible.
- CLI and recovery commands, NOT_EXERCISED: HOLDS as a recorded coverage limit. Native CLI query process was not executed. Native exact profile does not emit the number warning. Native held-back cargo tests passed. This unexecuted CLI process is not a missing decision-critical check for the JavaScript-profile number-warning contract under examination. The limit must stay visible.
- Repository conventions, EXERCISED: HOLDS with the recorded leftover F-1 and the unrun full local gate. Changelog recording was done. Libraries consume the core. CI success is REPORTED.

Material invariant mixed warning attribution was executed, not left to inspection alone. READY is not being asked to rest on inspection of that invariant.

### Path to READY

- Result: HOLDS
- Draft path is empty. That is correct if READY holds: there is no open CRITICAL or HIGH finding, no REQUIRED_REPAIR, and no INVESTIGATE obligation. F-1 and F-2 are batched LOW follow-ups.

### Remaining obligations

- F-1 FOLLOW_UP: open, does not withhold READY.
- F-2 FOLLOW_UP: open, does not withhold READY.
- Coverage limits listed in the draft notes: remain visible; they are not unresolved decision-critical questions on this evidence.
- Merge authorization remains with the repository owner. This case does not merge.

### Draft decision READY

- Exact draft decision: READY
- Result: HOLDS against the recorded acceptance criteria, reopened evidence, precedence, coverage matrix, empty path to READY, and remaining LOW follow-ups.
- No demonstrated disqualifier: BLOCKED does not apply.
- No unresolved decision-critical question: INVESTIGATION_REQUIRED does not apply. Unrun full local gates and unexecuted native CLI process are named coverage limits. CI success at the sealed head is REPORTED and was reconfirmed live as run conclusion success.
- No established required repair: CHANGES_REQUIRED does not apply.
- Open findings are LOW FOLLOW_UP only. Optional follow-ups below HIGH do not prevent scoped READY.
- Precedence: no open CRITICAL or HIGH finding.

READY can be issued by the front office after this check, for the recorded artifacts, environment, and examined scope. This checker does not issue it.

## Incomplete checks

These remain incomplete and are already named as coverage limits. None of them is an unresolved decision-critical check on the examined evidence:

- Full local `bun test`, `bun run check`, and cargo workspace not re-run in this case; CI success is REPORTED.
- Native CLI `query` process not executed.
- Packed published tarball not opened.
- Escaped number-warning run spellings not executed; not required by issue 466's stated acceptance.
- Mutation of `respond.rs` in a fair copy not run; P-1 remains validated by base RED and head GREEN.
- This checker did not re-download the Linux CI zip.

## Newly noticed items, not promoted

These are returned for the front office. They are not new CONFIRMED findings and they do not change the draft decision.

- `docs/topics/parley-read/core-cli.md` line 45 still says a native `query` emits `read.beyond_reader_limit` when the load held lines back, without naming which runs. That is similar in kind to F-2. Native exact profile does not emit the number warning. Not raised as a new finding here.
- `held_back` still collects quarantined `BeyondReaderLimit` lines even when the defect has no run name; `warn_numbers` names quarantined number lines only when they have a run. That split is existing shape, not a demonstrated HEAD regression.
- `heldBackRuns` comment still names only `line.number_unrepresentable` while the function includes depth-held runs. PRE_EXISTING. The helper is the fold set.

## Proposed errata

Do not edit original testimony. Proposed append-only corrections:

1. F-2 sources: replace or annotate `repo:docs/topics/parley-read/core-digest.md#L67@44474dc5d40273a83ff104c4f7803124400628a2`. Line 67 now names the depth-warning runs. The incomplete sentence is `docs/topics/parley-read/README.md` line 238. Keep line 67 as contrast evidence that other living docs already name those runs.
2. C-4 basis: add SOURCE for the issue 466 acceptance text. EXECUTED remains valid for the fixture.
3. Optional: F-1 sources cite `README.md` line 303 as a finding source. Line 303 is the corrected numbers paragraph. Keep it as contrast evidence, as the mechanism already does.

None of these errata changes F-1, F-2, C-1 through C-7, or the draft READY decision.

## Recommendation

- Recommendation: issue as drafted
- READY can be issued: yes, by the front office, after this check, for merge consideration of pull request 679 at `44474dc5d40273a83ff104c4f7803124400628a2`
- This checker does not issue the case decision
- Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.

## Worktree after the check

At 2026-12-19T11:33:28Z, `$TMPDIR/…` HEAD was still `44474dc5d40273a83ff104c4f7803124400628a2` and porcelain was empty. The candidate was not edited. Nothing was committed, pushed, or merged. Issue state was not changed.
