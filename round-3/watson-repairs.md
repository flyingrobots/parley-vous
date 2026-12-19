# WATSON_REPAIRS — bs-2026-12-18-pr-658-r1

The named fixtures keep their promises. The later reader still needs to know which RFC 0002 rules those schemas refuse, and which they only describe.

## Header

| Field | Value |
| --- | --- |
| Case | `bs-2026-12-18-pr-658-r1` |
| Role / phase | Watson recall |
| Timestamp | 2026-12-18T23:32:00-08:00 |
| Reviewed HEAD | `b241259a2dcdb696a19b5408030efa4694fc69d8` |
| Tree | `94c85b259184b4bcf025c5fe39bafa2f367aba6d` |
| First deposition | `$TMPDIR/…` SHA-256 `d85c91baba491a0151c513d49bec0e09a0d7e9e9aead15faf4a77de2384174ea` (unchanged) |
| Holmes | `$TMPDIR/…` SHA-256 `1131e3ae35ade819d0e1eb5acc1a625ad78a509f307df82fb1b18e64d69679a7` |
| Moriarty | `$TMPDIR/…` SHA-256 `e336688037ee68f4256fbe7c1283311b311b69c5a63bf5c8dc60a89f91c2952f` |
| Provisional findings | `$TMPDIR/…` SHA-256 `e864f982d6be9190506000d81a8aa9779f7caad1571b1d5f9e7c5d7b1056ece6` |
| Plain | `false` |
| Decision | not issued |
| Validation of repairs | all `PROPOSED` |

## Prior exposure

This is recall after my own frozen first deposition. I am the original first-deposition author in this case, not a fresh blind reader.

Read for this phase, without amendment:

- Frozen `WATSON_FIRST.md` (hash matched).
- Holmes and Moriarty testimony, `FINDINGS_PROVISIONAL.md`.
- Underlying evidence under `holmes/evidence`, `moriarty/evidence`, and `evidence/front-office`.
- Sealed worktree `$TMPDIR/…` at `b241259a2dcdb696a19b5408030efa4694fc69d8`; tree `94c85b259184b4bcf025c5fe39bafa2f367aba6d`; `git status --porcelain -uall` empty.
- Watson recall brief, shared rules, records, and the case header in `packets/watson.md`. Packet instruction identities matched.

Not read: sibling packets; `$TMPDIR/…` and any prior public Baker Street case on this pull request. The glob of the case directory listed `prior/` names; those papers were not opened.

Already known from the first deposition and this repository’s working agreement, now checked against later testimony: protocol isolation, draft status, the runner-schema suite’s existence, and TypeScript `checkRecord` format stubs.

This recall ran no new probes. Probe outcomes below are REPORTED from Holmes, Moriarty, and front-office artifacts, plus SOURCE re-reads of the sealed schemas, runner note, RFC 0002, issue #628, and spec §4.5 / §4.7.

## Audience, scope, dependencies, acceptance, limits of this paper

