# RFC 0001: decisions

Status: **D1 to D14 and the round 2 choices are ruled; U1 to U5 and R1 to R3 were ruled in round 3 on 2026-12-08. The eight shapes round 3 added were ruled in round 3.5. V1 and V2 were ruled in the [contract closure rulings](#contract-closure-rulings). W1 and X1 were ruled on 2026-12-09 ([closure rulings](#closure-rulings-of-2026-12-09)). A [final design review](#final-design-review-2026-12-09) of 2026-12-09 approved the design with targeted amendments, which are applied. Two reads and two verifications of the resulting revisions followed, the owner confirmed every returned choice, and the owner [ratified](#ratification-of-2026-12-09) RFC 0001 and ADR 0010 on 2026-12-09 at commit `d21920cf`.** Background is in [RFC 0001](0001-observer-geometry-compatibility-and-evidence-semantics.md), [ADR 0010](../adr/0010-observer-geometry-compatibility.md) and the [reconciliation report](0001-reconciliation.md).

ADR 0010 is **accepted**, ratified on 2026-12-09 ([ratification](#ratification-of-2026-12-09)). Each ruling below records what the owner chose among the options asked. No ruling here, and not the ratification, freezes a schema or authorizes implementation. Two edits to an existing issue were authorized, both to #537, and both are applied ([Table 12](#rulings-on-the-task-drafts-2026-12-09), [Table 13](#execution-gate-rulings-2026-12-09)). Filing the tasks and the rest of the reconciliation of existing issues were authorized on 2026-12-10, on conditions that must hold before the first write ([final filing authorization](#final-filing-authorization-2026-12-10)).

## Contents

- [Ruled](#ruled)
- [Returned to the owner](#returned-to-the-owner)
- [Process](#process)
- [Round 2 rulings](#round-2-rulings)
- [Open after round 2](#open-after-round-2), all answered
- [Round 3 rulings](#round-3-rulings)
- [Round 3.5 rulings](#round-35-rulings)
- [Open after round 3.5](#open-after-round-35)
- [Contract closure rulings](#contract-closure-rulings)
- [One reading returned after the closure review](#one-reading-returned-after-the-closure-review), both answered
- [Closure rulings of 2026-12-09](#closure-rulings-of-2026-12-09)
- [Final design review, 2026-12-09](#final-design-review-2026-12-09)
- [Owner confirmations of 2026-12-09](#owner-confirmations-of-2026-12-09)
- [Ratification of 2026-12-09](#ratification-of-2026-12-09)
- [Rulings on the pull request's review, 2026-12-09](#rulings-on-the-pull-requests-review-2026-12-09)
- [Rulings on the task drafts, 2026-12-09](#rulings-on-the-task-drafts-2026-12-09)
- [Execution gate rulings, 2026-12-09](#execution-gate-rulings-2026-12-09)
- [Final filing authorization, 2026-12-10](#final-filing-authorization-2026-12-10)
- [A2: superseding ruling, 2026-12-10](#a2-superseding-ruling-2026-12-10)

## Ruled

| Id | Question | Ruling, 2026-12-07 |
| --- | --- | --- |
| D1 | Which option of ADR 0010? | **A, amended**: the core C1 to C12 and the gate F1 to F16 |
| D2 | Does the freeze list gate #224 and hold PR #363? | **Yes.** The freezing portion of PR #363 is held |
| D3 | Strike anything from the freeze list? | **None. Expand it**: F11 strengthened, F12 to F16 added |
| D4 | Causal links in the first release, or later? | **First release**, as optional members; the full causal-graph capability may follow. Overrules the recommendation |
| D5 | Receipt identity required on `cache.hit` now? | **Yes** |
| D6 | An in-band seal on the receipt's `end`? | **No.** An independently carried commitment covering the complete receipt |
| D7 | Rename "replay" to "reuse"? | **Yes** |
| D8 | Lens outcome names | **Rename** to reported outcomes |
| D9 | `asker.on_behalf_of` | **Optional**, subject to authority policy. A self-asserted principal is never treated as authenticated delegation |
| D10 | Defer step alternatives; narrow the Kairos exclusion to "not yet"? | **Defer; "not yet"** |
| D11 | Who reviews before acceptance? | **An independent Codex review, a separate adversarial protocol and privacy review, and the owner's ratification** |
| D12 | Open a pull request? | **Yes, as a draft**; marked ready after independent review and reconciliation. Overrules the recommendation |
| D13 | File the tasks, or show drafts first? | **Show the amended task drafts and dependency DAG first** |
| D14 | An issue for the release-fixture signing failure? | **Yes, draft it for approval**; the override is scoped strictly to synthetic release fixtures |

_Table 1. The owner's rulings._

## Returned to the owner

Reconciliation and the two reviews raised choices that are the owner's. Each has a recommendation. Write an answer on each `Answer:` line; a blank answer is **not** taken as agreement here, because several of these revise a ruling above.

**A1. What is the invocation link called?** ADR 0006's ruling of 2026-12-05 says "do not collapse them into one `cause` field". D4 brings option C of that ADR into the first release, and option C is one member named `cause`.

- a. `triggered_by` on the bootstrap line and the head, meaning one thing: the caller's explicit request started this run. `from` carries *derived from*. *Caused by* and *correlated with* stay tool-owned.
- b. `cause`, as option C names it, overruling that sentence of the earlier ruling.
- c. `cause` with a required relation member inside it.

Recommended: a. It names the one relation the transport can carry, and c needs a closed set that could never widen without a major version.

Answer:

**A2. Retention: conform, or disable?** All three writers delete receipt bundles today and record the deletion afterwards in a `receipt.step`. Spec §5.1 says a program MUST state a policy and SHOULD enforce it.

- a. Conform in the Rust core, which already has the lock, the move aside and recovery: it writes `intended` before the first change and `observed` after. The TypeScript and Python writers run on the core, or stop deleting until they do.
- b. Disable deletion in every writer for the first release. Receipts accumulate until a later version.
- c. Leave retention as it is and exempt it from F15. This weakens the gate.

Recommended: a.

Answer:

**A3. Is an output slot unique within its event, or within its run?** The Editor's edition says within its event, so an occurrence is `(run, seq, slot)`. A consumer that reads an output before the producer has written the record that reports it cannot know that `seq`.

- a. Unique within the run; `seq` optional in a reference.
- b. Unique within the event, as written; a streaming consumer states `from` late, in a `receipt.inputs`, once the producer's record exists, or not at all.

Recommended: a.

Answer:

**A4. The manifest's canonical encoding.** The Editor's edition allows a length-framed encoding or a fully specified JSON subset.

- a. The JSON subset of the [contracts file](0001-contracts.md#the-canonical-manifest): strings, arrays and objects only, no numbers, members in a fixed order, entries sorted by bytes. Three independent constructions already agree on its vectors.
- b. A length-framed binary encoding.

Recommended: a. The repository's writers already disagree on how to spell numbers (flyingrobots/parley-vous#293); the subset has none.

Answer:

**A5. Generated codecs for the identity contracts (raised by the owner, 2026-12-07).** The manifest and the three identity derivations are specified in prose in the [contracts file](0001-contracts.md), and each implementation would write its own encoder. The Wesley Rust and TypeScript targets emit little-endian binary codecs (their READMEs, read 2026-12-07); this repository's generation does not use them, and the Python target emits none. Whether that binary encoding is canonical (one byte string per value, with the manifest's sorting and duplicate rules) was not checked.

- a. Declare the manifest's type in the SDL and generate its encoder for each language. The spec's prose and vectors stay normative, and one hand-built construction stays as the check on the generator, because three outputs of one generator are not independent of each other.
- b. Hand-written encoders in each implementation, checked against the vectors.

Recommended: a, as a dependency of the identity task, once two things are known: that the generated encoding meets the canonical rules (or A4 is re-decided to match it), and what the Python writer uses. Where the type lives is part of the choice: it is hashed and never written to the stream, so it is not a message. Recommended: a non-message type in the protocol SDL, because the identity is normative.

Answer:

**A6. The CLI's contract from an SDL, through `wesley-cli` (raised by the owner, 2026-12-07).** The `parley-vous` command is Rust with a hand-written parser (`crates/parley-vous/src/bin/parley-vous/arguments.rs`; flyingrobots/parley-vous#138, #436). `wesley-cli` lowers an SDL to a language-neutral contract (`wesley.cli.canon/v1`), a JSON Schema and a conformance corpus, and emits a TypeScript parser, with a `--parley-vous` mode that emits an adapter onto `parley-vous/write`. As read on 2026-12-07: it has no release, its RFC names a Rust emitter as future work, and its Parley-vous gate (G4) needs a pinned Parley-vous release, of which there is none.

- a. Not in the first-release gate. After the freeze: declare the command's contract in an SDL, check the contract into this repository, and test the Rust parser against it; generate the parser when a Rust emitter exists. The dependency runs one way: Parley-vous releases, then `wesley-cli` pins it.
- b. In the gate: the command's contract is declared and checked before the freeze.
- c. Leave the command hand-written.
- d. Alongside the freeze, not gating it: the same work as a, done in parallel with the protocol changes and locked, with its own version, once the read options this RFC adds are in. It needs a pin on an unreleased `wesley-cli`, and it makes the contract a fourth version beside the spec, schema and package versions.

Recommended: d (revised 2026-12-07 after the owner asked for the order of operations; a if pinning an unreleased tool is not wanted). `--parley-vous` pins the protocol and the writer package, not this command, so locking the command neither blocks nor is blocked by the freeze. Two things need a parity inventory first and were not checked here: this parser decides only the shape and leaves each value to the core to refuse, and its exit statuses 3 and 4 follow the review of flyingrobots/parley-vous#425; a generated parser must give the same verdicts. Separately, the generated adapter is the natural place for a tool author's writer obligations under this RFC (`triggered_by`, `inv_derivation`, the startup failure record), so that mode should be re-checked against the frozen schemas whichever option is chosen.

Answer:

**B2. The outcome names (revisits D8).** Both reviews object that `reported_succeeded` says the producer reported success, when the value is the reader's reading of several records: an `error`, a `startup.failed` or a non-zero `end` makes a run failed, and wins over an `end` of `0`.

- a. Keep the ruled names, define them as "what the run's records in the window report, as the reader reads them", and send disagreeing records to `not_established` with `records_conflict` (Table 3b of the contracts file).
- b. The same, with the names `recorded_succeeded` and `recorded_failed`.
- c. Two fields: what the `end` record says, and whether the reader saw records against it.

Recommended: a. Under spec §1.2a every record is what the program reports, so "reported" is the protocol's own word for it; the mapping table removes the case where the name was false.

Answer:

**B3. An addition to the Law of Non-Overstatement.** The ruled text forbids a *stronger* claim. It does not forbid one that is neither stronger nor weaker, and it defines "stronger" for no vocabulary.

- a. Add the sentence and the orders of RFC 0001 C10 (Table 0a).
- b. Leave the Law as ruled.

Recommended: a.

Answer:

**B4. The lens carries no "Support".** C2 says an observation MUST declare its support: claim targets, evidence references, obligations and their status. Nothing proposed for the first-release lens carries that.

- a. Say so: the first-release lens lists records and states coverage and loss, and assesses no claim. Support is what an attester's records carry (ADR 0008).
- b. Add a minimal `support` member to the lens now.

Recommended: a. A member designed before any program assesses a claim is the thing `AGENTS.md` forbids calling settled.

Answer:

**B5. A member that says the authorized scope may be smaller than the one asked for.** A consumer cannot otherwise tell "nothing lost in window W" from "nothing lost in the part of W you may see".

- a. Add `authority.narrowing` (`none` or `possible`), a function of the policy alone.
- b. Do not add it; rely on the policy's id.

Recommended: a.

Answer:

**B6. Where does an expected receipt identity come from?** C9 says a reuse must check an expected commitment, and that recomputing a digest is identification, not verification. D6 rules out an in-band seal. No writer records a receipt's identity when it closes, and nothing serves a cached answer today.

- a. State that `cache.hit.receipt_id` identifies the bytes that were served, for whoever reads the hit later, and that checking before serving binds only a server that holds a commitment from elsewhere (its own index, a capsule manifest, an attester's record). The first release ships no server.
- b. Have a writer record its receipt's identity somewhere outside the receipt when it closes, as the expected commitment.

Recommended: a. Option b is a new store and a new write on every run.

Answer:

**B7. `local-user`.** Three things.

- i. Two hosts share the id `local-user` with different configured sources. Should the policy reference on a lens bind the sources? Recommended: no new member; the lens already names its sources in `evidence.sources`.
- ii. `on_behalf_of` under `local-user` is an agent using the user's own access for someone else. Refuse it, or record it as asserted? Recommended: record it as asserted, which is what D9 rules.
- iii. What does a read use when no policy is named? Recommended: `local-user`, written on the query and the lens, as the default budget is today.

Answer:

**B9. Retention subjects.** A retention record that names each subject by run and commitment is an index of what was deleted.

- a. Exact subjects, with the commitment omitted where the retention policy says so.
- b. Counts only.

Recommended: a. A count cannot settle a reference to a removed receipt.

Answer:

## Process

**P1. A second review round?** Both reviews read the Editor's edition as received. Neither has read the reconciled text.

Recommended: yes, both, on the pull request, before it is marked ready.

Answer:

**P2. The fixture issue.** The draft was a file on this branch; it is filed as [#537](https://github.com/flyingrobots/parley-vous/issues/537), and the file is removed (#555). File it as drafted, change it, or drop it?

Answer:

**P3. The tasks.** The drafts are in the [task plan](0001-task-plan.md). Nothing is filed. After ratification: file as drafted, or change first?

Answer:

**P4. Ratifying ADR 0010.** The ADR is **proposed**. Marking it accepted is the owner's alone, and D11 puts it after both reviews. If P1 is yes, this waits for the second round; an answer here before then is taken as intent, not as ratification.

Answer:

## Round 2 rulings

The owner ruled on 2026-12-07 on every choice above. The `Answer:` lines above are left blank; this table is the record. D8 is superseded by B2. D1 to D14 otherwise stand.

| Id | Ruling | What it requires |
| --- | --- | --- |
| A1 | a | `triggered_by` for the initiating request, never the mere launcher; `from` for provenance; the four relations of ADR 0006 stay apart; bootstrap and head agree |
| A2 | a | Retention conforms in the Rust core: lock, durable intent, transition, observed outcome, durable outcome, unlock. Other writers delegate, show equivalent conformance, or do not delete |
| A3 | a, enhanced | `(run, slot)` is the occurrence; a slot is never rebound; the same content again is a new slot; an unresolved reference stays unresolved; a given `seq` must agree |
| A4 | a | The canonical JSON subset, subject to review of its exact rules and vectors |
| A5 | a, conditional | The manifest is a non-message type in the protocol SDL. Authority runs contract, encoding, independent vectors, generated code. A reference encoder in the core meanwhile; a hand-built oracle is kept |
| A6 | a | Wesley CLI stays outside the first-release gate. Parley-vous releases first. Option d is overruled |
| B2 | c, enhanced | The producer's reported outcome and the reader's assessment are separate members. Supersedes D8 |
| B3 | a, enhanced | The Law forbids unsupported substitution of claim, target, scope or status. No universal order. Table 0a returned for exact review |
| B4 | a, qualified | A generic support member is deferred; the lens's own assertions keep their support obligations |
| B5 | a | `authority.narrowing`, a function of the policy alone |
| B6 | a, strengthened | No index or server in the first release. A future server verifies against an independently held commitment |
| B7 | Amended | A policy label is not equal authority; `on_behalf_of` is asserted; `local-user` by default only in a trusted local context, and a shared reader refuses |
| B9 | a, enhanced | Exact subjects, subject to lawful custody and disclosure; a count never resolves a particular receipt |
| P1 | Yes | Both reviews again, on the exact amended revision and its companions |
| P2 | Yes, in principle | The exact draft is presented for filing approval |
| P3 | Review first | The amended task drafts, DAG, criteria and traceability are approved before filing |
| P4 | Intent to accept | ADR 0010 stays proposed until the second round is resolved and the owner ratifies the exact revision |

_Table 2. Round 2._

## Open after round 2

Applying the rulings raised three questions, and the second review round raised two more. The owner answered all five, and the three approvals below them, in [round 3](#round-3-rulings); the questions are kept here as they were asked. The second round's findings and what was done with each are in the [reconciliation report](0001-reconciliation.md#round-2-reviews).

**U1. What "durably" requires of a retention intent.** Spec §5.4 makes "no `fsync` or power-loss promise", and the core's filesystem port has no sync operation.

- a. *Written*: the record is handed to the operating system in full before the first change. It survives the process stopping; it does not survive power loss. The intended record says `persisted: written`; the member is reserved-open, so a later `synced` is a minor version. A failed or uncertain append stops the pass before any change. A state found with no intended record is `unknown` custody.
- b. *Synced*: the record is on stable storage first. This changes §5.4 for this record and adds a sync operation to the port.

Recommended: a. No test in the repository can establish persistence across power loss, so b could not be verified for the first release either.

Answer: **A+** (2026-12-08). Process-crash consistency; power-loss durability explicitly deferred. See [round 3](#round-3-rulings).

**U2. What a "trusted local context" is.** Round 2's proposal was shown unsafe by the second review: the environment that names the stream is inherited from whatever launched the command, an agent or service may relay the answer, and the shared stream is cross-agent by design.

- a. A defaulted `local-user` read takes its sources only from configuration files the user owns at known paths, never from the environment unless such a file opts in; never reads the shared stream; and is offered by the command only. The library has no default. `on_behalf_of` is recorded as asserted, as B7(ii) rules.
- b. As a, and a defaulted read that carries `on_behalf_of` is refused (the reviewer's proposal). This amends B7(ii).
- c. No default anywhere: every read names its policy.

Recommended: a. Option b closes the relay case only for agents that say they are relaying, which an agent that does not say so defeats; c is the safest and costs every command-line read a flag.

Answer: **C** (2026-12-08). The recommendation is overruled: explicit policy selection, no default anywhere. See [round 3](#round-3-rulings).

**U3. A run with a protocol `error` record and no terminal record in the window.** Its reported terminal is `none_in_window`.

- a. Assessment `failed`, resting on the error record as the producer's own statement of failure (spec §3.4, §6.1). Codex notes that spec §3.3 says a run with no `end` tells the reader that it "did not finalise, and nothing more"; option a needs a sentence in §3.3 that the error record, not the missing `end`, is the evidence.
- b. Assessment `not_established`, `no_terminal_in_window`.

Recommended: a, with that sentence.

Answer: **A+** (2026-12-08). `failed`, with the error record kept as its support; completion stays unknown. See [round 3](#round-3-rulings).

**U4. May a first-release lens say `examined: whole`?** The Editor's edition says in C2 that "an unestablished snapshot prevents a whole-scope claim", and every first-release lens states `stable: unknown`. Round 1's decision table allowed `whole` anyway, which weakened that sentence without saying so (Codex, round 2).

- a. As written. No first-release lens says `whole`, so none says `none_in_scope`; the best postures are `examined: unknown` and `loss.bound: count_only`.
- b. Relative to the basis. `whole` is stated relative to `coverage.basis`, which is on the wire: under `listing` it means every unit the listing showed was examined, and says nothing about a unit a listing cannot show. The sentence then binds a claim relative to a snapshot basis, which the first release does not define. This narrows the Editor's sentence.

Recommended: b. Under a, a consumer cannot tell a clean read from a lossy one.

Answer: **B+** (2026-12-08). Listing-relative, with the basis and the snapshot limitation carried with the claim. See [round 3](#round-3-rulings).

**U5. How the next retention pass finds an intent a stopped pass left unsettled.** Today an abandoned lock stops retention until a person deletes it, and recovery looks only for quarantine names, so a pass that deleted every part leaves nothing to find.

- a. The lock file holds the `(run, seq)` of the intended record. The documented procedure for an abandoned lock moves it to `.retention.lock.abandoned` instead of deleting it. The next pass settles that intent first, with an outcome for every subject.
- b. Every pass scans the directory's receipts for an intended record with no settlement.

Recommended: a. Option b reads every receipt in full on every pass. Option a changes the abandoned-lock procedure of the owner's ruling of 2026-12-04, which is why it is asked.

Answer: **A+** (2026-12-08). The anchor is kept until settlement, with recovery specified as a state machine. See [round 3](#round-3-rulings).

### Also awaiting the owner

These are approvals, not architectural questions. None of them authorizes merging, freezing, publishing, marking ADR 0010 accepted, or filing the gated execution tasks.

**R1. Table 0a, exact review.** Ruling B3 returned [Table 0a](0001-observer-geometry-compatibility-and-evidence-semantics.md#c10-the-law-of-non-overstatement) (section C10) for exact review. As revised after the second review round, each row names the value written when its rule cannot decide and the only condition under which it is written; no value is a weakening that may be written without its rule, and no relation holds between two rows. Approve it as written, or mark the rows to change.

Answer: **Approved with required amendments** (2026-12-08). See [round 3](#round-3-rulings).

**R2. The fixture-signing issue.** P2 approved filing in principle. The exact text was a draft file on this branch; it was filed as [#537](https://github.com/flyingrobots/parley-vous/issues/537) once approved, and the file is removed (#555).

Answer: **Approved with three minor amendments** (2026-12-08). Filed as [#537](https://github.com/flyingrobots/parley-vous/issues/537).

**R3. A third review round.** No reviewer has read the changes made after the second round (both read `3c154ff5`). Recommended: yes, after U1 to U5 are answered, so it reviews settled text.

Answer: **Yes** (2026-12-08), with the exit criterion of [round 3](#round-3-rulings).

## Round 3 rulings

The owner answered U1 to U5 and R1 to R3 on 2026-12-08: **approve with targeted amendments**. ADR 0010 stays **proposed**. Nothing here removes the release gate or authorizes implementation of the gated work, a schema freeze, a release, or filing the gated tasks. The owner read the RFC and the contracts file at commit `a6a04ba6` (blobs `13381057` and `ba565ba9`).

| Id | Ruling | Decision, as the owner stated it |
| --- | --- | --- |
| U1 | **A+** | Process-crash consistency now; power-loss durability explicitly deferred. Narrows the previous durability ruling |
| U2 | **C** | Explicit authority policy; no implicit `local-user` fallback. The recommendation (a) is overruled. Supersedes the default-policy part of B7(iii) |
| U3 | **A+** | Protocol failure established; completion remains unknown |
| U4 | **B+** | Listing-relative completeness, never unqualified history completeness |
| U5 | **A+** | Preserve the recovery anchor until settlement |
| R1 | **Approve with amendments** | Table 0a's approach is correct; tighten several rows |
| R2 | **Approve with minor amendments** | File the fixture-signing bug independently. Filed as #537 |
| R3 | **Yes** | A third independent review against the exact revised commit, with an exit criterion |

_Table 3. Round 3._

What each ruling requires, in the owner's terms, and where it is applied:

- **U1.** `persisted: written` means the complete record was successfully handed to the operating system with no outstanding userspace buffering, not that it reached stable storage. A failed, partial or uncertain intent append prevents destructive mutation. The recovery anchor is written before destructive mutation. A failed settlement append leaves the operation unsettled and recoverable. Missing evidence after a failure outside the supported model is unknown custody. No document calls this power-loss-safe or unqualified durable retention. `synced` is deferred to a separately specified capability, compatible later only if the released grammar and unknown-value handling permit it. The owner corrected the recommendation's rationale: that power loss cannot be simulated is not an argument against `fsync`, since ordering and failure handling can be tested. Applied: RFC C8; contracts Table 5c; OG-53, OG-64.
- **U2.** No component infers a trusted context from a command having been launched. Every read selects its policy explicitly; an absent policy is a typed refusal before evidence acquisition; neither the command nor the library falls back to operating-system permissions. Selecting `local-user` is not authentication, delegation or a grant; the host must still establish that the policy applies. A user-owned configured selection is a separate, later decision. The command-line syntax is not ruled. Applied: RFC C4; contracts `RequestedAuthority`; OG-51.
- **U3.** `reported.terminal: none_in_window` and `assessment.status: failed` coexist. Established: the producer emitted a protocol error, and the protocol's failure rule applies. Not established: a terminal record, process termination, the non-occurrence of effects. The error record is the positive evidence and its reference is preserved; the absence of `end` is not. Spec §3.3 gains the clarification. Applied: RFC C10; contracts Table 3b, Table 3c and `support`; OG-63. The spec sentence is proposed in the contracts file and not yet applied to the spec.
- **U4.** C2 is amended in the owner's words: "An unestablished snapshot prevents a snapshot-relative completeness claim. Listing-relative completeness MAY be established independently, provided the listing basis and snapshot limitation accompany the claim." The basis travels with the claim; the human renderer says both; `none_in_scope` only where its scope and basis stay inseparable from it and the loss ledger is empty. Applied: RFC C2; contracts Table 3a; OG-61.
- **U5.** Recovery is a small state machine and not a file-renaming convention. The anchor suffices to find the intent and any settlement without an unbounded history scan; it is not overwritten by a later pass; abandonment is established by the documented procedure and never guessed from a timeout; recovery acquires exclusive authority first; existing settlements are recognized, including one appended before the lock was released; repeated recovery is idempotent and manufactures no conflicting settlement; further destructive effects need their own witnessed intent. A receipt's commitment identifies its receipt bytes and not its sidecars: a bundle whose receipt is gone and whose sidecars remain is not wholly absent. A later observation of absence does not prove which operation removed the subject. Applied: RFC C8; contracts Table 5b, Figure 1 and the recovery procedure; OG-56, OG-62.
- **R1.** Keep the principle that every value is written only when its rule yields it and that no relation holds between rows. Required: Table 3a exhaustive, including an unknown loss kind with an exact quantity and every reserved-open fallback, with a decision-table fixture for every legal combination; acquisition, interpretation, validation and representation kept as separate dimensions, with no limitation from an unsupported record silently discarded; `not_assessed` reconciled as status or reason; an unknown value kept distinct from an absent declaration; identity disclosure policy separated from manifest construction; U3, U4 and U5 applied across the affected rows. Applied: RFC Table 0a; contracts Tables 1d, 3a-i to 3a-iii, `validation`, `not_interpreted`, `not_assessed`, `evidence.identity`; OG-58 to OG-60.
- **R2.** Three amendments, applied before filing: the expected behaviour narrowed to `tag.gpgsign`; the regression test asserts the tag is lightweight; the Definition of Done requires isolated test-process configuration, both signing settings, the tag object type, the full gate, and read call paths. One hour. Not attached to the Observer Geometry milestone.
- **R3.** Both reviewers read the exact revised RFC, ADR and contracts. The exit criterion:

| Finding | Disposition |
| --- | --- |
| Contradictory normative requirements | Blocks ratification |
| Unspecified legal wire state | Blocks ratification |
| Unsupported guarantee | Blocks ratification |
| Authority or privacy violation | Blocks ratification |
| Missing release-critical verification mechanism | Blocks ratification |
| Implementation detail with established semantics | Resolve in execution task |
| Editorial preference | Non-blocking |
| Optional future capability | Defer |

_Table 4. The owner's exit criterion for review._

Materially changed normative contracts are re-reviewed; the architecture is not reopened over a prose correction. When no material finding is unresolved, the exact reviewed revision goes to the owner for ratification.

### What applying round 3 added (ruled in round 3.5)

Each of these was this reconciliation's way of meeting a ruling, not the ruling. The owner reviewed all eight in [round 3.5](#round-35-rulings); the list is kept as it was put.

- `validation.unvalidated` on the lens, as the place where an interpretation limit survives (R1).
- The terminal `not_interpreted` and the reason `records_not_interpreted` (R1).
- `not_assessed` reconciled as a **status** (R1 asked for the reconciliation and did not choose).
- `support` on the assessment as the form of the preserved error reference (U3).
- The refusal codes `authority.policy_required`, `authority.policy_unsupported` and `authority.policy_not_applicable` (U2).
- The anchor's content (the run and its receipt, and the intents it recovers) and the name `.retention.lock.abandoned.<run>`. The approved option said the lock would hold the `(run, seq)` of the intended record; it holds the run and the receipt instead, because a recovering pass cannot state its own intent's `seq` when the anchor is written and the anchor is never rewritten (U5).
- `not_permitted` moved from the kinds that leave `examined` at `whole` to the kinds that make it `partial`, because the unit was never opened (R1, making Table 3a honest).
- The wording of the sentence for spec §3.3 (U3).

## Round 3.5 rulings

The owner reviewed the eight shapes above on 2026-12-08, reading the contracts file at `22732d5b` (blob `edcae61b`): **approve the direction; six sound with qualifications, two to reconcile before ratification.** F1 to F16 are not expanded and the architecture is not reopened. ADR 0010 stays **proposed**; no gated implementation, task filing, schema freeze, release or ratification is authorized.

| # | Shape | Ruling | What it requires |
| --- | --- | --- | --- |
| 1 | `validation.unvalidated` | **Approve, qualified** | Say whether it counts distinct record occurrences or acquired copies; duplicates must not inflate it. `0` does not establish protocol conformance. A count is enough for this release because affected derived claims carry their own limitations |
| 2 | `not_interpreted` terminal | **Approve the vocabulary; enhance Table 3b** | An unsupported terminal must not erase an established conflict, and a recognized invalid status must not become indistinguishable from an unsupported version. Test the mixed cases. Conflicting terminals with no usable numeric status must be representable. No new outcome calculus: make the table total |
| 3 | `not_assessed` as a status | **Approve as written** | None |
| 4 | Assessment `support` | **Approve, qualified** | Narrowly scoped, not a proof calculus. Say whether it is a sufficient witness or an exhaustive list: it is sufficient evidence for the named assessment, not a related record. References stay subject to disclosure; where a needed witness cannot accompany the claim, C10's weakening or withholding applies |
| 5 | Three refusal codes | **Approve as written** | All three precede acquisition and depend on nothing the caller is unauthorized to observe |
| 6 | Recovery anchor names run and receipt | **Approve the shape; reconcile the recovery contract** | Absent intent is distinct from being unable to establish one: a malformed anchor, an unreadable receipt or a material interpretation failure authorizes neither retirement nor destruction. Resolve counts-only recovery: a protected exact plan where lawful (preferred), or outcomes that stay unknown; never exact recovery from a count; no new storage subsystem. Protect the evidence recovery depends on from retention. Give the anchor an internal, versioned decoding and validation contract; the codec is an execution choice. Keep the process-crash model and idempotence |
| 7 | `not_permitted` implies partial | **Approve, subject to the scope distinction** | Narrowing is `authority.narrowing`; a unit outside the authorized scope is not in the ledger; an established in-scope examination blocked by policy is `not_permitted`; where blocking cannot be established, the unknown posture. An entry never depends on a fact the policy forbids disclosing. Test noninterference |
| 8 | The sentence for spec §3.3 | **Approve** | Apply it with the gated specification revision, not as an isolated edit |

_Table 5. Round 3.5._

Process, as the owner set it: fold these into the dispositions of the third review round; classify implementation detail under its execution task; re-review the normative contracts that changed materially, not every editorial correction; open a document-only follow-up draft pull request; return the exact reviewed revision with findings, dispositions, task drafts, DAG and traceability; and record the example-checker failure accurately, with gate commands that propagate the checker's own exit status.

The owner's direction on retention: once the recovery invariants are unambiguous, stop debating the machinery in prose, and let interruption-injected tests exercise the state machine in its authorized implementation task. The contracts file now states the invariants as the contract and the procedure as a reference design.

## Open after round 3.5

Two points are returned. Both came from review after the owner's round 3.5 message. V1 is about authority, so it is not decided here; V2 is a shape written to close a finding, for confirmation.

**V1. What establishes that `local-user` applies.** U2 says the host must establish that the selected policy applies, and approves `authority.policy_not_applicable` for when it cannot. Nothing says what establishes it. Without that, either the refusal never fires and naming the policy is the whole grant, or its conformance case (OG-51) cannot be written. The case U2 was ruled on is live here: today the shared stream's location can come from an environment variable, which an agent or a service passes to whatever it launches.

- a. `local-user` applies when the admitted sources are named by the caller with the read, or by a configuration file the user owns at the reader's documented path. A source named only by an inherited environment variable does not establish it, unless such a file opts in to that variable.
- b. As a, with no opt-in: the environment never names a source.
- c. The environment may name sources in the first release, stated as a limitation of `local-user`.

Recommended: a. It keeps an existing way of working available to a user who chooses it in a file they own, and by default closes the case U2 named. Option c would make the third refusal unreachable in practice.

Answer: **A+** (closure rulings, 2026-12-08). Source selection is not authorization; see below.

**V2. A run's outcome when its terminal record may not be named.** This came from the focused re-review (Codex O2). `reported.source` and `reported.unread` are required, so a policy that forbids disclosing one of those references leaves no lawful `reported`. C10 gives two arms, weaken or withhold, and weakening does not remove a required reference. The contracts file now says: under such a policy no `runs[]` entry is written for that run, in every answer to that query, whatever the records hold. It is a shape the owner has not seen, in the same position the eight of round 3 were.

- a. Withhold the run's entry, as written.
- b. Make `source` and `unread` optional, with a stated marker that a reference was withheld.

Recommended: a. No policy in the first release forbids these references, so the rule costs nothing now, and b adds a legal wire state to `ReportedOutcome` for a capability nobody has specified.

Answer: **A+** (closure rulings, 2026-12-08). Withhold the entry, independently of whether the evidence exists; see below.

## Contract closure rulings

The owner read the contracts file at `0d9aac2b` (blob `db57b840`) on 2026-12-08: **approve with two qualifications, and authorize a focused closure review.** F1 to F16 are unchanged. ADR 0010 stays **proposed**. No gated task filing, implementation, schema freeze, merge or release is authorized, and PR #538 stays a document-only draft until review closure.

| Point | Ruling | What it requires |
| --- | --- | --- |
| V1, applicability of `local-user` | **A+** | Source selection is a request, not a grant. A caller's explicit argument, a configuration the host trusts, and an environment variable that such a configuration explicitly enables are permitted selection mechanisms within an authority context the host establishes independently. An inherited environment variable alone is refused. A path supplied by an untrusted remote caller does not establish applicability. Explicit policy selection stays mandatory; all three refusals precede acquisition; `local-user` is not advertised as multi-tenant authorization. Format, filesystem checks and argument syntax are T8b's. No new mechanism |
| V2, undisclosable terminal references | **A+** | Withhold the `runs[]` entry; add no optional reference state. Withholding follows the effective policy and the permitted query context, independently of whether the evidence exists: two histories that differ only in that give the same result. Omission never establishes that no run occurred. Dependent counts, folds, rankings, coverage and loss claims keep the authority and non-overstatement rules |
| Spec §3.3 | **Approve the correction** | Replace the "did not finalise" sentence, in the gated specification revision and not before: "A capture that does not contain an `end` record does not, by that absence alone, establish whether the run finalized. An admitted protocol `error` record (§6) in such a capture is evidence in its own right that the run reported an unrecovered failure. It is not evidence that the process terminated, or of which effects occurred." |
| Focused closure review | **Yes** | After these rulings are applied; both reviewers on the same commit; the diff from `39899847` and directly affected contracts. The mandate is closure of material findings and regressions from their corrections, not expansion. A finding's class follows the exit criterion, not the reviewer's label |

_Table 6. The contract closure rulings._

The owner's blocking classes for the closure review: contradictory contracts, illegal or ambiguous wire states, unsupported guarantees, authority violations, unverifiable acceptance obligations, and material compatibility defects. Codec choices, internal data structures, performance, implementation-specific recovery machinery, how faults are injected, and non-normative editorial improvement belong to execution.

On the estimate of about 193 hours: the owner does not treat it as a deadline or as verified effort, and will not authorize it as one grant. The order is to ratify the design, approve the task graph, execute bounded workstreams, and verify settlement.

To be returned for final approval: the exact reviewed commit; outstanding material findings, if any; the final RFC and proposed ADR 0010; the final task drafts, DAG and traceability; and remaining execution risks and unverified assumptions.

## One reading returned after the closure review

**W1. Is the list of selection mechanisms in V1 complete?** The closure review (adversarial B5) found that the reader's default sources today come from none of the three mechanisms V1 names: the repository location follows the inherited working directory, and the state location follows `XDG_STATE_HOME` or the home directory. The ruling refuses "an inherited environment variable alone" and does not mention built-in discovery. Two implementations could therefore answer `query --policy local-user`, with no source argument, differently.

The contracts file reads the list as complete: built-in discovery selects sources only where a configuration the host trusts enables it, and otherwise the read is refused with `authority.policy_not_applicable`. This follows the ruling's own reason (an agent that sets the working directory and `XDG_STATE_HOME` would otherwise choose the sources). It also means that a first-time user with no configuration gets a refusal, which is a cost the ruling did not weigh.

- a. Complete, as written: discovery needs an enabling configuration.
- b. Built-in discovery from the working directory is a permitted selection under `local-user`; the state location may not follow `XDG_STATE_HOME` without an enabling configuration.

Recommended: a. It is the reading under which the third refusal means one thing in every implementation. It is recorded as this reconciliation's reading until the owner confirms it.

Answer: **a**, ruled 2026-12-09 ([closure rulings](#closure-rulings-of-2026-12-09)).

**X1. Which text governs when a restatement and its table differ.** Four review rounds in a row found defects of one kind: a rule corrected in its table, with a sentence elsewhere still restating the old one. The contracts file now proposes ([Which text governs](0001-contracts.md#which-text-governs)) that a numbered table, typed shape or numbered invariant governs the prose that restates it; that the contracts file governs the RFC's field-level restatements, the cases' expected results and the task plan's criteria; and that the owner's rulings govern the contracts file. A contradiction found is still corrected.

- a. Adopt it, as written.
- b. No precedence rule: every restatement is normative, and review continues until none disagrees.

Recommended: a. It is not a way to stop fixing contradictions. It is what lets an implementer and a conformance test have one answer while one is outstanding, and it turns a restatement that drifts from a blocking defect into an editorial one, which is what it is. Under b, the documents hold the same rules in three or four places, and four rounds have not brought them level.

Answer: **a, with qualifications ("A+")**, ruled 2026-12-09 ([closure rulings](#closure-rulings-of-2026-12-09)).

## Closure rulings of 2026-12-09

This section was missing when the rulings were applied: the contracts file and the RFC linked to it from commit `32f9f06f`, and it did not exist. It is written on 2026-12-09 from the text those two files applied, which is where the rulings' effect can be checked. It does not quote the owner.

| Point | Ruling | Where it is applied |
| --- | --- | --- |
| W1 | The permitted selection mechanisms of V1 are exhaustive for the first release, so there is no implicit discovery of sources | RFC C4; the `parley-vous.query` section of the contracts file; T8b's source-selection criterion; OG-51 |
| X1 | Each rule has one normative home. Ownership runs in four levels, and four things the precedence does not do are stated with it | [Which text governs](0001-contracts.md#which-text-governs), Table 0c |
| Execution obligation | T11 demonstrates invariant 2 across custodies, and where recovery safety cannot be established destructive retention refuses or stays disabled | T11's criteria in the [task plan](0001-task-plan.md) |
| Execution obligation | T8b demonstrates an authority context that the host establishes independently of the request | T8b's criteria in the [task plan](0001-task-plan.md) |

_Table 7. The closure rulings of 2026-12-09, as applied._

## Final design review, 2026-12-09

A final review of the RFC, the contracts file and the task plan was given to the owner. The review was supplied their text and named no commit; that text is what commit `32f9f06f` holds, committed unchanged afterwards. The owner forwarded it for application without amendment. Its verdict: the architecture is approved, the execution plan is approved in principle, and a small contract correction is required before ratification. C1 to C12, F1 to F16, W1, X1 and the earlier rulings stand and are not reopened. The review did not include the latest reviewer reports or the ADR, and it ran no generator, corpus or `taskalisk plan`.

| Point | Class | What the review requires | Where it is applied |
| --- | --- | --- | --- |
| M1 | Must | Strict framing. A blank or non-object interior line, a record of another run, a second protocol `end` and a missing final LF fail `receipt-bytes/1` and keep an `artifact-bytes/1` identity. A schema-invalid record and a sequence violation are validation, where the framing holds | Contracts: the framing grammar and Table 7a |
| M2 | Must | Framing eligibility is decided by the fixed grammar of `receipt-bytes/1`, never by the schemas a reader holds. Readers with different schemas agree on eligibility and digest, and may differ in validation. An incompatible change to the grammar takes a new domain. The OG-45 and T15 fixtures show it | Contracts: the framing grammar; RFC C9 and OG-45; T15 |
| M3 | Must | One membership rule for the manifest. The listing fixes the inventory; the entries record the acquisition evidence, sidecar defects and distinct observations of a unit where permitted. Table 8 refers to the rule | Contracts: Membership, Table 8 |
| E1 | Should | Superseded sentences leave the RFC's operative sections and stay in the history. Stale status notes are corrected, W1's among them | RFC C1, C4, C7, C9, C10 and section 13; the status notes of all five documents |
| P1 | Must | The DAG stays the logical DAG. Shared write resources are named and coordinated by resource locks or scoped integration work, not by invented prerequisites | Task plan: Shared resources |
| P2 | Must | One independently verifiable outcome is one executable task. Existing issues coordinate where that fits; none becomes a bucket for tasks with different prerequisites | Task plan: Issue topology |
| P3 | Must | T16 refuses a candidate with an unresolved material finding even where a disposition is proposed. Only verified closure, or an approved and verified scope reduction that keeps the core, is eligible | Task plan: T16 |
| P4 | Should | T11 becomes a container of bounded tasks. Every invariant, case and the conform-or-disable provision are kept | Task plan: T11a to T11f |
| P5 | Should | A workstream depends on its own failing fixtures where practical, not on the whole gate corpus. The unified corpus and the release gates stay | Task plan: T2, the owning tasks' first commits, and T17 |
| P6 | Must | T3's statement that `t` orders nothing across runs is corrected to C7's rule | Task plan: T3 |
| P7 | Must | #243 and #218 are reconciled with the release graph | Task plan: The legacy writers |

_Table 8. The final design review's points. The names E1 and P1 to P7 are this file's; the review numbers only M1 to M3._

Three choices were made in applying it, because the review did not make them. The owner has since confirmed each ([confirmations](#owner-confirmations-of-2026-12-09)):

- **The grammar reads four member names and refuses a repeat of any of them, on every line.** M2 asks for a deterministic grammar. A line that repeats `run` or `_schema` in its own object, or `id` or `version` in its `_schema` object, has no single value to compare, so the grammar fails it at step 2, whether or not a later step needs the value. Spec §1.5 already makes such a line invalid; the grammar states the part it depends on and no more.
- **A file of one line is not framed.** The head and the `end` are different records, so the grammar needs two lines.
- **How T11 and T2 are divided.** The review's proposed structure for T11 did not reach this repository with its text. The division in the task plan is this reconciliation's.

The review authorizes nothing: ADR 0010 stays Proposed, and no gated task is filed, implemented, frozen, merged or released on it. The task plan is not approved for filing until the amended plan and the live-issue reconciliation are returned.

Both reviewers of commit `c9b1c21b` found the grammar still open at its edges, and the adversarial reviewer found the manifest rule open too ([reconciliation](0001-reconciliation.md#the-two-reads-of-c9b1c21b)). Closing them took four more choices, which the owner has also confirmed ([confirmations](#owner-confirmations-of-2026-12-09)):

- **An escaped unpaired surrogate is JSON for the grammar.** RFC 8259's grammar admits it, and the grammar here asks nothing a parser adds. Bytes that are not UTF-8 are not.
- **An implementation that cannot decide a line reports that, and never "not framed".** So two implementations never disagree, though one may abstain. This is the one way a reader's limits still show, and it shows as no answer.
- **A failed sidecar's manifest entry takes the receipt's `source` and the sidecar record's `path` as its `unit`.** A path that leaves the directory is a locator, and the manifest is then not built.
- **No manifest is built over part of its inventory.** A read that did not attempt every listed unit states no evidence identity. This is the weaker claim; the alternative, an identity that varies with the budget, would let two reads of one store differ in identity for a reason the manifest does not record.

## Owner confirmations of 2026-12-09

The owner confirmed every choice returned by the final design review and by the two reads of `c9b1c21b`, having inspected this file, the contracts file and the task plan at commit `a3fd0397`. The owner's words are quoted; nothing here adds to them.

| Choice | Ruling, in the owner's words |
| --- | --- |
| An escaped unpaired surrogate is JSON for the grammar | "Escaped unpaired surrogates satisfy JSON framing grammar; invalid UTF-8 does not. Preserve the distinct canonical manifest encoding contract." And: "Do not normalize or substitute characters during framing comparisons." |
| An implementation that cannot decide abstains | "An implementation unable to decide framing abstains. It does not report the receipt as unframed." And: "An implementation limitation is not a property of the evidence." |
| A failed sidecar's manifest entry | "Approve the failed-sidecar manifest coordinates and the refusal to construct a manifest when the path is absolute or escapes its directory." And: "Preserve the distinction between the sidecar acquisition defect and the receipt's own identity. Neither invalidates the other automatically." |
| No manifest over part of the inventory | "Approve requiring an acquisition attempt for every listed inventory unit before constructing the manifest. Recorded acquisition failures remain distinct from unattempted units." |
| A repeat of a member the grammar reads fails framing | "The duplicate framing-member rule." Confirmed |
| A framed receipt has at least two lines | "The two-line minimum." Confirmed |
| A head or `end` that breaks spec §1.5 outside the grammar is framed and invalid | "A receipt can be framed and invalid. That follows directly from M2." |
| T11 divided into six tasks | "The T11 decomposition." Confirmed |
| T2 as a scaffold, with fixtures owned by the tasks | "The T2 scaffold and distributed fixture ownership." Confirmed |
| #243 and #218 as prerequisites | "#243 and #218 as adapter prerequisites." Confirmed |
| #435 waits on T11d | "#435 blocked by T11d, without bypassing the T11f and T17 safety gates." And: "satisfying the #435 dependency does not independently authorize enabling destructive retention before its applicable safety obligations are verified." |

_Table 9. The owner's confirmations of 2026-12-09._

What the owner also said, which bounds everything above:

- "No further architectural amendments are requested."
- "The estimated 193 hours and 77-hour critical path remain planning figures. The latter excludes outstanding work on existing prerequisite issues, reviews and resource contention."
- "ADR 0010 remains Proposed until I explicitly ratify it. No gated task filing, implementation, merge, schema freeze or release is authorized yet."

**What the confirmations did not see.** The owner read commit `a3fd0397`. Commit `f4f5e1e5` came after it and made six amendments ([reconciliation, Table R6-5](0001-reconciliation.md#the-verification-of-a3fd0397)). None of them changes a choice in Table 9. One of them touches the wording of the fourth: the sentence that said building the manifest means hashing every unit now says every unit is attempted and what was acquired is hashed, which is the distinction the owner's ruling draws between a recorded failure and an unattempted unit. The owner has not read `f4f5e1e5`.

## Ratification of 2026-12-09

The owner ratified RFC 0001 and ADR 0010 on 2026-12-09, having read the amendments of `f4f5e1e5` and the candidate `d21920cf`. The owner's words are quoted; nothing here adds to them.

> I approve all six amendments in `f4f5e1e5`, including the restored escaped-string example.
>
> I hereby ratify RFC 0001 and ADR 0010, as presented at commit `d21920cf`.
>
> Option A, as amended, is accepted. C1–C12, F1–F16 and all recorded owner rulings are binding architectural commitments for Parley-vous.

| Amendment of `f4f5e1e5` | The owner's disposition |
| --- | --- |
| Building the manifest means attempting every unit and hashing what was acquired | Approved: "correctly implements the previous ruling" |
| T11f's evidence is the core's; the per-package table is T17's | Approved: "removes a hidden prerequisite" |
| T17's line names the approved exception; F13 can record a package that emits no `inv` | Approved: "preserves the authorized scope-reduction path" |
| One owner of the directory and index row for OG-50, OG-56 and OG-64 | Approved: "establishes clear task accountability" |
| The manifest findings attributed to the adversarial reviewer alone | Approved: "accurate review provenance" |
| The final design review said to have been given text, and to have named no commit | Approved: "removes an unsupported provenance claim" |
| The example of equal `run` values with its escape restored | Approved |

_Table 10. The owner's disposition of the amendments made after `a3fd0397`._

**The review evidence the owner accepted.** "I explicitly accept the available closure evidence as sufficient for architectural ratification. This is a narrow amendment to the review procedure for this RFC. It is not a claim that both independent reviewers approved the final revision." The facts the owner asked to be preserved are in [ADR 0010](../adr/0010-observer-geometry-compatibility.md#ratification-2026-12-09) and in the [reconciliation report](0001-reconciliation.md#the-ratification). "I accept these limitations for architectural ratification. No release verification requirement is relaxed."

**The cycle that was not ordered.** "The additional review-and-repair cycle remains recorded as having occurred without my authorization. Approval of its resulting amendments does not retroactively authorize that cycle."

**What is authorized.** Marking ADR 0010 Accepted; recording the date and the accepted revision; recording the dispositions above; bringing the RFC's status and these records into line; completing T0 with evidence of settlement; preparing PR #538 for its ordinary review and merge gate; and preparing T1's live-issue reconciliation, "including the exact proposed issue changes, dependency edges, task identities and resource requirements". "The amended task plan is approved as the planning baseline. The estimates of 193 hours and a 77-hour logical critical path remain estimates, not execution commitments."

**What is not.**

- "No further architectural review cycle is requested."
- "Do not change the governing semantics while recording ratification. Any substantive deviation requires a separate architectural decision."
- "Do not merge PR #538 automatically."
- "Do not file the gated execution tasks, mutate existing issues, begin implementation, freeze schemas or publish packages without the corresponding explicit authorization."
- "PR #363's freeze and release hold remains binding."
- "F1–F16 remain unchanged. Conform-or-disable remains binding. All independent conformance and exact-artifact release evidence requirements remain binding."

The three gates the owner keeps apart: architectural ratification, which this is; execution authorization, which follows the reconciliation of the live issues and approval of the exact Taskalisk graph; and release authorization, which is F1 to F16 shown against the release artifacts.

## Rulings on the pull request's review, 2026-12-09

CodeRabbit reviewed pull request #538 at `ef3257c5`, after the ratification, and requested changes in six threads. One was a defect of the T1 proposal and was fixed. The other five were returned to the owner, with two questions T1's reconciliation had raised. The owner read the threads and the documents at `6bed97ee` and ruled on each. ADR 0010 remains Accepted: "These are narrowly authorized amendments, not a reopening of RFC 0001 or a blanket exception to the review process." The original ratification is not rewritten; `d21920cf` is still the revision that was ratified, and these amendments follow it.

| Matter | Ruling, in the owner's words | Where applied |
| --- | --- | --- |
| Table 3b-iii: a tool-owned status beside an unread error | "Add a case after Table 3b-iii row 8 for a tool-owned terminal status, no usable protocol error, and an unread protocol error. The assessment is `not_established` with `records_not_interpreted`, and support names the unread errors subject to disclosure. Preserve row 8's conflict and the tool-defined-status case without errors. Update the affected references and OG-59 fixtures. No new status or reason." | Contracts: row 8a, row 9's condition, the table's caption, the mixed cases. RFC: OG-59 |
| A failed sidecar's coordinates in the manifest | "Add `receipt_unit` to the internal canonical manifest entry type, required for sidecar defects and forbidden for ordinary inventory defects. It names the originating receipt's source-relative inventory coordinate. Preserve the sidecar-relative `unit`. Distinct receipt-qualified coordinates remain distinct. Repeated identical references within one receipt contribute one logical defect per receipt, path and failure code." And: "This is an authorized amendment to the unreleased manifest contract, not a new stream message or capability." | Contracts: the `ManifestEntry` type, the membership rule, the member order, Table 9. Task plan: T15's vectors |
| A scope reduction for a slipped adapter | "An approved scope reduction requires separately approved corresponding issue-scope and dependency-edge changes, a revised applicability matrix, a validated Taskalisk graph and verified reduced-scope conformance. T16 records that evidence. Do not remove adapter dependencies now." | Task plan: the legacy writers |
| #513 | "Choose the recommended absorption into T3. Incorporate all five existing acceptance checks and their source-review obligations. T1 records the approved disposition; T3 executes the work and its PR closes #513 only after verification. Re-estimate T3 if needed." | Task plan: T1, T3 (8 hours to 12), Table 2b. The estimate is about 197 hours |
| The fixture-signing regression | "The finding belongs to #537. Amend its regression criterion to require genuinely isolated test-process Git configuration, exercise both signing settings and preserve the lightweight-tag assertion. The fixture-only signing override is not itself configuration isolation. No production signing changes." | An exact edit to #537 was prepared for the owner's approval. The owner approved it later the same day and it was applied ([Table 12](#rulings-on-the-task-drafts-2026-12-09)) |
| The stale draft (#555) | "Incorporate #555's documentation-only cleanup into #538 if no competing PR is already doing it: remove the stale draft, redirect its links to #537 and verify the cleanup." | The draft file is deleted and its two links point to #537 |
| OG-06 after #534 | "Run the fixture against a named baseline commit after #534 and record its actual result. Do not require a predetermined failure. Preserve #534's original regression coverage and distinguish its correction from the full F1, F2 and F12 obligations." | Task plan: T2. RFC: OG-06 |
| T0 | "Do not file an issue. The accepted ADR and ratification commit establish settlement. T1 does not name an unfiled T0 as a blocker." | Task plan: issue topology. T1's proposal |

_Table 11. The owner's rulings on the review of pull request #538._

One choice was made in applying the second ruling, and is the owner's to confirm: T3's estimate becomes 12 hours, the 8 it had and the 4 that #513 carried. The longest path is unchanged at about 77 hours, since T3 now equals T15 on a parallel branch.

Still not authorized at that point: filing the gated tasks, implementation, any change to an existing issue (the edit prepared for #537 included, until its exact text was approved, which Table 12 records), merging automatically, a schema freeze and publication.

## Rulings on the task drafts, 2026-12-09

The 26 task drafts (branch `rfc-0001-task-drafts`, commit `a6309b2f`) were returned to the owner with the drafter's concerns. The owner read the index, the outcomes and acceptance sections, and several bodies whole, and ruled. "The 26 drafts are not approved for filing as written." ADR 0010 remains Accepted, and nothing here changes a governing contract.

| Matter | Ruling, in the owner's words |
| --- | --- |
| #537 | "Approved. Apply the exact proposed replacement text in the T1 reconciliation document to sections 4 and 7 of #537. This specific issue mutation is authorized." Applied on 2026-12-09; the live body differs from the earlier one in those two bullets only |
| T3's estimate | "Approved at 12 hours. The revised total of 197 hours, or 195 hours excluding settled T0, is accepted as a planning estimate." |
| The one-outcome test | "Do not mechanically split every task containing multiple artifacts, acceptance checks or an 'and'. Apply the actual one-outcome test: independently useful, reviewable and verifiable outcomes." |
| Kept whole | T1, T2, T6, T11b, T11e, T11f and T9; T17 and T16 with their acceptance corrected |
| Split | T3, T15, T4, T5, T10, T7, T8a, T8b and T8c, along the boundaries the owner named. "These are proposed decomposition boundaries, not new protocol requirements." |
| T16 | "T16 must close before the schema freeze. Move the actual post-freeze corpus and gate run to #224's publication acceptance obligations. The obligation remains mandatory; eliminate the circular dependency." |
| OG-28 | "Assign OG-28's behavioral conformance to a bounded implementation task under the extension workstream. T13 can remain a specification task. If behavior already conforms, verify it without unnecessary changes. T17 waits for that evidence." |
| F13 completeness | "Restore explicit F13 completeness acceptance criteria. T8d owns input completeness; T10's writer portion owns output completeness; the schema tasks own their vocabulary. Preserve testimony versus verified completeness." |
| Regeneration | "Require regeneration, generate:check and package synchronization evidence for every SDL-changing task." |
| Retention in intermediate states | "Keep destructive retention disabled in intermediate states wherever safety has not been verified. T11f decides core eligibility per custody; T17 verifies installed-package behavior. No invariant or conform-or-disable provision is weakened." |
| T17 and T14 | "T17 establishes the integrated candidate, complete corpus, applicability matrix and integration evidence. T14 owns the complete installed-artifact conformance run. Do not maintain competing full result sets." |
| Smaller defects | T0's stale blocker; invariant 1's test ownership; the legacy lock's recognition and handling; ownership of the §3.3 text; the edge from T2 to T11b; the count of oversized tasks; and the escaped-string example lost from T15's draft |

_Table 12. The owner's rulings on the task drafts._

"Make one bounded drafting pass." The redraft is made on the drafts branch and returned for approval with its graph, resources, fixture ownership, traceability, estimates and a map of which obligation moved where. Two consequences for this file's companions are stated so that nothing is read as settled that is not:

- **The task plan's Table 2, Figure 1 and acceptance criteria are not yet amended for these rulings.** They describe the tasks as the owner approved the baseline, before the nine splits and the corrections. They are amended in one change once the owner approves the redraft, so that the plan is not rewritten twice. Until then the rulings above govern where the plan differs.
- **One change to an existing issue follows from the T16 ruling and is not authorized yet:** an acceptance line on #224 for the run after the freeze. Its exact text is proposed with the redraft.

Still not authorized: filing the gated tasks, changes to existing issues other than #537, implementation, merging automatically, a schema freeze and publication.

## Execution gate rulings, 2026-12-09

The redraft of the task set (branch `rfc-0001-task-drafts`, commit `b752bd29`) and three further findings of the pull request's review were returned to the owner, who ruled: "Approve the decomposition into 39 tasks. Accept the revised estimates. Resolve the remaining concerns with targeted amendments, not another wholesale redraft." ADR 0010 remains Accepted and F1 to F16 remain binding.

| Matter | Ruling, in the owner's words or a close paraphrase where marked |
| --- | --- |
| The decomposition | "The 39-task decomposition, T11 container and T18 are approved. T18 is a child of #223. Keep T11c intact at nine hours. Approve the 204-hour estimate excluding T0, subject to honest re-estimation of the changes below." |
| #224 | The acceptance line is approved "exactly as written": "The corpus and the gate run again after the commit that freezes the schemas and before publication, on the artifacts to be published, and publication does not proceed unless both pass; each command is recorded with the exit status of the checker itself." It joins T1's proposed edit of #224 |
| T16's candidate | "T16 must establish evidence for the actual final pre-freeze candidate; changes invalidating T17/T14 evidence require re-verification." |
| Retention between T11c and T11f | "At T11c, disable the old destructive managed-retention path. The new pass remains unavailable for destructive production operation until T11f establishes eligibility per custody. No fallback to the old pass." The default-build tests are kept and strengthened: "no destructive managed-retention filesystem calls through any applicable production entry point while eligibility is unestablished" |
| Capability cases | "Capability-only cases may have an explicitly unassigned owner, with their deferral reason and activation condition. Every gate case and reduced gate portion requires an owner. Do not create speculative capability tasks. OG-54 stays deferred." |
| OG-33 | "T10b owns the writer portion and directory/index row; T8c3 owns the reader portion. T10b does not wait for the reader." |
| `inv_derivation` without `inv` | "T18 owns the line-level invocation-pair validity rule across all relevant carriers, with negative fixtures. T8d owns correct emission; T8c3 owns fail-closed fold and lookup behavior. Do not duplicate the validity rule in T4c." |
| Output completeness with no claim | "When the caller makes no output-footprint completeness claim, write required `complete: unknown`. Optional input-completeness members remain omitted where unstated." Applied in the contracts file |
| A withholding policy for tests | "A test-only withholding policy is permitted through an internal testing boundary. It must exercise the real reader implementation and must not be selectable through any released production entry point." |
| Table 3d's pairs | "Register Table 3d's pairs as named gate fixture portions in the existing noninterference cases. Share the overlapping OG-60 identity fixture. T8c2 owns the withheld-run behavior and evidence." T8c2 is retitled "The reader preserves noninterference for policy-withheld runs" |
| Readings confirmed | The TypeScript and Python identity constructions are corpus oracles and the production encoder is the Rust core's; the split of T8b stands; T8c2 follows the components it exercises. "If T8b1 cannot establish a usable host authority context, return that result immediately." |
| Edges | The redraft's edge changes are approved, "including T5b and T11b waiting on T1 alone". Added: T2 to T15a, T7a to T18, T5a to T18, T18 to T8c3. T7b's reader-side fold test moves to T8c3 |
| A sidecar record with no usable path | "Missing or unusable sidecar path: no manifest is built. Preserve the applicable typed defect and existing disclosure posture. Do not fabricate a unit coordinate or invalidate the receipt's framing identity. Add the fixture to T15a." Applied in the contracts file |
| OG-59 and Table 1d | "Table 1d governs. Accept unchanged carriage or lawful omission with the limitation preserved. Where a required member cannot be carried, withhold the dependent record. Never rewrite producer testimony as unknown." Applied in the RFC's case row. "This is an X1 reconciliation, not a new semantic decision." |
| #537 and an inherited `GIT_DIR` | "Approve the narrow additional fixture-safety amendment. Isolate repository-selection as well as configuration variables through a controlled subprocess environment. Use a second disposable repository as a sentinel in the regression. No production behavior changes. This specific #537 amendment is authorized." Applied to #537 on 2026-12-09 |
| Filing mechanics | The `.id` placeholder is stripped for `taskalisk create` and the assigned identity verified afterwards; the T11 container may be created through `gh` and is then validated through Taskalisk. "These are legitimate administrative adaptations, not permission to bypass graph validation." |

_Table 13. The owner's execution gate rulings._

What stays as it was: "Gated task filing and existing-issue reconciliation beyond the specifically approved #537 amendment require the final filing authorization. Implementation, schema freezing and publication remain unauthorized." And of the evidence so far: "A preview with edges stripped is not evidence of DAG conformance. Recheck existing issue state and the complete proposed graph before filing."

## Final filing authorization, 2026-12-10

The amended drafts (branch `rfc-0001-task-drafts`, commit `56a352d1`), the task plan and T1 proposal as synchronized (`526755a6`) and the 54-row filing manifest were returned to the owner, who wrote: "The amended 54-row filing manifest is authorized." ADR 0010 remains Accepted and F1 to F16 remain binding.

| Matter | Ruling, in the owner's words |
| --- | --- |
| T8d and T18 | "Add T8d → T18. Move T8d's filing row before T18. Preserve existing compatibility obligations and the installed-package verification at T17. Do not fabricate historical invocation derivations." |
| Table 3d's pairs | "Approve Table 3d's fixture placement: rows 1–4, 6 and 7 under reduced OG-38; row 5 under OG-60. Preserve T8c2's responsibility and the existing directory owners." |
| T16 | "T16 requires a complete applicable conformance run against the actual final pre-freeze candidate. Selective testing during development is permitted but does not substitute for final-candidate evidence. The post-freeze verification remains #224's mandatory publication obligation." The evidence report stays bound to the tested commit and artifact digests, and is not committed into the revision it identifies |
| Deferred capability cases | "Approve capability deferral reasons and activation conditions as planning metadata. Inferred conditions are not new normative requirements." |
| The contract amendments of `1ace7ee6` | "Approve the three contract amendments at `1ace7ee6`. Preserve the distinction between amendment approval, independent review and implementation verification." |
| Estimates | "Approve the estimate of 210 hours excluding T0, and 68 hours on the logical critical path. Keep T11c at nine hours. These are estimates, not deadlines." |
| References in prose | Forward references in an issue's prose use the stable RFC 0001 task identifiers; actual issue numbers are substituted where they already exist; `.blocked_by` and `.children` use assigned numbers only; and the complete mapping from task identifier to issue is published with T1's settlement evidence. "Never fabricate an issue number." |

_Table 14. The owner's final filing authorization._

**Before filing**, in the owner's words: "Apply the T8d → T18 edge consistently to the drafts, plan, diagrams and manifest. Obtain focused independent confirmation of the three previously unverified contract amendments. Ensure PR #538 has passed its ordinary exact-head merge gate and has been merged through the authorized process. No bypass of CHANGES_REQUESTED. Recheck the affected live issues and the proposed graph against current state. If a material discrepancy appears, stop and return it rather than silently modifying the approved scope."

**During filing**: the manifest is followed in prerequisite order; `.id` placeholders are stripped for `taskalisk create` and the assigned identity verified; the T11 container is created with `gh`; `taskalisk doctor` runs after each graph mutation, and filing stops on a new material validation failure; a write ledger is kept "so interrupted filing can resume without creating duplicate issues or repeating completed mutations"; only the existing-issue edits and comments of the manifest are applied; the filed tasks stay unstarted. Afterwards `taskalisk doctor` and `taskalisk plan` run against the complete live graph, and a settlement report returns the mapping, the container and workstreams, the evidence of each edit and comment, the run identifiers, the frontier and critical path, and any row incomplete or refused. "Close T1 only when its acceptance criteria are verified."

One correction to the contracts was made on 2026-12-10 under this record, as a reconciliation and not a ruling: the pull request's review found that the sentence added for a sidecar with no usable `path` said its defect keeps a loss entry, where Table 3d row 3, which governs, gives a unit of a withheld run none. The sentence now states that exception. It is put to the same focused verification as the three amendments.

Not authorized by this record: implementation of the remaining tasks, a schema freeze and publication.

### Verification of the post-ratification contract amendments, 2026-12-10

The owner required "focused independent confirmation of the three previously unverified contract amendments" before filing. Codex, read-only and at `212de6d5`, examined four: the three of `1ace7ee6` and the record of amendments on the contracts' line 7. One verifier, focused, nothing executed.

| Amendment | Verdict | Finding |
| --- | --- | --- |
| A1. A sidecar record with no usable `path` builds no manifest, with Table 3d's exception for a withheld run | VERIFIED | A missing, empty or non-string `path` already classifies as `sidecar.unreadable`; declining the manifest agrees with C2, C9 and the rule against fabricating a coordinate |
| A2. A writer whose caller makes no claim about its outputs writes `complete: unknown` | **NOT VERIFIED** | Table 1d gives a written `unknown` a meaning: the producer testifies that it does not know. A caller that says nothing supplies no such testimony, so the no-claim branch conflicts with Table 1d. The amendment follows the ruling faithfully; the conflict is between the ruling and Table 1d. Returned to the owner; not changed |
| A3. OG-59 accepts both behaviors Table 1d allows | VERIFIED | Carrying unchanged, or omitting with the limitation stated, or withholding a record whose required member cannot be carried |
| A4. The record of amendments on line 7 | NOT VERIFIED, then corrected | It did not mention the supporting edits each amendment made, nor the ratification note, and counted rulings as sentences. Corrected the same day as a matter of record; the correction is not separately verified |

_Table 15. The focused verification of the contract amendments made after ratification._

The condition is therefore not met for A2, and filing does not begin until the owner disposes of it.

## A2: superseding ruling, 2026-12-10

The verification of Table 15 found that writing `complete: unknown` for a caller that makes no claim conflicts with Table 1d. The owner ruled: "Codex is right, and my previous ruling was wrong. I prioritized satisfying the required field over preserving the distinction between silence and testimony." Option 2 was chosen over the option the agent recommended (the writer requires the claim), because "the absence of a completeness claim should never prevent the recording of known effects."

| Caller testimony | Wire representation |
| --- | --- |
| Claims completeness | `complete: "claimed_complete"` |
| Claims partial completeness | `complete: "known_partial"` |
| Explicitly states uncertainty | `complete: "unknown"` |
| Makes no claim | `complete` omitted |

_Table 16. The owner's superseding ruling on outputs completeness. It supersedes the row "Output completeness with no claim" of Table 13._

In the owner's words: "Make `complete` optional on `parley-vous.receipt.outputs`. Retain the existing closed vocabulary." "Do not supply a default. Do not serialize null as a substitute for omission." "An absent completeness claim MUST NOT prevent recording known output occurrences, including during handled failure." "A reader may assess completeness as unknown where the member is absent, but MUST NOT represent that assessment as producer testimony." "For successive output records, preserve earlier testimony at its original scope. Do not implicitly extend an earlier completeness claim to subsequently recorded outputs." "Table 1d remains unchanged. Optional input-completeness semantics remain unchanged. No new vocabulary, capability, task or release-gate row is requested."

Applied in the contracts' outputs block and its paragraph, in T10a's, T10b's and T8c3's criteria in the task plan, and in the T10a, T10b and T8c3 drafts. The owner asked for narrow independent verification of this amendment and of the A4 correction, after which "the existing filing authorization remains valid", subject to the ordinary merge gate of the pull request that carries it.

### Verification of the A2 ruling and the A4 correction, 2026-12-10

As the owner asked, a narrow independent verification followed: Codex, read-only, at `24c40bc8`, one verifier, nothing executed. **A2: VERIFIED.** The outputs block, its paragraph and the T10a, T10b, output-completeness and T8c3 criteria implement Table 16's four cases. A missing claim never prevents recording a known output. A reader's assessment of an absent claim is its own. A claim keeps its scope across later records, and no remaining sentence of C5, F14, OG-33 or OG-47 contradicts this. Table 1d and the optional input-completeness members are unchanged. **A4: VERIFIED.** The contracts' line 7 accounts for every material change since `d21920cf`. The verifier did not read the task drafts, implementation, generated schemas or tests. With this, the verification condition of the [final filing authorization](#final-filing-authorization-2026-12-10) is met for all of A1 to A4.

### Filing settled, 2026-12-10

The filing manifest was applied in full: the 39 tasks are flyingrobots/parley-vous#557 to #595 and the T11 container is #596. #437, #222, #223, #224 and #440 were edited, the edges #595 → #224 and #577 → #435 were added, and the five pull request notes were posted. `taskalisk doctor` ran after every graph mutation and reported 0 errors. The compiled plan is ok (run `01M9G5PVACDH9RP6Y6W1J25V9F`), and its weighted critical path is 77 hours: the 68 planned through #595, then #224 and #443. The mapping and the evidence are on #557. On the owner's further instruction, #437 now links ADR 0010, as T1's acceptance asks. From 2026-12-10 the owner ruled that work in this repository goes through Taskalisk issues.
