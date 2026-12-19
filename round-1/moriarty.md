# Moriarty testimony — case pr-658-b241259a

**Role:** Moriarty (adversarial contract review)  
**Phase:** initial  
**Plain voice:** yes  
**Reviewer basis:** fresh context; did not author PR 658  
**Timestamp:** 2025-12-18 America/Los_Angeles  
**Target:** `flyingrobots/parley-vous` PR 658 @ `b241259a2dcdb696a19b5408030efa4694fc69d8` (base `5fb0610292e3b1df5b6cf64ea7dcb258432e4891`)  
**Worktree inspected (read-only):** `$TMPDIR/…`

## What I read and ran

| Action | Basis | Artifact |
| --- | --- | --- |
| Role packet, records, stateful review reference | SOURCE | `$TMPDIR/…` |
| RFC 0002, ADR 0012, issue #628, three runner schemas, fixtures, `scripts/runner-schemas.test.ts`, runner docs | SOURCE | `repo:…` @ `b241259a…` (paths below) |
| `bun test scripts/runner-schemas.test.ts` | EXECUTED | `evidence/moriarty/runner-schemas-test.stdout.txt` |
| `bun run check`, `bun run typecheck` | EXECUTED | `evidence/moriarty/bun-check-tail.stdout.txt`, `bun-typecheck-tail.stdout.txt` |
| Adversarial oracle probes (Ajv + `checkRecord`) | EXECUTED | `evidence/moriarty/adversarial_probe.ts`, `adversarial_probe_results.json`, `sanitized_sum_zero_omission.stdout.txt`, `checkrecord_violations.stdout.txt` |
| `git diff base..head` on `schemas/`, `spec/parley-vous.graphql`, `generated/` | SOURCE | 0 bytes diff (`evidence/moriarty/` — inline in M-A-4) |
| PR CI checks | REPORTED | `gh pr checks 658` → `evidence/moriarty/pr-658-checks.stdout.txt` |
| Full `bun test` in this host worktree | EXECUTED (invalid as acceptance replay) | Mass failure: Rust/cargo build errors during packed tests; see limits |

**Not read:** `evidence/holmes/`, `evidence/watson/` (withheld by instruction).

## Executive summary (three sentences)

The pull request’s declared hard edges—digest only when retained, launch-failure refusal on `parley_runner.completed`, protocol catalog isolation, writer keyword subset, and the listed negative fixtures—held under strict Ajv and, where marked `check_core`, under `checkRecord`. The schemas do **not** close RFC 0002 §5 arithmetic and range coherence: several counterexamples that violate capture accounting and interruption consistency validate as legal JSON under both Ajv and the core writer checker. Issue #628’s explicit acceptance list is narrower than the case header’s full §5/§7 contract wording; the gap is disclosed as draft risk in the issue and runner docs but still matters for implementers who treat schema validation as the contract gate.

## Stateful code review coverage matrix

No polling/retry loops, saved-evidence revocation paths, identity switches, or recovery CLI wiring appear in the 12-file diff. Schema validation and fixture tables only.

| Row | Status | Attempt IDs | Notes |
| --- | --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | — | No such code in scope |
| Saved positive evidence | INAPPLICABLE | — | Fixture records only; no runtime retention |
| Identity / switch / readiness | INAPPLICABLE | — | |
| CLI and recovery commands | INAPPLICABLE | — | |
| Repository conventions | EXERCISED | M-A-2, M-A-6 | Runner suite + `check` + `typecheck`; not full `bun test` (see limits) |

## Claims (role-prefixed)

