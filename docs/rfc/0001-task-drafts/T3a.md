# T3a: The specification states the Law and the RFC 0001 rules of §1.2a, §1.3, §3.3, §9 and §10

Labels: `lane:inbox`, `type:task`, `documentation`

---

```yaml
.dag: issue-dag/2
.id: flyingrobots/parley-vous#NEW
.kind: task
.type: task
.blocked_by: [flyingrobots/parley-vous#NEW-T1]
.size_hours: 8
```

## Outcome
`spec/parley-vous-v0.3.md` states the Law of Non-Overstatement and the rules RFC 0001 gives for §1.2a, §1.3, §3.3, reuse, §9 and §10.

## Scope
- `spec/parley-vous-v0.3.md`: §1.2a (the Law and the substitution rule, with Tables 0a and 0b), §1.3, the word "reuse" in §2.3, §5.3 and §5.4, §9, and §10 questions 3 and 4.
- `spec/parley-vous-v0.3.md` §3.3: the text the owner approved in the contracts file, applied in this revision and not as an isolated edit.

## Out of scope
- The related-work note and proposal, and the five checks of flyingrobots/parley-vous#513: T3b (flyingrobots/parley-vous#NEW-T3b).
- The reader behavior the §3.3 text describes: T8c1 (flyingrobots/parley-vous#NEW-T8c1), whose fixtures test it. The doctor's report of an `end` that disagrees with the exit status: T9 (flyingrobots/parley-vous#NEW-T9).
- The identity text: T15a (flyingrobots/parley-vous#NEW-T15a). The text on identification and verification for `cache.hit`: T5a (flyingrobots/parley-vous#NEW-T5a). The §8 projection text: T6 (flyingrobots/parley-vous#NEW-T6). The extension table: T13 (flyingrobots/parley-vous#NEW-T13).
- Any schema change: no schema version moves here.
- The inventory of shipped text against Table 0 (OG-49): T16 (flyingrobots/parley-vous#NEW-T16).

## Prerequisites
- [ ] flyingrobots/parley-vous#NEW-T1: the reconciliation makes this task a child of flyingrobots/parley-vous#437 and records that flyingrobots/parley-vous#513 is absorbed by T3b and not by this part.

## Safe intermediate state
The specification's prose is ahead of the schemas and the readers: it states rules that later tasks encode and implement. No schema, generated file or package changes, and `bun run check` passes.

## Acceptance
- [ ] §1.2a holds the Law as ratified.
- [ ] §1.3 states C7's rule and no more than it: `seq` orders records within a run; `t` records the writer's clock; across runs `t` may define a named display order or a writer-reported temporal window, and establishes neither happens-before nor data dependence.
- [ ] §2.3, §5.3 and §5.4 say "reuse".
- [ ] §9 names asker, principal, view, budget, authority, evidence and scope apart.
- [ ] §10 questions 3 and 4 are closed with a reference to where each is answered.
- [ ] The approved text for spec §3.3 is applied with this revision, not alone (the criterion the plan lists under T8c; the text is the two quoted sentences after Table 3c of the contracts file).
- [ ] `bun run check` passes. No schema version moves.
- [ ] Evidence: the diff; a reviewer's confirmation that questions 3 and 4 are answered by text that exists.

## Background
This is the normative part of task T3 of RFC 0001's task plan (`docs/rfc/0001-task-plan.md`, Table 2), gate rows F7, F8, F9 and F10 (Table 3), under ADR 0010 (`docs/adr/0010-observer-geometry-compatibility.md`, Accepted, ratified 2026-12-09 at `d21920cf`). The owner split T3 into normative specification alignment (this task) and the related-work corrections (T3b); T3's approved 12 hours is the estimate for the two together. The governing rules are RFC 0001's C7, C10 (with Tables 0a and 0b) and C6 (`docs/rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md`). The sentence on `t` was corrected by the final design review (P6, `docs/rfc/0001-decisions.md`). The §3.3 text is in `docs/rfc/0001-contracts.md` after Table 3c, approved "to be applied with the gated specification revision and not as an isolated edit"; the owner ruled that the edit belongs here and that T8c's part tests the behavior. It is a child of flyingrobots/parley-vous#437. F8 and F10 are closed by review of text, not by a test.

## Approach
Each section is edited to the RFC's rule and no further. Run-time lock: `spec/parley-vous-v0.3.md`, taken with `git locks with` for the merge of this task's own sections (task plan Table 2a; not declared in `.holds`). T15a, T5a, T6 and T13 contend for the same file and edit other sections.

## Test plan
Golden: `bun run check` over the revised specification.
Edges: every JSON example in the edited sections still validates against the schema it names.
Known failure modes: a sentence on `t` that says more than C7; a §10 question closed by pointing at text that does not exist; the §3.3 text reworded from the approved sentences.
Fuzz and stress: not applicable, because only prose changes.

## Contracts touched
The normative specification's prose in §1.2a, §1.3, §2.3, §3.3, §5.3, §5.4, §9 and §10. No message schema version moves.

## Docs and changelog
`spec/parley-vous-v0.3.md`; `CHANGELOG.md`, Unreleased.

## Risks
Normative text lands before the readers that satisfy it; the first release is gated on T16, which is where a shipped overstatement is caught (OG-49).

## Definition of Done
The pull request holds the diff and the reviewer's confirmation for questions 3 and 4 by name. It does not close flyingrobots/parley-vous#513; T3b's does. It merges with a merge commit.
