# T8c: The reader states reported outcome and assessment separately

Labels: `lane:inbox`, `type:enhancement`

---

```yaml
.dag: issue-dag/2
.id: flyingrobots/parley-vous#NEW
.kind: task
.type: feature
.blocked_by: [flyingrobots/parley-vous#NEW-T4, flyingrobots/parley-vous#NEW-T5]
.size_hours: 13
```

## Outcome
Both readers state each run's reported outcome and their own assessment of it as separate members, by contracts Tables 3b-i to 3b-iii, with the fold and the ruling keyed on `(inv_derivation, inv)`.

## Scope
- The Rust core reader and the TypeScript reader: `reported` and `assessment` with `support`; record states; the withheld-run rows of Table 3d; the fold's equality and the ranking.
- The fixes to the two defects the contract names: the TypeScript ranking's test of the event token, and the Rust identity rule's fallback.
- The human rendering, and every component that carries `examined` or `loss.bound` onward.
- The sentence for spec §3.3.
- The fixtures of the cases this task owns: OG-13 (Table 2c), OG-15, OG-36, OG-37, OG-59, OG-61 and OG-63, and the Table 3d pairs.

## Out of scope
- The `ReportedOutcome` and `OutcomeAssessment` schema shapes: T4 (flyingrobots/parley-vous#NEW-T4).
- `cache.hit` and the rename of the eligibility ruling: T5 (flyingrobots/parley-vous#NEW-T5).
- Coverage, loss and evidence identity, and the treatment of a withheld run's units (Table 3d rows 3 to 6): T8a (flyingrobots/parley-vous#NEW-T8a), which also observes Table 1d in the OG-59 directory.
- The writer naming its derivation: T8d (flyingrobots/parley-vous#NEW-T8d).
- The gated revision of the specification that carries the §3.3 sentence: T3 (flyingrobots/parley-vous#NEW-T3).
- The verification half of OG-15: an attester's (ADR 0008, flyingrobots/parley-vous#442), after the first release.
- The doctor's report of an `end` that disagrees with the captured exit status: T9 (flyingrobots/parley-vous#NEW-T9).

## Prerequisites
- [ ] flyingrobots/parley-vous#NEW-T4: the `reported` and `assessment` members of the lens schema.
- [ ] flyingrobots/parley-vous#NEW-T5: the eligibility ruling under its renamed public names, which this task keys on `(inv_derivation, inv)`.

## Safe intermediate state
Both readers write `reported` and `assessment` by the tables and fold by `(inv_derivation, inv)`. The doctor on `main` does not yet name its claim (T9). The lens schema is a draft under Unreleased, and nothing built from `main` is released in this state.

## Acceptance
- [ ] Tables 3b-i to 3b-iii hold, row by row, in both readers. A fixture exists for every row of each, and for each mixed case the contracts file lists (OG-59), with OG-36 and OG-63; the expected `reported` and `assessment` are written into each fixture by hand from the tables.
- [ ] `support` is what Table 3b-iii's row and the `support` paragraph give. Fixtures: a row whose witness may be disclosed; a `succeeded` or `failed` whose witness may not; a row that is already `not_established` whose witness may not. The `support_withheld` fixture states what that value discloses, as the contract does.
- [ ] Only records carrying a protocol id count, as the contract states before Table 3b-i. The two defects it names (the TypeScript ranking's test of the event token; the Rust identity rule's fallback) are fixed, with a fixture for each.
- [ ] Table 3d holds, with a fixture pair for each row that two histories could tell apart, each pair giving one lens: with and without a terminal record (rows 1, 2); an id whose run is not held at all (row 1); an id asked for by drill-down, held and missing, and a receipt of the run present but unreadable, and absent (row 3); with and without a non-terminal unvalidated record, and with records that would and would not cross the budget (row 4); with and without a manifest that could be built (row 5).
- [ ] Every lens under the policy carries row 6's marker. No view counts or ranks a withheld run, or presents the rest as all there is (row 7).
- [ ] The approved text for spec §3.3 is applied with the gated specification revision (T3), not alone.
- [ ] The human rendering and every carrying component meet the two U4 obligations (OG-61).
- [ ] The fold's equality and the ranking use the members the contract names for each. A view that ranks or counts runs by outcome shows `reported` beside the assessment, and no view ranks on `reported.code` alone; this sentence is this task's own obligation and is stated nowhere else.
- [ ] Two runs with equal `inv` strings under different derivations do not fold (OG-37).
- [ ] Evidence: fixtures for OG-15, OG-36, OG-37, OG-59, OG-61 and OG-63, and the Table 3d pairs.

## Background
This is task T8c of RFC 0001's task plan (`docs/rfc/0001-task-plan.md`, Table 2), gate rows F3, F9 and F13 (Table 3), under ADR 0010 (`docs/adr/0010-observer-geometry-compatibility.md`, Accepted, ratified 2026-12-09 at `d21920cf`). The governing rules are RFC 0001's C10 and C6. The governing contracts, in `docs/rfc/0001-contracts.md`: Tables 3b-i, 3b-ii and 3b-iii (record states, the reported terminal, the assessment and its `support`); the `support` paragraph after Table 3b-iii; Table 3c (the claims of row 11); Table 3d (a run withheld under V2); the paragraph on the fold and ranking after the spec §3.3 text; and the two U4 obligations (carriage and rendering). U3 is ruled (`docs/rfc/0001-decisions.md`). It is a child of flyingrobots/parley-vous#223. Before the freeze OG-15 reduces to: the lens's `reported` is unchanged by any other record. One of the plan's 13 hours is the fixture writing moved here from the earlier T2.

## Approach
The fixtures first, each with `reported` and `assessment` written by hand from the tables; then the Rust core reader, then the TypeScript reader to the same fixtures; then the rendering and the carrying components; then the §3.3 sentence in the specification file. Rejected: one merged `outcome` member (F3 separates testimony from assessment); ranking on `reported.code`. Run-time locks, each taken with `git locks with` for its section only and not declared in `.holds` (task plan Table 2a): `crates/parley-vous-core/src/read/` for the merge of this task's change; `spec/parley-vous-v0.3.md` for the §3.3 sentence. Whether this task and T12 are separable in the reader is not established; the first to find they are not proposes the edge.

## Test plan
Golden: a run with a usable `end` of `0` and no error gives the `reported` and `assessment` of its rows.
Edges: every row of Tables 3b-i to 3b-iii; each mixed case of OG-59; the six situations of OG-36; a protocol `error` with no terminal record in the window (OG-63); the three `support` fixtures; each Table 3d pair; `validation.unvalidated` of `0` and above `0` in the rendering and each carrying component (OG-61).
Known failure modes: `reported` rewritten by another record (the reduced OG-15); a tool's own record named `error` counted; a fold across derivations (OG-13, OG-37); a view that presents the rest as all there is under a withholding policy.
Fuzz and stress: every combination of Table 3b-ii's six values with error, unread error or neither meets exactly one row of Table 3b-iii.

The fixtures are the task's first commit and follow the corpus README's rule (T2).

## Contracts touched
The lens both readers write: `runs[].outcome` gives way to `reported` and `assessment`, breaking for a consumer of the unreleased readers. The fold's key and the ranking. The human rendering and every summary, projection or API result that carries `examined` or `loss.bound`. `spec/parley-vous-v0.3.md` §3.3: one sentence.

## Docs and changelog
`CHANGELOG.md`, Unreleased, for each reader; `spec/parley-vous-v0.3.md` §3.3; the reader documentation of outcomes.

## Risks
At 13 hours, and with reader changes, two defect fixes, a rendering obligation and a specification sentence in one pull request, this is the task most likely to be found a bundle in review. The §3.3 sentence depends on T3's revision having landed, which holds only transitively (T3 before T4).

## Definition of Done
The pull request holds the runs of the OG-13, OG-15, OG-36, OG-37, OG-59, OG-61 and OG-63 fixtures and of the Table 3d pairs in both readers, with a fixture named for each of the two fixed defects. The issue closes on merge; the attester's half of OG-15 is not a follow-up of this issue.
