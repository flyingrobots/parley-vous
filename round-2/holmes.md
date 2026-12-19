# HOLMES testimony

Case: `baker-street-pr679-r2`  
Role: Holmes  
Phase: initial inquiry, fresh context  
Voice: plain  
Timestamp: 2026-12-19T11:26:15Z  
Examined HEAD: `44474dc5d40273a83ff104c4f7803124400628a2`  
Tree: `f94128368897bba32a98aa7ed9509584c294cceb`  
Base / merge-base: `8cb135f478d43d732103760c77714a400ac5fa15`  
Worktree: `$TMPDIR/…` (read-only)  
This paper does not issue a case decision or a Repair Menu.

## Exposure declaration

Read:

- packet `$TMPDIR/…`
- Baker Street `SKILL.md` and the packet’s shared rules, records, Holmes brief, and stateful-code-review reference
- allowed issue, PR-metadata, diff, and CI snapshots under `$TMPDIR/…`
- candidate `Agents.md` and source at the sealed HEAD
- workspace memory topic files named in the session index, then checked against the sealed tree

Not opened:

- `$TMPDIR/…`
- `$TMPDIR/…` except this role directory
- `$TMPDIR/…`
- GitHub comments, reviews, or any Baker Street case comment on pull request 679
- CodeRabbit or other bot findings
- sibling investigator output

The allowed CI snapshot `check-runs.json` includes a CodeRabbit check-run whose output title is “Finished” and whose summary begins “Result: Success - Review completed”. That status line was visible as CI snapshot content. No CodeRabbit review body or finding was opened.

GitHub API use was limited to artifact metadata and artifact download for the sealed HEAD and the base commit. No pull-request comment or review endpoint was called.

Author overlap: none. This investigator did not write pull request 679.

Prior knowledge: workspace notes on repository architecture and checks. Those notes were not treated as evidence of this candidate.

HEAD was `44474dc5d40273a83ff104c4f7803124400628a2` at start, after probes, and at freeze. `git status --porcelain` on `$TMPDIR/…` was empty at those checks.

## Reading and execution basis

Standard tier. Inspection plus bounded probes in `$TMPDIR/…`. The subject worktree was not edited, committed, or pushed.

Runtime observed:

- Bun 1.4.5
- rustc 1.100.1 (`20ddd0171`, 2026-11-25) with `PATH` starting at `~/.rustup/toolchains/1.100.1-aarch64-apple-darwin/bin`
- host Python 3.9.6
- worktree already had `node_modules` and a gitignored `packages/parley-vous/core/parley-vous.wasm`

Network: GitHub artifact API only, with `HOME=~` and the named XDG / `GH_CONFIG_DIR` values.

Isolation: scratch is not a sandbox. Probe scripts imported the candidate’s reader and loader. Writes were confined to the case scratch directory, process temp dirs under that scratch, and `CARGO_TARGET_DIR` in scratch. Credentials were not inspected.

The pin oracle is the Linux CI `parley-vous-core-wasm` artifact, not a local macOS rebuild. No macOS Wasm rebuild was used as that oracle.

## Evidence identities

Allowed snapshots, SHA-256:

