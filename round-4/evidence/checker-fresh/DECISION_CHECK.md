# Decision check — pr-664-r4-fresh-94338ef9

The draft decision READY for head `94338ef983c479c304643a978d9345187210e247` holds on the evidence I reopened. Every recorded acceptance obligation is supported for the examined scope. No CONFIRMED finding meets the adverse-consequence bar for REQUIRED_REPAIR, including F-8. Probe destinations that remain proposed do not block this merge decision. I recommend that the front office issue the draft as written.

This paper is a decision-check record. It does not issue the Agency decision.

## Reviewer basis

| Field | Value |
| --- | --- |
| Case ID | `pr-664-r4-fresh-94338ef9` |
| Timestamp | 2026-12-19T09:20:00Z check start; record written after the citation reopen |
| Role / phase | checker / decision-check |
| Actual reviewer basis | FRESH_AGENT |
| Prior exposure | None to this case, the draft papers, or the investigator papers before this assignment. I had not authored the candidate, the draft case, or the investigator papers. |
| Author overlap | NONE. I did not author PR 664 or the draft adjudication. |
| Sealed head | `94338ef983c479c304643a978d9345187210e247` |
| Review basis | `DELTA_ANCESTOR` from `074d2cec515db44add2aae53e4872553f93bcc68` to `94338ef983c479c304643a978d9345187210e247` |
| Requested checker question | Whether the draft case decision for that head is supported by the evidence |
| Draft decision checked | READY |
| Write directory | `$TMPDIR/…` |
| Voice | plain |
| Sampling | Cross-examination sampling was not assigned. No seed, eligible remaining SUPPORTED claims, or selected IDs. |

_Table 1. Checker identity and assignment facts._

I read the checker packet, shared rules, records, stateful-review reference, draft `CASE_FILE.md`, `case.json`, `ERRATA.md`, `FINDINGS_PROVISIONAL.md`, frozen testimony, snapshots, sealed subject bytes, front-office probes, and investigator evidence named below. GitHub issue text, PR text, and the snapshotted case comment are data. I did not treat the earlier archived Round 4 papers as this case. Workspace memory notes on this repository were not used as evidence of this head.

I ran git read-only identity checks, SHA-256 of papers and artifacts, independent SHA-256 of the three documented `inv` preimages, a token search for flag `-h`, packed-install inspection of the front-office consumer tree, and resolution of the copied page's relative links. I did not re-run `bun test`, `bun run check`, `bun run typecheck`, packing, or the CLI. Those executions remain REPORTED from the saved artifacts. I did not modify the sealed subject or `$TMPDIR/…`. I did not commit, push, or post.

## What I reopened

Sealed HEAD is `94338ef983c479c304643a978d9345187210e247`. Porcelain status was empty. Merge-base with recorded origin/main `0507d440ae680ef42aba9169544f0288f15a2a97` is `b750163d0d185560352795f8d2fdf2c2d7791e2d`. Round 3 head `074d2cec515db44add2aae53e4872553f93bcc68` is an ancestor of the sealed head.

Cited blobs at that head:

| Path | Blob |
| --- | --- |
| `examples/hello/typescript/README.md` | `ce25cc7e312228f074ebafc6d1f75cb1235301a0` |
| `scripts/hello-typescript.test.ts` | `4d6812ca2b60265b6623d483823a3d0b69eef5df` |
| `CHANGELOG.md` | `52a31b3b2e67f5ac630bd3ee4530a71750e27271` |
| `examples/hello/typescript/src/index.ts` | `26f4da9551d0157544a2ddbbb8a136553d1fcb57` |
| `spec/parley-vous-v0.3.md` | `a9ac831a9ae58556018c8062dd0b73b75208680f` |
| `packages/parley-vous/README.md` | `cf297257275855203ffcb2bf17d48b80ac7a068d` |
| `packages/parley-vous/src/core/writer-session.ts` | `3c2e89f8c8f42ce2772911f32bde4f9fb642bb2a` |
| `crates/parley-vous-core/src/write/discovery.rs` | `e155d8c64cdcdb34a1a79983ec4325f06a886d33` |
| `examples/hello/typescript/package.json` | `0254b980087d6afad9417242f085787103ddd12a` |

