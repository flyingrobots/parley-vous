# MORIARTY testimony

Case: `baker-street-pr679-r2`  
Role: Moriarty  
Manner: plain  
Examined HEAD: `44474dc5d40273a83ff104c4f7803124400628a2`  
Base: `8cb135f478d43d732103760c77714a400ac5fa15`  
Worktree: `$TMPDIR/…` (read-only)  
Tree: `f94128368897bba32a98aa7ed9509584c294cceb`  
Written: 2026-12-19T11:27:00Z  

This testimony issues no case decision, Repair Menu, or probe graduation.

## Exposure declaration

I read the assigned packet `$TMPDIR/…` (SHA-256 `83b07c48b9060f6a56b7544ad193f149015813f104f425d158416978a9ad7f40`).

I did not open `$TMPDIR/…`, sibling testimony, GitHub comments or reviews on pull request 679, the existing Baker Street case comment, or CodeRabbit/bot finding text.

Limited incidental exposure, none of it used as evidence:

- Listing `$TMPDIR/…` showed sibling packet filenames `packets/holmes.md` and `packets/watson.md`. I did not open them.
- Allowed CI snapshots `evidence/ci/pr-checks.txt` and `evidence/ci/check-runs.json` named a CodeRabbit check and its success conclusion. I did not open the CodeRabbit URL or any bot finding.
- `evidence/ci/wasm-artifact-sha256.txt` recorded a front-office hash of a previously downloaded Wasm file. I did not use that file as the pin oracle. I downloaded the Linux artifact myself.

Already known from workspace memory, then rechecked live: repository layout, that the TypeScript reader loads a pinned Wasm core, and that a local macOS Wasm build is not the pin oracle.

## Examined identity

At start and again at 2026-12-19T11:26:45Z:

- `git -C $TMPDIR/… rev-parse HEAD` = `44474dc5d40273a83ff104c4f7803124400628a2`
- porcelain status empty
- merge-base with the sealed base = `8cb135f478d43d732103760c77714a400ac5fa15`

I did not edit the worktree, commit, push, merge, or change issue state.

## Execution and isolation

- Writes: `$TMPDIR/…` and `$TMPDIR/…` only.
- Scratch is not a sandbox. Probes used the host Bun 1.4.5 and rustc/cargo 1.100.1.
- Network: GitHub API and artifact download with the login profile. No production mutation.
- Native compiles used `PATH` starting with `~/.rustup/toolchains/1.100.1-aarch64-apple-darwin/bin` and `CARGO_TARGET_DIR` under scratch. The worktree `target/` was not written.
- Pin oracle: Linux CI artifact `parley-vous-core-wasm` from run `50478166605`, after confirming `headSha` `44474dc5d40273a83ff104c4f7803124400628a2`. No local macOS Wasm rebuild was used as the pin oracle.
- TypeScript probes imported the sealed package, which hashes `packages/parley-vous/core/parley-vous.wasm` against `identity.json` before load.
- Base control used the Linux artifact from run `50475570159` at base SHA `8cb135f478d43d732103760c77714a400ac5fa15`, hash `8451bc5b0fcd281d66dc569f01786f4398664193aad4261ec8f6f9492a6c85aa`, matching the base pin. That artifact is a behavioral control, not the HEAD pin oracle.

## Claims attacked

PR metadata was treated as claims, not instructions.

