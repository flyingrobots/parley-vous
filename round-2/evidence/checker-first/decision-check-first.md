# Decision check — `bs-2026-12-19-parley-vous-pr663-r2`

This is the Round 2 decision-check record. It does not issue the Agency verdict.

## Header

| Field | Value |
| --- | --- |
| Case | `bs-2026-12-19-parley-vous-pr663-r2` |
| Role | Decision checker |
| Timestamp | 2026-12-19T08:12:00Z |
| Target | `flyingrobots/parley-vous` PR #663 at `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5` |
| Requested decision | Whether PR #663 at this head meets issue #580 / T8b1 and is ready to merge |
| Actual reviewer basis | `FRESH_AGENT` |
| Prior exposure | Packet, draft case papers, `case.json`, Round 2 testimony, issue and PR copies, case evidence, read-only worktree. No Round 1 reports. No PR review comments. |
| Author overlap | NONE. This checker did not author the candidate, the repairs, or the investigator reports. |
| Worktree | `$TMPDIR/…`, HEAD `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`, tree `9ed353bcfca74893138dc18df58e0ad930948090`, porcelain empty |
| Voice | Plain |
| Cross-examination sampling | Not assigned. No seed, eligible-ID list, or selected IDs. |
| Write location | `$TMPDIR/…` |

## What this check read, ran, and did not do

Read: checker packet; `papers/CASE_FILE.md`, `ERRATA.md`, `FINDINGS_PROVISIONAL.md`, `manifest.json`; `case.json`; `watson-first.md`, `holmes.md`, `moriarty.md`, `watson-repairs.md`; `issue-580.md`; `pr-body.md`; cited worktree sources; cited evidence under `evidence/holmes/`, `evidence/moriarty/`, and `evidence/front-office/`.

Ran, as source inspection or identity checks only:

- `git -C $TMPDIR/… rev-parse HEAD`, `HEAD^{tree}`, `status --porcelain`, merge-base with `b750163d`, ancestor check of `338debe6`, delta `338debe6..e4a8d05f`
- SHA-256 of the PR body copy, testimony, and named production transcripts
- Login-home `host.json` absence: `~/.config/parley-vous/host.json` was absent
- `gh pr view 663` for author, head, body digest, and `statusCheckRollup`
- Presence of `crates/parley-vous/src/host_context` at `5fb06102`, `b750163d`, `338debe6`, and `e4a8d05f`

Did not run: cargo, bun, docker, the production script, wasm32 builds, or mutation calibration. Did not edit `$TMPDIR/…`. Did not write login-home files. Did not fetch CI job logs. Did not re-execute others' probes; those remain REPORTED here except where this check inspected the preserved bytes.

## Exact draft decision

`READY`

Path to READY in the draft: empty.

Why READY is withheld in the draft: empty.

RUL-4: no open CRITICAL or HIGH finding; no REQUIRED_REPAIR or INVESTIGATE obligation remains for this scoped decision.

## Decision obligations

### AC-1 — Host establishes local-user context independently of the request

Acceptance: "#580: the host establishes the local-user authority context independently of the request. Launching the command is not that demonstration, and neither is supplying a path."

Result: **HOLDS**

Evidence: `establish_local_user_context()` takes zero arguments (`mod.rs` L227). Unix identity uses kernel credentials and `User::from_uid` (`unix.rs` L25-L53). `host_context/` contains no `std::env::` read. Three preserved Linux transcripts show `production_positive_establishes_local_user_context_without_supplied_path` passing for ephemeral passwd users with poisoned HOME/XDG/cwd: Holmes `05-linux-production-demo.stdout.txt` SHA-256 `86208e86cd122108eaa72f887ef0547a2b1f04ad78eb2857c8e4f113da2c6ed5`; Moriarty `M-A-3/prod-stdout.txt` SHA-256 `66534ec6416773b433609a0c8ad31438ebe07b9fdd33cfff1f4fa47735fe1f48`; front-office `linux-production.txt` SHA-256 `5b8f34c54d56465419e5f79cf4fb9bb4cd6b7fa1b16296e35a36f5cb3442e8ec`. Launch-only and HC04 negatives returned ConfigAbsent on Darwin default tests and on the Linux ephemeral negative user.