Audience: PR reviewers and maintainers; Phase 0 fixture implementers (#629, #630); later `parley_runner.*` consumers; present-day CLI operators.

Scope: recall repairs and probe destinations for PR #658 at the sealed head. THIS_CHANGE is not authorization to edit. Out of scope: Phase 1 runner implementation, protocol schema changes, posting, and a case decision.

Dependencies: the front office owns global IDs and the decision. W-R-2 depends on W-R-1. W-R-3’s gap sentence depends on W-R-1.

Acceptance of this paper: every required repair names the adverse-consequence branch it meets; every DOC / PR_BODY required repair would name reader and wrong action; every material probe has a destination; unvalidated proposals stay PROPOSED.

Limits: finite REPORTED probes; no core Rust evaluation; no replay of historical RED/GREEN; local repository-wide `bun test` remains a setup failure, with CI success REPORTED.

## Audience check before any “nothing to do”

| Audience | Need to change anything? | Can they tell from the delivered material? |
| --- | --- | --- |
| PR reviewers / maintainers | Yes, if merge is to treat these drafts as the #628 field contracts: truncated retention without `gap` still validates, and the runner note does not say schema validity is RFC 0002 §5 custody. Named #628 fixtures and isolation hold. | Named fixtures, isolation, and draft status: yes. Gap-presence hole and arithmetic non-enforcement: not from the note or the suite alone. PR body checklist remains stale against later comments. |
| Phase 0 fixture implementers (#629, #630) | Yes. They must not treat schema-valid, or TypeScript `checkRecord`-valid, as RFC-complete or format-complete. They need the three `1.0.0` drafts, pinned by commit or digest. | Paths, versions, events, and draft caption: yes. Gap requirement, half-open ranges, sanitized-byte equality, and the `checkRecord` format split: only if they also read RFC 0002, the test flags, and `check.ts`. |
| Later `parley_runner.*` consumers | Later, yes: validate the exact draft pair; do not reconstruct a truncated stream from ranges alone if `gap` can be absent; do not treat `checkRecord` as a §4.7 oracle. | Identity and retained digest rules: yes from the schemas. Gap storage, range convention, and counter identities: RFC 0002, not the concise note. |
| Present-day CLI operator | No. No runner, flag, or protocol receipt change. | Yes. PR exclusions, issue out-of-scope, and ADR 0012 say implementation remains separate. |

No audience is left with “nothing to do” except the present-day operator.

## Adverse-consequence rulings used here

Recall applies the records rule: `REQUIRED_REPAIR` only for a CONFIRMED finding whose impact names (a) a recorded contract or acceptance criterion, (b) a named audience that would take a wrong action, or (c) integrity/compatibility/essential-use loss. INFORMATIONAL findings cannot be required. Style alone is insufficient.

- **F-1** is CONFIRMED, MODERATE. Issue #628 Scope requires “Exact field contracts from RFC 0002 §5 and §7”, listing gap metadata. Packet acceptance repeats that field-contract bar. RFC 0002 §5 says to store the gap in metadata and that even a one-byte excess creates a gap. Issue test-plan edges include exact 16 MiB with zero gap and 16 MiB + 1 byte with a 1-byte gap. Executed probes show a retained truncated record with `omitted_bytes: 1` and `truncated_budget` but no `gap` still validates, and an exact 16 MiB record can still carry a `gap`. A Phase 0 implementer or later consumer who treats schema validity as that field contract would accept a truncated capture whose omitted interval cannot be located. That meets (a) and (b) for the expressible gap-presence rule. Arithmetic equalities are also CONFIRMED accepted; this writer subset cannot state integer addition. The required action for those identities is an honest DOC limit, not a fake schema equality. RFC 0002 §7 leaves initial field contracts subject to fixture validation, and issue Risks allow later draft refinement; those sentences do not make a silent schema hole acceptable when the issue also asks fixtures to validate every required constraint.
- **F-2** is CONFIRMED, MODERATE. Docs already say interruption observations distinguish a forwarded interrupt from observed termination. The schema still accepts `child_handled: true` with `termination.kind: signal`. Not a named #628 negative. A blanket “handled implies exit” would also be wrong: a child can handle one signal and later die by another. Disposition FOLLOW_UP, with a carefully scoped constraint rather than a guessed one.
- **F-3** is CONFIRMED. The maintained Ajv suite rejects the issue’s format negatives. `checkRecord` does not. Spec §4.7 binds a validating reader; #629 is a Rust-core task. Wrong action is possible if a later fixture substitutes TypeScript `checkRecord`. FOLLOW_UP for CODE/TEST. The runner-note remainder is carried in W-R-3 because that DOC is already required for F-1. Do not “repair” `check.ts` in this PR.
- **F-4** is CONFIRMED, LOW. RFC 0002 names no hex format; writer subset forbids `pattern`; spec §4.7 has no Git OID format. FOLLOW_UP.
- **F-5** is CONFIRMED, INFORMATIONAL. Cannot be REQUIRED_REPAIR. Optional PR_BODY follow-up.
- **F-6** is WITHDRAWN as a product finding. No repair. Coverage limit remains: local repository-wide `bun test` failed on missing bundled Wasm; CI `checks` at this head is REPORTED 2112 pass, 0 fail, including the runner-schema suite.

Provisional F-1 disposition was FOLLOW_UP pending recall. After the audience check, the expressible gap-presence hole and the missing “schema validity is not full RFC custody” statement meet the required-repair rule. Arithmetic, interrupt contradiction, format-oracle choice, `head_oid`, and the checklist stay follow-up or accepted process metadata.

## Repair Menu

Ordered by impact and decision necessity, then yield per effort. All validation `PROPOSED`. Scope is not authorization.

### W-R-1 — Require `gap` on retained truncation; forbid a spurious gap when omitted bytes are zero

- Finding IDs: F-1; M-F-1; H-F-1 (gap-presence slice); W-O-5
- Type: CODE
- Concrete edit: In `runner/schemas/parley_runner.artifact.schema.json`, add writer-subset `if`/`then` branches:
  1. When `disposition` is `retained` and `counts.omitted_bytes >= 1`, require `gap`.
  2. When `counts.omitted_bytes` is `0`, forbid `gap`.
  Keep non-retained dispositions forbidding `gap`. Do not require `omitted_bytes` merely because `gap` is present: RFC 0002 says unknown counts stay unknown, and probe `retained-omitted-unknown-with-gap` currently validates. Do not add `pattern`, `$ref`, or `$defs`. Do not attempt integer-addition equalities in JSON Schema.
- Audience: Phase 0 implementers; later record consumers; maintainers holding the #628 field contract
- Rationale: RFC 0002 §5 requires storing the gap; even a one-byte excess creates a gap. Current schema requires `loss_reasons` when `omitted_bytes >= 1`, and applies gap rules only if `gap` is present (`repo:runner/schemas/parley_runner.artifact.schema.json#L236-L277@b241259a2dcdb696a19b5408030efa4694fc69d8`). The retained `then` branch requires `artifact` and `retained_ranges`, not `gap` (`#L201-L218`). Probes `atk-truncated-without-gap`, front-office `truncated-without-gap`, Holmes `artifact-exact-16mib-with-gap-present`, and Moriarty `exact-16mib-with-spurious-gap` validated.
- Effort: small; two `allOf` branches plus fixtures. Assumption: retained-plus-omitted means truncation under RFC 0002 §5. If a retained record can omit bytes for a non-gap reason, narrow branch 1 to `loss_reasons` containing `truncated_budget`.
- Disposition: REQUIRED_REPAIR
- Scope: THIS_CHANGE
- Dependencies: none; draft `1.0.0` may still change in place
- Acceptance check: a retained record with `omitted_bytes: 1`, two ranges, `truncated_budget`, and no `gap` fails Ajv; the existing 16 MiB+1 and 20 MiB positives still pass; discarded/disabled/unavailable still forbid `gap`; exact 16 MiB with `omitted_bytes: 0` and a `gap` fails; a gap with `omitted_bytes` absent still validates unless a later custody rule says otherwise
- Validation: PROPOSED. Oracle: RFC 0002 §5 gap storage and issue #628 zero-gap / one-byte-gap edges, independent of the current schema text.

### W-R-2 — Negative fixtures for missing and spurious gap

- Finding IDs: F-1; M-F-1
- Type: TEST
- Concrete edit: Add `artifact-truncated-missing-gap` (retained, omitted bytes, `truncated_budget`, no `gap`) and `artifact-exact-16mib-spurious-gap` to `runner/fixtures/artifact.negative.jsonl`. Keep `check_core: true` if the new constraints are structural.
- Audience: maintainers; Phase 0 implementers copying the fixture tables
- Rationale: named positives already include gaps; nothing in the suite currently fails a truncated record that omits `gap`, or an exact 16 MiB capture that still carries one. Issue #628 asks fixtures that validate every required constraint, and lists both edges.
- Effort: small
- Disposition: REQUIRED_REPAIR
- Scope: THIS_CHANGE
- Dependencies: W-R-1, or the new negatives will not fail
- Acceptance check: `bun test scripts/runner-schemas.test.ts` fails those negatives under Ajv; existing named fixtures unchanged in verdict
- Validation: PROPOSED. Detection of the current hole is already EXECUTED by Holmes, Moriarty, and front-office probes; the maintained fixture is not yet in the tree. A proposed test destination is not a maintained or validated test.

### W-R-3 — Runner note: what schema validity does and does not mean

- Finding IDs: F-1; F-3; W-O-5; W-O-6; W-O-8
- Type: DOC
- Concrete edit: In `docs/topics/runner-schemas/README.md`, add a short contract-limits paragraph, and after W-R-1 update the artifact bullets so retained truncation requires `gap`, and `omitted_bytes: 0` forbids `gap`. State, without claiming the schema enforces them:
  1. Retained truncation stores `gap`; ranges follow RFC 0002 §5 half-open examples.
  2. When the stream is fully processed, `sanitized_bytes = retained_bytes + omitted_bytes`; `artifact.bytes` describes the retained hashed bytes. These identities are RFC/writer obligations. JSON Schema in this writer subset does not check integer addition, range order, or field-to-field equality. A schema-valid record can still contradict them.
  3. Issue negatives for path and digest formats are decided by the Ajv suite with spec §4.7 checkers, or by the core. TypeScript `checkRecord` currently accepts any string for Parley-vous formats.
  4. These `1.0.0` schemas are drafts. A fixture or reader outside this repository must pin a source commit or schema digest (spec §4.5).
- Audience: #629/#630 implementers; later consumers; reviewers using the concise note as the delivered contract
- Reader and wrong action: a Phase 0 implementer or later consumer who treats schema-valid, or `checkRecord`-valid, artifact/started records as RFC 0002 §5 custody and spec §4.7 format validation. They would accept truncated records without a locatable gap, contradictory counters, and relative/`..` paths or non-hex digests under `checkRecord`.
- Violated / acceptance texts: issue #628 Scope “Exact field contracts from RFC 0002 §5 and §7” including gap metadata; packet acceptance of those field contracts and of `sanitized_bytes = retained_bytes + omitted_bytes` when fully processed; spec §4.7 validating-reader duty; spec §4.5 draft pin; issue #628 docs request for a concise runner reference note that currently states gap rules only when `gap` appears (`repo:docs/topics/runner-schemas/README.md#L95-L102@b241259a2dcdb696a19b5408030efa4694fc69d8`).
- Rationale: RFC and `check.ts` already contain the missing sentences; the audience-facing note does not. After W-R-1 the note must not keep saying only that “any gap requires two ranges.”
- Effort: small
- Disposition: REQUIRED_REPAIR
- Scope: THIS_CHANGE
- Dependencies: W-R-1 for the gap sentence; otherwise the note would describe a constraint the schema still does not enforce
- Acceptance check: the note names the gap requirement, the unenforced arithmetic identities, half-open ranges, the `checkRecord` format limit, and the draft pin. It must not say readers have nothing further to check.
- Validation: PROPOSED. New factual claims in the replacement text must stay inside EXECUTED probe results and SOURCE schema/RFC bytes.

### W-R-4 — Contradictory handled-interrupt versus signal death

- Finding IDs: F-2; M-F-2; H-C-19 limits
- Type: CODE
- Concrete edit: Do not add “`child_handled: true` implies `termination.kind: exit_code`”. That would reject a child that handled SIGINT and later died by SIGKILL. If tightened, reject only a completed record whose `termination.kind` is `signal`, `interruption.child_handled` is `true`, and `termination.signal` is among `signals_received`. Add a matching negative fixture. If that relation is judged too narrow for a draft, leave schema unchanged and record the remainder in W-R-3.
- Audience: later consumers of completed records; #629 writers
- Rationale: RFC 0002 §4 requires distinguishing a forwarded interrupt from the termination actually observed. Probe `atk-handled-interrupt-as-signal-death` / front-office `handled-interrupt-as-signal-death` validated. Docs already state the distinction (`repo:docs/topics/runner-schemas/README.md#L151-L152@b241259a2dcdb696a19b5408030efa4694fc69d8`).
- Effort: small to medium; needs a precise predicate
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none for merge of named #628 fixtures; docs already disclose the intended distinction
- Acceptance check: the contradictory same-signal handled-and-died record fails; `completed-handled-interrupt` (handled SIGINT, exit 0) still passes; handled SIGINT plus later SIGKILL death still passes if that shape is intended
- Validation: PROPOSED. Current probes establish acceptance of the contradictory shape, not the final predicate.

### W-R-5 — Extra-schema custody checks for arithmetic and range order

- Finding IDs: F-1 arithmetic slice; H-F-1; H-C-17
- Type: TEST
- Concrete edit: If Phase 0 wants executable rejection before a writer exists, add non-JSON-Schema assertions in `scripts/runner-schemas.test.ts` or a dedicated custody checker: fully processed `sanitized_bytes = retained_bytes + omitted_bytes`; `artifact.bytes = counts.retained_bytes`; `gap.omitted_bytes = counts.omitted_bytes`; range `start <= end`; non-overlapping head/tail; retained-range lengths summing to `retained_bytes`. Do not pretend these are JSON Schema constraints. Keep them out of protocol `schemas/`.
- Audience: #629/#630; later consumers
- Rationale: Holmes, Moriarty, and front-office probes accepted sanitized mismatch, bytes mismatch, gap/count mismatch, `start > end`, overlapping ranges, and range-length mismatch. Writer-subset JSON Schema cannot express addition. Moriarty recorded these as limits.
- Effort: medium
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: W-R-3 so readers are not told the schema already checks these
- Acceptance check: the listed inconsistent records fail the extra checker; current positive fixtures still pass
- Validation: PROPOSED. Not a maintained test today.

### W-R-6 — `git.head_oid` spelling

- Finding IDs: F-4; H-F-3
- Type: CODE
- Concrete edit: Optional later tightening. Do not add `pattern`. A new spec §4.7 format is out of this PR’s protocol freeze. Until then, document that `head_oid` is length-bounded 40–64, not hex-checked.
- Audience: history consumers of started records
- Rationale: 40 ASCII `x` characters validate. RFC 0002 does not name a format.
- Effort: small for docs; larger if a format is added later
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: any new format requires a spec §4.7 change, excluded here
- Acceptance check: N/A for this merge beyond optional DOC mention in W-R-3 if the note discusses Git probes
- Validation: PROPOSED

### W-R-7 — PR delivery checklist

- Finding IDs: F-5; W-O-4; H-C-24
- Type: PR_BODY
- Concrete edit: If the author wants the body to match the conversation, tick RED, GREEN, calibration/flake, and Footprint, and leave Baker Street for the front office. Do not treat this as a product repair.
- Audience: reviewers who stop at the PR body
- Reader and wrong action: not required. A reviewer who reads only the body may think delivery is unfinished; comments and CI exist. INFORMATIONAL, so REQUIRED_REPAIR is unavailable.
- Rationale: body SHA-256 `ae58c4aef88d05a6099b6a6ba2f0423dabf62bb9091bf325bdf86c769d5d76ec` still has those boxes unchecked; author comments claim the steps except this review. Historical RED/GREEN were not replayed.
- Effort: trivial
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance check: body checklist matches claimed delivery state
- Validation: PROPOSED. Author claims remain REPORTED.

## Batched follow-ups

W-R-4, W-R-5, W-R-6, W-R-7. None is CRITICAL or HIGH. They do not by themselves decide this case.

No CHANGELOG repair: issue #628 requires no protocol changelog entry, and `CHANGELOG.md` is unchanged.

No CI repair for F-6: local full `bun test` failure is setup/Wasm, not a runner-schema RED.

## Probe Triage

Every material probe from Holmes, Moriarty, and the front office is assigned. Check of all four destinations is recorded per row. A proposed destination is not a maintained or validated test. Mutation calibration was not run.

| ID | Originating attempt / artifacts | Intended contract | Disposition | Rationale | Proposed suite / budget | Linked repairs | Validation and remaining work |
| --- | --- | --- | --- | --- | --- | --- | --- |
| W-P-1 | H-A-1 `holmes/evidence/bun-test-runner-schemas.stderr.txt` SHA-256 `73192e9a663022776b573bee9f1a9df0ace0f3c57e1d2e729e481570962ba014`; M-A-2 `moriarty/evidence/gates/runner-schemas-test.stderr.txt` SHA-256 `cc88db4ab7b8212a74f22a991977ee2a4fb44d2a7b27e6db7ded651db73b163c`; front-office `runner-schemas-test-rerun.stderr` SHA-256 `817f0646cdf8036db4c43db58d43f9d327136d6c69e9e4a012a487feb5a2d710` | Issue #628 named fixtures, compile/pin, isolation, doc examples | PROMOTE | Already the maintained suite. 11 pass observed independently. Oracle is Ajv 2020-12 plus registered §4.7 formats, matching the issue’s strict-schema acceptance. | Keep `scripts/runner-schemas.test.ts` | W-R-2 extends it | Suite pass is EXECUTED by others. Does not cover F-1/F-2 holes. |
| W-P-2 | H-A-4 `holmes/evidence/bun-run-check.stdout.txt` SHA-256 `b2fa7dd5913be92ec44af34db89d53cdb58f0157db64621343596696cfd8e39f`; M-A-4 | Repository example checker | PROMOTE | Existing gate. Summary `passed: true`. Runner examples skipped as `tool_owned`; dedicated suite covers them. | Existing `bun run check` | W-R-3 must not claim `bun run check` validates `parley_runner.*` | No new test. |
| W-P-3 | H-A-5; M-A-4 typecheck after setup repair `moriarty/evidence/gates/bun-typecheck.stderr.txt` SHA-256 `01751a2b8d6de0241b4aca91ca3c5f155bb7668b9bfdf7ed7be19800de5a8d04` | `bun run typecheck` | PROMOTE | Existing gate. Moriarty first failure was missing nested `node_modules`, archived as setup. | Existing `bun run typecheck` | none | Setup-fail logs stay archived under W-P-34. |
| W-P-4 | M-A-1 `moriarty/evidence/gates/isolation-diff.stdout.txt` SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`; H-C-10; front-office `protocol-diff.txt` same empty digest | Protocol catalog unchanged | PROMOTE | Suite isolation test plus empty protocol diff. | Existing isolation test; keep git diff as review check | none | Name-only manifest search is weaker than the diff; both held. |
| W-P-5 | M-A-3; Holmes H-A-2 `subset` null and fixture counts; Moriarty `neg-schema-extra`, `pos-open-extra-top-level` | Strict 2020-12, pins, §4.5, writer subset | PROMOTE | Already in the maintained compile/openness tests. | Existing suite | none | Default Ajv would ignore unregistered formats; suite registers them. |
| W-P-6 | M-A-6 named negatives: `neg-started-exit-code`, `neg-unknown-link`, `neg-retained-missing-sha`, `neg-omitted-without-loss`, `neg-launch-kind`, `neg-unobserved-signals`; Holmes named-negative confirmations | Issue known failure modes | PROMOTE | Named negatives already in fixture tables and rejected by Ajv. | Existing negative tables | none | Format cases remain Ajv-only; see W-P-17. |
| W-P-7 | Moriarty `atk-truncated-without-gap`; `moriarty/evidence/probes/probe-runner-schemas.stdout.jsonl` SHA-256 `b1200f8892070796b68d09cb7f8c7aa52d9e660d0f93a23b9c34e9959c894c98`; front-office `truncated-without-gap`; `evidence/front-office/probe-gap-and-interrupt.stdout.json` SHA-256 `b37c46e786854b4434e1ae4bb6b1a157b443152c9246875c6f70901400586a5b` | RFC 0002 §5 store the gap on truncation | MINIMIZE_THEN_PROMOTE | Confirmed hole. Minimal negative: retained + omitted + `truncated_budget` + no `gap`. | `runner/fixtures/artifact.negative.jsonl` | W-R-1, W-R-2 | PROPOSED until the fixture exists and fails for the gap rule, not for setup. |
| W-P-8 | Moriarty `exact-16mib-with-spurious-gap` stdout SHA-256 `2cdbf6765a9512be2d74fb4787c53d905e8a38edf1874d85bab487e4ab813136`; Holmes `artifact-exact-16mib-with-gap-present` stdout SHA-256 `bcbeb91574f79a9ee05a4dbd9593cc225e5c257d4de92e7216efc7adebfe20d4` | Exact 16 MiB capture with zero gap | MINIMIZE_THEN_PROMOTE | Issue edge requires zero gap at exact 16 MiB. Schema currently allows a `gap` object when omitted bytes are 0. | artifact negative table | W-R-1, W-R-2 | PROPOSED |
| W-P-9 | Holmes `artifact-complete-sanitized-mismatch`; follow-up `complete_sanitized_mismatch_on_full_fixture` SHA-256 `5943834d2ddd90133d253dbe96ad1c1b96f4d112a618c6ebbb153de3996d0d7a`; Moriarty `atk-count-equation-broken`; front-office `complete-sanitized-mismatch` SHA-256 `24141229f4f389477d43919436451e934c635c246f80612e7dc73daf3da3139d` | RFC 0002 §5 sanitized equality when fully processed | RETAIN_IN_SPECIALIZED_SUITE | Real contract, not expressible as JSON Schema addition. Belongs in a custody/compatibility checker, not as a fake schema keyword. | Phase 0 writer/reader fixtures or a runner custody suite | W-R-3, W-R-5 | PROPOSED. Do not promote into the JSON Schema negative table as if Ajv could decide addition. |
| W-P-10 | Holmes `artifact-retained-bytes-ne-artifact-bytes`; Moriarty `atk-artifact-bytes-mismatch`; front-office `artifact-bytes-ne-retained` | Hash/bytes describe retained sanitized bytes | RETAIN_IN_SPECIALIZED_SUITE | Same as W-P-9: field-to-field equality. | custody suite | W-R-3, W-R-5 | PROPOSED |
| W-P-11 | Holmes `artifact-gap-omitted-ne-counts-omitted`; Moriarty `gap-omitted-bytes-disagrees-with-counts` | Gap length agrees with omitted count | RETAIN_IN_SPECIALIZED_SUITE | Equality across objects. | custody suite | W-R-5 | PROPOSED |
| W-P-12 | Holmes `artifact-range-start-after-end`, `artifact-overlapping-ranges`; Moriarty `atk-range-sum-mismatch`; front-office `range-start-after-end`, `overlapping-ranges-with-gap` | Head/tail ranges locate the omitted interval | RETAIN_IN_SPECIALIZED_SUITE | Ordering, non-overlap, and range-length vs `retained_bytes` are custody rules; half-open convention is RFC prose. | custody suite; W-R-3 for the convention | W-R-3, W-R-5 | PROPOSED |
| W-P-13 | Holmes `artifact-discarded-wrong-loss-reason`; Moriarty `atk-gap-without-truncated-reason` | Policy discard vs truncation recorded separately | ARCHIVE | Schema requires some closed-vocabulary reason, not a disposition-specific reason. RFC asks to record reasons separately; current closed enum already rejects unknown reasons. Tightening reason-to-disposition is optional later work, not a named #628 negative. | none unless Phase 0 asks | none required | Finite probes; not a merge obligation. |
| W-P-14 | Holmes `artifact-open-field-raw-payload`; Moriarty `atk-raw-payload-open-field`, `atk-sidecar-open-bytes-field`, `pos-open-extra-top-level` | Raw bytes out of protocol sidecars; §4.5 openness | ARCHIVE | Extra unnamed fields must validate. Named `sidecar`/`raw_bytes` already fail. Not a defect. | none | none | Writer discipline remains. |
| W-P-15 | Holmes H-A-2 `started-head-oid-non-hex-40` | Git OID spelling | ARCHIVE | Faulty probe: value shorter than 40, failed `minLength`. Corrected by H-A-3 / Moriarty `atk-nonhex-head-oid`. | none | W-R-6 | Faulty probe cannot establish a product regression. |
| W-P-16 | Holmes follow-up `head_oid_40_nonhex`; Moriarty `atk-nonhex-head-oid` | `head_oid` hex spelling | RETAIN_IN_SPECIALIZED_SUITE | LOW, no named format. Optional later compatibility check if Phase 0 needs hex OIDs. | started fixture or later format work | W-R-6 | PROPOSED; not this merge. |
| W-P-17 | Holmes H-A-2 formatResults: `started-relative-cwd`, `started-bad-project-key-sha256`, `artifact-retained-invalid-sha256`, `artifact-absolute-path`, `artifact-parent-traversal-path`, `artifact-nested-dotdot-path`; M-A-8; Moriarty `neg-relative-cwd`, `neg-dotdot-path`, `neg-absolute-path`, `atk-checkrecord-dotdot-path` | Spec §4.7 formats on runner fields | PROMOTE | Issue path/digest negatives already live in the Ajv suite. The probe’s job is to keep `check_core: false` honest. | Existing format negatives | W-R-3 | Do not promote `checkRecord` success as the format oracle. |
| W-P-18 | Holmes `started-relative-cwd` inside H-A-2; Moriarty `neg-relative-cwd` | cwd absolute path | PROMOTE | Same as W-P-17; already a maintained negative. | started negative table | W-R-3 | none |
| W-P-19 | Holmes `started-path-lookup-without-path` | Observed resolution if available | ARCHIVE | RFC says resolution “if available”. Schema requires only `method`. Not a confirmed contract break. | none | none | Limit, not a finding. |
| W-P-20 | Holmes H-A-2 `completed-unobserved-drain-truncated` | Unobserved interruption vs `drain_truncated` | ARCHIVE | Faulty input: cloned fixture still had `child_handled: true`, so it failed the existing unobserved rule, not `drain_truncated`. | none | none | Corrected by H-A-3. |
| W-P-21 | Holmes follow-up `unobserved_drain_truncated`; Moriarty `atk-unobserved-drain-truncated` | `drain_truncated` when interrupt unobserved | ARCHIVE | RFC does not clearly make drain truncation interrupt-only. Accepted as a limit, not a finding. | none unless RFC is later tightened | none | Keep as coverage note. |
| W-P-22 | Holmes `completed-exit-127-without-launch-markers`; Moriarty `atk-unlabeled-launch-exit-127` M-A-9 | Launch failure vs child 127 | ARCHIVE | A real child may exit 127. Schema cannot see launch stage without a self-declared marker. Named launch-marker negatives already fail. | none | none | Process bug if a writer emits completed after launch failure; not schema-detectable. |
| W-P-23 | Holmes `completed-observed-interrupt-without-signals` | Interruption observations | ARCHIVE | `observed: true` without `signals_received` is currently legal. RFC does not clearly require the list whenever `observed` is true. Not raised as a confirmed finding. | none | none | Optional later tightness. |
| W-P-24 | Moriarty `atk-handled-interrupt-as-signal-death`; front-office `handled-interrupt-as-signal-death` | RFC 0002 §4 distinguish handled interrupt from observed termination | MINIMIZE_THEN_PROMOTE | Confirmed contradictory shape. Minimal negative must not ban handled-then-later-signal-death. | completed negative table, after W-R-4 predicate | W-R-4 | PROPOSED; FOLLOW_UP |
| W-P-25 | Holmes `artifact-omitted-bytes-above-2pow53-1`; H-C-23 | Spec §1.5 integer bound | ARCHIVE | Probe showed instance rejection via property `maximum`. The missing `maximum` on an `if` node did not admit an oversized instance. | none | none | Not a defect. |
| W-P-26 | Moriarty `retained-omitted-unknown-with-gap` | Unknown counts stay unknown | ARCHIVE | Gap present with `omitted_bytes` absent validated. RFC unknown-count rule is about not inventing zeroes, not about forbidding `gap` when the count is omitted. W-R-1 therefore forbids `gap` only when `omitted_bytes` is present and 0. | none | W-R-1, W-R-5 optional | Not a confirmed finding. |
| W-P-27 | Moriarty `ctrl-started-minimal`, `ctrl-artifact-retained`, `ctrl-completed-exit-0`, `positive-fixture-16mib-plus-1`, `atk-discarded-nonzero-retained` (held invalid); front-office `ctrl-truncated-with-gap`, `ctrl-handled-interrupt-exit-0`, `control-consistent` | Named positives and discarded retained-bytes rule | PROMOTE | Controls held. Already in fixture tables. Discarded nonzero retained is already a maintained rejection. | existing positives / discarded negative | none | none |
| W-P-28 | H-A-6, H-A-7; M-A-5; `holmes/evidence/bun-test-full*.txt`; `moriarty/evidence/gates/bun-test*` and `bun-test.setup-fail.*` | Issue `bun test` pass | ARCHIVE | Local full-suite RED is setup: missing bundled Wasm / identity pin. Not diagnostic of #628. CI log is a separate REPORTED success. | CI `checks` job; local rerun only with pinned Wasm present | none | Do not copy Wasm into the sealed worktree as part of this case. |
| W-P-29 | Front-office CI `checks` log SHA-256 `4079a2edbbdda8e3b2068aab0cf39114938e7ff81c7616b72935eb8a67218876` | Issue `bun test` / check / typecheck at this head | ARCHIVE | REPORTED CI: `bun test` 2112 pass, 0 fail; runner-schema tests passed; check and typecheck steps succeeded. Not EXECUTED by Watson. | existing CI | none | Source inspection of a transcript is not local execution. |
| W-P-30 | M-A-11 stateful | Polling/recovery | ARCHIVE | NOT_ATTEMPTED; changed files are schemas, fixtures, tests, docs. Inapplicable. | none | none | Packet omitted stateful reference; unused. |
| W-P-31 | Holmes H-A-2 remaining named-negative confirmations inside the same script | Named #628 negatives | PROMOTE | Same maintained tables as W-P-6. | existing suite | none | H-A-2 also carried the RFC attacks triaged above. |
| W-P-32 | Front-office `probe-rfc-relations` SHA-256 `24141229f4f389477d43919436451e934c635c246f80612e7dc73daf3da3139d` | RFC counter/range relations | RETAIN_IN_SPECIALIZED_SUITE | Repeats W-P-9 through W-P-12 with the same acceptances. Keep as corroborating evidence, not a second maintained test. | custody suite | W-R-5 | Two contexts reading similar probes are not independent of the schema source; methods were distinct executions. |
| W-P-33 | Front-office `probe-gap-and-interrupt` SHA-256 `b37c46e786854b4434e1ae4bb6b1a157b443152c9246875c6f70901400586a5b` | Gap presence; handled interrupt vs signal death | MINIMIZE_THEN_PROMOTE | Same holes as W-P-7 and W-P-24. | artifact/completed negatives | W-R-1, W-R-2, W-R-4 | PROPOSED |
| W-P-34 | Moriarty typecheck setup-fail artifacts `moriarty/evidence/gates/bun-typecheck.setup-fail.*` | typecheck gate | ARCHIVE | Faulty setup, corrected. | none | none | Preserved separately. |
| W-P-35 | Holmes H-A-3 follow-up after faulty inputs | Corrected hex OID and drain probes | ARCHIVE | Investigative correction of W-P-15 and W-P-20. Results feed W-P-16 and W-P-21. | none | W-R-6 | Keep with the original faulty outputs. |

Material probe inventory checked against evidence:

- Holmes H-A-2: all 15 `probes` IDs and 6 `formatResults` names are in W-P-7 through W-P-25 or W-P-17/W-P-18.
- Holmes H-A-3: `head_oid_40_nonhex`, `unobserved_drain_truncated`, `complete_sanitized_mismatch_on_full_fixture`.
- Moriarty M-A-6: all 27 case IDs.
- Moriarty M-A-7: all 4 consistency IDs.
- Front office: 4 gap/interrupt IDs, 5 RFC-relation IDs, suite/CI/isolation gates.

## Path implications for the front office

This paper issues no decision. If the front office accepts the required-repair rulings, the path would include W-R-1, W-R-2, and W-R-3. Follow-ups W-R-4 through W-R-7 are not that path. F-6 remains a coverage limit, not a product repair.

If the front office instead holds F-1 to FOLLOW_UP because named #628 fixtures pass and RFC 0002 §7 leaves drafts subject to later fixture validation, W-R-3 would still be the minimum reader protection: #629/#630 must not treat schema validity as full RFC custody.

## Limits

- Recall, not a decision, not a repair implementation, not a posting.
- No new probes in this phase. Executable claims remain Holmes/Moriarty/front-office EXECUTED or CI REPORTED.
- Core Rust evaluation of these schemas was not executed by any paper cited here.
- Historical RED/GREEN/calibration/flake loops were not replayed.
- W-R-1’s retained-plus-omitted predicate assumes RFC 0002 §5 truncation; if another retained omission exists, branch 1 must narrow.
- W-R-1 must not invent `omitted_bytes` when counts are unknown.
- W-R-4 must not be implemented as a blanket handled-implies-exit rule.
- Arithmetic repairs cannot be honest JSON Schema equalities in the claimed writer subset.
- First deposition remains frozen; disagreements with later evidence are recorded here, not by editing `WATSON_FIRST.md`.
- `prior/` case papers were not read.
- Sealed worktree, implementation branch, and `~/git/parley-vous` were not mutated.

The hinge is still the gap. A truncated record can leave it off and pass. Later readers should not be asked to discover that from silence.

— Watson, recall, frozen.
