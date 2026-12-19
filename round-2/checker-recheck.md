# Decision check recheck — `bs-2026-12-19-parley-vous-pr663-r2`

This is the Round 2 decision-check recheck record. It does not issue the Agency verdict.

## Header

| Field | Value |
| --- | --- |
| Case | `bs-2026-12-19-parley-vous-pr663-r2` |
| Role | Decision checker, recheck |
| Timestamp | 2026-12-19T00:11:23-0800 |
| Target | `flyingrobots/parley-vous` PR #663 at `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5` |
| Requested decision | Whether PR #663 at this head meets issue #580 / T8b1 and is ready to merge |
| Actual reviewer basis | `FRESH_AGENT` |
| Prior exposure | Recheck packet; revised edition `48a16064bfb65346c9f12d28440342378dee95a3da77fe6eade0b52334c38b46`; prior check `$TMPDIR/…`; Round 2 testimony; case evidence; read-only worktree. No Round 1 reports. No PR review comments. |
| Author overlap | NONE. This checker did not author the candidate, the repairs, the investigator reports, or the draft papers. |
| Worktree | `$TMPDIR/…`, HEAD `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`, tree `9ed353bcfca74893138dc18df58e0ad930948090`, porcelain empty |
| Voice | Plain |
| Cross-examination sampling | Not assigned. No seed, eligible-ID list, or selected IDs. |
| Write location | `$TMPDIR/…` |
| Edition under check | `48a16064bfb65346c9f12d28440342378dee95a3da77fe6eade0b52334c38b46` |
| Prior edition | `a8ae7a4babc41e918771b3e35d6498d2acfa73b34fa485cac2fe60ee3d5fa81a` |

## What this check read, ran, and did not do

Read: recheck packet; checker role, core, records, and stateful-code-review references; revised `case.json` and papers; prior `decision-check.md`; `watson-first.md`, `holmes.md`, `moriarty.md`, `watson-repairs.md`; issue and PR copies; cited worktree sources; `evidence/front-office/bun-retry/`, `bun-full/`, `ci/`, `bun-gates.txt`, Linux production transcripts, and the T8b1 probe artifacts named below.

Ran, as identity or source inspection only:

- SHA-256 of testimony, papers, `case.json` canonical digest, bun transcripts, CI artifacts, production transcripts, and named Wasm/WIT/native bytes
- `git -C $TMPDIR/… rev-parse HEAD`, `HEAD^{tree}`, `status --porcelain`, merge-base with `b750163d`, ancestor check of `338debe6`, and file lists versus base and versus the prior head
- Login-home `host.json` absence: `~/.config/parley-vous/host.json` was absent
- Live `gh pr view 663` for author, head, body, and `statusCheckRollup`

Did not run: cargo, bun, docker, the production script, wasm32 builds, wasm-tools, or mutation calibration. Did not edit `$TMPDIR/…`. Did not write login-home files. Did not post to GitHub. Did not open CI job logs. Source inspection of transcripts is SOURCE of those preserved runs. It is not EXECUTED verification of their commands.

## Freeze and edition identities

| Artifact | Observed | Expected or note |
| --- | --- | --- |
| `watson-first.md` | SHA-256 `f14375085936ec71b09741cc87ff8c2c7c2bfe81bddd7226d8949f3470029ce0`, 29991 bytes | Matches freeze |
| `holmes.md` | SHA-256 `29d9da8bdd10bc7f285bfbb485ec857a44afd85efef22a2aad59c870d30dc1bf` | Matches Watson recall citation |
| `moriarty.md` | SHA-256 `c445072f1cb943e0fa3c31daa13248da6a35ff4662e6117406a45d20982f42ef` | Matches Watson recall citation |
| `watson-repairs.md` | SHA-256 `76e8dcb085747999b5fd461d1cb060ef90ccc9fc1b6e62f6a1e8c89083444601` | Frozen for this recheck |
| `case.json` canonical digest | `48a16064bfb65346c9f12d28440342378dee95a3da77fe6eade0b52334c38b46` | Matches `papers/manifest.json` current |
| `papers/CASE_FILE.md` | SHA-256 `605a840ccaa8b0ea4eb5c1913d1aaa79915a9f04690e1b726f045d3036912882` | Matches manifest |
| `papers/ERRATA.md` | SHA-256 `754fc2b175ae892b92d07a5b70b5b109b1c0711d4f1fac4709d48a1e5051929a` | Matches manifest |
| `papers/FINDINGS_PROVISIONAL.md` | SHA-256 `6c6eddfaf7c57a004f59a5d80264982eac10e3af827e1635d13e912d80132d1f` | Matches manifest |

## Exact draft decision

`READY`

Path to READY in the draft: empty.

Why READY is withheld in the draft: empty.

RUL-4: no open CRITICAL or HIGH finding; no REQUIRED_REPAIR or INVESTIGATE obligation remains for this scoped decision.

Draft notes keep these limits visible: Darwin production positive not executed; live setuid not executed; UnsupportedPlatform SOURCE-only; Linux demonstration is one arm64 container architecture; historical RED not re-executed; local wasm-tools component embedding check not completed; CI job logs were not opened line by line; merge authorization remains with the code owner.

## Changed claims reopened against the bytes