Limits: one Linux arm64 container architecture per run; Darwin production positive not executed; live setuid not executed.

### AC-2 — Statement of the check, one positive, launch-only and caller-path negatives

Acceptance: "#580: the task states what the shipped command, as its own host, checks; at least one positive fixture where the check passes; negatives for an untrusted caller supplying a path and a launch that satisfies nothing but having been launched."

Result: **HOLDS**

Evidence: `docs/topics/parley-read/host-context.md` states the zero-argument check, Unix steps, and that T8b2 wires the command. `core-cli.md` points at that page and says wiring is #581. HC01–HC21 exist: 2 positive, 19 negative. Production positive and negatives were executed as in AC-1. Isolated evaluator tests passed on Darwin and Linux (`02-darwin-lib-test.txt`, `09-linux-lib-tests.stdout.txt`).

Limits: the command binary does not call the check. That is the recorded safe intermediate state. Isolated HC04 does not present the named channels; production HC04 does.

### AC-3 — Entry point without a demonstrable check reports not established

Acceptance: "#580: an entry point for which no such check can be demonstrated reports the context as not established."

Result: **HOLDS** as a source claim, with a coverage limit.

Evidence: `mod.rs` L246-L249, `cfg(not(unix))` returns `NotEstablished(UnsupportedPlatform)`.

Limits: not executed. Holmes wasm32 check was BLOCKED in `getrandom` before host-context compiled. The draft decision notes keep UnsupportedPlatform SOURCE-only visible. This is not a missing T8b1 Unix demonstration.

### AC-4 — Unusable context returned at once

Acceptance: "#580: if a usable host authority context cannot be established, return that result at once."

Result: **HOLDS** for the executed Unix failures.

Evidence: launch-only ConfigAbsent; M-A-4 retry returned `config_malformed`, `untrusted_file_permissions`, `io_failure`, `not_regular_file`, `symlink_not_allowed`; M-A-7 later 0644 and `enabled: false` dominated a prior establishment. Source returns `NotEstablished` with no HOME fallback.

Limits: "at once" was not timed. Dependent T8b2 tasks were not run. The owner's 2026-12-09 ruling is a process obligation; this case established a usable Linux ephemeral-user context rather than returning T8b1 as infeasible.

### AC-5 — Configuration format and trust checks decided here, not protocol

Result: **HOLDS**

Evidence: PR body, `record.md`, and `host-context.md` record `parley-vous.host-config/1` and Unix trust checks as not protocol. No schema under `schemas/` was in the PR file list versus base.

### AC-6 — Evidence is the positive and negative host-context fixtures

Result: **HOLDS** for the existence of fixtures and their isolated runs, with F-8 remaining as a reader defect.

Evidence: `conformance/og/OG-51/host-context/` holds HC01–HC21. Lib corpus tests passed. Production demonstration is additional evidence, named separately in `record.md`.

### AC-7 — Safe intermediate state

Result: **HOLDS**

Evidence: `crates/parley-vous/src/bin/parley-vous/main.rs` has no `host_context` or `establish_local_user` reference. Production callers of the function are the host-context module, lib re-exports, and tests. Docs and CHANGELOG say nothing consults the check yet. Holmes crate tests, including CLI tests, passed.

### AC-8 — RFC 0001 C4 and contracts U2, V1, W1

Result: **HOLDS** for the T8b1 host-establishment half.

Evidence: V1 text: the host establishes authority context independently of the request; a path supplied by an untrusted caller does not establish it. Production positives followed the passwd home under poisoned HOME. Production HC04 with a 0700/0600 decoy did not establish. Source selection remains T8b2.

### AC-9 — `local-user` is not multi-tenant authorization

Result: **HOLDS**

Evidence: `host-context.md` L7; CHANGELOG host-context bullet; `mod.rs` module docs.

### DISQ — Demonstrated disqualifier

Result: **HOLDS** that none is demonstrated.

No trust-path bypass, HOME establishment, or public identity mint reproduced in the preserved probes.

### REQ — Required repairs

Result: **HOLDS** that there are currently no REQUIRED_REPAIR findings.