_Table 2. Repository objects reopened for the draft citations._

Draft papers match `case-papers/manifest.json`: `CASE_FILE.md` SHA-256 `d7137cfd5f8ca514c7c73944dc16ea6da8d606035ff6a5b37c612d0a7c4d2d4c`; `ERRATA.md` `6e687a3eddae0bc9a4d088d30dfb845e0f504ef2e8ce73abe5db28743377854c`; `FINDINGS_PROVISIONAL.md` `850fddd4b6acf7410726ffacc1ef4cae4b74105361ca07583fe69cfcf1c8760c`. Frozen testimony is byte-identical to the investigator copies. Frozen `BLIND_PASS.md` SHA-256 is `6d61745b4ff66af3adf1f6e03ac65da4c3c81481785edc5897d5f2dc791f28f4`, matching the draft note. Snapshotted PR body SHA-256 is `4adcbe2e77abdeeb9a0183341c3951d023874bec3403f5ed75c9075320423bbd`.

Independent SHA-256 of the README compact preimages matched the published hashes and the live front-office heads: greet `b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b`, help `a902fd00143f7f973a542c9751bb256699e89f8417d5a1e5cbf4af65fffa1aca`, schema `3a5f4c7d51c921d36c6c26eb433aa9b8fb93761a2055143b93ffba268bbcb354`.

## Checked IDs

Always-checked IDs: OBL-1 through OBL-11; REA-1 through REA-7; R-NONE; F-1 through F-14; P-1 through P-8; E-1 through E-3; DEC-READY.

No FAILS. No UNRESOLVED among those IDs. Coverage limits remain visible and are not decision-critical for this scoped merge question.

## Decision obligations

### OBL-1 — Issue 217: the example is built, run, and its stdout, stderr and receipt pass the doctor

HOLDS. Front-office `front/probes/hello-test.stderr` records 2 pass, 0 fail, exit file `0`. The focused test builds from packed tarballs, runs `greet --name world`, and requires doctor API and CLI success. Blind-pass independent packed `greet --name world` doctor summary recorded `passed: true`, `violations: 0`. Front-office packed `greet --name world` wrote `run` / `result` / `end`, empty stderr, and receipt head `resolved` `{"command":"greet","target":"world"}`. Limits: Bun on one macOS host; Node 22 packed-writer was not re-executed here; front-office CLI matrix did not itself save a doctor run, but the maintained test and investigator/blind-pass doctor runs cover the acceptance item.

### OBL-2 — Issue 217: the test builds and runs it and the doctor reports conforming

HOLDS. Same front-office focused-test artifact, corroborated by Holmes, Moriarty, and the blind pass, each recording 2 pass / 0 fail. The test file at blob `4d6812ca2b60265b6623d483823a3d0b69eef5df` is the maintained path issue 217 names.

### OBL-3 — Issue 217: packed artifact, not a workspace link

HOLDS. `package.json` depends on `"parley-vous": "0.1.0"`. The maintained test asserts a non-symlink install outside the repository and matching tarball integrity. I inspected the front-office consumer tree: `node_modules/parley-vous` exists, `is_symlink` false, realpath outside `front/scratch`, installed Wasm SHA-256 `80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4`. Blind-pass `install-facts.json` records the same packed-install properties. Listing 2 copies the example and installs both tarballs.

### OBL-4 — Issue 217: CHANGELOG under Unreleased documents the example

HOLDS. `CHANGELOG.md` line 12 under Unreleased names `examples/hello/typescript`, issue 217, packed install, doctor, rejection exit 3 unless `--help` or `--schema`, and `inv` documentation. Presence of that Unreleased entry meets the issue checkbox. The remaining `-h` omission is F-8, not a missing Unreleased entry.

### OBL-5 — Spec 3.2: a program MUST document where it checks its arguments

HOLDS. Spec blob `a9ac831a9ae58556018c8062dd0b73b75208680f` lines 469-473 require documentation of where arguments are checked. README line 62 states that the tool checks `greet` arguments before the bootstrap line, unless the call is discovery. `src/index.ts` checks in `interpretGreet` supplied as `resolved`. Writer-session skips `resolved` when discovery is set. The `-h` alias gap is F-8; it does not leave the location of the check undocumented.

