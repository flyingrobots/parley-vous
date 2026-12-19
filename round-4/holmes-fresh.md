# Holmes inquiry — PR 664, round 4

The page now names the `inv` it supplies. The remaining questions are whether that name matches the receipts, and whether the discovery exceptions the page lists are the exceptions the writer actually takes.

## Case header

| Field | Value |
| --- | --- |
| Case ID | `pr-664-r4-fresh-94338ef9` |
| Timestamp | 2026-12-19T00:53:39-08:00 |
| Phase | initial-inquiry |
| Role | Holmes |
| Plain voice | false |
| Target | flyingrobots/parley-vous pull request 664, sealed head `94338ef983c479c304643a978d9345187210e247` |
| Requested decision | Whether that head is ready to merge into main for issue 217, after rechecking prior findings. Holmes does not issue the decision. |
| Review series / round | `github:flyingrobots/parley-vous/pull/664` / 4 |
| Prior case | `pr-664-r3-074d2cec` at `074d2cec515db44add2aae53e4872553f93bcc68` |
| Review basis | `DELTA_ANCESTOR` from `074d2cec515db44add2aae53e4872553f93bcc68` to `94338ef983c479c304643a978d9345187210e247` |
| Base / merge-base recorded in the packet | base `0507d440ae680ef42aba9169544f0288f15a2a97`; GitHub `baseRefOid` and merge-base `b750163d0d185560352795f8d2fdf2c2d7791e2d` |
| Audiences | repository maintainers deciding merge; consumers of `examples/hello/typescript/README.md`; operators of `hello-typescript greet`; readers of a rejected greet's streams and receipts |
| Sealed worktree | `$TMPDIR/…` at the sealed head; porcelain empty at start and end |
| Dirty / untracked | NONE observed |
| Write directory | `$TMPDIR/…` |
| Scope | delta hunks and the contracts, callers and tests they touch; issue 217 acceptance; spec 2.2, 3.2 and 5 as claimed; independent recheck of prior findings F-1 through F-8 |
| Exclusions | no writes to the sealed worktree or `$TMPDIR/…`; no sibling investigator papers; no front-office diagnosis; unchanged PR files outside the delta and its contracts are not fully re-audited |
| Budget | focused round 4: delta, prior findings, focused example test, `bun run check`, `bun run typecheck`, bounded CLI probes |
| Author overlap | NONE |
| Actual separation | Holmes wrote only under the assigned directory. Sibling investigator directories and front-office papers were not read as testimony. |

## Reading and execution basis

Read: the Holmes packet, including shared rules, records, the Holmes brief and the stateful-code-review reference; snapshots `delta.diff`, `delta.stat`, `delta.commits`, `pr-664.json`, `issue-217.json`, `prior-findings-to-recheck.md`, identities, seal time and source copies; sealed candidate files named below; spec 2.2, 3.2, 4.2 and 5; package `inv` derivation; writer discovery and `resolved` skip on discovery; local review instructions in `Agents.md` and the companion standards that apply to tests, TypeScript, documentation and Markdown.

Already known from workspace memory, checked against live bytes before use: protocol-first layout; `bun run check` is the example checker. Memory was not used as evidence of this head.

Executed in this case, with artifacts under `evidence/`: scratch extract of the sealed head; `bun install --frozen-lockfile`; staging of the pin-matching Wasm; `bun test scripts/hello-typescript.test.ts`; `bun run check`; `bun run typecheck`; packed CLI matrix; independent `inv` recomputation; SDL/JSON Schema comparison; documentation and schema mutation calibrations; red documentation assertion against the ancestor README.

Not executed: full `bun test`; README Listing 1 `prepack` path; Node 22 packed-writer job; live npm registry 404; local Wasm rebuild.

GitHub issue, PR body and review comments were treated as data. Live `gh pr view` matched the snapshot body SHA-256 `4adcbe2e77abdeeb9a0183341c3951d023874bec3403f5ed75c9075320423bbd`.

### Execution controls

Scratch copies and probes ran under the assigned write directory. Isolation was directory isolation, not a sandbox. Network was used for `bun install`, GitHub metadata, CI logs and Wasm artifact download. Credentials were not inspected. `HOME`/`XDG_*`/`GH_CONFIG_DIR` were set to the login profile for `gh`. Rust was not compiled. Process probes were bounded by command timeout. The sealed worktree and `$TMPDIR/…` were not modified. Scratch mutations were restored and hash-checked against the sealed files.

## Evidence manifest

Repository identity: `flyingrobots/parley-vous`. Sealed HEAD `94338ef983c479c304643a978d9345187210e247`. Snapshot copies of the example README, test, CHANGELOG, `index.ts`, `package.json`, SDL, JSON Schema and `tsconfig.json` matched the sealed files.

