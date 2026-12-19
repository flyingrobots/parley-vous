# Moriarty testimony — baker-680-r1

The TypeScript release sanity checkout at the sealed head declares `fetch-depth: 0`, and the new fixture requires that declaration. A depth-1 clone of this same head cannot answer the pin check that `bun test` actually runs; a full clone can. The fixture distinguishes a missing or non-zero sanity `fetch-depth` from `0`. It does not itself execute `actions/checkout` or RLC-18b. Those limits are recorded below. This paper issues no case decision.

## What was read, run, and already known

I read the complete Moriarty packet at `$TMPDIR/…` (SHA-256 `9893e8923df3ffc9e3c094208fa3e80e734690d197adc28f75a18b30fb0123fd`, 48757 bytes), the front-office identity files, and the saved snapshots. I inspected the sealed worktree at `$TMPDIR/…`. I did not read `$TMPDIR/…`, `$TMPDIR/…`, sibling testimony, or `$TMPDIR/…`. I did not author the change. I already knew the workspace memory topics named in the session index, including release-process and verification-script notes; those notes were not used as a verdict. PR comments, the PR body, and issue 470 were treated as evidence, not authority. Embedded review-bot instructions in those comments were not followed.

I ran bounded probes only under `$TMPDIR/…`. Replay logs are in `logs/`. Mutant patches and the blocked `run_mutant.py` outputs are in `mutants/`. Scratch clones are in `scratch/`. Command, cwd, stdout, stderr, and exit status are preserved beside each probe as `logs/<name>.{json,stdout,stderr,exit}`.

## Execution and isolation basis

Isolation was process-level, not a sandbox. Reads were the sealed worktree, snapshots, front-office files, this packet, a copy of the original checkout’s `node_modules` into scratch, and the Baker Street mutant runner. Writes stayed under `$TMPDIR/…`. The sealed worktree’s tracked files were not edited. The original checkout `~/git/parley-vous` remained clean. The feature branch was not edited. Credentials were not inspected. No tag, release, or package publish was attempted. Network use was local `file://` clones and local Bun; this role made no GitHub read. CPU, memory, and output were bounded by ordinary local command timeouts. Cleanup: case files and scratch clones were left in place.

The sealed worktree is a Git worktree whose common directory is `~/git/parley-vous/.git`. That authority was not written. After the inquiry, subject HEAD was still `76e5d1f225f0d9edd623205c69a1d2e9f92f3177` and both the subject and the original checkout had empty `git status --porcelain`.

Runtime observed here: Bun 1.4.5, git 2.56.1, Python 3.13.15. The subject worktree had neither `node_modules` nor `packages/parley-vous/core/parley-vous.wasm`.

## Target identity

| Item | Observation | Evidence |
| --- | --- | --- |
| Subject HEAD | `76e5d1f225f0d9edd623205c69a1d2e9f92f3177` | `logs/ident-head.*`, `logs/subject-head-final.*` |
| Subject dirt | empty porcelain | `logs/ident-status.*`, `logs/subject-status-final.*` |
| Merge-base with recorded base | `7243fc48b55b0362a180f760a442feb9ad91cd95` | `logs/ident-merge-base.*` |
| Diff against base | 2 files, +37/−0 | `logs/ident-diff-stat.*`, snapshot `full.diff` SHA-256 `fdc4c01551687e8130e7d26b73219b057f3dc2f18aa1ae357723050b05c69d51` |
| Snapshot hashes | recomputed; matched front-office `snapshot-hashes.json` | `artifacts/snapshot-hashes-recomputed.json` |
| Subject `scripts/release.test.ts` | SHA-256 `51191a74f2043db867e8bfcf8d2a2d8166fecaacb32d876bee25ee769e721141`, blob `6c934dfa4c4dff3305be4f259408864d72b6180c` | `artifacts/subject-file-hashes.json`, `logs/ident-head-blob-release-test.*` |
| Subject workflow | SHA-256 `10648a204b538030407a7679340caadb8695a5cf8af35160092fa61d7e18461a`, blob `04f516247dea1a09f12c78e04bfad2ca57ca8675` | `artifacts/subject-file-hashes.json`, `logs/ident-head-blob-workflow.*` |
| Package pins | both `parley-vous` and `parley-emit-py` pin `83dd6931ec980e295221e7a9dbbb89fb708fa0bf` | `logs/full-clone-pins.*` |
| Pin is ancestor of HEAD | exit 0; pin is not HEAD | `logs/ident-pin-ancestor.*`, `logs/ident-pin-vs-head.*` |
| Sanity `fetch-depth: 0` on base | already present; blamed to `662be0bb` on 2026-12-03 | `logs/ident-base-sanity.stdout`, `logs/ident-blame-sanity-depth.*` |

