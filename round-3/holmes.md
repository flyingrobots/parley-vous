# Holmes testimony — pr-664-r3-074d2cec

The receipt records the default. The rejected call never receives one.

This is Holmes verification for a focused Round 3 delta inquiry. It is not a case verdict, Repair Menu, or decision check.

## Reading and execution basis

I read the Holmes packet in full, including shared rules, records, the role brief, the stateful-code-review reference, and the case header. Target evidence was the sealed tree, the scratch clone, the Round 3 delta, identity, file digests, and public GitHub metadata for PR 664 and issue 217. I did not read sibling investigator directories, packets, or outputs. I did not read prior Baker Street case comments or GitHub review comments about findings. A public PR fetch also returned an automated review-limit notice; I did not use review comments as evidence. Public commit messages on PR 664 mention an earlier Baker Street observation; I treated those messages as author claims on the pull request, not as prior testimony.

Sealed candidate: `074d2cec515db44add2aae53e4872553f93bcc68`. Base and merge-base: `b750163d0d185560352795f8d2fdf2c2d7791e2d`. Review basis: `DELTA_ANCESTOR` from `a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad`. Scratch HEAD matched the sealed head and was clean after execution. Subject worktree `$TMPDIR/…` was not written. File digests for the listed sources matched the sealed tree and the scratch clone. The sealed git-archive omitted the ignored Wasm module; the scratch copy held `packages/parley-vous/core/parley-vous.wasm` with SHA-256 `80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4`, matching `identity.json`.

Runtime: Bun 1.4.5, git 2.56.1, Python 3.13.15. Evidence and testimony were written only under `$TMPDIR/…` and `$TMPDIR/…`.

Execution was bounded local process work, not a sandbox. Network use was GitHub metadata retrieval. Local pack and install used the repository lockfile and `--prefer-offline`. Credentials were not inspected. Each child process was bounded by `PROCESS_TEST_TIMEOUT` (60s) or the focused test's 90s budget. The CLI probe created its consumer under the host temporary directory rather than under the case scratch path; receipts and streams were copied into `evidence/holmes/probes/artifacts`. No claim of isolation beyond those bounds is made.

Already known from workspace memory, then rechecked against sealed bytes: repository layout, `bun test` / `bun run check` / `bun run typecheck` as the local gate, and that examples are specification consumers rather than protocol definers.

## Evidence manifest

| ID | Locator | Saved path | Digest / object | Bytes |
| --- | --- | --- | --- | --- |
| E-H-1 | sealed and scratch `examples/hello/typescript/src/index.ts` | digest match in `evidence/holmes/identity/digest-check.json` | blob `26f4da9551d0157544a2ddbbb8a136553d1fcb57`; sha256 `98d9f909d6f98353168092693d369d564f350b655c30e977824250ddf469257f` | 2980 |
| E-H-2 | `examples/hello/typescript/README.md` | same | blob `02dce49d50a6f0f4ff511cb1f5a1856e96987a62`; sha256 `2bc48594f695986eeebed092c58ea77e69310519d3e3ca69b39b037b7d12c1cb` | 5297 |
| E-H-3 | `scripts/hello-typescript.test.ts` | same | blob `13a4019c6fdf97f6dc2f5aed2b73d98ae805c3f4`; sha256 `eb6b5ef3a44a70ff40208160b8d1f51e8b2841e3a118cd543b5595e01716f7d0` | 12581 |
| E-H-4 | `CHANGELOG.md` Unreleased example entry | same | blob `f09525035687826c67239d0a5f9270edf8ca5f32`; sha256 `28c8addb65b9d42ef53496390880ef604880dfd77e3a24a4e78387ede856fc6e` | 234440 |
| E-H-5 | `spec/parley-vous-v0.3.md` §§2.2, 3.2, 5 | same | blob `a9ac831a9ae58556018c8062dd0b73b75208680f`; sha256 `afcd2af8c0b055fd68ea862f5b2a7e03dd70ac6ed4011dac4cdd6cb5f5d0e625` | 103072 |
| E-H-6 | writer `resolved` path | `packages/parley-vous/src/core/writer-session.ts` | blob `3c2e89f8c8f42ce2772911f32bde4f9fb642bb2a` | 13333 |
| E-H-7 | writer `inv` derivation | `packages/parley-vous/src/write/inv.ts`; package README § inv | blob `2541a5026fc7ac605ba53dc03d08d237888472f6` | — |
| E-H-8 | PR 664 title, body, commits, files, head | `evidence/holmes/github/pr-664.json` | sha256 `304c9feec9f0a0e91da60e055fe96909184c351b2103f62c0d250a6db8f4f5c1` | 6629 |
| E-H-9 | issue 217 body | `evidence/holmes/github/issue-217.json` | sha256 `fb5571672d4b4e0aaa8044c57d78dc8d5db1965c7b0b899537ee17e9b81f0dfe` | 1410 |
| E-H-10 | focused test replay | `evidence/holmes/checks/hello-typescript.test.replay.*` | exit 0; 2 pass | — |
| E-H-11 | `bun run check` | `evidence/holmes/checks/bun-run-check.*` | exit 0; 181 examples, 0 invalid | — |
| E-H-12 | `bun run typecheck` | `evidence/holmes/checks/bun-run-typecheck.*` | exit 0 | — |
| E-H-13 | packed CLI probe | `evidence/holmes/probes/cli-probe.*` and `artifacts/` | exit 0 | — |
| E-H-14 | inv recomputation | `evidence/holmes/probes/recompute-inv.*` | exit 0; six heads matched | — |
| E-H-15 | delta | `$TMPDIR/…` | inspected; not copied | — |
| E-H-16 | identity and digests | `$TMPDIR/…`, `file-digests.json` | inspected | — |

