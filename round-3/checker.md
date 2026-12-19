# DECISION_CHECK — bs-2026-12-18-pr-658-r1

This record checks the draft Agency papers. It does not issue the Agency decision.

## Header

| Field | Value |
| --- | --- |
| Case | `bs-2026-12-18-pr-658-r1` |
| Role / phase | Decision checker |
| Timestamp | 2026-12-18T23:36:09-08:00 |
| Actual reviewer basis | FRESH_AGENT |
| Prior exposure | None to this case, the sealed head, or the investigator papers before this assignment. Transcript search was used only to test prior exposure. After checking the draft, `prior/` was read as series context only. Prior READY is not treated as binding. |
| Author overlap | Pull-request commits are authored by `flyingrobots`. This checker did not author the candidate. |
| Write directory | `$TMPDIR/…` |
| Subject | `$TMPDIR/…` at `b241259a2dcdb696a19b5408030efa4694fc69d8`, tree `94c85b259184b4bcf025c5fe39bafa2f367aba6d` |
| Draft papers | `papers/CASE_FILE.md` SHA-256 `a05737c9df65b0c30da52791b1f91148ad5dba2cccaacbac21b7d44403819a92`; `papers/ERRATA.md` `cff04f772959f75877b70c37a6e62dfedc38c53e2956aad3731146195e2a4658`; `papers/FINDINGS_PROVISIONAL.md` `7b6bf2e64d9fcfa898eba71012b84bf13ff5cca301db18d3648152b2445a3b73`; `case.json` SHA-256 `b6b1db39e67fa9f0ff553edbae356546f336cf49f7bd92d52a2565b768ca652c` |
| Exact draft decision | READY |
| Recommendation | revise and recheck |
| Sampling | Cross-examination was not assigned. Sampled eligible IDs, seed, algorithm, and selected IDs: N/A. |
| Voice | Plain |

## What was read

- Packet `$TMPDIR/…`, including shared rules, records, checker role, and case header.
- `~/.cursor/skills/baker-street/roles/checker.md`. The packet already included that role brief.
- Draft papers and `case.json`.
- Original testimony: `holmes/HOLMES.md` SHA-256 `1131e3ae35ade819d0e1eb5acc1a625ad78a509f307df82fb1b18e64d69679a7`; `watson/WATSON_FIRST.md` `d85c91baba491a0151c513d49bec0e09a0d7e9e9aead15faf4a77de2384174ea`; `watson/WATSON_REPAIRS.md` `686ec59f555ba217b554226af13479d1cbdd170464a0c9925d4c37fe666876fa`; `moriarty/MORIARTY.md` `e336688037ee68f4256fbe7c1283311b311b69c5a63bf5c8dc60a89f91c2952f`.
- Underlying evidence under `holmes/evidence`, `moriarty/evidence`, `evidence/front-office`, and `scratch/front-office`.
- Sealed worktree source: runner schemas, fixtures, `scripts/runner-schemas.test.ts`, runner note, RFC 0002, ADR 0012, spec §4.5 and §4.7, `check.ts` format stubs, core `WRITER_KEYWORDS`.
- After the draft check: `prior/case.md` SHA-256 `425f2f8eff1ede55e4fabec5d55705485b0bbd1d3c64f6333944dc96634c98d7`, as series context only.

RFC 0002 SHA-256 matched the seal: `f2c8d289a64dd359a5a957e3b8ac90fa95c422afc4978bf72b1297f0e75f2503`. Schema and note hashes matched Holmes and Watson manifests.

## What was run

All subject commands used cwd `$TMPDIR/…` unless noted. Isolation: no container sandbox. Network: GitHub read with the login-home prefix. The sealed worktree, `feat/628-runner-tool-record-schemas`, and `~/git/parley-vous` were not mutated. Unbounded installs were not run. Local repository-wide `bun test` was not re-run.