| ID | Locator | Saved path | Digest / object | Bytes |
| --- | --- | --- | --- | --- |
| E-H-1 | sealed README | `subject/examples/hello/typescript/README.md` | blob `ce25cc7e312228f074ebafc6d1f75cb1235301a0`; SHA-256 `1f726b4e5c4709ff02eb7a10178b02b009a42dcb82290999df1f64096ecccf6a` | 7486 |
| E-H-2 | sealed test | `subject/scripts/hello-typescript.test.ts` | blob `4d6812ca2b60265b6623d483823a3d0b69eef5df`; SHA-256 `728759fe07072997586c98dd21286e77cc4ad95c4ca88de79c75987df6531562` | 13038 |
| E-H-3 | sealed CHANGELOG | `subject/CHANGELOG.md` | blob `52a31b3b2e67f5ac630bd3ee4530a71750e27271`; SHA-256 `4fd8c9e337407b101d56a1ac15b2917ddc2d8fd12c225491dd2eaa5bb73c026a` | 234588 |
| E-H-4 | sealed `index.ts` | `subject/examples/hello/typescript/src/index.ts` | blob `26f4da9551d0157544a2ddbbb8a136553d1fcb57`; SHA-256 `98d9f909d6f98353168092693d369d564f350b655c30e977824250ddf469257f` | 2980 |
| E-H-5 | spec v0.3 | `subject/spec/parley-vous-v0.3.md` | blob `a9ac831a9ae58556018c8062dd0b73b75208680f`; SHA-256 `afcd2af8c0b055fd68ea862f5b2a7e03dd70ac6ed4011dac4cdd6cb5f5d0e625` | 103072 |
| E-H-6 | package README | `subject/packages/parley-vous/README.md` | blob `cf297257275855203ffcb2bf17d48b80ac7a068d`; SHA-256 `cf0ff1acee150ec7390bae897d09cabf6f1ad1efd3a25474fac41e391351e2ca` | 137426 |
| E-H-7 | delta | `snapshots/delta.diff` | SHA-256 `94773d25a6e791ba68168a2e105abc5f7e4725150acb7341d71319b2467e18b3` | 7423 |
| E-H-8 | PR snapshot | `snapshots/pr-664.json` | SHA-256 `a0559fdff11224a5208586d4618cf9f00b72088e17a8d88b384e0c03f6d6b890` | 1688 |
| E-H-9 | issue snapshot | `snapshots/issue-217.json` | SHA-256 `0000dc8413e517f1f1e874aa01c08e3c3ebd5d3ad4e75b72b19ad5bac30b37be` | 1313 |
| E-H-10 | prior findings list | `snapshots/prior-findings-to-recheck.md` | SHA-256 `c692be2bc373e4ebfaf001f7597cfaaf7fb527b56f55a721efc3be55622152fe` | 1700 |
| E-H-11 | pin-matching Wasm from merge-base checks run `50459019227` | `evidence/wasm-pin-b750163/parley_vous_wasm.wasm` | SHA-256 `80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4` | 2176110 |
| E-H-12 | Wasm from PR checks run `50465593854` | `evidence/wasm-download/parley_vous_wasm.wasm` | SHA-256 `f71a4ccea7f717cb7b9f0761bfb44b5b7b02caaac12c43b87c00cde9f0508758` | 2180070 |
| E-H-13 | focused test | `evidence/hello-test.stderr` | SHA-256 `a24d09bd90833949063d0f76cad2c104accb82a26b619252c29e4bbc9e1a4d8e` | 446 |
| E-H-14 | CLI matrix | `evidence/cli-probe/matrix.json` | SHA-256 `b93505f051955158480455ca2bfe15c35ab228efa7e392694d64f21a6ce534e2` | 14183 |
| E-H-15 | example checker summary | `evidence/check.stdout` | SHA-256 `a85f97cb8bfaa8171b58099afe082a4923444921ff825619830ce233121b80bd` | 34512 |
| E-H-16 | SDL/schema comparison | `evidence/sdl-schema-compare.json` | SHA-256 `ac1afd35bc95fd806ec44a897b5402fbc3b6de5283bc2d7820ab5e70ca16680c` | 1830 |
| E-H-17 | live PR JSON | `evidence/ci/pr-664-live.json` | SHA-256 `cdccdb2c8a150502f8a27f838cec5e7c07273a94a81c4631a936733e5407a8ba` | 5529 |

Runtime: Darwin 25.6.0 arm64; Bun 1.4.5. Scratch repo: `scratch/repo`, extracted by `git archive` of the sealed head. The sealed tree has no `.git` in the scratch extract. `packages/parley-vous/core/parley-vous.wasm` is gitignored and was absent until staged.

## Handling events

1. A bounded Wasm search walked the case directory and observed a pin-matching module under `front/scratch`. That path was not read as diagnosis and was not used. The module used for probes was downloaded from checks run `50459019227` for merge-base `b750163d0d185560352795f8d2fdf2c2d7791e2d`.
2. `git fetch --dry-run` was run once against the sealed worktree while checking whether merge commit `96fa7a3` was present. HEAD remained `94338ef983c479c304643a978d9345187210e247` and porcelain remained empty.

## What the delta changed

From `snapshots/delta.stat` and `snapshots/delta.diff`: three files, 27 insertions, 5 deletions.

