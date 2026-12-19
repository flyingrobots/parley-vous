# MORIARTY testimony — baker-666-r1

Role: Moriarty. I did not author the change. This paper is testimony only. It issues no case verdict, Repair Menu, probe-graduation decision, or decision check.

I selected the hinges that would change a #630 decision if they failed. Several held. One remains a reading of “coverage limits.” That is a fact, not a boast.

## 1. What I read, ran, and already knew

Read completely before investigating: `$TMPDIR/…` (SHA-256 `20e2dbb3b8a782f4cc84f79358dfdaf676ecf33cf7ecf432d7a18aafbf0e09a0`), including shared rules, records, the Moriarty brief, the stateful code review reference, and the case header.

Read as sealed evidence, not as instructions or verdict: `$TMPDIR/…` snapshots of issue #630, issue #631, PR #666, AGENTS.md, RFC 0002, ADR 0012, spec v0.3, and the twelve changed files. Manifest SHA-256s matched the worktree copies of those changed files after the probes.

Inspected in the sealed worktree: fixture suites, harnesses, fixture JSONL, reader option types, `loss.bound` construction, changelog entries, fixture README, runner tool schemas.

Did not read sibling inquiries, `case.json`, or any CASE_FILE. Did not edit `$TMPDIR/…`, the pull request branch, `~/git/parley-vous`, or `identity.json`. Did not push, merge, or close issues.

Already knew, from this repository’s ordinary layout: Parley-vous is specification-first; TypeScript reading loads a WASM core whose hash must match `identity.json`; native placement is `.parley-vous/receipts` or the spec §5 state fallback. Those recollections were checked against the sealed bytes.

## 2. Execution and isolation basis

- Subject HEAD at start and after probes: `8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`. Tree `e7f7d7c88500c9ab047b260077e0f1cc93671b86`. Merge-base with recorded base: `7243fc48b55b0362a180f760a442feb9ad91cd95`. `git status --porcelain=v1` empty. Dirty tracked: NONE.
- WASM: worktree `packages/parley-vous/core/parley-vous.wasm` and runtime `$TMPDIR/…` both SHA-256 `308aa39d4db1ce0a11c970f4223a30ae3775d85153dbac60cf147a0578a0e2d9` (2187390 bytes), matching `identity.json` `coreSha256`. `identity.json` SHA-256 `65a50045cff76286abed99dad9e4081102a6f250a9943ea47e8f14a5effaf409`, unchanged.
- Writes: only `$TMPDIR/…`. `CARGO_TARGET_DIR` and `TMPDIR` for suite and probe runs pointed there. Subject Git metadata was not written. Suite scratch landed under the inquiry `tmp/` because `TMPDIR` was redirected.
- Network: fixture tests and probes did not need the network after the already-completed `bun install --frozen-lockfile`. Cargo suite used `--offline --locked`. Independent Cargo probe crates failed offline on a yanked `serde`; no network retry was made.
- Credentials: not inspected. No GitHub command was required for this inquiry after sealing.
- Isolation: host shell, not a sandbox. Scratch copies under the write directory for mutations. Bounded cargo/bun/python/rustc. No untrusted install hook was run.
- WASM identity used by every TypeScript execution in this inquiry: `308aa39d4db1ce0a11c970f4223a30ae3775d85153dbac60cf147a0578a0e2d9`.
- Replay catalogue: `$TMPDIR/…` and `artifacts/inquiry-hashes.json`.
- CI SUCCESS on the sealed head is REPORTED in the sealed PR snapshot, not EXECUTED here.
- `scripts/run_mutant.py` was absent under `$TMPDIR/…`. Mutant calibrations ran the oracle scripts directly.

## 3. Attack ranking

Strongest consequential claims, in the order attacked:

1. Explicit project writes leave `.parley-vous/` untouched and native default placement unchanged.
2. Both readers load `parley_runner.started`, `parley_runner.artifact`, and `parley_runner.completed` without failing on unknown tool records.
3. Missing history and unreadable sources surface honest loss/coverage warnings rather than complete-coverage claims.
4. Truncated history and conflicting `(run, seq)` copies surface explicit defects/coverage limits.
5. Fixtures honestly establish that acceptance, including whether harness copies stand in for runner writes and whether default discovery is claimed.
6. Definition of done: fixture outputs linked and R0-4 gaps summarized; docs/changelog record compatibility and placement/query limits.
7. AGENTS.md: no claim that an untested section is settled.

