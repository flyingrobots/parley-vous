# T5a: `cache.hit` names its receipt by typed identity

Labels: `lane:inbox`, `type:enhancement`

---

```yaml
.dag: issue-dag/2
.id: flyingrobots/parley-vous#NEW
.kind: task
.type: feature
.blocked_by: [flyingrobots/parley-vous#NEW-T2, flyingrobots/parley-vous#NEW-T15b]
.size_hours: 4
```

## Outcome
`parley-vous.cache.hit` requires `receipt_id` and `inv_derivation`, and the specification says that `receipt_id` asserts identification only.

## Scope
- `spec/parley-vous.graphql`: `cache.hit` with `receipt_id` and `inv_derivation` required and `receipt` optional, with the regenerated files and each package's synced copy.
- `spec/parley-vous-v0.3.md`: the text on identification and verification.
- The inventory of each package's release surface (OG-57).
- The fixtures of the cases this task owns: OG-16 (Table 2c) and OG-57.

## Out of scope
- The rename of the reader's public names: T5b (flyingrobots/parley-vous#NEW-T5b).
- The identity `receipt_id` commits to: T15a (flyingrobots/parley-vous#NEW-T15a). The `Commitment` shape: T15b (flyingrobots/parley-vous#NEW-T15b).
- The word "reuse" in spec §2.3, §5.3 and §5.4: T3a (flyingrobots/parley-vous#NEW-T3a).
- A component that serves a cached answer, a receipt index or a reuse server: nowhere, not planned for the first release. OG-26 waits for that capability.

## Prerequisites
- [ ] flyingrobots/parley-vous#NEW-T2: the corpus layout and index that the OG-16 and OG-57 fixtures are written into.
- [ ] flyingrobots/parley-vous#NEW-T15b: `receipt_id` is a `Commitment` whose `over` is `receipt-bytes/1` (contracts Table 4), and that shape is declared there.

## Safe intermediate state
`cache.hit` is a draft under Unreleased and no shipped component emits it, so nothing on `main` writes an invalid line.

## Acceptance
- [ ] `cache.hit` requires `receipt_id` and `inv_derivation`; `receipt` is optional.
- [ ] `bun run generate` and `bun run generate:check` pass; the generated files are committed with the SDL change, and then `bun run sync-schemas` is run in each package and committed, in the order the repository's `AGENTS.md` gives.
- [ ] No shipped component serves a cached answer; the spec says what the first one that does must check, and that `receipt_id` in this version asserts identification only.
- [ ] An inventory of each package's release surface finds no receipt index, no store of expected commitments, no reuse server and no path that emits `cache.hit` (OG-57).
- [ ] Evidence: the release-surface inventory; the generated diff.

## Background
This is the contract part of task T5 of RFC 0001's task plan (`docs/rfc/0001-task-plan.md`, Table 2), gate row F5 (Table 3), under ADR 0010 (`docs/adr/0010-observer-geometry-compatibility.md`, Accepted, ratified 2026-12-09 at `d21920cf`). The owner split T5 into the typed `cache.hit` contract (this task) and the migration of the reader's public eligibility terminology (T5b). The governing rules are RFC 0001's C6 and C9. The governing contract is the `parley-vous.cache.hit` section and Table 4 of `docs/rfc/0001-contracts.md`, with ruling B6. F5's serving obligations have nothing to bind in the first release: the gate shows the identity contract and the absence of a serving path. The second line under Acceptance is the owner's correction that every SDL-changing task states regeneration and the package syncs as acceptance.

## Approach
The fixtures and the release-surface inventory first; then the SDL change, regeneration and the package syncs; then the spec text. Run-time locks, each taken with `git locks with` for its section only and not declared in `.holds` (task plan Table 2a): `spec/parley-vous.graphql` around the regeneration section; `spec/parley-vous-v0.3.md` for the merge of this task's text. Regeneration (`bun run generate`) needs Docker.

## Test plan
Golden: a `cache.hit` line with `receipt_id` and `inv_derivation` validates, with and without `receipt`.
Edges: a line lacking either required member is invalid; a `cache.hit` emitted by a component that computed its own `receipt_id` is not read as verified (OG-57); a reused result makes no claim of fresh execution (OG-16).
Known failure modes: a path that emits `cache.hit` found after the inventory.
Fuzz and stress: not applicable, because no component serves.

The fixtures are the task's first commit and follow the corpus README's rule (T2).

## Contracts touched
`parley-vous.cache.hit`: two new required members, breaking against its current draft; the schema's version follows spec §4.5 and the change is recorded in its changelog entry. `spec/parley-vous-v0.3.md`: new text on identification and verification.

## Docs and changelog
`spec/parley-vous-v0.3.md`; `CHANGELOG.md`, Unreleased.

## Risks
A consumer reads `receipt_id` as verification; the spec text says it asserts identification only, and OG-57's fixture shows the reading.

## Definition of Done
The pull request holds the release-surface inventory for each package and the generated diff. The SDL change and generated files are one commit and the package syncs the next; the pull request merges with a merge commit. A serving component, when one is proposed, is a new issue.
