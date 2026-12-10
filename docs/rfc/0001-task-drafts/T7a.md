# T7a: The schemas carry `from`, `origin`, `triggered_by`, `inv_derivation` and the input-footprint claim

Labels: `lane:inbox`, `type:enhancement`

---

```yaml
.dag: issue-dag/2
.id: flyingrobots/parley-vous#NEW
.kind: task
.type: feature
.blocked_by: [flyingrobots/parley-vous#NEW-T10a]
.size_hours: 5
```

## Outcome
The input descriptor, `parley-vous.receipt.inputs`, the bootstrap line and the receipt head carry the optional provenance and invocation members the contracts file gives each of them.

## Scope
- `spec/parley-vous.graphql`: the shared shape `OccurrenceRef`; on the descriptor, `from` and `origin`, mutually exclusive; on `parley-vous.receipt.inputs`, `inv_derivation` and `complete`; on the bootstrap line and the head, `inv_derivation` and `triggered_by`; on the head, `inputs_complete`. The regenerated files and each package's synced copy.
- The fixtures of the cases this task owns: OG-01, OG-02 and OG-17 (Table 2c for the first two, with T12 observing the reader's resolution).

## Out of scope
- The core carrying `triggered_by` to a child, and the writer emitting it: T7b (flyingrobots/parley-vous#NEW-T7b), which also owns OG-55.
- The writer naming its derivation, refusing `inv` for an unbound input and stating the input-footprint claim: T8d (flyingrobots/parley-vous#NEW-T8d).
- The reader's resolution of `from` and `triggered_by`: T12 (flyingrobots/parley-vous#NEW-T12). The fold keyed on `(inv_derivation, inv)`: T8c3 (flyingrobots/parley-vous#NEW-T8c3).
- `inv_derivation` on `cache.hit`: T5a (flyingrobots/parley-vous#NEW-T5a). On a lens's run section: T4a (flyingrobots/parley-vous#NEW-T4a).
- *Caused by*, *correlated with* and graph traversal: flyingrobots/parley-vous#440, after the release.

## Prerequisites
- [ ] flyingrobots/parley-vous#NEW-T10a: `from` is an `OccurrenceRef`, which names an output slot, and the slot is defined by `parley-vous.receipt.outputs`. The writer of that message (T10b) is not needed.

## Safe intermediate state
The members are optional and the schemas are drafts under Unreleased, so every line written before this merge stays valid. No writer emits the members and no reader resolves them.

## Acceptance
- [ ] The optional members exist on the descriptor, the bootstrap line and the head, with the exclusions stated.
- [ ] `inv_derivation` is on the bootstrap line, the head and `receipt.inputs`, as contracts Table 5 and the `InputDescriptor` section give it.
- [ ] The input-footprint claim is in the vocabulary: `inputs_complete` on the head and `complete` on `receipt.inputs`, each optional and closed to `claimed_complete`, `known_partial` and `unknown`, at the footprint-record level and on no input descriptor (contracts Table 5 and the `InputDescriptor` section; RFC C5).
- [ ] `bun run generate` and `bun run generate:check` pass; the generated files are committed with the SDL change, and then `bun run sync-schemas` is run in each package and committed, in the order the repository's `AGENTS.md` gives.
- [ ] Evidence: fixtures for OG-01, OG-02 and OG-17; the generated diff.

## Background
This is the vocabulary part of task T7 of RFC 0001's task plan (`docs/rfc/0001-task-plan.md`, Table 2), gate rows F11 and F13 (Table 3), under ADR 0010 (`docs/adr/0010-observer-geometry-compatibility.md`, Accepted, ratified 2026-12-09 at `d21920cf`). The owner split T7 into the provenance and invocation wire vocabulary (this task) and `triggered_by` transport and emission (T7b). The plan's Table 2 lists the members as "`from`, `origin`, `triggered_by`, `inv_derivation`, completeness"; its first criterion says only "the optional members exist … with the exclusions stated". The second and third lines under Acceptance name the members the contracts file gives, and are the vocabulary half of the owner's correction 3 on F13. The governing rules are RFC 0001's C1, C5, C6 and C7. The governing contracts, in `docs/rfc/0001-contracts.md`: "Shared shapes" (`OccurrenceRef`); the section "`parley-vous.run.bootstrap` and `parley-vous.receipt.head`" with Table 5; the section "`InputDescriptor` and `parley-vous.receipt.inputs`". The contracts file notes that "required when `inv` is present" cannot be stated by `@parley_vous_when`, "so this is a reader check unless the pinned generator gains a directive for it". A1 and A3 are ruled.

## Approach
The fixtures first; then the SDL, regeneration and the package syncs. Run-time lock: `spec/parley-vous.graphql`, taken with `git locks with` around one section only (merge `main`, regenerate, commit, sync each package, commit, merge) and not declared in `.holds` (task plan Table 2a). Regeneration (`bun run generate`) needs Docker.

## Test plan
Golden: a descriptor with `from`, and a head with `inv`, `inv_derivation`, `triggered_by` and `inputs_complete`, each validate.
Edges: `from` beside `origin` is invalid; identical bytes from different origins (OG-01); a missing producer and a declared external root (OG-02); an output referred to before its producer's `end` (OG-17); an `origin` value the schema does not list, which validates.
Known failure modes: `origin` generated as a `const`; `complete` placed on the descriptor.
Fuzz and stress: not applicable.

The fixtures are the task's first commit and follow the corpus README's rule (T2).

## Contracts touched
`InputDescriptor`, `parley-vous.receipt.inputs`, `parley-vous.run.bootstrap` and `parley-vous.receipt.head`: new optional members, additive on drafts. A new shared shape, `OccurrenceRef`.

## Docs and changelog
`CHANGELOG.md`, Unreleased, for each message changed.

## Risks
An optional member added to a draft is cheap now and a compatibility commitment after the freeze.

## Definition of Done
The pull request holds the runs of the OG-01, OG-02 and OG-17 fixtures and the generated diff. The SDL change and generated files are one commit and the package syncs the next; the pull request merges with a merge commit.
