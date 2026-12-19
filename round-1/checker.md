# Decision check

Role: checker. Plain voice. Reviewer basis: SEQUENTIAL_SELF_CHECK.

This checker is the same sequential reviewer who wrote Watson's first deposition, Holmes, Moriarty, and Watson's recall, then drafted the case. Fresh checker context was unavailable. Author overlap: this reviewer did not author the change. Prior exposure: full. Blindness is not claimed. A fresh blind code pass was not performed; that coverage limit stays in the decision.

Checked edition: case input SHA-256 `9a5db51c4b113a622bb6ad2a16e07f669ea65c42dabe2c81f95d013e563a24a3`, prepared from `$TMPDIR/…` into `$TMPDIR/…`. Former edition `0064cd4fdb742a28f28ee42039e70f0152fea58fb556781701a43f029bcffd44` remains in the version store. The current papers name the narrowed acceptance sentence about generated artifacts, identity pins, and leftover seventeen-schema prose.

Subject rechecked before this check: worktree `$TMPDIR/…` HEAD `19734a5c2d722cf866c3e7bf06696e1b6c55359c`, porcelain empty. Pull request 659 still OPEN at that head. Main checkout `~/git/parley-vous` was not edited.

Cross-examination sampling was not assigned.

## Decision obligations

Issue 570 / T10a: draft `parley-vous.receipt.outputs` 1.0.0 exists; legal combinations are enforced by schema where the generator can state them and by fixture where it cannot; `complete` is optional, never null, closed; withheld is distinct from unknown; generate then sync order; CHANGELOG Unreleased records the draft.

Result: HOLDS.

Evidence reopened:

- Issue 570 acceptance in `evidence/case/issue-570.json`.
- Task plan T10a at `docs/rfc/0001-task-plan.md` lines 441-446, and Table 2c giving OG-47 to T10a as "The message's legal combinations".
- Generated schema `schemas/parley-vous.receipt.outputs.schema.json`: `$id` and `_schema` pin 1.0.0; `complete` not required; `complete` enum closed; `op` is a non-empty string; `state` closed to `unknown` and `withheld`; parsed combinators `allOf`/`not`/`if`/`dependentRequired`/`oneOf`/`anyOf` absent. Schema SHA-256 `8f24678b4f4f277da9f4f04d4c96f00a669dc3cae7e6166008aeb8a9c60c1952`.
- SDL `spec/parley-vous.graphql` lines 108-123: generator-limit comment; `OutputDescriptor` has no `@parley_vous_exclusive`.
- Fixtures: 7 golden, 8 schema_negative, 8 table5a_negative in `conformance/og/OG-47/records.jsonl`. Golden row `og47-produce-withheld-and-unknown-distinct` carries withheld and unknown together with `complete` omitted. Golden `og47-delete-observed-absent` has no digest.
- `evidence/holmes/receipt-outputs-test.txt`: 2 pass, EXIT 0.
- `evidence/holmes/generate-check.txt`: `ok: true`; `parley-vous.receipt.outputs 1.0.0: New`.
- Commits: SDL+generate at `83dd6931`, package sync at `2a21fec4` pinned to that commit. TypeScript `SCHEMA_SOURCE.commit` and Python `SCHEMA_SOURCE["commit"]` both `83dd6931ec980e295221e7a9dbbb89fb708fa0bf`.
- CHANGELOG Unreleased line 20 records the draft message.
- Example check: `docs/topics/parley-emit/README.md` line 241 validates as `parley-vous.receipt.outputs`.

Contracts Table 5a still says every other combination is invalid and names a reader check with a fixture where directives cannot state the rule. Issue 570 acceptance and T10a rewrite that as schema where the generator can state the rule and fixture where it cannot. Writer emission is T10b. Reader resolution of `from` is T12. OG-47 README says the table5a negatives bind T10b and T12. Missing shipped Table 5a reader checks do not fail the recorded T10a acceptance. That is F-1.

Repository hard rule: libraries do not define the protocol. Result: HOLDS. Generated schemas and types are committed; writers still have no `outputs` entry in `SCHEMA_IDS`.

Release eligibility: this change adds a draft under Unreleased and does not freeze a schema identity. Result: HOLDS.

No demonstrated disqualifier. No REQUIRED_REPAIR. No INVESTIGATE. No open CRITICAL or HIGH finding.

## Findings

F-1 MODERATE CONFIRMED FOLLOW_UP. HOLDS.

Reopened `packages/parley-vous/src/read/validate.ts` lines 154-171: `validate()` returns `validated` when the compiled schema accepts the record. `evidence/moriarty/probe-validate.out`: all eight table5a negatives have `ts_reader: validated`. `evidence/moriarty/core-validate.out`: illegal `sha256` beside `state` is `validated`; legal withheld is `validated`; `complete: null` is invalid. Severity MODERATE is bounded impairment for later consumers, not a T10a acceptance failure. FOLLOW_UP is consistent with the recorded criteria. The finding does not prevent READY.

F-2 MODERATE CONFIRMED FOLLOW_UP. HOLDS.

Reopened CHANGELOG.md line 20: "mutually exclusive optional `sha256` and closed `state`". Reopened `docs/topics/parley-emit/README.md` lines 233-238: "mutually exclusive `sha256` or `state`". Neither sentence says the shipped schema admits both members. SDL comment and OG-47 README disclose the generator limit. A CHANGELOG-only reader can confuse schema validity with Table 5a validity. That is a documentation follow-up. Issue 570 required a CHANGELOG record of the draft, which exists.

F-3 LOW CONFIRMED FOLLOW_UP. HOLDS after the citation correction in this edition.