Citations of repository bytes below use `repo:path#Lstart-Lend@blob`. The blob is the object at scratch HEAD `074d2cec515db44add2aae53e4872553f93bcc68`.

## Claims

### H-C-1 — Issue 217 doctor path

- Proposition: At head `074d2cec`, `examples/hello/typescript` can be built and run from a packed `parley-vous` artifact outside the workspace, and the successful `greet --name world` stdout, stderr, and receipt pass the doctor.
- Asserting source: issue 217 outcome and acceptance; PR 664 summary; `scripts/hello-typescript.test.ts`.
- Assessment: SUPPORTED
- Basis: EXECUTED, SOURCE
- Evidence: E-H-10; E-H-13 `success-name-world`; doctor summary `passed: true`, `violations: 0`, `status: 0`.
- Reasoning: The focused test packed both workspace packages, installed the tarballs into a consumer directory outside the repository, built `dist/hello.js`, ran `greet --name world`, and both the doctor API and CLI reported conforming. The independent probe repeated pack, install, build, run, and doctor API on the same success path.
- Limits: One machine, one Bun version, one successful greet argv. Finite runs do not establish every host.

### H-C-2 — Test asserts build, run, and doctor

- Proposition: `scripts/hello-typescript.test.ts` builds and runs the example and requires the doctor to report conforming.
- Asserting source: issue 217 acceptance.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:scripts/hello-typescript.test.ts#L103-L235@13a4019c6fdf97f6dc2f5aed2b73d98ae805c3f4`; E-H-10.
- Reasoning: The packed-artifact test requires doctor `passed` and `violations: 0` for the greet run and the `--schema` run. Replay exited 0 with 2 pass.
- Limits: The test's rejected-greet block does not itself invoke the doctor. The probe did: startup-failure streams with an empty receipt passed the doctor.

### H-C-3 — Packed artifact, not a workspace link

- Proposition: The tool depends on the migrated `parley-vous` package from #243, installed from its packed artifact rather than a workspace link.
- Asserting source: issue 217 acceptance; example `package.json`; focused test.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:examples/hello/typescript/package.json#L12-L14`; test checks at `repo:scripts/hello-typescript.test.ts#L137-L163@13a4019c6fdf97f6dc2f5aed2b73d98ae805c3f4`; probe consumer lock resolved `file:../tarballs/parley-vous-0.1.0.tgz`, install was not a symlink, and the installed Wasm digest matched the pin.
- Reasoning: The example manifest names `parley-vous` `0.1.0` with no workspace protocol. The test and the probe both installed a packed tarball outside the repository.
- Limits: npm registry publication of that version was not attempted; the README states those versions are unpublished.

### H-C-4 — CHANGELOG Unreleased documents the example

