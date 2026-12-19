# Decision check — pr-658-r2

Recommendation: issue as drafted. Draft decision READY holds for head `b241259a2dcdb696a19b5408030efa4694fc69d8`. No checked ID is FAILS or UNRESOLVED.

## Reviewer basis

| Field | Value |
| --- | --- |
| Actual reviewer basis | FRESH_AGENT |
| Prior exposure | None. I did not author pull request 658. I did not perform Holmes, Watson, or Moriarty for this round. I did not read `$TMPDIR/…`. This check is the first time I examined this case. |
| Author overlap | NONE. I did not write the subject change. The GitHub filing account `flyingrobots` is the pull-request author; that overlap is recorded in the case header and does not apply to this checker. |
| Sampling | Not assigned. `--cross-examine` was not commissioned. |
| Write location | `round-2/evidence/checker/` only. Subject worktree left unread-write; `git status --porcelain` remained empty after probes. |

_Table 1. Checker identity and limits. Freshness is claimed from this assignment, not from the role name._

I used the sealed worktree `$TMPDIR/…` read-only. Probes ran as the local host process with no sandbox beyond process isolation. Network was used for `gh` reads. I did not commit, push, merge, or dismiss reviews.

## What I read and ran

Read: checker packet and role/reference files named in the assignment; `case.json`; `papers/CASE_FILE.md`; `papers/ERRATA.md`; `papers/FINDINGS_PROVISIONAL.md`; `HOLMES.md`; `WATSON_FIRST.md`; `WATSON_REPAIRS.md`; `MORIARTY.md`; front-office seal, issue, PR body, reviews, review comments, comments, checks, and after-freeze state; sealed copies of schemas, fixtures, runner-schemas test, RFC 0002, ADR 0012, and the topic README; Moriarty counterexample outputs and probe errata; Holmes worktree `bun test` log; front-office packed-clone, verify-head, and extra-schema-gaps artifacts; existing checker probe script.

Source inspection of the sealed head confirmed: `HEAD` is `b241259a2dcdb696a19b5408030efa4694fc69d8`; porcelain empty; 13 changed paths, none under `schemas/`, `spec/parley-vous.graphql`, or `generated/`; 17 protocol `*.schema.json` files; RFC SHA-256 `f2c8d289a64dd359a5a957e3b8ac90fa95c422afc4978bf72b1297f0e75f2503`; sealed schema and test hashes match `seal.json`; PR body SHA-256 `ae58c4aef88d05a6099b6a6ba2f0423dabf62bb9091bf325bdf86c769d5d76ec`.

Ran, after inspecting `evidence/checker/recheck-schemas.mjs` (reads the worktree, writes only stdout):

| Probe | Cwd | Result |
| --- | --- | --- |
| `bun evidence/checker/recheck-schemas.mjs` | `$TMPDIR/…` | exit 0. Arithmetic and shape gaps validated. Unobserved `signals_received` failed. Unobserved `drain_truncated` validated. Forwarded-true failed. CodeRabbit source claims held. Manifest keys 17, no `parley_runner`. |
| `bun test scripts/runner-schemas.test.ts` | `$TMPDIR/…` | exit 0. 11 pass, 0 fail, 186 expects. |
| `bun run check` | `$TMPDIR/…` | exit 0. `passed: true`, 0 invalid. |
| `bun run typecheck` | `$TMPDIR/…` | exit 0. |

_Table 2. Checker probes rerun at 2026-12-19T07:35:54Z. Worktree remained at the sealed head._

Inspected, not rerun by this checker: front-office packed clone `bun test` (`evidence/front-office/probes/clone-bun-test-packed.stdout.txt` and `.stderr.txt`: clone HEAD `b241259a`, WASM digest `80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4` matching `identity.json`, 2112 pass, 11 skip, 0 fail, EXIT 0); GitHub `statusCheckRollup` at the same head, all required checks SUCCESS; `gh pr view 658` MERGED at 2026-12-19T07:30:06Z as `99e487a4dffcf09b131b2913b1f80733475bde09`, CodeRabbit review 6422022650 now DISMISSED.

## Exact draft decision

READY for head `b241259a2dcdb696a19b5408030efa4694fc69d8` within examined scope. No open CRITICAL or HIGH finding. No REQUIRED_REPAIR. Path to READY empty. Batched follow-ups F-1, F-6, F-7, F-8, F-9, F-10.

## Recommendation

Issue as drafted.