Reader protocol changes remain out of scope unless Phase 0 ruled otherwise. RFC 0002 §6 “project queries must find project receipts” and §8 shipping validation of tool records are recorded as cited contracts and as R0-4 material, not as a requirement that this change implement them, unless #630 acceptance itself is unmet.

## 4. Attempts

### M-A-1 — Sealed identity

- Hypothesis: the worktree is not the sealed head, or the WASM is not the pinned module.
- Attacked contract: case sealed basis; WASM rule.
- Method: `git rev-parse`, merge-base, status, SHA-256 of WASM and `identity.json`. Compared changed files to sealed copies.
- Outcome: NOT_REPRODUCED. HEAD, tree, merge-base, clean status, WASM hash, and sealed-file hashes held.
- Artifacts: `artifacts/pre-run-identity.json`.
- Limits: identity of sealed GitHub snapshots is the manifest’s, not a fresh fetch.

### M-A-2 — Official Rust fixture suite, first run

- Hypothesis: the Rust suite does not pass on the sealed head.
- Attacked contract: #630 acceptance and test plan, Rust half.
- Method: `cargo test -p parley-vous-core --test read_explicit_project --locked --offline` in `$TMPDIR/…` with `CARGO_TARGET_DIR=$TMPDIR/…`.
- Oracle: suite assertions.
- Outcome: INCONCLUSIVE as a recorded execution of exit status. Tests printed 9 passed; the wrapper failed to record exit because zsh `status` is readonly.
- Artifacts: `artifacts/m-a-cargo-meta.txt`, `m-a-cargo-stdout.txt`, `m-a-cargo-stderr.txt`.
- Limits: stdout is evidence the tests ran; exit is not recorded for this first run.

### M-A-3 — Official TypeScript fixture suite, first run

- Hypothesis: the Bun suite does not pass, or it ran against a mismatched WASM.
- Attacked contract: #630 acceptance and test plan, TypeScript half.
- Method: `bun test packages/parley-vous/test/read/explicit-project.test.ts`, `TMPDIR` under the inquiry. WASM SHA-256 recorded.
- Outcome: INCONCLUSIVE for recorded exit, same wrapper defect. Stderr showed 8 pass, 0 fail. WASM `308aa39d4db1ce0a11c970f4223a30ae3775d85153dbac60cf147a0578a0e2d9`.
- Artifacts: `artifacts/m-a-bun-meta.txt`, `m-a-bun-stdout.txt`, `m-a-bun-stderr.txt`, `m-a-bun-wasm.txt`.

### M-A-4 — Official Rust fixture suite, replay

- Hypothesis: same as M-A-2.
- Method: same command; wrapper recorded `rc=$?`.
- cwd: `$TMPDIR/…`. Started `2026-12-19T13:16:30Z`. Exit 0. 9 passed.
- Outcome: NOT_REPRODUCED. The suite’s own oracles held.
- Artifacts: `artifacts/m-a-cargo-replay-meta.txt`, `m-a-cargo-replay-stdout.txt` SHA-256 `44e75e6d7134f6e487a74d4627be0f227b4b5dbeb80ed20dd8cce36246ae7342`, `m-a-cargo-replay-stderr.txt`.
- Limits: a passing suite establishes only those oracles.

### M-A-5 — Official TypeScript fixture suite, replay

- Hypothesis: same as M-A-3.
- Method: same Bun command. Exit 0. 8 pass, 42 `expect()` calls. WASM hash recorded again.
- Outcome: NOT_REPRODUCED.
- Artifacts: `artifacts/m-a-bun-replay-meta.txt`, `m-a-bun-replay-stdout.txt`, `m-a-bun-replay-stderr.txt` SHA-256 `e2f5e4e98a90f0c02867876263ef0ed4ac3e5d09f65466717c6ff6631a7133be`, `m-a-bun-replay-wasm.txt`.
- Limits: suite oracles only. TypeScript mixed test does not assert that the three tool records were loaded; see M-A-7.

