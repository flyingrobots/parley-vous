# Blind pass — pr-664-r3-074d2cec

Combined Holmes+Moriarty labeled pass. No case verdict.

## Header

| Field | Value |
| --- | --- |
| Case | pr-664-r3-074d2cec |
| Timestamp | 2026-12-19T00:11:14-08:00 |
| Role | Combined Holmes+Moriarty blind code pass (`blind_pass`) |
| Target | `examples/hello/typescript` and the contracts named in the brief, at pinned head `074d2cec515db44add2aae53e4872553f93bcc68` |
| Requested return | Claims, findings, attempts, coverage limits. No case verdict |
| Sealed basis | Sealed tree `$TMPDIR/…` (no `.git`); bytes of all 1020 tracked files match `git show 074d2cec515db44add2aae53e4872553f93bcc68:<path>` from read-only `$TMPDIR/…` |
| Dirty/untracked inputs | `$TMPDIR/…` status empty at start and at 2026-12-19T00:11:14-08:00; HEAD `074d2cec515db44add2aae53e4872553f93bcc68`; branch `feat/217-hello-typescript-example` |
| Merge-base with `origin/main` | `b750163d0d185560352795f8d2fdf2c2d7791e2d` (`origin/main` recorded as `0507d440ae680ef42aba9169544f0288f15a2a97`) |
| Scope | Issue 217 intended behavior and spec §§2.2, 3.2, 5 as stated in the brief; the hello TypeScript example, its test, README, packed-artifact path, doctor check |
| Exclusions | Sibling testimony, prior rounds, GitHub review comments, Repair Menus, writes to `$TMPDIR/…` |
| Write locations | `$TMPDIR/…`, `$TMPDIR/…`, scratch `$TMPDIR/…` |
| Runtime | Darwin 25.6.0 arm64; bun 1.4.5; node v26.13.1; npm 11.20.0; python 3.9.6 |
| Wasm pin | SHA-256 `80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4` copied from front scratch; matches `packages/parley-vous/core/identity.json` `coreSha256` |
| Isolation | Scratch clone, isolated `HOME`/`TMPDIR`/npm cache under `$TMPDIR/…`. Not a sandbox. Network used for `bun install` (completed from cache in 429 ms) and `npm install` of local tarballs plus `ajv` |
| Author overlap | None observed. This pass did not author the candidate |
| Prior exposure | See Handling events |
| Voice | Literal records |

Changed files vs `origin/main` at the pin: `CHANGELOG.md`; `examples/hello/typescript/{README.md,package.json,schema/hello.graphql,src/greeting.schema.json,src/index.ts,tsconfig.json}`; `scripts/hello-typescript.test.ts`.

## Handling events

1. A glob of `$TMPDIR/…` listed sibling path names under `scratch/moriarty/`. File contents were not read. Investigation of that directory stopped.
2. Packet directory listing showed `holmes.md`, `moriarty.md`, `watson.md`. Those packet files were not read. Role briefs were read from `~/.cursor/skills/baker-street/`.
3. Front scratch listing was used only to locate the pinned wasm and to confirm the front clone HEAD.
4. No `prior/`, `FINDINGS_PROVISIONAL.md`, other investigator directories, or GitHub review comments were read.

## Reading and execution basis

Read: brief; baker-street `core.md`, `records.md`, `holmes.md`, `moriarty.md`, `stateful-code-review.md`, `SKILL.md`; sealed `AGENTS.md`; spec §§2.2, 3.2, 4.1–4.2, 5; hello example sources; `scripts/hello-typescript.test.ts`; writer `resolved` path; package README `inv` and flag rules; CI `checks` job staging of wasm before `bun test`.

Executed in scratch: `bun install --frozen-lockfile`; `bun test scripts/hello-typescript.test.ts`; README pack/install/build/run/doctor path; 25-case argv matrix; doctor on selected captures; example `tsc` with `bun-types`; repo `bun run typecheck` and `bun run check`.

Not executed: full `bun test`; `bun run generate` / Wesley lowering of `hello.graphql`; Linux; npm registry 404 without tarballs; mutation calibration.

Evidence root: `$TMPDIR/…`. Manifest: `MANIFEST.json` (refresh after this file is not included there).

Citations use git blob IDs at the pin.

## Claims

### H-C-1 Sealed tree identity

