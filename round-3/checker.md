# Decision check — pr-664-r3-074d2cec

## Reviewer basis

| Field | Value |
| --- | --- |
| Actual reviewer basis | FRESH_AGENT |
| Prior exposure to this case | None before this prompt |
| Author overlap with candidate | None |
| Read | `packets/checker.md`, `case.json`, `papers/CASE_FILE.md`, `papers/ERRATA.md`, frozen testimony digests as listed in the case record, `prior/tree/round-2/case.md`, sealed tree under `sealed/tree/`, `evidence/front/reverify/` |
| Executed | Independent SHA-256 of the preimage in `evidence/front/reverify/cli/inv-recompute.json` (matched recorded `inv`) |
| Not executed | Full `bun test` suite; Wesley lowering; CI log lines; mutation calibration for probe graduations |

## Exact draft decision

`CHANGES_REQUIRED` for head `074d2cec515db44add2aae53e4872553f93bcc68`.

## Recommendation

**Issue the decision as drafted.** Independent source and evidence review supports `CHANGES_REQUIRED` with path to READY `["F-5"]` and repair `R-1`. No established contradiction warrants return for adjudication on disposition. Blind-pass dissent on F-5 severity and disposition is recorded in the case; it does not falsify the adverse-consequence basis for `REQUIRED_REPAIR` on this acceptance criterion.

---

## 1. Decision obligations

### F-5 (`REQUIRED_REPAIR`, MODERATE, CONFIRMED) — **HOLDS**

**Mechanism (evidence, not testimony alone):**

- Spec §2.2 (`sealed/tree/spec/parley-vous-v0.3.md` L299–301): a program that supplies `inv` **MUST** document its derivation and its scope.
- Case acceptance criterion: “Spec §2.2: a supplied inv is derived from the normalised interpretation and **documented**.”
- Successful runs supply `inv` on the receipt head (`evidence/front/reverify/cli/greet-default/receipt.head.json`, `greet-world/receipt.head.json`: `inv` = `b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b`).
- Example README (`sealed/tree/examples/hello/typescript/README.md` L60–62) describes streams and mentions `inv` in the rejection paragraph; it does **not** state SHA-256, the JSON preimage, field values for this tool, or greet-scope rules.
- Listing 2 copies only `examples/hello/typescript/` (README L36–42). The writer derivation in `packages/parley-vous/README.md` L237–257 is not on the copied consumer page.
- Runtime derivation is correct: `inv-recompute.json` and an independent `shasum -a 256` of the documented canonical string both yield `b8dd9707…ba15b`, matching receipt heads for default `greet` and `greet --name world`.

**Adverse-consequence rule:** **HOLDS** under clause (a): confirmed violation of a recorded MUST and of a named acceptance criterion. A consumer following only the example page cannot reconstruct `inv` from that page’s documentation. Severity MODERATE is supported (bounded impairment of identity evidence documentation, not wrong bytes on probed runs). Blind pass rated LOW / FOLLOW_UP; front office’s `REQUIRED_REPAIR` keys off the contract and criterion, which is consistent with records when impact (a) is established.

### F-1 (WITHDRAWN) — **HOLDS**

Round 2 withdrew F-1; Round 3 re-checks followability. Listing 3 and 4 replays: `listing3.exit` 0, `listing4.exit` 0, doctor summary `passed:true`, `violations:0` (`evidence/front/reverify/listings/listing4.stdout`). README packed path remains followable with tarball substitution prose for WASM. No active obligation.

### F-3 (WITHDRAWN) — **HOLDS**

`interpretGreet` throws before bootstrap (`sealed/tree/examples/hello/typescript/src/index.ts` L71–74, L90). `greet --nope`: exit 3 (`evidence/front/reverify/cli/greet-nope/exit`), empty stdout, one `startup.failed` / `startup.arguments_invalid` on stderr, no receipt under cwd (only `.parley-vous/.gitignore`). Maintained test asserts the same (`scripts/hello-typescript.test.ts` L237–253). Default and `--name world` still share `inv` on success. Mechanism from Round 2 no longer holds.