READY holds. Named issue 628 acceptance, ADR 0012 isolation, RFC 0002 draft-contract scope, CodeRabbit closure at this head, and Baker Street READY rules are supported by reopened evidence. Optional follow-ups below HIGH do not withhold READY.

## Checked IDs

Decision obligations: issue 628 named acceptance; ADR 0012 seventeen protocol schemas unchanged; RFC 0002 §§4–7 field contracts at draft scope; repository gates `bun test`, `bun run check`, `bun run typecheck`; CodeRabbit three findings closed at `b241259a`; later merge does not change the examined head; coverage matrix; path to READY; remaining obligations.

Findings: F-1 through F-12.

Rulings: RUL-1, RUL-2, RUL-3.

Errata: E-1, E-2, E-3.

Probes: P-1 through P-10.

Coverage rows: polling/retry; saved positive evidence; identity/switch/readiness; CLI/recovery; repository conventions.

Material reassurances: schemas compile and pin `_schema`; named fixtures hold; protocol diff empty; CodeRabbit closed; packed clone and CI support full `bun test`; draft Table 1; later merge is a GitHub fact.

Required repairs: none claimed. I confirmed that absence against the adverse-consequence rule, including F-1 FOLLOW_UP rather than REQUIRED_REPAIR.

## Per-ID results

### F-1

HOLDS. Status CONFIRMED, severity MODERATE, disposition FOLLOW_UP.

Mechanism is confirmed. Checker probe `recheck-schemas.stdout.txt` shows strict Ajv accepts `sanitized-sum-omitted-zero`, `artifact-bytes-mismatch`, `gap-vs-counts-mismatch`, and `rfc-20mib-wrong-ranges`. Schema source `repo:runner/schemas/parley_runner.artifact.schema.json@b241259a2dcdb696a19b5408030efa4694fc69d8` has the four counters, ranges, gap, and `artifact.bytes`, and has no arithmetic identities. RFC 0002 §5 states `sanitized_bytes = retained_bytes + omitted_bytes` for a fully processed stream and the 20 MiB range example. Shipped positive fixtures remain internally consistent, including `artifact-truncated-20mib-with-gap`.

FOLLOW_UP meets the adverse-consequence rule. Named issue 628 acceptance requires compile, `_schema` pins, named positive and negative fixtures, empty protocol diff, and the three repository gates. It does not name arithmetic rejection. JSON Schema 2020-12 cannot express integer addition. The writer subset forbids `pattern`. RFC 0002 §7 says the initial field contracts remain subject to fixture validation. README Table 1 states the field contracts remain draft until Phase 0. No writer ships in this change. The README does not claim that Ajv closes §5 sums. Watson W-R-1 documentation is useful and is not a required repair for this scoped merge decision: (a) is not met by named acceptance or a documented Ajv-sum claim; (b) no current writer audience can take a wrong operational action from a shipped runner; (c) essential intended use of this schema task is the named fixtures and isolation, which hold. MODERATE is justified as meaningful bounded impairment if a later consumer treated schema validity as full §5 accounting. That consequence remains latent.

### F-2

HOLDS. Status WITHDRAWN, disposition ACCEPTED.

RFC 0002 §4 line 112 bounds post-exit pipe drain independently of an observed interrupt: “Bound the grace period and post-exit pipe drain, including when a descendant holds an open descriptor.” Checker probe `unobserved-drain-truncated` validates. Withdrawal is the correct ruling. Watson W-R-3 would forbid a permitted combination.

### F-3

HOLDS. CONFIRMED INFORMATIONAL ACCEPTED.

RFC 0002 §4: “A numeric code alone cannot distinguish a child exit of 127 from a missing executable.” Checker probe `exit-127-normal-shape` validates. Named negatives forbid `launch_failed`, `launch_error`, `stage: launch`, and `kind: launch_failed` on completed records. No identified adverse consequence for this schema task.

### F-4

HOLDS. CONFIRMED INFORMATIONAL ACCEPTED.

Spec §4.5: schemas are open except `_schema`. Checker probe `payload-base64-open` validates. Named keys `raw_bytes`, `sidecar`, and `storage: protocol_sidecar` are forbidden and covered by negatives. Positive `started-open-world-extra-field` discloses the open-world rule.

### F-5

HOLDS. CONFIRMED INFORMATIONAL ACCEPTED.

`packages/parley-vous/src/write/check.ts` treats Parley-vous formats as always true. Format-only negatives set `check_core: false` (`started-relative-cwd`, `started-bad-project-key-sha256`, `artifact-retained-invalid-sha256`, path negatives). The runner suite Ajv path registers real §4.7 checkers and the suite passed 11 tests. Issue 628 validation uses that Ajv path.

