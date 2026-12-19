# HOLMES — baker-680-r1

The fixture holds the YAML key. It does not open the configured clone.

This is Holmes testimony for case `baker-680-r1`, round 1, review series `github:flyingrobots/parley-vous/pull/680`. It is not a case decision, Repair Menu, or probe disposition. Local IDs remain H-C-n and H-F-n until the front office maps them.

## Reading and execution basis

**Role.** Holmes, initial inquiry. I did not author the change. I did not read `$TMPDIR/…`, `$TMPDIR/…`, sibling testimony, or `$TMPDIR/…`. I did not edit the sealed worktree, `~/git/parley-vous`, or `feat/470-sanity-fetch-depth`. I did not push, merge, or comment on GitHub.

**Packet.** `$TMPDIR/…`, including shared rules, records, the Holmes brief, the stateful code review reference, and the case header. Instruction identities in that packet were treated as given; I did not recompute them.

**Already known.** Workspace memory named the release-gate procedure and that `bun test` is the TypeScript and Python gate. Those notes were checked against the sealed tree and were not used as a substitute for inspection.

**Read.**

| ID | Locator | Digest or object | Notes |
| --- | --- | --- | --- |
| E-packet | `$TMPDIR/…` | packet identities as recorded in the packet | instructions |
| E-front-id | `$TMPDIR/…` | case file | sealed head `76e5d1f225f0d9edd623205c69a1d2e9f92f3177` |
| E-front-rt | `$TMPDIR/…` | case file | bun 1.4.5, git 2.56.1, python3 3.9.6 |
| E-snap-hash | `$TMPDIR/…` | case file | snapshot SHA-256 list |
| E-issue | `$TMPDIR/…` | sha256 `9580f1310618fd678f3551bec4867ba18fde914380232f8e83ac1ba0eabf87fe` | acceptance and risk |
| E-pr | `$TMPDIR/…` | sha256 `2ade34fce9992bba35ab0217c117a027f2b024b80f71cb9fdc2f7cb7bacba6f2` | author account |
| E-body | `$TMPDIR/…` | sha256 `60415a8c63c369fad6cb98d0c8d94bc437642329eece421d4bb5564c6d08d405` | author account |
| E-comments | `$TMPDIR/…` | sha256 `0be1de1039783cb88a700671a6d06bbcb5c20edf05eab3122e2ec7c9e3e07add` | comments as evidence |
| E-finding | `$TMPDIR/…` | sha256 `bb220e645ea80770d4986f1654fdcb60a748d88dadcba6a7705a48472b8df187` | original finding |
| E-diff | `$TMPDIR/…` | sha256 `fdc4c01551687e8130e7d26b73219b057f3dc2f18aa1ae357723050b05c69d51` | matches sealed diff stat |
| E-commits | `$TMPDIR/…` | sha256 `036391b04e8b482d029a0fe3ebccd57e1d3e5594dbaa3f09b2be10755215ed4b` | two commits |
| E-agents-snap | `$TMPDIR/…` | sha256 `8317b754df7fd6262ac1a405b33707c50352bc47d08708d7e912d1e308c98332` | equals sealed `AGENTS.md` |
| E-wf-snap | `$TMPDIR/…` | sha256 `10648a204b538030407a7679340caadb8695a5cf8af35160092fa61d7e18461a` | equals sealed workflow |
| E-test-snap | `$TMPDIR/…` | sha256 `51191a74f2043db867e8bfcf8d2a2d8166fecaacb32d876bee25ee769e721141` | equals sealed test |

Sealed repository citations use blob IDs at head `76e5d1f225f0d9edd623205c69a1d2e9f92f3177`:

- `repo:.github/workflows/release-parley-vous.yml@04f516247dea1a09f12c78e04bfad2ca57ca8675`
- `repo:scripts/release.test.ts@6c934dfa4c4dff3305be4f259408864d72b6180c`
- `repo:scripts/release-check.test.ts@f60dadd012d25bf75e222c6a59c42fca9d2bc8dd`
- `repo:AGENTS.md@32219b1c2802213a33f2f3300596f0cdf72466df`