### F-4 (WITHDRAWN) — **HOLDS**

README L62 and CHANGELOG Unreleased L12 document check-before-bootstrap and exit 3 for rejected greet. Execution matches F-3 probes. F-8 covers over-broad wording, not missing check location.

### Follow-ups F-2, F-6, F-7, F-8 — **HOLDS**

| ID | Disposition | Check |
| --- | --- | --- |
| F-2 | FOLLOW_UP LOW | First test still substring SDL/schema (`hello-typescript.test.ts` L76–87); unchanged by delta; does not block READY |
| F-6 | FOLLOW_UP LOW | README L78 omits `greet --nope`; test L237+ includes it; no contract requires full inventory in closing sentence |
| F-7 | FOLLOW_UP LOW | PR body stale vs CHANGELOG/README; incomplete, not contradictory |
| F-8 | FOLLOW_UP LOW | `greet --nope` exit 3 no receipt; `greet --nope --help` and related discovery probes exit 0 with receipts (`greet-nope-help/exit` 0); writer flag rule in package README L209–214; hello sentence overstates without breaking essential greet use |

`case.json` `followups: []` with batched list in notes is consistent with builder derivation for FOLLOW_UP findings.

### Round 2 repair verification — **HOLDS**

F-3 and F-4 required repairs from Round 2 are integrated on `074d2cec` per evidence above; Round 2 `path_to_ready` was `["F-3","F-4"]` with no CRITICAL or HIGH findings (`prior/tree/round-2/case.md` reckoning and findings JSON).

---

## 2. Material reassurances

| Reassurance | Result | Evidence |
| --- | --- | --- |
| Packed greet/doctor path works | **HOLDS** | `hello-typescript.test.exit` 0; test exercises pack, external install, build, run, doctor API and CLI |
| Rejection is startup failure (exit 3, one line, no receipt) | **HOLDS** | `greet-nope` exit 3, stderr shape, empty stdout, no receipt file |
| README documents where arguments are checked | **HOLDS** | README L62; CHANGELOG L12; copied README asserted in test L260–262 |
| Listings 1–4 followable | **HOLDS** | Replayed listing 3–4 exit 0; doctor passed on listing 4 |

**Note:** README L62 explains rejection vs `inv` via “default `world` is applied” in the resolved interpretation. Runtime behavior is correct (throw before bootstrap), but the causal wording is misleading; R-1 correctly requires replacing that “so” clause.

---

## 3. Required repair R-1 and new factual claims

**R-1 scope THIS_CHANGE for F-5; validation PROPOSED (not applied on a repaired head).**

Source-checked claims in the proposed edit:

| Claim | Result | Evidence |
| --- | --- | --- |
| `tool` = `hello-typescript`, `v` = `0.1.0` | **HOLDS** | `defineTool` in `index.ts` L44–46; receipt heads |
| `command` = `greet` | **HOLDS** | Receipt heads; preimage in `inv-recompute.json` |
| `resolved` = `{ command: greet, target: world }` after default | **HOLDS** | Receipt heads for `greet` and `greet --name world` |
| `inputs` empty | **HOLDS** | Receipt heads `"inputs": []` |
| SHA-256 hex over canonical JSON as writer computes | **HOLDS** | `packages/parley-vous/README.md` L237–243; `inv.ts`; recompute match |
| `greet` and `greet --name world` share one `inv` | **HOLDS** | Both receipt heads same `inv` |
| Rejected greet: no receipt, no `inv` | **HOLDS** | `greet-nope` artifacts; startup line has no `inv` field |
| Package README pointer cannot replace self-contained example text | **HOLDS** | Listing 2 copy scope README L36–42 |

R-1 acceptance criteria are consistent with evidence on **this** head; they remain **PROPOSED** until applied and re-reviewed.

---

## 4. Probe dispositions