- Proposition: Every tracked file at `074d2cec515db44add2aae53e4872553f93bcc68` is present in the sealed tree with identical bytes, and the sealed tree has no extra files.
- Source: brief; sealed tree; `$TMPDIR/…`.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: identity comparison in scratch setup; hello-file SHA-256 matches in `evidence/blind/identities/source-hashes.txt`
- Reasoning: 1020 tracked files, 0 missing, 0 mismatches, 0 extras.
- Limits: Comparison used the local clone at `$TMPDIR/…`, not a second independent fetch.

### H-C-2 SDL result message

- Proposition: The tool declares one result message `hello.greeting@1.0.0` in Wesley SDL.
- Source: brief; `examples/hello/typescript/schema/hello.graphql`
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: repo:examples/hello/typescript/schema/hello.graphql#L26-L33@943da8acc5f1f341d5da271b1a50b6a03893d2c1
- Reasoning: The SDL object `HelloGreeting` carries `@parley_vous_message(id: "hello.greeting", version: "1.0.0", ...)`.
- Limits: Wesley generation of that SDL was not run. Runtime `--schema` advertises `src/greeting.schema.json`, which matched the advertised document in this pass.

### H-C-3 Packed artifact outside the workspace

- Proposition: `examples/hello/typescript` installs `parley-vous` from its packed tarball, outside the workspace, then builds.
- Source: brief; README; test
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: `evidence/blind/probes/readme-path/`; `evidence/blind/probes/hello-test/`
- Reasoning: README path produced `parley-vous-0.1.0.tgz` (prepack ran), consumer `node_modules/parley-vous` was a real directory outside the clone, lock `resolved` named the tarball. The repository test also passed and checked non-symlink install plus lock integrity.
- Limits: One macOS host. Test packs with `npm pack --ignore-scripts` after wasm is already staged; README packs with prepack. Both were executed.

### H-C-4 Successful greet and doctor

- Proposition: Built `greet --name world` writes bootstrap, `hello.greeting` with `hello, world` / `world`, `end` status 0, empty stderr, and the doctor reports passed.
- Source: README; test; brief
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: `evidence/blind/probes/readme-path/greet.stdout.jsonl`, `greet.receipt.jsonl`, `doctor.stdout.jsonl`
- Reasoning: Observed stdout events `run`, `result`, `end`; result schema `hello.greeting@1.0.0`; doctor summary `passed:true`, `violations:0`, `status:0`.
- Limits: One run. Doctor `partial:2` counts the tool-owned result copies, which the doctor does not fully validate.

### H-C-5 Discovery advertises the result schema

- Proposition: `--schema` advertises `hello.greeting@1.0.0` and the run passes the doctor.
- Source: test; spec §4.2
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: `evidence/blind/probes/matrix/discovery-schema/`; `evidence/blind/probes/inspect/advertised-hello.greeting.json`; doctor `discovery-schema`
- Reasoning: Advertised schema JSON equals `src/greeting.schema.json`. Doctor passed.
- Limits: `--help` was also executed and passed the doctor; help text is not the README's documented greet path.

### H-C-6 Usage error before bootstrap

- Proposition: A `greet` usage error found before the bootstrap line is a startup failure: exit 3, one `startup.failed` line, no stdout, no receipt.
- Source: spec §3.2; README; brief
- Assessment: SUPPORTED for the exercised argument errors that do not also carry a writer-owned discovery flag
- Basis: EXECUTED
- Evidence: matrix cases `greet-nope`, `greet-name-missing`, `greet-name-eq-empty`, `greet-name-empty-token`, `greet-extra-positional`, `greet-world-extra`; doctor summaries for those captures
- Reasoning: Each exited 3, wrote one `startup.failed` with `startup.arguments_invalid`, empty stdout, zero receipts. Doctor passed those startup captures.
- Limits: Finite argv set. Writer flags change the outcome (H-C-11). `unknown-command` (`nope` alone) also took this path because the tool has one command.

### H-C-7 Argument-check location is documented

- Proposition: The program documents where `greet` arguments are checked.
- Source: spec §3.2 MUST
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: repo:examples/hello/typescript/README.md#L62-L62@02dce49d50a6f0f4ff511cb1f5a1856e96987a62; repo:examples/hello/typescript/src/index.ts#L68-L75@26f4da9551d0157544a2ddbbb8a136553d1fcb57
- Reasoning: README and source state the check runs before the bootstrap line.
- Limits: Documentation of writer-owned flags is incomplete (H-F-2).

### H-C-8 Receipt head records resolved interpretation after defaults

- Proposition: The receipt head records the resolved interpretation after defaults.
- Source: spec §5; brief
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: default greet head `resolved: {"command":"greet","target":"world"}` with argv `["hello-typescript","greet"]`; explicit `--name world` head has the same `resolved`
- Reasoning: Omitted `--name` still records `target: world`.
- Limits: Observed heads only.