Base blobs: `7243fc48b55b0362a180f760a442feb9ad91cd95:.github/workflows/release-parley-vous.yml` = `dde865921fbb2e7f296b411d994ca3ddc0efa621`; `7243fc48b55b0362a180f760a442feb9ad91cd95:scripts/release.test.ts` = `aaf9da191deadf92b3a33c0ff6436de690424d3c`.

**Also inspected in the sealed tree, beyond the diff where the contract required it:** `scripts/release-check.test.ts` RLC-18b; `scripts/release-check.ts` pin findings; `.github/workflows/checks.yml` checks checkout comment; `.github/workflows/release-parley-emit-py.yml` checkout depths; package pins in `packages/parley-vous/src/schemas.ts` and `packages/parley-emit-py/parley_emit.py`; `docs/workflows/release-parley-vous/README.md`; `docs/topics/release/test-plan.md`; `docs/workflows/change-a-message/README.md`. Snapshot comments and the pull request body were read as evidence, not as the verdict.

**Sealed basis observed.** Worktree `$TMPDIR/…` at `76e5d1f225f0d9edd623205c69a1d2e9f92f3177`, clean. Diff against `7243fc48b55b0362a180f760a442feb9ad91cd95` is two files, 37 insertions. `origin/main` at review is recorded as `d5349b9d5e1d354f8a35958bc67d0f75b7cc28ae`. I did not re-fetch GitHub to re-verify that later main or the author's merge-clean claim.

**Execution controls.**

- Isolation: process-level local shell; not a sandbox.
- Read mounts: sealed worktree and case evidence.
- Write mounts: `$TMPDIR/…` only, including scratch clones under `scratch/`.
- Credentials: not inspected. No GitHub write. No tag, release, or package publish.
- Network: `bun install --frozen-lockfile` in the scratch clone used the package registry and installed 11 packages. Later probes stayed local. GitHub was not re-read during this inquiry; snapshot GitHub evidence remains REPORTED.
- Limits: bounded local git clones and focused release tests, plus one full `bun test` on the scratch clone. CPU/memory caps were the host defaults; none were imposed by this inquiry.
- Cleanup: case files left in place. Scratch clones retained.
- Wasm: sealed worktree and scratch clone lacked `packages/parley-vous/core/parley-vous.wasm` and started without `node_modules`. Dependencies were installed only in the Holmes scratch clone.

**Executed probes.** Scripts and outputs live beside this file. Artifact digests are in `outputs/artifact-hashes.json`.

| Probe | Command | cwd | Exit | Artifacts |
| --- | --- | --- | --- | --- |
| YAML parse | `bun $TMPDIR/…` | holmes evidence | 0 | `outputs/probe-yaml-parse.*` |
| Full clone | `git clone --no-hardlinks $TMPDIR/… .../scratch/full` | holmes | 0 | `outputs/clone-full.*`; HEAD `76e5d1f2...`, not shallow |
| Install | `bun install --frozen-lockfile` | `scratch/full` | 0 | `outputs/bun-install.*` |
| Pin ancestry | `probe-pin-ancestry.sh` | holmes | 0 | `outputs/probe-pin-ancestry.*` |
| Focused release tests | `bun test scripts/release.test.ts` | `scratch/full` | 0 | `outputs/release-test.*`; 21 pass |
| Typecheck | `bun run typecheck` | `scratch/full` | 0 | `outputs/typecheck.*` |
| Example check | `bun run check` | `scratch/full` | 0 | `outputs/check.*` |
| generate:check job list | `bun probe-generate-check-jobs.ts` | holmes | 0 | `outputs/probe-generate-check-jobs.*`; seen=5 |
| Mutations | `probe-mutations.sh` | holmes | 0 runner; named tests exit 1 as recorded | `outputs/mut-*`, `outputs/probe-mutations.*` |
| RLC-18b full | `bun test scripts/release-check.test.ts --test-name-pattern "RLC-18b"` | `scratch/full` | 0 | `outputs/rlc-18b-full.*` |
| RLC-18b shallow | same command | `scratch/shallow` | 1 | `outputs/rlc-18b-shallow.*` |
| Full bun test | `bun test` | `scratch/full` | 1 | `outputs/bun-test.*`; 1064 pass, 11 skip, 1068 fail |

