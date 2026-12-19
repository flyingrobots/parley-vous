# Holmes testimony — bs-pr678-r1

plain: true

## Header

- Case: `bs-pr678-r1`
- Role: Holmes, initial inquiry, fresh context, author overlap NONE
- Timestamp: 2026-12-19T03:48:19-0800
- Target: `flyingrobots/parley-vous` pull request 678, issue 462
- Worktree: `$TMPDIR/…`
- HEAD confirmed at start, after probes, and after tests: `c11c50fa7410cdcd807ee6572d44bf907262fedd`
- Base / merge-base: `8cb135f478d43d732103760c77714a400ac5fa15`
- Review basis: FULL, round 1
- Requested decision (not issued here): whether this head meets issue 462 acceptance and the reader, documentation, changelog, and package-pin contracts
- Write locations used: `$TMPDIR/…`, `$TMPDIR/…`
- Subject worktree was not edited. No commit, push, merge, or issue-state change.

## Reading and execution basis

Read: the Holmes packet; sealed issue and PR bodies and JSON; seal identity and changed-file list; frozen candidate copies of the eight changed files and the diff; identity snapshots; independently downloaded Linux Wasm artifact and download records; runtime host notes. Inspected the sealed worktree for callers, the live reader path, spec §1.5, changelog, test-plan rows, core-lines Table 1 and Table 4, `core-loader.ts`, and the identity pin. Refreshed GitHub PR 678, issue 462, and Actions run 50480282634 as metadata. Did not read pull-request review comments, CodeRabbit comments, or sibling role directories.

Executed, in scratch copies and case evidence paths, not in the sealed worktree:

- TypeScript `inspect` comparison of sealed head against base `strict.ts` copied to scratch
- Live `readReceiptFile` probes, default and with a caller validator
- Isolation of custom-validator callback cost
- Custom schema integer fraction nested past the reader limit
- Identity hash comparison of the pin, the Linux artifact, and the worktree Wasm bytes
- `bun test` of `strict-bound.test.ts` and `depth.test.ts`
- full `bun test`, `bun run check`, `bun run typecheck` on a scratch copy of the sealed tree
- `cargo fmt --all --check`, `cargo clippy -p parley-vous-core --all-targets --all-features --locked -- -D warnings`, core lib tests for the new scan/file witnesses, and `read_quarantine` integration tests

Rust used `PATH` with `$HOME/.rustup/toolchains/1.100.1-aarch64-apple-darwin/bin` first and `CARGO_TARGET_DIR=$TMPDIR/…`. No local Wasm build was produced or committed.

Could not inspect / did not attempt: a local Linux CI rebuild of the Wasm module; the full Cargo workspace test, Wasm-target clippy, and boundary suites that the cargo job runs; a timed base-head custom-validator read (the base pin names a different module, and that module was not in the case evidence); pull-request review threads. Local `bun test` skipped nine Wasm-boundary suites because `PARLEY_VOUS_WASM_MODULE` was unset; the package reader still loaded the bundled Wasm after hashing it against `identity.json`.

Already knew, from workspace memory and repository layout, and then rechecked against the sealed tree: protocol-first layout; `bun test` / `check` / `typecheck` as the repository gate; Wasm pin must name the Linux CI artifact; workspace clippy denials; developer shell constraints. Memory was not used as proof of this head.

Scratch is not a sandbox. Probes ran as the local user, with GitHub API reads for identity, writes only under the assigned case directories, and no credential inspection.

## Evidence manifest (this role)