### H-C-9 `inv` follows the normalised interpretation

- Proposition: `inv` follows the normalised interpretation, so default `greet`, `greet --name world`, and `greet --name=world` share one identity, and `mars` does not.
- Source: spec §2.2; README; brief
- Assessment: SUPPORTED
- Basis: EXECUTED, INFERENCE
- Evidence: `evidence/blind/probes/matrix/comparisons.json`; `evidence/blind/probes/inspect/default-greet-inv.json`
- Reasoning: Independent SHA-256 of canonical `{tool,v,command,resolved,inputs:[]}` matched head `inv` `b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b` for the default greet. Same `inv` for equivalent world spellings. `mars` produced `58dbad704ef1f276378f3ee05e036862b024d54a4283f79a480317391e3d41e4`.
- Limits: No declared inputs. UTF-16 key-order edge names were not in this preimage.

### H-C-10 Example documents `inv` derivation and scope

- Proposition: This program documents `inv` derivation and scope (spec §2.2 MUST).
- Source: spec §2.2; brief
- Assessment: REFUTED for `examples/hello/typescript/README.md`; SUPPORTED for `packages/parley-vous/README.md` as the writer's derivation
- Basis: SOURCE
- Evidence: hello README line 62 mentions `inv` without derivation; package README "How this package derives `inv`" at blob `cf297257275855203ffcb2bf17d48b80ac7a068d`
- Reasoning: The hello program emits `inv`. Its own README does not state the preimage, hash, or scope. The writer package README does document the library derivation.
- Limits: Whether package documentation satisfies the hello program's MUST is a documentation-boundary question; the example text itself does not document derivation.

### H-C-11 README usage-error sentence holds whenever those tokens appear

- Proposition: An unrecognised argument, or `--name` with no target, writes one `startup.failed` line, no stdout, no receipt, exit 3.
- Source: README line 62
- Assessment: REFUTED
- Basis: EXECUTED
- Evidence: `greet --nope --help` and `greet --name --help` became discovery runs, exit 0, with receipts (`matrix/greet-nope-help`, `matrix/greet-name-help-as-value`)
- Reasoning: The writer recognises `--help` anywhere before `--` and sets it aside. Discovery then runs; the greet parser is not asked.
- Limits: Writer rule is documented in the package README. The hello README sentence is unqualified.

### H-C-12 Repository test covers the packed doctor path

- Proposition: `scripts/hello-typescript.test.ts` installs from the packed tarball outside the workspace, builds, runs `greet` and `--schema`, and checks both with the doctor; a rejected `greet --nope` exits 3 before bootstrap.
- Source: CHANGELOG; test source
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: `bun test scripts/hello-typescript.test.ts` — 2 pass, 0 fail, 58 expects, exit 0
- Reasoning: Observed pass on this host with staged pinned wasm.
- Limits: Test does not cover default omitted `--name`, `--name=`, extra positionals, omitted command name, or writer-flag combinations.

### H-C-13 Generated `Messages` types are used

- Proposition: The example uses generated `Messages` types from `parley-vous/write`.
- Source: CHANGELOG; README
- Assessment: SUPPORTED
- Basis: SOURCE; typecheck EXECUTED
- Evidence: `index.ts` imports `type Messages` and annotates `GREETING_SCHEMA` as `Messages.EmittedType`; consumer `tsc` with `bun-types` exit 0
- Reasoning: Compile succeeded. Runtime does not check `Messages`.
- Limits: Root `bun run typecheck` does not include `examples/`. Example `package.json` does not depend on `bun-types`.

### H-C-14 Default omitted name is a successful greet

- Proposition: `greet` with no `--name` applies default target `world`.
- Source: source `DEFAULT_TARGET`; README resolved-default sentence
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: `greet-default-omitted-name`; doctor passed
- Limits: README listing 3 shows `--name world`, not the omitted form.

## Findings

### H-F-1 Hello example does not document `inv` derivation and scope

- Related claims: H-C-9, H-C-10
- Contracts: spec §2.2
- Status: CONFIRMED
- Basis: SOURCE
- Evidence: hello README line 62; absence of derivation text under `examples/hello/typescript/`; package README derivation section
- Impact: A reader of the hello program who needs to recompute `inv` from the example's documentation → cannot find the preimage, hash, or scope there → §2.2 documentation obligation for this supplier is unmet in the example's own docs. Observed `inv` values themselves matched the writer derivation.
- Severity: LOW. Documentation gap; identity bytes were consistent in the exercised runs.
- Prevalence: Present on every successful hello run that supplies `inv` (observed on greet, discovery, help).
- Origin: INTRODUCED
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED in the example README; DISCLOSED in `packages/parley-vous/README.md` for the writer library
- Disposition: FOLLOW_UP
- Decision relevance: Spec §2.2 MUST is in the brief's intended behavior. The observed `inv` computation followed the normalised `resolved` object. This finding is about the example's documentation, not a mismatched digest.
- Next check: Whether the case treats the writer package README as the hello program's `inv` documentation.