| Locator | SHA-256 | Bytes |
| --- | --- | --- |
| `evidence/issue/issue-466.json` | `7f3def8ec026915956c635ba2fe1e1da90fc4fbbb3ca51129fab06b70bdfff54` | 2444 |
| `evidence/issue/intended-behavior.md` | `3d630cdcb97833fbeb482d8a6174c3771ba4082eab0cbf33a7179d3cd1ad6ac9` | 916 |
| `evidence/pr/pr-679.json` | `bb62bb4b2d070a33ba708940847f6db4bbea2f32dba34e093b698aee7d90545b` | 1625 |
| `evidence/pr/body.sha256` | `65f3a2908815e6d91ef586a34bbd224badd3f91f5c75aa05ccc209088c919c69` | 65 |
| PR body text from `pr-679.json` | `f0cb4124e648b6438b6e2a3b9fb981911633c6fd302f90f579f970e2d4944974` | matches recorded body digest |
| `evidence/diff/base-to-head.diff` | `4eadd3ebdc9fb3a390aa7dba313d45f3d98e98767041b1160e5a4b6e5a077f86` | 18184 |
| `evidence/ci/artifacts.json` | `99d10237a44b4084e2c665e11db5301c1a29b10c392c83edf04f37dbcbfa1f4d` | 713 |
| `evidence/ci/check-runs.json` | `c5d5d17a567dd967c4a75c1fa8a588fd809a961a5821ec255c53d36f4e689d97` | 47503 |
| `evidence/ci/pr-checks.txt` | `19d8a38e8be0cf324ab8157a979d5e18791971d4683806363affc76ac83f2747` | 1566 |
| `evidence/ci/run-50478166605.json` | `3ab7f57ece77667bca4c095f87789fd58b7cf8d76d7966f9c67a891bf8ac7563` | 201 |
| `evidence/ci/wasm-artifact-sha256.txt` | `970cb4eb9a9ede5370871dae103df4e9b3e9472e4501c52d32374dc96b5787ba` | 143 |

The CI file `wasm-artifact-sha256.txt` is REPORTED. The digest below was recomputed from a download performed in this inquiry.

HEAD artifact downloaded in this inquiry:

- artifact id `17306515289`, name `parley-vous-core-wasm`
- workflow run `50478166605`, `head_sha` `44474dc5d40273a83ff104c4f7803124400628a2`
- zip SHA-256 `bd7e8b19565787ed79350f462e0c4fd5169bdb4dd1b4f8fa48a517c5ac9ac120`, 726010 bytes
- extracted `parley_vous_wasm.wasm` SHA-256 `847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f`, 2187344 bytes

Base artifact downloaded for comparison only:

- run `50475570159` on `8cb135f478d43d732103760c77714a400ac5fa15`
- artifact id `17305131353`
- extracted Wasm SHA-256 `8451bc5b0fcd281d66dc569f01786f4398664193aad4261ec8f6f9492a6c85aa`, matching the base pin

Changed blobs at HEAD match `evidence/diff/blob-ids.txt`.

Replay hashes: `$TMPDIR/…`.

## Runtime owner of the changed behavior

Issue 466 cites an old `packages/parley-vous/src/read/query.ts` line. At this HEAD, `queryReceipts` plans the question and then calls `rankedWithCore`. `recordRead` loads `packages/parley-vous/core/parley-vous.wasm` through `loadBundledCore` and sends `javascriptNumbers: true`.

Citations:

- `repo:packages/parley-vous/src/read/query.ts#L444-L455@44474dc5d40273a83ff104c4f7803124400628a2`
- `repo:packages/parley-vous/src/core/reader-session.ts#L32-L41@44474dc5d40273a83ff104c4f7803124400628a2`
- `repo:crates/parley-vous-core/src/read/reply.rs#L136-L140@44474dc5d40273a83ff104c4f7803124400628a2`
- `repo:crates/parley-vous-core/src/read/respond.rs#L42-L63@44474dc5d40273a83ff104c4f7803124400628a2`
- `repo:crates/parley-vous-core/src/read/respond.rs#L129-L167@44474dc5d40273a83ff104c4f7803124400628a2`

The TypeScript warning constants remain exported. Warning construction for a recorded read is in the core JavaScript profile. The native exact profile does not emit `read.number_unrepresentable`.

`is_held_back` is exactly `BeyondReaderLimit | NumberUnrepresentable` (`repo:crates/parley-vous-core/src/read/defect.rs#L147-L149@44474dc5d40273a83ff104c4f7803124400628a2`). The candidate now filters each warning to its own code.

Identity owner:

