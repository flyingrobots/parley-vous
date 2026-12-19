# Watson recall — pr-658-r2

**Recall basis:** Same Task context that authored `WATSON_FIRST.md` (frozen unchanged). This pass read sibling testimony, front-office and Moriarty/Holmes probe artifacts, and reconciles with front-office provisional execution notes (full clone at `b241259a` with staged Wasm core: `bun test` 2112 pass / 0 fail / 11 skip; `bun run check` and `bun run typecheck` pass; runner-schemas suite pass; protocol path diff empty).

**Phase:** recall (Repair Menu and Probe Triage only). **No Agency merge decision.**

---

## Recall findings (W-F-n)

| ID | Related | Status | Severity | Origin | Disposition | Basis |
| --- | --- | --- | --- | --- | --- | --- |
| **W-F-1** | M-F-1, W-O-3 (partial), acceptance RFC §5 | CONFIRMED | MODERATE | INTRODUCED | REQUIRED_REPAIR (documentation) | Moriarty **M-A-3**, **M-A-7**; SOURCE |
| **W-F-2** | M-F-2 | CONFIRMED | LOW | INTRODUCED | FOLLOW_UP | Moriarty **M-A-3** |
| **W-F-3** | M-F-3, W-O-4 | CONFIRMED | INFORMATIONAL | UNKNOWN | ACCEPTED | Moriarty **M-A-3**; WATSON_FIRST W-O-4 |
| **W-F-4** | M-F-4 | CONFIRMED | INFORMATIONAL | INTRODUCED | ACCEPTED | Moriarty **M-A-3**; spec §4.5 open records |
| **W-F-5** | H-F-2, W-O-1 | CONFIRMED | INFORMATIONAL | INTRODUCED | FOLLOW_UP | SOURCE `pr-body.json` |
| **W-F-6** | W-O-5 | CONFIRMED | LOW | INTRODUCED | FOLLOW_UP | WATSON_FIRST; SOURCE fixtures |
| **W-F-7** | W-O-6, H-C-10 | CONFIRMED | INFORMATIONAL | INTRODUCED | FOLLOW_UP | WATSON_FIRST; REPORTED front-office `bun test` |
| **W-F-8** | W-O-8 | CONFIRMED | LOW | INTRODUCED | FOLLOW_UP | WATSON_FIRST; SOURCE schema vs README |
| **W-F-9** | H-F-1 | CONFIRMED | UNKNOWN | N/A | ACCEPTED | Holmes **H-A-2** vs REPORTED CI / front-office clone |
| **W-F-10** | W-O-2 | CONFIRMED | INFORMATIONAL | EXPOSED | FOLLOW_UP | SOURCE `pr-reviews.json`; Holmes H-C-6–9 |

### W-F-1 — Schema validation does not close RFC §5 byte accounting and range geometry

**Impact chain:** Schema consumer or Phase 0 fixture author treats strict Ajv validation on `parley_runner.artifact` as enforcing RFC §5 identities and the 20 MiB worked-example range layout → accepts records with mismatched `gap.omitted_bytes` vs `counts.omitted_bytes`, wrong tail range, `artifact.bytes` ≠ `retained_bytes`, or `sanitized_bytes` ≠ `retained_bytes + omitted_bytes` when `omitted_bytes` is 0 (`counterexamples.stdout.json`, `counterexamples-extra.stdout.json`) → compatibility fixtures and readers may encode impossible capture metadata despite green shipped fixtures (**M-A-5** shows positives are consistent; negatives do not cover these cases).

**Decision relevance:** Case acceptance criteria name RFC §5 field contracts for the three records. Delivered tests satisfy **named** issue #628 negatives and positives; they do not prove full arithmetic closure. Without disclosure, the acceptance wording and topic README prose read stronger than the schema delivers.

### W-F-2 — Unobserved interruption may still set `drain_truncated: true`

