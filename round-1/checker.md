# Decision check — case pr-658-b241259a

**Role:** decision checker  
**Timestamp:** 2026-12-19T07:16:00Z  
**Actual reviewer basis:** FRESH_AGENT  
**Prior exposure:** none beyond this assignment  
**Author overlap:** none. I did not author pull request 658 and I did not perform Holmes, Watson, or Moriarty.  
**Plain voice:** yes  
**Sampling:** not assigned. No seed, eligible-ID list, or selected IDs.

## What I read and ran

Read: checker packet; shared rules, records, and stateful-code-review reference; `case.json`; `papers/CASE_FILE.md`, `ERRATA.md`, `FINDINGS_PROVISIONAL.md`; Holmes, Watson first, Watson repairs, and Moriarty testimony; underlying files under `$TMPDIR/…`; sealed worktree `$TMPDIR/…`.

Independently executed, after inspecting the scripts:

- worktree identity, clean status, 12-file diff, empty protocol-path diff
- SHA-256 of the three runner schemas
- `bun test scripts/runner-schemas.test.ts` in `$TMPDIR/…` (11 pass, exit 0)
- `bun run check` (passed true, exit 0)
- `bun run typecheck` (exit 0)
- bounded Ajv and `checkRecord` probe `scratch/checker/f1-f6-probe.ts` (exit 0)
- GitHub API reopen of pull request 658, issue 628, Actions run 50454683572, and the `checks` job log saved as `scratch/checker/ci-checks-job.log`

Not executed by this checker: local full `bun test`; `cargo`; WASM boundary suites. I inspected the saved local full-`bun test` failure logs. I did not edit the worktree, `~/git/parley-vous`, `case.json`, or the prepared papers.

Worktree after scoped reruns: HEAD `b241259a2dcdb696a19b5408030efa4694fc69d8`, branch `feat/628-runner-tool-record-schemas`, status clean.

## Exact draft decision

READY for head `b241259a2dcdb696a19b5408030efa4694fc69d8` within examined scope.

## Recommendation

Issue as drafted.

No checked ID FAILS. No checked ID is UNRESOLVED. Remaining coverage limits stay visible and are not decision-critical for this scoped READY.

## Decision-critical coverage: local full `bun test`

Recorded acceptance requires `bun test` to pass.

Local full `bun test` in this worktree is not a green witness. Saved logs show 1045 pass, 11 skip, 1067 fail, 2 errors, exit 1. Failures include `CoreIdentityError: The bundled module is missing or unreadable` and cargo compile failures in packed-package tests (`cfg-if`, `equivalent`, and related crates). That is an environment limit of the unprepared worktree, not a runner-schema regression: the scoped runner suite still passed inside those logs.

I reopened GitHub Actions run 50454683572. `head_sha` is `b241259a2dcdb696a19b5408030efa4694fc69d8`, event `pull_request`, conclusion `success`. The `checks` job log records checkout of merge commit `83df4a32` of that head into base `5fb06102`, then `bun test` after staging the verified core: 2112 pass, 11 skip, 0 fail, 2123 tests across 62 files. The same job then ran `bun run check` (`"passed":true`) and `bun run typecheck`. The runner-schema suite inside that CI `bun test` passed all 11 tests, including named positive and negative fixtures.

C-5 is SUPPORTED on a REPORTED basis after that reopen. Records allow REPORTED evidence. The local failure is a visible coverage limit. It is not decision-critical for the recorded `bun test` criterion, because the merge-gate execution at the sealed head was reopened and passed. READY may stand with that limit named. A missing local EXECUTED full suite would be decision-critical only if the CI witness were absent, mismatched, or failed.

## Checked IDs and results

### Decision obligations