| ID | Locator | Digest / identity |
| --- | --- | --- |
| E-HEAD | `$TMPDIR/…` HEAD | `c11c50fa7410cdcd807ee6572d44bf907262fedd` |
| E-DIFF | `$TMPDIR/…` | sha256 `8441a7fe48d7b81defe3dc6c87760a644ef714b480763f3b7f42f9e42e3be209` |
| E-WASM | `$TMPDIR/…` | sha256 `80074c7a41795b4afdd03a18c418b43475e3ee64a2e5679c1679e2af7f7504d5`, 2203426 bytes |
| E-PIN | `packages/parley-vous/core/identity.json` at HEAD | `coreSha256` `80074c7a41795b4afdd03a18c418b43475e3ee64a2e5679c1679e2af7f7504d5` |
| E-INSPECT | `holmes/evidence/inspect-bound-probe.json` | sha256 `c4708edf721ed3a117c150d1e039882f90dce4c3c8b0647e78ccbf3de108b6d7` |
| E-READ | `holmes/evidence/reader-behavior-probe.stderr` | sha256 `abdfde3190cc3ade2551ff0295525dea99aea4c9ff4fae0f589e62835d948bc4` |
| E-ISO | `holmes/evidence/validate-cost-isolate.stderr` | sha256 `60969cc2e9b130399d254c758a5ba9f85e303543985000f6861516014a15aa0a` |
| E-DEEPINT | `holmes/evidence/custom-deep-integer.json` | sha256 `1ca2604280a60fb60cc5d6bbcfc6ed5bec743d6bd2b99a2baf2940f1341e9ce8` |
| E-BUN | `holmes/evidence/bun-test.txt` | sha256 `bd662cb87e35b94d72e45409cbbd5c91b26b4206fc3062f31fa64e0b17445b80` |
| E-ID | `holmes/evidence/identity-check.txt` | sha256 `c0d6fb51d161a9b19208a2cba9eaca1831649d15033ca7ea8c1d3e273d5543a8` |
| E-RUN | `holmes/evidence/gh-run-50480282634.json` | sha256 `27dd1c9e32ec16e690c829ab29f0b2b81d03eab1dcb7f9bc29dc466bb2f80a0d` |

Repository citations below use `@c11c50fa7410cdcd807ee6572d44bf907262fedd` unless a base blob is named.

## Claims

### H-C-1
- Proposition: TypeScript `inspect` copies a loose-number path only while `path.length <= MAX_DEPTH` (127).
- Asserting source: `packages/parley-vous/src/read/strict.ts`; PR summary; changelog.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:packages/parley-vous/src/read/strict.ts#L90-L93`; E-INSPECT
- Reasoning: At depth 127 the innermost `0.5` with path length 127 is kept. At depth 128 a path of length 128 is not kept. A 2,000-level fraction nest keeps 127 loose numbers and 8,128 path entries.
- Limits: This is the TypeScript helper, not the live Wasm reader.

### H-C-2
- Proposition: TypeScript `inspect` builds a duplicate pointer only while `path.length < MAX_DEPTH`.
- Asserting source: `strict.ts` comments and code; test-plan RD-128a.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:packages/parley-vous/src/read/strict.ts#L57-L60`; E-INSPECT
- Reasoning: A repeat at depth 127 is listed. A repeat at depth 128 is not. At 2,000 levels the head keeps 127 pointers, longest 254 characters; the base keeps 2,000 pointers, longest 4,000, 4,002,000 pointer characters.
- Limits: Duplicate detection still walks every object; only the pointer list is truncated.

### H-C-3
- Proposition: On a 2,000-level nest with a loose number at every level, TypeScript inspection keeps a bounded set of paths, and the bound distinguishes the base behavior.
- Asserting source: PR summary; RD-128a; issue 462 acceptance and risk statement.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: E-INSPECT; `strict-bound.test.ts`
- Reasoning: Head retained 8,128 path entries, under `127 * 127 = 16,129`. Base retained 2,003,000. The maintained test passed in the focused run and in full `bun test`.
- Limits: The oracle measures retained `loose` path lengths, not peak process memory of the walk.

### H-C-4
- Proposition: A loose number and a repeated name at 127 levels are still reported by TypeScript `inspect`.
- Asserting source: PR evidence list; RD-128a.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: E-INSPECT; focused and full `bun test`
- Reasoning: Depth 127 fixtures still report the path-length-127 fraction and the one repeat.
- Limits: N/A beyond that fixture pair.

