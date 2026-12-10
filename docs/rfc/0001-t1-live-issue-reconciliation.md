# RFC 0001: T1, the reconciliation of the live issues

Status: **proposal for the owner's approval**, 2026-12-09, amended the same day for the owner's [rulings on the pull request's review](0001-decisions.md#rulings-on-the-pull-requests-review-2026-12-09). **Nothing here is applied.** No issue is filed, no existing issue or pull request is edited or commented on, and no edge is written. The owner asked for this at the ratification of [ADR 0010](../adr/0010-observer-geometry-compatibility.md#ratification-2026-12-09): "Prepare T1's live-issue reconciliation, including the exact proposed issue changes, dependency edges, task identities and resource requirements." It is the first criterion of T1 in the [task plan](0001-task-plan.md#acceptance-criteria), and it stops where that criterion stops: before any write.

The plan it reconciles is the task plan at the ratified revision `d21920cf`. A reference such as `T8a` stands for an issue that does not exist yet, so every frontmatter block below that names one is exact except for that number.

## Contents

- [What was read](#what-was-read)
- [Where the live state differs from the plan](#where-the-live-state-differs-from-the-plan)
- [Task identities](#task-identities)
- [Changes to existing issues](#changes-to-existing-issues)
- [Notes on pull requests](#notes-on-pull-requests)
- [Resource requirements](#resource-requirements)
- [Order of application](#order-of-application)
- [Limits](#limits)

## What was read

- The open issues of `flyingrobots/parley-vous`, 133 of them, with their frontmatter, on 2026-12-09 after 20:00 PST.
- `taskalisk doctor`: outcome `planned`, 0 errors, 126 warnings. `taskalisk plan`, run `01M9F29V23A9XKVB3DHYV34F1S`: `ok: true`, 104 frontier nodes, 99 isolated open nodes, edge density 0.004 (below the band), critical path #243, #218, #121, #220, #313, #224, #443.
- The bodies of #222, #223, #224, #226, #243, #218, #313, #435, #436, #437, #440, #513 and #554, and the state of PRs #363, #404, #414, #415, #417 and #447.
- `origin/main` at `d265b1a5`.

The 126 warnings are in issue bodies that this RFC does not touch (titles that join two outcomes, and bodies with a missing section). They are reported here and not fixed, because fixing one is a change to an existing issue.

## Where the live state differs from the plan

Each row is a place where [Table 2b](0001-task-plan.md#issue-topology) or a task criterion says something the live state no longer bears out. None changes a rule of the RFC. Each needs the owner's disposition before T1 is applied, and none is corrected in the task plan by this document.

| # | What the plan says | What is live | Proposed handling |
| --- | --- | --- | --- |
| 1 | T1 proposes "a dated amendment note … on each of PRs #414, #415 and #417" | All three are merged | The note is a comment on a merged pull request. The text is [below](#notes-on-pull-requests) |
| 2 | T2: the unreadable-receipt fixture of OG-06 "fails on `origin/main` in both the TypeScript and Rust readers", and the RFC's section 2 describes that defect at `e0551efa` | #534 merged since (`6a0a5acb`): a load that could not read a source now makes the lens count-only, in both readers | **Ruled 2026-12-09:** T2 runs the whole fixture against a named commit later than #534 and records the result as observed; no failure is required in advance. The task plan's T2 and the RFC's OG-06 row are amended |
| 3 | #437 becomes a container whose children are T3, T6 and T13 | #437 is titled "Milestone: …" and is a task. The repository has no ROADMAP issue, and its three containers (#222, #223, #318) are workstreams | Convert it as a workstream, and retitle it "Workstream: make spec §8 and §9 normative", since a milestone must be the child of a ROADMAP. No open issue names #437 in `.blocked_by` or `.children`, so no edge moves |
| 4 | #513 is "closed as completed by T3 or narrowed to what T3 leaves, as the owner chooses" | #513 has five acceptance checks on the related-work proposal. T3's criteria cover its terminology and not all five checks. No issue names #513 | **Ruled 2026-12-09:** T3 absorbs all five checks with their source review, and its estimate becomes 12 hours. T1 records the disposition and does not wait; T3's pull request closes #513 |
| 5 | #435 gains T11d in `.blocked_by` | #441 (the Explorer) and #443 (the MCP adapter) each name #435 in `.blocked_by` | The edge delays both by the retention work. Both also wait on #224, which waits on T16, so the edge adds no wait they do not already have |
| 6 | #224 "blocked by thirteen issues" | Thirteen: #217, #219, #221, #122, #226, #138, #243, #313, #315, #314, #423, #431, #436 | Matches. Eight open issues name #224 (#215, #225, #438 to #443) and all are delayed by T16, which is the intent of the gate |
| 7 | #243 "has draft PR #404"; #435 "with draft PR #447 open"; PR #363 holds | All three pull requests are open drafts | Matches |
| 8 | The longest path "was added up by hand" | The live critical path runs through #243, #218 and #313 to #224 | Once the tasks are filed, `taskalisk plan` replaces the hand-added path, as T1's fourth criterion says |

_Table T1-1. Differences between the plan and the live state._

## Task identities

One issue per row. `.dag` is `issue-dag/2` and `.kind` is `task` unless the row says container. `.blocked_by` is written here with plan names; at filing each becomes `flyingrobots/parley-vous#N`. Sizes are the plan's estimates. A size above 8 draws Taskalisk's size warning: nine tasks do (T4, T8c, T3, T15, T10, T8a, T7, T8b and T11c), and the plan keeps them whole because each is one outcome; whether to split any is a question for when its body is drafted.

| Plan id | Proposed title | `.type` | `.blocked_by` | `.size_hours` | Container |
| --- | --- | --- | --- | --- | --- |
| T0 | Ratify ADR 0010 | decision | none | 2 | None. Settled and proposed as not filed: see [Limits](#limits) |
| T1 | Reconcile the live issues with the RFC 0001 task plan | task | none, since T0 is settled and proposed as not filed; T0 if the owner has it filed closed | 3 | None |
| T2 | The conformance corpus has a layout, a runner and a case index | feature | T1 | 4 | None |
| T3 | The specification states the Law and the RFC 0001 rules of §1.2a, §1.3, §9 and §10 | task | T1 | 12 | #437 |
| T15 | Receipt, artifact and evidence-set identities have a reference encoder and vectors | feature | T1 | 12 | None |
| T4 | The lens and query schemas carry evidence, coverage, validation, loss and authority | feature | T2, T3, T15 | 17 | None |
| T5 | `cache.hit` names its receipt by typed identity | feature | T2, T15 | 7 | None |
| T6 | `history.transform.losses` states what an opening line can state | feature | T2, T15 | 5 | #437 |
| T10 | A writer records its outputs in `parley-vous.receipt.outputs` | feature | T2 | 12 | #222 |
| T7 | The schemas carry `from`, `origin`, `triggered_by` and `inv_derivation` | feature | T10 | 11 | None |
| T11 | Workstream: witnessed retention | container | not applicable | none | Children: T11a to T11f |
| T11a | The message `parley-vous.receipt.retention` exists as a draft | feature | T2, T15 | 4 | T11 |
| T11b | The recovery anchor is a versioned internal type | feature | T2 | 4 | T11 |
| T11c | The core's retention pass runs in six witnessed steps | feature | T11a, T11b | 9 | T11 |
| T11d | Retention recovers from an interruption in one custody | feature | T11c | 7 | T11 |
| T11e | History-segment retention holds the cross-custody invariants | feature | T11d | 4 | T11 |
| T11f | Destructive retention is enabled or disabled per custody on the evidence | task | T11d, T11e | 3 | T11 |
| T8b | The reader fixes its sources by policy before any listing | feature | T4 | 11 | #223 |
| T8a | The reader states coverage, loss and evidence identity by the contracts' tables | feature | T4, T8b | 12 | #223 |
| T8c | The reader states reported outcome and assessment separately | feature | T4, T5 | 13 | #223 |
| T8d | The writer names its `inv` derivation | feature | T7, T10 | 8 | #222 |
| T12 | The reader resolves `from` and `triggered_by` | feature | T7 | 8 | #223 |
| T9 | The doctor's verdict names its claim and its obligations | feature | T3, T8c, T12, #436 | 6 | None |
| T13 | The specification says how a reader treats what it cannot fully read | task | T3 | 3 | #437 |
| T17 | Every package is integrated at one commit with the corpus whole | task | T6, T8a, T8b, T8c, T8d, T9, T11f, T12, T13, #243, #218 | 4 | None |
| T14 | The gate set runs against every implementation | task | T17, #226, #313 | 8 | None |
| T16 | The release gate refuses without the release evidence report | feature | T14 | 8 | None |

_Table T1-2. The identity of each task: 26 tasks and one container, of which T0 is proposed as not filed, leaving 25 tasks and the container to file. The full body of each, from the canonical template of its type, is not drafted here; see [Limits](#limits)._

The edges this table adds are exactly the "Blocked by" column of the plan's Table 2, which Figure 1 of the plan draws. Five of them reach existing issues: #436 → T9, #243 → T17, #218 → T17, #226 → T14 and #313 → T14. Two more go from a new task into an existing issue, and are in the next section: T16 → #224 and T11d → #435.

No task declares `.holds` or `.meters`.

## Changes to existing issues

Each is shown as the exact text that would go to GitHub, with the plan name where a number does not exist yet. Each is a separate write, and each needs the owner's approval of its final text once the numbers are known.

### #437: a task becomes a workstream

Title: `Workstream: make spec §8 and §9 normative`. The frontmatter block becomes:

```yaml
.dag: issue-dag/2
.id: flyingrobots/parley-vous#437
.kind: container
.children: [T3, T6, T13]
```

The "Out of scope" line "Blocking #224: this may follow the first unified release." is replaced by:

```markdown
- The parts of §8 and §9 that RFC 0001's gate rows F1 to F4, F6, F10, F12 and F16 touch precede the first release (ADR 0010, accepted 2026-12-09, amending the ruling on #378). Those parts are this workstream's children T3, T6 and T13. The rest of §8 and §9 may follow the first unified release, as ruled on 2026-12-05.
```

The body's remaining sections stay as they are.

### #513: absorbed into T3

Ruled 2026-12-09. #513 is not edited by T1, and no edge is added. T3's issue lists #513's five acceptance checks in its own acceptance list, each to be checked against the cited source, and T3's pull request closes #513 once each has verified evidence.

### #537: the regression test's isolation

The owner ruled twice on 2026-12-09, and both edits are **applied**. First, the review's finding on the fixture-signing draft was moved to #537, and the regression criterion was amended to require isolated configuration. Then CodeRabbit showed that an inherited `GIT_DIR` could still send a fixture tag into another repository, and the owner approved "the narrow additional fixture-safety amendment": a controlled subprocess environment and a sentinel repository. Nothing else in #537 changed: the fix stays the one `-c` override in the fixture helper, and no production Git behavior changes.

Section 4, Scope, now holds these two bullets in place of the regression-test bullet:

```markdown
- A regression test that runs a fixture tag in a controlled subprocess environment. The fixture-only `git` helper builds the environment it gives `git` from a short list of permitted variables, and inherits nothing else. So no inherited variable that selects a repository, a worktree, an index or an object directory reaches it (`GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, `GIT_OBJECT_DIRECTORY`, `GIT_COMMON_DIR` and `GIT_NAMESPACE` among them), and no inherited configuration override does either (`GIT_CONFIG_COUNT`, `GIT_CONFIG_KEY_*`, `GIT_CONFIG_VALUE_*`, `GIT_CONFIG_PARAMETERS`). `GIT_CONFIG_GLOBAL` names a temporary file the test wrote, and `GIT_CONFIG_NOSYSTEM=1` is set. Inside that environment the test runs once with `tag.gpgsign` on and once with it off. With it on, the test fails before the change and passes after it. Passing the command is not enough: the test also asserts that the tag is lightweight. For a fixture tag on a commit, `git cat-file -t "refs/tags/$tag"` prints `commit`; an annotated tag would print `tag`.
- A sentinel regression for the repository itself. The test makes a second disposable repository and names it in its own process environment through `GIT_DIR` before the fixture helper runs. The fixture tag is then found in the fixture repository and nowhere else, and the sentinel's refs are the same before and after.
```

Section 7, Definition of Done, now holds this bullet in place of the one on configuration:

```markdown
- The fixture helper's `git` subprocess runs in an environment the helper constructs from permitted variables, and not in the inherited one: no inherited repository-selection, worktree, index, object-directory or configuration variable reaches it, `GIT_CONFIG_GLOBAL` names a temporary file and `GIT_CONFIG_NOSYSTEM=1` is set. The helper's `-c tag.gpgsign=false` is the fix for the fixtures; it is not that isolation. Nothing is read from or written to the contributor's global or repository Git configuration, and no repository but the fixture's is written: a sentinel repository named through an inherited `GIT_DIR` is unchanged by the test.
```

### #222 and #223: new children

#222's `.children` gains T10 and T8d at the end of its list of seventeen. #223's becomes:

```yaml
.dag: issue-dag/2
.id: flyingrobots/parley-vous#223
.kind: container
.children: [flyingrobots/parley-vous#288, flyingrobots/parley-vous#289, flyingrobots/parley-vous#290, flyingrobots/parley-vous#291, flyingrobots/parley-vous#292, flyingrobots/parley-vous#299, T8a, T8b, T8c, T12]
```

Nothing else in either body changes.

### #224: the release waits for T16

```sh
taskalisk edit --add-edge "T16->flyingrobots/parley-vous#224"
```

And one comment on #224:

```markdown
**Hold, 2026-12-09.** ADR 0010 is accepted (RFC 0001, ratified at `d21920cf`). The schema freeze and the first release wait for the release evidence report of RFC 0001's task T16, which shows gate rows F1 to F16 against the release artifacts. This issue is blocked by that task. Nothing in this issue's scope changes.
```

### #435: retention of a reader's receipts waits for the witnessed pass

```sh
taskalisk edit --add-edge "T11d->flyingrobots/parley-vous#435"
```

The owner confirmed this edge on 2026-12-09, with the condition that closing it "does not independently authorize enabling destructive retention before its applicable safety obligations are verified": T11f and T17 still decide that.

### #440: what follows the release

No frontmatter change. One line is added under "Scope":

```markdown
- The first release already standardizes two of the four relations as optional members, *triggered by* and *derived from* (ADR 0010, accepted 2026-12-09; RFC 0001 tasks T7 and T12). This issue keeps what follows the release: *caused by*, *correlated with*, and graph traversal.
```

### #226, #313, #436, #243 and #218

No change. Each becomes a prerequisite of a new task through that task's own `.blocked_by`.

## Notes on pull requests

Each is one comment. The earlier rulings are not edited.

**PR #414 (ADR 0005, portable evidence capsules), merged:**

```markdown
**Amended by ADR 0010, accepted 2026-12-09.** The capsule still needs no protocol change, and its packaging identity and per-file raw SHA-256 values stay as this record describes. What changes is around it: `cache.hit` gains a required `receipt_id`, and a capsule that names a receipt uses that typed identity in addition to the raw digest of the file. The two digests of one file differ by construction. Option B stays deferred.
```

**PR #415 (ADR 0006, causal invocation links), merged:**

```markdown
**Amended by ADR 0010, accepted 2026-12-09.** Two of the four relations are standardized in the first release as optional members: *triggered by*, on the bootstrap line and the head, and *derived from*, as `from` on an input descriptor. *Caused by* and *correlated with* stay tool-owned, and no name is reserved for them. The instruction not to collapse the four relations is kept. Graph traversal stays later, as ruled.
```

**PR #417 (ADR 0008, independent receipt attestation), merged:**

```markdown
**Amended by ADR 0010, accepted 2026-12-09.** The attester still needs no protocol message. It names its subject by the typed `receipt_id` as well as by the raw digest, so that its findings refer to the same identity a `cache.hit` or a manifest does. Its three constraints stand.
```

**PR #363 (schema snapshots and package pins), open draft:**

```markdown
**Hold, 2026-12-09.** ADR 0010 is accepted. The schema-freezing and release portion of this pull request waits for the release evidence report of RFC 0001's task T16. The hold is binding until the owner lifts it.
```

**PR #447 (retention for a reader's own receipts, #435), open draft:**

```markdown
**Hold, 2026-12-09.** #435 adds a destructive retention path, and under ADR 0010 it waits for RFC 0001's task T11d (recovery and the retention invariants under interruption). This pull request holds until then.
```

## Resource requirements

These are the plan's [shared resources](0001-task-plan.md#shared-resources), restated for filing. None is a `.holds` entry, because no task holds one for its whole duration: each key is taken with `git locks with` around one section of work.

| Lock key | Tasks that take it | For what section |
| --- | --- | --- |
| `spec/parley-vous.graphql` | T15, T4, T5, T6, T10, T7, T11a | Merge `main`, regenerate, commit, sync each package, commit, merge |
| `spec/parley-vous-v0.3.md` | T3, T15, T5, T6, T13, and T8c's sentence for §3.3 | The merge of the task's own sections |
| `crates/parley-vous-core/src/read/` | T8a, T8b, T8c, T12, T5 | The merge of the task's own change |
| None | T2, T17 and every task that writes fixtures | The corpus: each task writes under the case directories it owns |
| None | Every task | `CHANGELOG.md`, Unreleased: entries are appended |

_Table T1-3. Run-time lock keys._

Regeneration needs Docker (`bun run generate`). The `cargo` checks need the pinned toolchain and `wasm-tools`. Neither is a contended resource across worktrees.

## Order of application

When, and only when, the owner authorizes it:

1. Done on 2026-12-09: the owner disposed of rows 2 and 4 of Table T1-1.
2. The owner reads the drafted bodies on `rfc-0001-task-drafts` and the concerns in their README. Nothing is filed before the exact drafts are approved (P3).
3. The tasks are filed in an order that lets each `.blocked_by` name an existing number: T1 first, then by the waves of Figure 1. `taskalisk doctor` runs after each write.
4. The T11 container is filed with its six children; #437, #222 and #223 are edited; the two `--add-edge` writes are made, one per run.
5. The comments are posted.
6. `taskalisk plan` compiles the graph, and its critical path replaces the hand-added one in the task plan.

## Limits

- **T0 is settled without an issue (ruled 2026-12-09).** "Do not file an issue. The accepted ADR and ratification commit establish settlement." The evidence is ADR 0010's status line and ratification section, and the decisions file's Table 10, in commit `7967ff35`, with the ratified revision `d21920cf` named in each.
- **The task bodies are drafted, and the owner did not approve them as written** ([decisions, Table 12](0001-decisions.md#rulings-on-the-task-drafts-2026-12-09)). Nine tasks are to be split and seven corrections made, in one bounded redraft on the same branch. Table T1-2 above is the identity of the tasks before that redraft. The 25 task bodies and the T11 container body are on the branch `rfc-0001-task-drafts`, under `docs/rfc/0001-task-drafts/`, at commit `a6309b2f`, each from the canonical template of its type, with a README that lists the drafter's concerns for the owner. They are kept off this pull request so that it stays the record of the accepted design. They total 195 hours, the plan's 197 less T0's 2. Nothing is filed.
- **Titles are proposals.** Each was written to name one outcome. None has been run through `taskalisk create`'s preview, which is where a title that joins two outcomes is reported.
- **The live state was read once.** An issue edited after the reading is not reflected.
- **The edges were checked for cycles by reading**, not by compiling: #224's prerequisites, #243's and #218's, and the new tasks' were followed by hand, and no path returns to its start. `taskalisk edit` checks each edge again before it writes.

## The pull request's review

CodeRabbit reviewed this pull request at `ef3257c5` and requested changes in six threads. One concerned this file and was fixed in `6bed97ee`. The other five were returned to the owner, who accepted all five on 2026-12-09 ([decisions, Table 11](0001-decisions.md#rulings-on-the-pull-requests-review-2026-12-09)).

| Thread | Ruling | What was done |
| --- | --- | --- |
| Contracts, Table 3b-iii: a tool-owned status beside an unread error | Approved | Row 8a added; row 9's condition, the caption and the mixed cases of OG-59 amended |
| Contracts, the failed sidecar's entry | Approved, with `receipt_unit` specified | The member added to the manifest entry type, the membership rule, the member order and Table 9; T15's vectors extended |
| Task plan, the legacy writers | Approved | A reduction needs its scope, edge, matrix and graph changes each approved, and T16 records them. No adapter edge is removed |
| Task plan, T1's criterion on #513 | Approved | T1 records the disposition; T3 absorbs the five checks and closes #513 |
| The fixture-signing draft | Approved, moved to #537 | The draft is deleted and its links point to #537 (#555). The edit to #537 is [above](#537-the-regression-tests-isolation), approved and applied on 2026-12-09 |

_Table T1-4. The five review threads and their dispositions._