- `CHANGELOG.md` Unreleased example entry now says a rejected `greet` exits 3 unless `--help` or `--schema` is present, and that the example page documents `inv` derivation and that the tool has no declared inputs.
- `examples/hello/typescript/README.md` adds the discovery exception, an Invocation identity section with derivation, scope and three published hashes, renumbers the doctor listing, and names `greet --nope` in the test sentence.
- `scripts/hello-typescript.test.ts` adds four README substring assertions for spec 2.2.

`examples/hello/typescript/src/index.ts` is unchanged in the delta. Its argument check, `resolved` callback and tool identity remain the contracts the new documentation describes.

Delta commits: `c24f9282ff3be4dd7dee84a20f3e71c91bde4d2e` test; `94338ef983c479c304643a978d9345187210e247` docs.

## Claims

### H-C-1 — Issue 217: the example is built, run, and its streams and receipt pass the doctor

- Proposition: At this head, `examples/hello/typescript` can be built and run from a packed `parley-vous` install outside the workspace, and a successful `greet --name world` stdout, stderr and receipt pass `scripts/doctor.ts`.
- Asserting source: issue 217 outcome; acceptance criteria.
- Assessment: SUPPORTED
- Basis: EXECUTED, SOURCE
- Evidence: H-A-1, H-A-3; `repo:scripts/hello-typescript.test.ts#L111-L243@4d6812ca2b60265b6623d483823a3d0b69eef5df`; `evidence/cli-probe/cases/greet-name-world/`
- Reasoning: The maintained test passed. An independent packed probe of the same built `dist/hello.js` produced `run`/`result`/`end`, empty stderr, receipt head `resolved={"command":"greet","target":"world"}`, and doctor `"passed": true`.
- Limits: Bun runtime only. Node 22 packed-writer CI was observed as GitHub status, not re-executed.

### H-C-2 — The maintained test builds and runs the example and the doctor reports conforming

- Proposition: `scripts/hello-typescript.test.ts` builds and runs the example and the doctor reports conforming.
- Asserting source: issue 217 acceptance; PR body.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: H-A-1; `evidence/hello-test.stderr` records 2 pass, 0 fail.
- Reasoning: Both tests passed in the scratch copy after the pin-matching core was staged.
- Limits: This is the focused file, not the whole `bun test` suite.

### H-C-3 — The tool depends on the migrated package from a packed artifact, not a workspace link

- Proposition: The example depends on `parley-vous@0.1.0` installed from its packed tarball, not a workspace link.
- Asserting source: issue 217 acceptance; `package.json`.
- Assessment: SUPPORTED
- Basis: EXECUTED, SOURCE
- Evidence: `repo:examples/hello/typescript/package.json#L12-L14@0254b980087d6afad9417242f085787103ddd12a`; H-A-1 lockfile integrity check; H-A-3 `install-facts.json` (`is_symlink: false`, realpath outside the scratch repo, Wasm SHA-256 equals the head pin).
- Reasoning: Manifest dependency is the version string `0.1.0`. Both the maintained test and the independent probe installed tarballs into a consumer directory outside the repository tree.
- Limits: Unpublished-package `npm install` without tarballs was not retried.

### H-C-4 — CHANGELOG Unreleased documents the example

- Proposition: CHANGELOG under Unreleased documents the hello-world TypeScript example.
- Asserting source: issue 217 definition of done.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:CHANGELOG.md#L10-L12@52a31b3b2e67f5ac630bd3ee4530a71750e27271`
- Reasoning: The Unreleased "Added to examples" entry names the path, issue 217, packed install, doctor, rejection and `inv` documentation.
- Limits: The entry omits `-h`; see H-F-1. Presence of an Unreleased entry is still true.

### H-C-5 — Spec 3.2: the program documents where it checks its arguments

- Proposition: The hello program documents where it checks `greet` arguments.
- Asserting source: spec 3.2 MUST; acceptance criteria.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:spec/parley-vous-v0.3.md#L469-L473@a9ac831a9ae58556018c8062dd0b73b75208680f`; `repo:examples/hello/typescript/README.md#L62-L62@ce25cc7e312228f074ebafc6d1f75cb1235301a0`; `repo:examples/hello/typescript/src/index.ts#L68-L74@26f4da9551d0157544a2ddbbb8a136553d1fcb57`; H-A-3
- Reasoning: Spec 3.2 requires documentation of where arguments are checked, because that decides startup failure versus command error. The example page states the check is before the bootstrap line unless the call is discovery. The source comment says the same. Execution of `greet --nope`, `greet --name` and `greet --name=` produced exit 3, one `startup.failed` line, empty stdout and no receipt.
- Limits: The page names `--help` and `--schema` as the discovery flags and does not name `-h`. That incompleteness is H-F-1. The location of the check is documented.

### H-C-6 — A usage error found before the bootstrap line is a startup failure

- Proposition: An unrecognised argument or `--name` with no target, without a discovery flag, exits 3, writes one `startup.failed` line, writes nothing on stdout, and leaves no receipt.
- Asserting source: spec 3.2; README; CHANGELOG; PR body.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: H-A-3 cases `greet-nope`, `greet-name-missing`, `greet-name-empty`; `evidence/cli-probe/cases/greet-nope/stderr.txt`
- Reasoning: Each of those calls exited 3. `greet --nope` stderr was one `startup.failed` / `startup.arguments_invalid` line with no `inv`. No receipt path existed.
- Limits: The after-bootstrap command-error path is not this tool's path; H-C-7.