### H-C-5
- Proposition: An ordinary valid record at the reader limit is still one record.
- Asserting source: issue 462 acceptance; PR summary; RD-128a.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: E-READ `valid-at` and `valid-at-validate`; `strict-bound.test.ts`; `depth.test.ts`
- Reasoning: Default and validate reads of the at-limit array line each returned one record and no defect.
- Limits: One receipt shape.

### H-C-6
- Proposition: A repeated name nested past the limit is still `line.quarantined`, not held back.
- Asserting source: PR summary; changelog; RD-128a; spec §1.5 and core Table 1 order.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: E-READ `deep-repeat` and `deep-repeat-validate`; `repo:crates/parley-vous-core/src/read/scan.rs#L433-L439`; `repo:crates/parley-vous-core/src/read/file.rs#L525-L533`
- Reasoning: Core inspection still increments `repeated_total` at any depth. Live reads of the nested repeat returned `line.quarantined` with and without a validator.
- Limits: TypeScript `inspect` itself no longer lists that deep pointer; the live reader does not call `inspect`.

### H-C-7
- Proposition: A line past 127 that is otherwise valid is held back as `line.beyond_reader_limit`.
- Asserting source: spec §1.5; `depth.test.ts`; core Table 1.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: E-READ `past-arrays`; `depth.test.ts` including 5,000 / 50,000 / 500,000
- Reasoning: 128-level arrays returned `line.beyond_reader_limit` and zero records.
- Limits: Default-path timing only for the very deep array cases in the maintained test.

### H-C-8
- Proposition: A line past the limit that writes `status` as `1.0` is quarantined, not held back.
- Asserting source: spec §1.5 rule 1; core Table 1; `depth.test.ts`.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: E-READ `deep-status-frac` and `deep-status-frac-validate`
- Reasoning: Both default and validate reads returned `line.quarantined` naming `/status`.
- Limits: Envelope integer field, which remains inside the depth limit.

### H-C-9
- Proposition: The live TypeScript reader walks the line in the core; `inspect` is not a production caller of the scan result.
- Asserting source: changelog; architecture notes.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:packages/parley-vous/src/read/load.ts#L271-L274`; `repo:packages/parley-vous/src/core/reader-standalone.ts#L14-L41`; search of `packages/parley-vous/src` for `inspect(` found only `strict.ts`
- Reasoning: `readReceiptFile` calls `standaloneLoad`, which loads the bundled Wasm core. No production TypeScript module imports `inspect`.
- Limits: `inspect` remains in the packaged `src` tree and is imported by the new tests.

### H-C-10
- Proposition: A default live read does not use custom inspection; a read given `validate` does.
- Asserting source: reader-standalone and bridge callback wiring.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `repo:packages/parley-vous/src/core/reader-standalone.ts#L25-L38`; `repo:crates/parley-vous-core/src/bridge/read/validator.rs#L51-L62`; `repo:crates/parley-vous-core/src/read/file.rs#L520-L521`
- Reasoning: `validatorSlot` is set only when `opts.validate` is present. Custom scan is `numbers.validator().is_some()`.
- Limits: Recorded query/open paths were inspected at the session helper, not separately timed.

### H-C-11
- Proposition: Core custom inspection copies a hit path only while `path.len() <= READER_DEPTH_LIMIT`, and stores a deeper custom non-integer spelling in a prefix tree.
- Asserting source: changelog; scan.rs comments; RD-128b.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:crates/parley-vous-core/src/read/scan.rs#L520-L536`; cargo lib tests for the two scan witnesses
- Reasoning: The new scan tests passed. They assert depth past 127, at least one in-limit hit, retained hit path entries `<= 127 * 127`, and deep segments `<= 2,000 * 4`.
- Limits: Those tests do not measure later expansion in `scan_for`.

### H-C-12
- Proposition: A custom integer fraction at the reader limit, and one nested 8 levels past it, is quarantined rather than held back.
- Asserting source: changelog; RD-128b; file.rs tests.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: cargo lib tests `a_custom_integer_fraction_at_the_reader_limit_is_quarantined` and `a_custom_integer_fraction_past_the_reader_limit_is_quarantined_not_held_back`; E-DEEPINT
- Reasoning: The Rust validator that selects paths longer than 6 quarantined both depths. A TypeScript caller schema that marked the nested `/value/k/...` path as integer quarantined a 136-level line whose innermost number was `0.5`.
- Limits: The TypeScript witness used one generated schema.