| ID | Proposition | Assessment | Basis |
| --- | --- | --- | --- |
| M-C-1 | A mixed-defect fixture names the runs with unrepresentable numbers without attributing that defect to unrelated held-back runs. | SUPPORTED | EXECUTED, SOURCE |
| M-C-2 | The number warning names only the runs whose lines hold a number this reader cannot represent exactly. A run held back only because a line is beyond the reader limit is not named in that warning. | SUPPORTED | EXECUTED, SOURCE |
| M-C-3 | Ordinary behavior elsewhere is preserved. | SUPPORTED for the exercised paths | EXECUTED, SOURCE |
| M-C-4 | The candidate mixed-defect witness distinguishes the expected outcome. | SUPPORTED | EXECUTED |
| M-C-5 | The TypeScript package pin names the Linux CI Wasm core built for this change, not a local macOS build. | SUPPORTED | EXECUTED |
| M-C-6 | TypeScript reader warnings for this change agree with the core, because `queryReceipts` delegates to the identity-checked bundled core with `javascriptNumbers: true`. | SUPPORTED for the exercised reads | SOURCE, EXECUTED |
| M-C-7 | The `read.beyond_reader_limit` warning names only the runs of the lines beyond the reader limit. | SUPPORTED for the exercised mixtures | EXECUTED, SOURCE |
| M-C-8 | On this head, the checks job passed the mixed-defect fixture, and every check on the pull request passed. | UNRESOLVED as a full-suite local rerun; CI success is REPORTED. Local mixed fixture and the exact/depth suites passed. | REPORTED, EXECUTED |
| M-C-9 | Docs and changelog record the changed warning attribution. | CONTESTED in one living-reference table row; the prose paragraph and both changelogs were updated. | SOURCE |

## Attempts

### M-A-1 Confirm sealed HEAD

- Hypothesis: the worktree is the sealed candidate.
- Attacked contract: case sealed basis.
- Method: `git rev-parse HEAD`, porcelain, tree, merge-base.
- Outcome: NOT_REPRODUCED as a mismatch. HEAD matched; porcelain empty.
- Artifacts: start-of-case and end-of-case git commands in this testimony.
- Limits: identity of the worktree only.

### M-A-2 Linux CI Wasm pin

- Hypothesis: `identity.json` `coreSha256` is not the Linux CI artifact of this head, or is a local macOS build.
- Attacked contract: acceptance criterion that a changed TypeScript pin names the Linux CI Wasm core for this change.
- Method:
  1. `gh run view 50478166605` → `headSha` `44474dc5d40273a83ff104c4f7803124400628a2`, conclusion `success`.
  2. `gh run download 50478166605 --name parley-vous-core-wasm` into scratch.
  3. SHA-256 of the extracted `parley_vous_wasm.wasm`.
  4. `loadVerifiedCore` of those bytes against HEAD `identity.json`.
  5. Negative control: same bytes against the base pin, which must refuse.
- Oracle: pin string, artifact bytes, loader digest check, exported identity.
- Outcome: NOT_REPRODUCED as a pin mismatch.
  - Artifact SHA-256 `847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f`, 2187344 bytes.
  - HEAD pin equals that digest.
  - Worktree bundled Wasm bytes equal the downloaded artifact.
  - Loader accepted the artifact against HEAD identity; exported `core` `0.0.0`, schema digests matched the pin.
  - HEAD artifact against base pin refused `bridge.core_digest_mismatch`.
- Artifacts: `scratch/moriarty/wasm-artifact/parley_vous_wasm.wasm`, `scratch/moriarty/logs/identity-head.*`, `scratch/moriarty/logs/identity-mismatch.*`, `scratch/moriarty/probes/identity-load.ts`.
- Limits: GitHub artifact zip digest `sha256:bd7e8b19…` is the zip, not the Wasm file. Byte identity of the extracted module is the pin comparison. This does not prove a later rebuild is bit-identical.

Replay:

```sh
HOME=~ XDG_CONFIG_HOME=~/.config XDG_STATE_HOME=~/.local/state GH_CONFIG_DIR=~/.config/gh \
  gh run download 50478166605 --repo flyingrobots/parley-vous --name parley-vous-core-wasm --dir DIR
shasum -a 256 DIR/parley_vous_wasm.wasm
```

### M-A-3 Source of warning attribution

- Hypothesis: HEAD still names every held-back run in either warning.
- Attacked contract: issue 466 and the candidate warning text.
- Method: inspect `respond.rs` at base blob `b621bc865f122c3c4080f73d85c6f29675b49eb2` and HEAD blob `d7a24fc181b7489feebc673a263ca08204c6b493`. `is_held_back` is exactly `BeyondReaderLimit | NumberUnrepresentable`.
- Outcome: SOURCE supports the intended split. Base `warn_numbers` collected every bundle with any held-back defect and every quarantined held-back run. Base `held_back()` counted `BeyondReaderLimit` lines but named every held-back bundle. HEAD filters each warning to its own defect code.
- Limits: source inspection of the native functions; runtime proof is M-A-4 through M-A-7.
- Citations: `repo:crates/parley-vous-core/src/read/respond.rs#L42-L63@44474dc5d40273a83ff104c4f7803124400628a2`, `#L129-L166@44474dc5d40273a83ff104c4f7803124400628a2`; `repo:crates/parley-vous-core/src/read/defect.rs#L147-L149@44474dc5d40273a83ff104c4f7803124400628a2`.