| ID | Command | Exit | Artifact |
| --- | --- | --- | --- |
| C-A-1 | `git rev-parse HEAD`, `HEAD^{tree}`, `status --porcelain -uall`, protocol `git diff` | 0; HEAD and tree match seal; porcelain empty; protocol diff empty | identity recorded in this paper |
| C-A-2 | `bun test scripts/runner-schemas.test.ts` | 0; 11 pass, 0 fail, 186 expects | `checker/runner-schemas-test.stderr` SHA-256 `6c46906002aeba841d5b2b7ded9ecebf92dce80982a1e4d8f0f6395d4705fc23` |
| C-A-3 | `bun $TMPDIR/…` | 0 | `checker/probe-truncated-without-gap.stdout.json` SHA-256 `0d3c7a47349458cebc31746f57698e33d08a3bab443ffc08b0a44ed1d335bea2` |
| C-A-4 | `bun run check` | 0; summary `passed: true` | `checker/bun-run-check.stdout` SHA-256 `b2fa7dd5913be92ec44af34db89d53cdb58f0157db64621343596696cfd8e39f` |
| C-A-5 | `bun run typecheck` | 0 | `checker/bun-run-typecheck.meta.txt` |
| C-A-6 | `gh pr view` / API body / `gh issue view 628` | 0 | `checker/pr-status.json` SHA-256 `220ee81bb5fcfe15c0fd1844279ae512604e0669ef03ba76bc51f09942841f26` |

After C-A-2 through C-A-5, HEAD remained `b241259a2dcdb696a19b5408030efa4694fc69d8` and porcelain remained empty. `packages/parley-vous/core/` contained `identity.json` and no `parley-vous.wasm`.

CI job log inspection is REPORTED: run `50454683572`, job `checks` `155684111325`, checkout of merge `83df4a32` of head `b241259a` into base `5fb06102`; staged verified core; `bun test` 2112 pass, 11 skip, 0 fail; runner-schema suite 11 pass; `bun run check` `passed: true`; typecheck step present. Source inspection of that log is not a local re-run.

GitHub at check time, REPORTED: PR `#658` state `MERGED` at `2026-12-19T07:30:06Z`, merge commit `99e487a4dffcf09b131b2913b1f80733475bde09`; head still `b241259a2dcdb696a19b5408030efa4694fc69d8`; `reviewDecision` empty; CodeRabbit review `DISMISSED` at `2026-12-19T06:20:05Z` on commit `a4de3672`; issue `#628` `CLOSED`. API body SHA-256 `ae58c4aef88d05a6099b6a6ba2f0423dabf62bb9091bf325bdf86c769d5d76ec`, 1553 bytes, matching the seal. Holmes 1554-byte digest `85006f59...` is the same body plus a trailing newline.

## Checked IDs

Mandatory: F-1, F-2, F-3, F-4, F-5, F-6; RUL-1, RUL-2, RUL-3, RUL-4; P-1 through P-20; E-1, E-2, E-3; material reassurances MR-1 through MR-6; acceptance obligations AC-1 through AC-12; Watson required-repair proposals W-R-1, W-R-2, W-R-3; coverage matrix CM-1 through CM-5; draft decision DEC-1.

## Per-ID results

### Findings and required-repair rule

**F-1 — HOLDS** as CONFIRMED MODERATE FOLLOW_UP. The gap-presence hole and the other §5 identity holes are established. The draft records no REQUIRED_REPAIR. From evidence, F-1 does not meet the adverse-consequence rule for REQUIRED_REPAIR.

Evidence of the hole: `repo:runner/schemas/parley_runner.artifact.schema.json#L201-L277@b241259a2dcdb696a19b5408030efa4694fc69d8` requires `artifact` and `retained_ranges` when retained, requires `loss_reasons` when `omitted_bytes >= 1`, and applies gap rules only when `gap` is present. RFC 0002 §5 says store the gap in metadata and that even a one-byte excess creates a gap (`docs/rfc/0002-instrumented-command-runner.md` lines 122–134). Independent probe C-A-3: `truncated-without-gap` Ajv true and `checkRecord` true; control with gap also true; `complete-sanitized-mismatch` true; `exact-16mib-with-spurious-gap` true. Front-office, Holmes, and Moriarty artifacts agree.

Adverse-consequence check, from source and execution rather than testimony:

- (a) Named issue `#628` Acceptance requires compile/pin, named positives including truncated-with-gap, named negatives for launch-failure exit claims, omitted loss reasons, and missing retained digest, empty protocol diff, and `bun test && bun run check && bun run typecheck`. Those named fixtures exist and C-A-2 passed. The Acceptance list does not name rejection of truncated retention without `gap`. Scope asks for exact field contracts from RFC 0002 §5 and §7, including gap metadata. The schema types a `gap` object. RFC 0002 §7 says the initial field contracts remain subject to fixture validation. Issue Risks allow later draft refinement. Packet acceptance repeats the field-contract list and the sanitized equality. Arithmetic equalities cannot be honest constraints in the core writer subset (`WRITER_KEYWORDS` has `if`/`then` and lacks `contains`, `pattern`, `$ref`, `$defs`). Gap presence is expressible, but named Acceptance does not require that rejection. The recorded merge bar that the suite encodes is met.
- (b) Named audiences are reviewers, later `#629`/`#630` implementers, and later record consumers. Table 1 marks the contracts draft until Phase 0 compatibility fixtures. The runner note states current schema rules accurately, including “any `gap` requires two `retained_ranges`”, and links RFC 0002. A later reader who also reads the RFC can see the gap-storage duty. The wrong action of treating schema validity as complete RFC custody is possible. The delivered note does not tell those audiences that schema validity is full RFC custody. Present-day CLI operators have nothing to change.
- (c) Severity is MODERATE. No writer ships in this change. Positive fixtures at this head are internally consistent. Protocol schemas are untouched. MODERATE schema tightness is not automatic integrity, compatibility, or essential-use loss.

Watson recall proposed REQUIRED_REPAIR for W-R-1, W-R-2, and W-R-3. Those proposals do not prevail for this scoped decision. W-R-1’s retained-plus-omitted predicate can catch retained omissions that are not truncation gaps; Watson recorded that limit. A blanket gap rule is not required to make this decision READY.

Draft F-1 impact names Phase 0 implementers and later consumers who would accept a contradictory record if they treat schema validity as RFC custody. That conditional wording is narrower than an established wrong-action consequence. It does not convert F-1 into REQUIRED_REPAIR.

**F-2 — HOLDS** as CONFIRMED MODERATE FOLLOW_UP. C-A-3: `handled-interrupt-as-signal-death` Ajv true; control handled SIGINT with exit 0 true. Completed schema `interruption` does not relate `child_handled` to `termination.kind`. Runner note lines 151–152 already distinguish a forwarded interrupt from observed termination. Not a named `#628` negative. A blanket handled-implies-exit repair would be wrong. Adverse-consequence rule is not met for REQUIRED_REPAIR: docs disclose the distinction; named Acceptance holds; MODERATE tightness is not automatic integrity loss.

**F-3 — HOLDS** as CONFIRMED LOW FOLLOW_UP. `packages/parley-vous/src/write/check.ts` lines 33–35 stub Parley-vous formats as always true. Suite negatives with format failures set `check_core: false` (`scripts/runner-schemas.test.ts` lines 330–345). C-A-3: `started-relative-cwd` Ajv false, `checkRecord` true. Named issue format negatives fail under the Ajv oracle the suite uses. Origin EXPOSED. Not REQUIRED_REPAIR for this schema PR.

**F-4 — HOLDS** as CONFIRMED LOW FOLLOW_UP. `started.git.head_oid` is length-bounded 40 to 64 and not hex-constrained. C-A-3: 40 ASCII `x` characters Ajv true and `checkRecord` true. RFC 0002 names no hex format. Spec §4.7 has no Git OID format. Writer subset forbids `pattern`. Not in the named Acceptance list.

**F-5 — HOLDS** as CONFIRMED INFORMATIONAL ACCEPTED. Current API body still leaves RED, GREEN, calibration/flake, Footprint, and Baker Street unchecked. INFORMATIONAL findings cannot be REQUIRED_REPAIR. Historical RED/GREEN remain unrePLAYED; that limit stays visible.

**F-6 — HOLDS** as WITHDRAWN. Local full-suite failure in Holmes and Moriarty logs is missing bundled Wasm / identity pin, not a runner-schema RED. This checker observed `parley-vous.wasm` absent. CI at the sealed head is REPORTED 2112 pass, 0 fail, including the runner-schema suite. Local coverage limit remains visible.

No open CRITICAL or HIGH finding. No CONFIRMED finding meets REQUIRED_REPAIR.

### Rulings

**RUL-1 — HOLDS.** F-1 FOLLOW_UP, schema hole CONFIRMED, Watson required-repair proposal not required for this scoped decision, adverse-consequence rule not met. Supported by C-A-3, schema bytes, issue Acceptance, RFC §§5 and 7, and the runner note.

