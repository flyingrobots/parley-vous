# Moriarty testimony — pr-658-r2

Case: whether PR 658 at head `b241259a2dcdb696a19b5408030efa4694fc69d8` is READY to merge for issue 628 / ADR 0012 / RFC 0002 runner schemas.

I do not issue a merge verdict, Repair Menu, or probe-graduation decision.

## Execution and isolation basis

| Item | Value |
| --- | --- |
| Sealed worktree | `$TMPDIR/…` |
| `HEAD` verified | `b241259a2dcdb696a19b5408030efa4694fc69d8` (matches packet `sealed_basis.head`) |
| Probe tree | `git archive` of that commit → `evidence/moriarty/scratch/tree` (**EXECUTED**); subject worktree not modified |
| Dependencies | Symlink `scratch/tree/node_modules` → worktree `node_modules` (**EXECUTED**) |
| Isolation | Host process boundaries only; no container sandbox; network not used for probes |
| Read | Packet `packets/moriarty.md`, front-office seal and sealed copies, worktree `git rev-parse` |
| Not read | `evidence/holmes`, `evidence/watson`, `pr-658` prior case, sibling CASE_FILE |

**SOURCE** inspection used sealed artifacts under `evidence/front-office/sealed/` (schemas, fixtures, `scripts/runner-schemas.test.ts`, RFC/ADR/issue-628 copies). **EXECUTED** probes replay the same commit in scratch; artifacts under `evidence/moriarty/scratch/probes/`.

## Faulty-probe corrections

See `scratch/probes/errata-probes.md` (**E-M-1**). Early counterexample runs failed on missing `ajv` or incomplete §4.7 format registration. Authoritative counterexample output is from reruns with `cwd=scratch/tree` and full format checkers (see **M-A-3**, **M-A-7**).

## Attempts

| ID | Hypothesis | Method | Outcome | Artifacts |
| --- | --- | --- | --- | --- |
| **M-A-1** | Scratch tree matches sealed head | `git archive` + symlink `node_modules` | **EXECUTED** | `M-A-1-archive.command.txt` |
| **M-A-2** | Shipped suite is green; negatives fail Ajv | `bun test scripts/runner-schemas.test.ts` | **NOT_REPRODUCED** (no defect in suite) | `runner-schemas-test.stdout.txt`, `M-A-2-runner-schemas-test.command.txt` |
| **M-A-3** | RFC-level counterexamples should be rejected | `counterexamples.mjs` + strict Ajv | **CONFIRMED_FINDING** (5/7 surprises) | `counterexamples.stdout.json`, `M-A-3-counterexamples.command.txt` |
| **M-A-4** | Shipped negative fixtures might pass | `run-negative-fixtures.mjs` | **NOT_REPRODUCED** (0 leaks) | `negative-leaks.stdout.json` |
| **M-A-5** | Shipped positive artifacts might violate RFC §5 geometry | `run-positive-rfc-audit.mjs` | **NOT_REPRODUCED** (0 issues) | `positive-rfc-audit.stdout.json` |
| **M-A-6** | Protocol paths untouched | `git diff` base…head on `schemas/`, SDL, `generated/` | **NOT_REPRODUCED** (empty name list) | `protocol-diff.stdout.txt` |
| **M-A-7** | Byte accounting without `omitted_bytes>0` might still fail | `counterexamples-extra.mjs` | **CONFIRMED_FINDING** | `counterexamples-extra.stdout.json` |
| **M-A-8** | Repo gate `bun run check` | scratch tree | **NOT_REPRODUCED** | `check.stdout.txt` |
| **M-A-9** | Repo gate `bun run typecheck` | scratch tree | **BLOCKED** (missing `@flyingrobots/secret-shapes` in linked install) | `typecheck.stdout.txt` |

**SOURCE-only attacks (no separate executable):** compared `parley_runner.completed` `interruption` `if`/`then` to RFC §4 (**M-A-3** superseded manual reading for `drain_truncated`). Confirmed writer-subset claim via schema walk (no `pattern`/`$ref`/`$defs`) and passing **M-A-2** `schemaSubsetGap` assertion.