The prior check failed RUL-3, E-3, P-10, and REA-6, and left COV-5 and DEC UNRESOLVED, because the first bun retry skipped Wasm suites and CI was not saved. This edition adds E-4, E-5, E-6, a new RUL-3, `bun-full`, and saved CI.

### First retry, still not a full Wasm bun gate

`evidence/front-office/bun-retry/bun-test.txt` SHA-256 `19c4c57dd57f594d7826d807c462870c5763eb38d6e39a28dc3f34020319f5da` ends `2103 pass`, `11 skip`, `0 fail`. Exit file is `0`. The skipped tests report `PARLEY_VOUS_WASM_MODULE is not set` and `PARLEY_VOUS_WIT_JSON is not set`. `bun-retry/inputs.txt` records HEAD `e4a8d05f` and temporarily staged artifacts. It does not record the Wasm environment variables.

`evidence/front-office/bun-gates.txt` SHA-256 `4f840daed6d7e029b444a62de27f166584e88354b023ac3287ff8ff025f8b3d1` hashed packaged Wasm `80884d75...` and then failed: `2019 pass`, `11 skip`, `84 fail`, `EXIT:1`, again with Wasm suites skipped.

E-4's correction of the first retry matches these bytes.

### Later bun-full run

`evidence/front-office/bun-full/inputs.txt` SHA-256 `31b5b9d0394e8a6f6e97de0360ca21b1b0b58e2193e44a6b88cd476b6501acaa` records:

- timestamp `2026-12-19T08:04:14Z`
- HEAD `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`
- cwd `$TMPDIR/…`
- `PARLEY_VOUS_WASM_MODULE=$TMPDIR/…`
- `PARLEY_VOUS_WIT_JSON=$TMPDIR/…`
- `PARLEY_VOUS_REQUIRE_WASM=1`
- `wasm_sha256=80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4`
- `native_sha256=10c60bc61beb4731bafce520d3d45a8eb96a178521b3b572b3999d6f7f173c12`
- `wit_json_sha256=46cef13cbd7f4547bfc210afef9f7f87790953d54c60b1027aaf09b180a76adf`
- command `bun test`

At recheck time the origin-main module still existed and hashed to `80884d75...`. The saved WIT JSON hashed to `46cef13c...`. Candidate `packages/parley-vous/core/identity.json` pins the same core, schema-set, and bridge-set digests recorded in `inputs.txt`. The PR file list versus base does not include the Wasm crate or packaged core. A leftover native addon at `scratch-holmes-bun/packages/parley-vous/native/darwin-arm64.node` hashed to `10c60bc6...`.

`evidence/front-office/bun-full/bun-test.txt` SHA-256 `f6d0f4a5db53921e8ab2703022b45301108be5f20cb85eba38d60372b6844004` ends:

```
 2580 pass
 2 skip
 0 fail
 99322 expect() calls
Ran 2582 tests across 62 files. [233.58s]
```

Exit file is `0`. Count of `(pass)` lines is 2580. Count of `(fail)` lines is 0. The transcript contains no `PARLEY_VOUS_WASM_MODULE is not set` or `PARLEY_VOUS_WIT_JSON is not set`. Wasm boundary, packed-core, node-host, bridge, conformance, opened-run, and docs-versus-WIT suites ran and passed. The two skips are `leaves a directory behind, in this process and in a child, then fails` and `interactive writer: Node 22 runs the packed public export`.

`bun-check.txt` ends with example-checker summary `passed: true`. `bun-check.exit` is `0`. `bun-typecheck.txt` is the two `tsc` invocations. `bun-typecheck.exit` is `0`.

Limits of this SOURCE inspection: the transcript does not echo the environment. The Wasm path is named `wasm-origin-main`; identity holds because the candidate pin matches that digest and this PR does not change the packaged core. The native file is not stored under `bun-full/`. `inputs.txt` plus the passing native-session and packed-core tests support the native-addon claim.

### Saved CI

`evidence/front-office/ci/pr-status.json` SHA-256 `19335e60a13331126432f209aae681b90da5634d4230a153f01088ede169e83e` records head `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`, base `b750163d0d185560352795f8d2fdf2c2d7791e2d`, and completed `checks` workflow jobs with conclusion SUCCESS, including `checks`, `cargo`, and `generate`. CodeRabbit is NEUTRAL. `conclusions.txt` and `retrieved-at.txt` (`2026-12-19T08:02:54Z`) agree. `pr-api.json` records the same head. Live `gh pr view 663` at recheck time still showed that head and the same SUCCESS rollup.

`checks.yml` at this head: the `checks` job runs root `bun test`; the `cargo` job runs workspace clippy, workspace tests, wasm-tools component checks, and `bun test crates/parley-vous-wasm/test` with `PARLEY_VOUS_REQUIRE_WASM=1`. The draft cites CI SUCCESS. It does not claim that every job log was opened.

## Decision obligations

### AC-1 — Host establishes local-user context independently of the request

Acceptance: "#580: the host establishes the local-user authority context independently of the request. Launching the command is not that demonstration, and neither is supplying a path."

Result: **HOLDS**

