# RFC 0001: field-level proposals and identity contracts

Status: **proposal for review**, 2026-12-07. Nothing here is applied. No SDL, schema, spec text or code has changed. This is deliverable 4 of the reconciliation assignment for [RFC 0001](0001-observer-geometry-compatibility-and-evidence-semantics.md): the exact shapes and encodings the RFC's rules need, checked against `spec/parley-vous.graphql` and `spec/parley-vous-v0.3.md` at `origin/main` `e0551efa`.

**Ratified, 2026-12-09.** The owner ratified RFC 0001 and [ADR 0010](../adr/0010-observer-geometry-compatibility.md#ratification-2026-12-09) as presented at commit `d21920cf`, at which this file is byte for byte what `f4f5e1e5` holds. The contracts below are accepted as architecture and are still not applied: no SDL, schema, spec text or code has changed, and this note changes no contract.

**Amended after ratification, 2026-12-09.** The pull request's review found two defects in this file, and the owner ruled a targeted amendment for each ([decisions](0001-decisions.md#rulings-on-the-pull-requests-review-2026-12-09)). Table 3b-iii gains row 8a, for a tool-owned status beside an unread error. A sidecar's `defect` entry in the manifest gains `receipt_unit`, so that two receipts naming one missing path stay two entries. Two further rulings were applied the same day from the owner's [execution gate rulings](0001-decisions.md#execution-gate-rulings-2026-12-09): a sidecar record with no usable `path` builds no manifest, with the loss and identity consequences stated beside it, and a writer whose caller makes no claim about its outputs writes `complete: unknown`, with the optional completeness members of the head left out where unstated. That second ruling was superseded on 2026-12-10 after verification found it conflicted with Table 1d: `complete` on the outputs record is now optional and left out when the caller makes no claim, and a claim keeps the scope it was given across later records ([decisions](0001-decisions.md#a2-superseding-ruling-2026-12-10)). On 2026-12-10 the restatement of the sidecar rule was corrected to keep Table 3d's exception for a unit of a withheld run, which the earlier sentence had left out ([final filing authorization](0001-decisions.md#final-filing-authorization-2026-12-10)). Each amendment also made the edits it needed: row 8a narrowed row 9, the table's caption and the mixed fixtures; `receipt_unit` changed the path wording, the deduplication, the member order, rule 6's conflict criterion and Table 9's two defect forms. Apart from those, and the ratification note above, nothing else in this file changed after `d21920cf`. None of these amendments adds a message, a capability, an outcome status or reason, or a gate row.

**Round 2, 2026-12-07.** The owner ruled on every choice this file marked open; each note now says **Ruled** and states the ruling as applied. Where applying a ruling raised a further question, the note says **Open (U1)**, **(U2)** or **(U3)**, and the question is in the [decisions file](0001-decisions.md#open-after-round-2). The owner approved the encoding direction, not these exact rules: they are still for review.

**Round 3, 2026-12-08.** The owner ruled on U1 to U5 and reviewed Table 0a row by row ([decisions](0001-decisions.md#round-3-rulings)). Each note below that said **Open (U…)** now says **Ruled (U…)**. Four shapes changed to apply the rulings and are new to every reviewer: the lens gains `validation`; `OutcomeAssessment` gains the status `not_assessed` and the member `support`; `ReportedOutcome` gains the terminal `not_interpreted`; `RequestedAuthority` loses `defaulted`; and the retention record gains per-part outcomes, with the lock file specified as a recovery anchor. Table 3a is rewritten as two total rules.

**Round 3.5 and the third review round, 2026-12-08.** Both reviewers read commit `22732d5b` and found that revision not ready for ratification: Codex 16 findings, adversarial 15, with the findings and what was done with each in the [reconciliation report](0001-reconciliation.md#third-review-round). The owner reviewed the eight shapes round 3 added ([round 3.5](0001-decisions.md#round-35-rulings)): six approved, two to be reconciled (the outcome table's precedence, and the recovery contract). This revision applies both. What changed in substance: the outcome rule is two total tables (3b-ii, 3b-iii) over four record states (3b-i), with `unread` beside `reported`; retention is stated as eleven release-critical invariants, with the procedure demoted to a reference design that the implementation task proves by interruption-injected tests; the anchor carries a `pass` token; the lookup finds quarantined parts by listing; counts-only intents are never recovered into subjects; `not_permitted` has four cases (Table 3a-iv); a consumer's fallbacks have their own table (3a-v); identity has two policy modes; the refusal's carrier is not mandated; and the cost of each closed set is recorded (Table 1e).

**Closure rulings and the deduplication pass, 2026-12-09.** The owner ruled W1 (the selection mechanisms of V1 are exhaustive) and X1 (normative ownership, [Which text governs](#which-text-governs)), and required that each rule be stated once. In this file the rule for a withheld run, which had been stated in five places, is now Table 3d, and the other four refer to it. No rule changed in that move. The RFC, its cases and the task plan now refer to the tables, shapes and invariants here in place of restating them ([decisions](0001-decisions.md#closure-rulings-of-2026-12-09)).

**Final design review, 2026-12-09.** A final review read the text of this file that is now at `32f9f06f` (it was given the text, and named no commit), approved its design, and required three corrections to governing contracts ([decisions](0001-decisions.md#final-design-review-2026-12-09)). The framing test contradicted itself on a blank or non-object line, and it made a receipt's identity depend on the schemas a reader holds; it is now one fixed grammar with Table 7a (M1, M2). The manifest's membership was stated three ways; it is now one rule, and Table 8 refers to it (M3). No field, capability or gate row was added, and the canonical JSON encoding is unchanged.

## Contents

- [Which text governs](#which-text-governs)
- [How a set is kept extensible](#how-a-set-is-kept-extensible)
- [Shared shapes](#shared-shapes)
- [Message by message](#message-by-message)
- [Identity contracts](#identity-contracts)
- [Test vectors](#test-vectors)
- [What this file does not settle](#what-this-file-does-not-settle)

## Which text governs

**Ruled (X1, A+; closure rulings of 2026-12-09).** Five reads in a row found the same kind of defect: a rule corrected in its table, and a sentence elsewhere that restated it still giving the old answer. The owner's ruling is that a rule has one normative home, and that every other mention refers to it. Ownership, in order:

| Level | What it is | What it owns |
| --- | --- | --- |
| 1 | Accepted architectural decisions and the owner's rulings ([decisions file](0001-decisions.md)) | The design. They govern everything below |
| 2 | The RFC's core semantic laws: the **Rule** of each of C1 to C12, the Law of Non-Overstatement, and the gate F1 to F16 | What must hold, whatever the encoding. They stay binding, and nothing in this file excuses a breach of one |
| 3 | This file: its numbered tables, typed shapes and numbered invariants | Precise field semantics, legal states, decision tables and behavioral invariants |
| 4 | Subordinate restatements: prose in this file that summarizes one of its own tables, shapes or invariants; the RFC's descriptions of a field-level contract; a conformance case's wording; a task criterion's wording | Nothing. Each defers to the definition it names |

_Table 0c. Normative ownership._

Four things the precedence does not do:

- **Prose is not subordinate because it is prose.** A sentence that states an obligation no table, shape or invariant states is an independent normative obligation at the level of the document it is in. Only a restatement of a rule that has a governing definition is subordinate.
- **Conflicts between governing texts stay blocking.** Two governing contracts that disagree, a contract that violates authority (C4), and a contract that contradicts an accepted decision or a core law are blocking defects. No level wins such a conflict by default; it is corrected, or returned to the owner.
- **Precedence resolves ambiguity; it does not excuse an inaccuracy.** A subordinate restatement that differs from its governing definition is a defect in the restatement and is corrected. Until it is, an implementer and a conformance test follow the governing definition. In review such a restatement is editorial where the governing contract is unambiguous.
- **A wrong task criterion is corrected before the task is approved or filed.** A criterion is not made right by the contract it should have matched.

Conformance cases keep independent oracles. A case's expected values are worked out by hand from the governing table and written into its fixture; they are not taken from either implementation, and a table reference in a case's wording says which rule decides the case, not where the fixture's values are copied from at run time.

## How a set is kept extensible

Spec §4.5 already says when an addition is a minor version. Two clauses decide every field below:

- A minor MAY add an optional field that is **safe to ignore**.
- A minor MAY add a new value only where the earlier schema's constraints already accept it **and** its released prose reserves further values and says how a reader handles one it does not know. Widening an `enum` or a `const` is a major.

Every Parley-vous object is already open to unknown members, except `_schema` (spec §4.5). So no new extension mechanism is needed. What is needed is one decision per field, made before the freeze:

| Class | Schema form | Later addition | Used when |
| --- | --- | --- | --- |
| Closed | `enum` or `const` | Major | The reader must understand every value to state its own claim |
| Reserved-open | A string with `minLength: 1`, the known values listed in the description, and a stated fallback for an unknown value | Minor | A reader can fall back to a weaker reading without overstating |

_Table 1. The two classes. The fallback of every reserved-open field below weakens the reading; none strengthens it._

A field is safe to ignore only if a reader that drops it claims no more than the line supports. `from` is safe to ignore: without it the origin is unstated. `loss.by` is not: a reader that drops it loses a limitation. That is why `loss.by` has to be required now and `from` may be optional.

How a reader treats a line it cannot fully read. Validation status is spec §4.5's; the last column is what RFC 0001's C10 adds:

| The line | Validation status (§4.5) | May the reader fold on it, resolve `from` through it, or rule it eligible for reuse? |
| --- | --- | --- |
| A known `(id, version)` with a member the schema does not define | Validated | Yes, for any conclusion that does not depend on the unknown member, which is not interpreted. A conclusion that would depend on it is not drawn (Codex 16) |
| A known pair with an unknown value in a reserved-open member | Validated | Only as far as that member's stated fallback allows. Where the fallback is "unknown", every conclusion that depends on the member is not drawn |
| A known pair with a value outside a closed set | Invalid | No |
| A protocol id at a version the reader has no schema for | Partial, reported as partial | No |
| A tool-owned id | Tool-owned; validated only against a schema the tool published | It is a result record: compared for folding as today, never a source of protocol claims |

_Table 1a. The extension table (OG-28)._

**A fallback is a reading, never a rewriting (round 3, R1).** For any member a source may state, a reader can be in one of three positions, and they are different facts:

| The source | What the reader holds | What the reader may say |
| --- | --- | --- |
| Stated a value the reader knows | The source's testimony | The value, as the source's |
| Stated a value the reader does not know | Testimony the reader cannot interpret. In a closed set the line is invalid (Table 1a); in a reserved-open set the reader applies the stated fallback to its own conclusions | That the source stated something this reader did not interpret. Never that the source stated `unknown`, and never that it stated nothing |
| Stated nothing (the member is absent) | No testimony | That the source did not state it. Where a contract says an absent member is read as `unknown`, that is the reader's reading and is reported as the reader's |

_Table 1d. Known, not interpreted, and absent. `unknown` written by a producer is a fourth thing: testimony that the producer itself does not know._

A reader that carries or projects a member carries the source's value unchanged, or leaves the member out and states the limitation. Carrying it unchanged is always possible for a reserved-open member, which is a string; where the member is required in what the reader would emit and the reader may not carry it, the reader does not emit that record. A value outside a closed set makes the source line invalid (Table 1a), so nothing is projected from it. It never writes a fallback value, or `unknown`, into the place where the source's value stood (OG-59).

**What a closed set costs later (third review, Codex 14).** Table 1 gives the rule; these are its consequences for the additions that can be foreseen, stated so that each is a choice made now:

| Set | Closed or reserved-open | A foreseeable addition, and its cost |
| --- | --- | --- |
| `ReportedOutcome.terminal` | Closed | A new terminal kind: a change to the specification and a major version of the lens |
| `OutcomeAssessment.status` | Closed | A new verdict: major. A new *reason* is a minor |
| `evidence.identity`, `evidence.stable`, `coverage.inventory`, `coverage.examined`, `loss.bound` | Closed | A new posture: major. Each is a claim the consumer must understand in full |
| Retention `phase` and `outcome` | Closed | A further phase or outcome: major. A new *part*, *custody*, subject *kind* or `persisted` level is a minor |
| `RequestedAuthority.source` | Reserved-open | A configured selection: minor |
| `LossEntry.kind`, `unit`, `quantity` | Reserved-open | A new kind, unit or bounded quantity: minor. The guard on `quantity` requires `count` with `exact` and forbids nothing, so a later quantity may carry a count |
| `coverage.scope`, `coverage.basis`, `window.axis` | Reserved-open | A new scope, basis (a snapshot mechanism) or axis: minor, read as Table 3a-v says |

_Table 1e. The cost of the foreseeable additions._

## Shared shapes

```graphql
"A typed commitment to bytes (RFC 0001 C9). Compared as the whole tuple (over, alg, hex), never by hex alone."
type Commitment @parley_vous_open {
  "The domain. Reserved-open. Known: receipt-bytes/1, artifact-bytes/1, evidence-set/1. A reader that does not know the value cannot check the commitment and treats it as unverifiable, never as matching."
  over: String! @parley_vous_minLength(value: 1)
  "The digest algorithm. Reserved-open. Known: sha256. Same fallback."
  alg: String! @parley_vous_minLength(value: 1)
  "Lowercase hexadecimal, an even number of digits. For alg sha256, exactly 64 (Codex 16: a sha256-only format here would make a second algorithm a major version)."
  hex: String! @parley_vous_format(name: "parley-vous-hex")
}

"One output occurrence of one run (RFC 0001 C1). (run, slot) is the identity."
type OccurrenceRef @parley_vous_open {
  run: String! @parley_vous_minLength(value: 1)
  "The slot the producer allocated to the occurrence. Unique within the run, bound at most once, never reused for a second production."
  slot: String! @parley_vous_minLength(value: 1)
  "The seq of the receipt.outputs record that binds the slot, when the consumer knows it. Corroborating only: when present it must agree with the binding record, and a disagreement makes the reference invalid."
  seq: Int @parley_vous_optional @parley_vous_minimum(value: 1) @parley_vous_maximum(value: 9007199254740991)
}

type PolicyRef @parley_vous_open {
  id: String! @parley_vous_minLength(value: 1)
  version: String! @parley_vous_minLength(value: 1)
}

type Authority @parley_vous_open {
  policy: PolicyRef!
  "Reserved-open. Known: authorized_scope (every result field may describe the authorized scope), restricted (the policy withholds some result fields; fixed markers stand in for them). A reader that does not know the value reads it as restricted."
  disclosure: String! @parley_vous_minLength(value: 1)
  "Whether the policy can make the authorized scope smaller than the scope the query named. A function of the policy alone, never of the evidence. Reserved-open. Known: none, possible. A reader that does not know the value reads it as possible. possible never depends on, and does not establish, that excluded evidence exists (B5, ruled)."
  narrowing: String! @parley_vous_minLength(value: 1)
}
```

**Ruled (A3): a slot is unique within its run.** `(run, slot)` is the occurrence identity; `seq` corroborates. The reason: the Editor's edition's case OG-17 has a consumer reading an output before the producer has emitted the record that reports it, and that consumer cannot know the record's `seq`, which is the counter's next value when the line is written (spec §1.3).

**A binding.** A slot is bound by an entry naming it in a `receipt.outputs` record. The stdout copy and the receipt copy of one record are one event (spec §1.3), not two bindings. A later record that restates an entry already bound, byte for byte equal as a JSON value, is a restatement, not a second binding. Any other entry naming a bound slot, in the same record or a later one, is a second binding: the writer's interface refuses it (OG-50), and a reader that finds one marks the slot `conflicting`.

**Round 2 review: resolution is two tables, not one** (Codex 8, adversarial 5 to 7). A reference to an output and a reference to a request are different claims. Each result is relative to the evidence the lens held under its `coverage`: a binding the reader did not hold is never ruled out. None of these words is an Observer Geometry support status (Table 0 of the RFC), and none says the bytes were consumed (C1).

Resolving `from`. Reserved-open; a reader that does not know a value draws no conclusion from the reference. The first row that applies decides:

| Result | When |
| --- | --- |
| `conflicting` | Held records make two different bindings of the slot |
| `invalid` | The reference gives a `seq`, and the held record binding the slot is at another `seq` |
| `content_mismatch` | One binding is held, and both sides state a digest, or both a size, and they differ. C1's "contradiction of the claimed content relation" |
| `withheld` | One binding is held, and its entry states `withheld`, or the policy withholds the binding record (C4: fixed by the policy, Δ13) |
| `matched` | One binding is held, its coordinates agree, and both sides state a digest and the digests are equal |
| `matched_unchecked` | One binding is held and its coordinates agree, and either side states no digest: the consumer's read failed (`error`), or the producer's state is `unknown`. Content agreement was not checked |
| `binding_not_interpreted` | No interpreted binding is held, and a held `parley-vous.receipt.outputs` record of the named run was not interpreted (no schema for its version, or left undecided). It may bind the slot; the reader cannot say. Added by the third review (adversarial 8): without it this case read as `unresolved`, a statement that no binding is held |
| `not_retained` | No binding is held, and a held `observed` retention record gives the `receipt` part of the producer's receipt as `observed_absent` in the named custody (C8). An `intended` record with no settlement does not qualify, and neither does a subject whose receipt part is not `observed_absent` |
| `unresolved` | No binding is held, and no held record that could bind the slot went uninterpreted |

_Table 1b. Resolving `from`. Round 1's rule that `from` may name only a digested output is withdrawn: a streaming consumer cannot know in advance whether the producer will record a digest, and a `withheld` output is a disclosure choice, not an invalid target (OG-47 is reworded)._

Resolving `triggered_by`. Reserved-open, with the same rule for an unknown value:

| Result | When |
| --- | --- |
| `conflicting` | The held carriers of the run (bootstrap line, head, their copies) give different values. A carrier that is not held, or that omits the member, is not a conflict: the ruling binds carriers that both carry it |
| `invalid` | It names a record of the same run |
| `held` | The named record is held. This says the record exists in the reader's evidence. Whether that record was an initiating request is the writer's testimony, which nothing in the first release checks |
| `unresolved` | The named record is not held |

_Table 1c. Resolving `triggered_by`. Deciding OG-55 needs the bootstrap line, which is on stdout only (spec §3.1): the case's fixture holds a captured stdout beside the receipt._

When a reader does not resolve a reference at all, it writes nothing about it. It never writes `unresolved` in place of a result it did not compute: `unresolved` is a statement about the held evidence.

The first release defines no way for a producer to tell a streaming consumer which slot it allocated; that is tool-owned. Run ids are unique with high probability, not by enforcement (`write/retain.rs`); two heads with one `run` and different `tool` or first `t` are a conflict, and every reference into that run resolves `conflicting`.

## Message by message

Every change is a draft edit in place under `Unreleased`, since no `parley-vous.*` schema is released (verified again on 2026-12-07; see the [reconciliation report](0001-reconciliation.md#release-status)).

### `parley-vous.lens`

| Member | Form | Class | Notes |
| --- | --- | --- | --- |
| `evidence.identity` | Required string | Closed: `identified`, `unidentified`, `withheld` | `id` required exactly when `identified`; `@parley_vous_when` can state this. `identified` names the reader's manifest, not the evidence: equal ids do not show that two unreadable files were the same file. Two decisions are kept apart (round 3, R1; round 2 said "fixed by the policy, never by what was found", which let a policy decide that an identity had been computed). The policy has two modes for identity and no third (third review, adversarial 3). Under a policy that *discloses* identity, the value is a fact about what the reader did: `identified` when it established a valid manifest identity, `unidentified` when it did not. Under a policy that *withholds* identity, the value is `withheld` always, whether or not a manifest was built or could be, so the value shows nothing about either. A policy that would show the status and hide the id is not a mode: under it an established identity has no truthful value, so it is a withholding policy. Every sentence below that says a reader writes `unidentified` means under a disclosing policy (OG-60) |
| `evidence.id` | `Commitment` | n/a | `over` is `evidence-set/1` |
| `evidence.stable` | Required string | Closed: `stable`, `unstable`, `unknown` | `stable` and `unstable` need a named snapshot mechanism. A reader with no such mechanism writes `unknown`. The first release defines none, so every first-release reader writes `unknown`. The rule is tied to the mechanism and not to the release, so that a later mechanism that writes `stable` under this lens version breaks no promise made here (third review, Codex 14) |
| `evidence.sources[]` | Required list of `{key, kind, location}` | Reserved-open: `kind` is `receipts` or `history`; `location` is `repository`, `state` or `configured` | Logical tokens, never paths; `key` as in the manifest (Table 8). An unknown token is read as "a source this reader cannot describe" |
| `coverage.scope` | Required string | Reserved-open. Known: `window`, `records` | `window` means the authorized sources, cut by the lens's window on its axis. Stated before loading, never derived from what loaded. A reader that does not know the value treats `coverage` as `unknown` throughout |
| `coverage.basis` | Required string | Reserved-open. Known: `listing` | What the inventory rests on. `listing`: the sources were enumerated once, at acquisition. A listing shows what was there when it ran. It is not a witness that nothing else existed, so every posture below is relative to it. A reader that does not know the value treats `inventory` as `unknown` |
| `coverage.inventory` | Required string | Closed: `established`, `unknown` | `established` means every authorized source was enumerated without an enumeration error. It is relative to `coverage.basis`, the named acquisition basis, and says nothing beyond it: under `listing` it does not say that nothing else existed (round 3, R1) |
| `coverage.examined` | Required string | Closed: `whole`, `partial`, `unknown` | Decided by Table 3a and nothing else. It says whether each unit in scope was obtained and could be read as a record. A unit that was not obtained, or was obtained and is unusable as a record (invalid, or copies in conflict), is a known gap. A record that was obtained and read, and that the reader could not fully validate, is not a gap here: that is `validation`, below, which keeps acquisition apart from interpretation. `unknown` when the inventory is, or when a loss of unknown kind leaves examination unestablished: `partial` would claim a known gap. **Ruled (U4, B+)**: `whole` is relative to `coverage.scope` and `coverage.basis`, and is reachable while `stable` is `unknown`. It never says the listing captured a complete or stable history |
| `validation.unvalidated` | Required integer, 0 or more | n/a | Approved (round 3.5, 1), with its unit defined. It counts distinct record occurrences, each `(run, seq)` once however many copies of it are held, among the records in scope, other than those of a withheld run (Table 3d, row 4), that carry a protocol id (`parley-vous.*`), were obtained and read, and were left partial under spec §4.5: no schema for the `(id, version)`, or a constraint left undecided (`record.unknown_pair`, `record.number_undecided`). A record that is invalid, or whose place in the window is not established, is a loss entry (Table 3) and is not counted here; a tool-owned record is not counted, since it is never a source of protocol claims (Table 1a). Always exact, because it counts what the reader did. A lens is written only by a read that validates: a read with validation switched off writes no lens (today's API can switch it off, `read/query.ts`). `0` says no counted record was left unvalidated. It does not say the evidence conforms to the protocol. Where a member of the answer depends on a counted record, that member says so itself (`unread` and `not_interpreted` in Table 3b, `binding_not_interpreted` in Table 1b); a view that would be computed from the members of a counted record does not interpret them (Table 1a) |
| `authority` | Required `Authority` | See above | The effective context the host applied. `narrowing` is meaningful here only, never on the query |
| `window.axis` | Required string | Reserved-open. Known: `writer_t` | `from` and `to` become required exactly when the axis is `writer_t` (`@parley_vous_when`), so a later axis can carry members of its own. A consumer that does not know the axis interprets nothing else in the window |
| `asker.on_behalf_of` | Optional string | n/a | An asserted, unauthenticated principal, and described as that. Grants nothing, and is never copied into `authority` |
| `loss.bound` | Required string | Closed: `none_in_scope`, `count_only`, `unknown` | Replaces `none`, `count-only` |
| `loss.by[]` | Required list, may be empty | See below | Empty is a claim, not a default |
| `loss.excluded`, `loss.folded` | Kept, as today: `excluded` required, `folded` optional and at most `excluded` | n/a | Redefined as exact counts over records the reader loaded and examined: `excluded` is how many of them, other than those of a withheld run (Table 3d, row 4), the answer does not name (the budget's cut and the fold's), `folded` how many of those the fold left out. Both are always exact, because they count what the reader itself did. Neither speaks for a record the reader did not load; that is `loss.by` |
| `runs[].outcome`, `runs[].reason` | Removed | n/a | Replaced by the two members below (B2, ruled). Draft edit in place: no `parley-vous.lens` is released |
| `runs[].reported` | Required `ReportedOutcome` | See below | The producer's testimony, transcribed |
| `runs[].assessment` | Required `OutcomeAssessment` | See below | The reader's conclusion under the outcome rule of this lens version |

_Table 2. The lens._

A loss entry:

```graphql
type LossEntry @parley_vous_open
  @parley_vous_when(path: ["quantity"], equals: "exact", guarded: true, require: ["count"]) {
  "Reserved-open. Known: budget, folded, filtered, unavailable, invalid, conflicting, redacted, not_permitted, not_retained, unknown. A reader that does not know the value reads the entry as kind unknown."
  kind: String! @parley_vous_minLength(value: 1)
  "What is counted. Reserved-open. Known: record, line, run, receipt, sidecar, segment. Counts in different units are never added, and a count in a unit the reader does not know is compared with nothing."
  unit: String! @parley_vous_minLength(value: 1)
  "Reserved-open. Known: exact (count is the number), unknown (the number is not established, and count is absent). A later contract may add a bounded quantity (RFC C3). A reader that does not know the value reads it as unknown and ignores count. count is required with exact; it is forbidden with unknown and on a not_permitted entry, as reader checks, and is left open under a later quantity, which may carry one."
  quantity: String! @parley_vous_minLength(value: 1)
  "At least 1: a counted entry states that something was affected, and an entry with nothing to count is not written. The fixed marker of Table 3a-iv's fourth case carries no count and asserts no affected unit."
  count: Int @parley_vous_optional @parley_vous_minimum(value: 1) @parley_vous_maximum(value: 9007199254740991)
}
```

The existing rule on the lens, `bound: none` sets `excluded: 0` and `folded: 0`, becomes: `bound: none_in_scope` sets `excluded: 0`, `folded: 0` and an empty `by`. The rule that `none_in_scope` also needs `coverage.examined: whole` crosses two members. Round 1 said `@parley_vous_when` cannot state it. Codex (round 2, finding 6) points out that the checked-in lens schema already lowers a guard at the lens root with a nested `set` (`schemas/parley-vous.lens.schema.json`, the `bound: none` rule); a root guard on `loss.bound` with a nested requirement on `coverage` was not tried. Until it is, the rule is named as a reader check with a negative fixture, and T4 tries the directive first.

How the reader's existing defect codes (`packages/parley-vous/src/read/load.ts`, `DefectCode`) reach the ledger:

| Defect today | Where it goes today | Proposed entry |
| --- | --- | --- |
| `receipt.unreadable`, `history.unreadable` | `load.defects` only. The lens says nothing | `unavailable`, unit `receipt` or `segment`, exact count |
| `sidecar.missing`, `sidecar.unreadable` | `load.defects` | `unavailable`, unit `sidecar` |
| `sidecar.digest_mismatch`, `sidecar.bytes_mismatch`, `sidecar.escapes_bundle`, `sidecar.unparseable`, `sidecar.wrong_record` | `load.defects` | `invalid`, unit `sidecar` |
| `line.number_unrepresentable`, `line.beyond_reader_limit` | A warning on the reader's own run ("the lens has no field for it", `query.ts`) | `unavailable`, unit `line`: the line may be valid; this reader could not use it (Codex round 2, 14). The warning stays |
| `line.quarantined`, `line.blank`, `line.no_envelope`, `line.unterminated`, `record.invalid` | `load.defects` | `invalid`, unit `line` or `record` |
| A record with no usable `t` | Counted in the API's `undated`; outside every window; not on the lens | `invalid`, unit `record`: its membership of the window is not established |
| `copies.disagree`, `copies.projected_disagree` | `load.defects` | `conflicting`, unit `record`. No copy is preferred or called invalid (adversarial round 2, 4; C7: no winner) |
| A receipt bundle found under retention's quarantine names (an interrupted pass left it) whose coordinates do not place it outside the scope | Recovered or reported by the next retention pass; not on the lens | `unavailable`, unit `receipt`: C2's "possibly relevant quarantine". Added by the third review (Codex 3); `line.quarantined` above is a different thing, one line set aside |
| `record.unknown_pair`, `record.number_undecided` | `load.defects`; reported as partial | No loss entry: the record was obtained and read as a record, which is all `coverage` speaks of. Validation is its own dimension (C10), and round 3 (R1) gives it a member so the limitation is not dropped: the record is counted in `validation.unvalidated` (unless it is of a withheld run: Table 3d, row 4), and where the answer depends on it the member that depends says so (Tables 1b and 3b). This is the one row with no loss entry. OG-06 gives the expected lens for each row of this table, this one included: here no entry, and the count |

_Table 3. Each load defect and its disposition. A source that could not be enumerated at all (in Rust today, `receipt.location_unreadable`) gets no entry: its whole disposition is `coverage.inventory: unknown`, which makes `examined` and `loss.bound` `unknown` by the tables below, and an entry would add a count of nothing (re-review, Codex L1). An operating-system refusal to open a file is `unavailable`. A unit outside the authorized scope is never a loss entry (see `not_permitted` below)._

How `coverage` and `loss.bound` follow from the rest. Round 3 (R1) rewrote this as two rules, each total, because the round 2 table had no row for an entry of kind `unknown` with an exact count, and one table could not keep three independent facts apart: how many units are affected (`quantity`), why (`kind`), and whether they were examined.

Every entry falls in exactly one group, by its kind as this reader reads it:

| Group | Kinds | What the kind says about examination |
| --- | --- | --- |
| Not examined | `unavailable`, `invalid`, `conflicting`, `not_retained`, `not_permitted` | A unit in scope was not obtained, or was obtained and could not be used as a record, or was not opened because the policy forbids it: a known gap |
| Examined, answer coarser | `budget`, `folded`, `filtered`, `redacted` | The unit was examined; the answer names less than was examined |
| Not classified | `unknown`, and any kind this reader does not know (read as `unknown`) | Whether a unit was examined is not established |

_Table 3a-i. The three groups. A kind added later joins a group by its own contract; until a reader knows it, it is not classified._

`coverage.inventory` is `unknown` when an authorized source could not be enumerated, and `established` otherwise. Then, the first row that applies in each table:

| Condition | `coverage.examined` |
| --- | --- |
| `inventory` is `unknown` | `unknown` |
| Any entry in the group *not examined* | `partial` |
| Any entry *not classified* | `unknown` |
| Otherwise (no entry, or only entries *examined, answer coarser*) | `whole` |

_Table 3a-ii. `coverage.examined`. A known gap is stated as one even when another entry is unclassified: `partial` is then true, and the unclassified entry is still in `by`._

| Condition | `loss.bound` |
| --- | --- |
| `inventory` is `unknown` | `unknown` |
| Any entry whose `quantity` is not `exact` (`unknown`, or a value this reader does not know) | `unknown` |
| `by` is non-empty | `count_only` |
| `by` is empty | `none_in_scope` |

_Table 3a-iii. `loss.bound`. An entry's `unit` enters neither rule: a count in a unit the reader does not know is still exact, and is compared with nothing._

The two results are independent, so every combination a lens can state is one of these. `examined: unknown` with `loss.bound: count_only` is the combination round 2 lacked: a loss of unknown kind with an exact count, where the extent is known and the examination is not. `whole` with `count_only` means every unit in scope was examined and the answer still names fewer than it examined. `none_in_scope` is reached only with an empty `by`, an established inventory and `examined: whole`, and it is a statement within `coverage.scope` on `coverage.basis` and nowhere else.

These three tables are what the producer of a lens applies, and they are the only rule for it. A consumer checking or using a lens applies them too, with the differences below, each of which keeps Table 1d: the consumer reads less, and does not call the line invalid or rewrite it.

| The consumer does not know | It reads, for its own conclusions |
| --- | --- |
| An entry's `kind` | The entry as *not classified* (Table 3a-i) |
| An entry's `quantity` | `loss.bound` as `unknown`, and ignores `count` |
| An entry's `unit` | Nothing changes: the count is exact, and is compared with nothing |
| `coverage.scope` | `inventory`, `examined` and `loss.bound` each as `unknown` |
| `coverage.basis` | `inventory`, `examined` and `loss.bound` each as `unknown` |
| `window.axis` | `examined` and `loss.bound` as `unknown`: it cannot say what the scope was |

_Table 3a-v. A consumer's fallbacks. A line may state `whole` where the consumer reads `unknown`: the producer knew a kind the consumer does not. OG-58's expected values are given for a producer and for a consumer separately._

**Fixtures (round 3, R1).** T4 carries a decision-table corpus built by hand from these tables and not from either implementation: one fixture for each combination of inventory (2), a *not examined* entry present or not, a *not classified* entry present or not, an *examined, answer coarser* entry present or not, and an inexact quantity present or not (the combinations with no entry and an inexact quantity do not exist), each with the three values a producer writes; one for each row of Table 3a-iv; one for each drill-down outcome under scope `records`; and one for each row of Table 3a-v, with the values a consumer reads (OG-58).

**Ruled (U4, B+): `whole` is listing-relative.** The Editor's edition said, in C2, that an unestablished snapshot prevents a whole-scope claim. Every first-release lens states `stable: unknown`, so as written no first-release lens could say `whole`. The owner amended the sentence (round 3): "An unestablished snapshot prevents a snapshot-relative completeness claim. Listing-relative completeness MAY be established independently, provided the listing basis and snapshot limitation accompany the claim." So this combination is legitimate, and is what a clean first-release read states:

```json illustrative
{"evidence": {"stable": "unknown"},
 "coverage": {"scope": "window", "basis": "listing", "inventory": "established", "examined": "whole"}}
```

It establishes that the authorized sources were enumerated and that every enumerated unit in scope was examined. It does not establish an atomic snapshot, or that the listing held the whole history. Two obligations follow, each with a case (OG-61):

- **The claim travels with its coordinates.** `whole` and `none_in_scope` say nothing without what they are about. A component that carries, projects or summarizes `coverage.examined` or `loss.bound` carries with it, or by a reference to a lens record delivered in the same delivery as the claim (a reference to a record the recipient may not hold is not carriage; re-review, adversarial B1): `coverage.scope` and `coverage.basis`; `evidence.stable` and `evidence.sources`; the window (`axis`, `from`, `to`), or for scope `records` the ids asked for; `authority`; and `validation.unvalidated` when it is not `0`. The names of the scope alone are not enough: `scope: window` without the window's bounds does not say what was whole (third review, Codex 4, adversarial 10). A component that cannot carry or disclose all of them drops the claim, and so does one that does not know the scope, the basis or the window's axis.
- **The human renderer says all of it.** A rendering of `whole` under `listing` with `stable: unknown` says that every enumerated record was examined and that a stable snapshot was not established; where `validation.unvalidated` is not `0` it says how many records were not validated. It never says that the complete history was examined, and never shows `none_in_scope` as "nothing lost" without its scope and basis.

**`not_permitted` (adversarial round 2, 2; rounds 3 and 3.5, 7; third review, adversarial 4).** Round 1 had the entry present in every answer under a policy that can narrow, which said what `authority.narrowing: possible` now says and put units outside the scope into the ledger of a scope defined as the authorized sources. The boundary the owner fixed (round 3.5) has four cases:

| Situation | What is written |
| --- | --- |
| The policy may make the authorized scope smaller than the scope asked for | `authority.narrowing: possible`, and nothing in the ledger |
| A unit outside the authorized scope | Nothing. It is never a loss entry |
| It is established, and the policy lets it be stated, that the examination of a unit in the authorized scope was blocked by the policy (the reader may see that a sidecar is there and may not open it) | An entry of kind `not_permitted`, `quantity: unknown` and no count. It is in the group *not examined*: the answer states `examined: partial`, where the inventory is established |
| The policy forbids a class of operation, and whether any unit in scope was affected may not be stated | An entry of kind `unknown`, `quantity: unknown`, with the `unit` the policy names for the class it forbids (one value, the same in every answer under that policy), written as a function of the query and the policy alone, whether or not any unit was affected. The answer's `examined` is what Table 3a-ii gives with this entry in the ledger |
| The policy forbids a class of operation, whether a unit was affected may be stated, and it could not be established (the listing that would show it failed) | The entry Table 3 gives that failure. It varies with the store, as any defect does, and with nothing the policy forbids |
| The policy forbids a class of operation, and it is established and may be stated that no unit in scope was affected | Nothing |

_Table 3a-iv. Policy and the ledger. The owner's four cases (round 3.5, 7) are rows 1 to 4; rows 5 and 6 separate what row 4 first joined (re-review, adversarial E6)._

Round 3 moved `not_permitted` out of the kinds that leave `examined` at `whole`, because a unit the policy forbade opening was never examined; the owner approved that (round 3.5, 7). The fourth row is what the third review added: an entry that must be present whatever the store holds cannot assert a known gap, so it is not `not_permitted`. In no row does the presence, the kind or the content of an entry depend on a fact the policy forbids disclosing, and the noninterference fixture (OG-38, reduced in the first release) includes a policy that forbids an operation over two stores that differ only in whether an affected unit exists.

The `budget` kind means a cut in what the answer **names**, of records that were loaded and examined. A read that runs out of `budget.ms` declines; it does not answer in part.

Whether a defect is material is not left to the reader's judgment: every defect of Table 3 on a unit in scope gets its entry. Two exclusions are allowed, and no other. The first is by coordinates that can be read without the defective content and that place the unit outside the scope, and the exclusion is recorded. The second is a unit of a withheld run, which Table 3d (row 3) defines and disposes of. An unreadable receipt has no readable `t`, so the first exclusion never removes it from a `writer_t` window.

On a drill-down the window "selects nothing" (the `records` member of `parley-vous.query`). There the scope is the records asked for by `(run, seq)`, `coverage.scope` is `records` (a second known value), and `window.axis` is still stated because the window is still recorded. Each id asked for is a unit in scope, and the drill-down's own outcomes reach the ledger as every other defect does (third review, adversarial 5; `read/open.ts`): `over_budget`, a record the budget stopped the reader from opening, is `unavailable`, unit `record`, and not `budget`, which is for records that were examined; `sidecar_unavailable` is `unavailable`, unit `sidecar`; `run_not_found` and `seq_not_found` are `unavailable`, unit `record` (other than an id of a withheld run: Table 3d, row 3): the record asked for was not obtained, and whether it exists is not established. So `whole` under `records` says every id asked for was opened, and an id that was not found never leaves the lens reading `whole` or `none_in_scope`.

**Ruled (B2): testimony and assessment are two members.** Today one value, `outcome`, is the reader's reading of several records: it calls a run failed on an `error`, a `startup.failed` or a non-zero `end`, and lets that win over an `end` of `0` (`read/rank.ts`, `runOutcomes`). It becomes two. Round 2 review changed both shapes (adversarial 3, 4; Codex 4, 5): the first transcribes what the reader holds and classifies nothing, and a conflict names no winner.

**Which records count, and the four states a record can be in (third review: Codex 5, adversarial 6, 7; round 3.5, 2).** Only records carrying a protocol id bear on the outcome: `parley-vous.end` and `parley-vous.startup.failed` (the terminal ids), `parley-vous.error`, and `parley-vous.warning`. A tool's own record named `end` or `error` counts for nothing. Today the TypeScript ranking tests the event token alone (`read/rank.ts:174`) and the Rust identity rule falls back to the token when the id is absent (`read/identity.rs`); both are defects T8c fixes, with a fixture for each. A record of the run carrying one of those ids is in exactly one state:

| State | When | What it supports |
| --- | --- | --- |
| Usable | The reader has a schema for its version, it is valid under it, and its held copies agree | Its content, transcribed or applied |
| Recognized, unusable | The reader has a schema for its version, its held copies agree, and the record fails it (an `end` whose `status` is not an integer 0 to 255 other than 3, or any other member) | That a record of that id is at that `seq`. Nothing of its content |
| Not interpreted | The reader has no schema for its version, or a constraint was left undecided (§4.5 partial), or its held copies disagree | That a record carrying that id is at that `seq`. Nothing of its content |
| Absent | No held record of the run carries the id | Nothing. It is a statement about the window |

_Table 3b-i. The states, decided in this order: copies of one `(run, seq)` that disagree make the occurrence not interpreted, whatever each copy is; only then is a record with agreeing copies usable or unusable (re-review, Codex O1). No state stands in for another: an unsupported version is never read as an invalid status, and neither is read as absence._

```graphql
"What the run's terminal records in the window are, transcribed. The reader classifies nothing here."
type ReportedOutcome @parley_vous_open {
  "Closed; decided by Table 3b-ii. A new terminal kind is a change to the specification and a major version of the lens."
  terminal: String! @parley_vous_enum(values: ["conflicting", "end_unusable", "end", "startup_failed", "not_interpreted", "none_in_window"])
  "The end's status, transcribed, when terminal is end: an integer 0 to 255 other than 3 (a reader check; 3 is never an end's status, spec §3.4)."
  code: Int @parley_vous_optional @parley_vous_minimum(value: 0) @parley_vous_maximum(value: 255)
  "Present exactly when terminal is conflicting: every distinct status among the usable ends in conflict, ascending. It may be empty: two startup.failed records, or unusable ends, conflict with no usable status between them. No copy is preferred."
  codes: [Int!] @parley_vous_optional
  "The one terminal record transcribed, when terminal is end, end_unusable or startup_failed. Absent otherwise."
  source: RecordRef @parley_vous_optional
  "Every record of the run in the window that carries a terminal id and is not interpreted, whatever terminal says. Absent when there is none. This is how an interpretation limit survives beside a conflict or a usable end."
  unread: [RecordRef!] @parley_vous_optional @parley_vous_minItems(value: 1)
}

"What the outcome rule of this lens version establishes from the run's protocol records in the window."
type OutcomeAssessment @parley_vous_open
  @parley_vous_when(path: ["status"], equals: "not_established", guarded: true, require: ["reason"], forbidOtherwise: true) {
  "Closed; a further verdict is a major version. succeeded, failed: the rule was applied and yields it. not_established: the rule was applied and the reader writes neither, for the reason given. not_assessed: the reader did not apply the rule, and claims nothing about the records."
  status: String! @parley_vous_enum(values: ["succeeded", "failed", "not_established", "not_assessed"])
  "Present exactly when status is not_established. Reserved-open. Known: records_conflict, terminal_unusable, records_not_interpreted, tool_defined_status, no_terminal_in_window, support_withheld. An unknown reason is read as not_established with no further claim."
  reason: String @parley_vous_optional @parley_vous_minLength(value: 1)
  "Sufficient witnesses for this assessment, beyond reported.source and reported.unread: the records Table 3b-iii names for the row applied, less any the policy forbids disclosing, and no others. It is not an exhaustive list of related records. Absent when the row names none, or when every record it names may not be disclosed."
  support: [RecordRef!] @parley_vous_optional @parley_vous_minItems(value: 1)
}
```

**Ruled (rounds 3 and 3.5): `not_assessed` is a status, not a reason.** `not_established` says the reader applied the rule and the rule yields neither `succeeded` nor `failed`, or yields one that cannot be written because its witness may not be disclosed (`support_withheld`), which needs a true reason. `not_assessed` says the reader did not apply the rule. One describes what the observer did; the other the result of doing it. A reader that writes `not_assessed` writes no `reason` and no `support`; `reported` is transcribed either way.

**`reported` is decided first, from the terminal records alone.** The first row that applies:

| The window holds, for the run | `terminal` | With |
| --- | --- | --- |
| Recognized terminal records (usable or unusable) at two or more `seq`s | `conflicting` | `codes` |
| Exactly one recognized terminal record, unusable | `end_unusable` | `source` |
| Exactly one recognized terminal record, a usable `end` | `end` | `code`, `source` |
| Exactly one recognized terminal record, a usable `startup.failed` | `startup_failed` | `source` |
| No recognized terminal record, and at least one terminal-id record not interpreted | `not_interpreted` | `unread` |
| No record carrying a terminal id | `none_in_window` | Nothing |

_Table 3b-ii. The reported terminal. `unread` accompanies any row whenever a terminal-id record is not interpreted, so a conflict stays a conflict and a usable `end` stays transcribed beside it. Copies of one record that disagree make that record not interpreted (Table 3b-i); the conflict row is for records at different `seq`s. `end_unusable` covers an unusable `startup.failed` too; the name is kept from round 2._

**The assessment is decided second.** It rests on the specification's own words: §3.4 gives `0` to a command that "completed and succeeded", `2` to one that "failed and reported a structured error", `4` to a failure of protocol output, receipt writing or finalisation; it says any other status is "Tool-owned and documented by the tool", and that a recovered condition "so that the command still succeeded, is a warning (§6), not a terminal error". Below, *an error* means a usable `parley-vous.error` of the run, and *an unread error* one that is recognized and unusable, or not interpreted. A `warning` changes no row. The first row that applies:

| # | `reported.terminal`, and the errors held | `assessment` | `support` | Today |
| --- | --- | --- | --- | --- |
| 1 | `conflicting` | `not_established`, `records_conflict` | The terminal records in conflict | First copy read wins |
| 2 | `end_unusable` | `not_established`, `terminal_unusable` | None (`source`) | `undetermined` |
| 3 | Any terminal, with `unread` present | `not_established`, `records_not_interpreted`: a terminal record the reader could not read can change any row below | None (`unread`) | Not counted |
| 4 | `end` of `0`, and an error | `not_established`, `records_conflict` | One error, the lowest `seq` | `failed` |
| 5 | `end` of `0`, no error, and an unread error | `not_established`, `records_not_interpreted` | The unread errors | `succeeded` |
| 6 | `end` of `0` | `succeeded` | None | `succeeded` |
| 7 | `end` of `2` or `4` | `failed`. An error, read or unread, cannot change this row: §3.4 pairs the status with an error | None | `failed` |
| 8 | `end` with a tool-owned status (`1`, or `5` to `255`), and an error | `not_established`, `records_conflict`: §3.4 gives a run that reported a structured error `2` (or `4`) | One error, the lowest `seq` | `failed` |
| 8a | `end` with a tool-owned status, no usable error, and an unread error | `not_established`, `records_not_interpreted`: reading that error would make this row 8 | The unread errors | `failed` |
| 9 | `end` with a tool-owned status, and no error, read or unread | `not_established`, `tool_defined_status`. The protocol defines no meaning for it, and a tool may use `1` for a result such as "differences found" | None | `failed` |
| 10 | `startup_failed` | `failed` | None | `failed` |
| 11 | `none_in_window`, and an error | **Ruled (U3, A+)**: `failed` | One error, the lowest `seq`: sufficient, not exhaustive. An unread error beside it changes nothing | `failed` |
| 12 | `none_in_window`, no error, and an unread error | `not_established`, `records_not_interpreted` | The unread errors | Not counted |
| 13 | `none_in_window`, nothing else | `not_established`, `no_terminal_in_window` | None | `undetermined` |

_Table 3b-iii. The assessment. Every combination of Table 3b-ii's six values with error, unread error or neither meets exactly one row. A reader that does not apply the rule writes `not_assessed` and no row. An unread record changes the assessment only where reading it could change the row (rows 3, 5, 8a and 12): a failed run does not stop being failed because the reader lacks a schema for its error (row 7)._

`support` holds sufficient evidence for the assessment named, and nothing that is merely related (round 3.5, 4). One usable error is sufficient for rows 4, 8 and 11. A conflict needs each conflicting claim: row 1 names every terminal record in conflict, and rows 4 and 8 name the error, with the `end` already in `source`. A reference in `support`, `source` or `unread` is disclosed under the effective policy like any other. Where the policy forbids disclosing a witness the row needs, the assessment is not written as established: it is `not_established` with `support_withheld`, which is C10's weakening applied here. It replaces only a `succeeded` or `failed`: a row that already gives `not_established` keeps its own reason, and the witness that may not be disclosed is left out of `support` (re-review, adversarial E5). A `support_withheld` shows that a witness exists whose reference is forbidden; that much is disclosed, and no policy document says otherwise. That weakening is for `support` alone.

**Ruled (V2, A+): a withheld run.** `reported.source` and `reported.unread` are required by Table 3b-ii, so where the policy forbids disclosing one of them the reader cannot write a lawful `reported`, and C10's other arm applies: the run's entry is withheld (re-review, Codex O2). An entry is never written with the reference left out, and no optional or withheld-reference state is added to `ReportedOutcome`. A withheld entry would show through the rest of the lens unless the same boundary held there, so the whole rule is one table. It is the only statement of the rule: every other mention of V2 in these documents refers to it, by row where it helps.

| # | Subject | Rule |
| --- | --- | --- |
| 1 | Which runs are withheld | Those of the class the effective policy and the permitted query context name. The decision is never made on finding a record, and does not depend on whether the run has a terminal record, or is held at all: two histories that differ only in whether that evidence exists give the same answer |
| 2 | `runs[]` | No entry for any withheld run |
| 3 | A unit of a withheld run: any record, line, receipt or sidecar that coordinates readable without its content (the run id in a file name, or an id asked for) attribute to the run | No loss entry of its own, on a window read or when asked for by id, held or missing alike. Its only disposition is the marker of row 6 |
| 4 | `validation.unvalidated`, `loss.excluded`, `loss.folded`, and the budget's cut | The units of row 3 are not counted in any of the three, and do not enter the cut |
| 5 | `evidence.identity` | A policy that withholds any run's entry is a withholding policy for identity: `withheld` in every answer under it, whatever is held |
| 6 | That runs are withheld | Stated by the one existing means. The policy is a class of Table 3a-iv row 4, so the ledger carries that row's fixed marker with unit `run`, in every answer under the policy, and `coverage.examined` and `loss.bound` are what Tables 3a-ii and 3a-iii give with that marker in the ledger |
| 7 | Anything derived from the runs (a count, a fold, a ranking, a coverage or loss statement) | Made under the same authority and the Law: it does not count or rank what was withheld, and does not present what remains as all there is. A run with no entry is not thereby a run that did not occur, and no component reads it so |

_Table 3d. A run withheld under V2. Rows 3 and 4 came from the closure reviews (Codex 2 and 5; adversarial B1 to B3) and row 6 from adversarial B4. By row 6 and Tables 3a-ii and 3a-iii, no answer under such a policy reads `whole`, and none reads `none_in_scope`: that is a consequence of the three tables, not a rule of its own._

The mixed cases round 3.5 requires, each a fixture of OG-59: an unsupported terminal alone (`not_interpreted`; row 3); a recognized terminal with an invalid status (`end_unusable`; row 2); two recognized terminals in conflict (`conflicting`; row 1); that conflict with an unsupported terminal beside it (`conflicting` with `unread`; row 1, and the limitation is in `unread`); a usable `end` of `0` with an unsupported error (`end`, `0`; row 5); a usable `end` of `2` with an unsupported error (`end`, `2`; row 7); a usable `end` of `1` with an unsupported error and no usable one (`end`, `1`; row 8a), and the same with a usable error beside it (row 8); a usable `end` of `1` with no error at all (row 9); a usable error with an unsupported error and no terminal (row 11); an `end` invalid in a member other than `status` (`end_unusable`); two `startup.failed` records (`conflicting`, `codes` empty); an error whose copies disagree and no terminal (row 12).

**Ruled (U3, A+): what row 11 establishes.** `reported.terminal: none_in_window` and `assessment.status: failed` stand together and do not contradict each other. The error record is the positive evidence for the assessment, and `support` carries its reference; the missing `end` is evidence of nothing but itself.

| Claim | Established by this row? |
| --- | --- |
| The producer emitted a protocol `error` | Yes: the record named in `support` |
| The protocol's failure rule applies (§3.4, §6: an unrecovered condition is an error) | Yes |
| The producer emitted a terminal record | No |
| The process terminated | No |
| The intended effects did not occur | No |

_Table 3c. The claims of row 11._

The owner approved this text for spec §3.3 (round 3.5, 8, and the closure rulings), to be applied with the gated specification revision and not as an isolated edit. The first sentence replaces the specification's statement that a capture with no `end` tells the reader that the run "did not finalise, and nothing more", which Codex showed to be an unsupported inference: a capture can be incomplete when the run completed.

> A capture that does not contain an `end` record does not, by that absence alone, establish whether the run finalized.
>
> An admitted protocol `error` record (§6) in such a capture is evidence in its own right that the run reported an unrecovered failure. It is not evidence that the process terminated, or of which effects occurred.

The reported outcome is never rewritten to match the assessment, and the assessment never reaches back into `reported`. The fold compares `reported.terminal`, `reported.code`, `reported.codes`, `assessment.status` and `assessment.reason`, never `source`, `unread` or `support`, so two runs with equal testimony still fold. Ranking uses `assessment.status` under the change views only, as the outcome is used today; no other view uses either member.

Spec §3.3 also says a reader holding both a delivered `end` and a different actual exit status of the process must report the disagreement. The lens reads records and never holds an exit status, so that obligation lives with the component that captured the process: the doctor on a captured run (T9), not the lens.

### `parley-vous.query`

`authority` (required), `window.axis` (required), `asker.on_behalf_of` (optional, recorded as asserted). Round 2 review (adversarial 10, Codex 12) separates the requested context from the effective one:

```graphql
"The context the caller asked for, on parley-vous.query. Never a statement of what was applied."
type RequestedAuthority @parley_vous_open
  @parley_vous_when(path: ["source"], equals: "named", guarded: true, require: ["policy"], forbidOtherwise: true) {
  "Reserved-open. Known: named (the caller named a policy), none (the caller named none, and the read is refused). There is no defaulted value: nothing applies a policy the caller did not select (round 3, U2). Reserved-open so that a later way of selecting, such as a user-owned configured selection, is a minor version; a reader that does not know the value concludes nothing about how the policy was selected."
  source: String! @parley_vous_minLength(value: 1)
  policy: PolicyRef @parley_vous_optional
}
```

The lens's `authority` (Table 2) is the effective context: the policy the host applied, with its `disclosure` and `narrowing`. `narrowing` and `disclosure` are never on the query, where the requester cannot know them. `window.axis` keeps today's `QueryWindow` meaning under the name `writer_t`: POSIX milliseconds, both ends inclusive, `0` the start of history, `to` at least `from`, records with no usable `t` outside every window (and in `loss.by`, Table 3), and a run belongs to the window by its records, so a run may be partly in it (Codex 17).

**Ruled (U2, C): every read selects its policy explicitly.** This supersedes the default-policy part of B7(iii). Round 2 let the command apply `local-user` when the caller named none, in a "trusted local context". The owner ruled that no component can infer such a context from the fact that a command was launched: an agent or a service can launch it, a subprocess inherits its environment, and a local read can be relayed. So:

- Neither the command nor the library has a default policy. A read that names none is refused, with a typed refusal, before any source is listed, opened or probed (OG-51). Where the reading run records its query, the record says `source: none`. No lens is written.
- The three refusals are approved as written (round 3.5, 5): `authority.policy_required` (no policy was explicitly selected), `authority.policy_unsupported` (the reader does not implement the selected policy, or the version of it named), `authority.policy_not_applicable` (the host cannot establish that the selected policy applies). They are checked in that order, and the first that holds is the one given. Each is decided before any evidence is acquired, from the request and the host's configuration alone, so none depends on the existence, the contents or the number of records, and a refusal shows nothing about what the sources hold.
- The ruling requires that the refusal be typed and precede acquisition. It does not choose a carrier, and round 3's "an ordinary protocol `error`" went further than it (third review, Codex 13). The library returns its typed refusal carrying the code, as it returns a refusal today before a run starts. The command reports it through the lifecycle the specification already gives a failure at that point (spec §3.2 before the bootstrap, §6 after it), with the exit status §3.4 gives. T8b fixes which, against the existing code paths.
- Selecting a policy is a selection and nothing more. Naming `local-user` does not authenticate anyone, delegate anything or grant authority; the host must still establish that the policy applies. Operating-system permission to read a file is an upper bound on access and never stands in for the selection.
- **Ruled (V1, A+): what establishes that `local-user` applies.** Source selection is a request, not a grant. Two things are established separately, and the second never stands in for the first:
  - **The authority context, by the host.** The host establishes, independently of the request, that the read is made in the local user's own context. A path supplied by a caller the host does not trust, such as a remote caller of a service that exposes a reader, does not establish it, whatever the path is. `local-user` is not a multi-tenant authorization mechanism and is not described as one.
  - **The sources, by a permitted selection mechanism within that context.** A caller's explicit argument with the read; a configuration the host trusts (trusted by the host, not merely claiming to belong to a user); or an environment variable that such a configuration explicitly enables. The opt-in authorizes that selection mechanism within the configuration's authority, and no wider access. A source named only by an inherited environment variable, with no enabling configuration, is refused.
  - Where either is not established the read is refused with `authority.policy_not_applicable`, before any evidence is acquired. Explicit policy selection stays mandatory.
  - **Ruled (W1, A): the three mechanisms are exhaustive for the first release.** The closure review (adversarial B5) found that the reader's default sources today come from none of them: from the inherited working directory, and from `XDG_STATE_HOME` or the home directory (`write/location.ts`, `read/locate.ts`). Built-in discovery selects sources only where a configuration the host trusts explicitly enables it. There is no implicit working-directory, home-directory or XDG discovery: a `local-user` read with no source argument and no enabling configuration is refused. Without that, an agent that sets the working directory and `XDG_STATE_HOME` would choose the sources, which is the case U2 was ruled on. A caller's explicit selection of a source stays permitted, within the authority context the host established.
  - **A refusal says how to proceed.** The refusal a legitimate local user meets tells them how to configure their sources or select them explicitly. That text is fixed, a function of the refusal's code and of the request and the host configuration alone, as the refusal itself is, so it shows nothing about what any source holds. The configuration's format, the filesystem checks that make it trusted, the command's argument syntax and the wording are T8b's.
- **The boundary.** "Every read" is every released entry point through which an observation lists, opens or probes an evidence source: the query, the drill-down, and also the loaders and the source discovery that the package exports beside them (today `loadReceipts`, `readReceiptFile`, `readHistorySegment`, `readFileLines` and the receipt-location discovery, `read/index.ts`). Each either takes a policy context that has passed the three checks, or is not part of the released surface. T8b inventories the surface and tests each entry point, with every list, open and probe recorded (third review, Codex 13).
- How the caller names the policy on the command line is not ruled; a flag on the read (`--policy local-user`) is the illustration the owner gave. A user-owned configuration that selects a policy for the user's own reads may be specified later, as its own decision; the first release has none.

Requiring authentication of the effective principal is the policy's (D9); round 1's sentence that every policy but `local-user` must authenticate went further than D9 and is withdrawn (Codex 12).

A policy's id and version do not establish equal authority across hosts. No member binds the effective source and policy context in the first release, and the first release claims no reproducibility, so a component comparing two lenses treats their contexts as equal only when both were made by one reader on one host with one configuration, which no member of the lens states. It therefore treats them as not established. An optional member that binds the context may follow as a minor version.

### `parley-vous.cache.hit`

| Member | Form | Notes |
| --- | --- | --- |
| `receipt_id` | Required `Commitment` | `over` is `receipt-bytes/1` |
| `receipt` | Becomes optional | A locator. Absent where the policy withholds it |
| `inv_derivation` | Required string | `cache.hit.inv` is required, so its derivation is too |

_Table 4. `cache.hit`._

No component in the repository emits `cache.hit` today: the writers have no short-circuit, and the reader ships only the eligibility ruling (`Replay` in `read/load.ts`, `read/replay.rs`). So the first release's obligation under F5 is the schema, the identity contract, and the ruling's rename and reasons. "Verify before serving" binds the first component that serves.

**Ruled (B6), as the reviews sharpened it (adversarial 12, Codex 13).** In this version of the message, `receipt_id` asserts identification only: the identity of the bytes that were served. A consumer MUST NOT read it as a statement that anything was verified against an expected commitment. A later version that carries verification adds a member for it (a minor, because a reader that ignores it claims less). The first release ships no receipt index, no other store of expected commitments, no reuse server and no path that emits `cache.hit`; T5 proves this with an inventory of the release surface. The eligibility ruling is an identification and a reading of the receipt's records, and is named so.

### `parley-vous.run.bootstrap` and `parley-vous.receipt.head`

| Member | On | Form | Notes |
| --- | --- | --- | --- |
| `inv_derivation` | Both | Optional string, `<name>/<version>` | Required when `inv` is present. `@parley_vous_when` fires on a value, not on presence, so this is a reader check unless the pinned generator gains a directive for it |
| `triggered_by` | Both | Optional `RecordId` | The record of the explicit request that initiated this run. Ruled (A1) |
| `inputs_complete` | Head | Optional string. Closed: `claimed_complete`, `known_partial`, `unknown` | The run's claim about its read footprint. Absent means unstated, which a reader treats as `unknown` |

_Table 5. Bootstrap and head._

**Ruled (A1): `triggered_by`.** ADR 0006's four relations stay apart: *triggered by* is `triggered_by`, *derived from* is `from`, and *caused by* and *correlated with* stay tool-owned, with no name reserved for them. `triggered_by` names the initiating request, never the process that merely launched this one; a writer that cannot tell omits it. Where the bootstrap line and the head both carry it, they are equal, and a writer never emits two that differ (OG-55). A writer that writes it writes it on both. A reader resolves it by Table 1c.

`inv_derivation` with no `inv` beside it is invalid on that line. Two carriers of one run that differ in `inv` or `inv_derivation` are a conflict, and the run's `inv` is then not established for folding or lookup (Codex 17).

`inv` has five carriers in the SDL: the bootstrap line, the head, `receipt.inputs`, `cache.hit` and a lens's run section. Each gains `inv_derivation` beside it. Within one run every carrier agrees. A lens that drops `inv` to fit a section drops `inv_derivation` with it (`DroppedField` names the pair once). The reader's fold and any lookup key on the pair `(inv_derivation, inv)`, never on `inv` alone (`read/fold.ts`, `read/fold.rs` key on the bare value today). The three writers do not share a derivation today: the core and the TypeScript writer disagree on how numbers are spelled (flyingrobots/parley-vous#293), and the Python writer orders names by code point. Each therefore needs its own name until it runs on the core.

### `InputDescriptor` and `parley-vous.receipt.inputs`

On the descriptor: optional `from: OccurrenceRef` and optional `origin`, mutually exclusive by `@parley_vous_exclusive`, as `sha256` and `error` are. `origin` is reserved-open, not a `const` (Codex 16): known value `external`; a reader that does not know the value draws no conclusion about the origin, and reports it as stated and not interpreted, never as unstated (Table 1d; third review, adversarial 14). On `receipt.inputs`: optional `inv_derivation` (same rule as the head) and optional `complete` (same closed set as `inputs_complete`). Spec §2.2 makes `receipt.inputs` the one finalisation of the run's inputs, so `complete` is stated there once; round 1's "the last statement wins" is withdrawn (Codex 17).

### `parley-vous.receipt.outputs` (new, 1.0.0 draft)

```graphql
type OutputDescriptor @parley_vous_open @parley_vous_exclusive(fields: ["sha256", "state"]) {
  "Names this occurrence. Unique within the run (see A3)."
  slot: String! @parley_vous_minLength(value: 1)
  path: String! @parley_vous_minLength(value: 1)
  "Reserved-open. Known: produce, modify, delete. A reader that does not know the value reads the entry as an effect of unknown kind at that path."
  op: String! @parley_vous_minLength(value: 1)
  "The bytes observed after the effect. Absent on a delete."
  sha256: String @parley_vous_optional @parley_vous_format(name: "parley-vous-sha256")
  bytes: Int64 @parley_vous_optional @parley_vous_minimum(value: 0) @parley_vous_maximum(value: 9007199254740991)
  "Present when no digest is given. Closed. unknown: the effect was attempted and its result is not established. withheld: the content was observed and its digest and size are not disclosed, because a digest of short or guessable bytes confirms a guess."
  state: String @parley_vous_optional @parley_vous_enum(values: ["unknown", "withheld"])
}

type ReceiptOutputs @parley_vous_message(id: "parley-vous.receipt.outputs", version: "1.0.0", title: "parley-vous receipt outputs") @parley_vous_open {
  # envelope as every message
  outputs: [OutputDescriptor!]!
  "The run's claim about its write footprint so far, present only when the run makes one. Closed: claimed_complete, known_partial, unknown. Absent means the run made no claim."
  complete: String @parley_vous_optional @parley_vous_enum(values: ["claimed_complete", "known_partial", "unknown"])
}
```

`complete` speaks for writes and deletes at the paths the run names. It is the producer's statement and never the writer library's own conclusion, and it is optional so that silence and testimony stay apart (Table 1d; ruled 2026-12-10, superseding the ruling of 2026-12-09 that wrote `unknown` for silence). The writer writes `claimed_complete` when its caller claims completeness, `known_partial` when the caller claims partial completeness, and `unknown` when the caller says it does not know; when the caller makes no claim, the writer leaves the member out. It supplies no default and never writes `null` in place of leaving it out. A missing claim never stops the writer recording an output it knows of, on a handled failure as on success: what the run changed and what it claims about the completeness of that report are separate facts. A reader may assess completeness as `unknown` where the member is absent, and reports that as its own reading, never as the producer's. The optional completeness members on the head are left out where unstated, as before. It does not cover what Observer Geometry II calls anchors (things that had to stay as they were), or dependencies on absence, which the message cannot state. So `claimed_complete` is not a footprint authority in that paper's sense and must not be used as one. A run may emit the record more than once; a record's `complete`, where present, speaks for every output stated in that record and the ones before it, and for no output stated after it. A later record without `complete` makes no claim: it neither withdraws an earlier record's claim nor is covered by it, so a reader keeps the earlier testimony at the scope it was given and does not extend it to the outputs first stated later. The run's latest claim is that of the last record that carries one, for the outputs up to that record. A run that emits none has stated nothing about its outputs: a reader may assess that as `unknown`, as its own reading, and never as "no writes". Whether a run with no record and a clean `end` may be read as having an empty footprint: no.

The legal combinations of an entry (Codex 7). Every other combination is invalid, checked by schema where the directives can state it and by a reader check with a fixture where they cannot:

| `op` | `sha256` | `bytes` | `state` | Meaning |
| --- | --- | --- | --- | --- |
| `produce`, `modify` | Present | Optional | Absent | The effect completed; the digest is of the bytes observed after it |
| `produce`, `modify` | Absent | Absent | `withheld` | The effect completed; its content was observed and is not disclosed |
| `produce`, `modify` | Absent | Absent | `unknown` | The effect was attempted; its result is not established |
| `delete` | Absent | Absent | Absent | The path was observed absent after the deletion |
| `delete` | Absent | Absent | `unknown` | The deletion was attempted; whether the path is gone is not established |
| An unknown `op` | Any | Any | Any | An effect of unknown kind at the path |

_Table 5a. Output entries. A slot appears at most once in one record._

### `parley-vous.receipt.retention` (new, 1.0.0 draft)

Round 2 review rewrote the subject, the outcome, disclosure and recovery (Codex 1, 2, 3; adversarial 1, 8, 9, 13).

```graphql
type RetentionSubject @parley_vous_open
  @parley_vous_when(path: ["kind"], equals: "receipt", guarded: true, require: ["run", "tool"])
  @parley_vous_when(path: ["kind"], equals: "segment", guarded: true, require: ["unit"]) {
  "Unique within this intended record."
  slot: String! @parley_vous_minLength(value: 1)
  "Reserved-open. Known: receipt (a bundle: the receipt file and its sidecar directory), segment (a history segment). A reader that does not know the value reads every claim about the subject as unknown."
  kind: String! @parley_vous_minLength(value: 1)
  "For a receipt: the run and tool of its head, which is how retention identifies a run's receipt today (write/retain.rs)."
  run: String @parley_vous_optional @parley_vous_minLength(value: 1)
  tool: String @parley_vous_optional @parley_vous_minLength(value: 1)
  "For a segment: its name within the custody."
  unit: String @parley_vous_optional @parley_vous_minLength(value: 1)
  "A commitment to the bytes of the receipt file, or of the segment: receipt-bytes/1 for a complete receipt, artifact-bytes/1 for an incomplete one or a segment. It identifies that one file. It does not identify a receipt's sidecars, and so does not identify the bundle. Absent when the bytes could not be read before the transition, or when the policy omits it."
  id: Commitment @parley_vous_optional
}

type RetentionPartOutcome @parley_vous_open {
  "Reserved-open. Known: receipt, sidecars (the two parts of a receipt subject), segment. A reader that does not know the value reads the part's outcome as unknown."
  part: String! @parley_vous_minLength(value: 1)
  "Closed: observed_absent, observed_present, unknown."
  outcome: String! @parley_vous_enum(values: ["observed_absent", "observed_present", "unknown"])
}

type RetentionOutcome @parley_vous_open {
  "A slot of the intended record. Each intended slot has exactly one outcome in a settlement."
  slot: String! @parley_vous_minLength(value: 1)
  "Closed: observed_absent, observed_present, unknown. Derived from parts by the lookup rule below, never chosen."
  outcome: String! @parley_vous_enum(values: ["observed_absent", "observed_present", "unknown"])
  "One entry for each part of the subject (Table 5b). Required: a subject's outcome is not stated without the outcomes of its parts."
  parts: [RetentionPartOutcome!]! @parley_vous_minItems(value: 1)
}

type ReceiptRetention @parley_vous_message(id: "parley-vous.receipt.retention", version: "1.0.0", title: "parley-vous receipt retention") @parley_vous_open {
  # envelope as every message
  "Closed. A further phase is a major version."
  phase: String! @parley_vous_enum(values: ["intended", "observed"])
  "intended: a token unique to this pass within the run, the same one the pass's anchor holds (Table 5e). A run may make more than one pass over one custody."
  pass: String @parley_vous_optional @parley_vous_minLength(value: 1)
  "intended: the retention policy's id, version and parameters, as RetentionPolicy: {policy: PolicyRef, parameters: JSONObject}, both required. Absent on observed."
  policy: RetentionPolicy @parley_vous_optional
  "intended: reserved-open. Known: repository-receipts, state-receipts, history. An unknown value: every claim about the subjects is unknown."
  custody: String @parley_vous_optional @parley_vous_minLength(value: 1)
  "intended: the subjects by name, or, under a policy that records counts only, absent with subject_count present."
  subjects: [RetentionSubject!] @parley_vous_optional @parley_vous_minItems(value: 1)
  subject_count: Int @parley_vous_optional @parley_vous_minimum(value: 1) @parley_vous_maximum(value: 9007199254740991)
  "intended: how far this record was persisted before the transition, as the writer's procedure, not an observed fact. Reserved-open. Known: written (Table 5c). An unknown value is read as unknown. Covers the receipt copy."
  persisted: String @parley_vous_optional @parley_vous_minLength(value: 1)
  "observed: the intended record this one settles."
  of: RecordId @parley_vous_optional
  "observed: one per intended slot, or, when the intent recorded counts only, absent with the three counts below."
  outcomes: [RetentionOutcome!] @parley_vous_optional @parley_vous_minItems(value: 1)
  absent_count: Int @parley_vous_optional @parley_vous_minimum(value: 0) @parley_vous_maximum(value: 9007199254740991)
  present_count: Int @parley_vous_optional @parley_vous_minimum(value: 0) @parley_vous_maximum(value: 9007199254740991)
  unknown_count: Int @parley_vous_optional @parley_vous_minimum(value: 0) @parley_vous_maximum(value: 9007199254740991)
}
```

Which members go with which phase, and names against counts, are reader checks with a negative fixture for each forbidden member (Table 5d), because the directives cannot state them (Codex 6: round 1 repeated a directive that is not declared `repeatable`, and `forbidOtherwise` rejects only all the listed members together). The two guards written on `RetentionSubject` above repeat that directive too, and are reader checks until T11 shows a lowering (third review, Codex 12). `RetentionPolicy` is `{policy: PolicyRef, parameters: JSONObject}`.

The Editor's edition has the outcomes `removed` and `failed`. They are replaced by what the remover observed, because the record is the remover's own testimony. `of` is a `RecordId`, so a later run can settle an intention an interrupted run left.

**The lookup, by part (adversarial 9; round 3, U5; third review, Codex 11).** Round 2 matched a subject "with bytes equal to the subject's `id`". The owner found the flaw: a receipt's commitment identifies the receipt file's bytes and nothing else. It does not identify the sidecars, so it cannot decide whether the bundle is gone. A subject is therefore looked for part by part, and the bundle's outcome is derived from its parts.

| Subject kind | Part | Names the custody can hold it under | Commitment |
| --- | --- | --- | --- |
| `receipt` | `receipt` | Its own name; any quarantine name retention gives a receipt of that stem (today `.retention-<token>-<stem>.held`) | The subject's `id`, where recorded |
| `receipt` | `sidecars` | The sidecar directory's own name; any quarantine name retention gives the sidecars of that stem (today `.retention-<token>-<stem>-<owner>.sidecars`) | None. The record identifies the directory by name alone and claims nothing about its contents |
| `segment` | `segment` | Its own name; any quarantine name history retention gives a segment of that name (today `.history-<token>-<segment>.held`) | The subject's `id`, where recorded |

_Table 5b. The parts of a subject. The token in a quarantine name is made during deletion and is in no record, so a part is found by listing the custody directory once for every name of these shapes that carries the subject's stem or segment name. The look is bounded by that one listing. The part names are reserved-open; an outcome for a part the reader does not know is read as `unknown`._

Each part gets one result, the first row that applies over everything the listing shows under the part's names:

| The look finds | Result |
| --- | --- |
| The listing, or a read needed to compare, failed | `unknown` |
| A commitment is recorded and the program cannot check it (an `alg` or an `over` it does not implement), whether or not anything is found; or any file under one of the names whose bytes differ from the recorded commitment | `unknown`. A differing file may be the same receipt, grown by a writer that resumed (the window spec §5.1 accepts), or another file; the look cannot tell, and does not call the part absent. One differing copy decides, whatever the other copies are |
| Nothing under any of the part's names | `observed_absent` |
| Otherwise: a file or directory under one of the names, with no commitment recorded or with bytes equal to it | `observed_present` |

_Table 5b-i. One part's result._

The subject's `outcome` is derived and never chosen: `observed_present` when any part is; `observed_absent` when every part is; `unknown` otherwise. So a bundle whose receipt is gone and whose sidecars remain is `observed_present`, with the receipt part `observed_absent` (or `unknown`, where Table 5b-i's earlier rows apply: an uncheckable commitment or a failed look), and is never reported wholly absent (OG-62). A directory recreated under the sidecar name cannot be told from the original and is reported present.

`observed_absent` says the part was not there when this pass looked. It does not say which operation removed it, or that this pass did.

**Which members go with which record (third review, Codex 12).** A reader checks these, with a negative fixture for each forbidden member:

| Record | Required | Forbidden |
| --- | --- | --- |
| `intended`, naming subjects | `pass`, `policy`, `custody`, `subjects` (slots unique), `persisted` | `subject_count`, `of`, `outcomes`, the three outcome counts |
| `intended`, counts only | `pass`, `policy`, `custody`, `subject_count`, `persisted` | `subjects`, `of`, `outcomes`, the three outcome counts |
| `observed`, settling a naming intent | `of`, `outcomes`: exactly one per intended slot, each with one `parts` entry for each part of its subject's kind (Table 5b), and no other | `pass`, `policy`, `custody`, `subjects`, `subject_count`, `persisted`, the three outcome counts |
| `observed`, settling a counts-only intent | `of`, the three outcome counts, which sum to the intent's `subject_count` | `pass`, `policy`, `custody`, `subjects`, `subject_count`, `persisted`, `outcomes` |

_Table 5d. Legal members by record. `custody` and a subject's `kind` agree: `history` holds `segment` subjects, and the two receipt custodies hold `receipt` subjects. `persisted` is required: an `intended` record without it is invalid, and only a present value the reader does not know is read as `unknown` (re-review, Codex R5). An `observed` record whose `of` names a record the reader does not hold is read as a settlement of an intent this reader does not hold: its outcomes are the remover's testimony about slots the reader cannot name, and nothing is concluded from it about any particular receipt. One whose `of` names a held record that is not an `intended` retention record is invalid._

**Ruled (A2), with U1 and U5: the pass, in order, in the Rust core.**

1. Take the directory's retention lock (`.retention.lock`), by an exclusive create, for receipt retention and, new, for history-segment retention, which takes no lock today (`write/history/retain.rs`). The file is the **recovery anchor** (below). The lock excludes other passes. It does not exclude a running writer: spec §5.1 defines no such lock and accepts the window, by the owner's ruling of 2026-12-04, and this does not change that.
2. Append the `intended` record to the acting run's receipt.
3. Make the transition: today's steps, the sidecars aside, the receipt aside, the receipt deleted, the sidecars deleted.
4. Look, by the rule above.
5. Append the `observed` record. Today the writer records its `receipt.step` after releasing the lock (`write/run.rs`); that order changes (Codex 1).
6. Release the lock, by removing the anchor, where invariant 6 allows it. A removal that fails, or that invariant 6 forbids, leaves the anchor, and the pass reports it.

The §5.1 rules stay: only the program's own receipts, an incomplete receipt only after 24 hours unmodified.

**Ruled (U1, A+): process-crash consistency, and no more.** This narrows the round 2 ruling that the intent be durable. `persisted: written` means the complete record was handed to the operating system by a write that reported success, with nothing left in a buffer of the process. It does not mean the bytes reached stable storage.

What a pass or a recovery knows is what the complete, framed records it holds say, and nothing else (third review, Codex 10). A torn final line is no record (spec §5.4). An append that reported failure may still have left a complete line; a complete line that is held counts, whatever the append reported.

| The pass stops | What is held afterwards | State |
| --- | --- | --- |
| Before the anchor is complete | No anchor, or one that does not decode | No change was made. An anchor that does not decode is an obstruction (invariant 2) |
| After the anchor, before a complete `intended` record | The anchor; no intent of that pass | No change was made. The anchor is retired by recovery with no settlement |
| After the `intended` record, before a complete `observed` record | The anchor and the intent | Unsettled custody, recoverable |
| After a complete `observed` record, before the anchor is removed | The anchor, the intent, its settlement | Settled. Recovery recognizes the settlement and writes no second one |
| The operating system crashes, power is lost, or the storage fails | Not established | Not established |

_Table 5c. The failure model of the first release, by what is held._

A failed, partial or uncertain write of the anchor, or append of the intent, stops the pass before step 3: nothing is changed, and the run closes with status `4` (spec §5.4) and reports the failure where a sink still works. A failed or uncertain append at step 5 leaves the anchor in place and closes the run with `4`; whether custody is then settled is decided by whether a complete `observed` record is held. After a failure outside the model, the store may hold the change and not the record of the intent. A state found with no `intended` record is `unknown` custody, never a witnessed removal (OG-53). No documentation, help text or package description calls retention power-loss-safe, or durable without this qualification (OG-64; T16 inventories the shipped wording). `persisted` is reserved-open with the one known value `written`; a reader that does not know a value reads it as `unknown`; the member is required, and a record without it is invalid. A later `synced` level needs its own specification (a sync operation on the filesystem port, and a change to §5.4); whether adding it is a minor version depends on this grammar and its fallback being released as they stand here, which T11 shows with a fixture carrying a value no reader knows. The owner corrected one argument of round 2: that no test can simulate power loss is not a reason against syncing, since the order of calls and the handling of a failed sync can be tested. The reason is that the first release does not need the wider contract.

**The recovery anchor (U5; round 3.5, 6).** The anchor is an internal, versioned type. It is not a Parley-vous message and appears on no stream.

| Member | Meaning |
| --- | --- |
| `version` | `1`. An anchor of a version this program does not know, or one that does not decode or validate, is an obstruction (invariant 2), never an empty anchor |
| `run` | The acting run's id |
| `receipt` | The custody token and file name of that run's receipt |
| `pass` | A token unique to this pass within the run. A run may make more than one pass over one custody (`Run::retain` can be called again), so the run alone does not identify a pass. The pass's `intended` record carries the same token, which is how its intent is found exactly |

_Table 5e. The anchor. How it is encoded, and whether its codec is generated, are for T11; that it decodes, validates and is versioned is the contract._

The owner approved the anchor naming the run and its receipt in place of the `(run, seq)` of the intended record that the original proposal named (round 3.5): a `seq` cannot be stated before the record is emitted. The `pass` token does what the `seq` was for. A lock file with the content today's writers give it (the receipt file name alone) is a legacy lock and not an anchor: it is handled by the procedure of `write/retain.rs` as it stands, and anything found missing afterwards is `unknown` custody.

**The invariants (U5; round 3.5, 6).** These are the release-critical contract. Each is decided by an interruption-injected test in T11, and no release ships destructive retention while one fails (A2).

1. **The anchor comes first and is never replaced.** It is written whole before the intent and before any change, is never rewritten, and is never overwritten by its own pass, a later pass or the operator's procedure, which moves it with a no-replace rename.
2. **Not finding an intent is different from not being able to look.** An anchor is retired, and destructive retention proceeds in the directory, only on what was established by reading. An anchor that does not decode, a receipt an anchor names that is missing, unreadable or malformed, and a record in it that bears on the intent and cannot be interpreted are each an **obstruction**: the anchor and the evidence are kept as they are, no pass makes a destructive change in that directory, or in any other custody whose receipts the anchor could name (an anchor that cannot be read names an unknown receipt), and the pass reports the obstruction as a typed finding naming the anchor. An obstruction is cleared by a person, never by a timeout or a later pass's guess.
3. **Abandonment is established by procedure.** A pass that finds a held `.retention.lock` does nothing, recovery included, whatever the file's age. An operator who has confirmed that no pass is running in the directory moves it aside, without replacing anything, to a name unique to the run and pass. The procedure moves the anchor; it no longer deletes it.
4. **Recovery holds the lock.** It takes `.retention.lock` before it reads an abandoned anchor.
5. **A settlement that exists is recognized, and no intent is settled twice.** Before settling an intent, recovery establishes that no complete `observed` record whose `of` names it is held, in the intent's own receipt or in the receipt of any anchor present in the directory. A settlement is appended only to the receipt that the settling pass's own anchor names, so every settlement lies where this search looks (re-review, Codex R1). Stopped at any point and repeated any number of times, in any order of anchors, recovery leaves at most one settlement per intent.
6. **A locator outlives what it locates.** An anchor is retired only when its own pass's intent is settled or was established never to have been written, **and**, once it is gone, every intent of an anchor still present that has a held settlement can still be led to it: the settlement is in that intent's own receipt, or in a receipt that another anchor still present in the same directory names, which is where invariant 5 looks. A pass that settled its own intent in its own receipt therefore retires its anchor as the ordinary path does, unless removing it would leave an intent of an anchor still present with no anchor in the directory leading to its held settlement, in which case the guard keeps it (re-review, Codex R2). The third review found the ordering that breaks a weaker rule (Codex 8): an anchor of a pass that only recovered, retired first, takes with it the one pointer to a settlement it wrote.
7. **Recovery evidence is not retained away.** A receipt that an anchor names, held or abandoned, in any custody the writer manages, and a receipt holding the settlement of an intent whose anchor is present, are never retention subjects, whatever the retention policy or the age rule of §5.1 says. A history pass keeps its anchor in the history directory and its intent in a receipt in another; without this rule an ordinary receipts pass could delete that receipt and leave the anchor obstructed for good (third review, adversarial 12).
8. **Recovery only looks.** It changes no subject: it does not finish the interrupted deletion and does not restore a part. A pass that goes on to delete or restore what an interrupted pass left under quarantine names does so as a pass of its own, with its own `intended` record first. Today's pass restores quarantined parts before it selects (`write/retain.rs`); that restoration moves under an intent (T11).
9. **A settlement says what was observed when it was written.** One written by recovery does not say the interrupted pass removed anything.
10. **The search is bounded by the anchors, and so is the protection.** Invariant 7 is decided from the anchors present and the receipts they name, with no scan. An intent whose anchor is gone and for which no settlement is held is `unknown` custody; it does not protect its receipt, and nothing is inferred from the anchor's absence (re-review, adversarial B3). Recovery opens the receipts that anchors present in the directory name, and lists the custody directory. It opens no other receipt and scans no history.
11. **A count cannot be recovered into subjects.** Where the intent names its subjects, recovery looks for each. Where the intent records a count only, the record identifies no subject, so recovery settles it with every subject `unknown` (`unknown_count` equal to `subject_count`), unless the pass's own complete settlement is held. No exact outcome is ever reconstructed from a count.

**A reference procedure.** The invariants are the contract. The procedure below is one way to meet them and is not itself normative; the owner's direction (round 3.5) is that the machinery be proved by interruption-injected tests in its implementation task, not argued further in prose.

```mermaid
stateDiagram-v2
    [*] --> Anchored: 1 lock created, anchor written
    Anchored --> Intended: 2 intended record appended
    Intended --> Changed: 3 transition
    Changed --> Looked: 4 look, part by part
    Looked --> Settled: 5 observed record appended
    Settled --> [*]: 6 anchor removed
    Anchored --> Abandoned: pass stops, operator moves anchor aside
    Intended --> Abandoned: pass stops, operator moves anchor aside
    Changed --> Abandoned: pass stops, operator moves anchor aside
    Looked --> Abandoned: pass stops, operator moves anchor aside
    Settled --> Abandoned: pass stops, operator moves anchor aside
    Abandoned --> Recovering: a later pass takes the lock
    Recovering --> Obstructed: anchor or its receipt cannot be read
    Recovering --> Resolved: no intent of that pass was written
    Recovering --> Resolved: a settlement of the intent is held
    Recovering --> Resolved: look only, observed record appended
    Resolved --> Retired: nothing still present is located through it
    Recovering --> Abandoned: recovery stops, every anchor kept
    Obstructed --> [*]: a person clears it
    Retired --> [*]
```

_Figure 1. One intent, from anchor to settlement, in the reference procedure._

A pass that takes the lock lists the abandoned anchors in the directory and, before any intent of its own:

1. Decodes every anchor and reads the receipt each names. Any failure is an obstruction, and the pass stops with no change (invariant 2).
2. For each anchor, finds its pass's intent: the `intended` record carrying the anchor's `pass` token in the anchor's receipt. None means no change was made by that pass.
3. For each intent found, looks for a complete `observed` record whose `of` names it, in every receipt read at step 1.
4. For each intent with no settlement: where it names subjects, looks for each by Table 5b and appends an `observed` record to the receipt the recovering pass's own anchor names; where it records a count only, appends one with every subject unknown.
5. Retires anchors by invariant 6: those whose intent is now settled or was never written, and through which nothing still present is located. An anchor that cannot yet be retired stays, and is retired by a later pass.

**Ruled (B9): exact subjects; custody apart from disclosure.** The `intended` record names each subject exactly, in the acting run's receipt, which is custody. A retention policy may instead record counts only (`subject_count`, and the three outcome counts), and then the custody claims narrow: no particular receipt's removal can be established from that record, and a reference to one resolves `unresolved` (Table 1b has no `unknown`; round 2 wrote `unknown` here, which named a result the table does not have: third review, adversarial 8). A counts-only intent also cannot be recovered into subjects (invariant 11). The owner's preference (round 3.5) is the naming form wherever the policy permits it: the intent in the acting run's receipt is then the protected, exact recovery plan, and what is shown to an observer may still be counts. Counts-only custody is for a policy that cannot lawfully hold the names even there.

What a reader discloses from a retention record is a projection under C4 and C11, decided by the effective policy alone:

- An observer authorized for every subject, under a policy that restricts what is shown, may be shown counts in place of names.
- An observer not authorized for some subject is shown nothing about that subject: no name, and no count that includes it. Round 1's "a `redacted` loss entry and a count" is withdrawn, because the count would change with evidence outside the observer's authorized surface (adversarial 1). A reference from such an observer to an unauthorized removed target resolves as a target that never existed would (Δ25, OG-48).

The record also discloses on its writer's own channels. Each subject carries a run id, which carries its creation time, so deleting reader receipts for privacy (#435) can leave an index of when the deleted queries ran (adversarial 8). So: a retention record is written only to channels on which every one of its subjects could itself be disclosed, and never to the shared stream unless each subject could be. Where that does not hold for a channel, no retention record goes to that channel in any form, names or counts: a count with the envelope's `t` and `run` would tell every reader of the channel how many things were deleted and when, which is the count the paragraph above withdrew (third review, adversarial 9; round 2 said "the policy records counts only", which made the count a licence for the channel). Counts-only narrows what custody claims; it does not widen where a record may go. Where a policy does not allow the record even in the acting run's own receipt, that policy's deletion is not witnessed and is not performed by a conforming writer (A2). OG-48 covers the writer's channels as well as the reader's answers.

### `parley-vous.history.transform`

| Member | Form | Notes |
| --- | --- | --- |
| `losses.known` | Required string. Closed: `declared`, `unknown`, `withheld` | `unknown` is what a writer states for a transform that declares nothing. `withheld` is for a transform whose contract forbids describing its losses; which of the three is written is fixed by the transform's contract, not by whether a given line lost anything |
| `losses.entries[]` | Required exactly when `declared`; may be empty | Each `{pointer, effect}`: a JSON Pointer template and `removed` or `narrowed` (reserved-open; a reader that does not know the effect treats the content at that pointer as changed in a way it cannot describe, and so as lost for any conclusion that depends on it) |
| `source` | Not added | See below |

_Table 6. `history.transform`._

This line is the **opening** line of a projected copy on the shared stream. The run's own writer emits it before the lines it projects, and the copy's lines then interleave with other runs' in a daily segment (SDL lines 638 to 651; spec §8). Three consequences for C11 as the Editor's edition words it:

- The source receipt cannot be committed to. A `receipt-bytes/1` identity covers `end`, which does not exist yet. The source is named by the envelope's `run`, as it is today.
- The projected copy is not one byte sequence, so `artifact-bytes/1` cannot name it. A stream projection is identified by `(run, transform.sha256)`, and each line by `(run, seq)`. `artifact-bytes/1` is for copies that are files, such as a capsule's.
- The writer runs an arbitrary function (`name`, `sha256` of its source text). It cannot know what the function will remove from lines not yet written. So `declared` is the transform author's testimony, and `unknown` is the honest default.

## Identity contracts

### Receipt, artifact and evidence-set

```text
hex = lowercase_hex( SHA-256( ASCII("parley-vous:" + over) || 0x00 || bytes ) )
```

| `over` | `bytes` | Exists when |
| --- | --- | --- |
| `receipt-bytes/1` | The receipt file, every byte, first to last | The file passes the framing test below |
| `artifact-bytes/1` | The file, every byte | Always. An incomplete receipt, a history segment as acquired, a capsule's projected copy |
| `evidence-set/1` | The canonical manifest below | The reader built one |

_Table 7. The three domains._

**The framing test (M1, M2: the [final design review](0001-decisions.md#final-design-review-2026-12-09)).** The test is the grammar of `receipt-bytes/1`. It reads the file's bytes and nothing else: no schema, schema catalog or configuration of the reader enters it, so two readers that hold different schemas give one answer for one file. The test reads every line (Codex 11). A file passes when:

1. It is not empty and its last byte is LF. Its lines are the runs of bytes that the LF bytes end, and there are at least two.
2. Every line is a JSON object (spec §1.1) with a member `run` whose value is a string, and that string is equal on every line.
3. The first line has a member `_schema` that is an object whose `id` is the string `parley-vous.receipt.head` and whose `version` is a string.
4. The last line has a member `_schema` that is an object whose `id` is the string `parley-vous.end` and whose `version` is a string.
5. No line before the last has a `_schema` object whose `id` is the string `parley-vous.end`.

The grammar reads four member names: `run` and `_schema` in a line's own object, and `id` and `version` in that line's `_schema` object. A repeat of any of them where the grammar reads it fails step 2, on every line and whether or not a later step needs the value: a line whose own object repeats `run` or `_schema` fails, and so does a line whose `_schema` object repeats `id` or `version`. Which value a parser keeps would otherwise decide the answer, so an implementation detects the repeat in the text of the line and not in a value a parser has already reduced. So an interior line `{"run":"r","_schema":{"id":"tool.step","version":"a","version":"b"}}` fails step 2, although step 5 reads only its `id`. A member named `_schema` anywhere deeper in a line is not read, and a repeat inside it is validation (spec §1.5). The `version` may be any string: the grammar does not ask whether a schema for it exists. A later version of either message that cannot keep this grammar takes a new domain, `receipt-bytes/2`; this one is not changed.

**What "a JSON object" means in step 2.** The grammar is fixed at the level of bytes, so that no parser's limits enter it:

- A line is a JSON object when its bytes are valid UTF-8 and are, whole, the `object` production of RFC 8259 with optional `ws` before and after it. Nothing else is asked: no numeric range, no nesting depth and no length. A member `"x":1e400` and a value nested 200 deep are JSON here.
- Bytes that are not valid UTF-8 are not a line of JSON, and they are never replaced before the test. An escape that names an unpaired surrogate (`\ud800`) is grammatical, and the line is a JSON object.
- The four member names, and the values of `run`, are compared as sequences of code points after their escapes are read. A pair of surrogate escapes is one code point, and an unpaired one is itself. So `"run":"A"` and `"run":"\u0041"` are equal.
- An implementation that cannot decide a line within its own limits (spec §1.5 lets a reader have them; Table 3's `line.beyond_reader_limit` and `line.number_unrepresentable` are such states) assigns the file no `receipt-bytes/1` identity and reports that it did not decide. It never reports the file as not framed. Two implementations therefore never give different answers for one file, though one of them may give none.

| The file | `receipt-bytes/1` | `artifact-bytes/1` |
| --- | --- | --- |
| Correctly framed and structurally valid | Yes | Yes |
| Correctly framed, holding a record that fails its own schema | Yes | Yes |
| Correctly framed, with a gap or a repeat in `seq` | Yes | Yes |
| Correctly framed, its head or `end` at a version the reader holds no schema for | Yes | Yes |
| A blank line, or a line that is not a JSON object | No (step 2) | Yes |
| A record of another run | No (step 2) | Yes |
| A second protocol `end` | No (step 5) | Yes |
| No final LF | No (step 1) | Yes |
| A byte-order mark | No (step 2) | Yes |
| A line that repeats `run` or `_schema` in its own object, or `id` or `version` in its `_schema` object | No (step 2) | Yes |
| A tool's own record named `end` as the last line | No (step 4) | Yes |

_Table 7a. Framing by file. A file that fails a step has no `receipt-bytes/1` identity and may have an `artifact-bytes/1` one._

Framing, validation and reuse eligibility are separate. For a file that passes all five steps: a gap in `seq`, a record that fails its own schema, a line that breaks a rule of spec §1.5 which the grammar does not read, and a head or `end` at a version a reader holds no schema for are validation: such a file has an identity, is ineligible wherever validation is required, and may be assessed differently by two readers that know different schemas (Table 3b-i). An `end` whose `status` fails its schema passes step 4 and is a validation failure. There is no length limit on any line here.

Identity eligibility and the digest are functions of the bytes alone. Structural validity and reuse eligibility are a reader's assessments. T15 publishes all four for every file of OG-45, including a schema-invalid `end`, a valid `end` longer than retention's tail read, and one framed file read by two implementations with different schemas available, which agree on the first two outputs and may differ on the last two.

The test is not the one retention uses. Retention's completeness check (`write/retain/candidates.rs`) reads a bounded tail and checks the terminal line's schema; it decides whether a receipt may be deleted, which is a different question, and it stays as it is.

**A commitment names bytes, not a copy.** A verbatim copy of a receipt in another directory, a capsule or a store has the same `receipt-bytes/1` identity; that is what makes the identity independent of location. Two copies are told apart by where they are held (a source in the manifest, a custody in a retention record), never by the commitment.

What the existing spec already settles, so that nothing here is left to an implementation:

- **Only LF ends a line** (§1.4; `read/lines.ts`). A CR before the LF is whitespace inside the line's JSON text and is hashed as stored. Nothing is normalised.
- **Nothing follows `end`** (§3.3, §5.1), and a final line with no LF is ignored (§5.4). So "trailing bytes" has one meaning: a file whose last line is not a newline-terminated `end` is incomplete and has no `receipt-bytes/1` identity.
- **Sidecars are outside the bytes.** The receipt commits to each through its `sidecar` record (`bytes`, `sha256`). A claim that needs a sidecar's content checks the file against that record.
- **A raw `sha256` stays raw.** `InputDescriptor.sha256`, `sidecar.sha256` and `history.transform.sha256` are SHA-256 over the bytes with no prefix. The same file therefore has a raw digest and a `receipt-bytes/1` digest that differ (vector V1), so one can never be passed off as the other.

One cost, stated plainly: `shasum -a 256 receipt.jsonl` no longer prints a receipt's identity. The check is one line longer:

```sh
{ printf 'parley-vous:receipt-bytes/1\0'; cat receipt.jsonl; } | shasum -a 256
```

### The canonical manifest

**Ruled (A4): the canonical JSON subset**, subject to the owner's review of the exact rules below and of the vectors. The subset has no numbers, which avoids the writers' open disagreement over how numbers are spelled (flyingrobots/parley-vous#293).

**Ruled (A5): the manifest is declared in the protocol SDL as a type that is not a message.** Authority runs: the semantic contract (RFC C2, C9), then the encoding below, then the independently built vectors with the hand-built oracle among them, then generated code. A generated encoder is adopted only when it gives every vector, and the encoding is never changed to suit a generator (OG-54). Until then the reference encoder lives in the Rust core. The declaration proposed:

```graphql
"The evidence manifest (RFC 0001 C2, C9). Never written to a stream: its canonical bytes, by the rules of this contract, are hashed under evidence-set/1. No @parley_vous_message, so no schema id and no envelope."
type EvidenceManifest @parley_vous_closed {
  "Always evidence-set/1."
  manifest: String! @parley_vous_const(string: "evidence-set/1")
  sources: [EvidenceSource!]! @parley_vous_minItems(value: 1)
  inventory: String! @parley_vous_enum(values: ["established", "unknown"])
  stable: String! @parley_vous_enum(values: ["stable", "unstable", "unknown"])
  entries: [ManifestEntry!]!
}

"One authorized source the read listed."
type EvidenceSource @parley_vous_closed {
  "A label unique within the manifest, assigned by the host configuration, that names no path: repository, state, configured-1, configured-2 and so on."
  key: String! @parley_vous_minLength(value: 1)
  kind: String! @parley_vous_minLength(value: 1)
  location: String! @parley_vous_minLength(value: 1)
}

"One unit a listing showed, or one sidecar that a loaded receipt names and that failed to resolve. One shape for the three kinds, so that no union is needed."
type ManifestEntry @parley_vous_closed
  @parley_vous_when(path: ["kind"], equals: "receipt", guarded: true, require: ["id"])
  @parley_vous_when(path: ["kind"], equals: "artifact", guarded: true, require: ["copy", "id"])
  @parley_vous_when(path: ["kind"], equals: "defect", guarded: true, require: ["code"]) {
  kind: String! @parley_vous_enum(values: ["receipt", "artifact", "defect"])
  "The key of the source it was listed in."
  source: String! @parley_vous_minLength(value: 1)
  "For a failed sidecar only: the unit, within that source, of the receipt that names the sidecar. Required on a sidecar's defect entry and forbidden on every other entry."
  receipt_unit: String @parley_vous_optional @parley_vous_minLength(value: 1)
  "Its name within that source, relative, as listed; for a failed sidecar, the path its sidecar record states, relative to its receipt's directory. Not an absolute path."
  unit: String! @parley_vous_minLength(value: 1)
  copy: String @parley_vous_optional @parley_vous_enum(values: ["incomplete", "segment", "projected"])
  code: String @parley_vous_optional @parley_vous_enum(values: ["unavailable", "invalid"])
  id: Commitment @parley_vous_optional
}
```

The directive repeated on `ManifestEntry` is not declared `repeatable` today (Codex 6), and the members forbidden for each kind are not stated by it; both are reader checks until T15 shows otherwise. `@parley_vous_closed` makes an unknown member invalid; it does not by itself change a digest (Codex 10). It is chosen because the manifest is a canonical format, not a message: spec §4.5's rule that objects are open applies to messages, and a later manifest with other members is a new domain, `evidence-set/2`, never an extension of this one. Whether the pinned generator keeps a type that no message refers to, and emits code for it, was not checked; T15 finds out, and if it does not, the owner decides what follows, not the task. The declaration fixes the members and their order; it does not fix the bytes. Member order, sorting, escaping and duplicates are the rules below, which no SDL directive expresses.

**Membership (Codex 9).** Round 1's entries carried no source, so two equal receipts in two sources were a duplicate that stopped the encoding, and two receipts swapped between sources gave one manifest. Now:

- **The inventory** is every unit the listing of the authorized sources showed, before any window is applied. It is fixed by that listing, before anything is loaded (M3: the [final design review](0001-decisions.md#final-design-review-2026-12-09)).
- **The entries** are the acquisition evidence for that inventory, and nothing else. Each unit of the inventory has the one entry that Table 9 gives for what acquiring it found. A sidecar that a loaded receipt names and that failed to resolve adds one `defect` entry, which is evidence found while loading and does not join the inventory. Its `source` is the receipt's; its `receipt_unit` is that receipt's own `unit`, its name within the source as listed; its `unit` is the `path` the `sidecar` record states, which spec §5 makes relative to the receipt's directory; and its `code` is `unavailable` or `invalid` as the two sidecar rows of Table 3 give. `receipt_unit` is required on a sidecar's defect entry and forbidden on every other entry, so its presence is what tells a failed sidecar from a unit of the inventory that could not be acquired. Two receipts of one source that name the same missing path therefore give two entries, which differ in `receipt_unit`. One receipt that names one path more than once, failing with one `code`, gives one entry: there is one entry for each `(source, receipt_unit, unit, code)`, since the manifest states what was found and is not a trace of each reference. The failure of a sidecar and the identity of its receipt are separate: the receipt keeps its own `receipt` entry, and neither entry invalidates the other. Where that `path` is absolute or leaves the directory (`sidecar.escapes_bundle`), it is a locator and cannot enter: the manifest is then not built, as for a name that cannot be encoded. Where the `sidecar` record states no `path`, or an empty one, or one that is not a string, there is no coordinate to write and none is made up: the manifest is not built then either. In each of these the defect keeps its entry in `loss.by` as Table 3 gives, except where the sidecar is a unit of a withheld run, which has no loss entry of its own (Table 3d, row 3); the lens says `identity: unidentified` (`withheld` under a policy that withholds it), and the receipt that names the sidecar keeps its own `receipt-bytes/1` identity. A unit of the inventory whose acquisition was never attempted, as on a drill-down that opens only the receipts it names or a read its budget stopped, has nothing to state: the manifest is then not built either, and the lens says `identity: unidentified` (`withheld` under a policy that withholds it). A manifest is never built over part of its inventory. A second, differing observation of one unit of the inventory, one `(source, unit)` without `receipt_unit`, adds a second entry, as rule 6 states. No other entry exists.
- Each entry names its `source` key and its `unit`. A relative name within a source is part of the evidence's identity; an absolute path, a host name or any other locator is not, and does not enter.
- A unit name that is not valid UTF-8 cannot be encoded. The manifest is then not built, and the lens says `identity: unidentified` under a policy that discloses identity (`withheld` under one that withholds it, as always).
- The members and order of each entry are `kind`, `source`, `receipt_unit` on a sidecar's defect entry and on no other, `unit`, then `copy`, `code` or `id` as the kind requires, in that order.

1. The manifest is one JSON object in UTF-8, with no byte-order mark, no whitespace outside strings and no trailing newline.
2. The only values are objects, arrays and strings. No number, boolean or `null` appears. A quantity is a string matching `0|[1-9][0-9]*`.
3. An object's members appear in the order this contract lists them. An optional member with nothing to state is omitted. `unknown` is always a written value, never an omission.
4. A string escapes `"` as `\"`, `\` as `\\`, U+0008 as `\b`, U+0009 as `\t`, U+000A as `\n`, U+000C as `\f`, U+000D as `\r`, and any other code point below U+0020 as `\u00` and two lowercase hex digits. Every other code point is written as itself in UTF-8. Nothing is normalised. A string holding an unpaired surrogate cannot be encoded, and the manifest is not built.
5. `entries` is sorted ascending by comparing the entries' encoded bytes as unsigned bytes, a proper prefix first. This is not a string comparison in any language's native order (vector V5).
6. Two entries with equal bytes cannot come from one listing, since a source lists a name once; if they arise, the manifest is not built and the lens says `identity: unidentified` under a policy that discloses identity (`withheld` otherwise). Two observations of one unit of the inventory, that is, two entries without `receipt_unit` for one `(source, unit)`, that differ (a listing that showed the name and a read that found other bytes) are both kept: they are conflicting evidence, and the manifest records that. Two sidecar defect entries that share `(source, unit)` and differ in `receipt_unit` are not a conflict: they are two receipts, each naming its own file by the same relative path.

```text
{"manifest":"evidence-set/1","sources":[…],"inventory":…,"stable":…,"entries":[…]}
```

| Member | Value |
| --- | --- |
| `sources` | Each `{"key":…,"kind":…,"location":…}`, sorted as rule 5. The lens's `evidence.sources` carries the same keys |
| `inventory` | `established` or `unknown`, as `coverage.inventory` |
| `stable` | `stable`, `unstable` or `unknown`, as `evidence.stable` |
| `entries` | The entries that the membership rules and rule 6 above give, each in a form of Table 9, sorted as rule 5 |

_Table 8. The manifest's members, in order._

| Entry | Members, in order |
| --- | --- |
| A complete receipt | `{"kind":"receipt","source":…,"unit":…,"id":{"over":"receipt-bytes/1","alg":"sha256","hex":…}}` |
| Another file acquired | `{"kind":"artifact","source":…,"unit":…,"copy":…,"id":{"over":"artifact-bytes/1","alg":"sha256","hex":…}}`, `copy` being `incomplete`, `segment` or `projected` |
| A unit of the inventory that could not be acquired | `{"kind":"defect","source":…,"unit":…,"code":…}`, `code` being `unavailable` or `invalid`. No `receipt_unit` |
| A sidecar that failed to resolve | `{"kind":"defect","source":…,"receipt_unit":…,"unit":…,"code":…}`, `receipt_unit` being the unit of the receipt that names it, and `code` as above |

_Table 9, round 2, amended 2026-12-09. The three entry kinds; a defect entry has two legal forms. A `receipt` or `artifact` entry never carries `receipt_unit`._

What does not enter the manifest: a sidecar file that resolved (the receipt's `sidecar` record commits to it; one that did not resolve is a `defect` entry), a schema document, an absolute path or any other locator, and the read's own receipt, which is still being written and which a read never answers itself with.

The manifest binds what was held, not what was asked. The query, the policy, the reader's version, the budget and the fold are the plan, and they are on the lens. Two lenses with one `evidence.id` and different plans are different observations (OG-31).

A basic reader need not build a manifest: under a policy that discloses identity it then writes `identity: unidentified`, and under one that withholds it, `withheld`. Building the manifest means attempting to acquire every unit of the inventory, and hashing the bytes acquired for its `receipt` and `artifact` entries; a unit that was attempted and could not be acquired has its `defect` entry and no bytes to hash. The shipped reader's window read already attempts each of them and reads whole what it acquires; a drill-down that opens only the receipts it names does not, and by the membership rule it states no identity.

## Test vectors

Three constructions were made on 2026-12-07 and agree on every value: by hand with `printf` and `shasum`, in TypeScript (`node:crypto`), and in Python (`hashlib`). Each builds the manifest bytes itself; only the receipt fixture is shared. They are **corroborating, not independent** (adversarial round 2, 17): one author made all three on one day from one text, and they are outside the repository (`/tmp/pv-vectors/`). They become independent evidence when T15 commits them and someone else rebuilds them. Both round 2 reviewers recomputed V1a, V1b and V3 (Codex all seven) and got the same values.

**V3, V4 and V5 are of the round 1 manifest**, whose entries carry no `source` or `unit`. Round 2 changed the membership, so those three values no longer describe a valid manifest; they stay below as a record of what was checked, and T15 rebuilds them with the vectors Codex asked for: equal bytes in two sources, receipts swapped between sources, one relative name in two sources, a projected copy, and conflicting entries for one unit. V1 and V2 are unaffected. The fixture `R1` is three lines, 682 bytes, each ending in LF:

```jsonl illustrative
{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01M81NYC9E28S33150VJB8ZP7E","tool":"t","v":"0.0.1","argv":["t","count"],"resolved":{"command":"count"},"inputs":[],"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}
{"event":"receipt.step","t":1795326412352,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","decision":"read a.txt as UTF-8","because":"no BOM and no @charset","_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}
{"event":"end","t":1795326412400,"seq":3,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/work/.parley-vous/receipts/01M81NYC9E28S33150VJB8ZP7E.jsonl","redacted":false,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}
```

`R1cut` is `R1` without its last byte, 681 bytes.

| Vector | Input | Domain | Value |
| --- | --- | --- | --- |
| V1a | `R1` | raw SHA-256 | `14fb3b2c547b87e14b7c175703ec3c41b1de639c9d93ef3cccd3e3e494182bb4` |
| V1b | `R1` | `receipt-bytes/1` | `c013d5660c9b7a750a9bf2555cddc8f859add026cc51cedbada0bbc8b4362bfb` |
| V1c | `R1` | `artifact-bytes/1` | `87f59153711007d265cb6663d9b563ca8ed956511d3336ea8a938dcf7104d96c` |
| V2a | `R1cut` | `receipt-bytes/1` | None: the file is incomplete |
| V2b | `R1cut` | `artifact-bytes/1` | `130cc1726975df0a8d105369bbe63dbbe67bee31368f7c1d08921c0dbeb46353` |
| V3 | `M1` | `evidence-set/1` | `f03f5448a0cdbe182f1150beaba46d8f9b3943bd736f9878a913df0e23a748c4` |
| V4 | `M2` | `evidence-set/1` | `e29e677e699f21cf253bda96651b7ad7be7fd9c5572da9c6196d948ea54e997f` |
| V5 | `M3` | `evidence-set/1` | `4e1331deb48b2bd6e5b34942fc17e57a7b5409a699e090b9313ffc1e21343532` |

_Table 10. The vectors. V1a, V1b and V1c are one file under three domains and differ. V3 and V4 differ only in `inventory`._

`M1` holds `R1` whole, `R1cut` as an incomplete artifact, and one receipt that could not be opened. Its bytes, with no trailing newline:

```json illustrative
{"manifest":"evidence-set/1","sources":[{"kind":"receipts","location":"repository"}],"inventory":"established","stable":"unknown","entries":[{"kind":"artifact","copy":"incomplete","id":{"over":"artifact-bytes/1","alg":"sha256","hex":"130cc1726975df0a8d105369bbe63dbbe67bee31368f7c1d08921c0dbeb46353"}},{"kind":"defect","code":"unavailable","unit":"01M81P0Q7R3T5W8Y9Z2B4D6F8H.jsonl"},{"kind":"receipt","id":{"over":"receipt-bytes/1","alg":"sha256","hex":"c013d5660c9b7a750a9bf2555cddc8f859add026cc51cedbada0bbc8b4362bfb"}}]}
```

`M2` is `M1` with `"inventory":"unknown"`.

`M3` tests rule 5. Its two entries name the units `～.jsonl` (U+FF5E) and `𐀀.jsonl` (U+10000). In UTF-8 bytes U+FF5E sorts first (`EF BD 9E` before `F0 90 80 80`). In UTF-16 code units, which is how JavaScript's default sort and the core's `inv` preimage order names, U+10000 sorts first. An implementation that sorts strings natively gets a different identity:

```json illustrative
{"manifest":"evidence-set/1","sources":[{"kind":"receipts","location":"repository"}],"inventory":"unknown","stable":"unknown","entries":[{"kind":"defect","code":"unavailable","unit":"～.jsonl"},{"kind":"defect","code":"unavailable","unit":"𐀀.jsonl"}]}
```

The working files are outside the repository (`/tmp/pv-vectors/`). The task that lands the contract (T15 in the [task plan](0001-task-plan.md)) writes them under `conformance/identity/`, where the bash corpus of flyingrobots/parley-vous#226 and each package's suite run them.

## What this file does not settle

- **No vector was made in Rust.** The core is the implementation that will ship; its agreement with these values is an acceptance criterion of T15, not a result reported here.
- **Rule 4 was exercised only on the strings above.** No vector yet holds a control character, a quote, or an unpaired surrogate. T15 adds them.
- **The generator was not run.** None of the SDL above has been through `bun run generate`, so the directive forms are checked by reading, not by generation. A member required when another is *present* (`inv_derivation` with `inv`) is not expressible with `@parley_vous_when`, which fires on a value. A rule across two sibling objects (`loss.bound` with `coverage.examined`) may be, by a guard at the common parent (Codex 6); it was not tried. `@parley_vous_when` is used more than once on one type in four places here and is not declared `repeatable`. The format `parley-vous-hex` does not exist yet.
- **Names.** Every member name here is a proposal. None was checked against the generators' naming rules for Rust, TypeScript and Python.
- **Round 2 shapes.** `ReportedOutcome`, `OutcomeAssessment`, `RequestedAuthority`, `EvidenceManifest`, `EvidenceSource`, `ManifestEntry`, the retention record and Tables 1b, 1c, 3, 3a, 3b and 5a were rewritten on 2026-12-07 after the second review round, which read the version before them. The third review round and the focused re-review read them.
- **Round 3 shapes.** `validation.unvalidated`, the terminal `not_interpreted`, the status `not_assessed`, `support`, `RetentionPartOutcome`, the recovery anchor and its procedure, the refusal codes of `RequestedAuthority`, Tables 1d, 3a-i to 3a-iii, 3c, 5b and 5c, and the proposed sentence for spec §3.3 were written on 2026-12-08 to apply the round 3 rulings. The rulings fix what each must achieve; these shapes and names are this file's proposals for achieving it, and the third review round is the first to read them.
- **The anchor is a file, not a message.** Its content is specified in prose above and has no SDL type. Whether it should have one, so that the generated code reads and writes it, is for T11.
- **After the third review round.** Tables 1e, 3a-iv, 3a-v, 3b-i to 3b-iii, 5b-i, 5d and 5e, the invariants of retention, `unread`, the `pass` token and `binding_not_interpreted` were written on 2026-12-08 in response to the third review and round 3.5. A focused re-review read them at `39899847` and found them not ready; its findings were applied in the commit after, and that text has been read by no reviewer ([reconciliation](0001-reconciliation.md#the-focused-re-review)).
- **The recovery procedure is a reference design.** Only the invariants are the contract. The procedure has been argued in prose and exercised by nothing.
- **The final design review's corrections.** The framing grammar with Table 7a (M1, M2) and the manifest's membership rules (M3) were written on 2026-12-09 to apply the [final design review](0001-decisions.md#final-design-review-2026-12-09). No vector exercises the grammar's rule on a repeated member name; T15 adds one.
