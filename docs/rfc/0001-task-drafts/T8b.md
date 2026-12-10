# T8b: The reader fixes its sources by policy before any listing

Labels: `lane:inbox`, `type:enhancement`

---

```yaml
.dag: issue-dag/2
.id: flyingrobots/parley-vous#NEW
.kind: task
.type: feature
.blocked_by: [flyingrobots/parley-vous#NEW-T4]
.size_hours: 11
```

## Outcome
Every released entry point that lists, opens or probes an evidence source fixes its sources from an explicitly selected policy first, and refuses with a typed refusal before any acquisition where it cannot.

## Scope
- The Rust core reader, the TypeScript reader and the reading command: the set of sources fixed from the policy and configuration before the first listing.
- The three typed refusals, in the contract's order, at every released entry point.
- The inventory of released entry points that list, open or probe a source, each taking the authority or leaving the released surface.
- The order of the authority check and the reading run's own writer-side retention.
- The host's check that establishes the local user's authority context, for the shipped command.
- Source selection: the admitted and refused mechanisms.
- The refusal's instruction text.
- The fixtures of the cases this task owns: OG-23, OG-44 and the reduced OG-38 (Table 2c), and OG-51; the positive and negative host-context fixtures; the source-selection fixtures.

## Out of scope
- The `authority` and `RequestedAuthority` schema members: T4 (flyingrobots/parley-vous#NEW-T4).
- The manifest and the lens's coverage over the admitted sources: T8a (flyingrobots/parley-vous#NEW-T8a).
- Showing OG-51 against the installed command and packages: T17 (flyingrobots/parley-vous#NEW-T17).
- The inventory of shipped sentences about `local-user`: T16 (flyingrobots/parley-vous#NEW-T16).
- A policy that excludes evidence, a user-owned configuration that selects a policy, and cases OG-07, OG-22 and OG-39 to OG-43: after the first release.
- Protocol status for the configuration's format, its trust checks, the argument syntax, the refusal's wording or the refusal's carrier: nowhere. They are decided here and are not protocol.

## Prerequisites
- [ ] flyingrobots/parley-vous#NEW-T4: the query's `authority` and the lens's effective `authority` are the schema members this task's reader reads and writes.

## Safe intermediate state
A read with no explicitly selected policy is refused at every released entry point, in the unreleased Rust core and TypeScript package. A caller of `main` that relied on a default policy or on built-in source discovery is refused with an instruction; nothing built from `main` is released in this state.

## Acceptance
- [ ] The set of sources is fixed from the policy and configuration before the first listing.
- [ ] Over the in-memory filesystem, with every list and open recorded, a read opens nothing outside those sources, and two stores that differ only outside them give byte-identical output but for the read's own `run` and `t`.
- [ ] Each of the three refusals is given in the contract's order, before anything is listed, opened or probed, shown by the recorded filesystem calls (OG-51). None depends on anything in a source. No code path reads a policy from the environment.
- [ ] The boundary is an inventory, made in this task, of every released entry point that lists, opens or probes a source: in TypeScript today `queryReceipts`, `openRecords`, `loadReceipts`, `readReceiptFile`, `readHistorySegment`, `readFileLines` and receipt-location discovery, with the Rust and command equivalents. Each either takes the authority and refuses without it, or leaves the released surface. The OG-51 fixture runs the three refusals against each.
- [ ] The reading command is itself a run, and today the writer runs retention before the handler (`write/tool.ts`), which lists the receipt directory. The authority check comes before the run starts, or the run's own writer-side retention is deferred until after it: no list, open or probe of a source precedes a refusal, the run's own bookkeeping included, and the recording says which calls are the writer's.
- [ ] The host authority context (owner's execution obligation, 2026-12-09): the task demonstrates an authority context that the host establishes independently of the request. Launching the command is not that demonstration, and neither is supplying a path.
- [ ] The task states what the shipped command, which is its own host, checks to establish the local user's context, with at least one positive fixture, in which the check passes and the read proceeds, and negative fixtures, in which it fails and the read is refused: a caller the host does not trust supplying a path, and a launch that satisfies nothing but having been launched.
- [ ] An entry point for which no such check can be demonstrated refuses `local-user`, which is what the contract gives where the context is not established.
- [ ] Source selection (V1, W1), refused, each with a fixture: an inherited environment variable with no enabling configuration; built-in discovery (the working directory, `XDG_STATE_HOME`, the home directory) with no source argument and no enabling configuration.
- [ ] Source selection (V1, W1), admitted, each with a fixture, within an established context: a caller's explicit source argument; a configuration the host trusts; the same variable and the same discovery where that configuration enables them.
- [ ] The refusal's instruction: the refusal a local user meets says how to configure sources or select them explicitly. A fixture shows the text is the same over two stores that differ in what they hold.
- [ ] Decided here, and not protocol: the configuration's format; the checks that make it trusted; the command's argument syntax; the refusal's wording; and how a refusal is carried (a thrown error, an exit status, a line).
- [ ] No shipped text describes `local-user` as multi-tenant authorization (T16's inventory).
- [ ] Evidence: the recorded calls of both runs; the fixture for OG-51; the positive and negative host-context fixtures.

## Background
This is task T8b of RFC 0001's task plan (`docs/rfc/0001-task-plan.md`, Table 2), gate row F4 (Table 3), under ADR 0010 (`docs/adr/0010-observer-geometry-compatibility.md`, Accepted, ratified 2026-12-09 at `d21920cf`). The governing rule is RFC 0001's C4 (authority precedes observation; disclosure is independent). The governing contract is the U2, V1 and W1 rulings in the `parley-vous.query` section of `docs/rfc/0001-contracts.md`: no default policy; the three typed refusals (`authority.policy_required`, `authority.policy_unsupported`, `authority.policy_not_applicable`) and their order; what "every read" covers; the authority context the host establishes; the exhaustive list of selection mechanisms; the refusal's instruction. The host authority context is an execution obligation the owner set on 2026-12-09 (`docs/rfc/0001-decisions.md`). It is a child of flyingrobots/parley-vous#223. F4 cannot be shown in full before the freeze: the first release ships one policy, `local-user`, which excludes nothing, so the gate can show that a read opens nothing outside its sources and no more (task plan, under Table 3). One of the plan's 11 hours is the fixture writing moved here from the earlier T2.

## Approach
The entry-point inventory and the fixtures first, run over an in-memory filesystem that records every list and open; then the refusals ahead of acquisition at each entry point; then the host-context check and the selection mechanisms. The choices this task makes that are not protocol are recorded in the pull request. Rejected: a default policy inferred from a local launch (U2); a policy read from the environment; an operating-system permission standing in for the selected policy. Run-time lock: `crates/parley-vous-core/src/read/`, taken with `git locks with` for the merge of this task's change and not declared in `.holds` (task plan Table 2a). T8a follows this task by a real edge.

## Test plan
Golden: a read with `local-user` explicitly selected, an established context and an explicit source argument proceeds and opens nothing outside its sources.
Edges: a read that names no policy; one naming a policy or version the reader does not implement; one naming `local-user` where the host does not establish the context; a spoofed `on_behalf_of` or requested policy (OG-23); a read with default configuration, nothing of which reaches the shared stream (OG-44); each refused and each admitted selection mechanism; the reading run's own retention listing.
Known failure modes: a probe or listing before the refusal; refusal text that varies with what a store holds; an exported loader left outside the inventory.
Fuzz and stress: two stores that differ only outside the admitted sources give byte-identical output but for the read's own `run` and `t` (the reduced OG-38).

The fixtures are the task's first commit and follow the corpus README's rule (T2).

## Contracts touched
Every released read entry point of the Rust core, the TypeScript package and the command: the authority becomes a required input and the refusals a new typed result, breaking for a caller of the unreleased packages. Exported names that neither take the authority nor refuse leave the released surface. New and not protocol: the configuration's format, the command's argument syntax and the refusal's wording and carrier.

## Docs and changelog
`CHANGELOG.md`, Unreleased; the command's `--help` and the reader's README, which state how sources and the policy are selected and do not describe `local-user` as multi-tenant authorization.

## Risks
The host-context check for a command that is its own host may not be demonstrable on a platform; the entry point then refuses `local-user` there, which the contract gives. The task holds five decisions that are not protocol, and each could reopen in review. At 11 hours it draws the size warning.

## Definition of Done
The pull request holds the entry-point inventory, the recorded filesystem calls of both runs with the writer's calls marked, the OG-51 run against each entry point, the host-context fixtures, and the record of each not-protocol decision. The issue closes on merge; OG-51 against the installed artifacts is T17's.