The scratch full clone's `origin/main` resolved to `f8fa544c8a8e7eca2f3d21e86fc087c46e3e45d3`, the original checkout HEAD recorded by the front office, not the sealed review `origin/main`. RLC-18b excludes `pin.unreachable`, so that stale remote did not decide the ancestry assertion. It does limit any claim about the development-phase baseline on that clone.

## Claims

### H-C-1

- **Proposition.** At the sealed head, the TypeScript release workflow `sanity` job checks out with `actions/checkout@v4` and `fetch-depth: 0`, and runs the step `bun test`.
- **Asserting source.** Pull request body; workflow file; new fixture.
- **Assessment.** SUPPORTED
- **Basis.** SOURCE, EXECUTED
- **Evidence.** `repo:.github/workflows/release-parley-vous.yml#L76-L86@76e5d1f225f0d9edd623205c69a1d2e9f92f3177` and `#L149`; `outputs/probe-yaml-parse.stdout` records `sanity.checkout.fetch-depth= 0` as a number and `sanity.runs.bun.test.exact= true`.
- **Reasoning.** Bun's YAML parse of the sealed file shows the checkout `with.fetch-depth` is the number 0, and one sanity step's `run` is exactly `bun test`.
- **Limits.** This is the workflow text and parser view. It is not an execution of GitHub's checkout action.

### H-C-2

- **Proposition.** The sealed base `7243fc48b55b0362a180f760a442feb9ad91cd95` already configured that same sanity checkout with `fetch-depth: 0`. The pull request adds a two-line comment on that checkout and does not change the depth.
- **Asserting source.** Pull request body: "The sanity checkout on `origin/main` already sets `fetch-depth: 0`."
- **Assessment.** SUPPORTED
- **Basis.** SOURCE
- **Evidence.** Base workflow blob `dde865921fbb2e7f296b411d994ca3ddc0efa621` sanity checkout has `fetch-depth: 0`. Diff adds only the comment at current lines 82-83. `git log` shows `662be0bb` added `fetch-depth: 0` on the then-sanity checkout.
- **Reasoning.** The product checkout setting the original finding asked for is already on the base. This change documents and witnesses it.
- **Limits.** I did not reconstruct the Actions runner checkout that existed on 2026-12-02.

### H-C-3

- **Proposition.** `bun test` includes `scripts/release-check.test.ts` case RLC-18b, which requires each package pin to name an existing commit whose bytes match the copy, and requires `git merge-base --is-ancestor <pin> HEAD` to exit 0. `pin.unreachable` is excluded from the blocker filter; a missing pin commit is `pin.commit_missing` and is not excluded.
- **Asserting source.** New fixture comment; issue 470 citing RLC-18b; RLC-18b source.
- **Assessment.** SUPPORTED
- **Basis.** SOURCE, EXECUTED
- **Evidence.** `repo:scripts/release-check.test.ts#L1195-L1201@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`; `repo:scripts/release-check.ts#L754-L757@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`. Full-clone RLC-18b passed. Shallow-clone RLC-18b failed on `pin.commit_missing`.
- **Reasoning.** The sanity job's `bun test` is the repository gate. RLC-18b is the pin check that needs history. On this tree the pins are not HEAD, so a depth-1 clone fails RLC-18b because the pin object is absent, before the ancestry command is reached.
- **Limits.** I ran RLC-18b by name, and it also passed inside the full `bun test` log. I did not run the GitHub Actions sanity job.

### H-C-4