The change adds two comment lines on the sanity checkout and the new fixture. It does not introduce `fetch-depth: 0`; that setting was already on the recorded base, which also already ran `bun test` and `bun run generate:check` in sanity. The base already contained the REL-8 test that every `generate:check` job, including sanity, checks out full history.

## Attempts

### M-A-1 — sealed identity and snapshot fidelity

- Hypothesis: the worktree, snapshots, or recorded SHAs disagree.
- Attacked contract: sealed basis of baker-680-r1.
- Method: `git rev-parse`, `git status`, `git merge-base`, `git diff`, SHA-256 of snapshots and of the corresponding subject files.
- Oracle: HEAD equals `76e5d1f225f0d9edd623205c69a1d2e9f92f3177`; snapshots match independently recomputed digests; subject files match snapshot digests for the changed files and `Agents.md`.
- Outcome: NOT_REPRODUCED.
- Finding IDs: none.
- Artifacts: `logs/ident-*.{json,stdout,stderr,exit}`, `artifacts/snapshot-hashes-recomputed.json`, `artifacts/subject-file-hashes.json`.
- Limits: identity of GitHub’s live PR was not re-fetched; the saved snapshots were used.

### M-A-2 — sanity job shape at the sealed head

- Hypothesis: sanity does not run exact `bun test`, or its checkout `fetch-depth` is not the number `0`, or more than one checkout is present.
- Attacked contract: issue 470’s configured checkout; REL-8 fixture wiring.
- Method: `Bun.YAML.parse` of `.github/workflows/release-parley-vous.yml` in a full scratch clone. Command in `logs/yaml-parse-fetch-depth.json`. cwd `$TMPDIR/…`. Exit 0.
- Oracle: one `actions/checkout@v4` step; `fetch-depth` is number `0`; a step whose trimmed `run` is `bun test`; sanity also runs `generate:check`.
- Outcome: NOT_REPRODUCED. Observed `fetch_depth: 0`, type `number`, one checkout, `bun_test: true`, `generate_check: true`.
- Finding IDs: none.
- Artifacts: `logs/yaml-parse-fetch-depth.*`. Source: `repo:.github/workflows/release-parley-vous.yml#L76-L154@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`.
- Limits: YAML inspection is not execution of `actions/checkout`.

### M-A-3 — focused `scripts/release.test.ts` on a full clone of the sealed head

- Hypothesis: the new fixture, or the rest of `scripts/release.test.ts`, fails on the sealed head.
- Attacked contract: issue 470 acceptance witness; AGENTS.md `bun test` gate for the files this change touches.
- Method: `git clone --no-local file:///tmp/baker-680-r1/subject` into scratch, then `bun test scripts/release.test.ts` and the same file filtered to the new test name. cwd `scratch/full-clone`.
- Oracle: exit 0; 21 pass for the file; 1 pass for the new test.
- Outcome: NOT_REPRODUCED. File: 21 pass, 0 fail, exit 0 (`logs/focused-release-test.*`, stderr SHA-256 `ecd7db461d73aeea7553e2e8ca394fec6a38e7eb2dc056749d2e96671d0cb2c3`). New test alone: 1 pass, 11 expects, exit 0 (`logs/focused-new-test-only.*`).
- Finding IDs: none.
- Limits: this is the focused file, not the whole repository suite. Bun writes pass lines to stderr.

