# Moriarty testimony

Case: `bs-pr678-r1`  
Role: Moriarty  
Timestamp: 2026-12-19T03:41:01-08:00  
plain: true  
Phase: initial inquiry. This paper is testimony only. It is not a case verdict.

## Execution and isolation

Worktree HEAD was `c11c50fa7410cdcd807ee6572d44bf907262fedd` at the start and again before this paper was written. `git status --porcelain` on the worktree was empty. The worktree was not edited.

Writes were confined to `$TMPDIR/…` and `$TMPDIR/…`. Execution used copies of the sealed tree, a `git archive` of the base commit, and probe scripts. Scratch is not a sandbox. Probe inputs were read before they were run. Local probes had no network. GitHub was used only to re-read run `50480282634` and to download artifact `parley-vous-core-wasm`.

Rust used `~/.rustup/toolchains/1.100.1-aarch64-apple-darwin/bin` first on `PATH`. No local Wasm build was compiled or committed. The package pin was checked against the Linux CI artifact.

I did not read sibling review directories, pull-request review comments, or prior review conclusions. Author prose, commit messages, and CI success were treated as claims, not as results.

Already known from repository policy, then rechecked against this tree: the live TypeScript reader loads the bundled Wasm core; `identity.json` must name that core's SHA-256; libraries do not define the protocol.

## What was read

- Packet `$TMPDIR/…`
- Issue 462 body, pull request 678 body, seal identity, candidate copies, and the frozen diff
- Worktree sources named in the diff, plus callers: `packages/parley-vous/src/read/load.ts`, `src/core/reader-standalone.ts`, `src/core/reader-session.ts`, `src/core/reader-validator.ts`, `src/read/validate.ts`, `src/core-loader.ts`
- Core scan and file reader, `docs/topics/parley-read/core-lines.md`, `docs/topics/parley-read/test-plan.md`, spec §1.5
- Base `strict.ts` and base `scan.rs` / `file.rs` from `8cb135f478d43d732103760c77714a400ac5fa15`

The frozen diff SHA-256 matched `git diff` of the sealed base and head: `8441a7fe48d7b81defe3dc6c87760a644ef714b480763f3b7f42f9e42e3be209`. Candidate copies of the changed reader files matched the worktree.

## Ranked failure modes

1. Custom live inspection still presents every deep non-integer path before the depth decision. Highest impact among the attacked claims, because the pull request and changelog say that walk is now bounded.
2. The custom-inspection witness observes retained `hits`, not the paths later handed to `integer_places`. A passing witness can miss the live allocation.
3. TypeScript `inspect` dropping repeats and loose numbers past 127. Material only if a caller treats `inspect` as the line verdict. The live file reader does not call `inspect`.
4. Depth off-by-one at 127. Attacked by execution. Not reproduced.
5. Ordinary records at the limit, and quarantine of a deep repeat, failing on the live reader. Attacked by execution. Not reproduced.
6. Wasm pin naming a local or macOS build. Attacked by independent download and hash. Not reproduced.
7. Documentation of the TypeScript `inspect` bound. The `inspect` half of the changelog matched execution. The custom-walk half did not.

## Claims

### M-C-1
Proposition: On this head, TypeScript `inspect` of a 2,000-level fraction nest keeps a bounded set of paths, and the base `inspect` does not.  
Asserting source: issue 462 acceptance; candidate test; changelog.  
Assessment: SUPPORTED  
Basis: EXECUTED, SOURCE  
Evidence: `evidence/probes/inspect-bound.stdout.json`; `evidence/probes/bun-strict-bound-on-base.stderr.txt`  
Reasoning: Head retained 8,128 path entries, 127 loose numbers, max path 127. Base retained 2,003,000 path entries. The candidate test failed on base with received 2003000 and passed on head.  
Limits: This measures retained `loose` path lengths, not process RSS.

### M-C-2
Proposition: A loose number and a repeated name at 127 levels are still reported by `inspect`, and a path or pointer at 128 is not kept.  
Asserting source: candidate tests; `strict.ts` comments.  
Assessment: SUPPORTED  
Basis: EXECUTED  
Evidence: `evidence/probes/inspect-bound.stdout.json`  
Reasoning: Depth 127 kept the innermost loose path of length 127 and the repeat at the limit, including an escaped duplicate. Depth 128 dropped the past-limit loose number and the past-limit repeat. Array nesting agreed: `{"x":` plus 126 arrays around `0.5` had depth 127 and kept path length 127; 127 arrays dropped the loose path.  
Limits: One-character keys. Long keys were not tried.

