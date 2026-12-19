# Holmes inquiry — pr-658-r2

## Reading and execution basis

- **Packet:** `$TMPDIR/…` (plain voice; initial inquiries; no merge decision).
- **Sealed target:** `$TMPDIR/…` at `b241259a2dcdb696a19b5408030efa4694fc69d8` (verified with `git rev-parse HEAD`).
- **Front-office evidence:** `seal.json`, sealed snapshots under `evidence/front-office/sealed/`, `issue-628.json`, `pr-body.json`, `pr-comments.json`, `pr-reviews.json`, `pr-review-comments.json`.
- **Prior case:** not read (per header).
- **Sibling testimony:** not read (per header).
- **Reviewer basis:** fresh Task context; no author overlap on the Baker Street filing role; GitHub filing account is the PR author (noted in header).

### Source inspection

- Full PR diff range `5fb06102…b241259a`: 13 paths, all under `docs/`, `runner/`, `scripts/runner-schemas.test.ts` (no `schemas/`, `spec/parley-vous.graphql`, or `generated/`).
- Three runner schemas, six fixture tables, `docs/topics/runner-schemas/README.md`, ADR 0012 and RFC 0002 digests per `seal.json`.
- CodeRabbit review on PR head `a4de3672` (`pr-reviews.json`): three actionable items; inline thread on `signals_received` (`pr-review-comments.json`).
- Fix commit `b241259a` (sole commit after `a4de3672`): schema, one negative fixture line, test-suite edits (commit message lists three CodeRabbit items).

### Executed probes

Artifacts under `evidence/holmes/scratch/probes/` (command, cwd, stdout/stderr, exit recorded in each log).

| Probe | Cwd | Result |
| --- | --- | --- |
| `bun test scripts/runner-schemas.test.ts` | archived scratch + copied `node_modules` | exit 0, 11 pass (`runner-schemas.test.log`) |
| Same | sealed worktree `$TMPDIR/…` | exit 0, 11 pass (`worktree_runner-schemas.test.log`) |
| `bun run check` | sealed worktree | exit 0 (`worktree_bun_run_check.log`) |
| `bun run typecheck` | sealed worktree | exit 0 (`worktree_bun_run_typecheck.log`) |
| `bun test` (full suite) | sealed worktree | exit 1, 1045 pass / 1067 fail (`worktree_bun_test.log`); `git status --porcelain` empty afterward |
| `bun test` / `check` / `typecheck` | git-archive scratch (no `.git`, incomplete workspace) | not valid gate oracle; full `bun test` and `typecheck` fail for missing workspace wiring |

**Reported execution (not re-run here):** GitHub Actions run `50454683572` at head `b241259a2dcdb696a19b5408030efa4694fc69d8`, conclusion `success`, including job `checks` (repo `bun test` tier) and `cargo` (`gh pr checks 658`, 2026-12-19 UTC).

## Claims (H-C-n)

### H-C-1 — Protocol catalog unchanged for this PR

**Proposition:** `git diff 5fb06102…b241259a` touches no file under `schemas/`, `spec/parley-vous.graphql`, or `generated/`.

**Assessment:** SUPPORTED  
**Basis:** SOURCE (`git diff --name-only`, empty for those paths); REPORTED (`seal.json` `protocol_diff_names`).

### H-C-2 — Seventeen protocol schemas remain; runner schemas are separate

**Proposition:** `schemas/` still has exactly 17 `*.schema.json` files and `generated/manifest.json` lists 17 protocol keys; runner drafts live only under `runner/schemas/`.

**Assessment:** SUPPORTED  
**Basis:** SOURCE (count at sealed head).

### H-C-3 — Issue 628 fixture coverage (named acceptance cases)

**Proposition:** Positive fixtures cover started (Git + non-Git), artifact dispositions (retained, truncated+gap, discarded, disabled, unavailable), completed (exit 0, exit 3, SIGTERM, handled SIGINT). Negative fixtures include launch-failure-as-child-exit, missing digest on retained artifact, omitted loss reasons when `omitted_bytes` > 0, protocol sidecar / inline raw bytes rejection.

