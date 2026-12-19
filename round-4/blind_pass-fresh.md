# Combined blind code pass

This is one labeled combined Holmes and Moriarty pass of the pinned candidate. The count of executed greet, rejection and discovery probes is finite. It establishes the recorded cases, and it does not certify every later invocation.

The examined acceptance criteria hold on the evidence gathered here. This paper issues no Agency decision.

## Header

| Field | Value |
| --- | --- |
| Case ID | `pr-664-r4-fresh-94338ef9` |
| Timestamp | 2026-12-19T09:10:00Z header; execution completed 2026-12-19T09:09:18Z UTC on this host |
| Role | combined blind_pass (Holmes verification and Moriarty falsification) |
| Target | `flyingrobots/parley-vous` PR 664, issue 217, HEAD `94338ef983c479c304643a978d9345187210e247` |
| Requested decision | Whether that candidate meets the recorded acceptance criteria for issue 217 |
| This paper's authority | Testimony only. This pass issues no Agency decision |
| Audience | Repository maintainers; consumers of `examples/hello/typescript/README.md`; operators of the greet CLI; readers of a rejected greet's streams |
| Sealed basis | base `0507d440ae680ef42aba9169544f0288f15a2a97`; merge-base `b750163d0d185560352795f8d2fdf2c2d7791e2d`; dirty tracked NONE; untracked NONE |
| Staged Wasm SHA-256 | `80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4` |
| Tier | focused |
| Phase | blind-pass |
| Write directory | `$TMPDIR/…` |
| Separation | Fresh combined pass. No prior findings, Repair Menus, attack scripts, or sibling testimony were supplied or read |
| Author overlap | NONE |
| Plain voice | false |
| Budget | One combined pass; stop when material claims are assessed |

_Table 1. Case header facts copied from the assigned packet and checked against the sealed worktree._

Acceptance criteria examined:

1. Issue 217: `examples/hello/typescript` is built, run, and its stdout, stderr and receipt pass the doctor.
2. Issue 217: the test builds and runs it and the doctor reports conforming.
3. Issue 217: the tool depends on the migrated package from #243, installed from its packed artifact, not a workspace link.
4. Issue 217: CHANGELOG under Unreleased documents the example.
5. Spec 3.2: a program MUST document where it checks its arguments.
6. Spec 3.2: a usage error found before the bootstrap line is a startup failure, exit 3, one `startup.failed` line, no receipt; one found after it is a command error, exit 2.
7. Spec 5: the receipt head records the resolved interpretation after defaults.
8. Spec 2.2: a program that supplies `inv` MUST document its derivation and its scope.

## What was read, run, and left unread

Read:

- `$TMPDIR/…` (SHA-256 `0bfd47cb697e02c904f552d5070aea0e3f5e8e14d7d0bdf01d21b6e7ea02a3ab`)
- Sealed subject at HEAD `94338ef983c479c304643a978d9345187210e247`, in-scope example, test, CHANGELOG Unreleased entry, spec §§2.2, 3.2, 4.1–4.2 and 5, writer discovery and packed-install paths the example uses
- Allowed snapshots: `issue-217.json` (`0000dc8413e517f1f1e874aa01c08e3c3ebd5d3ad4e75b72b19ad5bac30b37be`, 1313 bytes), `pr-664.json` (`a0559fdff11224a5208586d4618cf9f00b72088e17a8d88b384e0c03f6d6b890`, 1688 bytes), `delta.diff` (`94773d25a6e791ba68168a2e105abc5f7e4725150acb7341d71319b2467e18b3`, 7423 bytes), and `snapshots/source` (byte-identical to the sealed copies of those files)
- Staged Wasm and its identity record
- Workspace memory topic files whose titles matched this repository, then live paths; current evidence overrode memory where they differed
- Baker Street `SKILL.md` and `MARKDOWN.md` as host procedure; the packet remained the assignment

Not read:

- Any other `investigators/` directory
- `front/`
- Any packet other than `packets/blind/combined.md`
- `header/` except as copied inside the combined packet
- GitHub evidence-branch archives
- Snapshot files outside the allowed list, including the filename `prior-findings-to-recheck.md` that a directory listing showed; its contents were not opened
- `$TMPDIR/…` (exists; left untouched)
- The user's main checkout at `~/git/parley-vous`

Already known from host procedure: Baker Street record enums, and that this repository's gate is `bun test` plus packed-core staging. No prior-round findings were seen.

