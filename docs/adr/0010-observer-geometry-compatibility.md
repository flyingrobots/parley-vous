# ADR 0010: Should Observer Geometry compatibility be a foundational requirement of Parley-vous, and what must it change before the first release?

Status: **proposed**, 2026-12-07. Not accepted. Nothing here is implemented, and no schema or spec text moves until the owner decides. The design is [RFC 0001](../rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md); the work it would cause is the [proposed task plan](../rfc/0001-task-plan.md).

Numbers 0003 to 0009 are taken by records on research branches that are not yet on `main`, so this record is 0010.

## Contents

- [Summary](#summary)
- [Context](#context)
- [The options](#the-options)
- [Recommendation](#recommendation)
- [Consequences](#consequences)
- [Earlier decisions this would revise](#earlier-decisions-this-would-revise)
- [The decisions asked of the owner](#the-decisions-asked-of-the-owner)

## Summary

The question is whether Parley-vous adopts twelve evidence rules as mandatory core semantics, with six optional capabilities above them, and whether the eleven changes that would otherwise become major versions land before the first release. The recommendation is yes to both: adopt the core, and gate the first release on the eleven and on nothing else.

## Context

Parley-vous records what a program reports it did, and says so (spec §1.2a). Observer Geometry is the owner's research on what an observer can and cannot justify from what it holds. A review on 2026-12-07 ruled that compatibility with it is foundational and gave twelve design rulings. RFC 0001 turns those into rules, fields and negative conformance cases.

Three facts bound the decision:

- **Nothing is released.** No `parley-vous.*` schema has a released snapshot and no package is published under that name (RFC 0001, Table 1). Every change is a draft edit today.
- **A release is being prepared.** Draft PR flyingrobots/parley-vous#363 will freeze the schemas for flyingrobots/parley-vous#224. After that, a closed set cannot widen, a guarantee cannot weaken and a member cannot become required without a major version (spec §4.5).
- **A defect is suspected in the current draft.** The reader's reference describes load defects that have no place on the lens, while the lens can state that nothing was left out. If so, a reader can overstate its coverage today. This rests on documentation and is not yet shown by a failing test.

## The options

| Option | What it does | Cost | Risk |
| --- | --- | --- | --- |
| A. Adopt the core; land the freeze-critical changes before first release | Adds the Law of Non-Overstatement and the other core rules to the spec, and makes changes F1 to F11 of RFC 0001 as draft edits. Additive fields and capabilities follow later | Eleven changes across four messages and six spec sections, with sixteen negative fixtures. Delays #224 by that work | The fields are designed before a second program has used them |
| B. Adopt the core as text; leave the schemas | Adds the rules to the spec now. Schemas freeze as drafted and change later | Small now. Later: `parley-vous.lens` 2.0.0 and `parley-vous.cache.hit` 2.0.0 at least | The first released reader can emit a lens the specification's own law forbids |
| C. Adopt the core; release without the reader | The first release carries the writer only. `lens`, `query` and `history.transform` stay drafts | The reader ships later; `cache.hit` still needs its change now | Two release trains where the owner asked for lockstep |
| D. Decline | Compatibility stays a direction, as §9's note says today | None now | Each later step is a breaking change, made after tools depend on the old meaning |

_Table 1. The options._

## Recommendation

**Option A.** The freeze-critical list is short and each item is free today. The larger designs (causal links, retention records, output binding, attestation) are additive and do not need to be built before release; they need only the reservations that keep them additive. That keeps the first release close while making sure no released message has to change its meaning to become honest.

## Consequences

- The spec gains a normative law that binds readers and the doctor, which are today described by informative sections. §8 and §9 stay informative except where a rule here names them.
- `parley-vous.lens`, `parley-vous.query`, `parley-vous.cache.hit` and `parley-vous.history.transform` change in place as drafts, each recorded in its Unreleased changelog entry, then regenerated and re-synced by the documented procedure.
- Spec prose changes "replay" to "reuse" where it means serving a cached answer. The reader's public names that carry the old word change with it.
- Sixteen negative fixtures are added to the conformance corpus before the changes that satisfy them.
- The core is the one place each rule is implemented. The legacy TypeScript and Python writers do not gain them until they run on the core (flyingrobots/parley-vous#243, flyingrobots/parley-vous#218).
- No storage backend, signature scheme or proof mechanism becomes a requirement.

## Earlier decisions this would revise

Each was made by the owner on 2026-12-05. This record does not overrule them; it asks.

| Earlier decision | Where | What changes if this is accepted |
| --- | --- | --- |
| Making §8 and §9 normative may follow the first release | flyingrobots/parley-vous#437, ruling on #378 | Four schema changes to §8 and §9 messages would precede the release. The sections themselves stay informative |
| Causal invocation links: build later, not in the first release | ADR 0006 | Unchanged in timing. The cross-run ordering text and a reservation on the input descriptor land now so that "later" is a minor version |
| Evidence capsules and attestation: no protocol change | ADR 0005, ADR 0008 | `cache.hit` gains a required receipt identity, which both would then use |
| The related-work note: Parley "should not take" Kairos | `docs/topics/related-work/observer-geometry.md` | Narrowed to "not yet"; five distinctions are reserved |

_Table 2. Earlier decisions and the proposed revision._

## The decisions asked of the owner

1. Option A, B, C or D.
2. If A: confirm the freeze-critical list (RFC 0001, Table 14) as the gate for flyingrobots/parley-vous#224, or strike items from it.
3. The seven questions at the end of RFC 0001, of which three change the size of the work: receipt identity required now, the "replay" to "reuse" rename, and the lens outcome names.
4. Who reviews the RFC before acceptance. Under the repository's working agreement an agent does not accept this record itself.