### F-6

HOLDS. CONFIRMED LOW FOLLOW_UP.

Checker probe accepts inverted retained range, inherit mode with capture always, retained artifact under inherit, and a 40-character non-hex `git.head_oid`. `head_oid` is `minLength` 40 / `maxLength` 64 with no hex format; spec §4.7 has no hex format and the writer subset forbids `pattern`. Named acceptance does not require those negatives. Latent until a writer exists.

### F-7

HOLDS. CONFIRMED INFORMATIONAL FOLLOW_UP.

Sealed PR body leaves RED, GREEN, calibration, footprint, and Baker Street boxes unchecked. Author comments record RED, GREEN, and the `b241259a` fixes. Process metadata. The impact sentence that a maintainer reading only the body may understate delivered verification does not identify a product defect or a merge-blocking wrong action: comments and CI are on the same pull request. INFORMATIONAL is acceptable; FOLLOW_UP is acceptable. See proposed errata CE-E-1 for tighter wording.

### F-8

HOLDS. CONFIRMED LOW FOLLOW_UP.

Topic README documents shapes and `bun test scripts/runner-schemas.test.ts`. It does not document JSONL fields `name`, `oracle`, `record`, and optional `check_core`. Fixture authors can copy existing rows. Named fixtures already exist. Documentation gap for later authors, not named acceptance.

### F-9

HOLDS. CONFIRMED INFORMATIONAL FOLLOW_UP.

Topic README verification names only the runner suite command. Issue 628 names `bun test && bun run check && bun run typecheck`. Root `bun test` includes `scripts/runner-schemas.test.ts`. No identified product defect.

### F-10

HOLDS. CONFIRMED INFORMATIONAL FOLLOW_UP.

Completed README section names `correlations` and the completed example omits the field. Schema lines 114–151 define it. Positive fixture `completed-with-sourced-correlations` exists. Consumers can read the schema.

### F-11

HOLDS. CONFIRMED INFORMATIONAL ACCEPTED.

Holmes worktree full `bun test` ended 1045 pass / 1067 fail / exit 1. Unpackaged clone log shows the same counts. Packed clone at the same head, WASM digest matching `identity.json`, ended 2112 pass / 11 skip / 0 fail. GitHub checks at this head succeeded, including `checks` and `cargo`. The worktree failure is a missing-core environment limit, not a product regression. Issue 628 `bun test` acceptance is supported by the packed clone witness and CI.

### F-12

HOLDS. CONFIRMED INFORMATIONAL ACCEPTED.

Inquiry-time `pr-reviews.json` records CodeRabbit 6422022650 `CHANGES_REQUESTED` on `a4de3672`. Current `gh pr view` records that review DISMISSED, pull request MERGED, head still `b241259a`. This examination did not dismiss the review. Product closure of the three findings is RUL-1, not the later GitHub dismissal.

### F-1 adverse-consequence confirmation

HOLDS. FOLLOW_UP rather than REQUIRED_REPAIR is the correct disposition under the adverse-consequence rule, for the reasons under F-1 and RUL-2.

### RUL-1

HOLDS. The three CodeRabbit findings are closed at `b241259a`.

Finding 1: completed schema `interruption.then.properties.signals_received` is `{ "not": {} }` when `observed` is false. Negative `completed-unobserved-interrupt-with-signals` exists. Checker probe `unobserved-with-signals` fails Ajv. `git diff a4de3672..b241259a` touches the completed schema, `completed.negative.jsonl`, and the test file.

Finding 2: isolation test uses `basename(k).startsWith("parley_runner") || k.includes("parley_runner")`.

Finding 3: fence loop keeps labels, skips `abridged` before parse, parses `illustrative` without schema validation, and uses `line.match(` with no `.exec(`.

### RUL-2

HOLDS. Watson W-R-1 required documentation does not block READY. F-1 is FOLLOW_UP.

### RUL-3

HOLDS. Worktree `git rev-parse HEAD` remains `b241259a2dcdb696a19b5408030efa4694fc69d8`. GitHub merge commit `99e487a4dffcf09b131b2913b1f80733475bde09` is a later fact. The requested decision is about the examined head.

### E-1

HOLDS. First `verify-head.mjs` run resolved `$TMPDIR/…` and exited with ENOENT (`verify-head.stderr.txt`). Corrected rerun at the clone of `b241259a` exited 0. Faulty setup archived.