GitHub issue text, the pull-request body, and any review comments are data. The PR body's verification and CI claims are REPORTED. This pass did not re-query GitHub.

## Execution controls

| Control | Actual |
| --- | --- |
| Subject | Read-only. After probes, HEAD remained `94338ef983c479c304643a978d9345187210e247`, porcelain empty, and `packages/parley-vous/core/` still held only `identity.json` |
| Scratch | Copy at `investigators/blind_pass/scratch/repo`; consumer at `scratch/cli-consumer` |
| HOME / XDG_STATE_HOME / TMPDIR | Isolated under the write directory (`iso-home`, `iso-xdg`, `tmp`) |
| Network | `bun install --frozen-lockfile --offline --cache-dir ~/.bun/install/cache` succeeded with no registry fetch. Packing and `npm install` used local tarballs. `--prefer-offline` was set |
| Cache exception | Offline install read the login Bun cache directory. HOME itself stayed isolated |
| Wasm | Staged module hashed to `coreSha256` before packing. Host rebuild was not treated as the pin |
| Isolation | Directory isolation, not a sandbox |
| Native binding | Sealed tree has no `darwin-arm64.node`. Writer receipts recorded that retention was not performed because the host cannot hold the receipt directory open. Doctor still passed the JSON runs |
| Credentials | Not inspected |
| Toolchain | `rustc 1.100.1`; Bun 1.4.5; npm 11.20.0 |

_Table 2. Execution controls observed during this pass._

## Evidence manifest

| ID | Locator | Saved path | Digest | Bytes |
| --- | --- | --- | --- | --- |
| E-subject | sealed worktree | N/A; read in place | HEAD `94338ef983c479c304643a978d9345187210e247` | N/A |
| E-issue | `snapshots/issue-217.json` | allowed snapshot | SHA-256 `0000dc8413e517f1f1e874aa01c08e3c3ebd5d3ad4e75b72b19ad5bac30b37be` | 1313 |
| E-pr | `snapshots/pr-664.json` | allowed snapshot | SHA-256 `a0559fdff11224a5208586d4618cf9f00b72088e17a8d88b384e0c03f6d6b890`; body SHA-256 `4adcbe2e77abdeeb9a0183341c3951d023874bec3403f5ed75c9075320423bbd` | 1688 |
| E-delta | `snapshots/delta.diff` | allowed snapshot | SHA-256 `94773d25a6e791ba68168a2e105abc5f7e4725150acb7341d71319b2467e18b3` | 7423 |
| E-wasm | staged `parley-vous.wasm` | `staged-wasm/parley-vous.wasm` | SHA-256 `80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4` | 2176110 |
| E-test | focused test | `evidence/test/hello-typescript.stderr` | SHA-256 `919958f489a15e1d2a816c2bf9c4fc7b35c49e3c3b72f1e6920c036169a70b86` | 417 |
| E-cli | CLI matrix | `evidence/probes/cli-results.json` | SHA-256 `bb89af8bd46ce6b57a96c71d61b2cf6202cd04b8989475a3bde362331c88571e` | 38241 |
| E-install | packed install facts | `evidence/probes/install-facts.json` | SHA-256 `351913109bbea6156cdc9db736fd7bb4450ef9e19c20ae4cddccad0f4fce66c2` | recorded with the file |
| E-greet | greet stdout | `evidence/probes/greet-name-world/stdout.jsonl` | SHA-256 `0a35473e186952d63ab565da02062d622a1eabba597ba326dcc6e569080d5806` | 1024 |
| E-receipt | greet receipt | `evidence/probes/greet-name-world/01MA6RYZAVQN0N4CR48CVCNPEF.jsonl` | SHA-256 `73df29940153653a636f6cf309cdb67e1b6590568ae94f7f43479bd0b99a6a2b` | recorded with the file |
| E-reject | rejection stderr | `evidence/probes/reject-nope/stderr.jsonl` | SHA-256 `5c9947e80793672fa74b391706cabf45768b9004bd995da3c4411a1178410ba7` | 365 |

_Table 3. Material evidence identities. Digests identify bytes; they do not prove historical CI execution._

Repository citations below use blob IDs at the sealed HEAD:

- `examples/hello/typescript/src/index.ts` blob `26f4da9551d0157544a2ddbbb8a136553d1fcb57`
- `examples/hello/typescript/README.md` blob `ce25cc7e312228f074ebafc6d1f75cb1235301a0`
- `scripts/hello-typescript.test.ts` blob `4d6812ca2b60265b6623d483823a3d0b69eef5df`
- `CHANGELOG.md` blob `52a31b3b2e67f5ac630bd3ee4530a71750e27271`
- `spec/parley-vous-v0.3.md` blob `a9ac831a9ae58556018c8062dd0b73b75208680f`
- `packages/parley-vous/src/core/writer-session.ts` blob `3c2e89f8c8f42ce2772911f32bde4f9fb642bb2a`

## Holmes claims

### B-C-1 — The focused test builds and runs the example and the doctor reports conforming

- Proposition: `scripts/hello-typescript.test.ts` packs `parley-vous`, installs it outside the workspace, builds `examples/hello/typescript`, runs it, and the doctor reports conforming.
- Asserting source: issue 217 acceptance; PR 664 body; the test file.
- Assessment: SUPPORTED
- Basis: EXECUTED, SOURCE
- Evidence: `bun test scripts/hello-typescript.test.ts` in the scratch copy, cwd scratch repo, isolated HOME/XDG/TMPDIR, exit 0; 2 pass, 0 fail, 62 expect() calls. Stderr `evidence/test/hello-typescript.stderr`. The second test requires a non-symlink install outside the repo, matching tarball integrity, pin-matching Wasm, greet streams, doctor API and CLI, rejection of `greet --nope`, and `--schema` doctor success (`repo:scripts/hello-typescript.test.ts#L111-L294@4d6812ca2b60265b6623d483823a3d0b69eef5df`).
- Reasoning: The authorized focused test ran after the pin-matching module was staged. Both tests passed.
- Limits: One host, one Bun version, path-only filesystem ports. Full `bun test`, `bun run check`, and `bun run typecheck` were not run. CI logs were not re-executed.

### B-C-2 — Independent packed greet, streams and receipt pass the doctor

- Proposition: A packed-install build of the example, run as `greet --name world`, writes conforming stdout, empty stderr, and a receipt the doctor accepts.
- Asserting source: issue 217 outcome; README listings 3 and 5.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: B-A-2. Exit 0. Stdout events `run`, `result`, `end`. Result `greeting` `hello, world`, `target` `world`, `_schema` `hello.greeting@1.0.0`. Doctor exit 0, `passed: true`, `violations: 0`, `status: 0`. Default `greet` produced the same result and the same `inv`.
- Limits: Doctor is repository tooling. One successful greet and one default greet.

### B-C-3 — The tool installs the migrated package from a packed artifact

- Proposition: The example depends on `parley-vous@0.1.0` installed from a packed tarball, not a workspace link, and the installed core matches the pin.
- Asserting source: issue 217 acceptance; example `package.json`.
- Assessment: SUPPORTED
- Basis: EXECUTED, SOURCE
- Evidence: `repo:examples/hello/typescript/package.json#L12-L14@` dependency `"parley-vous": "0.1.0"`. Independent pack/install: `install-facts.json` records `is_symlink: false`, realpath outside the scratch repo, tarball SHA-512 matching lock integrity, Wasm digest equal to the pin. The focused test asserts the same properties.
- Limits: `parley-vous@0.1.0` is unpublished; the packed path is the one the issue names. Node 22 packed-writer execution was not probed; the example builds and runs under Bun.

### B-C-4 — CHANGELOG Unreleased documents the example

- Proposition: CHANGELOG under Unreleased documents the hello-world TypeScript example.
- Asserting source: issue 217 definition of done.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:CHANGELOG.md#L8-L12@52a31b3b2e67f5ac630bd3ee4530a71750e27271` names `examples/hello/typescript`, the packed-install test, doctor check, rejection exit 3 unless `--help` or `--schema` is present, and the `inv` documentation.
- Limits: Editorial completeness of every flag alias is assessed under B-C-8, not under this issue checkbox.

### B-C-5 — The example documents where it checks arguments