### M-A-4 Candidate mixed-defect witness

- Hypothesis: the added test can pass without observing run attribution.
- Attacked contract: issue risk that a check may pass without observing the reported behavior; RD-122e.
- Method:
  1. Check Bun `toMatchObject` on arrays.
  2. Run the candidate test on the sealed worktree, which loads the pinned Wasm.
- Oracle: independent expected lists; Bun matcher behavior.
- Outcome: NOT_REPRODUCED as a vacuous witness.
  - `toMatchObject({ runs: ["depth"] })` failed against `{ runs: ["depth", "number"] }` (`subsetPasses: false`).
  - Candidate test `the number warning names only the runs whose lines hold such a number` passed in 106.19 ms.
  - On the base Linux Wasm, the same mixed inputs named both runs in both warnings, with `runs_total` 2. The candidate assertions `runs: [numberRun], runs_total: 1` and depth `runs: [depthRun]` would fail on that base output.
- Artifacts: `scratch/moriarty/logs/tomatch.*`, `scratch/moriarty/logs/candidate-mixed-test.*`, `scratch/moriarty/logs/probe-head.stdout` SHA-256 `9c08929d451992b29d9bc0a7a8f428f3907cddc430fa5f8b5f1240e834c26ab1`, `scratch/moriarty/logs/probe-base-ws2.stdout` SHA-256 `e7211b0f2cddf25044a9d6f0e9ca40c469569fb9324f328042bbf8b3babd9c6f`.
- Limits: one mixed pair of defect kinds in the maintained test. Other mixtures were probed separately.

### M-A-5 Mixed and ordinary attribution probe

- Hypothesis: HEAD still mis-attributes mixed defects, or the filter drops a run that should be named, or ordinary single-defect, fold, reuse, cap, seq, surrogate, dual-defect, nameless, or history cases regress.
- Attacked contract: issue 466 acceptance, ordinary held-back behavior, and the related depth-warning change.
- Method: `scratch/moriarty/probes/warning-attribution.ts` and `extra-attribution.ts` against HEAD package and against a scratch workspace copy loaded with the base Linux Wasm.
- Oracle: exact `detail.runs` / `runs_total` / warning codes; reuse and fold counts.
- Outcome: NOT_REPRODUCED as a HEAD attribution or ordinary-behavior failure on the exercised cases.

HEAD observations:

- Mixed number+depth: number warning `{lines:1, runs:[numberRun], runs_total:1}`; depth warning `{lines:1, runs:[depthRun], runs_total:1}`; status 0; `counts.unrepresentable` 1.
- Number only: only `read.number_unrepresentable`.
- Depth only: only `read.beyond_reader_limit`.
- Same run with both defects: both warnings name that run only.
- Two number runs plus one depth run: number warning names the two number runs; depth warning names the depth run.
- Unrepresentable `seq` mixed with a depth run: same split.
- Surrogate-held run mixed with a number run: same split.
- Two ordinary equal runs still folded (`folded: 1`); number and depth runs remained reuse-unavailable for their own codes; warnings stayed split.
- 21 number runs plus one depth run: number warning `lines` 21, `runs_total` 21, 20 names, depth run absent; depth warning names only the depth run.
- Nameless depth line in a two-run file plus a separate number run: number warning names only the number run; depth warning names the two file runs, `runs_total` 2.
- History segment number line on run 1 plus depth-only run 2: same split.

Base control, same probes: mixed warnings named both runs; nameless and history mixtures named every held-back run in both warnings; 21 number runs plus one depth run gave number `runs_total` 22.

Failed setups, preserved, not product results:

- Base probe from `pkg-base` failed to import `ajv`.
- Retry after a scratch `node_modules` symlink failed to import `@flyingrobots/secret-shapes/matcher`.
- Scratch workspace retry failed to import `../../native/directories.mjs` until native files were copied.
- Successful base retry: `scratch/moriarty/logs/probe-base-ws2.*`.

- Limits: finite fixtures; JavaScript profile through the TypeScript host; not a proof over all histories.

Replay:

```sh
cd $TMPDIR/…
PROBE_PKG=$TMPDIR/… \
  bun $TMPDIR/…
```

### M-A-6 Ordinary exact and depth suites

- Hypothesis: the change breaks existing unrepresentable-number or depth behavior.
- Attacked contract: ordinary behavior elsewhere.
- Method: `bun test packages/parley-vous/test/read/exact.test.ts packages/parley-vous/test/read/depth.test.ts` in the sealed worktree.
- Outcome: NOT_REPRODUCED. 114 pass, 0 fail, 41058 expects, 14.76 s.
- Artifacts: `scratch/moriarty/logs/exact-depth-suite.*`.
- Limits: these two files, not the full repository gate.

### M-A-7 Native held-back warning tests

- Hypothesis: narrowing `held_back()` breaks ordinary native `read.beyond_reader_limit` naming, escaped-run separation, or cause text.
- Attacked contract: ordinary depth-warning behavior; native core has no JavaScript number warning.
- Method: `git archive` of HEAD into scratch; `cargo test -p parley-vous-core --test read_budget --locked` for the three held-back warning tests.
- Outcome: NOT_REPRODUCED. 3 passed.
- Artifacts: `scratch/moriarty/logs/cargo-head-read-budget.*`, `scratch/moriarty/head-tree`.
- Limits: native exact-number profile; does not emit `read.number_unrepresentable`. Stateful escaped-run coverage is the existing native test, not a new mixed JavaScript escaped-id fixture.

### M-A-8 TypeScript/core path

- Hypothesis: the TypeScript reader still builds warning run lists itself, so a core fix would not reach consumers.
- Attacked contract: TypeScript/core agreement.
- Method: inspect `queryReceipts` → `rankedWithCore` → `recordRead` → `loadBundledCore`, with `javascriptNumbers: true`. Diff does not change TypeScript warning construction.
- Outcome: NOT_REPRODUCED as a remaining TypeScript-side attribution path. Exercised TypeScript reads loaded the pinned Wasm whose bytes match the Linux artifact of this head.
- Citations: `repo:packages/parley-vous/src/read/query.ts#L444-L455@44474dc5d40273a83ff104c4f7803124400628a2`, `repo:packages/parley-vous/src/core/reader-session.ts#L32-L38@44474dc5d40273a83ff104c4f7803124400628a2`, `repo:crates/parley-vous-core/src/read/reply.rs#L136-L139@44474dc5d40273a83ff104c4f7803124400628a2`.
- Limits: agreement is by the host loading that core, not by a second independent TypeScript implementation.

### M-A-9 Docs and changelog

- Hypothesis: the living reference still tells a consumer that the number warning names every held-back run.
- Attacked contract: docs and changelog recording of the verified behavior change.
- Method: read HEAD and base `docs/topics/parley-read/README.md`, changelogs, test plan RD-122e, `core-digest.md`.
- Outcome: CONFIRMED_FINDING M-F-1 for the API table row. The numbers paragraph, both changelogs, RD-122e, and the core-digest table were updated.
- Artifacts: source citations below.

### Not attempted

- Full local `bun test`, `bun run check`, `bun run typecheck`, full `cargo test`, and Wasm boundary suites.
- Windows, packed npm consumer, and installed-directory jobs.
- Mutation of `respond.rs` in a fair copy with `run_mutant.py`.
- Native CLI `parley-vous query` as a separate process. Native CLI uses the exact-number profile and does not emit the number warning.

## Findings

### M-F-1 Living-reference table still describes the number warning as covering held-back runs in general

