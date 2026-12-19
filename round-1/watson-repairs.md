# Watson recall — Repair Menu and Probe Triage

**Case:** `pr-658-b241259a` · phase `watson-recall`  
**Timestamp:** 2026-12-18 (America/Los_Angeles)  
**Prior work preserved:** `https://github.com/flyingrobots/parley-vous/blob/baker-street/pr-658/round-1/evidence/watson-repairs/WATSON_FIRST.md` (unchanged)  
**Inputs read:** `packets/watson-recall.md`; frozen first deposition; `evidence/holmes/HOLMES.md`; `evidence/moriarty/MORIARTY.md`; `scratch/provisional-findings.md`; `evidence/front/contract-probes.json`; `evidence/moriarty/adversarial_probe_results.json`; sealed worktree `$TMPDIR/…` @ `b241259a` (spot checks on completed interruption schema and runner README).

**No Agency decision issued here.**

---

## Finding reconciliation (global IDs)

| Global | Sources | Watson recall stance |
| --- | --- | --- |
| **F-1** | H-F-1, M-F-1–M-F-4; Holmes/Moriarty/FO probes | CONFIRMED gap between RFC §5 prose identities and draft JSON Schema; aligns with first deposition limits on schema-as-contract |
| **F-2** | M-F-5; FO-P-7 vs `completed-interrupt-unobserved-drain-truncated` | CONTESTED oracle; RFC §4 bounds post-exit drain without requiring an observed interrupt |
| **F-3** | M-F-6, W-C-3 (first deposition) | CONFIRMED intentional split; INFORMATIONAL for this PR |
| **F-4** | W-F-1, W-C-2 | CONFIRMED omission; ACCEPTED for #628 doc scope |
| **F-5** | H-C-10, W-F-3 | CONFIRMED checklist state; ACCEPTED process metadata |
| **F-6** | FO-P-2, FO-P-3, FO-P-8, FO-P-9, FO-P-5 | CONFIRMED schema accepts combinations; weaker contract force than F-1; batched follow-up |

---

## REQUIRED_REPAIR summary

**None.** No proposed repair meets **REQUIRED_REPAIR** under the records adverse-consequence rule for this scoped merge decision:

- **F-1** is CONFIRMED MODERATE but does **not** violate issue #628 named acceptance, ADR 0012 isolation, or a documented claim that the draft schemas enforce §5 arithmetic (README Table 1 and counter prose disclose draft status). The wrong action (treating schema validity as full RFC accounting) is mitigated by not advertising full enforcement; remaining risk is **FOLLOW_UP** for Phase 0 writer work (#629+).
- **F-2** remains **CONTESTED**; fixing toward Moriarty’s oracle would **contradict** FO-P-7’s contract reading.
- **F-3, F-4, F-5** are INFORMATIONAL with **ACCEPTED** provisional disposition.
- **F-6** items are **FOLLOW_UP**, several with uncertain oracles (FO-P-2).

Open MODERATE findings do not block READY under severity precedence (no open CRITICAL/HIGH). Repairs below are **FOLLOW_UP** or **INVESTIGATE** unless noted.

---

## Repair Menu (ordered: impact → decision necessity → effort)

### W-R-1 — Document that §5 arithmetic is not JSON-Schema-enforced

