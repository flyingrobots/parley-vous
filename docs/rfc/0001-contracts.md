# RFC 0001: field-level proposals and identity contracts

Status: **proposal for review**, 2026-12-07. Nothing here is applied. No SDL, schema, spec text or code has changed. This is deliverable 4 of the reconciliation assignment for [RFC 0001](0001-observer-geometry-compatibility-and-evidence-semantics.md): the exact shapes and encodings the RFC's rules need, checked against `spec/parley-vous.graphql` and `spec/parley-vous-v0.3.md` at `origin/main` `e0551efa`.

Where a choice is the owner's, it is marked **Open** and repeated in the [decisions file](0001-decisions.md#returned-to-the-owner).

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
| A known `(id, version)` with a member the schema does not define | Validated | Yes. The unknown member is not interpreted |
| A known pair with an unknown value in a reserved-open member | Validated | Yes, under that member's stated fallback |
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
  hex: String! @parley_vous_format(name: "parley-vous-sha256")
}

"One output occurrence of one run (RFC 0001 C1)."
type OccurrenceRef @parley_vous_open {
  run: String! @parley_vous_minLength(value: 1)
  "The slot the producer gave the occurrence in its receipt.outputs."
  slot: String! @parley_vous_minLength(value: 1)
  "The seq of the receipt.outputs record that reports the slot, when the consumer knows it."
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
  "Whether the policy can make the authorized scope smaller than the scope the query named. A function of the policy alone, never of the evidence. Reserved-open. Known: none, possible. A reader that does not know the value reads it as possible. Proposed in review (B5)."
  narrowing: String! @parley_vous_minLength(value: 1)
}
```

**Open (A3): the scope of a slot.** The Editor's edition makes a slot unique within its event, so an occurrence is `(run, seq, slot)`. Its own case OG-17 has a consumer reading an output before the producer has emitted the record that reports it. The consumer cannot know that record's `seq`, because a `seq` is the counter's next value when the line is written (spec §1.3). The shape above therefore makes a slot unique within the **run**, with `seq` optional. The alternative keeps `(run, seq, slot)` and accepts that a streaming consumer cannot state `from` until the producer's record exists.

## Message by message

Every change is a draft edit in place under `Unreleased`, since no `parley-vous.*` schema is released (verified again on 2026-12-07; see the [reconciliation report](0001-reconciliation.md#release-status)).

### `parley-vous.lens`

| Member | Form | Class | Notes |
| --- | --- | --- | --- |
| `evidence.identity` | Required string | Closed: `identified`, `unidentified`, `withheld` | `id` required exactly when `identified`; `@parley_vous_when` can state this. `identified` names the reader's manifest, not the evidence: equal ids do not show that two unreadable files were the same file. Which of the three is written is fixed by the policy, never by what was found |
| `evidence.id` | `Commitment` | n/a | `over` is `evidence-set/1` |
| `evidence.stable` | Required string | Closed: `stable`, `unstable`, `unknown` | `stable` needs a named snapshot mechanism, and the first release defines none, so a first-release reader MUST write `unknown` |
| `evidence.sources[]` | Required list of `{kind, location}` | Reserved-open: `kind` is `receipts` or `history`; `location` is `repository`, `state` or `configured` | Logical tokens, never paths. An unknown token is read as "a source this reader cannot describe" |
| `coverage.scope` | Required string | Reserved-open. Known: `window`, `records` | `window` means the authorized sources, cut by the lens's window on its axis. Stated before loading, never derived from what loaded |
| `coverage.basis` | Required string | Reserved-open. Known: `listing` | What the inventory rests on. `listing`: the sources were enumerated once, at acquisition. A listing shows what was there when it ran. It is not a witness that nothing else existed, so every posture below is relative to it. A reader that does not know the value treats `inventory` as `unknown` |
| `coverage.inventory` | Required string | Closed: `established`, `unknown` | `established` means every authorized source was enumerated without an enumeration error, on the stated basis |
| `coverage.examined` | Required string | Closed: `whole`, `partial`, `unknown` | `whole` requires `inventory: established` and no entry in `loss.by` of kind `unavailable`, `invalid`, `not_retained` or `unknown`. `unknown` when the inventory is: `partial` would claim a known gap |
| `authority` | Required `Authority` | See above | The effective context the host applied |
| `window.axis` | Required string | Reserved-open. Known: `writer_t` | `from` and `to` become required exactly when the axis is `writer_t` (`@parley_vous_when`), so a later axis can carry members of its own. A consumer that does not know the axis interprets nothing else in the window |
| `asker.on_behalf_of` | Optional string | n/a | An asserted, unauthenticated principal, and described as that. Grants nothing, and is never copied into `authority` |
| `loss.bound` | Required string | Closed: `none_in_scope`, `count_only`, `unknown` | Replaces `none`, `count-only` |
| `loss.by[]` | Required list, may be empty | See below | Empty is a claim, not a default |
| `loss.excluded`, `loss.folded` | Kept | n/a | Redefined as exact counts over the records the reader **loaded**: the budget's cut and the fold's. They no longer speak for the window |
| `runs[].outcome` | Optional string | Closed: `reported_failed`, `not_established`, `reported_succeeded` | A rename of `failed`, `undetermined`, `succeeded` |
| `runs[].reason` | Required exactly when `not_established` | Reserved-open. Known: `no_end_in_window`, `end_status_unusable`, `records_conflict` | Today a closed enum of the first two |

_Table 2. The lens._

A loss entry:

```graphql
type LossEntry @parley_vous_open
  @parley_vous_when(path: ["quantity"], equals: "exact", guarded: true, require: ["count"], forbidOtherwise: true) {
  "Reserved-open. Known: budget, folded, filtered, unavailable, invalid, redacted, not_permitted, not_retained, unknown. A reader that does not know the value reads the entry as kind unknown."
  kind: String! @parley_vous_minLength(value: 1)
  "What is counted. Reserved-open. Known: record, line, run, receipt, sidecar, segment. Counts in different units are never added."
  unit: String! @parley_vous_minLength(value: 1)
  "Closed. exact: count is the number. unknown: the number is not established, and count is absent."
  quantity: String! @parley_vous_enum(values: ["exact", "unknown"])
  count: Int @parley_vous_optional @parley_vous_minimum(value: 0) @parley_vous_maximum(value: 9007199254740991)
}
```

The existing rule on the lens, `bound: none` sets `excluded: 0` and `folded: 0`, becomes: `bound: none_in_scope` sets `excluded: 0`, `folded: 0` and an empty `by`. The rule that `none_in_scope` also needs `coverage.examined: whole` crosses two members, which `@parley_vous_when` cannot state. It is a reader check and a conformance vector, as "at most `excluded`, which a schema cannot check; a reader can" already is for `folded`.

How the reader's existing defect codes (`packages/parley-vous/src/read/load.ts`, `DefectCode`) reach the ledger:

| Defect today | Where it goes today | Proposed entry |
| --- | --- | --- |
| `receipt.unreadable`, `history.unreadable` | `load.defects` only. The lens says nothing | `unavailable`, unit `receipt` or `segment`, exact count |
| `sidecar.missing`, `sidecar.unreadable` | `load.defects` | `unavailable`, unit `sidecar` |
| `sidecar.digest_mismatch`, `sidecar.bytes_mismatch`, `sidecar.escapes_bundle`, `sidecar.unparseable`, `sidecar.wrong_record` | `load.defects` | `invalid`, unit `sidecar` |
| `line.number_unrepresentable`, `line.beyond_reader_limit` | A warning on the reader's own run ("the lens has no field for it", `query.ts`) | `invalid`, unit `line`. The warning stays |
| `line.quarantined`, `line.no_envelope`, `line.unterminated`, `record.invalid` | `load.defects` | `invalid`, unit `line` or `record` |
| A record with no usable `t` | Counted in the API's `undated`; outside every window; not on the lens | `invalid`, unit `record`: its membership of the window is not established |
| `copies.disagree` | `load.defects` | `invalid`, unit `record`, and `reason: records_conflict` on the run's section where the outcome depends on it |
| `record.unknown_pair`, `record.number_undecided` | `load.defects`; reported as partial | No loss entry: the record is read. Validation is its own dimension (C10) |

_Table 3. Each load defect and the loss entry proposed for it. An operating-system refusal to open a file is `unavailable`. `not_permitted` is kept for a decision of the host's policy._

How `coverage` and `loss.bound` follow from the rest. The first row that applies decides:

| Condition | `coverage.inventory` | `coverage.examined` | `loss.bound` |
| --- | --- | --- | --- |
| An authorized source could not be enumerated | `unknown` | `unknown` | `unknown` |
| Any entry in `by` has `quantity: unknown`, or kind `unknown` | As established | `partial` | `unknown` |
| Any entry of kind `unavailable`, `invalid` or `not_retained`, all exact | `established` | `partial` | `count_only` |
| Only `budget`, `folded`, `filtered`, `redacted` or `not_permitted` entries, the counted ones exact | `established` | `whole` | `count_only` |
| `by` is empty | `established` | `whole` | `none_in_scope` |

_Table 3a. The decision table. `whole` with `count_only` means every record in scope was examined and the answer still names fewer than it examined._

Whether a defect is material is not left to the reader's judgment: every defect of Table 3 on a unit in scope gets its entry. The one exclusion allowed is by coordinates that can be read without the defective content and that place the unit outside the scope, and the exclusion is recorded. An unreadable receipt has no readable `t`, so it is never excluded from a `writer_t` window.

A `not_permitted` entry is a function of the query and the effective policy alone. It is present in every answer to that query under that policy, whatever the store holds, it carries no count (`quantity: unknown`), and it names only what the policy lets be named. The `budget` kind means a cut in what the answer **names**, of records that were loaded and examined. A read that runs out of `budget.ms` declines; it does not answer in part.

On a drill-down the window "selects nothing" (the `records` member of `parley-vous.query`). There the scope is the records asked for by `(run, seq)`, `coverage.scope` is `records` (a second known value), and `window.axis` is still stated because the window is still recorded.

How `runs[].outcome` is decided. Today the reader calls a run failed on an `error`, a `startup.failed` or a non-zero `end`, and lets that win over an `end` of `0` (`read/rank.ts`, `runOutcomes`). Every input to that rule is the producer's own record, so the value is a reading of testimony, and the names say so. One row changes:

| The window holds, for the run | Today | Proposed |
| --- | --- | --- |
| A protocol `end` of `0`, no `error`, no `startup.failed` | `succeeded` | `reported_succeeded` |
| A protocol `end` with a non-zero status | `failed` | `reported_failed` |
| An `error` or `startup.failed`, and no `end` | `failed` | `reported_failed` |
| An `error` and an `end` of `0` | `failed` | `not_established`, `records_conflict`: spec §3.4 gives a reported error status `2`, so the two records disagree |
| Copies of the `end` that disagree on `status` (`copies.disagree`) | First copy read wins | `not_established`, `records_conflict` |
| No `end` and no failure | `undetermined`, `no_end_in_window` | `not_established`, `no_end_in_window` |
| An `end` whose status is not a number | `undetermined`, `end_status_unusable` | `not_established`, `end_status_unusable` |

_Table 3b. The outcome table. "Protocol `end`" is an `end` by the reader's identity rule (`read/identity.rs`); a tool's own record named `end` is not one. The fold and each view's ranking key on this value today, so the two changed rows change what folds._

### `parley-vous.query`

`authority` (required; the context the caller asked for, the documented default `local-user` named when none was supplied, as `budget` is today), `window.axis` (required), `asker.on_behalf_of` (optional). Same forms as the lens.

### `parley-vous.cache.hit`

| Member | Form | Notes |
| --- | --- | --- |
| `receipt_id` | Required `Commitment` | `over` is `receipt-bytes/1` |
| `receipt` | Becomes optional | A locator. Absent where the policy withholds it |
| `inv_derivation` | Required string | `cache.hit.inv` is required, so its derivation is too |

_Table 4. `cache.hit`._

No component in the repository emits `cache.hit` today: the writers have no short-circuit, and the reader ships only the eligibility ruling (`Replay` in `read/load.ts`, `read/replay.rs`). So the first release's obligation under F5 is the schema, the identity contract, and the ruling's rename and reasons. "Verify before serving" binds the first component that serves.

### `parley-vous.run.bootstrap` and `parley-vous.receipt.head`

| Member | On | Form | Notes |
| --- | --- | --- | --- |
| `inv_derivation` | Both | Optional string, `<name>/<version>` | Required when `inv` is present. `@parley_vous_when` fires on a value, not on presence, so this is a reader check unless the pinned generator gains a directive for it |
| The invocation link | Both | Optional `RecordId` | **Open (A1)**: its name. See below |
| `inputs_complete` | Head | Optional string. Closed: `claimed_complete`, `known_partial`, `unknown` | The run's claim about its read footprint. Absent means unstated, which a reader treats as `unknown` |

_Table 5. Bootstrap and head._

**Open (A1): the name of the invocation link.** ADR 0006's ruling of 2026-12-05 lists four relations (caused by, triggered by, derived from, correlated with) and says "do not collapse them into one `cause` field". The Editor's edition adopts that ADR's option C, which is one member named `cause`. The mechanism option C describes, a value the caller sets for the child it starts, carries exactly one of the four: *triggered by*. Proposal: name the member `triggered_by`, give `from` the meaning *derived from*, and leave *caused by* and *correlated with* to tool-owned records, with no name reserved for them.

`inv` has five carriers in the SDL: the bootstrap line, the head, `receipt.inputs`, `cache.hit` and a lens's run section. Each gains `inv_derivation` beside it. Within one run every carrier agrees. A lens that drops `inv` to fit a section drops `inv_derivation` with it (`DroppedField` names the pair once). The reader's fold and any lookup key on the pair `(inv_derivation, inv)`, never on `inv` alone (`read/fold.ts`, `read/fold.rs` key on the bare value today). The three writers do not share a derivation today: the core and the TypeScript writer disagree on how numbers are spelled (flyingrobots/parley-vous#293), and the Python writer orders names by code point. Each therefore needs its own name until it runs on the core.

### `InputDescriptor` and `parley-vous.receipt.inputs`

On the descriptor: optional `from: OccurrenceRef` and optional `origin` (`const: "external"`), mutually exclusive by `@parley_vous_exclusive`, as `sha256` and `error` are. On `receipt.inputs`: optional `inv_derivation` (same rule as the head) and optional `complete` (same closed set as `inputs_complete`). The last statement in `seq` order is the run's claim.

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

`complete` speaks for writes and deletes at the paths the run names. It does not cover what Observer Geometry II calls anchors (things that had to stay as they were), or dependencies on absence, which the message cannot state. So `claimed_complete` is not a footprint authority in that paper's sense and must not be used as one. `from` may name only an entry with a digest. A run may emit the record more than once. A run that emits none has stated nothing about its outputs: that is `unknown`, not "no writes". Whether a run with no record and a clean `end` may be read as having an empty footprint: no.

### `parley-vous.receipt.retention` (new, 1.0.0 draft)

```graphql
type RetentionSubject @parley_vous_open {
  slot: String! @parley_vous_minLength(value: 1)
  "Reserved-open. Known: receipt (a bundle: the receipt file and its sidecar directory), segment (a history segment)."
  kind: String! @parley_vous_minLength(value: 1)
  run: String @parley_vous_optional @parley_vous_minLength(value: 1)
  "receipt-bytes/1 for a complete receipt, artifact-bytes/1 for an incomplete one or a segment. Absent when the bytes could not be read before the transition."
  id: Commitment @parley_vous_optional
}

