# Holmes — What the evidence establishes

Phase: initial inquiry, sequential labeled pass. Prior exposure: I had already seen the pull-request title, issue 570, the sealed worktree, Watson's first deposition, and the earlier probe transcripts in this same context. I had also discovered an unpublished local case and, later, a posted Baker Street Review 1 at the same head. Blindness is not claimed. This is not a fresh context.

The count of passing checks is not the inference. The inference is whether T10a asked the schema to refuse what the fixtures already mark illegal.

## Reading and execution basis

Read at sealed head `19734a5c2d722cf866c3e7bf06696e1b6c55359c` in `$TMPDIR/…`: issue 570, pull request 659, `docs/rfc/0001-contracts.md` (`parley-vous.receipt.outputs` and Table 5a), `docs/rfc/0001-task-plan.md` T10a and Table 2c, `spec/parley-vous.graphql`, `schemas/parley-vous.receipt.outputs.schema.json`, `schemas/parley-vous.receipt.inputs.schema.json`, `conformance/og/OG-47/`, `conformance/og/README.md`, `scripts/receipt-outputs.test.ts`, `scripts/conformance.ts`, CHANGELOG Unreleased, `schemas/README.md`, `docs/topics/parley-emit/README.md`, package schema pins, core shipped schemas and shape table, TypeScript reader `validate.ts` and `rank.ts`.

Executed in this case: `bun test scripts/receipt-outputs.test.ts`; `bun run check`; `bun run typecheck`; `bun run conformance -- --human`; `bun run generate:check -- --offline`; `bun run generate:check`; `cargo test -p parley-vous-core --test messages --test write_shape --test read_validate --locked`; `bun test`; selected `scripts/release-check.test.ts` development tests. Validation probes are recorded under Moriarty; I cite their outputs as executed evidence, not as my own second experiment.

Not executed here: full `cargo test --workspace`; Wasm boundary suites; a Linux Wasm rebuild.

## Claims

H-C-1. The message `parley-vous.receipt.outputs` exists as a 1.0.0 draft schema.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: `schemas/parley-vous.receipt.outputs.schema.json` `$id` `https://flyingrobots.dev/parley-vous/schemas/parley-vous.receipt.outputs/1.0.0`; `_schema.version` const `1.0.0`; SHA-256 `8f24678b4f4f277da9f4f04d4c96f00a669dc3cae7e6166008aeb8a9c60c1952`; `generated/manifest.json` lists 18 protocol schemas and `schemaSetDigest` `854d78a4b6f72d5d47ce39146dede3f431c5520c99cfae254d2c7aca72c5bd23`.
Limits: draft, not a released snapshot.

H-C-2. The schema admits the legal Table 5a goldens, including an entry with no digest, an entry stated `withheld`, and `withheld` distinct from `unknown`.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: `conformance/og/OG-47/records.jsonl` golden `og47-produce-withheld-and-unknown-distinct`; `scripts/receipt-outputs.test.ts` 2 pass / 77 expects; Moriarty Ajv and Rust probes validated that golden.
Limits: seven goldens, not an exhaustive generator of legal records.

H-C-3. `complete` is optional, absent when the run makes no claim, never null, and closed to `claimed_complete`, `known_partial` and `unknown`, at record level.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: schema `required` omits `complete`; `complete.enum` is the closed three; golden with absent `complete` validates; `neg-schema-complete-null` fails Ajv, the TypeScript reader, the writer check, and Rust `Validator::shipped()`. Shape table lists `/complete` in `never_null`.
Limits: generated types mark `complete` optional.

H-C-4. `op` is reserved-open, not a closed enum.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: schema `op` is `string` with `minLength` 1 and no `enum`; golden `og47-unknown-op-validates-as-reserved-open` validates.

