# MORIARTY.md

Case `bs-2026-12-18-pr-658-r1`. Phase: initial inquiry. Role: Moriarty. `plain: false`.

The schemas compile, the named fixtures behave, and the protocol catalog stays untouched. The remaining question is narrower: which RFC 0002 obligations these draft schemas actually refuse, and which they merely describe.

This testimony issues no case verdict, Repair Menu, probe-graduation decision, or decision check.

## 1. Execution and isolation basis

| Item | Observed |
| --- | --- |
| Case / retrieval | `bs-2026-12-18-pr-658-r1`; work begun 2026-12-18T23:15:44-08:00 |
| Subject | `$TMPDIR/…` read-only; HEAD `b241259a2dcdb696a19b5408030efa4694fc69d8`; tree `94c85b259184b4bcf025c5fe39bafa2f367aba6d`; `git status --porcelain -uall` empty at start and after inquiry |
| Base / merge-base | `5fb0610292e3b1df5b6cf64ea7dcb258432e4891` |
| GitHub | PR `flyingrobots/parley-vous#658` head matches sealed SHA; body SHA-256 `ae58c4aef88d05a6099b6a6ba2f0423dabf62bb9091bf325bdf86c769d5d76ec` matched; issue `#628` OPEN. Author `flyingrobots`. Saved: `evidence/github/pr-658.json` SHA-256 `6b2990f9c5ee7369113a9387d088aba096be31e68537d7b9620f735ec1451fad`; `evidence/github/issue-628.json` SHA-256 `94c942243ee8345f35dbc0c7b3e40fa6ee3fc6372303251b26cf483f248617fd` |
| RFC 0002 | SHA-256 `f2c8d289a64dd359a5a957e3b8ac90fa95c422afc4978bf72b1297f0e75f2503` matched sealed basis |
| Writes | Only `$TMPDIR/…` and `$TMPDIR/…` |
| Scratch | `git clone --no-hardlinks $TMPDIR/…` plus copied `node_modules`. Clone `origin/main` was first `f8fa544c8a8e7eca2f3d21e86fc087c46e3e45d3` (source local `main`); reset in the clone only to sealed `origin/main` `5fb0610292e3b1df5b6cf64ea7dcb258432e4891` |
| Network | GitHub read via `gh` with login-home prefix. No push, comment, or credential inspection |
| Runtime observed | bun 1.4.5; git 2.56.1; Python 3.9.6 (`/usr/bin/python3`). Packet listed Python 3.13.15; this inquiry used 3.9.6 |
| Isolation | No container sandbox. Scratch is a fair copy, not a sandbox. Unbounded `bun install` / lifecycle hooks were not run |
| Shared Git | `$TMPDIR/…` is a worktree of `~/git/parley-vous/.git`. User checkout was not mutated |
| Sibling testimony | Not read. Packets for other roles were left unopened |
| Prior knowledge | Workspace memory of protocol §4.7 named formats and repository layout; live bytes were re-read from the sealed tree |
| Stateful review | Packet omitted `references/stateful-code-review.md`. User instruction: report that as a setup limitation if polling/identity/recovery code is in scope. Changed files are schemas, fixtures, a validation suite, and docs. No polling, retry, saved-receipt reader, or recovery-command implementation is in the diff. Stateful matrix: INAPPLICABLE for this change. The omitted reference remains a packet limitation, unused because the in-scope code does not trigger it |

Material source hashes: `evidence/source-hashes/material.json` SHA-256 `0ea595402f270287a40d2f27e3ca12eb96144904e2a9ba8a432af1e1963c876e`.

Commands that write used the clone. The sealed worktree remained at the sealed HEAD with a clean porcelain status.

## 2. What was read

SOURCE: RFC 0002 §§3–7; ADR 0012; spec v0.3 §§1.3, 4.5, 4.7; issue `#628`; PR `#658` body and file list; `runner/schemas/*.schema.json`; `runner/fixtures/*.jsonl`; `scripts/runner-schemas.test.ts`; `docs/topics/runner-schemas/README.md`; `docs/README.md` index row; `packages/parley-vous/src/write/check.ts` format stub; core `WRITER_KEYWORDS`; `scripts/check-examples.ts` tool-owned skip; `generated/manifest.json` (no `parley_runner`); protocol `schemas/` listing (17 `*.schema.json`).