| ID | Result | Evidence |
| --- | --- | --- |
| AC-1 compile and pin | HOLDS | Checker EXECUTED runner suite 11/11. Schema `$id` values pin `parley_runner.{started,artifact,completed}/1.0.0`. Test compiles strict 2020-12 and asserts `_schema` const pins. |
| AC-2 positive fixtures | HOLDS | Fixture names present: started; artifact retained, truncated-with-gap, discarded, disabled, unavailable; completed exit 0, exit 3, fatal signal, handled interrupt. Suite positive loops passed locally and in the reopened CI log. |
| AC-3 named negatives | HOLDS | `completed-launch-failure-kind-claiming-exit-code` and related launch negatives; `artifact-omitted-bytes-missing-loss-reasons`; `artifact-retained-missing-sha256`. Suite negative loops passed. |
| AC-4 protocol diff empty; `bun test`, `check`, `typecheck` | HOLDS with named limit | `git diff` of `schemas/`, `spec/parley-vous.graphql`, `generated/` versus base is 0 bytes. Checker EXECUTED `check` and `typecheck` green. `bun test` HOLD rests on reopened CI, not local full suite. |
| AC-5 ADR 0012 / RFC 0002 isolation | HOLDS | 17 `schemas/*.schema.json` files; manifest `schemas` has 17 keys; no `parley_runner` under `schemas/` or `generated/manifest.json`. Isolation test passed. ADR 0012: keep the 17 draft protocol schemas unchanged. |
| AC-6 RFC 0002 §7 fields and §5 counters, ranges, gaps, loss reasons, digest-when-retained | HOLDS as Phase 0 schema delivery | Schemas encode the named fields and the structural constraints the fixtures require: loss reasons when `omitted_bytes >= 1`, digest and artifact object only when retained, gap requires two ranges. Positive fixtures are internally consistent on §5 arithmetic. RFC 0002 §7: initial field contracts remain subject to fixture validation. README Table 1 labels the contracts draft. Arithmetic identities are not JSON-Schema-enforced (F-1); that gap does not violate the named #628 fixtures or a documented claim of schema enforcement. |
| No demonstrated disqualifier | HOLDS | No open CRITICAL or HIGH finding. Protocol catalog unchanged. Named acceptance fixtures hold. |
| No REQUIRED_REPAIR | HOLDS | Confirmed from evidence, not testimony: no finding currently recorded as REQUIRED_REPAIR. F-1 and F-6 fail the adverse-consequence rule for REQUIRED_REPAIR, as recorded. F-3, F-4, F-5 are INFORMATIONAL and cannot be REQUIRED_REPAIR. F-2 is WITHDRAWN. |
| No unresolved material question that withholds READY | HOLDS | Local full `bun test` is resolved by reopened CI. F-2 drain oracle is resolved by RFC §4 text. F-1 mechanism is confirmed and dispositioned FOLLOW_UP. |
| Path to READY empty | HOLDS | No open CRITICAL/HIGH, REQUIRED_REPAIR, or INVESTIGATE obligation. |
| Severity precedence | HOLDS | Open findings are MODERATE F-1, LOW F-6, INFORMATIONAL F-3/F-4/F-5. None is CRITICAL or HIGH. |

### Material reassurances

| ID | Result | Evidence |
| --- | --- | --- |
| C-1 protocol catalog empty diff | HOLDS | Checker `git diff` 0 bytes versus `5fb0610292e3b1df5b6cf64ea7dcb258432e4891`. |
| C-2 schemas compile and pin id/version | HOLDS | Checker EXECUTED suite; SOURCE of the three schema files; hashes match Moriarty manifest: artifact `87b6860c…`, completed `def8a5ca…`, started `c3930695…`. |
| C-3 named fixtures behave as #628 requires | HOLDS | SOURCE of fixture names; checker and CI EXECUTED/REPORTED suite passes. |
| C-4 `bun run check` and `bun run typecheck` pass | HOLDS | Checker EXECUTED both exit 0 at the sealed head. CI `checks` job also ran both. |
| C-5 full `bun test` passes | HOLDS as REPORTED, with limit | Reopened CI: 0 fail at sealed head. Local full suite failed for missing bundled Wasm/cargo. Limit remains in the draft. |
| C-6 schema rejects every §5 identity violation | HOLDS as REFUTED | Checker probe: Ajv and `checkRecord` accept bytes, sum, range-span, and gap mismatches. Matches the draft assessment. |
| Executive: empty protocol diff; named #628 held; §5 arithmetic FOLLOW_UP | HOLDS | Same evidence as C-1, C-3, F-1. |
| RUL-1 F-1 FOLLOW_UP | HOLDS | See F-1. |
| RUL-2 F-2 WITHDRAWN | HOLDS | RFC 0002 §4 line 112 bounds post-exit pipe drain independently of an observed interrupt. Completed schema `observed:false` branch constrains `forwarded`, `escalated`, `grace_expired`, `child_handled`, and `signals_received`, not `drain_truncated`. Checker probe `CK-F2-drain` accepted `observed:false` with `drain_truncated:true`. |
| RUL-3 bun test gate | HOLDS | See coverage section above. |
| RUL-4 READY | HOLDS | No precedence blocker. GitHub `reviewDecision` remains `CHANGES_REQUESTED` from coderabbitai on `a4de36720f487d5a64c8e7122a4bf9e4cce35c4d`. This examination does not dismiss that review. Merge remains the code owner's act. |
| README isolation and draft Table 1 | HOLDS | SOURCE `docs/topics/runner-schemas/README.md` lines 1–20. `docs/README.md` links the topic. |
| Pull request body digest | HOLDS | API body SHA-256 `ae58c4aef88d05a6099b6a6ba2f0423dabf62bb9091bf325bdf86c769d5d76ec` matches `notes.body_sha256` and `evidence/front/identity.json`. |