**Assessment:** SUPPORTED  
**Basis:** SOURCE (`runner/fixtures/*.jsonl` names and `oracle` fields; counts: started 4+/9−, artifact 8+/16−, completed 5+/12−).

### H-C-4 — Schemas pin `_schema.id` / `_schema.version` and compile under strict 2020-12 with writer subset

**Proposition:** Each runner schema pins `event`, envelope fields, const `_schema` stamp, uses only declared writer keywords, and passes the suite’s Ajv meta-validation and `schemaSubsetGap` checks.

**Assessment:** SUPPORTED for the three schemas  
**Basis:** SOURCE (`scripts/runner-schemas.test.ts` structure); EXECUTED (worktree `runner-schemas` suite pass).

### H-C-5 — RFC 0002 §5 / §7 field contracts reflected in artifact and completed shapes

**Proposition:** Artifact schema encodes four byte counters, ranges, gap, loss reasons, digest only when retained, forbids `storage: protocol_sidecar` and inline `raw_bytes` / `sidecar`; completed schema forbids launch-failure fields on `runner.completed`, tags termination as exit_code vs signal, and constrains interruption when `observed` is false.

**Assessment:** SUPPORTED at schema+fixture level  
**Basis:** SOURCE (`parley_runner.artifact.schema.json`, `parley_runner.completed.schema.json`, matching fixtures).  
**Limits:** Full RFC prose not line-audited; no independent Phase 0 writer/reader fixture run (#629/#630).

### H-C-6 — CodeRabbit finding 1: reject `signals_received` when `interruption.observed` is false

**Proposition:** At `b241259a`, `parley_runner.completed` forbids `signals_received` in the `interruption.then` branch when `observed` is false, with negative fixture `completed-unobserved-interrupt-with-signals` failing Ajv and `checkRecord`.

**Assessment:** SUPPORTED  
**Basis:** SOURCE (schema diff vs `a4de3672`, fixture line 12 in `completed.negative.jsonl`); EXECUTED (runner-schemas negative loop).

### H-C-7 — CodeRabbit finding 2: manifest isolation checks basenames

**Proposition:** At `b241259a`, isolation test filters manifest keys by `basename(k).startsWith("parley_runner")` as well as `k.includes("parley_runner")`, not only `k.startsWith("parley_runner")`.

**Assessment:** SUPPORTED  
**Basis:** SOURCE (`git show a4de3672:scripts/runner-schemas.test.ts` vs current lines 244–247); EXECUTED (isolation test pass).

### H-C-8 — CodeRabbit finding 3: abridged/illustrative fences and `RegExp.exec`

**Proposition:** At `b241259a`, the doc-example test captures fence labels, skips `abridged` bodies before `JSON.parse`, skips schema validation for `illustrative`, and uses `String.prototype.match` on fence open lines instead of `RegExp.prototype.exec`.

**Assessment:** SUPPORTED  
**Basis:** SOURCE (`scripts/runner-schemas.test.ts` lines 361–404; no `.exec(` in file; pre-fix `a4de3672` used `.exec` and had no label handling).  
**Limits:** `docs/topics/runner-schemas/README.md` currently has no `abridged`/`illustrative` fences; behavior is convention-aligned but not exercised by doc content on this head.

### H-C-9 — Author claim: `b241259a` closes all three CodeRabbit findings from `a4de3672`

**Assessment:** SUPPORTED  
**Basis:** INFERENCE from H-C-6, H-C-7, H-C-8; REPORTED (author PR comment, fix commit message).

### H-C-10 — Repository gates required by issue 628 acceptance

**Proposition:** `bun run check`, `bun run typecheck`, and `scripts/runner-schemas.test.ts` pass at sealed head; full `bun test` passes.

**Assessment:** PARTIAL — check, typecheck, and runner-schemas SUPPORTED (EXECUTED on worktree); full `bun test` UNRESOLVED locally, SUPPORTED via REPORTED CI at same head SHA.  
**Limits:** Local full-suite probe is not a reliable oracle on this host (see H-F-1).

### H-C-11 — ADR 0012 RFC digest

**Proposition:** ADR 0012 accepted RFC SHA-256 matches sealed RFC file.

**Assessment:** SUPPORTED  
**Basis:** REPORTED (`seal.json` `adr_claims_rfc_digest_match`); SOURCE (ADR header cites same digest).

## Findings (H-F-n)

### H-F-1 — Local full `bun test` probe does not match CI

**Status:** CONFIRMED (probe outcome only)  
**Severity:** UNKNOWN (product impact)  
**Basis:** EXECUTED  
**Related claims:** H-C-10  
**Impact:** If local failures reproduced the product state at `b241259a`, issue 628 acceptance (“`bun test` passes”) would fail; CI at the same head reports success, so the conflict is probe/setup, not established product regression from this PR.  
**Origin:** UNKNOWN  
**Disposition:** INVESTIGATE (checker / CI log reconciliation if local reproduction is needed)  
**Decision relevance:** Decision-critical acceptance names full `bun test`; this case did not EXECUTE a passing full suite locally.

### H-F-2 — PR body delivery checklist out of date

**Status:** CONFIRMED  
**Severity:** INFORMATIONAL  
**Basis:** SOURCE (`pr-body.json`)  
**Impact:** Checklist still shows RED/GREEN commits, calibration, footprint, and Baker Street `READY` unchecked while implementation and CI are green at `b241259a`. Maintainers may misread delivery state.  
**Disposition:** FOLLOW_UP (PR_BODY / process hygiene)  
**Decision relevance:** Does not by itself refute schema contracts; affects human tracking of TDD narrative.

### H-F-3 — Archive-only scratch is a weak gate oracle

**Status:** CONFIRMED  
**Severity:** INFORMATIONAL  
**Basis:** EXECUTED (`scratch/probes/bun_test.log`, `bun_run_typecheck.log`)  
**Impact:** `git archive` copy without `.git` and full workspace install misleads if treated as repository gate.  
**Disposition:** ACCEPTED (method limit)  
**Decision relevance:** Explains why worktree probes were used for check/typecheck/runner-schemas.

## Omissions

- No byte-for-byte read of RFC 0002 §5 and §7 against every schema keyword (fixtures and tests used as contract witnesses).
- Phase 1 runner implementation, Rust crate, and Wesley integration (explicitly out of scope).
- Watson / Moriarty testimony and prior `pr-658` case file.
- `bun run generate:check` and Docker generate job (not named in Holmes task beyond CI report).
- Mutation calibration (deliberate fault injection) for the three CodeRabbit fixes beyond negative fixtures already in tree.

## Coverage limits

- **Full `bun test`:** EXECUTED once on sealed worktree; failed with mass wasm/conformance failures; CI at identical head passes — treat local full run as **BLOCKED/weak oracle** unless environment is aligned with `checks` job.
- **Stateful-code-review matrix:** Repository-conventions row partially met via `bun run check` (example checker abridged/illustrative rules) and runner doc test; no polling/retry/readiness lifecycle code in this PR — other rows INAPPLICABLE.
- **Blind held-out evaluation:** Not applicable to this scoped schema/fixture change.

## Next checks (for front office / checker)

1. Treat GitHub `checks` job log at run `50454683572` as the authoritative full `bun test` witness unless a maintainer reproduces green locally on a full clone at `b241259a`.
2. Optional: add labeled `abridged`/`illustrative` fences to runner README and confirm doc test skips/parse-only paths (H-C-8 currently convention-only).
3. Update PR body checklist or footnote comment to match delivered state (H-F-2).
4. Decision check: sample SUPPORTED claims per records if `--cross-examine` is commissioned.

## Attempts (summary)

| ID | Hypothesis | Outcome | Artifacts |
| --- | --- | --- | --- |
| H-A-1 | Runner-schemas suite validates #628 contracts | CONFIRMED_FINDING (supports H-C-4–8) | `worktree_runner-schemas.test.log` |
| H-A-2 | Full bun test passes at head on worktree | INCONCLUSIVE / environment conflict | `worktree_bun_test.log` vs CI REPORTED |
| H-A-3 | Archive scratch equals gate environment | NOT_REPRODUCED as gate | `scratch/probes/bun_test.log` |