### H-C-13
- Proposition: Issue 462's intended resource limit is applied early on the live reader for every supported read, including a read given a caller validator.
- Asserting source: issue 462 outcome and acceptance; changelog sentence that the custom walk had the same square growth and now copies a path only within the limit.
- Assessment: REFUTED
- Basis: SOURCE, EXECUTED
- Evidence: E-READ; E-ISO; `repo:crates/parley-vous-core/src/read/file.rs#L543-L560`; `repo:packages/parley-vous/src/read/validate.ts#L139-L151`
- Reasoning: Default reads of 2,000- and 4,000-level fraction nests finished in about 60 ms and were held back. The same 2,000-level line with `validate: validator()` took 12,049 ms and +1.61 GB RSS. The 4,000-level validate read took 201,986 ms and +6.90 GB RSS, then held the line back. A validator that returned immediately still received 2,001 places, maximum path length 2,001, and cost 1,603 ms / +447 MB. `scan_for` rebuilds every deep path and asks `integer_places` before the depth check. The shipped TypeScript `integerPlaces` then copies the parsed record along each place.
- Limits: Base-head custom-validator timing was not executed. Base source cloned every custom non-integer path into `hits` and passed those hits to the same callback, so the remaining cost is consistent with a pre-existing live-path cost that this change did not remove. Finite depths do not establish a universal growth law; 2,000 versus 4,000 is the measured pair.

### H-C-14
- Proposition: The new fixtures distinguish unbounded TypeScript inspection from the bounded head behavior, and ordinary at-limit records remain records.
- Asserting source: issue 462 acceptance and risk; RD-128a.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: E-INSPECT; E-BUN lines for the five named tests
- Reasoning: Base inspection of the 2,000-level nest exceeds the stated path-entry bound; head inspection does not. At-limit valid lines remain records.
- Limits: The fixtures do not observe live custom-validator allocation.

### H-C-15
- Proposition: The core custom-inspection fixture verifies that the resource limit is applied early on the live custom read.
- Asserting source: RD-128b; changelog claim about custom walk copies.
- Assessment: REFUTED
- Basis: SOURCE, EXECUTED
- Evidence: RD-128b expected results; scan.rs test sums only `hits` path entries and tree segments; E-ISO shows 2,001 places still delivered
- Reasoning: The fixture can pass while `scan_for` still expands every deep path for `integer_places`. That expansion was observed.
- Limits: The fixture does witness that deep custom spellings remain visible enough for the Rust quarantine tests.

### H-C-16
- Proposition: The package pin names the Linux CI Wasm core from run 50480282634 on this head, SHA-256 `80074c7a41795b4afdd03a18c418b43475e3ee64a2e5679c1679e2af7f7504d5`.
- Asserting source: PR summary; repository pin rule.
- Assessment: SUPPORTED
- Basis: EXECUTED, SOURCE
- Evidence: E-ID; E-WASM; E-RUN `headSha` `c11c50fa7410cdcd807ee6572d44bf907262fedd`; worktree `packages/parley-vous/core/parley-vous.wasm` bytes equal the artifact
- Reasoning: Independent SHA-256 of the downloaded artifact, the pin copy, and the worktree bundled module all equal the pin. GitHub run metadata names this head. No macOS build was used as the pin oracle.
- Limits: This inquiry did not rebuild the module on Linux.

### H-C-17
- Proposition: The canonical package loader accepts this bundled module against `identity.json`.
- Asserting source: `core-loader.ts`; architecture pin rule.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `repo:packages/parley-vous/src/core-loader.ts#L63-L83`; live `readReceiptFile` probes succeeded
- Reasoning: The loader hashes module bytes and compares them to `coreSha256` before instantiation. The probes that read receipts completed, which requires that check to pass for the bundled files.
- Limits: The loader's identity export comparison was not separately instrumented.

