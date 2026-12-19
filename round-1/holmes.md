# Holmes testimony — case pr-658-b241259a

**Role:** initial investigator (Holmes)  
**Timestamp:** 2025-12-18T23:07:00-08:00  
**Reviewer basis:** FRESH_AGENT (this context; did not author PR 658)  
**Requested decision (not issued here):** whether head `b241259a2dcdb696a19b5408030efa4694fc69d8` is READY to merge

## Reading and execution basis

**Read (SOURCE):** Case packet `$TMPDIR/…`; sealed worktree `$TMPDIR/…` at `b241259a2dcdb696a19b5408030efa4694fc69d8` (base `5fb0610292e3b1df5b6cf64ea7dcb258432e4891`); issue #628 body via `gh`; ADR 0012; RFC 0002 §§3–7 (tool-owned records table); spec v0.3 §§1.3, 4.5, 4.6, 4.7; all 12 changed paths; three `runner/schemas/*.schema.json`; six fixture JSONL files; `scripts/runner-schemas.test.ts`; `docs/topics/runner-schemas/README.md`; PR 658 body and `statusCheckRollup` via `gh`.

**Executed (EXECUTED):** `git diff` / `rev-parse`; `bun test scripts/runner-schemas.test.ts` (exit 0); `bun run check` (exit 0); `bun run typecheck` (exit 0); `bun test` (exit non-zero — see limits); ad hoc Ajv probes for byte-counter consistency (`probe-counter-arithmetic.txt`, `probe-artifact-bytes-mismatch.txt`).

**Reported (REPORTED):** GitHub Actions on PR 658 at `b241259a` — all listed checks `SUCCESS` including `checks`, `generate`, and `cargo` (workflow run 50454683572).

**Not read:** `$TMPDIR/…`, `$TMPDIR/…`.

**Prior knowledge:** Repository policy from case header and `Agents.md` in instructions only; no prior participation in this PR.

## Evidence manifest (material)

| ID | Locator | Saved artifact | Notes |
| --- | --- | --- | --- |
| E-1 | `repo:flyingrobots/parley-vous@b241259a` worktree | `$TMPDIR/…` | Clean at seal; 12-file diff, +1408 lines |
| E-2 | Executed runner suite | `evidence/holmes/runner-schemas.test.log` | 11 tests pass |
| E-3 | Executed `bun run check` | `evidence/holmes/bun-check.log` | `passed: true` |
| E-4 | Executed `bun run typecheck` | `evidence/holmes/bun-typecheck.log` | exit 0 |
| E-5 | Executed full `bun test` | `evidence/holmes/bun-test.log` | 1067 fail — environment (missing bundled Wasm); runner tests pass inside log |
| E-6 | CI rollup PR 658 | `gh pr view 658` (not persisted verbatim) | All jobs SUCCESS at examined head |
| E-7 | Diff file list | `evidence/holmes/diff-files.txt` | 12 paths |
| E-8 | Commit IDs | `evidence/holmes/git-ids.txt` | head + base |
| E-9 | Counter probe | `evidence/holmes/probe-counter-arithmetic.txt` | Inconsistent `sanitized_bytes` vs `retained_bytes`+`omitted_bytes` can validate |
| E-10 | Bytes probe | `evidence/holmes/probe-artifact-bytes-mismatch.txt` | `artifact.bytes` ≠ `retained_bytes` can validate |

## Claims

### H-C-1 — Protocol catalog unchanged

**Proposition:** `git diff schemas/ spec/parley-vous.graphql generated/` against base is empty.  
**Assessment:** SUPPORTED  
**Basis:** SOURCE (EXECUTED `git diff … \| wc -c` → 0)  
**Evidence:** E-1, E-8

### H-C-2 — Runner schemas live outside the 17 protocol schemas and manifest

**Proposition:** No `parley_runner` entry under `schemas/` or `generated/manifest.json`; exactly 17 `schemas/*.schema.json` protocol files remain at head.  
**Assessment:** SUPPORTED  
**Basis:** SOURCE + EXECUTED (isolation test in `runner-schemas.test.ts`; `git ls-tree schemas/*.schema.json` → 17)  
**Evidence:** E-1, E-2

### H-C-3 — Each draft schema compiles under strict JSON Schema 2020-12 and pins `_schema.id` / `_schema.version`

**Proposition:** All three schemas use `$schema` draft 2020-12, `$id` under `…/runner/schemas/<id>/1.0.0`, required envelope fields per §1.3, `_schema` closed with const id/version `1.0.0`.  
**Assessment:** SUPPORTED  
**Basis:** SOURCE + EXECUTED (compile/meta-validation tests per schema)  
**Evidence:** E-1, E-2

