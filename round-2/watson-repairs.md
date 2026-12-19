# WATSON_REPAIRS

Recall. Plain voice. Proposed repairs remain PROPOSED. This paper does not issue a case decision.

## Header

- Case: `baker-street-pr679-r2`
- Role: Watson, recall, same context as the first deposition
- Timestamp: 2026-12-19T03:29:13-08:00
- Examined HEAD: `44474dc5d40273a83ff104c4f7803124400628a2`
- First deposition preserved: `$TMPDIR/…`
- First deposition SHA-256 at recall start and at this writing: `3693a1438964d4c9f5216f26af2730755e54a1fa7af638bb8594c57654483d8a`
- Author overlap: I did not write pull request 679
- Prior case `$TMPDIR/…` and pull-request comments were not opened. They were not needed. No prior verdict is treated as authority.
- Judged against the recorded acceptance criteria in the case header and issue 466 as data

## Exposure for recall

Read:

- Frozen first deposition
- `$TMPDIR/…`
- `$TMPDIR/…`
- `$TMPDIR/…`
- `$TMPDIR/…`
- Candidate docs, changelogs, `identity.json`, `heldBackRuns`, and the mixed-test source at the sealed head
- Scratch logs and extracted Wasm named below
- Front-office freeze list `evidence/front/frozen-testimony-sha256.txt`

Sibling executions remain their authors' EXECUTED work. My reading of their transcripts and scratch bytes is SOURCE inspection, not a replay of their commands.

I hashed the saved extracted modules at `scratch/holmes/wasm/extracted/parley_vous_wasm.wasm` and `scratch/moriarty/wasm-artifact/parley_vous_wasm.wasm`. Both are SHA-256 `847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f`, matching `identity.json`. I did not download the GitHub artifact in this recall. Artifact provenance remains REPORTED from those inquiries, plus SOURCE of Holmes `head-artifact-meta.json` naming run `50478166605` and `head_sha` `44474dc5d40273a83ff104c4f7803124400628a2`.

HEAD was `44474dc5d40273a83ff104c4f7803124400628a2` at the start of recall. The worktree was not edited.

## Audience check

Required before saying nothing to do.

### Maintainer of the reader warnings

The changelogs, living-reference numbers paragraph, core-digest table, and RD-122e state the narrowed run lists. The leftover API-table wording is a follow-up, not a missing record of the change. No CODE repair is required for the warning emitters on the evidence in this case.

### Maintainer of `packages/parley-vous/core/identity.json`

The pin names `847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f`. The package README already says that pin is the Linux CI `cargo` build. Saved extracted modules in this case match that digest. No pin repair is required from this recall. The pin change is still absent from the changelogs. Standing pin procedure lives in the README and architecture notes. No demonstrated wrong action from that omission was established.

### Operator

Warning codes and remedies are unchanged. On the mixed fixture logs I read, the number warning named only the number run and the depth warning named only the depth run. An operator who reads the changelogs can tell the lists narrowed. No operator repair is required.

### Consumer of `read.number_unrepresentable` and `read.beyond_reader_limit`

A consumer of the live warning `detail.runs` sees the corrected lists on the exercised mixtures. A consumer who reads only the API table row for `UNREPRESENTABLE_WARNING` can still take the old reading that the warning reports every held-back run. The same living reference later states the new rule. That leftover row is FOLLOW_UP, not REQUIRED_REPAIR, under the adverse-consequence rule as applied below.

### Repository owner

The pull request body, treated as data, says merge stays with the owner and names overlapping changelog and pin paths. This recall does not merge.

Nothing-to-do is not claimed for documentation follow-ups. It is claimed for required defect repair: no REQUIRED_REPAIR is warranted on the examined evidence.

## Findings used for repairs

These IDs stay local to this recall. Front-office mapping is theirs.

### W-F-3 API tables still describe `UNREPRESENTABLE_WARNING` as the warning for held-back runs in general

