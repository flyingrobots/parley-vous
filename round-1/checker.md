# Decision check — bs-pr675-2026-12-19

This paper is the decision check for pull request flyingrobots/parley-vous#675 at sealed head `5d6690cdd9a60472e585dbebf1e6c64917ffbc91`. It does not issue the Agency decision.

## Reviewer basis

| Field | Value |
| --- | --- |
| Case | `bs-pr675-2026-12-19` |
| Role | Decision checker |
| Timestamp | 2026-12-19T10:14:56Z |
| Actual reviewer basis | FRESH_AGENT |
| Prior exposure | None to this case before this assignment. I had not read the pull request, issue 221, or the case papers. Workspace memory indexes named architecture and protocol-rule topics; those notes did not mention this case and were not used as evidence. |
| Author overlap | None. I did not author the change. Commit trailers name Agent-Tool Grok Build in an earlier session; that authorship is not mine. |
| Phase | `decision_check` |
| Voice | Plain, as the checker brief requires |
| Target HEAD verified | `$TMPDIR/…` HEAD `5d6690cdd9a60472e585dbebf1e6c64917ffbc91`; tree `1d2eace9baa4d528a26d5a6fef04e51147c9dc28`; `git status --porcelain=v1 -uall` empty; merge-base with recorded base `d930bed09d0ff04d64b7b2670d5402d995692472` |
| Write directory | `$TMPDIR/…` |
| Cross-examination sampling | Not assigned. Sampled eligible IDs: N/A. Seed: N/A. Algorithm: N/A. Selected IDs: N/A. |

_Table 1. Checker identity and sealed-head verification._

I read the checker packet in full, draft papers `CASE_FILE.md`, `ERRATA.md`, `FINDINGS_PROVISIONAL.md`, authoritative `case.json` (canonical SHA-256 `9456b828e65b5c63368e94d983e83a90654db91a4084589026a4d2148fe8c8a8`, matching the papers receipt), original testimony, snapshots, named evidence, and cited repository bytes at the sealed head. I did not edit `$TMPDIR/…`, commit, push, or merge. I did not re-run investigator probes. GitHub reads used the login-home prefix. Live pull request 675 at check time: head still `5d6690cdd9a60472e585dbebf1e6c64917ffbc91`, body SHA-256 still `4896aa5e0f55e489bf15d5a9097cdac8dc7f69b6ea9ec5f8b20d524f751e02d7`, MERGEABLE, mergeStateStatus CLEAN, twelve workflow checks SUCCESS, CodeRabbit NEUTRAL. Live `origin/main` is now `1515e7a17a90565cdcb1e3956e7e5fe7d28ccede`, later than the sealed `b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb`. The sealed head has not advanced.

## Checked IDs

Decision obligations: F-1, F-2, F-3, F-4, F-5, F-6; acceptance criteria; coverage matrix; path to READY; remaining obligations.

Material reassurances: acceptance JSON; reader use; CHANGELOG Unreleased; identity copy; CI green; pull request body writer disclosure.

Required repairs: R-1, R-2, R-3. Follow-up repairs examined for scope: R-4, R-5, R-6, R-7.

Rulings: RULING-1, RULING-2, RULING-3, RULING-4.

Probe dispositions: P-1 through P-14.

Decision: CHANGES_REQUIRED and the recorded decision statement.

## Per-ID results

### F-1 — HOLDS

Related obligation: issue 221 Outcome; case acceptance that the Outcome holds.

Reopened: `repo:examples/hello/rust/src/main.rs#L1-L34@5d6690cdd9a60472e585dbebf1e6c64917ffbc91` (blob `29dc3d4d9944d69ce913f04c9971e53b229b39ed`); live issue 221 Outcome; live issue 242; `repo:crates/parley-vous/src/lib.rs#L1-L30@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`; `repo:crates/parley-vous/src/adapter.rs#L189-L288@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`; `repo:crates/parley-vous-core/src/bridge/generated.rs#L725-L727@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`; `evidence/moriarty/probes/hello-rust.nm`; `evidence/moriarty/probes/writer-vs-hello.inspect.txt`; writer-probe source.