### H-F-2 Hello README usage-error sentence is unqualified

- Related claims: H-C-6, H-C-11
- Contracts: README line 62; spec §3.2 documentation of where arguments are checked; spec §4.2 discovery
- Status: CONFIRMED
- Basis: EXECUTED
- Evidence: `greet --nope` → exit 3, one `startup.failed`; `greet --nope --help` → discovery, exit 0, receipt written; `greet --name --help` likewise discovery
- Impact: A caller who adds `--help` to a bad greet, following an unqualified README sentence → expects exit 3 and no receipt → receives help output and a receipt. Writer flag rules are documented in the package README.
- Severity: LOW. Discovery succeeding is protocol-conformant; the hello sentence overstates.
- Prevalence: Any argv that includes `--help`, `-h`, or `--schema` before `--` together with a greet usage error (observed for `--help`).
- Origin: INTRODUCED
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED in the hello README; DISCLOSED in the package README flag section
- Disposition: FOLLOW_UP
- Decision relevance: Documented greet errors without writer flags matched §3.2 in the exercised cases.
- Next check: Qualify the README, or document that writer flags are taken first.

No behavioral mismatch was confirmed for the packed greet/doctor path, defaulted `resolved`/`inv`, or usage errors without writer flags.

## Attempts

### M-A-1 Repository hello test

- Hypothesis: The maintained test fails on this pin.
- Contract: issue 217 packed install, run, doctor
- Method: `bun test scripts/hello-typescript.test.ts` in scratch clone, wasm staged, isolated HOME/TMPDIR
- Oracle: test assertions
- Outcome: NOT_REPRODUCED
- Findings: none
- Artifacts: `evidence/blind/probes/hello-test/`
- Limits: Needs staged wasm. Does not certify untested argv.

### M-A-2 README packed path

- Hypothesis: Following the example README fails to produce a doctor-passing greet.
- Contract: README listings 1–4
- Method: pack-core, `npm pack` with prepack, consumer install of both tarballs, `bun run build`, `greet --name world`, doctor from repo root
- Outcome: NOT_REPRODUCED
- Artifacts: `evidence/blind/probes/readme-path/`
- Limits: One host. `ajv` resolved during consumer install.

### M-A-3 Usage errors without writer flags

- Hypothesis: Bad greet argv bootstraps or exits other than 3.
- Contract: spec §3.2; README
- Method: matrix cases listed in H-C-6; doctor on captures
- Oracle: exit 3, one stderr `startup.failed`, empty stdout, no receipt
- Outcome: NOT_REPRODUCED
- Artifacts: `evidence/blind/probes/matrix/`; `evidence/blind/probes/doctor-matrix/`
- Sequence: each listed argv in a fresh cwd
- Asserted property: §3.2 startup failure shape
- Witness: case stdout/stderr and doctor summaries, exit 0
- Untested boundary: concurrent runs, unwritable receipt dirs, signals

### M-A-4 Resolved default and `inv`

- Hypothesis: Default greet records unresolved argv or a different `inv` from explicit `--name world`.
- Contract: spec §§2.2, 5
- Method: run default, `--name world`, `--name=world`, omitted command; recompute SHA-256 of canonical preimage in Python
- Outcome: NOT_REPRODUCED
- Artifacts: `comparisons.json`, `default-greet-inv.json`
- Sequence: those four invocations
- Asserted property: `resolved.target` is `world` after default; `inv` equal across equivalent spellings; independent digest matches
- Witness: receipt heads and `default-greet-inv.json`
- Untested boundary: declared inputs; secret redaction (tool declares none)

### M-A-5 Writer discovery flags with bad greet argv

- Hypothesis: README usage-error sentence holds when `--help` is also present.
- Contract: README line 62; writer flag rule
- Method: `greet --nope --help`, `greet --name --help`
- Oracle: README sentence
- Outcome: CONFIRMED_FINDING
- Findings: H-F-2
- Artifacts: those matrix cases; doctor passed the discovery runs
- Limits: Shows README overstatement, not a §4.2 discovery failure.

