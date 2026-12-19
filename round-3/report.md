Decision: READY for head `19734a5c2d722cf866c3e7bf06696e1b6c55359c`. This is Review 3, a full reassessment of the same head after Reviews 1 and 2. No finding requires a repair before this T10a merge. Open findings are follow-ups. None is HIGH or CRITICAL.

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.

Reviews 1 and 2 also found the T10a acceptance met and left follow-ups open. This round did not copy those verdicts. It re-read the schema, fixtures, generator, and validators, and it executed generator probes: closed `state` cannot take `@parley_vous_exclusive`, whether spelled as a GraphQL enum or as the contracts `String` plus `@parley_vous_enum`. The default round budget of 2 is exceeded because this fresh-context review was requested after those two examinations posted, and neither left a CRITICAL or HIGH finding open.

## Follow-ups

> *Moriarty laid the illegal entry beside the golden and waited. The schema signed both. “A closed set,” he said, “is not yet a refusal.”*

### F-1. Shipped readers validate Table 5a-illegal `receipt.outputs` records

Severity: MODERATE. Status: CONFIRMED. Disposition: FOLLOW_UP.

Shipped TypeScript and Rust validators mark Table 5a-illegal `parley-vous.receipt.outputs` records as validated. Validation is schema-only. The pinned generator cannot keep `state` closed and exclusive. Issue 570 T10a acceptance asks for schema where the generator can state the rule and fixture where it cannot. Those fixtures exist. Spec §4.5 full validation is against the schema. Nothing emits the record yet. Later writer and reader work still owes the Table 5a check.

Evidence: generated schema; `packages/parley-vous/src/read/validate.ts`; TypeScript and Rust probes; generator exclusive probes.

> *Watson read the changelog aloud, then the schema. “The page says the two cannot stand together,” he said. “The schema lets them.”*

### F-2. CHANGELOG and the emit page state exclusivity the schema does not enforce

Severity: MODERATE. Status: CONFIRMED. Disposition: FOLLOW_UP.

CHANGELOG Unreleased and `docs/topics/parley-emit/README.md` say `sha256` and `state` are mutually exclusive without saying the shipped schema admits both members together. The SDL comment and OG-47 README disclose the generator limit. A reader of only CHANGELOG or the emit page can treat schema validity as Table 5a validity.

Proposed follow-up: say that the draft schema does not yet encode Table 5a exclusivity, and that the OG-47 fixtures pin those combinations.

### F-3. Several public pages still say seventeen schemas

Severity: LOW. Status: CONFIRMED. Disposition: FOLLOW_UP.

After this change the set is 18. `schemas/README.md` says 18. Leftover seventeen counts remain on the root README, roadmap, package READMEs, and the parley-emit surface table.

### F-4. Corpus runner still reports OG-47 absent

Severity: LOW. Status: CONFIRMED. Disposition: FOLLOW_UP.

`bun run conformance` reports OG-47 absent because the runner executes `fixture.json` files. T10a added `records.jsonl` and a dedicated suite, which ran. Development phase passed.

### F-5. Spec v0.3 does not mention `receipt.outputs`

Severity: INFORMATIONAL. Status: CONFIRMED. Disposition: FOLLOW_UP.

`spec/parley-vous-v0.3.md` is silent on the new message. Issue 570 did not require spec text. `schemas/README.md` points the new row at RFC 0001.

### F-6. TypeScript `PROTOCOL_EVENTS` omits `receipt.outputs`

Severity: LOW. Status: CONFIRMED. Disposition: FOLLOW_UP.

`packages/parley-vous/src/read/rank.ts` does not list `receipt.outputs`. The same set also omits `history.transform`, which predates this change. Nothing emits the new record yet. Reader interpretation belongs to later work.

## Checks

Passed in this case: dedicated OG-47 suite; `bun run check`; `bun run typecheck`; `bun run generate:check` offline and in Docker; focused cargo tests for messages, read_validate and write_shape; local `bun test` (2110 pass, 11 skip, 0 fail); development release-check tests. GitHub checks at this head succeeded, including generate, cargo, and checks. Generator probes confirmed exclusive cannot name closed `state`.

Unexamined or limited: sequential review by one reviewer; no fresh checker; no fresh blind code pass; local `cargo test --workspace` and Wasm boundary suites not fully rerun; Linux Wasm rebuild not repeated; OG-47 still absent from the corpus runner; spec v0.3 silent.

## Merge note

Issue 570 T10a acceptance is met at this head. Follow-ups remain. Merging stays with the reviewer or code owner after the repository's other requirements are met.