- Proposition: The program documents that it checks `greet` arguments before the bootstrap line, with discovery read first.
- Asserting source: spec §3.2 MUST.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:examples/hello/typescript/README.md#L62@ce25cc7e312228f074ebafc6d1f75cb1235301a0` states the check is before the bootstrap line unless the call is discovery, names `--help` and `--schema`, and states the exit-3 rejection shape. Source checks in `interpretGreet` supplied as `resolved` (`repo:examples/hello/typescript/src/index.ts#L68-L91@26f4da9551d0157544a2ddbbb8a136553d1fcb57`). Writer runs `resolved` before start completes and skips it for discovery (`repo:packages/parley-vous/src/core/writer-session.ts#L105-L135@3c2e89f8c8f42ce2772911f32bde4f9fb642bb2a`).
- Limits: The page names `--help` and `--schema`. Probe B-A-6 showed `-h` is also discovery. That observation is recorded below and did not become a finding: §3.2 requires documenting where arguments are checked, and the page documents the discovery exception.

### B-C-6 — Usage errors found before bootstrap exit 3 with one startup.failed line and no receipt

- Proposition: An unrecognised argument or a missing `--name` target, without a discovery flag, exits 3, writes one `startup.failed` line, writes nothing on stdout, and leaves no receipt.
- Asserting source: spec §3.2; README; CHANGELOG.
- Assessment: SUPPORTED
- Basis: EXECUTED, SOURCE
- Evidence: B-A-3. `greet --nope`, `greet --name`, `greet --name=`, `greet world`, and bare `nope` each exited 3, stdout empty, one stderr `startup.failed` with `startup.arguments_invalid`, zero receipts. Doctor of the rejection streams passed. `greet -- --help` also exited 3 because `--` ends writer discovery.
- Limits: Handler re-parse after bootstrap was not observed to fire, because `resolved` already rejected the same arguments. A post-bootstrap usage error (exit 2) was not produced by this tool's current control flow.

### B-C-7 — The receipt head records resolved interpretation after defaults

- Proposition: A successful greet receipt head records `resolved` after the default target `world` is applied.
- Asserting source: spec §5.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: `greet --name world` and bare `greet` both recorded `"resolved":{"command":"greet","target":"world"}`. `greet --name alice` recorded `target` `alice`. Discovery heads recorded `{"discovery":"help"|"schema","command":"greet"}`.
- Limits: Observed heads only.

### B-C-8 — The example documents inv derivation and scope

- Proposition: Because the tool supplies `inv`, the example page documents derivation and scope.
- Asserting source: spec §2.2 MUST.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: README invocation-identity section documents SHA-256 over canonical JSON of `{ tool, v, command, resolved, inputs: [{ path, role?, sha256 }] }`, scope `hello-typescript` `0.1.0`, empty inputs, and the three published identities. Independent SHA-256 of those preimages matched the published hex. Receipts recomputed to the same `inv` values: greet `b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b`, help `a902fd00143f7f973a542c9751bb256699e89f8417d5a1e5cbf4af65fffa1aca`, schema `3a5f4c7d51c921d36c6c26eb433aa9b8fb93761a2055143b93ffba268bbcb354`. A rejected greet omitted `inv` and wrote no receipt.
- Limits: The focused test asserts README substrings, not the published hashes. Hash agreement was established by this pass's probes.

### B-C-9 — Discovery with leftover greet arguments still bootstraps

- Proposition: `greet --nope --help` and `greet --nope --schema` exit 0 and write a receipt; the unrecognised argument is not checked.
- Asserting source: README; PR body.
- Assessment: SUPPORTED
- Basis: EXECUTED, SOURCE
- Evidence: B-A-4. Both invocations exited 0, wrote receipts, and resolved as discovery. Writer `parse_invocation` extracts `--help`/`--schema` anywhere before `--`, including as a flag value. `greet --name --help` therefore became help, not a missing-target rejection.
- Limits: Documented discovery-first behaviour. Spec §4.2 requires `--help` discovery; it does not require greet argument checks during discovery.

### B-C-10 — PR body CI and check claims

- Proposition: CI on the pinned head is green, and `bun run check` passed as the PR body states.
- Asserting source: PR 664 body.
- Assessment: UNRESOLVED
- Basis: REPORTED
- Evidence: PR snapshot body only.
- Reasoning: This pass did not re-run GitHub checks or `bun run check`.
- Limits: Local focused test and packed probes passed. That is a different claim.

## Moriarty attempts

### B-A-1 — Focused example test after pin-matching pack

