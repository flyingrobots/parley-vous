# Moriarty testimony — pr-664-r3-074d2cec

A usage error that still records the successful default is a comfortable lie. This round moved the check to the hinge before the bootstrap line. I asked whether that hinge holds, and whether the identity the success path now advertises is one a reader can actually reconstruct.

This is initial-inquiry testimony only. It is not a case verdict, Repair Menu, probe-graduation decision, or decision check.

## Header and basis

| Field | Value |
| --- | --- |
| Case | `pr-664-r3-074d2cec` |
| Role | Moriarty, initial inquiry |
| Timestamp | 2026-12-19T08:06:00Z (report written); probes 2026-12-19T08:04:12Z–08:05:17Z |
| Target | `flyingrobots/parley-vous` PR 664, head `074d2cec515db44add2aae53e4872553f93bcc68`, branch `feat/217-hello-typescript-example` |
| Base / merge-base | `b750163d0d185560352795f8d2fdf2c2d7791e2d` |
| Review basis | `DELTA_ANCESTOR` `a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad`..`074d2cec515db44add2aae53e4872553f93bcc68`; ancestor confirmed in scratch |
| Requested decision (not issued here) | Whether that head is READY to merge for issue #217 |
| Phase | initial inquiry |
| Voice | `plain: false` |
| Write locations used | `$TMPDIR/…`, `$TMPDIR/…`, `$TMPDIR/…` |
| Subject worktree | `$TMPDIR/…` read-only; HEAD still `074d2cec…`; `git status --porcelain` empty after this inquiry |
| Packet | `$TMPDIR/…` sha256 `52e0bff0dc31c17912278bc21566891ef44647c49673fb47d8a4334c7072b67e` |

### What I read

- Packet, shared rules, records, Moriarty brief, stateful-code-review reference (included in the packet).
- `$TMPDIR/…`, `file-digests.json`, `preferences.txt`.
- Delta `$TMPDIR/…` sha256 `fbbec434f09ddfd7cc33b328c8c9638afbdf86e932324ff4db870e143a8d5b31` and `delta-commits.txt`.
- Sealed tree files for the example, test, CHANGELOG Unreleased, spec §§2.2, 3.2, 4.2, 5, 6, writer `resolved` path, `inv.ts`, package README inv derivation, `count.ts` as the repository’s other pre-bootstrap checker, Agents.md, root `package.json`/`tsconfig.json`, `scripts/check-examples.ts` roots, CI `checks.yml` bun test/check/typecheck steps.
- From-head sources via `git show a7b13ed8:…` in the scratch clone, to judge origin of the argument-check move. Saved under `evidence/moriarty/from-head-*`.
- GitHub PR 664 title/body/commits/author (`evidence/moriarty/pr-664.json` sha256 `c8d1f86f453d61fdbcdbc48dcddd52764e6fe192b2b3e11808506461df678a26`, retrieved ~2026-12-19T08:04Z) and issue 217 title/body (`issue-217.json` sha256 `432c566604e43482c2d7c43ddc8808ffa62aa06bb06aa0b69565924f6f7798ad`). No review comments.
- `~/.agents/TYPESCRIPT.md` and `TESTING_STANDARDS.md` for the repository-conventions row. Local Agents.md wins.

### What I did not read

- `$TMPDIR/…` or `holmes`.
- Prior Baker Street case comments, earlier round reports, GitHub review comments about findings.
- Sibling outputs.
- Contents of `$TMPDIR/…` probe transcripts. A directory listing showed those names; I did not open them. My probes are independent.

### Prior knowledge

Workspace memory notes protocol rules, architecture, and verification commands. I treated those as possibly stale and checked the sealed spec and scripts. I did not know Round 2 finding text; the from-head source itself shows the old handler `run.error` path and the resolved fallback to `world`.

### Execution and isolation