Evidence: `establish_local_user_context()` takes zero arguments (`mod.rs` L227-L249). Unix identity uses kernel credentials and `User::from_uid` (`unix.rs` L25-L53). `host_context/` contains no `std::env::` read. Three preserved Linux transcripts show `production_positive_establishes_local_user_context_without_supplied_path` passing for ephemeral passwd users with poisoned HOME/XDG/cwd: Holmes `05-linux-production-demo.stdout.txt` SHA-256 `86208e86cd122108eaa72f887ef0547a2b1f04ad78eb2857c8e4f113da2c6ed5`; Moriarty `M-A-3/prod-stdout.txt` SHA-256 `66534ec6416773b433609a0c8ad31438ebe07b9fdd33cfff1f4fa47735fe1f48`; front-office `linux-production.txt` SHA-256 `5b8f34c54d56465419e5f79cf4fb9bb4cd6b7fa1b16296e35a36f5cb3442e8ec`. Launch-only and HC04 negatives returned ConfigAbsent on Darwin default tests and on the Linux ephemeral negative user.

Limits: one Linux arm64 container architecture per run; Darwin production positive not executed; live setuid not executed.

### AC-2 — Statement of the check, one positive, launch-only and caller-path negatives

Result: **HOLDS**

Evidence: `docs/topics/parley-read/host-context.md` states the zero-argument check, Unix steps, and T8b2 wiring. `core-cli.md` points at that page and names #581. `cases.json` holds HC01–HC21: 2 established, 19 not_established. Production positive and negatives were executed as in AC-1. Isolated evaluator tests passed on Darwin and Linux.

Limits: the command binary does not call the check. That is the recorded safe intermediate state. Isolated HC04 does not present the named channels; production HC04 does.

### AC-3 — Entry point without a demonstrable check reports not established

Result: **HOLDS** as a source claim, with a coverage limit.

Evidence: `mod.rs` L246-L249, `cfg(not(unix))` returns `NotEstablished(UnsupportedPlatform)`.

Limits: not executed. Holmes wasm32 check was BLOCKED in `getrandom` before host-context compiled. The draft notes keep UnsupportedPlatform SOURCE-only visible. This is not a missing T8b1 Unix demonstration.

### AC-4 — Unusable context returned at once

Result: **HOLDS** for the executed Unix failures.

Evidence: launch-only ConfigAbsent; M-A-4 retry returned `config_malformed`, `untrusted_file_permissions`, `io_failure`, `not_regular_file`, `symlink_not_allowed`; M-A-7 later 0644 and `enabled: false` dominated a prior establishment. Source returns `NotEstablished` with no HOME fallback.

Limits: "at once" was not timed. Dependent T8b2 tasks were not run. The owner's 2026-12-09 ruling is a process obligation; this case established a usable Linux ephemeral-user context rather than returning T8b1 as infeasible.

### AC-5 — Configuration format and trust checks decided here, not protocol

Result: **HOLDS**

Evidence: PR body, `record.md`, and `host-context.md` record `parley-vous.host-config/1` and Unix trust checks as not protocol. No schema under `schemas/` is in the PR file list versus base.

### AC-6 — Evidence is the positive and negative host-context fixtures

Result: **HOLDS** for fixture existence and isolated runs, with F-8 remaining as a reader defect.

Evidence: `conformance/og/OG-51/host-context/` holds HC01–HC21. Lib corpus tests passed. Production demonstration is additional evidence, named separately in `record.md`.

### AC-7 — Safe intermediate state

Result: **HOLDS**

Evidence: `crates/parley-vous/src/bin/parley-vous/main.rs` has no `host_context` or `establish_local_user` reference. Docs and CHANGELOG say nothing consults the check yet. Holmes crate tests, including CLI tests, passed.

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

F-1 through F-7 are withdrawn after repair evidence. F-8 through F-14 remain CONFIRMED FOLLOW_UP. None is an open CRITICAL or HIGH finding.

### INV — Unresolved material questions

Result: **HOLDS** that the named coverage limits are not, by themselves, missing T8b1 demonstrations.

Darwin production positive, live setuid, UnsupportedPlatform execution, one Linux architecture, unre-executed historical RED, unopened CI job logs, and uncompleted local wasm-tools embedding are disclosed in the draft notes. #580 requires at least one positive where the check passes. The Linux ephemeral-user positive supplies that. Merge-gate evidence is now the saved CI rollup plus the bun-full transcript.

## Findings

### F-1 — Zero-argument demonstration missing (Round 1 HIGH)

Result: **HOLDS** as WITHDRAWN.

The three Linux transcripts named in AC-1 show the demonstration passing. Known-bad controls M-A-6 and M-A-8 failed the ignored positive test with `config_absent` when no trusted passwd-home config existed.

### F-2 — HC04 channels not exercised on the production function (Round 1 HIGH)

Result: **HOLDS** as WITHDRAWN.

`tests/host_context.rs` L64-L131 presents HOME, XDG_CONFIG_HOME, XDG_STATE_HOME, cwd, and `PARLEY_VOUS_HC04_REQUEST_PATH`, then calls the zero-argument function. Holmes Darwin host-context tests: 2 passed, 2 ignored, exit 0. Linux production negative tests passed. The request-path variable is unread by the check; that remainder is F-13.

### F-3 — Public identity evaluator (Round 1 MODERATE)

Result: **HOLDS** as WITHDRAWN.