H-C-5. Legal combinations are enforced by schema where the pinned generator can state them, and by fixture where it cannot.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED, INFERENCE.
Evidence: schema rejects closed-set, format, length, null and `_schema` faults listed as `schema_negative`. Table 5a negatives are labeled `schema_valid: true` and `table5a_valid: false`. Contracts Table 5a: "checked by schema where the directives can state it and by a reader check with a fixture where they cannot." Issue 570 acceptance uses the same split. Generator probes: `@parley_vous_exclusive` naming `state` fails both as a GraphQL enum and as `String` plus `@parley_vous_enum`, with `state` having no single JSON type. A control exclusive of two unconstrained strings succeeds and emits `not`. A control `String` plus `@parley_vous_enum` without exclusive renders the same closed `enum` the shipped schema uses for `state` and `complete`. Keeping the closed set and asking this generator for exclusivity cannot both succeed.
Limits: other Table 5a conditionals (`delete` with digest, slot uniqueness) were not separately generated; the SDL comment says `@parley_vous_when` cannot express those presence rules. Fixtures pin them.

H-C-6. Generated files were committed with the SDL change, then `bun run sync-schemas` in each package was committed, in that order.
Assessment: SUPPORTED. Basis: SOURCE.
Evidence: `83dd6931` adds SDL and generated schema; `2a21fec4` parent is `83dd6931` and pins both packages to `83dd6931ec980e295221e7a9dbbb89fb708fa0bf`. Schema bytes at generate commit match head. Core copy equals repository schema. `19734a5c` then pins Linux Wasm `coreSha256`.
Limits: I did not re-run `sync-schemas`.

H-C-7. CHANGELOG Unreleased records the new draft message.
Assessment: SUPPORTED. Basis: SOURCE.
Evidence: `CHANGELOG.md` line 20.

H-C-8. `bun run generate:check` passes.
Assessment: SUPPORTED. Basis: EXECUTED.
Evidence: offline and Docker checks `ok: true`, `problems: []`. GitHub `generate` check SUCCESS at this head.

H-C-9. The dedicated fixture suite, example checker, typecheck and local `bun test` pass at this head.
Assessment: SUPPORTED. Basis: EXECUTED.
Evidence: receipt-outputs 2 pass; check 63 ok / 0 invalid, including the emit-page `receipt.outputs` example; typecheck exit 0; `bun test` 2110 pass, 11 skip, 0 fail. Focused cargo messages, write_shape and read_validate passed. Development release-check tests RLC-9, RLC-11 and RLC-18 passed.

H-C-10. Nothing in this change emits the record. Writer emission is T10b; reader `from` resolution is T12.
Assessment: SUPPORTED. Basis: SOURCE.
Evidence: issue 570 out of scope; CHANGELOG "No writer emits the record yet (T10b)"; `PROTOCOL_EVENTS` does not list `receipt.outputs`.

H-C-11. The change adds a draft under Unreleased and does not freeze a released schema identity.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: no `schemas/released/parley-vous.receipt.outputs/`; development release-check tests passed.

H-C-12. `bun run conformance` reports OG-47 absent.
Assessment: SUPPORTED. Basis: EXECUTED.
Evidence: conformance human table `OG-47 gate T10a ... absent`; development phase still `passed`. Runner discovers `fixture.json`; OG-47 holds `records.jsonl`. Adapters today are only `read.lens`. Task plan Table 2c assigns OG-47 to T10a as "The message's legal combinations." RFC observer-geometry OG-47 remains the later `from` resolution case.

## Findings

H-F-1. Shipped schema validators accept Table 5a-illegal `receipt.outputs` records.
Status: CONFIRMED. Basis: SOURCE, EXECUTED.
Evidence: generated item schema has properties/required/type only; Moriarty probes: `sha256` beside `state`, `delete` with digest, and `produce` with neither digest nor state are Ajv-valid, TypeScript-reader `validated`, writer `ok`, and the first is Rust `Validated`.
Impact: a later producer or reader that treats schema validity as Table 5a validity → illegal output entries admitted → evidence that the contract calls invalid is recorded or read as valid.
Severity: MODERATE. Bounded: nothing emits the record yet; T10a acceptance allows fixtures where the generator cannot state the rule.
Prevalence: every Table 5a semantic negative in the fixture file is schema-valid by the file's own labels and by the dedicated suite.
Origin: INTRODUCED, as the new schema. Intentionality: YES, disclosed in the SDL comment and OG-47 README.
Disclosure: DISCLOSED to readers of the SDL comment and OG-47 README; UNDISCLOSED on CHANGELOG and the emit page, which state exclusivity without the schema limit.
Disposition: FOLLOW_UP. Decision relevance: T10a acceptance is schema-where-possible, fixture-where-not. Spec §4.5 validation is against the schema. Reader Table 5a checks belong to later tasks.
Next check: T10b writer refusal and T12 reader rule against the OG-47 Table 5a negatives.