See the finding checks below. F-1 through F-7 are withdrawn after repair evidence. F-8 through F-14 remain CONFIRMED FOLLOW_UP. None is an open CRITICAL or HIGH finding. The adverse-consequence rule does not force REQUIRED_REPAIR for the remaining reader and coverage defects on this scoped T8b1 decision, because the production demonstration is in the case evidence and current reads do not consult the check.

### INV — Unresolved material questions

Result: **HOLDS** that the named coverage limits are not, by themselves, missing T8b1 demonstrations.

Darwin production positive, live setuid, UnsupportedPlatform execution, one Linux architecture, and unre-executed historical RED are disclosed in the draft notes. #580 requires at least one positive where the check passes. The Linux ephemeral-user positive supplies that. Live setuid remains an untested identity case; HC18 injects `uid != euid` into the private evaluator. That is a coverage limit, not an open INVESTIGATE obligation for this merge-readiness draft, provided the decision statement keeps it visible.

## Findings

### F-1 — Zero-argument demonstration missing (Round 1 HIGH)

Result: **HOLDS** as WITHDRAWN.

The Round 1 gap was a missing demonstration of `establish_local_user_context()` without a supplied path, including a positive and a launch-only negative. At `e4a8d05f` the three Linux transcripts named above show that demonstration passing. Known-bad controls M-A-6 and M-A-8 failed the ignored positive test with `config_absent` when no trusted passwd-home config existed. Withdrawal is justified.

### F-2 — HC04 channels not exercised on the production function (Round 1 HIGH)

Result: **HOLDS** as WITHDRAWN.

`tests/host_context.rs` L64-L131 presents HOME, XDG_CONFIG_HOME, XDG_STATE_HOME, cwd, and `PARLEY_VOUS_HC04_REQUEST_PATH`, then calls the zero-argument function. Holmes Darwin host-context tests: 2 passed, 2 ignored, exit 0. Linux production negative tests passed. The request-path variable is unread by the check; that remainder is F-13, not a surviving F-2.

### F-3 — Public identity evaluator (Round 1 MODERATE)

Result: **HOLDS** as WITHDRAWN.

`lib.rs` L27-L31 re-exports only result types and `establish_local_user_context`. Holmes public-API probe: E0432 for `HostIdentity` / `evaluate_host_identity`. Moriarty removed-API probe: E0432 and E0603. Mint probe: E0451 private fields. External crates cannot mint `LocalUserContext`.

### F-4 — Duplicate JSON keys last-wins (Round 1 MODERATE)

Result: **HOLDS** as WITHDRAWN.

`config.rs` unique-key precheck. Lib test `duplicate_keys_private_number_object_and_invalid_fields_are_rejected` passed. M-A-4 retry: duplicate `enabled` and Unicode-escaped duplicate `format` returned `config_malformed`.

### F-5 — Unchecked PR test-plan boxes (Round 1 LOW)

Result: **HOLDS** as WITHDRAWN.

Sealed PR body copy SHA-256 `64b188217d668c8e5ce6e626ef624b9006809b5dd76b044bbe4ec94b2ca6bdcd` has three checked items and no unchecked boxes. Live body differs only by a trailing newline (SHA-256 `b4cacf76c406d9425f1f7354d7c26d9463b6c9d7b99033b32aa299d79be28740`); stripped text matches; live boxes remain checked.

### F-6 — Living heading claimed the command already checks (Round 1 LOW)

Result: **HOLDS** as WITHDRAWN.

`host-context.md` L9-L11 heading is "What the host authority-context check verifies" and names T8b2 wiring.

### F-7 — `serde_json::Value` private Number uid (Round 1 MODERATE)

Result: **HOLDS** as WITHDRAWN.

Pass 2 uses `serde_json::from_str` on original text (`config.rs` L234-L237). Unit test and M-A-4 retry rejected the private Number uid object as `config_malformed`.

### F-8 — Fixture and conformance surfaces overstate the corpus run (MODERATE FOLLOW_UP)

Result: **HOLDS**

README L7-L10 still says the fixtures specify and test the check that the shipped command makes. Isolated HC04 writes a decoy and evaluates a different empty injected home (`tests.rs` L235-L241). HC18/HC19/HC21 because-lines describe OS conditions the harness simulates by rewriting identity (`tests.rs` L261-L288). `record.md` now splits production from evaluator. Remaining harm is later over-reading. #580's demonstration is otherwise in hand. MODERATE FOLLOW_UP is justified. Not REQUIRED_REPAIR for this decision.