`main.rs` imports `parley_vous::read::{LineOutcome, scan_line}` and writes `record.raw` with `writeln!`. It contains no `Adapter`, `start`, `emit`, or `run`. The crate write API is Unix-gated `Adapter` with `start` / `emit` / `end` / `run`. `nm` of the scratch binary contains `scan_line` and no crate `Adapter` symbol; remaining `Adapter` matches are standard-library format adapters. Issue 221 Outcome requires writing the TypeScript hello output back unchanged with its writer, beside “the crate's reader”. Prerequisite 242 describes the crate’s write API and read API. `EmitRequest.record` is documented as having no `t`, `seq`, or `run`, which the run gives it.

Adverse-consequence rule: CONFIRMED. The impact chain names a recorded acceptance criterion (issue Outcome) and loss of the Outcome’s essential writer use. HIGH is supported by that impact if a merge treats issue 221 as done. REQUIRED_REPAIR therefore meets the rule. Disclosure in the pull request body does not satisfy the Outcome.

Limit: the writer probe started a new run and emitted a new greeting. It did not pass original envelope lines to `emit`. That limit is recorded. Unused writer is established from source without that trial.

Proposed erratum CE-1: the mechanism sentence that “Closed prerequisite 242 states the example writes and reads with the crate API” overstates issue 242. Issue 242 is the crate adapter. Issue 221’s prerequisite line says 242 “writes and reads with the crate's API”. RULING-1’s “consistent with closed prerequisite 242” is the accurate form. The erratum does not change F-1 status, severity, or disposition.

### F-2 — HOLDS

Related obligation: shipped how-to for consumers who would copy the hello examples.

Reopened: `repo:examples/hello/rust/README.md#L7-L13@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`; `repo:Cargo.toml#L4-L6@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`; `evidence/moriarty/probes/readme-binary-paths.txt`; `evidence/moriarty/probes/cargo-metadata.json`; Moriarty `readme-run.meta.txt` exit 127; Holmes `readme-run.exit` 127; TypeScript hello README listing that writes `$CONSUMER/artifacts/stdout.jsonl`.

The page tells the reader to build with the member manifest, then run `examples/hello/rust/target/debug/hello-rust < hello.jsonl` from the repository root. `hello-rust` is a workspace member. Scratch `cargo metadata` `target_directory` is the workspace `target`. After the documented build, the README path was absent and the documented run exited 127. The workspace binary `target/debug/hello-rust` existed and reproduced the hello stream. The page does not say how to produce the TypeScript lines or `hello.jsonl`.

Adverse-consequence rule: CONFIRMED. A named consumer or operator who follows the page takes the documented command and cannot run the example. That is clause (b). MODERATE REQUIRED_REPAIR meets the rule.

### F-3 — HOLDS

Reopened: `repo:scripts/hello-rust.test.ts#L1-L3@5d6690cdd9a60472e585dbebf1e6c64917ffbc91` and `#L146-L149`; Holmes cat-oracle `test.stderr` and exit 0; Moriarty `echo-mutant-test.stderr` exit 0; issue 221 Acceptance.

The test asserts JSON equality, `hello.greeting` in TypeScript stdout, and the substring `parley_vous` in `main.rs`. An echo mutant that never called the crate still passed with 1 test and 10 expects. Issue Acceptance asks only that the test build and run the example and that output equal input as JSON. That held on the sealed program. FOLLOW_UP is consistent: the weak oracle does not by itself fail Acceptance, and F-1 is independently established from source. MODERATE does not trigger HIGH severity precedence.

### F-4 — HOLDS

Reopened: `main.rs` lines 16–27; byte comparison of Moriarty `crlf.in`/`crlf.out`, `blank-middle.in`/`blank-middle.out`, `unterminated.in`/`unterminated.out`; `roundtrip.inspect.txt`.