- Proposition: CHANGELOG under Unreleased documents the hello-world TypeScript example.
- Asserting source: issue 217 definition of done; CHANGELOG.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:CHANGELOG.md#L12@f09525035687826c67239d0a5f9270edf8ca5f32`.
- Reasoning: The Unreleased "Added to examples" entry names the path, issue, SDL message, packed-artifact test, doctor, and that a rejected `greet` is checked before the bootstrap line and exits 3.
- Limits: CHANGELOG is a summary. It does not restate receipt-head or `inv` derivation.

### H-C-5 — Spec §3.2 documentation of where arguments are checked

- Proposition: The program documents where it checks `greet` arguments.
- Asserting source: spec §3.2 MUST; case acceptance criteria.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:examples/hello/typescript/README.md#L62@02dce49d50a6f0f4ff511cb1f5a1856e96987a62`; E-H-13 rejection cases.
- Reasoning: The example page states that the tool checks `greet` arguments before the bootstrap line, and names the startup-failure outcome. Execution matched that placement.
- Limits: The page names an unrecognised argument and `--name` with no target. It does not enumerate `--name=` or a trailing extra argument; those also failed at startup in the probe.

### H-C-6 — Usage error before the bootstrap line

- Proposition: A `greet` usage error is found before the bootstrap line: exit 3, exactly one `startup.failed` line, no stdout, and no receipt.
- Asserting source: spec §3.2; README; CHANGELOG; focused test for `greet --nope`.
- Assessment: SUPPORTED
- Basis: EXECUTED, SOURCE
- Evidence: E-H-10; E-H-13 cases `reject-unknown-flag`, `reject-name-missing`, `reject-name-empty-equals`, `reject-extra-arg`, `reject-omitted-command-unknown`; `repo:examples/hello/typescript/src/index.ts#L71-L90@26f4da9551d0157544a2ddbbb8a136553d1fcb57`; `repo:packages/parley-vous/src/core/writer-session.ts#L105-L135@3c2e89f8c8f42ce2772911f32bde4f9fb642bb2a`.
- Reasoning: `interpretGreet` is the `resolved` callback. A throw becomes `argumentFailure` before `completeStart`. Each probed usage error exited 3, wrote one stderr `startup.failed` with `code` `startup.arguments_invalid`, wrote empty stdout, left no new receipt, and carried no `inv`.
- Limits: Only the listed argv values were executed. A usage error found after the bootstrap line was not induced; the current CLI path checks in `resolved`, so that branch was not observed on this candidate.

### H-C-7 — Receipt head records resolved interpretation after defaults

- Proposition: A successful greet receipt head records the resolved interpretation after defaults.
- Asserting source: spec §5; README; focused test.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: E-H-13 `success-default` and `success-name-world` heads; `success-no-args`; `success-equals-world`.
- Reasoning: `greet`, `greet --name world`, `greet --name=world`, omitted command `--name world`, and no arguments all recorded `resolved` `{command: "greet", target: "world"}` while raw `argv` differed. `greet --name Ada` recorded `target: "Ada"`.
- Limits: Defaults from environment were not applicable; the tool declares none.

### H-C-8 — Supplied `inv` is derived from the normalised interpretation

- Proposition: The supplied `inv` is derived from the normalised interpretation, so equivalent greets share one `inv` and a different target does not.
- Asserting source: spec §2.2; README sentence that resolved target enters identity; case acceptance criteria.
- Assessment: SUPPORTED
- Basis: EXECUTED, SOURCE
- Evidence: E-H-13 summary; E-H-14; `repo:packages/parley-vous/src/write/inv.ts#L1-L16@2541a5026fc7ac605ba53dc03d08d237888472f6`.
- Reasoning: Default `greet`, `--name world`, and `--name=world` shared `inv` `b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b`. `Ada` produced a different `inv`. Recomputing `computeInv` from each preserved head matched the recorded `inv`. Empty `inputs` means the preimage is tool, version, command, and resolved.
- Limits: Recomputation used the candidate package source, which is the Bun export of `parley-vous/write`. Node `dist/write.js` was not separately loaded.

### H-C-9 — Supplied `inv` derivation is documented by the program