EXECUTED probes and gates are listed under attempts. GitHub CI success on the PR is REPORTED from `gh pr view`, not re-executed here.

## 3. Attempts

### M-A-1 Protocol catalog isolation

- Hypothesis: runner schemas leaked into `schemas/`, the SDL, `generated/`, or `CHANGELOG.md`.
- Contract: issue `#628`; ADR 0012 keep 17 protocol schemas unchanged.
- Method: `git diff --stat 5fb06102...HEAD -- schemas/ spec/parley-vous.graphql generated/ CHANGELOG.md` on the clone; `rg parley_runner generated/manifest.json generated/parley-vous.schema.json`.
- Oracle: empty diff; no `parley_runner` hits.
- Outcome: NOT_REPRODUCED.
- Basis: EXECUTED + SOURCE.
- Artifacts: `evidence/gates/isolation-diff.stdout.txt` empty; SOURCE grep found no `parley_runner` in the manifest or bundle.
- Limits: isolation test in the suite only searches names containing `parley_runner`. Git diff is the stronger check for this change set.

### M-A-2 Named acceptance fixtures and suite

- Hypothesis: positive/negative tables or the suite fail the issue’s named cases.
- Contract: issue `#628` acceptance and test plan.
- Method: SOURCE inventory of fixture names; EXECUTED `bun test scripts/runner-schemas.test.ts` in the clone.
- Oracle: suite exit 0; named positives present: started; artifact retained, truncated-with-gap as retained+gap, discarded, disabled, unavailable; completed exit 0, exit 3, fatal signal, handled interrupt; edges 16 MiB / 16 MiB+1 / non-UTF-8 redacted arg / omitted Git probes; negatives missing digest, absolute/`..` path, launch failure claiming child exit, unknown link relation, omitted_bytes without loss reasons.
- Outcome: NOT_REPRODUCED. 11 pass, 0 fail, exit 0.
- Basis: EXECUTED.
- Artifacts: `evidence/gates/runner-schemas-test.stderr.txt` (Bun writes test results to stderr); meta exit 0.
- Limits: passing fixtures do not prove the schema rejects every RFC-inconsistent record.

Fixture names (SOURCE): started positive 4 / negative 9; artifact positive 8 / negative 16; completed positive 5 / negative 12. Truncation is `disposition: retained` plus `gap`, not a fourth disposition enum. That matches RFC 0002 §5 head/tail retention, despite issue wording “truncated-with-gap”.

### M-A-3 Strict 2020-12, pins, openness, writer subset, §4.7 formats

- Hypothesis: schemas fail compile, pin, openness, subset, or named-format claims.
- Contract: issue compile/pin; spec §4.5 open except `_schema`; §4.7 named formats; PR/docs writer subset no `pattern`/`$ref`/`$defs`.
- Method: SOURCE schema read; suite compile test; independent Ajv probe with hand-written §4.7 checkers.
- Oracle: `$id` under `/runner/schemas/`; `_schema.additionalProperties: false`; only `_schema` closed; no `pattern`/`$ref`/`$defs`.
- Outcome: NOT_REPRODUCED for those claims.
- Basis: SOURCE + EXECUTED (`M-A-2`, `M-A-6`).
- Limits: Ajv format enforcement depends on the suite registering real format functions. Default Ajv would ignore unknown formats. The suite does register them (`scripts/runner-schemas.test.ts` `#L183-L198`).

### M-A-4 Docs examples and `bun run check` / `typecheck`

