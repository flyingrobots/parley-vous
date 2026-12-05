# ADR 0006: Should a run name the record that caused it?

Status: **accepted** by the owner on 2026-12-05: build later. Implementation: flyingrobots/parley-vous#440. This record is research; merging it does not build the capability.

## Contents

- [Recommendation](#recommendation)
- [The idea](#the-idea)
- [Who would use it](#who-would-use-it)
- [What exists today](#what-exists-today)
- [The sketch](#the-sketch)
- [What a reader can verify, and what it cannot](#what-a-reader-can-verify-and-what-it-cannot)
- [Privacy](#privacy)
- [Protocol impact](#protocol-impact)
- [Options and cost](#options-and-cost)
- [Limits of this record](#limits-of-this-record)
- [The decision asked of the owner](#the-decision-asked-of-the-owner)
- [The owner's decision](#the-owners-decision)

## Recommendation

**Build it later, not in the first release, and only after one real pair of programs has shown the link is wanted.** A cause link would be a producer's claim that a reader can check only for existence, never for truth. The obvious way to carry it to a child process, an inherited environment variable, makes the claim wrong whenever the variable outlives the call that set it. The spec says on purpose that conforming needs "no causal graph" (spec, Lineage). Adding one optional member later costs a minor version of two messages, which §4.5 allows without breaking anything. So the protocol should wait for evidence, not grow on a guess. Until then, a tool that wants the link can write it as a record of its own, at no cost to the protocol.

If the owner wants the member in the first release anyway, the shape is option C below. It is one optional member, `cause`, on `parley-vous.run.bootstrap` and `parley-vous.receipt.head`, changed in place as drafts under Unreleased. The deciding argument for it is that no `parley-vous.*` schema is released yet.

## The idea

Today a run names its session, a period of work spanning runs, and nothing else outside itself. The idea in flyingrobots/parley-vous#382 is that a run could also name the invocation or record that caused it. An agent's step, a Taskalisk task or a test runner could then be read back as a graph: this run happened because of that record in another process. The issue asks for a design note and a build or don't-build decision. Building it is out of scope.

"Invocation" in the issue has two readings in this protocol. An `inv` is the identity of a *question*, a digest over the tool, its arguments and its inputs (spec §2.1). Many runs share one `inv`, so naming one says "something asked this question once", which is not a cause. A `run` is one execution, and `(run, seq)` is one event (spec §1.3). Only the second is a cause, so this note proposes naming a run, or a record within one.

## Who would use it

The users are readers of history who want to know why a run happened, not only that it did. Table 1 lists the ones the roadmap names, with what each gains over the session.

| User | What the link would answer | What the session already answers |
| --- | --- | --- |
| An agent reading its own history | Which of my steps started this tool run | That the run was in my working period |
| Taskalisk, which runs a task's checks | Which task, and which step of it, ran this check | That the check ran in the session the task set |
| A reviewer reading a pull request's evidence (ADR 0004's idea, #381) | Which run of the review loop produced this finding | That both ran in one session |
| A person debugging a failed nested call | Which parent run the failing child belonged to, when several ran at once | Only the timeline, by `t` |

_Table 1. Who would read a cause link. In each case the session already groups the runs. The link adds order and parentage, and only where the producer states it truthfully._

The gain is real only where several things run at once in one session. Where calls are sequential, the session and `t` already show what followed what.

## What exists today

Nothing in the protocol names a cause today, but two messages already name another run. A session already crosses process boundaries. Table 2 holds the evidence, each row from `main` at `c576e9c6`.

| Fact | Source |
| --- | --- |
| Conforming needs "no substrate, no daemon, no causal graph", and a richer history can be built later because every line is already identified, ordered and attributable to its run | `spec/parley-vous-v0.3.md`, Lineage |
| Three identifiers: `run` (one execution), `inv` (one question, content-addressed) and `session` (a working period, "supplied by the caller or inherited from the environment") | spec §2.1, the identifier table |
| A program MUST carry the session when the caller supplies one and MUST NOT invent one | spec §2.1, the paragraph after the table |
| `inv` MUST NOT incorporate the session id, or any value that varies between otherwise identical runs | spec §2.2 |
| `(run, seq)` identifies an event uniquely; ordering across runs MAY use `t`, while order within a run uses `seq` because wall clocks move backwards | spec §1.3 |
| The bootstrap line and the receipt head each carry an optional `session` and no other outside identity | `spec/parley-vous.graphql`, `RunBootstrap` (`session`, line 128) and `ReceiptHead` (`session`, line 175) |
| `cache.hit` names another run, `served_run`, the run whose receipt supplied the answer | `spec/parley-vous.graphql` line 368; spec §2.3 |
| A `lens` names the recorded query it answers by `(run, seq)`, and the records it represents by `RecordRef` | `spec/parley-vous.graphql`, `LensQueryRef` (line 519), `RecordRef`, `Lens` |
| The spec does not name the environment variable a session is inherited from. The architecture names `PARLEY_VOUS_SESSION` as an environment port read, and the legacy TypeScript writer reads it | `docs/ARCHITECTURE.md`, Table 1b (Environment row); `packages/parley-vous/src/write/tool.ts` lines 206 and 255 |
| The core's writer takes the session from its caller, and fails at startup with `startup.secret_in_identity` when the session carries a declared secret | `crates/parley-vous-core/src/write/start.rs`, `StartConfig` (lines 56 to 62) and the session check (lines 229 to 243) |
| A read is asked by asker, view, budget and window, a time range; there is no filter by session or by any link | `crates/parley-vous-core/src/read/query.rs`, `QueryRequest` (line 70) |
| The reader folds runs of one `inv` with one result, comparing the head's `resolved` and not the head's other members | `crates/parley-vous-core/src/read/fold.rs`, module comment (lines 10 to 14) |
| A tool's own record, whatever its event name, is the tool's result and is on no protocol surface | `crates/parley-vous-core/src/read/rank.rs`, module comment |
| Schemas are open: a line may carry members its schema does not define | spec §4.5 |
| Every `parley-vous.*` message is a draft at `1.0.0` under Unreleased, and `schemas/released/` does not exist on `main` | `CHANGELOG.md`, Unreleased ("Every message is `parley-vous.*` at `1.0.0`"); `git ls-tree origin/main schemas/` |

_Table 2. What the protocol and the core say now. Run-to-run links exist (`served_run`, a lens's `query`), but only where the program that writes the link also did the linking. No message today states a link that another process set up._

So the protocol already has cross-run links, but each is one the writing program made itself, about its own work. A cause link would be the first one a program writes because a different process told it to.

## The sketch

A cause link would be set by the caller and carried by the callee, as a session is, with one difference. The callee must carry the value only as a claim the caller made, never as something it observed. The steps:

1. **The caller states it.** A program that starts another states the cause as one record, `{run, seq}`: its own run and the `seq` of the record that decided to start the child (a `receipt.step`, say). It passes it the same way it passes a session.
2. **The callee carries it, never invents it.** The callee writes it, unchanged, on its bootstrap line and its receipt head, beside `session`. It is absent when nobody supplied one, and is never a placeholder, as §2.1 says of the session.
3. **It stays out of `inv`.** Two runs of one question with different causes are the same question, so the cause joins the session in §2.2's exclusion list.
4. **A reader resolves it, and says how far it got.** A reader that holds the named record shows the link as resolved. One that does not shows it as a dangling claim, never as false and never dropped (see [What a reader can verify](#what-a-reader-can-verify-and-what-it-cannot)).

Listing 1 shows what a child's bootstrap line would look like under option C. It is illustrative only: no program emits it, and the member name is a proposal.

```jsonl illustrative
{"event":"run","t":1795326412345,"seq":0,"tool":"footprint","v":"0.4.0","run":"01JD3KQ8Z6V9X2M4N7P1R3T5W8","session":"ses_9c4f","cause":{"run":"01JD3KP5W2X8Y4Z1A7B3C9D6E2","seq":7},"paths":{"receipt":"/work/site/.parley-vous/receipts/01JD3KQ8Z6V9X2M4N7P1R3T5W8.jsonl"},"_schema":{"id":"parley-vous.run.bootstrap","version":"1.0.0"}}
```

_Listing 1. A child run naming record 7 of its parent run as its cause (illustrative; the `cause` member does not exist). The value is the caller's claim, carried as received._

How the value reaches the child is the hard part. The session is inherited through the environment. A `PARLEY_VOUS_CAUSE` variable would follow the same pattern, but a session and a cause age differently. A session is a period, so a shell that keeps `PARLEY_VOUS_SESSION` for an hour keeps it correctly. A cause is a point. A variable that a parent exported for one child stays in every later child of the same environment: a shell started from that child, a build tool's workers, or a program that calls three tools in a row without updating it. Each of them would truthfully carry a cause that is false. A program that forwards the environment cannot know that the value is stale. The only safe rule is that a caller sets the cause for each child it starts, and that every Parley-vous program clears it, or replaces it, in its children's environment. A program that does not know the protocol, such as `make` or `sh`, does neither.

The sketch is therefore cheap to write down and hard to make true. The schema is the easy part. Passing the value correctly to children is not, and it depends on programs that do not know the protocol.

## What a reader can verify, and what it cannot

A reader can check that a named record exists. It cannot check that the record caused the run. Table 3 separates the two, because the spec already keeps what a producer reports apart from what a check establishes (§1.2a).

| Question | Can the reader establish it? | How, or why not |
| --- | --- | --- |
| The named `(run, seq)` is a record the reader holds | Yes, within its window | Look it up as a drill-down does |
| The named record is in the same session | Yes, when both carry one | Compare the two `session` values |
| The cause came before the effect | Only weakly | `t` across runs MAY order them, but clocks move backwards (spec §1.3), so a reversal is suspicious, not proof of a false claim |
| The named run's process started this one | No | Nothing in either receipt records a process tree, and a receipt is a record, not a proof (spec §1.2a) |
| The cause value was not stale or forged | No | A stale inherited value and a deliberate false one look the same as a true one |
| The graph is acyclic | Only of the links it holds | A cycle among held records proves at least one claim false; a missing record hides the rest |

_Table 3. Verification of a cause link. Existence and session membership are checkable. Causation is not. A reader can report a link as resolved or dangling, but it can never report one as true._

Two reader rules would follow. First, the fold compares only the head's `resolved`, not its other members (`fold.rs`), so two runs of one `inv` with different causes would fold into one section, and the section would show only the most recent run's cause. Either the fold keeps runs with different causes apart, or the lens says that the fold merged their causes. That is a decision the reader's owner must make before a reader shows causes. Second, a reader must keep the link labelled as the producer's claim. It must not render it as an established edge: §1.2a already says that a receipt establishes what the producer reports it did, and no more.

## Privacy

A cause link is the first identity a program writes that names *another* program's run. Three exposures follow from that.

| Exposure | Why it matters | Mitigation a spec change would need |
| --- | --- | --- |
| A run id says when the cause ran and where its receipt is | A run id is a ULID-like value whose leading part is a time, and it is the stem of the receipt's file name (spec §5); a third-party tool's receipt, or the shared history stream (§8), now holds it | Say so in §5.3's list of what a receipt can contain; let the history projection (§8) drop `cause` as it may drop paths |
| An inherited variable reaches every descendant | Any program in the environment, conforming or not, can read `PARLEY_VOUS_CAUSE` and learn the parent's run id, as it can a session today | None in the protocol; it is the same exposure as the session's, and narrower than a path |
| A cause value could carry a declared secret | A caller can put anything in it, as it can in a session | The same startup check the core makes for the session (`start.rs`, `startup.secret_in_identity`), applied to the cause |

_Table 4. What a cause link exposes. None of the three is worse than the session's exposure today. All three need a sentence of spec and a check in the core._

The exposure is modest. It still costs spec text and a core check, and that cost buys little until someone reads the link.

## Protocol impact

**None for the recommended option** (B, a tool-owned record now; the protocol decision waits). A tool may already write a record of its own type in its receipt. The reader treats such a record as the tool's result (`rank.rs`), so a link written that way changes no message, no schema and no spec section.

Option C, if chosen, needs this exact change:

| Item | Change | Version under §4.5 |
| --- | --- | --- |
| `parley-vous.run.bootstrap` 1.0.0 | Add optional `cause: RecordId` (`{run, seq}`) | Draft edit in place, recorded under Unreleased; no version moves, because nothing is released (Table 2) |
| `parley-vous.receipt.head` 1.0.0 | The same member | The same |
| `spec/parley-vous.graphql` | The two members, reusing `RecordId`; regenerate with `bun run generate` and commit the outputs with the SDL | Not versioned; the SDL is the source |
| Spec §2.1 | A fourth identifier row and the carry-never-invent rule, as for the session | Spec text, draft under Unreleased |
| Spec §2.2 | Add the cause to what `inv` MUST NOT incorporate | The same |
| Spec §5.3 | The secret check and the exposure note of Table 4 | The same |
| Spec §2.1 or §8 | Name the environment variable and the rule that a program sets or clears it for each child | The same |

_Table 5. The exact schema and spec change option C needs. After the first release, the same change would move both messages to `1.1.0`: a new optional member that a reader can safely ignore is a minor (§4.5)._

Waiting therefore costs one minor version of two messages. It breaks nothing, so the cost of waiting is small.

## Options and cost

Four options are open. Table 6 gives each with an estimated cost. The estimates assume the core is the only implementation to change: the legacy TypeScript and Python engines are not extended.

| Option | What | Cost (estimate) | For | Against |
| --- | --- | --- | --- | --- |
| A: don't build | Close #382; the session and `t` remain the only grouping | Nothing | No new claim to explain or verify | Parallel runs in one session stay unattributed |
| B: tool-owned record first, protocol later (**recommended**) | A tool that wants the link writes its own record type (for example, Taskalisk names the step that ran a check). Promote it to the protocol once two real programs use it | No protocol work; about two hours per tool that adopts it | Tests the need and the inheritance rule against real programs before the protocol promises anything (`AGENTS.md`: nothing is settled untested) | Every tool spells it differently until promotion; a reader shows it only as that tool's result |
| C: optional `cause` member now, as a draft | Table 5's change, the core's writer carrying and checking it, and the reader showing it as resolved or dangling | About one task of four to six hours for spec, SDL, regeneration and the core writer; about one more for the reader's resolution and the fold decision | Free of a version bump before the first release | Fixes a name and an inheritance rule before any program has used them; the stale-variable problem is unsolved |
| D: a causal graph | C, plus a reader view or query that walks causes across runs, with a lens that states what the walk could not resolve | Several days on top of C; a new view token widens the closed `view` set of `parley-vous.query` and `parley-vous.lens`, a draft edit now and a major version of each after the first release (§4.5) | The full idea in the issue | Builds the substrate the Lineage section says conforming must not need, on links the reader cannot verify |

_Table 6. The options. Costs are estimates, not measurements, and no prototype was built._

Option B costs least and is the only one that tests the idea before committing to it. Option C is the right shape if the owner wants the member frozen in the first release.

## Limits of this record

The note rests on reading the files cited, not on running anything. These are the things it did not check:

- No prototype was built, and no real pair of programs was asked whether it needs the link. The users in Table 1 come from the roadmap, not from a survey.
- The core's writer takes the session from its caller (`StartConfig`). I did not trace where, or whether, the core reads `PARLEY_VOUS_SESSION` from its environment port. I found the name only in `docs/ARCHITECTURE.md`, in a test of the memory environment (`crates/parley-vous-core/tests/memory_environment.rs`) and in the legacy TypeScript writer.
- The member name `cause` and its type `RecordId` were not checked against the SDL generator's naming rules or run through `bun run generate`.
- Whether a cause should name a run alone (`{run}`) or a record (`{run, seq}`) is left open. The sketch uses the record because the issue says "invocation or record".
- The fold interaction (two runs of one `inv` with different causes) is reasoned from `fold.rs`'s module comment, not tested.
- ADR numbers 0003 to 0005 are proposals in other open pull requests; this note's number assumes they keep theirs.

These gaps do not change the recommendation, which already waits for evidence. They would all need closing before option C.

## The decision asked of the owner

Choose one:

- **Build B (recommended):** keep #382 open, or close it with a note, and let the first tool that wants the link write its own record. File the promotion to the protocol when a second program uses it, as a task blocked by both.
- **Build C now:** file a core task for Table 5's change before the first release, with the stale-variable rule and the fold decision as part of its acceptance.
- **Build D:** file C, then a reader task for the walk and its view. This is not recommended; see Table 6.
- **Don't build (A):** close #382.

## The owner's decision

Ruled 2026-12-05: **build later**. The capability is built in flyingrobots/parley-vous#440, under these constraints:

- Do not confuse temporal adjacency, a shared session, inherited environment variables or a matching `inv` with causation.
- For now, tools record explicit, tool-owned causal claims.
- When standardizing, distinguish caused by (a claimed causal predecessor), triggered by (an explicit initiating request), derived from (evidence used to compute a result) and correlated with (association without a causal claim); do not collapse them into one `cause` field.
- Relevant to the eventual Echo and Git-WARP integrations.