### M-C-3
Proposition: A valid receipt line at the reader limit is still one record, a deeper otherwise valid line is `line.beyond_reader_limit`, and a repeated name nested past the limit is `line.quarantined`.  
Asserting source: issue 462; pull request 678 body; candidate tests; spec §1.5.  
Assessment: SUPPORTED for the default live reader on the exercised fixtures.  
Basis: EXECUTED  
Evidence: `evidence/probes/bun-strict-depth.stdout.txt` is empty of pass lines because Bun wrote them to stderr; `evidence/probes/bun-strict-depth.stderr.txt`; `evidence/probes/reader-outcomes.stdout.json`  
Reasoning: The at-limit array line returned one record. Depth 128 and depth 2001 array lines returned `line.beyond_reader_limit`. The deep-repeat fixture returned `line.quarantined` with and without a caller validator. `depth.test.ts` also passed, including 5,000, 50,000 and 500,000 levels.  
Limits: These are the repository fixtures and close variants, not every line shape.

### M-C-4
Proposition: The live TypeScript file reader uses TypeScript `inspect` to decide duplicates, loose numbers, and depth.  
Asserting source: issue 462 cites `strict.ts`; changelog says the live reader walks the line in the core.  
Assessment: REFUTED  
Basis: SOURCE, EXECUTED  
Evidence: `packages/parley-vous/src/read/index.ts` does not export `inspect`. `src/core/reader-standalone.ts` loads `core/parley-vous.wasm`. `inspect` is imported by tests and, for the `Path` type, by `validate.ts`.  
Reasoning: File-read outcomes in this inquiry came from the bundled core. `inspect` remains a TypeScript text walk used by the new tests.  
Limits: A consumer can still import `src/read/strict.ts` directly. That path is not the package `./read` export.

### M-C-5
Proposition: When a caller supplies a validator, the core copies a custom path only within the 127-level limit, and keeps a deeper spelling only in a prefix tree.  
Asserting source: changelog Unreleased Fixed entry; `scan.rs` comments; RD-128b.  
Assessment: REFUTED for the live custom scan. The `hits` vector is bounded. The candidate list given to `integer_places` is not.  
Basis: EXECUTED, SOURCE  
Evidence: `evidence/probes/integer-places-count.stdout.json`; `evidence/probes/head-places.counts.txt`; `evidence/probes/base-places.counts.txt`; `crates/parley-vous-core/src/read/file.rs` lines 543-558 at the sealed head; `scan.rs` `DeepPaths::hits`.  
Reasoning: `scan_for` rebuilds every deep path with `ins.deep.hits()` and appends those paths to the validator input. On a 2,000-wrap fraction nest inside a receipt line, head and base both presented 2,001 paths, 2,005,001 segments, and a maximum path length of 2,001. The live Wasm reader handed the same counts to a wrapped `integerPlaces`.  
Limits: Default reads without `validate` do not take this custom path. Native public `scan_line` uses `NumberProfile::Exact`.

### M-C-6
Proposition: The package pin names the Linux CI Wasm core from run 50480282634, SHA-256 `80074c7a41795b4afdd03a18c418b43475e3ee64a2e5679c1679e2af7f7504d5`.  
Asserting source: pull request 678 body; `packages/parley-vous/core/identity.json`.  
Assessment: SUPPORTED  
Basis: EXECUTED  
Evidence: independent download hash in `evidence/identity/independent-wasm-download.json`; worktree `core/parley-vous.wasm` and the evidence artifact both hashed to that digest, 2,203,426 bytes.  
Reasoning: The committed pin, the bundled module, the sealed evidence artifact, and a fresh download of the named artifact are the same bytes.  
Limits: Hash equality does not by itself prove the module was built from this source. The run head SHA reported by GitHub is `c11c50fa7410cdcd807ee6572d44bf907262fedd`. That run report is REPORTED.

### M-C-7
Proposition: CI on the sealed head passed, and `bun test` reported 2136 pass and 0 fail.  
Asserting source: pull request 678 body.  
Assessment: UNRESOLVED as an executed result of this inquiry. The GitHub run conclusion `success` is REPORTED.  
Basis: REPORTED  
Evidence: `gh run view 50480282634` returned conclusion success for head `c11c50fa...`.  
Reasoning: This inquiry ran the new TypeScript tests, `depth.test.ts`, and four core lib tests. It did not re-run the full repository gate.  
Limits: A reported CI pass is not an execution by this role.