- Hypothesis: docs examples are invalid, or repository gates fail.
- Contract: issue docs note; `bun run check` and `bun run typecheck` pass.
- Method: SOURCE doc read; EXECUTED clone `bun run check`; EXECUTED clone `bun run typecheck` after repairing nested workspace `node_modules`.
- Outcome: NOT_REPRODUCED for check and typecheck after setup repair. Docs examples validated by the runner suite. `bun run check` skips the three `parley_runner.*` fences as `tool_owned` (`scripts/check-examples.ts` `#L139`); docs correctly point verification at `bun test scripts/runner-schemas.test.ts`.
- Basis: EXECUTED.
- Artifacts: `evidence/gates/bun-check.stdout.txt` summary `passed: true`; typecheck rerun exit 0, empty stdout.
- Faulty setup: first typecheck exit 1 because the clone lacked `packages/parley-vous/node_modules`. Preserved as `evidence/gates/bun-typecheck.setup-fail.*`. Not a product failure.

### M-A-5 Full `bun test`

- Hypothesis: issue gate `bun test` fails on this head.
- Method: clone `bun test` twice.
- Outcome: INCONCLUSIVE as a product result. Both runs: 1045 pass, 11 skip, 1067 fail, exit 1. Runner schema tests inside those runs passed. Failures include missing bundled `packages/parley-vous/core/parley-vous.wasm` (`CoreIdentityError`) and pack failure `The bundled module differs from its package's SHA-256`. SOURCE: sealed and clone lack staged `parley-vous.wasm`. Local `target/wasm32-unknown-unknown/wasm/parley_vous_wasm.wasm` SHA-256 `55b01056082c650cd1953450e8e48f14f8657ddc16654a6c803a785e054237c9` ≠ pin `80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4`. CI stages a verified module before `bun test` (REPORTED workflow). GitHub checks job SUCCESS is REPORTED, not locally reproduced.
- Basis: EXECUTED local failure; REPORTED CI success; SOURCE pin mismatch.
- Artifacts: `evidence/gates/bun-test.setup-fail.*`, `evidence/gates/bun-test.*`.
- Limits: this environment did not reproduce CI’s staged Wasm. Local full-suite RED is not diagnostic of `#628`.

### M-A-6 Independent Ajv / checkRecord attack probe

- Hypothesis: schemas accept records that violate named `#628` / RFC constraints.
- Method: `scratch/moriarty/probe-runner-schemas.ts` against clone schemas; Ajv 2020-12 strict plus independent format checkers; `checkRecord` as secondary oracle.
- Command: cwd `$TMPDIR/…`, `bun run probe-runner-schemas.ts`, exit 0.
- Outcome: mixed. Named negatives rejected by Ajv. Several RFC consistency records accepted. See findings and surviving safeguards below.
- Artifacts: `evidence/probes/probe-runner-schemas.ts` SHA-256 `b24e83ebe9b78e686347e3cbf732114b7efacfcadfc33d14ae9654474bde1536`; stdout SHA-256 `b1200f8892070796b68d09cb7f8c7aa52d9e660d0f93a23b9c34e9959c894c98`.
- Controls that held (Ajv false as required): started `exit_code`; unknown link; relative cwd; retained missing sha256; `..` and absolute artifact paths; omitted_bytes without loss_reasons; launch_failed kind; unobserved `signals_received`; extra `_schema` property; discarded `retained_bytes: 8`.

### M-A-7 Artifact counter/gap consistency probe

- Hypothesis: gap and counter fields can contradict RFC 0002 §5 and still validate.
- Method: `probe-consistency.ts`.
- Outcome: CONFIRMED_FINDING for missing gap on truncated retention is in M-A-6; this probe additionally showed Ajv accepts exact 16 MiB with a spurious gap, and `gap.omitted_bytes` disagreeing with `counts.omitted_bytes`.
- Artifacts: script SHA-256 `d8b082bb69224ddbfac0d9d47fe2ba1ed1b425638533cf1e3306ff012ff9effb`; stdout SHA-256 `2cdbf6765a9512be2d74fb4787c53d905e8a38edf1874d85bab487e4ab813136`.

### M-A-8 checkRecord format enforcement

