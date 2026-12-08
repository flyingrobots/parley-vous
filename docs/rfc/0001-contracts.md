# RFC 0001: field-level proposals and identity contracts

Status: **proposal for review**, 2026-12-07. Nothing here is applied. No SDL, schema, spec text or code has changed. This is deliverable 4 of the reconciliation assignment for [RFC 0001](0001-observer-geometry-compatibility-and-evidence-semantics.md): the exact shapes and encodings the RFC's rules need, checked against `spec/parley-vous.graphql` and `spec/parley-vous-v0.3.md` at `origin/main` `e0551efa`.

**Round 2, 2026-12-07.** The owner ruled on every choice this file marked open; each note now says **Ruled** and states the ruling as applied. Where applying a ruling raised a further question, the note says **Open (U1)**, **(U2)** or **(U3)**, and the question is in the [decisions file](0001-decisions.md#open-after-round-2). The owner approved the encoding direction, not these exact rules: they are still for review.

**Round 3, 2026-12-08.** The owner ruled on U1 to U5 and reviewed Table 0a row by row ([decisions](0001-decisions.md#round-3-rulings)). Each note below that said **Open (U…)** now says **Ruled (U…)**. Four shapes changed to apply the rulings and are new to every reviewer: the lens gains `validation`; `OutcomeAssessment` gains the status `not_assessed` and the member `support`; `ReportedOutcome` gains the terminal `not_interpreted`; `RequestedAuthority` loses `defaulted`; and the retention record gains per-part outcomes, with the lock file specified as a recovery anchor. Table 3a is rewritten as two total rules.

## Contents

- [How a set is kept extensible](#how-a-set-is-kept-extensible)
- [Shared shapes](#shared-shapes)
- [Message by message](#message-by-message)
- [Identity contracts](#identity-contracts)
- [Test vectors](#test-vectors)
- [What this file does not settle](#what-this-file-does-not-settle)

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

A reader that carries or projects a member carries the source's value unchanged, or leaves the member out and states the limitation. It never writes a fallback value, or `unknown`, into the place where the source's value stood (OG-59).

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
| `not_retained` | No binding is held, and a held retention record states the producer's receipt left the named custody (C8) |
| `unresolved` | No binding is held |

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
| `evidence.identity` | Required string | Closed: `identified`, `unidentified`, `withheld` | `id` required exactly when `identified`; `@parley_vous_when` can state this. `identified` names the reader's manifest, not the evidence: equal ids do not show that two unreadable files were the same file. Two decisions are kept apart (round 3, R1; round 2 said "fixed by the policy, never by what was found", which let a policy decide that an identity had been computed). The policy decides what may be disclosed; whether a valid manifest identity was established is a fact about what the reader did. `identified`: the policy permits disclosure **and** the reader established a valid manifest identity. `unidentified`: the policy permits reporting the identity status, and no manifest identity was established. `withheld`: the policy requires withholding identity information; it is written whether or not an identity exists and shows nothing about that. A reader that builds no manifest never writes `identified` (OG-60) |
| `evidence.id` | `Commitment` | n/a | `over` is `evidence-set/1` |
| `evidence.stable` | Required string | Closed: `stable`, `unstable`, `unknown` | `stable` needs a named snapshot mechanism, and the first release defines none, so a first-release reader MUST write `unknown` |
| `evidence.sources[]` | Required list of `{key, kind, location}` | Reserved-open: `kind` is `receipts` or `history`; `location` is `repository`, `state` or `configured` | Logical tokens, never paths; `key` as in the manifest (Table 8). An unknown token is read as "a source this reader cannot describe" |
| `coverage.scope` | Required string | Reserved-open. Known: `window`, `records` | `window` means the authorized sources, cut by the lens's window on its axis. Stated before loading, never derived from what loaded. A reader that does not know the value treats `coverage` as `unknown` throughout |
| `coverage.basis` | Required string | Reserved-open. Known: `listing` | What the inventory rests on. `listing`: the sources were enumerated once, at acquisition. A listing shows what was there when it ran. It is not a witness that nothing else existed, so every posture below is relative to it. A reader that does not know the value treats `inventory` as `unknown` |
| `coverage.inventory` | Required string | Closed: `established`, `unknown` | `established` means every authorized source was enumerated without an enumeration error. It is relative to `coverage.basis`, the named acquisition basis, and says nothing beyond it: under `listing` it does not say that nothing else existed (round 3, R1) |
| `coverage.examined` | Required string | Closed: `whole`, `partial`, `unknown` | Decided by Table 3a and nothing else. It is about acquisition: whether each unit's bytes were obtained and examined. Whether a record was validated or interpreted is `validation`, below. `unknown` when the inventory is, or when a loss of unknown kind leaves examination unestablished: `partial` would claim a known gap. **Ruled (U4, B+)**: `whole` is relative to `coverage.scope` and `coverage.basis`, and is reachable while `stable` is `unknown`. It never says the listing captured a complete or stable history |
| `validation.unvalidated` | Required integer, 0 or more | n/a | New in round 3 (R1), so that a limitation of interpretation survives a successful acquisition. The exact count of records in scope that carry a protocol id (`parley-vous.*`), were loaded and examined, and were not fully validated under spec §4.5: no schema for the `(id, version)`, or a constraint left undecided (`record.unknown_pair`, `record.number_undecided`). Always exact, because it counts what the reader did. `0` is a claim. A tool-owned record is not counted: it is never a source of protocol claims (Table 1a). Where a member of the answer depends on such a record, that member says so itself (`not_interpreted` in `ReportedOutcome`) |
| `authority` | Required `Authority` | See above | The effective context the host applied. `narrowing` is meaningful here only, never on the query |
| `window.axis` | Required string | Reserved-open. Known: `writer_t` | `from` and `to` become required exactly when the axis is `writer_t` (`@parley_vous_when`), so a later axis can carry members of its own. A consumer that does not know the axis interprets nothing else in the window |
| `asker.on_behalf_of` | Optional string | n/a | An asserted, unauthenticated principal, and described as that. Grants nothing, and is never copied into `authority` |
| `loss.bound` | Required string | Closed: `none_in_scope`, `count_only`, `unknown` | Replaces `none`, `count-only` |
| `loss.by[]` | Required list, may be empty | See below | Empty is a claim, not a default |
| `loss.excluded`, `loss.folded` | Kept, as today: `excluded` required, `folded` optional and at most `excluded` | n/a | Redefined as exact counts over records the reader loaded and examined: `excluded` is how many of them the answer does not name (the budget's cut and the fold's), `folded` how many of those the fold left out. Both are always exact, because they count what the reader itself did. Neither speaks for a record the reader did not load; that is `loss.by` |
| `runs[].outcome`, `runs[].reason` | Removed | n/a | Replaced by the two members below (B2, ruled). Draft edit in place: no `parley-vous.lens` is released |
| `runs[].reported` | Required `ReportedOutcome` | See below | The producer's testimony, transcribed |
| `runs[].assessment` | Required `OutcomeAssessment` | See below | The reader's conclusion under the outcome rule of this lens version |

_Table 2. The lens._

A loss entry:

```graphql
type LossEntry @parley_vous_open
  @parley_vous_when(path: ["quantity"], equals: "exact", guarded: true, require: ["count"], forbidOtherwise: true) {
  "Reserved-open. Known: budget, folded, filtered, unavailable, invalid, conflicting, redacted, not_permitted, not_retained, unknown. A reader that does not know the value reads the entry as kind unknown."
  kind: String! @parley_vous_minLength(value: 1)
  "What is counted. Reserved-open. Known: record, line, run, receipt, sidecar, segment. Counts in different units are never added, and a count in a unit the reader does not know is compared with nothing."
  unit: String! @parley_vous_minLength(value: 1)
  "Reserved-open. Known: exact (count is the number), unknown (the number is not established, and count is absent). A later contract may add a bounded quantity (RFC C3). A reader that does not know the value reads it as unknown and ignores count."
  quantity: String! @parley_vous_minLength(value: 1)
  count: Int @parley_vous_optional @parley_vous_minimum(value: 0) @parley_vous_maximum(value: 9007199254740991)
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
| `record.unknown_pair`, `record.number_undecided` | `load.defects`; reported as partial | No loss entry: the record's bytes were obtained and examined, which is all `coverage` speaks of. Validation is its own dimension (C10), and round 3 (R1) gives it a member so the limitation is not dropped: the record is counted in `validation.unvalidated`, and where the answer depends on it the member that depends says so (Table 3b, `not_interpreted`). This is the one row with no loss entry; OG-06 tests that it has none and that the count has it |

_Table 3. Each load defect and its disposition. An operating-system refusal to open a file is `unavailable`. A unit outside the authorized scope is never a loss entry (see `not_permitted` below)._

How `coverage` and `loss.bound` follow from the rest. Round 3 (R1) rewrote this as two rules, each total, because the round 2 table had no row for an entry of kind `unknown` with an exact count, and one table could not keep three independent facts apart: how many units are affected (`quantity`), why (`kind`), and whether they were examined.

Every entry falls in exactly one group, by its kind as this reader reads it:

| Group | Kinds | What the kind says about examination |
| --- | --- | --- |
| Not examined | `unavailable`, `invalid`, `conflicting`, `not_retained`, `not_permitted` | A unit in scope was not obtained, could not be used, or was not opened because the policy forbids the operation: a known gap |
| Examined, answer coarser | `budget`, `folded`, `filtered`, `redacted` | The unit was examined; the answer names less than was examined |
| Not classified | `unknown`, and any kind this reader does not know (read as `unknown`) | Whether the unit was examined is not established |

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

A consumer applies the same rules to check a lens, with one difference that keeps Table 1d: where an entry carries a kind or a quantity the consumer does not know, it cannot decide the rule, so for its own conclusions it reads `examined` and `loss.bound` as `unknown`, whatever the line states. It does not call the line invalid and does not rewrite it. An unrecognized combination therefore never reads as a completeness claim.

**Fixtures (round 3, R1).** T4 carries a decision-table corpus built by hand from these three tables and not from either implementation: one fixture for each combination of inventory (2), a *not examined* entry present or not, a *not classified* entry present or not, an *examined, answer coarser* entry present or not, and an inexact quantity present or not (the combinations with no entry and an inexact quantity do not exist), each with the three expected values; and one for each reserved-open fallback: an unknown kind, an unknown quantity, an unknown unit, an unknown `coverage.scope`, an unknown `coverage.basis` (OG-58).

**Ruled (U4, B+): `whole` is listing-relative.** The Editor's edition said, in C2, that an unestablished snapshot prevents a whole-scope claim. Every first-release lens states `stable: unknown`, so as written no first-release lens could say `whole`. The owner amended the sentence (round 3): "An unestablished snapshot prevents a snapshot-relative completeness claim. Listing-relative completeness MAY be established independently, provided the listing basis and snapshot limitation accompany the claim." So this combination is legitimate, and is what a clean first-release read states:

```json illustrative
{"evidence": {"stable": "unknown"},
 "coverage": {"scope": "window", "basis": "listing", "inventory": "established", "examined": "whole"}}
```

It establishes that the authorized sources were enumerated and that every enumerated unit in scope was examined. It does not establish an atomic snapshot, or that the listing held the whole history. Two obligations follow, each with a case (OG-61):

- **The claim travels with its basis.** `coverage.scope`, `coverage.basis` and `evidence.stable` are required members of the same lens, so the wire form cannot separate them. A component that carries, projects or summarizes `examined`, or `loss.bound: none_in_scope`, carries those three with it, or drops the claim.
- **The human renderer says both.** A rendering of `whole` under `listing` with `stable: unknown` says that every enumerated record was examined and that a stable snapshot was not established. It never says that the complete history was examined, and never shows `none_in_scope` as "nothing lost" without its scope and basis.

**`not_permitted` (adversarial round 2, 2).** Round 1 had the entry present in every answer under a policy that can narrow, with no count. Under row 2 of the round 1 table that made every such answer `partial`, and it said what `authority.narrowing: possible` now says. It also put a unit outside the scope into the ledger of a scope defined as the authorized sources, which substitutes one scope for another. So: a narrowing of the scope by the policy is stated by `authority.narrowing` alone and is never a loss entry. `not_permitted` stays a known kind for an operation inside the authorized scope that the policy forbids (for example, opening a sidecar the policy does not let this asker see). It is a function of the query and the effective policy alone, carries no count (so its `quantity` is `unknown`), and names only what the policy lets be named. It is in the group *not examined* of Table 3a-i, because the unit is in scope and was not opened. Round 2 said it "counts as `redacted` does", which would have let `examined: whole` stand over a unit that was never opened; round 3 corrects that. An answer with such an entry therefore states `examined: partial` and `loss.bound: unknown`.

The `budget` kind means a cut in what the answer **names**, of records that were loaded and examined. A read that runs out of `budget.ms` declines; it does not answer in part.

Whether a defect is material is not left to the reader's judgment: every defect of Table 3 on a unit in scope gets its entry. The one exclusion allowed is by coordinates that can be read without the defective content and that place the unit outside the scope, and the exclusion is recorded. An unreadable receipt has no readable `t`, so it is never excluded from a `writer_t` window.

On a drill-down the window "selects nothing" (the `records` member of `parley-vous.query`). There the scope is the records asked for by `(run, seq)`, `coverage.scope` is `records` (a second known value), and `window.axis` is still stated because the window is still recorded.

**Ruled (B2): testimony and assessment are two members.** Today one value, `outcome`, is the reader's reading of several records: it calls a run failed on an `error`, a `startup.failed` or a non-zero `end`, and lets that win over an `end` of `0` (`read/rank.ts`, `runOutcomes`). It becomes two. Round 2 review changed both shapes (adversarial 3, 4; Codex 4, 5): the first transcribes what the reader holds and classifies nothing, and a conflict names no winner.

**Which records count.** A record counts toward either member only if it is a protocol record: its `_schema.id` is the protocol's id for that event (`parley-vous.end`, `parley-vous.error`, `parley-vous.startup.failed`, `parley-vous.warning`), at a version the reader has a schema for, and it is valid under that schema, with one exception: an `end` valid in every member but `status` counts, as `end_unusable`. A tool's own record named `end` or `error` counts for nothing. Today the TypeScript ranking tests the event token alone (`read/rank.ts:174`) and the Rust identity rule falls back to the token when the id is absent (`read/identity.rs`); both are defects T8c fixes, with a fixture for each.

**A record that was read and not interpreted is not a record that is absent (round 3, R1).** A record of the run that carries `parley-vous.end`, `parley-vous.startup.failed` or `parley-vous.error` and was not fully validated (the reader has no schema for its version, or a constraint was left undecided) supports no conclusion, and it is not ignored either. Round 2 let it fall through to `none_in_window`, which would have said that the window holds no terminal record when it holds one this reader could not read. It now has the first row of Table 3b.

```graphql
"What the run's terminal records in the window are, transcribed. The reader classifies nothing here."
type ReportedOutcome @parley_vous_open {
  "Closed. not_interpreted: the window holds a record of the run carrying a protocol terminal id (parley-vous.end, parley-vous.startup.failed) that this reader did not fully validate; nothing is transcribed from it. end: one protocol end, valid. end_unusable: one protocol end whose status fails the end schema (an integer 0 to 255, not 3). startup_failed: one protocol startup.failed. conflicting: copies of the end that differ, or terminal records at two seqs (two ends, or an end and a startup.failed). none_in_window: the window holds no terminal record of the run, interpreted or not; one may exist outside it. A new terminal kind is a change to the specification and a major version of the lens."
  terminal: String! @parley_vous_enum(values: ["not_interpreted", "end", "end_unusable", "startup_failed", "conflicting", "none_in_window"])
  "The end's status, transcribed, when terminal is end."
  code: Int @parley_vous_optional @parley_vous_minimum(value: 0) @parley_vous_maximum(value: 255)
  "When terminal is conflicting: every distinct valid status among the terminal records, ascending. No copy is preferred."
  codes: [Int!] @parley_vous_optional @parley_vous_minItems(value: 1)
  "The terminal record, when exactly one (run, seq) holds it: end, end_unusable, startup_failed, conflicting copies of one end, and not_interpreted when one record is the cause. Absent for none_in_window and for terminal records at two seqs."
  source: RecordRef @parley_vous_optional
}

"What the outcome rule of this lens version establishes from the run's protocol records in the window."
type OutcomeAssessment @parley_vous_open
  @parley_vous_when(path: ["status"], equals: "not_established", guarded: true, require: ["reason"], forbidOtherwise: true) {
  "Closed. succeeded, failed: the rule was applied and yields it. not_established: the rule was applied and yields neither, for the reason given. not_assessed: the reader did not apply the rule, and claims nothing about the records."
  status: String! @parley_vous_enum(values: ["succeeded", "failed", "not_established", "not_assessed"])
  "Present exactly when status is not_established. Reserved-open. Known: records_not_interpreted, no_terminal_in_window, end_status_unusable, records_conflict, tool_defined_status. An unknown reason is read as not_established with no further claim."
  reason: String @parley_vous_optional @parley_vous_minLength(value: 1)
  "The protocol error records the row applied rests on, ascending by seq: at least the one of lowest seq. Present whenever the row applied names a protocol error (Table 3b), absent otherwise. This is the evidence reference for an assessment that reported.source does not carry."
  support: [RecordRef!] @parley_vous_optional @parley_vous_minItems(value: 1)
}
```

**Ruled (round 3, R1): `not_assessed` is a status, not a reason.** Round 2 listed it among the reasons of `not_established` while Table 0a of the RFC called it a status. The two differ in what the reader did. `not_established` says the reader applied the rule and the rule yields neither `succeeded` nor `failed`, which needs a true reason. `not_assessed` says the reader did not apply the rule. Writing the first for the second would report an examination that did not happen. `reported` is transcribed either way.

Which of `code`, `codes` and `source` go with which `terminal`, and `support` with which row, are legal-combinations rules. Round 1 used a `forbid` argument that `@parley_vous_when` does not have, and `forbidOtherwise` lowers to a negation of the whole `require` list, which rejects only all of them together (Codex 6). So each combination is a reader check with a negative fixture per forbidden member, unless T4 shows a lowering that rejects each one.

The rule, as fixed by this lens version. It rests on the specification's own words: §3.4 gives `0` to a command that "completed and succeeded", `2` to one that "failed and reported a structured error", `4` to a failure of protocol output, receipt writing or finalisation; it says any other status is "Tool-owned and documented by the tool", and that a recovered condition "so that the command still succeeded, is a warning (§6), not a terminal error". The first row that applies decides the assessment. `reported` is transcribed from the terminal records alone and is the same whichever row applies:

| The window holds, for the run | `reported` | `assessment` | Today |
| --- | --- | --- | --- |
| A record carrying `parley-vous.end`, `parley-vous.startup.failed` or `parley-vous.error` that the reader did not fully validate | `not_interpreted` when that record carries a terminal id; otherwise as the interpreted terminal records give | `not_established`, `records_not_interpreted` | Not counted, and nothing said |
| Terminal records at two seqs, or copies of the end that differ | `conflicting`, `codes` | `not_established`, `records_conflict` | First copy read wins |
| An end whose status fails the end schema | `end_unusable` | `not_established`, `end_status_unusable` | `undetermined`, same reason |
| An end of `0` and a protocol `error` | `end`, `0` | `not_established`, `records_conflict`; `support` | `failed` |
| An end of `0`, with or without `warning` records | `end`, `0` | `succeeded` | `succeeded` |
| An end of `2` or `4` | `end`, the code | `failed` | `failed` |
| An end with a tool-owned status and a protocol `error` | `end`, the code | `not_established`, `records_conflict`: §3.4 gives a run that reported a structured error `2` (or `4`); `support` | `failed` |
| An end with a tool-owned status (`1`, or `5` to `255`) | `end`, the code | `not_established`, `tool_defined_status`. The protocol defines no meaning for it, and a tool may use `1` for a result such as "differences found" | `failed` |
| A `startup.failed`, no end | `startup_failed` | `failed` | `failed` |
| A protocol `error`, no terminal record | `none_in_window` | **Ruled (U3, A+)**: `failed`; `support` names the error record | `failed` |
| None of the above | `none_in_window` | `not_established`, `no_terminal_in_window` | `undetermined`, `no_end_in_window` |

_Table 3b, round 3. A reader that does not apply the rule writes `not_assessed` and no row. Two rows change today's behaviour beyond the split: an end of `0` beside an error, and a tool-owned status, both of which today say `failed`. The first row is new in round 3._

**Ruled (U3, A+): what the error-without-terminal row establishes.** `reported.terminal: none_in_window` and `assessment.status: failed` stand together and do not contradict each other. The error record is the positive evidence for the assessment, and `support` carries its reference; the missing `end` is evidence of nothing but itself.

| Claim | Established by this row? |
| --- | --- |
| The producer emitted a protocol `error` | Yes: the record named in `support` |
| The protocol's failure rule applies (§3.4, §6: an unrecovered condition is an error) | Yes |
| The producer emitted a terminal record | No |
| The process terminated | No |
| The intended effects did not occur | No |

_Table 3c. The claims of the U3 row._

Spec §3.3 says of a capture with no `end` that "the reader knows the run did not finalise, and nothing more". That sentence is about the missing `end`, and stays true of it. The ruling adds one sentence after it, proposed here and applied with T8c, not by this RFC:

> An `error` record (§6) in such a capture is evidence in its own right that the run reported an unrecovered failure. It is not evidence that the process terminated, or of which effects occurred.

The reported outcome is never rewritten to match the assessment, and the assessment never reaches back into `reported`. The fold compares `reported.terminal`, `reported.code`, `reported.codes`, `assessment.status` and `assessment.reason`, never `source` or `support`, so two runs with equal testimony still fold. Ranking uses `assessment.status` under the change views only, as the outcome is used today; no other view uses either member.

Spec §3.3 also says a reader holding both a delivered `end` and a different actual exit status of the process must report the disagreement. The lens reads records and never holds an exit status, so that obligation lives with the component that captured the process: the doctor on a captured run (T9), not the lens.

### `parley-vous.query`

`authority` (required), `window.axis` (required), `asker.on_behalf_of` (optional, recorded as asserted). Round 2 review (adversarial 10, Codex 12) separates the requested context from the effective one:

```graphql
"The context the caller asked for, on parley-vous.query. Never a statement of what was applied."
type RequestedAuthority @parley_vous_open
  @parley_vous_when(path: ["source"], equals: "named", guarded: true, require: ["policy"], forbidOtherwise: true) {
  "Closed. named: the caller named a policy. none: the caller named none, and the read is refused. There is no defaulted value: nothing applies a policy the caller did not select (round 3, U2)."
  source: String! @parley_vous_enum(values: ["named", "none"])
  policy: PolicyRef @parley_vous_optional
}
```

The lens's `authority` (Table 2) is the effective context: the policy the host applied, with its `disclosure` and `narrowing`. `narrowing` and `disclosure` are never on the query, where the requester cannot know them. `window.axis` keeps today's `QueryWindow` meaning under the name `writer_t`: POSIX milliseconds, both ends inclusive, `0` the start of history, `to` at least `from`, records with no usable `t` outside every window (and in `loss.by`, Table 3), and a run belongs to the window by its records, so a run may be partly in it (Codex 17).

**Ruled (U2, C): every read selects its policy explicitly.** This supersedes the default-policy part of B7(iii). Round 2 let the command apply `local-user` when the caller named none, in a "trusted local context". The owner ruled that no component can infer such a context from the fact that a command was launched: an agent or a service can launch it, a subprocess inherits its environment, and a local read can be relayed. So:

- Neither the command nor the library has a default policy. A read that names none is refused, with a typed refusal, before any source is listed or opened (OG-51). Where the reading run records its query, the record says `source: none`. No lens is written.
- The refusal is an ordinary protocol `error` of the reading run, with the code `authority.policy_required` (the code is a proposal; that the refusal is typed and precedes acquisition is the ruling). A policy id the reader does not implement is refused the same way, with `authority.policy_unsupported`.
- Selecting a policy is a selection and nothing more. Naming `local-user` does not authenticate anyone, delegate anything or grant authority; the host must still establish that the policy applies, by its configuration, and a read under a policy the host cannot establish as applicable is refused before acquisition (`authority.policy_not_applicable`). Operating-system permission to read a file is an upper bound on access and never stands in for the selection.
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

On the descriptor: optional `from: OccurrenceRef` and optional `origin`, mutually exclusive by `@parley_vous_exclusive`, as `sha256` and `error` are. `origin` is reserved-open, not a `const` (Codex 16): known value `external`; a reader that does not know the value reads the origin as unstated. On `receipt.inputs`: optional `inv_derivation` (same rule as the head) and optional `complete` (same closed set as `inputs_complete`). Spec §2.2 makes `receipt.inputs` the one finalisation of the run's inputs, so `complete` is stated there once; round 1's "the last statement wins" is withdrawn (Codex 17).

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
  "The run's claim about its write footprint so far. Closed: claimed_complete, known_partial, unknown."
  complete: String! @parley_vous_enum(values: ["claimed_complete", "known_partial", "unknown"])
}
```

`complete` speaks for writes and deletes at the paths the run names. It does not cover what Observer Geometry II calls anchors (things that had to stay as they were), or dependencies on absence, which the message cannot state. So `claimed_complete` is not a footprint authority in that paper's sense and must not be used as one. A run may emit the record more than once; each record's `complete` speaks for every output stated in that record and the ones before it, and the run's claim is the last record's. A run that emits none has stated nothing about its outputs: that is `unknown`, not "no writes". Whether a run with no record and a clean `end` may be read as having an empty footprint: no.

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
  phase: String! @parley_vous_enum(values: ["intended", "observed"])
  "intended: the retention policy's id, version and parameters, as PolicyRef plus a JSONObject of parameters. Absent on observed."
  policy: RetentionPolicy @parley_vous_optional
  "intended: reserved-open. Known: repository-receipts, state-receipts, history. An unknown value: every claim about the subjects is unknown."
  custody: String @parley_vous_optional @parley_vous_minLength(value: 1)
  "intended: the subjects by name, or, under a policy that records counts only, absent with subject_count present."
  subjects: [RetentionSubject!] @parley_vous_optional @parley_vous_minItems(value: 1)
  subject_count: Int @parley_vous_optional @parley_vous_minimum(value: 1) @parley_vous_maximum(value: 9007199254740991)
  "intended: how far this record was persisted before the transition, as the writer's procedure, not an observed fact. Reserved-open. Known: written (Table 5c). An unknown value, and absence, are read as unknown. Covers the receipt copy."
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

Which members go with which phase, and names against counts, are reader checks with a negative fixture for each forbidden member, for the reason given under `ReportedOutcome` (Codex 6: round 1 repeated a directive that is not declared `repeatable`, and `forbidOtherwise` rejects only all the listed members together). `RetentionPolicy` is `{policy: PolicyRef, parameters: JSONObject}`.

The Editor's edition has the outcomes `removed` and `failed`. They are replaced by what the remover observed, because the record is the remover's own testimony. `of` is a `RecordId`, so a later run can settle an intention an interrupted run left.

**The lookup, by part (adversarial 9; round 3, U5).** Round 2 matched a subject "with bytes equal to the subject's `id`". The owner found the flaw: a receipt's commitment identifies the receipt file's bytes and nothing else. It does not identify the sidecars, so it cannot decide whether the bundle is gone. A subject is therefore looked for part by part, and the bundle's outcome is derived from its parts.

| Subject kind | Part | Looked for at | It is this subject's part when |
| --- | --- | --- | --- |
| `receipt` | `receipt` | The receipt file's own name, and the quarantine name retention gives it (`.retention-<token>-<stem>.held`) | Its bytes equal the subject's `id`, where one is recorded; any file at those names, where none is |
| `receipt` | `sidecars` | The sidecar directory's own name, and its quarantine name (`.retention-<token>-<stem>-<owner>.sidecars`) | A directory is there. No commitment covers it: the record identifies it by name alone and claims nothing about its contents |
| `segment` | `segment` | The segment's name within the custody | Its bytes equal the subject's `id`, where one is recorded; any file at that name, where none is |

_Table 5b. The parts of a subject. The quarantine names are those of `write/retain.rs`. The part names are reserved-open; an outcome for a part the reader does not know is read as `unknown`._

Each part gets one of three results: `observed_present` (found, by the rule above), `observed_absent` (looked for at every name and not found), `unknown` (the look failed or could not be made). The subject's `outcome` is derived and never chosen: `observed_present` when any part is; `observed_absent` when every part is; `unknown` otherwise. So a bundle whose receipt is gone and whose sidecars remain is `observed_present`, with the receipt part `observed_absent`, and is never reported wholly absent (OG-62). A file later recreated under the receipt's name with other bytes is not the subject's part; a directory recreated under the sidecar name cannot be told from the original and is reported present.

`observed_absent` says the part was not there when this pass looked. It does not say which operation removed it, or that this pass did.

**Ruled (A2), with U1 and U5 (round 3): the pass, in order, in the Rust core.**

1. Take the directory's retention lock (`.retention.lock`), by an exclusive create, for receipt retention and, new, for history-segment retention, which takes no lock today (`write/history/retain.rs`). The file is the **recovery anchor**: it holds the acting run's id, the custody and file name of that run's receipt, and `recovers`, the `(run, seq)` of each intent the pass will settle for an earlier one (empty for a pass that recovers nothing). It is written whole, at creation, before anything else, and is never rewritten. The proposal the owner approved had the anchor hold the `(run, seq)` of the pass's own intended record. It holds the run and the receipt instead, for one reason: a pass that recovers appends settlements before its own intent, so it cannot state that `seq` when the anchor is written, and the anchor is never rewritten. The intent is still found without a scan of the history, by step 1 of recovery below. The lock excludes other passes. It does not exclude a running writer: spec §5.1 defines no such lock and accepts the window, by the owner's ruling of 2026-12-04, and this does not change that.
2. Append the `intended` record to the acting run's receipt.
3. Make the transition: today's steps, the sidecars aside, the receipt aside, the receipt deleted, the sidecars deleted.
4. Look, by the rule above.
5. Append the `observed` record. Today the writer records its `receipt.step` after releasing the lock (`write/run.rs`); that order changes (Codex 1).
6. Release the lock, by removing the anchor.

A failed, partial or uncertain write of the anchor at step 1, or append at step 2, stops the pass before step 3: nothing is changed, and the run closes with status `4` (spec §5.4). A failed append at step 5 leaves the transition made and unsettled: the anchor stays, the run closes with `4`, and recovery settles it. The §5.1 rules stay: only the program's own receipts, an incomplete receipt only after 24 hours unmodified.

**Ruled (U1, A+): process-crash consistency, and no more.** This narrows the round 2 ruling that the intent be durable. `persisted: written` means the complete record was handed to the operating system by a write that reported success, with nothing left in a buffer of the process. It does not mean the bytes reached stable storage.

| Failure | What the first release guarantees |
| --- | --- |
| None (the pass completes) | The intent precedes the first change; the look precedes the unlock |
| The process stops at any step | The anchor and the intent are found by recovery; custody is unsettled and recoverable |
| The operating system crashes | Not established |
| Power is lost | Not established |
| The storage fails | Not established |

_Table 5c. The failure model of the first release._

After a failure outside the model, the store may hold the change and not the record of the intent. A state found with no `intended` record is `unknown` custody, never a witnessed removal (OG-53). No documentation, help text or package description calls retention power-loss-safe, or durable without this qualification (OG-49 covers the release surface). `persisted` is reserved-open with the one known value `written`; a reader that does not know a value reads it as `unknown`, and absence means `unknown`. A later `synced` level needs its own specification (a sync operation on the filesystem port, and a change to §5.4); whether adding it is a minor version depends on this grammar and its fallback being released as they stand here, which T11 must show with a fixture carrying a value no reader knows. The owner corrected one argument of round 2: that no test can simulate power loss is not a reason against syncing, since the order of calls and the handling of a failed sync can be tested. The reason is that the first release does not need the wider contract.

**Ruled (U5, A+): recovery, as a state machine.** An interrupted pass leaves its anchor. Nothing infers abandonment from the anchor's age: a pass that finds `.retention.lock` does nothing, recovery included, as today. Abandonment is established by the documented procedure alone: an operator who has confirmed that no pass is running in the directory (the checks of `write/retain.rs`, "Removing an abandoned lock") moves the file to `.retention.lock.abandoned.<run>`, where `<run>` is the run id the anchor holds. The procedure moves the anchor; it no longer deletes it. The name is unique to the run, so one abandoned anchor never replaces another.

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
    Recovering --> Retired: no unsettled intended record in the anchor's receipt
    Recovering --> Retired: a settlement of the intent is found
    Recovering --> Resettled: look only, observed record appended
    Resettled --> Retired: abandoned anchor removed
    Recovering --> Abandoned: recovery stops, both anchors kept
    Retired --> [*]
```

_Figure 1. One intent, from anchor to settlement. Recovery makes no change to a subject._

A pass that takes the lock and finds abandoned anchors in the directory recovers every one of them, oldest run first, before it writes an intent of its own. Its own anchor, written at step 1, names the run it is and lists the intents it is about to settle (`recovers`, the `(run, seq)` of each), so that if it stops too, its settlements can be found. For each abandoned anchor:

1. **Find the intent.** Read the one receipt the anchor names. The intent is the `intended` record of the anchor's run for this custody that no `observed` record in that receipt settles. The lock admits one pass at a time, so a run has at most one such record per custody. If there is none, no change was made under the failure model above: the anchor is retired with no settlement, and nothing is concluded about any subject. If the receipt cannot be read, the anchor stays, nothing is retired, and the pass makes no change in the directory.
2. **Find a settlement.** Step 1 has shown the intent's own receipt holds none (a pass that stopped after step 5 and before step 6 left one there, and its anchor is retired by step 1). So look for an `observed` record whose `of` names the intent in the receipt of any anchor, abandoned or held, whose `recovers` names the intent (an earlier recovery stopped after settling). If one is found, no second settlement is written, and the anchor is retired.
3. **Otherwise settle.** Look, by Table 5b, for every subject of the intent, and append an `observed` record, with `of` naming the intent, to the recovering run's receipt. Then retire the anchor.

Retiring an anchor removes the abandoned anchor file, and happens only after its settlement is found or written. The search of steps 1 and 2 reads the receipts that anchors name and no others, so it is bounded by the number of anchors in the directory and not by the history.

The invariants, each a case of OG-56:

- An anchor is written before any change and is never overwritten, by its own pass or a later one.
- Recovery holds the lock before it reads an abandoned anchor.
- A settlement that exists is recognized, wherever the pass or an earlier recovery stopped.
- Recovery repeated any number of times, stopped at any step, makes no change to a subject and leaves at most one settlement per intent.
- Recovery only looks. It does not finish the interrupted deletion and does not restore a part. A pass that goes on to delete or restore what an interrupted pass left under quarantine names does so as a pass of its own, with its own `intended` record first.
- A settlement written by recovery says what was observed at recovery. It does not say the interrupted pass removed anything.

**Ruled (B9): exact subjects; custody apart from disclosure.** The `intended` record names each subject exactly, in the acting run's receipt, which is custody. A retention policy may instead record counts only (`subject_count`, and the three outcome counts), and then the custody claims narrow: no particular receipt's removal can be established from that record, and a reference to one resolves `unknown`.

What a reader discloses from a retention record is a projection under C4 and C11, decided by the effective policy alone:

- An observer authorized for every subject, under a policy that restricts what is shown, may be shown counts in place of names.
- An observer not authorized for some subject is shown nothing about that subject: no name, and no count that includes it. Round 1's "a `redacted` loss entry and a count" is withdrawn, because the count would change with evidence outside the observer's authorized surface (adversarial 1). A reference from such an observer to an unauthorized removed target resolves as a target that never existed would (Δ25, OG-48).

The record also discloses on its writer's own channels. Each subject carries a run id, which carries its creation time, so deleting reader receipts for privacy (#435) can leave an index of when the deleted queries ran (adversarial 8). So: a retention record is written only to channels on which every one of its subjects could itself be disclosed, and never to the shared stream unless each subject could be; where that cannot hold, the policy records counts only.

### `parley-vous.history.transform`

| Member | Form | Notes |
| --- | --- | --- |
| `losses.known` | Required string. Closed: `declared`, `unknown`, `withheld` | `unknown` is what a writer states for a transform that declares nothing. `withheld` is for a transform whose contract forbids describing its losses; which of the three is written is fixed by the transform's contract, not by whether a given line lost anything |
| `losses.entries[]` | Required exactly when `declared`; may be empty | Each `{pointer, effect}`: a JSON Pointer template and `removed` or `narrowed` (reserved-open) |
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

**The framing test.** Round 1 read only the first and last lines, and let a file with a second run's records or a second `end` between them have an identity. The Editor's edition says, in C9: "Reject trailing bytes or extra records for this identity contract." So round 1 weakened it, and the test now reads every line (Codex 11). A file passes when:

1. It is not empty and its last byte is LF.
2. Its first line is a protocol `receipt.head`: valid by the line rules (spec §1.5), `_schema.id` exactly `parley-vous.receipt.head` at a version the reader has a schema for, with a string `run`.
3. Its last line is a protocol `end` by the same rule (`parley-vous.end`), with the head's `run`.
4. Every line between is a JSON object whose `run` equals the head's, and none of them is a protocol `end`.

A file that fails any step has no `receipt-bytes/1` identity and may have an `artifact-bytes/1` one. A byte-order mark fails step 2; a tool's own record named `end` fails step 3; a second run's record or a second protocol `end` fails step 4. A blank line, a line that is not a JSON object, a gap in `seq` or a record that fails its own schema is validation, not framing, and is decided separately: such a file has an identity and is ineligible wherever validation is required. An `end` whose `status` fails its schema passes step 3 (the schema check of steps 2 and 3 is on `_schema` and `run` only), and is a validation failure. There is no length limit on any line here.

Identity eligibility, the digest, structural validity and reuse eligibility are four outputs, and T15 publishes all four for every file of OG-45, including a schema-invalid `end` and a valid `end` longer than retention's tail read.

The test is not the one retention uses. Retention's completeness check (`write/retain/candidates.rs`) reads a bounded tail and checks the terminal line's schema; it decides whether a receipt may be deleted, which is a different question, and it stays as it is.

**A commitment names bytes, not a copy.** A verbatim copy of a receipt in another directory, a capsule or a store has the same `receipt-bytes/1` identity; that is what makes the identity independent of location. Two copies are told apart by where they are held (a source in the manifest, a custody in a retention record), never by the commitment.

What the existing spec already settles, so that nothing here is left to an implementation:

- **Only LF ends a line** (§1.4; `read/lines.ts`). A CR before the LF is whitespace inside the line's JSON text and is hashed as stored. Nothing is normalised.
- **Nothing follows `end`** (§3.3, §5.1), and a final line with no LF is ignored (§5.4). So "trailing bytes" has one meaning: a file whose last line is not a newline-terminated `end` is incomplete and has no `receipt-bytes/1` identity.
- **The framing test is not retention's.** Round 1 said it was; see above.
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

"One unit a listing showed. One shape for the three kinds, so that no union is needed."
type ManifestEntry @parley_vous_closed
  @parley_vous_when(path: ["kind"], equals: "receipt", guarded: true, require: ["id"])
  @parley_vous_when(path: ["kind"], equals: "artifact", guarded: true, require: ["copy", "id"])
  @parley_vous_when(path: ["kind"], equals: "defect", guarded: true, require: ["code"]) {
  kind: String! @parley_vous_enum(values: ["receipt", "artifact", "defect"])
  "The key of the source it was listed in."
  source: String! @parley_vous_minLength(value: 1)
  "Its name within that source, relative, as listed. Not an absolute path."
  unit: String! @parley_vous_minLength(value: 1)
  copy: String @parley_vous_optional @parley_vous_enum(values: ["incomplete", "segment", "projected"])
  code: String @parley_vous_optional @parley_vous_enum(values: ["unavailable", "invalid"])
  id: Commitment @parley_vous_optional
}
```

The directive repeated on `ManifestEntry` is not declared `repeatable` today (Codex 6), and the members forbidden for each kind are not stated by it; both are reader checks until T15 shows otherwise. `@parley_vous_closed` makes an unknown member invalid; it does not by itself change a digest (Codex 10). It is chosen because the manifest is a canonical format, not a message: spec §4.5's rule that objects are open applies to messages, and a later manifest with other members is a new domain, `evidence-set/2`, never an extension of this one. Whether the pinned generator keeps a type that no message refers to, and emits code for it, was not checked; T15 finds out, and if it does not, the owner decides what follows, not the task. The declaration fixes the members and their order; it does not fix the bytes. Member order, sorting, escaping and duplicates are the rules below, which no SDL directive expresses.

**Membership (Codex 9).** Round 1's entries carried no source, so two equal receipts in two sources were a duplicate that stopped the encoding, and two receipts swapped between sources gave one manifest. Now:

- The population is every unit the listing of the authorized sources showed, before any window is applied, plus each sidecar that failed to resolve. It is fixed before loading.
- Each entry names its `source` key and its `unit`. A relative name within a source is part of the evidence's identity; an absolute path, a host name or any other locator is not, and does not enter.
- A unit name that is not valid UTF-8 cannot be encoded. The manifest is then not built, and the lens says `identity: unidentified`.
- The members and order of each entry are `kind`, `source`, `unit`, then `copy`, `code` or `id` as the kind requires, in that order.

1. The manifest is one JSON object in UTF-8, with no byte-order mark, no whitespace outside strings and no trailing newline.
2. The only values are objects, arrays and strings. No number, boolean or `null` appears. A quantity is a string matching `0|[1-9][0-9]*`.
3. An object's members appear in the order this contract lists them. An optional member with nothing to state is omitted. `unknown` is always a written value, never an omission.
4. A string escapes `"` as `\"`, `\` as `\\`, U+0008 as `\b`, U+0009 as `\t`, U+000A as `\n`, U+000C as `\f`, U+000D as `\r`, and any other code point below U+0020 as `\u00` and two lowercase hex digits. Every other code point is written as itself in UTF-8. Nothing is normalised. A string holding an unpaired surrogate cannot be encoded, and the manifest is not built.
5. `entries` is sorted ascending by comparing the entries' encoded bytes as unsigned bytes, a proper prefix first. This is not a string comparison in any language's native order (vector V5).
6. Two entries with equal bytes cannot come from one listing, since a source lists a name once; if they arise, the manifest is not built and the lens says `identity: unidentified`. Two entries for one `(source, unit)` that differ (a listing that showed the name and a read that found other bytes) are both kept: they are conflicting evidence, and the manifest records that.

```text
{"manifest":"evidence-set/1","sources":[…],"inventory":…,"stable":…,"entries":[…]}
```

| Member | Value |
| --- | --- |
| `sources` | Each `{"key":…,"kind":…,"location":…}`, sorted as rule 5. The lens's `evidence.sources` carries the same keys |
| `inventory` | `established` or `unknown`, as `coverage.inventory` |
| `stable` | `stable`, `unstable` or `unknown`, as `evidence.stable` |
| `entries` | One per unit acquired or found missing |

_Table 8. The manifest's members, in order._

| Entry | Members, in order |
| --- | --- |
| A complete receipt | `{"kind":"receipt","source":…,"unit":…,"id":{"over":"receipt-bytes/1","alg":"sha256","hex":…}}` |
| Another file acquired | `{"kind":"artifact","source":…,"unit":…,"copy":…,"id":{"over":"artifact-bytes/1","alg":"sha256","hex":…}}`, `copy` being `incomplete`, `segment` or `projected` |
| A unit that could not be acquired | `{"kind":"defect","source":…,"unit":…,"code":…}`, `code` being `unavailable` or `invalid` |

_Table 9, round 2. The three entry kinds._

What does not enter the manifest: a sidecar file that resolved (the receipt's `sidecar` record commits to it; one that did not resolve is a `defect` entry), a schema document, an absolute path or any other locator, and the read's own receipt, which is still being written and which a read never answers itself with.

The manifest binds what was held, not what was asked. The query, the policy, the reader's version, the budget and the fold are the plan, and they are on the lens. Two lenses with one `evidence.id` and different plans are different observations (OG-31).

A basic reader may always write `identity: unidentified`. Building the manifest means hashing every file the read loads, which the shipped reader already reads whole.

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
- **Round 2 shapes.** `ReportedOutcome`, `OutcomeAssessment`, `RequestedAuthority`, `EvidenceManifest`, `EvidenceSource`, `ManifestEntry`, the retention record and Tables 1b, 1c, 3, 3a, 3b and 5a were rewritten on 2026-12-07 after the second review round, which read the version before them. No reviewer has read these.
- **Round 3 shapes.** `validation.unvalidated`, the terminal `not_interpreted`, the status `not_assessed`, `support`, `RetentionPartOutcome`, the recovery anchor and its procedure, the refusal codes of `RequestedAuthority`, Tables 1d, 3a-i to 3a-iii, 3c, 5b and 5c, and the proposed sentence for spec §3.3 were written on 2026-12-08 to apply the round 3 rulings. The rulings fix what each must achieve; these shapes and names are this file's proposals for achieving it, and the third review round is the first to read them.
- **The anchor is a file, not a message.** Its content is specified in prose above and has no SDL type. Whether it should have one, so that the generated code reads and writes it, is for T11.
