# RFC 0001: T1, the reconciliation of the live issues

Status: **applied on 2026-12-10** under the [final filing authorization](0001-decisions.md#final-filing-authorization-2026-12-10); first proposed 2026-12-09 and amended for the owner's rulings since. The 39 tasks are flyingrobots/parley-vous#557 to #595 and the T11 container is #596; every change to an existing issue and every note below was made, with assigned numbers added after task identifiers where they existed. The settlement evidence, with the mapping from task to issue and a link to each edit, is on #557. The rest of this document is kept as the proposal it was. The conditions the owner set before the first write are in that record. The owner asked for this at the ratification of [ADR 0010](../adr/0010-observer-geometry-compatibility.md#ratification-2026-12-09): "Prepare T1's live-issue reconciliation, including the exact proposed issue changes, dependency edges, task identities and resource requirements." It is the first criterion of T1 in the [task plan](0001-task-plan.md#acceptance-criteria), and it stops where that criterion stops: before any write. On 2026-12-09 the owner's [execution gate rulings](0001-decisions.md#execution-gate-rulings-2026-12-09) approved the decomposition into 39 tasks; this document is synchronized with it. Filing is authorized on conditions that hold before the first write: the edge T8d to T18 applied throughout, focused independent confirmation of the contract amendments, this pull request through its ordinary merge gate and merged, and the live issues and the proposed graph rechecked ([Table 14](0001-decisions.md#final-filing-authorization-2026-12-10)).

The plan it reconciles is the task plan at the ratified revision `d21920cf`. A reference such as `T8a1` stands for an issue that does not exist yet, so every frontmatter block below that names one is exact except for that number.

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

One issue per row. `.dag` is `issue-dag/2` and `.kind` is `task` unless the row says container. `.blocked_by` is written here with plan names; at filing each becomes `flyingrobots/parley-vous#N`. Sizes are the plan's estimates. A size above 8 draws Taskalisk's size warning: one task does, T11c at 9 hours, which the owner kept whole (ruled 2026-12-09). The nine that drew it at the baseline (T4, T8c, T3, T15, T10, T8a, T7, T8b and T11c) became this set when the owner split eight of them and T5.

| Plan id | Proposed title | `.type` | `.blocked_by` | `.size_hours` | Container |
| --- | --- | --- | --- | --- | --- |
| T0 | Ratify ADR 0010 | decision | none | 2 | None. Settled and not filed (ruled 2026-12-09): see [Limits](#limits) |
| T1 | Reconcile the live issues with the RFC 0001 task plan | task | none | 3 | None |
| T2 | The conformance corpus has a layout, a runner and a case index | feature | T1 | 4 | None |
| T3a | The specification states the Law and the RFC 0001 rules of §1.2a, §1.3, §3.3, §9 and §10 | task | T1 | 8 | #437 |
| T3b | The related-work note and proposal agree with their Observer Geometry source | task | T1 | 4 | #437 |
| T15a | The specification fixes the receipt, artifact and evidence-set identity encodings, with independent vectors | feature | T2 | 7 | None |
| T15b | `EvidenceManifest` is declared in the SDL as a type that is not a message | feature | T15a | 2 | None |
| T15c | The Rust core computes the three identities and gives every identity vector | feature | T15a | 4 | None |
| T4a | The lens and query schemas carry evidence, coverage, validation, loss and authority | feature | T2, T3a, T15b | 8 | None |
| T4b | The decision-table corpus for coverage and loss is built by hand from the contracts' tables | feature | T2 | 5 | None |
| T4c | Both readers refuse a lens or query that breaks a rule the schema cannot state | feature | T4a | 4 | None |
| T5a | `cache.hit` names its receipt by typed identity | feature | T2, T15b | 4 | None |
| T5b | The reader's public names call the eligibility ruling reuse | feature | T1 | 3 | None |
| T6 | `history.transform.losses` states what an opening line can state | feature | T2, T15a | 5 | #437 |
| T10a | The message `parley-vous.receipt.outputs` exists as a draft | feature | T2 | 4 | #222 |
| T10b | The core writer records its outputs under run-unique slots | feature | T10a | 8 | #222 |
| T7a | The schemas carry `from`, `origin`, `triggered_by`, `inv_derivation` and the input-footprint claim | feature | T10a | 5 | None |
| T7b | The core carries `triggered_by` to a child and no further | feature | T7a | 6 | None |
| T11 | Workstream: witnessed retention | container | not applicable | none | Children: T11a to T11f |
| T11a | The message `parley-vous.receipt.retention` exists as a draft | feature | T2, T15b | 4 | T11 |
| T11b | The recovery anchor is a versioned internal type | feature | T1 | 4 | T11 |
| T11c | The core's retention pass runs in six witnessed steps | feature | T11a, T11b | 9 | T11 |
| T11d | Retention recovers from an interruption in one custody | feature | T11c | 7 | T11 |
| T11e | History-segment retention holds the cross-custody invariants | feature | T11d | 4 | T11 |
| T11f | Destructive retention is enabled or disabled per custody on the evidence | task | T11d, T11e | 3 | T11 |
| T8b1 | The host establishes the local user's authority context independently of the request | feature | T2 | 4 | #223 |
| T8b2 | Every released read entry point fixes its sources by policy before any listing | feature | T4a, T8b1 | 8 | #223 |
| T8a1 | The reader states coverage, validation and loss by the contracts' tables | feature | T4a, T4b, T8b2 | 8 | #223 |
| T8a2 | The reader builds the evidence manifest over its admitted sources | feature | T4a, T8b2, T15c | 4 | #223 |
| T8c1 | The reader states reported outcome and assessment separately | feature | T4a | 6 | #223 |
| T13 | The specification says how a reader treats what it cannot fully read | task | T3a | 3 | #437 |
| T18 | The readers treat a line they cannot fully read as the extension table gives | feature | T4a, T5a, T7a, T8d, T13 | 7 | #223 |
| T8c3 | The reader folds and rules on the pair of derivation and `inv` | feature | T5b, T7a, T8c1, T18 | 5 | #223 |
| T8c4 | Every rendering of coverage carries the claim's coordinates | feature | T8a1 | 2 | #223 |
| T8c2 | The reader preserves noninterference for policy-withheld runs | feature | T8a2, T8c3, T8c4 | 6 | #223 |
| T8d | The writer names its `inv` derivation | feature | T7a | 8 | #222 |
| T12 | The reader resolves `from` and `triggered_by` | feature | T7a | 8 | #223 |
| T9 | The doctor's verdict names its claim and its obligations | feature | T3a, T8c1, T12, #436 | 6 | None |
| T17 | Every package is integrated at one commit with the corpus whole | task | T3b, T4c, T5a, T6, T7b, T8c2, T8d, T9, T10b, T11f, T18, #243, #218 | 4 | None |
| T14 | The gate set runs against every implementation | task | T17, #226, #313 | 8 | None |
| T16 | The release gate refuses without the release evidence report | feature | T14 | 8 | None |

_Table T1-2. The identity of each task, as the owner approved the decomposition on 2026-12-09: thirty-nine tasks and one container to file, 210 hours, with T0 settled and not filed. The titles and frontmatter are those of the drafted bodies on the branch `rfc-0001-task-drafts`; this table was generated from them. Each body is from the canonical template of its type; see [Limits](#limits)._

The edges this table adds are exactly the "Blocked by" column of the plan's Table 2, which Figure 1 of the plan draws. There are 76 of them. Five start at existing issues: #436 → T9, #243 → T17, #218 → T17, #226 → T14 and #313 → T14. Two more go from a new task into an existing issue, and are in the next section: T16 → #224 and T11d → #435.

No task declares `.holds` or `.meters`.

## Changes to existing issues

Each is shown as the exact text that would go to GitHub, with the plan name where a number does not exist yet. Each is a separate write, and each needs the owner's approval of its final text once the numbers are known.

### #437: a task becomes a workstream

Title: `Workstream: make spec §8 and §9 normative`. The frontmatter block becomes:

```yaml
.dag: issue-dag/2
.id: flyingrobots/parley-vous#437
.kind: container
.children: [T3a, T3b, T6, T13]
```

The "Out of scope" line "Blocking #224: this may follow the first unified release." is replaced by:

```markdown
- The parts of §8 and §9 that RFC 0001's gate rows F1 to F4, F6, F10, F12 and F16 touch precede the first release (ADR 0010, accepted 2026-12-09, amending the ruling on #378). Those parts are this workstream's children T3a, T3b, T6 and T13. The rest of §8 and §9 may follow the first unified release, as ruled on 2026-12-05.
```

The body's remaining sections stay as they are.

### #513: absorbed into T3b

Ruled 2026-12-09. #513 is not edited by T1, and no edge is added. T3 is drafted as two parts, and T3b carries the related-work corrections. T3b's issue lists #513's five acceptance checks in its own acceptance list, each to be checked against the cited source, and T3b's pull request closes #513 once each has verified evidence.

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

#222's `.children` gains T10a, T10b and T8d at the end of its list of seventeen. #223's becomes:

```yaml
.dag: issue-dag/2
.id: flyingrobots/parley-vous#223
.kind: container
.children: [flyingrobots/parley-vous#288, flyingrobots/parley-vous#289, flyingrobots/parley-vous#290, flyingrobots/parley-vous#291, flyingrobots/parley-vous#292, flyingrobots/parley-vous#299, T8a1, T8a2, T8b1, T8b2, T8c1, T8c2, T8c3, T8c4, T12, T18]
```

Nothing else in either body changes.

### #224: the release waits for T16, and reruns after the freeze

```sh
taskalisk edit --add-edge "T16->flyingrobots/parley-vous#224"
```

One line is added to #224's Acceptance list. The owner approved it "exactly as written" on 2026-12-09 ([decisions, Table 13](0001-decisions.md#execution-gate-rulings-2026-12-09)); it carries the run that T16 no longer holds, since T16 closes before the freeze:

```markdown
- [ ] The corpus and the gate run again after the commit that freezes the schemas and before publication, on the artifacts to be published, and publication does not proceed unless both pass; each command is recorded with the exit status of the checker itself.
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
- The first release already standardizes two of the four relations as optional members, *triggered by* and *derived from* (ADR 0010, accepted 2026-12-09; RFC 0001 tasks T7a, T7b and T12). This issue keeps what follows the release: *caused by*, *correlated with*, and graph traversal.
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
| `spec/parley-vous.graphql` | T15b, T4a, T5a, T6, T10a, T7a, T11a | Merge `main`, regenerate, commit, sync each package, commit, merge |
| `spec/parley-vous-v0.3.md` | T3a, T15a, T5a, T6, T13 | The merge of the task's own sections |
| `crates/parley-vous-core/src/read/` | T4c, T5b, T8a1, T8a2, T8b2, T8c1, T8c2, T8c3, T12, T18; and T8b1, T8c4 and T15c only if their change lands in that directory | The merge of the task's own change |
| None | T2, T17 and every task that writes fixtures | The corpus: each task writes under the case directories it owns |
| None | Every task | `CHANGELOG.md`, Unreleased: entries are appended |

_Table T1-3. Run-time lock keys._

Regeneration needs Docker (`bun run generate`). The `cargo` checks need the pinned toolchain and `wasm-tools`. Neither is a contended resource across worktrees.

## Order of application

When, and only when, the owner authorizes it:

1. Done on 2026-12-09: the owner disposed of rows 2 and 4 of Table T1-1.
2. Done on 2026-12-09: the owner read the drafted bodies and ruled twice. The decomposition into 39 tasks, the T11 container and T18 are approved, with targeted amendments ([decisions, Table 13](0001-decisions.md#execution-gate-rulings-2026-12-09)). Nothing is filed before the final filing authorization. The exact ordered list of writes for it, one row per write, is the filing manifest in the README of `docs/rfc/0001-task-drafts/` on the branch `rfc-0001-task-drafts`.
3. Before the first write, the state of each existing issue named here is read again, and the complete proposed graph is rechecked: "A preview with edges stripped is not evidence of DAG conformance. Recheck existing issue state and the complete proposed graph before filing."
4. The tasks are filed with `taskalisk create`, prerequisites before dependents, so that each `.blocked_by` names an existing number: T1 first, then in the manifest's order. A forward reference in a body's prose, to a task not yet filed, is written as its stable RFC 0001 task identifier (for example "T8a1"), and an actual number is written wherever one already exists; no second pass rewrites prose, and the complete mapping from task identifier to issue is published with T1's settlement evidence, which is how a reader resolves an identifier. A write ledger records each row as it completes, so an interrupted filing resumes without a duplicate. The placeholder line `.id: flyingrobots/parley-vous#NEW` is stripped from each body before it is filed, and the assigned identity is verified afterwards. Only assigned issue numbers are substituted for placeholders. `taskalisk doctor` runs after every write.
5. The T11 container is created through `gh issue create` with its six children, since `taskalisk create` makes only tasks, and is then validated with `taskalisk doctor`. #437, #222 and #223 are edited; the two `--add-edge` writes are made, one per run; #224 gains its acceptance line and #440 its scope line. "These are legitimate administrative adaptations, not permission to bypass graph validation."
6. The comments are posted.
7. `taskalisk plan` compiles the graph, and its critical path replaces the computed one in the task plan.

## Limits

- **T0 is settled without an issue (ruled 2026-12-09).** "Do not file an issue. The accepted ADR and ratification commit establish settlement." The evidence is ADR 0010's status line and ratification section, and the decisions file's Table 10, in commit `7967ff35`, with the ratified revision `d21920cf` named in each.
- **The task bodies are approved as a decomposition, and filing is authorized on conditions** ([decisions, Table 14](0001-decisions.md#final-filing-authorization-2026-12-10)). The owner did not approve the first 25 drafts as written ([decisions, Table 12](0001-decisions.md#rulings-on-the-task-drafts-2026-12-09)), and on 2026-12-09 approved the redraft's decomposition into 39 tasks, the T11 container and T18, with targeted amendments ([Table 13](0001-decisions.md#execution-gate-rulings-2026-12-09)). The 39 task bodies and the T11 container body are on the branch `rfc-0001-task-drafts`, under `docs/rfc/0001-task-drafts/`, with those amendments made, each from the canonical template of its type, with a README that holds the delta, the checks and the filing manifest. They are kept off this pull request so that it stays the record of the accepted design. They total 210 hours: the 204 the owner approved and 6 from the re-estimation the rulings asked for; with the settled T0's 2 the figure is 212. The longest path is 68 hours. "Gated task filing and existing-issue reconciliation beyond the specifically approved #537 amendment require the final filing authorization. Implementation, schema freezing and publication remain unauthorized." Nothing is filed.
- **Titles are the drafted bodies' titles.** Each was written to name one outcome. Each of the 39 was run through `taskalisk create`'s preview with its edges stripped, and none drew a finding; the preview refuses the container, which is why T11 is created through `gh`.
- **The live state was read once.** An issue edited after the reading is not reflected.
- **The edges were checked for cycles by a script, not by compiling.** A topological sort over the drafts' frontmatter and the existing issues' edges named here found 47 nodes, 88 edges (with T8d to T18, added on 2026-12-10) and no cycle. The existing issues' own edges were taken from the reading of 2026-12-09 and not read again. `taskalisk edit` checks each edge again before it writes, and `taskalisk plan` compiles the whole graph at the end.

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