- Proposition: Because the hello tool supplies `inv`, it documents that derivation and its scope.
- Asserting source: spec §2.2 MUST; case acceptance criteria.
- Assessment: REFUTED
- Basis: SOURCE, EXECUTED
- Evidence: E-H-2; E-H-13 receipts carrying `inv`; `repo:packages/parley-vous/README.md` documents the writer derivation, but the example page does not.
- Reasoning: Successful runs emit `inv` on the bootstrap line and receipt head. Spec §2.2 requires a supplying program to document derivation and scope. The example README mentions `inv` only to say a rejected call does not share the successful greet's `inv`. It does not state the preimage, hash, or scope, and it does not point at the writer's documented derivation. The writer's own README and `inv.ts` document the derivation the receipts actually used; that is package documentation, not documentation by this program.
- Limits: Whether a pointer to the package README would satisfy §2.2 was not tested, because no such pointer is present.

### H-C-10 — Rejected greet does not share the successful default `inv`

- Proposition: A rejected `greet` does not share the successful greet's `inv`.
- Asserting source: README; commit `074d2cec`; focused test.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: E-H-13 `reject-unknown-flag` stderr has no `inv`; successful default `inv` is present.
- Reasoning: The startup-failure line omits `inv`, as §2.2 requires when identity is unavailable. There is no receipt from which a shared `inv` could be read. The earlier failure mode of recording the default target on a rejected call was not observed on this head.
- Limits: The test asserts `inv` is undefined on the first stderr line of `greet --nope`. It does not list the receipt directory. The probe did.

### H-C-11 — PR 664 summary of the example

- Proposition: PR 664 adds `examples/hello/typescript` on the migrated package, with one SDL result message `hello.greeting@1.0.0`.
- Asserting source: PR 664 body.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: E-H-8; E-H-1; E-H-10; discovery `--schema` advertised `hello.greeting@1.0.0`.
- Reasoning: The sealed tree contains the example files. The packed run emitted that schema identity. The PR body does not describe the Round 3 rejection change; that claim lives in later commits, the README, and CHANGELOG.
- Limits: PR body plan item 3 claims GREEN across full `bun test` and CI. This inquiry ran the focused test, `bun run check`, and `bun run typecheck`, not the full suite or CI.

### H-C-12 — Generated Messages types

- Proposition: The example uses generated `Messages` types from `parley-vous/write`.
- Asserting source: PR summary; issue prerequisite #120; example source.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:examples/hello/typescript/src/index.ts#L4-L10@26f4da9551d0157544a2ddbbb8a136553d1fcb57`.
- Reasoning: The source imports `Messages` and types `GREETING_SCHEMA` as `Messages.EmittedType`.
- Limits: The built JavaScript erases the type import; runtime evidence is the emitted `_schema`, not the TypeScript name.

### H-C-13 — Repository checks named in the budget

- Proposition: `bun run check` and `bun run typecheck` succeed on the scratch clone at the sealed head.
- Asserting source: case budget; PR plan.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: E-H-11, E-H-12.
- Reasoning: Both commands exited 0. Typecheck ran root `tsc` and `packages/parley-vous` `tsc`.
- Limits: Root `tsconfig.json` includes `scripts` and package tests, not `examples/hello/typescript`. `bun run check` validates fenced JSON examples in a fixed root list that does not include `examples/`. Neither command typechecks or example-checks the hello page.

### H-C-14 — README account of the automated test

- Proposition: The example page's closing paragraph accurately describes what `scripts/hello-typescript.test.ts` runs.
- Asserting source: `repo:examples/hello/typescript/README.md#L78@02dce49d50a6f0f4ff511cb1f5a1856e96987a62`.
- Assessment: REFUTED
- Basis: SOURCE
- Evidence: E-H-2 line 78; E-H-3 lines 237-262.
- Reasoning: The page says the test packs, installs, builds, runs `greet` and `--schema`, and checks both with the doctor. The test also runs `greet --nope` and asserts startup failure. The omission does not make the earlier rejection paragraph false.
- Limits: This is documentation drift on the test description, not a runtime failure.

## Findings

### H-F-1 — Hello tool supplies `inv` without documenting derivation or scope