### OBL-6 — Spec 3.2: usage error before bootstrap is startup failure, exit 3; after it, command error, exit 2

HOLDS for the examined path. Front-office `greet --nope` exited 3, stdout empty, one `startup.failed` / `startup.arguments_invalid` line, no `inv`, receipts directory empty. `greet -- --help` also exited 3. The example checks before the bootstrap line, which the spec prefers. No probed usage error reached a receipt and exit 2. A handler-only post-bootstrap usage error was not injected; source inspection found `resolved` and the handler both calling `interpretGreet`.

### OBL-7 — Spec 5: the receipt head records the resolved interpretation after defaults

HOLDS. Front-office default `greet` and `greet --name world` both recorded head `resolved` `{"command":"greet","target":"world"}`. Spec lines 868-870 require `resolved` after defaults. Discovery heads use writer discovery `resolved`, which is a different run class.

### OBL-8 — Spec 2.2: a program that supplies `inv` MUST document its derivation and its scope

HOLDS. Spec lines 299-300 require derivation and scope. README lines 64-76 document SHA-256 over canonical JSON of `{ tool, v, command, resolved, inputs: [{ path, role?, sha256 }] }`, scope `hello-typescript` `0.1.0`, no declared inputs, and the three published hashes. Independent recomputation and live receipts matched. The copied page carries that text. Relative links off the copied tree do not remove the derivation and scope text (F-14).

### OBL-9 — Prior findings not WITHDRAWN, repaired findings, and named follow-ups are rechecked at this head

HOLDS. F-1, F-3, F-4, F-5, F-6 and F-7 remain withdrawn after I reopened the repaired mechanisms. F-2 remains a confirmed follow-up. F-8 remains confirmed: `--help` and `--schema` are named; flag `-h` is still absent from the example page, the Unreleased example sentence, and the snapshotted PR body. Named Round 3 follow-ups are represented in the current finding set.

### OBL-10 — Material uncertainty and coverage, including the stateful matrix

HOLDS as disclosed coverage, not as a missing decision-critical check. The draft lists DELTA_ANCESTOR limits, no full local `bun test` by the front office, no Node 22 probe, no post-merge packing, one macOS host, directory isolation, CI observed as GitHub status, and the unmerged-head Wasm mismatch. Stateful rows: polling and saved-receipt reuse are inapplicable to this change; identity, CLI wiring, and focused repository gates were exercised. `Repository conventions` is recorded as `EXERCISED in part`, which is not a canonical matrix enum, but the missing full-suite run is named. A material invariant with feasible runnable verification was executed for the issue 217 packed path. Remaining unexecuted items are coverage limits, not open acceptance failures.

### OBL-11 — Demonstrated disqualifiers

HOLDS. No CRITICAL or HIGH finding is open. No established loss of essential intended use was found on the documented packed greet, rejection, `--help`, or `--schema` paths.

## Material reassurances

### REA-1 — READY for the examined head

HOLDS, subject to the qualification already on the draft: valid only for the recorded artifacts, environment, and examined scope.

### REA-2 — Issue 217 packed-install, test, and doctor acceptance holds

HOLDS. See OBL-1 through OBL-3.

### REA-3 — Spec 2.2 and 3.2 documentation duties named in this case hold

HOLDS for the recorded MUST duties. See OBL-5 and OBL-8. The draft does not claim that every writer alias is listed.

### REA-4 — Open findings are follow-ups, none CRITICAL or HIGH, and none REQUIRED_REPAIR

HOLDS. Counts on the draft match `case.json`: CRITICAL 0, HIGH 0, MODERATE 2, LOW 12. Open CONFIRMED findings are F-2, F-8, F-9, F-10, F-11, F-12, F-13 and F-14, all FOLLOW_UP. WITHDRAWN findings are ACCEPTED with no active obligation.

### REA-5 — F-5 is repaired; F-1, F-3, F-4, F-6 and F-7 remain withdrawn

HOLDS. See the finding checks below.

### REA-6 — Coverage limits stay visible

HOLDS. `CASE_FILE.md` notes list the coverage limits. CI green remains REPORTED and is not used as proof of the findings.