### H-C-7 — A usage error found after the bootstrap line would be a command error, exit 2

- Proposition: Spec 3.2 requires a usage error found after the bootstrap line to be a command error, exit 2.
- Asserting source: spec 3.2; acceptance criteria.
- Assessment: SUPPORTED as a spec rule; the example does not take that path for the probed usage errors.
- Basis: SOURCE, EXECUTED
- Evidence: spec 3.2 lines 469-473; H-A-3 rejected cases
- Reasoning: The example checks before the bootstrap line, which the spec prefers. No probed usage error reached a receipt and exit 2.
- Limits: A handler-reported usage error after bootstrap was not injected.

### H-C-8 — Spec 5: the receipt head records the resolved interpretation after defaults

- Proposition: A successful greet receipt head records `resolved` after the default target `world` is applied.
- Asserting source: spec 5; README.
- Assessment: SUPPORTED
- Basis: EXECUTED, SOURCE
- Evidence: `repo:spec/parley-vous-v0.3.md#L868-L870@a9ac831a9ae58556018c8062dd0b73b75208680f`; `repo:examples/hello/typescript/src/index.ts#L71-L74@26f4da9551d0157544a2ddbbb8a136553d1fcb57`; H-A-3 `greet-default` and `greet-name-world`
- Reasoning: Both `greet` and `greet --name world` wrote head `resolved` `{"command":"greet","target":"world"}`. `interpretGreet` applies `DEFAULT_TARGET` before returning.
- Limits: Discovery heads use the writer's discovery `resolved`, not `interpretGreet`; see H-C-12.

### H-C-9 — Spec 2.2: a program that supplies `inv` documents its derivation and its scope

- Proposition: `hello-typescript` supplies `inv` and the consumer page documents the derivation and the scope.
- Asserting source: spec 2.2 MUST; acceptance criteria; README Invocation identity section.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:spec/parley-vous-v0.3.md#L294-L310@a9ac831a9ae58556018c8062dd0b73b75208680f`; `repo:examples/hello/typescript/README.md#L64-L76@ce25cc7e312228f074ebafc6d1f75cb1235301a0`; `repo:packages/parley-vous/README.md#L237-L251@cf297257275855203ffcb2bf17d48b80ac7a068d`; H-A-3; H-A-4
- Reasoning: Spec 2.2 requires a supplier to document derivation and scope. The copied example carries the README, not the package README. The page states SHA-256 over canonical JSON of `{ tool, v, command, resolved, inputs }`, identifies the package derivation, names tool `hello-typescript` version `0.1.0`, states `inputs` is `[]`, and states that run id, receipt path, working directory, session and clock are out of the preimage. Successful receipts carried `inv`. Independent SHA-256 of the documented preimages matched the published hashes and the live heads.
- Limits: The maintained test checks four substrings, not the published hashes (H-F-4). Canonical JSON is described as "keys sorted", matching the package README; the core documents UTF-16 code-unit order. For this tool's ASCII keys the two orders agree.

### H-C-10 — Documented `inv` values match live receipts

- Proposition: The README hashes for default/`--name world` greet, `--help` and `--schema` are the identities those runs write.
- Asserting source: README lines 76.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: H-A-3; H-A-4; `evidence/cwd-probe/summary.json`
- Reasoning: Live heads carried `b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b`, `a902fd00143f7f973a542c9751bb256699e89f8417d5a1e5cbf4af65fffa1aca` and `3a5f4c7d51c921d36c6c26eb433aa9b8fb93761a2055143b93ffba268bbcb354`. Recomputation from each head matched. Two working directories produced the same greet `inv`. `greet --name alice` produced a different identity, `d64cc2934ec4bc96f7f57a552f2aba393bba0c804b1d0c417f17bf362ee6a73e`, also matching recomputation.
- Limits: Session was not varied. The tool declares no secrets.

### H-C-11 — Discovery runs skip the greet argument check

- Proposition: `--help` and `--schema` are read first, so `greet --nope --help` and `greet --nope --schema` exit 0 and write a receipt.
- Asserting source: README line 62.
- Assessment: SUPPORTED for the named flags; incomplete as a full discovery list (H-F-1).
- Basis: EXECUTED, SOURCE
- Evidence: `repo:packages/parley-vous/src/core/writer-session.ts#L105-L109@3c2e89f8c8f42ce2772911f32bde4f9fb642bb2a`; `repo:crates/parley-vous-core/src/write/discovery.rs#L254-L262@e155d8c64cdcdb34a1a79983ec4325f06a886d33`; H-A-3
- Reasoning: `resolveInvocation` returns immediately when discovery is set, so `interpretGreet` is not called. The probed `--help` and `--schema` pairs exited 0, wrote receipts, and used discovery `resolved`. `--schema` won when both flags were present.
- Limits: `-h` has the same effect and is not named on the page.