### E-2

HOLDS. F-2 withdrawal matches RFC 0002 §4 and the unobserved `drain_truncated` probe.

### E-3

HOLDS. Downgrade of W-F-1 from REQUIRED_REPAIR to FOLLOW_UP matches the adverse-consequence rule for this decision.

### Issue 628 named acceptance

HOLDS.

| Obligation | Result | Evidence |
| --- | --- | --- |
| Strict 2020-12 compile and `_schema.id` / `_schema.version` pins | HOLDS | Runner suite compile tests passed; schemas pin `const` id and version `1.0.0`. |
| Named positives | HOLDS | Started Git and non-Git; artifact retained, truncated-with-gap, discarded, disabled, unavailable; completed exit 0, exit 3, fatal signal, handled interrupt. Suite positives passed. |
| Named negatives | HOLDS | Launch failure claiming child exit; omitted bytes without loss reasons; retained artifact missing SHA-256; sidecar/raw bytes; plus test-plan edges. Suite negatives passed. |
| Empty protocol diff | HOLDS | `git diff` of `schemas/`, `spec/parley-vous.graphql`, `generated/` produced no names. 17 protocol schemas remain. |
| `bun test` | HOLDS | Packed clone 2112 pass 0 fail; GitHub `checks` SUCCESS at this head. Local unpackaged worktree run is not the green witness. |
| `bun run check` | HOLDS | Checker rerun exit 0, `passed: true`. |
| `bun run typecheck` | HOLDS | Checker rerun exit 0. |

_Table 3. Named issue 628 acceptance at the sealed head._

ADR 0012 isolation HOLDS: protocol catalog unchanged; runner schemas live under `runner/schemas/`. RFC field presence HOLDS at schema and named-fixture scope. Arithmetic closure is F-1 FOLLOW_UP, not an acceptance failure.

### Required repairs

HOLDS. Case record claims none. No CONFIRMED finding meets (a), (b), or (c) for a merge-blocking repair of this head. No REQUIRED_REPAIR check can fail for a missing repair ID because none is claimed; I confirmed each open finding against the rule.

### P-1

HOLDS. PROMOTE VALIDATED. `scripts/runner-schemas.test.ts` already expresses the issue 628 suite. Checker rerun 11 pass. Oracle follows named acceptance, not an implementation accident.

### P-2

HOLDS. ARCHIVE. Holmes worktree full `bun test` is a weak oracle because the packed core was absent. Not a product regression.

### P-3

HOLDS. MINIMIZE_THEN_PROMOTE PROPOSED. Counterexamples validate today. Promotion waits until a later contract adds arithmetic checks or documents the limit. Optional for this decision.

### P-4

HOLDS. ARCHIVE. Redundant with the maintained suite.

### P-5

HOLDS. ARCHIVE. Investigative confirmation that shipped positives match RFC geometry. Watson suggested MINIMIZE_THEN_PROMOTE if arithmetic rules are added; archival is acceptable while F-1 remains FOLLOW_UP.

### P-6

HOLDS. ARCHIVE. Empty protocol-path diff.

### P-7

HOLDS. ARCHIVE. One-shot gate witness, 2112 pass, 11 skip, 0 fail. Validation EXECUTED by the front office; this checker inspected the log, clone HEAD, and WASM digest.

### P-8

HOLDS. ARCHIVE. Faulty ROOT. Corrected rerun is investigative evidence.

### P-9

HOLDS. MINIMIZE_THEN_PROMOTE PROPOSED. Four combinations validate. Optional later negatives for F-6.

### P-10

HOLDS. ARCHIVE. Moriarty scratch typecheck BLOCKED for missing `@flyingrobots/secret-shapes`. Clone and worktree typecheck later exited 0.

### Coverage matrix

HOLDS.

| Row | Draft | Checker |
| --- | --- | --- |
| Polling / retry loops | INAPPLICABLE | HOLDS. Static schemas, fixtures, and tests only. |
| Saved positive evidence | INAPPLICABLE | HOLDS. No runtime receipt store in this change. |
| Identity / switch / readiness | EXERCISED | HOLDS for this schema task: `_schema` pins, writer-subset compile, protocol isolation, and suite tests. This is not a runtime switch or readiness decision. Proposed errata CE-E-2. |
| CLI / recovery commands | INAPPLICABLE | HOLDS. Phase 1 runner CLI out of scope. |
| Repository conventions | EXERCISED | HOLDS. Packed clone `bun test`, checker `bun run check` and `bun run typecheck`, example-checker labels, runner-schemas suite. CodeRabbit was the native bot reviewer; its three findings are closed at this head. |