- Hypothesis: The maintained test fails on this candidate, or packing uses a module other than the pin.
- Attacked contract: issue 217 test and doctor acceptance; packed migrated package.
- Method: Scratch copy; `bun install --offline`; `PARLEY_VOUS_WASM_MODULE` = staged Wasm; `bun scripts/pack-core.ts --npm`; `bun test scripts/hello-typescript.test.ts`.
- Oracle: test exit 0; staged and packed Wasm SHA-256 equals `coreSha256`.
- Outcome: NOT_REPRODUCED
- Finding IDs: none
- Artifacts: `evidence/setup/`, `evidence/test/`
- Limits: Focused file only.
- Exercised sequence: stage pin → pack inside the test → install outside workspace → build → greet → doctor → reject `--nope` → `--schema` doctor.
- Asserted property: the issue's test path conforms.
- Witness: `bun test scripts/hello-typescript.test.ts`, exit 0.
- Untested boundary: full repository `bun test`; Node 22 consumer; native held-directory binding.

### B-A-2 — Packed greet doctor path independent of the test harness

- Hypothesis: The packed tool's successful greet fails the doctor, or `inv`/`resolved` disagree with the page.
- Attacked contract: issue 217 doctor outcome; spec §§2.2 and 5.
- Method: Independent `npm pack --ignore-scripts`, consumer install, `bun run build`, `greet --name world` and default `greet`, doctor CLI.
- Oracle: exit 0; three JSON stdout lines; empty stderr; head `resolved.target` `world`; recomputed `inv` equals receipt `inv`; doctor `passed: true`.
- Outcome: NOT_REPRODUCED
- Finding IDs: none
- Artifacts: `evidence/probes/greet-name-world/`, `greet-default/`, `cli-results.json`
- Limits: JSON greet path.
- Witness: commands recorded in `run-cli-probes.py`.
- Untested boundary: concurrent runs; Windows paths.

### B-A-3 — Rejection argv before bootstrap

- Hypothesis: A usage error is accepted, bootstraps, writes a receipt, or exits other than 3.
- Attacked contract: spec §3.2; README rejection paragraph.
- Method: packed CLI `greet --nope`, `greet --name`, `greet --name=`, `greet world`, `nope`, `greet -- --help`.
- Oracle: exit 3; empty stdout; one `startup.failed`; no receipt; doctor of the capture passes.
- Outcome: NOT_REPRODUCED
- Finding IDs: none
- Artifacts: `evidence/probes/reject-*`, `help-after-dashdash/`
- Limits: These argv only.
- Witness: `cli-results.json`.
- Untested boundary: post-bootstrap handler throw as a usage error.

### B-A-4 — Discovery argv, including leftover greet arguments

- Hypothesis: `--help` or `--schema` still checks greet arguments, fails to bootstrap, or records the greet `inv`.
- Attacked contract: spec §§3.2, 4.1–4.2, 5; README discovery sentences.
- Method: `--help`, `greet --help`, `greet -h`, `--schema`, `greet --schema`, `greet --nope --help`, `greet --nope --schema`, `greet --help --schema`.
- Oracle: exit 0; receipt present; discovery `resolved` and documented `inv`; `--help` emits the greet command line plus result and error schemas; `--schema` wins when both flags appear; doctor passes.
- Outcome: NOT_REPRODUCED
- Finding IDs: none
- Artifacts: `evidence/probes/help-*`, `schema-*`
- Limits: One-command tool.
- Witness: `help-greet/stdout.jsonl` includes `command` `greet`, `hello.greeting`, `parley-vous.error`, `parley-vous.startup.failed`.
- Untested boundary: `--human` combined with discovery.

### B-A-5 — Writer flags that are not named on the example page

- Hypothesis: `-h`, `--dry-run`, or `--human` silently break the documented greet contract on the JSON path the issue names.
- Attacked contract: documented greet/rejection/discovery behaviour; spec §3.2 where-check.
- Method: `greet -h`; `greet --dry-run`; `greet --human`; `greet --name --help`; `greet --name --dry-run`.
- Oracle: compare with README and spec. JSON greet doctor path is the issue's doctor path.
- Outcome: NOT_REPRODUCED for a break of the JSON greet/rejection contract. `-h` performed help discovery. `--dry-run` greets with `dry_run: true` and the default greet `inv`. `--name --dry-run` rejected as missing target. `--name --help` discovered. `--human` wrote prose stdout; doctor of that prose failed, which is the doctor's JSON oracle, not the issue's JSON greet path.
- Finding IDs: none
- Artifacts: `help-short/`, `dry-run-greet/`, `human-greet/`, `help-steals-name-value/`, `name-value-dry-run-stolen/`
- Limits: `--human` is writer-owned rendering. The example page does not instruct operators to pass `--human`.
- Witness: `human-greet/stdout.jsonl` and `human-greet/doctor.stdout`.
- Untested boundary: whether a consumer piping `--human` stdout into the doctor is an intended use. The acceptance criteria name the example's stdout, stderr and receipt on the documented JSON path.