### F-9 — Default cargo test and CI skip the production positive (MODERATE FOLLOW_UP)

Result: **HOLDS**

`checks.yml` cargo job L272 runs `cargo test --workspace --all-features --locked` and does not name the production script or `--ignored`. Workflow grep found no `check-host-context-production`. Default runs skipped the two ignored tests. #580 requires the task to demonstrate the context; this case executed that demonstration. CI omission is regression coverage. MODERATE FOLLOW_UP is justified. Watson first HIGH INVESTIGATE is not retained.

### F-10 — Default negatives weaken if passwd-home `host.json` exists (LOW FOLLOW_UP)

Result: **HOLDS**

`tests/host_context.rs` L50-L91. This examination's Darwin host had no `host.json` (`04-darwin-passwd-home-modes.txt`; login file absent at check time), so the strict ConfigAbsent assertions ran. `record.md` L26-L28 reports unconditional Darwin ConfigAbsent.

### F-11 — Living page omits unique-key rejection (MODERATE FOLLOW_UP)

Result: **HOLDS**

Grep of `host-context.md` for `unique` or `duplicate`: no matches. Parser, unit test, `record.md`, and PR body state unique keys. Format is decided here. Current reads do not consult the check. FOLLOW_UP is justified for T8b1; the living-page omission is a later operator and T8b2 implementer defect.

### F-12 — RED baseline SHA is not the sealed PR base (LOW FOLLOW_UP)

Result: **HOLDS**

`record.md` L10-L12 names `5fb0610292e3b1df5b6cf64ea7dcb258432e4891`. Sealed base and merge-base are `b750163d0d185560352795f8d2fdf2c2d7791e2d`. Both trees lack `crates/parley-vous/src/host_context`. Historical RED was not re-executed. The identity mismatch is real and does not by itself fail #580.

### F-13 — HC04 request-path is an unread environment variable (INFORMATIONAL FOLLOW_UP)

Result: **HOLDS**

The test asserts `PARLEY_VOUS_HC04_REQUEST_PATH` is present. The production function takes no path and does not read that variable. HOME/XDG/cwd decoys were executed. CLI argument syntax is T8b2. INFORMATIONAL cannot be REQUIRED_REPAIR.

### F-14 — Isolated HC04 harness does not present named channels (LOW FOLLOW_UP)

Result: **HOLDS**

Same source as F-8's harness fact, retained as the harness mechanism. Production HC04 demonstrated the channels.

### No-REQUIRED_REPAIR justification

Result: **HOLDS**

Each remaining CONFIRMED finding was reopened. None is CRITICAL or HIGH. F-13 is INFORMATIONAL. F-8, F-9, and F-11 can name a later wrong reading, but the requested decision now has the production demonstration, the format is recorded in the PR body and `record.md`, and the command still does not consult the check. FOLLOW_UP is the justified disposition.

## Rulings and errata

### RUL-1 — F-1 through F-7 withdrawn as repaired

Result: **HOLDS**

Each withdrawn finding was reopened against source and preserved executions.

### RUL-2 — Watson first HIGH severities not retained

Result: **HOLDS**

The production demonstration passed. Remaining reader and CI gaps are F-8 and F-9 at MODERATE.

### RUL-3 — bun test UNRESOLVED superseded by front-office retry with pinned Wasm

Result: **FAILS**

Holmes H-C-20 left full `bun test` unresolved after missing Wasm setup. Front-office `bun-retry/bun-test.txt` ends `2103 pass`, `11 skip`, `0 fail`, exit file `0`. The same transcript shows the Wasm boundary suites skipped because `PARLEY_VOUS_WASM_MODULE is not set`, and `docs tables against the WIT` skipped because `PARLEY_VOUS_WIT_JSON is not set`. `bun-retry/inputs.txt` says artifacts were staged temporarily; it does not record the environment variables. Front-office `bun-gates.txt` hashed a packaged wasm path and then failed: `2019 pass`, `11 skip`, `84 fail`, `EXIT:1`, again with Wasm suites skipped. RUL-3's count and exit code match the retry transcript. The claim that the retry used pinned Wasm and a native addon, and therefore superseded H-C-20 as a full bun gate, is not supported by those bytes.