_Table 4. Stateful coverage matrix recheck. No material invariant is NOT_EXERCISED._

### Material reassurances

HOLDS. Exact scope is supported: three draft schemas compile and pin `_schema`; named fixtures hold; protocol paths unchanged; CodeRabbit three findings closed at `b241259a`; packed clone and CI support full `bun test`; Table 1 discloses draft status; later merge does not change the examined head. Reassurance that Ajv closes RFC §5 arithmetic is not made, and F-1 remains visible as FOLLOW_UP.

### Decision READY

HOLDS. No unresolved acceptance obligation within examined scope. No open CRITICAL or HIGH finding. No REQUIRED_REPAIR. No INVESTIGATE. Path to READY empty. Batched follow-ups below HIGH do not prevent scoped READY. Coverage limits remain visible: Phase 1 out of scope; schema validation does not close §5 arithmetic; unpackaged worktree full `bun test` is not a green witness.

## New claims in repairs

No repairs were implemented. Required repairs claimed: none.

Watson recall proposed wording, checked as new claims:

| Repair | Claim | Checker |
| --- | --- | --- |
| W-R-1 | README must state Ajv does not close §5 arithmetic, else merge is blocked | The factual gap is real (F-1). The required-for-merge claim fails the adverse-consequence rule. FOLLOW_UP documentation remains optional. |
| W-R-2 | Schema should encode §5 arithmetic | Optional FOLLOW_UP. JSON Schema cannot express addition; a later checker could still add fixture or code assertions. Not required now. |
| W-R-3 | Forbid `drain_truncated` when `observed` is false | Would reject a permitted combination. F-2 withdrawn. |
| W-R-4 through W-R-10 | Hygiene and documentation | FOLLOW_UP or process. Not required for READY. W-R-9 is moot after later dismissal. |

_Table 5. Repair-menu claims checked without implementing them._

## Incomplete checks and decision relevance

| Incomplete check | Decision relevance |
| --- | --- |
| This checker did not rerun full packed `bun test`. | Decision-critical acceptance is still supported: inspected packed-clone log at the same head, WASM digest match, and current GitHub checks SUCCESS. |
| This checker did not rerun GitHub Actions. | CI results are REPORTED/SOURCE from `pr-checks.txt` and current `gh pr view`. |
| Phase 1 runner crate and CLI | Out of scope. |
| Phase 0 writer/reader fixture validation (#629/#630) | RFC §7 and Table 1 leave this later. Not required for issue 628. |
| Mutation calibration of CodeRabbit fixes | Named negatives and source inspection suffice for RUL-1. Optional. |
| Sampling / cross-examine | Not assigned. |
| Prior case `$TMPDIR/…` | Forbidden for this checker. |

_Table 6. Incomplete checks. None is an open decision-critical uncertainty._

## Proposed errata

Do not edit original testimony or `case.json`. Proposed append-only notes:

### CE-E-1 — F-7 impact wording

Original assertion: F-7 impact “A maintainer reading only the body may understate delivered verification.”

Proposed correction: keep CONFIRMED INFORMATIONAL FOLLOW_UP. Record that the unchecked boxes are process metadata; author comments and CI disclose delivered verification on the same pull request; no named audience is shown to take a wrong merge action from the body alone.

Reason: INFORMATIONAL requires no identified adverse consequence. The current impact sentence can be read as a (b) wrong-action chain. Disposition remains FOLLOW_UP either way. READY unaffected.

### CE-E-2 — Identity coverage row

Original assertion: Identity / switch / readiness EXERCISED because of `_schema` pins, writer-subset compile, and protocol isolation.

Proposed correction: those checks were exercised. The stateful row’s runtime owner, callers, and switch/readiness lifecycle are INAPPLICABLE to this schema-only change. Either label is compatible with READY; INAPPLICABLE with that reason is more precise.

### CE-E-3 — `case.json` followups empty

Original: `"followups": []` while CASE_FILE lists F-1, F-6, F-7, F-8, F-9, F-10.

Proposed correction: none required. Records allow an empty list to request derivation. The rendered papers derived the active FOLLOW_UP IDs.

## Limits

Valid only for head `b241259a2dcdb696a19b5408030efa4694fc69d8`, the recorded artifacts, and the examined schema-and-contract scope. Finite probes do not establish universal schema closure. This check does not replace repository merge or publishing authorization. The pull request is already merged; that fact does not change the examined head.