CRLF input 913 bytes with CR became 910-byte LF output. A blank middle line was dropped. An unterminated last line gained a trailing newline. `stdin.lock().lines()` and skipped empty lines, then `writeln!`, match that behaviour. The captured TypeScript hello stream was byte-equal in M-A-3. Issue Acceptance is JSON equality of that tool’s output. FOLLOW_UP LOW holds. The README/CHANGELOG “unchanged” wording is broader than that hello stream; that is the affected documentation contract, not a failed JSON Acceptance item.

### F-5 — HOLDS

Reopened: test header lines 1–3 and `main.rs`. The header recites the Outcome including “with its writer”. The program does not call that writer. The pull request body discloses the omission. LOW FOLLOW_UP holds.

### F-6 — HOLDS

Reopened: `scripts/hello-rust.test.ts#L132-L136`; `AGENTS.md#L30-L34`; `scripts/line-vectors.test.ts#L64-L72`.

The new test runs `cargo build` and does not skip if cargo is missing. `AGENTS.md` still says `bun test` does not run the Rust workspace. The earlier line-vectors test skips when cargo is absent. CI green shows cargo was available on the checks runner. LOW FOLLOW_UP holds: the sentence is imprecise for a maintainer, and it is not the Outcome failure.

### Acceptance criteria — HOLDS as obligations; Outcome unmet

Issue Outcome is an acceptance criterion of this case and is unmet (F-1). Issue Acceptance JSON equality is supported on the sealed program for the TypeScript hello stream. Scope “build and run in bun test; compare artifacts” is met by the maintained test. Definition of done: CI is REPORTED green; Unreleased CHANGELOG is present; Acceptance as written held; Outcome did not. Merge-commit policy remains a later human step. “No required repair remains” is false while F-1 and F-2 stand.

### Coverage matrix — HOLDS

Polling, saved positive evidence, and CLI recovery rows are INAPPLICABLE for the stated reasons. Identity copy was exercised: local identity check OK, CI cargo job “Refuse incompatible linked Rust cores” OK, clippy compiled `hello-rust`. Repository conventions were exercised in part; full local `bun test` and `cargo clippy --workspace` were not re-run. That limit is visible in the case notes.

### Path to READY — HOLDS

`path_to_ready` names finding IDs F-1 and F-2, matching the builder field. The decision statement names repair IDs R-1 for F-1, R-2 for F-2, and R-3 after R-1. Completing those repairs is the recorded path. Follow-ups F-3 through F-6 are batched and, being below HIGH, do not by themselves withhold READY. HIGH F-1 prevents READY regardless.

### Reassurance: acceptance JSON — HOLDS

Holmes and Moriarty local `bun test scripts/hello-rust.test.ts` each passed: 1 test, 10 expects, exit 0. CI checks log: `(pass) examples/hello/rust (#221) > builds, reads the TypeScript hello output, and writes the same JSON back`. Separate hello-rust runs on captured TypeScript stdout were JSON-equal and, on those samples, byte-equal. Scope is the sealed program on the TypeScript hello stream. The test does not observe writer use.

### Reassurance: reader use — HOLDS

Source calls `scan_line`. Holmes fed `not-json` and recorded exit 1. Moriarty recorded exit 1 on non-JSON and no-envelope inputs. A raw copy would not refuse those lines. Empty stdin was not required to call `scan_line`.

### Reassurance: CHANGELOG Unreleased — HOLDS

`CHANGELOG.md` line 12 under Unreleased records the example, the test, membership, and the identity copy. It describes reader echo. It does not claim crate-writer use. Definition of done’s Unreleased requirement is present; accuracy after a later writer repair is R-3.

### Reassurance: identity copy — HOLDS

`scripts/check-native-identity.py` copies `examples/hello/rust`. Local Holmes and Moriarty runs printed `Ran 1 test` and `OK`, exit 0. CI cargo job printed the same OK.