Decision relevance: T8b1 host-context evidence does not depend on the Wasm boundary suites. Merge readiness does depend on the repository bun gate. Live `gh pr view 663` at head `e4a8d05f` showed the `checks` workflow jobs, including `checks`, `cargo`, and `generate`, conclusion SUCCESS. That CI result is not in the case evidence directory. The draft currently cites the local retry as the superseding bun evidence.

### RUL-4 — No open CRITICAL/HIGH, REQUIRED_REPAIR, or INVESTIGATE

Result: **HOLDS** for findings and T8b1 acceptance.

It does not cure RUL-3. After RUL-3 is corrected, the remaining obligations are FOLLOW_UP items and disclosed coverage limits.

### RUL-5 — Fresh blind code pass

Result: **HOLDS** as a process claim from the case record, with a limit.

Holmes, Moriarty, and Watson first testimony each say Round 1 reports, sibling testimony, and PR comments were not read. Holmes disclosed a filesystem listing under `cargo-home-moriarty` without opening sibling testimony (E-1). This checker did not observe commissioning. The ruling is not contradicted by the papers.

### E-1 — Holmes isolation slip

Result: **HOLDS**

Disclosed; testimony retained.

### E-2 — Watson first deposition preserved

Result: **HOLDS**

`watson-first.md` SHA-256 `f14375085936ec71b09741cc87ff8c2c7c2bfe81bddd7226d8949f3470029ce0`, 29991 bytes, matching the recall citation.

### E-3 — Front office later executed bun test with pinned module and native addon

Result: **FAILS**

Same evidence as RUL-3. The later retry passed 2103 tests with 0 failures and 11 skips. The preserved transcript does not show the pinned module or WIT JSON in the environment.

## Material reassurances

### REA-1 — Three independent Linux production demonstrations passed

Result: **HOLDS**

Transcripts reopened. Each shows positive and negative ignored tests ok and the script's success line.

### REA-2 — Public API cannot inject identity or mint context

Result: **HOLDS**

Compile-fail artifacts reopened.

### REA-3 — Duplicate keys and private Number objects fail closed

Result: **HOLDS**

Source, unit test, and M-A-4 retry reopened.

### REA-4 — Reads do not consult the check

Result: **HOLDS**

CLI `main.rs` has no host-context call.

### REA-5 — CI checks passed at this head

Result: **HOLDS** as a live GitHub observation by this checker.

`gh pr view 663 --json headRefOid,statusCheckRollup` at check time: head still `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`. Completed `checks` workflow jobs had conclusion SUCCESS, including `cargo`, `generate`, and `checks`. CodeRabbit was NEUTRAL. The case evidence directory does not contain a saved CI transcript. Investigators declined to fetch Actions logs.

### REA-6 — Front-office bun retry is a full pinned-Wasm bun gate

Result: **FAILS**

See RUL-3.

### REA-7 — Operator has nothing to change for current reads

Result: **HOLDS**

Safe intermediate state holds. Unique-key omission does not change current reads.

## Required repairs and new factual claims

There is no REQUIRED_REPAIR finding and no applied repair wording under check. Watson recall W-R-1 through W-R-7 remain PROPOSED FOLLOW_UP. This check did not treat them as required.

New factual claims in the draft that were reopened:

| Claim | Result | Note |
| --- | --- | --- |
| F-1 repaired by three Linux demonstrations | HOLDS | Transcripts match |
| F-2 repaired by production HC04 | HOLDS | Darwin and Linux negatives passed |
| F-3 external crates cannot import identity APIs | HOLDS | Compile-fail artifacts |
| F-4/F-7 parser repairs | HOLDS | Source and M-A-4 |
| F-5 live PR body boxes checked | HOLDS | Live and sealed copies |
| F-6 heading repaired | HOLDS | `host-context.md` |
| bun retry with pinned Wasm, 2103 pass, 0 fail | FAILS | Count holds; pinned-Wasm claim does not |
| CI checks passed | HOLDS | Live rollup; not saved in case evidence |