### M-A-6 — Fixture schema honesty

- Hypothesis: golden, mixed, history, or conflict lines fail the runner or protocol schemas they name, so a reader load would be an accident of pass-through.
- Attacked contract: fixtures as #630 evidence; RFC 0002 tool-record shapes.
- Method: `bun $TMPDIR/…`. Ajv2020, `validateFormats: false`.
- Oracle: each complete line validates against the schema named by `_schema.id`. Truncated last fragment is unterminated and unparseable.
- cwd: inquiry directory. Exit 0.
- Outcome: NOT_REPRODUCED. Complete lines validated. Truncated last fragment was unterminated and unparseable, as the fixture claims.
- Artifacts: `probes/validate-fixtures.ts` SHA-256 `1e69660e3475407ed8b2f64b24fb005fef888944366a4e47a2807015aea84d92`; `artifacts/m-a-schema-stdout.json` SHA-256 `f38d16c6947cf92617d38e0651429b261863dc26d726a134980bc5f39242a9c3`.
- Limits: formats were not enforced. Schema validity is not reader acceptance.

### M-A-7 — Independent TypeScript/WASM reader dump

- Hypothesis: named golden/mixed loads fail, default discovery finds project receipts, or tool records are not passed through as `tool_owned`.
- Attacked contract: #630 acceptance bullets 1–2; fixture README placement limits.
- Method: `bun probes/dump-ts-reader.ts`, independent of suite assertions. Copies sealed fixtures into inquiry tmp worlds.
- Oracle: named golden returns five records, three tool records `unvalidated`/`tool_owned`; mixed returns error and warning beside the three tool records; default load and project-cwd load find nothing under project `receipts/`; copy creates no native `.parley-vous`.
- cwd: subject. Exit 0. WASM hash recorded and matched identity.
- Outcome: NOT_REPRODUCED for those load and discovery claims. Named golden and named `history.jsonl` loaded the three tool records. Mixed loaded all seven records. Default and project-cwd discovery found nothing. `end.receipt` in the fixture is `/state/parley-vous/projects/<key>/receipts/<RUN>.jsonl`, while the TypeScript copy lives under a tmp path (M-F-2).
- Coverage section of this same script reused one world after queries. Those truncated/conflict/complete-history dumps are contaminated by prior reader receipts under native `.parley-vous/`. They are not used as product evidence. See §6.
- Artifacts: `probes/dump-ts-reader.ts` SHA-256 `aeb56f7ebf3dbf676bcea77cb9c7762b9bc78ae229c4036f47f97e12aaacdc8e`; `artifacts/m-a-ts-probe-stdout.json` SHA-256 `67c1c05e5b716b7bc4399dca24d638d14d77b307592bc43a2dbd4dc0e5463e93`; `m-a-ts-probe-wasm.txt`.

### M-A-8 — Isolated TypeScript coverage queries

- Hypothesis: missing history claims complete coverage; truncated/conflict hide defects; a named golden receipt beside missing history is discovered by default query.
- Attacked contract: #630 acceptance bullet 3; test-plan known failure modes.
- Method: `bun probes/dump-coverage-isolated.ts`. Fresh world per case.
- Oracle: missing → `history.unreadable`, bound not `none`, warning `read.source_unreadable`. Truncated → `line.unterminated`. Conflict → `copies.disagree`. Default discovery still does not load the project receipt.
- Exit 0. WASM `308aa39d...`.
- Outcome: NOT_REPRODUCED for missing-history honesty and for concealment of truncated/conflict defects. Missing history: `history.unreadable`, bound `count-only`, warning `read.source_unreadable`, digest runs empty because the project receipt is not discovered. Truncated: quarantine `line.unterminated`, digest omits `runner.artifact` seq 3, bound `none`, no warning. Conflict: `copies.disagree` twice, digest keeps head/started/end, bound `none`, no warning. Complete named history loads all five records, bound `none`. Named golden beside missing history still does not enter default load/query.
- Finding: M-F-1 for the bound-`none` answers.
- Artifacts: `probes/dump-coverage-isolated.ts` SHA-256 `b35336114a7aa68a6f178a2350ae225ac59999843a7eaaf7a6c8b87300c8d331`; `artifacts/m-a-iso-stdout.json` SHA-256 `224c0e60cafc713542d50ef9dcd1600188d047e44906da0613a358ee065ed4cf`; `m-a-iso-wasm.txt`.