**Impact chain:** Reader interpreting `interruption.observed: false` as “no interrupt evidence” → record still validates with `drain_truncated: true` (**M-A-3** `counter-unobserved-interrupt-drain-truncated`) → mis-ranks drain state vs RFC §4 interruption narrative.

### W-F-3 — Child `exit_code: 127` is not distinguishable from launch failure by shape alone

**Impact chain:** Consumer relies on schema alone to reject “fictional child exit on launch failure” → normal-shaped `exit_code: 127` validates (**M-A-3**). **Limits:** Issue acceptance and negatives cover forbidden launch fields and `kind: launch_failed`; RFC §4 stage metadata is out of band. Documented in WATSON_FIRST; not a schema bug by itself.

### W-F-4 — Inline bytes via non-forbidden property names

Typosquat such as `payload_base64` validates; forbidden keys are covered. **Accepted** per open envelope and positive `started-open-world-extra-field`.

### W-F-5 — PR body delivery checklist misleads maintainers

Unchecked RED/GREEN/calibration/Baker Street items vs green CI, thread comments, and front-office re-run (**H-F-2**, **W-O-1**).

### W-F-6 — JSONL fixture table format undocumented for Phase 0 authors

Authors cannot learn `name` / `oracle` / `record` / `check_core` from `docs/topics/runner-schemas/README.md` alone (**W-O-5**).

### W-F-7 — Verification section omits full-repo gate wording

Issue #628 acceptance names `bun test && bun run check && bun run typecheck`. Topic README cites only `bun test scripts/runner-schemas.test.ts` (**W-O-6**). Front-office clone run supports full `bun test` at this head; README still does not state equivalence.

### W-F-8 — `correlations` on completed has no README example

Consumers must read `parley_runner.completed.schema.json` while `links` on started is exemplified (**W-O-8**).

### W-F-9 — Local full `bun test` on sealed worktree failed; authoritative witness is CI / full clone

Holmes **H-A-2** inconclusive environment conflict. Not a product repair for this PR.

### W-F-10 — CodeRabbit review state stale on GitHub

`CHANGES_REQUESTED` at `a4de3672` while Holmes **H-C-6–9** support fixes on `b241259a`. Maintainers may wait on a bot that already addressed at head (**W-O-2**).

---

## Repair Menu (W-R-n)

Ordered by decision necessity, then yield. **Validation** is PROPOSED unless noted; no repairs were implemented in this recall pass.

### Required for adverse consequence (THIS_CHANGE)

#### W-R-1 — Document RFC §5 validation scope on `parley_runner.artifact`

| Field | Value |
| --- | --- |
| Finding IDs | W-F-1 |
| Type | DOC |
| Scope | THIS_CHANGE |
| Audience | Schema consumers; Phase 0 fixture authors; maintainers reading issue #628 / acceptance |
| Disposition | REQUIRED_REPAIR |
| Rationale | Without an explicit “what validation establishes” section, readers equate JSON Schema pass with full RFC §5 counter identities and range geometry. Moriarty counterexamples show that equivalence is false today. Case acceptance cites RFC §5 contracts; honesty about partial enforcement prevents wrong fixture and reader design. |
| Concrete edit | In `docs/topics/runner-schemas/README.md` (artifact section and/or new short **Validation scope** subsection): state that strict schema validation enforces field presence, disposition rules, forbidden inline carriers (`raw_bytes`, `sidecar`, `protocol_sidecar`), and shipped positive/negative fixtures; **does not** currently enforce: `sanitized_bytes = retained_bytes + omitted_bytes` when processing is complete, equality of `gap.omitted_bytes` and `counts.omitted_bytes`, `artifact.bytes` = `counts.retained_bytes`, or RFC §5 tail-range geometry beyond what fixtures exercise. Point to `runner/fixtures/` as the named acceptance witness for #628. |
| Dependencies | None |
| Acceptance check | Factual review: prose matches **M-A-3** / **M-A-7** surprise list; no claim that Ajv alone closes §5 arithmetic. |
| Validation | PROPOSED |

