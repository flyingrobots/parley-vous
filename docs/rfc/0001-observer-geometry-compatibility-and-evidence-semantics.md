# RFC 0001: Parley-vous: Observer Geometry Compatibility and Evidence Semantics

Status: **draft for review**, 2026-12-07. Nothing here is ratified. No schema, spec text or package changes with this document. The decision it asks for is [ADR 0010](../adr/0010-observer-geometry-compatibility.md), status proposed. The work it would cause is the [proposed task plan](0001-task-plan.md), none of which is filed.

This RFC answers one question: what must Parley-vous say and carry, before any `parley-vous.*` schema is released, so that a receipt and a reader's answer are lawful objects in Observer Geometry and stay lawful as stronger systems start writing through the same protocol.

## Contents

- [Summary](#summary)
- [What was checked, and what was not](#what-was-checked-and-what-was-not)
- [The principle](#the-principle)
- [Layers](#layers)
- [Core semantics](#core-semantics)
- [Capabilities](#capabilities)
- [What has to land before a schema is first released](#what-has-to-land-before-a-schema-is-first-released)
- [Privacy](#privacy)
- [Conformance cases](#conformance-cases)
- [Reconciliation with work in flight](#reconciliation-with-work-in-flight)
- [Deferred](#deferred)
- [Questions for the owner](#questions-for-the-owner)
- [Sources and limits](#sources-and-limits)

## Summary

Parley-vous already holds the boundary Observer Geometry cares about most: a receipt is "a record, not a proof" (spec §1.2a). What it lacks is the same discipline on the reading side and between runs. A reader's answer does not say what history the reader held, so it can report "nothing left out" after failing to open a receipt. Two runs relate only by wall-clock time. Deletion leaves no record. A projection names itself and not what it removed.

This RFC proposes twelve core rules, one per ruling in the review that commissioned it, and six optional capabilities. The core rules are semantic: a shell script can satisfy every one of them by not claiming what it does not have. The capabilities carry the heavier obligations (causal provenance, reproducible observation, witnessed retention, attestation, verified footprints, deterministic replay) and are declared and tested one by one.

Most of the proposed fields are additive and could arrive in a minor version after the first release. Eleven changes cannot: each would be a major version of a released message under spec §4.5. [The freeze table](#what-has-to-land-before-a-schema-is-first-released) lists them. That list, and not the whole RFC, is what would gate the first release.

Three of the rulings contradict decisions the owner recorded on 2026-12-05. They are listed under [Questions for the owner](#questions-for-the-owner) and are not resolved here.

## What was checked, and what was not

Table 1 records the release status the proposals depend on. It was checked on 2026-12-07 against `origin/main` at `e0551efa`.

| Question | Finding | Evidence |
| --- | --- | --- |
| Is any `parley-vous.*` schema released? | No. All 17 are drafts at `1.0.0` | `schemas/released/` does not exist; `CHANGELOG.md` holds them under Unreleased |
| Is any package published under the `parley-vous` name? | No | npm, PyPI and crates.io each answer "not found" for `parley-vous`; crates.io also for `parley-vous-core`; no `parley-vous` tag exists |
| Is anything published at all? | Yes, under the former names | `@flyingrobots/parley-emit` 0.4.0 and `@flyingrobots/parley-read` 0.2.0 on npm, with GitHub releases through 2026-11-25. They emit `parley.*` ids, which are not versions of any `parley-vous.*` message (spec, History), and are to be deprecated (flyingrobots/parley-vous#225) |
| Is a first release being prepared? | Yes | Draft PR flyingrobots/parley-vous#363 prepares schema snapshots and package pins for the coordinated release of flyingrobots/parley-vous#224 |

_Table 1. Release status of the contracts this RFC touches._

So every change below is, today, a draft edit recorded under Unreleased. That stops being true for each message the moment #363 freezes it.

What was not checked: the proofs in the Observer Geometry papers, and the behaviour of the reader and writer beyond their specification, SDL and reference documentation. [Sources and limits](#sources-and-limits) says what each claim rests on.

## The principle

**Claim only as supported.**

Parley-vous does not implement Observer Geometry. It supplies the records a computation needs in order to take part in an evidence ecosystem that obeys it. A Bash script takes part without pretending to Echo's guarantees. Echo states its stronger guarantees through the same records without having them flattened into ordinary testimony. Two programs being compatible says nothing about their guarantees being equal.

## Layers

The proposal has three layers. Only the middle one is new as a named thing.

```mermaid
flowchart TB
  subgraph caps["Optional capabilities"]
    c1["Causal provenance"]
    c2["Reproducible observation"]
    c3["Witnessed retention"]
    c4["Evidence attestation"]
    c5["Verified footprints"]
    c6["Deterministic replay"]
  end
  core["Core semantics: mandatory for every writer, reader, doctor, projection and reuse mechanism"]
  wire["Wire protocol: envelope, records, schemas, streams (spec sections 1 to 7)"]
  caps --> core --> wire
```

_Figure 1. The three layers. A program conforms to the core by not overstating; it opts into a capability by meeting that capability's extra obligations._

The core is not a profile a reader may decline. A reader that does not offer reproducible observation still may not report complete coverage it did not establish.

## Core semantics

Each rule below gives the requirement, the field-level proposal, the invariants and the refusal conditions. Field names are proposals. Every JSON listing is illustrative: no program emits it.

### C1. Content identity is not occurrence identity

**Rule.** Equal content **MUST NOT** establish causal origin. Content equality may support discovery, de-duplication and a candidate association, and a reader **MUST** label such an association as a candidate.

Parley-vous distinguishes the identities in Table 2. None substitutes for another.

| Identity | Answers | Carrier today | Proposed |
| --- | --- | --- | --- |
| Run | Which execution? | `run` | Unchanged |
| Event | Which event in that execution? | `(run, seq)` | Unchanged |
| Value occurrence | Which production or observation of a value? | None | `(run, seq, slot)`: the record that bound the value and its slot within that record |
| Content | Which bytes? | `sha256` on an input or sidecar | Unchanged |
| Invocation | Which declared question? | `inv` | Unchanged, with its derivation named (C6) |
| Receipt evidence | Which receipt bytes? | None; `cache.hit` names a file path | A receipt identity (C9) |
| Evidence set | Which collection of evidence did a reader hold? | None | An evidence-set identity (C2, C9) |

_Table 2. The identities and where each lives._

**Fields.** An input descriptor gains an optional `from`, naming one output occurrence:

```json illustrative
{"path": "build/tokens.json", "role": "configuration", "sha256": "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08",
 "from": {"run": "01JD3KP5W2X8Y4Z1A7B3C9D6E2", "seq": 7, "slot": "tokens"}}
```

An input descriptor also gains an optional `origin` with two values. `external` says the producer is outside any Parley-vous history, which is a root and not a defect. Absent, with no `from`, the producer is simply unstated.

**Invariants.**

- `from` is a claim the consumer makes. A reader that resolves it reports four separate facts: the target exists, the target's content digest equals the consumer's, the target's run ended before the consumer's `receipt.inputs` by a stated order, and nothing more.
- A reader **MUST NOT** add a producer the consumer did not name. Two runs that wrote identical bytes stay two occurrences.
- `from` **MUST NOT** enter `inv`: two runs of one question fed by different producers of the same bytes are one question.

**Refusals.** A `from` whose target is not held is reported as unresolved, never dropped and never as false. A `from` whose target holds different content is a typed contradiction.

### C2. A reader's answer is an observation

**Rule.** A digest, summary, ranking or audit is a computation over history and **MUST** be recorded as one, with its own provenance. The lens **MUST** separate the eight things in Table 3.

| Part | Question it answers | Lens today | Proposed |
| --- | --- | --- | --- |
| Question | What was asked, by whom, for whom, for what purpose? | `asker`, `view`, `query` | Add `asker.on_behalf_of` (C4) |
| Authority | What evidence was allowed to influence the answer? | None | `authority` (C4) |
| Evidence | Which identifiable history was available? | `window` only | `evidence` |
| Plan | Which projection, native representation, accumulation rule and budget? | `view`, `fold`, `window`, `budget` | Add `window.axis` (C7); name the reader's rule versions |
| Examination | Which part was actually examined? | None | `coverage` |
| Reading | What answer was produced? | `records`, `runs` | Unchanged |
| Support | What justifies it? | `records` by `(run, seq)` | Add the status target (C10) |
| Residual | What stays unknown, unavailable or unrepresented? | `loss.excluded`, `loss.folded` | The typed ledger of C3 |

_Table 3. What a lens must keep apart._

Observer Geometry uses "basis" for an observer's native set of distinctions. This RFC therefore calls the reader's historical holdings `evidence` and never `basis`, so one schema word does not carry two meanings.

**Fields.**

```json illustrative
{"evidence": {"stable": false,
              "id": {"over": "evidence-set/1", "alg": "sha256", "hex": "3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855b"},
              "sources": [{"kind": "receipts", "location": "repository", "bundles": 41},
                          {"kind": "stream", "location": "state", "segments": 3}]},
 "coverage": {"scope": "evidence", "examined": "partial"}}
```

- `evidence.id` is the evidence-set identity of C9: a digest over the sorted list of what was loaded, each entry a run, its copy kind and its receipt identity or the token that it has none.
- `evidence.stable` is `true` only when the reader established that the set did not change while it was read. A reader that enumerated files while writers were active says `false`.
- `evidence.sources` names kinds and logical locations, not absolute paths, which belong in the read's own receipt and are subject to §5.3.
- `coverage.scope` names what "complete" would mean: `evidence` (everything the reader was authorised and able to hold), never the world.

**Invariants.**

- A lens **MUST NOT** claim `coverage.examined: "whole"` when any source failed to load, any line was held back, or `evidence.stable` is `false` and the reader cannot show the change was outside the window.
- The reader's own receipt is the record of the observation. The observer is also observable: a read of reads is an ordinary read.
- A result is built from records, never from another result. This is already the lens's rule and stays.

**Refusals.** A reader that cannot establish any evidence set (no location readable) declines as it does today, and says so; it does not answer with an empty reading.

### C3. Loss is typed, scoped and relative to the purpose

**Rule.** A reader that could not examine something **MUST NOT** conclude that nothing was omitted. Coverage, support and loss bounds are three separate statements.

Table 4 gives the proposed categories. The spellings are not final.

| Category | Meaning | Observer Geometry III ledger component |
| --- | --- | --- |
| `budget` | Not named because the budget cut it | Declared loss |
| `folded` | Stood for by another run under the view's equivalence | Declared loss |
| `filtered` | Outside the view's surface | Declared loss |
| `unavailable` | Could not be retrieved: an unreadable file, a missing sidecar | Declared loss |
| `invalid` | Failed decoding or validation: a quarantined or held-back line, a digest mismatch | Refuting |
| `redacted` | Withheld by the producer under §5.3 | Declared loss |
| `not_permitted` | Outside the reader's authority (C4) | Blocked |
| `not_retained` | Known to have left custody (C8) | Declared loss |
| `unknown` | Extent or cause cannot be established | None; forces `bound: unknown` |

_Table 4. Proposed loss categories._

**Fields.** `loss` keeps `excluded` and `folded` and gains `by`, a map from category to a count, and a changed `bound`:

| `bound` | Meaning |
| --- | --- |
| `none_in_scope` | Every record of the stated coverage scope was examined and is named. Requires `coverage.examined: "whole"` |
| `count_only` | Counts are known and nothing else is. The count does not bound significance: one withheld record can matter more than fifty |
| `unknown` | Not even the counts are established |

_Table 5. Proposed values of `loss.bound`._

**Invariants.**

- `none` is retired. It could be read as "no loss" or as "no established bound", and those are different states.
- A count is a count. The lens **MUST NOT** present it as a bound on what the answer can no longer support. This is already the SDL's wording and becomes the spec's.
- Categories whose disclosure C4 forbids are not reported as separate counts; see C4.

**Refusals.** None. Loss is reported, not refused.

### C4. Authority precedes observation

**Rule.** Evidence a reader is not authorised to use **MUST NOT** influence its answer: not the selection, the grouping, the order, a count, an identifier, the wording, or which error is returned. Disclosure is a second, separate constraint on what the answer reveals about itself. Evaluate-then-redact is non-conforming.

Authorisation, focus, projection, purpose and disclosure are five different things: what evidence may influence the answer, what region the question is about, what distinctions the answer can represent, why it is asked, and what may be said about how it was produced.

**Fields.**

```json illustrative
{"asker": {"tool": "claude-code", "on_behalf_of": "james", "task": "PV-437"},
 "authority": {"policy": "local-user", "disclosure": "full"}}
```

- `asker.tool` stays the acting program. `asker.on_behalf_of` is the principal it acts for, supplied and never inferred. An agent acting for a person is not that person.
- `authority.policy` names the rule the reader applied. `local-user` is the one policy this RFC defines: everything the invoking operating-system user can read. A shared reader **MUST** name a policy of its own and **MUST NOT** inherit `local-user` silently.
- `authority.disclosure` says whether the lens reports blocked evidence. Under anything other than `full`, `not_permitted` is not counted in `loss.by`, blocked sources do not appear in `evidence.sources`, and `loss.bound` is at most `count_only`.

**Invariants.**

- Under a restricting policy, every count in the lens is computed over the authorised surface only.
- These fields are query context and a record of what the reader did. They grant nothing, as §1.2a already says of `observer` and `purpose`. Enforcement belongs to the reader's host.
- The protocol does not promise resistance to side channels (timing, cache behaviour) that an implementation has not demonstrated.

**Refusals.** A shared reader that cannot establish its policy refuses before loading. The refusal is the same whether or not blocked evidence exists.

### C5. Declared, observed and verified footprints are three objects

**Rule.** A program's statement of what it may touch, a record of what was seen to be touched, and a check that established it are separate and **MUST NOT** be reported as one another.

| Footprint | Meaning | Carrier |
| --- | --- | --- |
| Declared | What the program says it may read, write and delete | `effects` on the `command` line (§4.3) |
| Observed | What the run, or another witness, recorded | `receipt.inputs`; proposed `receipt.outputs` |
| Verified | What a named check established | A separate record by the checker (ADR 0008), never a field of the producer's receipt |

_Table 6. The three footprints._

**Fields.** A new draft message, `parley-vous.receipt.outputs`, symmetric to `receipt.inputs` and settled before `end`:

```json illustrative
{"event": "receipt.outputs", "t": 1795326412390, "seq": 6, "run": "01JD3KQ8Z6V9X2M4N7P1R3T5W8",
 "outputs": [{"slot": "tokens", "path": "build/tokens.json", "op": "produce", "sha256": "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08", "bytes": 18422},
             {"slot": "stale", "path": "build/old.json", "op": "delete"},
             {"slot": "index", "path": "build/index.json", "op": "modify", "state": "unknown"}],
 "complete": "claimed",
 "_schema": {"id": "parley-vous.receipt.outputs", "version": "1.0.0"}}
```

- `op` is `produce`, `modify` or `delete`. A deletion is a transition to absence and carries no content digest.
- `state: "unknown"` records an effect whose extent the run could not determine, which is the honest record of a write interrupted by a failure.
- `complete` is `claimed` or `unknown`, on `receipt.outputs` and, new, on `receipt.inputs`. `claimed` is the program's own statement that the list is the whole footprint. There is no third value a producer may set: `verified` is never self-asserted.

**Invariants.**

- A failed run still settles `receipt.outputs` for the effects it knows of. Failure does not unwrite a file.
- Assurance is per obligation, not an ordinal trust level. A signature can establish authorship without establishing footprint completeness.
- Bookkeeping writes (the receipt, its sidecars, the ignore file) stay in `effects.bookkeeping` and out of `receipt.outputs`.

**Refusals.** None at write time. A reader asked a question that needs a complete footprint reports the answer as underdetermined when `complete` is `unknown` or absent.

### C6. `inv` has a limited, named meaning

**Rule.** `inv` identifies a declared computational question under a named derivation. It is not evidence of determinism, of semantic equivalence, or of eligibility for reuse.

**Fields.**

- The receipt head and `receipt.inputs` gain `inv_derivation`, an `{id, version}` pair naming the derivation that produced `inv`. The core's is the one linked from §2.2.
- A program that cannot declare a sound read footprint, that is, one whose declared inputs are a superset of what it reads, **MUST** omit `inv`. If it wants a diagnostic key it uses a differently named field, `fingerprint`, which no rule of §2.3 applies to.

**Invariants.** Table 7 is the whole of what `inv` licenses a reader to say.

| Situation | Reading |
| --- | --- |
| Same `inv`, same result | Agreement on the declared question |
| Same `inv`, different result | An observed divergence; the digest does not pick the cause |
| Different `inv`, same result | Content agreement across distinct declared questions |
| No `inv` | Invocation equivalence not established |
| `inv` under different derivations | Not comparable |

_Table 7. What an `inv` comparison establishes._

**Terminology.** Spec §2.3, §5.3 and §5.4 call serving a cached answer "replay". The research this protocol sits beside uses "replay" for deterministic re-execution. Table 8 fixes four words; the spec's "replay" becomes "reuse" throughout.

| Term | Meaning |
| --- | --- |
| Re-execution | Running the computation again |
| Replay | Reconstructing an execution or a state transition under a defined replay contract. A capability, not core |
| Reuse | Returning a previously produced result |
| Verification | Checking a stated claim against the evidence it requires |

_Table 8. Four terms._

**Refusals.** A `cache.hit` **MUST NOT** state or imply that the computation ran again or that its effects were performed again. The existing two-sided eligibility rule is unchanged.

### C7. Causality is not chronology

**Rule.** Three relations between runs are separately identifiable, and a timestamp establishes none of them.

| Relation | Says | Carrier |
| --- | --- | --- |
| Invocation | This run was started because of that record | `cause` on the bootstrap line and head (ADR 0006, option C) |
| Data | This input is that output occurrence | `from` on an input descriptor (C1) |
| Knowledge | This reader held that evidence when it answered | `evidence` on the lens (C2) |

_Table 9. The three relations._

**Spec text.** §1.3's "ordering across runs **MAY** use `t`" becomes: `t` is an observation of the writer's clock. Within a run, order is `seq`. Across runs, a reader **MAY** order by `t` for display and freshness and **MUST** name that order as its own; a statement that one run preceded, caused or fed another **MUST** rest on a `cause` or `from` reference.

**Fields.** `QueryWindow` and `LensWindow` gain `axis`. One value is defined, `writer_t`. A stream's append position is a second axis a later version may name.

**Invariants and refusals.** A reader that builds any relation graph reports, as typed outcomes and never by silent repair: an unresolved reference; two different records under one `(run, seq)`; and a cycle. Discarding any of them would produce a cleaner history than the evidence supports.

### C8. Retention is a witnessed change of custody

**Rule.** Removing evidence is a new recorded event that states what left whose custody. It never claims that the evidence no longer exists anywhere.

**Fields.** A new draft message, `parley-vous.receipt.retention`, written by the run that enforces the policy, in two lines:

```jsonl illustrative
{"event":"receipt.retention","t":1795326412360,"seq":3,"run":"01JD3KS9T4U8V1W5X2Y7Z3A6B9","phase":"intended","policy":{"keep":"count","value":200},"custody":"repository","subjects":[{"run":"01JD3KP5W2X8Y4Z1A7B3C9D6E2","receipt_id":{"over":"receipt-bytes/1","alg":"sha256","hex":"3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855b"}}],"_schema":{"id":"parley-vous.receipt.retention","version":"1.0.0"}}
{"event":"receipt.retention","t":1795326412371,"seq":4,"run":"01JD3KS9T4U8V1W5X2Y7Z3A6B9","phase":"observed","of":3,"outcomes":[{"run":"01JD3KP5W2X8Y4Z1A7B3C9D6E2","outcome":"removed"}],"_schema":{"id":"parley-vous.receipt.retention","version":"1.0.0"}}
```

- `phase: "intended"` is written before any deletion; `phase: "observed"` after, naming the first line by `of`. An intended line with no observed line is an interrupted retention, and a reader reports its subjects' custody as unknown.
- `outcome` is `removed`, `failed` or `unknown`.
- `custody` names the location the statement is about. Copies on a stream, in a capsule or on another machine are outside it.

**Invariants.** Table 10 lists what each statement does not imply.

| Statement | Does not imply |
| --- | --- |
| Not retained here | Exists nowhere |
| Receipt identity retained | Receipt recoverable |
| Receipt unavailable | The run never happened |
| Released from retention | Bytes destroyed |
| Once disclosed | Disclosure can be undone |

_Table 10. What retention statements do not say._

- A retention record is itself evidence under §5.3, C4 and its own policy. When it too is deleted, the reader's claim narrows to the oldest evidence it still holds.
- A reference to forgotten evidence (a `cache.hit`, a `from`, a lens record) resolves to one of three outcomes: a custody statement, unavailable, or unknown. It does not disappear.
- No storage backend is required. A filesystem, Keep, git-cas or an object store can each implement this and each makes different guarantees.

**Refusals.** A program **MUST NOT** write `outcome: "removed"` for a deletion it only requested.

### C9. Receipt identity belongs in the first contract

**Rule.** A receipt has a location-independent identity, defined precisely enough that two implementations compute the same one. An identity gives integrity relative to a commitment. It does not establish authorship, authority, truth or completeness.

**The contract, as proposed.**

1. **What is hashed.** The exact bytes of the receipt file, from its first byte through the newline that ends its `end` line. No canonicalisation: receipts are never rewritten (§5.3), so the stored bytes are the commitment.
2. **Order.** File order. `seq` is not consulted.
3. **Sidecars.** Committed transitively: each `sidecar` event inside those bytes carries the stored file's `sha256` and `bytes`.
4. **Self-reference.** None. The identity is computed over the finished file and is carried by whatever refers to the receipt, not by the receipt.
5. **Type.** A structured value, `{"over": "receipt-bytes/1", "alg": "sha256", "hex": "…"}`, so it cannot be read as a content digest, an `inv` or an evidence-set identity.
6. **Incomplete receipts.** A receipt with no newline-terminated `end` has no identity.

An evidence-set identity (C2) is the same structure with `over: "evidence-set/1"`, hashed over a canonical list defined in the reader's reference.

**Fields.**

- `cache.hit` gains `receipt_id`, required. Its `receipt` path stays, demoted to a locator: a path is a handle, not the thing.
- A lens record reference may carry the `receipt_id` of the copy it was read from.
- A store locator, when one exists, is a third, optional, typed field beside these and is never evidence until the store returns bytes that match.

**Invariants.** Raw `sha256` hex stays the commitment to bytes on inputs and sidecars, so any language can recompute it. Only structured identities are typed.

**Refusals.** A modified receipt or sidecar fails the identity check, and a reader then treats the bundle as it treats a sidecar mismatch today: unavailable for reuse.

An in-band alternative, a digest on the receipt copy of `end` over the bytes before it, would let a lone receipt check itself but leaves `end` uncovered and makes the two copies of `end` differ by a field that depends on the sink. It is [a question for the owner](#questions-for-the-owner).

### C10. The Law of Non-Overstatement

**Rule.** To be added to §1.2a, verbatim:

> A Parley-vous component **MUST NOT** assert a conclusion, guarantee, coverage claim or verification status stronger than its admitted evidence, its declared observation scope and its applicable authority justify. Material limitations **MUST** accompany any report whose interpretation depends on them, subject to lawful disclosure.

Every writer, reader, doctor, projection and reuse mechanism inherits it. It generalises a rule the spec already has in one place (§4.5: "the part I recognise passed" is not "the contract passed").

**Six dimensions that stay independent.**

| Dimension | Question |
| --- | --- |
| Completion | Did the run reach its terminal event? |
| Reported outcome | What did the tool say happened? |
| Validation | Does the evidence have its declared shape? |
| Support | What does the admitted evidence justify about a named claim? |
| Freshness | Is the evidence current enough for this use? |
| Reuse eligibility | May this result be reused here? |

_Table 11. Dimensions a status must not merge._

**Fields.**

- Every status names its target claim. The lens's `runs[].outcome` values become `reported_failed`, `undetermined` and `reported_succeeded`: what the tool reported, which is all a receipt supports.
- The doctor's summary becomes one field per dimension it checks. `CONFORMS` may stay as the human label for one defined claim, structural conformance of the lines examined, printed with the count of lines it could not judge.
- Existing words are not renamed mechanically. `partial` and `unvalidated` (§4.5) keep their definitions; the reference gains a table relating each reader and doctor status to Observer Geometry III's supported, refuted, underdetermined, unverifiable and authority-blocked, with the caveat that the two vocabularies are not the same partition.

**Refusals.** None of its own. It is the test every other refusal is judged by.

### C11. A projection is a derived artifact

**Rule.** A projected copy, a digest or a rendering never stands in for the evidence it was made from.

**Fields.** `parley-vous.history.transform` gains `losses`: the members it removed or narrowed, each by JSON Pointer template and a reason, as a `redaction` event already does for a secret. It keeps `name` and `sha256`.

**Invariants.**

- A projection **MUST NOT** change `end.status`, `end.redacted`, `inv` or any `(run, seq)`.
- A projected copy is never eligible for reuse. A component that wants to reuse fetches and checks the original.
- A reader's inference is the reader's statement. It **MUST NOT** be written into a producer's field, for example as a `because`.
- `--human` output is a rendering of the protocol records and never a second code path. This closes §10's open question 4: records to prose is a renderer; prose to records is archaeology.

**Refusals.** A reader holding only a projected copy of a run answers from it and says so, as it prefers the least-projected copy today.

### C12. Step alternatives are deferred, and the distinction is reserved

**Rule.** No `alternatives` field is added now. Basic conformance never requires a record of private reasoning, unchosen options or an agent's deliberation; a step records the minimum decision evidence.

The related-work note's "what parley should not take" (Kairos) is narrowed from "not" to "not yet". The spec reserves the five terms of Table 12 so a later extension cannot blur them.

| Record | Meaning |
| --- | --- |
| Decision | What was selected |
| Declared rationale | Why its author says it was selected: today's `because` |
| Considered alternative | One the author records having considered |
| Admissible alternative | One established as lawful under some contract |
| Counterfactual | A separately evaluated alternative continuation |

_Table 12. Reserved distinctions._

## Capabilities

A capability is declared by name and tested on its own. Not declaring one is always conforming.

| Capability | A component that declares it must | Rests on |
| --- | --- | --- |
| Causal provenance | Write `from` and `cause` where known; a reader resolves them and reports the C7 outcomes | C1, C7 |
| Reproducible observation | Establish `evidence.stable: true` and re-derive the same reading from the same evidence-set identity | C2, C9 |
| Witnessed retention | Write both retention phases and resolve references to forgotten evidence | C8 |
| Evidence attestation | Publish checks as separate records naming the procedure and its yield | ADR 0008 |
| Verified footprints | Supply a footprint from a witness other than the program's own statement | C5 |
| Deterministic replay | Meet a stated replay contract; out of this RFC's scope | Echo |

_Table 13. Optional capabilities._

How a capability is declared (a member of the `command` line is the candidate) is left to the task that builds the first one.

## What has to land before a schema is first released

Spec §4.5 makes three kinds of change a major version of a released message: widening a closed set, weakening or changing a guarantee a field's prose gives, and adding a required member. Everything else here is an optional member or a new message and can follow in a minor version.

Table 14 is the freeze-critical list: the changes that are free today and a major version after flyingrobots/parley-vous#363 freezes the message.

| # | Message or text | Change | Why it cannot wait |
| --- | --- | --- | --- |
| F1 | `parley-vous.lens` | `loss.bound`: retire `none`, add `none_in_scope` and `unknown` | Closed enum; the meaning of `none` changes |
| F2 | `parley-vous.lens` | `evidence` and `coverage` required | A required member |
| F3 | `parley-vous.lens` | `runs[].outcome` values name the reported outcome | Closed enum |
| F4 | `parley-vous.lens`, `parley-vous.query` | `authority` required; `window.axis` required | Required members |
| F5 | `parley-vous.cache.hit` | `receipt_id` required; the receipt identity contract of C9 | A required member |
| F6 | `parley-vous.history.transform` | `losses` required | A required member |
| F7 | Spec §1.3 | Cross-run ordering text | Weakens what a reader may conclude from `t` |
| F8 | Spec §1.2a | The Law of Non-Overstatement | A new MUST on every component |
| F9 | Spec §2.2, §2.3, §5.3, §5.4 | "Replay" becomes "reuse"; `inv` omitted without a sound footprint | Changes the meaning of released prose |
| F10 | Spec §9, §1.2a, §10 | Asker, view, budget, authority in place of "observer and purpose"; questions 3 and 4 closed | The text contradicts the schema it describes |
| F11 | `parley-vous.receipt.inputs` | Prose reserves `from`, `origin`, `complete` and `inv_derivation` and says how a reader treats one it does not know | Lets them arrive as a minor |

_Table 14. Changes that are a major version if made after first release._

Additive, and safe to follow the release: `receipt.outputs`, `receipt.retention`, `from`, `origin`, `cause`, `on_behalf_of`, `inv_derivation`, `loss.by`, and every capability.

F1 to F6 touch four messages. Three of them (`lens`, `query`, `history.transform`) belong to §8 and §9, which are informative, and the owner has ruled that making those sections normative may follow the first release (flyingrobots/parley-vous#437). The release-eligibility rule nevertheless freezes any schema a stable artifact emits, and the reader emits `lens` and `query`. That is the conflict the ADR asks the owner to settle.

## Privacy

- **A ledger can leak.** `{"failures": 0, "not_permitted": 17}` tells the asker something it was not authorised to learn. C4's disclosure rule exists for this, and it reaches counts, rankings, evidence manifests, references, receipt identities, cache behaviour and error text.
- **`from` and `cause` create linkage.** A link between two runs can be more sensitive than either. A projection must be able to drop a reference, and declares that under C11.
- **A query record is a record of what someone wanted to know.** Reads stay off the shared stream unless the asker's configuration puts them there, and a reader's own receipts have their own retention (flyingrobots/parley-vous#435).
- **`on_behalf_of` names a person.** It is supplied, never inferred, and is subject to §5.3 and to projection.
- **A step may hold an agent's reasoning.** C12 keeps capture at the minimum decision evidence; §5.3 applies to it as to everything else in a receipt.
- **Retention records name what was removed.** They are evidence with their own policy, and a tombstone that outlives its subject indefinitely defeats the removal.
- **A guessable input is enumerable from its digest.** §2.2 already keeps credentials out of inputs; a small configuration file is a documentation note until keyed commitments are wanted.

## Conformance cases

Each case is a negative fixture: evidence that is imperfect, and a required behaviour that does not lie about it. None exists yet. Under the repository's rule that tests are the specification, each is written and failing before the change that satisfies it.

| Id | Case | Required behaviour | Rule |
| --- | --- | --- | --- |
| OG-01 | Identical bytes, different origins | A consumer linked to A does not acquire B as a producer | C1 |
| OG-02 | Missing producer | An unresolved reference is reported; no edge is invented | C1, C7 |
| OG-03 | Conflicting event identity | Two different records under one `(run, seq)` are a conflict, not a de-duplication | C7 |
| OG-04 | Incomplete read footprint | No `inv`, and no reuse eligibility | C6 |
| OG-05 | Failure after a mutation | Known effects are recorded; unknown ones are marked unknown | C5 |
| OG-06 | Unreadable receipt | The lens does not say `none_in_scope` or `examined: "whole"` | C2, C3 |
| OG-07 | Unauthorised evidence | The answer and every count are identical with and without the hidden records | C4 |
| OG-08 | History changes during a read | `evidence.stable` is `false` | C2 |
| OG-09 | Clock skew | Ordering by `t` yields no causal statement | C7 |
| OG-10 | Forgotten receipt | A custody statement or unknown; never "no such run" | C8 |
| OG-11 | Interrupted retention | No `removed` outcome without an observed phase | C8 |
| OG-12 | Projected receipt | Not reusable; original claims not strengthened; losses declared | C11 |
| OG-13 | Changed `inv` derivation | The two `inv` values are not compared as equal | C6 |
| OG-14 | Tampered receipt or sidecar | The identity check fails; the bundle is unavailable for reuse | C9 |
| OG-15 | Reported success, failed verification | Both are preserved, each under its own claim | C10 |
| OG-16 | Reuse | The `cache.hit` claims no fresh execution and no new effects | C6 |

_Table 15. The pre-release negative cases._

One generator emits the Rust, TypeScript and Python message types from the SDL. Their agreement removes drift and is not independent evidence of correctness. These fixtures are therefore built by hand as files, kept under `conformance/`, and run as behaviour against each implementation, in the corpus flyingrobots/parley-vous#226 plans.

## Reconciliation with work in flight

No new task should compete with one that exists. Table 16 places each proposal against the open issues, pull requests and decision records. Record numbers 0003 to 0009 are on research branches and not on `main`.

| Existing work | State | Relation to this RFC |
| --- | --- | --- |
| #437, milestone: §8 and §9 normative | Open; "may follow the first unified release" | The parent for C2, C3, C4, C7 and C11. F1 to F4 and F6 conflict with its timing |
| #513, correct the observer-geometry note | Open | Absorbed: its "loss bound unknown" is F1; the note's Kairos position is revised by C12 |
| #382, ADR 0006, #440, causal invocation links | Accepted 2026-12-05: build later | C7 adopts option C's `cause` unchanged and adds `from` as a separate relation. Timing stays "later"; F11 keeps that a minor |
| #380, ADR 0005, #438, evidence capsules | Accepted: build later, no protocol change | A capsule's manifest digest is an evidence-set identity. C9 supplies the receipt identity it lacks |
| #385, ADR 0008, #442, attestation | Accepted: build later, no protocol change | The carrier for the verified footprint of C5 and for OG-15. Unchanged |
| #436, PR #448, the doctor on the crate | Open | C10's one-field-per-dimension summary lands here |
| #435, PR #447, retention of a reader's receipts | Open | Should write C8's record, or wait for it |
| #369, PR #444, history-stream limits | Open | Independent. C7's `axis` leaves room for a stream-order axis |
| #224, PR #363, the coordinated first release | Draft | Freezes the schemas. The freeze table decides what it waits for |
| #225, the former packages | Open | Unaffected: `parley.*` ids are outside this |
| #226, language-agnostic conformance corpus | Open | Home of OG-01 to OG-16 |
| #243, #218, adapters over the core | Open | Every change here is made once, in the core |

_Table 16. Existing work and how each proposal meets it._

## Deferred

- Step alternatives, considered or admissible (C12).
- Any required storage backend, including Keep and git-cas.
- Signatures and key management. The open envelope leaves room; an identity is not a signature.
- Computing apertures, degeneracy or distortion. A lens states what it holds and lost; it does not score itself.
- A measured loss bound. `count_only` and `unknown` are honest until a translator exists to measure one.
- A stream-order time axis, and any enforcement of authority inside the protocol.
- A shared `inv` derivation, which §2.2 already defers to a later version.

## Questions for the owner

1. **Does the freeze table gate #224?** The commissioning review says compatibility is foundational and release-gating. The ruling on #378, recorded in #437, says the §8 and §9 work may follow the first release. Option A: F1 to F11 land before #363 freezes anything. Option B: the first release excludes the reader, so `lens`, `query` and `history.transform` stay drafts. Option C: release as drafted and accept `parley-vous.lens` 2.0.0. This RFC recommends A, because the list is eleven items and four messages.
2. **Causal links: in the first release or later?** The review rules causal links a MUST. ADR 0006 was accepted as "build later". This RFC keeps "later" for the fields and makes only the reservation (F11) and the text (F7) immediate. Is that the intended reading?
3. **Receipt identity: required now?** ADR 0005 and ADR 0008 were accepted as "no protocol change". C9 adds a required member to `cache.hit`. Accept the change, or keep the identity out of the protocol and in the reader?
4. **In-band seal.** Also carry a digest on the receipt copy of `end`, so a lone receipt checks itself?
5. **Renaming "replay" to "reuse".** It touches four sections and the reader's public names (`core-replay`). Now, while nothing is published, or never?
6. **`reported_succeeded`.** Rename the lens outcomes, or keep `succeeded` and define it in prose as the reported outcome?
7. **`asker.on_behalf_of`.** Required for an agent, optional, or left to a shared reader's policy?

## Sources and limits

- **Observer Geometry I, II and III** (James Ross, 2026). Read for this RFC: the definitions and engineering sections, not the proofs. The observer as projection, native basis and accumulation; the replica position and footprint authority; the support ledger, justified status against emitted report, witness debt and overreport.
- **The commissioning review**, 2026-12-07, whose twelve rulings C1 to C12 follow one for one, and the two assessments it reviewed.
- **Contextual Claims 2: Causality Edition**, **History Over State** and **AIΩN Foundations I to VII**, read in full by delegated readers on 2026-12-07 and used here only where this session re-read the passage or the rule is also in Observer Geometry.
- **The repository** at `e0551efa`: `spec/parley-vous-v0.3.md`, `spec/parley-vous.graphql`, `docs/topics/parley-read/README.md`, `docs/topics/related-work/observer-geometry.md`, and the three research records named in Table 16.

This RFC claims that the listed obligations are the ones Observer Geometry's definitions place on a receipt protocol. It does not claim mathematical conformance: no theorem is proved about Parley-vous here, and "compatible" means that a Parley-vous record can be read as the object the papers define without overstating it.

One finding rests on documentation alone. The reader's reference describes load defects (`receipt.unreadable`, quarantined lines) and a lens with no member for them. That a lens can say `none` after such a defect is inferred from those two descriptions and is not yet demonstrated by a failing test. OG-06 is that test.