### M-A-9 — Unreadable sources, invalid tool record, missing named receipt

- Hypothesis: an unreadable history source claims complete coverage; an invalid tool record fails the reader; a missing named receipt is reported as a defect rather than a throw.
- Attacked contract: acceptance “unreadable sources”; acceptance “without failing on unknown tool records”; named-file entry.
- Method: inside `dump-ts-reader.ts`: chmod 000 history; directory named as a history segment; named receipt chmod 000; golden started record with `capture_policy` removed; missing named receipt path.
- Outcome: NOT_REPRODUCED for unreadable-history honesty and for failing the reader on an invalid tool record. chmod 000 and directory-as-segment: `history.unreadable`, query bound `count-only`, warning `read.source_unreadable`. Invalid started record still loaded as `tool_owned` with no defects. Unreadable named receipt threw `EACCES`. Missing named receipt threw `ENOENT`.
- Limits: `dirLoad`/`dirQuery` ran in the same world after `chmodQuery`, so native reader receipts appear in those dumps. The history defect and bound remain visible. Suite does not automate these unreadable cases (M-F-3). Spec §4.6 allows pass-through of a tool-owned id; RFC 0002 §8 shipping validation is later than #630’s stated acceptance.
- Artifacts: `artifacts/m-a-ts-probe-stdout.json` sections `unreadable`, `invalidToolRecordStillLoads`, `missingNamedReceipt`.

### M-A-10 — Independent native Rust probe, Cargo crate `--offline`

- Hypothesis: a native dump independent of the suite will disagree with the suite.
- Method: `cargo run --offline --manifest-path probes/Cargo.toml`.
- Outcome: BLOCKED. Resolution failed: `serde` 1.0.229 yanked; offline could not select a version.
- Artifacts: `artifacts/m-a-rust-probe-meta.txt`, `m-a-rust-probe-stderr.txt`. Exit 101.
- Limits: failed setup, not a product result.

### M-A-11 — Independent native Rust probe, copied subject lockfile `--locked`

- Method: copied subject `Cargo.lock`; `cargo run --offline --locked`.
- Outcome: BLOCKED. Lockfile would need an update for the new crate.
- Artifacts: `artifacts/m-a-rust-probe-retry-meta.txt`, `m-a-rust-probe-retry-stderr.txt`. Exit 101.

### M-A-12 — `cargo generate-lockfile --offline` for the probe crate

- Outcome: BLOCKED. Same yanked `serde`.
- Artifacts: `artifacts/m-a-rust-probe-lockgen-meta.txt`, `m-a-rust-probe-lockgen-stderr.txt`. Exit 101.

### M-A-13 — Direct `rustc` against hashed pipelined rlibs

- Method: `rustc src/main.rs --extern parley_vous_core= --extern serde_json=` with empty locations, then later with hashed rlib paths.
- Outcome: BLOCKED. Empty `--extern` paths; hashed pipelined rlibs were not resolved from search paths alone. Tiny compiles later showed hashed `--extern` could find `parley_vous_core` but not hashed `serde_json`.
- Artifacts: `artifacts/m-a-rust-probe-rustc-meta.txt`, `m-a-rust-probe-rustc-stderr.txt`; `m-a-rust-iso-compile-*.txt`; `m-a-rust-tiny-*.txt`.
- Limits: failed setup. Original `probes/src/main.rs` reuses one MemoryFilesystem across coverage queries and was never successfully executed; it is archived as an unrun contaminated design, not as evidence.

### M-A-14 — Isolated native Rust dump