### Reassurance: CI green — HOLDS as REPORTED

Snapshot and live `gh pr checks 675` list twelve passing workflow checks and CodeRabbit skipping. Checks job: `2130 pass`, `Ran 2141 tests`. Cargo job compiled `hello-rust` and ran its empty unit-test binary. This check did not re-run those jobs.

### Reassurance: pull request body writer disclosure — HOLDS

Live body still states that the issue Outcome asks for the crate’s writer and that this head does not call that writer. Body SHA-256 matches the seal. Disclosure does not satisfy the Outcome (RULING-4).

### R-1 — HOLDS

Finding F-1 meets the adverse-consequence rule. The proposed edit requires crate writer use while keeping the crate reader, and states that a stdout echo is not the repair. It does not invent a guarantee that the current write API can emit the input lines unchanged; if it cannot, the owner must change issue 221 or the write API. Validation is PROPOSED. New claim to check on any patch: writer output still equals the input as JSON if the Outcome conjunction is satisfiable. M-A-2 already showed a new greeting from a new run is not JSON-equal to the captured hello stream.

### R-2 — HOLDS

Finding F-2 meets the adverse-consequence rule. Current failure is VALIDATED by executed exit 127. Proposed wording claim: the printed run path is workspace `target/debug/hello-rust` unless `CARGO_TARGET_DIR` is set, and the page must say how to produce the TypeScript hello stdout. That path claim matches workspace membership, `cargo metadata`, and the successful workspace-path run. The replacement page is not written or re-run. Validation of the repair remains PROPOSED.

### R-3 — HOLDS

Dependent CHANGELOG repair after R-1. Current Unreleased text matches the echo program. After writer use, the bullet must match delivered behaviour. It does not claim a present writer. Validation PROPOSED.

### R-4, R-5, R-6, R-7 — HOLDS as FOLLOW_UP

These match F-3, F-5, F-4, and F-6. They are not on the path to READY for this scoped decision. None is validated as implemented.

### RULING-1 — HOLDS

“Its writer” is read in parallel with “the crate's reader”, and issue 242 names the crate write API. A stdout echo of accepted text is not that writer. Source of `main.rs` and `Adapter` supports the ruling.

### RULING-2 — HOLDS

Unused writer is established without the original-envelope emit trial. Whether a later repair can satisfy writer use and unchanged identity together is a repair-design question. It does not withhold this head decision. The writer probe’s limit is recorded.

### RULING-3 — HOLDS

Issue Acceptance is JSON equality. Mutant passes show the oracle is weak. F-1 does not depend on that oracle. FOLLOW_UP for F-3 holds.

### RULING-4 — HOLDS

The body correctly discloses unused writer. Disclosure does not satisfy the Outcome.

### P-1 — HOLDS

ARCHIVE. Maintained hello-rust test exists and passed. Investigative logs stay evidence.

### P-2 — HOLDS

MINIMIZE_THEN_PROMOTE. After F-2 repair, a small documented-path check is the right destination. PROPOSED, not validated. It does not block this decision: F-2’s required repair is the how-to itself.

### P-3 — HOLDS

MINIMIZE_THEN_PROMOTE. Echo mutant is the calibration F-3 needs. PROPOSED follow-up, not written. F-3 is FOLLOW_UP, so unvalidated graduation does not block this decision.

### P-4 — HOLDS

ARCHIVE. Corrected no-substring control failed at `toContain("parley_vous")` after JSON equality succeeded. That characterizes the current oracle. It is not a product regression.

### P-5 — HOLDS

ARCHIVE. Faulty first control still contained `parley_vous` and exited 0. Correction is retained. A faulty probe cannot establish a product finding.

### P-6 — HOLDS

ARCHIVE. Setup fault: zsh `status` wrapper. Install itself completed.

### P-7 — HOLDS

