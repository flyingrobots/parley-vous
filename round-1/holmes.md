# Holmes testimony

Role: Holmes. Plain voice. Sequential pass after Watson's first deposition. I did not author the change.

## Basis

Read: sealed worktree at `19734a5c2d722cf866c3e7bf06696e1b6c55359c`; issue 570; PR 659 body and author comments; `docs/rfc/0001-contracts.md` ReceiptOutputs and Table 5a; `docs/rfc/0001-task-plan.md` T10a and Table 2c OG-47; RFC OG-47 row; `spec/parley-vous.graphql`; generated schema; OG-47 README and `records.jsonl`; `scripts/receipt-outputs.test.ts`; CHANGELOG Unreleased; `schemas/README.md`; package schema pins; reader `validate.ts`; core shipped registry; corpus README and index; CI status.

Executed in this case, with logs under `evidence/holmes/`: `scripts/receipt-outputs.test.ts`; `bun run check`; `bun run typecheck`; `bun run conformance --human`; schema-count tests; focused `cargo test` for messages, read_validate, write_shape, read_bounds; `bun run generate:check`; Python writer unittest; first `bun test` without the native directory addon; native addon build; second `bun test` with the addon.

Not executed locally: `cargo test --workspace` as a whole; Wasm boundary suites (`PARLEY_VOUS_WASM_MODULE` unset); Linux CI Wasm rebuild. Those remain REPORTED from GitHub checks at this head.

## Claims

H-C-1. The generated `parley-vous.receipt.outputs` schema is 1.0.0, pins `_schema`, keeps `complete` optional and closed, and keeps `op` reserved-open.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED. Evidence: schema bytes hash `8f24678b4f4f277da9f4f04d4c96f00a669dc3cae7e6166008aeb8a9c60c1952`; `receipt-outputs.test.ts` pass; generate:check `ok: true`.
Limits: generate:check compares generated files to the SDL; it does not add Table 5a keywords the generator cannot emit.

H-C-2. Golden fixtures admit every Table 5a legal row, including withheld distinct from unknown, and an entry with no digest.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED. Evidence: 7 golden records; dedicated suite pass; independent Ajv probe.

H-C-3. Schema negatives (`complete: null`, bad enums, bad digest, empty slot/op) are rejected by the generated schema.
Assessment: SUPPORTED. Basis: EXECUTED. Evidence: dedicated suite; probe mismatches empty.

H-C-4. Table 5a combinations the generator cannot state are pinned by fixture, not by schema keywords.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED. Evidence: parsed schema has no `allOf`/`not`/`if`/`dependentRequired`; 8 `table5a_negative` records are schema-valid and Table 5a-invalid in the dedicated oracle.

H-C-5. SDL change, generated files, then package sync pinned to `83dd6931`, then Wasm identity pin, match `AGENTS.md` order.
Assessment: SUPPORTED. Basis: SOURCE. Evidence: commit list; TS `SCHEMA_SOURCE.commit` and Python `SCHEMA_SOURCE["commit"]` both `83dd6931ec980e295221e7a9dbbb89fb708fa0bf`.

H-C-6. CHANGELOG Unreleased records the new draft message.
Assessment: SUPPORTED. Basis: SOURCE. Evidence: `CHANGELOG.md` Unreleased "New draft message `parley-vous.receipt.outputs` 1.0.0".

H-C-7. `bun run conformance` development phase passed, and OG-47 remained `absent`.
Assessment: SUPPORTED. Basis: EXECUTED. Evidence: `conformance-human.txt`: `OG-47 gate T10a ... absent`; `development: ... passed`. Author claim that conformance passed is true of the development phase, not of an OG-47 fixture run.

H-C-8. After the gitignored native directory addon was built, local `bun test` passed: 2110 pass, 11 skip, 0 fail.
Assessment: SUPPORTED. Basis: EXECUTED. Evidence: `bun-test-with-native.txt`. The first local `bun test` failed 84 tests because `packages/parley-vous/native/darwin-arm64.node` was absent and `digest_tree` requires held directories. That first run is not a product failure of this head.