- **Proposition.** Both packages pin commit `83dd6931ec980e295221e7a9dbbb89fb708fa0bf`. That commit is an ancestor of the sealed head and is 57 commits behind it.
- **Asserting source.** Holmes inspection of the sealed tree; needed to know whether a depth-1 checkout of this head still contains the pin.
- **Assessment.** SUPPORTED
- **Basis.** SOURCE, EXECUTED
- **Evidence.** Pin fields in both package sources. `git merge-base --is-ancestor` of that pin against sealed HEAD exited 0. `git rev-list --count 83dd6931..HEAD` printed 57.
- **Reasoning.** A depth-1 clone of this head contains one commit, so it cannot contain that pin.
- **Limits.** Later heads could pin a commit equal to HEAD; this claim is about the sealed head only.

### H-C-5

- **Proposition.** A depth-1 clone of the sealed head does not contain pin `83dd6931ec980e295221e7a9dbbb89fb708fa0bf`. `git merge-base --is-ancestor` of that pin exits 128. RLC-18b fails with `pin.commit_missing`. A full clone of the same head contains the pin, ancestry exits 0, and RLC-18b passes.
- **Asserting source.** Issue 470 observed behavior; original finding that a shallow sanity checkout would fail the ancestry check.
- **Assessment.** SUPPORTED
- **Basis.** EXECUTED
- **Evidence.** `outputs/probe-pin-ancestry.stdout`: `shallow_commit_count=1`, `shallow_pin_object=absent`, `shallow_is_ancestor_exit=128`, `full_pin_object=present`, `full_is_ancestor_exit=0`. `outputs/rlc-18b-full.exit` is 0. `outputs/rlc-18b-shallow.stderr` shows `@flyingrobots/parley-emit-py pin 83dd6931...` received `pin.commit_missing`.
- **Reasoning.** The reported failure is reproducible on this repository's actual pins with a local depth-1 clone, which is the usual analogue of `actions/checkout` default depth 1. Full history distinguishes the other outcome.
- **Limits.** Local `git clone --depth 1 file://...` is not GitHub `actions/checkout@v4`. The shallow RLC-18b clone also lacked `origin/main`. The first RLC-18b assertion failed on the missing pin, which is sufficient to show `bun test` fails on that clone. I did not run the rest of `bun test` on the shallow clone.

### H-C-6

- **Proposition.** The new test `the TypeScript release sanity job checks out the history the pin ancestry check needs` asserts that the sanity job exists, that it runs `bun test`, and that its checkout `fetch-depth` is 0. It then builds a two-commit toy repository and asserts that a depth-1 clone cannot answer `merge-base --is-ancestor` for the parent, while a full clone can.
- **Asserting source.** Pull request diff; `scripts/release.test.ts`.
- **Assessment.** SUPPORTED
- **Basis.** SOURCE
- **Evidence.** `repo:scripts/release.test.ts#L346-L378@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`.
- **Reasoning.** The YAML assertions and the toy Git experiment are sequential in one test. The Git experiment does not read the workflow file, the package pins, or RLC-18b.
- **Limits.** None for the source reading of what the test does.

### H-C-7

- **Proposition.** On a full-history scratch clone of the sealed head, `bun test scripts/release.test.ts` passed 21 tests, including the new test.
- **Asserting source.** Pull request body and author comments.
- **Assessment.** SUPPORTED
- **Basis.** EXECUTED
- **Evidence.** `outputs/release-test.stderr`: 21 pass, 0 fail; the new test passed in 182.55 ms. The same test also passed inside the full `bun test` log.
- **Reasoning.** The author's count matches this execution.
- **Limits.** This run used the Holmes scratch clone, not GitHub Actions.

### H-C-8

