# T8d: The writer names its `inv` derivation

Labels: `lane:inbox`, `type:enhancement`

---

```yaml
.dag: issue-dag/2
.id: flyingrobots/parley-vous#NEW
.kind: task
.type: feature
.blocked_by: [flyingrobots/parley-vous#NEW-T7, flyingrobots/parley-vous#NEW-T10]
.size_hours: 8
```

## Outcome
The core writer names the derivation of every `inv` it emits, and its interface refuses `inv` when told an input is unbound.

## Scope
- The core writer: `inv_derivation` beside every `inv`; the refusal of `inv` for an input it is told is unbound; the completeness claims the plan's Table 2 names for this task.
- The fixture of the case this task owns: OG-04.
- `CHANGELOG.md`: the core's derivation name.

## Out of scope
- The `inv_derivation` and completeness members in the schemas: T7 (flyingrobots/parley-vous#NEW-T7).
- The reader's fold and ruling keyed on `(inv_derivation, inv)`, and OG-13 and OG-37: T8c (flyingrobots/parley-vous#NEW-T8c).
- `parley-vous.receipt.outputs` and the completeness case OG-33: T10 (flyingrobots/parley-vous#NEW-T10).
- What each package carries: T17 (flyingrobots/parley-vous#NEW-T17), where the packages run the core. This task does not wait for the adapters flyingrobots/parley-vous#243 and flyingrobots/parley-vous#218. "Each legacy writer names its own derivation" is no longer a planned outcome (task plan, "The legacy writers").
- A verifier of a completeness claim: nowhere, not planned for the first release.

## Prerequisites
- [ ] flyingrobots/parley-vous#NEW-T7: the `inv_derivation` and completeness members this task's writer emits.
- [ ] flyingrobots/parley-vous#NEW-T10: the footprint record of outputs, at whose level a completeness claim is made.

## Safe intermediate state
The core writer emits `inv_derivation` with every `inv` and refuses `inv` for an unbound input. The TypeScript and Python packages carry what they carried until their adapters land; T17 shows each.

## Acceptance
- [ ] The core names its derivation. What each package carries is shown at T17, where the packages run the core; this task does not wait for the adapters.
- [ ] The writer's interface refuses `inv` when told an input is unbound (OG-04).
- [ ] Evidence: the fixture; the core's derivation name in the changelog.

## Background
This is task T8d of RFC 0001's task plan (`docs/rfc/0001-task-plan.md`, Table 2), gate row F13 (Table 3), also named under F9, under ADR 0010 (`docs/adr/0010-observer-geometry-compatibility.md`, Accepted, ratified 2026-12-09 at `d21920cf`). The governing rules are RFC 0001's C5 and C6 (invocation identity has a limited, versioned meaning). The plan's Table 2 describes the task as "`inv_derivation`; refuses `inv` for an unbound input; completeness claims"; its acceptance criteria state the first two and no criterion for the third. It is a child of flyingrobots/parley-vous#222. A test cannot see that a footprint is incomplete; it can see what the writer does when told so (RFC case OG-04).

## Approach
The OG-04 fixture first; then the derivation name as a constant of the core's `inv` construction, written wherever `inv` is; then the interface's refusal. Rejected: emitting `inv` with a warning for an unbound input (F9 restricts `inv`). Run-time locks: none (task plan Table 2a); the task does not edit the SDL.

## Test plan
Golden: a run with every input bound carries `inv` and the core's `inv_derivation`.
Edges: an input the writer is told is unbound, and a secret that cannot be committed, each give no `inv` (OG-04).
Known failure modes: `inv` without `inv_derivation`; a derivation name that does not change when the derivation does.
Fuzz and stress: not applicable.

The fixture is the task's first commit and follows the corpus README's rule (T2).

## Contracts touched
The core writer's output: `inv_derivation` wherever `inv` appears. The writer's interface: a refusal of `inv` for an unbound input, breaking for a caller that passed one. The derivation's name is a published identifier from the freeze on.

## Docs and changelog
`CHANGELOG.md`, Unreleased: the core's derivation name. The writer's documentation of `inv`.

## Risks
A derivation name published and then found to describe the derivation inexactly is a compatibility commitment; the name is reviewed against the construction before the freeze.

## Definition of Done
The pull request holds the OG-04 fixture's run, on the named `origin/main` commit and at its own head, and the changelog line naming the core's derivation. The issue closes on merge; the per-package table is T17's.