H-F-2. CHANGELOG and the emit page state `sha256`/`state` exclusivity without saying the shipped schema admits both.
Status: CONFIRMED. Basis: SOURCE, EXECUTED.
Evidence: `CHANGELOG.md` line 20; `docs/topics/parley-emit/README.md` lines 233-238; schema has no exclusivity keyword; probes validate `sha256` beside `state`.
Impact: a reader of only those pages → treats schema validation as the Table 5a check → accepts an illegal entry.
Severity: MODERATE. The SDL comment and OG-47 README disclose the generator limit.
Origin: INTRODUCED. Intentionality: UNKNOWN as to the omission; the exclusivity sentence matches Table 5a prose.
Disposition: FOLLOW_UP. Issue 570 required a CHANGELOG record of the draft, which exists. The overstatement does not fail the schema-or-fixture split.
Next check: later docs can name the schema limit beside the Table 5a rule.

H-F-3. Several public pages still say the package ships seventeen schemas.
Status: CONFIRMED. Basis: SOURCE.
Evidence: `docs/topics/parley-emit/README.md` line 20; `packages/parley-vous/README.md`; `packages/parley-emit-py/README.md`; root `README.md`; `docs/ROADMAP.md`. `schemas/README.md` says 18. Head has 18 `schemas/*.schema.json` files.
Impact: a consumer counting from those pages looks for the wrong set.
Severity: LOW. Origin: PRE_EXISTING count, now stale after this addition. Disposition: FOLLOW_UP. Issue 570 did not require those counts.

H-F-4. The corpus runner still reports OG-47 absent.
Status: CONFIRMED. Basis: SOURCE, EXECUTED.
Evidence: conformance output; `conformance/og/README.md` layout `OG-NN/<fixture>/fixture.json`; runner adapters only `read.lens`. T10a wrote `records.jsonl` and a dedicated suite, which ran.
Impact: a maintainer reading `bun run conformance` can conclude OG-47 is unwritten, while the dedicated suite holds the legal-combination fixtures.
Severity: LOW. Disposition: FOLLOW_UP. The runner cannot execute a schema-only fixture without a new adapter, and T10a does not own the runner.

H-F-5. Spec `parley-vous-v0.3.md` does not mention the new message.
Status: CONFIRMED. Basis: SOURCE.
Evidence: no match for `receipt.outputs` in that file. `schemas/README.md` points the new row at RFC 0001.
Severity: INFORMATIONAL. Issue 570 did not require spec prose. Disposition: FOLLOW_UP.

H-F-6. TypeScript `PROTOCOL_EVENTS` omits `receipt.outputs`.
Status: CONFIRMED. Basis: SOURCE.
Evidence: `packages/parley-vous/src/read/rank.ts` lines 79-83. The same set also omits `history.transform`, which predates this change.
Impact: ranking and view-surface helpers that consult that set will not treat a future `receipt.outputs` line as a protocol event.
Severity: LOW for this T10a schema task. Nothing emits the record. Disposition: FOLLOW_UP for T12. Origin of the `receipt.outputs` omission: INTRODUCED by adding the message without updating the set. The `history.transform` omission is PRE_EXISTING.

## Omissions and coverage limits

I did not re-run the full Rust workspace or the Wasm boundary suites. GitHub `cargo` at this head succeeded; that is REPORTED. Local `bun test` skipped Wasm suites because `PARLEY_VOUS_WASM_MODULE` was unset. I did not rebuild the Linux Wasm artifact; the pin is inspected, not reproduced. Sequential inquiry is not independent witness.

The author RED comment counted nine schema-enforced negatives and included `sha256` beside `state` among them. The committed fixtures place that record in `table5a_negative` with `schema_valid: true`. The GREEN comment matches the committed 7/8/8 split. That comment drift is not a product defect.

## Next checks

None required for the T10a schema decision beyond the probes already executed. Later tasks still owe writer and reader Table 5a checks.
