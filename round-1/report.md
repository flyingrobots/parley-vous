# Current findings and repairs

> Holmes set the green suite beside the fixture. “The members are present,” he said. “The refusal is a sentence, not a check.”

## F-1 — HIGH — REQUIRED_REPAIR

`from` beside `origin` is claimed refused by a contract check. The suite only inspects fixture keys. The shipped schema and TypeScript reader admit the pair.

Evidence: OG-01 `records.jsonl` line 7 says the schema admits the pair and the contract check refuses it. `scripts/provenance-members.test.ts` asserts Ajv `schema_valid` and then only that the fixture itself holds both keys. The test titled mutually exclusive asserts the `sha256`/`error` `not`. Independent Ajv admits the pair and rejects `sha256` beside `error`. The TypeScript reader reports the pair `validated`. Issue 572’s test plan says `from` beside `origin` is invalid. The generator limitation is confirmed: a second `@parley_vous_exclusive` does not lower. That limitation does not create the claimed refusal. OG-47’s suite evaluates a semantic oracle for schema-admitted contract negatives; this suite does not.

Proposed repair: give contract-negative fixtures an executable contract expectation, evaluate the from/origin rule in the T7a suite, and stop claiming a refusal that no check performs. A shipped reader refusal is not required by the safe intermediate state.

## F-2 — MODERATE — REQUIRED_REPAIR

> Watson turned the living page. “A reader of this sentence would think the schema already kept the pair apart,” he said.

`docs/topics/parley-emit/README.md` says `from` and `origin` are mutually exclusive and that the schema and fixtures pin the vocabulary. It does not say the generated schema admits the pair.

Proposed repair: state that the schema admits `from` beside `origin` because the pinned generator cannot encode a second exclusive pair, and that refusal is a later contract or reader check.

## Checks

Passed independently: `bun run generate:check`; T7a suite 4 pass; `bun run check` 188 examples, invalid 0; `bun run typecheck`; staged `bun test` 2131 pass, 0 fail after the CI Wasm pin was staged. Failed as expected: RED suite at `92f9a460`. CI on `7f3c054f` is reported green, including `generate`. Not independently run: `cargo test`. Fresh blind code pass: not performed.

## Follow-ups

F-3: `inv_derivation` without `inv` validates; contracts already call this a reader check. F-4: spec §2.2 prose was not updated; issue scope does not require it.

Path to READY: repair F-1 and F-2.