**RUL-2 — HOLDS.** F-2 FOLLOW_UP. Contradictory handled-and-signal-death shape accepted. Named Acceptance does not require its rejection. Docs already state the distinction. Blanket repair rejected.

**RUL-3 — HOLDS.** Issue `bun test` is SUPPORTED as REPORTED CI at the sealed head, with a visible local coverage limit. Scoped suite, check, and typecheck were independently EXECUTED green in this check. Local full `bun test` is not a green witness.

**RUL-4 — FAILS.** The READY product conclusion is separable from two process sentences that are now false. GitHub does not show `CHANGES_REQUESTED` from CodeRabbit. The CodeRabbit review on `a4de3672` is `DISMISSED`. The pull request is `MERGED`. “Merge remains the code owner’s act” is stale as a present-tense GitHub fact. The sealed head is unchanged, so the product examination can remain about `b241259a`. The ruling text must be revised and rechecked before issue. Prior public Review 1 READY is series history only.

### Material reassurances

**MR-1 protocol catalog diff empty — HOLDS.** Independent `git diff 5fb06102...HEAD -- schemas/ spec/parley-vous.graphql generated/` printed nothing. `generated/manifest.json` has no `parley_runner`. `CHANGELOG.md` has no `parley_runner`.

**MR-2 three 1.0.0 drafts under `runner/schemas/` — HOLDS.** Files exist; `$id` and `_schema.version` pin `1.0.0`; `_schema.additionalProperties` is false on all three.

**MR-3 suite 11 pass — HOLDS.** C-A-2 independently EXECUTED 11 pass, 0 fail.

**MR-4 check and typecheck pass — HOLDS.** C-A-4 and C-A-5 independently EXECUTED exit 0.

**MR-5 CI bun test 2112 pass 0 fail — HOLDS** as REPORTED inspection of the saved job log at the sealed head. Not a local re-run.

**MR-6 named positives and negatives — HOLDS.** Fixture names cover started; artifact retained, truncated-with-gap as retained plus gap, discarded, disabled, unavailable; completed exit 0, exit 3, fatal signal, handled interrupt; edges for exact 16 MiB zero gap, 16 MiB+1 with 1-byte gap, non-UTF-8 redacted argument, omitted Git probes; known failure modes for missing digest, absolute or `..` path, child exit on launch failure, unknown link relation. C-A-2 passed those tables.

### Acceptance obligations

**AC-1 Outcome schemas and fixtures — HOLDS.**
**AC-2 runner-owned paths — HOLDS.**
**AC-3 field contracts follow RFC 0002 §5/§7 and ADR 0012 — HOLDS** for field presence, named fixtures, isolation, and draft status. Schema non-enforcement of every §5 identity remains F-1 FOLLOW_UP.
**AC-4 compile and pin — HOLDS** under C-A-2.
**AC-5 named positives — HOLDS.**
**AC-6 named negatives — HOLDS** under the Ajv suite.
**AC-7 test-plan edges — HOLDS** as positive fixtures. Schema permission of a spurious gap at exact 16 MiB is F-1/P-3 FOLLOW_UP, not a failed named edge.
**AC-8 known failure modes — HOLDS** under Ajv.
**AC-9 protocol diff empty and bun test / check / typecheck — HOLDS.** Protocol diff empty. Check and typecheck EXECUTED. `bun test` SUPPORTED as REPORTED CI, with local Wasm coverage limit visible.
**AC-10 RFC 0002 launch failure, raw bytes, unknown counts, sanitized equality, interrupt distinction — HOLDS** for named schema rejections and field presence. Sanitized equality and some interrupt coherence remain unenforced by schema; F-1 and F-2 FOLLOW_UP. RFC §7 leaves initial field contracts subject to fixture validation.
**AC-11 spec §4.5 openness, §4.7 named formats, writer subset — HOLDS.** Only `_schema` is closed. Formats used are the §4.7 names. No `pattern`, `$ref`, or `$defs` in the three schemas.
**AC-12 concise runner note; no protocol changelog — HOLDS.** `docs/topics/runner-schemas/README.md` exists and is indexed from `docs/README.md`. Changelog unchanged.

Holmes H-C-4 left full RFC field-contract enforcement UNRESOLVED for the front office. The draft adjudicated that as F-1 FOLLOW_UP. That adjudication HOLDS for this decision.

### Required repairs and proposed wording

The draft records no REQUIRED_REPAIR and no adopted replacement text. New factual claims in required repairs: none.