- pin file `packages/parley-vous/core/identity.json`
- canonical reader `loadVerifiedCore` / `loadBundledCore` in `packages/parley-vous/src/core-loader.ts`
- pack check `scripts/pack-core.ts` / `scripts/core-artifact.ts`
- checks job downloads `parley-vous-core-wasm` and runs `bun scripts/pack-core.ts --npm` before `bun test`

## Attempts

### H-A-1 Mixed-defect warning attribution on HEAD Wasm

- Hypothesis: at HEAD, the number warning names only the unrepresentable-number run, and the depth warning names only the beyond-limit run.
- Contract: issue 466 acceptance; header criteria on warning attribution.
- Method: `warning-runs.ts` against the sealed worktree, whose gitignored Wasm bytes equal the downloaded Linux artifact. Also `bun test` of the mixed fixture.
- Oracle: full warning `detail` objects, not only the committed assertions.
- Outcome: CONFIRMED for the HEAD mixed fixture. Number warning `runs: [01M81NYC9E28S33150VJB00001]`, `runs_total: 1`. Depth warning `runs: [01M81NYC9E28S33150VJB00002]`, `runs_total: 1`. Status 0.
- Artifacts: `scratch/holmes/probes/warning-runs-head.stdout` SHA-256 `230fb45f92dc190c40b16c349cd6833b798508fdcf101963de05817eb01a2d05`; mixed test stderr `41f7a51c69182880480c7c04e4b13eaf66da31bf6a72047273efd99320d96d25`.
- Limits: one mixed pair; JavaScript profile through the TypeScript host.

### H-A-2 Same mixed fixture on base Linux Wasm

- Hypothesis: the mixed fixture distinguishes the old attribution from the new one.
- Setup: scratch copy of the sealed tree at `scratch/holmes/base-tree`, HEAD TypeScript host, base pin and base Linux Wasm. The first scratch copy was incomplete and failed module/preload setup. That failed setup is not diagnostic RED. Logs of the failed setup were overwritten by the later successful run; the failure text was `Cannot find module '@flyingrobots/secret-shapes/matcher'` and `preload not found "./scripts/test-tmpdir.ts"`.
- Outcome: CONFIRMED_FINDING against the base core, not against HEAD. Base mixed warnings named both runs in both warnings, `runs_total: 2`. The committed mixed test failed on base at the number-warning assertion.
- Artifacts: `warning-runs-base.stdout` `3b985d6844803e45c8ce199c58b5e13b7605f7da222ad2b52960f450093fe23c`; `exact-mixed-test-base.stderr` `30ee67b81ed393431c8676e3766a3eb2c1606574a2ff451fdf2e85bf68e26b72`.
- Limits: comparison uses HEAD TypeScript sources with base Wasm. That isolates the core bytes the TypeScript reader actually loads.

### H-A-3 Additional attribution cases on HEAD and base

- Cases: number-only beside a clean run; depth-only beside a clean run; one run holding both defects; number run beside a quarantined duplicate-member run.
- HEAD outcome: NOT_REPRODUCED for mis-attribution. Number-only and quarantine-neighbour cases named only the number run. Depth-only named only the depth run and emitted no number warning. The dual-defect run was named in both warnings.
- Base outcome: number-only, depth-only, dual-defect, and quarantine-neighbour cases already named only the relevant runs. The old defect appears when two different held-back reasons are present together.
- Limits: no escaped-run number warning; no 21-run naming cap; no reserved-key or lone-surrogate mix.

### H-A-4 Mixed-test oracle strength

- Hypothesis: `toMatchObject({ runs: [depthRun] })` might pass if extra runs were present.
- Method: Bun `expect(...).toMatchObject` on array details.
- Outcome: NOT_REPRODUCED. Extra or reordered runs fail. `{ runs: ["number","depth"] }` does not match `{ runs: ["depth"] }`. The number-warning `runs_total: 1` assertion also fails the base payload.
- Limit: the committed test asserts number-warning membership first, so a depth-only regression would be reached only after the number warning is already correct. HEAD execution printed both warnings independently of that order.

