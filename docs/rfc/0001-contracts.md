# RFC 0001: field-level proposals and identity contracts

Status: **proposal for review**, 2026-12-07. Nothing here is applied. No SDL, schema, spec text or code has changed. This is deliverable 4 of the reconciliation assignment for [RFC 0001](0001-observer-geometry-compatibility-and-evidence-semantics.md): the exact shapes and encodings the RFC's rules need, checked against `spec/parley-vous.graphql` and `spec/parley-vous-v0.3.md` at `origin/main` `e0551efa`.

**Round 2, 2026-12-07.** The owner ruled on every choice this file marked open; each note now says **Ruled** and states the ruling as applied. Where applying a ruling raised a further question, the note says **Open (U1)**, **(U2)** or **(U3)**, and the question is in the [decisions file](0001-decisions.md#open-after-round-2). The owner approved the encoding direction, not these exact rules: they are still for review.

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
| `evidence.identity` | Required string | Closed: `identified`, `unidentified`, `withheld` | `id` required exactly when `identified`; `@parley_vous_when` can state this. `identified` names the reader's manifest, not the evidence: equal ids do not show that two unreadable files were the same file. Which of the three is written is fixed by the policy, never by what was found |
| `evidence.id` | `Commitment` | n/a | `over` is `evidence-set/1` |
| `evidence.stable` | Required string | Closed: `stable`, `unstable`, `unknown` | `stable` needs a named snapshot mechanism, and the first release defines none, so a first-release reader MUST write `unknown` |
| `evidence.sources[]` | Required list of `{key, kind, location}` | Reserved-open: `kind` is `receipts` or `history`; `location` is `repository`, `state` or `configured` | Logical tokens, never paths; `key` as in the manifest (Table 8). An unknown token is read as "a source this reader cannot describe" |
| `coverage.scope` | Required string | Reserved-open. Known: `window`, `records` | `window` means the authorized sources, cut by the lens's window on its axis. Stated before loading, never derived from what loaded. A reader that does not know the value treats `coverage` as `unknown` throughout |
| `coverage.basis` | Required string | Reserved-open. Known: `listing` | What the inventory rests on. `listing`: the sources were enumerated once, at acquisition. A listing shows what was there when it ran. It is not a witness that nothing else existed, so every posture below is relative to it. A reader that does not know the value treats `inventory` as `unknown` |
| `coverage.inventory` | Required string | Closed: `established`, `unknown` | `established` means every authorized source was enumerated without an enumeration error, on the stated basis |
| `coverage.examined` | Required string | Closed: `whole`, `partial`, `unknown` | Decided by Table 3a and nothing else. `unknown` when the inventory is: `partial` would claim a known gap. **Open (U4)**: whether `whole` is reachable while `stable` is `unknown` |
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
| `record.unknown_pair`, `record.number_undecided` | `load.defects`; reported as partial | No loss entry: the record is read. Validation is its own dimension (C10). This is the one row with no entry, and OG-06 tests that it has none |

_Table 3. Each load defect and its disposition. An operating-system refusal to open a file is `unavailable`. A unit outside the authorized scope is never a loss entry (see `not_permitted` below)._

How `coverage` and `loss.bound` follow from the rest. The first row that applies decides:

| Condition | `coverage.inventory` | `coverage.examined` | `loss.bound` |
| --- | --- | --- | --- |
| An authorized source could not be enumerated | `unknown` | `unknown` | `unknown` |
| An entry of kind `unavailable`, `invalid`, `conflicting`, `not_retained` or `unknown`, any of them with `quantity: unknown` | `established` | `partial` | `unknown` |
| An entry of kind `unavailable`, `invalid`, `conflicting` or `not_retained`, all exact | `established` | `partial` | `count_only` |
| An entry of kind `budget`, `folded`, `filtered` or `redacted` with `quantity: unknown` | `established` | `whole` | `unknown` |
| Only `budget`, `folded`, `filtered` or `redacted` entries, all exact | `established` | `whole` | `count_only` |
| `by` is empty | `established` | `whole` | `none_in_scope` |

_Table 3a, round 2. `whole` with `count_only` means every unit in scope was examined and the answer still names fewer than it examined. Kinds that say a unit in scope could not be examined (first group) make `examined` `partial`; kinds that say the answer is coarser than what was examined (second group) do not. Every `whole` in this table is subject to U4._

**Open (U4): `whole` while the snapshot is unestablished.** The Editor's edition says, in C2: "An unreadable expected receipt, a possibly relevant quarantine, or an unestablished snapshot prevents a whole-scope claim." Every first-release lens states `stable: unknown`, so read as written, no first-release lens may say `whole`, and so none may say `none_in_scope`. Round 1's table allowed both, which weakened that sentence without saying so (Codex round 2, 14). Two readings:

- a. As written. A first-release lens's best postures are `examined: unknown`, never `whole`, and `loss.bound: count_only` or `unknown`. The rows marked `whole` above write `unknown` instead.
- b. Relative to the basis. `whole` is stated relative to `coverage.basis`, which is on the wire: under `listing` it says every unit the listing showed was examined, and claims nothing about a unit a listing cannot show (OG-35). The Editor's sentence then binds a claim relative to a snapshot basis, which the first release does not define.

Recommended: b. Option a makes the decision table's best rows unreachable, so a consumer cannot tell a clean read from a lossy one. Option b narrows the Editor's sentence, which is the owner's to do.

**`not_permitted` (adversarial round 2, 2).** Round 1 had the entry present in every answer under a policy that can narrow, with no count. Under row 2 of the round 1 table that made every such answer `partial`, and it said what `authority.narrowing: possible` now says. It also put a unit outside the scope into the ledger of a scope defined as the authorized sources, which substitutes one scope for another. So: a narrowing of the scope by the policy is stated by `authority.narrowing` alone and is never a loss entry. `not_permitted` stays a known kind for an operation inside the authorized scope that the policy forbids (for example, opening a sidecar the policy does not let this asker see). It is a function of the query and the effective policy alone, carries no count, names only what the policy lets be named, and counts as `redacted` does in Table 3a.

The `budget` kind means a cut in what the answer **names**, of records that were loaded and examined. A read that runs out of `budget.ms` declines; it does not answer in part.

Whether a defect is material is not left to the reader's judgment: every defect of Table 3 on a unit in scope gets its entry. The one exclusion allowed is by coordinates that can be read without the defective content and that place the unit outside the scope, and the exclusion is recorded. An unreadable receipt has no readable `t`, so it is never excluded from a `writer_t` window.

On a drill-down the window "selects nothing" (the `records` member of `parley-vous.query`). There the scope is the records asked for by `(run, seq)`, `coverage.scope` is `records` (a second known value), and `window.axis` is still stated because the window is still recorded.

**Ruled (B2): testimony and assessment are two members.** Today one value, `outcome`, is the reader's reading of several records: it calls a run failed on an `error`, a `startup.failed` or a non-zero `end`, and lets that win over an `end` of `0` (`read/rank.ts`, `runOutcomes`). It becomes two. Round 2 review changed both shapes (adversarial 3, 4; Codex 4, 5): the first transcribes what the reader holds and classifies nothing, and a conflict names no winner.

**Which records count.** A record counts toward either member only if it is a protocol record: its `_schema.id` is the protocol's id for that event (`parley-vous.end`, `parley-vous.error`, `parley-vous.startup.failed`, `parley-vous.warning`), at a version the reader has a schema for, and it is valid under that schema, with one exception: an `end` valid in every member but `status` counts, as `end_unusable`. A tool's own record named `end` or `error` counts for nothing. Today the TypeScript ranking tests the event token alone (`read/rank.ts:174`) and the Rust identity rule falls back to the token when the id is absent (`read/identity.rs`); both are defects T8c fixes, with a fixture for each.

```graphql
"What the run's terminal records in the window are, transcribed. The reader classifies nothing here."
type ReportedOutcome @parley_vous_open {
  "Closed. end: one protocol end, valid. end_unusable: one protocol end whose status fails the end schema (an integer 0 to 255, not 3). startup_failed: one protocol startup.failed. conflicting: copies of the end that differ, or terminal records at two seqs (two ends, or an end and a startup.failed). none_in_window: the window holds no terminal record of the run; one may exist outside it. A new terminal kind is a change to the specification and a major version of the lens."
  terminal: String! @parley_vous_enum(values: ["end", "end_unusable", "startup_failed", "conflicting", "none_in_window"])
  "The end's status, transcribed, when terminal is end."
  code: Int @parley_vous_optional @parley_vous_minimum(value: 0) @parley_vous_maximum(value: 255)
  "When terminal is conflicting: every distinct valid status among the terminal records, ascending. No copy is preferred."
  codes: [Int!] @parley_vous_optional @parley_vous_minItems(value: 1)
  "The terminal record, when exactly one (run, seq) holds it: end, end_unusable, startup_failed, and conflicting copies of one end. Absent for none_in_window and for terminal records at two seqs."
  source: RecordRef @parley_vous_optional
}

"What the outcome rule of this lens version establishes from the run's protocol records in the window."
type OutcomeAssessment @parley_vous_open
  @parley_vous_when(path: ["status"], equals: "not_established", guarded: true, require: ["reason"], forbidOtherwise: true) {
  "Closed: succeeded, failed, not_established."
  status: String! @parley_vous_enum(values: ["succeeded", "failed", "not_established"])
  "Reserved-open. Known: no_terminal_in_window, end_status_unusable, records_conflict, tool_defined_status, not_assessed. An unknown reason is read as not_established with no further claim. not_assessed: the reader did not apply the rule (it claims nothing about the records)."
  reason: String @parley_vous_optional @parley_vous_minLength(value: 1)
}
```

Which of `code`, `codes` and `source` go with which `terminal` is a legal-combinations rule. Round 1 used a `forbid` argument that `@parley_vous_when` does not have, and `forbidOtherwise` lowers to a negation of the whole `require` list, which rejects only all of them together (Codex 6). So each combination is a reader check with a negative fixture per forbidden member, unless T4 shows a lowering that rejects each one.

The rule, as fixed by this lens version. It rests on the specification's own words: §3.4 gives `0` to a command that "completed and succeeded", `2` to one that "failed and reported a structured error", `4` to a failure of protocol output, receipt writing or finalisation; it says any other status is "Tool-owned and documented by the tool", and that a recovered condition "so that the command still succeeded, is a warning (§6), not a terminal error". The first row that applies decides:

| The window holds, for the run | `reported` | `assessment` | Today |
| --- | --- | --- | --- |
| Terminal records at two seqs, or copies of the end that differ | `conflicting`, `codes` | `not_established`, `records_conflict` | First copy read wins |
| An end whose status fails the end schema | `end_unusable` | `not_established`, `end_status_unusable` | `undetermined`, same reason |
| An end of `0` and a protocol `error` | `end`, `0` | `not_established`, `records_conflict` | `failed` |
| An end of `0`, with or without `warning` records | `end`, `0` | `succeeded` | `succeeded` |
| An end of `2` or `4` | `end`, the code | `failed` | `failed` |
| An end with a tool-owned status and a protocol `error` | `end`, the code | `not_established`, `records_conflict`: §3.4 gives a run that reported a structured error `2` (or `4`) | `failed` |
| An end with a tool-owned status (`1`, or `5` to `255`) | `end`, the code | `not_established`, `tool_defined_status`. The protocol defines no meaning for it, and a tool may use `1` for a result such as "differences found" | `failed` |
| A `startup.failed`, no end | `startup_failed` | `failed` | `failed` |
| A protocol `error`, no terminal record | `none_in_window` | **Open (U3)**: `failed` proposed | `failed` |
| None of the above | `none_in_window` | `not_established`, `no_terminal_in_window` | `undetermined`, `no_end_in_window` |

_Table 3b, round 2. Two rows change today's behaviour beyond the split: an end of `0` beside an error, and a tool-owned status, both of which today say `failed`._

The reported outcome is never rewritten to match the assessment, and the assessment never reaches back into `reported`. The fold compares `reported.terminal`, `reported.code`, `reported.codes`, `assessment.status` and `assessment.reason`, never `source`, so two runs with equal testimony still fold. Ranking uses `assessment.status` under the change views only, as the outcome is used today; no other view uses either member.

Spec §3.3 also says a reader holding both a delivered `end` and a different actual exit status of the process must report the disagreement. The lens reads records and never holds an exit status, so that obligation lives with the component that captured the process: the doctor on a captured run (T9), not the lens.

### `parley-vous.query`

`authority` (required), `window.axis` (required), `asker.on_behalf_of` (optional, recorded as asserted). Round 2 review (adversarial 10, Codex 12) separates the requested context from the effective one, so that a default is never recorded as a request:

```graphql
"The context the caller asked for, on parley-vous.query. Never a statement of what was applied."
type RequestedAuthority @parley_vous_open
  @parley_vous_when(path: ["source"], equals: "named", guarded: true, require: ["policy"], forbidOtherwise: true) {
  "Closed. named: the caller named a policy. defaulted: the caller named none and the reader applied its default (only where U2 allows one). none: the caller named none and there was no default; the read is refused."
  source: String! @parley_vous_enum(values: ["named", "defaulted", "none"])
  policy: PolicyRef @parley_vous_optional
}
```

The lens's `authority` (Table 2) is the effective context: the policy the host applied, with its `disclosure` and `narrowing`. `narrowing` and `disclosure` are never on the query, where the requester cannot know them. `window.axis` keeps today's `QueryWindow` meaning under the name `writer_t`: POSIX milliseconds, both ends inclusive, `0` the start of history, `to` at least `from`, records with no usable `t` outside every window (and in `loss.by`, Table 3), and a run belongs to the window by its records, so a run may be partly in it (Codex 17).

**Ruled (B7), with one part open (U2).** A default is not a grant. The `parley-vous` command writes `source: defaulted` and applies `local-user` when the caller named no policy, and only where U2 allows a default. The library has no default: a call with no authority is refused before anything is listed or opened (OG-51), and a policy id the library does not implement is refused the same way. Requiring authentication of the effective principal is the policy's (D9); round 1's sentence that every policy but `local-user` must authenticate went further than D9 and is withdrawn (Codex 12). A shared reader with no established authority policy refuses. What makes a context trusted is U2.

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
  "receipt-bytes/1 for a complete receipt, artifact-bytes/1 for an incomplete one or a segment. Absent when the bytes could not be read before the transition, or when the policy omits it."
  id: Commitment @parley_vous_optional
}

