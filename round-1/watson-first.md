# Watson first deposition

Role: Watson, first deposition. Plain voice. Frozen at return.

## Basis and exposure

I am the same sequential reviewer who opened the case. Before this deposition I had already read the pull-request metadata, issue 570, the sealed worktree file list, and several contract and fixture files while sealing the basis. I have not yet run verification commands for this deposition. I did not author the change. This is not a blind first read. No sibling testimony exists yet.

Audience considered:

- repository maintainer deciding merge
- schema maintainer
- package consumer reading shipped schemas or READMEs
- later T10b writer and T12 reader implementers

Available material: PR 659 title, body and author comments; issue 570; `docs/rfc/0001-contracts.md` (`parley-vous.receipt.outputs` and Table 5a); `spec/parley-vous.graphql`; generated schema; OG-47 README and `records.jsonl`; `scripts/receipt-outputs.test.ts`; CHANGELOG Unreleased entry; `schemas/README.md`; `docs/topics/parley-emit/README.md`; corpus README and index; package READMEs; CI status as reported by GitHub.

I ran no probes in this phase.

## Maintainer: do I need to change anything? Can I tell?

The PR says it adds draft message `parley-vous.receipt.outputs` 1.0.0 and OG-47 fixtures for issue 570, regenerates, then syncs packages in a later commit. The commit list matches that order: scaffold, RED fixtures, SDL and generation, package sync pinned to `83dd6931`, then a Wasm identity pin.

I can tell that no writer is supposed to emit the record yet, and that writer work is T10b. I can also tell that several Table 5a combinations are not encoded in JSON Schema, because the SDL comment and OG-47 README say so.

What I cannot tell from the author's account alone:

1. The author GREEN comment says `bun run conformance` passed. The corpus README says a case with no `fixture.json` is `absent`, and development phase still passes. OG-47 currently holds `README.md` and `records.jsonl`, not the corpus fixture layout. I cannot tell whether OG-47 was actually run by the conformance runner.
2. The RFC's OG-47 row is about `from` naming an output with no digest and an output stated `withheld`. The task plan gives T10a the message's legal combinations. I cannot tell from the PR whether the RFC case is only partly owned here, or whether a reader of the corpus index would think OG-47 is done.
3. Several public pages still say there are seventeen draft schemas. `schemas/README.md` now says 18. I cannot tell which count a package consumer should trust.
4. CHANGELOG and the parley-emit page say `sha256` and `state` are mutually exclusive. The generated schema I read does not contain that exclusion. I cannot tell whether a consumer who validates only against the shipped schema would refuse an illegal combination.

I would not merge on the PR body and CI badges alone without those questions answered.

## Schema maintainer

The SDL adds `OutputDescriptor`, `ReceiptOutputs`, closed `OutputState` and `FootprintComplete`. `complete` is optional. The schema I read keeps `complete` out of `required`, closes it to the three values, and keeps `op` as a string.

The contracts SDL sketch uses `@parley_vous_exclusive(fields: ["sha256", "state"])` and `state` as an enum string. The committed SDL drops the exclusive directive and introduces a GraphQL enum. The SDL comment explains the generator limit. That is disclosed in the SDL and OG-47 README. It is not equally clear in CHANGELOG, which states mutual exclusion as a property of the new message.

The spec file `spec/parley-vous-v0.3.md` does not mention `receipt.outputs`. `schemas/README.md` points the new row at RFC 0001 rather than a spec section. For a draft message this may be intended. A maintainer still cannot tell from the spec what a conforming program must do with the new line.

## Package consumer

`SCHEMA_SOURCE` in the TypeScript bundle names commit `83dd6931` and includes `parley-vous.receipt.outputs.schema.json`. That is visible if the consumer inspects the bundle.

The TypeScript package README, Python writer README, root README, roadmap, parley-emit surface table, and reader topic still say seventeen schemas. A consumer who counts files in `SCHEMAS` or `SCHEMA_SOURCE.files` will see eighteen. I would not know whether the docs or the bundle is stale.

Writer `SCHEMA_IDS` still has no `outputs` entry. The PR says no writer emits the record. That is consistent if the consumer does not expect emission.

## T10b and T12 implementers

OG-47 README says Table 5a negatives bind T10b and T12. The fixtures name expected `schema_valid` and `table5a_valid` values and give `because` citations.

I cannot tell from the corpus runner how T12 is supposed to consume `records.jsonl`. The only corpus fixture format I found is `fixture.json` with `read.lens`. Later implementers may treat the dedicated test as the contract pin, or they may expect a corpus fixture that does not exist.

Slot uniqueness: SDL says "Unique within the run." Table 5a caption says a slot appears at most once in one record. T10b owns run-wide uniqueness. The fixture only covers duplicate slots in one record. I can follow that split if I read T10b, but a reader of the SDL alone may think uniqueness is already enforced.

## Cited observations

- W-C-1: Author claims conformance passed. Corpus rules make an unrun case `absent` without failing development. Basis: SOURCE. Assessment of the author's claim: UNRESOLVED until a conformance run is inspected.
- W-C-2: CHANGELOG and parley-emit docs state mutual exclusion of `sha256` and `state`. Generated schema does not encode it. Basis: SOURCE.
- W-C-3: Public package and repository docs still say seventeen schemas after this change adds an eighteenth. Basis: SOURCE.
- W-F-1: A maintainer or later implementer can mistake `bun run conformance` success for an OG-47 corpus pass. Audience: maintainer. Wrong action: treat OG-47 as executed by the corpus runner.
- W-F-2: A consumer validating with the shipped JSON Schema may accept Table 5a-illegal records that CHANGELOG describes as mutually exclusive. Audience: package consumer and later reader implementer. Wrong action: treat schema validity as Table 5a validity.
- W-F-3: Public docs still stating seventeen schemas can send a consumer looking for a stale copy or missing message. Audience: package consumer. Wrong action: conclude the new schema was not shipped.
- W-F-4: RFC OG-47 expected resolution (`matched_unchecked`, `withheld` not read as unknown) is not demonstrated by the added files. Audience: maintainer reading the corpus index. Wrong action: treat gate case OG-47 as complete for F14/T12.

## Limits

I did not execute tests, regenerate schemas, or inspect reader validation code in this deposition. I did not read CI logs. Later passes must check whether these reader confusions correspond to actual defects, disclosed limitations, or out-of-scope later tasks.
