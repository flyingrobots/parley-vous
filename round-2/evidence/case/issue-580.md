```yaml
.dag: issue-dag/2
.id: flyingrobots/parley-vous#580
.kind: task
.type: feature
.blocked_by: [flyingrobots/parley-vous#558]
.size_hours: 4
```

## Outcome
The shipped command, as its own host, has a stated check that establishes the local user's authority context, and reports the context as not established where the check fails.

## Scope
- The check the shipped command makes to establish the local user's context, and its result: established or not established.
- The configuration the host trusts: its format, and the checks that make it trusted.
- The host-context fixtures, positive and negative, written as a named part in the OG-51 directory, whose row is T8b2's.

## Out of scope
- Refusing a read, and the three typed refusals at each released entry point: T8b2 (T8b2), which also shows that the read proceeds or is refused under each of this task's fixtures.
- Source selection within an established context: T8b2.
- The command's argument syntax, the refusal's wording and its carrier: T8b2.
- Authenticating a principal, or any policy but `local-user`: after the first release.

## Prerequisites
- [ ] flyingrobots/parley-vous#558: the corpus layout that the host-context fixtures are written into.

## Safe intermediate state
The check exists and nothing consults it yet. Reads on `main` behave as before until T8b2 merges.

## Acceptance
- [ ] The host authority context (owner's execution obligation, 2026-12-09): the task demonstrates an authority context that the host establishes independently of the request. Launching the command is not that demonstration, and neither is supplying a path.
- [ ] The task states what the shipped command, which is its own host, checks to establish the local user's context, with at least one positive fixture, in which the check passes, and negative fixtures, in which it fails: a caller the host does not trust supplying a path, and a launch that satisfies nothing but having been launched. That the read then proceeds or is refused is shown by T8b2 with these fixtures.
- [ ] An entry point for which no such check can be demonstrated reports the context as not established, so that `local-user` is refused there, which is what the contract gives where the context is not established.
- [ ] If a usable host authority context cannot be established, that result is returned to the owner at once, before the dependent reader tasks proceed (owner's ruling, 2026-12-09: "If T8b1 cannot establish a usable host authority context, return that result immediately"). The dependent tasks are T8b2 and, through it, T8a1, T8a2, T8c4 and T8c2.
- [ ] Decided here, and not protocol: the configuration's format; the checks that make it trusted.
- [ ] Evidence: the positive and negative host-context fixtures.

## Background
This is the first of two parts of task T8b of RFC 0001's task plan (`docs/rfc/0001-task-plan.md`, Table 2), gate row F4 (Table 3), under ADR 0010 (`docs/adr/0010-observer-geometry-compatibility.md`, Accepted, ratified 2026-12-09 at `d21920cf`). The owner split T8b into effective authority-context establishment (this task) and enforcement before acquisition at released entry points (T8b2). The governing rule is RFC 0001's C4. The governing contract is ruling V1 in the `parley-vous.query` section of `docs/rfc/0001-contracts.md`: "Source selection is a request, not a grant. Two things are established separately, and the second never stands in for the first", the first being "the authority context, by the host", established "independently of the request"; and a path supplied by a caller the host does not trust does not establish it. The owner also ruled that "implementation choices within an established contract are not automatically separate owner decisions", which is how the two choices under Acceptance are held here. It is a child of flyingrobots/parley-vous#223.

## Approach
The fixtures first; then the check, as one function of the host's own state that takes nothing from the request. If no check can be demonstrated for the shipped command on a platform, that is a feasibility finding and is returned as one, and the context is reported not established there. Run-time lock: `crates/parley-vous-core/src/read/` if the check lives there, taken with `git locks with` for the merge and not declared in `.holds` (task plan Table 2a).

## Test plan
Golden: the positive fixture, in which the check passes.
Edges: a caller the host does not trust supplying a path; a launch that satisfies nothing but having been launched; a configuration that claims to belong to a user and fails the trust checks.
Known failure modes: a check that reads anything from the request; operating-system permission to read a file taken as establishing the context.
Fuzz and stress: not applicable.

The fixtures are the task's first commit and follow the corpus README's rule (T2).

## Contracts touched
New, and not protocol: the format of the configuration the host trusts and the checks that make it trusted. No schema changes.

## Docs and changelog
`CHANGELOG.md`, Unreleased; the command's documentation of what it checks, which does not describe `local-user` as multi-tenant authorization.

## Risks
A check that can be demonstrated on one platform and not another leaves `local-user` refused on the second, which the contract gives and which a user will meet as a refusal.

## Definition of Done
The pull request holds the statement of what the command checks, the fixtures and their runs, and the record of the two choices that are not protocol. The issue closes on merge; the read-level effect is T8b2's.