- Related claims/contracts: H-C-8, H-C-9; spec §2.2 MUST; case acceptance criterion that a supplied `inv` is derived from the normalised interpretation and documented.
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: successful receipts in E-H-13; README line 62; spec §2.2; writer derivation in package README and `inv.ts`.
- Impact: An operator or consumer holding a hello receipt who needs to recompute `inv` → readers of `examples/hello/typescript/README.md` and of a greet receipt → they cannot reconstruct the identity from the program's own documentation, which §2.2 requires of a supplying program.
- Severity: MODERATE. The identity bytes themselves matched the writer derivation. The defect is the unmet documentation MUST on the program that supplies `inv`, named in the case acceptance criteria. It is not a wrong digest.
- Prevalence: Every successful greet and discovery run in the probe supplied `inv`. The documentation gap is on the example page as sealed.
- Origin: EXPOSED. The tool already supplied `inv` before this delta. The Round 3 README sentence introduced an `inv` claim without documenting derivation.
- Intentionality: UNKNOWN. The delta commit says the README now says where arguments are checked; it does not claim §2.2 derivation was documented.
- Disclosure: UNDISCLOSED to consumers of the example page. The writer package documents its derivation for readers of that package.
- Disposition: REQUIRED_REPAIR. The finding is confirmed and names violation of a recorded contract and acceptance criterion.
- Decision relevance: The requested merge decision includes spec §2.2 documentation. This testimony does not issue that decision.
- Next check: After any documentation repair, re-read the example page for derivation and scope, and recompute one receipt `inv` from the documented preimage.

### H-F-2 — Example page under-describes the focused test

- Related claims/contracts: H-C-14.
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: README line 78 versus test lines 237-262.
- Impact: A maintainer reading only the closing paragraph → repository maintainers → they would not learn from that paragraph that the test now requires a rejected `greet` to fail at startup. The same page's earlier paragraph does document the rejection behaviour.
- Severity: LOW. The runtime contract is documented earlier on the page; the stale sentence is the test inventory.
- Prevalence: One paragraph on the example page.
- Origin: INTRODUCED by the Round 3 test and README edits, which added the rejection assertions without updating the test-description sentence.
- Intentionality: UNKNOWN.
- Disclosure: UNDISCLOSED in that paragraph; DISCLOSED earlier on the same page for the CLI behaviour.
- Disposition: FOLLOW_UP. The adverse-consequence rule is not met for a required repair: no recorded contract requires that closing sentence to inventory every assertion, and the CLI rejection behaviour is documented above it.
- Decision relevance: Does not by itself establish a spec MUST failure.
- Next check: If the page is edited for H-F-1, update the test-description sentence in the same pass.

No other confirmed product defect was established in the examined delta and contracts. Zero additional findings is the result of the probes that were run, not a claim of universal conformance.

## Attempts

### H-A-1 — Focused packed-artifact test

- Hypothesis: The repository test still builds the example from a packed artifact and the doctor reports conforming, including the new rejection assertions.
- Attacked contract: issue 217 acceptance; spec §§2.2, 3.2, 5 as encoded in the test.
- Method/setup/inputs/oracle/control: `bun test scripts/hello-typescript.test.ts` in the scratch clone; oracle is the test's own expects; timeout bound 90s.
- Outcome: NOT_REPRODUCED as a defect. Replay exit 0, 2 pass, 58 expects.
- Finding IDs: none.
- Artifacts: E-H-10; first-run note `evidence/holmes/checks/hello-typescript.test.first-run-note.md`.
- Limits: The test checks one rejection argv, does not list receipts after rejection, and does not compare default versus explicit `inv`.

Exercised sequence: pack, install outside workspace, build, `greet --name world`, doctor, `greet --nope`, README substring checks, `--schema`, doctor. Asserted property: those expects hold. Executable witness: E-H-10. Untested boundary: other argv, Node runtime, CI hosts.

### H-A-2 — Packed CLI success, defaulting, and identity

- Hypothesis: Defaults enter `resolved` and `inv`; equivalent greets share `inv`.
- Attacked contract: spec §§2.2 and 5.
- Method/setup/inputs/oracle/control: `cli-probe.ts` packed install; oracle is receipt head `resolved`/`inv` and `computeInv` recomputation.
- Outcome: NOT_REPRODUCED as a defect.
- Finding IDs: none for derivation; H-F-1 is documentation, not derivation.
- Artifacts: E-H-13, E-H-14.
- Limits: Local Bun only.

Exercised sequence: `greet --name world`; `greet`; `greet --name=world`; `greet --name Ada`; omitted command; no args. Asserted property: defaulted greets share resolved target `world` and one `inv`; `Ada` differs; recomputed `inv` matches. Witness: preserved receipts and `recompute-inv.results.json`. Untested boundary: declared inputs, secrets, Node writer bundle.

