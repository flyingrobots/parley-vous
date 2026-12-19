# HOLMES.md — bs-2026-12-18-pr-658-r1

Initial inquiry only. No case decision, Repair Menu, or decision check.

The fixtures keep the promises they name. Several RFC counter relations still validate when they should not.

## Reading and execution basis

| Field | Value |
| --- | --- |
| Case ID | `bs-2026-12-18-pr-658-r1` |
| Role | Holmes |
| Phase | `initial-inquiry` |
| Timestamp | 2026-12-18T23:24:19-08:00 |
| Target | `flyingrobots/parley-vous` PR #658, issue #628, sealed worktree `$TMPDIR/…` |
| Reviewed head | `b241259a2dcdb696a19b5408030efa4694fc69d8` |
| Tree | `94c85b259184b4bcf025c5fe39bafa2f367aba6d` |
| Base / merge-base | `5fb0610292e3b1df5b6cf64ea7dcb258432e4891` |
| Review basis | `FULL` |
| Write directory | `$TMPDIR/…` |
| Voice | `plain: false`; records below are literal |
| Author overlap | PR commits authored by `flyingrobots`. This reviewer did not author the candidate. |
| Sibling testimony | Not read. |

### What I read

- Packet `$TMPDIR/…` (SHA-256 `91607b215bf826bb1220064fd1247dbcd9567d1652bfe023a0ff7d8d127f07e4`).
- Sealed worktree identity: `HEAD` `b241259a2dcdb696a19b5408030efa4694fc69d8`, tree `94c85b259184b4bcf025c5fe39bafa2f367aba6d`, `git status --porcelain -uall` empty before and after probes.
- Diff names versus merge-base: 12 files, +1408/−0, listed in the packet scope.
- `git diff 5fb06102… HEAD -- schemas/ spec/parley-vous.graphql generated/`: empty.
- Runner schemas, fixtures, `scripts/runner-schemas.test.ts`, `docs/topics/runner-schemas/README.md`, `docs/README.md`.
- RFC 0002 (`docs/rfc/0002-instrumented-command-runner.md`, SHA-256 `f2c8d289a64dd359a5a957e3b8ac90fa95c422afc4978bf72b1297f0e75f2503`, matching the packet and ADR 0012).
- ADR 0012 contract boundary.
- Spec `spec/parley-vous-v0.3.md` §§1.3, 1.5, 4.2, 4.5, 4.6, 4.7.
- Writer subset: `crates/parley-vous-core/src/schema/declared.rs` `WRITER_KEYWORDS`; TypeScript `packages/parley-vous/src/write/check.ts` `checkRecord` / `schemaSubsetGap`.
- `scripts/check-examples.ts` tool-owned skip rule; `docs/workflows/check-examples/README.md`; `docs/workflows/release-spec/README.md` tool-owned exclusion.
- GitHub PR #658 metadata, body, reviews, issue comments, and review comments; issue #628 body. Retrieval used the required login-home `gh` prefix. No comments posted.
- Packet instruction identities as supplied.

### What I ran

All commands used cwd `$TMPDIR/…` unless noted. Isolation: no container sandbox. Network: GitHub read only. Subject worktree treated as read-only for tracked files. `bun test` wrote ignored `target/` artifacts. Bundled `packages/parley-vous/core/parley-vous.wasm` remained absent.

| ID | Command | Exit | Artifact |
| --- | --- | --- | --- |
| H-A-1 | `bun test scripts/runner-schemas.test.ts` | 0; 11 pass, 186 expects | `evidence/bun-test-runner-schemas.stderr.txt` |
| H-A-2 | `bun https://github.com/flyingrobots/parley-vous/blob/baker-street/pr-658/round-3/evidence/holmes/probe-runner-schemas.ts` (cwd `$TMPDIR/…`) | 0 | `evidence/probe-runner-schemas.stdout.json` |
| H-A-3 | follow-up probe after two faulty inputs | 0 | `evidence/probe-runner-schemas-followup.stdout.json` |
| H-A-4 | `bun run check` | 0; summary `files: 65, examples: 184, ok: 62, skipped: 122, invalid: 0, passed: true` | `evidence/bun-run-check.stdout.txt` |
| H-A-5 | `bun run typecheck` | 0 | `evidence/bun-run-typecheck.stderr.txt` |
| H-A-6 | `bun test` with default PATH (`/opt/homebrew/bin/rustc`, wasm std absent) | 1; 1045 pass, 11 skip, 1067 fail, 2 errors | `evidence/bun-test-full.stderr.txt` |
| H-A-7 | `bun test` with rustup 1.100.1 first on PATH | 1; same counts. Bundled wasm missing; pack reported SHA-256 mismatch against `identity.json` | `evidence/bun-test-full-rustup-path.stderr.txt` |