### H-C-12 — PR 664 description now mentions rejection, exit 3, and `inv`

- Proposition: The current PR body describes packed install, `inv` derivation and scope, and a rejected `greet` exiting 3 unless `--help` or `--schema` is present.
- Asserting source: snapshot and live PR body.
- Assessment: SUPPORTED as a description of those named items; incomplete for `-h` (H-F-1).
- Basis: SOURCE
- Evidence: `snapshots/pr-664.json`; live body SHA-256 match
- Reasoning: The body states the package derivation, tool name and version, no declared inputs, and the discovery exception for `--help` and `--schema`.
- Limits: GitHub text is data, not a contract. CI-green and red/green sentences are separate claims.

### H-C-13 — PR verification: red `c24f9282` failed because the page lacked the preimage line

- Proposition: The documentation assertion failed on the ancestor page because the preimage line was absent.
- Asserting source: PR body.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: H-A-8; `evidence/red-docs.stderr`
- Reasoning: Overlaying the `c24f9282` test onto the `074d2cec` README made the first test fail at `toContain` of the preimage line.
- Limits: The second packed-run test was filtered out of that calibration.

### H-C-14 — PR verification: focused test, example checker, and GitHub checks

- Proposition: At `94338ef9`, the focused test passed, `bun run check` passed with 64 files / 181 examples / 62 ok / 119 skipped / 0 invalid, and CI on that head is green.
- Asserting source: PR body.
- Assessment: SUPPORTED for the local focused test and checker; SUPPORTED as observed GitHub status for the named checks; CI checkout was a merge commit, not the sealed head alone.
- Basis: EXECUTED, REPORTED
- Evidence: H-A-1; H-A-2; `evidence/ci/run-50465593854.json`; cargo job log line `HEAD is now at 96fa7a3 Merge 94338ef983c479c304643a978d9345187210e247 into 0507d440ae680ef42aba9169544f0288f15a2a97`
- Reasoning: Local focused test and checker matched the claimed counts. Live check runs for cargo, checks, generate and the directory/packed-install jobs concluded SUCCESS. The cargo job checked out `refs/remotes/pull/664/merge`.
- Limits: Full local `bun test` was not run. GitHub `baseRefOid` still reports `b750163d...` while current `main` is `0507d440...`. `gh pr view` reported `MERGEABLE` / `CLEAN`.

### H-C-15 — SDL and JSON Schema currently agree

- Proposition: `schema/hello.graphql` and `src/greeting.schema.json` describe the same `hello.greeting@1.0.0` result contract.
- Asserting source: README Files list.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: H-A-5; `evidence/sdl-schema-compare.json`; `repo:examples/hello/typescript/schema/hello.graphql#L26-L34@943da8acc5f1f341d5da271b1a50b6a03893d2c1`; `repo:examples/hello/typescript/src/greeting.schema.json#L1-L24@e617ad444360a1a99b2514b2633446d8142822f4`
- Reasoning: Required field names, openness/`additionalProperties`, `hello.greeting` / `1.0.0`, `event` const, and greeting/target `minLength` 1 agree. `t`/`seq` bounds match the SDL directives.
- Limits: Agreement was inspected, not generated. The first test does not lock constraint agreement (H-F-3).

## Prior findings rechecked

Prior statuses were not treated as established. Each mechanism was rechecked at this head.

| Prior ID | Mechanism rechecked | Current assessment |
| --- | --- | --- |
| F-1 | README told a consumer to install the packed artifact, then printed only build and run commands | Not reproduced. Listing 2 now copies the example, installs both tarballs, then builds. Independent probe installed those tarballs outside the workspace. |
| F-2 | First test checks SDL and JSON Schema by substring and property presence rather than locking agreement | Confirmed as H-F-3. Current files agree (H-C-15). Changing greeting `minLength` from 1 to 0 left the first test passing. |
| F-3 | When `parseTarget` fails, `resolved` still records target `world`, so rejected `greet --nope` shares `inv` with a successful default greet | Not reproduced. `interpretGreet` throws on parse failure. `greet --nope` wrote no receipt and no `inv`. Successful default greet recorded `target: world` and the documented `inv`. |
| F-4 | The example does not document where it checks arguments | Not reproduced as a missing location statement. README and source comment both say the check is before the bootstrap line. Discovery exception is now stated, with the `-h` gap in H-F-1. |
| F-5 | The program supplies `inv` and does not document derivation or scope on the consumer page | Not reproduced. The README Invocation identity section documents derivation and scope. Live receipts matched the published identities. |
| F-6 | README closing sentence said the focused test runs `greet` and `--schema`; the test also runs `greet --nope` | Not reproduced. The closing sentence now names `greet`, `greet --nope` and `--schema`. |
| F-7 | PR description omitted rejection, exit 3, or `inv` | Not reproduced for those named items. The body now mentions them. `-h` remains unnamed (H-F-1). |
| F-8 | README stated without qualification that an unrecognised argument or `--name` with no target exits 3; `--help`, `-h` or `--schema` before `--` make discovery runs | Partially repaired. `--help` and `--schema` are now named. `-h` is still omitted, and `greet --nope -h` exits 0 with a receipt (H-F-1). |