ARCHIVE. Identity check is already maintained and passed.

### P-8 — HOLDS

MINIMIZE_THEN_PROMOTE. One-line `not-json` distinguishes reader use from a raw copy. PROPOSED beside the F-3 follow-up. Not required for Acceptance JSON of a valid hello stream.

### P-9 — HOLDS

ARCHIVE. `nm` corroborates `scan_line`. Crate `Adapter` is absent. Remaining Adapter matches are format adapters.

### P-10 — HOLDS

RETAIN_IN_SPECIALIZED_SUITE. Writer identity restamp is a writer-API property. Current probe emitted a new greeting. PROPOSED specialized check. The unexecuted original-envelope trial does not withhold this head decision.

### P-11 — HOLDS

RETAIN_IN_SPECIALIZED_SUITE. Line-shape trials are broader than issue Acceptance.

### P-12 — HOLDS

ARCHIVE. Host Wasm rebuild pin mismatch is setup. Local hello-rust tests used the pin-matching ignored module SHA-256 `f71a4ccea7f717cb7b9f0761bfb44b5b7b02caaac12c43b87c00cde9f0508758`.

### P-13 — HOLDS

ARCHIVE. CHANGELOG and CI reads are inspection and GitHub reports.

### P-14 — HOLDS

ARCHIVE. Byte-equality samples. Maintained oracle is JSON equality.

### Decision CHANGES_REQUIRED — HOLDS

Recorded acceptance criteria include the issue Outcome. F-1 is CONFIRMED HIGH REQUIRED_REPAIR and prevents READY. F-2 is CONFIRMED REQUIRED_REPAIR. No established disqualifier requires BLOCKED: the hello stream still round-trips as JSON, and the missing writer is a repairable Outcome failure, not a demonstrated catastrophic bar. The unexecuted original-envelope emit trial is not decision-critical for this head, so INVESTIGATION_REQUIRED does not apply. Precedence therefore yields CHANGES_REQUIRED. Remaining obligations stay named: R-1, R-2, and R-3 after R-1. Material coverage limits remain visible.

## New claims in repairs

| Repair | New factual claim | Check |
| --- | --- | --- |
| R-1 | A stdout echo is not the Outcome; if the write API cannot emit input lines unchanged, the owner must change the issue or the API | HOLDS as a scoped repair condition. Unsatisfiability of the conjunction is not claimed as executed on original envelopes. |
| R-2 | Documented binary, after a default workspace build from the repository root, is `target/debug/hello-rust` unless `CARGO_TARGET_DIR` is set; the page must say how to produce TypeScript hello stdout | HOLDS against current evidence. Replacement wording is unwritten. |
| R-3 | After R-1 the Unreleased bullet must match delivered writer behaviour | HOLDS. Current bullet does not claim writer use. |
| R-4 to R-7 | Follow-up edits as drafted | HOLDS as proposals. None implemented. |

## Incomplete checks

| Check | Status | Decision relevance |
| --- | --- | --- |
| This checker did not re-execute hello-rust tests, README builds, identity check, or mutants | Investigator EXECUTED artifacts were reopened | Not decision-critical: source and preserved artifacts support F-1 and F-2 |
| Full local `bun test` and `cargo test --workspace` | Not re-run; CI REPORTED | Visible coverage limit. Does not make this head READY |
| Original hello envelope lines passed to `Adapter::emit` | NOT_ATTEMPTED in this case | Repair-design question. Does not withhold CHANGES_REQUIRED for unused writer |
| Local hello-rust tests used ignored pin-matching Wasm, not a byte of HEAD | Recorded | Limit on local execution identity, not a product finding |
| Scratch execution was not sandboxed | Recorded | Validity of investigator execution is limited to that isolation |
| Live `origin/main` moved after seal | Head unchanged; GitHub still MERGEABLE/CLEAN at check time | Mergeability fact. Does not repair F-1 or F-2 |

## Proposed errata