H-A-6 and H-A-7 are failed setup for the repository-wide suite, not diagnostic RED of the runner schemas. Runner-schema tests passed inside both full runs.

Runtime observed here: Bun 1.4.5, git 2.56.1, Python 3.9.6 (`/usr/bin/python3`). Packet `python_prepare` 3.13.15 was the front-office prepare runtime, not this inquiry.

### What I could not inspect

- Sibling testimony and other roles’ write directories.
- Historical RED/GREEN test execution at `9b2addc4` / `a4de3672`. I inspected those commits’ file lists only. Author comments reporting RED/GREEN remain REPORTED.
- A successful repository-wide `bun test` on this sealed tree. The gitignored bundled wasm is absent; a local wasm rebuild hashed `55b01056082c650cd1953450e8e48f14f8657ddc16654a6c803a785e054237c9`, while `packages/parley-vous/core/identity.json` pins `80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4`.
- Rust `evaluate_declared` against the runner schemas. Not executed.
- `~/git/parley-vous`. Not mutated and not used as target evidence.
- Live GitHub CI logs beyond the PR `statusCheckRollup` conclusions.

### What I already knew

Workspace memory of this repository’s protocol-first layout, spec §4.7 named formats, `bun test` / `check` / `typecheck` gates, and that `bun test` skips Wasm suites unless `PARLEY_VOUS_WASM_MODULE` is set. I did not know PR #658’s schema bytes before this inquiry.

### Handling events

- Packet `pr_body_sha256` is `ae58c4aef88d05a6099b6a6ba2f0423dabf62bb9091bf325bdf86c769d5d76ec`. The GitHub body retrieved here is 1554 bytes, SHA-256 `85006f59ecdd156e12c42ad7a0ef7e4183c3542e10631fc2765102208850b3d7`. The sealed head OID matches. Body-digest mismatch is unexplained from available bytes.
- Probe `started-head-oid-non-hex-40` in H-A-2 used a string shorter than 40 characters and failed `minLength`, not hex spelling. Probe `completed-unobserved-drain-truncated` cloned a fixture with `child_handled: true`. Both are archived faulty inputs; H-A-3 replaced them.
- PR reviewDecision is `CHANGES_REQUESTED` from CodeRabbit at `a4de3672`. Commit `b241259a` claims to address those comments. CodeRabbit later reported a review-limit. This inquiry judges the sealed head, not the stale review state.

### Evidence manifest (material)