- Hypothesis: `checkRecord` rejects §4.7 format failures the suite treats as negative.
- Contract: PR claim that positives and negatives pass Ajv and checkRecord; issue requires strict JSON Schema 2020-12.
- Method: same probe; compare Ajv vs `checkRecord` on relative cwd, `..` path, absolute path.
- Outcome: CONFIRMED_FINDING as a writer-checker limitation, not as an Ajv-suite miss. Ajv rejected; `checkRecord` accepted. SOURCE: `packages/parley-vous/src/write/check.ts` `#L33-L35` stubs Parley-vous formats as `() => true`. Suite marks those fixtures `check_core: false`.
- Basis: EXECUTED + SOURCE.
- Limits: pre-existing TypeScript writer behaviour. Core writer is documented to decide formats; core registration of these schemas was NOT_ATTEMPTED.

### M-A-9 Launch-failure indistinguishability

- Hypothesis: a completed record with child exit 127 is accepted, so a fictional launch-failure completion is schema-valid unless self-labelled.
- Outcome: NOT_REPRODUCED as a schema defect. Child 127 is a legal observed exit (RFC 0002 §4). Negatives reject self-declared `launch_failed` / `launch_error` / `stage: launch` / `kind: launch_failed`. Unlabelled completed-127 remains valid, as a real child 127 must.
- Basis: EXECUTED probe `atk-unlabeled-launch-exit-127`.

### M-A-10 Open-world raw-byte field names

- Hypothesis: forbidding `sidecar` and `raw_bytes` is enough to keep raw bytes out of JSON records.
- Outcome: NOT_REPRODUCED as a §4.5 violation. Extra `payload` / `bytes_b64` are accepted, which openness requires. Named forbidden fields still fail. Residual risk is writer discipline, not a closed-schema repair.
- Basis: EXECUTED.

### M-A-11 Stateful polling / recovery

- Outcome: NOT_ATTEMPTED as stateful execution. SOURCE found no such code in the changed set.

## 4. Findings

### M-F-1 Retained truncation can omit gap metadata

- Related claims/contracts: issue `#628` field contracts include gap metadata; RFC 0002 §5 “Even a one-byte excess creates a gap” and “Store the gap in metadata”; header acceptance criterion on RFC 0002 §5/§7 field contracts.
- Status: CONFIRMED
- Basis: EXECUTED, SOURCE
- Evidence: probe `atk-truncated-without-gap` Ajv true and checkRecord true (`evidence/probes/probe-runner-schemas.stdout.jsonl`). Schema `if` for `omitted_bytes >= 1` requires `loss_reasons` only (`repo:runner/schemas/parley_runner.artifact.schema.json#L236-L256@b241259a2dcdb696a19b5408030efa4694fc69d8`). Gap rules apply only when `gap` is present (`#L258-L277`). Positive fixture `artifact-truncated-16mib-plus-1-byte-gap` includes a gap; no negative requires the gap’s presence. RFC `repo:docs/rfc/0002-instrumented-command-runner.md#L122-L125@b241259a2dcdb696a19b5408030efa4694fc69d8`.
- Impact: a later writer/reader fixture or consumer validates a retained stream with `omitted_bytes: 1`, two ranges, and `truncated_budget`, but no `gap` → schema says valid → inspector cannot locate the omitted interval from metadata the RFC requires stored.
- Severity: MODERATE. Bounded evidence-fidelity hole in the draft artifact contract. Not a protocol-catalog break.
- Prevalence: any retained truncated record that omits `gap` while otherwise well-formed. Fixture tables do not currently emit that shape.
- Origin: INTRODUCED
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED in `docs/topics/runner-schemas/README.md`, which states gap consequences only when `gap` appears
- Disposition: REQUIRED_REPAIR if the case treats issue scope “gap metadata” as a schema rejection obligation; otherwise FOLLOW_UP. Decision relevance: merge-readiness against `#628` field-contract scope. Enumerated acceptance fixtures can still pass.
- Next check: add a negative fixture for retained + `omitted_bytes >= 1` + `truncated_budget` without `gap`, and decide whether `if` must require `gap`.

A related EXECUTED observation, not a separate finding: exact 16 MiB with `omitted_bytes: 0` still accepts a `gap` object (`exact-16mib-with-spurious-gap`), and `gap.omitted_bytes` need not equal `counts.omitted_bytes`. JSON Schema 2020-12 in this writer subset cannot express general integer equality; requiring `gap` when truncation loss is declared is expressible with `if`/`then`.