### M-C-8
Proposition: A custom integer fraction nested past the limit is still quarantined when the validator names that place.  
Asserting source: changelog; RD-128b; core file tests.  
Assessment: SUPPORTED on the exercised validators.  
Basis: EXECUTED  
Evidence: core tests `a_custom_integer_fraction_at_the_reader_limit_is_quarantined` and `a_custom_integer_fraction_past_the_reader_limit_is_quarantined_not_held_back` passed. `evidence/probes/validated-cost.stdout.json` records a recursive caller schema quarantining `{"n":1.0}` at the limit, past the limit, and at 2,000 wraps.  
Reasoning: Deep paths still reach the validator, which is why those lines quarantine rather than merely holding back.  
Limits: A schema that does not name the deep field will not select it. That is a schema fact, not a missing path.

## Attempts

### M-A-1 Seal and pin
Hypothesis: The worktree or the pin might not be the sealed Linux artifact.  
Attacked contract: sealed head; Linux CI Wasm pin.  
Method: `git rev-parse`; independent `gh run download`; SHA-256 of the download, the evidence artifact, the pin-directory copy, and `packages/parley-vous/core/parley-vous.wasm`.  
Oracle: all four digests equal `80074c7a...` and HEAD equals the sealed head.  
Outcome: NOT_REPRODUCED  
Finding IDs: none  
Artifacts: `evidence/identity/independent-wasm-download.json`; `evidence/identity-hashes.json`  
Limits: Did not rebuild the module. Did not exercise `bridge.core_digest_mismatch` with a deliberately wrong pin.

### M-A-2 TypeScript inspection bound
Hypothesis: `inspect` still copies every deep loose path.  
Attacked contract: issue 462 resource bound on strict inspection.  
Method: head and base `inspect` on the candidate 2,000-level fraction nest; candidate test on head and on a scratch copy with base `strict.ts`.  
Oracle: retained path entries `<= 127*127` on head, and the same test fails on base.  
Outcome: NOT_REPRODUCED on head. The base control failed as the old behavior requires.  
Finding IDs: none  
Artifacts: `evidence/probes/inspect-bound.stdout.json`; `evidence/probes/bun-strict-bound-on-base.stderr.txt`  
Limits: Retained entries are a proxy for the copies the issue named.

Failed sequence, retained: the first `inspect-bound.ts` run imported `../../repo/...` and exited 1. That setup failure is not a product result. See `evidence/probes/inspect-bound-setup-fail.txt`.

### M-A-3 Depth boundary and dropped reports
Hypothesis: the new `path.length` guards drop a number or repeat that the reader still reads, or keep a past-limit path.  
Attacked contract: ordinary valid records and reports at the limit.  
Method: inspect at 126, 127, 128; escaped duplicates; array nests.  
Oracle: 127 kept, 128 dropped, depth still reported.  
Outcome: NOT_REPRODUCED  
Finding IDs: none  
Artifacts: `evidence/probes/inspect-bound.stdout.json`  
Limits: `inspect` is not the live file reader.

### M-A-4 Default live reader
Hypothesis: the Wasm reader no longer returns an at-limit record, or it holds back a deep repeat instead of quarantining it.  
Attacked contract: spec §1.5; RD-128; candidate tests.  
Method: `readReceiptFile` on the copied package with the bundled module whose hash matches the pin; `strict-bound.test.ts` and `depth.test.ts`.  
Oracle: one record at the limit; `line.beyond_reader_limit` past it when the text is otherwise valid; `line.quarantined` for a deep repeat.  
Outcome: NOT_REPRODUCED  
Finding IDs: none  
Artifacts: `evidence/probes/reader-outcomes.stdout.json`; `evidence/probes/bun-strict-depth.stderr.txt`  
Exercised sequence: at-limit record; past-limit hold-back; deep valid hold-back; deep repeat quarantine, with and without `validate`.  
Asserted property: those three outcomes.  
Untested boundary: Python reader; native CLI; recorded `queryReceipts` session path.

