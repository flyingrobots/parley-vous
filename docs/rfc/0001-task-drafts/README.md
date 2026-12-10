# RFC 0001: draft issue bodies for the owner's approval

Status: **drafts, 2026-12-09. Nothing here is approved, and nothing is filed.** No issue was created, edited or commented on in making these files. They are step 2 of the [order of application](../0001-t1-live-issue-reconciliation.md#order-of-application): the exact title and body of each issue the [task plan](../0001-task-plan.md) will file, for the owner to approve before anything is written to GitHub (P3). T0 is not drafted, because the owner ruled it is not filed.

## How to read a draft

Each file opens with the plan id and the proposed title, then the proposed labels, then a rule; everything below the rule is the exact issue body. Three things in a body are placeholders until filing:

- `.id: flyingrobots/parley-vous#NEW` takes the number GitHub assigns.
- `flyingrobots/parley-vous#NEW-T8a` in `.blocked_by`, in `.children` or in prose stands for the issue that plan task will become.
- An existing issue is written with its real number.

No body declares `.holds` or `.meters`. The run-time lock keys of the plan's [Table 2a](../0001-task-plan.md#shared-resources) are named under each body's Approach.

Titles, `.type`, `.blocked_by` and `.size_hours` are those of [Table T1-2](../0001-t1-live-issue-reconciliation.md#task-identities). Each Acceptance list is the plan's [criteria](../0001-task-plan.md#acceptance-criteria) for that task, with its Evidence line as the last item or last but one. Labels follow the canonical templates and the repository's label list: `lane:inbox` with `type:enhancement` for a feature, `lane:inbox` with `type:task` for a task, and `documentation` added on T1, T3 and T13. The repository has no `type:feature` label.

## Index

| Plan id | Title | `.type` | Blocked by | Hours | File |
| --- | --- | --- | --- | --- | --- |
| T1 | Reconcile the live issues with the RFC 0001 task plan | task | none | 3 | [T1.md](T1.md) |
| T2 | The conformance corpus has a layout, a runner and a case index | feature | T1 | 4 | [T2.md](T2.md) |
| T3 | The specification states the Law and the RFC 0001 rules of §1.2a, §1.3, §9 and §10 | task | T1 | 12 | [T3.md](T3.md) |
| T15 | Receipt, artifact and evidence-set identities have a reference encoder and vectors | feature | T1 | 12 | [T15.md](T15.md) |
| T4 | The lens and query schemas carry evidence, coverage, validation, loss and authority | feature | T2, T3, T15 | 17 | [T4.md](T4.md) |
| T5 | `cache.hit` names its receipt by typed identity | feature | T2, T15 | 7 | [T5.md](T5.md) |
| T6 | `history.transform.losses` states what an opening line can state | feature | T2, T15 | 5 | [T6.md](T6.md) |
| T10 | A writer records its outputs in `parley-vous.receipt.outputs` | feature | T2 | 12 | [T10.md](T10.md) |
| T7 | The schemas carry `from`, `origin`, `triggered_by` and `inv_derivation` | feature | T10 | 11 | [T7.md](T7.md) |
| T11 | Workstream: witnessed retention | container | not applicable; children T11a to T11f | none | [T11.md](T11.md) |
| T11a | The message `parley-vous.receipt.retention` exists as a draft | feature | T2, T15 | 4 | [T11a.md](T11a.md) |
| T11b | The recovery anchor is a versioned internal type | feature | T2 | 4 | [T11b.md](T11b.md) |
| T11c | The core's retention pass runs in six witnessed steps | feature | T11a, T11b | 9 | [T11c.md](T11c.md) |
| T11d | Retention recovers from an interruption in one custody | feature | T11c | 7 | [T11d.md](T11d.md) |
| T11e | History-segment retention holds the cross-custody invariants | feature | T11d | 4 | [T11e.md](T11e.md) |
| T11f | Destructive retention is enabled or disabled per custody on the evidence | task | T11d, T11e | 3 | [T11f.md](T11f.md) |
| T8a | The reader states coverage, loss and evidence identity by the contracts' tables | feature | T4, T8b | 12 | [T8a.md](T8a.md) |
| T8b | The reader fixes its sources by policy before any listing | feature | T4 | 11 | [T8b.md](T8b.md) |
| T8c | The reader states reported outcome and assessment separately | feature | T4, T5 | 13 | [T8c.md](T8c.md) |
| T8d | The writer names its `inv` derivation | feature | T7, T10 | 8 | [T8d.md](T8d.md) |
| T12 | The reader resolves `from` and `triggered_by` | feature | T7 | 8 | [T12.md](T12.md) |
| T9 | The doctor's verdict names its claim and its obligations | feature | T3, T8c, T12, #436 | 6 | [T9.md](T9.md) |
| T13 | The specification says how a reader treats what it cannot fully read | task | T3 | 3 | [T13.md](T13.md) |
| T17 | Every package is integrated at one commit with the corpus whole | task | T6, T8a, T8b, T8c, T8d, T9, T11f, T12, T13, #243, #218 | 4 | [T17.md](T17.md) |
| T14 | The gate set runs against every implementation | task | T17, #226, #313 | 8 | [T14.md](T14.md) |
| T16 | The release gate refuses without the release evidence report | feature | T14 | 8 | [T16.md](T16.md) |

_Table D-1. The twenty-five task drafts and the one container draft._

## Total

The twenty-five tasks add up to **195 hours**: 3 + 4 + 12 + 12 + 17 + 7 + 5 + 12 + 11 + 4 + 4 + 9 + 7 + 4 + 3 + 12 + 11 + 13 + 8 + 8 + 6 + 3 + 4 + 8 + 8. That is the plan's "about 197" less T0's 2, added by hand from the index above. The container T11 has no hours of its own; its six tasks are 31 of the 195. No critical path was recomputed here: the plan's hand-added path stands until `taskalisk plan` compiles the filed graph.

## Concerns for the owner

The drafts keep every task as the plan has it. Nothing was split, and no criterion was dropped or weakened. Four Acceptance lines restate an obligation the plan puts outside the task's own bullet list: T4's "reported and not worked around" (from its governing-contracts paragraph), T11d's line on injected stops (from the rule the plan states for all of T11), and T17's two lines from T2's criteria. Where a task as planned fails the one-outcome test of the Taskalisk writing guide (one sentence, one review, one need), it is drafted whole and the concern is recorded here.

### Sizes above 8 hours

Nine tasks are above 8 hours and will each draw Taskalisk's size warning: T4 (17), T8c (13), T3 (12), T15 (12), T10 (12), T8a (12), T7 (11), T8b (11) and T11c (9). Table T1-2's prose says "eight tasks do". The table's own figures give nine; T11c at 9 is probably the one not counted.

### Where the plan and Table T1-2 disagree, or the plan disagrees with itself

- **T1's blocker.** The plan's Table 2 still lists T1 as blocked by T0, and its text below Table 2b says T1 names no unfiled blocker. Table T1-2 says none. The draft follows Table T1-2: `.blocked_by: []`.
- **`.type`.** The plan's Table 2 has a "Kind" column that says Task for every row. The `feature` and `task` types are Table T1-2's alone. The drafts follow Table T1-2.
- **T1 and merged pull requests.** T1's criterion says a note is "proposed on each of PRs #414, #415 and #417". Table T1-1 finds all three merged, so each note is a comment. The criterion is kept as the plan words it, and the Background says what Table T1-1 found.
- **T1 and #437.** The criterion says "conversion to a container … as Table 2b gives". The reconciliation proposes a workstream and a new title. The criterion is kept as written.
- **T1 and #537.** The reconciliation prepares an edit to #537. It is a ruling on the pull request's review and is in neither Table 2b nor T1's criteria, so the draft puts it out of scope. If the owner wants T1 to carry it, the draft needs a criterion the plan does not have.
- **T1's fourth criterion** covers drafting and filing the task issues, which is this set of drafts and the filing that follows. T1's own issue is one of the issues that criterion files.
- **T8d and "completeness claims".** The plan's Table 2 describes T8d as "`inv_derivation`; refuses `inv` for an unbound input; completeness claims". Its acceptance criteria have two lines and an Evidence line, and none of them mentions completeness. The draft's Scope names the phrase and its Acceptance has no check for it. Either a criterion is missing from the plan or the phrase should leave Table 2.
- **T7's members.** Table 2 lists "`from`, `origin`, `triggered_by`, `inv_derivation`, completeness". T7's first criterion says only "the optional members exist on the descriptor, the bootstrap line and the head, with the exclusions stated", without naming them, and the title omits completeness. Which member goes on which carrier is left to the contracts file.
- **Regeneration is a criterion for some SDL tasks and not others.** T15, T4 and T11a each have a criterion that `bun run generate` and `generate:check` pass. T5, T6, T10 and T7 also edit the SDL (Table 2a) and have no such criterion. The drafts name regeneration and Docker under Approach for all seven and add no Acceptance line to the four.
- **T11d and invariant 1.** T11d's criterion says each of invariants 1 to 6 and 8 to 11 has a test named for it. Its fixture list names an invariant for every fixture and none for invariant 1; invariant 1 appears in T11c's criterion. The draft keeps both as written. Which task holds the test named for invariant 1 is not stated.
- **The legacy lock** is a criterion of T11b (recognized) and of T11d (handled). Both are kept.
- **T13's fixtures.** T13 is a specification task whose Evidence is "fixtures for OG-28". Those fixtures state reader behavior, and no task's criteria say a reader is changed to meet the extension table. If a reader on `main` does not already behave so, the fixtures stay failing with no owner for the fix.
- **T8c and the §3.3 sentence.** "Applied with the gated specification revision (T3), not alone" can be read as T3's pull request carrying the sentence or as T8c adding it to the revision T3 made. Table 2a lists T8c as a writer of the specification file, so the draft takes the second reading. T3 is a prerequisite of T8c only through T4.
- **T16's second run.** The criterion that the corpus and the gate run again after the freeze commit and before publication cannot hold when T16's pull request merges, because the freeze is #224's and #224 waits for T16. The draft keeps the criterion and says the owner decides whether T16 stays open until then or the run is recorded under #224.
- **T17 carries two obligations stated only in T2's criteria**: checking the corpus README's rule, and the runner failing on an absent or failing gate fixture from T17 on. The draft lists both under T17's Acceptance and says where each comes from.
- **Cases with no stated owner.** OG-19 and OG-60 are named in T8a's criteria, but not in its Evidence line and not in Table 2c. OG-45 and OG-57 are named in the criteria of T15 and T5 the same way. The drafts give each to the task whose criterion names it. OG-58 is built by T4 and made to pass by T8a; the draft gives its directory to T4.
- **T11b's blocker T2.** T11b owns no gate case and writes no file under a case directory that the plan names; its Evidence is "the decoder's tests". The edge from T2 is kept as planned and its reason in the draft is thin.

### Tasks that seem to fail the one-outcome test

Each is drafted whole. The Outcome sentence in several of them needs an "and" to be honest, which is the test's first sign.

- **T1**: edits to existing issues, comments on five pull requests, the filing of twenty-six issues and a recompiled plan. It is a sequence of steps with separate results.
- **T2**: the title names three artifacts, and the OG-06 fixture with its recorded run in two readers is a fourth that the title does not name. The fixture could merge without the runner and be useful.
- **T3**: the Law, §1.3, the renaming to reuse, §9, §10, the related-work note and the five checks of #513. #513 was a 4-hour task of its own until the ruling of 2026-12-09.
- **T15**: specification text, an SDL type, a Rust encoder, two more constructions and an oracle rebuilt by a second person. T4, T5, T6 and T11a each need a different part. The generator's possible refusal is a decision riding with code.
- **T4**: two messages, four shapes, reader checks and a hand-built corpus. The corpus must exist "before either reader is changed" and could merge alone.
- **T5**: a schema change, a rename of public names in two packages, specification text and a release-surface inventory. The title names only the first.
- **T6**: a schema change, writer behavior and §8 text.
- **T10**: a new message and the writer's emission and slot interface. T7 needs the message; T8d needs the writer.
- **T7**: schema members on three carriers, transport through a process tree and writer emission. The title names only the schema.
- **T11b** and **T11e**: each has a criterion that something "is decided here" (the anchor's encoding; how a pass learns of an anchor in another custody). The writing guide gives a decision its own task.
- **T11f**: the whole task is a decision per custody, typed `task`. A `decision` type may fit it better.
- **T8a**: at least eight separately testable behaviors (load defects, coverage, drill-down, `validation.unvalidated`, `evidence.identity`, withheld units, Table 1d, the manifest's entries), in two readers.
- **T8b**: refusals, an entry-point inventory, the order of retention and the authority check, the host-context demonstration, source selection, the instruction text, and five choices "decided here, and not protocol".
- **T8c**: outcome and assessment, `support`, two named defect fixes, Table 3d, a specification sentence, the human rendering and the fold key. The plan's Table 2 row for it joins four things with semicolons.
- **T9**: the claim model, and the report of an `end` that disagrees with the exit status. They could pass or fail apart.
- **T17**: a matrix, a one-commit build, a per-package table, a check of the corpus, a change to the runner and a run against installed artifacts.
- **T16**: the report's form, the gate's refusals, a second run at release time and a reviewed inventory of shipped text.

T11a, T11c, T11d, T8d, T12, T13 and T14 read as one outcome each.

### What the drafts add that is not in the plan

The plan gives criteria, blockers, sizes and lock keys. The templates also ask for Outcome, Out of scope, Safe intermediate state, Approach, Test plan, Contracts touched, Docs and changelog, Risks and a Definition of Done, and the plan has no text for these. Those sections are this drafting's own reading of the plan and the contracts, and each needs the owner's eye:

- **Prerequisite reasons.** The plan states a reason for some edges (T10 before T7; T15 before T4 and T11a; T8b before T8a; #436 before T9). For the others the reason in the draft is inferred, and for T3 before T4, T13 and T9 the plan says only "for reasons of content".
- **Rejected alternatives** under Approach are inferred from the rulings and the contracts, not quoted from a decision.
- **"Breaking"** under Contracts touched is this drafting's judgment about unreleased drafts. No schema's actual version or changelog state was read to confirm it.
- **Labels** are proposals. `documentation` on T1, T3 and T13 follows #555's usage and is not in the template.
- **T11's body** has prose and a table under Purpose beyond the template's one sentence, because the plan gives the container a rule (a named test for each invariant) that belongs to no single child.

### What was not checked

- No body was run through `taskalisk create`'s preview, `taskalisk doctor` or `taskalisk plan`. The placeholder references do not compile, so none could be.
- The contracts file and the RFC were read for the names of their tables, sections and cases, and for the passages the plan cites. They were not read in full, and no citation beyond a table's caption or a case's row was checked against the rule's text. The eleven retention invariants were not read one by one.
- The live issues were not re-read, apart from #435 and #555 for house style, #513 for its five checks, and the titles, states and labels of #218, #222, #223, #226, #243, #313, #436 and #437. Every other statement about a live issue is taken from Table 2b and the reconciliation, which read them once on 2026-12-09.
- No code was read. File names such as `write/tool.ts`, the entry points listed in T8b and the two defects named in T8c are copied from the plan. Whether a reader on `main` already meets any criterion is not known.
- The specification's section numbers (§1.2a, §1.3, §2.3, §3.3, §5.3, §5.4, §8, §9, §10) are the plan's and were not checked against `spec/parley-vous-v0.3.md`.
- The related-work files under `docs/topics/related-work/` were confirmed to exist as a directory; the proposal, its §9.F2 comparison and its example were not opened.
- `bun run check` validates the JSON examples in these files, of which there are none. It does not check their links, their wording or their frontmatter.