### M-A-6 `inv` documentation inspection

- Hypothesis: The hello program documents `inv` derivation and scope.
- Contract: spec §2.2
- Method: read hello README, source comments, package README
- Outcome: CONFIRMED_FINDING
- Findings: H-F-1
- Artifacts: sealed sources
- Limits: SOURCE only for the documentation claim.

### M-A-7 `--schema` payload vs source schema

- Hypothesis: Advertised `hello.greeting` schema drifts from `src/greeting.schema.json`.
- Contract: issue 217 declaration; §4.2
- Method: parse `--schema` stdout
- Outcome: NOT_REPRODUCED
- Artifacts: `inspect/advertised-hello.greeting.json`
- Limits: SDL file itself was not lowered by Wesley in this pass.

### M-A-8 One-command omitted name and `nope`

- Hypothesis: Omitting `greet` fails, or `nope` is `startup.unknown_command`.
- Contract: writer one-command rule; hello parser
- Method: argv `[]`, `--name world`, `nope`
- Outcome: NOT_REPRODUCED as a hello greet failure. Empty argv greets `world`. `nope` is `startup.arguments_invalid` because the single command may be omitted and `nope` is then an unrecognised greet argument.
- Limits: Spec does not define command selection. Hello README examples always name `greet`.

### M-A-9 Node execution of `dist/hello.js`

- Hypothesis: README/Bun build cannot run under Node.
- Method: `node dist/hello.js greet --name world`
- Outcome: NOT_REPRODUCED. Exit 0, same greet identity, doctor passed on this Node v26.13.1.
- Limits: Not a documented path. `--target=bun` build.

### M-A-10 Doctor setup correction

- Hypothesis: Matrix captures fail the doctor.
- Method: first invocation used the wrong cwd and crashed `ENOENT scandir 'schemas'`
- Outcome: BLOCKED on the first setup; after rerun from the repository root, selected captures passed
- Artifacts: `evidence/blind/probes/doctor-matrix-failed-setup/` (faulty probe); `evidence/blind/probes/doctor-matrix/`
- Limits: Faulty probe is archived and is not a product regression.

### M-A-11 Example typecheck

- Hypothesis: Example TypeScript does not typecheck against installed `parley-vous`.
- Method: consumer `tsc -p tsconfig.json` after adding `bun-types`
- Outcome: NOT_REPRODUCED (exit 0)
- Limits: Documented install does not add `bun-types`. Without it, `tsc` fails TS2688.

## Stateful coverage matrix

| Row | Status | Attempts | Property | Outcome | Untested |
| --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | — | Hello CLI has no poll/retry loop | — | — |
| Saved positive evidence | NOT_EXERCISED | — | Later refusal dominating a saved receipt | — | Retention/revocation not in this example's intended path |
| Identity, switch, or readiness | EXERCISED | M-A-4 | `inv` owner is writer; hello supplies `resolved`; independent digest | NOT_REPRODUCED mismatch | Key-order names; inputs |
| CLI and recovery commands | EXERCISED | M-A-1, M-A-2, M-A-3, M-A-5 | Parser-to-result; complete process; doctor | Mixed; see attempts | `--human` doctor; recovery commands N/A |
| Repository conventions | EXERCISED | typecheck, `bun run check`, hello test | Native checks named in AGENTS.md for this slice | hello test, typecheck, check passed | Full `bun test` not run |

## Faulty probes

- Doctor from a non-repository cwd: `doctor.crashed` / missing `schemas`. Archived under `doctor-matrix-failed-setup`. Corrected reruns are the ones cited.

## Coverage limits

- Full `bun test`, `cargo` suites, and wasm rebuild were not run. Wasm bytes were the pinned module copied from front scratch.
- Wesley generation of `schema/hello.graphql` was not run.
- Linux, oldest Bun 1.2.5, and Node 22 were not run. Node v26.13.1 happened to run the Bun-targeted build here.
- npm registry 404 claim without tarballs was not executed.
- Finite argv matrix; not a proof for all Unicode names, `--`, or combined writer flags (`--schema` with bad greet was run and became schema discovery).
- `bun run check` does not walk `examples/`.
- Isolation is directory and environment isolation, not a sandbox. Network was available.
- Sibling scratch names were listed once; contents unread.
- GitHub issue 217 body was not fetched; intended behavior was taken from the brief.

## Next checks (not a verdict)

- Decide whether H-F-1 is satisfied by the writer package README.
- Qualify the hello README usage-error sentence against writer flags.
- Run full `bun test` at this pin if the case needs the repository gate.