### M-A-4 — independent toy shallow versus full ancestry, matching the fixture method

- Hypothesis: a `file://` depth-1 clone of a two-commit repository can answer `git merge-base --is-ancestor` for the parent, or a full clone cannot.
- Attacked contract: the fixture’s git oracle.
- Method: replay of the fixture’s git sequence in `scratch/toy`, without Bun.
- Oracle: depth-1 clone is shallow; parent object absent; ancestry exit non-zero; full clone ancestry exit 0.
- Outcome: NOT_REPRODUCED as a false oracle. Shallow ancestry exit 128, stderr `fatal: Not a valid commit name …`. Full ancestry exit 0. Shallow `cat-file` of the parent exit 128.
- Finding IDs: none.
- Artifacts: `logs/toy-*.*`.
- Control: `git clone --depth 1` of a local path, without `file://`, warned `--depth is ignored in local clones` and the resulting clone was not shallow and did answer ancestry. The fixture’s `file://` URL is therefore load-bearing. `logs/toy-clone-local-path-depth1.*`.
- Further control: in the shallow toy clone, `merge-base --is-ancestor HEAD HEAD` exited 0. A pin equal to HEAD would not reproduce the missing-object failure.
- Limits: toy repository, not this repository’s pin.

### M-A-5 — depth-1 versus full history of the sealed head, using the real pin

- Hypothesis: a depth-1 checkout of `76e5d1f2` still contains pin `83dd6931` and can answer RLC-18b’s ancestry command.
- Attacked contract: issue 470 observed behavior; RLC-18b.
- Method: `git clone --depth 1 file:///tmp/baker-680-r1/subject`; full clone; GitHub-like `git fetch --depth 1 origin 76e5d1f2…`; fetch of the same SHA without depth. Then `git cat-file -t` and `git merge-base --is-ancestor` for the pin, matching RLC-18b’s spawn form.
- Oracle: depth-1 / fetch-depth 1 lacks the pin and ancestry exits non-zero; full history has the pin and ancestry exits 0.
- Outcome: NOT_REPRODUCED as “shallow history is sufficient”. Depth-1 clone: 1 commit, shallow true, pin missing, ancestry exit 128. Full clone: 2137 commits, pin is a commit, ancestry exit 0. Fetch `--depth 1` of the sealed SHA: same missing pin, ancestry exit 128. Fetch without depth: 2137 commits, pin present, ancestry exit 0. HEAD’s parent `a0f6dec3c75d98063ee88434f0f7574cc21c8439` is also absent from the depth-1 clone.
- Finding IDs: none.
- Artifacts: `logs/real-*.*`, `logs/gha-*.*`, `logs/gha0-*.*`.
- Limits: local Git transport is an analogue of `actions/checkout`, not a GitHub Actions run. No recorded staging release was executed; none was authorized.

### M-A-6 — RLC-18b itself on shallow and full clones of the sealed head