### M-F-2 Completed interruption can contradict observed termination

- Related claims/contracts: RFC 0002 §4 “Distinguish a forwarded interrupt from the termination actually observed. A child can catch an interrupt and exit normally.” Issue completed fields include interruption observations. Docs: interruption observations distinguish forwarded interrupt from observed termination.
- Status: CONFIRMED
- Basis: EXECUTED, SOURCE
- Evidence: probe `atk-handled-interrupt-as-signal-death` Ajv true: `termination.kind: signal` / `SIGINT` with `interruption.child_handled: true`. Schema `interruption` `#L80-L113@b241259a...` does not relate `child_handled` or `observed` to `termination.kind`. Positive fixture `completed-handled-interrupt` correctly pairs handled SIGINT with exit 0.
- Impact: a consumer trusting schema validity → accepts a record that both says the child handled SIGINT and died by SIGINT → mis-states the observed outcome RFC 0002 requires kept distinct.
- Severity: MODERATE if a reader treats schema-valid completed records as coherent observations; otherwise LOW documentation/schema tightness. Recorded as MODERATE because completed records exist to carry observed termination.
- Prevalence: only contradictory emitters; current fixtures do not include this shape.
- Origin: INTRODUCED
- Intentionality: UNKNOWN
- Disclosure: DISCLOSED as prose in the runner note; not enforced by the schema
- Disposition: FOLLOW_UP. Decision relevance: not one of the issue’s named negative fixtures; still a hole in “interruption observations” as a field contract.
- Next check: negative fixture `child_handled: true` with `termination.kind: signal`.

### M-F-3 TypeScript `checkRecord` does not decide §4.7 formats

- Related claims/contracts: spec §4.7 reader MUST treat format failures as invalid; PR/docs writer-subset and checkRecord validation; issue requires strict JSON Schema 2020-12, which the suite’s Ajv path does enforce.
- Status: CONFIRMED
- Basis: EXECUTED, SOURCE
- Evidence: `neg-relative-cwd`, `neg-dotdot-path`, `neg-absolute-path`: Ajv false, `checkRecord` true. `check.ts` `#L33-L35`. Suite `check_core: false` on those fixtures.
- Impact: a Phase 0 implementer who registers these schemas with TypeScript `checkRecord` alone → `../escape.log` or relative `cwd` accepted → path/cwd constraints in the draft schemas are not actually checked.
- Severity: MODERATE for any consumer that substitutes `checkRecord` for a format-aware validator. LOW for this PR’s Ajv suite, which does reject those fixtures.
- Prevalence: every format-bearing field on these schemas (`parley-vous-sha256`, `parley-vous-absolute-path`, `parley-vous-relative-path`).
- Origin: PRE_EXISTING writer stub; EXPOSED by these new format-bearing tool schemas.
- Intentionality: YES for the stub, documented in `check.ts`; UNKNOWN whether `#629`/`#630` intend to rely on `checkRecord` alone.
- Disclosure: DISCLOSED in `check.ts`; suite comments distinguish structural vs format negatives. PR GREEN commit message says checkRecord validation across positive and negative fixtures without the format exception.
- Disposition: FOLLOW_UP for this schema-only PR, provided Ajv remains the acceptance oracle. Decision relevance: `#629`/`#630` must not treat `checkRecord` as a §4.7 oracle.
- Next check: core writer format decision on these schemas; TypeScript path documented as non-oracular for formats.

No CRITICAL or HIGH finding is raised in this testimony.

## 5. Safeguards that held

Granting the PR its strongest reading: draft tool schemas, isolated from the 17 protocol schemas, compiling under strict 2020-12, pinning `_schema`, staying inside the core writer keyword subset, rejecting the issue’s named negatives under Ajv, and validating the named positives including 16 MiB, 16 MiB+1 with a 1-byte gap, non-UTF-8 redacted args, omitted Git probes, discarded/disabled/unavailable, exit 0/3, fatal signal, and handled interrupt. Those claims survived the methods above. Survival of named fixtures is not a proof that every RFC sentence is schema-enforced.