- Related: M-F-1; provisional F-1; first-deposition consumer notes; acceptance item on docs and changelog statements of the changed behavior
- Status: CONFIRMED
- Basis: SOURCE
- Evidence:
  - `repo:docs/topics/parley-read/README.md#L47@44474dc5d40273a83ff104c4f7803124400628a2`: `UNREPRESENTABLE_WARNING` is "the code of the warning a read reports for them", where "them" is "the runs a load held a line back from"
  - `repo:packages/parley-vous/README.md#L1617@44474dc5d40273a83ff104c4f7803124400628a2`: same pairing, "the code of the warning a read reports for them"
  - `repo:docs/topics/parley-read/README.md#L303@44474dc5d40273a83ff104c4f7803124400628a2` states the narrowed number-warning run list
  - `heldBackRuns` still collects every `isHeldBack` code (`repo:packages/parley-vous/src/read/load.ts#L63@44474dc5d40273a83ff104c4f7803124400628a2`, `#L292-L294@44474dc5d40273a83ff104c4f7803124400628a2`)
  - Mixed HEAD logs: `scratch/holmes/probes/warning-runs-head.stdout`, `scratch/moriarty/logs/probe-head.stdout`
- Impact: reader of the API table → may treat `read.number_unrepresentable` as covering every held-back run → may misread mixed-defect `runs` / `runs_total`. The numbers paragraph and changelogs state the corrected contract. Observed warning payloads on the mixed fixture were correct.
- Severity: LOW. Bounded documentation impairment.
- Origin: EXPOSED. The table sentence existed at base, when it matched the old warning.
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED to a reader of only that table row; DISCLOSED in the numbers paragraph and both changelogs
- Disposition: FOLLOW_UP
- Adverse-consequence check: a wrong reading of the table is possible. A demonstrated wrong operational action by a named audience is not established, because the live warning, changelogs, and numbers paragraph state the new rule. This is not REQUIRED_REPAIR.
- Decision relevance: docs recording of the change is an acceptance item. The change is recorded. The leftover row does not by itself fail the mixed-fixture bar.

### W-F-4 Depth paragraph still says only that a query warns `read.beyond_reader_limit`

- Related: provisional F-2; first-deposition operator note
- Status: CONFIRMED as an incomplete living sentence
- Basis: SOURCE
- Evidence: `repo:docs/topics/parley-read/README.md#L238@44474dc5d40273a83ff104c4f7803124400628a2`; changelogs and `core-digest.md` `#L31` and `#L67` name the narrowed depth-warning runs
- Impact: reader of only the depth paragraph → is not told which runs the warning names after this change → may keep the old full held-back reading. Changelog and core-digest readers can tell.
- Severity: LOW
- Origin: PRE_EXISTING omission; this change narrowed the run list
- Disposition: FOLLOW_UP
- Adverse-consequence check: incomplete, not a contradictory run-list claim. Not REQUIRED_REPAIR.
- Decision relevance: not the issue 466 mixed-fixture bar.

### Not carried as defect findings

- First-deposition W-F-1: treating either warning as the full held-back set is now the wrong reading. That is the disclosed contract change.
- First-deposition W-F-2: `identity.json` does not itself say the digest is the Linux CI artifact. README and architecture state that pin rule. Saved extracted modules match the pin.
- `heldBackRuns` comment in `load.ts` names only `line.number_unrepresentable` while the function includes depth-held runs. PRE_EXISTING. The helper is the fold set, not the number-warning run list. Wider than this change.
- RD-122 parent test-plan row still describes the warning without the run-list restriction. RD-122e records the mixed-fixture rule. Not a behavioral contradiction.
- Native `core-cli.md` says `read.beyond_reader_limit` when the load held lines back. Native exact profile does not hold lines back for unrepresentable numbers. Not a required repair for this JavaScript-profile warning change.

## Repair menu

Ordered by impact and decision necessity, then yield per effort. No REQUIRED_REPAIR. Follow-ups below are optional for this scoped merge consideration.

### W-R-1 Correct the API-table description of `UNREPRESENTABLE_WARNING`

- Finding IDs: W-F-3
- Type: DOC
- Concrete edit: In `docs/topics/parley-read/README.md` line 47 and `packages/parley-vous/README.md` line 1617, split the combined cell so `heldBackRuns` remains the runs a load held a line back from, for the fold, and `UNREPRESENTABLE_WARNING` is the warning for lines with a number this reader cannot represent, naming those runs, not every held-back run. Do not tell the reader that nothing else on the page needs reading.
- Audience: maintainer or consumer of the reader API table
- Rationale: the current "for them" wording now disagrees with the numbers paragraph and with the observed mixed-fixture payloads
- Effort: under one hour; wording only
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance check: the table row no longer says the number warning is reported for every held-back run; `heldBackRuns` is still described as the fold set
- Validation: PROPOSED
- Wrong-action note, not a required-repair claim: a table-only reader could document or expect the old full held-back list. That possible misreading is why the follow-up exists. It does not meet REQUIRED_REPAIR on this evidence.