- **Proposition.** Removing the sanity `fetch-depth` in a disposable copy fails the new test with `Expected: 0`, `Received: undefined`, and the message `sanity checks out a clone with no pin history`. Setting sanity `fetch-depth` to 1 fails with `Received: 1`.
- **Asserting source.** Pull request body mutation claim.
- **Assessment.** SUPPORTED
- **Basis.** EXECUTED
- **Evidence.** `outputs/mut-omit-pin-test.stderr`; `outputs/mut-depth1-pin-test.stderr`. Mutation workflows sha256 `6babf6865a00087e3d576ad6eb259dbe16ac2e05de3c186b7a1c4f6d70d0970e` and `c5aff85aee0dd786b1a948513163fedad0a28b116d7d2d76211657cf6395fef3`. Gate and dry-run `fetch-depth: 0` remained in the omit copy.
- **Reasoning.** The author's omit-depth witness matches. The omit-depth failure occurred after 3 expects, in 0.74 ms, so the toy Git experiment did not run.
- **Limits.** These mutations were performed in Holmes scratch copies, not by the author. They calibrate the YAML assertion, not a GitHub checkout.

### H-C-9

- **Proposition.** The existing test `every job that runs generate:check checks out the full history...` already requires the TypeScript sanity job to set `fetch-depth: 0`, because that job runs `bun run generate:check`. Omitting sanity `fetch-depth` also fails that older test with `release-parley-vous.yml: sanity runs generate:check on a clone with no merge base`.
- **Asserting source.** Holmes inspection; the older test's count `1 + 2 * RELEASES.length`.
- **Assessment.** SUPPORTED
- **Basis.** SOURCE, EXECUTED
- **Evidence.** Sanity step `run: bun run generate:check` at workflow line 154. `outputs/probe-generate-check-jobs.stdout` lists sanity among five matching jobs. `outputs/mut-omit-generate-history.stderr`. The older test passed on the unmutated scratch clone.
- **Reasoning.** The TypeScript gate job does not run `generate:check`; sanity does. The older fixture already locked sanity full history for the generator check. The new fixture adds a pin-ancestry name, a `bun test` assertion, and the toy Git pair. It is not the first lock on the YAML key.
- **Limits.** The older test's comment still says "the gate's job and the dry run". That comment is pre-existing and outside issue 470 except as context for what already held the checkout depth.

### H-C-10

- **Proposition.** A depth-1 clone of a two-commit toy repository cannot answer `git merge-base --is-ancestor` for the parent commit; a full clone can. On this machine the depth-1 answer exited 128, and the full clone exited 0.
- **Asserting source.** Pull request body; the new test's Git half.
- **Assessment.** SUPPORTED
- **Basis.** EXECUTED
- **Evidence.** `outputs/probe-pin-ancestry.stdout`: `toy_shallow_is_ancestor_exit=128`, `toy_deep_is_ancestor_exit=0`. The new test asserts `.not.toBe(0)` for the shallow status, so 128 satisfies it.
- **Reasoning.** The toy Git property holds locally. Exit 128 is a missing object, which is one way a shallow clone fails to answer ancestry.
- **Limits.** This experiment does not use the release workflow or the package pins.

### H-C-11

- **Proposition.** The new fixture observes the configured checkout's resulting Git history, the package pin objects, or RLC-18b.
- **Asserting source.** Issue 470 acceptance: a fixture or staging run "proves the configured checkout provides the history needed for pin ancestry checks." Issue risk: require a witness that distinguishes the expected outcome. Test name: "checks out the history the pin ancestry check needs".
- **Assessment.** REFUTED
- **Basis.** SOURCE, EXECUTED
- **Evidence.** H-C-6; mutation failure before the Git half (H-C-8); RLC-18b lives in another file and is not invoked by the new test.
- **Reasoning.** The fixture reads YAML and then runs an independent toy clone. A workflow whose YAML said `fetch-depth: 0` would pass the new test even if the later checkout did not actually contain the pins. The toy Git half would still pass in that case, because it does not use the workflow.
- **Limits.** This refutes observation by the fixture. It does not refute that `fetch-depth: 0` is the repository's established YAML control for full history, nor that this inquiry separately observed pin presence on a full clone and absence on a depth-1 clone.

### H-C-12