| ID | Proposition | Assessment | Basis |
| --- | --- | --- | --- |
| M-C-1 | `parley_runner.artifact` JSON Schema rejects every instance that violates RFC 0002 §5 counter arithmetic and range/gap coherence for retained captures | REFUTED | EXECUTED probes M-A-1, M-A-3 |
| M-C-2 | Digest and `artifact` object appear only when `disposition` is `retained` | SUPPORTED | EXECUTED probe `digest-sha-on-discarded`; fixture `artifact-discarded-with-artifact-ref` |
| M-C-3 | Launch failure cannot be expressed as `parley_runner.completed` with a fictional child exit | SUPPORTED | SOURCE schema `not:{}` on `launch_*`; negative fixtures; no bypass found (M-A-5) |
| M-C-4 | Runner schemas are isolated from the 17 protocol schemas and `generated/manifest.json` | SUPPORTED | SOURCE `git diff` + EXECUTED isolation test in M-A-2 |
| M-C-5 | Schemas use only the core writer keyword subset (no `pattern`, `$ref`, `$defs`) and real §4.7 format names | SUPPORTED | SOURCE walk in `runner-schemas.test.ts`; EXECUTED M-A-2 |
| M-C-6 | `bun test` is green for this head | SUPPORTED (CI) / UNRESOLVED (local full suite) | REPORTED CI; local EXECUTED run blocked by host cargo (limits) |
| M-C-7 | Positive truncation fixtures match RFC 0002 §5 worked example arithmetic | SUPPORTED | SOURCE independent recomputation of `artifact-truncated-20mib-with-gap` (M-A-7) |
| M-C-8 | Unobserved interruptions cannot carry contradictory side fields on `parley_runner.completed` | REFUTED | EXECUTED probe `completed-interrupt-unobserved-drain-truncated` |

## Attempts

### M-A-1 — Adversarial RFC §5/§7 oracle table