### Batched follow-ups (FOLLOW_UP)

#### W-R-2 — Tighten artifact schema for §5 arithmetic (optional contract closure)

| Field | Value |
| --- | --- |
| Finding IDs | W-F-1 |
| Type | CODE + TEST |
| Scope | FOLLOW_UP (may land same PR if owner chooses full §5 closure before merge) |
| Audience | Schema consumers; Phase 0 authors |
| Disposition | FOLLOW_UP |
| Rationale | Addresses root cause of W-F-1 beyond disclosure. Not strictly required if W-R-1 stands and #628 acceptance is read as fixture-bounded. |
| Concrete edit | Extend `parley_runner.artifact.schema.json` with `if`/`then` or documented equivalent for: gap/count consistency, `artifact.bytes` vs `retained_bytes`, sanitized sum when `counts.complete` (if modeled), and 20 MiB range geometry; add negative fixtures mirroring Moriarty counterexample IDs. |
| Dependencies | W-R-1 (or parallel: W-R-1 should not promise rules before they exist) |
| Acceptance check | New negatives fail Ajv; counterexample probes flip to non-surprise; `bun test scripts/runner-schemas.test.ts` green. |
| Validation | PROPOSED |

#### W-R-3 — Constrain `drain_truncated` when `interruption.observed` is false

| Field | Value |
| --- | --- |
| Finding IDs | W-F-2 |
| Type | CODE + TEST |
| Scope | FOLLOW_UP |
| Audience | Schema consumers |
| Disposition | FOLLOW_UP |
| Concrete edit | Add to `interruption.then.properties` in `parley_runner.completed.schema.json`: `drain_truncated: { const: false }` (or `not` if consistent with siblings); negative fixture `completed-unobserved-interrupt-drain-truncated`. |
| Acceptance check | Moriarty probe record fails validation. |
| Validation | PROPOSED |

#### W-R-4 — Update PR #658 body delivery checklist

| Field | Value |
| --- | --- |
| Finding IDs | W-F-5 |
| Type | PR_BODY |
| Scope | THIS_CHANGE (process; no protocol bytes) |
| Audience | Repository maintainers |
| Disposition | FOLLOW_UP |
| Rationale | Wrong action: maintainer believes RED/GREEN/calibration/Baker Street still outstanding. |
| Concrete edit | Check or annotate items to match commits `9b2addc4`, `a4de3672`, `b241259a`, CI run at head, and Baker Street round status; or add one line that verification lives in PR comments until checklist is updated. |
| Validation | PROPOSED |

#### W-R-5 — Document JSONL fixture row shape

| Field | Value |
| --- | --- |
| Finding IDs | W-F-6 |
| Type | DOC |
| Scope | FOLLOW_UP |
| Audience | Phase 0 fixture authors |
| Disposition | FOLLOW_UP |
| Concrete edit | Short subsection under **Verification** in `docs/topics/runner-schemas/README.md`: fields `name`, `oracle`, `record`, optional `check_core`; one minimal negative line example. |
| Validation | PROPOSED |

#### W-R-6 — Align verification commands with issue #628 acceptance

| Field | Value |
| --- | --- |
| Finding IDs | W-F-7 |
| Type | DOC |
| Scope | FOLLOW_UP |
| Audience | Maintainers |
| Disposition | FOLLOW_UP |
| Concrete edit | State that issue acceptance’s `bun test` is the repository root suite (includes `scripts/runner-schemas.test.ts`) alongside `bun run check` and `bun run typecheck`. |
| Validation | PROPOSED |

#### W-R-7 — Add completed example with `correlations`