| ID | Locator | SHA-256 / object | Bytes |
| --- | --- | --- | --- |
| E-started | `repo:runner/schemas/parley_runner.started.schema.json@b241259a2dcdb696a19b5408030efa4694fc69d8` blob `f9c120c470b32d6fb9ba29037c9640bc4b278438` | file SHA-256 `c393069528118e57cb11ad2481379c67ce6847713572e76b4773b572192e612b` | 9550 |
| E-artifact | `repo:runner/schemas/parley_runner.artifact.schema.json@b241259a…` blob `73618eabb5f179b24c2fb9d8e7e9a4c7ff1cb646` | `87b6860caac811bda77aea5d425ce70a59501d083349faa4afe3244c2a1edaa0` | 6996 |
| E-completed | `repo:runner/schemas/parley_runner.completed.schema.json@b241259a…` blob `05c8b65727ee63df839380f91b315b0d63644edd` | `def8a5ca4b6b95e779e69b221168394c37e7259ec3d259567bf6d0bdbd8f4d78` | 5291 |
| E-test | `repo:scripts/runner-schemas.test.ts@b241259a…` blob `d103adebf98f6fa75b03b1b12d0f09825ba009e0` | `c01f10785c6fdb95aa67fcb9413917f4cdfb4ab152efdbb52bdd953b93dec9b4` | 15137 |
| E-docs | `repo:docs/topics/runner-schemas/README.md@b241259a…` blob `c11a53a2af9f1dddc60a31a4450abf5664d8fe74` | `d22bece11f00dea88d0806e3b53e7e719137ee601a916f24727ab70b37e93431` | 7124 |
| E-rfc | `repo:docs/rfc/0002-instrumented-command-runner.md@b241259a…` | `f2c8d289a64dd359a5a957e3b8ac90fa95c422afc4978bf72b1297f0e75f2503` | 26862 |
| E-adr | `repo:docs/adr/0012-instrumented-command-runner.md@b241259a…` | `f93131ee6716a03b27fca1ccdcf296dcaf4b5ada9d7f2b0a87af15dd5c660197` | 4887 |
| E-pr | `evidence/pr-658.json` | `21a90310a65a0f6ef3c13102145459bc6673f3561a3a60f2607830d497fe845d` | 6380 |
| E-issue | `evidence/issue-628.json` | `1e56729bcbaa4445be1f0e528906fe0e330a1be64ddd76706cfdce15ac4a78fd` | 5315 |
| E-probe | `evidence/probe-runner-schemas.stdout.json` | `bcbeb91574f79a9ee05a4dbd9593cc225e5c257d4de92e7216efc7adebfe20d4` | 7410 |
| E-probe2 | `evidence/probe-runner-schemas-followup.stdout.json` | `5943834d2ddd90133d253dbe96ad1c1b96f4d112a618c6ebbb153de3996d0d7a` | 370 |

Fixture object IDs: started positive `91dce0c814bcca7824d54562452d3418e5b45509`, started negative `f04203201b8bf39a26e1a0a2f0be3f98602b2dcf`, artifact positive `f4735b421eb7eeb874c8e74514ce0a01560fd4a3`, artifact negative `9a5342e46217da804974278fc4899d552f65e364`, completed positive `7ab8e8a463035de9d2a9f10317357c9d1f494218`, completed negative `9af7428e218ad95d46c1d0847002fd4017b24f0c`.

---

## Claims

### H-C-1
- Proposition: The sealed worktree `$TMPDIR/…` is at `b241259a2dcdb696a19b5408030efa4694fc69d8` with tree `94c85b259184b4bcf025c5fe39bafa2f367aba6d`, matching GitHub `headRefOid`.
- Asserting source: packet sealed basis; GitHub PR metadata.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `git rev-parse HEAD` / `HEAD^{tree}`; `gh pr view` `headRefOid`.
- Reasoning: Observed identities match.
- Limits: Body digest did not match the packet seal.

### H-C-2
- Proposition: Versioned draft JSON Schemas exist for `parley_runner.started`, `parley_runner.artifact`, and `parley_runner.completed`.
- Asserting source: issue #628 Outcome; PR body.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: E-started, E-artifact, E-completed; each `$id` ends in `/1.0.0`; `_schema.version` const `1.0.0`.
- Limits: Draft, not a protocol release.

### H-C-3
- Proposition: Those schemas live under runner-owned paths, never under protocol `schemas/`.
- Asserting source: issue #628 Scope; ADR 0012.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: files under `runner/schemas/`; `schemas/` has 17 `parley-vous.*.schema.json` files and no `parley_runner`; isolation test passed; `generated/manifest.json` has no `parley_runner`.
- Limits: N/A

### H-C-4
- Proposition: Field contracts follow RFC 0002 §5, §7 tool-owned records, and ADR 0012, including the listed started/artifact/completed fields.
- Asserting source: packet acceptance criteria; issue #628 Scope.
- Assessment: UNRESOLVED
- Basis: SOURCE, EXECUTED
- Evidence: schemas declare the named fields and many structural constraints; H-F-1 shows several §5 counter relations are not enforced.
- Reasoning: Presence of fields is supported. Full RFC field-contract fidelity is not.
- Limits: JSON Schema in the writer subset cannot express every arithmetic relation; that does not by itself settle whether #628 required schema rejection.

