# T8a: The reader states coverage, loss and evidence identity by the contracts' tables

Labels: `lane:inbox`, `type:enhancement`

---

```yaml
.dag: issue-dag/2
.id: flyingrobots/parley-vous#NEW
.kind: task
.type: feature
.blocked_by: [flyingrobots/parley-vous#NEW-T4, flyingrobots/parley-vous#NEW-T8b]
.size_hours: 12
```

## Outcome
Both readers write a lens whose `coverage`, `loss`, `validation` and `evidence` are the values the contracts' tables give for the evidence they loaded.

## Scope
- The Rust core reader and the TypeScript reader: load defects into `loss.by`; `coverage` and `loss.bound`; `stable` and `basis`; drill-down outcomes in the ledger; `validation.unvalidated`; `evidence.identity`; a withheld run's units; the three positions of Table 1d.
- The manifest, built with source keys and unit names over the admitted sources T8b fixes.
- The fixtures of the cases this task owns: OG-08, OG-20, OG-21, OG-31 and OG-35 (Table 2c); OG-19 and OG-60; a fixture for each drill-down outcome; the `validation.unvalidated` fixtures.

## Out of scope
- The schemas and the decision-table corpus (OG-58): T4 (flyingrobots/parley-vous#NEW-T4). This task makes both readers give the corpus's values and does not change them.
- Which sources are admitted, and the refusals: T8b (flyingrobots/parley-vous#NEW-T8b).
- Reported outcome, assessment and `support`, the Table 3d fixture pairs, and the human rendering of coverage (OG-61): T8c (flyingrobots/parley-vous#NEW-T8c). OG-59's directory is T8c's; this task's observation of Table 1d is made there.
- The manifest's encoding and vectors: T15 (flyingrobots/parley-vous#NEW-T15).
- The OG-06 fixture itself: T2 (flyingrobots/parley-vous#NEW-T2) wrote it; this task makes it pass.
- A snapshot mechanism that lets `stable` be asserted (the stable half of OG-20), and a policy that excludes evidence: after the first release.

## Prerequisites
- [ ] flyingrobots/parley-vous#NEW-T4: the lens schema these values are written into, and the decision-table corpus the readers are held to.
- [ ] flyingrobots/parley-vous#NEW-T8b: the manifest is built over the admitted sources that task fixes before any listing.

## Safe intermediate state
Both readers state coverage, loss, validation and evidence identity by the tables. `reported` and `assessment` are T8c's and may still be in their earlier form on `main`; the lens schema is a draft under Unreleased, and nothing built from `main` is released in this state.

## Acceptance
- [ ] Every row of Table 3 produces its disposition, the no-entry row included, and `coverage` and `loss.bound` are what Tables 3a-i to 3a-iii give.
- [ ] The OG-06 fixture passes in both readers.
- [ ] An empty authorized scope and a scope that could not be listed give different lenses (OG-19).
- [ ] The lens states `stable: unknown` and `basis: listing`.
- [ ] Both readers give, for every fixture of the decision-table corpus, the values written in the fixture (OG-58), the noninterference pair of Table 3a-iv included.
- [ ] Each drill-down outcome reaches the ledger as the drill-down paragraph gives, with a fixture for each.
- [ ] `validation.unvalidated` is as Table 2 defines it. Fixtures: one record held in several copies; a read with validation switched off; a rendering of `0`, which is shown nowhere as conformance.
- [ ] `evidence.identity` follows Table 2's two modes, with the pair of stores that differ only in whether a manifest could be built (OG-60).
- [ ] A withheld run's units are treated as Table 3d rows 3 to 6 give; the fixture pairs are T8c's.
- [ ] A reader's output keeps the three positions of Table 1d apart (OG-59).
- [ ] The manifest's entries name their source key and unit.
- [ ] Evidence: the fixture runs; the manifest identity of a fixed directory equals the vector.

## Background
This is task T8a of RFC 0001's task plan (`docs/rfc/0001-task-plan.md`, Table 2), gate rows F1, F2 and F12 (Table 3), under ADR 0010 (`docs/adr/0010-observer-geometry-compatibility.md`, Accepted, ratified 2026-12-09 at `d21920cf`). The governing rules are RFC 0001's C2, C3 and C9. The governing contracts, in `docs/rfc/0001-contracts.md`: Table 3 (each load defect's disposition) and the two exclusions stated after Table 3a-iv; Tables 3a-i to 3a-iv; the drill-down paragraph; Table 2 for `validation.unvalidated` and `evidence.identity`; Table 3d rows 3 to 6 for a withheld run's units; Table 1d; Table 8 for the manifest. It is a child of flyingrobots/parley-vous#223. flyingrobots/parley-vous#534 already made a load that could not read a source count-only in both readers; T2's record says what of OG-06 that left for this task.

## Approach
This task's own fixtures first; then each reader is brought to the corpus's values, the Rust core first and the TypeScript reader to the same fixtures. No expected value in the corpus is changed to match a reader. Rejected: a manifest over part of its inventory (the owner confirmed none is built; a read that did not attempt every listed unit states no evidence identity). Run-time lock: `crates/parley-vous-core/src/read/`, taken with `git locks with` for the merge of this task's change and not declared in `.holds` (task plan Table 2a). T8b precedes this task by a real edge; T8c, T12 and T5 contend for the same directory in other modules.

## Test plan
Golden: a clean directory gives `basis: listing`, `stable: unknown`, and the manifest identity of the vector.
Edges: every row of Table 3, the no-entry row and the quarantined-bundle row included; an empty authorized scope against an unlistable one (OG-19); history changing during acquisition (OG-08); a unit appearing after the listing (OG-35); unknown counts, overlapping causes and different units (OG-21); the same evidence basis under a changed projection, budget or policy (OG-31); the two stores of OG-60; each drill-down outcome.
Known failure modes: `none_in_scope` over incomplete evidence; a fabricated zero or an unjustified sum in `loss.by`; `unvalidated: 0` rendered as conformance; an identity stated over a partly attempted inventory.
Fuzz and stress: the whole decision-table corpus in both readers, with the noninterference pair of Table 3a-iv.

The fixtures are the task's first commit and follow the corpus README's rule (T2).

## Contracts touched
The lens both readers write: `coverage`, `loss`, `validation` and `evidence` change in content, breaking for a consumer of the unreleased readers' earlier lens. No schema changes here.

## Docs and changelog
`CHANGELOG.md`, Unreleased, for each reader; the reader documentation of the lens's members.

## Risks
Two readers brought separately to one corpus can agree on the fixtures and differ off them; T14's run over the installed packages is the later check. At 12 hours this task draws the size warning.

## Definition of Done
The pull request holds the fixture runs in both readers, the decision-table corpus's run, and the comparison of a fixed directory's manifest identity with the vector. The issue closes on merge; a corpus value a reader could not meet is returned to the owner as a finding and is not edited here.
