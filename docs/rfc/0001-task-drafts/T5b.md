# T5b: The reader's public names call the eligibility ruling reuse

Labels: `lane:inbox`, `type:enhancement`

---

```yaml
.dag: issue-dag/2
.id: flyingrobots/parley-vous#NEW
.kind: task
.type: feature
.blocked_by: [flyingrobots/parley-vous#NEW-T1]
.size_hours: 3
```

## Outcome
No public name of the reader in the Rust core or the TypeScript package says "replay" for the eligibility ruling.

## Scope
- The rename of every public name of the reader that says "replay" for the eligibility ruling, in the Rust core and the TypeScript package.
- The inventory of names, in the pull request.

## Out of scope
- The `cache.hit` schema and the spec text on identification: T5a (flyingrobots/parley-vous#NEW-T5a).
- The word "reuse" in the specification: T3a (flyingrobots/parley-vous#NEW-T3a).
- The ruling's key, `(inv_derivation, inv)`: T8c3 (flyingrobots/parley-vous#NEW-T8c3).
- The legacy packages under the former name: not touched.

## Prerequisites
- [ ] flyingrobots/parley-vous#NEW-T1: the reconciliation files this task and fixes the issue graph it sits in. The rename itself needs no other task's result.

## Safe intermediate state
The reader's eligibility ruling has new public names in the Rust core and the TypeScript package, and behaves as before. The legacy packages under the former name are unchanged.

## Acceptance
- [ ] Every public name of the reader that says "replay" for the eligibility ruling is renamed in the Rust core and the TypeScript package, with the inventory of names in the pull request. The legacy packages under the former name are not touched.
- [ ] Evidence: the name inventory; `bun run typecheck`; `cargo test`.

## Background
This is the terminology part of task T5 of RFC 0001's task plan (`docs/rfc/0001-task-plan.md`, Table 2), gate row F9 (Table 3: "the name inventory"), under ADR 0010 (`docs/adr/0010-observer-geometry-compatibility.md`, Accepted, ratified 2026-12-09 at `d21920cf`). The governing rule is RFC 0001's C6 (reuse is not replay) and ruling B6 in the `parley-vous.cache.hit` section of `docs/rfc/0001-contracts.md`: "The eligibility ruling is an identification and a reading of the receipt's records, and is named so." The contracts file names the ruling's present homes as `Replay` in `read/load.ts` and `read/replay.rs`. The plan had T5 blocked by T2 and T15; this part writes no fixture and uses no identity, so it keeps neither edge.

## Approach
The inventory first, by search of the exported surface; then the rename, with no alias left in the unreleased packages. Run-time lock: `crates/parley-vous-core/src/read/`, taken with `git locks with` for the merge of the rename and not declared in `.holds` (task plan Table 2a).

## Test plan
Golden: `bun run typecheck` and `cargo test` pass after the rename.
Edges: a re-export; a name in a type-only position; a name in documentation of the public surface.
Known failure modes: a public name missed by the rename; a legacy package touched.
Fuzz and stress: not applicable.

## Contracts touched
Exported names of the reader in the Rust core and the TypeScript package: renamed, breaking for a caller of the unreleased packages.

## Docs and changelog
`CHANGELOG.md`, Unreleased; any package README that names the renamed exports.

## Risks
The rename collides with the other reader tasks in the same directory; the lock covers the merge, and a rename is cheapest early.

## Definition of Done
The pull request holds the inventory of renamed names and the `bun run typecheck` and `cargo test` runs. The issue closes on merge.
