# Current findings

Decision: READY for head `19734a5c2d722cf866c3e7bf06696e1b6c55359c`. No finding requires a repair before this T10a merge. Open findings are follow-ups. None is HIGH or CRITICAL.

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.

## Follow-ups

### F-1. Shipped readers validate Table 5a-illegal `receipt.outputs` records

Severity: MODERATE. Status: CONFIRMED. Disposition: FOLLOW_UP.

Shipped TypeScript and Rust validators mark Table 5a-illegal `parley-vous.receipt.outputs` records as validated. Validation is schema-only, and the generated schema cannot state Table 5a's conditional rules. Issue 570 T10a acceptance asks for schema where the generator can state the rule and fixture where it cannot. Those fixtures exist. Spec §4.5 full validation is against the schema. Nothing emits the record yet. Later reader work still owes the Table 5a check.

Evidence: `packages/parley-vous/src/read/validate.ts` lines 154-171; contracts Table 5a; Moriarty TypeScript and Rust probes.

### F-2. CHANGELOG and the emit page state exclusivity the schema does not enforce

Severity: MODERATE. Status: CONFIRMED. Disposition: FOLLOW_UP.

CHANGELOG Unreleased and `docs/topics/parley-emit/README.md` say `sha256` and `state` are mutually exclusive without saying the shipped schema admits both members together. The SDL comment and OG-47 README disclose the generator limit. A reader of only CHANGELOG or the emit page can treat schema validity as Table 5a validity.

Evidence: CHANGELOG.md line 20; `docs/topics/parley-emit/README.md` lines 233-238; generated schema.

Proposed follow-up: say that the draft schema does not yet encode Table 5a exclusivity, and that the OG-47 fixtures pin those combinations.

### F-3. Several public pages still say seventeen schemas

Severity: LOW. Status: CONFIRMED. Disposition: FOLLOW_UP.

After this change the set is 18. `schemas/README.md` and the synced bundles show 18. Leftover seventeen counts remain on README.md, docs/ROADMAP.md, package READMEs, the parley-emit surface table, and the parley-read topic. Issue 570 required a CHANGELOG entry, which exists.

### F-4. Corpus runner still reports OG-47 absent

Severity: LOW. Status: CONFIRMED. Disposition: FOLLOW_UP.

`bun run conformance` reports OG-47 absent because the runner executes `fixture.json` files. T10a added `records.jsonl` and a dedicated suite, which ran. Development phase passed. RFC OG-47 resolution is T12 and outside issue 570.

### F-5. Spec v0.3 does not mention `receipt.outputs`

Severity: INFORMATIONAL. Status: CONFIRMED. Disposition: FOLLOW_UP.

`spec/parley-vous-v0.3.md` is silent on the new message. Issue 570 did not require spec text. `schemas/README.md` points the new row at RFC 0001.

## Checks

Passed in this case: dedicated OG-47 suite; `bun run check`; `bun run typecheck`; `bun run generate:check`; focused cargo tests for messages, read_validate, write_shape, and read_bounds; Python writer tests; local `bun test` after the gitignored native addon was built (2110 pass, 11 skip, 0 fail). GitHub checks at this head succeeded, including generate, cargo, and checks.

Failed then corrected: first local `bun test` failed 84 tests because the native directory addon was absent. That was environment setup, not a product failure of this head.

Unexamined or limited: sequential review by one reviewer; no fresh checker; no fresh blind code pass; local `cargo test --workspace` and Wasm boundary suites not fully rerun; Linux Wasm rebuild not repeated; OG-47 still absent from the corpus runner; spec v0.3 silent.

## Merge note

Issue 570 T10a acceptance is met at this head. Follow-ups remain. Merging stays with the reviewer or code owner after the repository's other requirements are met.