### M-A-5 Custom callback paths
Hypothesis: after the prefix-tree change, a caller validator still receives every deep non-integer path, including paths longer than 127.  
Attacked contract: changelog claim that the custom walk copies a path only within the limit; issue 462 bound before the depth decision.  
Method: wrap the package validator and count `integerPlaces` arguments; separately, a scratch core test records the same arguments on head and on base.  
Oracle: a bound copy would not present max path 2001 or 2,005,001 segments. Base is the known-old control.  
Outcome: CONFIRMED_FINDING  
Finding IDs: M-F-1, M-F-2  
Artifacts: `evidence/probes/integer-places-count.stdout.json`; `evidence/probes/head-places.counts.txt`; `evidence/probes/base-places.counts.txt`  
Limits: The native counter returns no selected places, so the line is held back. The count is of paths presented, which is the allocation under attack.

Failed sequence, retained: the first native probe used `std::` in a `no_std` crate and did not compile. See `evidence/probes/head-places-setup-fail.txt`.

### M-A-6 Custom deep cost
Hypothesis: a validated read of a deep fraction nest still does work that grows with the square of the depth, before the depth refusal.  
Attacked contract: bound inspection allocation before depth limits; spec §1.5, a reader must not crash.  
Method: time default and validated `readReceiptFile` on the same deep fraction lines.  
Oracle: default 5,000-level read stays near the other default deep reads; a bounded custom path should not take minutes on 5,000 levels if the default path takes under 100 ms.  
Outcome: CONFIRMED_FINDING for the validated path. No crash was observed.  
Finding IDs: M-F-1  
Artifacts: `evidence/probes/validated-cost.stdout.json`; `evidence/probes/validated-5000.stdout.json`; `evidence/probes/default-5000.stdout.json`  
Measured times, one trial each, not a benchmark: default 2,000-wrap read 90 ms; validated 2,000-wrap read 12,201 ms and 15,959 ms in two trials; default 5,000-wrap read 83 ms and 99 ms; validated 5,000-wrap read 361,453 ms. During the 5,000 validated read, sampled RSS was about 1.6 to 2.2 GiB.  
Limits: One host, one trial at 5,000. Base Wasm is not in the base commit, so the validated Wasm timing was not replayed on the old module. Native head and base presented the same path counts at 2,000.

### M-A-7 Custom integer quarantine
Hypothesis: dropping deep paths from `hits` makes a deep custom integer fraction hold back instead of quarantine.  
Attacked contract: spec §1.5, invalid text is quarantined even when deep.  
Method: repository core tests; recursive caller schema with `n` as integer and `1.0` nested past 127.  
Oracle: `line.quarantined`, not `line.beyond_reader_limit`.  
Outcome: NOT_REPRODUCED  
Finding IDs: none  
Artifacts: `evidence/probes/cargo-core-lib.stdout.txt`; `evidence/probes/validated-cost.stdout.json`  
Limits: The first deep-`n` attempt in `reader-outcomes.ts` used a schema that did not name the nested `n`. That attempt returned `line.beyond_reader_limit` and is not evidence of a missed quarantine. The later recursive schema is the oracle that matches the contract.

### M-A-8 Candidate core witnesses
Hypothesis: the new core tests do not pass on this head.  
Attacked contract: RD-128b.  
Method: `cargo test -p parley-vous-core --lib` for the four named tests, in a scratch copy.  
Oracle: those tests pass.  
Outcome: NOT_REPRODUCED  
Finding IDs: none, except that passing them does not retire M-F-1.  
Artifacts: `evidence/probes/cargo-core-lib.stdout.txt`  
Limits: Lib tests only. `cargo fmt`, clippy, the Wasm build, and the boundary suites were not run.

## Findings

### M-F-1
Related claims: M-C-5, M-C-8  
Status: CONFIRMED  
Basis: EXECUTED, SOURCE  
Evidence: M-A-5, M-A-6; head `file.rs` rebuilds deep paths before `integer_places`; changelog sentence that the custom walk "now copies a path only within the limit".  
Impact: a caller supplies `validate` and reads a line nested far past 127 with a loose number at each level → the reader materializes every deep path and asks `integerPlaces` before it applies the depth refusal → a 2,000-level line took about 12 to 16 seconds and a 5,000-level line took 361 seconds, while the same default read took under 100 ms. The line was still held back. No crash was observed.  
Severity: HIGH. The trigger is a public read option. The consequence is loss of reader availability on that call, and the claimed bound is not the allocation the custom path performs. Default reads are outside this trigger.  
Prevalence: every validated read of this fixture shape in this inquiry. Default `readReceiptFile` does not pass a validator. Callers can.  
Origin: PRE_EXISTING for the callback inputs, which match the base native counts. EXPOSED by this change's claim that those copies are now bounded. The TypeScript `inspect` square growth named by issue 462 is separately fixed.  
Intentionality: UNKNOWN. The code comments say deep spellings stay available to the callback. The changelog says paths are copied only within the limit.  
Disclosure: UNDISCLOSED to package consumers of the custom bound. The changelog states the opposite of the measured callback input.  
Disposition: REQUIRED_REPAIR  
Decision relevance: issue 462 asks for a bound applied early; the repository asks living documentation to describe behavior that exists. This finding bears on both for the custom live path.  
Next check: count `integer_places` paths after any repair, on the same 2,000-level fixture, and repeat the validated 5,000-level read.

