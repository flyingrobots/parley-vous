# Decision check — baker-666-r1

Recommendation: issue as drafted.

The draft decision is READY for sealed head `8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`. After reopening the cited contracts, probe artifacts, and a fresh run of the two fixture suites, that decision holds for the recorded acceptance criteria, examined scope, and remaining follow-ups. This paper does not issue the Agency decision.

## Reviewer basis

| Field | Value |
| --- | --- |
| Case | baker-666-r1 |
| Role | Decision checker |
| Reviewer basis | FRESH_AGENT |
| Timestamp | 2026-12-19T13:35:00Z |
| Target | flyingrobots/parley-vous pull request 666 at `8e4a58cf14d6510fe1af9a06123cd6b4a3240e25` |
| Requested decision | Whether that head meets flyingrobots/parley-vous#630 acceptance, test plan, definition of done, and AGENTS.md |
| Author overlap | None. Pull request author is flyingrobots. I did not author the change, the draft case, or pull request 666. |
| Prior exposure | This check is a fresh context. I had not written Holmes, Watson, Moriarty, recall, or the draft papers. I read those papers only for this check. |
| Write directory | `$TMPDIR/…` |
| Sampling | Not used. Cross-examination was not assigned. |

_Table 1. Checker identity and exposure. Freshness is the actual assignment basis, not a role title._

Subject HEAD at the start of this check, before the fixture rerun, and after the rerun was `8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`. Tree `e7f7d7c88500c9ab047b260077e0f1cc93671b86`. Merge-base with the recorded base `7243fc48b55b0362a180f760a442feb9ad91cd95`. `git status --porcelain=v1` was empty. `.bakerstreetrc` was absent. Worktree WASM and `$TMPDIR/…` both hashed to `308aa39d4db1ce0a11c970f4223a30ae3775d85153dbac60cf147a0578a0e2d9`, matching `identity.json` `coreSha256`. `identity.json` was not edited.

## What I read, ran, and could not inspect

Read completely before checking: packet `$TMPDIR/…`; draft papers `CASE_FILE.md`, `ERRATA.md`, `FINDINGS_PROVISIONAL.md`; authoritative `case.json` (canonical SHA-256 `8ddedfe710ed6408a0e1a70938a9f6091fb187c074e251687a25f74eff2fa1a8`, matching the papers receipt); frozen `HOLMES.md`, `WATSON_FIRST.md`, `MORIARTY.md`; recall `WATSON_REPAIRS.md`; sealed snapshots under `$TMPDIR/…`; inquiry evidence named in the draft sources; front-office rerun logs.

Reopened subject bytes at the sealed head: the twelve changed paths; Rust and TypeScript locate/load/query option types; `reply.rs` unread bound construction; `digest.ts` bound comments; lens schema `loss.bound`; spec §§1.2a, 1.3, 1.4, 4.6, 5.4, 8; RFC 0002 §§6 and 8; ADR 0012; both Unreleased changelog entries; fixture README; reader topic page on `loss.bound`.

Holmes-saved pull-request comments were read as evidence. They are not the verdict. Author comments show an earlier truncated assertion that failed because the bound was `none`, then commit `26ab2e6f` pinning the current bound. Later comments left the coverage reading for a ruling. Those comments do not enlarge #630.

Ran, with outputs under `evidence/`:

| ID | Command | cwd | Exit | Result |
| --- | --- | --- | --- | --- |
| C-A-1 | `cargo test -p parley-vous-core --test read_explicit_project --locked --offline` | `$TMPDIR/…` | 0 | 9 passed |
| C-A-2 | `bun test packages/parley-vous/test/read/explicit-project.test.ts` | `$TMPDIR/…` | 0 | 8 pass, 42 expect() calls |

_Table 2. Checker fixture reruns. WASM SHA-256 immediately before C-A-2 was `308aa39d4db1ce0a11c970f4223a30ae3775d85153dbac60cf147a0578a0e2d9`._

Isolation: host shell; sealed worktree read except suite compile scratch redirected with `CARGO_TARGET_DIR=$TMPDIR/…` and `TMPDIR=$TMPDIR/…`. Cargo used `--locked --offline`. No install hooks. No credential inspection. Fixture tests did not need the network. Tracked files stayed clean. HEAD stayed the sealed head.