- Hypothesis: RLC-18b passes in a depth-1 clone of this head, or fails in a full clone.
- Attacked contract: `scripts/release-check.test.ts` RLC-18b, the pin ancestry check named by the new fixture.
- Method: copy `node_modules` into scratch clones; `bun test scripts/release-check.test.ts --test-name-pattern "RLC-18b: the commit each package pins holds the bytes its copy carries"`.
- Oracle: full history passes; depth-1 fails with a pin diagnostic, not an import error.
- Outcome: NOT_REPRODUCED as “shallow RLC-18b still passes”. Full clone exit 0, 1 pass (`logs/rlc18b-full-clone.*`). Deep clone exit 0. Fetch without depth exit 0. Depth-1 clone exit 1: `@flyingrobots/parley-emit-py pin 83dd6931…` received `pin.commit_missing` at `release-check.test.ts:1198` (`logs/rlc18b-shallow-clone.*`, stderr SHA-256 `9a07264525edd016bf1b429581147b925434d7e00dfc46ea5f92d9cc49405b77`). GitHub-like depth-1 fetch: same failure.
- Finding IDs: none.
- Limits: on this head the first RLC-18b failure in a shallow clone is `pin.commit_missing`, because `release-check.ts` reports a missing pin commit before `pin.unreachable`. The ancestry spawn is not reached. The new fixture’s git half asserts only that `merge-base --is-ancestor` is non-zero. Both distinguish missing history; they are not the same first diagnostic.
- Failed setup, preserved separately: the same RLC-18b command without `node_modules` exited 1 with `Cannot find module 'ajv/dist/2020.js'` (`logs/shallow-release-check-no-nm.*`). That import failure is BLOCKED setup, not a product result. See faulty-probe corrections.

### M-A-7 — omit sanity `fetch-depth` and rerun the new fixture

- Hypothesis: the new fixture still passes if sanity’s `fetch-depth` is removed.
- Attacked contract: the fixture’s YAML assertion; PR body claim of red after removing depth.
- Method: official `scripts/run_mutant.py` was attempted first and BLOCKED (M-A-16). Equivalent fair copy: clone sealed head to scratch, `git apply` `mutants/sanity-omits-fetch-depth.diff` (SHA-256 `66a6245b49ea6bd419a2c0f4c84f24958c46676459f91748e682539c28f2bc56`), then `bun test scripts/release.test.ts --test-name-pattern "the TypeScript release sanity job checks out the history the pin ancestry check needs"`.
- Oracle: exit non-zero; message `sanity checks out a clone with no pin history`; `Expected: 0`; `Received: undefined`.
- Outcome: NOT_REPRODUCED as a silent pass. Test exit 1 with that message (`logs/mut-omit-new-test.*`, stderr SHA-256 `9ed150d8b805895864fb83b120f511c320a1b7913860678fa1e101ad40bc4066`). Three expects ran; the git half did not run.
- Finding IDs: none.
- Limits: this calibrates the YAML assertion, not `actions/checkout` on a runner. Mutant name `sanity-omits-fetch-depth`.

### M-A-8 — set sanity `fetch-depth` to 1

- Hypothesis: the fixture accepts `fetch-depth: 1`.
- Attacked contract: same YAML assertion.
- Method: scratch clone, apply `sanity-fetch-depth-one.diff` (SHA-256 `3e218a1574dab2d494cdc59a556fbc459408f69a224055e753ee58a35cb2c5aa`), run the new test.
- Oracle: exit non-zero; `Expected: 0`; `Received: 1`.
- Outcome: NOT_REPRODUCED. Exit 1 with that message (`logs/mut-depth1-new-test.*`).
- Finding IDs: none.
- Mutant name: `sanity-fetch-depth-one`.

### M-A-9 — omit `fetch-depth` against the pre-existing generate:check history fixture

- Hypothesis: sanity’s full history was unwitnessed before this change.
- Attacked contract: REL-8 generate:check history test, already present on the base.
- Method: same omit-depth patch; `bun test scripts/release.test.ts --test-name-pattern "every job that runs generate:check checks out the full history"`.
- Oracle: that older test fails if sanity loses `fetch-depth: 0`, because sanity runs `generate:check`.
- Outcome: NOT_REPRODUCED as “no prior witness of sanity full history”. Exit 1: `release-parley-vous.yml: sanity runs generate:check on a clone with no merge base`, `Expected: 0`, `Received: undefined` (`logs/mut-omit-generate-test.*`).
- Finding IDs: none.
- Limits: the older witness is about merge-base history for generate:check, not about pin ancestry by name. Full history still supplies the pin at this head.

### M-A-10 — later default checkout after `fetch-depth: 0`

