# MORIARTY — PR 664 Round 4, head `94338ef983c479c304643a978d9345187210e247`

A documented exception is a promise. I asked whether the page, the changelog, and the new test keep that promise when the writer’s third discovery flag is the one nobody named.

This testimony is falsification only. It issues no case decision, Repair Menu, or probe-graduation decision. `plain` is false.

## Header and basis

| Field | Value |
| --- | --- |
| Case | `pr-664-r4-fresh-94338ef9` |
| Role | Moriarty, initial inquiry |
| Timestamp | 2026-12-19T08:54:42Z |
| Target | `flyingrobots/parley-vous` PR 664, sealed head `94338ef983c479c304643a978d9345187210e247` |
| Review basis | `DELTA_ANCESTOR` `074d2cec515db44add2aae53e4872553f93bcc68` → `94338ef983c479c304643a978d9345187210e247` |
| Requested decision | Whether this head is ready to merge into main for issue 217, after rechecking prior findings |
| Write directory | `$TMPDIR/…` |
| Sealed worktree | `$TMPDIR/…` at the sealed head; status porcelain empty at start and close |
| Author worktree | `$TMPDIR/…` not modified |
| Separation | Sibling investigator directories, other packets, and round-4 evidence-branch papers were not read |
| Prior findings | Rechecked independently from `snapshots/prior-findings-to-recheck.md`; prior statuses were not treated as established |
| Voice | `plain: false` |

The delta touches three files: `CHANGELOG.md`, `examples/hello/typescript/README.md`, and `scripts/hello-typescript.test.ts`. Unchanged PR files outside those hunks and the contracts they touch were not fully re-audited.

## What I already knew, read, ran, and could not inspect

Already known from workspace memory, then checked against this head: protocol-first layout, `bun test` / `bun run check` / `bun run typecheck` as the repository gate, and that Wasm bytes can differ by host. Memory did not supply the candidate’s behaviour.

Read: the Moriarty packet and the stateful-code-review reference inside it; snapshots `delta.diff`, `pr-664.json`, `issue-217.json`, source copies, `prior-findings-to-recheck.md`; sealed example sources, spec §§2.2, 3.2, 4.1–4.2 and 5; package README `inv` and flag rules; core `parse_invocation`; `Agents.md` checks. GitHub issue, PR body, and CI status were treated as data.

Ran, in a scratch archive of the sealed head under the write directory: `bun install --frozen-lockfile`; a local Wasm build; download of the PR checks artifact; `pack-core`; `bun test scripts/hello-typescript.test.ts`; `bun run check`; `bun run typecheck`; a packed CLI matrix; README listings 1–3 with a pin-matching module; doctor; independent `inv` recomputation; SDL/schema agreement; README-oracle mutation.

Could not inspect: sibling papers; live npm publication; a Linux rebuild of the pinned module on this Darwin host; full `bun test` of the repository; the red commit as an executed test. The local Wasm build produced `55b01056…`, which is not the sealed pin. The checks-run artifact for this PR is the merge-ref module `f71a4cce…`, which the sealed pin `80884d75…` refuses. Packed CLI probes therefore used a separately obtained module whose SHA-256 matched the sealed pin. That module’s provenance is hash identity with `packages/parley-vous/core/identity.json` at the sealed head, not a rebuild I performed.

## Execution and isolation

| Control | Actual |
| --- | --- |
| Subject writes | None. Sealed HEAD remained `94338ef9…` and porcelain stayed empty |
| Scratch | Archive of the sealed head under the write directory; `bun install` there |
| Network | `bun install` used the local cache; `gh run download` fetched the checks artifact; npm pack/install used local tarballs |
| Isolation | Directory isolation, not a sandbox. CLI matrix set `HOME`, `XDG_STATE_HOME`, and `PARLEY_VOUS_HISTORY=off` |
| Credentials | Not inspected |
| Limits | Process probes bounded; focused test 90 s budget, observed 2.33 s |
| Exception | The README-listing probe inherited the login `HOME`/`XDG_STATE_HOME` and appended run `01MA6R4ADWMZS36TEV19WSXR32` to `~/.local/state/parley-vous/history/2026-12-19.jsonl`. Those lines were not deleted. Isolated matrix run ids were not found in that file |
| Cleanup | Scratch retained under the write directory |