| Field | Value |
| --- | --- |
| Finding IDs | W-F-8 |
| Type | DOC |
| Scope | FOLLOW_UP |
| Audience | Schema consumers |
| Disposition | FOLLOW_UP |
| Concrete edit | Optional fenced JSON under `parley_runner.completed` showing `correlations` with `correlated_with` + `basis` (parallel to started `links`). Doc test will validate if complete fence. |
| Validation | PROPOSED |

#### W-R-8 — Cross-link launch failure to protocol error records

| Field | Value |
| --- | --- |
| Finding IDs | W-F-3, W-O-4 |
| Type | DOC |
| Scope | FOLLOW_UP |
| Audience | Schema consumers |
| Disposition | FOLLOW_UP |
| Concrete edit | One sentence in completed section: launch failures are expressed via protocol `parley-vous.error` (cite spec / protocol schema path); `runner.completed` negatives forbid conflated shapes; schema cannot distinguish bare `exit_code: 127` from launch failure without stage metadata (**M-F-3**). |
| Validation | PROPOSED |

#### W-R-9 — Re-request or dismiss stale CodeRabbit review (process)

| Field | Value |
| --- | --- |
| Finding IDs | W-F-10 |
| Type | PR_BODY / process (no repo file required) |
| Scope | FOLLOW_UP |
| Audience | Maintainers |
| Disposition | FOLLOW_UP |
| Concrete edit | Re-run bot review on `b241259a` or maintainer note that inline threads were fixed per H-C-6–9. |
| Validation | PROPOSED |

#### W-R-10 — Exercise abridged/illustrative doc fences in runner README

| Field | Value |
| --- | --- |
| Finding IDs | Holmes H-C-8 |
| Type | TEST + DOC (minimal) |
| Scope | FOLLOW_UP |
| Audience | Maintainers; doc authors |
| Disposition | FOLLOW_UP |
| Rationale | Code paths for `abridged` / `illustrative` exist at `b241259a` but README has no such fences (Holmes limit). |
| Concrete edit | Add one `json abridged` and one `json illustrative` fence per `docs/workflows/check-examples/README.md` rules, or accept convention-only coverage in release notes. |
| Validation | PROPOSED |

### No repair menu item (accepted or N/A)

- **W-F-3**, **W-F-4**: semantic / open-envelope limits — **ACCEPTED**; W-R-8 optional clarity only.
- **W-F-9**: probe environment — **ACCEPTED**; use CI / front-office clone as gate witness.
- **Phase 1 runner**, **protocol SDL**, **#629/#630** writer fixtures: out of scope for this PR; Table 1 in runner-schemas README already signals Phase 0 follow-on.

---

## Per-audience “nothing to do?” check

| Audience | Must act on this PR? | What recall adds |
| --- | --- | --- |
| **Maintainers (merge)** | **Yes** for truthful contract story: **W-R-1** (required doc) unless explicitly accepting MODERATE gap with recorded basis. Optional hygiene: W-R-4, W-R-9. Gates at head: REPORTED green (Holmes CI, front-office clone); not re-run in Watson recall. |
| **Phase 0 fixture authors** | **Read** runner paths; **do not** assume schema closes §5 until W-R-2 or your fixtures encode arithmetic. **W-R-5** helps when authoring rows. |
| **Schema consumers** | **Yes** if you validate against these schemas: heed **W-R-1** scope; use protocol docs for launch failure (**W-R-8**); do not treat `1.0.0` as released protocol (**WATSON_FIRST** Table 1 footnote still authoritative). |

---

## Probe Triage (W-P-n)