Original testimony is unchanged. These are proposed corrections for the front office.

### CE-1

- Original assertion: F-1 mechanism, “Closed prerequisite 242 states the example writes and reads with the crate API.”
- Correction: Closed issue 242 states that crate `parley-vous` gives Rust programs a write API and a read API. Issue 221’s prerequisite line names 242 as writing and reading with the crate’s API. RULING-1’s “consistent with closed prerequisite 242” is the accurate form.
- Reason: Issue 242 Outcome is the crate adapter, not `examples/hello/rust`.
- Evidence: live issue 242 body; live issue 221 prerequisite line; RULING-1.
- Affected decisions: none. F-1 still holds from the issue 221 Outcome and `main.rs`.

### CE-2

- Original assertion: none in frozen testimony. Case coverage limit still describes `origin/main` at seal.
- Correction: at this check, live `origin/main` is `1515e7a17a90565cdcb1e3956e7e5fe7d28ccede`. Pull request 675 head remains the sealed head. GitHub still reports MERGEABLE and CLEAN.
- Reason: mergeability facts can change after seal.
- Evidence: `git ls-remote origin refs/heads/main`; live `gh pr view 675`.
- Affected decisions: none for this head’s Outcome and how-to findings.

## Exact draft decision

CHANGES_REQUIRED.

Decision statement as drafted: “CHANGES_REQUIRED. This head is not ready for a human merge that closes issue 221. Required repairs: R-1 for F-1, R-2 for F-2, and R-3 after R-1. HIGH F-1 prevents READY.”

## Recommendation

Issue as drafted.

The draft decision, required repairs, material reassurances, probe dispositions, and path to READY hold against the reopened evidence. CE-1 and CE-2 should be appended; they do not change the decision. I do not issue the Agency decision.

Valid only for the recorded artifacts, environment, and examined scope. If the pull request head advances, this check is historical.

---

# Recheck after errata — bs-pr675-2026-12-19

This section rechecks only the changed material after the front office appended errata, corrected F-1 mechanism wording, updated the origin/main coverage limit, and rebuilt the case papers. The original check above is unchanged. This paper still does not issue the Agency decision.

## Recheck basis

| Field | Value |
| --- | --- |
| Timestamp | 2026-12-19T10:16:09Z |
| Reviewer basis | FRESH_AGENT, continuing this check. Prior exposure: the original check in this file. Author overlap: none. |
| HEAD verified | `$TMPDIR/…` HEAD `5d6690cdd9a60472e585dbebf1e6c64917ffbc91`; tree `1d2eace9baa4d528a26d5a6fef04e51147c9dc28`; `git status --porcelain=v1 -uall` empty |
| Papers receipt | current `63f8bea57a4e4437b594d272d8325e92e8fb81626b49cddba5d93b4429c557a9`; prior edition `9456b828e65b5c63368e94d983e83a90654db91a4084589026a4d2148fe8c8a8` retained |
| Paper hashes | CASE_FILE.md `643456783dc41de26e440b788e3267c3f942df3897506fe8f32ad6d723f5c054`; ERRATA.md `b03e250166deb976940d1bedbbddfdf76f970982a97e91ee963cd717adf57cb2`; FINDINGS_PROVISIONAL.md `ff5c5247c1f5ee41ebcfe8f636256fa60e63e74e4a1c2d764e46945eae5e906f`. All match `papers/manifest.json`. |
| Scope of this recheck | F-1 mechanism wording; errata E-1 and E-2; whether CHANGES_REQUIRED still holds |
| Not rechecked here | Findings, repairs, probes, and reassurances already checked in the original section, except as they bear on F-1 and the decision |

_Table 2. Recheck identity. HEAD was verified again before this section._

I read the rebuilt `CASE_FILE.md`, `ERRATA.md`, `FINDINGS_PROVISIONAL.md`, `case.json`, and `manifest.json`. I reopened live issue 221, live issue 242, live pull request 675 merge fields, and `examples/hello/rust/src/main.rs`. I compared the first papers edition. I did not edit `$TMPDIR/…`.