- Hypothesis: the new fixture fails if sanity checks out full history and then checks out again with the action default.
- Attacked contract: “the configured checkout provides the history”; fixture completeness.
- Method: apply `sanity-second-shallow-checkout.diff` (SHA-256 `7e1b9ced8c5ecf92756a4db83e1a1d9ca7ada7450b4be8049b82ec4665b2ed3a`), run the new test.
- Oracle: if the fixture observed every checkout that can replace the tree, it would fail.
- Outcome: CONFIRMED_FINDING for the fixture’s first-checkout `find`. The new test still passed, exit 0, 11 expects (`logs/mut-second-checkout-new-test.*`).
- Finding IDs: M-F-1.
- Artifacts: mutant patch and scratch tree `scratch/mut-second-checkout-new`.
- Limits: the sealed workflow has one sanity checkout. This mutant was not applied to the subject. `actions/checkout` was not run. The later step’s default depth is the action’s documented default, not measured on GitHub here.

### M-A-11 — git half of the fixture with the YAML assertion removed

- Hypothesis: the git demonstration fails when the workflow omits `fetch-depth`.
- Attacked contract: issue 470 risk that a check may pass without observing the reported behavior.
- Method: apply `fixture-drops-yaml-depth-assert.diff` (SHA-256 `36dcd0ff26f590bc6f3b1cc869f9020a777f0d36ae15c229305953adbb7dffdc`) on the sealed fixture; separately apply that patch together with `sanity-omits-fetch-depth`.
- Oracle: if the git half observed the workflow, the omit-depth combination would fail.
- Outcome: NOT_REPRODUCED as “the git half observes the workflow”. Both the YAML-dropped sealed fixture and the omit-depth-plus-dropped-YAML combination passed (`logs/mut-drop-yaml-new-test.*`, `logs/mut-omit-and-drop-yaml-test.*`).
- Finding IDs: none. Recorded as a witness limit. The intact fixture still fails M-A-7 because the YAML assertion runs first.
- Limits: this mutates the test, not the product workflow, except in the combination trial.

### M-A-12 — hide RLC-18b and rerun the new fixture

- Hypothesis: the new fixture fails if RLC-18b is no longer the test `bun test` would run under that name.
- Attacked contract: fixture claim that sanity `bun test` runs the pin ancestry check.
- Method: rename the RLC-18b test title in a scratch clone; run the new fixture.
- Oracle: a fixture that executed or required RLC-18b would fail or skip differently.
- Outcome: NOT_REPRODUCED as “the fixture executes RLC-18b”. New fixture still passed (`logs/mut-hide-rlc18b-new-fixture.*`). The renamed title was confirmed by grep.
- Finding IDs: none. Limit: the fixture asserts exact `bun test` and `fetch-depth: 0`; it does not name RLC-18b in an assertion.
- Control: changing sanity’s step from `bun test` to `bun test scripts/release.test.ts`, or deleting the `bun test` step, failed the new fixture with `sanity does not run bun test` (`logs/mut-bun-test-filter-new-fixture.*`, `logs/mut-no-bun-test-new-fixture.*`).

### M-A-13 — typecheck and example check on a full clone of the sealed head

- Hypothesis: the new `spawnSync` import or the rest of the tree fails `bun run typecheck` or `bun run check`.
- Attacked contract: AGENTS.md repository gate.
- Method: `bun install --frozen-lockfile` in `scratch/full-clone` after copying `node_modules`; then `bun run typecheck` and `bun run check`.
- Oracle: both exit 0.
- Outcome: NOT_REPRODUCED after install. Typecheck exit 0 (`logs/typecheck-after-install.*`). Check summary `passed: true` (`logs/check-after-install.*`).
- Finding IDs: none.
- Failed setup: typecheck immediately after copying `node_modules`, before install, exited 1 for missing `@flyingrobots/secret-shapes` (`logs/typecheck-full-clone.*`). That was setup, not a defect in this change.
- Limits: `bun install` reported no package changes; workspace links were already usable after that command.