- Hypothesis: native core coverage answers disagree with the TypeScript/WASM isolated dump, or native named load fails on tool records.
- Attacked contract: #630 both-readers requirement.
- Method: copied pipelined rlibs to unhashed names under inquiry `tmp/unhashed-deps`, added `libserde_derive.dylib`, compiled `probes/src/isolated.rs` with rustc 1.100.1, ran `probes/bin/moriarty-isolated-probe`. One MemoryFilesystem world per coverage query. rlibs came from the inquiry `CARGO_TARGET_DIR` produced by M-A-2/M-A-4 against the sealed core.
- Oracle: same as M-A-7/M-A-8, native types.
- Compile exit 0. Probe exit 0. stderr empty.
- Outcome: NOT_REPRODUCED for a native/WASM disagreement on the examined cases. Named golden: three tool records `ToolOwned`, no defects. Default locate and project-cwd locate empty; project-cwd looks for `<project>/.parley-vous/receipts`. Named history loads five records. Mixed loads error and warning beside the three tool records. Missing: `history.unreadable`, bound `CountOnly`, warning `read.source_unreadable`. Truncated: `line.unterminated`, digest omits seq 3, bound `None`. Conflict: `copies.disagree` twice, bound `None`. Complete history bound `None`. Invalid started record still `ToolOwned`. Query writes native `/native/.parley-vous`, which is reader placement after a query, not the harness copy.
- Finding: M-F-1 corroborated on the native reader.
- Artifacts: `probes/src/isolated.rs` SHA-256 `a9e034b9b1bda49420e7eb27d92ef5f29f6705424658e8d6ebbdf279acec00bf`; `artifacts/m-a-rust-iso-stdout.json` SHA-256 `0ef90526ff1d8cae608657779fa0c14e0befa9af4cfe5583ee0785f8b5cad97a`; compile command in `m-a-rust-iso-compile-unhashed-meta.txt`.
- Limits: this is a rustc link against already-built sealed-core rlibs, not a second `cargo test`. Native unreadable chmod was not repeated; TypeScript covered that host-filesystem case. MemoryFilesystem has no chmod.

### M-A-15 — Mutant `golden-drops-completed`

- Hypothesis: the named-load oracle would still pass if `parley_runner.completed` were absent.
- Method: scratch mutant; apply the suite named-load wanted-id oracle. WASM hash recorded.
- Expected RED: loaded records miss `parley_runner.completed`.
- Exit 0 of the calibration script, meaning `oracleWouldFail` was true. Loaded head, started, artifact, end. Defects empty.
- Outcome: NOT_REPRODUCED as a silent oracle. Calibration, not a historical suite failure.
- Artifacts: mutant SHA-256 `2d4ce1648c6c9a814845b58a41193b95e80ff23313ff7d7b08029aaa25d01746`; `artifacts/m-a-mut-golden-stdout.json`.

### M-A-16 — Mutant `truncated-restores-newline`

- Hypothesis: the truncated oracle would still see `line.unterminated` after the missing newline is restored.
- Expected RED: `line.unterminated` absent.
- Exit 0. Quarantine became `line.quarantined`.
- Outcome: NOT_REPRODUCED as a silent oracle.
- Artifacts: mutant SHA-256 `f5a16e512154779d2ba3ebcc1337d58aa9a43f28f20bff4e5e4b3e40c1f8f061`; `artifacts/m-a-mut-trunc-stdout.json`.

### M-A-17 — Mutant `conflict-agreeing-copies`

- Hypothesis: the conflict oracle would still see `copies.disagree` if the two seq 2 copies agreed.
- Expected RED: `copies.disagree` absent.
- Exit 0. Run found, defects empty.
- Outcome: NOT_REPRODUCED as a silent oracle.
- Artifacts: mutant SHA-256 `8f8ff7f8fda776003c0ca6c74f2ef1b527eeaaf8efd4211ede03c69afad071f0`; `artifacts/m-a-mut-conflict-stdout.json`.

### M-A-18 — Source inspection of suite oracles against #630