### W-R-2 Name the depth-warning runs in the living depth paragraph

- Finding IDs: W-F-4
- Type: DOC
- Concrete edit: In `docs/topics/parley-read/README.md` line 238, after "A query warns `read.beyond_reader_limit`", say that the warning names the runs of the lines beyond the reader limit, not a run held back only for another reason.
- Audience: operator or consumer of the living depth section
- Rationale: this change narrowed that warning's run list; the paragraph still only says that a query warns
- Effort: under one hour
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance check: the depth paragraph names which runs the warning lists
- Validation: PROPOSED

### Not proposed

- CHANGELOG repair: both Unreleased Fixed entries already record the change.
- PR_BODY repair: the body already states the mixed-fixture rule and the pin digest. Overlapping pull requests are named. No false "nothing to do" for the owner was found in the body as data.
- CODE repair of `respond.rs` or `heldBackRuns`: not supported as a defect on this head.
- TEST repair of the mixed witness: the maintained test already expresses RD-122e. See W-P-1.
- CI repair: none established.
- Required investigation: none. Unrun full local gates and unexecuted native CLI process remain coverage limits, not open defect repairs.

## Investigation, kept separate from defect repair

These are not repairs.

- Full local `bun test`, `bun run check`, `bun run typecheck`, and full `cargo test` were not re-run in the first deposition. Sibling inquiries re-ran focused suites. CI success remains REPORTED.
- Number-warning naming of escaped run spellings was not required by issue 466 and was not established as a HEAD regression.
- Packed npm tarball identity was not opened in this recall.
- Historical receipts keep old warning text. That is expected for recorded runs.

## Probe triage

Each material probe is checked against PROMOTE, MINIMIZE_THEN_PROMOTE, RETAIN_IN_SPECIALIZED_SUITE, and ARCHIVE.

### W-P-1 Maintained mixed-defect witness

- Originating attempt/artifacts: candidate test `the number warning names only the runs whose lines hold such a number`; RD-122e; Holmes H-A-1/H-A-2/H-A-4; Moriarty M-A-4; blind pass M-A-3/M-A-4/M-A-8; SOURCE of `scratch/holmes/probes/exact-mixed-test-base.stderr`
- Intended contract: issue 466 mixed-defect acceptance; header witness criterion
- Disposition: PROMOTE
- Four-way check: PROMOTE applies because the maintained test already expresses the contract. MINIMIZE_THEN_PROMOTE does not apply: the test is already the mixed fixture. RETAIN_IN_SPECIALIZED_SUITE does not apply: this is ordinary reader regression coverage. ARCHIVE does not apply as the destination of the maintained test.
- Rationale: oracle follows from the contract: number warning `runs: [numberRun]`, `runs_total: 1`, depth run absent, depth warning `runs: [depthRun]`. Base-core execution failed at the number-warning detail with the extra depth run and `runs_total` 2. HEAD execution is REPORTED pass by the other inquiries. Setup failures from missing modules were distinguished from that diagnostic RED.
- Proposed suite/budget: keep in `packages/parley-vous/test/read/exact.test.ts`
- Linked repairs: none
- Validation and remaining work: VALIDATED as a maintained test that distinguished base from HEAD on the saved base failure log and the reported HEAD pass. Mutation of `respond.rs` in a fair copy was not run. Remaining: the test asserts the depth warning after the number warning; independent HEAD logs still showed both details.

### W-P-2 Independent mixed and related warning probes