## Findings

### M-F-1 — RFC §5 byte accounting is not fully encoded in `parley_runner.artifact`

| Field | Value |
| --- | --- |
| Status | CONFIRMED |
| Basis | EXECUTED (**M-A-3**, **M-A-7**) |
| Severity | MODERATE |
| Origin | INTRODUCED |
| Intentionality | UNKNOWN |
| Disposition | FOLLOW_UP |

**Evidence:** Strict Ajv accepts retained records where:

1. `sanitized_bytes ≠ retained_bytes + omitted_bytes` with `omitted_bytes: 0` (`counterexamples-extra`: `sanitized-sum-omitted-zero`).
2. `counts.omitted_bytes` disagrees with `gap.omitted_bytes` (`counter-gap-vs-counts-mismatch`).
3. `artifact.bytes` disagrees with `counts.retained_bytes` (`artifact-bytes-mismatch`).
4. Over-limit sanitized streams use wrong `retained_ranges` tail (RFC §5 worked example: 20 MiB should use `[8 MiB, 20 MiB)` tail; probe used contiguous tail from 4 MiB) (`counter-rfc-20mib-wrong-ranges`).

**Impact:** If a consumer treats schema validation as enforcing RFC §5 counter identities and range geometry → invalid retained-artifact records can pass → Phase 0 fixtures and downstream readers may encode or accept impossible capture metadata.

**Limits:** Partial rules exist (`omitted_bytes ≥ 1` requires `loss_reasons`; `gap` requires two ranges). Shipped **positive** fixtures match RFC geometry (**M-A-5**). Issue 628 acceptance names specific negatives, not full arithmetic closure.

**Decision relevance:** Conflicts with broad wording in issue 628 (“Exact field contracts from RFC 0002 §5”) unless those contracts are explicitly documented as fixture-backed subset pending Phase 0.

---

### M-F-2 — `interruption.observed: false` still allows `drain_truncated: true`

| Field | Value |
| --- | --- |
| Status | CONFIRMED |
| Basis | EXECUTED (**M-A-3** `counter-unobserved-interrupt-drain-truncated`) |
| Severity | LOW |
| Origin | INTRODUCED |
| Intentionality | UNKNOWN |
| Disposition | FOLLOW_UP |

**Evidence:** `parley_runner.completed` `if`/`then` forbids `signals_received` and requires several flags false when `observed` is false, but does not constrain `drain_truncated`. Probe record validates.

**Impact:** Unobserved interruption records may still claim post-exit drain truncation → readers may mis-rank interruption vs normal completion.

**Limits:** Shipped negative `completed-unobserved-interrupt-with-signals` covers `signals_received` only, not `drain_truncated`.

---

### M-F-3 — Launch failure vs child `exit_code: 127` is not schema-distinguishable

| Field | Value |
| --- | --- |
| Status | CONFIRMED |
| Basis | EXECUTED (**M-A-3** `counter-fictional-exit127-normal-shape`) |
| Severity | INFORMATIONAL |
| Origin | UNKNOWN (inherent semantic limit vs omission) |
| Intentionality | UNKNOWN |
| Disposition | ACCEPTED |

**Evidence:** A plain `termination: { kind: exit_code, code: 127 }` validates. Forbidden launch fields (`launch_failed`, `launch_error`, `stage: launch`, `kind: launch_failed`) are covered by negatives and `not`/`const` guards.

**Impact:** Schema validation alone cannot enforce RFC §7 “launch failure uses structured error, not fictional child exit” for the common shape that looks like a normal child exit.

**Limits:** This may be intentional: distinguishing missing executable from child 127 needs out-of-band stage metadata, not JSON Schema shape alone.

---

### M-F-4 — Open envelope allows typosquat inline byte carriers