Did not rerun: whole-workspace `cargo test`, full `bun test`, `typecheck`, `check`, GitHub CI, native present-unreadable chmod, or Moriarty's independent dumps. CI SUCCESS remains REPORTED from the sealed pull-request snapshot. Native present-unreadable remains unexecuted; source inspection shows a named history file that cannot be read becomes `history.unreadable`.

Did not edit the subject, `case.json`, the papers, `$TMPDIR/…`, the pull-request branch, or `identity.json`.

## Checked IDs

Checked every decision obligation, material reassurance, FOLLOW_UP finding, probe disposition, ruling, coverage-matrix row, and the draft decision. There is no REQUIRED_REPAIR and no repair wording that makes a new product guarantee.

| ID | Result | Why |
| --- | --- | --- |
| Identity | HOLDS | HEAD, tree, merge-base, clean status, and WASM pin match the sealed basis. |
| AC-1 placement | HOLDS | Both suites passed the explicit-project write and native-placement tests. C-A-1 and C-A-2. |
| AC-2 tool records | HOLDS | Named-file golden tests require the three `parley_runner.*` records as tool-owned pairs. Suites passed. |
| AC-3 missing/unreadable | HOLDS | Missing named history is `history.unreadable` and the query bound is not `none`. TypeScript present-unreadable probes reported the same defect, `count-only`, and `read.source_unreadable`. |
| Test plan Golden | HOLDS | Named golden load and native placement tests passed. |
| Test plan Edges | HOLDS | Mixed receipts loaded `parley-vous.error` and `parley-vous.warning`. Independent dumps also loaded the three tool records. |
| Test plan Known failure modes | HOLDS | Missing, truncated, and conflict cases surface `history.unreadable`, `line.unterminated`, and `copies.disagree`. |
| Definition of done | HOLDS | Sealed pull-request body names both fixture commands, sealed-head counts, and an R0-4 gap summary. Counts were reproduced here. |
| Docs and changelog | HOLDS | Root and package Unreleased entries and the fixture README record named-file load, native placement, missing project-directory parameter, and the truncated/conflict bound. |
| Out of scope | HOLDS | Diff is twelve fixture, test, README, and changelog paths. No reader, writer, spec, or schema source changed. |
| Risks / R0-4 gaps | HOLDS | Missing project-directory parameter is surfaced in tests, README, changelogs, and the pull-request body. |
| AGENTS.md | HOLDS | Libraries did not define the protocol. Tests exercise real readers. No untested spec section is declared newly settled beyond recorded observations. |
| J-1 | HOLDS | Source-checked below. |
| J-2 | HOLDS | Source-checked below. |
| F-1 | HOLDS | CONFIRMED MODERATE FOLLOW_UP. Does not meet REQUIRED_REPAIR for this decision. |
| F-2 | HOLDS | CONFIRMED MODERATE FOLLOW_UP. Issue risks assign the gap to R0-4. |
| F-3 | HOLDS | CONFIRMED LOW FOLLOW_UP. Packaging remainder after definition of done is otherwise met. |
| F-4 | HOLDS | CONFIRMED LOW FOLLOW_UP. Behavior held when probed; suites automate the missing-segment case. |
| F-5 | HOLDS | CONFIRMED INFORMATIONAL FOLLOW_UP. INFORMATIONAL cannot be REQUIRED_REPAIR. |
| F-6 | HOLDS | CONFIRMED LOW FOLLOW_UP. RFC rows do not enlarge #630 acceptance. |
| W-INV-1 | HOLDS as closed by J-2 | The test-plan reading is no longer an open investigation once J-2 is sourced. |
| P-1 through P-7 | HOLDS | Destinations match the records gates. Proposed graduations stay PROPOSED. |
| Coverage matrix | HOLDS with a citation limit | Rows and statuses hold. Identity-row attempt list omits M-A-9, which supplied the invalid-tool observation. |
| Material reassurances | HOLDS | Exact scope checked below. |
| Decision READY | HOLDS | No open CRITICAL or HIGH finding. No required repair. No decision-critical unresolved question after J-2. |
| Path to READY | HOLDS | Empty, which matches READY. |