### H-C-5
- Proposition: Every schema compiles under strict JSON Schema 2020-12 and pins `_schema.id` and `_schema.version`.
- Asserting source: issue #628 Acceptance.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: H-A-1 compile tests; `_schema` `additionalProperties: false`; id/version consts.
- Limits: Ajv strict compile on this Bun/Ajv install.

### H-C-6
- Proposition: Positive fixtures validate for started; artifact dispositions retained, truncated-with-gap, discarded, disabled, unavailable; completed exit 0, exit 3, fatal signal, handled interrupt.
- Asserting source: issue #628 Acceptance.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: fixture names `artifact-retained-full`, `artifact-truncated-16mib-plus-1-byte-gap`, `artifact-truncated-20mib-with-gap`, `artifact-discarded-on-success`, `artifact-disabled-inherit`, `artifact-unavailable-filter-withheld`, `completed-exit-0`, `completed-exit-3`, `completed-fatal-signal`, `completed-handled-interrupt`; H-A-1 positive tests passed under Ajv and `checkRecord`.
- Limits: Truncation is represented as `disposition: retained` plus gap metadata, not a distinct disposition enum value. The issue listed “truncated-with-gap” among artifact positives.

### H-C-7
- Proposition: Negative fixtures fail when a launch failure claims a child exit code, when `retained_bytes` + `omitted_bytes` omits required loss reasons, or when a retained artifact omits its SHA-256 digest.
- Asserting source: issue #628 Acceptance.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `completed-launch-failure-kind-claiming-exit-code`, `completed-launch-failed-flag-with-exit-code`, `artifact-omitted-bytes-missing-loss-reasons`, `artifact-retained-missing-sha256`; H-A-1 negative tests passed.
- Limits: A completed record with `termination.kind: exit_code` and `code: 127` and no launch markers still validates (H-A-2). The schema cannot see launch stage unless a forbidden marker is present.

### H-C-8
- Proposition: Issue test-plan edges exist as fixtures: exact 16 MiB capture with zero gap; 16 MiB + 1 byte with 1-byte gap; non-UTF-8 redacted argument representation; omitted Git probes outside a repository.
- Asserting source: issue #628 Test plan.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `artifact-retained-exact-16mib-zero-gap`, `artifact-truncated-16mib-plus-1-byte-gap`, `started-non-utf8-redacted-arg`, `started-outside-git-omitted-probes`; positives passed H-A-1.
- Limits: The schema does not itself require 16 MiB policy numbers.

### H-C-9
- Proposition: Known failure modes fail validation: missing digest on retained artifact; absolute or `..` artifact path; child exit code on launch failure; unknown link relation.
- Asserting source: issue #628 Test plan.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: corresponding negative fixtures; H-A-1. Absolute and `..` paths fail Ajv format checks. `checkRecord` accepts those format failures (H-C-18).
- Limits: Path/digest format rejection was observed under Ajv, not under TypeScript `checkRecord`.

### H-C-10
- Proposition: `git diff schemas/ spec/parley-vous.graphql generated/` is empty.
- Asserting source: issue #628 Acceptance.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: empty diff against merge-base and against `HEAD` parent range as recorded.
- Limits: N/A

### H-C-11
- Proposition: `bun test` passes as stated by the issue.
- Asserting source: issue #628 Acceptance.
- Assessment: UNRESOLVED
- Basis: EXECUTED, REPORTED
- Evidence: H-A-6 and H-A-7 exited 1 on this sealed tree. GitHub `statusCheckRollup` reports `checks` SUCCESS at this head.
- Reasoning: Local failure traces to missing bundled wasm / digest pin, outside the PR diff. CI success is another party’s report, not this inquiry’s execution.
- Limits: Do not treat local full-suite failure as a PR #658 product RED. Do not treat CI as executed here.

