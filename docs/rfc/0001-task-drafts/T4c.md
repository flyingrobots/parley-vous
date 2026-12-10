# T4c: Both readers refuse a lens or query that breaks a rule the schema cannot state

Labels: `lane:inbox`, `type:enhancement`

---

```yaml
.dag: issue-dag/2
.id: flyingrobots/parley-vous#NEW
.kind: task
.type: feature
.blocked_by: [flyingrobots/parley-vous#NEW-T4a]
.size_hours: 4
```

## Outcome
Each legal-combinations rule of the lens and the query that the SDL's directives cannot state is enforced by a reader check, with a negative fixture per forbidden member.

## Scope
- A reader check, in the Rust core reader and the TypeScript reader, for each rule on T4a's list.
- A negative fixture per forbidden member.
- The fixtures of the case this task owns: OG-46 (Table 2c).

## Out of scope
- The schemas, and the attempt to state the `none_in_scope` rule as a root guard: T4a (flyingrobots/parley-vous#NEW-T4a). A rule the guard does state needs no check here.
- The values a reader writes: T8a1 (flyingrobots/parley-vous#NEW-T8a1).
- The legal combinations of `parley-vous.receipt.outputs`: T10a (flyingrobots/parley-vous#NEW-T10a). Those of `parley-vous.receipt.retention`: T11a (flyingrobots/parley-vous#NEW-T11a).
- The line-level rule that `inv` and `inv_derivation` are both present or both absent, on a lens's run section as on every other carrier: T18 (flyingrobots/parley-vous#NEW-T18), which is its one home. No check for it is written here, whatever T4a's list names.

## Prerequisites
- [ ] flyingrobots/parley-vous#NEW-T4a: the regenerated schemas, and its list of the rules the directives could not state.

## Safe intermediate state
Both readers refuse a lens or query that breaks one of the listed rules. The readers do not yet write the new members themselves.

## Acceptance
- [ ] Each legal-combinations rule that the contracts file says the directives cannot state has a reader check and a negative fixture per forbidden member.
- [ ] An empty `loss.by` beside an unknown inventory, and exact counts beside an unknown inventory, are each rejected by the reader's own check: neither `none_in_scope` nor `count_only` (OG-46).
- [ ] Evidence: the run of the negative fixtures and of OG-46 in both readers.

## Background
This is the third of three parts of task T4 of RFC 0001's task plan (`docs/rfc/0001-task-plan.md`, Table 2), gate rows F1 and F12 (Table 3), under ADR 0010 (`docs/adr/0010-observer-geometry-compatibility.md`, Accepted, ratified 2026-12-09 at `d21920cf`). The owner asked for the enforcement of constraints the generator cannot express to be "explicitly assigned"; it is assigned here. The rules are named in `docs/rfc/0001-contracts.md`: on `LossEntry`, `count` is forbidden with `unknown` and on a `not_permitted` entry, "as reader checks"; the rule that `none_in_scope` also needs `coverage.examined: whole` "is named as a reader check with a negative fixture" until the root guard is shown to state it; and whatever T4a's list adds. The plan's Table 2c gives OG-46 to T4 as "the reader's own check of a lens".

## Approach
The negative fixtures first, one per forbidden member, failing; then the check in the Rust core reader and in the TypeScript reader. Run-time lock: `crates/parley-vous-core/src/read/`, taken with `git locks with` for the merge of this task's change and not declared in `.holds` (task plan Table 2a).

## Test plan
Golden: a lens that meets every rule passes both readers' checks.
Edges: one negative fixture per forbidden member; the two situations of OG-46.
Known failure modes: a rule enforced in one reader only; a check that rejects a reserved-open value the reader does not know.
Fuzz and stress: not applicable.

The fixtures are the task's first commit and follow the corpus README's rule (T2).

## Contracts touched
Both readers: a lens or query that breaks a listed rule is now invalid to them. No schema changes here.

## Docs and changelog
`CHANGELOG.md`, Unreleased, for each reader.

## Risks
The list of rules is T4a's output, so this task's size is not known until T4a merges. If the root guard states every cross-member rule, this task reduces to the `LossEntry` checks and OG-46.

## Definition of Done
The pull request holds the list of rules with the check and the fixture named for each, and the run in both readers. The issue closes on merge.