type RetentionOutcome @parley_vous_open {
  slot: String! @parley_vous_minLength(value: 1)
  "Closed: observed_absent (looked for in the named custody after the action, and not found), observed_present, unknown."
  outcome: String! @parley_vous_enum(values: ["observed_absent", "observed_present", "unknown"])
}

type ReceiptRetention @parley_vous_message(id: "parley-vous.receipt.retention", version: "1.0.0", title: "parley-vous receipt retention") @parley_vous_open
  @parley_vous_when(path: ["phase"], equals: "intended", guarded: true, require: ["policy", "custody", "subjects"], forbidOtherwise: true)
  @parley_vous_when(path: ["phase"], equals: "observed", guarded: true, require: ["of", "outcomes"], forbidOtherwise: true) {
  # envelope as every message
  phase: String! @parley_vous_enum(values: ["intended", "observed"])
  policy: JSONObject @parley_vous_optional
  "Reserved-open. Known: repository-receipts, state-receipts, history."
  custody: String @parley_vous_optional @parley_vous_minLength(value: 1)
  subjects: [RetentionSubject!] @parley_vous_optional @parley_vous_minItems(value: 1)
  "The intended record this one settles."
  of: RecordId @parley_vous_optional
  outcomes: [RetentionOutcome!] @parley_vous_optional @parley_vous_minItems(value: 1)
}
```

The Editor's edition has the outcomes `removed` and `failed`. They are replaced here by what the remover observed, because the record is the remover's own testimony: `observed_absent`, `observed_present`, `unknown`. "Persist the intention before acting" means: the intended record is appended to the acting run's receipt before the first change. Spec §5.4 makes no `fsync` or power-loss promise for a receipt, and this record inherits that limit; it does not add one. `of` is a `RecordId`, not a bare `seq`, so a later run can settle an intention an interrupted run left.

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

**The framing test.** It reads the first line and the last line and nothing between:

1. The file is not empty and its last byte is LF.
2. Its first line is valid by the reader's line rules (spec §1.5) and is the protocol's `receipt.head` by the reader's identity rule, with a string `run`.
3. Its last line is valid by the same rules and is the protocol's `end` by the same rule, and its `run` equals the head's.

A file that fails any step has no `receipt-bytes/1` identity and may have an `artifact-bytes/1` one. A byte-order mark fails step 2. A tool's own record named `end` fails step 3. What lies between the two lines (a second run's records, a second `end`, a blank line, a gap in `seq`, a line that fails its schema) is validation, decided separately: such a file has an identity and is ineligible wherever validation is required. Identity eligibility, the digest, structural validity and reuse eligibility are four outputs, and a vector states each.

**A commitment names bytes, not a copy.** A verbatim copy of a receipt in another directory, a capsule or a store has the same `receipt-bytes/1` identity; that is what makes the identity independent of location. Two copies are told apart by where they are held (a source in the manifest, a custody in a retention record), never by the commitment.

What the existing spec already settles, so that nothing here is left to an implementation:

- **Only LF ends a line** (§1.4; `read/lines.ts`). A CR before the LF is whitespace inside the line's JSON text and is hashed as stored. Nothing is normalised.
- **Nothing follows `end`** (§3.3, §5.1), and a final line with no LF is ignored (§5.4). So "trailing bytes" has one meaning: a file whose last line is not a newline-terminated `end` is incomplete and has no `receipt-bytes/1` identity.
- **The completeness test is the one retention already uses** (`crates/parley-vous-core/src/write/retain.rs`, rule 6). It is a framing test. A file that passes it and fails schema validation still has an identity, and is still ineligible wherever validation is required.
- **Sidecars are outside the bytes.** The receipt commits to each through its `sidecar` record (`bytes`, `sha256`). A claim that needs a sidecar's content checks the file against that record.
- **A raw `sha256` stays raw.** `InputDescriptor.sha256`, `sidecar.sha256` and `history.transform.sha256` are SHA-256 over the bytes with no prefix. The same file therefore has a raw digest and a `receipt-bytes/1` digest that differ (vector V1), so one can never be passed off as the other.

One cost, stated plainly: `shasum -a 256 receipt.jsonl` no longer prints a receipt's identity. The check is one line longer:

```sh
{ printf 'parley-vous:receipt-bytes/1\0'; cat receipt.jsonl; } | shasum -a 256
```

### The canonical manifest

**Open (A4): the encoding.** The Editor's edition allows a length-framed encoding or a fully specified JSON subset. This proposal is a JSON subset, because the repository already pins JSON string escaping in conformance vectors, and because it has an open disagreement between its writers over how numbers are spelled (flyingrobots/parley-vous#293). The subset avoids that by having no numbers.

1. The manifest is one JSON object in UTF-8, with no byte-order mark, no whitespace outside strings and no trailing newline.
2. The only values are objects, arrays and strings. No number, boolean or `null` appears. A quantity is a string matching `0|[1-9][0-9]*`.
3. An object's members appear in the order this contract lists them. An optional member with nothing to state is omitted. `unknown` is always a written value, never an omission.
4. A string escapes `"` as `\"`, `\` as `\\`, U+0008 as `\b`, U+0009 as `\t`, U+000A as `\n`, U+000C as `\f`, U+000D as `\r`, and any other code point below U+0020 as `\u00` and two lowercase hex digits. Every other code point is written as itself in UTF-8. Nothing is normalised. A string holding an unpaired surrogate cannot be encoded, and the manifest is not built.
5. `entries` is sorted ascending by comparing the entries' encoded bytes as unsigned bytes, a proper prefix first. This is not a string comparison in any language's native order (vector V5).
6. Two entries with equal bytes are one fact stated twice; the manifest is not built. Two entries for one unit that differ are both kept: they are conflicting evidence, and the manifest records that.