### M-A-14 — repository `bun test` on a full clone of the sealed head

- Hypothesis: the repository TypeScript/Python gate fails on this head for a reason other than the missing Wasm module.
- Attacked contract: AGENTS.md `bun test`.
- Method: `bun test` in `scratch/full-clone` with copied/installed `node_modules`, no `PARLEY_VOUS_WASM_MODULE`, no staged `packages/parley-vous/core/parley-vous.wasm`. Timeout 600 s. cwd `scratch/full-clone`. Exit 1. 1064 pass, 11 skip, 1068 fail, 2 errors, 126.44 s (`logs/bun-test-full-clone.*`, stderr SHA-256 `5209ddffa38dd88a9a4028c9be33f0c7668f03278a568c5e141da92d0588a938`).
- Oracle: scoped release tests pass; failures caused only by the missing module are excluded as defects in this change.
- Outcome: INCONCLUSIVE for the whole suite. The new fixture passed inside that run. RLC-18b passed inside that run. Sampled failures include `The bundled module is missing or unreadable` at `packages/parley-vous/src/core-loader.ts` and RLC-21 failing because `pack-core` could not build `wasm32-unknown-unknown`. I did not classify all 1068 failures one by one.
- Finding IDs: none from this attempt.
- Limits: missing Wasm in a fresh worktree is an excluded cause. CI success on this head is REPORTED in the saved PR comments, not re-executed here.

### M-A-15 — pin-equals-HEAD ancestry in a shallow clone

- Hypothesis: RLC-18b’s ancestry spawn always fails in a depth-1 clone.
- Attacked contract: condition under which missing history is observable.
- Method: in the shallow toy clone, `git merge-base --is-ancestor HEAD HEAD`; source inspection that the current pins are `83dd6931…` and HEAD is `76e5d1f2…`.
- Oracle: ancestry of a present commit can succeed while parent objects are absent.
- Outcome: NOT_REPRODUCED as a current-head escape. `HEAD` ancestry succeeded in the shallow toy. Current pins are not HEAD, and M-A-5/M-A-6 showed the current pin missing in depth-1 clones of this head.
- Finding IDs: none.
- Limits: a future sync that pinned HEAD was not constructed on this repository.

### M-A-16 — official mutant runner against the sealed repository

- Hypothesis: `run_mutant.py` can export this repository and run the fixture command.
- Attacked contract: mutant protocol in the packet.
- Method: `python3.13 ~/.cursor/skills/baker-street/scripts/run_mutant.py --repo $TMPDIR/… --mutant mutants/<name>.json --out mutants/runs/<name> --timeout 60` for `sanity-omits-fetch-depth`, `sanity-fetch-depth-one`, `sanity-second-shallow-checkout`, `fixture-drops-yaml-depth-assert`, and `sanity-omits-fetch-depth-generate-check-witness`. cwd `mutants`.
- Oracle: runner completes a trial, or records BLOCKED with a reason.
- Outcome: BLOCKED. Each result.json records `outcome: BLOCKED`, `reason: The archive contains an unsafe path or unsupported link`, runner exit 2. Archive members that are neither file nor directory: `crates/parley-vous-core/LICENSE`, `crates/parley-vous-core/NOTICE`, `crates/parley-vous/LICENSE`, `crates/parley-vous/NOTICE` (mode 120000). See `logs/tracked-symlinks-only.stdout` and `logs/mutant-archive-nonfiles.stdout`.
- Finding IDs: none. This is an instrument limit, not a product result.
- Subsequent method: scratch clones and `git apply`, recorded in M-A-7 through M-A-12.
- Limits: the blocked runner trials did not execute the test command.

### M-A-17 — GitHub Actions sanity job and a recorded staging release