### Findings and adverse-consequence rule

No REQUIRED_REPAIR finding is recorded. I confirmed that from the schemas, fixtures, issue acceptance, RFC text, and executed probes.

| ID | Result | Evidence |
| --- | --- | --- |
| F-1 CONFIRMED MODERATE FOLLOW_UP | HOLDS | Artifact schema has independent integer counters and no cross-field sums. Checker probes CK-F1-bytes, CK-F1-sum, CK-F1-ranges, CK-F1-gap: Ajv true and `checkRecord` ok. Positive fixtures remain internally consistent. Adverse-consequence rule: named #628 acceptance does not require schema rejection of those identities; issue negative for omitted bytes is loss reasons, which the schema does enforce; docs do not claim sum enforcement; RFC §7 defers field contracts to fixture validation; `WRITER_KEYWORDS` has no integer addition and forbids `pattern`. Impact is latent until a writer exists. FOLLOW_UP is the default for a CONFIRMED finding that fails REQUIRED_REPAIR. Not ACCEPTED, which is also allowed. Does not prevent READY. |
| F-2 WITHDRAWN ACCEPTED | HOLDS | See RUL-2. Withdrawn findings retain no active obligation. |
| F-3 INFORMATIONAL ACCEPTED | HOLDS | `check.ts` stubs Parley-vous formats as always true. Format-only negatives set `check_core: false`. Checker CK-F3-format: Ajv rejected invalid sha256; `checkRecord` accepted it. Maintained suite uses real §4.7 checkers. INFORMATIONAL cannot be REQUIRED_REPAIR. |
| F-4 INFORMATIONAL ACCEPTED | HOLDS | Topic README documents shapes and omits filesystem placement and `seq` allocation. RFC §6 owns placement. Phase 1 is out of scope. |
| F-5 INFORMATIONAL ACCEPTED | HOLDS | Reopened PR body still leaves RED, GREEN, flake, footprint, and Baker Street boxes unchecked. Process metadata, visible to merge reviewers. |
| F-6 CONFIRMED LOW FOLLOW_UP | HOLDS | Checker probes CK-F6-range-order, CK-F6-inherit-always, CK-F6-inherit-retained, CK-F6-head-oid all accepted by Ajv and `checkRecord`. Spec §4.7 has no hex format; writer subset forbids `pattern`; `head_oid` is minLength 40 maxLength 64. Named #628 acceptance does not require rejection of those combinations. FOLLOW_UP HOLDS under the adverse-consequence rule. |

Holmes probe files `probe-counter-arithmetic.txt` and `probe-artifact-bytes-mismatch.txt` are thin: they lack command, cwd, and inputs. I did not treat them as sufficient EXECUTED evidence. F-1 HOLDS on Moriarty results, front `contract-probes.json`, sanitized-sum stdout, and the checker replay.

Moriarty `checkrecord_on_violations.ts` cites `violation_records.json`, which is absent from the case tree. The stdout still records `checkRecord` acceptance of bytes and gap mismatches. I re-ran `checkRecord` myself.

### Required repairs and new claims in proposed wording

There are no REQUIRED_REPAIR items. Follow-up repairs R-1, R-2, and R-3 remain PROPOSED and are not merge obligations.

| ID | Result | New factual claims checked |
| --- | --- | --- |
| R-1 DOC FOLLOW_UP | HOLDS | Claim that §5 arithmetic is semantic and not JSON-Schema-enforced is supported by F-1 probes and by `WRITER_KEYWORDS`. Does not invent a current schema guarantee. |
| R-2 TEST FOLLOW_UP | HOLDS | Claim that a semantic oracle can sit beside Ajv is a proposed test, not a delivered check. Validation PROPOSED. |
| R-3 CODE FOLLOW_UP | HOLDS | Optional later tightening after oracle review. Does not claim current schemas reject F-6 combinations. |