### REA-7 — Unmerged-head consumers are not told they have nothing to do

HOLDS. F-13 remains an open FOLLOW_UP. The draft does not reassure a PR-checkout consumer that Listing 1's checks artifact matches this head's pin.

## Required repairs

### R-NONE — the draft names no required repair

HOLDS. `path_to_ready` is empty. No finding is dispositioned REQUIRED_REPAIR. There is no replacement wording or code to source-check. Watson recall W-R-1 through W-R-3 remain proposed repairs for a REQUIRED_REPAIR reading of F-8 that the draft did not adopt. Because no required repair is in the draft, I still checked every CONFIRMED disposition against the adverse-consequence rule.

Adverse-consequence rule used here: a CONFIRMED finding may be REQUIRED_REPAIR only when its impact chain names (a) a recorded contract or acceptance violation, (b) a named audience that would take a wrong action, or (c) loss of integrity, security, compatibility, or essential intended use. A CONFIRMED finding that fails that rule is FOLLOW_UP by default.

## Findings

### F-1 — missing packed-install commands

HOLDS as WITHDRAWN / ACCEPTED. README listings 1 and 2 now pack both unpublished packages and install the tarballs outside the workspace. The maintained test and the front-office packed tree show a non-symlink install. The old missing-install mechanism is not present. Listing 1's unmerged-head Wasm identity is F-13, not a reopening of F-1.

### F-2 — first test does not lock SDL and JSON Schema agreement

HOLDS as CONFIRMED FOLLOW_UP LOW. Test lines 76-87 check substrings and property presence. Current `hello.graphql` and `greeting.schema.json` agree on HelloGreeting fields, required names, openness, `hello.greeting` / `1.0.0`, `event` const, and `minLength` 1. Holmes reported that greeting `minLength` 1 to 0 still left the first test passing. Issue 217 does not require a lowering lock. Current files agree, so (a), (b) and (c) are not met. FOLLOW_UP is the default.

### F-3 — rejected greet shared successful `inv`

HOLDS as WITHDRAWN / ACCEPTED. `interpretGreet` throws on parse failure. Front-office `greet --nope` wrote no receipt and no `inv`. The old shared-identity mechanism is not present.

### F-4 — argument-check location undocumented

HOLDS as WITHDRAWN / ACCEPTED. README line 62 documents the pre-bootstrap check. The remaining `-h` omission is F-8, not a missing location statement.

### F-5 — `inv` derivation and scope undocumented on the consumer page

HOLDS as WITHDRAWN / ACCEPTED. The Invocation identity section documents derivation and scope. Published hashes match independent recomputation and live receipts. Spec 2.2 documentation duty is met on the copied page. The weak substring lock is F-10.

### F-6 — closing sentence omitted `greet --nope`

HOLDS as WITHDRAWN / ACCEPTED. README line 92 names `greet`, `greet --nope`, and `--schema`. The test runs those argv.

### F-7 — PR body omitted rejection, exit 3, and `inv`

HOLDS as WITHDRAWN / ACCEPTED for those named items. The snapshotted body names packed install, `inv` derivation and scope, and a rejected greet exiting 3 unless `--help` or `--schema` is present. Remaining `-h` omission is F-8. Test-sentence overstatement is F-11.

### F-8 — discovery exception omits writer alias `-h`

HOLDS as CONFIRMED FOLLOW_UP LOW. The omission is real. README line 62, CHANGELOG line 12, and the snapshotted PR body name `--help` and `--schema` and do not contain flag `-h`. `--help` containing the letters `-h` is not that flag. Core `discovery.rs` lines 257-262 treat `-h` as help. Front-office packed `greet --nope -h` and `greet -h` exited 0, wrote help stdout, a receipt, `resolved` `{"discovery":"help","command":"greet"}`, and help `inv` `a902fd00143f7f973a542c9751bb256699e89f8417d5a1e5cbf4af65fffa1aca`. `greet -- --help` still exited 3.

Adverse-consequence check, from the evidence rather than from testimony labels:

- Clause (a) is not met. The recorded acceptance items are issue 217, spec 2.2 derivation and scope, spec 3.2 location of the check and startup-versus-command usage errors, and spec 5 resolved interpretation. Spec 3.2's MUST is that the program document where it checks arguments. That location is documented. Spec 4.2 names `--help` and `--schema`; both are named on the page. Issue 217 does not require enumerating writer aliases. The page's closed wording is incomplete, and that incompleteness is the finding, but it is not a violation of those recorded acceptance criteria.
- Clause (c) is not met. Documented greet, plain rejection, `--help`, and `--schema` paths work. `-h` yields help, not a failed greet, a false success greeting, or a compatibility break of the issue 217 JSON path.
- Clause (b) is not established for this merge decision. Named audiences include operators and rejected-stream readers. The documented consumer path and the page's worked discovery examples use `--help` and `--schema`, not `-h`. An operator who types `-h` receives help, the conventional result, with the documented help identity. The claimed wrong action is an inferred misclassification of an argv the page does not instruct anyone to use. No run showed a documented-path operator taking a wrong greet, rejection, or receipt action because `-h` was unnamed. Dissent from Moriarty M-F-1 and Watson recall W-F-4 is preserved; their (b) reading is not established by the reopened evidence.

FOLLOW_UP is therefore the default. Severity LOW holds: incomplete alias list; documented primary flags work. Prevalence of `-h` is not the severity question, and the triggered outcome is conventional help rather than loss of essential use. Origin EXPOSED is consistent with writer behaviour that predates the delta's closed exception list.

This check does not convert F-8 into REQUIRED_REPAIR. If a later adjudication treated the closed-list reading as clause (b), that would be a changed material conclusion and would need rechecking. On the evidence reopened here, the draft disposition is consistent with the adverse-consequence rule.

### F-9 — leftover rejected-`inv` sentence

HOLDS as CONFIRMED FOLLOW_UP LOW. README line 62 still says a rejected call does not share the successful greet's `inv`. Line 76 says a rejected greet writes no receipt and omits `inv`. Front-office `greet --nope` omitted `inv`. A reader of the page as a whole can tell there is no receipt and no `inv`. The leftover sentence is inconsistent, not a current false identity in the identity section. Clause (b) is not established as a page-level wrong action. FOLLOW_UP is the default.

### F-10 — spec 2.2 test does not lock published hashes or a live receipt

HOLDS as CONFIRMED FOLLOW_UP LOW. Test lines 102-108 are four `toContain` checks. Current hashes match. Holmes hash mutation and Moriarty README-oracle mutation left the four substrings in place. Oracle-strength gap, not a present false identity. Adverse-consequence rule is not met. FOLLOW_UP is the default.

### F-11 — PR body overstates the documentation test

HOLDS as CONFIRMED FOLLOW_UP LOW. The snapshotted body says the test requires the example page to state the `inv` derivation and scope. The test requires four substrings. A maintainer can still read the page. Bounded review impairment. FOLLOW_UP is the default.

### F-12 — maintained test does not run `--help` or `-h`

HOLDS as CONFIRMED FOLLOW_UP LOW as a coverage gap. The test runs `greet`, `greet --nope`, and `--schema`. Front-office probes showed `greet --nope --help` and `greet --nope --schema` exit 0. The mechanism sentence says the page "states those discovery exceptions" for `--help` or `-h`; the page states `--help` and `--schema`, not `-h`. That wording slip does not change the coverage finding or its FOLLOW_UP disposition. Proposed erratum CE-1.

### F-13 — Listing 1 checks-run Wasm does not match this unmerged head's pin

HOLDS as CONFIRMED FOLLOW_UP MODERATE for this merge decision. README line 16 tells a consumer to download the checks-run Wasm for the checkout commit. Investigators saved the PR checks module as `f71a4ccea7f717cb7b9f0761bfb44b5b7b02caaac12c43b87c00cde9f0508758` and recorded pack-core refusing the mismatch against pin `80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4`. I reopened origin/main `0507d440` identity: `coreSha256` is `f71a4cce…`. Merge-base and this head still pin `80884d75…`. Packed probes of this head succeeded with a pin-matching module. An unmerged-head consumer following Listing 1 can fail packing; that is a real follow-up. The requested decision is merge into current main, which takes main's pin. Post-merge packing was not executed and remains a coverage limit. Listing 1 text was not changed in this delta. FOLLOW_UP for the merge decision is consistent: the unmerged-head failure is disclosed, and the merge path is the pin change already on main.