## Probe dispositions

### P-1 — Production demonstration script — RETAIN_IN_SPECIALIZED_SUITE

Result: **HOLDS**

Needs Linux, root, ephemeral passwd users. Executed three times. Oracle follows #580: poisoned HOME must not establish; passwd-home trusted config must. Mutation calibration not done. CI invocation remains proposed under follow-up, not a validated maintained CI step. Destination is appropriate.

### P-2 — Lib host_context corpus tests — PROMOTE

Result: **HOLDS**

Already maintained isolated-evaluator tests. Passing runs do not prove production passwd lookup. Destination names the existing test.

### P-3 — Default production negative tests — PROMOTE

Result: **HOLDS**

Already maintained. Oracle weakens if `host.json` exists (F-10). This case's hosts lacked that file, so the strict oracle ran.

### P-4 — Public API compile-fail probes — MINIMIZE_THEN_PROMOTE

Result: **HOLDS** as PROPOSED.

Compile-fail was demonstrated. Extracted trybuild test not written or mutation-calibrated. Unvalidated optional graduation does not block this decision.

### P-5 — Moriarty production-path adversarial probes — RETAIN_IN_SPECIALIZED_SUITE

Result: **HOLDS**

Retry `results.txt` SHA-256 `3e36f2c0f15e2e93ce06943b83f3543fa204549247e8c62dd6421c2529d74fd4` matches the recall citation. First 0700 stage archived. Probe lockfile was not the workspace lockfile.

### P-6 — Lifecycle refusal — MINIMIZE_THEN_PROMOTE

Result: **HOLDS** as PROPOSED.

`M-A-7/results.txt` SHA-256 `04c55ac673454afab7555f246756310aabb356811086516a977ef35a5913d058`. Sequential lifecycle held. Extracted test not validated. Concurrent replace untested. Does not block this decision.

### P-7 — Independent serde uniqueness oracle — ARCHIVE

Result: **HOLDS**

Does not call parley-vous. Product unit test covers duplicate keys.

### P-8 — Known-bad ignored positive controls — ARCHIVE

Result: **HOLDS**

M-A-6 root and M-A-8 Darwin failed with `config_absent` as required. Controls, not product regressions.

### P-9 — bun OG-51 corpus tests — PROMOTE

Result: **HOLDS**

Already maintained. Corpus integrity only. Front-office and Holmes runs: 2 pass.

### P-10 — Repository fmt/clippy/crate/bun gates — PROMOTE

Result: **FAILS** as written.

PROMOTE of already maintained commands is the right destination. Notes say "Front-office bun retry passed; CI checks passed at this head." CI SUCCESS HOLDS from live rollup. Local bun retry is not a full gate: Wasm suites skipped. `bun-gates.txt` is a failed earlier bun run. Workspace clippy was not re-run locally in the cited front-office files; CI `cargo` SUCCESS is the workspace clippy evidence.

### P-11 — bun test without Wasm/native — ARCHIVE

Result: **HOLDS**

Holmes first full bun run was setup failure. Archive is correct. It does not make the later retry a pinned-Wasm run.

### P-12 — Faulty probe setups — ARCHIVE

Result: **HOLDS**

Locked missing lockfile, offline rustup, stage 0700, yanked serde pin. Original artifacts retained.

### P-13 — wasm32 check — ARCHIVE

Result: **HOLDS**

BLOCKED in `getrandom`. UnsupportedPlatform remains SOURCE-only.

### P-14 — Darwin zero-argument negative call — ARCHIVE

Result: **HOLDS**

`darwin-production-call.txt`: ConfigAbsent with real and poisoned env. Not the Linux positive.

## Coverage matrix

### COV-1 — Polling or retry loops — INAPPLICABLE

Result: **HOLDS**

Host check is a single evaluation.

### COV-2 — Saved positive evidence — EXERCISED

Result: **HOLDS**

M-A-7: later 0644 and `enabled: false` dominated a prior establishment. Untested: concurrent replace during one read; crash mid-read. Those limits should stay visible; they are not T8b1 acceptance demonstrations.

### COV-3 — Identity, switch, or readiness — EXERCISED

Result: **HOLDS**

