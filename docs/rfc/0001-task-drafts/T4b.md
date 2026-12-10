# T4b: The decision-table corpus for coverage and loss is built by hand from the contracts' tables

Labels: `lane:inbox`, `type:enhancement`

---

```yaml
.dag: issue-dag/2
.id: flyingrobots/parley-vous#NEW
.kind: task
.type: feature
.blocked_by: [flyingrobots/parley-vous#NEW-T2]
.size_hours: 5
```

## Outcome
The conformance corpus holds, under OG-58, one hand-written fixture for every combination and row that contracts Tables 3a-i to 3a-v define, each with its expected values.

## Scope
- The OG-58 directory and index row: the decision-table corpus, whose contents are the list under "Fixtures" in the contracts file.

## Out of scope
- The lens schema: T4a (flyingrobots/parley-vous#NEW-T4a).
- Making a reader give the corpus's values: T8a1 (flyingrobots/parley-vous#NEW-T8a1).
- Negative fixtures for forbidden members: T4c (flyingrobots/parley-vous#NEW-T4c).
- The Table 3d fixture pairs for a withheld run: T8c2 (flyingrobots/parley-vous#NEW-T8c2).

## Prerequisites
- [ ] flyingrobots/parley-vous#NEW-T2: the corpus layout, runner and index the fixtures are written into.

## Safe intermediate state
The corpus holds the OG-58 fixtures, and both readers fail them; the runner reports the case as failing without failing the build (T2's rule before T17). No code changes.

## Acceptance
- [ ] The decision-table corpus (OG-58) is built by hand from Tables 3a-i to 3a-v, before either reader is changed.
- [ ] Its contents are the list under "Fixtures" in the contracts file: one fixture for each combination of inventory, a *not examined* entry present or not, a *not classified* entry present or not, an *examined, answer coarser* entry present or not, and an inexact quantity present or not, each with the three values a producer writes; one for each row of Table 3a-iv; one for each drill-down outcome under scope `records`; and one for each row of Table 3a-v, with the values a consumer reads.
- [ ] The expected values are written into the fixtures and are not produced by a reader.
- [ ] Evidence: the corpus at its commit, with the runner's result for OG-58 on a named `origin/main` commit.

## Background
This is the second of three parts of task T4 of RFC 0001's task plan (`docs/rfc/0001-task-plan.md`, Table 2), gate rows F1 and F12 (Table 3), under ADR 0010 (`docs/adr/0010-observer-geometry-compatibility.md`, Accepted, ratified 2026-12-09 at `d21920cf`). The governing contracts are Tables 3a-i to 3a-v and the paragraph "Fixtures (round 3, R1)" of `docs/rfc/0001-contracts.md`, and the RFC case OG-58. The corpus is independent of both implementations by construction: it exists so that two readers brought to it are held to the tables and not to each other. The noninterference pair of Table 3a-iv (two stores that differ only in whether a unit the policy forbids exists) is among its fixtures.

## Approach
Each fixture is derived from a row or a combination by hand and reviewed against the table before it is committed. Rejected: generating the combinations with a script that also computes the expected values, which would be a third implementation of the tables. Run-time locks: none; the corpus has no lock (task plan Table 2a).

## Test plan
Golden: the runner lists every fixture of OG-58 and reports each against both readers.
Edges: an entry with a count of `0`; a count in a unit the consumer does not know; each consumer fallback (unknown kind, quantity, unit, scope, basis, axis).
Known failure modes: an expected value copied from a reader's output; a combination that does not exist (no entry with an inexact quantity) written as a fixture.
Fuzz and stress: the full enumeration is the stress.

## Contracts touched
None. The corpus is test data.

## Docs and changelog
The OG-58 directory's note on how the fixtures map to the tables; no changelog entry, because no behaviour changes.

## Risks
A wrong expected value binds both readers to it in T8a1; the review against the tables happens here, before any reader changes. This task does not wait for T4a, so a member the SDL could not express as the contracts name it would require a correction to the fixtures' spelling.

## Definition of Done
The pull request holds the corpus and the runner's result for OG-58 on the named `origin/main` commit. The issue closes on merge; the readers' conformance to the corpus is T8a1's.