Watson recall W-R-1 through W-R-7 are testimony, not the draft repair list. The draft kept R-1/R-2/R-3 as FOLLOW_UP. That is consistent with no REQUIRED_REPAIR.

### Probe dispositions

| ID | Result | Evidence |
| --- | --- | --- |
| P-1 MINIMIZE_THEN_PROMOTE PROPOSED | HOLDS | Valid oracle for `artifact.bytes` versus `retained_bytes`. Schema cannot express the equality. Promotion unvalidated; not required for this decision. |
| P-2 MINIMIZE_THEN_PROMOTE PROPOSED | HOLDS | Gap count mismatch accepted. Promotion PROPOSED. |
| P-3 MINIMIZE_THEN_PROMOTE PROPOSED | HOLDS | Range-span mismatch accepted. Promotion PROPOSED. |
| P-4 MINIMIZE_THEN_PROMOTE PROPOSED | HOLDS | Sanitized-sum hole with `omitted_bytes` 0 accepted. Moriarty M-A-3 and checker CK-F1-sum. |
| P-5 ARCHIVE | HOLDS | `arith-sanitized-not-sum` rejection was missing `loss_reasons` while `omitted_bytes` was 5. Faulty oracle. E-4. |
| P-6 ARCHIVE | HOLDS | Drain-truncation oracle over-constrained RFC §4. Faulty probe. |
| P-7 ARCHIVE | HOLDS | FO-P-2 used a small retained fixture with `omitted_bytes=1` and no gap. RFC §5 gap rule is about truncation over the 16 MiB budget; policy or incomplete omission need not carry a truncation gap. Archive of a disputed oracle is sound. |
| P-8 MINIMIZE_THEN_PROMOTE PROPOSED | HOLDS | `start > end` accepted. Optional later promotion. |
| P-9 RETAIN_IN_SPECIALIZED_SUITE PROPOSED | HOLDS | Inherit-mode coupling is runtime behaviour; Phase 1 out of scope. |
| P-10 RETAIN_IN_SPECIALIZED_SUITE PROPOSED | HOLDS | No §4.7 hex format; `pattern` forbidden. |
| P-11 ARCHIVE | HOLDS | `scratch/moriarty/adversarial_probe.mjs` is a setup script; failed import recorded; superseded by `.ts`. |
| P-12 ARCHIVE | HOLDS | Local full `bun test` is an environment-blocked witness, not a product regression probe. |
| P-13 ARCHIVE | HOLDS | Held edges matched expectation: launch fields rejected, `raw_bytes` rejected, `seq` 0 rejected, discarded digest rejected. Investigative only. |
| P-14 PROMOTE VALIDATED | HOLDS | Already the maintained suite. Checker EXECUTED 11 pass. Negative fixtures fail the intended #628 defects. VALIDATED here means the existing suite detects those named defects, not that arithmetic probes have been graduated. |

Unvalidated optional promotions do not block this decision.

### Coverage matrix

| Row | Result | Evidence |
| --- | --- | --- |
| Polling or retry loops INAPPLICABLE | HOLDS | 12-file schema and fixture diff; no runtime loop. |
| Saved positive evidence INAPPLICABLE | HOLDS | No persistence or refusal lifecycle in the diff. |
| Identity, switch, or readiness INAPPLICABLE | HOLDS | No switch or readiness state machine in the diff. |
| CLI and recovery commands INAPPLICABLE | HOLDS | No CLI wiring in the diff. |
| Repository conventions EXERCISED | HOLDS with limit | Scoped suite, `check`, and `typecheck` EXECUTED. GitHub checks REPORTED and reopened. Local full `bun test` not a green witness. Limit visible in the draft. |

### Errata already recorded

| ID | Result | Evidence |
| --- | --- | --- |
| E-1 Holmes year 2025 | HOLDS | HOLMES.md timestamp `2025-12-18T23:07:00-08:00`. PR commits are 2026-12-19Z. Clerical year error; no decision effect. |
| E-2 Moriarty year 2025 | HOLDS | MORIARTY.md timestamp `2025-12-18 America/Los_Angeles`. Same clerical error. |
| E-3 F-2 withdrawal | HOLDS | See RUL-2. |
| E-4 faulty sanitized-sum probe | HOLDS | Results JSON shows missing `loss_reasons`. Valid sum hole established separately. |