H-A-3, H-A-4, H-A-9, M-A-3, M-A-4 exercised the production identity path, public API, and trust failures. Untested cases named in the draft: live setuid, Darwin production positive, Wasm runtime. Those limits are material and already listed.

### COV-4 — CLI and recovery commands — EXERCISED

Result: **HOLDS**

Command does not consult the check. T8b2 wiring is out of scope. Moriarty marked this row INAPPLICABLE; EXERCISED with that outcome is acceptable because CLI tests and source inspection were done.

### COV-5 — Repository conventions — EXERCISED

Result: **UNRESOLVED** as written.

fmt, crate clippy, crate tests, and OG-51 bun tests passed in preserved artifacts. `generate:check` was not re-run locally; live CI `generate` SUCCESS supports the generate note. Local bun retry is not a full Wasm bun gate. CI `checks` SUCCESS is the missing saved citation. The row's outcome "passed" can hold after the bun-retry claim is corrected and CI is cited.

## Draft decision against the rules

### DEC — READY

Result: **UNRESOLVED** until the bun-gate record is corrected.

Against #580 / T8b1 acceptance, the reopened evidence supports a scoped READY: independent host establishment, positive and negative production demonstrations, fixtures, non-protocol choices, safe intermediate state, and no open CRITICAL or HIGH finding.

Against the recorded decision rules, READY also requires no unresolved decision-critical check. The draft uses RUL-3 and P-10 to treat the local bun retry as the full repository bun gate. That reassurance fails. Live CI SUCCESS can supply the merge-gate fact, but the draft does not cite a saved CI artifact, and investigators did not fetch Actions logs. Until the front office records the actual bun-retry limit and the CI rollup, READY is not fully checked.

This is not a product disqualifier. It is a draft-record defect. BLOCKED and CHANGES_REQUIRED are not indicated by the reopened T8b1 evidence.

Path to READY in the draft is empty. After correction, it can remain empty if FOLLOW_UP items stay below HIGH and CI is accepted as the bun-gate evidence.

Remaining obligations that stay visible even if READY is later issued:

- F-8 through F-14 FOLLOW_UP
- Darwin production positive not executed
- live setuid not executed
- UnsupportedPlatform SOURCE-only
- Linux demonstration is one arm64 container architecture
- historical RED not re-executed
- local full bun test with `PARLEY_VOUS_WASM_MODULE` and `PARLEY_VOUS_WIT_JSON` not shown in the preserved retry transcript
- merge authorization remains with the code owner

## Proposed errata

Do not edit original testimony.

- **E-4 (proposed):** RUL-3 and E-3 asserted a front-office bun retry with pinned Wasm and native addon. Correction: `evidence/front-office/bun-retry/bun-test.txt` shows 2103 pass, 11 skip, 0 fail, exit 0, and the skipped tests report `PARLEY_VOUS_WASM_MODULE is not set` / `PARLEY_VOUS_WIT_JSON is not set`. `bun-gates.txt` is a separate failed run: 2019 pass, 84 fail, exit 1.
- **E-5 (proposed):** Sealed PR body SHA-256 `64b18821...` is the case copy. Live body at check time differed by one trailing newline and hashed to `b4cacf76...`. Test-plan boxes remained checked.
- **E-6 (proposed):** P-10 and the repository-conventions coverage row treat the local bun retry as a passed full gate. CI `checks` SUCCESS at `e4a8d05f` was observed live by this checker and is not saved under `evidence/`.

## Incomplete checks

- CI job logs were not opened; only check conclusions were read.
- Full local bun test with Wasm and WIT inputs was not re-run by this checker.
- Production demonstration was not re-executed by this checker.
- Workspace clippy was not re-run locally.
- Historical RED was not re-executed.
- Cross-examination sampling was not assigned.

## Recommendation

**Revise and recheck.**

Do not issue the draft as written. Correct RUL-3, E-3, P-10, and the repository-conventions coverage note so they match the bun-retry transcript. Cite the live CI rollup, or save it, if merge readiness continues to rest on the repository bun gate. Recheck those changed conclusions. After that correction, the T8b1 evidence can still support READY for `#580` at `e4a8d05f`, with the FOLLOW_UP findings and coverage limits kept visible.

This checker does not issue READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED.