### H-A-5 Ordinary reader suites

- `bun test packages/parley-vous/test/read/exact.test.ts` on HEAD: 109 pass, 0 fail.
- `bun test packages/parley-vous/test/read/depth.test.ts` on HEAD: 5 pass, 0 fail.
- Limits: not the repository-wide `bun test`, `bun run check`, or `bun run typecheck`.

### H-A-6 Host cargo held-back warning tests

- Command: `cargo test -p parley-vous-core --test read_budget --locked --offline -- a_read_warns_of_lines_beyond_its_limit the_held_back_warning`
- Outcome: 3 passed. These tests use the native exact profile. They do not emit the number warning.
- Limit: not the full `cargo test` workspace.

### H-A-7 Identity and readiness of the package pin

- Canonical reader: `loadVerifiedCore` and `loadBundledCore`.
- Producer envelope: downloaded Linux artifact `17306515289`.
- Match: artifact digest equals `identity.json` `coreSha256`; `loadVerifiedCore` accepted the artifact and returned core `0.0.0` with the committed schema and bridge digests.
- Disagreement: one-byte mutation refused as `bridge.core_digest_mismatch`.
- Incomplete proof: missing Wasm, truncated bytes, and unreadable identity each refused as `bridge.core_digest_mismatch`. None of those incomplete reads was accepted as a match.
- Artifacts: `identity-load.stdout` `016e5d45f285f6c8b85f25b4f7ab9beb8363a18d5ccb3742c4b427f982cc2eee`.
- Limits: no packed npm tarball was opened. No live install of a published package.

## Claims

### H-C-1 Mixed-defect fixture names only unrepresentable-number runs in the number warning

- Proposition: a mixed fixture with one unrepresentable-number run and one run held back only past the reader limit produces a `read.number_unrepresentable` warning that names the number run and does not attribute that defect to the depth-held run.
- Asserting source: issue 466 acceptance; header acceptance criteria.
- Assessment: SUPPORTED
- Basis: EXECUTED, SOURCE
- Evidence: H-A-1, H-A-2; `exact.test.ts` mixed test at HEAD.
- Reasoning: HEAD execution named only `...00001`. Base execution named both runs. The same committed test failed on base and passed on HEAD.
- Limits: one fixture shape.

### H-C-2 A run held back only for the reader limit is absent from the number warning

- Proposition: the number warning names only runs whose lines hold a number this reader cannot represent exactly.
- Asserting source: PR body; package and root changelogs; header criteria.
- Assessment: SUPPORTED
- Basis: EXECUTED, SOURCE
- Evidence: `respond.rs` `warn_numbers` filters `DefectCode::NumberUnrepresentable` on bundles and on `load.quarantined`; H-A-1 and H-A-3.
- Reasoning: source filter matches the executed mixed, number-only, dual-defect, and quarantine-neighbour cases.
- Limits: escaped spellings and the twenty-run cap were not executed for the number warning.

### H-C-3 The beyond-limit warning no longer names a run held back only for an unrepresentable number

- Proposition: `read.beyond_reader_limit` names only the runs of lines beyond the reader limit.
- Asserting source: changelogs; `core-digest.md` table row; PR description of the matching depth-warning change.
- Assessment: SUPPORTED
- Basis: EXECUTED, SOURCE
- Evidence: `held_back()` now requires `BeyondReaderLimit`; H-A-1 mixed depth warning named only `...00002`; H-A-2 base depth warning named both runs.
- Reasoning: the related held-back warning was in scope because the candidate changed it. HEAD execution matches the narrowed predicate.
- Limits: the committed mixed test asserts depth `runs: [depthRun]` only after the number-warning assertions. Independent HEAD execution still observed the depth detail.

### H-C-4 Ordinary number-warning behavior is preserved when no unrelated held-back run is present

