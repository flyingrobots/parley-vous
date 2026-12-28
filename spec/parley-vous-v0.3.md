# Parley-vous v0.3 — specification

**Status:** implemented in this repository. The npm package [`parley-vous`](../packages/parley-vous/README.md)
(a writer and a reader, not yet released) and the Python writer
[`parley_emit.py`](../packages/parley-vous-py/README.md) stamp and validate the `parley-vous.*`
messages at `1.0.0`, write and read under `.parley-vous/` and `$XDG_STATE_HOME/parley-vous/`, and
state this version. The latest releases, under the former names (`@flyingrobots/parley-emit` 0.4.0,
`@flyingrobots/parley-read` 0.2.0, `parley_emit.py` 0.3.0), state spec `0.2.1` and stamp the former
ids (see [History](#history)). The Python writer is still to be renamed to the PyPI package
`parley-vous` (flyingrobots/parley-vous#218). The schemas are generated from the message SDL
(§4.4, flyingrobots/parley-vous#119). §8 and §9 remain informative. Each release of the
schemas is a dated heading in `CHANGELOG.md` that names the schema versions it publishes.
**Spec version:** `0.3.0`, versioned independently of any implementation.
**Normative terms:** **MUST**, **MUST NOT**, **SHOULD**, **SHOULD NOT** and **MAY** are to be
interpreted as described in [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) and
[RFC 8174](https://www.rfc-editor.org/rfc/rfc8174) when, and only when, they appear in bold.

A protocol for programs whose primary caller is an agent. It defines how a program speaks on its
output streams, how it describes itself, and what it leaves behind. Sections 1 to 7 are the
normative core; §8 and §9 describe a history layer that consumes this format, parts of which are
now built, and remain informative.

## History

v0.3 renames the protocol from Parley (spec v0.2, last at `0.2.1`) to Parley-vous, the one-time
reinvention recorded in
[release review](../docs/workflows/release-review/README.md#the-one-time-reinvention-as-parley-vous).
Nothing else changes in meaning. The reserved message-id prefix `parley.` becomes `parley-vous.`,
the schema `$id` base `https://flyingrobots.dev/parley/schemas/<id>/<version>` becomes
`https://flyingrobots.dev/parley-vous/schemas/<id>/<version>`, the runtime paths `.parley/` and
`$XDG_STATE_HOME/parley/` become `.parley-vous/` and `$XDG_STATE_HOME/parley-vous/`, and every
message type restarts at version `1.0.0`. A schema released under a `parley.*` id is not a version
of any `parley-vous.*` message, and a reader built against one is outside this version's promise.

## Lineage

Parley-vous is not a new idea. It is the same idea as `echo`, `graft`, `jedit` and the witness work:
that a system should record what happened as it happens, carry its provenance, and let that
record be read as history rather than reconstructed from guesswork. Those apply it to code,
structure, editing and proof. Parley-vous applies it to the narrowest surface there is — what a
program prints.

That narrowness is the point. A tool conforms to Parley-vous by changing what it writes: JSON Lines
on stdout and stderr, a receipt on disk, and the hygiene and retention around it. It needs no
substrate, no daemon, no causal graph. If the same tool later writes into a richer history,
nothing it emits has to change, because every line is already identified, ordered within its
run, provenanced, and attributable to the run that produced it.

It is a doorway, deliberately sized so someone can walk through it without agreeing to anything
larger.


---

## 1. The contract

**Output is a contract, not a rendering.** A line that does not validate against a declared
schema, or any plain text on any stream, is a **bug** — not a cosmetic one.

### 1.1 JSON Lines by default

- A conforming program **MUST** emit JSON Lines by default: one JSON object per line.
- Prose is opt-in via `--human` (alias `--humanize`). Nothing else changes the format.
- A program **MUST NOT** detect a TTY and change its output contract. Output that depends on how
  it was invoked is the one thing an agent cannot plan around, because an agent's call is never a
  TTY and it will silently receive a contract nobody tested.
- The default format **MUST NOT** contain colour, spinners, progress bars, emoji or box drawing.

### 1.2 Stream roles

| Stream | Carries |
| --- | --- |
| **stdout** | The result. The smallest payload that answers the question, plus the bootstrap line that opens the run and the `end` event that closes it (§3). |
| **stderr** | Errors and warnings (§6), both structured. Nothing else. |
| **receipt file** | The record: argv, resolved interpretation, input digests, per-step reasoning, progress, and copies of every result, error and warning (§5). |

**stdout carries what you need to act; the receipt carries what you need to check.** A reader
should not have to pay context to re-read the program's own reasoning in order to use its answer,
and should always be able to go find that reasoning later.

**A receipt-only warning.** A warning goes to stderr and the receipt, with one exception: a writer
**MAY** write a warning to the receipt alone when the tool has opted out of its console copy and
the receipt must still say so. The one such warning this version defines is
`input.digested_at_end` for a declared input the tool opted out at run time (§2.2): the opt-out is
not in the tool's declaration, so the receipt keeps the warning that the console does not show.
A reader looking for a run's warnings reads the receipt, which has every one.

### 1.2a What a record establishes

A receipt is written by the program it describes. It is a record, not a proof. Each kind of
evidence in this protocol establishes a different thing, and a reader **MUST NOT** take one for
another:

| Evidence | Establishes |
| --- | --- |
| A line validates against its schema | The line has the declared shape |
| A content digest (§2.2, §5) | The identity of the bytes that were digested, under the stated hash |
| A receipt | What the producer reports it did |
| An independent check of a receipt against its inputs | Whatever that check's stated procedure covers, and no more |

The same boundary holds for the agent-facing fields. A `remedy` (§6) is advice. An `effects` declaration (§4.3) is a claim the program makes about itself. The asker and the view a read states (§9) are query context. None of them grants permission, and none of them is enforced by this protocol.

**The Law of Non-Overstatement.** The boundary above is one case of a rule that binds every component of this protocol, writers, readers, doctors, projectors, caches and optional capabilities alike ([RFC 0001](../docs/rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md#c10-the-law-of-non-overstatement), C10, ratified by [ADR 0010](../docs/adr/0010-observer-geometry-compatibility.md)):

> A Parley-vous component **MUST NOT** assert a conclusion, guarantee, coverage claim or verification status stronger than its admitted evidence, its declared observation scope and its applicable authority justify. Material limitations **MUST** accompany any report whose interpretation depends on them, subject to lawful disclosure. Where the necessary limitation cannot be lawfully disclosed, the dependent claim **MUST** be weakened or withheld.
>
> A component **MUST NOT** substitute a different claim, claim target, scope, or epistemic status unless that substitution is justified by the admitted evidence and applicable interpretation rules.

"Admitted" means accepted as support; evidence a policy lets a reader use is "authorized". The Law is read as three obligations:

- **Non-amplification.** Do not manufacture guarantees the evidence does not support.
- **Non-substitution.** Do not replace one established claim with a different, unjustified claim.
- **Conservation of material limitations.** Do not silently erase limitations necessary to interpret the claims you retain.

Unknown is a claim, too. It is not a value a component may write whenever reporting what it established is inconvenient: a reader that establishes conflicting evidence reports the conflict, and a verifier that establishes failure does not report that verification was never performed, each subject to lawful disclosure.

There is no universal order of epistemic statuses, and this specification creates none. A strength relation exists only inside one vocabulary, about the one claim that vocabulary's values are about, and only where this specification declares it. The substitutions of Table 0b are forbidden whatever a reader's intuition about "weaker" says, because the two statuses are about different things:

| Available evidence | Unsupported substitution |
| --- | --- |
| Unverifiable | Refuted |
| Underdetermined | Supported |
| Authority-blocked | Nonexistent |
| Stale | False |
| Structurally valid | Correct |

_Table 0b. Forbidden substitutions. This version defines no vocabulary of support statuses, so these bind any component that states one: a doctor, an attester, a tool._

For each vocabulary RFC 0001 defines, Table 0a states what its values are about, which of them never stand in for one another, and the value written when the rule cannot decide, with the only condition under which it is written. No value is a weakening that may be written without its rule: every value, the last column's included, is written only when its rule yields it, and no relation holds between two rows. A vocabulary is not a single line ordered strongest first: `partial` is not a weaker `whole` (it asserts a known gap), and `count_only` is not a weaker `none_in_scope` (it is the posture of a non-empty ledger). What this table owns is its second and third columns. When each value is written is owned by the contract the row names: "contracts Table N" is a table of [RFC 0001's contracts file](../docs/rfc/0001-contracts.md), and C4 is RFC 0001's rule of that name. The vocabularies are those the contracts specify; the message schemas at `1.0.0` do not yet carry all of them, or carry some under earlier spellings, and the table describes a schema only once that schema carries the vocabulary.

| Vocabulary | The claim its values are about | Values, none of which stands in for another | The value for "the rule cannot decide", and the only condition under which it is written |
| --- | --- | --- | --- |
| `loss.bound` | What this answer lost, within `coverage.scope`, on `coverage.basis` | `none_in_scope`, `count_only` | `unknown`. When each of the three is written: contracts Table 3a-iii, which is total |
| `coverage.inventory` | Whether every authorized source was enumerated, relative to the named acquisition basis and to nothing beyond it | `established` | `unknown`. Contracts Table 2 |
| `coverage.examined` | Whether every unit in the stated scope, on the stated basis, was obtained and could be read as a record. Whether a record that was read was also validated is `validation`, a separate member, so acquisition and interpretation stay apart | `whole`, `partial`. `partial` asserts a known gap; it is not a weaker `whole` | `unknown`. When each of the three is written: contracts Tables 3a-i and 3a-ii. `whole` is listing-relative and never a snapshot claim |
| `validation.unvalidated` | How many protocol records the reader read and left partially validated. What is counted, and what is not: contracts Table 2 | Every count. `0` says none was left unvalidated; it does not say the evidence conforms | None. It is always exact, because it counts what the reader did |
| `evidence.stable` | Whether a named mechanism established a stable snapshot | `stable`, `unstable` | `unknown`, always in the first release, which defines no mechanism |
| `complete`, `inputs_complete` | The run's own claim about its footprint | `claimed_complete`, `known_partial` | `unknown`, written only by the producer. A reader never replaces a producer's statement with it. A reader reads an absent member as `unknown`, and that is the reader's reading: it is never reported as something the producer stated, and a value the reader does not know is not an absent one |
| `runs[].reported.terminal` | What terminal records the window holds, transcribed | Every value. No value stands for an interpretation limit that another value would hide: contracts Tables 3b-i and 3b-ii | None |
| `runs[].assessment.status` | What the outcome rule establishes from the run's protocol records in the window | `succeeded`, `failed`, `not_assessed`. `not_assessed` is a status: the reader did not apply the rule. It is never a reason for `not_established` | `not_established`, only when the rule was applied and with a reason the rule yields: contracts Table 3b-iii |
| Retention `outcome`, for a subject and for each of its parts | What was observed in the named custody when the pass looked | `observed_absent`, `observed_present` | `unknown`. Never a choice, and never written over an earlier observation; absence observed is not removal attributed. When each is written: contracts Tables 5b and 5b-i |
| `losses.known` on a transform | Whether the transform's author declared its losses | `declared`, `withheld` | `unknown`, when the transform declares nothing. Fixed by the transform's contract. A declaration in a vocabulary the reader does not know is a declaration the reader could not interpret, never "declared nothing" |
| Resolution of `from` and `triggered_by` (contracts Tables 1b, 1c) | What the held evidence shows about the named occurrence or record | Every value, `unresolved` included: it says no binding is held | None. A reader that did not examine the reference writes nothing, and never `unresolved`; a binding record it held and could not interpret gives `binding_not_interpreted`, never `unresolved` |
| `evidence.identity` | Two things kept apart: whether the policy permits disclosure, and whether a manifest identity was established | `identified`, `unidentified`, `withheld`. When each is written, under the two policy modes: contracts Table 2 | None. The policy decides what may be disclosed. It cannot decide that an identity was computed |
| Other disclosure variants (`withheld` markers, an omitted locator) | Not a strength at all | Every value | None. The policy fixes which is written (C4) |

_Table 0a. What each vocabulary's values are about (RFC 0001, C10, as the owner reviewed it row by row)._

A program **MUST NOT** allow a third-party library to write unstructured text to either stream.
Capture or silence it.

### 1.3 Every line

Every emitted line **MUST** carry:

| Field | Meaning |
| --- | --- |
| `event` | Discriminator naming the line's kind |
| `t` | POSIX time in **integer milliseconds**, never negative. No timezone, sortable as an integer |
| `seq` | Position in the run's single sequence, from `0`. See below |
| `run` | The execution this line belongs to (§2.1) |
| `producer` | Process attribution (`{ "tool": …, "v": …, "hostname": … }`, with optional `pid` and `instance`), scrubbed of declared secrets (§5.3) |
| `_schema` | `{ "id": …, "version": … }` identifying the schema this line validates against |

Every line **MUST** stand alone. A consumer should not need to keep state from earlier lines to
interpret a later one. That is why `run` is on every line and not only on the first: a pipe can
supply the context for a moment, but a line read out of a shared stream tomorrow cannot recover
which run it belonged to, and two runs interleaved on one terminal cannot be told apart.

**One sequence per run, across every stream.** A run holds a single counter. Every line it emits, on stdout, stderr or into the receipt, takes the next value. `seq` exists because wall clocks move backwards under clock adjustment. `seq` orders the records within a run; it does not necessarily order the real-world times of the effects they describe. Ordering within a run **MUST** use `seq`.

**Time is not causality.** `t` records the writer's clock. Across runs, `t` **MAY** define a named display order or a writer-reported temporal window, and it **MUST NOT** be taken to establish happens-before or data dependence between runs ([RFC 0001](../docs/rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md#c7-causality-is-not-chronology), C7).

A line written to more than one stream, for example an error that goes to stderr and is also
recorded in the receipt, is one event and **MUST** carry the same `seq`, the same `t` and the same
`event` in every copy. A copy **MAY** carry fields another copy omits, for example a fuller
`detail` in the receipt, but copies **MUST** agree on every field they share. The pair
`(run, seq)` therefore identifies an event uniquely, and a consumer merging streams **MUST** treat
two lines with the same pair as one event. Remembering which pairs it has seen is deduplication,
not interpretation, and does not conflict with the stand-alone rule above. Because the bootstrap
line (§3.1) is the first line a run emits on any stream, it is always `seq: 0`; every other line
is `seq >= 1`, and nothing else is pinned. The one exception is a run that fails before it can
bootstrap (§3.2), whose single diagnostic line is `seq: 0` instead.

### 1.4 Reading the streams

The rules above bind the writer. These bind a reader, because the cases §6 names as
unconstrainable, a native crash or a library writing to a file descriptor behind the program's
back, will happen, and a reader that aborts on the first stray byte is broken by exactly the case
the spec admits.

- A reader **MUST** buffer until a newline before parsing. A read chunk or a flush is not a line
  boundary; valid JSON that arrived across two reads is not garbage.
- A complete line on **stderr** that is not a JSON object **MUST** be quarantined: kept, reported
  as a defect attributed to the run, and never treated as a result or an error of the protocol.
- A complete line on **stdout** that is not a JSON object is a contract failure of the writer
  (§1), and the reader **MUST** report it as such.
- An unterminated fragment at EOF on any stream is quarantined and reported; it is not a line
  (§5.4).
- A reader **MUST NOT** treat a quarantined line as evidence of anything beyond the fact that the
  writer, or something sharing its descriptors, wrote it.

### 1.5 What makes a line invalid

A line is invalid when it breaks a rule below, whatever its schema says about the rest of it. The
rules are about the text of the line, which a schema cannot see, so they bind the writer as well
as the reader. They were ruled on 2026-12-02 (flyingrobots/parley-vous#255, #256).

A line is JSON (§1.1). Text that is not JSON, such as `01`, `+1`, `.5`, `NaN` or a number with no
digits, is not a line at all (§1.4), and the rules below start from a line that is.

1. **An integer is a whole number from -(2^53-1) to 2^53-1, written as one.** 2^53-1, which is
   9007199254740991, is the largest integer that an IEEE 754 double-precision number, the number
   type of ECMAScript and of the JSON parsers most programs use, holds exactly; below it no reader
   has to round a bound or a value. The rule covers every field a schema declares `integer`: each
   one in every message schema of this repository has a `maximum` of at most 9007199254740991 (and
   `end.status`, 255), and a tool's own schema (§4.2) **MUST** give its integer fields bounds that
   are inside the range, as the example in §4.2 does. A value outside the range is invalid even
   where a schema states no bound, and a schema's `minimum` and `maximum` narrow the range and
   never widen it. An integer is written as digits with no leading zero, with a leading `-` only
   where a `minimum` below zero admits it, and **MUST NOT** carry a fraction or an exponent: `1.0`
   and `1e2` are integers to JSON Schema, and they are not integers on a line. **`-0` is not an
   integer on a line**: zero is written `0`, in every integer field, and `-0`, `-0.0` and `-0e0`
   are invalid. A number in a free value (`JSON`, `JSONObject`) or in a member that no schema
   names is not an integer field, and this rule does not limit it. This rule and rule (A) of §4.5
   do not conflict: rule (A) says when two schema files state one JSON value, and there `1`,
   `1.0` and `1e0` are one number, while this rule says what may be written in an integer field
   of a line, and there only `1` is.
2. **A repeated member name makes a line invalid**, in any object at any depth: in the fields the
   schema names, in the fields it does not (`extra`) and inside a free value. Two names are the same
   when they are the same sequence of code points once escapes are read (`"a"` and `"\u0061"` are
   one name; `"\u00e9"` and `"e\u0301"` are two). JSON leaves the meaning of such text to the parser
   (RFC 8259 §4); here it has none.
3. **`null` makes a line invalid wherever the schema does not allow it.** A field that is optional
   is absent, not `null`. `null` is valid where the schema's type admits it, as a free value does,
   and in a member that no schema names, which is a free value too (the schemas are open, §4.5).

**What a writer does.** A writer **MUST NOT** write a line that breaks a rule above. It writes an
integer as digits, refuses a float in an integer field however whole its value, and refuses a
document in which two keys come out as one name, so the line it writes never needs a reader's
refusal.

**What a reader does.** A reader **MUST** refuse such a line: take no value from it. It
**MUST NOT** pick one of two values for a repeated name, drop one, read a `null` as an absent
field, round an integer that is too large, or read `1.0` as `1`, whatever else in the line would
validate. It reports the refusal in the vocabulary of this specification:

- A line whose text is wrong, that is a repeated name or an integer field not written as digits,
  is **quarantined** (§1.4): kept verbatim, reported as a defect attributed to the run when it can
  be, and never a record. It is evidence of nothing beyond the fact that something wrote it.
- A record that breaks a constraint of the schema it is validated against (§4.5), such as a value
  above the `maximum` or a `null` the schema forbids, is **invalid** against that schema.

**What binds without the schema.** A reader that has no schema for a line's exact pair (§4.5), or
for a tool's own id (§4.6), reports the line as partial or unvalidated and does not claim to have
checked more than it did. Of the rules above it still applies these, to every line: rule 2, in
full; and rule 1 to the fields every line carries, `t` and `seq` (§1.3), which are integers
whatever the schema, so a `t` or `seq` that is not written as digits or is above 2^53-1 is
invalid. Rule 1 for any other field, and rule 3, need the schema to say which fields are integers
and which forbid `null`, and bind a reader that has it.

**Limits of a reader are not rules of the line.** A reader **MUST NOT** crash on any line, however
long or deeply nested, and **MAY** have limits of its own: how deeply a line nests is one. A line
beyond a reader's limit is not invalid, since another reader may read it. That reader holds it back
and reports it as **unreadable by it**, naming the limit, in a defect of its own and never as an
invalid line; it keeps the line verbatim, never returns it as a record, and names its run when it
can, so that it never folds that run into another. Every reader **MUST** read at least 64 levels of
nesting, counting the line's own object as the first; a writer is under no limit of this
specification, and a line is invalid only for the reasons above. Each implementation documents the
limits it has in its own documentation.

[`conformance/lines/cases.jsonl`](../conformance/lines/cases.jsonl) holds the normative examples
of all three rules, and of the 64 levels every reader must read, one whole line with its verdict
per case, and every implementation runs the same file. A case that an implementation gives another verdict is a defect of that implementation,
and a reader or writer that cannot yet give a case its verdict says so by naming the case.

---

## 2. Identity

### 2.1 Three identifiers, and why

| Id | Scope | Derivation |
| --- | --- | --- |
| `run` | One execution | Unique per execution, lexicographically sortable (ULID or equivalent) |
| `inv` | One *question* | **Content-addressed**: a digest over the tool, its version, the normalised arguments, and the **bytes of every declared input**. Tool-defined in v0.3 (§2.2) |
| `session` | A working period spanning runs | Supplied by the caller or inherited from the environment |

Two runs of the same question are still two events whose receipts must not collide, so `run` is required. A random `run` is unique only with high probability, and retention (§5.1) takes it to name one run's evidence, so a program **SHOULD NOT** start a run under a `run` that evidence in the directory its receipt would go to already holds (a receipt `<run>.jsonl`, a sidecar directory `<run>`, or anything its own retention set aside under that id) and chooses another instead. This guards against a collision and a cooperating writer, not a process of the same user that means harm. When no id can be shown free, the `startup.failed` line's id is unproven: uniqueness of a random `run` is probable, not an enforced invariant (the retention threat model, owner's ruling of 2026-12-04), and §3.2's placeholder stays reserved for an id that would carry a secret. Knowing they *were* the same question is what buys reuse and change detection, so a program **SHOULD** supply `inv`. v0.3 does not fix its derivation; a program that supplies it **MUST** document how (§2.2). Collapsing the two identifiers loses one or the other.

`session` is optional. A program **MUST** carry it when the caller supplies one and **MUST NOT**
invent one. `run`, `inv`, `session`, `tool` and `v` are never empty strings; an identity with no
content identifies nothing.

### 2.2 Computing `inv`

In v0.3 `inv` is **SHOULD** and its derivation is tool-defined. A shared derivation is the goal
for a later version, written from a real implementation and conformance vectors rather than
ahead of them; SHA-256 over canonical JSON, full-length encoding and role-preserving inputs are
the candidates to test, not rules. Until then, a program that supplies `inv` **MUST** document its derivation
and its scope, and **MUST** obey the constraints below, which are what make any derivation
worth having.

The derivation the Parley-vous core supplies is documented in its [`inv`
reference](../crates/parley-vous-core/src/write/inv.rs): SHA-256 over the UTF-8 bytes of a compact
JSON preimage whose object members, in every object at any depth and inside arrays, are ordered by
their names as sequences of unsigned UTF-16 code units (the property ordering of RFC 8785 §3.2.3),
with array order kept and no Unicode normalization. That is RFC 8785's property ordering only, not
its canonicalization: numbers are written exactly, as the numeric corpus pins them. The vectors are
[`conformance/inv/key-order.jsonl`](../conformance/README.md). A program **MAY** supply another
derivation instead, if it documents it as above.

`inv` **MUST** be derived from:

- tool name and version;
- the normalised argument vector, with flag order and defaults resolved;
- a digest of the **content** of every declared input, not its path.

`inv` **MUST NOT** incorporate wall-clock time, process id, working directory, temporary paths,
session id, the storage key of §5, or any value that varies between otherwise identical
invocations.

`inv` **MUST NOT** incorporate the value of any declared secret (§5.3). It **MAY** incorporate the fact that the secret was supplied, by name. A receipt carries `inv` beside every other component of its preimage, so a secret inside the preimage would be recoverable from the receipt by anyone who can guess it; a four-digit PIN falls in milliseconds. Excluding it means two invocations that differ only in a secret share one `inv`, which is why §2.3 and §5.3 forbid reusing a result from a redacted receipt.

The exclusion is transitive. A file whose content is a credential is a **secret source, not an
input**: it **MUST** be declared in `secrets` (§4.3) and **MUST NOT** be a declared input, and its
contents **MUST NOT** contribute to any input digest or to `inv`, directly or through a directory
digest, an archive, a manifest or a derived value. Removing `--token-file` from the inputs while
digesting its parent directory leaves the same hole. The receipt records the fact of supply by
logical name only. If a program cannot establish that exclusion, it **MUST** omit `inv` rather
than claim an identity it cannot make safe.

When `inv` is unavailable, a program omits the field. It **MUST NOT** emit a placeholder.

**Timing.** The bootstrap line (§3.1) **MUST NOT** wait on a directory scan or on stdin reaching
EOF; it carries `inv` only when the identity is already known. The receipt head (§5) is written
promptly with the declared inputs as descriptors (path, and a digest for each input already read)
and whatever else is known. Digests that arrive later, and `inv` once it can be computed, are
carried by one receipt metadata-finalisation record, `receipt.inputs`, emitted when the inputs
are settled and before `end`:

```json
{"event":"receipt.inputs","t":1795326412385,"seq":5,"run":"01JD3KQ8Z6V9X2M4N7P1R3T5W8",
 "inputs":[{"path":"src/tokens.css","sha256":"9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"},
           {"path":"-","role":"stdin","sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"},
           {"path":"vendor/","role":"tree","error":"input.unreadable"}],
 "producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},
 "_schema":{"id":"parley-vous.receipt.inputs","version":"1.0.0"}}
```

An input the program could not read is recorded with an `error` code and no digest; a run that
then fails still closes a complete failed receipt (§3.3) without that digest and without `inv`.
That is the run shown across this specification's examples: stdin was an input, so `inv` was not
known at the bootstrap line or the head, and `vendor/` was unreadable, so the run never had one.

> **The trap.** Hashing input *paths* rather than input *bytes* makes `inv` stable across an edit
> to the file. "Idempotent" then silently means "stale", and any cache built on it serves wrong
> answers. The identity is over the question *and its subject matter*.

### 2.3 What `inv` buys

Each of these holds only where no declared secret is involved on either side: the receipt's
`end.redacted` is `false` (§3.3, §5.3) and the invocation comparing against it supplied none. A
redacted receipt shares its `inv` with every run that differed only in a secret, so none of them
applies to it.

- **Change detection.** Same `inv`, same result ⇒ nothing moved within the declared input
  boundary.
- **Divergence detection.** Same `inv`, *different* result ⇒ the result diverged under the
  recorded input boundary. Hidden context, intentionally live data and a defect in the program
  are all consistent with that; the digest alone does not pick the cause, it only makes the
  divergence visible.
- **Reuse.** A prior receipt for the same `inv` **MAY** answer without recomputing, subject to the eligibility rules below. Reuse returns a previously produced result. It is not re-execution, which runs the computation again, and it is not replay, which reconstructs an execution under a contract of its own that this version does not define ([RFC 0001](../docs/rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md#c6-invocation-identity-has-a-limited-versioned-meaning-reuse-is-not-replay), C6).

A program **MAY** short-circuit on a known `inv`. If it does, it **MUST** emit the hit as an
event rather than silently serving a cached answer, and **MUST** offer a way to force recompute.
The event names the receipt it answered from and that receipt's run, which must itself have been
eligible: a successful, unredacted run, not the failed one the rest of this specification's
examples show:

```json
{"event":"cache.hit","t":1795326412350,"seq":2,"run":"01JD3KS9T4U8V1W5X2Y7Z3A6B9",
 "inv":"inv_7f3a9c1e","inv_derivation":"parley-vous-core/1","served_run":"01JD3KP5W2X8Y4Z1A7B3C9D6E2",
 "receipt_id":{"over":"receipt-bytes/1","alg":"sha256","hex":"c013d5660c9b7a750a9bf2555cddc8f859add026cc51cedbada0bbc8b4362bfb"},
 "receipt":"/work/site/.parley-vous/receipts/01JD3KP5W2X8Y4Z1A7B3C9D6E2.jsonl",
 "producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},
 "_schema":{"id":"parley-vous.cache.hit","version":"1.0.0"}}
```
`receipt_id` is a required `Commitment` whose `over` is `receipt-bytes/1`, and `inv_derivation` is
required alongside `inv`. `receipt` is an optional locator, absent where policy withholds it.
In this version of `parley-vous.cache.hit`, `receipt_id` asserts **identification only**: the
identity of the bytes that were served. A consumer **MUST NOT** read `receipt_id` as a statement
that anything was verified against an expected commitment (for example, when a component computed
its own `receipt_id`). A reused result makes no claim of fresh execution. The first component that
serves a cached answer **MUST** verify the bytes it serves against an expected commitment before
serving; a later minor version of the message will carry that verification claim explicitly.

Short-circuiting **SHOULD NOT** be the default, because inputs can be identical while the world is
not — a declared input set never captures everything. A matching `inv` on its own never
authorises skipping an effect or reusing an answer; it is one input to that decision.

Eligibility is checked on **both** sides. A program **MUST NOT** short-circuit when a declared
secret was supplied to the current invocation, or when the cached receipt carries `redacted` (§5.3).
Either run may have depended on which secret was used, and `inv` cannot tell, because §2.2 keeps
secrets out of it. Whether a declared secret was supplied is known from `argv` and the environment — checking
arguments and environment variables declared by any of the program's commands — and from resolving
every credential source declared by the running command, before the head is written (§5.3), so both
sides are decidable at the moment of choice. Sources declared only by another command **MUST NOT**
be resolved (§5.3). The rule reaches declared secrets, which include a
credential source declared by logical name (§4.3): a `.netrc` entry, a keychain item or a helper's
token counts as supplied when the program has a credential from it, and the head records that in
`redacted.sources`. A credential the program obtains from a source it did not declare is outside the
rule and invisible to a reader; a program that uses such credentials **MUST** declare the source or
**MUST NOT** short-circuit at all. The same two-sided rule binds a reader that serves cached answers
(§5.3): it decides the current side from that invocation's own receipt head, whose `redacted` is
mandatory when a declared secret was supplied, or, when the declaration names no credential source,
from its declaration together with its `argv` and environment, and **MUST NOT** serve when it
holds neither.

### 2.4 Evidence identities: receipt, artifact and evidence-set

A commitment over stored evidence hashes a domain prefix, a NUL byte (`0x00`), and the exact bytes under one of three domains ([RFC 0001](../docs/rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md#c9-receipt-identities-are-external-commitments-over-complete-bytes), C9, ratified by [ADR 0010](../docs/adr/0010-observer-geometry-compatibility.md)):

```text
hex = lowercase_hex( SHA-256( ASCII("parley-vous:" + over) || 0x00 || bytes ) )
```

| `over` | `bytes` | Exists when |
| --- | --- | --- |
| `receipt-bytes/1` | The receipt file, every byte, first to last | The file passes the framing grammar below |
| `artifact-bytes/1` | The file, every byte | Always: an incomplete receipt, a history segment as acquired, a projected copy, or any other file |
| `evidence-set/1` | The canonical manifest of §2.5 | The reader built one |

_Table 2.1. The three identity domains ([contracts Table 7](../docs/rfc/0001-contracts.md#receipt-artifact-and-evidence-set)). The same file has distinct digests under raw SHA-256, `receipt-bytes/1`, and `artifact-bytes/1`._

**The framing grammar of `receipt-bytes/1`.** The framing test reads the file's bytes and nothing else: no schema, no schema catalog, and no configuration of the reader enters it, so two readers that hold different schemas **MUST** agree on framing eligibility and on the `receipt-bytes/1` digest for any file. The test reads every line of the file. A file passes when all five conditions hold:

1. The file is not empty and its last byte is LF (`0x0A`). Its lines are the runs of bytes ended by each LF byte, and there are at least two lines.
2. Every line is a JSON object (as defined at the level of bytes below) with a top-level member `run` whose value is a string, and that string is equal on every line.
3. The first line has a top-level member `_schema` whose value is an object with a member `id` equal to the string `"parley-vous.receipt.head"` and a member `version` whose value is a string.
4. The last line has a top-level member `_schema` whose value is an object with a member `id` equal to the string `"parley-vous.end"` and a member `version` whose value is a string.
5. No line before the last has a top-level `_schema` object whose `id` is the string `"parley-vous.end"`.

**Grammar-read members and repeated names.** The grammar reads exactly four member names: `run` and `_schema` in each line's top-level object, and `id` and `version` in that line's top-level `_schema` object. A repeat of any of those four names where the grammar reads it **MUST** fail step 2 on every line, whether or not a later step needs the value: a line whose top-level object repeats `run` or `_schema` fails, and a line whose top-level `_schema` object repeats `id` or `version` fails. An implementation **MUST** detect the repeat in the text of the line rather than in a structure a JSON parser has already reduced to a first or last value. Thus an interior line `{"run":"r","_schema":{"id":"tool.step","version":"a","version":"b"}}` fails step 2 even though step 5 reads only its `id`. A member named `_schema` anywhere deeper inside a line is not read by the grammar, and a repeated name inside it is a validation failure (§1.5), not a framing failure. The `version` member **MAY** be any string: the grammar never asks whether a schema for it exists. Any future version of `parley-vous.receipt.head` or `parley-vous.end` that cannot satisfy this grammar takes a new domain, `receipt-bytes/2`; `receipt-bytes/1` is never altered.

**What "a JSON object" means in step 2.** The grammar is fixed at the level of bytes so that no parser's private limits change whether a file is framed:

- A line is a JSON object when its bytes are valid UTF-8 and match, whole, the `object` production of [RFC 8259](https://www.rfc-editor.org/rfc/rfc8259) with optional `ws` (`0x20`, `0x09`, `0x0A`, `0x0D`) before and after it. No numeric range, nesting depth, or line length limit enters the grammar: a member `"x":1e400` and a value nested 200 deep are JSON objects here.
- Bytes that are not valid UTF-8 (for example a raw byte `0xFF`) are not a JSON object and **MUST NOT** be replaced with U+FFFD before the test. A leading UTF-8 byte-order mark (`EF BB BF`) is not RFC 8259 whitespace and fails step 2. An escape sequence that names an unpaired surrogate (`\ud800`) is grammatical RFC 8259 JSON, and the line is a JSON object.
- The four grammar-read member names, and the values of `run`, are compared as sequences of code points after JSON string escapes are decoded: a surrogate pair decodes to one Unicode scalar value, and an unpaired surrogate escape stays itself. Thus `"run":"A"` and `"run":"\u0041"` are equal.
- An implementation that cannot decide a line within its own resource limits (§1.5 permits reader limits such as nesting depth or numeric representation) **MUST** assign the file no `receipt-bytes/1` identity and report that it did not decide (`undecided`). It never reports the file as not framed. Two conforming implementations therefore never disagree on framing for one file, though one may decline to decide.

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

_Table 2.2. Framing eligibility by file ([contracts Table 7a](../docs/rfc/0001-contracts.md#receipt-artifact-and-evidence-set)). A file that fails any step has no `receipt-bytes/1` identity and keeps its `artifact-bytes/1` identity._

**Framing, validation, and reuse eligibility are separate.** Identity eligibility and the `receipt-bytes/1` digest are pure functions of the file's bytes. Structural validity and reuse eligibility (§2.3) are a reader's assessments. For a file that passes all five steps, a gap or repeat in `seq`, a record that fails its own schema (including an `end` whose `status` fails its schema), a line breaking a §1.5 rule outside the four grammar-read members, and a head or `end` at a version the reader holds no schema for are validation findings: the file keeps its `receipt-bytes/1` identity, is ineligible wherever full validation is required, and two readers with different schema catalogs **MAY** assess its validity and reuse eligibility differently while agreeing on framing and digest. Retention's bounded tail check (§5.1) decides whether a receipt may be deleted and is distinct from this framing grammar, which has no line-length limit.

**Byte semantics and domain boundaries.**

- **A commitment names bytes, not a copy.** A verbatim copy of a receipt in another directory, store, or capsule has the same `receipt-bytes/1` identity; copies are distinguished by where they are held (a manifest `source` or retention custody), never by the digest.
- **Only LF ends a line** (§1.4). A CR (`0x0D`) before LF is RFC 8259 whitespace inside the line and is hashed as stored; nothing is normalised.
- **Nothing follows `end`** (§3.3, §5.1), and a final line without LF is ignored (§5.4), so a file with trailing records after `end` or without a terminating LF fails framing and has no `receipt-bytes/1` identity.
- **Sidecars are outside the receipt bytes.** A receipt commits to each sidecar through its `sidecar` record (`bytes`, `sha256`); a claim depending on a sidecar verifies the sidecar file against that record.
- **Raw `sha256` fields stay raw.** `InputDescriptor.sha256`, `sidecar.sha256`, and `history.transform.sha256` are unprefixed SHA-256 digests over their bytes. The same file therefore yields distinct digests under raw SHA-256, `receipt-bytes/1`, and `artifact-bytes/1`, so one cannot be passed off as another:

```sh
{ printf 'parley-vous:receipt-bytes/1\0'; cat receipt.jsonl; } | shasum -a 256
```

### 2.5 The canonical manifest

An `evidence-set/1` identity hashes the canonical UTF-8 bytes of an evidence manifest under the formula of §2.4. The manifest uses a closed canonical JSON subset with no numbers, booleans, or `null` values; any future manifest carrying additional or different members takes a new domain, `evidence-set/2`, rather than extending `evidence-set/1` (§4.5's open-object rule applies to protocol messages, not to this canonical format).

**Membership rules.**

- **The inventory** is every unit that listing the authorized sources showed, fixed by that listing before any window or filter is applied and before anything is loaded.
- **The entries** are the acquisition evidence for that inventory, and nothing else. Each unit of the inventory has the entry of Table 2.4 for what acquiring it found.
- **Failed sidecars.** A sidecar named by a loaded receipt that failed to resolve adds one `defect` entry; it is evidence found while loading and does not join the inventory. Its `source` is the receipt's `source`, its `receipt_unit` is that receipt's own `unit` within that source, its `unit` is the `path` stated by the `sidecar` record (relative to the receipt's directory, §5), and its `code` is `"unavailable"` or `"invalid"`. `receipt_unit` is **REQUIRED** on a sidecar's defect entry and **MUST NOT** appear on any other entry (an inventory defect, a `receipt` entry, or an `artifact` entry); its presence distinguishes a failed sidecar from an unacquired inventory unit. Two receipts of one source naming the same missing sidecar path produce two entries differing in `receipt_unit`. One receipt naming one missing sidecar path more than once with the same `code` produces one entry per distinct `(source, receipt_unit, unit, code)`. Sidecar failure and receipt identity are separate: the receipt keeps its own `receipt` entry and `receipt-bytes/1` identity.
- **Unusable sidecar paths.** Where a `sidecar` record states a `path` that is absolute or leaves the receipt's directory (`sidecar.escapes_bundle`), or states no `path`, an empty `path`, or a `path` that is not a string, there is no safe relative unit coordinate and a reader **MUST NOT** fabricate one: no manifest is built. In each such case the defect keeps its `loss.by` entry under [contracts Table 3](../docs/rfc/0001-contracts.md#parley-vouslens) (except where the sidecar belongs to a withheld run, which has no loss entry of its own under [contracts Table 3d, row 3](../docs/rfc/0001-contracts.md#parley-vouslens)), the lens reports `identity: unidentified` under a policy that discloses identity (or `withheld` under one that withholds it), and the receipt itself keeps its `receipt-bytes/1` identity.
- **Complete inventory required.** A manifest **MUST NOT** be built over part of its inventory. If any unit of the inventory was never attempted (such as on a drill-down that opens only named receipts or a read halted by budget), no manifest is built, and the lens reports `unidentified` (`withheld` under a withholding policy).
- **Relative coordinates only; valid UTF-8 required.** Each entry names its logical `source` key and relative `unit` name; an absolute path, host name, or other locator **MUST NOT** enter the manifest. A unit name whose bytes are not valid UTF-8 cannot be encoded: no manifest is built, and the lens reports `unidentified` (`withheld` under a withholding policy).

**Canonical encoding rules.**

1. The manifest is one JSON object in UTF-8, with no byte-order mark, no whitespace outside strings, and no trailing newline.
2. The only values permitted are objects, arrays, and strings; no number, boolean, or `null` appears. Any quantity encoded in a string **MUST** match `0|[1-9][0-9]*`.
3. Every object's members appear in the exact order listed in Table 2.3 and Table 2.4. An optional member with nothing to state is omitted. `unknown` is always written explicitly, never omitted.
4. Every string escapes `"` as `\"`, `\` as `\\`, U+0008 as `\b`, U+0009 as `\t`, U+000A as `\n`, U+000C as `\f`, U+000D as `\r`, and every other code point below U+0020 as `\u00` followed by two lowercase hexadecimal digits. Every other Unicode scalar value is written directly as UTF-8 with no Unicode normalisation. A string containing an unpaired surrogate cannot be encoded as UTF-8, and the manifest is not built.
5. `sources` and `entries` are each sorted ascending by comparing each element's encoded UTF-8 bytes as unsigned bytes, a proper prefix first. Implementations **MUST NOT** use native UTF-16 or locale string sorting (for example, `U+FF5E` encodes as `EF BD 9E` and sorts before `U+10000`, `F0 90 80 80`, whereas UTF-16 orders them opposite).
6. Two entries with identical encoded bytes cannot arise from a single listing; if they arise, the manifest is not built and the lens reports `unidentified` (`withheld` under a withholding policy). Two differing observations of one inventory unit — two entries without `receipt_unit` sharing `(source, unit)` — are conflicting evidence and **MUST** both be kept, sorted by rule 5. Two sidecar defect entries sharing `(source, unit)` and differing in `receipt_unit` are two distinct receipts naming the same relative path and are not a conflict.

```text
{"manifest":"evidence-set/1","sources":[…],"inventory":…,"stable":…,"entries":[…]}
```

| Member | Value |
| --- | --- |
| `manifest` | The fixed string `"evidence-set/1"` |
| `sources` | Non-empty array of `{"key":…,"kind":…,"location":…}` objects, sorted as rule 5; keys match the lens's `evidence.sources` |
| `inventory` | `"established"` or `"unknown"`, matching `coverage.inventory` |
| `stable` | `"stable"`, `"unstable"`, or `"unknown"`, matching `evidence.stable` |
| `entries` | Array of entries given by the membership rules and rule 6, each in a form of Table 2.4, sorted as rule 5 |

_Table 2.3. Top-level members of the canonical manifest, in order ([contracts Table 8](../docs/rfc/0001-contracts.md#the-canonical-manifest))._

| Entry kind | Members, in order |
| --- | --- |
| A complete receipt | `{"kind":"receipt","source":…,"unit":…,"id":{"over":"receipt-bytes/1","alg":"sha256","hex":…}}` |
| Another file acquired | `{"kind":"artifact","source":…,"unit":…,"copy":…,"id":{"over":"artifact-bytes/1","alg":"sha256","hex":…}}`, with `copy` one of `"incomplete"`, `"segment"`, `"projected"` |
| An inventory unit that could not be acquired | `{"kind":"defect","source":…,"unit":…,"code":…}`, with `code` `"unavailable"` or `"invalid"` and no `receipt_unit` |
| A sidecar that failed to resolve | `{"kind":"defect","source":…,"receipt_unit":…,"unit":…,"code":…}`, with `receipt_unit` the naming receipt's `unit` and `code` `"unavailable"` or `"invalid"` |

_Table 2.4. Legal manifest entry forms and exact member order ([contracts Table 9](../docs/rfc/0001-contracts.md#the-canonical-manifest)). A `receipt` or `artifact` entry never carries `receipt_unit`._

**Exclusions and scope.** A resolved sidecar (already committed by its receipt's `sidecar` record), a schema document, any absolute path or locator, and the read's own receipt **MUST NOT** enter the manifest. The manifest binds what evidence was held, not the query, policy, reader version, budget, or fold. A basic reader need not build a manifest and then writes `unidentified` (or `withheld` under a withholding policy).

**Conformance vectors.** [`conformance/identity/`](../conformance/identity/README.md) holds the hand-written normative test vectors for §2.4 and §2.5 — covering every domain, every row of Table 2.2, repeated grammar-read members, byte-level JSON inputs, schema-catalog independence, manifest string escaping, astral UTF-8 sorting, source membership, and failed or unusable sidecar records — verified by three independent test oracles (`oracle.sh`, `oracle.ts`, `oracle.py`).

---

## 3. The run: bootstrap, startup failure, end

A run opens with one line and closes with one line. Between them, every stream carries the events of §1.3. Four facts about a run are separate and each has its own evidence: that it **completed** (an `end` event exists, §3.3), that it **succeeded** (`end.status` is `0`), that its output **validates** (§4.5), and that it is **eligible for reuse** (§2.3, §5.3). None implies another.

### 3.1 The bootstrap line

The **first** line the run emits on any stream, and so the first line of stdout, emitted
**before work begins**. It is written to stdout only; it is not mirrored into the receipt, whose
first line is the receipt head (§5).

Before announcing the receipt path, a program **MUST** create the receipt file, or reserve it
exclusively, so the path it prints exists. Then it emits the bootstrap line, the receipt head,
and the command's output, in that order.

```json
{"event":"run","t":1795326412345,"seq":0,
 "tool":"theme-book","v":"0.2.1",
 "run":"01JD3KQ8Z6V9X2M4N7P1R3T5W8","session":"ses_9c4f",
 "paths":{"receipt":"/work/site/.parley-vous/receipts/01JD3KQ8Z6V9X2M4N7P1R3T5W8.jsonl"},
 "producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},
 "_schema":{"id":"parley-vous.run.bootstrap","version":"1.0.0"}}
```

It **MUST** be emitted before the work starts, not after it finishes. **If the run crashes, the
caller still needs to know where the partial receipt is** — and a path printed at the end is a
path you never get on the failure path.

The bootstrap line **MUST** stay small. The argv echo, the resolved interpretation and the input
digests belong in the receipt's own first line (§5).

`v` is the program's own version. `_schema.version` on the same line is the version of the
bootstrap schema. They move for unrelated reasons (§4.4) and agree only by coincidence. `paths`
names the files this run writes; `receipt` is the only one the protocol defines, and a program
**MAY** add others it documents.

### 3.2 Startup failure

A run that cannot reach the bootstrap line, because no receipt location is usable, the
arguments cannot be parsed, or the program cannot read its own declaration, **MUST NOT** fabricate
a bootstrap line naming a receipt that does not exist. It emits exactly one line, on stderr, and
exits `3` (§3.4):

```json
{"event":"startup.failed","t":1795326412345,"seq":0,"run":"01JD3KT1F6G2H8J4K9L3M7N5P1",
 "tool":"theme-book","v":"0.2.1","code":"startup.receipt_unwritable",
 "problem":"No writable receipt location: .parley-vous is read-only and ~/.local/state is not writable",
 "remedy":"make .parley-vous writable or set XDG_STATE_HOME to a writable absolute path",
 "producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},
 "_schema":{"id":"parley-vous.startup.failed","version":"1.0.0"}}
```

It carries `run` because the execution still has an identity, `seq: 0` because it is the only line
the run emits, and the §6 error fields because it is an error. Its `code` is in the `startup.`
namespace, so a reader can tell a startup failure from a command's own error codes without
reading the event name. The one case in which `run` is not the execution's own identity is a program
that cannot choose a run id free of a declared secret (§5.3: the envelope is never redacted, so a
candidate would print the secret): the line then names the placeholder `00000000000000000000000000`,
twenty-six zeros. The placeholder is public and is used even when a declared secret occurs in it,
and it is **not a run identity**: no run has it, many startup lines carry it, and a reader **MUST
NOT** group lines or receipts by it. A receipt file that cannot be created although its directory is usable
is a startup failure too (§3.1 makes creation a precondition of the bootstrap line), so it exits
`3`, not `4`. There is no receipt and no `end`.
This is the one line a run may emit without a bootstrap line before it.

The bootstrap line is the boundary for a usage error (an unknown flag, a bad value, a missing
argument). One found before it is a startup failure: this one line and exit `3`. One found after it
is a command error: a complete failed receipt and exit `2` (§3.4, §6). Where a program checks its
arguments decides which, so a program **MUST** document where it checks them, and **SHOULD** check
them before the bootstrap line, because a mistaken call did no work and a receipt of it is noise.

### 3.3 The terminal event

A run that bootstrapped **MUST** close with an `end` event, the final logical event of the run,
written to stdout and to the receipt as one event (§1.3: same `seq`, `t` and `event`). Its `seq`
is the run's final sequence number; there is no separate field for it.

```json
{"event":"end","t":1795326412401,"seq":9,"run":"01JD3KQ8Z6V9X2M4N7P1R3T5W8",
 "status":2,"receipt":"/work/site/.parley-vous/receipts/01JD3KQ8Z6V9X2M4N7P1R3T5W8.jsonl","redacted":true,
 "producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},
 "_schema":{"id":"parley-vous.end","version":"1.0.0"}}
```

- `status` is the exit status the process is about to exit with (§3.4). The run shown across this
  specification's examples reported an error (§6) and closes with `2`.
- `receipt` repeats the receipt path, so the last line a reader sees names it as well as the
  first.
- `redacted` is `true` when a receipt head that carries `redacted`, or any `redaction` event, is known to have reached the receipt, **or** when its append may have written receipt bytes: an append whose outcome is unknown, or one that failed after some of the line landed (§5.3). Every redaction in the run is recorded by one of those two, so this one flag is the aggregate a reuse decision (§2.3) reads, not the writer's memory. It fails closed: a wrong `false` hides a redaction, while a needless `true` only says the receipt is to be read as redacted.
  - The flag is sticky for the run. Once set, a later write that succeeds does not clear it.
  - An outcome that guarantees no byte of the line reached the receipt (the file is not there, a
    write stopped before its first byte, no append was made) does not by itself set it.
  - An append whose outcome is uncertain is still a failed receipt sink (§5.4): it is reported
    where a sink still works, and the run closes with `4`. `redacted: true` establishes nothing
    about delivery, durability or completeness.
  - `end` is one event: every copy of it carries the same `redacted`, fixed with its other
    contents when its emission begins.

Once emission of `end` begins its contents are fixed. A program **MUST NOT** emit a replacement
`end` and **MUST NOT** emit any line after it, on any stream, an error line included. A write or
close failure during or after the emission of `end` is carried by the exit status alone: the
process exits `4` (§3.4), the `end` already written keeps the status it carried, and a reader
holding both **MUST** report the disagreement rather than pick one. A sink failure **before**
`end` is reported as an error line where a sink still works (§5.4), and `end` then carries `4`.

A failed command still finishes: an `end` with a non-zero `status` closes a **complete failed receipt**. A receipt or stdout capture with no `end` is **incomplete lifecycle evidence**. A capture that does not contain an `end` record does not, by that absence alone, establish whether the run finalized. EOF is not success.

An admitted protocol `error` record (§6) in such a capture is evidence in its own right that the run reported an unrecovered failure. It is not evidence that the process terminated, or of which effects occurred.

`end` records the producer's terminal outcome. It cannot make independent file and pipe writes
atomic; a startup failure (§3.2) and a failure of the output or receipt sinks (status `4`) are the
named exceptions to the two-copy guarantee.

### 3.4 Exit status

| Status | Meaning |
| --- | --- |
| `0` | The command completed and succeeded. |
| `2` | The command failed and reported a structured error (§6), a usage error found after the bootstrap line included (§3.2). |
| `3` | Setup failed before the bootstrap line, a usage error found there included; the only output is the §3.2 diagnostic. |
| `4` | Protocol output, receipt writing or finalisation failed, including a failure while writing the bootstrap line. Whatever remained possible through working sinks was preserved, subject to the immutable `end`: a run whose bootstrap write failed still closes its receipt with `end` carrying `4`, since the receipt was created first (§3.1). A record withheld because redaction left it invalid under its declared schema, or because the program could not evaluate the schema document it holds for it (§5.3), is protocol output that could not be written, and gives this status too. |
| signal-derived | Termination by signal: the documented exception. Terminal output may be absent. |
| other | Tool-owned and documented by the tool. A tool **MUST NOT** redefine `0`, `2`, `3` or `4`. |

A condition the program recovered from, so that the command still succeeded, is a warning (§6),
not a terminal error, and does not change the status. When a run both reported a structured
error and suffered a sink failure, `4` takes precedence: the protocol failed, and the reader can
still see the error line where it was written.

---

## 4. Self-description

### 4.1 Discovery is a run

`--schema` and `--help` are how a caller learns the contract before it runs anything, so their
output is held to the contract too. A discovery invocation **is a run**: it bootstraps (§3.1),
writes its receipt (§5), carries the §1.3 envelope on every line, and closes with `end` (§3.3).
Its effects are bookkeeping only. Two message types carry discovery:

- A **`command`** line describes one command: its name, a one-line intent, the effects it
  declares (§4.3), the secrets it declares (§5.3), and the message types it can emit.
- A **`schema`** line carries one message schema, with the `id` and `version` the schema pins and
  the JSON Schema document itself.

### 4.2 `--schema` and `--help`

`app --schema` **MUST** emit one `command` line per command and one `schema` line per message
schema the program can emit, then exit `0`. This is the machine counterpart of `--help` and makes
a program self-describing without a registry. Output discovery is not the same as **capability**
discovery, and a caller that cannot find out what questions a tool answers will go read its
source and guess; the `command` lines are the answer.

`app <command> --help` **MUST** emit the `command` line for that command, then a `schema` line for
its success output and one for **every error type it can produce**. Every command can produce a
startup failure (§3.2), so that list includes `parley-vous.startup.failed` beside the command's own error
types.

```json
{"event":"schema","t":1795326412402,"seq":2,"run":"01JD3KR2A7B4C9D1E6F3G8H5J2",
 "id":"theme-book.count","version":"1.0.0",
 "schema":{"$schema":"https://json-schema.org/draft/2020-12/schema",
           "$id":"https://flyingrobots.dev/theme-book/schemas/theme-book.count/1.0.0",
           "type":"object","required":["event","t","seq","run","value","_schema"],
           "properties":{"event":{"const":"result"},"value":{"type":"integer","minimum":0,"maximum":9007199254740991}}},
 "producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},
 "_schema":{"id":"parley-vous.schema","version":"1.0.0"}}
```

### 4.3 Declared effects

A command's description, its `command` line (§4.1), **MUST** declare its effects:

```json
{"event":"command","t":1795326412401,"seq":1,"run":"01JD3KR2A7B4C9D1E6F3G8H5J2",
 "name":"count","intent":"Count the colour tokens declared under the working directory",
 "effects":{"reads":["<cwd>/**/*.css"],"writes":[],"network":false,"idempotent":true,
            "bookkeeping":[{"op":"create","scope":".parley-vous/receipts/"},
                           {"op":"create","scope":".parley-vous/.gitignore"},
                           {"op":"delete","scope":".parley-vous/receipts/"},
                           {"op":"create","scope":"$XDG_STATE_HOME/parley-vous/"}]},
 "secrets":["--token","THEME_BOOK_TOKEN","netrc"],
 "emits":[{"id":"theme-book.count","version":"1.0.0"},{"id":"parley-vous.error","version":"1.0.0"}],
 "producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},
 "_schema":{"id":"parley-vous.command","version":"1.0.0"}}
```

`writes` lists **subject-matter** writes: what the command exists to change. `writes: []` means
the command changes nothing it was asked about; it does not mean the filesystem is untouched,
because every conforming program writes evidence. Those writes are declared separately, in
`effects.bookkeeping`: the receipt and its sidecars (§5), the local ignore file (§5.2) and
retention operations (§5.1), each with an operation (`create`, `append`, `delete`) and a scope,
so creation and deletion are distinguishable and nothing a program does to the filesystem is
undeclared. Bookkeeping is observable behaviour, not an exemption; it cannot cover a mutation the
command was asked to make.

**Declared before performed.** A program declares a bookkeeping effect before it performs it.
Placement is the one exception the order forces: the receipt head is the receipt's first line, so
the receipt, its directory and the local ignore file (§5.2) exist before the head that declares
them can be written. Any other bookkeeping, a directory for the history stream (§8) included, is
performed only once the head that declares it is in the receipt. This paragraph is a draft under
Unreleased in the changelog
([flyingrobots/parley-vous#369](https://github.com/flyingrobots/parley-vous/issues/369)).

`secrets` names the arguments, environment variables and credential sources whose values are secrets
(§5.3): an argument by its flag, a variable by its name, and a file or other implicit source by a
logical name such as `netrc` or `keychain:github`. It is part of the same declaration, so a caller
learns before running what the receipt will not contain. A command with no secrets declares an empty
list.

A caller needs to know whether something mutates **before** running it. Every command **SHOULD**
accept `--dry-run`. A dry run emits the bootstrap line, writes its receipt and any evidence
sidecars, and performs no subject-matter writes, no mutating remote action and no retention
deletion. Its receipt describes what would have happened, not effects that occurred, and the
bootstrap line and receipt head both carry `dry_run: true` so no reader mistakes one for the
other.

### 4.4 Schema versioning

- Every message type has a JSON Schema published in the repository under `schemas/`.
- **The message SDL is the source of every Parley-vous message shape.** The shape of each
  `parley-vous.*` message is defined in [`spec/parley-vous.graphql`](parley-vous.graphql):
  GraphQL SDL as Wesley reads it, with Parley-vous's own `@parley_vous_*` directives. A change to a
  message's shape is a change to the SDL.
- **The committed JSON Schema is the contract, and is the SDL's.** Each committed
  `schemas/<id>.schema.json` **MUST** equal, as a JSON value (§4.5), the schema generated from
  the SDL at the same commit. The JSON Schema, not the SDL, is what a `schema` line carries
  (§4.1), what §4.5 and §4.6 version and resolve, and what a reader validates against. A reader
  **MUST NOT** need the SDL, or the program that generates from it, to validate a line.
- **Each message type is versioned separately from the program's own version.** They change for
  unrelated reasons; coupling them forces false breaking changes on every release and hides real
  ones inside a patch bump.
- Schemas **MUST** be validated against real output in the program's own tests, line by line. A
  schema nothing checks drifts from what it describes, and is then worse than no schema because it
  is believed.

This repository meets the rule: `bun run generate` writes each file under `schemas/` from the SDL
in a hermetic Docker image (flyingrobots/parley-vous#119). A file that is stale, that is, not what the
SDL generates, fails two checks. The one in `bun test` needs no Docker and compares each generated
file, and the SDL, with the digests the last generation recorded in `generated/manifest.json`, so it
catches an edit made without regenerating but not a file edited together with its recorded digest.
The other regenerates in the image and compares byte for byte, in the continuous-integration job
`generate` and in each release gate. The bundle the same run writes,
`generated/parley-vous.schema.json`, embeds every message schema unchanged under `$defs` so that a
validator can be given them all in one document. It is packaging, not a schema: it has no `$id` and
no version of its own, the only identities in it are the messages' versioned `$id`s, it is not under
`schemas/`, and a reader needs neither it nor the SDL.

### 4.5 Compatibility

Schema versions are SemVer in the core `MAJOR.MINOR.PATCH` form only, with no prerelease or
build metadata, and the number is a promise to readers:

- A **minor** bump **MAY** add optional fields that are safe to ignore. It **MUST** preserve the
  meaning and the constraints of every field the previous minor defined. A field's meaning is
  every contractual guarantee about its interpretation, its value and how the value is derived,
  whether a schema constraint or normative prose, a description included, states it. A
  guarantee the previous minor made **MUST** hold of every line of the new one; weakening or
  withdrawing it is a major change, even when every constraint stands. A minor **MAY** add a
  new mode, a new value with a meaning of its own, only where the previous minor's constraints
  already accept that value and its released prose already reserves further values and says how
  a reader handles one it does not know; every guarantee the previous minor made about the
  values it defined still holds. Widening a closed set, an `enum` or a `const`, narrows no
  constraint but changes one, so it is a major change. A minor is not a promise that the
  newer schema accepts every older line: a schema that is open to unknown fields cannot be,
  because an older line may already carry a value under a name the new minor defines. A reader
  that lacks the exact schema for a newer minor can still rely on the fields it knows.
- A **major** bump may remove, rename or retype a field, add a required one, narrow a
  constraint, widen a closed set, or weaken a guarantee. A reader **MUST NOT** report a line of a major it does not
  support as validated.
- A **patch** bump changes descriptions only, by an editorial correction or a clarification
  that preserves every guarantee of the version before it. "Descriptions only" does not permit
  a semantic change made in a description: a description that changes a field's meaning is not
  a patch, and is a minor or a major by the rules above.

These rules on meaning were made explicit on 2026-12-04 (flyingrobots/parley-vous#160) and
govern every schema version released from then on. `parley.lens` 1.1.0, released before them
under the protocol's former name, withdrew a guarantee of 1.0.0 as a minor; it stays released as
a recorded exception (flyingrobots/parley#146), and no version moves for it. A draft under
`Unreleased` still changes in place, as this section says below.

Parley-vous schemas are **open**: they do not set `additionalProperties: false` anywhere, nested
objects included, except on `_schema` itself. Each message schema pins both `_schema.id` and
`_schema.version` by `const` to its own exact id and version.

**Full validation is against the schema for the exact advertised `(id, version)` pair.** A reader
**MUST NOT** run another version's schema over a line and call the result validation, not even
the latest schema of the same major. When a reader has no schema for the exact pair it **MAY**
check the version-independent core, which is the §1.3 envelope and the shape of `_schema`, and
it **MUST** report that result as partial, never as validation of the advertised contract; a
reader that runs no such check reports the line as unvalidated. A conformance checker **MUST
NOT** turn "the part I recognise passed" into "the contract passed".

A schema version whose changelog entry is still under `Unreleased` is a draft and **MAY** change
in place; a draft change is recorded in that entry rather than as a bump. The `maximum` that §1.5 gives every
integer field is such a change: it is recorded under `Unreleased`, and no version moves for it. A release is a version
heading in `CHANGELOG.md` that names the schema versions it publishes. A released schema version
is immutable: the release snapshots it, and the snapshot is what the pair resolves to from then
on (§4.6). The snapshot is frozen byte for byte: no byte of it changes after the release.

**Rule (A).** A top-level schema file holds a released version when it states the same JSON value
as that version's snapshot. Two JSON texts state the same value when their values are equal as
JSON Schema 2020-12 defines equality (core §4.2.2): objects with the same member names and equal
values, whatever the order of the members; arrays with equal items in the same order; strings with
the same sequence of code points, however they are escaped; numbers with the same mathematical
value, however they are written; and the same booleans and `null`. A number is the value its text
states, not the value a particular parser rounds it to: `1`, `1.0` and `1e0` are one value, while
`9007199254740992` and `9007199254740993` are two, and so are `0.1` and `0.10000000000000001`.
Whitespace, member order, string escapes and the spelling of a number are therefore not part of a
schema version, and generating a released version's file again does not move its version for them.
Any difference in value is a change: a top-level file **MUST NOT** hold a released version with a
value that differs from its snapshot, and the first change after a release moves it to a new draft
version.

A schema file **MUST NOT** repeat a member name within one object. JSON leaves the meaning of such a
text to the parser (RFC 8259 §4), so it states no single value, and a file that does holds no
version.

A draft's version string does not identify exact bytes, so a fixture or test outside the repository that holds the draft **MUST** pin a source commit or the schema's digest, and a
reader built from a draft holds whichever bytes it shipped and **SHOULD** state their commit or
digest until a release exists.

Every message type starts at `1.0.0` under the `parley-vous.` prefix, under this section's rules.
Its first release is the first dated heading in `CHANGELOG.md` that names its version. A schema
released under the protocol's former name is not one of these versions ([History](#history)).

How a reader treats a line it cannot fully read. The validation status is this section's. The last
column is what the Law of Non-Overstatement (§1.2a) requires of a reader:

| The line | Validation status | May the reader fold on it, resolve `from` through it, or rule it eligible for reuse? |
| --- | --- | --- |
| A known `(id, version)` with a member the schema does not define | Validated | Yes, for any conclusion that does not depend on the unknown member, which is not interpreted. A conclusion that would depend on it is not drawn |
| A known pair with an unknown value in a reserved-open member | Validated | Only as far as that member's stated fallback allows. Where the fallback is "unknown", every conclusion that depends on the member is not drawn |
| A known pair with a value outside a closed set | Invalid | No |
| A protocol id at a version the reader has no schema for | Partial, reported as partial | No |
| A tool-owned id | Tool-owned; validated only against a schema the tool published | It is a result record: compared for folding as today, never a source of protocol claims |

_Table 4.5. The extension table (OG-28). A reader folds on a line, resolves `from` through it, or rules it eligible for reuse only as the last column allows._

### 4.6 Resolution

`_schema.id` and `_schema.version` are identifiers, not fetch instructions. A reader resolves the
pair to the schema it ships with for exactly that id and version, and applies §4.5 when it has
none. The `$id` inside each published schema is
`https://flyingrobots.dev/parley-vous/schemas/<id>/<version>` and is likewise an identifier; it is
not required to be served. The current version of each schema lives at `schemas/<id>.schema.json`
in this repository, the JSON Schema of the SDL (§4.4; generated from it, flyingrobots/parley-vous#119), and is a draft while its changelog entry is
under `Unreleased`. Each released version is snapshotted, immutable and frozen byte for byte, at
`schemas/released/<id>/<version>.schema.json`; the `CHANGELOG.md` entry for the release that
published it is the pointer. A pair resolves to its snapshot; a top-level file that holds the same
released version is the same JSON value (§4.5, rule (A)). A reader ships the snapshots it supports.

A reader that ships no schema for a line's `_schema.id`, for example a tool-owned result such as
`theme-book.count`, **MUST NOT** validate that line against any other schema. It **MAY** parse the
line and pass it through, and **SHOULD** report that it did not validate it. Checking that the line
carries the §1.3 envelope fields is not validation against a schema and is permitted.

### 4.7 Formats

A message schema constrains some strings by a **format**: a name the schema's `format` keyword
carries. The eight names below are defined here, in plain prose, and a format is **not** a
regular expression: no schema of this protocol uses `pattern`, and an implementation decides each
format by reading the string, never by compiling a pattern. A string is a sequence of Unicode
code points; a "character" below is one code point, "ASCII" means U+0000 to U+007F, and a
**segment** is the text between two separators (or between a separator and an end of the string).
Every format is decided on the string alone: it asks nothing of the filesystem, and it is
case-sensitive. A format holds or fails; it never reports a position.

A reader that validates a line **MUST** decide each of these eight formats as defined here, and
**MUST** treat a string a format rejects as invalid, exactly as it treats a missing required field.
A format name outside this list is not defined by this protocol, and a reader **MUST NOT** report a
string as valid against it as if it were.
The format keyword never replaces the other constraints of a field: a field that also has
`minLength` is held to both.

| Name | A string has this format when |
| --- | --- |
| `parley-vous-sha256` | it is exactly 64 characters, each one of `0` to `9` or `a` to `f` (lowercase) |
| `parley-vous-hex` | it has an even number of characters, each one of `0` to `9` or `a` to `f` (lowercase) |
| `parley-vous-code` | it has two or more segments separated by `.`, each segment of one or more characters from `a` to `z`, `0` to `9` and `_` |
| `parley-vous-startup-code` | it has the `parley-vous-code` format and its first segment is exactly `startup` |
| `parley-vous-semver` | it has exactly three segments separated by `.`, each a non-empty run of ASCII digits (`0` to `9`) that is either exactly `0` or does not begin with `0` |
| `parley-vous-absolute-path` | its first character is `/` |
| `parley-vous-relative-path` | it has the rules below |
| `json-pointer` | it is a JSON Pointer as RFC 6901 §3 gives it, under the rules below |

- **`parley-vous-sha256`**: nothing else: no prefix, no space, no uppercase digit, not 63 or 65
  characters.
- **`parley-vous-hex`**: nothing else: no prefix (`0x`), no space, no uppercase digit, no odd
  length. The empty string has zero characters (even) and holds unless the field also sets
  `minLength`.
- **`parley-vous-code`**: the separator is the single character `.`. A string with no `.`, an empty
  segment (`a..b`, `.a`, `a.`), a hyphen, an uppercase letter or any non-ASCII character is
  rejected. Every segment is non-empty, so the string is at least three characters long.
- **`parley-vous-startup-code`**: `startup` alone is rejected (it has one segment), as is
  `startup.`; `startup.failed` and `startup.a.b` hold. A code whose first segment only begins with
  `startup` (`startups.failed`) is rejected.
- **`parley-vous-semver`**: the core `MAJOR.MINOR.PATCH` form of §4.5 and nothing else: no
  prerelease, no build metadata, no leading `v`, no sign, no space. A number has no length limit
  (the format decides spelling, not magnitude). `01.2.3` is rejected, `0.0.0` and `10.20.30` hold.
- **`parley-vous-absolute-path`**: only the first character is looked at; the rest is any text,
  including none. A Windows drive letter does not make a path absolute here. A field that must
  also be longer than the bare `/` says so with `minLength`.
- **`parley-vous-relative-path`**: a path relative to a stated directory that **MUST NOT** leave it
  (§5). The string is split at each `/` into segments. It has this format when it is not empty, it
  does not begin with `/`, **no segment is empty** (so no `//` and no trailing `/`), **no segment is
  `.` or `..`**, and it contains no character from U+0000 to U+001F. Any other character is
  allowed, non-ASCII characters and `\` included: this format decides spelling, so a program that
  joins the path to a directory still has to confirm, by the file system's own rules, that the
  result stays inside it. `01JD/7.json` and `a/.hidden` hold; `.`, `..`, `a/./b`, `a/../b`, `../a`,
  `a/`, `a//b`, `/a` and the empty string are rejected.
- **`json-pointer`**: the empty string is a JSON Pointer (it names the whole value); any other
  JSON Pointer begins with `/`, and the rest is split at each `/` into reference tokens, each of
  which is any text (possibly empty) in which every `~` is followed by `0` or `1` (`~0` stands for
  `~` and `~1` for `/`). `/a/b`, `/`, `/~0` and `/~1x` hold; `a`, `/~`, `/a~` and `/~2` are
  rejected. The URI-fragment form (`#/a`) is not a JSON Pointer here, and a `%` is an ordinary
  character. A field that must not be the whole value says so with `minLength`. This name has no
  `parley-vous-` prefix because the format is not Parley-vous's own.

`conformance/formats/cases.jsonl` holds the normative examples, one string with its verdict per
case under each name. These seven are the only formats this protocol's schemas use; a new format is
a change to this table and to the conformance cases, and adds nothing implicit.

### 4.8 Capabilities

Output discovery (§4.2) is not capability discovery. The first release advertises no capability.
Parsing a capability's members is not offering it. A component does not advertise a capability
because it parses the fields. Capability discovery can be deferred while no capability is
advertised. An unknown capability never implies support. Advertising stays voluntary; a component
that emits a core field is bound by that field's semantics whether or not it advertises a
capability.

---

## 5. Receipts

A receipt is a JSON Lines file written for every run, at the path the bootstrap line declared.
It is written **whether or not anyone asked for it**.

**Where it goes.** The default location is `.parley-vous/receipts/<run>.jsonl` under the invocation's
**initial** working directory, resolved once at startup and unaffected by any later `chdir`. The
bootstrap line's `paths.receipt` **MUST** be absolute, so the path means the same thing to every
reader. Paths in this specification are POSIX paths; v0.3 does not define the Windows form. When
that location is unavailable, because the directory is read-only or cannot be created, or because
§5.2's hygiene cannot be established there, the program falls back to
`$XDG_STATE_HOME/parley-vous/<repo-hash>/receipts/<run>.jsonl`, honouring `XDG_STATE_HOME` only when it
is set, non-empty and absolute, and otherwise using `~/.local/state`. `<repo-hash>` is a digest of
the canonical path of the git worktree root, or of the canonical initial working directory outside
git; it keys storage and **MUST NOT** enter `inv` (§2.2). If no permitted location is writable, the
run fails at startup (§3.2, exit `3`): a fallback improves availability, it does not promise that
somewhere writable exists.

**Say why.** Whenever the receipt goes to the state location although the repository location is
the default, for any reason (§5.2's ignore file, a declared secret in a path, a directory that
cannot be made or used, a link that does not resolve), the program **MUST** write a `warning` line
(§6.1) with `code` `receipt.relocated`, whose `problem` names the cause, `remedy` the lever and
`remedy_target` the path the lever applies to, when it has one. It is a line of the run like any
other: it takes the next `seq` after the receipt head, and goes to the receipt and to stderr as one
event (§1.3). It is draft under Unreleased in the changelog, like the rest of this version.

**The state key, exactly.** Two programs that derive the key differently by one byte look in
different directories and each reports, honestly and uselessly, that there are no receipts, so the
derivation is part of the protocol, and an implementation **MUST** derive it as follows.

1. Start from the *initial working directory* (above), made absolute and normalised by name: a
   relative path is resolved against the process's working directory, and `.`, `..`, repeated
   `/` and a trailing `/` are resolved without following any symbolic link. A symbolic link in the
   working directory's path is therefore kept for this step.
2. Find the worktree root: the nearest directory, starting at that path and going up through its
   parents by name, that holds an entry named `.git`, file or directory (a symbolic link counts
   when its target exists). The probe follows links, so a symbolic link in the path decides what it
   finds. If no directory holds one, the root is the working directory itself. An error probing for
   `.git` (a permission error, an I/O error) is the same as the entry not being there.
3. Canonicalise the root: replace it with the path the operating system's `realpath(3)` returns
   for it, every symbolic link, `.` and `..` resolved, and keep the spelling that `realpath(3)`
   returns. The protocol does **not** require recovering on-disk component case beyond what the
   host's `realpath(3)` returns: on case-insensitive volumes, host implementations differ. On
   macOS (APFS, verified on Darwin 25.6.0), libc `realpath(3)` and Node's `fs.realpathSync.native`
   return the stored spelling (a directory stored as `CaseDir` reached as `casedir` resolves to
   `CaseDir`). On Linux with glibc, `realpath(3)` does not read directory entries to recover stored
   spelling on per-directory case-insensitive filesystems such as ext4 `casefold`, so two
   different-case spellings of the same directory remain distinct canonical paths and produce
   distinct state keys and `receipts` directories. Case-sensitive volumes are unaffected. A library
   function that resolves links but preserves the caller's typed case (Python's `os.path.realpath`,
   Node's JavaScript `fs.realpathSync`) agrees with glibc's behavior on `casefold` directories but
   differs from macOS `realpath(3)` when a wrong-case spelling is supplied; a function that succeeds
   on a path that does not exist is still not `realpath(3)`. If the host cannot canonicalise the
   root (it does not exist, a permission error), the root keeps the text step 2 gave it. Nothing
   else is normalised: a path is not Unicode-normalised, and case is not folded.
4. Encode the canonical root as UTF-8 and take its SHA-256. The key is the first 16 digits of the
   digest as lowercase hexadecimal (the first 8 bytes).
5. The state directory is `<base>/parley-vous/<key>/receipts`, where `<base>` is `XDG_STATE_HOME`
   when it is set, non-empty and absolute (a relative or empty value is ignored, as if unset), and
   `~/.local/state` otherwise. A program with neither a usable `XDG_STATE_HOME` nor a home
   directory has no state directory, and a reader **SHOULD** say so rather than report an empty one.

`conformance/locations/state-keys.jsonl` holds root-to-key vectors (step 4), and every writer and
reader runs them. This paragraph is a draft under Unreleased in the changelog, like the rest of this
version.

Its first line **MUST** carry `tool` and `v`, and what the bootstrap line omitted: the raw `argv`
as received, after §5.3 redaction; the `resolved` interpretation after defaults and environment are
applied; and a descriptor per declared input, with a digest for each input already read (§2.2:
digests that arrive later ride `receipt.inputs`).

> Echo both raw and resolved. The gap between them is where the bugs live: a relative path
> resolved somewhere surprising, a default silently filled in, an environment variable overriding
> a flag.

```json
{"event":"receipt.head","t":1795326412346,"seq":1,"run":"01JD3KQ8Z6V9X2M4N7P1R3T5W8",
 "tool":"theme-book","v":"0.2.1","session":"ses_9c4f",
 "argv":["theme-book","count","--format","css","--token","[redacted]"],
 "resolved":{"command":"count","format":"css","cwd":"/work/site","token":"[redacted]"},
 "redacted":{"argv":[5],"resolved":["/token"]},
 "inputs":[{"path":"src/tokens.css","sha256":"9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"},
           {"path":"-","role":"stdin"},{"path":"vendor/","role":"tree"}],
 "effects":{"reads":["src/**/*.css"],"writes":[],"network":false,"idempotent":true,
            "bookkeeping":[{"op":"create","scope":"/work/site/.parley-vous/receipts/"}]},
 "producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},
 "_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}
```

The head takes `seq: 1` because the bootstrap line took `0` and the run holds one counter (§1.3).
It names `tool` and `v` again, although the bootstrap line already did, because a receipt is read
on its own, tomorrow, by a reader that never saw stdout; without them it cannot say what wrote it,
and a reader that knows the tool's documented derivation (§2.2) cannot recompute `inv` when the
receipt carries one.
Recomputation works on a redacted receipt too, because a declared secret is never part of the
preimage.

Subsequent lines carry the program's reasoning as it works — one line per decision, emitted as it
happens rather than buffered, so a person watching sees the thing working. A reasoning line says
what was chosen **and why**; that is what makes a receipt worth keeping:

```json
{"event":"receipt.step","t":1795326412352,"seq":2,"run":"01JD3KQ8Z6V9X2M4N7P1R3T5W8",
 "decision":"read src/tokens.css as UTF-8",
 "because":"no BOM and no @charset; the declared default for this project is UTF-8",
 "detail":{"bytes":18422},
 "producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},
 "_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}
```

The receipt also carries every result, error and warning the run emitted, as copies of the
stdout and stderr lines (§1.3: same `seq`, `t` and `event`), and closes with the `end` event
(§3.3). A reader tomorrow then has the answer, not only the reasoning that led to it. These copies
are subject to §5.3 like everything else in the receipt.

**Sidecars.** A record whose UTF-8 serialisation, excluding its terminating newline, exceeds
**65,536 bytes** **MAY** be stored beside the receipt instead of inside it, except the receipt head
(§5) and the `end` event (§3.3), which **MUST** stay inline regardless of size; a result is the
usual case, a large error or reasoning record is the same. The stdout or stderr copy is unaffected.
The receipt then carries a `sidecar` event in the record's place:

```json
{"event":"sidecar","t":1795326412400,"seq":8,"run":"01JD3KQ8Z6V9X2M4N7P1R3T5W8",
 "source":7,"path":"01JD3KQ8Z6V9X2M4N7P1R3T5W8/7.json","bytes":2097152,
 "sha256":"3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855b",
 "producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},
 "_schema":{"id":"parley-vous.sidecar","version":"1.0.0"}}
```

- `source` is the `seq` of the record the sidecar holds. Here it is the run's `page` at `seq: 7`:
  its stdout copy carries the cursor and nothing else, and its receipt copy, which §1.3 lets be
  the fuller one, carries the page's rows, which is why it is large. The sidecar event has its own
  `seq` and schema and does not pretend to be the record. A `redaction` event (§5.3) that names a value
  inside a sidecar's stored record uses that record's `seq`, the `source`, as its `in`.
- `path` **MUST** be relative to the receipt's directory and **MUST NOT** leave it; the bundle
  moves as one.
- `bytes` and `sha256` describe the **stored bytes**, which is not the semantic `digest` of §7.1.
- The receipt and its sidecars are one bundle: copied together, retained together (§5.1), and
  deleted together.
- Every sidecar **MUST** be finalised before `end` reports success.
- A reader that finds a sidecar missing or its digest mismatched **MUST** treat the bundle as unavailable for reuse (§2.3).
- §5.3 applies to a sidecar's contents exactly as to the receipt. A sidecar is not a place to put
  what the receipt may not hold.

### 5.1 Retention

Receipts accumulate. A conforming program **MUST** state a retention policy and **SHOULD**
enforce it by count, age or total size. Unbounded growth that nobody notices until it hurts is a
failure mode worth designing out rather than discovering.

A program's retention policy bounds the receipts that program wrote, which a receipt's head
names (`tool`). Receipts of other programs may share the directory, a reader's record of a read
included, and a program **MUST NOT** count them toward its policy or delete them under it.

A receipt whose final line is not a newline-terminated `end` (§3.3, §5.4) is incomplete, and its
run may still be writing it. A program **MUST NOT** delete an incomplete receipt under its policy
until the receipt has gone unmodified, by its modification time, for at least 24 hours. After
that, its run is treated as crashed. An incomplete receipt still counts toward the policy, so a
complete one may be deleted in its place. A complete receipt has no
writer left, since nothing may follow `end` (§3.3), so a program may delete it at any age, together
with its sidecars (§5). No lock between a running program and retention is defined, and the window
this leaves is accepted. A run that writes nothing for more than 24 hours, and then appends while
retention deletes its receipt, loses that receipt.

### 5.2 Repository hygiene

A program writing into `.parley-vous/` **MUST** first ensure that `.parley-vous/.gitignore` exists and
contains a line consisting of `*`, creating it if absent and never overwriting a file that is
already there, whether a user wrote it or git tracks it. Two programs starting at once **MUST** both
end with the file in place; create-if-absent is the rule, not create-or-replace. A program **MUST
NOT** edit the user's tracked `.gitignore` or any other tracked file to achieve this.

If the file exists and has no such line, it is a user's file: the program **MUST NOT** edit it,
**MUST** use the state-directory fallback (§5) for this run, and **SHOULD** emit a warning (§6.1)
saying why the receipt went elsewhere. The bootstrap line's absolute `paths.receipt` says where.
A `.gitignore` that is a symbolic link is a user's file too, whatever it points to: git does not
read one (it reports "Too many levels of symbolic links" and ignores it), so it does not keep
receipts out of `git add`. A line ends at a newline, and a CR before the newline, or at the end of
the file where no newline follows, is not part of the line, as git reads it: `*` and a CR at the
end of the file is the line `*`.
A file that has the line but also a negation pattern (a line beginning `!`) that can match the
directory `receipts` is a user's file too, under the same rule. Git cannot re-include a file whose
parent directory is excluded, so with `*` in force nothing under `receipts/` can be staged unless a
negation re-includes that directory; `!keep` cannot, `!receipts/` and `!*/` can. A program that
cannot tell whether a negation matches **MUST** treat it as one that does.

Be clear about what that buys. The file ignores itself, so it does not travel through a clone;
each conforming writer establishes hygiene locally on first use, and a collaborator's first run
does the same for them. Git's ignore rules also do nothing for a file that is already tracked. If
local hygiene cannot be established, because `.parley-vous/` cannot be created or the file cannot be
written, the program uses the state-directory fallback (§5) rather than touching tracked files.

### 5.3 Privacy

Receipts are durable and may contain file contents, resolved paths and prompts. A program
**MUST NOT** write credentials into a receipt, and **SHOULD** document what a receipt can contain.

Raw `argv` and the resolved environment are where credentials arrive, so §5's echo and this rule
collide unless the program redacts. Privacy wins:

- A program **MUST** declare which of its arguments, environment variables and credential sources
  carry secrets, by name, in the `secrets` list of its command description (§4.3), so the
  declaration is visible through `--help` before the command runs. A command with no secrets
  declares an empty list. A credential file is a secret source, never a declared input (§2.2); it
  is declared by a logical name, and the path by which it was supplied is not itself the secret
  and stays in `argv` and `resolved`.
- It **MUST** replace the value of each declared secret with the literal string `[redacted]`
  **before** the receipt head is written, wherever the receipt would carry it. An argument given as
  its own `argv` element becomes `[redacted]`; one given as `--name=value` becomes
  `--name=[redacted]`, so the flag stays visible; a secret embedded in a longer value, such as a
  path, is replaced within it. A secret is declared when any of the program's commands declares it,
  whichever command runs, since a value passed to the wrong command is still a secret.
- The head's `redacted` field **MUST** be present, and non-empty, whenever any declared secret was
  supplied to the run, and absent otherwise. Whether a declared argument or variable was supplied
  is known from `argv` and the environment; a declared credential source is supplied when the
  program has a credential from it, and the program **MUST** resolve every source the running
  command declares before the head is written, so that presence is known in time rather than
  discovered after the head can no longer say so. It records every redaction in the head: in `argv`
  (as indexes), in `resolved` (as JSON Pointers, RFC 6901), in `inputs` (as indexes), in the
  environment (as the names of variables any command declares that were present, whether or not the
  receipt carried their values) and in `sources` (the logical names of the running command's
  credential sources that were present, such as `netrc`). It **MUST NOT** resolve a source only
  another command declares: scrubbing reaches every command's declarations, because a secret in the
  environment can leak through a command that did not declare it, while resolving another command's
  source runs side effects the call never asked for. A declared secret that reaches a later receipt
  line is replaced there too; that line needs no entry on the head, because the head already says
  the receipt is partial. The schema document a `schema` line publishes (§4.2) is the exception:
  it is the program's own static declaration, fixed before any invocation, so no secret can reach
  it, and it **MUST** be published as declared. A secret value that occurs in it by coincidence,
  such as `object` or `2020`, was not written there by the run, and replacing it would advertise a
  pair whose document the line no longer carries. Every other field of discovery stays subject to
  this rule.
- A value the protocol owns at an exact position is not the secret, even when its spelling is.
  The two flags of a command's effects (§4.3), `effects.network` and `effects.idempotent`, on the
  receipt head and on the discovery `command` record, are such values: a program **MUST** write
  them as the booleans they are, and records no redaction for them, even when a declared secret's
  whole value is `true` or `false`. A flag discloses one bit the protocol requires, not the
  secret. The exemption rests on that ownership and exact position, never on a field's type or
  name: the same spelling where the tool chose the value, such as a member of `resolved`
  (`resolved.authenticated`), a member the tool adds to the effects, or a result, whether it holds
  the boolean `true` or the string `"true"`, is replaced under the rules above. A tool **MUST
  NOT** encode a secret into a protocol-owned field and rely on this exemption. A program **MUST
  NOT** refuse a credential because its value coincides with the protocol's vocabulary. It
  **MAY** warn that a supplied secret is unusually short or collision-prone, provided the warning
  never carries the secret, never names which secret or which value matched, and causes no other
  redaction. Such a warning necessarily tells a reader that some supplied secret falls under its
  threshold; when a run supplies one secret, that is a bound on that secret's length, the cost of
  warning at all, so the threshold is kept low and its text says only the threshold. A declared secret that occurs in any text such a warning adds, its code and event
  name and schema id included, would be written there verbatim or, where the text is redacted,
  spelled by the known text around the marker, so a program writes no such warning then. The Rust core
  writes it as `secret.short` (§6.1), once, after the head, for a supplied secret of fewer than
  six characters.
- It **MAY** redact more than it declared, in the head or in any later line, by replacing the value
  before the record is written and recording it with a `redaction` event (below), which for the
  head names `in: 1`. Name-based redaction misses odd names and pattern-based redaction misses odd
  values; the declaration is the floor, not the ceiling. An undeclared value redacted this way is
  still in the `inv` preimage (§2.2 excludes declared secrets only), so declaring it is the real
  protection.
- A reader **MUST NOT** reuse a result from, or serve a cached answer for, a receipt that carries `redacted`, nor serve one to an invocation that supplied a declared secret (§2.3). Two invocations that differ only in the value of the same declared secret share an invocation identity when both compute an `inv` (§2.2 excludes that value). Any receipts describe separate runs, and their answers may differ.

**Redaction events.** A redaction not recorded in the head's `redacted` field, under the MAY above
or because a declared secret surfaced in a later record or a sidecar, **MUST** be discoverable
from the completed receipt and not only from the writer's memory. Redaction is decided as the
record is written: the value is replaced in every copy of that record before any copy leaves the
process, and a record already written is never rewritten, since the receipt is append-only and
the stdout or stderr copy has already gone. The program then emits a `redaction` event into the
receipt naming where, after the record it names:

```json
{"event":"redaction","t":1795326412398,"seq":6,"run":"01JD3KQ8Z6V9X2M4N7P1R3T5W8",
 "in":4,"at":"/detail/url",
 "producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},
 "_schema":{"id":"parley-vous.redaction","version":"1.0.0"}}
```

`in` is the `seq` of the affected record (the head, a result, an error, a warning, a reasoning line, or the stored record a sidecar holds, by its `source`) and `at` is a JSON Pointer within it. The `end` event's `redacted` flag (§3.3) is `true` whenever a head that carries `redacted` or any `redaction` event reached the receipt, or may have reached it in part, so a reuse decision has one place to look. A receipt whose `end` says `redacted: true` may therefore hold neither, when the write that would have carried one failed with an uncertain outcome, and the run then closed with `4` (§3.3, §5.4). The converse does not hold: when the receipt holds a head with `redacted` or a `redaction` event, any `end` present for the run **MUST** carry `redacted: true`. A receipt can also hold one and no `end` at all, when a crash or a terminal write failure stops the run (incomplete lifecycle evidence, §3.3). Either of the two alone is enough: a reader treats the head's field, any `redaction` event, or `end.redacted: true` as a redacted receipt, with or without an `end`.

**Redaction and the declared schema.** Replacing a value can leave a record invalid under the
schema it declares (§4.5): an integer field that held the secret now holds the string
`[redacted]`, or a string with a `pattern`, an `enum`, a `format` or a length bound no longer
meets it. A program **MUST NOT** publish a record that redaction made invalid under its declared
schema, on any stream or in the receipt, in its redacted form or its original one. It checks the
redacted record, as each stream and the receipt would receive it, before any copy leaves the
process; a record that fails gets no `seq` and is written nowhere. In its place the program
reports a structured error (§6) that names each affected field by JSON Pointer and the schema by
its `id` and `version`. That error **MUST NOT** carry the value, the text of a validator's message
or any part of the schema: a validator's message can quote the value it rejected, and here that
value is the secret or sits beside it. The withheld record is output the program could not write,
so the run closes with status `4` (§3.4). Privacy and the contract both hold and the answer is
lost: a program neither admits `[redacted]` where its schema does not, nor leaves a typed value
unredacted. A program that holds no schema document for the record's pair cannot make this check,
and the rule asks nothing of it for that record. A program that holds a schema document for the
pair and cannot evaluate it is not exempt: it cannot show that the redacted record is valid, so
it **MUST** withhold the record in the same way, with no copy on any stream or in the receipt, no
`seq`, a structured error under the same limits that names the schema by its `id` and `version`,
and status `4`.

**A record that does not validate.** A program that holds a schema document for a record's pair
**SHOULD** report a tool's record it writes that is invalid under that document: one `warning` (§6)
naming the schema by its `id` and `version` and each affected field by JSON Pointer, under the same
limits as the error above (no value, no validator's text, no part of the schema, and no pointer
token that is a declared secret). This applies to every tool record it writes, redacted or not, once
the rule above has let it through. A program that holds the document and cannot evaluate it
**SHOULD** say so once per `(id, version)` pair per run, with one `warning`. The warning reports;
it does not relax anything: the record is still written as it was, the run's status does not
change because of the warning, and an invalid record remains a violation of the producer's
contract (§4.5). A record the writer builds itself (its own warnings, errors and bookkeeping
lines) is not evaluated this way.

A schema checks the shape of `redacted`, not its truth. Whether an indexed element contains
`[redacted]`, whether a pointer resolves, and whether a `[redacted]` marker in the head has a
matching entry in `redacted` or a `redaction` event naming `in: 1` are a reader's checks, and a
reader that performs them **SHOULD** report a mismatch as a defect in the writer.

### 5.4 Persistence

"Durable" here means ordinary-path persistence, not crash-safe durability. On every path that is
not a hard crash the program **MUST** write and close the receipt and its sidecars; it makes no
`fsync` or power-loss promise. A write or close error is an outcome, not something to swallow: it
**MUST** produce exit status `4` (§3.4) and, when it happens before `end`, an error line where a
sink still works. After `end` has begun, nothing follows it (§3.3); the exit status carries the
failure alone.

A reader **MUST** ignore a final line that is not newline-terminated, including an otherwise parseable `end`. A newline-terminated `end` establishes that the run reported termination. Reuse (§2.3) additionally requires the records it needs, intact sidecars, a successful outcome, and eligibility under §2.3 and §5.3; termination alone is none of those.

---

## 6. Errors

Errors go to stderr, as JSON Lines, and are retained in the receipt (§5). They **MUST** carry
structure rather than prose. `code` is a
stable identifier of at least two dot-separated segments of lowercase letters, digits and
underscores, such as `contrast.unsatisfiable` or `http.404`, never a sentence; `problem` is one
sentence and never empty:

```json
{"event":"error","t":1795326412380,"seq":4,"run":"01JD3KQ8Z6V9X2M4N7P1R3T5W8","code":"contrast.unsatisfiable",
 "problem":"No opaque sRGB foreground reaches the required contrast on this background",
 "measured":5.3783,"limit":7,"remedy":"adjust the background",
 "remedy_target":"--destructive",
 "producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},
 "_schema":{"id":"parley-vous.error","version":"1.0.0"}}
```

The fields that matter are **`measured`, `limit` and `remedy`**. An error naming the constraint,
the distance from it, and the lever is actionable in one step. An error reading `make failed with
exit code: 2` costs its reader several calls to trace.

A top-level handler **MUST** convert every uncaught throw before `end` into a conforming error
line; after `end` has begun, nothing is written and the process exits `4` (§3.3). The cases
that genuinely cannot be constrained — a hard crash inside a native dependency, a signal kill —
**MUST** be documented as exceptions rather than papered over. "No surprises" is only credible if
the places it cannot hold are named.

### 6.1 Warnings

A condition the program recovered from, so that the command still succeeded, is a **warning**: the
same shape as an error, the event `warning`, on stderr and retained in the receipt. Warnings alone
never change the exit status (§3.4). A condition that was not recovered from is an error.

```json
{"event":"warning","t":1795326412370,"seq":3,"run":"01JD3KQ8Z6V9X2M4N7P1R3T5W8",
 "code":"input.encoding_guessed","problem":"src/tokens.css has no BOM or charset; read as UTF-8",
 "remedy":"declare the file's encoding","remedy_target":"src/tokens.css",
 "producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},
 "_schema":{"id":"parley-vous.warning","version":"1.0.0"}}
```

Progress, the "still working, 40 of 120" kind of line, is neither a result nor a warning. It goes
to the receipt only (§5), where a person watching can see it and a caller paying for stdout
context does not.

---

## 7. Results

### 7.1 Digest

A result **SHOULD** carry a stable `digest` over its semantic content, **excluding** timestamps,
identifiers and durations, so a caller can answer "did anything change?" with one comparison
rather than diffing two payloads.

### 7.2 Pagination

Unbounded output **MUST** paginate explicitly with a cursor:

```json
{"event":"page","t":1795326412399,"seq":7,"run":"01JD3KQ8Z6V9X2M4N7P1R3T5W8",
 "cursor":"eyJhZnRlciI6NTB9","has_more":true,
 "producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},
 "_schema":{"id":"parley-vous.page","version":"1.0.0"}}
```

`cursor` is opaque to the caller and required whenever `has_more` is true; the last page carries
`has_more: false` and no cursor.

A caller that fears a large payload will truncate it with a pipe, and silent truncation of JSON is
unparseable at best and quietly wrong at worst.

---

## 8. The history stream (informative)

This section is informative. It describes a layer that consumes the format above. The writer
side — the shared stream, its segments and retention, and the transform that projects a copy of
it — has an implementation and tests in `packages/parley-vous` (`src/write/`)
([flyingrobots/parley-vous#3](https://github.com/flyingrobots/parley-vous/issues/3),
[flyingrobots/parley-vous#57](https://github.com/flyingrobots/parley-vous/issues/57)), and preferring the
least-projected copy, below, has one there too (`src/read/`)
([flyingrobots/parley-vous#58](https://github.com/flyingrobots/parley-vous/issues/58)). Nothing in it is a
conformance requirement in v0.3, and it becomes normative only when an implementation and tests
support its rules.

Everything above works with no infrastructure. This layer is opt-in.

The intent is that a program additionally appends its receipt lines to a shared stream when one
is configured, via an environment variable or a known state path. Present, the caller gets a
cross-repository, cross-agent timeline; absent, the program writes locally and nothing breaks.

**The dependency runs one way.** The stream consumes the format. The format never requires the
stream.

A copy of a run on the shared stream may also be a **projection** of the receipt copy rather than
the whole of it: a path, a hostname or a repository name that is fine in a local receipt can be
wrong on a timeline other people and tools read, so the intent is that a program may narrow what
reaches the stream, that such a copy says so by naming the projection that wrote it, and that
nothing a projection does changes the envelope or puts a line on the stream that no longer
validates against its own schema. A reader that finds the same record in more than one copy
should then prefer the least-projected one, because the receipt copy is the record and a
projection is a view of it.

A stream projection is identified by `(run, transform.sha256)`, and each line by `(run, seq)`; it
is not one byte sequence, so `artifact-bytes/1` is for copies that are files rather than stream
projections. Its source receipt is unbound (named only by the envelope's `run`, because
`receipt-bytes/1` covers `end`, which does not exist yet when the opening `history.transform` line
is written). A projected copy is a derived artifact, not original history, and is **never**
eligible for reuse as the original; its source claims are not strengthened by projection. The
opening `history.transform` line requires `losses` with `known` in `declared`, `unknown`, or
`withheld`, and `entries` required (possibly empty) exactly when `known` is `declared` and
forbidden otherwise. A transform that declares nothing states `unknown`; a missing `losses` field
is invalid and is never read as no loss.

Unlike a repository-scoped activity log, the shared stream spans tools, repositories, agents and
people, so a session can see that one agent was working here while another worked there, on one
timeline.

**Segments, days and their limits.** The Rust core's writer (`crates/parley-vous-core`) does the
following, and a program that writes the stream is expected to do the same. This paragraph and the
next three are a draft under Unreleased in the changelog
([flyingrobots/parley-vous#369](https://github.com/flyingrobots/parley-vous/issues/369), the
owner's ruling of 2026-12-05).

- **One segment per UTC day.** The stream is a directory of daily segments, each named
  `YYYY-MM-DD.jsonl` for a UTC day of the proleptic Gregorian calendar. A line goes to the segment
  of the UTC day of its own `t`, decided again at every append and never cached from the day the
  run started: a run that crosses midnight UTC continues in the next day's segment.
- **The calendar ends at 9999-12-31.** A `t` after that day has no segment. It is never clamped,
  wrapped or truncated to a day that has one, and no name is made up for it: the line it times and
  the rest of the run are not placed on the stream, which a `history.unavailable` warning says, and
  retention on a clock that reads such a day deletes nothing and records why in a `receipt.step`.
  Neither affects the receipt. Since `t` is never negative (§1.3), segments start at 1970-01-01.

**Placement is declared, then performed.** The stream is bookkeeping (§4.3): the head declares
`create`, `append` and `delete` beneath the stream's directory, and a missing directory is created
only once that head is in the receipt. The bootstrap line's `paths.history`, which is the writer's
own member of the open `paths`, names the segment the run means to start in: an intended
placement, not a confirmed delivery. A stream that then cannot be created, held open or written is
a `history.unavailable` or `history.write_failed` warning after the head, as a receipt fallback is
said after the fact (§5), and never a failure of the run.

**Retention has a safety margin and a stated clock basis.** Retention keeps a number of daily
segments counted back from the UTC day of the clock's reading taken when retention runs, never the
day the run started, and deletes older segments whole. Two guards stand beside that window. By the
program's wall clock, the segment of the day it reads and of the day before are never deleted,
whatever the window: a writer whose clock is behind by less than a day, or whose append comes less
than a day after it read the clock, may still be writing them. By the filesystem's own modification
times, a segment modified within 24 hours of the segment the run is writing is never deleted.

**What the margin does not cover.** No lock between writers and retention is defined, and none is
implied. A writer suspended between reading its clock and appending for longer than both guards,
or one whose clock is wrong by more than a day, can lose a line to retention that moved its segment
aside. Concurrent history retention is therefore not lossless, and no program should claim it is:
the stream is a secondary copy, and the receipt is the record. A guarantee would need a
synchronization contract between writers and retention, which this version does not define.

---

## 9. Reading history is an act (informative)

This section is informative, for the same reason as §8: the reader it describes is designed
([flyingrobots/parley-vous#2](https://github.com/flyingrobots/parley-vous/issues/2)). Its query entry point,
the ranking that orders a result by purpose, and the bounded digest that carries a result's lens
and states what it excluded have an implementation and tests
([flyingrobots/parley-vous#48](https://github.com/flyingrobots/parley-vous/issues/48),
[flyingrobots/parley-vous#49](https://github.com/flyingrobots/parley-vous/issues/49),
[flyingrobots/parley-vous#50](https://github.com/flyingrobots/parley-vous/issues/50)), and so does opening
the records a digest names by `(run, seq)`
([flyingrobots/parley-vous#51](https://github.com/flyingrobots/parley-vous/issues/51)). The direction is
kept here so the format above stays shaped for it.

A read against the stream is not a passive lookup. It is itself an event, and it is task-oriented. A read keeps seven things apart, and none of them stands in for another ([RFC 0001](../docs/rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md#c2-an-observation-is-a-first-class-derived-evidence-artifact), C2 and C4):

| Coordinate | What it is |
| --- | --- |
| **Asker** | The program making the read, and the context its budget is inferred from: the tool, the working directory, and the task id when the caller states it, which is never inferred. The asker identifies the calling program; it is not the view, which specifies the shape of the answer asked for |
| **Principal** | Whom the read is made for. A principal the asker names is an assertion, recorded as asserted; it is not an authenticated delegation, and it widens neither the sources admitted nor what is disclosed. An effective principal comes only from the host's authentication |
| **View** | The shape of the answer, one token from a closed set. It is how a read states its purpose. Free text from the asker is recorded and never parsed |
| **Budget** | The size of answer the asker will accept. A view with no bound collapses into "return every record", so the budget applied is part of what identifies the answer |
| **Authority** | The policy the read names and the effective authorization and disclosure the host applies. It is applied before any evidence is loaded: evidence not authorized to influence the answer does not influence it, and permission to query a scope is not permission to learn everything about that scope |
| **Evidence** | What the reader held: the authorized sources, their inventory, the units acquired and their defects (a unit of a withheld run is disposed of by contracts Table 3d alone), and an evidence identity where one was established and may be disclosed. Evidence identity is not reproducibility, and a path or a wall-clock interval is not evidence identity |
| **Scope** | What the answer is about: on a read that answers with a digest, the window on its stated axis; on a drill-down, the records asked for by `(run, seq)`, each a unit in scope, where the window is still recorded and selects nothing. Coverage then states, on its stated basis, what the reader examined within that scope. A scope is stated independently of what loaded, so a read never redefines its scope as only what it could read |

The `parley-vous.query` and `parley-vous.lens` messages at `1.0.0` carry the asker, the view, the budget and the window. The members that state the principal, the authority, the evidence and the coverage are specified in [RFC 0001's contracts](../docs/rfc/0001-contracts.md#parley-vousquery) and are not yet in those schemas.

The intended rules:

- A query states its asker, its view and its budget.
- The view **shapes the result**. For example, `how-it-decided` asks for decisions and their reasons from `receipt.step` records, within the stated scope, authority and budget. Free text may record why the asker needs the read.
- A query is recorded as an event. The store then learns which questions are actually asked, which is the signal for what to index and roll up.
- A result carries its own lens — the asker, the view, the budget, and the window or the records asked for that produced it — so a later reader knows what it is looking at and cannot mistake a digest for the whole.
- A result reports what it excluded, at least as a count, so a caller can widen deliberately rather than never learning what it missed. The count is of the records the reader loaded and examined that the answer does not name, other than those of a withheld run; a unit the reader did not load is never counted as excluded. What becomes of a unit in scope that the reader did not obtain or could not read is contracts Table 3's, with the one exception contracts Table 3d makes: a unit of a withheld run has no loss entry of its own, held or missing alike, and the withholding is represented only by the fixed marker that table permits ([RFC 0001's contracts](../docs/rfc/0001-contracts.md#parley-vouslens), `loss.excluded`, Table 3 and Table 3d).

Two failure modes to design against:

- **Ceremony.** If declaring a read is expensive, callers will skip it or write noise. The asker should be mostly inferable from context — the tool and the working directory — with the task id and free text supplied only when the caller has them.
- **Over-filtering.** A view-shaped result can hide the very thing the caller needed because they did not know to ask for it. This is why the excluded count is required: the count of the records the reader loaded and examined that the answer does not name, other than those of a withheld run, whose records are neither counted nor ranked.

Because every read is recorded, observing the history grows it. A reader's receipts are receipts of the reading program, so §5.1's retention applies to them as it does to any program's, and a reader bounds them by a policy of its own: it counts only the receipts of its own reads, never a tool's receipt, another reader's or a run of its program that is not a read; it declares the deletion in its head before performing it (§4.3); and it records each deletion in a `receipt.step` of the read that made it, so a later reader asked for an expired read can say the evidence expired, and which read expired it, rather than that it is missing. A read lists the receipts and then reads them, so a reader does not delete while another read is in flight in the directory (its receipt is incomplete and was modified within the last 24 hours), and a read that finds a receipt it listed gone looks for it where a retention pass sets a receipt aside to check it. The Parley-vous core keeps the newest 100 receipts of a reader's reads by default ([flyingrobots/parley-vous#435](https://github.com/flyingrobots/parley-vous/issues/435)).

> This section remains informative. Its reading of the observer-geometry treatment in the AIΩN Foundations Series is [Observer geometry and spec §9](../docs/topics/related-work/observer-geometry.md). The representation of a read is decided in [flyingrobots/parley#46](https://github.com/flyingrobots/parley/issues/46).

---

## 10. Open questions

1. Whether short-circuiting on a known `inv` should ever be the default, and what declares the
   boundary of "the world" that a declared input set does not capture.
2. Where the shared stream lives, and how a record is scoped and expired.
3. **Closed.** How `observer` and `purpose` are represented so they are cheap to supply and useful to filter on. Answered by [§9](#9-reading-history-is-an-act-informative) and [RFC 0001’s query contract](../docs/rfc/0001-contracts.md#parley-vousquery). A read states an asker, inferred from context except for the task id, a view from a closed set, and a budget. The asker identifies the calling program. The principal records whom the read is for, with any caller assertion recorded separately from what the host authenticates. The original decision is [flyingrobots/parley#46](https://github.com/flyingrobots/parley/issues/46).
4. **Closed.** Whether `--human` output should be derivable from the JSON Lines by a separate renderer rather than implemented twice. Answered by [RFC 0001, C11](../docs/rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md#c11-a-projection-is-a-derived-artifact-not-original-history): `--human` is a renderer post-composed on the authoritative records, not a second execution path, and prose is not a reversible authoritative encoding of the wire record.