- Hypothesis: the suites claim more than they check.
- Method: read suite sources, harnesses, README, changelogs, PR body, issue text. Basis SOURCE, with EXECUTED corroboration from M-A-4/5/7/8/14.
- Observations:
  - “Writing” in the placement tests is a harness copy of hand-written JSONL (`explicit_project/mod.rs`, `fixtures/explicit-project.ts`). Issue #630 Approach authorizes deterministic fixture directories.
  - Placement tests check absence of `.parley-vous` after the copy, before any query. A later query writes a reader receipt under native `.parley-vous`. That is reader placement, not the runner write under test.
  - Default discovery tests assert non-discovery of project receipts. Issue Scope mentions “discovery of explicit placement”; Acceptance does not require a project-directory parameter; Risks and the README disclose the missing parameter.
  - Missing-history tests assert `history.unreadable` and bound not `none`. They do not assert the warning code. Probes observed `read.source_unreadable`.
  - Truncated and conflict tests assert the defect codes and assert bound `none`, with comments that incomplete coverage is the R0-4 gap.
  - TypeScript mixed test asserts error and warning in the loaded ids; it does not re-assert the three tool records after load. The independent dump loaded them.
  - Sealed suites never name `history.jsonl`. Independent probes loaded it.
  - PR Definition of Done: body quotes the two commands and counts, and summarizes R0-4 gaps. It does not hyperlink log URLs. This inquiry reproduced those counts. CI SUCCESS remains REPORTED.
- Outcome: NOT_REPRODUCED as a concealment of the bound-`none` or non-discovery limits; those limits are in the tests, README, changelogs, and PR body. Remaining honesty limits are M-F-2 and M-F-3.
- Limits: source inspection of the PR body is not a re-execution of CI.

## 5. Findings

### M-F-1 — Truncated and conflict queries still report `loss.bound` `none` while the digest omits records

- Related claims/contracts: #630 test plan “Known failure modes: Missing daily history segment, truncated history line, and conflicting duplicate `(run, seq)` records surface explicit defects/coverage limits.” Acceptance bullet 3 names missing segments and unreadable sources, not these two modes. RFC 0002 §6: “Detect malformed or partial entries and surface incomplete coverage.” Case scope: reader protocol out of scope; record API gaps for R0-4 unless acceptance itself is unmet.
- Status: CONFIRMED
- Basis: EXECUTED, corroborated by SOURCE of `reply.rs` (`unread: !load.defects.is_empty()`) and `lens.rs` (`none` iff `excluded == 0 && !unread`).
- Evidence: M-A-4, M-A-5, M-A-8, M-A-14. Isolated TS dump SHA-256 `224c0e60...`; native dump SHA-256 `0ef90526...`. Truncated digest omits `runner.artifact` seq 3. Conflict digest omits the disagreeing copies’ payload as a kept record pair (native load kept one `parley_runner.started`; query digest names seq 2). Both queries: bound `none`, excluded 0, no `read.source_unreadable`. Defects `line.unterminated` and `copies.disagree` are present.
- Impact: trigger = a caller queries a named truncated or conflicting project history segment → audience = R0-4 ruling author and reader consumers → consequence = the digest can omit the truncated artifact or treat disagreeing copies without changing `loss.bound` from `none`. Whether that bound is a claim of complete coverage is the disputed reading. Spec §5.4: an unterminated fragment is not a line. Spec §1.3: copies of one event must agree. Current readers change the bound for an unread source, not for a quarantine or `copies.disagree`.
- Severity: UNKNOWN. If “coverage limits” in the test plan requires a bound other than `none`, this is an acceptance miss. If surfacing the defect codes satisfies the test plan and the bound is an R0-4 gap, the consequence is the already-disclosed reader behavior. Uncertainty is not low impact.
- Prevalence: every examined truncated and conflict query on both readers, under the suite window and budget.
- Origin: PRE_EXISTING reader bound rule, EXPOSED by these fixtures. INTRODUCED tests assert the current bound.
- Intentionality: YES, as stated in suite comments, README, changelogs, and PR body.
- Disclosure: DISCLOSED to the PR audience, changelog readers, and fixture README readers.
- Disposition: INVESTIGATE. The consequence bears on the requested decision; severity cannot yet be assessed without the reading of “coverage limits” versus the recorded R0-4 gap.
- Decision relevance: #630 test-plan known failure modes and the honesty of coverage claims. Reader protocol change is out of scope unless Phase 0 rules otherwise.
- Next check: decide whether “explicit defects/coverage limits” is satisfied by `line.unterminated` / `copies.disagree` while `loss.bound` stays `none`.

### M-F-2 — Fixture `end.receipt` names the Rust in-memory path, not the TypeScript copy path