### Decision against criteria, precedence, coverage, and remaining obligations

Draft READY HOLDS.

- Recorded acceptance holds within examined scope, with the `bun test` limit named.
- No open CRITICAL or HIGH finding.
- No REQUIRED_REPAIR.
- FOLLOW_UP F-1 and F-6 do not withhold READY.
- Path to READY is empty, which is correct for READY.
- Batched follow-ups F-1 and F-6 are derived because `followups` is empty.
- Coverage matrix has no material NOT_EXERCISED row.
- Remaining obligations: optional follow-up documentation and tests; GitHub CodeRabbit `CHANGES_REQUESTED` on the earlier commit; merge authorization; local full `bun test` not EXECUTED green.

## Incomplete checks and decision relevance

| Check | Status | Decision relevance |
| --- | --- | --- |
| Local full `bun test` | Failed in saved logs; checker did not re-run it | Not decision-critical. Reopened CI `bun test` at the sealed head passed. Limit stays visible. |
| Local `cargo` and WASM boundary suites | Not re-run locally | Not decision-critical for this schema change. Cargo job SUCCESS was reopened on the PR rollup. Root CI `bun test` skipped WASM suites when `PARLEY_VOUS_WASM_MODULE` was unset; that is repository CI split, not a runner-schema failure. |
| Rust core evaluation of runner schemas | Not separately executed | TypeScript `checkRecord` was exercised. Issue #628 validation is the strict Ajv suite. Not decision-critical. |
| Phase 1 runner runtime | Out of scope | Not part of the requested decision. |
| Mutation calibration of P-1..P-4 and P-8 | NOT_ATTEMPTED | Optional promotions remain PROPOSED. Does not block READY. |

## Proposed errata

Propose only. Original testimony and papers were not edited.

### Proposed E-5 — Findings reckoning counts withdrawn F-2 as MODERATE

- **Original assertion:** CASE_FILE Findings reckoning lists `MODERATE: 2`.
- **Correction:** Two findings are recorded at MODERATE severity, but F-2 is WITHDRAWN. One MODERATE finding remains open: F-1.
- **Reason:** Counts include every recorded finding by severity, including withdrawn ones. A reader can mistake that for two open MODERATE defects.
- **Evidence:** `case.json` findings F-1 CONFIRMED and F-2 WITHDRAWN; CASE_FILE reckoning.
- **Affected decisions:** None. READY does not depend on the count line.

### Proposed E-6 — Holmes arithmetic probe artifacts lack execution identity

- **Original assertion:** H-A-5 cites `probe-counter-arithmetic.txt` and `probe-artifact-bytes-mismatch.txt` as EXECUTED evidence.
- **Correction:** Those files record outcomes only. They do not record command, working directory, inputs, or oracle. F-1 remains CONFIRMED on later probes and this checker's replay.
- **Reason:** Executed probes must identify command and related fields.
- **Evidence:** the two Holmes probe files; `scratch/checker/f1-f6-probe.json`.
- **Affected decisions:** None.

### Proposed E-7 — Moriarty `checkRecord` helper cites a missing artifact

- **Original assertion:** `checkrecord_on_violations.ts` loads `violation_records.json`.
- **Correction:** That file is not in the case tree. `checkrecord_violations.stdout.txt` still reports `checkRecord` acceptance. This checker independently confirmed `checkRecord` accepts the F-1 mismatches.
- **Reason:** A cited execution input is missing.
- **Evidence:** glob of `$TMPDIR/…` found no `violation_records.json`; checker probe results.
- **Affected decisions:** None. F-1 does not depend on the missing file.

### Proposed E-8 — C-5 basis should stay visibly REPORTED

- **Original assertion:** C-5 SUPPORTED, basis REPORTED, with a local-fail limit.
- **Correction:** Keep that basis. After reopen, C-5 remains SUPPORTED as REPORTED, not as a local EXECUTED full-suite pass. Do not relabel it EXECUTED.
- **Reason:** Checker and investigators did not obtain a local green full `bun test`.
- **Evidence:** local failure logs; reopened CI job log.
- **Affected decisions:** None if the draft limit remains.

## Limits of this check

This check covers the sealed head and the recorded acceptance criteria. It is not merge authorization, not a dismissal of the outstanding CodeRabbit review, and not a claim that the draft schemas enforce every RFC 0002 semantic identity. Positive fixtures at this head are internally consistent. No writer ships in this change.
