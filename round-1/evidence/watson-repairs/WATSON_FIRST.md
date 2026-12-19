# Watson first deposition — pr-658-b241259a

**Role:** Watson (initial deposition, plain voice)  
**Case:** `pr-658-b241259a` · round 1  
**Target:** [PR #658](https://github.com/flyingrobots/parley-vous/pull/658) at `b241259a2dcdb696a19b5408030efa4694fc69d8`  
**Repository:** `flyingrobots/parley-vous` · worktree `$TMPDIR/…` (inspected read-only)  
**Review basis:** FULL (`5fb0610292e3b1df5b6cf64ea7dcb258432e4891` → `b241259a2dcdb696a19b5408030efa4694fc69d8`, 12 files, +1408 lines)  
**Timestamp:** 2026-12-18 (America/Los_Angeles)  
**Prior exposure:** None beyond this assignment (packet, sealed worktree, issue/PR metadata via `gh`).

This deposition is a simulated informed-reader assessment. No probes were run in this case phase. No merge decision, repair menu, or probe triage is issued here.

---

## Audiences

Primary audiences named in the case header:

1. **Merge reviewers and maintainers** — decide whether the change matches issue #628, ADR 0012, and RFC 0002 without touching protocol catalogs.
2. **Later runner writer implementers** — emit `parley_runner.started`, `parley_runner.artifact`, and `parley_runner.completed` instances that validate and match RFC field contracts.
3. **Later runner reader implementers** — validate or pass through tool-owned lines per spec v0.3 §4.6, interpret byte counters, gaps, and termination without conflating wrapper and child outcomes.

---

## Evidence manifest (material sources inspected)

| ID | Locator | Basis |
| --- | --- | --- |
| E-1 | `repo:/private/tmp/parley-628` @ `b241259a` | `git diff --stat` and file reads |
| E-2 | Issue [#628](https://github.com/flyingrobots/parley-vous/issues/628) body | `gh issue view` |
| E-3 | PR [#658](https://github.com/flyingrobots/parley-vous/pull/658) body (partial) | `gh pr view` |
| E-4 | `docs/topics/runner-schemas/README.md` | Full read |
| E-5 | `docs/README.md` diff | `git diff` |
| E-6 | `runner/schemas/parley_runner.{started,artifact,completed}.schema.json` | Structural read |
| E-7 | `runner/fixtures/*.jsonl` (six files) | Full read |
| E-8 | `scripts/runner-schemas.test.ts` | Full read |
| E-9 | `docs/adr/0012-instrumented-command-runner.md` (Contract boundary) | Read |
| E-10 | `docs/rfc/0002-instrumented-command-runner.md` §§3–7 | Read |
| E-11 | `spec/parley-vous-v0.3.md` §§1.3, 4.5, 4.6, 4.7 | Read |

**Not executed (case instruction: run no probes):** `bun test`, `bun run check`, `bun run typecheck`, and isolated `bun test scripts/runner-schemas.test.ts`. Acceptance criteria that depend on green CI are **not verified by execution** in this deposition.

**Not inspected:** Holmes/Moriarty evidence paths (forbidden). Live CI logs for PR 658.

---

## What the change is (reader-level summary)

The pull request adds Phase 0 schema work for issue #628: three draft JSON Schema 2020-12 documents under `runner/schemas/`, positive and negative fixture tables under `runner/fixtures/`, a dedicated test module `scripts/runner-schemas.test.ts`, and a topic note `docs/topics/runner-schemas/README.md`, plus one row in `docs/README.md`.

It does **not** modify `schemas/`, `spec/parley-vous.graphql`, or `generated/` (confirmed zero-byte diff against base in E-1).

---

## Perspective: merge reviewer / maintainer

### Do I need to change anything in protocol or codegen?

**No**, if I trust the diff scope. The opening paragraphs of `docs/topics/runner-schemas/README.md` (E-4) state explicitly that these schemas are not protocol schemas, are not generated from the SDL, do not appear in `generated/manifest.json`, and do not touch the 17 protocol messages. ADR 0012 (E-9) repeats that the 17 draft protocol schemas stay unchanged under that decision. The test file includes an explicit “protocol catalog isolation” case (E-8) that greps `schemas/` and `generated/manifest.json` for `parley_runner` — I can see the intent even without running it.

### Does this match issue #628 acceptance on paper?

From the issue body (E-2), the acceptance bullets map cleanly to artifacts I can read:

| Acceptance item | Where I see it addressed |
| --- | --- |
| Strict 2020-12 compile + `_schema.id` / `_schema.version` pins | Test suite structure (E-8); `_schema` `const` pins in each schema (E-6) |
| Positive fixtures: started; artifact retained/truncated/discarded/disabled/unavailable; completed exit 0/3/signal/handled interrupt | Named rows in `runner/fixtures/*.positive.jsonl` (E-7) with oracle strings citing RFC/issue |
| Negative: launch failure claiming child exit; omitted loss reasons when bytes omitted; retained artifact missing SHA-256 | `completed.negative.jsonl` launch-failure rows; `artifact.negative.jsonl` omission rows; `artifact-retained-missing-sha256` (E-7) |
| Empty protocol diff + repo gates | Protocol paths empty in diff (E-1); gates **not run** here |

### ADR 0012 / RFC 0002 boundary

I can follow the wrapper versus recorder split from RFC §4 (E-10) through to the completed schema forbidding `launch_failed`, `launch_error`, and `stage: "launch"` on `runner.completed` (E-6), and negative fixtures that encode “launch failure must never claim a child exit code” (E-7). The README states that launch failure uses `parley-vous.error` and never emits `parley_runner.completed` (E-4). That aligns with my reading of ADR 0012’s contract boundary (E-9).

RFC §5 counters, ranges, gaps, and digest-only-when-retained are spelled out in the README bullet list (E-4) and reflected in artifact conditional `allOf` blocks (E-6) and positive/negative fixtures (E-7).

### Process signals outside the artifact bytes

The PR body (E-3) still shows unchecked delivery checklist items (RED commit observation, flake check, Baker Street `READY`). That is visible to a merge reviewer as **process debt**, not as confusion inside the schema documentation itself. I would not infer from the README alone whether those checklist items are satisfied.

### Maintainer verdict (comprehension only)

I can follow what merged code is meant to do and how it relates to #628, ADR 0012, and RFC 0002 §§3–7. I cannot attest that tests pass without execution.

---

## Perspective: runner writer implementer

### Where do I implement?

Clear: `runner/schemas/` for schema authority, fixtures as golden examples, tests as the contract ledger for Phase 0. The README examples (E-4) match the positive fixture shapes for retained artifact with gap (RFC §5 worked example) and for started with links.

### Field contracts I can implement from this PR

- **Started (RFC §3, §6, §7):** Request argument states (`literal`, `redacted`, `non_utf8`, `withheld`); optional `resolved`; `cwd` with `parley-vous-absolute-path`; `project.key` as SHA-256; optional `git` omitted outside Git (positive fixture `started-outside-git-omitted-probes`, E-7); `capture_policy`; links with only `triggered_by`, `inherited_env_ancestor`, `correlated_with` (basis required for the last). Schema forbids `exit_code` on started (E-6).
- **Artifact (RFC §5, §7):** Disposition-driven `storage`, artifact object only when `retained`, `loss_reasons` when non-retained or when `omitted_bytes >= 1`, gap requires two `retained_ranges`, forbidden `sidecar` / `raw_bytes` / `protocol_sidecar` storage (schema + negatives E-7).
- **Completed (RFC §4, §7):** `termination` as `exit_code` or `signal` only; `interruption` observations; optional `correlations` with same link discipline as started.

The test header (E-8) states schemas must satisfy the Parley-vous writer subset (no `pattern`, `$ref`, `$defs`) so Phase 0 Rust/TS writer fixtures (#629, #630) can register them — that forward pointer helps me plan downstream work.

### Ambiguities or gaps that could affect implementation

**W-F-1 (INFORMATIONAL, HYPOTHESIS — impact if writer guesses wrong):** The runner topic README does not say **where** serialized records are written (which file under `artifacts/<run-id>/`, which history segment, JSONL vs one-object-per-file, sharing a sequence with protocol receipt lines). RFC §6 (E-10) describes project layout at a high level, but the runner-schemas README does not link to that section. A writer who reads only E-4 might implement correct JSON shapes but wrong persistence placement.

**W-C-1 (SUPPORTED, SOURCE):** Table 1 in E-4 states field contracts “remain draft until Phase 0 compatibility fixtures validate them against the writer and readers.” That tempers the literal version label `1.0.0` in `_schema.version` — I should not treat these schemas as immutably released protocol versions (contrast spec §4.5 released snapshots under `schemas/released/`).

**W-C-2 (SUPPORTED, SOURCE):** Runner schemas require `seq` minimum `1` (E-6), while spec §1.3 (E-11) pins protocol bootstrap at `seq: 0` and other protocol lines at `seq >= 1`. Examples use `seq` 2, 3, 5 (E-4, E-7). I can infer runner tool records are not protocol bootstrap lines, but the README never states how `seq` is allocated relative to the inner recorder’s protocol sequence. An implementer needs RFC/Phase 1 design for that; this PR alone does not close it.

**W-C-3 (SUPPORTED, SOURCE):** Negative fixture rows include `"check_core": false` for some format-only failures (E-7); the test only requires `checkRecord` failure when `check_core` is true (E-8). A writer relying on fixtures without reading the test might assume `checkRecord` rejects every negative row.

### Writer verdict (comprehension only)

I can implement record **shapes** and validation rules from schemas, fixtures, and README. I would still need RFC §6 (and eventual Phase 1 docs) for **placement and sequencing policy** in the filesystem/history.

---

## Perspective: runner reader implementer

### How do I treat these lines relative to spec v0.3?

Spec §4.6 (E-11) says a reader without a shipped schema for a tool-owned id must not validate the line against another schema; it may parse and pass through. The README and ADR/RFC framing (E-4, E-9, E-10) consistently position `parley_runner.*` as runner-owned, outside `parley-vous.*`. The `$id` URIs use a `runner/schemas/` path segment (E-6), distinct from §4.6’s protocol `$id` pattern under `schemas/`.

### Validation expectations

The README Verification section (E-4) names strict Ajv 2020-12 with spec §4.7 format validators and `checkRecord`. As a reader author, I should implement the same seven formats (E-8 lists them) for paths and digests. Open-world behavior is illustrated by positive fixture `started-open-world-extra-field` (E-7), consistent with spec §4.5 openness except `_schema`.

### Reader pitfalls the documentation anticipates

- **Child exit 3 vs protocol end 2:** Positive fixture `completed-exit-3` oracle (E-7) and RFC §4 table (E-10) — README completed example shows signal path; exit 3 is in fixtures, not the fenced README example, but fixtures are the exhaustive acceptance set per issue.
- **Launch failure vs completed:** Multiple negative completed rows (E-7).
- **Digest and relative path only when retained:** README bullets and negatives (E-4, E-7).
- **Do not treat artifact replacement as `end.redacted`:** RFC §5 privacy paragraph (E-10) — not repeated in runner README; reader implementer still needs RFC for protocol side effects.

### Reader verdict (comprehension only)

I know these ids are non-protocol tool records, what validation means when I ship the schemas, and which RFC sections define semantics beyond JSON Schema. I would still cross-read RFC §6 for discovery layout and §4 for wrapper exit semantics when building UI or CLI readers.

---

## Structured claims (selected)

| ID | Proposition | Assessment | Basis |
| --- | --- | --- | --- |
| W-C-1 | The PR scopes runner schemas outside the 17 protocol schemas and `generated/manifest.json`, matching ADR 0012 and issue #628 scope. | SUPPORTED | E-1, E-4, E-8, E-9 |
| W-C-2 | Issue #628 positive and negative acceptance scenarios are represented as named fixtures with oracles tying to RFC §§4–7 and spec §§4.5/4.7. | SUPPORTED | E-2, E-7 |
| W-C-3 | RFC 0002 §7 tool-owned record table (started / artifact / completed) is reflected in schema titles, events, and README sections. | SUPPORTED | E-4, E-6, E-10 |
| W-C-4 | Launch-failure boundary (no fictional child exit on `completed`) is documented and encoded in negatives and completed schema prohibitions. | SUPPORTED | E-4, E-6, E-7, E-10 |
| W-C-5 | `git diff schemas/ spec/parley-vous.graphql generated/` against PR base is empty. | SUPPORTED | E-1 (git diff byte count 0) |
| W-C-6 | Repository test/check/typecheck gates pass at this head. | UNRESOLVED | Not executed (no probes) |

---

## Findings (reader comprehension; no repair prescriptions)

| ID | Status | Severity | Summary | Decision relevance |
| --- | --- | --- | --- | --- |
| W-F-1 | HYPOTHESIS | INFORMATIONAL | Runner-schemas README omits persistence/transport (file paths, JSONL framing, seq sharing with protocol receipt). Writer/reader may need RFC §6 or Phase 1 docs in addition to this PR. | Does not, by itself, block understanding of JSON shapes; may block end-to-end implementation without further reading. |
| W-F-2 | CONFIRMED | INFORMATIONAL | Version `1.0.0` is explicitly labeled draft in README Table 1; mitigates mistaking these for released protocol schema snapshots. | Helps maintainers set expectations for Phase 0 churn. |
| W-F-3 | CONFIRMED | INFORMATIONAL | PR checklist items in E-3 remain unchecked for RED observation, flake check, and external review READY — visible process state, not documented in runner README. | Merge decision may depend on out-of-band CI/review, not on this doc alone. |

No CONFIRMED reader-documentation defect was identified that would clearly cause a wrong **protocol** change (the stated exclusion). Remaining gaps are follow-on reading or Phase 1 design, not contradictions within the delivered schema/fixture bundle.

---

## Attempts

| ID | Hypothesis | Outcome |
| --- | --- | --- |
| W-A-1 | Run `bun test` / schema validation probes | NOT_ATTEMPTED (case phase: run no probes) |

---

## Limits and honesty

- **Execution:** No test or typecheck commands were run; green gates are **UNRESOLVED** from this witness.
- **CI:** PR check conclusions were not fetched in this deposition.
- **Author overlap:** I did not author the pull request; prior exposure is limited to this case packet and inspection above.
- **Scope exclusion:** Phase 1 runner implementation is out of scope; this deposition does not judge whether a runner exists or behaves at runtime.

---

## Closing reader answer

For a merge reviewer or maintainer: **I can follow the change, its isolation from the protocol catalog, and its mapping to issue #628 and RFC 0002 §§3–7 without editing protocol artifacts.**

For a later writer or reader implementer: **I can derive validate-able record shapes, disposition rules, and boundary cases from schemas, fixtures, and `docs/topics/runner-schemas/README.md`, provided I also read RFC §6 (and Phase 1 material) for where records live and how run sequencing interacts with the protocol receipt.**

I do not need to change anything in `schemas/` or generated protocol outputs because of this pull request. Whether I should merge depends on factors outside this reader pass (executed gates, checklist, Holmes/Moriarty/checker phases), which this deposition does not decide.