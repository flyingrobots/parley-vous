# Watson — recall, repairs, and probe triage

Phase: recall. I am the same sequential reader who wrote the first deposition. I now have Holmes and Moriarty testimony and the provisional findings. The first deposition is unchanged. This is not a fresh context. I prescribe repairs; I do not implement them.

The first page still stands: a maintainer can see the draft, the fixtures, the two-commit sync, and the changelog entry. A reader who stops at CHANGELOG or the emit page still cannot see that the shipped schema admits `sha256` beside `state`.

## Affected audiences

**Maintainer.** Issue 570 T10a is a schema-and-fixture task. The generator cannot keep `state` closed and exclusive. Fixtures pin the Table 5a negatives. Nothing to repair before this scoped merge. Follow-ups remain visible.

**Schema maintainer.** The generated schema is the validation contract under spec §4.5. Table 5a combinations the generator cannot state are fixture-pinned. The public changelog should later say that, so a schema editor does not assume the JSON Schema already refuses those entries.

**Package consumer.** Shipped copies now include the eighteenth schema. Leftover seventeen counts can send a consumer looking for the wrong set. That is a later docs repair, not a missing schema.

**Later T10b / T12 implementer.** The OG-47 README already says Table 5a negatives bind those tasks. The corpus runner still reports OG-47 absent. A later implementer who trusts only `bun run conformance` can miss the fixtures. The dedicated suite is the validation run T10a named.

## Repair menu

W-R-1. Finding F-1. Type: CODE. Scope: FOLLOW_UP. Disposition: FOLLOW_UP.
Audience: T10b writer and T12 reader.
Edit: refuse or mark Table 5a-illegal `receipt.outputs` entries when those tasks bind slots and resolve outputs. Do not treat schema `validated` as Table 5a compliance.
Rationale: shipped validators are schema-only; T10a asked for fixtures where the generator cannot state the rule.
Effort: later task hours, not this merge.
Acceptance: OG-47 Table 5a negatives fail the writer or reader check that those tasks own.
Validation: PROPOSED.

W-R-2. Finding F-2. Type: DOC and CHANGELOG. Scope: FOLLOW_UP. Disposition: FOLLOW_UP.
Audience: schema maintainer and later implementer.
Wrong action: treating schema validity as Table 5a validity after reading only CHANGELOG or the emit page.
Edit: beside the exclusivity sentence, say the draft schema does not encode Table 5a exclusivity and that the OG-47 fixtures pin those combinations.
Rationale: the pages currently state the contract rule without the schema limit the SDL comment already records.
Effort: a few sentences.
Acceptance: those pages name both the Table 5a rule and the schema limit.
Validation: PROPOSED. Not required for this T10a decision: issue 570 asked for a CHANGELOG record of the draft, and the SDL comment plus OG-47 README disclose the limit.

W-R-3. Finding F-3. Type: DOC. Scope: FOLLOW_UP. Disposition: FOLLOW_UP.
Audience: package consumer.
Wrong action: looking for seventeen schemas after this change ships eighteen.
Edit: replace leftover seventeen-schema counts on the public pages named in F-3.
Effort: small docs pass.
Validation: PROPOSED.

W-R-4. Finding F-4. Type: TEST. Scope: FOLLOW_UP. Disposition: FOLLOW_UP.
Audience: maintainer reading `bun run conformance`.
Edit: either give OG-47 a runner-visible fixture the current `read.lens` adapters can run when T12 owns resolution, or add a schema-fixture adapter in a task that owns the runner. T10a does not own the runner.
Validation: PROPOSED.

W-R-5. Finding F-5. Type: DOC. Scope: FOLLOW_UP. Disposition: FOLLOW_UP.
Audience: spec reader.
Edit: mention the draft message in the spec when the protocol text next moves.
Validation: PROPOSED. Issue 570 did not require spec prose.

W-R-6. Finding F-6. Type: CODE. Scope: FOLLOW_UP. Disposition: FOLLOW_UP.
Audience: TypeScript reader ranking and view surfaces.
Edit: add `receipt.outputs` to `PROTOCOL_EVENTS` when the reader interprets the record. `history.transform` is a pre-existing omission and is not this task's repair.
Validation: PROPOSED.

No THIS_CHANGE required repair. I checked each audience before saying that. The remaining work is follow-up, not a blocked T10a acceptance item.

## Probe triage

W-P-1. TypeScript Ajv / reader / writer probe. Destination: ARCHIVE.
Rationale: investigative confirmation that schema validators admit Table 5a negatives. The dedicated suite already asserts `schema_valid` and `table5a_valid` separately. Graduating the probe would duplicate that oracle unless T12 adds a reader Table 5a check.

W-P-2. Rust `Validator::shipped()` probe. Destination: ARCHIVE.
Rationale: corroborates schema-only validation. A maintained Rust Table 5a test belongs with T12, not as a silent copy of this scratch crate.

W-P-3. Generator exclusive probes, including the contracts spelling and the unconstrained-string control. Destination: ARCHIVE.
Rationale: they establish the generator limit that licenses the fixture path. A maintained generator-refusal test would belong to the generator or SDL suite, not this message's schema file.

W-P-4. Conformance runner observation that OG-47 is absent. Destination: ARCHIVE as investigative evidence; a later corpus fixture is FOLLOW_UP under W-R-4.
Rationale: the runner currently cannot execute a schema-only `records.jsonl`. The dedicated suite is the T10a validation run.

No probe is promoted in this round. None is a validated maintained test.