### H-C-4 — Writer subset gap is null (Phase 0 registration path)

**Proposition:** Schemas use only `WRITER_KEYWORDS` from `crates/parley-vous-core/src/schema/declared.rs` (no `pattern`, `$ref`, `$defs`); `schemaSubsetGap(doc)` is null; formats are spec §4.7 names with non-stub validators in tests.  
**Assessment:** SUPPORTED  
**Basis:** SOURCE + EXECUTED  
**Evidence:** E-1, E-2

### H-C-5 — Issue #628 acceptance fixtures

**Proposition:** Positive fixtures cover started; artifact retained / truncated-with-gap / discarded / disabled / unavailable; completed exit 0, 3, fatal signal, handled interrupt. Negative fixtures reject launch failure claiming child exit, omitted bytes without `loss_reasons`, retained artifact without SHA-256 (and additional RFC edges).  
**Assessment:** SUPPORTED  
**Basis:** SOURCE (fixture tables) + EXECUTED (fixture loops in E-2)  
**Evidence:** E-1, E-2

### H-C-6 — RFC 0002 §7 field contracts (structural)

**Proposition:** Schemas encode post-spawn `started` (no child exit), per-stream `artifact` with disposition branches, digest+path only when retained, no inline/sidecar raw bytes; `completed` with tagged `termination` (exit vs signal), forbidden launch fields, `correlated_with` requires `basis`, interruption constraints on unobserved signals.  
**Assessment:** SUPPORTED  
**Basis:** SOURCE  
**Evidence:** E-1 (`runner/schemas/*.schema.json`, fixtures cite §7)

### H-C-7 — `bun test`, `bun run check`, `bun run typecheck` pass for CI-relevant scope

**Proposition:** At head, `bun run check` and `bun run typecheck` pass; full `bun test` passes in CI `checks` job on the PR.  
**Assessment:** SUPPORTED with limit on local full `bun test`  
**Basis:** EXECUTED (check, typecheck, targeted runner suite) + REPORTED (CI)  
**Evidence:** E-3, E-4, E-5, E-6  
**Limit:** Local `bun test` fails wholesale with `CoreIdentityError: bundled module is missing or unreadable` (Wasm not built in worktree). Runner suite and manifest freshness tests inside that log still pass. CI `checks` SUCCESS is the authoritative gate for merge eligibility.

### H-C-8 — Documentation

**Proposition:** `docs/topics/runner-schemas/README.md` documents isolation, subset rules, and three records; fenced `parley_runner.*` examples validate under the suite; `docs/README.md` links the topic; `check-examples` skips runner doc fences as `tool_owned` (expected).  
**Assessment:** SUPPORTED  
**Basis:** SOURCE + EXECUTED  
**Evidence:** E-1, E-2, E-3

### H-C-9 — RFC §5 byte accounting identity is not JSON-Schema-enforced

**Proposition:** For `parley_runner.artifact`, a record can validate with `sanitized_bytes ≠ retained_bytes + omitted_bytes` when omission metadata is otherwise satisfied, and with `artifact.bytes ≠ retained_bytes`.  
**Assessment:** SUPPORTED  
**Basis:** EXECUTED (probes E-9, E-10)  
**Evidence:** E-9, E-10  
**Limit:** Issue #628 acceptance does not name these identities as schema constraints; RFC §5 states the equation for fully processed streams in prose; RFC §7 table says field contracts remain subject to Phase 0 fixture validation.

### H-C-10 — PR delivery checklist in body

**Proposition:** PR body checkboxes for RED/GREEN commit narrative, calibration flake check, footprint comment, and Baker Street `READY` are not all checked.  
**Assessment:** SUPPORTED  
**Basis:** REPORTED (`gh pr view 658` body)  
**Limit:** Process/metadata for the author; not a schema or protocol defect within #628 code scope.

## Findings

### H-F-1 — Artifact byte totals not tied in schema

| Field | Value |
| --- | --- |
| **Related claims** | H-C-9 |
| **Contracts** | RFC 0002 §5 (sanitized = retained + omitted; hash retained bytes); out of #628 acceptance bullet list |
| **Status** | CONFIRMED |
| **Basis** | EXECUTED |
| **Evidence** | E-9, E-10 |
| **Impact** | If triggered → runner writer or test harness → could emit validating records with inconsistent counters or `artifact.bytes` → readers lose reliable accounting without rejecting the line |
| **Severity** | MODERATE (bounded; draft tool schemas) |
| **Prevalence** | Latent until a writer emits bad arithmetic; not fixture-tested |
| **Origin** | INTRODUCED |
| **Intentionality** | UNKNOWN (likely deferred; positive fixtures are internally consistent) |
| **Disclosure** | UNDISCLOSED in docs (docs describe counters separately, do not claim schema enforces equality) |
| **Disposition** | FOLLOW_UP |
| **Decision relevance** | Does not violate #628 acceptance or ADR 0012 isolation; does not block scoped schema+fixture delivery; should surface in Phase 0 compatibility work (#629+) |