| Probe ID | Originator | Intended contract | Disposition | Rationale | Linked repairs | Validation |
| --- | --- | --- | --- | --- | --- | --- |
| **W-P-1** | Holmes **H-A-1** / Moriarty **M-A-2** | #628 runner-schemas suite | **PROMOTE** | `scripts/runner-schemas.test.ts` is the maintained gate for runner drafts; passes on worktree and Moriarty scratch. | — | VALIDATED (EXECUTED logs) |
| **W-P-2** | Holmes **H-A-2** | Full `bun test` at head | **ARCHIVE** | Worktree mass failure vs CI/front-office clone success → faulty local oracle (**W-F-9**, **H-F-1**). Investigative only. | — | ARCHIVED |
| **W-P-3** | Holmes **H-A-3** / archive scratch | Repo gates without `.git` | **ARCHIVE** | **H-F-3**: not a gate environment. | — | ARCHIVED |
| **W-P-4** | Moriarty **M-A-3**, **M-A-7** (`counterexamples*.mjs`) | RFC §5/§4 beyond shipped negatives | **MINIMIZE_THEN_PROMOTE** | Extract minimal negative fixtures per surprise ID; target runner-schemas suite or sibling `scripts/runner-rfc-artifact.test.ts` if split. Until promoted, **RETAIN_IN_SPECIALIZED_SUITE** under `evidence/moriarty/scratch/probes/` or `scripts/` if adopted. | W-R-2, W-R-3 | PROPOSED |
| **W-P-5** | Moriarty **M-A-4** (`run-negative-fixtures.mjs`) | Shipped negatives fail | **ARCHIVE** | Replay confirmed 0 leaks; redundancy with **W-P-1**. | — | ARCHIVED |
| **W-P-6** | Moriarty **M-A-5** (`run-positive-rfc-audit.mjs`) | Positive artifact RFC geometry | **MINIMIZE_THEN_PROMOTE** | Keep as regression oracle when W-R-2 adds rules; else archive after promotion. | W-R-2 | PROPOSED |
| **W-P-7** | Moriarty **M-A-6** | Protocol path isolation | **ARCHIVE** | Empty diff; one-shot confirmation (**H-C-1**). | — | ARCHIVED |
| **W-P-8** | Moriarty **M-A-8** | `bun run check` | **ARCHIVE** | Green gate witness on scratch. | — | ARCHIVED |
| **W-P-9** | Moriarty **M-A-9** | `bun run typecheck` on scratch | **ARCHIVE** | **BLOCKED** missing `@flyingrobots/secret-shapes` in symlink layout — setup failure, not diagnostic RED (**errata** pattern like **E-M-1**). | — | ARCHIVED (faulty setup) |
| **W-P-10** | Moriarty **E-M-1** first counterexample runs | — | **ARCHIVE** | Wrong cwd/formats; superseded by rerun (**errata-probes.md**). | — | ARCHIVED |
| **W-P-11** | Front-office `clone-bun-test-packed` | Full `bun test` at `b241259a` with Wasm pack | **ARCHIVE** | Authoritative gate **REPORTED** (2112 pass); retain log as case evidence, not a new maintained test. | W-R-6 | REPORTED |
| **W-P-12** | Front-office `verify-head.mjs` | Head-level schema spot check | **ARCHIVE** | **BLOCKED**: wrong path `$TMPDIR/…` (ENOENT); faulty probe (**verify-head.stderr.txt**). | — | ARCHIVED (faulty setup) |
| **W-P-13** | Holmes worktree `bun run check` / `typecheck` | Issue #628 gates | **ARCHIVE** | Green one-shot witnesses; covered by **W-P-1** + **W-P-11**. | — | ARCHIVED |

**Promotion note:** Before **W-P-4** / **W-P-6** graduate, each minimized test must fail on `b241259a` for the intended defect (mutation or counterexample record) and pass only after W-R-2/W-R-3 land — not claimed here.

---

## Limits

- Recall did not execute probes; triage and REQUIRED_REPAIR for W-R-1 rest on SOURCE + REPORTED + Moriarty/Holmes EXECUTED artifacts.
- No CODE / TEST repairs validated in this pass.
- Agency READY / CHANGES_REQUIRED decision belongs to front office and checker, not this document.

---

*Recall testimony for pr-658-r2. `WATSON_FIRST.md` remains frozen.*