`lib.rs` L27-L31 re-exports only result types and `establish_local_user_context`. Holmes public-API probe: E0432 for `HostIdentity` / `evaluate_host_identity`. Moriarty removed-API probe: E0432 and E0603. Mint probe: E0451 private fields.

### F-4 — Duplicate JSON keys last-wins (Round 1 MODERATE)

Result: **HOLDS** as WITHDRAWN.

`config.rs` unique-key precheck. Lib test `duplicate_keys_private_number_object_and_invalid_fields_are_rejected` passed. M-A-4 retry: duplicate `enabled` and Unicode-escaped duplicate `format` returned `config_malformed`.

### F-5 — Unchecked PR test-plan boxes (Round 1 LOW)

Result: **HOLDS** as WITHDRAWN.

Sealed and API body SHA-256 `64b188217d668c8e5ce6e626ef624b9006809b5dd76b044bbe4ec94b2ca6bdcd` has three checked items and no unchecked boxes. Live body copy `pr-body-live.md` hashes to `b4cacf76c406d9425f1f7354d7c26d9463b6c9d7b99033b32aa299d79be28740`; stripped text matches the API body; live boxes remain checked. Live `gh` body at recheck time still has the three checked items.

### F-6 — Living heading claimed the command already checks (Round 1 LOW)

Result: **HOLDS** as WITHDRAWN.

`host-context.md` L9-L11 heading is "What the host authority-context check verifies" and names T8b2 wiring.

### F-7 — `serde_json::Value` private Number uid (Round 1 MODERATE)

Result: **HOLDS** as WITHDRAWN.

Pass 2 uses `serde_json::from_str` on original text (`config.rs` L234-L237). Unit test and M-A-4 retry rejected the private Number uid object as `config_malformed`.

### F-8 — Fixture and conformance surfaces overstate the corpus run (MODERATE FOLLOW_UP)

Result: **HOLDS**

README L7-L10 still says the fixtures specify and test the check that the shipped command makes. Isolated HC04 writes a decoy and evaluates a different empty injected home (`tests.rs` L235-L241). HC18/HC19/HC21 because-lines describe OS conditions the harness simulates by rewriting identity. `record.md` now splits production from evaluator. Remaining harm is later over-reading. MODERATE FOLLOW_UP is justified. Not REQUIRED_REPAIR for this decision.

### F-9 — Default cargo test and CI skip the production positive (MODERATE FOLLOW_UP)

Result: **HOLDS**

`checks.yml` cargo job L272 runs `cargo test --workspace --all-features --locked` and does not name the production script or `--ignored`. Workflow grep found no `check-host-context-production`. Default runs skipped the two ignored tests. This case executed the demonstration. CI omission is regression coverage. MODERATE FOLLOW_UP is justified.

### F-10 — Default negatives weaken if passwd-home `host.json` exists (LOW FOLLOW_UP)

Result: **HOLDS**

`tests/host_context.rs` L50-L91. This examination's Darwin host had no `host.json`, so the strict ConfigAbsent assertions ran. `record.md` L26-L28 reports unconditional Darwin ConfigAbsent.

### F-11 — Living page omits unique-key rejection (MODERATE FOLLOW_UP)

Result: **HOLDS**

Grep of `host-context.md` for `unique` or `duplicate`: no matches. Parser, unit test, `record.md`, and PR body state unique keys. Current reads do not consult the check. FOLLOW_UP is justified for T8b1.

### F-12 — RED baseline SHA is not the sealed PR base (LOW FOLLOW_UP)

Result: **HOLDS**

`record.md` L10-L12 names `5fb0610292e3b1df5b6cf64ea7dcb258432e4891`. Sealed base and merge-base are `b750163d0d185560352795f8d2fdf2c2d7791e2d`. Both trees lack `crates/parley-vous/src/host_context`. Historical RED was not re-executed. The identity mismatch does not by itself fail #580.

### F-13 — HC04 request-path is an unread environment variable (INFORMATIONAL FOLLOW_UP)

Result: **HOLDS**

The test asserts `PARLEY_VOUS_HC04_REQUEST_PATH` is present. The production function takes no path and does not read that variable. HOME/XDG/cwd decoys were executed. INFORMATIONAL cannot be REQUIRED_REPAIR.

### F-14 — Isolated HC04 harness does not present named channels (LOW FOLLOW_UP)

Result: **HOLDS**

Same source as F-8's harness fact, retained as the harness mechanism. Production HC04 demonstrated the channels.

### No-REQUIRED_REPAIR justification

Result: **HOLDS**

Each remaining CONFIRMED finding was reopened. None is CRITICAL or HIGH. F-13 is INFORMATIONAL. F-8, F-9, and F-11 can name a later wrong reading, but the requested decision now has the production demonstration, the format is recorded in the PR body and `record.md`, and the command still does not consult the check. FOLLOW_UP is the justified disposition. The adverse-consequence rule does not force REQUIRED_REPAIR.

## Rulings and errata

### RUL-1 — F-1 through F-7 withdrawn as repaired

Result: **HOLDS**

Each withdrawn finding was reopened against source and preserved executions.

### RUL-2 — Watson first HIGH severities not retained

Result: **HOLDS**

The production demonstration passed. Remaining reader and CI gaps are F-8 and F-9 at MODERATE.