Reopened leftover sentences: README.md line 15; docs/ROADMAP.md line 25; packages/parley-vous/README.md lines 68, 79, 1613; packages/parley-emit-py/README.md line 42; docs/topics/parley-emit/README.md line 20; docs/topics/parley-read/README.md line 447. schemas/README.md line 67 now says 18 and is not a leftover. SCHEMA_SOURCE.files lists 18 schema files including `parley-vous.receipt.outputs.schema.json`. Issue 570 did not require those leftover pages. LOW FOLLOW_UP does not prevent READY.

The first draft cited schemas/README.md line 67 as a leftover seventeen source. That citation was false. This edition corrects it. F-3 itself remains supported by the other sources.

F-4 LOW CONFIRMED FOLLOW_UP. HOLDS.

`evidence/holmes/conformance-human.txt`: `OG-47 gate T10a ... absent`; `development: 64 cases, 78 units: 0 passing, 1 failing, 77 absent; 0 problems; passed`. Corpus README: a case with no `fixture.json` is absent; development still passes. Dedicated suite ran. RFC OG-47 resolution (`matched_unchecked`; withheld not read as unknown) is T12 and out of issue 570 scope.

F-5 INFORMATIONAL CONFIRMED FOLLOW_UP. HOLDS.

`spec/parley-vous-v0.3.md` contains no `receipt.outputs`. schemas/README.md line 47 points the new row at RFC 0001. Issue 570 did not require spec text.

No finding is WITHDRAWN. Mapping R-map is INFERENCE from the local IDs and is not used as independent corroboration.

## Material reassurances

C-1 T10a acceptance met. HOLDS, on the evidence listed under decision obligations.

C-2 shipped readers implement Table 5a checks. REFUTED, on validate.ts, the TypeScript probe, and the Rust core probe. The draft case already records that refutation.

C-3 OG-47 ran as a corpus fixture.json case. REFUTED, on the conformance run.

Errata E-1: first local `bun test` 84 failures. HOLDS as environment. `evidence/holmes/bun-test.txt` EXIT 1. After native addon build, `evidence/holmes/bun-test-with-native.txt` 2110 pass, 11 skip, 0 fail, EXIT 0. Wasm suites skipped because `PARLEY_VOUS_WASM_MODULE` was unset. CI `checks` and `cargo` at this head remain REPORTED success.

Errata E-2: faulty exclusivity heuristic. HOLDS as retraction. Parsed schema combinators are absent. F-1 stands on the parsed schema and reader probes.

Generate:check, typecheck EXIT 0, Python writer 175 OK, focused cargo tests EXIT 0, schema-count tests 265 pass: reopened logs. Local `cargo test --workspace` as a whole was not rerun. Linux Wasm rebuild was not repeated. Worktree wasm bytes hash to the pinned `coreSha256` `f71a4ccea7f717cb7b9f0761bfb44b5b7b02caaac12c43b87c00cde9f0508758`. Identity `schemaSetDigest` is `854d78a4b6f72d5d47ce39146dede3f431c5520c99cfae254d2c7aca72c5bd23`.

Additional observation, not a new finding: the TypeScript reader adds Parley-vous formats as accept-any-string (`validate.ts` lines 111-112). Probe `neg-schema-invalid-sha256` was Ajv-invalid and `ts_reader: validated`. CHANGELOG already discloses that the TypeScript and Python packages check none of the six `parley-vous-*` formats. This is pre-existing and does not fail T10a schema acceptance. The dedicated suite's Ajv path does apply the sha256 format.

## Required repairs

None recorded. No repair wording to check. Watson's Repair Menu items W-R-1 through W-R-5 are FOLLOW_UP proposals, validation PROPOSED. They are not THIS_CHANGE obligations.

Adverse-consequence rule: F-1 through F-4 name bounded audience impairment. None is HIGH or CRITICAL. FOLLOW_UP is permitted. F-5 has no identified adverse consequence.

## Probe dispositions

P-1 ARCHIVE of the schema/Table 5a/reader probe. HOLDS. Dedicated suite already pins schema and Table 5a oracles. Reader-validated observations characterize current §4.5 behavior. Not promoted.

P-2 ARCHIVE of the three-record Rust probe. HOLDS. Characterization, not a maintained suite.

P-3 ARCHIVE of the faulty exclusivity heuristic. HOLDS. Retracted in E-2.

P-4 ARCHIVE of the native-addon diagnosis. HOLDS. Environment setup.

No PROMOTE, MINIMIZE_THEN_PROMOTE, or RETAIN_IN_SPECIALIZED_SUITE destination is claimed. No mutation calibration is claimed.

## Coverage matrix

Polling or retry loops: INAPPLICABLE. HOLDS.
Saved positive evidence: INAPPLICABLE. HOLDS. No writer emits the record.
Identity, switch, or readiness: EXERCISED for schema-set digest, package pins, and worktree wasm hash versus `coreSha256`. HOLDS. Linux rebuild not repeated locally; CI cargo remains REPORTED.
CLI and recovery: INAPPLICABLE. HOLDS.
Repository conventions: EXERCISED. HOLDS, with the recorded limits.

Fresh blind code pass: NOT_PERFORMED. Coverage limit remains visible.

## Decision

Draft decision: READY.

READY requires no unresolved acceptance obligation within examined scope, and no open CRITICAL or HIGH finding. Those conditions hold on this evidence. Optional follow-ups below HIGH do not prevent scoped READY. Material coverage limits stay in the decision statement: sequential review, no fresh checker, no fresh blind pass, incomplete local cargo workspace and Wasm reruns, OG-47 corpus absent, spec v0.3 silent.

Path to READY is empty, matching the absence of required repairs.

Recommendation: issue as drafted.

Incomplete checks: none that the requested T10a merge decision depends on. Unexamined later work remains excluded: T10b emission, T12 resolution, schema freeze, package release.

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