No other material defects within case scope met the adverse-consequence bar for REQUIRED_REPAIR.

## Attempts

### H-A-1 — Runner schema validation suite

| Field | Value |
| --- | --- |
| **Hypothesis** | Fixtures and subset rules hold at head |
| **Contract** | #628 acceptance, spec §4.5/§4.7, writer subset |
| **Method** | `bun test scripts/runner-schemas.test.ts` in worktree |
| **Outcome** | NOT_REPRODUCED (no defect) |
| **Artifacts** | `runner-schemas.test.log` |

### H-A-2 — Repository example check

| Field | Value |
| --- | --- |
| **Contract** | Existing protocol examples unchanged |
| **Method** | `bun run check` |
| **Outcome** | NOT_REPRODUCED |
| **Artifacts** | `bun-check.log` |

### H-A-3 — Typecheck gate

| Field | Value |
| --- | --- |
| **Contract** | `runner-schemas.test.ts` types under root tsconfig |
| **Method** | `bun run typecheck` |
| **Outcome** | NOT_REPRODUCED |
| **Artifacts** | `bun-typecheck.log` |

### H-A-4 — Full `bun test` in unprepared worktree

| Field | Value |
| --- | --- |
| **Contract** | Whole-repo `bun test` green |
| **Method** | `bun test` without Wasm build |
| **Outcome** | BLOCKED (environment: missing `parley-vous.wasm` bundle) |
| **Artifacts** | `bun-test.log` |
| **Limits** | Failures cluster on reader paths needing bundled core; not attributable to the 12-file diff. CI `checks` job SUCCESS REPORTED for same head. |

### H-A-5 — Byte accounting probe

| Field | Value |
| --- | --- |
| **Hypothesis** | Schema rejects RFC §5 arithmetic violations |
| **Method** | Strict Ajv with same format fns as test; synthetic records |
| **Outcome** | CONFIRMED_FINDING → H-F-1 |
| **Artifacts** | `probe-counter-arithmetic.txt`, `probe-artifact-bytes-mismatch.txt` |

## Stateful code review coverage matrix

| Row | Disposition | Reason / attempt |
| --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | Schema/fixture delivery; no runtime loop |
| Saved positive evidence | INAPPLICABLE | No persistence/refusal lifecycle in diff |
| Identity / readiness decisions | INAPPLICABLE | No switch/readiness state machine in diff |
| CLI and recovery commands | INAPPLICABLE | No CLI wiring in diff |
| Repository conventions | EXERCISED | H-A-1–3; REPORTED CI; `bun-check.log`, `bun-typecheck.log` |

## Coverage limits

- Local full `bun test` not a green EXECUTED witness (H-A-4 BLOCKED); relied on REPORTED CI for the merge gate named in acceptance.
- Rust `parley-vous-core` evaluate on runner schemas not separately executed; TS `checkRecord` exercised on all fixtures (EXECUTED).
- RFC §5 cross-field numeric invariants only partially reflected in JSON Schema (H-F-1).
- WASM boundary suites and `cargo` job not re-run locally; REPORTED SUCCESS on PR.
- PR process checklist (H-C-10) not adjudicated here.

## Next checks (optional)

- Add negative fixtures (or `allOf` constraints) for `sanitized_bytes = retained_bytes + omitted_bytes` and `artifact.bytes = retained_bytes` when Phase 0 writer fixtures expose real emitter behavior.
- Re-run full `bun test` in an environment matching CI `checks` (Wasm built) if a local EXECUTED witness is required beside CI.

## Executive summary (three sentences)

The twelve-file change adds three draft `parley_runner.*` JSON Schemas, fixture tables, and a strict validation suite under `runner/`, with zero diff in `schemas/`, `spec/parley-vous.graphql`, and `generated/`, matching ADR 0012 and issue #628 isolation and acceptance tests executed green. Writer-subset, envelope, and §4.7 format rules align with spec v0.3 and core `WRITER_KEYWORDS`, and GitHub CI at `b241259a` reports all checks successful. The artifact schema does not enforce RFC §5 byte-sum equalities (H-F-1, FOLLOW_UP); local full `bun test` was not a valid witness without Wasm, though CI passes.