### M-F-2
Related claims: M-C-5  
Status: CONFIRMED  
Basis: EXECUTED, SOURCE  
Evidence: changelog Unreleased Fixed entry for #462; RD-128b expected result, which bounds hit path entries and deep segment count, not `integer_places` inputs; M-A-5.  
Impact: a maintainer or consumer reads that the custom walk copies a path only within the limit → they treat RD-128b as the witness of that bound → the live custom scan still presents 2,005,001 path segments at 2,000 wraps.  
Severity: MODERATE. The false sentence can cause a wrong acceptance of the custom bound. The runtime cost is M-F-1.  
Prevalence: the changelog and RD-128b row added by this change.  
Origin: INTRODUCED  
Intentionality: UNKNOWN  
Disclosure: the sentence is published in the changelog and the test-plan row; the missing callback measurement is not stated.  
Disposition: REQUIRED_REPAIR  
Decision relevance: issue 462 requires verified behavior changes to be recorded as the repository requires, and a witness that observes the reported behavior.  
Next check: the replacement text must match a measured `integer_places` input, or must say that those paths are rebuilt for the callback.

## Stateful coverage matrix

| Row | Status | Attempts | Asserted property | Reference | Outcome | Untested |
| --- | --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | none | This change has no poll or retry loop. | N/A | N/A | N/A |
| Saved positive evidence | INAPPLICABLE | none | The change does not keep a prior positive receipt across a later refusal. | N/A | N/A | N/A |
| Identity, switch, or readiness | EXERCISED | M-A-1, M-A-4 | Bundled core bytes match the pin; a matching load reads receipts. | `core-loader.ts`; independent Wasm hash | Pin match held. Default reads completed. | Deliberate digest mismatch; incomplete Wasm read |
| CLI and recovery commands | INAPPLICABLE | none | No recovery command is generated by this change. | N/A | N/A | Native CLI read of the same fixtures |
| Repository conventions | EXERCISED in part | M-A-4, M-A-8 | New tests and named core tests run; docs rows exist. | `bun test` of the two reader files; `cargo test --lib` of the four core tests | Those commands passed. | Full `bun test`, `bun run check`, `bun run typecheck`; clippy; Wasm boundary suites |

## Faulty-probe corrections

1. `inspect-bound.ts` first failed to import the copied sources. Corrected path, rerun, exit 0. The failed run is retained and is not a product result.
2. `reader-outcomes.ts` asked whether a deep `n:1.0` quarantines, using a schema that did not declare that nested field. The hold-back from that attempt is withdrawn as an accusation. The recursive schema later quarantined the same shape.
3. The first native path-count probe did not compile under `no_std`. After `extern crate std`, head and base counts were recorded. The compile failure is not a product result.

## Limits and untried vectors

- Full repository gate was not re-run. CI success remains REPORTED.
- No macOS Wasm rebuild was compared with the pin. The pin was checked against the Linux artifact only.
- Base Wasm is not stored in the base commit, so validated Wasm timings were not repeated on the old module. Native callback path counts were compared.
- 50,000 and 500,000 levels were read by `depth.test.ts` without a validator. Those depths were not timed with `validate`.
- Peak RSS of the 5,000-level validated read was sampled, not traced continuously.
- `inspect` of wide objects, long keys, and non-JSON text was not swept.
- Python, native CLI, and the recorded query session were not executed.
- `core-lines.md` Table 2 still says the TypeScript reader holds back a deep invalid line. `depth.test.ts` expects quarantine. That table was not changed by this diff. It was not pursued as a finding of this pull request.
- No mutant of the repaired `inspect` guards was run through `run_mutant.py`. The base `strict.ts` substitution is the old-behavior control for the TypeScript tests.

## What this testimony does not decide

No READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED value is issued here. No Repair Menu and no probe-graduation decision are issued here.