| Field | Value |
| --- | --- |
| Status | CONFIRMED |
| Basis | EXECUTED (**M-A-3** `counter-raw-bytes-typosquat`) + SOURCE (tests require open records except `_schema`) |
| Severity | INFORMATIONAL |
| Origin | INTRODUCED (follows spec §4.5 open-world rule) |
| Intentionality | YES (documented: positive `started-open-world-extra-field`, runner-schemas README) |
| Disposition | ACCEPTED |

**Evidence:** `payload_base64` on a retained artifact validates; explicit `raw_bytes` / `sidecar` keys are forbidden via `not: {}` and are exercised in negatives.

**Impact:** RFC §7 “keep raw bytes out of protocol sidecars” is enforced for named forbidden fields, not for arbitrary extra properties. Readers ignoring unknown fields are safe; strict “no inline bytes anywhere in JSON” is not what the schema implements.

---

## Attacks that did not reproduce defects

- All shipped negative fixtures fail strict Ajv (**M-A-4**); suite agrees (**M-A-2**).
- Named launch-failure patterns, digest/path rules, `loss_reasons` when `omitted_bytes > 0`, gap with zero omitted bytes, single-range gap, `signals_received` when `observed: false`, `raw_bytes` / `sidecar` fields: covered in fixtures and fail as intended.
- 16 MiB and 16 MiB+1 **positive** artifact fixtures match RFC §5 range arithmetic (**M-A-5**).
- Protocol isolation: no `parley_runner` under `schemas/` or `generated/manifest.json` (**M-A-2**, **M-A-6**).
- Writer-subset claims (`schemaSubsetGap`, no `pattern`/`$ref`/`$defs`): **M-A-2** passes; **SOURCE** grep on schemas shows no banned keywords.
- `_schema.id` / `_schema.version` pinned by `const`; `_schema` closed with `additionalProperties: false` (**SOURCE** + **M-A-2**).

## Stateful code review coverage matrix

| Row | Status | Reason | Attempts |
| --- | --- | --- | --- |
| Polling / retry loops | INAPPLICABLE | Static JSON Schemas and fixtures only | — |
| Saved positive evidence | INAPPLICABLE | No runtime receipt store in scope | — |
| Identity / switch / readiness | EXERCISED | `_schema` / `$id` pinning, envelope fields, writer-subset | **M-A-2** (SOURCE + EXECUTED) |
| CLI / recovery commands | INAPPLICABLE | Phase 1 runner CLI out of scope | — |
| Repository conventions | PARTIAL | `bun run check` green (**M-A-8**); `bun run typecheck` **BLOCKED** on scratch install (`@flyingrobots/secret-shapes`); full root `bun test` not re-run (runner suite + check exercised) | **M-A-8**, **M-A-9** |

## Limits and untried vectors

- Full repository `bun test` and worktree-native `bun run typecheck` not verified in this testimony (typecheck blocked in archive + symlinked `node_modules` layout).
- Did not verify PR claim that `b241259a` closed three CodeRabbit items from `a4de3672` (would need per-thread diff; out of attack budget).
- No mutant runner (`run_mutant.py`); schema-only scope.
- RFC §5 equalities beyond probed cases (e.g. range sum equals `retained_bytes`, monotonic `duration_ms`) not systematically fuzzed.
- `checkRecord` vs Ajv divergence only where negatives set `check_core: false`; not re-audited line-by-line.

## Probe dispositions (informational only; not graduation decisions)

| Probe | Suggested disposition |
| --- | --- |
| Counterexample suite (**M-A-3**, **M-A-7**) | **RETAIN_IN_SPECIALIZED_SUITE** as ad-hoc contract probes until promoted |
| Negative revalidation (**M-A-4**) | **ARCHIVE** as investigative replay |
| Positive RFC audit (**M-A-5**) | **MINIMIZE_THEN_PROMOTE** if arithmetic rules are added to schema |

---

*Investigator: Moriarty phase (initial inquiries). Plain voice. Zero findings was acceptable; four findings recorded with two INFORMATIONAL / ACCEPTED.*