_Table 3. Per-ID check results. HOLDS means the draft conclusion is supported at the stated scope._

## Decision obligations

The requested decision is scoped to #630 acceptance, test plan, definition of done, and AGENTS.md. Reader protocol is out of scope unless a Phase 0 decision rules otherwise. No such ruling is in the sealed evidence. API gaps are for R0-4 (`#631`). RFC 0002 §6 and §8 rows are evidence of the Phase 0 gate this issue implements; they do not enlarge this review.

No demonstrated disqualifier is present. Placement, named-file load, mixed load, missing-segment honesty, and the three known-failure defect codes held on the sealed head. Native unreadable chmod was not repeated; that remaining coverage limit is recorded and is not an established product failure.

No required repair is open. Each FOLLOW_UP finding fails the adverse-consequence rule for REQUIRED_REPAIR, as checked below.

The one material question that investigators left open was W-INV-1: whether the known-failure test plan requires a coverage bound other than `none`. The draft closes that question in J-2. After source-checking J-2, the question is resolved for this #630 decision. The remaining RFC coverage interpretation belongs to `#631`.

Issue #630 Scope mentions "discovery of explicit placement." Acceptance, risks, and the packet tell this review to record a missing project-directory parameter for R0-4 rather than require this change to implement discovery. The suites show default discovery does not find `projects/<project-key>/receipts/`. Named-file and named-segment load still read the fixtures. That obligation is recorded, not unmet as a #630 acceptance bullet.

## Material reassurances

The draft's material reassurances, and whether the evidence supports their exact scope:

1. "Decision: READY." Supported for the sealed artifacts, this environment, and the examined #630 scope. It is not a merge authorization, a Phase 0 ruling, or a claim of universal reader parity.
2. "Bullet 1 is met by passing placement tests." Supported. The "write" is a harness copy of hand-written files, which issue #630 Approach authorizes.
3. "Bullet 2 is met by named-file loads of the three runner records as tool-owned pairs." Supported by the golden tests and C-A-1/C-A-2. Load is by named path.
4. "Bullet 3 is met for missing named history ... and for unreadable present sources probed by Moriarty." Supported at that scope. Missing-segment tests ran on both readers. Present-unreadable chmod and directory-as-segment ran on TypeScript. Native present-unreadable was not executed. The named history read path maps a file that cannot be read to `history.unreadable` (`repo:crates/parley-vous-core/src/read/file.rs` at the sealed head). Suites do not assert the warning code; probes observed `read.source_unreadable`.
5. "The known-failure test plan is met because truncated lines and conflicting copies surface `line.unterminated` and `copies.disagree`." Supported. Those queries still report `loss.bound` `none`. J-2 addresses whether that bound is a #630 miss.
6. "That summary is present." Supported. The sealed pull-request body has an R0-4 gaps section covering the missing project-directory parameter and the truncated/conflict bound.
7. "No open CRITICAL or HIGH finding. Follow-ups F-1 through F-6 do not withhold READY." Supported if each FOLLOW_UP check below holds.
8. Audience "nothing to do": the draft does not tell every audience they have nothing to do. Native consumers can leave ordinary programs unchanged. A caller of damaged named history still has defects to read. The R0-4 author still has gaps to consume. The reviewer still should not treat the pull-request body as a personal execution. Those remainders are compatible with scoped READY.

CI SUCCESS is REPORTED. The draft notes say so. That reassurance is not overstated as EXECUTED.

## Source check of J-1 and J-2

### J-1 — Does issue #630 acceptance hold on the sealed head?

Draft ruling: yes, on the examined evidence, with the bound-`none` observation left for R0-4.

Reopened evidence:

- Issue #630 acceptance, sealed `issue-630.json` SHA-256 `0fea474bd139fb14c4317836ba5ca83524ac81808fa6b7777914ba238ba6c385`.
- Placement tests: `repo:crates/parley-vous-core/tests/read_explicit_project.rs#L54-L97@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25` and `repo:packages/parley-vous/test/read/explicit-project.test.ts#L56-L87@8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`. C-A-1 and C-A-2 passed.
- Golden named load: Rust `#L143-L197`, TypeScript `#L97-L115`. Suites passed.
- Missing history: Rust `#L339-L378`, TypeScript `#L141-L153`. Holmes warnings stdout SHA-256 `85f2e0891997f6b70420761d5a2d353bc1ae9abccb812541b600797308e60ae1`: missing bound `count-only`, warning `read.source_unreadable`. Native dump SHA-256 `0ef90526ff1d8cae608657779fa0c14e0befa9af4cfe5583ee0785f8b5cad97a`: bound `CountOnly`, same warning.
- Present unreadable: Moriarty `m-a-ts-probe-stdout.json` SHA-256 `67c1c05e5b716b7bc4399dca24d638d14d77b307592bc43a2dbd4dc0e5463e93`, sections `chmodLoad`/`chmodQuery` and directory-as-segment: `history.unreadable`, bound `count-only`, warning `read.source_unreadable`.
- Truncated and conflict: suite sources and isolated dumps. Truncated load keeps head, started, completed, end; seq 3 is absent because the last fragment has no newline. Spec §1.4 and §5.4: an unterminated fragment is not a line.
- Bound construction: `reply.rs` sets `unread: !load.defects.is_empty()`. TypeScript `digest.ts`: `none` only when `excluded === 0 && !unread`. Lens schema: `none` means nothing in the window was left out.
- Out of scope and R0-4: issue text; pull-request R0-4 section.

J-1 HOLDS. The ruling's "yes" is limited to examined #630 acceptance. It does not claim default discovery finds project receipts, and it does not claim `loss.bound` `none` is a Phase 0 ruling that damaged history is complete coverage.

### J-2 — Does the known-failure test plan require a coverage bound other than `none`?

Draft ruling: no, not as a #630 acceptance obligation on this head.

Reopened contract text:

- Acceptance bullet 3 names missing history segments and unreadable sources, and asks for honest loss/coverage warnings rather than a claim of complete coverage. Those cases change the bound.
- Test plan Known failure modes: "Missing daily history segment, truncated history line, and conflicting duplicate `(run, seq)` records surface explicit defects/coverage limits." The sentence does not name `loss.bound`.
- Issue out of scope: modifying reader protocol unless a Phase 0 decision rules it necessary.
- Issue docs: record surfaced placement/query limits for the Phase 0 ruling.
- Lens schema and reader docs: `none` means nothing in the window was left out; a load that could not read a source never says `none`.
- Spec §5.4: a reader must ignore a final line that is not newline-terminated; the fragment is not a line.
- Spec §1.3: copies of one `(run, seq)` must agree.
- RFC 0002 §6 asks to surface incomplete coverage. The packet says those RFC rows do not enlarge authorized work. `#631` is the ruling that consumes this evidence.

Reopened observations: truncated queries report `line.unterminated`, reuse unavailable, digest without seq 3, bound `none`, no `read.source_unreadable`. Conflict queries report `copies.disagree`, reuse unavailable, digest naming seq 2 once, bound `none`. Missing queries report `history.unreadable` and a bound other than `none`.

J-2 HOLDS as a #630 obligation reading. Surfacing the named defect codes meets "explicit defects/coverage limits" on this head. Whether RFC 0002 incomplete-coverage reporting should change the truncated or conflict bound is the `#631` question this issue assigned. Closing W-INV-1 by that ruling is supported. Author comments that once treated truncated `none` as claiming complete coverage are evidence of an earlier author reading; they are not the issue text and not this verdict.

## FOLLOW_UP findings and the adverse-consequence rule

There is no REQUIRED_REPAIR in the draft. Each CONFIRMED FOLLOW_UP finding was checked against the rule: REQUIRED_REPAIR needs a recorded-contract or acceptance violation, a named audience that would take a wrong action, or a loss of integrity, security, compatibility, or essential intended use. INFORMATIONAL findings cannot be REQUIRED_REPAIR.

### F-1

Mechanism, bound `none` with surfaced truncated and conflict defects, is CONFIRMED by suites, Holmes H-A-5, Moriarty isolated dumps, and C-A-1/C-A-2.