- **Hypothesis:** Schemas reject contract-forbidden capture and interruption records.
- **Method:** Bun script with strict Ajv 2020-12 and independent oracles (RFC text + #628); compare to `oracleExpectValid`.
- **Outcome:** CONFIRMED_FINDING — four probes `SCHEMA_ACCEPTS_CONTRACT_VIOLATION`; three `ALIGNED` rejections.
- **Artifacts:** `adversarial_probe.ts`, `adversarial_probe_results.json`, `adversarial_probe.stdout.txt`

### M-A-2 — Repository runner schema suite

- **Hypothesis:** Packaged tests encode acceptance fixtures and isolation/subset rules.
- **Method:** `cd $TMPDIR/… && bun test scripts/runner-schemas.test.ts`
- **Outcome:** NOT_REPRODUCED (no defect in suite); 11/11 pass.
- **Artifacts:** `runner-schemas-test.stdout.txt`

### M-A-3 — Sanitized sum with zero omission

- **Hypothesis:** §5 identity `sanitized_bytes = retained_bytes + omitted_bytes` is enforced when `omitted_bytes === 0` but counters disagree.
- **Method:** Single record `sanitized_bytes:50`, `retained_bytes:50`, `observed_bytes:100`, `complete:true`; Ajv + `checkRecord`.
- **Outcome:** CONFIRMED_FINDING — both accept (`ok: true`).
- **Artifacts:** `sanitized_sum_zero_omission.stdout.txt`

### M-A-4 — Protocol path diff

- **Hypothesis:** PR touches protocol SDL/catalog.
- **Method:** `git diff 5fb0610..b241259a -- schemas/ spec/parley-vous.graphql generated/`
- **Outcome:** NOT_REPRODUCED — 0 bytes output.

### M-A-5 — Launch-failure encoding bypass on `completed`

- **Hypothesis:** Child exit encodable without using forbidden top-level keys.
- **Method:** SOURCE review of `parley_runner.completed.schema.json` and negative fixtures; no alternate field path found.
- **Outcome:** NOT_REPRODUCED for scoped encodings; termination remains required as tagged union.

### M-A-6 — Repo gates `check` / `typecheck`

- **Method:** `bun run check`, `bun run typecheck` in worktree.
- **Outcome:** NOT_REPRODUCED — both succeeded (example checker `passed:true`; `tsc` clean).

### M-A-7 — Fixture oracle cross-check (20 MiB example)

- **Method:** Independent arithmetic on positive fixture `artifact-truncated-20mib-with-gap`: range spans 4 MiB + 12 MiB = 16 MiB retained; gap 4 MiB; `sanitized_bytes` 20971520 = 16777216 + 4194304.
- **Outcome:** ALIGNED with RFC §5 prose example; fixture is internally consistent.

### M-A-8 — Full `bun test` replay

- **Method:** `bun test` entire worktree.
- **Outcome:** BLOCKED as merge gate replay — `could not compile cfg-if` / `equivalent` during packaged writer tests; 1067 failures. CI `checks` job on same head REPORTED pass (`pr-658-checks.stdout.txt`).

## Findings

### M-F-1 — `artifact.bytes` may disagree with `counts.retained_bytes`

- **Status:** CONFIRMED | **Severity:** MODERATE | **Origin:** INTRODUCED | **Intentionality:** UNKNOWN  
- **Basis:** EXECUTED M-A-1 probe `arith-artifact-bytes-mismatch`; `checkRecord` also accepts (`checkrecord_violations.stdout.txt`).  
- **Contract:** RFC 0002 §5 step 4 — hash exactly the retained sanitized bytes; `bytes` field is the artifact size.  
- **Impact:** Validator approves a record whose digest scope (`bytes`) does not match declared `retained_bytes` → independent attestation (ADR 0008) can pass schema while failing reality.  
- **Disposition:** FOLLOW_UP (draft schemas; issue #628 risk allows refinement) / decision relevance: weakens case-header §5 “capture counters” assurance if merge assumes schema-complete contracts.  
- **Evidence:** `adversarial_probe_results.json` probe `arith-artifact-bytes-mismatch`.

### M-F-2 — Gap metadata need not match `counts.omitted_bytes`

- **Status:** CONFIRMED | **Severity:** MODERATE | **Origin:** INTRODUCED  
- **Basis:** EXECUTED M-A-1 `arith-gap-count-mismatch`; Ajv and `checkRecord` accept.  
- **Impact:** Readers trusting schema validation may accept inconsistent gap accounting; truncation markers at inspection time could misrepresent omitted span.  
- **Disposition:** FOLLOW_UP  
- **Evidence:** same results file.

### M-F-3 — `retained_ranges` span sum need not equal `retained_bytes`

- **Status:** CONFIRMED | **Severity:** MODERATE | **Origin:** INTRODUCED  
- **Basis:** EXECUTED M-A-1 `arith-ranges-sum-not-retained`.  
- **Impact:** Violates RFC §5 “record the two ranges so a reader cannot mistake the join for original output” at the validation layer.  
- **Disposition:** FOLLOW_UP  

### M-F-4 — `sanitized_bytes = retained_bytes + omitted_bytes` not enforced for `complete:true`

- **Status:** CONFIRMED | **Severity:** MODERATE | **Origin:** INTRODUCED  
- **Basis:** EXECUTED M-A-3; indirect rejection when `omitted_bytes > 0` without `loss_reasons` only (probe `arith-sanitized-not-sum`) does not cover `omitted_bytes === 0` lies.  
- **Impact:** Fully-processed streams (`complete:true`) can encode impossible counter relationships; contradicts RFC §5 table narrative.  
- **Disposition:** FOLLOW_UP  

### M-F-5 — Unobserved interruption may set `drain_truncated: true`

- **Status:** CONFIRMED | **Severity:** MODERATE | **Origin:** INTRODUCED  
- **Basis:** EXECUTED M-A-1 `completed-interrupt-unobserved-drain-truncated`. Schema `interruption` `then` branch constrains `forwarded`, `escalated`, `grace_expired`, `child_handled` when `observed:false` but not `drain_truncated`.  
- **Contract:** RFC 0002 §4 interruption consistency (negative fixtures already reject `forwarded`/`signals_received` when unobserved).  
- **Impact:** Contradictory interruption storytelling passes validation.  
- **Disposition:** FOLLOW_UP  

### M-F-6 — Negative fixture oracle split (`check_core: false`)

- **Status:** CONFIRMED | **Severity:** INFORMATIONAL | **Origin:** INTRODUCED | **Intentionality:** YES (documented in test header)  
- **Basis:** SOURCE `runner-schemas.test.ts` — format-only negatives (absolute/`..` paths, bad SHA-256 casing) fail strict Ajv but are not required to fail `checkRecord`.  
- **Impact:** Phase 0 Rust writer using only `checkRecord` could accept path/sha256 violations that TS strict suite catches.  
- **Disposition:** ACCEPTED with basis: aligned to dual validation story in test file; not a merge blocker unless Rust path skips Ajv-equivalent format checks.  

## Safeguards that held (negative attempts)

- **Digest only when retained:** probe `digest-sha-on-discarded` rejected; aligns with RFC §7 (`M-C-2`).  
- **Launch failure vs completed:** schema forbids `launch_error`, `launch_failed`, `stage: launch`; negatives in fixtures; no alternate encoding found (`M-A-5`, `M-C-3`).  
- **Protocol isolation:** zero diff on protocol paths; automated test in suite (`M-C-4`).  
- **Writer subset / format registry:** suite enforces keyword closure and registered formats (`M-C-5`).  
- **Packaged runner tests:** 11/11 pass including README fenced examples (`M-A-2`).  
- **CI:** all listed GitHub checks pass on PR head (`M-A-8` REPORTED).

## Probe notes (no graduation decision)

| Probe | Suggested disposition | Rationale |
| --- | --- | --- |
| `arith-artifact-bytes-mismatch` | MINIMIZE_THEN_PROMOTE | Single-field regression once schema gains cross-field constraint |
| `arith-gap-count-mismatch`, `arith-ranges-sum-not-retained` | MINIMIZE_THEN_PROMOTE | Pair with §5 worked-example positive fixture as oracle |
| `sanitized_sum_zero_omission` | MINIMIZE_THEN_PROMOTE | Distinguishes from loss_reason-only rejection |
| `completed-interrupt-unobserved-drain-truncated` | PROMOTE | Mirror existing negative fixtures for other unobserved fields |

Faulty probe correction: initial Node script without worktree `ajv` import failed (`adversarial_probe.mjs`); superseded by `adversarial_probe.ts` run via Bun from `$TMPDIR/…` (archived as setup failure, not product evidence).

## Limits and untried vectors

- **Full `bun test` locally:** BLOCKED by host Rust compilation during release-check/pack paths; CI REPORTED green. I do not treat local failures as product defects.  
- **Mutant runner:** NOT_ATTEMPTED — no `run_mutant.py` trial; adversarial records suffice for schema-layer faults.  
- **Cross-field constraints** requiring `pattern` or unevaluated cross sums may be intentionally deferred to implementation-time checks; RFC does not require JSON Schema to express all semantics, but case acceptance text references §5 arithmetic explicitly.  
- **Phase 1 runner behavior:** out of scope per packet.  
- **`parley_runner.started`:** no schema-accepts-violation probes beyond fixture coverage; link/correlation negatives appear adequate in fixtures (SOURCE only).

## Material citations

```201:278:/private/tmp/parley-628/runner/schemas/parley_runner.artifact.schema.json
  "allOf": [
    {
      "if": { "properties": { "disposition": { "const": "retained" } }, ... },
      "else": { "properties": { "artifact": { "not": {} }, "gap": { "not": {} }, ... } }
    },
    ...
  ]
```

```96:112:/private/tmp/parley-628/runner/schemas/parley_runner.completed.schema.json
      "if": { "properties": { "observed": { "const": false } } },
      "then": {
        "properties": {
          "signals_received": { "not": {} },
          "forwarded": { "const": false },
          ...
        }
      }
```

## Evidence file index

| Path | Description |
| --- | --- |
| `round-1/evidence/moriarty/MORIARTY.md` | This testimony |
| `…/runner-schemas-test.stdout.txt` | Runner schema test run |
| `…/adversarial_probe.ts` | Oracle probe source |
| `…/adversarial_probe_results.json` | Probe outcomes |
| `…/adversarial_probe.stdout.txt` | Probe summary |
| `…/sanitized_sum_zero_omission.stdout.txt` | Counter arithmetic hole |
| `…/checkrecord_violations.stdout.txt` | Core writer accepts byte mismatch |
| `…/bun-check-tail.stdout.txt`, `…/bun-typecheck-tail.stdout.txt` | Repo gates |
| `…/pr-658-checks.stdout.txt` | CI status (REPORTED) |
| `…/sha256-manifest.txt` | Digests for schemas + probe results |
| `…/scratch/moriarty/adversarial_probe.mjs` | Failed import setup (archived) |

---

*No case decision, Repair Menu, or probe-graduation decision — per assignment.*