Watson W-R-1, W-R-2, W-R-3 were checked as proposed required repairs and do not meet the rule for this decision. Their proposed wording was not adopted. Follow-up notes in the draft remain PROPOSED: document schema limits; add gap-presence negatives if a precise predicate is chosen; add a non-schema custody oracle; document `checkRecord` format limits; optional same-signal handled/death constraint. Those proposals invent no merge guarantee.

### Probe dispositions

**P-1 PROMOTE — HOLDS.** Maintained suite; C-A-2 11 pass. Does not cover F-1/F-2 holes; validation text says so.

**P-2 MINIMIZE_THEN_PROMOTE — HOLDS.** Hole confirmed by C-A-3. Oracle is RFC gap storage. Validation PROPOSED; maintained fixture absent. Optional relative to READY because F-1 is FOLLOW_UP and below HIGH.

**P-3 MINIMIZE_THEN_PROMOTE — HOLDS** as a proposed follow-up destination. C-A-3 confirmed exact 16 MiB with a spurious gap still validates. The issue edge requires a valid exact-16-MiB zero-gap positive, which exists as `artifact-retained-exact-16mib-zero-gap`. The rationale sentence “Issue edge requires zero gap” is true of that positive. Rejection of a spurious gap is extra tightness, not a named issue negative. Destination remains PROPOSED and does not block READY.

**P-4 RETAIN_IN_SPECIALIZED_SUITE — HOLDS.** Sanitized equality is a real RFC rule and is not JSON Schema addition. PROPOSED.

**P-5 RETAIN_IN_SPECIALIZED_SUITE — HOLDS.** Field-to-field equality. PROPOSED.

**P-6 RETAIN_IN_SPECIALIZED_SUITE — HOLDS.** Cross-object equality. PROPOSED.

**P-7 RETAIN_IN_SPECIALIZED_SUITE — HOLDS.** Range order, overlap, and length are custody rules. PROPOSED.

**P-8 PROMOTE — HOLDS.** Named path/digest negatives already live in the Ajv suite. C-A-3 confirmed Ajv rejects relative cwd while `checkRecord` accepts it. Do not promote `checkRecord` as the format oracle.

**P-9 MINIMIZE_THEN_PROMOTE — HOLDS.** Contradictory shape confirmed. Predicate must not ban handled-then-later-signal-death. PROPOSED FOLLOW_UP.

**P-10 RETAIN_IN_SPECIALIZED_SUITE — HOLDS.** LOW, no named format. PROPOSED.

**P-11 ARCHIVE — HOLDS.** Faulty short `head_oid` probe.

**P-12 ARCHIVE — HOLDS.** Faulty unobserved drain input still had `child_handled: true`.

**P-13 ARCHIVE — HOLDS.** RFC does not clearly make drain truncation interrupt-only.

**P-14 ARCHIVE — HOLDS.** A real child may exit 127. Named launch-marker negatives already fail.

**P-15 ARCHIVE — HOLDS.** Extra unnamed fields must validate under §4.5. Named `sidecar`/`raw_bytes` already fail.

**P-16 ARCHIVE — HOLDS.** Local full-suite RED is setup.

**P-17 ARCHIVE — HOLDS.** REPORTED CI transcript. Inspection of a transcript is not local execution.

**P-18 ARCHIVE — HOLDS.** Typecheck setup failure, later corrected.

**P-19 ARCHIVE — HOLDS.** Gap with omitted `omitted_bytes` is not a confirmed unknown-count defect.

**P-20 PROMOTE — HOLDS.** Check, typecheck, and isolation independently re-executed green.

Proposed destinations P-2 through P-7, P-9, and P-10 remain unvalidated maintained tests. They are not decision-critical for READY while the related findings stay FOLLOW_UP below HIGH.

### Coverage matrix

**CM-1 Polling or retry loops — HOLDS** INAPPLICABLE. Schema, fixture, test, and docs change.
**CM-2 Saved positive evidence — HOLDS** INAPPLICABLE.
**CM-3 Identity, switch, or readiness — HOLDS** INAPPLICABLE.
**CM-4 CLI and recovery commands — HOLDS** INAPPLICABLE.
**CM-5 Repository conventions — HOLDS** EXERCISED. Named fixtures and repository gates examined. Full local `bun test` remains a visible coverage limit; CI is REPORTED.