### H-A-3 — Usage errors before bootstrap

- Hypothesis: Invalid `greet` arguments fail at startup with no receipt and no `inv`.
- Attacked contract: spec §3.2; README.
- Method/setup/inputs/oracle/control: same packed consumer; oracle is exit 3, one `startup.failed` line, empty stdout, no new receipt file.
- Outcome: NOT_REPRODUCED as a defect for the probed invalid argv. One related observation: `greet --name --nope` succeeded with target `--nope`, because the parser takes the next token as the value.
- Finding IDs: none. Taking the next token as `--name`'s value is ordinary flag parsing; the page does not claim that `--nope` is rejected in that position.
- Artifacts: E-H-13 rejection artifacts.
- Limits: `--name --nope` was recorded, not treated as a contract break.

Exercised sequence: `--nope`; `--name` missing; `--name=`; extra `extra`; omitted-command `--nope`. Asserted property: startup failure without receipt. Witness: artifact stderr and empty receipt lists. Untested boundary: post-bootstrap handler throw.

### H-A-4 — Discovery and recovery text

- Hypothesis: `--schema` and `--help` remain discovery runs; startup remedy text matches an available lever.
- Attacked contract: spec §§4.1–4.2; CLI recovery row.
- Method/setup/inputs/oracle/control: packed binary `--schema`, `--help`, `greet --schema`.
- Outcome: NOT_REPRODUCED as a defect. Discovery succeeded and `--schema` passed the doctor. Startup remedy is `fix the arguments; see the command's --help`. `--help` emits command and schema lines, not a `--name` synopsis. The example README names `--name`.
- Finding IDs: none. Spec `--help` is discovery, not a flag manual.
- Artifacts: discovery artifacts.
- Limits: No second actor or remote owner exists for this example.

### H-A-5 — Repository native checks

- Hypothesis: The repository's local review commands named in the budget succeed.
- Attacked contract: repository conventions; AGENTS.md gate of `bun test`, `bun run check`, `bun run typecheck`, with this case authorizing the focused test rather than the full suite.
- Method: focused test, `bun run check`, `bun run typecheck`.
- Outcome: NOT_REPRODUCED as a check failure.
- Finding IDs: none.
- Artifacts: E-H-10 through E-H-12.
- Limits: Full `bun test`, Rust, Wasm suites, and GitHub CI were not run. Pending CI is not treated as a code defect.

## Stateful coverage

| Row | Disposition | Attempts | Asserted property | Outcome | Untested |
| --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | — | The example is a one-shot CLI | — | — |
| Saved positive evidence | INAPPLICABLE | — | The example does not reuse a saved receipt | — | — |
| Identity, switch, or readiness | EXERCISED | H-A-2, H-A-3 | Canonical reader is the receipt head; `resolved` is computed before start; rejection is not a default identity | NOT_REPRODUCED as identity collision | Process interrupt during `resolved`; Node bundle |
| CLI and recovery commands | EXERCISED | H-A-3, H-A-4 | Parser-to-result wiring; startup remedy names `--help` | NOT_REPRODUCED as a wiring failure | Other owners; live credentials N/A |
| Repository conventions | EXERCISED | H-A-1, H-A-5 | Focused test, check, typecheck | checks exited 0 | Full `bun test`; example not in root typecheck |

## Material omissions

- The example page documents the default target only inside the rejection paragraph, not as a dedicated usage line. Listing 3 always passes `--name world`. Defaulting was executed and recorded; the page is thin rather than false.
- `bun run typecheck` does not compile `examples/hello/typescript`.
- The focused test does not assert absence of a receipt file after rejection.
- README listings were not replayed verbatim as a human shell session; the packed path was executed by the test and the probe, which used `npm pack --ignore-scripts` as the test does. Listing 1 uses `npm pack` after staging and prepack.

## Coverage limits

DELTA_ANCESTOR: unchanged PR files outside the delta and the contracts those hunks touch were not fully re-audited. Full `bun test` was not run. CI was not used as a code oracle. Node execution of the packed writer was not separately probed. README listings were not followed as a copy-paste operator session. No process was killed during argument interpretation. The CLI consumer lived in the host temporary directory; artifacts were copied into the case evidence tree. Isolation was ordinary local process execution.

I did not issue READY, CHANGES_REQUIRED, or any other case decision.

The default is in the receipt. The rejected call left none.