### H-C-12
- Proposition: `bun run check` passes.
- Asserting source: issue #628 Acceptance.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: H-A-4 exit 0.
- Limits: Checker skips the three runner doc examples as `tool_owned` because `_schema.id` does not start with `parley-vous.`. Dedicated H-A-1 validates those examples.

### H-C-13
- Proposition: `bun run typecheck` passes.
- Asserting source: issue #628 Acceptance.
- Assessment: SUPPORTED
- Basis: EXECUTED
- Evidence: H-A-5 exit 0.
- Limits: N/A

### H-C-14
- Proposition: Launch failure cannot produce a fictional child exit or `parley_runner.completed`.
- Asserting source: RFC 0002 §4 and §7; packet acceptance.
- Assessment: UNRESOLVED
- Basis: SOURCE, EXECUTED
- Evidence: completed schema forbids `launch_failed`, `launch_error`, and `stage: launch`, and rejects `termination.kind: launch_failed`. A completed record with exit 127 and no markers validates (H-A-2). Docs state launch failure uses `parley-vous.error` and never emits completed.
- Reasoning: Schema rejects some fictional markers. It cannot prevent a writer from emitting a completed record after a launch failure that omits those markers.
- Limits: No runner writer exists in this change.

### H-C-15
- Proposition: Raw bytes stay out of protocol sidecars.
- Asserting source: RFC 0002 §7; issue Scope.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `storage` enum `artifact_file` \| `none`; `sidecar` and `raw_bytes` use `not: {}`; negatives `artifact-protocol-sidecar-storage`, `artifact-raw-bytes-in-protocol-sidecar-field`, `artifact-inline-raw-bytes-rejected` fail Ajv.
- Limits: Open schemas still admit unnamed members. Probe `artifact-open-field-raw-payload` with `payload` validated. Spec §4.5 requires openness except `_schema`.

### H-C-16
- Proposition: Unknown counts stay unknown.
- Asserting source: RFC 0002 §5.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `counts.required` is only `retained_bytes`; `artifact-disabled-inherit` omits `observed_bytes`, `sanitized_bytes`, and `omitted_bytes`.
- Limits: Docs state the rule; schema does not forbid inventing zeroes.

### H-C-17
- Proposition: `sanitized_bytes = retained_bytes + omitted_bytes` when the stream is fully processed.
- Asserting source: RFC 0002 §5; packet acceptance.
- Assessment: REFUTED
- Basis: SOURCE, EXECUTED
- Evidence: H-F-1; probes `artifact-complete-sanitized-mismatch` and follow-up `complete_sanitized_mismatch_on_full_fixture` both `ajv: true` and `checkRecord.ok: true`.
- Limits: RFC conditions the equality on a fully processed stream. The schema’s `counts.complete: true` does not activate any equality check.

### H-C-18
- Proposition: TypeScript `checkRecord` fully validates runner records, including spec §4.7 formats used by these schemas.
- Asserting source: test suite uses `checkRecord` on positives; negatives skip it when `check_core` is false.
- Assessment: REFUTED
- Basis: SOURCE, EXECUTED
- Evidence: `check.ts` maps Parley-vous formats to `{ test: () => true }`. H-A-2 `formatResults`: six format-negative fixtures fail Ajv and pass `checkRecord`.
- Limits: Pre-existing TypeScript writer behavior, also used for protocol schemas. Core `format::check` decides the seven names. Core evaluation of these runner schemas was not executed.

### H-C-19
- Proposition: Interrupt is distinguished from observed termination.
- Asserting source: RFC 0002 §4 Interruptions.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: `completed-handled-interrupt` has `observed: true`, forwarded SIGINT, `child_handled: true`, termination exit 0. Unobserved `forwarded: true` and unobserved `signals_received` are negative fixtures and fail H-A-1.
- Limits: `observed: true` without `signals_received` still validates (H-A-2). Follow-up `unobserved_drain_truncated` validates.