### RUL-3 — Holmes H-C-20 superseded by bun-full and saved CI

Result: **HOLDS**

The first retry and `bun-gates.txt` limits match E-4. `bun-full` set the Wasm module, WIT JSON, and `PARLEY_VOUS_REQUIRE_WASM=1`; the transcript shows 2580 pass, 2 skip, 0 fail, exit 0; `bun-check` and `bun-typecheck` exit 0. Saved CI rollup at `e4a8d05f` shows `checks`, `cargo`, and `generate` SUCCESS. H-C-20's unresolved full bun test is superseded for this case by those preserved artifacts.

Limits: SOURCE inspection of the front-office transcripts; this checker did not re-execute bun. CI job logs were not opened.

### RUL-4 — No open CRITICAL/HIGH, REQUIRED_REPAIR, or INVESTIGATE

Result: **HOLDS**

Findings and T8b1 acceptance were reopened. Remaining items are FOLLOW_UP findings and disclosed coverage limits.

### RUL-5 — Fresh blind code pass

Result: **HOLDS** as a process claim from the case record, with a limit.

Holmes, Moriarty, and Watson first testimony each say Round 1 reports, sibling testimony, and PR comments were not read. Holmes disclosed a filesystem listing under `cargo-home-moriarty` without opening sibling testimony (E-1). This checker did not observe commissioning. The ruling is not contradicted by the papers.

### E-1 — Holmes isolation slip

Result: **HOLDS**

Disclosed; testimony retained.

### E-2 — Watson first deposition preserved

Result: **HOLDS**

`watson-first.md` SHA-256 matches the freeze.

### E-3 — Original later-bun assertion retained

Result: **HOLDS** as append-only original text.

E-3 still states the first overstatement. E-4 corrects it and names current RUL-3. Original testimony and earlier errata were not erased.

### E-4 — First retry overstatement corrected

Result: **HOLDS**

The correction matches `bun-retry/bun-test.txt` and `bun-gates.txt`. Current RUL-3 uses bun-full and saved CI.

### E-5 — PR body trailing-newline digest

Result: **HOLDS**

API body hash `64b18821...`; live copy hash `b4cacf76...`; stripped text matches; boxes remained checked.

### E-6 — P-10 and coverage row no longer treat the first retry as a full gate

Result: **HOLDS**

Current P-10 and the repository-conventions row cite bun-full and the saved CI rollup. The first-retry full-gate claim is withdrawn.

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

Result: **HOLDS**

Saved `pr-status.json` and live rollup at recheck time: head `e4a8d05f`; `checks`, `cargo`, and `generate` SUCCESS. Job logs were not opened.

### REA-6 — bun-full is a full pinned-Wasm bun gate

Result: **HOLDS**

See the bun-full reopening above. This replaces the prior failed reassurance that the first retry was that gate.

### REA-7 — Operator has nothing to change for current reads

Result: **HOLDS**

Safe intermediate state holds. Unique-key omission does not change current reads.

## Required repairs and new factual claims

There is no REQUIRED_REPAIR finding and no applied repair wording under check. Watson recall W-R-1 through W-R-7 remain PROPOSED FOLLOW_UP. This check did not treat them as required.

New factual claims in the revised draft that were reopened:

| Claim | Result | Note |
| --- | --- | --- |
| F-1 repaired by three Linux demonstrations | HOLDS | Transcripts match |
| F-2 repaired by production HC04 | HOLDS | Darwin and Linux negatives passed |
| F-3 external crates cannot import identity APIs | HOLDS | Compile-fail artifacts |
| F-4/F-7 parser repairs | HOLDS | Source and M-A-4 |
| F-5 live PR body boxes checked | HOLDS | Live, API, and sealed copies |
| F-6 heading repaired | HOLDS | `host-context.md` |
| First retry 2103 pass, 11 skip, Wasm unset | HOLDS | E-4 matches bytes |
| bun-gates 2019 pass, 84 fail, exit 1 | HOLDS | Transcript matches |
| bun-full 2580 pass, 2 skip, 0 fail, Wasm/WIT/REQUIRE set | HOLDS | Transcript, inputs, pin match |
| bun-full check and typecheck exit 0 | HOLDS | Exit files and transcripts |
| Saved CI rollup SUCCESS at this head | HOLDS | `pr-status.json`; live rollup agrees |
| Local wasm-tools component new of the pinned module failed | UNRESOLVED as a local-attempt fact | No command transcript. Leftover `scratch-wasm-tools/parley-vous.component.wasm` exists. Decision notes already say the local embedding check was not completed. CI `cargo` SUCCESS remains the wasm-tools gate evidence. |

## Probe dispositions

### P-1 — Production demonstration script — RETAIN_IN_SPECIALIZED_SUITE

Result: **HOLDS**

Needs Linux, root, ephemeral passwd users. Executed three times. Oracle follows #580. Mutation calibration not done. CI invocation remains proposed under follow-up.

### P-2 — Lib host_context corpus tests — PROMOTE

Result: **HOLDS**

Already maintained isolated-evaluator tests. Passing runs do not prove production passwd lookup.

### P-3 — Default production negative tests — PROMOTE

Result: **HOLDS**

