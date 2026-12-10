# T8d: The writer names its `inv` derivation

Labels: `lane:inbox`, `type:enhancement`

---

```yaml
.dag: issue-dag/2
.id: flyingrobots/parley-vous#NEW
.kind: task
.type: feature
.blocked_by: [flyingrobots/parley-vous#NEW-T7a]
.size_hours: 8
```

## Outcome
The core writer names the derivation of every `inv` it emits, refuses `inv` when told an input is unbound, and states the run's claim about its input footprint as testimony.

## Scope
- The core writer: `inv_derivation` beside every `inv`; the refusal of `inv` for an input it is told is unbound; the input-footprint claim (`inputs_complete` on the head, `complete` on `parley-vous.receipt.inputs`).
- The directory, index row and fixture of the case this task owns: OG-04.
- `CHANGELOG.md`: the core's derivation name.

## Out of scope
- The `inv_derivation`, `inputs_complete` and `complete` members in the schemas: T7a (flyingrobots/parley-vous#NEW-T7a).
- The output footprint's `complete` and the case OG-33: T10b (flyingrobots/parley-vous#NEW-T10b).
- The readers' line-level rule that `inv` and `inv_derivation` are both present or both absent, with its negative fixtures: T18 (flyingrobots/parley-vous#NEW-T18). This task owns correct emission of the pair.
- The reader's fold and ruling keyed on `(inv_derivation, inv)`, failing closed, and OG-13 and OG-37: T8c3 (flyingrobots/parley-vous#NEW-T8c3).
- What each package carries: T17 (flyingrobots/parley-vous#NEW-T17), where the packages run the core. This task does not wait for the adapters flyingrobots/parley-vous#243 and flyingrobots/parley-vous#218. "Each legacy writer names its own derivation" is no longer a planned outcome (task plan, "The legacy writers").
- Verifying a completeness claim against the actual footprint: nowhere. The owner ruled: "Don't add an actual-footprint verification capability."

## Prerequisites
- [ ] flyingrobots/parley-vous#NEW-T7a: the `inv_derivation`, `inputs_complete` and `complete` members this task's writer emits. The plan's edge from T10 is not kept: the output footprint's claim is T10b's, and nothing this task writes is in the output message.

## Safe intermediate state
The core writer emits `inv_derivation` with every `inv`, refuses `inv` for an unbound input and states an input-footprint claim only as its caller gives one. The TypeScript and Python packages carry what they carried until their adapters land; T17 shows each.

## Acceptance
- [ ] The core names its derivation. What each package carries is shown at T17, where the packages run the core; this task does not wait for the adapters.
- [ ] The writer's interface refuses `inv` when told an input is unbound (OG-04).
- [ ] Every carrier of `inv` the core writer emits (the bootstrap line, the head, `receipt.inputs`) has `inv_derivation` beside it, and the carriers of one run agree (contracts, the paragraphs after Table 5; RFC C6: "repeated carriers MUST agree").
- [ ] Input-footprint completeness is the producer's testimony: the writer states the run's claim from the closed set `claimed_complete`, `known_partial`, `unknown`, as `inputs_complete` on the head and as `complete` on `receipt.inputs`, at the footprint-record level and on no input descriptor; on `receipt.inputs` it is stated once (contracts Table 5 and the `InputDescriptor` section; RFC C5).
- [ ] Where the caller makes no claim the member is omitted, which a reader treats as `unknown` (Table 5: "Absent means unstated"); the writer never writes `claimed_complete` on its own account, and nothing in this task verifies a claim (RFC C5: "A producer's own completeness claim is testimony. A verifier's finding is a separate check").
- [ ] Evidence: the fixture; the core's derivation name in the changelog.

## Background
This is task T8d of RFC 0001's task plan (`docs/rfc/0001-task-plan.md`, Table 2), gate row F13 (Table 3), also named under F9, under ADR 0010 (`docs/adr/0010-observer-geometry-compatibility.md`, Accepted, ratified 2026-12-09 at `d21920cf`). The plan's Table 2 describes the task as "`inv_derivation`; refuses `inv` for an unbound input; completeness claims", and its acceptance criteria had no line for the third. The owner's correction restores it: "T8d owns input-footprint completeness behavior; T10's writer part owns output-footprint completeness; the schema tasks own their vocabulary. Preserve the established distinction between producer testimony and independently verified completeness." The third, fourth and fifth lines under Acceptance are that restoration, each from the cited text. The governing rules are RFC 0001's C5 and C6. The governing contracts, in `docs/rfc/0001-contracts.md`: Table 5 (bootstrap and head) and the paragraphs after it; the section "`InputDescriptor` and `parley-vous.receipt.inputs`" ("Spec §2.2 makes `receipt.inputs` the one finalisation of the run's inputs, so `complete` is stated there once"). It is a child of flyingrobots/parley-vous#222. A test cannot see that a footprint is incomplete; it can see what the writer does when told so (RFC case OG-04).

## Approach
The OG-04 fixture first; then the derivation name as a constant of the core's `inv` construction, written wherever `inv` is; then the interface's refusal; then the claim, passed through from the caller unchanged. Rejected: emitting `inv` with a warning for an unbound input (F9 restricts `inv`); inferring `claimed_complete` from the absence of a reported gap. Run-time locks: none (task plan Table 2a); the task does not edit the SDL.

## Test plan
Golden: a run with every input bound carries `inv` and the core's `inv_derivation` on each carrier, and the caller's claim on the head and on `receipt.inputs`.
Edges: an input the writer is told is unbound, and a secret that cannot be committed, each give no `inv` (OG-04); a caller that makes no claim; a caller that claims `known_partial`.
Known failure modes: `inv` without `inv_derivation`; two carriers of one run that disagree; `claimed_complete` written by default; a derivation name that does not change when the derivation does.
Fuzz and stress: not applicable.

The fixture is the task's first commit and follows the corpus README's rule (T2).

## Contracts touched
The core writer's output: `inv_derivation` wherever `inv` appears, and the input-footprint claim where the caller gives one. The writer's interface: a refusal of `inv` for an unbound input, breaking for a caller that passed one. The derivation's name is a published identifier from the freeze on.

## Docs and changelog
`CHANGELOG.md`, Unreleased: the core's derivation name. The writer's documentation of `inv` and of what a completeness claim does and does not say.

## Risks
A derivation name published and then found to describe the derivation inexactly is a compatibility commitment; the name is reviewed against the construction before the freeze.

## Definition of Done
The pull request holds the OG-04 fixture's run, on the named `origin/main` commit and at its own head, and the changelog line naming the core's derivation. The issue closes on merge; the per-package table is T17's.