- Hypothesis: a live sanity checkout of this head is shallow, or a staging run shows the pin check failing.
- Attacked contract: issue 470 alternative of a recorded staging run.
- Method: not run. Tag push, release workflow, and package publish were forbidden. This role made no GitHub read.
- Outcome: NOT_ATTEMPTED.
- Finding IDs: none.
- Limits: local fetch analogues in M-A-5 are not Actions checkout.

## Findings

### M-F-1 — the new fixture inspects only the first sanity checkout

- Related claims/contracts: issue 470 acceptance that a fixture proves the configured checkout provides pin history; issue 470 risk that a check may pass without observing the reported behavior; `repo:scripts/release.test.ts#L354-L355@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`.
- Status: CONFIRMED.
- Basis: SOURCE, EXECUTED.
- Evidence: the fixture uses `sanity!.steps.find((s) => s.uses?.startsWith("actions/checkout@"))`. M-A-10 added a later `actions/checkout@v4` with no `fetch-depth` and the new test still passed.
- Impact: trigger → a later sanity checkout using the action default replaces the tree with a shallow clone → `bun test` / RLC-18b can again see `pin.commit_missing`, while this fixture still reports that the first checkout has `fetch-depth: 0`. Affected audience: release operators and maintainers who treat the fixture as proof of the tree `bun test` actually runs on. At the sealed head the trigger is absent: sanity has one checkout, and that checkout declares `fetch-depth: 0`.
- Severity: INFORMATIONAL. Rationale: no adverse consequence is present in the sealed workflow. The hole is in the witness’s completeness under a later edit, not in the current configured checkout.
- Prevalence: the sealed sanity job has one checkout step (M-A-2). The later-checkout trigger was observed only in a scratch mutant.
- Origin: INTRODUCED, as a property of the new fixture’s `find`. The current checkout depth predates this change.
- Intentionality: UNKNOWN. The fixture follows the same first-checkout pattern as other REL-8 tests.
- Disclosure: UNDISCLOSED to pull-request readers as a limit of the new fixture; the fixture text does not say it ignores later checkouts.
- Disposition: FOLLOW_UP.
- Decision relevance: this finding does not show that the sealed configured checkout lacks pin history. M-A-2, M-A-5, and M-A-6 address the current checkout. Front office judges acceptance.
- Next check: inspect every sanity checkout step, or execute `actions/checkout` for the sanity job, if a later checkout is added.

No other confirmed product finding. Zero further findings is the result of the attacks that the current checkout and the YAML assertion survived.

## Faulty-probe corrections

1. `logs/shallow-release-check-no-nm.*`: RLC-18b was first run in the depth-1 clone without `node_modules`. Exit 1, `Cannot find module 'ajv/dist/2020.js'`. That is BLOCKED setup, not diagnostic RED. The corrected probe copied `node_modules` into scratch and produced the `pin.commit_missing` failure in M-A-6.
2. `logs/typecheck-full-clone.*`: typecheck after copying `node_modules` but before `bun install` failed to resolve `@flyingrobots/secret-shapes`. Corrected by `bun install --frozen-lockfile` in the scratch clone; typecheck then exited 0 (M-A-13).
3. `mutants/runs/*`: `run_mutant.py` BLOCKED on tracked LICENSE/NOTICE symlinks before any test ran. Those BLOCKED results are not product RED or GREEN. Equivalent mutations were applied in scratch clones.

Original faulty outputs are retained. They are not erased.

## Stateful code review coverage matrix

The change touches an identity check: whether each package pin names an ancestor commit that the checkout actually contains. Polling, retries, CLI recovery commands, and generated recovery commands are not part of this change.