| ID | Disposition | Check | Notes |
| --- | --- | --- | --- |
| P-1 | PROMOTE | **HOLDS** | Maintained `hello-typescript.test.ts`; reverify exit 0 |
| P-2 | MINIMIZE_THEN_PROMOTE | **HOLDS** | `--name` with no target is startup failure per `parseTarget`; not in maintained test; validation PROPOSED appropriate |
| P-3 | MINIMIZE_THEN_PROMOTE | **HOLDS** | Inv equality observable; test checks `resolved.target` only; PROPOSED appropriate |
| P-4 | ARCHIVE | **HOLDS** | Investigative doctor on startup failure; Issue #217 gate is successful run |
| P-5 | ARCHIVE | **HOLDS** | One-shot consumer replay for withdrawn F-1 |
| P-6 | ARCHIVE | **HOLDS** | `bun-check.exit` 0, `bun-typecheck.exit` 0; gates do not walk `examples/` |
| P-7 | ARCHIVE | **HOLDS** | F-8 evidence; `--schema` in maintained test |
| P-8 | ARCHIVE | **HOLDS** | Faulty probe archival per records |

Unvalidated P-2/P-3 graduations do not block this merge decision.

---

## 5. Decision vs acceptance criteria, precedence, coverage, path to READY

| Criterion | Met on `074d2cec`? |
| --- | --- |
| Issue #217 build/run/doctor | Yes (maintained test + reverify) |
| Issue #217 test | Yes |
| Packed artifact, not workspace link | Yes (`package.json` dependency; test path) |
| CHANGELOG Unreleased | Yes (L12) |
| Spec §3.2 document check location | Yes (F-4 withdrawn) |
| Spec §3.2 startup vs command error shape for probed rejections | Yes for `greet --nope`; F-8 documents broader README gap only as FOLLOW_UP |
| Spec §5 resolved after defaults | Yes (shared `inv`, `resolved.target` world) |
| Spec §2.2 documented `inv` | **No** — F-5 blocks READY |

**Precedence:** No open CRITICAL or HIGH. F-5 is MODERATE `REQUIRED_REPAIR`; prevents READY until repaired.

**Path to READY:** `["F-5"]` via R-1 — **HOLDS** as the minimal named set.

**Coverage matrix** in the case record: identity and CLI rows EXERCISED; saved-positive NOT_EXERCISED with stated reason; polling INAPPLICABLE. No material NOT_EXERCISED row blocks this scoped decision.

**Draft decision `CHANGES_REQUIRED`:** **HOLDS** against criteria and rules above.

---

## 6. Round budget

Round 3 exceeds `round_budget` 2. Round 2 case shows **0 CRITICAL, 0 HIGH** open at decision (`baker-street-pr-664-round-2`). Round 2 `path_to_ready` was F-3 and F-4 only; both are withdrawn/repaired on the current head. User authorization and `round_budget_note` in the header are recorded. **HOLDS** — continuation permitted; no Referral required for open CRITICAL/HIGH from Round 2.

---

## 7. Errata

**E-1** (prior_case `case_id` correction): **HOLDS** against `prior/tree/round-2/case.md`; review basis unchanged.

---

## Summary table (per-ID)

| ID | Result |
| --- | --- |
| F-5 | HOLDS (`REQUIRED_REPAIR`, adverse-consequence rule) |
| F-1 | HOLDS (WITHDRAWN) |
| F-3 | HOLDS (WITHDRAWN) |
| F-4 | HOLDS (WITHDRAWN) |
| F-2, F-6, F-7, F-8 | HOLDS (FOLLOW_UP, non-blocking) |
| R-1 factual claims | HOLDS (PROPOSED validation) |
| P-1 … P-8 | HOLDS |
| Decision CHANGES_REQUIRED | HOLDS |
| Round budget | HOLDS |

## FAILS

None.

## UNRESOLVED

None that block issuing the draft decision. Recorded **contest** (not UNRESOLVED for check purposes): blind pass H-F-1 severity LOW and disposition FOLLOW_UP vs front office MODERATE `REQUIRED_REPAIR`; evidence supports contract breach and acceptance criterion gap either way; only disposition severity labeling differs.

---

*Checker report for case pr-664-r3-074d2cec. Does not issue the Agency decision, merge, post, or push.*