- Originating attempt/artifacts: Holmes H-A-1/H-A-3 `warning-runs.ts`; Moriarty M-A-5 `warning-attribution.ts` and `extra-attribution.ts`; blind pass M-A-2 `mixed-warning-probe.ts`; logs under `scratch/holmes/probes/`, `scratch/moriarty/logs/`, `scratch/blind_pass/logs/`
- Intended contract: warning run attribution, including mixtures beyond the maintained pair
- Disposition: ARCHIVE
- Four-way check: PROMOTE does not apply: these are case probes, not the maintained test. MINIMIZE_THEN_PROMOTE is not justified for this merge bar: issue 466 asked for the mixed fixture, which W-P-1 already covers. Extra cases (21-run cap, nameless depth line, history segment, surrogate mix, dual-defect run) are useful investigative evidence, not a demonstrated missing acceptance witness. RETAIN_IN_SPECIALIZED_SUITE does not apply: no compatibility or fuzz suite was shown necessary. ARCHIVE applies.
- Rationale: finite probes corroborate W-P-1; they do not replace it
- Linked repairs: none
- Validation and remaining work: retain the scratch logs with the case. Do not treat them as maintained tests.

### W-P-3 Identity and loader probes

- Originating attempt/artifacts: Holmes H-A-7; Moriarty M-A-2; blind pass M-A-1; `scratch/moriarty/logs/identity-head.stdout`; `scratch/blind_pass/logs/identity-head.stdout`; extracted Wasm hashes above
- Intended contract: TypeScript pin names the Linux CI Wasm for this change; loader refuses mismatch or incomplete proof
- Disposition: ARCHIVE
- Four-way check: PROMOTE does not apply as a new test: `packages/parley-vous/test/core-loader.test.ts` already maintains loader refusal of digest mismatch. MINIMIZE_THEN_PROMOTE does not apply. RETAIN_IN_SPECIALIZED_SUITE does not apply. ARCHIVE applies for the case probes. The maintained loader tests stay in their existing suite; this change did not need a new identity test.
- Rationale: pin equality is a one-time identity check for this head, not a new behavioral contract
- Linked repairs: none
- Validation and remaining work: packed tarball load was not checked. That remains a coverage limit.

### W-P-4 Matcher-oracle checks

- Originating attempt/artifacts: Holmes H-A-4; Moriarty M-A-4; blind pass M-A-8
- Intended contract: the mixed witness distinguishes extra runs
- Disposition: ARCHIVE
- Four-way check: PROMOTE does not apply: matcher behavior is not a product test. MINIMIZE_THEN_PROMOTE does not apply. RETAIN_IN_SPECIALIZED_SUITE does not apply. ARCHIVE applies.
- Linked repairs: none
- Validation and remaining work: Bun 1.4.5 only, as reported

### W-P-5 Ordinary-suite and native held-back reruns

- Originating attempt/artifacts: Holmes H-A-5/H-A-6; Moriarty M-A-6/M-A-7; blind pass M-A-6/M-A-7
- Intended contract: ordinary behavior elsewhere
- Disposition: ARCHIVE
- Four-way check: PROMOTE does not apply: these are reruns of already maintained suites, not new probes to graduate. MINIMIZE_THEN_PROMOTE does not apply. RETAIN_IN_SPECIALIZED_SUITE does not apply. ARCHIVE applies as investigative evidence.
- Linked repairs: none
- Validation and remaining work: full repository gate remains unrun locally in this case record

### W-P-6 Failed setup probes

- Originating attempt/artifacts: Holmes incomplete base-tree copy; Moriarty `ajv`, secret-shapes, and native import failures; blind pass missing workspace links. Logs under the respective scratch trees; Holmes notes the first failure text was overwritten.
- Intended contract: none; setup only
- Disposition: ARCHIVE
- Four-way check: PROMOTE, MINIMIZE_THEN_PROMOTE, and RETAIN_IN_SPECIALIZED_SUITE do not apply. ARCHIVE applies, including the correction that a failed import is not diagnostic RED.
- Linked repairs: none
- Validation and remaining work: do not use these failures as product evidence

## Required repair

No REQUIRED_REPAIR is warranted.

W-R-1 and W-R-2 are FOLLOW_UP documentation repairs. They are PROPOSED and unvalidated. Completing them is not the path-to-ready obligation of this recall.

## Limits

- First deposition remains the frozen reader assessment. This recall does not rewrite it.
- I did not re-execute the mixed fixture, the loader, or CI downloads.
- Sibling testimony is not independent of the shared scratch files I also read.
- Finite probes do not establish universal parity.
- This paper does not issue READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED.