- **Proposition.** Issue 470 acceptance is met at this head by a release-workflow fixture that proves the configured checkout provides the history needed for pin ancestry checks.
- **Asserting source.** Issue 470 acceptance; pull request body.
- **Assessment.** UNRESOLVED
- **Basis.** SOURCE, EXECUTED, INFERENCE
- **Evidence.** H-C-1, H-C-5, H-C-8, H-C-11. No recorded staging run of the tag-triggered sanity job is in the change. REL-8's own comment in `scripts/release.test.ts` says a workflow cannot be run from a pull request, so shape is what those tests hold.
- **Reasoning.** The change supplies a fixture that holds the YAML depth the original finding named, and that fixture fails when the depth is omitted. This inquiry separately showed that a depth-1 clone of this head fails RLC-18b and a full clone passes it. The fixture itself does not observe provided history. Whether YAML `fetch-depth: 0` plus an uncoupled Git demonstration is the proof the acceptance sentence requires is the remaining decision question. I do not issue that decision.
- **Limits.** GitHub `actions/checkout@v4` documentation was not fetched in this inquiry. The original finding's statement that omitted `fetch-depth` means one commit is REPORTED from `pr-254-finding.json`.

### H-C-13

- **Proposition.** CI on `76e5d1f225f0d9edd623205c69a1d2e9f92f3177` passed, with gh-wait observing 12 checks, pending 0, exit 0.
- **Asserting source.** Pull request body and author comment.
- **Assessment.** UNRESOLVED
- **Basis.** REPORTED
- **Evidence.** `$TMPDIR/…`; comment `7867637907` in `pr-680-comments.json`.
- **Reasoning.** The author's CI observation is recorded in the snapshots. This inquiry did not re-query GitHub checks.
- **Limits.** A reported check run is not an execution in this case.

### H-C-18

- **Proposition.** On a scratch clone of the sealed head, `bun run typecheck` and `bun run check` both exited 0.
- **Asserting source.** Author comment `7867462499`.
- **Assessment.** SUPPORTED
- **Basis.** EXECUTED
- **Evidence.** `outputs/typecheck.exit` 0. `outputs/check.exit` 0 with summary `"passed":true`.
- **Reasoning.** Both commands completed successfully on the Holmes scratch clone.
- **Limits.** Local success does not reproduce the author's CI observation.

### H-C-14

- **Proposition.** The change does not alter protocol schemas, libraries, or generated message types. Tooling comments and a workflow fixture do not redefine the protocol.
- **Asserting source.** AGENTS.md; case acceptance criteria.
- **Assessment.** SUPPORTED
- **Basis.** SOURCE
- **Evidence.** Diff stat: only `.github/workflows/release-parley-vous.yml` and `scripts/release.test.ts`.
- **Reasoning.** No `spec/`, `schemas/`, or package implementation files changed.
- **Limits.** None material.

### H-C-15

- **Proposition.** Full `bun test` on the scratch clone of the sealed head exited 0.
- **Asserting source.** AGENTS.md names `bun test` as the TypeScript and Python suite gate. Author comments claim focused tests, not a local full-suite transcript in the snapshots I treated as required.
- **Assessment.** REFUTED for this scratch execution. The inspected failures were reader, writer, pack, or doctor failures caused by the missing `packages/parley-vous/core/parley-vous.wasm`, which the case excludes as a defect of this change.
- **Basis.** EXECUTED
- **Evidence.** `outputs/bun-test.exit` is 1. Summary: 1064 pass, 11 skip, 1068 fail. `scripts/release.test.ts` had no failures. RLC-18b passed in that run. Inspected failures cited `The bundled module is missing or unreadable`, missing staged `parley-vous.wasm`, or `pack-core` failing while compiling the Wasm core. Unique fail titles: 608 `PE-` and 287 `RD-`; remaining titles were reader, writer, Wasm, doctor, RLC-21 pack, or CONS-1 smoke-read failures.
- **Reasoning.** The suite did not pass in this fresh clone. The inspected cause is the missing module named in the case exclusion, not the two-file diff.
- **Limits.** I classified unique fail titles and sampled failure text. I did not rebuild the Wasm module and re-run the suite. A rebuilt-module run remains undone.

### H-C-16

