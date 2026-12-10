# T7b: The core carries `triggered_by` to a child and no further

Labels: `lane:inbox`, `type:enhancement`

---

```yaml
.dag: issue-dag/2
.id: flyingrobots/parley-vous#NEW
.kind: task
.type: feature
.blocked_by: [flyingrobots/parley-vous#NEW-T7a]
.size_hours: 6
```

## Outcome
A run started for a named request states that request as `triggered_by` on its bootstrap line and head, and no run inherits a link meant for another.

## Scope
- The core's transport of `triggered_by` to a child's environment, cleared or replaced for every child.
- The writer's emission of `triggered_by`.
- The link's place outside `inv`, and the secret check on it.
- The directory, index row and fixtures of the case this task owns: OG-55 (Table 2c, with T12 observing the reader's resolution). A test with a three-level process tree.

## Out of scope
- The members in the schemas, and OG-01, OG-02 and OG-17: T7a (flyingrobots/parley-vous#NEW-T7a).
- The reader's resolution of `triggered_by` by contracts Table 1c: T12 (flyingrobots/parley-vous#NEW-T12).
- The fold's key and equality, and the reader-side test that two runs of one `inv` with different links fold as the fold rule gives: T8c3 (flyingrobots/parley-vous#NEW-T8c3), moved there by the owner's execution gate ruling. This task shows transport, disclosure-safe emission and exclusion from `inv`.
- *Caused by* and *correlated with*: flyingrobots/parley-vous#440, after the release.

## Prerequisites
- [ ] flyingrobots/parley-vous#NEW-T7a: the `triggered_by` member on the bootstrap line and the head.

## Safe intermediate state
The core sets or clears the link in each child's environment, and the writer emits `triggered_by` when its caller names the request. No reader resolves the reference until T12 merges.

## Acceptance
- [ ] The link reaches a child and does not reach a grandchild unchanged: the core clears or replaces it in every child's environment. A stale value in the environment is shown not to be carried.
- [ ] The link is outside `inv`: two runs that differ only in `triggered_by` carry the same `inv` and `inv_derivation`. The link passes the secret check before it is emitted. The fold rule for two such runs is tested in a reader by T8c3.
- [ ] The writer emits `triggered_by` only when its caller names the initiating request, writes the same value on the bootstrap line and the head, and omits it when started without one.
- [ ] Evidence: the fixture for OG-55; a test with a three-level process tree.

## Background
This is the transport part of task T7 of RFC 0001's task plan (`docs/rfc/0001-task-plan.md`, Table 2), gate row F11 (Table 3: "the stale-environment test passes"), under ADR 0010 (`docs/adr/0010-observer-geometry-compatibility.md`, Accepted, ratified 2026-12-09 at `d21920cf`). The governing rule is RFC 0001's C7. The governing contract is ruling A1 in the section "`parley-vous.run.bootstrap` and `parley-vous.receipt.head`" of `docs/rfc/0001-contracts.md`: `triggered_by` "names the initiating request, never the process that merely launched this one; a writer that cannot tell omits it"; a writer that writes it writes it on both carriers and never emits two that differ (OG-55). ADR 0010 amends ADR 0006 to standardize this relation in the first release.

## Approach
The OG-55 fixture and the process-tree test first; then the core's handling of the environment; then the writer's emission. Rejected: passing the link through the environment unchanged; placing the link inside `inv`. Run-time locks: none (task plan Table 2a); this part does not edit the SDL.

## Test plan
Golden: a parent names the initiating request, the child's bootstrap line and head carry the same `triggered_by`, and the grandchild's carry its own or none.
Edges: a run started by a supervisor that did not ask for it omits the member (OG-55); a stale value already in the environment; two runs that differ only in their links, whose `inv` is equal.
Known failure modes: a bootstrap line and a head that disagree; a link that changes `inv`; a link value that fails the secret check.
Fuzz and stress: not applicable.

The fixtures are the task's first commit and follow the corpus README's rule (T2).

## Contracts touched
The environment contract between a parent and a child run: a variable the core clears or replaces. Writer output: `triggered_by` on the bootstrap line and the head when a caller names the request.

## Docs and changelog
`CHANGELOG.md`, Unreleased; the writer's documentation of the environment it sets for a child.

## Risks
A run identifier in the environment exposes an association to every child process (RFC 0001 section 7); the secret check and the clearing in every child bound it.

## Definition of Done
The pull request holds the runs of the OG-55 fixture and of the three-level process-tree test, on the named `origin/main` commit and at its own head. The issue closes on merge; the reader's observation in the OG-55 directory is T12's.