```text
{"manifest":"evidence-set/1","sources":[…],"inventory":…,"stable":…,"entries":[…]}
```

| Member | Value |
| --- | --- |
| `sources` | The lens's `evidence.sources`, each `{"kind":…,"location":…}`, sorted as rule 5 |
| `inventory` | `established` or `unknown`, as `coverage.inventory` |
| `stable` | `stable`, `unstable` or `unknown`, as `evidence.stable` |
| `entries` | One per unit acquired or found missing |

_Table 8. The manifest's members, in order._

| Entry | Members, in order |
| --- | --- |
| A complete receipt | `{"kind":"receipt","id":{"over":"receipt-bytes/1","alg":"sha256","hex":…}}` |
| Another file acquired | `{"kind":"artifact","copy":…,"id":{"over":"artifact-bytes/1","alg":"sha256","hex":…}}`, `copy` being `incomplete`, `segment` or `projected` |
| A unit that could not be acquired | `{"kind":"defect","code":…,"unit":…}`, `code` being `unavailable` or `invalid`, `unit` the name within its source, never an absolute path |

_Table 9. The three entry kinds._

What does not enter the manifest: a sidecar file that resolved (the receipt's `sidecar` record commits to it; one that did not resolve is a `defect` entry), a schema document, a path or any other locator, and the read's own receipt, which is still being written and which a read never answers itself with.

The manifest binds what was held, not what was asked. The query, the policy, the reader's version, the budget and the fold are the plan, and they are on the lens. Two lenses with one `evidence.id` and different plans are different observations (OG-31).

A basic reader may always write `identity: unidentified`. Building the manifest means hashing every file the read loads, which the shipped reader already reads whole.

## Test vectors

Three constructions were made on 2026-12-07 and agree on every value: by hand with `printf` and `shasum`, in TypeScript (`node:crypto`), and in Python (`hashlib`). Each builds the manifest bytes itself; only the receipt fixture is shared. The fixture `R1` is three lines, 682 bytes, each ending in LF:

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

The working files are outside the repository (`/tmp/pv-vectors/`). The task that lands the contract (T-ID in the [task plan](0001-task-plan.md)) writes them under `conformance/identity/`, where the bash corpus of flyingrobots/parley-vous#226 and each package's suite run them.

## What this file does not settle

- **No vector was made in Rust.** The core is the implementation that will ship; its agreement with these values is an acceptance criterion of T-ID, not a result reported here.
- **Rule 4 was exercised only on the strings above.** No vector yet holds a control character, a quote, or an unpaired surrogate. T-ID adds them.
- **The generator was not run.** None of the SDL above has been through `bun run generate`, so the directive forms are checked by reading, not by generation. Two things are known not to be expressible with `@parley_vous_when` as it stands: a member required when another is *present* (`inv_derivation` with `inv`), and a rule across two sibling objects (`loss.bound` with `coverage.examined`).
- **Names.** Every member name here is a proposal. None was checked against the generators' naming rules for Rust, TypeScript and Python.