Already maintained. Oracle weakens if `host.json` exists (F-10). This case's hosts lacked that file, so the strict oracle ran.

### P-4 — Public API compile-fail probes — MINIMIZE_THEN_PROMOTE

Result: **HOLDS** as PROPOSED.

Compile-fail was demonstrated. Extracted trybuild test not written or mutation-calibrated. Unvalidated optional graduation does not block this decision.

### P-5 — Moriarty production-path adversarial probes — RETAIN_IN_SPECIALIZED_SUITE

Result: **HOLDS**

Retry `results.txt` SHA-256 `3e36f2c0f15e2e93ce06943b83f3543fa204549247e8c62dd6421c2529d74fd4`. First 0700 stage archived.

### P-6 — Lifecycle refusal — MINIMIZE_THEN_PROMOTE

Result: **HOLDS** as PROPOSED.

`M-A-7/results.txt` SHA-256 `04c55ac673454afab7555f246756310aabb356811086516a977ef35a5913d058`. Sequential lifecycle held. Extracted test not validated. Concurrent replace untested. Does not block this decision.

### P-7 — Independent serde uniqueness oracle — ARCHIVE

Result: **HOLDS**

Does not call parley-vous. Product unit test covers duplicate keys.

### P-8 — Known-bad ignored positive controls — ARCHIVE

Result: **HOLDS**

M-A-6 root and M-A-8 Darwin failed with `config_absent` as required.

### P-9 — bun OG-51 corpus tests — PROMOTE

Result: **HOLDS**

Already maintained. Front-office retry and original runs: 2 pass.

### P-10 — Repository fmt/clippy/crate/bun gates — PROMOTE

Result: **HOLDS**

PROMOTE of already maintained commands is the right destination. Notes now cite bun-full 2580/0 fail with Wasm module, WIT JSON, and native addon; bun check and typecheck exit 0; saved CI `checks`, `cargo`, and `generate` SUCCESS. Workspace clippy was not re-run locally; CI `cargo` SUCCESS is the workspace clippy evidence. The earlier retry skip is recorded.

### P-11 — bun test without Wasm/native — ARCHIVE

Result: **HOLDS**

Holmes first full bun run was setup failure: 1591 pass, 11 skip, 512 fail. Archive is correct. The later retry passed without Wasm env vars; bun-full then ran the Wasm suites.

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

M-A-7: later 0644 and `enabled: false` dominated a prior establishment. Untested: concurrent replace during one read; crash mid-read. Those limits stay visible; they are not T8b1 acceptance demonstrations.

### COV-3 — Identity, switch, or readiness — EXERCISED

Result: **HOLDS**

H-A-3, H-A-4, H-A-9, M-A-3, M-A-4 exercised the production identity path, public API, and trust failures. Untested cases named in the draft: live setuid, Darwin production positive, Wasm runtime. Those limits are material and already listed.

### COV-4 — CLI and recovery commands — EXERCISED

Result: **HOLDS**

Command does not consult the check. T8b2 wiring is out of scope.

### COV-5 — Repository conventions — EXERCISED

Result: **HOLDS**

fmt, crate clippy, crate tests, bun-full, bun check, bun typecheck, and saved CI `checks`/`cargo`/`generate` SUCCESS were reopened. `generate:check` was not re-run locally; saved CI `generate` SUCCESS supports the generate note. The row's outcome "passed" holds.

Limit: the coverage note's sentence that local `wasm-tools component new` of the pinned module failed is not supported by a preserved command transcript. The decision notes' weaker statement, that the local embedding check was not completed, matches the missing transcript. That local gap is not a missing T8b1 demonstration. CI `cargo` SUCCESS is the wasm-tools gate evidence, with job logs unopened.

## Draft decision against the rules

### DEC — READY

Result: **HOLDS**

Against #580 / T8b1 acceptance, the reopened evidence supports a scoped READY: independent host establishment, positive and negative production demonstrations, fixtures, non-protocol choices, safe intermediate state, and no open CRITICAL or HIGH finding.

Against the recorded decision rules, READY requires no unresolved decision-critical check. The prior bun-gate defect is corrected: RUL-3, E-4, E-6, P-10, and COV-5 now match the first-retry skip, the later bun-full run, and the saved CI rollup. FOLLOW_UP findings below HIGH and the disclosed coverage limits do not prevent this scoped READY. Path to READY is empty, which matches the absence of remaining required repairs or investigations.

This is not a product disqualifier. BLOCKED, CHANGES_REQUIRED, and INVESTIGATION_REQUIRED are not indicated by the reopened evidence.

Remaining obligations that stay visible if READY is issued:

- F-8 through F-14 FOLLOW_UP
- Darwin production positive not executed
- live setuid not executed
- UnsupportedPlatform SOURCE-only
- Linux demonstration is one arm64 container architecture
- historical RED not re-executed
- local wasm-tools component embedding check not completed
- CI job logs were not opened line by line
- merge authorization remains with the code owner

## Proposed errata

Do not edit original testimony.

- **E-7 (proposed, non-blocking):** The repository-conventions coverage note asserts that local `wasm-tools component new` of the pinned module failed on this host. Correction: no preserved command, stdout, stderr, or exit was found for that local attempt. `scratch-wasm-tools/` holds wasm-tools 1.263.0, `print.wat`, empty `print.err`, and `parley-vous.component.wasm`. Keep the decision-note statement that the local embedding check was not completed. CI `cargo` SUCCESS remains the wasm-tools gate evidence.