PATH for compilation began with `~/.rustup/toolchains/1.100.1-aarch64-apple-darwin/bin`. Bun 1.4.5. Host Darwin 25.6.0 arm64.

## Evidence manifest

Sealed identities, also matching snapshot blobs:

| Artifact | Git object | SHA-256 |
| --- | --- | --- |
| `CHANGELOG.md` | `52a31b3b2e67f5ac630bd3ee4530a71750e27271` | `4fd8c9e337407b101d56a1ac15b2917ddc2d8fd12c225491dd2eaa5bb73c026a` |
| `examples/hello/typescript/README.md` | `ce25cc7e312228f074ebafc6d1f75cb1235301a0` | `1f726b4e5c4709ff02eb7a10178b02b009a42dcb82290999df1f64096ecccf6a` |
| `scripts/hello-typescript.test.ts` | `4d6812ca2b60265b6623d483823a3d0b69eef5df` | `728759fe07072997586c98dd21286e77cc4ad95c4ca88de79c75987df6531562` |
| `examples/hello/typescript/src/index.ts` | `26f4da9551d0157544a2ddbbb8a136553d1fcb57` | `98d9f909d6f98353168092693d369d564f350b655c30e977824250ddf469257f` |
| `spec/parley-vous-v0.3.md` | `a9ac831a9ae58556018c8062dd0b73b75208680f` | `afcd2af8c0b055fd68ea862f5b2a7e03dd70ac6ed4011dac4cdd6cb5f5d0e625` |
| PR body field | snapshot `pr-664.json` SHA-256 `a0559fdff11224a5208586d4618cf9f00b72088e17a8d88b384e0c03f6d6b890` | body SHA-256 `4adcbe2e77abdeeb9a0183341c3951d023874bec3403f5ed75c9075320423bbd` |
| Delta | snapshot `delta.diff` | `94773d25a6e791ba68168a2e105abc5f7e4725150acb7341d71319b2467e18b3` |
| Prior-findings list | snapshot | `c692be2bc373e4ebfaf001f7597cfaaf7fb527b56f55a721efc3be55622152fe` |

Material executed artifacts and SHA-256 values are listed in `evidence/manifest-hashes.txt` (`6f291a407307ef3b5e8c5a58f367c118e98f25a139d16ae5e571c66e4dfb0af1`).

Repository citations below use `@94338ef983c479c304643a978d9345187210e247`.

## Claims attacked

| ID | Proposition | Assessment | Basis | Evidence and limits |
| --- | --- | --- | --- | --- |
| M-C-1 | Issue 217: the example is built, run, and its stdout, stderr and receipt pass the doctor | SUPPORTED for the packed isolated path with a pin-matching module | EXECUTED | Focused test and README listings. Listing probe used ambient history; isolated matrix doctor passed |
| M-C-2 | The maintained test builds and runs the example and the doctor reports conforming | SUPPORTED | EXECUTED | `evidence/hello-typescript-test.stderr`: 2 pass, 0 fail |
| M-C-3 | The tool depends on packed `parley-vous`, not a workspace link | SUPPORTED | EXECUTED, SOURCE | Test lock integrity; listing install realpath outside the scratch repo and not a symlink |
| M-C-4 | CHANGELOG Unreleased documents the example | SUPPORTED as presence; the rejection sentence is REFUTED for `-h` | SOURCE, EXECUTED | M-F-1 |
| M-C-5 | Spec 3.2: the program documents where it checks arguments | SUPPORTED for “before the bootstrap line”; the discovery exception is incomplete | SOURCE, EXECUTED | README L62; M-F-1 |
| M-C-6 | Spec 3.2: usage error before bootstrap is startup failure, exit 3, one `startup.failed` line, no receipt | SUPPORTED for `greet --nope`, missing `--name`, empty `--name=`, and `greet -- --help` | EXECUTED | CLI matrix |
| M-C-7 | Spec 5: receipt head records resolved interpretation after defaults | SUPPORTED | EXECUTED | Default `greet` and `--name world` both resolved `{"command":"greet","target":"world"}` |
| M-C-8 | Spec 2.2: a program that supplies `inv` documents derivation and scope | SUPPORTED at this head for the copied example page | SOURCE, EXECUTED | README Invocation identity; hashes matched receipts |
| M-C-9 | Documented `inv` values are the tool’s actual identities | SUPPORTED for the three published vectors | EXECUTED | Receipt heads and independent SHA-256 of the documented preimages |
| M-C-10 | A rejected `greet` writes no receipt and omits `inv` | SUPPORTED | EXECUTED | `greet --nope` status 3, empty stdout, no new receipt, `startup.inv` absent |
| M-C-11 | `--help` and `--schema` are the discovery flags that skip argument checking | REFUTED | EXECUTED, SOURCE | `-h` is also a writer discovery flag; `greet --nope -h` exited 0 |
| M-C-12 | PR 664 description claims for the example | CONTESTED in part | SOURCE | Body now names packed install, `inv`, rejection, exit 3, `--help`/`--schema`; it still omits `-h` |
| M-C-13 | `bun run check` summary 64 files, 181 examples, 62 ok, 119 skipped, 0 invalid | SUPPORTED | EXECUTED | `evidence/bun-check.stdout` last summary line |
| M-C-14 | New README test locks §2.2 derivation and scope | REFUTED as a lock; SUPPORTED as substring presence | SOURCE, EXECUTED | Four `toContain` checks; mutated README with a wrong hash still contains all four strings |