### H-C-20
- Proposition: Schemas are open except `_schema` (spec §4.5) and use only spec §4.7 format names.
- Asserting source: packet acceptance; PR GREEN commit; docs.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: H-A-1 walks `additionalProperties === false` only at `/properties/_schema`; formats used are `parley-vous-sha256`, `parley-vous-absolute-path`, `parley-vous-relative-path`. Positive `started-open-world-extra-field` includes `future_extension`.
- Limits: Named forbidden fields (`exit_code`, `sidecar`, `raw_bytes`, `launch_failed`, `launch_error`) remain compatible with openness because the objects are not closed.

### H-C-21
- Proposition: Schemas stay inside the writer subset claimed by the PR: no `pattern`, `$ref`, or `$defs`.
- Asserting source: PR GREEN commit; docs; test comments.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: H-A-1 keyword walk against `CORE_WRITER_KEYWORDS` matching `declared.rs`; `schemaSubsetGap` null for all three (H-A-2). TypeScript `SUPPORTED` additionally allows `pattern`; the test’s core keyword set does not.
- Limits: Subset membership is not format enforcement.

### H-C-22
- Proposition: A concise runner reference note exists, indexed from `docs/README.md`; no protocol changelog entry is required.
- Asserting source: issue Docs and changelog.
- Assessment: SUPPORTED
- Basis: SOURCE
- Evidence: `docs/topics/runner-schemas/README.md`; `docs/README.md` table row; `CHANGELOG.md` has no `parley_runner` match; changelog not in the diff.
- Limits: “Concise” is not a numeric bar.

### H-C-23
- Proposition: Integer fields in the runner schemas carry bounds inside the spec §1.5 range.
- Asserting source: spec §1.5 rule 1 for a tool’s own schema.
- Assessment: SUPPORTED
- Basis: SOURCE, EXECUTED
- Evidence: harvest found 12 / 14 / 8 integer nodes; the only missing `maximum` is `/allOf/1/if/properties/counts/properties/omitted_bytes`. Probe of `omitted_bytes: 9007199254740992` still failed the property `maximum` on `counts.omitted_bytes`.
- Limits: The if-clause node itself lacks `maximum`. Instance rejection still occurred.

### H-C-24
- Proposition: PR delivery checklist items RED commit, GREEN commit, calibration, and 10× flake check were observed by this inquiry.
- Asserting source: PR body checklist, currently unchecked.
- Assessment: UNRESOLVED
- Basis: SOURCE, REPORTED
- Evidence: commit list contains a fixtures-only commit then a schema commit. Author comments report RED ENOENT, GREEN 11 pass, calibration, and 10/10 flake. This inquiry did not re-execute those historical commands.
- Limits: File-list inspection is not RED execution.

### H-C-25
- Proposition: `scripts/runner-schemas.test.ts` covers every acceptance criterion and test-plan edge.
- Asserting source: test file comment lines 8–9.
- Assessment: REFUTED
- Basis: SOURCE, EXECUTED
- Evidence: listed fixtures exist for the issue’s named edges and negatives. H-F-1 relations are untested and currently validate.
- Limits: Comment text is not the issue contract.

---

## Findings