Stateful runtime rows are inapplicable to this diff. No material invariant of polling, saved receipts, or recovery commands is left untested by inspection alone.

### Errata

**E-1 — HOLDS.** Sealed body digest matches the current API body. Holmes 1554-byte digest is the newline export artifact.

**E-2 — HOLDS.** Prior case `pr-658-b241259a` reviewed the same head. This round is a FULL reassessment. Prior READY is not binding. This round’s F-1 includes gap presence; prior F-1 mechanism omitted that slice and recorded omitted-without-gap as a disputed oracle.

**E-3 — HOLDS** as a disclosed separation limit. Incomplete Moriarty probe inspection before freeze is recorded. Probe results used here were reopened from saved artifacts and independently re-executed for the truncated-without-gap hole.

### Decision

**DEC-1 draft READY — FAILS** as issued text, because RUL-4 contains false current GitHub-state claims. The product READY conclusion otherwise matches the recorded acceptance criteria, evidence, precedence, coverage, empty path to READY, and remaining FOLLOW_UP obligations F-1 through F-4.

No demonstrated disqualifier. No REQUIRED_REPAIR. No unresolved decision-critical product question remains after the F-1 adjudication. Open findings are MODERATE or LOW FOLLOW_UP, INFORMATIONAL ACCEPTED, or WITHDRAWN. Batched follow-ups below HIGH do not withhold READY. Local full `bun test` setup failure is a coverage limit, not a product disqualifier. CI `checks` success is REPORTED and visible.

READY cannot be issued from this draft until RUL-4 is revised and the changed decision text is rechecked.

## New claims in repairs

None adopted. Draft required-repair set is empty.

## Incomplete checks and decision relevance

- Local repository-wide `bun test` was not re-run by this checker. Holmes and Moriarty logs plus absent Wasm establish setup failure. Decision relevance: coverage limit; issue gate rests on REPORTED CI plus independently EXECUTED scoped suite, check, and typecheck.
- Core Rust evaluation of the three runner schemas was not executed in this case. Decision relevance: not required to judge named Ajv fixtures; format duty for a validating reader remains F-3 FOLLOW_UP.
- Historical RED/GREEN, calibration, and 10× flake loops were not replayed. Decision relevance: F-5 INFORMATIONAL; author claims remain REPORTED.
- Mutation calibration of proposed fixtures was not run. Decision relevance: proposed destinations stay PROPOSED and do not block READY.
- Live GitHub state changed after the draft: PR merged; CodeRabbit review dismissed. Decision relevance: RUL-4 text must be revised. Product bytes at the sealed head did not change.

## Proposed errata

Original testimony stays unchanged. Suggested append-only errata for the front office:

**E-C-1.** Original assertion: RUL-4, “GitHub still shows CHANGES_REQUESTED from CodeRabbit on earlier commit a4de3672. This review does not dismiss that review. Merge remains the code owner’s act.” Correction: at checker retrieval, PR `#658` is MERGED at `2026-12-19T07:30:06Z` with merge commit `99e487a4dffcf09b131b2913b1f80733475bde09`; head remains `b241259a2dcdb696a19b5408030efa4694fc69d8`; `reviewDecision` is empty; CodeRabbit’s review on `a4de3672` is DISMISSED as of `2026-12-19T06:20:05Z`. This examination still does not merge, dismiss reviews, or authorize publication. Affected decisions: RUL-4 process sentences; product READY remains a separate question after revision.

**E-C-2.** Original assertion: Holmes handling event that `reviewDecision` is `CHANGES_REQUESTED`. Correction: that GitHub review state is stale relative to the dismissed CodeRabbit review and the later merge. Head identity was never in doubt.

**E-C-3.** Optional clarification, not a finding change: F-1 impact should keep the conditional audience wording from being read as an established wrong-action consequence, because the draft holds that the adverse-consequence rule is not met.

## Recommendation

Revise and recheck.

Revise RUL-4 and any CASE_FILE sentence that still reports current GitHub `CHANGES_REQUESTED` or an unmerged pull request. Keep the sealed-head product examination. Recheck the revised decision text. Do not treat prior Review 1 READY as binding. Do not issue READY from the current draft while RUL-4 remains false.

FAILS: RUL-4, DEC-1.
UNRESOLVED: none.
HOLDS: every other checked ID listed above.

This check is valid only for the recorded artifacts, environment, and examined scope.