- Proposition: a read with unrepresentable numbers and no other held-back run still warns, counts the lines, and names those runs; a read with none still warns of nothing.
- Asserting source: issue safe-intermediate-state; existing RD-122b tests.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: H-A-3 number-only case; H-A-5 full `exact.test.ts` 109 pass, including “a read over receipts that hold no such number warns of nothing and counts none”.
- Limits: ordinary behavior outside those suites was not re-executed.

### H-C-5 The mixed check observes the reported behavior and distinguishes the expected outcome

- Proposition: the acceptance witness fails on the old attribution and passes on the candidate attribution.
- Asserting source: issue 466 risk note; header criterion that a witness must distinguish the expected outcome.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: H-A-2 base test failure showing `runs` gained `...00002` and `runs_total` 2; H-A-1 HEAD pass; H-A-4 oracle probe.
- Reasoning: the red commit `db165a5b` already contains the desired assertions. Its message describes the then-current bug. The later fix commit is `7075da23`. Base Wasm plus that test is RED; HEAD is GREEN.
- Limits: historical CI execution of the red commit was not replayed. Distinction was shown with base and HEAD Linux artifacts.

### H-C-6 The TypeScript pin names the Linux CI Wasm built for this change

- Proposition: `packages/parley-vous/core/identity.json` `coreSha256` is `847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f`, and that digest is the SHA-256 of the Linux CI `parley-vous-core-wasm` artifact for HEAD, not a local macOS build.
- Asserting source: PR body; header pin criterion.
- Assessment: SUPPORTED
- Basis: EXECUTED, SOURCE
- Evidence: committed pin; downloaded artifact hash; H-A-7 loader acceptance.
- Reasoning: the zip digest also matches the CI snapshot `artifacts.json` digest `sha256:bd7e8b19565787ed79350f462e0c4fd5169bdb4dd1b4f8fa48a517c5ac9ac120`. Artifact `workflow_run.head_sha` is the sealed HEAD. The gitignored worktree Wasm happens to be the same bytes; that local file was not the oracle.
- Limits: artifact authenticity rests on the GitHub API download in this inquiry.

### H-C-7 Incomplete or disagreeing core bytes are refused

- Proposition: the package loader accepts the pinned Linux artifact and refuses a mutated module, a truncated module, a missing module, and an unreadable identity file.
- Asserting source: architecture identity rule; stateful identity row.
- Assessment: SUPPORTED
- Basis: EXECUTED, SOURCE
- Evidence: H-A-7; `core-loader.ts` hash compare before compile.
- Limits: schema-set mismatch after a matching hash was not separately mutated.

### H-C-8 Changelogs and living docs record the changed warning attribution

- Proposition: the verified behavior change is recorded in the root changelog, the package changelog, `docs/topics/parley-read/README.md`, `core-digest.md`, and test-plan row RD-122e.
- Asserting source: issue “Docs and changelog”; `Agents.md`; header.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: candidate files at HEAD; living reference sentence now says the number warning names runs that hold such lines, not a run held back only for another reason.
- Limits: package README still says a read warns, without restating the run list. That is not a contradictory run-list claim.

### H-C-9 Libraries did not redefine the protocol in this change

- Proposition: the change does not add a schema field or move a schema version; it corrects reader warning attribution in the implementation and its docs.
- Asserting source: `Agents.md` hard don’ts; header.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: diffstat has no `schemas/` or SDL change; identity `schemaSetDigest` and `bridgeSetDigest` are unchanged from base.
- Limits: no generator run in this inquiry.

### H-C-10 Pull-request claim that the checks job passed the mixed fixture

- Proposition: on HEAD `44474dc5d40273a83ff104c4f7803124400628a2`, the checks job passed that fixture.
- Asserting source: PR body, treated as an author claim.
- Assessment: UNRESOLVED as a historical CI observation; the fixture itself is SUPPORTED by H-A-1.
- Basis: REPORTED for CI; EXECUTED for the local fixture.
- Evidence: `pr-checks.txt` and `check-runs.json` report `checks` success on the sealed HEAD. This inquiry did not download the checks-job log.
- Limits: a passing local fixture does not reconstruct the CI transcript.