### F-14 — copied page relative links do not resolve

HOLDS as CONFIRMED FOLLOW_UP LOW. README lines 16, 37-43 and 66-67 use repository-relative links. Listing 2 copies only `examples/hello/typescript`. From the front-office copied consumer README, those three relative targets do not exist. The derivation and scope text is on the copied page, so spec 2.2 documentation still travels with the copy. FOLLOW_UP is consistent.

## Probe dispositions

### P-1 — Issue 217 packed install, build, run, doctor

HOLDS as PROMOTE. The maintained test already expresses this contract and the saved focused-test runs passed. Node 22 was not re-executed; that limit is recorded. The destination is already maintained, so an unlanded extraction is not required.

### P-2 — example checker and typecheck

HOLDS as PROMOTE. Front-office `bun run check` exited 0 with summary `files:64, examples:181, ok:62, skipped:119, invalid:0, passed:true`. `bun run typecheck` exited 0. Full `bun test` was not run by the front office; that limit is recorded and does not unmake these maintained gates.

### P-3 — discovery versus rejection, including `-h`

HOLDS as MINIMIZE_THEN_PROMOTE, validation PROPOSED. The extracted maintained test is not landed. Behaviour of the named argv was executed in investigative matrices. This proposed graduation does not block READY: the merge decision does not depend on landing that test, and F-8 remains a documentation follow-up.

### P-4 — published `inv` identities

HOLDS as MINIMIZE_THEN_PROMOTE, proposed. Current hashes match. The maintained test does not lock them (F-10). Spec 2.2 documentation was checked by source and execution, not by the weak test.

### P-5 — SDL and JSON Schema agreement

HOLDS as MINIMIZE_THEN_PROMOTE, proposed. Current agreement was inspected. The maintained test does not lock constraints (F-2). Issue 217 does not require that lock.

### P-6 — Moriarty faulty SDL v1

HOLDS as ARCHIVE. The first oracle treated SchemaRef fields as HelloGreeting fields. Corrected agreement JSON excludes those envelope fields. A faulty probe cannot establish a product regression. E-1 records the correction.

### P-7 — Listing 1 pin identity

HOLDS as ARCHIVE. The download and pack-core mismatch are examination evidence for F-13 on this unmerged head. They are not a maintained example test. Post-merge packing remains unexecuted.

### P-8 — packed install listing replay

HOLDS as ARCHIVE. Isolated front-office and blind-pass packed installs are the identity witnesses used here. Moriarty listing isolation was faulty (E-2). The maintained test remains P-1.

## Errata

### E-1 — Moriarty first SDL oracle

HOLDS. Original testimony is preserved. Corrected agreement JSON supports current HelloGreeting agreement. F-2 remains an oracle-strength follow-up.

### E-2 — Moriarty listing probe inherited login HOME and XDG

HOLDS. The listing run is not an isolated-history witness. Packed identity claims rest on isolated probes and the maintained test.

### E-3 — front-office CLI matrix shell failed on zsh `status`

HOLDS. The later Python matrix is the CLI witness. Failed setup is not a product result. I reopened `run-cases.py` outputs, including `greet --nope` exit 3 and `greet --nope -h` exit 0.

## Decision

### DEC-READY — draft decision READY

HOLDS. Exact draft decision: READY.

Precedence: no disqualifier; no decision-critical unresolved acceptance obligation within the examined scope; no REQUIRED_REPAIR. Open findings are FOLLOW_UP and none is CRITICAL or HIGH. Optional follow-ups below HIGH do not prevent scoped READY. Path to READY is empty, which matches that state. Coverage limits stay visible. The decision is qualified to the recorded artifacts, environment, and DELTA_ANCESTOR scope.

Issue 217 acceptance holds on the reopened test, packed-install, and doctor evidence. Spec 2.2 and 3.2 duties named in the acceptance criteria hold. F-8 remains a confirmed documentation follow-up, not a required repair, under the adverse-consequence rule as applied above.

## Per-ID results