- **Proposition.** No red commit was pushed because the new test already passed on the starting commit, where sanity `fetch-depth` was already 0.
- **Asserting source.** Pull request body; commit `76e5d1f2` message.
- **Assessment.** SUPPORTED
- **Basis.** SOURCE, INFERENCE
- **Evidence.** Base workflow already had `fetch-depth: 0`. Start commit `a0f6dec3` has an empty file diff. Head commit adds the fixture.
- **Reasoning.** A test that asserts the already-present YAML key would pass before the fixture commit. That is consistent with the author's account. I did not check out the start commit and run the later test there, because the test did not exist on that commit.
- **Limits.** Historical red/green of the author's local mutation is REPORTED except for my own mutation replay.

### H-C-17

- **Proposition.** The pull request still merges cleanly with current `origin/main` `d5349b9d5e1d354f8a35958bc67d0f75b7cc28ae`.
- **Asserting source.** Pull request body.
- **Assessment.** UNRESOLVED
- **Basis.** REPORTED
- **Evidence.** Snapshot body only.
- **Reasoning.** I did not merge-tree against that later main. The sealed merge-base with the recorded PR base is the base itself.
- **Limits.** Not decision-critical for issue 470's fixture question, but the author's merge claim was not re-executed.

## Findings

Zero confirmed product findings.

The acceptance question in H-C-12 remains unresolved for the front office. The fixture's failure to observe checkout history is recorded as H-C-11, not as a separate defect finding: the repository's release-workflow tests hold shape, the issue allows a fixture, and the YAML assertion is a distinguishing witness for the omitted-depth configuration. Whether that meets the acceptance sentence is adjudication, not a Holmes repair order.

No H-F-n is raised.

## Attempts recorded under the stateful review reference

These are inquiry attempts, not probe dispositions.

### H-A-1 Polling or retry loops

- **Outcome.** NOT_ATTEMPTED
- **Limits.** INAPPLICABLE: the change adds no poll, retry, clock, or collector loop.

### H-A-2 Saved positive evidence

- **Outcome.** NOT_ATTEMPTED
- **Limits.** INAPPLICABLE: no saved receipt, revocation, or generation invalidation.

### H-A-3 Identity, switch, or readiness: pin ancestry

- **Hypothesis.** A depth-1 checkout of the sealed head cannot satisfy the canonical pin reader RLC-18b; a full checkout can.
- **Attacked contract.** RLC-18b; issue 470.
- **Method.** Canonical reader `scripts/release-check.test.ts` RLC-18b on a full clone and a depth-1 clone of the sealed head. Also `git merge-base --is-ancestor` for pin `83dd6931ec980e295221e7a9dbbb89fb708fa0bf`.
- **Outcome.** NOT_REPRODUCED of any mismatch with the contract: the full clone passed RLC-18b and the shallow clone failed with `pin.commit_missing`. Exercised sequence: full clone RLC-18b, then depth-1 clone RLC-18b, plus `merge-base --is-ancestor` on both. Asserted property: RLC-18b succeeds only when the pin commit is present and ancestral. Executable witness: `bun test scripts/release-check.test.ts --test-name-pattern "RLC-18b"` in each clone. Untested boundary: GitHub Actions checkout of a tag.
- **Finding IDs.** none
- **Artifacts.** `outputs/rlc-18b-full.*`, `outputs/rlc-18b-shallow.*`, `outputs/probe-pin-ancestry.*`
- **Limits.** Local clones, not Actions checkout. The new fixture is a second predicate over YAML `fetch-depth` and does not call RLC-18b. An incomplete read of the pin was a missing object, not a verified match.

### H-A-4 CLI and recovery commands

- **Outcome.** NOT_ATTEMPTED
- **Limits.** INAPPLICABLE: no CLI or recovery-command change.

### H-A-5 Repository conventions