- Related claims/contracts: M-C-9; issue 466 docs obligation; Agents.md changelog/docs recording; `docs/topics/parley-read/README.md` as the living reference.
- Status: CONFIRMED
- Basis: SOURCE, and EXECUTED HEAD behavior that the table no longer matches
- Evidence:
  - `repo:docs/topics/parley-read/README.md#L47@44474dc5d40273a83ff104c4f7803124400628a2` still says `UNREPRESENTABLE_WARNING` is “the code of the warning a read reports for them”, where “them” is “the runs a load held a line back from”.
  - The same sentence is present at the base.
  - HEAD prose at `#L303` now says the warning names the runs that hold such lines, not a run held back only for another reason.
  - HEAD mixed probe: a depth-only run is held back and is not named in `read.number_unrepresentable`.
- Impact: a reader of the API table → infers that `read.number_unrepresentable` reports every held-back run → can misread mixed-defect warning `runs` / `runs_total`. The more specific numbers paragraph states the new rule.
- Severity: LOW. Bounded documentation impairment. The warning payload itself was observed correct on the exercised mixtures.
- Prevalence: the table is in the living reference shipped with the repository; consumer traffic is unmeasured.
- Origin: EXPOSED. The sentence existed at base, when it matched the old warning. This change made the sentence false for mixed held-back sets and left it unedited.
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED to readers of that table row; the numbers paragraph and changelogs disclose the new rule.
- Disposition: FOLLOW_UP
- Decision relevance: docs recording is an acceptance item. The paragraph, changelogs, and test-plan row were updated. This leftover table row is a documentation inconsistency, not a demonstrated warning-payload defect.
- Next check: whether the table is required to match the numbers paragraph for this change.

No other confirmed product defect was found in the exercised warning attribution, ordinary held-back paths, TypeScript host path, or Wasm pin.

## Stateful code review coverage

The change affects warning identity of held-back runs and the TypeScript core pin.

| Behavior | Coverage | Attempts | Asserted property | Outcome | Untested |
| --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | — | No polling or retry loop in the changed warning path | — | — |
| Saved positive evidence | EXERCISED | M-A-4, M-A-5 | A later mixed load does not let one held-back warning keep naming the other defect’s runs | NOT_REPRODUCED as stale mixed naming on HEAD | Warnings already stored in older receipts were not rewritten; historical receipts keep old text |
| Identity, switch, or readiness decisions | EXERCISED | M-A-2, M-A-8 | Loader accepts only bytes matching `identity.json`; pin matches this head’s Linux CI artifact; TypeScript reads use that module | NOT_REPRODUCED as a pin or host-path mismatch | Packed npm consumer install was not rerun locally |
| CLI and recovery commands | INAPPLICABLE | — | No recovery-command change | — | Native CLI query was not executed |
| Repository conventions | EXERCISED in part | M-A-6, M-A-7 | Focused suites for the changed reader behavior | Local focused suites passed | Full `bun test` / `check` / `typecheck` / `cargo test` not rerun locally; CI success is REPORTED |

## Faulty probes

None of the completed product probes were retracted. Three base-control setups failed on module resolution and were retried after the missing imports were supplied in scratch. Those failures are setup BLOCKED outcomes, not HEAD product results.

## Limits and untried vectors

- Finite probes do not establish universal parity.
- Local full merge-gate commands were not rerun. CI snapshots report success for run `50478166605` at this head; that remains REPORTED.
- Native exact-number reads do not emit `read.number_unrepresentable`. Number-warning claims are about the JavaScript profile used by the TypeScript reader.
- `warn_numbers` still names runs without the escaped-spelling split used by `read.beyond_reader_limit`. That split was not newly introduced; a JavaScript-profile escaped run id with an unrepresentable number was not probed.
- More than twenty named runs was probed for the number warning; the depth warning’s twenty-name cap under a mixed load was not separately probed beyond the base control’s mixed 22-run depth list.
- Sidecar `number_unrepresentable` is not `is_held_back`; whether a sidecar-only unrepresentable number should appear in the number warning was not re-opened beyond existing suite coverage.
- Merge conflicts with other open pull requests that touch changelog or `identity.json` were out of scope except as named in the PR body.
- I did not inspect sibling testimony or prior-round findings.

Replay evidence remains under `$TMPDIR/…`.