### H-C-18
- Proposition: CI on this head passed all 12 checks, the five named TypeScript tests, and `bun test` with 2136 pass and 0 fail.
- Asserting source: PR body.
- Assessment: SUPPORTED for the independently repeated parts; the CI execution itself is REPORTED
- Basis: REPORTED, EXECUTED
- Evidence: E-RUN lists 12 jobs, all `success`, head matching the seal; E-BUN ends `2136 pass / 11 skip / 0 fail` and shows the five named tests passing
- Reasoning: This inquiry observed GitHub's job conclusions and separately ran `bun test` on a scratch copy. Local `bun test` skipped Wasm-boundary suites that CI's checks job also does not require without `PARLEY_VOUS_WASM_MODULE`.
- Limits: This inquiry did not re-execute CI.

### H-C-19
- Proposition: Verified behavior changes are recorded in the package changelog and the reader test plan / core-lines ledger.
- Asserting source: issue 462 docs-and-changelog; repository documentation rule.
- Assessment: SUPPORTED for the existence of those records; the changelog's resource claim is narrower than a live custom-read bound
- Basis: SOURCE
- Evidence: `repo:packages/parley-vous/CHANGELOG.md#L86`; `repo:docs/topics/parley-read/test-plan.md#L271-L272`; `repo:docs/topics/parley-read/core-lines.md#L91`
- Reasoning: Unreleased Fixed records the inspection change and names #462. RD-128a and RD-128b name the new tests. The changelog says the custom walk now copies a path only within the limit and keeps a deeper spelling in a prefix tree. It does not say that a validate read of a deep line stays cheap.
- Limits: Living core-lines prose was not rewritten beyond Table 4.

### H-C-20
- Proposition: Ordinary default-reader behavior at and past the depth limit is preserved for the cases probed here.
- Asserting source: issue 462 safe intermediate state.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: E-READ default rows; `depth.test.ts`; `read_quarantine` 45 passed
- Reasoning: At-limit records, past-limit hold-back, deep repeats, and deep `status` fractions matched the documented outcomes. Default 4,000-level fraction nests stayed near 60 ms.
- Limits: Not every reader API was timed.

### H-C-21
- Proposition: Full local repository gates `bun test`, `bun run check`, and `bun run typecheck` pass on this head.
- Asserting source: repository gate; case acceptance criteria.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: E-BUN; `holmes/evidence/bun-check.txt` summary `passed: true`; `holmes/evidence/bun-typecheck.txt` exit 0
- Reasoning: Scratch copy of the sealed tree, HEAD matching the seal.
- Limits: `generate:check` and the cargo job's full matrix were not re-run here.

### H-C-22
- Proposition: Core formatting and `parley-vous-core` clippy with `-D warnings` pass for this head.
- Asserting source: repository convention row; cargo job definition.
- Assessment: SUPPORTED for the commands run
- Basis: EXECUTED
- Evidence: empty `cargo-fmt.txt` with exit 0; clippy finished successfully
- Reasoning: Local toolchain 1.100.1.
- Limits: Workspace-wide clippy, Wasm-target clippy, and `cargo test --workspace` were not re-run; GitHub reported those cargo steps successful.

### H-C-23
- Proposition: The libraries define the protocol in this change.
- Asserting source: repository hard rule, inverted as a claim to test.
- Assessment: REFUTED
- Basis: SOURCE
- Evidence: spec §1.5 depth and text rules unchanged; reader limit remains 127; no schema or spec file is in the diff
- Reasoning: The change alters reader inspection retention and the pin. Spec files are untouched.
- Limits: N/A

## Findings