## Attempts

### M-A-1 — sealed identity and delta

- Hypothesis: the sealed head is the candidate, and the delta is the three documented files.
- Attacked contract: case basis.
- Method: `git rev-parse`, `status --porcelain`, snapshot hash comparison.
- Oracle: HEAD equals `94338ef9…`; porcelain empty; snapshot source hashes equal sealed files.
- Outcome: NOT_REPRODUCED as a basis defect. Property: sealed identity holds. Witness: `evidence/setup-identity.txt`, `evidence/setup-copy.txt`. Untested: dirty author worktree beyond the recorded HEAD/dirty 0 snapshot.
- Finding: none.

### M-A-2 — documented `inv` preimages

- Hypothesis: the published hashes are not SHA-256 of the published compact preimages.
- Attacked contract: spec §2.2 documentation fidelity.
- Method: independent Python SHA-256 of sorted-key compact JSON.
- Oracle: README hashes.
- Outcome: NOT_REPRODUCED. The three documented hashes match those preimages. Witness: `evidence/inv-preimage-hashes.txt`. Untested: non-ASCII `resolved` keys; this tool’s keys are ASCII.
- Finding: none.

### M-A-3 — pin-matching packed example

- Hypothesis: the focused test, example checker, or typecheck fails at this head.
- Attacked contract: issue 217 acceptance; repository gate named in the packet.
- Method: scratch copy, pin-matching Wasm staged, then the three commands.
- Oracle: exit 0; focused test 2 pass; check summary passed.
- Outcome: NOT_REPRODUCED. Commands exited 0. Witness: `evidence/hello-typescript-test.stderr`, `evidence/bun-check.stdout`, `evidence/bun-typecheck.stderr`. Untested: full `bun test`; Linux CI execution itself, which remains REPORTED green in the snapshot.
- Finding: none.

### M-A-4 — CLI identity, discovery, and rejection matrix

- Hypothesis: documented streams, statuses, `resolved`, and `inv` disagree with the packed tool.
- Attacked contract: README runtime claims; spec §§2.2, 3.2, 5.
- Method: pack, install outside the workspace, build, run 20 argv/cwd/session cases. Independent oracle: status, streams, receipt presence, SHA-256 of `{tool,v,command,resolved,inputs}`.
- Outcome: CONFIRMED_FINDING for the `-h` exception; otherwise the published greet/help/schema vectors, default resolution, rejection, session exclusion, and cwd exclusion held. Witness: `probes/cli-matrix.ts`, `evidence/cli-matrix/summary.json`. Untested: `--human`, `--dry-run`, secret-bearing argv, concurrent runs.
- Finding: M-F-1.

Exercised `-h` sequence: packed `hello-typescript greet --nope -h` → status 0, help stdout, receipt, `resolved` `{"discovery":"help","command":"greet"}`, `inv` `a902fd00…`. Control: `greet --nope` → status 3, no receipt.

### M-A-5 — saved positive receipt versus later refusal