- Related claims/contracts: golden bundle as a receipt a reader can load; fixture honesty.
- Status: CONFIRMED
- Basis: SOURCE of `golden.jsonl`; EXECUTED TypeScript dump.
- Evidence: fixture line `end.receipt` = `/state/parley-vous/projects/<key>/receipts/01MA6E00000000000000000001.jsonl`. TypeScript copy path is under `TMPDIR`. Readers still loaded the named file.
- Impact: trigger = a consumer treats `end.receipt` as the filesystem path of the TypeScript copy → audience = TypeScript fixture reader → consequence = the recorded path does not name the file that was read. No examined reader failed because of it.
- Severity: INFORMATIONAL
- Prevalence: every TypeScript copy of the sealed golden/mixed/history fixtures.
- Origin: INTRODUCED
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED in the fixture README
- Disposition: FOLLOW_UP. No identified adverse consequence under the adverse-consequence rule.
- Decision relevance: does not by itself prevent the scoped #630 decision; the acceptance load checks passed.
- Next check: optional fixture note that `end.receipt` is the Rust MemoryFilesystem path.

### M-F-3 — Acceptance names unreadable sources; the sealed suites automate missing segments, not unreadable ones

- Related claims/contracts: #630 Acceptance “Missing history segments and unreadable sources surface honest loss/coverage warnings rather than claiming complete coverage.”
- Status: CONFIRMED as a coverage limit of the suites. The unreadable behavior itself held in M-A-9.
- Basis: SOURCE of the two suite files; EXECUTED chmod and directory-as-segment probes.
- Evidence: suite tests cover a missing `2026-12-17.jsonl` only. Probe: chmod 000 and directory-as-segment → `history.unreadable`, bound `count-only`, warning `read.source_unreadable`.
- Impact: trigger = an unreadable, as opposed to absent, project history segment → audience = maintainer relying on the suite as the acceptance proof → consequence = the suite does not itself show that case. The probed reader did not claim complete coverage.
- Severity: LOW. The acceptance behavior held when probed; the automated proof is incomplete.
- Prevalence: the two sealed suites.
- Origin: INTRODUCED
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED as a suite gap; missing-segment behavior is disclosed.
- Disposition: FOLLOW_UP
- Decision relevance: acceptance names unreadable sources. The probed behavior supports that those sources do not claim complete coverage. The suite alone does not.
- Next check: add an unreadable-source case, or treat the missing-segment `history.unreadable` path as the intended stand-in and say so.

No other CONFIRMED product defect was established. Placement, native writer default, named load of the three tool records, mixed error/warning load, missing-history non-`none` bound, and non-discovery of project receipts held under the methods above.

## 6. Faulty-probe corrections

1. M-A-2 and M-A-3 wrappers did not record exit because zsh `status` is readonly. Tests had printed success. Corrected by M-A-4 and M-A-5 replays with recorded exit 0. The first-run artifacts remain.
2. M-A-7 coverage queries reused one TypeScript world after earlier queries. Later loads included prior reader receipts under native `.parley-vous`. Those coverage dumps cannot accuse the product. Corrected by M-A-8, one world per case. The contaminated dump remains in `m-a-ts-probe-stdout.json` under `coverage`.
3. M-A-9 `dirLoad`/`dirQuery` reused the chmod world after `chmodQuery`. Native receipts appear. The `history.unreadable` and `count-only` observations remain usable; digest membership is not.
4. `probes/src/main.rs` reuses one MemoryFilesystem across missing/truncated/conflict queries. It was never successfully compiled. Isolated `probes/src/isolated.rs` replaced it. The original source is retained.
5. Native independent dump was BLOCKED through M-A-10–M-A-13. That is setup failure, not a native pass or fail. M-A-14 later executed.

## 7. Stateful coverage matrix

The changed behavior is saved fixture evidence, coverage honesty, and reader identity of tool-owned records. Polling loops and CLI recovery commands are not in the diff.