### H-F-1
- Related claims/contracts: H-C-13, H-C-15; issue 462 outcome to bound inspection allocation before depth limits; changelog claim about custom-walk square growth; spec §1.5 "MUST NOT crash on any line"
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: E-READ, E-ISO, `file.rs` custom candidate assembly, `validate.ts` `integerPlaces`
- Impact: caller supplies `validate` → reads a line nested thousands of levels with a non-integer at each level → the reader spends seconds to minutes and hundreds of MB to multiple GB before holding the line back. On the 4,000-level fixture the validate read used about 202 s and +6.90 GB RSS. Default reads of the same lines stayed near 60 ms.
- Severity: HIGH. If triggered, a supported read option can exhaust memory or appear hung on a line the reader will not return. Spec requires that a reader not crash on a deeply nested line. Uncertainty is not the issue; the measurements are.
- Prevalence: Requires a caller-supplied validator and a deep line with many non-integer spellings. Default `readReceiptFile` without `validate` did not show this cost. How often callers pass `validate` was not measured.
- Origin: PRE_EXISTING, with INFERENCE. Base `number_value` cloned every custom non-integer path into `hits` and `scan_for` passed those hits to `integer_places`. This head stores deep spellings in a prefix tree, then rebuilds the same full paths before the depth check. Base custom-validator timing was not executed.
- Intentionality: UNKNOWN for the remaining cost. The prefix tree is intentional so a deep custom integer fraction can still be quarantined.
- Disclosure: UNDISCLOSED to changelog and test-plan readers as a remaining live-path cost. The changelog describes the prefix tree and the quarantine result.
- Disposition: REQUIRED_REPAIR
- Decision relevance: Issue 462 asks to bound the allocation that happens before depth refusal. The live custom path still expands every deeper candidate before that refusal, and the new core fixture does not observe that expansion. An open HIGH finding bears on READY.
- Next check: time and RSS the same 2,000- and 4,000-level validate fixtures on the base head with the base pin's module; then require a witness that fails if `integer_places` is handed every deeper path.

### H-F-2
- Related claims/contracts: H-C-15; issue 462 risk that a check may pass without observing the reported behavior
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: RD-128b; scan.rs tests; E-ISO
- Impact: maintainer accepts RD-128b → believes custom inspection allocation is bounded on the live custom path → the live validate read can still expand every deep path
- Severity: MODERATE. The missing observation is the resource behavior the core change claims to bound. The product cost is H-F-1.
- Prevalence: The maintained core fixture, every cargo test run of that fixture.
- Origin: INTRODUCED
- Intentionality: UNKNOWN
- Disclosure: DISCLOSED in RD-128b as a bound on hit path entries and tree segments, not as a live-read bound
- Disposition: REQUIRED_REPAIR
- Decision relevance: Acceptance requires a witness that distinguishes the expected outcome. The core witness does not observe the live custom-read allocation that remains large.
- Next check: add a witness over `scan_for` or `readReceiptFile` with a validator, asserting candidate count or allocation, not only `Inspection.hits`.

## Attempts

### H-A-1
- Hypothesis: Head TypeScript inspection retains unbounded path copies on a 2,000-level fraction nest.
- Attacked contract: issue 462; RD-128a
- Method: scratch Bun script importing head and base `inspect`; fixtures at 1, 126, 127, 128, 135, 2,000; oracle retained path entries and duplicate pointer counts
- Outcome: NOT_REPRODUCED for the head; base exceeded the bound
- Finding IDs: none
- Artifacts: E-INSPECT, `inspect-bound-probe.ts`
- Limits: TypeScript helper only
- Exercised sequence: build nest, inspect, sum path lengths
- Asserted property: head path entries `<= 16,129` and base path entries `> 16,129`
- Witness: `bun $TMPDIR/…`
- Untested boundary: live Wasm reader

### H-A-2
- Hypothesis: Live default and validate reads preserve depth, quarantine, and at-limit record outcomes.
- Attacked contract: spec §1.5; RD-128; RD-128a
- Method: scratch `readReceiptFile` on at-limit arrays, past-limit arrays, deep repeats, deep `status` fractions
- Outcome: NOT_REPRODUCED
- Finding IDs: none
- Artifacts: E-READ
- Limits: one RUN id and one receipt shape per case
- Exercised sequence: write jsonl, read default, read with `validator()`
- Asserted property: at-limit one record; past-limit hold-back; deep invalid text quarantined
- Witness: `reader-behavior-probe.ts`
- Untested boundary: query/open recorded reads