### B-A-6 — Packed identity and workspace-link refusal

- Hypothesis: The consumer install is a workspace link, or the packed Wasm is not the pin.
- Attacked contract: issue 217 packed-artifact acceptance; package identity pin.
- Method: hash staged Wasm; pack; inspect install symlink, realpath, lock integrity, installed Wasm digest.
- Oracle: not a symlink; realpath outside the repo; integrity matches tarball; digest equals pin.
- Outcome: NOT_REPRODUCED
- Finding IDs: none
- Artifacts: `evidence/probes/install-facts.json`
- Limits: This pack on this host.

### B-A-7 — Source falsification of a post-bootstrap usage error

- Hypothesis: `resolved` can succeed while the handler later rejects the same arguments, producing a post-bootstrap usage error.
- Attacked contract: spec §3.2 exit 2 after bootstrap.
- Method: SOURCE inspection of `index.ts` handler and `resolved`, both calling `interpretGreet` on the command args.
- Oracle: a reachable argv that `resolved` accepts and the handler rejects.
- Outcome: NOT_REPRODUCED
- Finding IDs: none
- Artifacts: source citations above
- Limits: Source reasoning, not an executed split.
- Witness: NONE; no argv was found that the two identical parsers would split.
- Untested boundary: a future edit that changes only one of the two calls.

## Findings

No B-F-n finding is raised. Zero findings is the result of this pass.

Observations that did not meet the finding bar:

- The example page and CHANGELOG name `--help` and `--schema` as the discovery flags. Probe B-A-5 showed `-h` also selects help discovery and skips greet argument checks. Spec §3.2 requires documenting where arguments are checked. The page documents that location and the discovery exception. An operator who types `-h` receives help, the conventional result. No wrong greet action was identified.
- `greet --human` produces prose stdout, and the doctor then reports JSON-contract violations. The issue's doctor path is the documented JSON run. The example page does not advertise `--human`.
- The focused test's README checks are substring assertions. The page itself contains the §2.2 derivation and scope. Weak assertions are a coverage note, not a demonstrated contract break.
- The native held-directory binding was absent, so retention was skipped. JSON doctor runs still passed.

## Stateful coverage matrix

| Row | Status | Attempts | Asserted property | Outcome | Untested |
| --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | none | The example CLI has no poll/retry loop in scope | N/A | N/A |
| Saved positive evidence | INAPPLICABLE | none | No saved-receipt reuse decision is in this change | N/A | reuse/reader path |
| Identity, switch, or readiness | EXERCISED | B-A-1, B-A-6 | Packed core bytes match `identity.json` `coreSha256` | NOT_REPRODUCED as a mismatch | Host rebuild versus pin was deliberately not used |
| CLI and recovery commands | EXERCISED | B-A-2, B-A-3, B-A-4, B-A-5 | Parser-to-result wiring for greet, rejection, and discovery | NOT_REPRODUCED as a contract break on the examined argv | Actor-for-another-owner recovery commands; this CLI has none |
| Repository conventions | EXERCISED in part | B-A-1 | Focused test after pin staging | Test passed | Full `bun test`, `check`, `typecheck`, clippy |

_Table 4. Stateful-review rows applied to this CLI example. A NOT_REPRODUCED row is evidence against that attack, not a certificate._

## Coverage limits

- Full `bun test`, `bun run check`, `bun run typecheck`, and CI were not run in this pass.
- Node 22 execution of the packed writer was not probed.
- Native `darwin-arm64` directory binding was absent.
- GitHub checks were not re-fetched.
- `--human` plus doctor was probed only as a side vector.
- Historical RED/GREEN commits named in the PR body were not replayed.
- Universal argv coverage was not attempted.

## Next checks

The front office may still run the repository gate and inspect CI. Those checks are outside this paper's executed set. No repair menu is proposed, because no finding is open.

The hinge that mattered was the packed greet, the rejection before bootstrap, and the discovery argv. On this pin, those held.