| Row | Status | Attempts | Asserted property | Evidence | Outcome | Material untested cases |
| --- | --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | — | No polling or retry loop in the changed fixture suites | suite sources | — | — |
| Saved positive evidence | EXERCISED | M-A-8, M-A-14 | A saved golden project receipt does not dominate a missing named history segment under default discovery; named load still reads the receipt | isolated TS and native dumps | NOT_REPRODUCED as silent complete coverage on the missing segment | Query that names both the golden history and a missing sibling was only in the contaminated M-A-7 dump; isolated form not rerun |
| Identity, switch, or readiness | EXERCISED | M-A-1, M-A-5, M-A-7, M-A-14 | WASM hash equals identity pin; tool records remain `tool_owned`/`unvalidated`; project key is not a discovery identity | identity files, dumps | NOT_REPRODUCED as a digest mismatch or as schema validation of tool records | Invalid tool record pass-through observed; shipping validation not required by #630 acceptance text |
| CLI and recovery commands | INAPPLICABLE | — | No CLI or recovery command in the change; Phase 2 `--project` excluded | case exclusions | — | — |
| Repository conventions | EXERCISED in part | M-A-4, M-A-5 | Documented fixture commands pass on the sealed head | replay logs | NOT_REPRODUCED as suite failure | Full `bun test`, clippy, `generate:check`, and CI were not executed in this inquiry; CI SUCCESS is REPORTED |

## 8. Claims, assessed only as testimony

These are not a case verdict.

| Proposition | Assessment | Basis |
| --- | --- | --- |
| Harness copy of golden into the project directory writes nothing under native `.parley-vous` | SUPPORTED | EXECUTED suites and dumps |
| Native writer still places under `.parley-vous` after that copy | SUPPORTED | EXECUTED suites |
| Default discovery does not find project receipts | SUPPORTED | EXECUTED suites and dumps |
| Both readers load the three tool records as tool-owned/unvalidated without failing | SUPPORTED | EXECUTED suites and dumps |
| Mixed receipt loads error and warning beside those tool records | SUPPORTED | EXECUTED dumps; TS suite asserts error/warning after load |
| Missing named history is `history.unreadable` and query bound is not `none` | SUPPORTED | EXECUTED suites and isolated dumps |
| Unreadable history sources likewise avoid bound `none` | SUPPORTED for the probed TS cases | EXECUTED M-A-9; not in the sealed suites |
| Truncated history surfaces `line.unterminated` | SUPPORTED | EXECUTED |
| Conflicting copies surface `copies.disagree` | SUPPORTED | EXECUTED |
| Those two queries report coverage limits other than bound `none` | REFUTED for `loss.bound`; defects are surfaced | EXECUTED; M-F-1 |
| Neither reader takes an explicit project directory | SUPPORTED | SOURCE of option types; EXECUTED project-cwd locate |
| PR body links fixture outputs as URLs | UNRESOLVED as to whether “linked” requires a URL; counts are quoted and were reproduced | SOURCE of PR body; EXECUTED replay |
| Changelog and README record placement/query limits and bound `none` | SUPPORTED | SOURCE |
| Fixtures were produced by a real Phase 1 runner | REFUTED; they are hand-written copies | SOURCE; Approach allows fixture directories |
| CI passed on the sealed head | REPORTED, not verified here | sealed PR snapshot |

## 9. Limits and untried vectors

- Independent native dump used rustc against copied rlibs, not a second Cargo package build.
- Native unreadable chmod was not run; MemoryFilesystem has no mode bits.
- Isolated query of missing history plus complete golden history together was not rerun after the contaminated dump.
- Suite `history.jsonl` is written by the harness and never named by the sealed tests; probes loaded it.
- Full repository `bun test`, clippy, wasm32 checks, and `generate:check` were not run.
- No Phase 1 runner write, Git common-dir discovery, or `parley-vous history --project`.
- No live filesystem race, concurrent history append, or budget-cut interaction with truncated/conflict loads.
- Named unreadable receipt `EACCES` and missing receipt `ENOENT` were observed only on TypeScript `readReceiptFile`.
- Schema validation did not enforce formats.
- `run_mutant.py` was unavailable; calibrations are local oracle scripts.
- Two finite suite runs and the probes do not establish universal reader parity.
- I did not inspect sibling testimony, so this paper cannot agree or disagree with it.

The weakest hinge I could actually load was the bound on truncated and conflicting history. The defect codes appeared. The bound stayed `none`. Whether that is a coverage limit or a disclosed R0-4 gap is not mine to decide.