### H-F-1
- Related claims/contracts: H-C-4, H-C-17, H-C-25; RFC 0002 §5; issue #628 field contracts; packet acceptance “Field contracts follow RFC 0002 §5”.
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: E-artifact `counts` properties have independent minima/maxima and no equality or ordering constraints. Docs list disposition, digest, gap cardinality, and loss-reason presence, and do not state the sanitized equality. Probes in E-probe and E-probe2: complete sanitized mismatch; `artifact.bytes` ≠ `counts.retained_bytes`; `gap.omitted_bytes` ≠ `counts.omitted_bytes`; range `start` > `end`; overlapping ranges; 16 MiB retained record with a gap present; discarded record with `loss_reasons: ["truncated_budget"]`. All validated under Ajv and `checkRecord`.
- Impact: A later writer or reader that treats schema validation as RFC 0002 §5 compliance → Phase 0 fixture authors (#629, #630) and later record consumers → contradictory capture metadata accepted as valid tool records.
- Severity: MODERATE. Bounded integrity impairment of the draft tool-record contract. Not a protocol-schema break. Not catastrophic.
- Prevalence: Any complete or retained artifact record with inconsistent counters, once writers emit them. No writer exists in this change.
- Origin: INTRODUCED
- Intentionality: UNKNOWN. RFC 0002 §7 says initial field contracts remain subject to fixture validation.
- Disclosure: UNDISCLOSED to PR reviewers in the schema docs. RFC 0002 states the equality.
- Disposition: INVESTIGATE
- Decision relevance: Packet acceptance requires RFC §5 field contracts. Issue #628’s explicit negative list does not name these mismatches. Whether schema-level rejection is required for this merge is for the front office. Writer-subset JSON Schema cannot express addition directly.
- Next check: Decide whether #628 required these relations in the schema, in fixture negatives, or only as later writer obligations. If schema-level, add negatives and whatever subset-legal constraints exist; if writer-level, record that validation against these schemas is not RFC arithmetic validation.

### H-F-2
- Related claims/contracts: H-C-9, H-C-18; spec §4.7; issue known failure modes for absolute/`..` paths and digest spelling.
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: `packages/parley-vous/src/write/check.ts` lines 33–35; suite `check_core: false` on format negatives; H-A-2 formatResults.
- Impact: A consumer that registers these schemas with TypeScript `checkRecord` alone → later writer/reader fixtures → relative-path, absolute-path, and SHA-256 format violations accepted.
- Severity: MODERATE if `checkRecord` is the Phase 0 oracle. LOW if Ajv-with-§4.7-formats or the core remains the required validator. Current suite uses Ajv with real format functions for the issue negatives.
- Prevalence: Every format-constrained runner field, under the TypeScript checker.
- Origin: EXPOSED. The `() => true` format stubs pre-exist this PR.
- Intentionality: YES for the suite’s `check_core: false` flags; UNKNOWN whether Phase 0 intended `checkRecord` as a complete oracle.
- Disclosure: DISCLOSED in fixture `check_core` flags and `check.ts` comments. Not disclosed in the runner reference note.
- Disposition: FOLLOW_UP
- Decision relevance: Issue acceptance says negative fixtures fail validation, and the dedicated Ajv suite does reject them. This finding does not by itself refute H-C-9 under that suite. It matters for #629/#630 oracle choice.
- Next check: Confirm which validator #629/#630 will treat as authoritative. If TypeScript `checkRecord`, format cases need the core or another format-aware checker.

### H-F-3
- Related claims/contracts: H-C-4; RFC 0002 §6 “Preserve the original worktree and observed revision”; started `git.head_oid`.
- Status: CONFIRMED
- Basis: SOURCE, EXECUTED
- Evidence: `head_oid` is `minLength: 40`, `maxLength: 64`, no hex format. Follow-up probe: 40 ASCII `x` characters validate under Ajv and `checkRecord`.
- Impact: A started record can carry a non-OID revision string → history consumers → revision identity not constrained to Git object-id spelling.
- Severity: LOW. RFC does not name a hex format for this tool field. Spec §4.7 has no Git OID format.
- Prevalence: Any started record that includes `git.head_oid`.
- Origin: INTRODUCED
- Intentionality: UNKNOWN
- Disclosure: UNDISCLOSED
- Disposition: FOLLOW_UP
- Decision relevance: Not in the issue’s explicit acceptance list. Does not prevent recording the named fixtures.
- Next check: Optional tightening if Phase 0 fixtures need hex OIDs; a new format would be a spec §4.7 change and is out of this PR’s protocol-schema freeze.

### H-F-4
- Related claims/contracts: H-C-11; issue acceptance `bun test` pass.
- Status: HYPOTHESIS
- Basis: EXECUTED, REPORTED
- Evidence: H-A-6/H-A-7 exit 1 because `packages/parley-vous/core/parley-vous.wasm` is absent and a local rebuild does not match `identity.json` `coreSha256`. CI `checks` SUCCESS is REPORTED. Runner-schema tests passed. PR diff does not touch package core identity or wasm packing.
- Impact: If the repository-wide suite also fails on a complete developer/CI tree at this head → merge gates → issue acceptance unmet. That trigger is not established here.
- Severity: UNKNOWN pending a successful full-suite execution on a tree that contains the pinned wasm.
- Prevalence: UNKNOWN
- Origin: UNKNOWN. Observed failure is explained by sealed-tree/setup gaps, not by the runner-schema diff.
- Intentionality: N/A
- Disclosure: Local failure is recorded here. CI success is public on the PR.
- Disposition: INVESTIGATE
- Decision relevance: Issue acceptance names `bun test`. This inquiry cannot confirm that gate on the sealed tree.
- Next check: On a tree with the pinned bundled wasm present, rerun `bun test` and record exit and summary. Do not copy wasm into the sealed worktree as part of this inquiry.

---

## Attempts

### H-A-1
- Hypothesis: The committed runner schema suite passes at the sealed head.
- Attacked contract: issue #628 schema/fixture acceptance as encoded by the suite.
- Method: `bun test scripts/runner-schemas.test.ts` in `$TMPDIR/…`.
- Outcome: NOT_REPRODUCED as a suite failure. 11 pass.
- Findings: none from this attempt alone.
- Limits: Passing the suite does not establish untested RFC relations.

### H-A-2 / H-A-3
- Hypothesis: Schemas reject RFC counter inconsistencies and related custody mistakes.
- Attacked contract: RFC 0002 §5–§7 field relations.
- Method: Ajv 2020 strict plus local §4.7 format functions; `checkRecord`. Scripts under `evidence/`.
- Outcome: CONFIRMED_FINDING for H-F-1, H-F-2, H-F-3.
- Limits: Finite probes. Two H-A-2 inputs were faulty and replaced in H-A-3.

### H-A-4 / H-A-5
- Hypothesis: `bun run check` and `bun run typecheck` pass.
- Outcome: NOT_REPRODUCED as failures. Both exit 0.

### H-A-6 / H-A-7
- Hypothesis: repository-wide `bun test` passes on the sealed tree.
- Outcome: BLOCKED as a product oracle. Exit 1 from missing bundled wasm / digest mismatch. Runner-schema subset passed.
- Limits: Setup failure is not diagnostic RED of PR #658.

---

## Coverage limits

- Full RFC 0002 writer/runtime behavior is out of scope and unbuilt.
- Protocol schemas, SDL, and `generated/` were checked only for isolation, not re-reviewed.
- Historical RED execution, calibration mutations, and 10× flake loops were not replayed.
- Core Rust schema evaluation of the three runner schemas was not run.
- Repository-wide `bun test` success at this head is unresolved here.
- Packet PR body digest mismatch remains unexplained.
- Open-schema unnamed fields can still carry unexpected payloads; that follows spec §4.5.
- Loss-reason vocabulary is closed, but disposition is not bound to a matching reason.
- `git.head_oid` hex spelling is unconstrained.
- `drain_truncated` with `observed: false` validates; RFC does not clearly make drain truncation interrupt-only.
- Stateful-code-review reference was not included in the packet; those rows were not applied.
- CI and CodeRabbit observations are REPORTED.

Zero findings would have been valid. The findings above are limited to observed contract gaps and one unresolved gate.

## Next checks

1. Front office: decide whether H-F-1 is a merge obligation for #628 or a documented writer-side remainder for Phase 0 fixtures.
2. Re-run repository-wide `bun test` where `packages/parley-vous/core/parley-vous.wasm` is present and matches `identity.json`.
3. Choose the Phase 0 validator for format fields before #629/#630 treat `checkRecord` as sufficient.
4. Optionally replay RED at `9b2addc4` if delivery-loop evidence is required beyond author comments.
5. Reconcile the packet PR-body digest with the body bytes retrieved in this inquiry.

## Local ID mapping

Role-prefixed IDs H-C-1…H-C-25, H-F-1…H-F-4, H-A-1…H-A-7 await front-office global allocation. No remapping performed.

The count of passing fixture tests is correct. The inference that schema validation therefore exhausts RFC 0002 §5 is the liberty.