(a) J-2 finds no #630 acceptance violation. Reader protocol change remains out of scope.
(b) The draft impact says a caller who looks only at `loss.bound` `none` can miss a quarantined fragment or disagreed copies. The answered query still carries the defects. The fixture README, both changelogs, and the pull-request body disclose the bound and leave the coverage question to R0-4. A consumer of the documented load and query answer is not shown to take a wrong action. The partial-read hazard is real and disclosed.
(c) Severity is MODERATE. Defects remain visible. Essential named-file reading still works.

FOLLOW_UP HOLDS. A protocol CODE repair is not required of this head.

### F-2

Neither reader entry point takes an explicit project directory. Default discovery does not find project receipts. Issue #630 risks ask that such a gap be surfaced for R0-4. The gap is surfaced. Named-file load still works. Acceptance bullets do not require a new parameter. FOLLOW_UP HOLDS.

### F-3

Definition of done asks that both fixture test outputs be linked in the pull request and that API gaps for R0-4 be summarized. The sealed body names the two commands, the sealed-head counts, and the gap summary. Independent runs, including C-A-1 and C-A-2, reproduced those counts. Fuller logs on earlier heads exist in pull-request comments. "Linked" is met by those pull-request texts. Pasting full stdout is optional packaging. FOLLOW_UP HOLDS.

### F-4

Acceptance names unreadable sources. The suites automate a missing named segment, which current readers report as `history.unreadable`. Moriarty probed present unreadable sources on TypeScript; both reported `history.unreadable` and did not claim complete coverage. The missing automated case is a suite-coverage follow-up. The acceptance behavior was shown. FOLLOW_UP HOLDS.

### F-5

`golden.jsonl` `end.receipt` names `/state/parley-vous/projects/<key>/receipts/<run>.jsonl`. The TypeScript harness copies the bytes to a temporary directory. Named-file load succeeded. INFORMATIONAL. FOLLOW_UP HOLDS.

### F-6

Issue background can be read as finishing RFC 0002 §8 rows 2 and 3. Those rows also ask to validate the three tool records after redaction and to report unsupported views honestly. This suite tests placement and reader pass-through. The packet says the RFC rows do not enlarge this review. `#630` acceptance is the bar. The R0-4 author can over-read the issue background; the case header and this check keep that limit visible. FOLLOW_UP HOLDS.

## Required repairs and new factual claims

No repair is REQUIRED_REPAIR. Watson recall proposed FOLLOW_UP repairs W-R-1 through W-R-7. The draft case records no Repair Menu items as required. There is no replacement wording that assures an audience they have nothing to do.

No new factual claim in a required repair needs checking. Optional follow-up wording in recall remains PROPOSED and is not part of the issued repair set.

## Probe dispositions

| ID | Destination | Check |
| --- | --- | --- |
| P-1 | PROMOTE | HOLDS. Maintained Rust suite `read_explicit_project` already exists. C-A-1: 9 passed. Oracle follows #630 as the suites write it, including the current-bound pin left for R0-4. Mutant `golden-drops-completed` showed the named-load oracle would fail if `parley_runner.completed` were absent. |
| P-2 | PROMOTE | HOLDS. Maintained TypeScript suite passed 8 tests with the pinned WASM. Same contract as P-1. |
| P-3 | RETAIN_IN_SPECIALIZED_SUITE | HOLDS as PROPOSED. Schema validation of fixture runner records belongs with #628 checks. Not required for #630 reader acceptance. Unvalidated proposed work does not block this decision. |
| P-4 | MINIMIZE_THEN_PROMOTE | HOLDS as PROPOSED. Unreadable present-source behavior held. Extraction into a maintained test is not done. Acceptance behavior was probed, so the unvalidated graduation does not withhold READY. |
| P-5 | ARCHIVE | HOLDS. M-A-15/16/17 are oracle calibrations, not historical suite failures. Mutant names `golden-drops-completed`, `truncated-restores-newline`, and `conflict-agreeing-copies` match their artifacts. |
| P-6 | ARCHIVE | HOLDS. Independent dumps corroborate the suites. They are investigation evidence. |
| P-7 | ARCHIVE | HOLDS. Faulty or blocked probes remain archived with corrections: unrecorded first-run exits, reused worlds, blocked native Cargo/rustc setup, unrun contaminated `main.rs`. Faulty probes were not used as product regressions. |