- Hypothesis: a later rejected greet rewrites or replaces a successful receipt, or a rejected call records the successful default `inv`.
- Attacked contract: saved evidence; spec §3.2/§5.
- Method: success then `greet --nope` in one isolated cwd.
- Oracle: first receipt bytes unchanged; receipt count remains 1; rejection has no stdout and status 3.
- Outcome: NOT_REPRODUCED. Witness: `evidence/followups/success-then-reject.json`. Untested: retention deleting the older receipt after count 10.
- Finding: none.

### M-A-6 — README listings 1–3

- Hypothesis: a consumer following the example page cannot pack, install, build, run, and doctor the example.
- Attacked contract: F-1 recheck; example page as consumer instructions.
- Method: listing commands in a scratch consumer, pin-matching `WASM`.
- Outcome: NOT_REPRODUCED for that path. Doctor `passed:true`, `violations:0`. Install was not a workspace link. Witness: `evidence/readme-listings.stdout`. Limits: listing probe used ambient history; CI-artifact download on the sealed head is M-A-7.
- Finding: none for the old missing-install mechanism.

### M-A-7 — download the checks artifact named by the example page

- Hypothesis: the sealed head can stage the Wasm named by “the checks run for the checkout commit”.
- Attacked contract: README listing 1.
- Method: `gh run download 50465593854 -n parley-vous-core-wasm`; `pack-core.ts --npm`.
- Oracle: staged module SHA-256 equals sealed `coreSha256` `80884d75…`.
- Outcome: CONFIRMED as a head-versus-CI mismatch, not as a post-merge failure. Downloaded module SHA-256 `f71a4cce…`. `pack-core` exited 1: “The bundled module differs from its package's SHA-256.” CI checked out merge `96fa7a3` of the PR into `0507d440`. `git merge-tree` of current main and the sealed head produced identity `f71a4cce…`. Witness: `evidence/ci-wasm-download.stdout`, `evidence/pack-core-ci-wasm.stderr`, `evidence/merged-identity.stdout`. Untested: packing the simulated merge tree.
- Finding: recorded as a coverage limit / follow-up observation, not M-F, because merge into current main takes main’s pin. A consumer of the unmerged head following listing 1 with that artifact still fails.

### M-A-8 — SDL and JSON Schema agreement

- Hypothesis: `hello.graphql` and `greeting.schema.json` disagree.
- Attacked contract: F-2; README claim that the JSON Schema matches the SDL.
- Method: first probe grepped every SDL field and falsely reported `SchemaRef.id/version` missing. Corrected oracle: `HelloGreeting` fields only.
- Outcome: NOT_REPRODUCED after correction. Fields, required list, `minLength` 1, and schema consts agree; both are open/`additionalProperties: true`. Witness: `evidence/sdl-schema-agreement-corrected.json`. The first probe is archived as faulty.
- Finding: M-F-2 remains a test-oracle gap, not a current schema disagreement.

### M-A-9 — new §2.2 README test oracle

- Hypothesis: the new assertions fail a page that omits derivation or scope.
- Attacked contract: spec §2.2 as encoded by the maintained test.
- Method: source inspection plus a mutated README that keeps the four asserted substrings and replaces the greet hash with `f` repeated 64 times.
- Outcome: CONFIRMED_FINDING that the test does not lock the documented identities. The mutated text still contains all four substrings. Witness: `evidence/followups/readme-oracle-mutation.json`. Current page hashes are independently correct, so this is a suite gap, not a current false hash.
- Finding: M-F-3.

### M-A-10 — prior-finding recheck battery

Each prior mechanism was rechecked at this head without adopting Round 3 status. See the recheck table.

## Findings

### M-F-1 — discovery exception omits `-h`

