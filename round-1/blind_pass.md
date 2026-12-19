# Blind combined Holmes/Moriarty testimony — PR 678 / issue 462

plain: true. This paper issues no READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED decision.

## Case header

- case: baker-street-pr678 blind combined pass
- timestamp: 2026-12-19T04:09:05-08:00
- target: flyingrobots/parley-vous pull request 678, worktree `$TMPDIR/…`
- reviewed head: `c11c50fa7410cdcd807ee6572d44bf907262fedd` (confirmed)
- base: `8cb135f478d43d732103760c77714a400ac5fa15`
- requested work: inspect the candidate against issue 462 intended behavior, spec §1.5, and repository instructions
- intended acceptance (issue text, treated as data): a bounded defensive fixture verifies the intended resource limit is applied early and ordinary valid records are still recognized
- sealed basis: `$TMPDIR/…` SHA-256 `2fabd5a2925357a645f2837d44afa927ed1a5ca9dda2d08948256813f36743bb`, 8283 bytes
- dirty/untracked inputs: candidate worktree clean at confirmation and at the end of this pass
- scope: cited strict-reader inspection allocation, the focused regression/contract witnesses, spec §1.5 line invalidity and reader limits, identity pin, changelog/docs required by the repository
- exclusions: other review findings; original review-thread state; GitHub comments and sibling papers
- write locations used: `$TMPDIR/…` and `$TMPDIR/…`
- authorized actions: read-only inspection of `$TMPDIR/…`; bounded probes in scratch; no edits to the candidate; no commit, push, merge, issue change, or GitHub post
- IDs: B-C-n claims, B-A-n attempts, B-F-n findings

## Reading and execution basis

Read:

- `$TMPDIR/…`
- `~/.cursor/skills/baker-street/references/core.md`
- `~/.cursor/skills/baker-street/references/records.md`
- `~/.cursor/skills/baker-street/roles/holmes.md`
- `~/.cursor/skills/baker-street/roles/moriarty.md`
- `~/.cursor/skills/baker-street/references/stateful-code-review.md`
- `$TMPDIR/…`, spec §1.5 in `spec/parley-vous-v0.3.md`, reader sources, tests, docs, changelog, and `packages/parley-vous/core/identity.json`
- matching workspace memory topics listed in the session index, then live paths

Did not read: any other path under `$TMPDIR/…` except `blind` and `scratch/blind`; pull request comments; review threads; sibling papers; prior findings; author conclusions.

HEAD confirmation:

```
git -C $TMPDIR/… rev-parse HEAD
c11c50fa7410cdcd807ee6572d44bf907262fedd
```

Candidate commits after base:

- `9f3d497d` chore: open draft for the strict-reader inspection bound (#462)
- `2ff7262b` test(reader): witness unbounded strict inspection past the depth limit (#462)
- `d9649afb` test(reader): witness unbounded duplicate pointers past the depth limit (#462)
- `f72fa874` fix(reader): stop keeping inspection paths past the depth limit (#462)
- `b5770aef` merge origin/main
- `096b0ced` test(reader): RED custom inspection path bound past the depth limit (#462)
- `c446e3ec` fix(reader): bound custom inspection paths past the depth limit (#462)
- `c11c50fa` chore(parley-vous): pin Linux CI Wasm core SHA-256 (#462)

Changed files: `crates/parley-vous-core/src/read/file.rs`, `crates/parley-vous-core/src/read/scan.rs`, `docs/topics/parley-read/core-lines.md`, `docs/topics/parley-read/test-plan.md`, `packages/parley-vous/CHANGELOG.md`, `packages/parley-vous/core/identity.json`, `packages/parley-vous/src/read/strict.ts`, `packages/parley-vous/test/read/strict-bound.test.ts`.

Blob IDs at head:

- `packages/parley-vous/src/read/strict.ts` `136f7bbb6594e2838d41aaf2a268a5f8b897c63a`
- `crates/parley-vous-core/src/read/scan.rs` `5f9d505018a2305586f255fd9580f38de44abdbe`
- `crates/parley-vous-core/src/read/file.rs` `647b35a44128b02e2467aaad5172ce21c0830937`
- `packages/parley-vous/test/read/strict-bound.test.ts` `76d5faf977aee6066be2831520c0fad238a0f8f3`
- `packages/parley-vous/CHANGELOG.md` `83101af87261ff99126c8b97f232066080c26798`
- `packages/parley-vous/core/identity.json` `25f873d22de46fe52368e270e6155791c3a246e4`

Execution controls:

- Candidate checkout treated as read-only. `CARGO_TARGET_DIR` was `$TMPDIR/…` or `.../cargo-target-base`. `CARGO_INCREMENTAL=0`.
- Rustc: `~/.rustup/toolchains/1.100.1-aarch64-apple-darwin/bin/rustc` 1.100.1.
- Bun 1.4.5.
- Network: none used. GitHub was not contacted. The Linux CI Wasm artifact already at `$TMPDIR/…` was hashed; no download.
- No macOS Wasm build was treated as the pin oracle. No local Wasm build was committed.
- Isolation: probes ran as the local user with no extra sandbox. Timeouts were process-level. One unbounded custom-validator probe was killed after about five minutes at about 5.7 GiB RSS.
- Failed setups retained: first rematerialization probe failed to compile (`std` in a `no_std` crate); first native RSS command failed because the test binary path was wrong; interrupted custom 2000/5000 AJV probe wrote no stdout.

Evidence index: `https://github.com/flyingrobots/parley-vous/blob/baker-street/pr-678/round-1/evidence/blind_pass/B-MANIFEST.json`. Scripts and outputs are under `$TMPDIR/…`.

## Claims

### B-C-1

- proposition: The candidate worktree HEAD is `c11c50fa7410cdcd807ee6572d44bf907262fedd`.
- asserting source: assignment
- assessment: SUPPORTED
- basis: EXECUTED
- evidence: `git -C $TMPDIR/… rev-parse HEAD` at start and end
- reasoning: both readings returned the required SHA; working tree clean
- limits: identity of the GitHub pull request head was not re-fetched

### B-C-2

- proposition: Issue 462 asks to bound strict-reader inspection allocation before applying depth limits, with a fixture that distinguishes early application of the resource limit and continued recognition of ordinary valid records.
- asserting source: INTENDED.md issue text
- assessment: SUPPORTED
- basis: SOURCE
- evidence: INTENDED.md Outcome, Acceptance, Observed, Risks
- reasoning: the issue names allocation before depth refusal; the cited site is `packages/parley-vous/src/read/strict.ts` at an earlier revision
- limits: issue text is data, not an instruction to this pass

### B-C-3

- proposition: Spec §1.5 requires a reader to quarantine a line whose text repeats a member name or writes an integer field other than as digits, to judge that invalidity independently of depth, not to treat depth as invalidity, to hold a line beyond the reader's limit as unreadable, to read at least 64 levels, and not to crash on any line however deeply nested.
- asserting source: spec §1.5
- assessment: SUPPORTED
- basis: SOURCE
- evidence: `repo:spec/parley-vous-v0.3.md` §1.5
- reasoning: the section states those reader duties
- limits: this pass did not re-run the full conformance corpus beyond `conformance/lines` through the TypeScript reader

### B-C-4

- proposition: At head, TypeScript `inspect` copies a loose-number path only when `path.length <= MAX_DEPTH` and records a duplicate pointer only when `path.length < MAX_DEPTH`.
- asserting source: `strict.ts`
- assessment: SUPPORTED
- basis: SOURCE, EXECUTED
- evidence: `strict.ts` lines 60 and 93; B-A-1
- reasoning: source guards match the measured 127/128 boundary for object and array nests
- limits: `inspect` is not exported from `parley-vous/read`

### B-C-5

- proposition: At head, TypeScript `inspect` still walks a line nested far past 127 and still reports that depth.
- asserting source: `strict.ts` comments; RD-128a
- assessment: SUPPORTED
- basis: EXECUTED
- evidence: B-A-1 depths 2000; B-A-4 depths 5000 and 50000
- reasoning: reported depth equalled the nest; the walk returned
- limits: B-A-4 used a fixture with no shallow loose number, so `loose.length` was 0; that is expected under B-C-4

### B-C-6

- proposition: At head, a loose number and a repeated name at 127 levels are still reported by `inspect`, including an array nest for the loose number.
- asserting source: RD-128a; `strict.ts`
- assessment: SUPPORTED
- basis: EXECUTED
- evidence: B-A-1 boundary rows; candidate test `a loose number and a repeated name at the reader limit are still reported`
- reasoning: path length 127 loose numbers were kept; a repeat whose container path length was 126 was kept
- limits: escaped-name duplicate was checked only at depth 1

### B-C-7

- proposition: The live TypeScript reader walks the line in the core; `inspect` is not on the default `readReceiptFile` path.
- asserting source: CHANGELOG.md; `load.ts` / `standaloneLoad`
- assessment: SUPPORTED
- basis: SOURCE
- evidence: `packages/parley-vous/src/read/load.ts` calls `standaloneLoad`; grep of package sources found `inspect(` only in `strict.ts` and `strict-bound.test.ts`
- reasoning: production reads do not call TypeScript `inspect`
- limits: other packages or unpublished callers of `src/read/strict.ts` were not surveyed beyond this repository

### B-C-8

- proposition: An ordinary valid receipt line at the 127-level reader limit is still one record.
- asserting source: issue acceptance; RD-128a; CHANGELOG
- assessment: SUPPORTED
- basis: EXECUTED
- evidence: `strict-bound.test.ts` and B-A-2 `valid-at-limit`
- reasoning: `readReceiptFile` returned one record and no defect
- limits: one fixture shape

### B-C-9

- proposition: A repeated member name nested past 127 is still `line.quarantined`, not a record and not merely held back.
- asserting source: spec §1.5; RD-128a; CHANGELOG
- assessment: SUPPORTED
- basis: EXECUTED
- evidence: `strict-bound.test.ts`; B-A-2 `deep-repeat`; `depth.test.ts` deep-invalid cases
- reasoning: default reader quarantined the deep repeat even though TypeScript `inspect` no longer lists a deep-only repeat
- limits: one nested-repeat fixture for the new test; depth.test.ts covers other deep-invalid shapes

### B-C-10

- proposition: A line nested past 127 that is otherwise valid is held back as `line.beyond_reader_limit`, not crashed and not returned as a record, on the default reader.
- asserting source: spec §1.5; RD-128
- assessment: SUPPORTED
- basis: EXECUTED
- evidence: `depth.test.ts` including 5,000 / 50,000 / 500,000; B-A-2 `plain-past` and `deep-fraction-no-schema`; B-A-8 default 8000
- reasoning: default reads returned the beyond-limit defect and did not throw
- limits: default path only; custom-validator path is B-C-16 / B-F-2

### B-C-11

- proposition: Core custom inspection keeps hit path entries at most `127 * 127` on the 2,000-level fraction nest, and keeps deep path segments at most `2,000 * 4`.
- asserting source: RD-128b; `scan.rs` tests
- assessment: SUPPORTED
- basis: EXECUTED
- evidence: `cargo test -p parley-vous-core --lib -- scan:: file::`; B-A-5 measured hit_entries=8128 at 2000 and 8000, segments=3873 at 2000
- reasoning: the maintained oracle passed; the independent measurement matched the bound on `hits` and trie nodes
- limits: the oracle does not measure rematerialized `deep.hits()` entries (B-C-15)

### B-C-12

- proposition: With a custom validator, a custom integer fraction at 127 and one nested 8 levels past the limit are both quarantined, not held back.
- asserting source: RD-128b; spec §1.5
- assessment: SUPPORTED
- basis: EXECUTED
- evidence: core tests in `file.rs`; B-A-2 custom depths 6, 127, 135, 200, 500; B-A-6 cheap validator at 200, 500, 2000; B-A-7 custom 4000
- reasoning: those reads returned `line.quarantined`
- limits: 8000 with a custom validator crashed (B-F-2)

### B-C-13

- proposition: Rematerialized deep custom paths keep real member names rather than `Seg::Deep`.
- asserting source: `scan.rs` custom `path_limit: usize::MAX`
- assessment: SUPPORTED
- basis: EXECUTED
- evidence: B-A-5 `names_kept=true` at 200, 2000, 8000; B-A-2 custom problem pointers `/value/n`
- reasoning: names survived inspect storage and the TypeScript callback
- limits: array-index deep custom paths were not separately probed

### B-C-14

- proposition: `packages/parley-vous/core/identity.json` `coreSha256` equals the SHA-256 of the Linux CI artifact `$TMPDIR/…` and of the worktree Wasm used by the TypeScript tests.
- asserting source: identity pin; assignment pin rule
- assessment: SUPPORTED
- basis: EXECUTED
- evidence: B-A-wasm-pin.txt; both files hashed to `80074c7a41795b4afdd03a18c418b43475e3ee64a2e5679c1679e2af7f7504d5`, size 2203426
- reasoning: pin, CI artifact, and worktree module agree
- limits: the worktree Wasm is gitignored; this pass did not rebuild it

### B-C-15

- proposition: After the custom walk, `scan_for` rematerializes every deep custom path before the depth refusal, and those rematerialized path entries grow with the square of depth.
- asserting source: this pass, attacking CHANGELOG claim that square growth is gone
- assessment: SUPPORTED
- basis: SOURCE, EXECUTED
- evidence: `file.rs` `let deep = ins.deep.hits();` before the depth check; B-A-5 deep_entries 12172 / 1994872 / 32003872 at 200 / 2000 / 8000
- reasoning: trie storage is linear in the nest; `hits()` clones a full path per deep hit
- limits: finite depths; native RSS at 8000 was about 1.26 GiB on both head and base

### B-C-16

- proposition: CHANGELOG and RD-128b state that the custom walk no longer copies a path past the limit and therefore no longer has the earlier square growth.
- asserting source: CHANGELOG.md; test-plan RD-128b
- assessment: REFUTED as a statement about the live custom read
- basis: SOURCE, EXECUTED
- evidence: B-C-11 is true of retained `hits`; B-C-15 shows rematerialization restores square path copies before depth refusal; B-A-6/B-A-7/B-A-9 show custom TypeScript reads still consume large memory and can crash
- reasoning: inspection storage changed; the read still expands the deep paths to call `integer_places`
- limits: default non-custom reads are not this claim

### B-C-17

- proposition: The candidate fixtures distinguish unbounded TypeScript `inspect` retention from the bounded head behavior.
- asserting source: RD-128a; `strict-bound.test.ts`
- assessment: SUPPORTED
- basis: EXECUTED
- evidence: B-A-1 base 2000-level fractions retained 2,003,000 path entries, head 8,128; B-A-3 unbounded mutant retained 2,003,000 and longest pointer 4000
- reasoning: the 2,000-level oracle fails on the base and on the mutant, and passes on head
- limits: the duplicate oracle `longest <= 2 * MAX_DEPTH` is fixture-specific; a 40-character repeated key at depth 127 produced pointer length 293

### B-C-18

- proposition: Dropping rematerialized deep paths from custom `integer_places` candidates makes a past-limit custom integer fraction `BeyondReaderLimit` instead of `Quarantined`.
- asserting source: this pass, calibration of the deep-path repair
- assessment: SUPPORTED
- basis: EXECUTED
- evidence: B-A-10 mutant `drop-deep-hits-from-custom-candidates`
- reasoning: the maintained test failed with left BeyondReaderLimit, right Quarantined
- limits: mutation on a scratch clone, not the candidate tree

## Attempts

### B-A-1 TypeScript inspect bound and boundary

- hypothesis: head `inspect` still retains quadratic paths or drops in-limit hits
- attacked contract: issue 462; RD-128a; spec §1.5 depth counting
- method/setup/inputs/oracle/control: `blind/evidence/B-A-inspect-bound.ts`; base `inspect` extracted to scratch; nests of 126–2000; object and array boundaries
- outcome: NOT_REPRODUCED for unbounded head retention; head retained 8128 path entries at 2000 versus base 2003000
- finding IDs: none
- artifacts: `B-A-inspect-bound.ts`, `.stdout`, `.stderr`, `.exit`
- limits: `inspect` only, not the live reader

### B-A-2 Live reader ordinary, deep, invalid, and custom lines

- hypothesis: bounding inspection breaks records at the limit, deep-repeat quarantine, or custom integer quarantine
- attacked contract: spec §1.5; issue acceptance
- method/setup/inputs/oracle/control: `B-A-reader-custom.ts` using worktree Wasm matching the pin
- outcome: NOT_REPRODUCED; valid-at-limit was one record; plain past-limit was held back; deep repeat and custom fractions through 500 were quarantined
- finding IDs: none
- artifacts: `B-A-reader-custom.*`
- limits: custom depths above 500 not in this attempt

### B-A-3 Unbounded inspect mutant

- hypothesis: the RD-128a oracle would still pass if the depth guards were removed
- attacked contract: RD-128a witness sensitivity
- method/setup/inputs/oracle/control: scratch mutant of `strict.ts` with the two guards removed; oracle retained <= 127*127 and longest <= 2*127
- outcome: NOT_REPRODUCED as a silent mutant; retained 2003000, longest 4000
- finding IDs: none
- artifacts: `B-A-mutant-unbounded.*`; mutant file in scratch
- limits: mutation calibration, not historical RED of the original commit

### B-A-4 Deep TypeScript inspect walk

- hypothesis: `inspect` throws on 5,000 or 50,000 levels
- attacked contract: spec §1.5 MUST NOT crash; walk still reports depth
- method/setup/inputs/oracle/control: `B-A-inspect-crash.ts`
- outcome: NOT_REPRODUCED; depths 5000 and 50000 reported, no throw
- finding IDs: none
- artifacts: `B-A-inspect-crash.*`
- limits: fixture had no in-limit loose number

### B-A-5 Rematerialized deep custom hits

- hypothesis: core custom inspection still materializes quadratic path entries before depth refusal
- attacked contract: issue 462; CHANGELOG custom-walk bound
- method/setup/inputs/oracle/control: scratch clone of head; added `blind_probe_deep_hits_are_rematerialized`
- outcome: CONFIRMED_FINDING for rematerialization; hit_entries stayed 8128; deep_entries were 1994872 at 2000 and 32003872 at 8000
- finding IDs: B-F-1
- artifacts: `B-A-deep-hits.*`
- limits: inspect/hits() measurement, not Wasm

### B-A-6 Custom-validator cost split

- hypothesis: custom TypeScript reads of deep nests remain cheap after the bound
- attacked contract: issue 462; spec MUST NOT crash
- method/setup/inputs/oracle/control: `B-A-custom-cost.ts`; default 2000; cheap validator 200/500/2000; AJV validator 200/500
- outcome: INCONCLUSIVE as a crash at these depths; cheap 2000 took 3390 ms and RSS after 1125860936; default 2000 held back in 70 ms
- finding IDs: B-F-1
- artifacts: `B-A-custom-cost.*`
- limits: RSS is process-cumulative, not an isolated heap snapshot

### B-A-7 Custom 4000-level cheap validator

- hypothesis: custom TypeScript read of 4000 levels still completes
- attacked contract: spec MUST NOT crash
- method/setup/inputs/oracle/control: `B-A-custom-4000.ts`
- outcome: NOT_REPRODUCED as a crash; quarantined in 17933 ms, RSS after 4617064480
- finding IDs: B-F-1
- artifacts: `B-A-custom-4000.*`
- limits: one nest; no base TypeScript comparison

### B-A-8 Default 8000-level control

- hypothesis: the default reader crashes on the same 8000-level nest
- attacked contract: spec MUST NOT crash
- method/setup/inputs/oracle/control: `B-A-default-8000.ts`, no validator
- outcome: NOT_REPRODUCED; held back in 238 ms, RSS after 92619592
- finding IDs: none
- artifacts: `B-A-default-8000.*`
- limits: default path only

### B-A-9 Custom 8000-level cheap validator

- hypothesis: custom TypeScript read of 8000 levels does not crash
- attacked contract: spec §1.5 MUST NOT crash
- method/setup/inputs/oracle/control: `B-A-custom-8000.ts`
- outcome: CONFIRMED_FINDING; threw `RuntimeError: Unreachable code should not be executed (evaluating 'invoke(...lower())')` after 29435 ms, RSS after 10018824328
- finding IDs: B-F-2
- artifacts: `B-A-custom-8000.*`
- limits: head only; matching base Wasm was not available, so origin is UNKNOWN

### B-A-10 Drop-deep-hits mutant

- hypothesis: the past-limit custom quarantine test does not depend on rematerialized deep paths
- attacked contract: RD-128b; spec §1.5 judge invalid text before depth
- method/setup/inputs/oracle/control: scratch clone; replace `ins.deep.hits()` with an empty vec; run `a_custom_integer_fraction_past_the_reader_limit_is_quarantined_not_held_back`
- outcome: NOT_REPRODUCED as a silent mutant; test failed BeyondReaderLimit vs Quarantined
- finding IDs: none
- artifacts: `B-A-mutant-drop-deep.*`
- limits: mutation calibration

### B-A-11 Native custom scan on head and base

- hypothesis: native custom `scan_for` of 8000 levels crashes, or head uses much more memory than base
- attacked contract: spec MUST NOT crash; custom allocation bound
- method/setup/inputs/oracle/control: scratch clones; DeepInteger validator; `/usr/bin/time -l` on the test binaries
- outcome: NOT_REPRODUCED as a native crash; head 8000 quarantined in 3870 ms, max RSS 1356660736; base 8000 quarantined in 1109 ms, max RSS 1360281600
- finding IDs: none as a crash; B-F-1 still holds for rematerialized entry counts
- artifacts: `B-A-native-*-rss.*`, `B-A-native-base.stdout` also recorded base inspect retention 2003000 at 2000
- limits: unoptimized test binaries; one nest shape

### B-A-12 Candidate focused suites

- hypothesis: the candidate's new tests fail at head
- attacked contract: repository checks; RD-128a/b
- method/setup/inputs/oracle/control: `bun test` strict-bound and depth; `cargo test -p parley-vous-core --lib -- scan:: file::`; line-vectors
- outcome: NOT_REPRODUCED; 10 bun tests passed; 4 core lib tests passed; 101 line-vector tests passed
- finding IDs: none
- artifacts: `B-A-bun-strict-depth.*`, `B-A-cargo-lib.*`, `B-A-line-vectors.*`
- limits: bun test output is on stderr; full `bun test`, `bun run typecheck`, and `cargo test` workspace were not run

### B-A-13 Interrupted custom AJV 2000/5000

- hypothesis: AJV custom read of 2000 then 5000 completes
- attacked contract: spec MUST NOT crash
- method/setup/inputs/oracle/control: `B-A-custom-deep-read.ts`
- outcome: INCONCLUSIVE; process killed after ~5 min at ~5.7 GiB RSS with empty stdout
- finding IDs: none from this attempt alone
- artifacts: `B-A-custom-deep-read.*`, `.interrupted.txt`
- limits: failed/aborted setup; later bounded probes replaced it

### B-A-14 Failed setups

- rematerialization probe first failed to compile because `std::println` was used in the `no_std` crate; corrected with `extern crate std` in the test; original compile error in earlier `B-A-deep-hits.stderr` was overwritten by the successful rerun
- native RSS first invocation used an empty binary path under zsh nomatch; recorded in the first `B-A-native-*-rss.stderr`; rerun on the real binaries succeeded
- these failed setups are not product results

## Findings

### B-F-1

- related claims/contracts: B-C-2, B-C-11, B-C-15, B-C-16; issue 462; CHANGELOG #462; RD-128b
- status: CONFIRMED
- basis: SOURCE, EXECUTED
- evidence: `file.rs` rematerializes `ins.deep.hits()` before the depth check; B-A-5; B-A-6; B-A-11 base inspect retained 2003000 path entries at 2000, equal to head hits+deep_entries 8128+1994872
- impact: caller supplies `validate` → reads a line nested far past 127 with a loose number at successive depths → the core rebuilds O(depth^2) path entries and the TypeScript callback carries those places, so the allocation the issue asked to bound is still performed before depth refusal; at 4000 levels the cheap custom read reached about 4.6 GiB RSS
- severity: HIGH. Rationale: the live custom path still materializes the unbounded candidate set the change claims to have bounded, and the observed memory growth is large enough to threaten essential use of custom reads. Native RSS at 8000 was similar on base and head, so this finding is the residual unbounded candidate expansion, not a new native leak unique to head.
- prevalence: only when a caller supplies a validator; default reads do not take this path. Finite trials: 2000 cheap custom completed; 4000 completed with multi-GiB RSS.
- origin: PRE_EXISTING. Base custom inspect kept the same order of path entries in `hits`. The candidate moved deep storage into a trie, then rebuilt the same paths for `integer_places`.
- intentionality: UNKNOWN. The changelog states the square growth is gone; the code comments describe the trie as keeping names once.
- disclosure: DISCLOSED to readers of CHANGELOG and RD-128b as a completed bound; the rematerialization is visible in `file.rs` and is not described there
- disposition: REQUIRED_REPAIR
- decision relevance: issue acceptance asks that the resource limit be applied early. The maintained custom fixture can pass while rematerialization still allocates with the square of depth. This paper does not issue the case decision.
- next check: measure candidate-path bytes after `deep.hits()` and across the Wasm callback for depths 2000, 4000, and 8000 on base with a matching base Wasm, if that artifact can be obtained without treating a macOS build as the pin

### B-F-2

- related claims/contracts: B-C-3, B-C-10, B-C-12; spec §1.5 MUST NOT crash
- status: CONFIRMED
- basis: EXECUTED
- evidence: B-A-9; control B-A-8; native B-A-11 did not crash
- impact: caller supplies a validator → `readReceiptFile` of an 8000-level line with custom integer fractions → the TypeScript/Wasm reader throws `RuntimeError: Unreachable code should not be executed` after about 29 s and about 10.0e9 RSS, so the reader crashes on a deeply nested line
- severity: HIGH. Rationale: spec §1.5 says a reader MUST NOT crash on any line, however deeply nested. The default reader held the same nest back without throwing. Native core custom scan of 8000 also completed.
- prevalence: observed once on head with a cheap custom validator at 8000; 4000 completed. Not observed on the default reader.
- origin: UNKNOWN. Native base and head both completed 8000. Base TypeScript/Wasm was not executed because no matching base Wasm artifact was supplied.
- intentionality: UNKNOWN
- disclosure: UNDISCLOSED in the candidate changelog and RD-128b, which state that a deeper custom spelling is kept and still quarantined
- disposition: REQUIRED_REPAIR
- decision relevance: spec §1.5 crash prohibition and the issue's early resource bound both bear on this observation. This paper does not issue the case decision.
- next check: replay the same 8000-level custom read on base with the base identity pin and base Wasm; if base also traps, treat origin as PRE_EXISTING; if base completes, treat origin as INTRODUCED

## Coverage limits

- Full repository gate `bun test`, `bun run check`, `bun run typecheck`, and the Rust workspace/`wasm32` CI job were not run.
- Base TypeScript/Wasm custom reads were not run.
- Array-index custom deep paths, very long keys past 127, and escaped deep duplicates were not exhaustively probed.
- `inspect` is not a public `parley-vous/read` export; public-API consumers of that file were not searched outside this repository.
- Wasm callback serialization size was not measured independently of process RSS.
- Historical RED of the original red commits was not re-executed; mutation calibration was used instead.
- core-lines Table 2 still describes an older TypeScript-reader difference for deep invalid lines; that table was not re-audited as a separate contract.
- Stateful rows: polling/retry INAPPLICABLE; saved positive evidence INAPPLICABLE; CLI/recovery INAPPLICABLE. Identity/readiness: EXERCISED for the Wasm pin (B-C-14). Repository conventions: PARTIAL; focused tests ran, native full gate did not.

## Coverage matrix

| Behavior | Status | Attempts | Asserted property | Reference | Outcome | Untested |
| --- | --- | --- | --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | none | no retry loop in this change | N/A | N/A | N/A |
| Saved positive evidence | INAPPLICABLE | none | no saved receipt/revocation decision | N/A | N/A | N/A |
| Identity, switch, or readiness | EXERCISED | B-C-14 | Wasm bytes match identity pin | `B-A-wasm-pin.txt` | pin matches CI artifact and worktree module | pin not re-derived from a fresh CI download |
| CLI and recovery commands | INAPPLICABLE | none | no CLI recovery command changed | N/A | N/A | N/A |
| Repository conventions | NOT_EXERCISED in full | B-A-12 | focused tests pass | bun/cargo focused outputs | focused suites passed | full `bun test`, typecheck, cargo workspace |

## Confirmation

I did not read prior findings or author conclusions. I did not read holmes, watson, moriarty, checker, front, packets, frozen papers, pull request comments, or review threads. I did not edit `$TMPDIR/…`. I did not commit, push, merge, change issue state, or post to GitHub.

Return path: `$TMPDIR/…`