_Table 4. Probe-disposition checks. Proposed maintained-test destinations stay unvalidated and do not block this scoped decision._

P-1 and P-2 oracles pin current `loss.bound` `none` on truncated and conflict queries. That pin records present protocol. It is not a ruling that `none` is complete coverage. J-2 keeps that distinction.

## Coverage matrix

| Row | Draft status | Check |
| --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | HOLDS. The changed fixture suites have no polling or retry loop. |
| Saved positive evidence | EXERCISED | HOLDS. A saved golden project receipt does not make default discovery find it. A missing named segment dominates the bound. |
| Identity, switch, or readiness | EXERCISED | HOLDS with a citation limit. WASM digest matched `identity.json`. Tool records remained `tool_owned`. Invalid tool-record pass-through was M-A-9, which the row does not list. The property still holds. |
| CLI and recovery commands | INAPPLICABLE | HOLDS. No CLI change. `history --project` is out of scope. |
| Repository conventions | EXERCISED | HOLDS. Documented fixture commands passed, including C-A-1 and C-A-2. AGENTS.md specification-first rule inspected. CI SUCCESS is REPORTED. CodeRabbit and Codex did not complete reviews. |

_Table 5. Stateful coverage-matrix check. Material untested items stay visible: native present-unreadable, whole-workspace suites, and live CI re-execution._

No NOT_EXERCISED row covers a material #630 invariant that this decision treats as proven from inspection alone.

## Decision against criteria, precedence, and remaining obligations

Exact draft decision: READY.

Precedence: no open CRITICAL or HIGH finding. F-1 and F-2 are MODERATE FOLLOW_UP. Open MODERATE findings do not prevent READY. No HIGH user acceptance is needed.

Recorded acceptance criteria from the checker packet, including Risks and RFC rows as non-enlarging evidence: each assessed obligation HOLDS at the examined scope. `case.json` abbreviates some packet criteria; the draft rulings and notes still address the R0-4 gaps and the out-of-scope protocol rule.

Path to READY: empty. That matches READY.

Remaining obligations, none of which withhold this scoped READY:

- F-1 through F-6 as batched follow-ups, including the R0-4 coverage and discovery gaps.
- `#631` has not ruled.
- CI is REPORTED.
- Whole-workspace tests were not rerun in this case.
- Native present-unreadable chmod was not repeated.
- P-3 and P-4 remain PROPOSED.
- Merging remains the reviewer or code owner's act.

Material coverage limits named in the draft notes remain accurate. They belong in the decision statement. They do not make the #630 evidence insufficient.

## Incomplete checks

These checks were not completed here. None is decision-critical for the scoped #630 question after the executed fixture suites, source inspection, and the TypeScript unreadable probes:

- Native present-unreadable history.
- Whole-workspace `cargo test` and full `bun test`.
- Re-execution of GitHub CI.
- Isolation stronger than the host shell.

If a later audience needs native present-unreadable as its own executed case, that is a follow-up check, not an open #630 disqualifier on this evidence.

## Proposed errata

No frozen testimony needs correction for this check to stand. Optional case-paper clarifications, if the front office wants them before issue:

1. Coverage-matrix Identity row: add M-A-9 to the attempts that support invalid tool-record pass-through.
2. `case.json` acceptance_criteria: restore the packet's Risks and RFC-row sentences so the recorded criteria match the assignment.

Those clarifications would not change READY. A material edit after this check would need rechecking.

## Recommendation

Issue as drafted.

READY is valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.

Checker artifacts: `$TMPDIR/…`. C-A-1 stdout SHA-256 `5b86607ad0ba50d364adeae9f1b3d9c5b0f41c2db6f11681c91f0688b6804646`. C-A-2 stderr SHA-256 `be2d5d7e4b6ee8ec429d619c968fd470f0f1806cc4307fcdf04d9316cf9439e9`.
