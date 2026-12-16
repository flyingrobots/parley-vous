# ADR 0008: Should Parley-vous check receipts against their artifacts and publish a separate verification record?

Status: **accepted** by the owner on 2026-12-05: build later, high priority. Implementation: flyingrobots/parley-vous#442. This record is research; merging it does not build the capability.

## Contents

- [Recommendation](#recommendation)
- [The idea](#the-idea)
- [Who would use it](#who-would-use-it)
- [What exists today](#what-exists-today)
- [What an attester can and cannot establish](#what-an-attester-can-and-cannot-establish)
- [The sketch](#the-sketch)
- [Protocol impact](#protocol-impact)
- [Options and cost](#options-and-cost)
- [Limits of this record](#limits-of-this-record)
- [The decision asked of the owner](#the-decision-asked-of-the-owner)
- [The owner's decision](#the-owners-decision)

## Recommendation

**Build it later, as a command of the `parley-vous` CLI, with no protocol change.** An attester is an ordinary Parley-vous program: it reads a run's receipt bundle and the artifacts the receipt names, recomputes what can be recomputed, and records each finding in its own receipt under a tool-owned type. The spec already names this kind of evidence and bounds it (§1.2a: an independent check establishes "whatever that check's stated procedure covers, and no more"), so nothing in the protocol has to move. Most of the machinery is in the core already: schema validation, sidecar checks and the replay ruling in the reader, and input digests and `inv` in the writer. What is missing is something to run it from, the CLI of #138, so build it after that lands.

The honest yield is narrow, and the design must say so on every line: an attester can show that bytes present now are the bytes a receipt names, that records have their declared shape and that a bundle is intact. It cannot show that a test ran, that a step happened, or what a run wrote.

## The idea

A receipt is testimony. The program that ran writes it, and spec §1.2a says a receipt establishes "what the producer reports it did". The idea in #385 is an optional layer that takes a receipt, checks the claims in it against the artifacts still available, and publishes the result as a separate record, so that a reader can tell what the producer said from what someone else checked. The producer's receipt is never changed; the check is a second record that names it.

The point is the separation. A reviewer reading a pull request's evidence, or an agent deciding whether to trust a cached answer, today has the producer's word and the reader's own structural checks; it has no durable, independently produced statement of which claims held up when they were checked.

## Who would use it

Three kinds of reader would consume an attestation. Each wants a different subset of the checks, and none of them needs the protocol to define the record's type, because each reads one known attester's output.

| User | What they want from it |
| --- | --- |
| A reviewer of a pull request, or the evidence section generator of #381 | A line per claim saying whether it was checked and what the check found, so a summary can say "inputs match the files at this commit" rather than "the tool says" |
| A CI or merge gate (a Taskalisk step, a release gate) | A pass or fail over a stated procedure: every protocol record validates, every sidecar is intact, every declared input that still exists matches its digest |
| An agent deciding whether to reuse a prior answer | Whether the inputs the receipt names are still the bytes it names, before it relies on the run's `inv` (spec §2.3, which already says a matching `inv` alone never authorises reuse) |

_Table 1. The users and what each wants. All three read one attester's records; none needs a shared protocol type._

The users exist in the plan (#381, the merge gates) but none of them consumes an attestation today, so the first version can be shaped by whichever arrives first.

## What exists today

The protocol already separates testimony from verified evidence, and the core already performs several of the checks an attester would make, but nothing records them as a durable, separate statement about another run. Table 2 is the evidence, each row from a file on `main` that was opened for this note.

| Fact | Source |
| --- | --- |
| A receipt "is a record, not a proof"; validation, a content digest, a receipt and "an independent check of a receipt against its inputs" each establish a different thing, and a reader MUST NOT take one for another | spec §1.2a (`spec/parley-vous-v0.3.md`, "What a record establishes") |
| The protocol keeps apart what a producer reports, what a digest, schema validation and independent verification establish | `README.md`, "Privacy and evidence integrity" |
| The receipt head carries `tool`, `v`, `argv`, `resolved` and a descriptor per declared input with its `sha256`; late digests and `inv` ride `receipt.inputs` | spec §5 and §2.2; `ReceiptHead` and `InputDescriptor` in `spec/parley-vous.graphql` |
| The head names `tool` and `v` so that "a reader that knows the tool's documented derivation (§2.2)" can recompute `inv`, and recomputation works on a redacted receipt because a secret is never in the preimage | spec §5, after the head example |
| `inv`'s derivation is tool-defined in v0.3; a program that supplies it MUST document it; the core's derivation is SHA-256 over canonical JSON of `{tool, v, command, resolved, inputs}` | spec §2.2; `crates/parley-vous-core/src/write/inv.rs` (module docs, `Question`) |
| A declared input is digested by its bytes; a directory by `digest_tree`, over scrubbed relative names and content digests, with `.parley-vous` skipped, declared `exclude` paths skipped, and any symbolic link making the tree unreadable | `crates/parley-vous-core/src/write/inputs.rs` (module docs, `digest_input`, `digest_tree`) |
| `read_input` records the digest of the bytes the program read, "whatever happens to the file afterwards (a tool that edits in place)" | `crates/parley-vous-core/src/write/inputs.rs` (module docs, `Inputs`) |
| A sidecar carries `bytes` and `sha256` of the stored bytes; a reader that finds one missing or mismatched MUST treat the bundle as unavailable for replay | spec §5, "Sidecars"; `parley-vous.sidecar` in `schemas/` |
| The core reader validates each protocol record against its exact pair, checks only the envelope of an unknown `parley-vous.*` pair, and leaves a tool's own record unvalidated | `crates/parley-vous-core/src/read/validate.rs` (`Validation`, the prefix check); spec §4.6 |
| The reader classifies each sidecar (`Intact`, `Missing`, `DigestMismatch`, `BytesMismatch`, `EscapesBundle`, `WrongRecord` and others) and rules on replay with named reasons (`receipt.no_end`, `end.status_nonzero`, `receipt.redacted`, `end.unverified`) | `crates/parley-vous-core/src/read/bundle.rs` (`SidecarState`); `crates/parley-vous-core/src/read/replay.rs` (`ReplayReason`) |
| Evidence that clears something comes only from a protocol record; a record that claims redaction can only make the reader more careful | `crates/parley-vous-core/src/read/identity.rs` (module docs) |
| `parley-vous.` is the reserved message-id prefix | spec, History (v0.3 renames `parley.` to `parley-vous.`); the prefix check in `crates/parley-vous-core/src/read/validate.rs` |
| No protocol record digests what a run wrote: `end` carries `status`, `receipt` and `redacted`; `effects.writes` is a list of path patterns the program claims (§4.3), and §1.2a calls an `effects` declaration "a claim the program makes about itself" | `End` in `spec/parley-vous.graphql`; spec §1.2a, §4.3 |
| The writer validates a tool's unchanged records against their document and warns on failure (ADR 0002, option E) | `docs/adr/0002-writer-validation-of-tool-records.md` |
| `scripts/doctor.ts` checks a captured run against the spec; it is repository tooling under `parley-vous.tooling.doctor`, not a conforming program | `scripts/doctor.ts` (header); `AGENTS.md`, "What conforms and what does not" |
| No package calls the core reader yet; the CLI that will (`query`, `open`, `doctor`) is #138, blocked by #242 | `crates/parley-vous-core/src/read/mod.rs` (module docs); `README.md` status note; #138 |
| Nothing is released under the Parley-vous name: `schemas/released/` does not exist on `main`, and every message is a draft at `1.0.0` | `schemas/README.md`; `README.md` status note |

_Table 2. What the protocol and the core say and do today. The checks an attester needs mostly exist; a durable, separate record of them does not._

The gap is therefore not capability but a record: the reader's sidecar states and replay ruling are computed on every load and thrown away, and nothing recomputes a declared input's digest after the run.

## What an attester can and cannot establish

An attester can only compare what a receipt says with bytes it can read now. That gives it three kinds of result per claim: consistent, inconsistent, and not checkable. It never yields "true". Table 3 sorts the claims a receipt makes by what a check of them can establish.

| Claim in the receipt | What a check can establish | What it cannot |
| --- | --- | --- |
| Each protocol line has its declared shape | That it validates against the shipped schema for its exact pair (the reader does this) | Anything about the values beyond the schema's constraints |
| A tool's own line has its declared shape | Validity against the tool's document, when the attester holds that document (from the tool's `--schema`) | Validity of a type with no document; a document fetched later may not be the one the run used |
| A sidecar holds the record it stands for | That the stored bytes match `bytes` and `sha256` and hold the expected record (the reader does this) | That the record's content is what the run computed |
| The run terminated, with status `s` | That a newline-terminated `end` with that status is present (§5.4) | That the process exited with `s`; the attester did not watch it |
| A declared file input had digest `d` | That the file at that path now has digest `d` (consistent) or not (inconsistent) | Which of "the file changed since", "the tool edits in place" and "the digest was misreported" explains a mismatch; that the bytes were the same at run time if they match now |
| A declared directory had digest `d` | Recomputation with `digest_tree` when no declared secret appears in a name under it | A redacted run's tree: names were scrubbed with secret values the attester does not hold, so a mismatch is not checkable rather than inconsistent |
| A `stdin` input had digest `d` | Nothing, unless the caller kept the bytes and hands them over | Everything: standard input is gone after the run |
| The run's `inv` is `i` | Recomputation, when the tool's derivation is the core's (or documented) and every input that enters it has a digest | Any `inv` whose derivation the attester does not know (§2.2 makes it tool-defined); with the core's derivation, the `command` member, which no head field carries (it appears only if the tool puts it in `resolved`) |
| A decision was made for a reason (`receipt.step`), a test passed, a result is correct | Nothing | That any of it happened; this is testimony, and stays testimony |
| What the run wrote | Nothing from protocol records | Outputs are not digested by any protocol message; a tool's own result may carry digests, which only that tool's documentation can give meaning to |
| Who wrote the receipt | Nothing | The protocol has no signatures; a consistent receipt can be written by anyone with write access to the directory |

_Table 3. What an attester can establish, claim by claim. It checks consistency of recorded digests and shapes with bytes present now; it cannot check that work happened._

The strongest honest statement an attester can make is "at time `t`, these named bytes matched the digests this receipt records, these records had their declared shapes, and these claims were not checked". Anything stronger, such as re-executing the run and comparing results, is reproduction, not attestation: §2.3 already names a different result under the same `inv` as a divergence whose cause the digest cannot pick, and re-running a tool has effects. It is left out of the first version.

## The sketch

The attester is a command, here called `parley-vous attest <run>`, a name proposed and not settled. It is a conforming run like any other: bootstrap, receipt head, records, `end`. It never writes into the subject's receipt, which nothing may follow after `end` (§3.3).

1. **Name the subject by bytes.** The attester locates the run's receipt as the reader does (spec §5, both locations), digests the receipt file and each sidecar as stored, and declares them as its own inputs. Its own `inv` then covers the exact bytes it attested, so the attestation is bound to them: a later edit to the receipt makes the attestation name a different digest.
2. **Run the reader's checks and keep them.** Load the bundle through the core reader and record each protocol record's validation, each sidecar's state and the replay ruling with its reasons, instead of discarding them.
3. **Recompute what can be recomputed.** For each declared input with a digest, digest the path now with the core's `digest_input`, against the working directory the caller gives (the head has no working-directory member; Table 3). Recompute `inv` only when the caller names the derivation as the core's and supplies the command name.
4. **Say what was not checked.** Every `receipt.step`, every tool record without a document, every `stdin` input and every claim in Table 3's last rows gets a `not_checkable` line with its reason. Omission would let a summary read silence as success.
5. **Summarise without upgrading.** One closing record counts consistent, inconsistent and not-checkable claims and names the procedure version. Its exit status follows the procedure (a stated gate may fail on any inconsistency), never on not-checkable claims alone.

Listing 1 shows the records such a run might write. It is illustrative: no program emits it, and the type names and members are proposals.

```jsonl illustrative
{"event":"attest.subject","t":1795330000100,"seq":2,"run":"01JD4AT7Q2R5S8T1V4W7X0Y3Z6","subject_run":"01JD3KQ8Z6V9X2M4N7P1R3T5W8","receipt":"/work/site/.parley-vous/receipts/01JD3KQ8Z6V9X2M4N7P1R3T5W8.jsonl","receipt_sha256":"5d41402abc4b2a76b9719d911017c592ae2c6b1f7a3e5a8b0f1c2d3e4f5a6b7c","replay":{"available":false,"reasons":["end.status_nonzero"]},"_schema":{"id":"attest.subject","version":"0.1.0"}}
{"event":"attest.check","t":1795330000140,"seq":3,"run":"01JD4AT7Q2R5S8T1V4W7X0Y3Z6","claim":{"seq":1,"pointer":"/inputs/0/sha256"},"check":"input.digest","verdict":"consistent","observed":"9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08","_schema":{"id":"attest.check","version":"0.1.0"}}
{"event":"attest.check","t":1795330000141,"seq":4,"run":"01JD4AT7Q2R5S8T1V4W7X0Y3Z6","claim":{"seq":5,"pointer":"/inputs/1/sha256"},"check":"input.digest","verdict":"not_checkable","because":"stdin.not_kept","_schema":{"id":"attest.check","version":"0.1.0"}}
{"event":"attest.check","t":1795330000142,"seq":5,"run":"01JD4AT7Q2R5S8T1V4W7X0Y3Z6","claim":{"seq":2},"check":"testimony","verdict":"not_checkable","because":"receipt.step","_schema":{"id":"attest.check","version":"0.1.0"}}
{"event":"attest.summary","t":1795330000150,"seq":6,"run":"01JD4AT7Q2R5S8T1V4W7X0Y3Z6","procedure":"attest/0.1","consistent":1,"inconsistent":0,"not_checkable":2,"_schema":{"id":"attest.summary","version":"0.1.0"}}
```

_Listing 1. An attestation of the spec's example run (illustrative; the bootstrap line, head and `end` are left out). Each claim is named by the subject's `(seq, pointer)`, and every unchecked claim is listed rather than omitted._

The subject is the run the spec's own examples follow, whose `vendor/` input was unreadable and whose `stdin` was an input; that is why it has no `inv`, and why Listing 1 has no `inv` check. The sketch keeps the producer's testimony and the attester's findings in two receipts, joined only by the subject's run id and receipt digest.

## Protocol impact

**None, for the recommended option.** The attester is a program whose run is a conforming run, and its findings are a tool's own records: their ids must not start with the reserved `parley-vous.` prefix, so the reader treats them as tool-owned (spec §4.6; the prefix check in `read/validate.rs`), and the attester publishes their documents on its own `--schema` like any tool. Spec §1.2a already names "an independent check of a receipt against its inputs" as a kind of evidence and bounds what it establishes, so no spec text has to be written for it to exist.

The alternative, a protocol type, would be one new message, for example `parley-vous.attestation`, added to `spec/parley-vous.graphql`, regenerated into `schemas/parley-vous.attestation.schema.json`, the bundle, the three language types and the manifest, as a draft at `1.0.0` under Unreleased (spec §4.5: nothing is released, so no existing message changes and no version moves), plus a spec section saying what it establishes. It would also force a reader decision the identity rule makes sharp: a protocol record is the kind that can clear something (`read/identity.rs`), so the spec would have to say that an attestation never clears a replay ruling or upgrades a claim. That is cost without a second attester to share the type with, and it would settle a shape no real program has tested, which `AGENTS.md` forbids claiming.

## Options and cost

Four options are open. The recommended one adds no protocol surface and waits for the CLI that would host it; the others either commit the protocol early, put a command in a crate nothing calls, or leave §1.2a's last row with no implementation.

| Option | What | Cost (estimate) |
| --- | --- | --- |
| A: build later, as a CLI command, tool-owned records (**recommended**) | `parley-vous attest` on the CLI of #138: load the bundle through the core reader, recompute input digests with the core's `digest_input` and `digest_tree`, recompute `inv` when the derivation is the core's, write `attest.*` records and publish their schemas | One task of about six to ten hours after #138 lands; most of it is the record types, the not-checkable reasons and tests over the repository's fixtures, since the checks exist |
| B: protocol message now | Option A plus a `parley-vous.attestation` draft message and a spec section on what it establishes and never clears | Two to three tasks: the SDL change and regeneration (needs Docker), the spec text, conformance examples, and every adapter's types; it fixes a shape before any attester has run |
| C: library only, now | Expose an attestation function from the core reader, with no command | About four hours, but nothing can call it: no package runs the core yet (`read/mod.rs`; `README.md`), so it would sit untested by any user |
| D: don't build | Readers keep the reader's per-load checks; §1.2a's "independent check" stays a category with no implementation | Nothing; reuse decisions and PR evidence keep resting on the producer's word plus structural checks |

_Table 4. The options. Costs are estimates, not measurements; no prototype was built._

Option A is the cheapest way to learn whether anyone reads an attestation, and it leaves B open: if a second attester appears and readers need one type across both, the tool-owned records become the tested shape a protocol message would be written from.

## Limits of this record

This note rests on reading the files Table 2 cites at `c576e9c6`; nothing was run, and several things it depends on were not checked.

- No prototype was built, and no receipt was attested. The yields in Table 3 are reasoned from the spec and the core's module documentation, not measured.
- I did not check whether `digest_input` and `digest_tree` can be called on paths outside the writer's run (they take a filesystem port, a working directory and a secret set; an attester would pass an empty secret set, which is what makes a redacted run's tree not checkable).
- I did not find where the spec states which directory an input descriptor's `path` is relative to. `digest_input` takes a `cwd`, and the head has no working-directory member, so the sketch has the caller supply it; a receipt whose tool puts `cwd` in `resolved` (as the spec's example does) would let the attester read it, but that is tool-defined.
- I did not check how many real producers (Footprint, Taskalisk) declare inputs with digests at all. If they declare few, the consistent-or-inconsistent column is mostly empty and an attestation is mostly a list of not-checkable claims, which would argue for option D.
- Retention is per producing tool (§5.1), so an attestation can outlive the receipt it names. The sketch binds it to the receipt's digest, but whether a reader should show an attestation whose subject is gone was not designed.
- It does not decide how an attestation travels with its subject to a reviewer elsewhere; that is "portable evidence capsules" (#380).

The recommendation would change if real producers turn out to record few input digests (toward D), or if two independent attesters need one record type (toward B).

## The decision asked of the owner

The owner is asked to record one of these on #385:

- **Build A later:** file a task blocked by #138 for `parley-vous attest`, with tool-owned records and no protocol change.
- **Build B:** file the SDL and spec task for a `parley-vous.attestation` draft message, then A on top of it (not recommended: see Table 4 and [Protocol impact](#protocol-impact)).
- **Build C now:** file a core task for the library function (not recommended: nothing can call it yet).
- **Don't build:** close #385, leaving §1.2a's category without an implementation.

## The owner's decision

Ruled 2026-12-05: **build later, high priority**. The capability is built in flyingrobots/parley-vous#442, under these constraints:

- The attester writes its own receipt and never rewrites the evidence it judges.
- Distinguish at least verified, contradicted and unverifiable claims.
- A digest matching an artifact today does not establish that the artifact existed in that state at execution time: historical claims need historical evidence.