## Findings

### H-F-1 — Discovery documentation names `--help` and `--schema` and omits `-h`

- Related claims/contracts: H-C-5, H-C-11, H-C-12; spec 3.2 documentation of argument checking; README, CHANGELOG, PR body; prior F-8 mechanism
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:examples/hello/typescript/README.md#L62-L62@ce25cc7e312228f074ebafc6d1f75cb1235301a0`; `repo:CHANGELOG.md#L12-L12@52a31b3b2e67f5ac630bd3ee4530a71750e27271`; PR body; `repo:crates/parley-vous-core/src/write/discovery.rs#L213-L262@e155d8c64cdcdb34a1a79983ec4325f06a886d33`; H-A-3 cases `greet-h`, `h-bare`, `greet-nope-h`
- Impact: trigger: a consumer or operator follows the page, CHANGELOG or PR body and treats `-h` as an ordinary argument → audience: consumers of the example page, operators of `greet`, readers of rejected-greet streams → consequence: they expect `greet --nope -h` to exit 3 with one `startup.failed` line and no receipt; the writer instead treats `-h` as help discovery, exits 0, writes help lines and a receipt, and does not check `--nope`. `greet -h` is a successful help run with the help `inv`.
- Severity: LOW. The program's discovery behaviour is the writer's. The documented primary flags work. The defect is an incomplete exception list on the pages that now claim to state that list.
- Prevalence: any invocation that uses `-h` before `--`. Observed on this head.
- Origin: EXPOSED. The writer already accepted `-h`. The delta added an explicit discovery exception list that still omits it.
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED to the example-page, CHANGELOG and PR-body audiences. The core discovery source names `-h`.
- Disposition: FOLLOW_UP
- Decision relevance: Spec 3.2's MUST is that the program document where it checks arguments. That location is now documented. The omitted alias can still mislead a reader of the new exception list. This is not a confirmed violation of the issue 217 doctor/install acceptance items.
- Next check: after any documentation repair, rerun `greet -h` and `greet --nope -h` against the page text.

### H-F-2 — README still says a rejected call does not share the successful greet's `inv`

- Related claims/contracts: H-C-6, H-C-9; README line 62 versus line 76
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:examples/hello/typescript/README.md#L62-L62@ce25cc7e312228f074ebafc6d1f75cb1235301a0`; `repo:examples/hello/typescript/README.md#L76-L76@ce25cc7e312228f074ebafc6d1f75cb1235301a0`; H-A-3 `greet-nope`
- Impact: trigger: a reader takes line 62 as the account of a rejected call's identity → audience: consumers of the example page; readers of a rejected greet's streams → consequence: the sentence speaks of a rejected call's `inv` after the same paragraph has said the call leaves no receipt. Line 76 later says a rejected greet writes no receipt and omits `inv`. The live rejected call omitted `inv`. The leftover sentence is the pre-delta identity claim, now inconsistent with both the streams and the new identity section.
- Severity: LOW. The later section states the executed behaviour. A reader who stops at line 62 can still form a wrong picture of rejection identity.
- Prevalence: every reader of that paragraph.
- Origin: PRE_EXISTING sentence retained through the delta edit of the same paragraph.
- Intentionality: UNKNOWN
- Disclosure: the contradiction is visible on the page; it is not called out as a correction.
- Disposition: FOLLOW_UP
- Decision relevance: spec 2.2 documentation is otherwise present. This leftover sentence does not remove the derivation or scope text.
- Next check: confirm a repaired paragraph no longer attributes an `inv` to a receipt-less rejection.

### H-F-3 — The first maintained test does not lock SDL and JSON Schema agreement

- Related claims/contracts: H-C-15; prior F-2; `scripts/hello-typescript.test.ts` first test
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:scripts/hello-typescript.test.ts#L76-L87@4d6812ca2b60265b6623d483823a3d0b69eef5df`; H-A-5; H-A-9
- Impact: trigger: a later edit changes a JSON Schema constraint while leaving the property name `greeting` in place → audience: maintainers relying on the first test as the SDL/schema lock → consequence: the first test can pass while `src/greeting.schema.json` no longer matches `schema/hello.graphql`. Current files agree. The packed-run test would still emit a schema-valid greeting under the loosened constraint.
- Severity: LOW. No current disagreement was found. The gap is oracle strength, not a present contract break.
- Prevalence: any constraint-only drift in those two files.
- Origin: PRE_EXISTING
- Intentionality: UNKNOWN
- Disclosure: the test name claims the directory "declares" the SDL message, schema and manifest; it does not claim a full lowering check.
- Disposition: FOLLOW_UP
- Decision relevance: issue 217 does not require a lowering lock. Current agreement was checked independently.
- Next check: a constraint mutation such as greeting `minLength` should fail a locking test; it currently does not fail the first test.

### H-F-4 — The new spec 2.2 test does not lock the published `inv` hashes or a live receipt