## 6. Faulty-probe corrections

1. Clone `bun run typecheck` first failed (`TS2307` missing `@flyingrobots/secret-shapes`) because nested `packages/parley-vous/node_modules` was not copied. Retracted as a product accusation. Rerun after copy: exit 0. Original logs retained as `bun-typecheck.setup-fail.*`.
2. Clone `bun test` failed 1067 tests. First run used Homebrew `cargo` without a usable wasm32 rebuild; second run used rustup toolchain PATH and still failed on missing/mismatched bundled Wasm pin. Retracted as a `#628` product failure. Runner schema tests passed inside both runs. CI success remains REPORTED only.
3. Probe expectations that treated open extra fields or child exit 127 as schema defects were corrected in the probe source before execution. Those cases are limits, not findings.

## 7. Limits and untried vectors

- Full local `bun test` was not reproduced in a CI-equivalent Wasm-staged environment.
- Core Rust writer/reader evaluation of these schemas was not executed.
- No `run_mutant.py` calibration; no mutation of schema `if`/`then` branches.
- Arithmetic equalities (`sanitized_bytes = retained_bytes + omitted_bytes`, `artifact.bytes = retained_bytes`, range lengths) were shown accepted when broken (`atk-count-equation-broken`, `atk-artifact-bytes-mismatch`, `atk-range-sum-mismatch`). They are recorded as limits: this JSON Schema subset cannot state general field-to-field integer equality. Writer/reader fixtures remain the honest enforcement point.
- `git.head_oid` is length-bounded, not hex-constrained; RFC 0002 does not name a format. Probe accepted a non-hex 40-character value.
- Unnamed extra fields can still carry raw bytes because §4.5 requires openness.
- Launch failure that emits an unlabelled completed-127 record is a process bug, not a schema-detectable one.
- `bun run check` does not validate `parley_runner.*` examples; the runner suite does.
- Python writer/checker and packaged consumers were not run.
- Docs claim “Raw stream bytes are never placed in protocol sidecars”; enforcement is name-based (`storage`, `sidecar`, `raw_bytes`).
- Packet runtime listed Python 3.13.15; observed 3.9.6.
- No sibling reports were consulted.

Untried, if a later round needs them: core `Declared` evaluation; negative fixture for missing gap; mutation removing the omitted_bytes `if`; format-aware TypeScript checker; CI-staged `bun test` replay.

## 8. Claims snapshot (investigator, not adjudication)

| ID | Proposition | Assessment | Basis |
| --- | --- | --- | --- |
| M-C-1 | Three draft schemas exist under `runner/schemas/` at `1.0.0` | SUPPORTED | SOURCE |
| M-C-2 | `git diff schemas/ spec/parley-vous.graphql generated/` empty | SUPPORTED | EXECUTED |
| M-C-3 | Schemas compile strict 2020-12 and pin `_schema.id`/`version` | SUPPORTED | EXECUTED |
| M-C-4 | Named positive and negative fixtures behave under Ajv | SUPPORTED | EXECUTED |
| M-C-5 | Schemas stay open except `_schema` and use only §4.7 format names | SUPPORTED | SOURCE + EXECUTED |
| M-C-6 | Writer subset: no `pattern`/`$ref`/`$defs` | SUPPORTED | SOURCE + EXECUTED suite |
| M-C-7 | Schema validation enforces RFC 0002 §5 gap storage on truncated retention | REFUTED | EXECUTED M-F-1 |
| M-C-8 | `checkRecord` enforces §4.7 formats on these schemas | REFUTED | EXECUTED M-F-3 |
| M-C-9 | Local full `bun test` passed in this inquiry | REFUTED as local execution; CI pass REPORTED only | EXECUTED / REPORTED |
| M-C-10 | `bun run check` and `bun run typecheck` passed on the repaired clone | SUPPORTED | EXECUTED |

The hinge that was supposed to keep truncation honest is the gap object. A well-formed truncated record can leave it off and still pass. That is a fact the later fixtures will have to live with, unless the schema is asked to refuse it.