H-C-9. Shipped TypeScript reader `validate()` reports Table 5a-illegal `receipt.outputs` records as `validated` when they satisfy the generated schema.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED. Evidence: `validate.ts` schema-only path; `probe-validate.out` all eight table5a negatives `ts_reader: validated`.

H-C-10. Issue 570 T10a acceptance asks for schema where the generator can state legal combinations and fixture where it cannot; writer emission is T10b; reader resolution of `from` is T12.
Assessment: SUPPORTED. Basis: SOURCE. Evidence: issue 570 Scope, Out of scope, Acceptance; task plan T10a.

H-C-11. Contracts Table 5a says every other combination is invalid, checked by schema where directives can state it and by a reader check with a fixture where they cannot.
Assessment: SUPPORTED as a contract sentence. Basis: SOURCE. Whether T10a must ship that reader check is adjudicated separately.

H-C-12. Several public pages still say there are seventeen schemas after this change ships eighteen.
Assessment: SUPPORTED. Basis: SOURCE. Evidence: root README, ROADMAP, package READMEs, parley-emit surface table, parley-read topic. `schemas/README.md` now says 18.

H-C-13. `spec/parley-vous-v0.3.md` does not mention `receipt.outputs`.
Assessment: SUPPORTED. Basis: SOURCE. Issue 570 did not list spec text in scope.

H-C-14. CI checks at this head succeeded, including `generate`, `cargo`, and `checks` (`bun test`).
Assessment: SUPPORTED as REPORTED. Basis: REPORTED. GitHub check rollup at `19734a5c`.

## Findings

H-F-1. Shipped readers treat Table 5a-illegal `receipt.outputs` lines as validated.
Status: CONFIRMED. Severity: MODERATE. Origin: INTRODUCED with the new message. Disposition proposed: FOLLOW_UP.
Impact: a later producer emits a Table 5a-illegal line → a consumer of spec §4.5 validation → the line is reported validated even though Table 5a calls the combination invalid.
Decision relevance: T10a acceptance names fixture enforcement, not shipped reader implementation. Spec §4.5 full validation is against the schema. Safe intermediate state: nothing emits the record yet.

H-F-2. CHANGELOG and the parley-emit page state that `sha256` and `state` are mutually exclusive, while the shipped schema admits both.
Status: CONFIRMED. Severity: MODERATE. Disposition proposed: FOLLOW_UP.
Impact: a package consumer reads CHANGELOG or the new emit page → treats schema validity as Table 5a validity.
SDL and OG-47 README disclose the generator limit. CHANGELOG and the emit page do not.

H-F-3. Public count pages still say seventeen schemas.
Status: CONFIRMED. Severity: LOW. Disposition proposed: FOLLOW_UP.
Impact: a consumer counting from a README may think the new schema was not shipped. `schemas/README.md` and the package bundles show 18.

H-F-4. OG-47 is still `absent` in the corpus runner.
Status: CONFIRMED. Severity: LOW. Disposition proposed: FOLLOW_UP.
Impact: a maintainer reading only `bun run conformance` may think OG-47 ran. The dedicated suite did run. RFC OG-47 resolution (`matched_unchecked` / withheld not read as unknown) is T12, out of this issue's scope. T10a owns "the message's legal combinations".

H-F-5. Spec v0.3 is silent on the new message.
Status: CONFIRMED. Severity: INFORMATIONAL. Disposition proposed: FOLLOW_UP.
Issue scope did not require a spec section. `schemas/README.md` points the new row at RFC 0001.

## Coverage limits

Sequential context; not a blind pass. Local cargo workspace and Wasm suites not fully rerun. First local `bun test` lacked the native addon. Wasm bytes present in the worktree hash to the pin; this case did not rebuild the Linux artifact.