type RetentionOutcome @parley_vous_open {
  "A slot of the intended record. Each intended slot has exactly one outcome in a settlement."
  slot: String! @parley_vous_minLength(value: 1)
  "Closed: observed_absent, observed_present, unknown. See the lookup rule below."
  outcome: String! @parley_vous_enum(values: ["observed_absent", "observed_present", "unknown"])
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
  "intended: how far this record was persisted before the transition, as the writer's procedure, not an observed fact. Absent means unknown. Covers the receipt copy. Open (U1)."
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

**The lookup (adversarial 9).** A subject is `observed_present` when, after the transition, the named custody holds any part of it under any name: its own name or a quarantine name retention gives it (`write/retain.rs` moves parts aside within the same directory), with bytes equal to the subject's `id` where one is recorded, or any bytes where none is. A bundle with any part remaining is present. `observed_absent` when no part is found under any of those names. `unknown` when the look itself failed or could not be made. A file later recreated under the subject's name with other bytes is not the subject.

**Ruled (A2): the pass, in order, in the Rust core.**

1. Take the directory's retention lock (`.retention.lock`), for receipt retention and, new, for history-segment retention, which takes no lock today (`write/history/retain.rs`). The lock excludes other passes. It does not exclude a running writer: spec §5.1 defines no such lock and accepts the window, by the owner's ruling of 2026-12-04, and this does not change that.
2. Append the `intended` record to the acting run's receipt.
3. Make the transition: today's steps, the sidecars aside, the receipt aside, the receipt deleted, the sidecars deleted.
4. Look, by the rule above.
5. Append the `observed` record. Today the writer records its `receipt.step` after releasing the lock (`write/run.rs`); that order changes (Codex 1).
6. Release the lock.

A failed or uncertain append at step 2 stops the pass before step 3: nothing is changed, and the run closes with status `4` (spec §5.4). A failed append at step 5 leaves the transition made and unsettled: the run closes with `4`, and recovery settles it. The §5.1 rules stay: only the program's own receipts, an incomplete receipt only after 24 hours unmodified. A recovery that changes anything (restores or deletes a part) is itself a pass and writes its own `intended` record first. A state found with no `intended` record is `unknown` custody, never a witnessed removal (OG-53).

**Open (U5): finding an unsettled intent.** A pass that stops between steps 2 and 5 leaves the lock behind, and today the lock disables retention in the directory until a person removes it. Recovery today looks only for quarantine names, so a pass that deleted every part leaves nothing for it to find, and the intent is never settled (Codex 1). Proposed: the lock file holds the `(run, seq)` of the intended record, not only the run's file name as today; the documented procedure for an abandoned lock moves it aside to `.retention.lock.abandoned` instead of deleting it; and the next pass that finds such a file settles that intent first, with an `observed` record whose `of` names it and an outcome for every subject by the lookup rule. The alternative is to scan the directory's receipts for an `intended` record with no settlement, which reads every receipt in full on each pass.

**Open (U1): what "durably" means at steps 2 and 5.** Spec §5.4 makes no `fsync` or power-loss promise, and the core's filesystem port has no operation that syncs. The proposal is that the first release requires the record to be written (handed to the operating system in full, nothing left in a buffer of the process) before step 3, and records `persisted: written`; that `persisted` is reserved-open, so a later `synced` is a minor and a reader that does not know a value reads it as `unknown`; and that absence means `unknown`. A test with an instrumented filesystem can decide the order of calls and the result of each append. No test in the repository can establish persistence across power loss, and none is claimed.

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
