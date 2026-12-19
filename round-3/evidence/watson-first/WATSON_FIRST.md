# Watson — first deposition

Phase: first deposition. Prior exposure: I had already read the pull-request title, body, issue 570, the RFC contracts section for `parley-vous.receipt.outputs`, the generated schema, the OG-47 fixtures, and the dedicated test before writing this. I also discovered an unpublished local case directory for the same pull request and read its recorded decision and finding IDs. Blindness is not claimed. I did not run probes. I did not read Holmes or Moriarty testimony.

## Audience

I read as four people: the maintainer deciding whether to merge; the schema maintainer applying the draft; a package consumer reading shipped copies; and a later T10b or T12 implementer.

## Available material

Pull request 659, issue 570, `docs/rfc/0001-contracts.md` Table 5a, `spec/parley-vous.graphql`, `schemas/parley-vous.receipt.outputs.schema.json`, `conformance/og/OG-47/`, `scripts/receipt-outputs.test.ts`, `CHANGELOG.md` Unreleased, `schemas/README.md`, `docs/topics/parley-emit/README.md`, and several public pages that still speak of seventeen schemas.

## Per-perspective answers

**Maintainer.** I can tell what the change claims: a new 1.0.0 draft message, regenerated files, a second sync commit, OG-47 fixtures, and an Unreleased changelog entry. I can tell that writer emission and reader resolution are later tasks. I cannot tell, from the changelog or the emit page alone, that the shipped JSON Schema still admits `sha256` beside `state`. The SDL comment and the OG-47 README say the generator cannot state those Table 5a rules. A maintainer who reads only the public prose could merge believing the schema already refuses the excluded combinations.

**Schema maintainer.** The generated schema keeps `complete` optional, closed, and never required. `op` is a non-empty string, not a closed enum. `state` is closed to `unknown` and `withheld`. The schema does not carry a `not` exclusivity clause on `OutputDescriptor`. The contracts SDL asked for `@parley_vous_exclusive` on `sha256` and `state`. The implementation omitted that directive and documented the generator limit. I can follow that. I would still want the public changelog to say which combinations the schema itself refuses.

**Package consumer.** The packages now ship an eighteenth schema. Several READMEs still say seventeen. A consumer counting schemas from `packages/parley-vous/README.md` or `docs/topics/parley-emit/README.md` would be wrong. The new example on the emit page is a legal record. The same page still says the package ships seventeen schemas.

**Later implementer.** The OG-47 README says Table 5a negatives bind T10b and T12. That is useful. The corpus runner still looks for `fixture.json`, and OG-47 currently holds `records.jsonl`. A later reader implementer looking at `bun run conformance` would see OG-47 as absent unless they also read the dedicated suite. RFC OG-47 itself is about `from` resolving a undigested or withheld output, which this task excluded.

## Observations

W-C-1. The pull request body claims T10a delivery of the draft schema, fixtures, regeneration, sync, and changelog. Assessment deferred to later phases.

W-F-1. Public pages that say the schema or package ships seventeen schemas can send a consumer or maintainer looking for the wrong set. Cited: `docs/topics/parley-emit/README.md` line 20; `packages/parley-vous/README.md` lines 68, 79, 1101, 1613; `packages/parley-emit-py/README.md` line 42; `README.md` line 15. `schemas/README.md` line 67 says 18.

W-F-2. Changelog and emit-page prose say `sha256` and `state` are mutually exclusive, while the shipped schema admits both. A reader who treats schema validation as the Table 5a check could accept an illegal entry. Cited: `CHANGELOG.md` line 20; `docs/topics/parley-emit/README.md` lines 233-238; generated schema has no exclusivity keyword on the output item.

W-F-3. OG-47 is indexed, but the corpus runner discovers `fixture.json` files. The directory holds `records.jsonl`. A reader of `bun run conformance` can conclude the case is unwritten.

W-F-4. Spec `parley-vous-v0.3.md` does not mention the new message. Issue 570 did not require spec prose. `schemas/README.md` points the new row at RFC 0001.

## Limits

This is a simulated reader assessment, not a usability study. I have not executed validators. RFC OG-47 reader resolution is outside T10a.