This proposed erratum does not change the draft READY decision.

## Incomplete checks

- CI job logs were not opened; only saved and live check conclusions were read.
- Full local bun test was not re-run by this checker.
- Production demonstration was not re-executed by this checker.
- Workspace clippy was not re-run locally.
- Historical RED was not re-executed.
- Local wasm-tools embedding was not re-executed; its claimed failure transcript is absent.
- Cross-examination sampling was not assigned.

None of these incomplete checks is a missing T8b1 demonstration. The repository bun and CI gates now have preserved artifacts.

## Recommendation

**Issue as drafted.**

The revised edition corrects the prior RUL-3, E-3, P-10, REA-6, COV-5, and DEC defects. The draft decision `READY` can be issued after this recheck. No checked ID FAILS. The only unresolved local fact is the unsupported wasm-tools "failed" sentence, which is not decision-critical and is already covered by the draft's "not completed" coverage limit.

This checker does not issue READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED.

---

# Decision check recheck — edition `fb0e0b3751132d93179e80fad624f562fa322651869136fe65a0e69940fe7824`

This continuation rechecks the amended Round 2 edition. It does not issue the Agency verdict. The earlier recheck of edition `48a16064bfb65346c9f12d28440342378dee95a3da77fe6eade0b52334c38b46` remains above.

## Header

| Field | Value |
| --- | --- |
| Case | `bs-2026-12-19-parley-vous-pr663-r2` |
| Role | Decision checker, continuation recheck |
| Timestamp | 2026-12-19T00:13:29-0800 |
| Target | `flyingrobots/parley-vous` PR #663 at `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5` |
| Actual reviewer basis | Continuation of the same checker context. Not a fresh agent. |
| Prior exposure | Previous recheck of edition `48a16064...`; prior `decision-check.md`; revised papers; wasm-tools evidence; earlier case evidence; read-only worktree. |
| Author overlap | NONE. This checker did not author the candidate, the repairs, the investigator reports, or the draft papers. |
| Worktree | `$TMPDIR/…`, HEAD `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`, porcelain empty |
| Edition under check | `fb0e0b3751132d93179e80fad624f562fa322651869136fe65a0e69940fe7824` |
| Prior edition | `48a16064bfb65346c9f12d28440342378dee95a3da77fe6eade0b52334c38b46` |
| Write location | Append to `$TMPDIR/…` |

## What this continuation read, ran, and did not do

Read: amended `case.json`, `papers/CASE_FILE.md`, `ERRATA.md`, `FINDINGS_PROVISIONAL.md`, `manifest.json`; every file under `evidence/front-office/wasm-tools/`; `checks.yml` wasm-tools steps; candidate `identity.json`; origin-main module; Darwin wasm-tools tarball and binary path named in `inputs.txt`.

Ran, as identity or source inspection only: canonical digest of `case.json`; SHA-256 of papers, wasm-tools artifacts, pinned module, tarball, and selected unchanged evidence; byte comparison of `declared.wit` and `embedded.wit`; magic bytes of the core module and component; git HEAD and porcelain; login-home `host.json` absence.

Did not run: cargo, bun, docker, wasm-tools, or the production script. Did not edit the worktree. Did not write login-home files. Did not post to GitHub. Source inspection of the wasm-tools transcripts is SOURCE of those preserved runs. It is not EXECUTED verification of wasm-tools.

## Edition identity

| Artifact | Observed |
| --- | --- |
| `case.json` canonical digest | `fb0e0b3751132d93179e80fad624f562fa322651869136fe65a0e69940fe7824` |
| `papers/manifest.json` current | same digest |
| `papers/CASE_FILE.md` | SHA-256 `2b0d86d78a70387fcdbe98cafadbbb8ea16bc19d50e4bec11fb927af2c2433ed` |
| `papers/ERRATA.md` | SHA-256 `81ae752f14308462c033b2248b7ece75053311365f9acde477c684f06a853f0d` |
| `papers/FINDINGS_PROVISIONAL.md` | SHA-256 `c362a188c23d2261453d48a7a20cc7278ad18cc90170341ad3a2065210755e8f` |

`FINDINGS_PROVISIONAL.md` differs from the prior edition only in the edition-digest comment. Finding records are unchanged.

`case.json` versus edition `48a16064...` changed only: `header.phase`, `header.timestamp`, E-7 added, repository-conventions coverage notes, coverage-limit notes, and the process note about this correction. Findings, rulings, probe triage, path to READY, and decision `READY` are otherwise unchanged.

Unchanged evidence hashes still match the prior recheck: `watson-first.md`, bun-full transcript and inputs, bun-retry transcript, saved CI rollup, and front-office Linux production transcript.

## Exact draft decision

`READY`

Path to READY: empty.

Why READY is withheld: empty.

## Wasm-tools transcripts reopened

`evidence/front-office/wasm-tools/inputs.txt` SHA-256 `77fb0044fffeb567b1f997b78846fd07946519d1a132c41bc2036b98ddcd8f89` records:

- timestamp `2026-12-19T08:12:20Z`
- wasm-tools binary under `scratch-wasm-tools/wasm-tools-1.263.0-aarch64-macos/wasm-tools`
- `wasm-tools 1.263.0 (7a2fa422c 2026-10-30)`
- `tarball_sha256=b568f04746a699c4068b8d751779b60b501cf2cab6d259a3bc973eb5eeb1f62b`
- `module_sha256=80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4`
- command `wasm-tools component new MODULE -o component.wasm`

At this recheck the origin-main module hashed to `80884d75...`, matching the candidate pin. The Darwin tarball hashed to `b568f047...`, matching `inputs.txt`. CI `checks.yml` pins a different artifact: the linux x86_64 tarball digest `21c036c1740a0552124c79c6e2170cb61c5b016005671a6d5bc06cf642165431`.

| Artifact | Observation |
| --- | --- |
| `component-new.exit` | `0`; stdout and stderr empty |
| `parley-vous.component.wasm` | 2207165 bytes; SHA-256 `27fc795692c89f693a1d3b8b149c999e7ae0c6a18d3c2e3e8226f47f8623c855`; magic `\0asm` version 13, a component header |
| core module magic | `\0asm` version 1 |
| `component-targets.exit` | `0`; stdout and stderr empty |
| `declared.exit` / `embedded.exit` / `wit-diff.exit` | `0` |
| `declared.wit` and `embedded.wit` | identical, 8250 bytes, SHA-256 `f5e2a595a5c8189ae79ed4a243f9d09e5fbb71b39f7ab96fab53f77a02bf9212` |
| `wit-diff.txt` | empty |
| `component-targets-core.exit` | `1` |
| `component-targets-core.stderr.txt` | `expected a version header for a component (at offset 0xd)` |

`correction.txt` states that the first local attempt generated WIT JSON, a later `component new` succeeded, and the version-header error came from running `component targets` on the core module. The preserved core-target stderr and the core-versus-component magic support that explanation. The earlier scratch component has the same digest as the evidence component.

Limits: `inputs.txt` names the `component new` command and module digest. It does not record cwd or the later `targets` and WIT-diff command lines. Those later steps are supported by their exit files, empty diff, and identical WIT extracts. The Darwin tarball digest was observed; this case did not match it to a published checksum.

## Changed IDs

### E-7 — unsupported local wasm-tools failure sentence corrected

Result: **HOLDS**

The prior coverage sentence that local `component new` failed was unsupported. E-7 withdraws that sentence and cites the later preserved run. The later run shows `component new` exit 0, `component targets` exit 0, and an empty declared/embedded WIT diff. The version-header error is preserved on the core-module `targets` attempt, exit 1. CI `cargo` SUCCESS remains the repository wasm-tools gate evidence. The Darwin tarball checksum limit is stated.

### COV-5 — Repository conventions — EXERCISED

Result: **HOLDS**

The row outcome remains `passed`. Notes now cite bun-full, saved CI SUCCESS, and local wasm-tools 1.263.0 `component new`, `component targets --world core`, and declared/embedded WIT diff exit 0 against the pinned module. Those local exits match the reopened transcripts. The earlier bun-full and CI HOLDS still stand on unchanged bytes.

### Coverage-limit notes

Result: **HOLDS**

The notes no longer say the local embedding check was not completed. That removal matches the later passing run. Remaining limits stay visible: Darwin production positive not executed; live setuid not executed; UnsupportedPlatform SOURCE-only; one Linux arm64 architecture; historical RED not re-executed; CI job logs not opened line by line; Darwin wasm-tools tarball not checksum-pinned to a published digest. The last item matches `inputs.txt` recording an observed tarball digest with no checksum-match step, and CI pinning a different linux tarball.

### DEC — READY

Result: **HOLDS**

The amended coverage note and E-7 match the wasm-tools bytes. T8b1 acceptance, findings, bun-full, and saved CI are unchanged from the prior recheck. No open CRITICAL or HIGH finding remains. No REQUIRED_REPAIR or INVESTIGATE obligation remains. The Darwin tarball checksum limit is disclosed and is not a missing T8b1 demonstration. Path to READY remains empty.

## Unchanged claims

Earlier HOLDS still stand for unchanged claims. That includes AC-1 through AC-9, DISQ, REQ, INV, F-1 through F-14, RUL-1 through RUL-5, E-1 through E-6, REA-1 through REA-7, P-1 through P-14, COV-1 through COV-4, and the no-REQUIRED_REPAIR justification. Their cited bytes were not amended. Selected freeze hashes were reconfirmed.

No unchanged ID is newly FAILS or UNRESOLVED.

## Incomplete checks

- wasm-tools was not re-executed by this checker.
- CI job logs were not opened.
- Darwin wasm-tools tarball was not matched to a published checksum; the draft discloses that limit.
- Production demonstration, workspace clippy, historical RED, and bun-full were not re-executed.

None of these is a missing T8b1 demonstration.

## Proposed errata

None for this edition. E-7 already records the correction.

## Recommendation

**Issue as drafted.**

READY can be issued after this recheck of edition `fb0e0b3751132d93179e80fad624f562fa322651869136fe65a0e69940fe7824`. No checked ID FAILS. No checked ID is UNRESOLVED.

This checker does not issue READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED.