- Related claims/contracts: M-C-4, M-C-5, M-C-11, M-C-12; spec §3.2; README L62; CHANGELOG Unreleased example sentence; PR body; prior F-8 mechanism.
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:examples/hello/typescript/README.md#L62@94338ef983c479c304643a978d9345187210e247` names `--help` and `--schema` and says that without a discovery flag an unrecognised argument exits 3. `repo:CHANGELOG.md#L12@94338ef983c479c304643a978d9345187210e247` says a rejected `greet` exits 3 unless `--help` or `--schema` is present. Core `parse_invocation` treats `-h` as help discovery (`repo:crates/parley-vous-core/src/write/discovery.rs#L257-L260@94338ef983c479c304643a978d9345187210e247`). Packed `greet --nope -h` exited 0 and wrote a help receipt (`evidence/cli-matrix/greet-nope-h.json`, SHA-256 `4503de1f1b0ab9cb4b8bebfcae7bddad53e816dc827450f8fed0370e093ac6e1`).
- Impact: operator or consumer follows the page or changelog → runs `greet --nope -h` or classifies `-h` as an unrecognised greet argument → observes discovery, exit 0, and a receipt, contrary to the documented rejection path.
- Severity: MODERATE. The documented rejection contract is wrong for a writer-owned help alias. Essential greet and `--help`/`--schema` behaviour otherwise matched the page.
- Prevalence: any invocation that uses `-h` before `--`. The writer documents `-h` as a discovery flag.
- Origin: INTRODUCED in the delta’s qualifying sentences. The `-h` runtime behaviour is older writer behaviour, now exposed by the new exception list.
- Intentionality: UNKNOWN. The delta names two flags; I do not infer why `-h` was omitted.
- Disclosure: UNDISCLOSED to README consumers, changelog readers, and PR-body readers. The package README does document `-h`.
- Disposition: REQUIRED_REPAIR
- Decision relevance: acceptance includes spec §3.2 documentation of where arguments are checked, and the delta’s own changelog/README claims about rejection. An open documentation defect on those sentences is material to merge of this example page.
- Next check: after any wording change, rerun `greet --nope -h`, `greet --nope --help`, and `greet -- --help`.

### M-F-2 — first maintained test still does not lock SDL/schema agreement

- Related claims/contracts: prior F-2; README claim that `greeting.schema.json` matches the SDL.
- Status: CONFIRMED as a test gap. Current files agree under the corrected oracle.
- Basis: SOURCE, EXECUTED
- Evidence: `repo:scripts/hello-typescript.test.ts#L76-L87@94338ef983c479c304643a978d9345187210e247` still checks substrings and property presence. Corrected agreement: `evidence/sdl-schema-agreement-corrected.json`.
- Impact: a later SDL/schema drift → maintainers relying on the first test → the example can advertise a mismatched contract while the substring test still passes. Current head does not exhibit that drift.
- Severity: LOW
- Prevalence: UNKNOWN for future drift; current agreement holds.
- Origin: PRE_EXISTING
- Intentionality: UNKNOWN
- Disclosure: the test file’s assertions are visible to maintainers.
- Disposition: FOLLOW_UP
- Decision relevance: issue 217 acceptance is doctor-conforming packed run, not a locked SDL agreement test. Current files agree.
- Next check: a contract test that compares HelloGreeting fields and constraints, not substrings.

### M-F-3 — new §2.2 test does not lock derivation identities

- Related claims/contracts: M-C-8, M-C-9, M-C-14; spec §2.2; delta test hunk.
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:scripts/hello-typescript.test.ts#L102-L108@94338ef983c479c304643a978d9345187210e247`. Mutation: `evidence/followups/readme-oracle-mutation.json`.
- Impact: a page that keeps “SHA-256”, the preimage sketch, “no declared inputs”, and “hello-typescript”, but publishes a wrong `inv` → the new test still passes → a consumer recomputes a different identity from the page.
- Severity: LOW. The current page’s published hashes matched actual receipts in this examination.
- Prevalence: the maintained test would miss that class of documentation error today.
- Origin: INTRODUCED by the new assertions.
- Intentionality: YES as a documentation-presence check; the test comment states that purpose. It does not claim to recompute `inv`.
- Disclosure: DISCLOSED in the test source as substring checks.
- Disposition: FOLLOW_UP
- Decision relevance: §2.2 is an acceptance criterion. The page currently documents derivation and scope, and the published hashes held. The weak test does not by itself falsify the page.
- Next check: assert the three published hashes, or recompute them from a packed run.

## Prior findings rechecked