### H-C-11 Pull-request claim that every check on the pull request passed

- Proposition: every check on pull request 679 passed.
- Asserting source: PR body.
- Assessment: SUPPORTED only as REPORTED snapshot content.
- Basis: REPORTED
- Evidence: `pr-checks.txt` lists 13 checks, all `pass`, including `cargo` and `checks`. `run-50478166605.json` conclusion `success` for head `44474dc5...`.
- Limits: this inquiry did not re-run those jobs. Snapshot success is not independent execution.

### H-C-12 The TypeScript reader’s recorded query uses the core JavaScript profile

- Proposition: at this HEAD, `queryReceipts` warning attribution is decided by the loaded Wasm core, so the `respond.rs` change is the behavior the TypeScript mixed test observes.
- Asserting source: investigator inspection, required because issue 466 cited TypeScript `query.ts`.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `queryReceipts` -> `rankedWithCore` -> `recordRead` with `javascriptNumbers: true`; HEAD and base Wasm produced different mixed warnings with the same TypeScript host.
- Limits: other TypeScript entry points that load receipts without a recorded query were not used as the warning oracle.

## Findings

No product finding is raised.

The base mixed-warning mis-attribution is the defect issue 466 describes. It is present on the base Linux artifact and not reproduced on the sealed HEAD artifact.

Zero findings is the result of this inquiry.

## Coverage matrix (stateful rows)

| Row | Disposition | Attempts | Asserted property | Outcome | Untested |
| --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | none | no poll/retry loop in the changed warning or pin path | N/A | N/A |
| Saved positive evidence | INAPPLICABLE | none | no saved receipt/token readiness decision in this change | N/A | N/A |
| Identity, switch, or readiness decisions | EXERCISED | H-A-7 | pin accepts the Linux artifact and refuses mismatch or incomplete proof | match accepted; mismatch and incomplete reads refused | packed tarball load; schema-digest disagreement with matching bytes |
| CLI and recovery commands | INAPPLICABLE | none | change does not alter recovery-command construction | N/A | N/A |
| Repository conventions | EXERCISED in part | H-A-5, H-A-6 | focused reader suites and held-back cargo tests | those commands passed | full `bun test`, `bun run check`, `bun run typecheck`, full `cargo test`, native reviewer |

Material invariant with runnable verification: mixed warning attribution was executed, not left to inspection alone.

## Coverage limits

- Full repository gate `bun test`, `bun run check`, and `bun run typecheck` was not run.
- Full Rust workspace tests, clippy, and Wasm boundary suites were not run.
- Checks-job logs were not downloaded; CI remains REPORTED.
- Number-warning naming of escaped runs, more than twenty runs, reserved `serde_json` keys, and lone surrogates mixed with unrepresentable numbers was not executed.
- Sidecar `number_unrepresentable` interaction with these warnings was not executed.
- Native exact-profile reads were not used as a number-warning oracle; that profile does not emit the warning.
- Packed npm artifact identity was not checked beyond the source pin and downloaded Wasm.
- Other open pull requests that also edit `identity.json` or changelogs were out of scope except as the PR body mentioned them.
- Failed first base-tree setup is recorded above; its logs were overwritten.

## Next checks

Useful, not commissioned here:

1. Download the checks-job log for run `50478166605` if the decision needs the historical CI transcript of the mixed fixture.
2. Run the repository gate if merge consideration requires it.
3. Add a mixed case with an escaped beyond-limit run if that spelling must stay distinct in the number warning as well.

## Return summary

Examined HEAD `44474dc5d40273a83ff104c4f7803124400628a2`. No forbidden source was opened. Twelve claims are recorded. No finding is raised. Coverage limits are listed above. Testimony path: `$TMPDIR/…`.