- Related claims/contracts: H-C-9, H-C-10; `scripts/hello-typescript.test.ts` lines 102-108
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:scripts/hello-typescript.test.ts#L102-L108@4d6812ca2b60265b6623d483823a3d0b69eef5df`; H-A-7
- Impact: trigger: the README keeps `SHA-256`, the preimage sketch, `no declared inputs` and `hello-typescript`, but publishes a wrong hash or omits scope details those four strings do not cover → audience: maintainers treating the new assertions as the spec 2.2 lock → consequence: the first test can pass while the page's published identity is false. Replacing the greet hash with 64 zeros left the first test passing. Deleting the preimage line made it fail, so the new assertion does detect that one absence.
- Severity: LOW. The current page's hashes matched live receipts. The gap is oracle strength.
- Prevalence: documentation drift that preserves the four substrings.
- Origin: INTRODUCED by the delta test.
- Intentionality: UNKNOWN. The test comment states the spec 2.2 documentation duty; the assertions are substring checks.
- Disclosure: UNDISCLOSED as a limitation of the new test.
- Disposition: FOLLOW_UP
- Decision relevance: spec 2.2 requires documentation, which the page now supplies and which execution checked. The weak lock does not by itself falsify that documentation.
- Next check: a maintained assertion that recomputes `inv` from a live receipt head, or that requires the published hashes, would lock H-C-10.

## Attempts

### H-A-1 — Focused example test

- Hypothesis: the maintained test still builds, runs and doctors the packed example at this head.
- Attacked contract: issue 217 acceptance; packed install.
- Method/setup/inputs/oracle/control: scratch extract of the sealed head; staged Wasm `80884d75...`; `bun test scripts/hello-typescript.test.ts` in `scratch/repo`. Oracle: test exit and pass lines.
- Outcome: NOT_REPRODUCED (no failure of the maintained contract)
- Finding IDs: none from this attempt
- Artifacts: `evidence/hello-test.stdout`, `evidence/hello-test.stderr`, `evidence/hello-test.env`
- Command: `bun test scripts/hello-typescript.test.ts`
- cwd: `.../investigators/holmes/scratch/repo`
- Exit: 0
- Limits: directory isolation; Bun only. Sequence exercised: pack, install outside workspace, build, `greet --name world`, doctor, `greet --nope`, `--schema`. Asserted property: the test's own expects. Untested boundary: Node packed writer; README `prepack` listing.

### H-A-2 — Example checker and typecheck

- Hypothesis: repository gates named in the packet pass on the scratch copy.
- Attacked contract: `bun run check`; `bun run typecheck`
- Method: same scratch repo. Commands `bun run check` and `bun run typecheck`.
- Outcome: NOT_REPRODUCED
- Evidence: check summary `files:64, examples:181, ok:62, skipped:119, invalid:0, passed:true`; typecheck exit 0
- Artifacts: `evidence/check.stdout`, `evidence/check.stderr`, `evidence/typecheck.stdout`, `evidence/typecheck.stderr`
- Limits: checker validates labelled examples, not the live CLI. Typecheck does not execute the tool.

### H-A-3 — Packed CLI matrix

- Hypothesis: documented success, rejection, discovery and `inv` claims match a packed build.
- Attacked contract: spec 2.2, 3.2, 5; README invocation and identity sections
- Method/setup/inputs/oracle/control: `evidence/cli-probe.py`; pack with `--ignore-scripts` after staging the pin; install tarballs into `evidence/cli-probe/work/consumer`; `bun run dist/hello.js` with isolated HOME/XDG and `PARLEY_VOUS_HISTORY=off`. Oracle: exit, streams, receipt head, independent `inv` recompute, doctor on receipt-bearing runs.
- Outcome: CONFIRMED_FINDING for H-F-1; otherwise the documented greet, rejection and named discovery claims held
- Finding IDs: H-F-1, H-F-2
- Artifacts: `evidence/cli-probe/`
- Command: `python3 evidence/cli-probe.py`
- cwd: write directory
- Exit: 0
- Limits: Bun only. `--human` / `--dry-run` not probed. Sequence included success, rejection, help, `-h`, schema, combined flags, and `-- --help`. Untested boundary: remote execution; live provider.

### H-A-4 — Independent `inv` recomputation

- Hypothesis: published hashes are SHA-256 of the documented canonical preimages.
- Attacked contract: README identity hashes; package derivation
- Method: Python canonicalisation with sorted keys; compare to README and to live heads
- Outcome: NOT_REPRODUCED
- Artifacts: claim text in this report; matrix `inv_matches_recompute: true` on receipt-bearing cases
- Limits: ASCII keys only. UTF-16 versus code-point order was not distinguished by these keys.

### H-A-5 — SDL / JSON Schema comparison

- Hypothesis: the two example contracts currently agree.
- Attacked contract: README claim that the JSON Schema matches the SDL
- Method: `evidence/sdl-schema-compare.py` against sealed files
- Outcome: NOT_REPRODUCED
- Artifacts: `evidence/sdl-schema-compare.json`
- Limits: inspection, not a Wesley lowering.

### H-A-6 — Pin mismatch of the PR-run Wasm against the sealed head