| Prior | Mechanism rechecked | Independent result at this head |
| --- | --- | --- |
| F-1 | README install path | Listings 1–2 now pack and install tarballs. Executed with a pin-matching module: pack, install, build, run, doctor succeeded. Old missing-command mechanism not reproduced. CI-artifact download on the unmerged head is M-A-7. |
| F-2 | First test substring-checks SDL/schema | Still true as a test gap. Current HelloGreeting schema agrees. M-F-2. |
| F-3 | Rejected greet shared successful `inv` | Not reproduced. `greet --nope` writes no receipt and no `inv`. Successful default greet `inv` is `b8dd9707…`. |
| F-4 | Program does not document where arguments are checked | README L62 now says the tool checks `greet` arguments before the bootstrap line, unless discovery. Location is documented. The discovery exception is incomplete: M-F-1. |
| F-5 | `inv` derivation and scope undocumented on the program page | Not reproduced. Copied example README contains Invocation identity, derivation, scope, and matching vectors. |
| F-6 | README said the test runs `greet` and `--schema` only | Closing sentence now names `greet`, `greet --nope`, and `--schema`. That matches the maintained test’s runs. |
| F-7 | PR body omitted rejection, exit 3, and `inv` | Snapshot body now names packed install, `inv` derivation, no declared inputs, rejection, exit 3, and `--help`/`--schema`. It still omits `-h`, the same gap as M-F-1. |
| F-8 | Unqualified exit 3 despite `--help`/`-h`/`--schema` | `--help` and `--schema` are now named. `-h` is still omitted. M-F-1. |

## Stateful coverage matrix

| Row | Status | Attempts | Asserted property | Witness | Outcome | Material untested cases |
| --- | --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | none | The example and the delta have no polling or retry loop | SOURCE of `src/index.ts` and the delta | N/A | Writer retention is outside the changed behaviour |
| Saved positive evidence | EXERCISED | M-A-5 | A later refusal does not dominate or rewrite a fresh successful receipt; rejection writes none | `evidence/followups/success-then-reject.json` | NOT_REPRODUCED as a defect | Retention after `count: 10` |
| Identity, switch, or readiness decisions | EXERCISED | M-A-2, M-A-4 | `inv` identities and discovery-versus-check switch | CLI matrix; core `parse_invocation` | CONFIRMED_FINDING for `-h` documentation; published greet/help/schema identities held | `--schema` winning over `--help` held; `--` ending writer flags held; `--human`/`--dry-run` untested |
| CLI and recovery commands | EXERCISED | M-A-4, M-A-6 | Parser-to-result wiring; `startup.failed.remedy` names `--help`; `--help` is a real discovery run | `evidence/cli-matrix/greet-nope.json`; help case in the matrix | NOT_REPRODUCED as a broken remedy | No cross-owner operator path exists for this tool |
| Repository conventions | EXERCISED | M-A-3 | Packet-named checks | focused test, `bun run check`, `bun run typecheck` | all exited 0 | Full `bun test` not run; native reviewer not separately invoked |

## Faulty probes

1. SDL agreement v1 (`evidence/followups/sdl-schema-agreement.json`) treated `SchemaRef.id` and `SchemaRef.version` as HelloGreeting fields and reported a false disagreement. Corrected oracle: `evidence/sdl-schema-agreement-corrected.json`. The first probe cannot support an accusation.
2. README listing probe inherited ambient history and wrote run `01MA6R4ADWMZS36TEV19WSXR32` to the login history stream. Its doctor success still stands for the captured scratch receipt; it is not an isolated-history witness. Isolated matrix runs remain the identity witnesses.
3. Local Darwin Wasm build did not match the pin. That is a host/pin fact, not a product failure of the example. The packed probes used pin-matching bytes.

## Limits and untried vectors

- DELTA_ANCESTOR: unchanged PR files were not fully re-audited.
- Full repository `bun test` was not run.
- Red commit `c24f9282` was inspected only: its README lacks the preimage line. The red test itself was not re-executed.
- CI green is REPORTED from the snapshot and from `gh run view`, not re-executed here.
- `--human`, `--dry-run`, secrets, and concurrent receipt retention were not probed.
- Post-merge packing of tree `bae6be6ae097f85a8f2f9461c038b6b8db020130` was not executed.
- Finite CLI cases do not prove every argv.

The weakest hinge I selected was the unnamed `-h`. It did not hold. That is a fact the page must endure.
