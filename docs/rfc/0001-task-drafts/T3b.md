# T3b: The related-work note and proposal agree with their Observer Geometry source

Labels: `lane:inbox`, `type:task`, `documentation`

---

```yaml
.dag: issue-dag/2
.id: flyingrobots/parley-vous#NEW
.kind: task
.type: task
.blocked_by: [flyingrobots/parley-vous#NEW-T1]
.size_hours: 4
```

## Outcome
The related-work note defers Kairos and holds Table 0, and the related-work proposal meets the five acceptance checks of flyingrobots/parley-vous#513, each checked against the cited source.

## Scope
- The related-work note on Observer Geometry under `docs/topics/related-work/`: Kairos deferred, and Table 0.
- The related-work proposal, its §9.F2 comparison and its example, for the five acceptance checks of flyingrobots/parley-vous#513.

## Out of scope
- The normative specification: T3a (flyingrobots/parley-vous#NEW-T3a).
- Publishing a spec version, assigning a schema id or changing runtime query behavior: out of scope in flyingrobots/parley-vous#513 and here.
- The inventory of shipped text against Table 0 (OG-49): T16 (flyingrobots/parley-vous#NEW-T16).

## Prerequisites
- [ ] flyingrobots/parley-vous#NEW-T1: it records the owner's disposition of flyingrobots/parley-vous#513, which this task absorbs and closes.

## Safe intermediate state
Only informative documentation changes. `bun run check` passes.

## Acceptance
- [ ] The related-work note defers Kairos and holds Table 0.
- [ ] flyingrobots/parley-vous#513, check 1, checked against the cited source and not only reworded: the proposal and the §9.F2 comparison state both the predicate-robustness condition and the distortion condition.
- [ ] flyingrobots/parley-vous#513, check 2, likewise: the proposal distinguishes computational effort from answer-size limits and preserves surface selection.
- [ ] flyingrobots/parley-vous#513, check 3, likewise: the same-answer statement conditions on matching view, scope, budget, window and observed records as applicable.
- [ ] flyingrobots/parley-vous#513, check 4, likewise: the example marks the loss bound as unknown where only a count is known.
- [ ] flyingrobots/parley-vous#513, check 5, likewise: the #51 justification names the correct cheap projection direction and preserves the need for a path back to records.
- [ ] `bun run check` passes. No schema version moves.
- [ ] Evidence: the diff; for each of the five checks, the passage of the source it was checked against.
- [ ] The pull request closes flyingrobots/parley-vous#513.

## Background
This is the related-work part of task T3 of RFC 0001's task plan (`docs/rfc/0001-task-plan.md`, Table 2), gate row F10 (Table 3), under ADR 0010 (`docs/adr/0010-observer-geometry-compatibility.md`, Accepted, ratified 2026-12-09 at `d21920cf`). The owner ruled on 2026-12-09 that T3 absorbs all five acceptance checks of flyingrobots/parley-vous#513 with the source review each asks for, and then, on the first drafts, that #513 "is absorbed here and closed by the part that carries its five checks, not re-implemented elsewhere". The governing text is RFC 0001's Table 0 and C12 (`docs/rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md`). It is a child of flyingrobots/parley-vous#437. No task waits for this one but the integration (T17), which needs it because gate row F10 names the related-work text.

## Approach
Each of the five checks is read against the passage of the Observer Geometry source it cites before the proposal's wording changes; where the source allows more than one representation the proposal keeps the question open. Run-time locks: none (task plan Table 2a).

## Test plan
Golden: `bun run check` over the revised note and proposal.
Edges: the illustrative lens example still parses under its fence label.
Known failure modes: a check reworded without reading its source; Table 0 copied with a row's "adopts" where the RFC says "narrows".
Fuzz and stress: not applicable, because only prose changes.

## Contracts touched
None. The related-work note and proposal are informative.

## Docs and changelog
The note and the proposal under `docs/topics/related-work/`; no changelog entry, because no behaviour changes.

## Risks
A wrong reading of the source in one of the five checks would be found by the reviewer of the recorded passage.

## Definition of Done
The pull request holds the diff and, for each of the five checks, the passage of the source it was checked against. It closes this issue and flyingrobots/parley-vous#513, once each of the five has verified evidence.