## F-1 mechanism — HOLDS

Corrected mechanism, identical in `case.json`, `CASE_FILE.md`, and `FINDINGS_PROVISIONAL.md`:

`examples/hello/rust` reads with `parley_vous::read::scan_line` and writes `record.raw` with `writeln!`. It never constructs `Adapter` or calls `start`, `emit`, or `run`. Issue 221 Outcome requires writing the TypeScript hello output back unchanged with the crate writer. Issue 221 names closed prerequisite 242 as writing and reading with the crate API; issue 242 itself is the crate adapter that gives Rust programs a write API and a read API.

Reopened evidence:

- Live issue 221 Outcome still requires the crate reader and “its writer”.
- Live issue 221 prerequisite: `flyingrobots/parley-vous#242: it writes and reads with the crate's API, the Rust adapter over the core`.
- Live issue 242, CLOSED: crate `parley-vous` “gives Rust programs a write API and a read API.”
- Sealed `main.rs` still imports only `scan_line` and writes with `writeln!`. No `Adapter` or `emit(`.

The overstatement that 242 “states the example writes and reads” is gone. Status CONFIRMED, severity HIGH, and disposition REQUIRED_REPAIR are unchanged. Adverse-consequence rule still holds from the unmet Outcome. F-1 HOLDS.

## E-1 — HOLDS

E-1 original assertion matches the first-edition F-1 sentence: “Closed prerequisite 242 states the example writes and reads with the crate API.”

E-1 correction matches live issue 242, live issue 221’s prerequisite line, and RULING-1. The rebuilt F-1 mechanism now states that correction. Affected decisions: none. E-1 faithfully preserves the original assertion and supersedes it with the corrected current wording. E-1 HOLDS.

## E-2 — HOLDS

E-2 correction: at decision check, live `origin/main` was `1515e7a17a90565cdcb1e3956e7e5fe7d28ccede`; pull request 675 head remains the sealed head; GitHub still reports MERGEABLE and CLEAN.

Reopened at this recheck: `git ls-remote origin refs/heads/main` is still `1515e7a17a90565cdcb1e3956e7e5fe7d28ccede`. Live `gh pr view 675` still reports head `5d6690cdd9a60472e585dbebf1e6c64917ffbc91`, MERGEABLE, CLEAN, OPEN, not draft. The rebuilt coverage limit now records that moved SHA and MERGEABLE/CLEAN for the sealed head.

Locator note, not a failed correction: E-2’s `original_assertion` says the coverage limit described `origin/main` at seal as `b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb`. In the first edition, that SHA was in `sealed_basis.origin_main_at_seal`. The coverage limit itself said “origin/main at seal was later than the pull request base; GitHub reported MERGEABLE/CLEAN.” The correction still records the live SHA that superseded the seal-time mergeability snapshot. Affected decisions: none for this head’s Outcome and how-to findings. E-2 HOLDS.

## Decision CHANGES_REQUIRED — HOLDS

The rebuilt decision remains CHANGES_REQUIRED. The decision statement is unchanged: this head is not ready for a human merge that closes issue 221; required repairs R-1 for F-1, R-2 for F-2, and R-3 after R-1; HIGH F-1 prevents READY. `path_to_ready` remains F-1 and F-2. F-1 still holds after the wording correction. E-1 and E-2 do not repair the unused writer or the README path. CHANGES_REQUIRED still holds.

A new coverage-limit sentence about public filing redaction was added. It is outside this recheck’s assigned material and does not change the decision.

## Recheck recommendation

Issue as drafted.

F-1 HOLDS. E-1 HOLDS. E-2 HOLDS. CHANGES_REQUIRED HOLDS. I do not issue the Agency decision.

Valid only for the recorded artifacts, environment, and examined scope. If the pull request head advances, this recheck is historical.