| Row | Status | Attempt IDs | Asserted property | Code or log | Outcome | Material untested cases |
| --- | --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | none | No polling or retry loop is changed. | `repo:scripts/release.test.ts#L349-L378@76e5d1f225f0d9edd623205c69a1d2e9f92f3177` | N/A | none in scope |
| Saved positive evidence | INAPPLICABLE | none | No receipt, revocation, or generation-invalidation lifecycle is changed. Pin history was examined under identity. | RLC-18b and pin files | N/A | none in scope |
| Identity, switch, or readiness decisions | EXERCISED | M-A-2, M-A-5, M-A-6, M-A-15 | RLC-18b asks whether each package pin is an ancestor of HEAD; a checkout that lacks the pin commit cannot answer. Canonical command: `git merge-base --is-ancestor`. Runtime owner: `scripts/release-check.test.ts` RLC-18b and `scripts/release-check.ts` `Git.isAncestor` / `pin.commit_missing`. Producer envelope: `SCHEMA_SOURCE.commit` in both packages. | `repo:scripts/release-check.test.ts#L1195-L1201@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`; `logs/rlc18b-shallow-clone.stderr`; `logs/real-shallow-pin-ancestor.stderr` | Full clone RLC-18b passed; depth-1 clone failed with `pin.commit_missing`. Incomplete object read became a failed check, not a verified match. | Live `actions/checkout` on GitHub; a future pin equal to HEAD; tag-checkout of a commit other than this sealed head |
| CLI and recovery commands | INAPPLICABLE | none | No recovery command is generated. | workflow sanity steps | N/A | none in scope |
| Repository conventions | EXERCISED | M-A-3, M-A-13, M-A-14 | AGENTS.md: `bun test` is the TS/Python gate; libraries and tooling must not redefine the protocol. Native commands run: `bun test scripts/release.test.ts`, `bun run typecheck`, `bun run check`. Whole-suite `bun test` was run and is inconclusive here because the Wasm module is absent. | `evidence/snapshots/AGENTS.md`; `logs/focused-release-test.stderr`; `logs/typecheck-after-install.stderr`; `logs/check-after-install.stdout` | Focused release file, typecheck, and check passed in scratch. Whole `bun test` exited 1 with missing-module failures. | Full `bun test` with a built Wasm module; `generate:check` Docker image; live CI re-read |

Failed attacks required by the stateful reference: M-A-6 depth-1 RLC-18b did not pass; M-A-7 omit-depth did not leave the intact fixture green. For NOT_REPRODUCED identity rows, the exercised sequence was full versus depth-1 history of the sealed head, the asserted property was pin presence and ancestry, the executable witness is the logged commands, and the untested boundary is GitHub Actions checkout.

## Limits and untried vectors

- `actions/checkout@v4` was not executed. Local `git clone --depth 1` and `git fetch --depth 1` are analogues.
- No staging release, tag push, or publish was run.
- The new fixture does not execute RLC-18b (M-A-12) and does not inspect later checkout steps (M-F-1).
- On omit-depth, the intact fixture fails at the YAML assertion and never reaches its git half (M-A-7).
- On this head, shallow RLC-18b fails first with `pin.commit_missing`, not with the ancestry assertion named in the fixture comment.
- If a package pin equalled HEAD, a depth-1 clone could still answer `merge-base --is-ancestor` for that pin (M-A-15). Current pins do not equal HEAD.
- Official mutant runner cannot archive this repository’s LICENSE/NOTICE symlinks (M-A-16).
- Whole-suite `bun test` in this environment exited 1; sampled failures match the missing Wasm module, which this case excludes as a defect in the change. Not every failure was classified.
- CI on `76e5d1f2` is REPORTED in saved PR comments; this role did not re-read GitHub checks.
- `origin/main` at review `d5349b9d5e1d354f8a35958bc67d0f75b7cc28ae` was not merged into the sealed worktree; mergeability with later main was not re-tested.
- Python release workflow has no TypeScript sanity `bun test` job; issue 470 is scoped to the TypeScript sanity checkout.
- No sibling testimony was read. No case decision, Repair Menu, or probe-graduation decision is issued.

The weakest hinge I selected was the claim that a depth-1 checkout of this head can still answer the pin check. It did not hold. The fixture’s YAML assertion also held against a missing or depth-1 `fetch-depth`. That is evidence, not a verdict.
