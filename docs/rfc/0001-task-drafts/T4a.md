# T4a: The lens and query schemas carry evidence, coverage, validation, loss and authority

Labels: `lane:inbox`, `type:enhancement`

---

```yaml
.dag: issue-dag/2
.id: flyingrobots/parley-vous#NEW
.kind: task
.type: feature
.blocked_by: [flyingrobots/parley-vous#NEW-T2, flyingrobots/parley-vous#NEW-T3a, flyingrobots/parley-vous#NEW-T15b]
.size_hours: 8
```

## Outcome
The draft schemas of `parley-vous.lens` and `parley-vous.query` hold every member of contracts Table 2 and of the `LossEntry`, `ReportedOutcome`, `OutcomeAssessment` and `RequestedAuthority` shapes.

## Scope
- `spec/parley-vous.graphql`: the lens and query members (`evidence`, `coverage`, `validation`, `loss`, `reported` and `assessment`, `authority` with `narrowing`, `window.axis`), with the shared shapes `PolicyRef` and `Authority`, each member classed closed or reserved-open with its fallback in the description.
- The attempt to state the cross-member rule on `none_in_scope` as a root guard.
- The regenerated `schemas/`, `generated/`, the generated message types in Rust, TypeScript and Python, and each package's synced copy.
- The validation fixture lines for Tables 3a-ii and 3a-iii, and the fixtures of the case this task owns: OG-09 (Table 2c).
- The list, in the pull request, of each legal-combinations rule the directives could not state, which T4c enforces.
- `CHANGELOG.md`, the Unreleased entries for `parley-vous.lens` and `parley-vous.query`.

## Out of scope
- The decision-table corpus (OG-58): T4b (flyingrobots/parley-vous#NEW-T4b).
- A reader check and negative fixture for each rule the directives cannot state, and OG-46: T4c (flyingrobots/parley-vous#NEW-T4c).
- The readers producing these values: T8a1, T8a2, T8b2, T8c1 (flyingrobots/parley-vous#NEW-T8a1, flyingrobots/parley-vous#NEW-T8a2, flyingrobots/parley-vous#NEW-T8b2, flyingrobots/parley-vous#NEW-T8c1).
- `EvidenceManifest` and `Commitment`: T15b (flyingrobots/parley-vous#NEW-T15b). `cache.hit`: T5a (flyingrobots/parley-vous#NEW-T5a). `inv_derivation` on the bootstrap line, the head and `receipt.inputs`: T7a (flyingrobots/parley-vous#NEW-T7a).
- A policy that excludes evidence, and cases OG-07, OG-22 and OG-39 to OG-43: after the first release.

## Prerequisites
- [ ] flyingrobots/parley-vous#NEW-T2: the corpus layout and index that the validation lines and the OG-09 fixture are written into.
- [ ] flyingrobots/parley-vous#NEW-T3a: the plan gives this edge "for reasons of content" (Table 2a) and says no more; the schemas encode the members the revised §9 and §1.3 name.
- [ ] flyingrobots/parley-vous#NEW-T15b: `lens.evidence` states an identity as a `Commitment` over `evidence-set/1`, and that shape and the manifest type are declared there.

## Safe intermediate state
The lens and query schemas are still drafts under Unreleased, changed in place. The readers on `main` emit the earlier shape until the reader tasks land, so their lenses do not validate against the new draft; the runner reports those cases as failing without failing the build (T2's rule before T17). Nothing built from `main` is released in this state.

## Acceptance
- [ ] The SDL holds every member of Table 2 and of the four shapes, each classed closed or reserved-open as the contracts file classes it, with its fallback written in the description. `narrowing` is on the lens only (the query's shape has no such member).
- [ ] The cross-member rule on `none_in_scope` is tried as a root guard first, as the contracts file directs, and the result is recorded.
- [ ] `bun run generate` and `bun run generate:check` pass; the generated files are committed with the SDL change, and then `bun run sync-schemas` is run in each package and committed, in the order the repository's `AGENTS.md` gives.
- [ ] A fixture line for each row of Tables 3a-ii and 3a-iii validates, and a line with `none_in_scope` beside a non-empty `loss.by` does not.
- [ ] The changelog's Unreleased entries for `parley-vous.lens` and `parley-vous.query` record each change.
- [ ] Where the SDL cannot express a contract as written, that is reported and not worked around.
- [ ] Evidence: the generated diff; the validation run.

## Background
This is the first of three parts of task T4 of RFC 0001's task plan (`docs/rfc/0001-task-plan.md`, Table 2), gate rows F1, F2, F3, F4 and F12 (Table 3), under ADR 0010 (`docs/adr/0010-observer-geometry-compatibility.md`, Accepted, ratified 2026-12-09 at `d21920cf`). The owner split T4 into the wire contracts (this task), the independent decision-table corpus (T4b) and the "explicitly assigned enforcement of constraints the generator cannot express" (T4c). The governing rules are RFC 0001's C2, C3, C4, C7 and C10. The governing contracts, in `docs/rfc/0001-contracts.md`: Table 2 (the lens); the four shapes; Tables 3a-ii and 3a-iii; Table 1 (the two classes); the `parley-vous.query` section. This task encodes them and does not restate or alter them. U2 to U4 and R1 are ruled (`docs/rfc/0001-decisions.md`).

## Approach
The validation lines first; then the SDL; then regeneration and the package syncs. Rejected: a looser schema with a rule left to prose and to no task. Run-time lock: `spec/parley-vous.graphql`, taken with `git locks with` around one section only (merge `main`, regenerate, commit, sync each package, commit, merge) and not declared in `.holds` (task plan Table 2a); the generated files and manifest digests are whole-file outputs and cannot be merged by hand. Regeneration (`bun run generate`) needs Docker.

## Test plan
Golden: a fixture line for each row of Tables 3a-ii and 3a-iii validates against the regenerated schemas.
Edges: `none_in_scope` beside a non-empty `loss.by`; a lens with no named axis (OG-09); a reserved-open member with a value the schema does not list, which validates.
Known failure modes: `narrowing` on the query; a reserved-open member generated as a closed `enum`; a root guard the generator accepts and does not enforce.
Fuzz and stress: not applicable.

The fixture lines are the task's first commit and follow the corpus README's rule (T2).

## Contracts touched
`parley-vous.lens` and `parley-vous.query`: new required and optional members, breaking against their current drafts; both are drafts under Unreleased, so the change is recorded in those entries (spec §4.5). The generated message types in Rust, TypeScript and Python change with them.

## Docs and changelog
`CHANGELOG.md`, Unreleased, for `parley-vous.lens` and `parley-vous.query`; `docs/topics/message-sdl/` if a directive's use changes.

## Risks
A contract the SDL cannot express surfaces here and becomes T4c's work, whose size then depends on this task's list.

## Definition of Done
The pull request holds the generated diff, the validation run, the result of the root-guard attempt, and the list of rules the directives could not state. The SDL change and the generated files are one commit and the package syncs the next, and the pull request merges with a merge commit, because each package's pin names the commit it was synced at.