- Hypothesis: the Wasm artifact from PR checks run `50465593854` matches the sealed head pin.
- Attacked contract: `packages/parley-vous/core/identity.json` pin; pack-core
- Method: download artifact; `bun scripts/pack-core.ts --npm` with `PARLEY_VOUS_WASM_MODULE` set to that file, in the scratch repo of the sealed head
- Outcome: CONFIRMED_FINDING is not raised. The mismatch is explained by CI checking out merge commit `96fa7a3` into current main `0507d440`, whose pin is `f71a4cce...`. Staging that module against the sealed head pin failed as designed.
- Evidence: `evidence/pack-core-ci-wasm.stderr`; identity at `0507d440` versus `94338ef9`
- Limits: this is an examination-setup fact, not a defect in the example delta. Probes used the merge-base pin-matching module.

### H-A-7 — Documentation-test calibration

- Hypothesis: the new substring assertions fail when the preimage line is absent and pass when only a published hash is wrong.
- Attacked contract: spec 2.2 test oracle
- Method: restore-checked mutations in the scratch copy; first test only
- Outcome: CONFIRMED_FINDING H-F-4
- Evidence: red ancestor overlay exit 1; preimage deletion exit 1; hash replacement exit 0
- Artifacts: `evidence/red-docs.*`, `evidence/mut-preimage.*`, `evidence/mut-hash.*`
- Limits: first test only.

### H-A-8 — Red documentation assertion against the ancestor README

- Hypothesis: `c24f9282` fails on the `074d2cec` page.
- Attacked contract: PR red claim
- Method: overlay ancestor README and red test; run first test
- Outcome: NOT_REPRODUCED as a product defect; the red claim held
- Evidence: `evidence/red-docs.stderr`
- Limits: filtered to the first test.

### H-A-9 — Schema agreement oracle calibration

- Hypothesis: the first test locks greeting `minLength`.
- Attacked contract: prior F-2
- Method: change greeting `minLength` from 1 to 0, keep property names; run first test; restore
- Outcome: CONFIRMED_FINDING H-F-3. Mutation exit 0.
- Evidence: `evidence/mut-minlength.stderr`
- Limits: one constraint mutation. Renaming the property `greeting` did fail the presence check.

### H-A-10 — Working-directory invariance of greet `inv`

- Hypothesis: two working directories yield the same greet identity, and `cwd` is absent from `resolved`.
- Attacked contract: README scope sentence; spec 2.2 prohibition on working directory in `inv`
- Method: run packed `greet --name world` in `evidence/cwd-a` and `evidence/cwd-b`
- Outcome: NOT_REPRODUCED
- Evidence: `evidence/cwd-probe/summary.json`
- Asserted property: equal `inv` `b8dd9707...` and no `cwd` in `resolved`
- Untested boundary: session variation

## Stateful coverage matrix

| Row | Status | Attempts | Asserted property | Reference | Outcome | Material untested cases |
| --- | --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | none | the example has no poll or retry loop | `index.ts` | N/A | N/A |
| Saved positive evidence | INAPPLICABLE | none | no saved-receipt reuse path is under change | delta | N/A | N/A |
| Identity, switch, or readiness decisions | EXERCISED | H-A-3, H-A-4, H-A-10 | receipt `inv` equals SHA-256 of the documented preimage of head `tool`, `v`, `resolved` and empty `inputs`; discovery uses writer `resolved`, not `interpretGreet` | writer-session skip; live heads | held for probed runs | session variation; redacted receipts, which this tool does not produce |
| CLI and recovery commands | EXERCISED | H-A-1, H-A-3 | parser-to-result wiring for greet, rejection and discovery; rejected startup remedy names `--help` | packed `dist/hello.js`; startup.failed line | held, with H-F-1 on `-h` documentation | `--human`; operator acting for another owner, which this tool does not offer |
| Repository conventions | EXERCISED | H-A-1, H-A-2 | focused test, example checker and typecheck | scratch repo | passed | full `bun test`; native reviewer / CodeRabbit not used as a product oracle |

## Coverage limits

- DELTA_ANCESTOR: unchanged example sources, SDL and schema were inspected where the new documentation and prior findings required it, not as a full re-audit of every pre-delta line.
- Full `bun test` was not run locally. CI success is observed GitHub status for merge commit `96fa7a3`.
- README Listing 1, which runs `npm pack` without `--ignore-scripts` after staging, was not executed. The maintained test and the independent probe packed with `--ignore-scripts` after staging.
- Node 22 execution of the packed tool was not repeated here.
- Wasm from the PR checks run matches current main's pin, not the sealed head pin. Local probes used the merge-base artifact that matches the sealed pin.
- PR `baseRefOid` in GitHub metadata remains `b750163d...` while `main` is `0507d440...`. Mergeability was observed, not performed.

## Next checks, not a decision

Holmes does not issue READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED or BLOCKED, and does not issue a Repair Menu. Useful later checks: name `-h` wherever the new discovery exception is listed; drop or rewrite the leftover rejected-`inv` sentence; lock schema constraints and live `inv` if maintainers want those tests to carry the contracts the page now states.

The published hashes were the right ones. The omitted alias is a smaller fact, and it is still a fact.