### H-A-3
- Hypothesis: A live read with a caller validator still allocates with depth on a fraction nest before hold-back.
- Attacked contract: issue 462 resource bound; changelog custom-walk claim
- Method: time and RSS `readReceiptFile` of 2,000- and 4,000-level fraction nests, default versus `validate: validator()`; isolate with a validator that only counts places
- Outcome: CONFIRMED_FINDING
- Finding IDs: H-F-1
- Artifacts: E-READ, E-ISO
- Limits: macOS Bun process RSS deltas; one machine; base timing not run. An earlier 8,000-level probe was killed after 335 s without a completed log and is not used as a measurement.

### H-A-4
- Hypothesis: A custom integer field nested past the limit, written as a fraction, is held back instead of quarantined.
- Attacked contract: spec §1.5; changelog quarantine claim
- Method: generated tool schema marking the nested path integer; live validate read
- Outcome: NOT_REPRODUCED
- Finding IDs: none
- Artifacts: E-DEEPINT
- Limits: one schema
- Exercised sequence: 135 nested `k` objects under `value`, innermost `0.5`
- Asserted property: `line.quarantined`
- Witness: `custom-deep-integer.ts`
- Untested boundary: Rust native CLI reader

### H-A-5
- Hypothesis: The pin names a module other than the Linux CI artifact for this head.
- Attacked contract: package-pin rule
- Method: SHA-256 of artifact, pin copy, worktree Wasm, and `identity.json`
- Outcome: NOT_REPRODUCED
- Finding IDs: none
- Artifacts: E-ID, E-WASM
- Limits: no independent Linux rebuild
- Exercised sequence: hash and `cmp`
- Asserted property: all four identities equal `80074c7a...`
- Witness: `identity-check.sh`
- Untested boundary: published npm tarball

### H-A-6
- Hypothesis: Repository gates or the new tests fail on this head.
- Attacked contract: repository gate; RD-128a/b
- Method: focused Bun tests; full `bun test`; `bun run check`; `bun run typecheck`; cargo fmt/clippy/lib/quarantine tests
- Outcome: NOT_REPRODUCED
- Finding IDs: none
- Artifacts: `holmes/evidence/bun-*.txt`, `cargo-*.txt`
- Limits: local `bun test` skipped Wasm-boundary suites; full workspace cargo test not re-run
- Exercised sequence: commands named above on the scratch tree
- Asserted property: exit 0 and the named tests pass
- Witness: logs in `holmes/evidence/`
- Untested boundary: CI runner environment

## Stateful coverage matrix

| Row | Status | Attempts | Asserted property | Reference | Outcome | Material untested |
| --- | --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | none | no poll/retry loop in the change | diff | N/A | N/A |
| Saved positive evidence | INAPPLICABLE | none | no saved receipt/revocation predicate | diff | N/A | N/A |
| Identity, switch, or readiness | EXERCISED | H-A-5 | pin, Linux artifact, and bundled bytes name one module; loader hashes bytes against the pin | E-ID; `core-loader.ts` | NOT_REPRODUCED | published tarball install |
| CLI and recovery commands | INAPPLICABLE | none | reader library change, no CLI recovery text | scope | N/A | N/A |
| Repository conventions | EXERCISED | H-A-6 | fmt, core clippy, Bun gates, named tests | evidence logs | NOT_REPRODUCED | full cargo workspace / Wasm clippy locally |

## Coverage limits

- Base custom-validator timing was not measured.
- Full cargo workspace tests, Wasm clippy, and boundary suites were not re-run locally.
- Wasm-boundary Bun suites were skipped locally.
- 8,000-level custom-validator cost was not completed.
- Query and open recorded-read paths were not timed.
- Review comments and sibling testimony were not read.
- `generate:check` was not re-run.

## Next checks

1. Repeat H-A-3 on the base head with the base module, to confirm origin of H-F-1 by execution.
2. Add a live custom-read resource witness that observes candidate expansion, not only `hits`.
3. If a repair lands, re-measure 2,000- and 4,000-level validate reads and the custom deep-integer quarantine.

This testimony does not issue READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED.