| ID | Result |
| --- | --- |
| OBL-1 | HOLDS |
| OBL-2 | HOLDS |
| OBL-3 | HOLDS |
| OBL-4 | HOLDS |
| OBL-5 | HOLDS |
| OBL-6 | HOLDS |
| OBL-7 | HOLDS |
| OBL-8 | HOLDS |
| OBL-9 | HOLDS |
| OBL-10 | HOLDS |
| OBL-11 | HOLDS |
| REA-1 | HOLDS |
| REA-2 | HOLDS |
| REA-3 | HOLDS |
| REA-4 | HOLDS |
| REA-5 | HOLDS |
| REA-6 | HOLDS |
| REA-7 | HOLDS |
| R-NONE | HOLDS |
| F-1 | HOLDS |
| F-2 | HOLDS |
| F-3 | HOLDS |
| F-4 | HOLDS |
| F-5 | HOLDS |
| F-6 | HOLDS |
| F-7 | HOLDS |
| F-8 | HOLDS |
| F-9 | HOLDS |
| F-10 | HOLDS |
| F-11 | HOLDS |
| F-12 | HOLDS |
| F-13 | HOLDS |
| F-14 | HOLDS |
| P-1 | HOLDS |
| P-2 | HOLDS |
| P-3 | HOLDS |
| P-4 | HOLDS |
| P-5 | HOLDS |
| P-6 | HOLDS |
| P-7 | HOLDS |
| P-8 | HOLDS |
| E-1 | HOLDS |
| E-2 | HOLDS |
| E-3 | HOLDS |
| DEC-READY | HOLDS |

_Table 3. Per-ID check results. No ID is FAILS or UNRESOLVED._

## Incomplete checks and remaining limits

I did not re-execute the focused test, checker, typecheck, pack, or CLI. Those remain REPORTED from saved artifacts, with my SOURCE inspection of those artifacts, hashes, and the packed tree. Full local `bun test`, Node 22 packed-writer execution, and post-merge packing of the merge tree were not executed in this check. CI on the sealed head remains REPORTED from the snapshot. DELTA_ANCESTOR did not fully re-audit unchanged files outside the delta and its contracts. Finite argv cases do not prove every later invocation.

None of those limits is a missing decision-critical check for the recorded acceptance criteria. P-3, P-4 and P-5 remain proposed and unvalidated as maintained tests; they do not block this decision.

## Proposed errata

Original testimony stays unchanged. These are proposed corrections for the front office.

### CE-1 — F-12 mechanism wording

- Original: "The maintained example test does not run `--help` or `-h`, although the page now states those discovery exceptions."
- Correction: the page states `--help` and `--schema`, not `-h`. The test runs neither `--help` nor `-h`.
- Reason: the current mechanism attributes a `-h` documentation statement to a page that does not name `-h`.
- Evidence: README line 62; test lines 245-284; token search found no flag `-h` on the example page.
- Affected decisions: none. F-12 remains CONFIRMED FOLLOW_UP LOW.

### CE-2 — coverage-matrix status enum

- Original: Repository conventions status `EXERCISED in part`.
- Correction: use `EXERCISED` with the named limit that full `bun test` was not run, or `NOT_EXERCISED` for the full suite as a separate coverage line.
- Reason: records name EXERCISED, NOT_EXERCISED, or INAPPLICABLE.
- Evidence: `CASE_FILE.md` coverage matrix.
- Affected decisions: none. The full-suite limit is already visible.

### CE-3 — F-1 packed-install locator

- Original source string: `front/probes/cli packed install: symlink false, realpath outside the scratch repo`.
- Correction: cite the saved packed tree or a saved install-facts artifact. This check inspected `front/probes/cli/work-20261219T0905/tool/node_modules/parley-vous` and found a non-symlink realpath outside `front/scratch`.
- Reason: the draft locator is informal.
- Affected decisions: none. The packed-install fact holds.

## New claims in repairs

None. The draft names no required repair and no replacement wording.

## Recommendation

Issue as drafted.

The front office issues the Agency decision. I do not.

## Limits of this check

This check is valid only for the sealed head, the draft papers identified above, and the artifacts I reopened. A later edit to the draft, the candidate, or a material conclusion needs rechecking. Two readers of one saved artifact remain one source. Investigator executions remain REPORTED even where I inspected their output.