| Field | Value |
| --- | --- |
| **Finding IDs** | F-1 |
| **Type** | DOC |
| **Audience** | Runner reader and writer implementers who might treat Ajv/`checkRecord` as the complete RFC §5 contract |
| **Wrong action prevented** | Shipping a reader that rejects only on schema and assumes counter equalities, digest scope, and range sums are guaranteed by validation |
| **Concrete edit** | In `docs/topics/runner-schemas/README.md`, add a short **Capture accounting** subsection after the artifact section: state RFC §5 identities (`sanitized_bytes = retained_bytes + omitted_bytes` when complete; `artifact.bytes` matches retained sanitized bytes; gap/range coherence) are **semantic** constraints; draft schemas enforce disposition, loss reasons, and digest-when-retained, but **not** cross-field sums (writer subset cannot express integer addition). Point to Phase 0 compatibility fixtures (#629, #630) for emitter-side enforcement. |
| **Disposition** | FOLLOW_UP |
| **Scope** | THIS_CHANGE (low effort, reduces F-1 disclosure gap) |
| **Effort** | ~30 minutes |
| **Dependencies** | None |
| **Acceptance check** | New prose cites RFC §5; no claim that current schemas enforce sums |
| **Validation** | PROPOSED (not run in recall) |

### W-R-2 — Supplemental §5 oracle in the runner test suite (non-JSON-Schema)

| Field | Value |
| --- | --- |
| **Finding IDs** | F-1, F-6 (partial: range sum, gap coherence) |
| **Type** | TEST |
| **Audience** | Maintainers and Phase 0 writer implementers |
| **Wrong action prevented** | Regressions that add inconsistent positive fixtures or rely on schema alone for accounting |
| **Concrete edit** | In `scripts/runner-schemas.test.ts`, add a `describe("RFC 0002 §5 artifact accounting (semantic oracle)")` that: (1) on every **positive** artifact fixture with `complete: true` and present counters, asserts `sanitized_bytes === retained_bytes + omitted_bytes`, `artifact.bytes === retained_bytes` when retained, gap `omitted_bytes === counts.omitted_bytes` when `gap` present, and sum of `(end - start)` over `retained_ranges` equals `retained_bytes`; (2) adds **negative JSONL rows** (or inline records) for Holmes/Moriarty counterexamples (`arith-artifact-bytes-mismatch`, `arith-gap-count-mismatch`, `arith-ranges-sum-not-retained`, `sanitized_sum_zero_omission`) expected to fail the semantic oracle even when Ajv passes. Document in fixture oracle string that rejection is semantic, not schema keyword. |
| **Disposition** | FOLLOW_UP |
| **Scope** | THIS_CHANGE if done before merge; else FOLLOW_UP same branch |
| **Effort** | 2–4 hours |
| **Dependencies** | W-P-1–W-P-4 minimized inputs |
| **Acceptance check** | `bun test scripts/runner-schemas.test.ts` fails on mutated accounting records; existing positives pass oracle |
| **Validation** | PROPOSED — requires mutation calibration on each negative |

### W-R-3 — Resolve F-2: interruption `drain_truncated` when `observed: false`

| Field | Value |
| --- | --- |
| **Finding IDs** | F-2 |
| **Type** | DOC **or** CODE (branch on contract ruling) |
| **Audience** | Writer/reader implementers of `interruption` |
| **Wrong action prevented** | Inconsistent implementations if Moriarty oracle is enforced without RFC §4 drain wording |
| **Concrete edit (preferred if FO-P-7 holds)** | **DOC:** In README completed section or schema `description`, note that `drain_truncated` may be `true` when `observed` is `false` (bounded post-exit pipe drain per RFC §4); align with positive/negative fixture story for other unobserved fields. **Do not** add schema `const: false` on `drain_truncated` in the `observed: false` branch. |
| **Concrete edit (only if owner rejects FO-P-7)** | **CODE:** Extend `parley_runner.completed.schema.json` `interruption.then` to forbid `drain_truncated: true` when `observed: false`; add negative fixture mirroring `completed-unobserved-interrupt-forwarded`. |
| **Disposition** | INVESTIGATE (contract reading) → then FOLLOW_UP |
| **Scope** | THIS_CHANGE for DOC branch; THIS_CHANGE for CODE if ruling changes |
| **Effort** | 30 minutes (DOC) / 1 hour (CODE+fixture) |
| **Dependencies** | Front office or owner ruling on FO-P-7 vs Moriarty probe |
| **Acceptance check** | Documented behavior matches chosen oracle; suite green |
| **Validation** | PROPOSED |

### W-R-4 — Disclose dual validation path (`check_core` split)

| Field | Value |
| --- | --- |
| **Finding IDs** | F-3 |
| **Type** | DOC |
| **Audience** | Rust/TS Phase 0 writer authors using `checkRecord` only |
| **Wrong action prevented** | Registering runner schemas in core and accepting absolute paths or bad SHA-256 casing because format checks are stubbed in `checkRecord` |
| **Concrete edit** | In `docs/topics/runner-schemas/README.md` Verification section, one paragraph: negative fixtures with `check_core: false` fail strict Ajv with real §4.7 format functions only; `checkRecord` stubs formats. Phase 0 Rust registration must apply format validation equivalent to the test suite. |
| **Disposition** | ACCEPTED (finding); repair is optional hardening |
| **Scope** | THIS_CHANGE |
| **Effort** | ~20 minutes |
| **Validation** | PROPOSED |

### W-R-5 — Link persistence placement to RFC §6

| Field | Value |
| --- | --- |
| **Finding IDs** | F-4 |
| **Type** | DOC |
| **Audience** | Writer implementers (first deposition W-F-1) |
| **Wrong action prevented** | Guessing storage paths from schema files alone |
| **Concrete edit** | Runner README introduction: one sentence + link to RFC §6 project layout (`$XDG_STATE_HOME/parley-vous/projects/...`); note tool records are draft and placement is Phase 1. |
| **Disposition** | ACCEPTED (finding); cosmetic FOLLOW_UP |
| **Scope** | FOLLOW_UP or THIS_CHANGE |
| **Effort** | ~15 minutes |
| **Validation** | PROPOSED |

### W-R-6 — Update PR #658 delivery checklist

| Field | Value |
| --- | --- |
| **Finding IDs** | F-5 |
| **Type** | PR_BODY |
| **Audience** | Merge reviewers |
| **Wrong action prevented** | Assuming RED/GREEN or Baker Street steps were skipped when commits and CI exist |
| **Concrete edit** | Check boxes for observed RED/GREEN commits, calibration if run, footprint comment, and Baker Street round per author practice; link to case evidence when posted. |
| **Disposition** | ACCEPTED (process); optional |
| **Scope** | THIS_CHANGE (PR body only) |
| **Effort** | ~10 minutes |
| **Validation** | PROPOSED |

### W-R-7 — Batched RFC-adjacent schema tightening (optional, separate from #628)

| Field | Value |
| --- | --- |
| **Finding IDs** | F-6 |
| **Type** | CODE + TEST |
| **Audience** | Implementers |
| **Wrong action prevented** | Encoding mode/disposition combinations RFC §3 implies are impossible (inherit + retained artifact; `start > end` ranges) if owner decides schema should reject them |
| **Concrete edit** | Defer to Phase 0 compatibility unless product owner wants THIS_CHANGE: `allOf` rules for `mode: inherit` ⇒ capture disabled dispositions; `retained_ranges` items require `end >= start`; optional `git.head_oid` format if OID shape is fixed. **Exclude** FO-P-2 “omitted without gap” until oracle distinguishes truncation vs policy omission. |
| **Disposition** | FOLLOW_UP |
| **Scope** | FOLLOW_UP (Phase 0) |
| **Effort** | 4–8 hours if pursued |
| **Validation** | PROPOSED |

### Batched follow-ups (non-blocking)

Repairs **W-R-2**, **W-R-7**, and DOC branches of **W-R-3–W-R-5** belong in the case “Batched follow-ups” list. None are REQUIRED_REPAIR for scoped READY.

---

## Probe Triage

| ID | Originating artifact | Intended contract | Disposition | Rationale | Linked repairs | Validation |
| --- | --- | --- | --- | --- | --- | --- |
| **W-P-1** | Moriarty `arith-artifact-bytes-mismatch`; Holmes `probe-artifact-bytes-mismatch.txt`; FO-P-1 | `artifact.bytes` = `retained_bytes` | **MINIMIZE_THEN_PROMOTE** | Real §5 violation; schema cannot express; minimal record → negative fixture + semantic oracle | W-R-2 | PROPOSED |
| **W-P-2** | Moriarty `arith-gap-count-mismatch` | Gap metadata vs `counts.omitted_bytes` | **MINIMIZE_THEN_PROMOTE** | Same as W-P-1 | W-R-2 | PROPOSED |
| **W-P-3** | Moriarty `arith-ranges-sum-not-retained` | Range span sum = `retained_bytes` | **MINIMIZE_THEN_PROMOTE** | Same; pairs with positive 20 MiB example | W-R-2 | PROPOSED |
| **W-P-4** | Moriarty M-A-3 `sanitized_sum_zero_omission.stdout.txt` | `sanitized = retained + omitted` with `omitted_bytes: 0` lie | **MINIMIZE_THEN_PROMOTE** | Distinct from loss_reason-only path; valid oracle | W-R-2 | PROPOSED |
| **W-P-5** | Moriarty `arith-sanitized-not-sum` in `adversarial_probe_results.json` | §5 sum identity | **ARCHIVE** | **Faulty probe:** rejection was missing `loss_reasons`, not arithmetic (provisional + results JSON). Do not promote. | — | N/A |
| **W-P-6** | Moriarty `completed-interrupt-unobserved-drain-truncated` | Unobserved interrupt side effects | **ARCHIVE** (pending W-R-3 DOC ruling) | FO-P-7 expects valid `observed:false` + `drain_truncated:true` per RFC §4 post-exit drain; Moriarty oracle over-strong unless owner overturns FO-P-7 | W-R-3 | PROPOSED |
| **W-P-7** | Holmes `probe-counter-arithmetic.txt` | §5 sanitized sum | **MINIMIZE_THEN_PROMOTE** | Duplicate of W-P-4 path; fold into W-R-2 corpus | W-R-2 | PROPOSED |
| **W-P-8** | FO-P-2 | Omitted bytes require `gap` | **ARCHIVE** (investigative) | Oracle may be wrong: policy/incomplete omission may omit gap; do not promote without contract clarification | W-R-7 | PROPOSED |
| **W-P-9** | FO-P-3 | `start <= end` on ranges | **MINIMIZE_THEN_PROMOTE** | Clear half-open interval violation if owner batches F-6 | W-R-7 | PROPOSED |
| **W-P-10** | FO-P-8 | Inherit mode vs capture policy | **RETAIN_IN_SPECIALIZED_SUITE** | Mode/policy coherence belongs in Phase 0 compatibility / implementation tests, not urgent schema promotion | W-R-7 | PROPOSED |
| **W-P-11** | FO-P-9 | Retained artifact under inherit | **RETAIN_IN_SPECIALIZED_SUITE** | Same as W-P-10 | W-R-7 | PROPOSED |
| **W-P-12** | FO-P-5 | Git `head_oid` hex shape | **RETAIN_IN_SPECIALIZED_SUITE** | RFC §6 probe observability; weak schema contract today | W-R-7 | PROPOSED |
| **W-P-13** | Moriarty `scratch/moriarty/adversarial_probe.mjs` | Setup | **ARCHIVE** | Failed import; superseded by `adversarial_probe.ts` | — | N/A |
| **W-P-14** | Holmes H-A-4 / Moriarty M-A-8 full `bun test` | Repo gate | **ARCHIVE** | Environment-blocked witness (Wasm/cargo); CI REPORTED green; not a product regression probe | — | N/A |
| **W-P-15** | FO-P-4, FO-P-11, FO-P-12, FO-P-6, FO-P-10 | Controls / held edges | **ARCHIVE** | Matched expectation (reject launch fields, raw_bytes, seq 0 on started, etc.); evidence only, no promotion | — | N/A |
| **W-P-16** | Executed `scripts/runner-schemas.test.ts` (Holmes E-2, Moriarty M-A-2, front rerun) | #628 acceptance bundle | **PROMOTE** | Already maintained suite; 11/11 at head | — | VALIDATED (REPORTED + front rerun logs) |

---

## Audience pass (“nothing to do?”)

| Audience | Action on this PR |
| --- | --- |
| **Merge reviewer** | No protocol/catalog edits required. Optional: W-R-6 checklist; rely on CI REPORTED green and targeted runner suite. |
| **Maintainer** | Optional THIS_CHANGE: W-R-1, W-R-4, W-R-5 (docs). No REQUIRED_REPAIR. |
| **Runner writer** | Implement shapes from schemas/fixtures; do **not** assume schema enforces §5 arithmetic (F-1); plan semantic checks in emitter (#629+) or W-R-2. Resolve interruption drain semantics via W-R-3 DOC path. Read RFC §6 for placement (F-4). |
| **Runner reader** | Ship `parley_runner.*` schemas for validation; apply §4.6 pass-through rules; add semantic accounting checks if product requires RFC §5 fidelity beyond JSON Schema. |

---

## Limits

- Recall did not re-run probes; promotions marked **PROPOSED** pending mutation calibration per records.
- No edit to frozen `WATSON_FIRST.md`.
- Agency merge decision deferred to front office and checker.