| Control | Actual |
| --- | --- |
| Where code ran | Scratch clone `$TMPDIR/…` at `074d2cec…`, plus copies under `$TMPDIR/…` |
| Sandbox | None. Scratch is a fair copy, not a sandbox. |
| Network | Local probes did not need the public network. `npm install --prefer-offline` of already packed tarballs. GitHub `gh` used the login home only to snapshot PR/issue metadata. |
| Credentials | Not inspected. Probe env overrode `HOME`, `XDG_STATE_HOME`, `PARLEY_VOUS_HISTORY=off`. |
| Subject writes | None observed. |
| Time bounds | `PROCESS_TEST_TIMEOUT` 60s; example test 90s; each CLI probe 60s. |
| Runtime | bun 1.4.5, git 2.56.1, python3.13 3.13.15 for later digest work; first digest helper used system python 3.9.6 and failed only on the absent sealed wasm. |
| Wasm | Sealed git archive has no wasm (expected). Scratch wasm sha256 `80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4` matches `identity.json` `coreSha256`. |
| Digests | Material sealed files matched `file-digests.json`. See `evidence/moriarty/identity-check.txt`. |
| Cleanup | Probe receipts remain under `scratch/moriarty/consumer-root/runs/`. Nothing published. |

Experiments actually performed are EXECUTED despite weak isolation. Validity is for this machine, this packed artifact, and these argv cases.

## Claims attacked

The strongest consequential claims in the delta and the acceptance criteria:

1. A rejected `greet` is a startup failure: exit 3, one `startup.failed` line, empty stdout, no receipt (spec §3.2; README; CHANGELOG).
2. The receipt head records the resolved target after the default `world` (spec §5).
3. A supplied `inv` is derived from that normalised interpretation (spec §2.2) and a rejected call does not share the successful greet’s `inv`.
4. The program documents where it checks arguments (spec §3.2 MUST) and documents `inv` derivation and scope (spec §2.2 MUST).
5. The example still builds from the packed `parley-vous` artifact, runs, and the doctor reports conforming (issue #217).
6. The focused test, `bun run check`, and `bun run typecheck` succeed at this head.

## Attempts

### M-A-1 — Sealed identity and digest pin

- Hypothesis: the sealed example bytes or scratch wasm diverge from the recorded pin.
- Attacked contract: sealed basis.
- Method: sha256 of sealed files vs `file-digests.json`; scratch HEAD; wasm pin.
- Oracle: exact digest match.
- Outcome: NOT_REPRODUCED.
- Finding IDs: none.
- Artifacts: `evidence/moriarty/identity-check.txt`, `digest-compare.txt` (partial; completed by the later python3.13 pass recorded in the same inquiry).
- Limits: digests prove bytes, not behaviour.
- NOT_REPRODUCED extras: exercised sealed example/test/README/CHANGELOG/spec/writer-session/count.ts/identity/lock/package.json and scratch wasm; asserted byte identity; witness `identity-check.txt`; untested: ignored subject-worktree files other than the pinned wasm already copied into scratch.

### M-A-2 — Focused example test

- Hypothesis: `scripts/hello-typescript.test.ts` fails at this head, including the new rejected-`greet` assertions.
- Attacked contract: issue #217 test builds, runs, doctor conforming; delta test hunk.
- Method: `bun test scripts/hello-typescript.test.ts` in scratch, `TMPDIR=$TMPDIR/…`.
- Oracle: test exit 0 and pass lines.
- Outcome: NOT_REPRODUCED. Exit 0. Two tests passed in 3.07s, 58 `expect()` calls.
- Artifacts: `hello-typescript.test.{meta,stdout,stderr,exit}`.
- Limits: the test still exercises only `greet --nope` as the rejection case, and does not run the doctor on that rejection. Passing this test is not the whole §3.2 surface.
- NOT_REPRODUCED extras: sequence pack → install tarball → build → `greet --name world` → doctor → `greet --nope` → README substrings → `--schema`; asserted the test’s own oracles; witness the stderr log; untested by this attempt: `--name` with no target, doctor on startup streams, README listing 1 `prepack` path.

### M-A-3 — `bun run check`

- Hypothesis: example-checker fails.
- Method: `bun run check` in scratch.
- Outcome: NOT_REPRODUCED. Exit 0. Summary `passed: true`, 64 files, 181 examples, 0 invalid.
- Artifacts: `bun-check.{meta,stdout,stderr,exit}`.
- Limits: `scripts/check-examples.ts` `DEFAULT_ROOTS` are `README.md`, `spec`, `docs`, `packages`. `examples/hello/typescript/README.md` is outside that walk. The example page has no fenced JSON, so this limit did not hide a schema example.
- NOT_REPRODUCED extras: full checker run; asserted zero invalid examples in walked roots; witness stdout summary; untested: markdown under `examples/`.

### M-A-4 — `bun run typecheck`

- Hypothesis: repository typecheck fails, including `scripts/hello-typescript.test.ts`.
- Method: `bun run typecheck`.
- Outcome: NOT_REPRODUCED. Exit 0.
- Artifacts: `bun-typecheck.{meta,stdout,stderr,exit}`.
- Limits: root `tsconfig.json` includes `scripts` and package tests, not `examples/hello/typescript`. Example `tsc` is M-A-15.
- NOT_REPRODUCED extras: `tsc -p tsconfig.json && tsc -p packages/parley-vous/tsconfig.json`; untested: example package types under its own tsconfig in a complete consumer.

### M-A-5 — Packed consumer outside the workspace

- Hypothesis: the built CLI used for later probes is a workspace link, or the wasm pin is lost in packing.
- Method: same pack/install/build path as the test (`npm pack --ignore-scripts`), consumer under `scratch/moriarty/consumer-root`. Script `evidence/moriarty/setup-consumer.sh`.
- Oracle: not a symlink; realpath outside the repo; lock integrity present; wasm sha256 equals `coreSha256`; `dist/hello.js` exists.
- Outcome: NOT_REPRODUCED. Setup exit 0. Tarball sha256 in `setup/tarball-sha256.txt`. Installed wasm matches pin.
- Limits: this is the test’s pack path, not README listing 1 (`pack-core` + `prepack`). Listing 1 was not re-followed in this inquiry.
- NOT_REPRODUCED extras: pack, copy example, install, build; untested: README listing 1 consumer journey.

### M-A-6 — Successful greet, defaults, and resolved head

- Hypothesis: success path fails, or the head omits the defaulted target.
- Attacked contract: spec §5 resolved after defaults; README success description.
- Method: packed `dist/hello.js` in isolated run dirs. Argv: `greet`; `greet --name world`; `greet --name=world`; omitted command with no args; omitted command with `--name mars`; `greet --name mars`.
- Oracle: exit 0; stdout events `run`,`result`,`end`; empty stderr; head `resolved` `{command:greet,target:…}`; doctor passed.
- Outcome: NOT_REPRODUCED for the failure hypothesis. All six succeeded. `greet` and `greet --name world` and `--name=world` and omitted-command no-args all recorded `resolved.target` `world`. Mars recorded `mars` and greeting `hello, mars`.
- Artifacts: `evidence/moriarty/cli/<id>/`, `cli/summary.json` sha256 `e8194101bfcba8204207e815e039bc781bb3520fe95320127ca5dc38a56de714`.
- Limits: finite argv set. One-command omission is writer behaviour (`packages/parley-vous/README.md`), not newly introduced by the delta.
- NOT_REPRODUCED extras: sequences above; asserted §5 head and greeting payload; witness observed.json and receipts; untested: `--human`, retention beyond one run, Windows paths.

### M-A-7 — Rejected greet is a startup failure

- Hypothesis: a usage error still bootstraps, writes a receipt, or records the default interpretation.
- Attacked contract: spec §3.2; README rejection paragraph; CHANGELOG “exits 3”.
- Method: packed CLI. Argv: `greet --nope`; `greet --name`; `greet --name=`; `greet --name ""`; `greet --name world extra`; `greet world`; `salute`.
- Oracle: exit 3; stdout empty; exactly one stderr line; `event=startup.failed`; `code=startup.arguments_invalid`; `inv` absent; receipt count 0; doctor passed on stdout+stderr with no receipt.
- Outcome: NOT_REPRODUCED for the bootstrap/default-inv hypothesis. Every listed rejection met the oracle. `greet --nope` problem: `unrecognised argument "--nope"`. `greet --name` problem: `--name requires a non-empty target`. Doctor on `greet --nope`: `passed: true`, `violations: 0`, receipt lines 0 (`cli/greet-nope/doctor.stdout`).
- Finding IDs: none for the runtime contract.
- Artifacts: `cli/greet-nope/`, `cli/greet-name-missing/`, `doctor-summary.txt`.
- Limits: `salute` is reported as unrecognised argument `salute`, not `startup.unknown_command`, because a one-command tool may omit the command name and the leftover token reaches `parseTarget`. That is still exit 3 and no receipt.
- NOT_REPRODUCED extras: sequences above; asserted §3.2 startup shape; witness stderr files; untested: rejection after a deliberately failing receipt reservation; concurrent runs.

### M-A-8 — `inv` follows normalised resolved, not raw argv

- Hypothesis: default `greet` and explicit `--name world` get different `inv`, or `inv` is not the package derivation over the head’s `resolved`.
- Attacked contract: spec §2.2; README “rejected call does not share the successful greet’s `inv`”.
- Method: compare observed `inv` across success probes; recompute with installed `computeInv` over `{tool, v, command:greet, resolved, inputs:[]}` from the `greet --name world` head.
- Oracle: equal `inv` iff resolved question is equal; recompute matches head.
- Outcome: NOT_REPRODUCED for the mismatch hypothesis. Default/`--name world`/`--name=world`/omitted command share `b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b`. Mars is `58dbad704ef1f276378f3ee05e036862b024d54a4283f79a480317391e3d41e4`. Recompute matched (`cli/inv-recompute.json` sha256 `5316fc4ae951b04137c9c6233061f4d37ac0423b91274e8d40a74691118fe836`). Rejected runs have no `inv` and no receipt, so they cannot share the success `inv`.
- Limits: recomputation used the installed package’s own `computeInv`, which is the producer’s derivation, plus the head’s `resolved`. I did not reimplement SHA-256 independently of that module. Discovery `--help`/`--schema` have different `inv` because `resolved` differs; expected.
- NOT_REPRODUCED extras: compared the success set; asserted §2.2 normalised identity; witness summary.json and inv-recompute.json; untested: redaction (example declares no secrets).

### M-A-9 — Documentation of where arguments are checked

- Hypothesis: the example still fails the spec §3.2 MUST to document where arguments are checked.
- Method: SOURCE read of current README vs from-head README.
- Outcome: NOT_REPRODUCED. Current README: “The tool checks `greet` arguments before the bootstrap line.” From-head README had no such sentence. Source comment agrees (`index.ts` L68–L70).
- Limits: documentation of the check location is not documentation of every accepted argv form (`--name=`, omitted command).
- Artifacts: sealed README; `from-head-README.md`.

### M-A-10 — Documentation of supplied `inv`

- Hypothesis: the program supplies `inv` without documenting derivation and scope, contrary to spec §2.2 MUST and the case acceptance criterion.
- Method: SOURCE of example README, `src/index.ts`, CHANGELOG, PR body; EXECUTED confirmation that success lines carry `inv`. Compared with `packages/parley-vous/README.md` “How this package derives `inv`” and `src/write/inv.ts`, which the example page does not cite.
- Oracle: a program that supplies `inv` documents derivation and scope on the program’s own documentation, or at least points to the derivation it uses.
- Outcome: CONFIRMED_FINDING. See M-F-1.
- Artifacts: README L62; success bootstrap lines; package README L237–L261.

### M-A-11 — Dual predicate: `resolved` vs handler

- Hypothesis: handler and `resolved` can disagree, so a call could bootstrap under one interpretation and greet under another, or throw after bootstrap.
- Method: SOURCE. Both call `interpretGreet`. Writer `resolveInvocation` runs `resolved` before `completeStart`; a throw becomes `argumentFailure`. Handler re-parses the same function after bootstrap. From-head handler used `run.error` after bootstrap and `resolved` substituted `DEFAULT_TARGET` on parse failure (`from-head-index.ts`).
- Outcome: NOT_REPRODUCED for disagreement on the current source. Runtime probes never observed a post-bootstrap `hello.arguments_invalid`.
- Limits: no mutation that makes the two calls see different argv. Handler still contains `as unknown as Record<string, unknown>` — pre-existing, not this delta.
- NOT_REPRODUCED extras: source comparison; untested: injected divergent argv inside `main`.

### M-A-12 — Recovery text and `--help`

- Hypothesis: a rejected operator is given a remedy that names the wrong actor, workspace, or a command that cannot be followed.
- Attacked contract: stateful CLI/recovery row; spec §6 remedy as lever.
- Method: inspect `startup.failed.remedy` on rejection probes; run `--help` and `greet --help`.
- Observed remedy: `fix the arguments; see the command's --help`. `--help` emits a discovery run, command `greet`, intent “Emit one hello.greeting result for the requested target”, and schemas including `parley-vous.startup.failed`. The help stream does not mention `--name`. README listing 3 does. Remedy is writer-owned prose, not a generated shell command with owner/workspace/checkout/role.
- Outcome: NOT_REPRODUCED for a mismatched generated recovery command. The operator who follows only `--help` does not learn the `--name` flag from that stream.
- Limits: spec §4.2 requires command and schema lines, not a flag manual. I do not raise a finding for help omitting flags. Recorded as a coverage note for the recovery row.
- Artifacts: `cli/discovery-help/stdout`, `cli/greet-help/stdout`, rejection stderr files.

### M-A-13 — Flag-like `--name` value

- Hypothesis: `--name --nope` is treated as a missing target or unrecognised flag.
- Method: packed CLI `greet --name --nope`.
- Outcome: NOT_REPRODUCED. Exit 0, `resolved.target` `--nope`, doctor passed. The parser treats any non-empty next token as the target. README does not claim otherwise.
- Limits: POSIX option parsing is not the documented grammar.

### M-A-14 — Discovery still works after the argument-check move

- Hypothesis: `--schema` / `--help` now fail because `interpretGreet` sees discovery flags.
- Method: `--schema`, `--help`, `greet --schema`, `greet --help`.
- Outcome: NOT_REPRODUCED. All exit 0, doctor passed. Writer consumes discovery flags before `resolved`.
- Artifacts: corresponding `cli/` dirs.

### M-A-15 — Example `tsc` (faulty probes retained)

- Hypothesis: example TypeScript fails its own tsconfig.
- Method 1: `bunx tsc -p tsconfig.json` in scratch `examples/hello/typescript` without installing `parley-vous`. Exit 1: cannot find `parley-vous/write`. FAULTY SETUP, not a product result.
- Method 2: same command in the packed consumer `tool/` dir. Exit 2: cannot find type definition file `bun-types`. FAULTY SETUP: consumer install does not add `bun-types`.
- Outcome: INCONCLUSIVE as a product typecheck. Root `bun run typecheck` does not include the example.
- Artifacts: `example-tsc.*`, `example-tsc-consumer.*`.
- Correction: neither failure is diagnostic of the example’s types.

### M-A-16 — Repository conventions

- Hypothesis: the delta violates local import/ownership/cohesion rules or skipped the native checks.
- Method: read Agents.md checks; run the focused test, `bun run check`, `bun run typecheck`. Native reviewer provider: not invoked; unavailable provider is not claimed. Lint: repository gate named in Agents.md is those three commands, not a separate lint script in root `package.json`.
- Outcome: NOT_REPRODUCED for a skipped native check. Delta stays in the example, its test, README, and CHANGELOG. `interpretGreet` is the single parser owner for success and rejection.
- Limits: no ESLint run; none is named in root scripts. Example `as unknown as` cast remains from before this delta.

### M-A-17 — Identity proof interrupt

- Hypothesis: an incomplete greet can be reported as a verified `inv` match or a definitive mismatch.
- Method: NOT_ATTEMPTED. Greet completes in milliseconds; I did not insert a clock/transport seam or kill mid-run.
- Outcome: NOT_ATTEMPTED.
- Limits: identity row interrupt clause untested.

### M-A-18 — From-head defaulting of a rejected parse

- Hypothesis: current head still maps a failed parse to target `world` in `resolved`.
- Method: SOURCE of from-head `resolved` callback vs current `interpretGreet`; EXECUTED current rejections.
- Outcome: NOT_REPRODUCED on the candidate. From-head source did substitute `DEFAULT_TARGET` when parse failed. Current `resolved` throws. Current rejections leave no receipt.
- Limits: I did not rebuild and execute the from-head binary in this round.

## Findings

### M-F-1 — Example supplies `inv` without documenting its derivation

- Related claims/contracts: spec §2.2 “a program that supplies `inv` MUST document its derivation and its scope”; case acceptance “Spec §2.2: a supplied inv is derived from the normalised interpretation and documented.” README sentence added by the delta mentions `inv` without the derivation.
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence:
  - EXECUTED success bootstrap carries `inv` (`cli/greet-name-world/stdout` line 1; `inv-recompute.json` match).
  - `repo:examples/hello/typescript/README.md#L62@02dce49d50a6f0f4ff511cb1f5a1856e96987a62` says a rejected call does not share the successful greet’s `inv`, and that resolved records the defaulted target. It does not state SHA-256, the preimage `{ tool, v, command, resolved, inputs }`, or a pointer to the package derivation. The page’s only SHA-256 is the wasm pin (L16).
  - `repo:examples/hello/typescript/src/index.ts#L68-L70@26f4da9551d0157544a2ddbbb8a136553d1fcb57` comments that the resolved target enters `inv`; no derivation.
  - `repo:packages/parley-vous/src/write/inv.ts#L1-L8@2541a5026fc7ac605ba53dc03d08d237888472f6` and `repo:packages/parley-vous/README.md#L237-L261@cf297257275855203ffcb2bf17d48b80ac7a068d` document the writer derivation. The example page does not cite them.
  - CHANGELOG Unreleased example entry does not document `inv`. PR 664 body does not document `inv`.
- Impact: trigger → a reader of a successful hello-typescript receipt, or a consumer following `examples/hello/typescript/README.md`, tries to recompute or explain `inv` → affected audience: operators and consumers named in the case header → consequence: they cannot reconstruct the identity from the program’s documentation, which spec §2.2 requires of any program that supplies `inv`. Runtime identity on the probed success paths matched the writer derivation; the defect is the missing documentation, not a wrong digest.
- Severity: MODERATE. Meaningful bounded impairment of identity evidence for this example. Not HIGH: probed `inv` values were consistent and recomputable once the package derivation is known from elsewhere.
- Prevalence: every successful greet and discovery run in M-A-6/M-A-14 supplied `inv`. Documentation gap is constant for this example’s published page.
- Origin: PRE_EXISTING as to supplying `inv` without example-level derivation docs (from-head README also lacked them). EXPOSED by the delta README sentence that now talks about `inv`.
- Intentionality: UNKNOWN. The delta comment cites spec §2.2 for interpretation entering `inv`; it does not claim the derivation is documented on the example page.
- Disclosure: UNDISCLOSED to consumers of the example README. DISCLOSED to readers of `packages/parley-vous/README.md`, which this example page does not send them to for `inv`.
- Disposition: REQUIRED_REPAIR. CONFIRMED contract violation of spec §2.2 MUST and of a recorded acceptance criterion. I do not prescribe the repair text.
- Decision relevance: acceptance criterion §2.2 documentation. Front office decides whether a pointer to the package derivation would satisfy “documented”.
- Next check: after any documentation change, confirm the example page either states the derivation and scope or cites the writer’s documented derivation, and that the cited derivation still matches a recomputed success `inv`.

No other CONFIRMED product finding. Runtime §3.2 and §5 attacks did not land on this packed binary.

## Faulty-probe corrections

1. Example `tsc` in the workspace example directory failed because `parley-vous` was not installed there. Not a candidate defect.
2. Example `tsc` in the packed consumer failed because `bun-types` was not installed there. Not a candidate defect.
3. First identity shell aborted on the absent sealed wasm and on zsh `status`. Setup failure; later identity pass completed.

Original faulty outputs retained.

## Coverage matrix (stateful code review)

| Row | Status | Attempt IDs | Asserted property | Code or log | Outcome | Material untested |
| --- | --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | — | Example CLI has no poll/retry loop | `src/index.ts` | — | — |
| Saved positive evidence | INAPPLICABLE | — | No saved-receipt reuse or readiness latch in the example; each probe used a fresh run dir | probe runner | — | Retention deleting older receipts after count 10 was not exercised |
| Identity, switch, or readiness decisions | EXERCISED | M-A-6, M-A-8, M-A-11, M-A-17 | Head `resolved` is the defaulted interpretation; `inv` matches writer derivation over that resolved; rejection leaves no `inv` | `cli/summary.json`, `cli/inv-recompute.json`, `writer-session.ts` `resolveInvocation` | NOT_REPRODUCED for wrong identity on probed argv; interrupt NOT_ATTEMPTED | Kill/interrupt before head write; independent SHA-256 without `computeInv`; secret redaction |
| CLI and recovery commands | EXERCISED | M-A-5, M-A-7, M-A-12, M-A-14 | Parser-to-result wiring on packed process; rejection remedy inspected; discovery still runs | `cli/*/observed.json`, help stdout | Success and rejection wiring held; remedy is writer prose pointing at `--help`, which does not name `--name` | Generated recovery commands with owner/workspace/checkout/role: none emitted. Operator acting for another owner: N/A, local CLI |
| Repository conventions | EXERCISED | M-A-2, M-A-3, M-A-4, M-A-16 | Native checks named by Agents.md | test/check/typecheck logs | Those three exited 0 | Example not in root typecheck; `bun run check` does not walk `examples/`; no separate lint script |

Material invariants with runnable verification that I did execute: packed build/run/doctor; rejection before bootstrap; resolved default; `inv` agreement on probed success paths.

## Limits and untried vectors

- DELTA_ANCESTOR: unchanged PR files outside the delta and its contracts were not fully re-audited.
- README listing 1 pack/`prepack` path not re-run; probes used the test’s `npm pack --ignore-scripts` path.
- Full `bun test` of the repository was not run; budget named the focused example test, check, and typecheck.
- CI status not used as a code oracle.
- No mutant trials.
- No interrupt of `inv` proof.
- `--name --name world`, repeated `--name`, Unicode names, and whitespace-only names were not probed.
- Handler throw after a successful `resolved` was not induced.
- I did not execute the from-head binary to re-show the old receipt-plus-default-`inv` failure.
- Scratch isolation is weak; results are local EXECUTED observations.
- `plain` is false; a brief opening remark is the only flourish.

Negative attempts certify only the method and conditions recorded above.