- **Hypothesis.** The change remains inside AGENTS.md gates that it can affect: focused `bun test` file, `bun run check`, `bun run typecheck`.
- **Method.** Ran those commands on the scratch clone. Attempted full `bun test`.
- **Outcome.** Focused release tests, check, and typecheck passed. Full `bun test` exited 1 with missing-Wasm failures excluded by the case header.
- **Artifacts.** `outputs/release-test.*`, `outputs/check.*`, `outputs/typecheck.*`, `outputs/bun-test.*`
- **Limits.** Native reviewer providers on the pull request were not re-run. Snapshot comments show CodeRabbit rate-limited and Codex review failed for usage limits. Those are REPORTED provider outcomes, not a repository-native `bun test` result.

### H-A-6 Fixture mutation: omit sanity fetch-depth

- **Hypothesis.** The new test fails if sanity `fetch-depth` is omitted.
- **Method.** Disposable clone; omit only the sanity checkout `with` block; run the named test.
- **Outcome.** Failed as expected. See H-C-8.
- **Limits.** Mutation calibration of the YAML assertion. The Git half did not run.

### H-A-7 Fixture mutation: sanity fetch-depth 1

- **Hypothesis.** The new test fails if sanity `fetch-depth` is 1.
- **Method.** Disposable clone; set sanity `fetch-depth: 1`; run the named test.
- **Outcome.** Failed with `Received: 1`.
- **Limits.** Same as H-A-6.

## Coverage matrix (stateful rows)

| Row | Status | Attempts | Asserted property | Reference | Outcome | Material untested cases |
| --- | --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | H-A-1 | none | change has no loop | N/A | none |
| Saved positive evidence | INAPPLICABLE | H-A-2 | none | no saved receipt | N/A | none |
| Identity, switch, or readiness | EXERCISED | H-A-3 | RLC-18b passes only when the pin commit is present and ancestral | `outputs/rlc-18b-full.*`, `outputs/rlc-18b-shallow.*` | full pass; shallow `pin.commit_missing` | GitHub Actions checkout of a real tag; pin equal to HEAD |
| CLI and recovery commands | INAPPLICABLE | H-A-4 | none | no CLI change | N/A | none |
| Repository conventions | EXERCISED | H-A-5 | focused release tests, check, and typecheck pass | `outputs/release-test.*`, `outputs/check.*`, `outputs/typecheck.*` | those three passed; full `bun test` failed for missing Wasm | full suite with Wasm module present |

## Coverage limits

- GitHub Actions `actions/checkout@v4` was not executed. Local depth-1 and full clones are analogues.
- No tag was pushed. The TypeScript release sanity job was not run on a runner. Issue 470 allows a fixture or a recorded staging run; no staging run is in this change.
- The new fixture was not shown to fail when YAML `fetch-depth` is 0 but the checkout is otherwise truncated.
- Author CI, gh-wait counts, and merge-clean with later `origin/main` were not re-read from GitHub in this inquiry.
- Full `bun test` was not repeated after building `packages/parley-vous/core/parley-vous.wasm`.
- Scratch clone `origin/main` was the original checkout HEAD, not review `origin/main`.
- `docs/topics/release/test-plan.md` was not updated for the new test. The older generate:check history test is also absent from that table. I do not treat that omission as a material contract break for issue 470.
- Python release workflow has no `bun test` sanity job; issue 470 is the TypeScript release pin check. I did not expand scope to Python.
- I did not inspect credentials, sibling testimony, or `$TMPDIR/…`.

## Next checks

1. Front office: decide whether a YAML `fetch-depth: 0` fixture, whose omit-depth mutation fails, satisfies issue 470's "proves the configured checkout provides the history", given H-C-11 and H-C-5.
2. Optional stronger witness: run RLC-18b, or `bun test`, in a checkout produced with the same depth the workflow requests. A local full clone already did the first half of that here.
3. Optional: rebuild the Wasm module in a case-owned tree and re-run full `bun test` if the decision requires the whole AGENTS.md suite on this head.
4. Optional: re-read GitHub checks for `76e5d1f225f0d9edd623205c69a1d2e9f92f3177` if the author's CI claim is needed as more than REPORTED evidence.

The fixture's count of 21 is correct. The inference that the fixture itself opened the configured clone has taken a liberty.
