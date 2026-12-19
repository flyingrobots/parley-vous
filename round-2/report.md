# Current findings and repairs

No finding requires a repair on this head. Round 1 asked for an executable contract expectation and a living README that said what the generated schema admits. Both repairs are now verified at `e62919104c83f00baa8238bac55e3179c31a4f83`.

> Holmes set the repaired suite beside the fixtures. “The pair is still admitted by the schema,” he said. “The check now records that admission as a contract negative, and the living page says so.”

## Verified earlier repairs

F-1, HIGH, is withdrawn. `scripts/provenance-members.test.ts` recomputes `contract_valid` from each record and fails when the labels or helpers are broken. The schema and the TypeScript reader still admit `from` beside `origin`. That remaining admission is F-11. Reader refusal is not required by the safe intermediate state.

F-2, MODERATE, is withdrawn. `docs/topics/parley-emit/README.md` now states that the generated schema admits the pair, names the generator cause, and records `contract_valid: false` with suite evaluation.

F-3, MODERATE, is withdrawn. OG-01 records `inv_derivation` without `inv` as schema-valid and `contract_valid: false`. The suite evaluates that expectation. No reader refuses the line, which this pull request now states.

## Follow-ups

These findings stay open as follow-ups. None withholds READY.

F-4, LOW. Spec v0.3 section 2.2 and the section 5 head paragraph still describe input descriptors without the new optional members. Issue 572 did not require a spec prose update.

F-5, LOW. Generated schema descriptions say `from` and `origin` are mutually exclusive, and that `inv_derivation` is required when `inv` is present, while the JSON Schema `not` clause encodes only `sha256` and `error`. Spec section 4.4 makes the committed schema the reader contract.

F-6, LOW. The known-failure fixture `complete` on a descriptor carries `contract_valid: true` under the suite’s narrowed definition. The OG-01 README records the known failure.

F-7, LOW. The writer living page says no writer emits the members, then shows an unlabeled jsonl block whose lines carry them. The adjacent paragraph is explicit.

F-8, LOW. The sealed pull request body leaves the CI box unchecked and withholds the CI claim. Listed Actions jobs on this head later reported pass, except CodeRabbit skipping.

F-9, LOW. The reader and Python living pages, and both package changelogs, do not mention the new vocabulary. The root `CHANGELOG.md` does.

F-10, LOW. `docs/rfc/0001-contracts.md` still says `from` and `origin` are mutually exclusive by `@parley_vous_exclusive`. The SDL comment states that the pinned generator cannot encode that second pair.

> Moriarty named the condition that still stands. “A schema-only reader will take the pair,” he said. “That is the claimed intermediate act, not a hidden refusal.”

F-11, LOW. The generated schema and the TypeScript reader admit a descriptor carrying both `from` and `origin`. Contracts and the issue test plan call that pair invalid. The suite records `contract_valid: false`. No reader refuses the pair in this task. The blind pass graded this MODERATE. The agency regraded LOW for this scoped decision: acceptance asks that exclusions be stated, the test-plan edge is met as a contract negative, and spec section 4.4 makes schema admission the T7a reader contract. Writer non-emission is prevalence, not the severity basis.

F-12, LOW. Contracts Table 5 names `inv_derivation` form `<name>/<version>`. The generated schema constrains `inv_derivation` only as a string of `minLength` 1.

F-13, INFORMATIONAL. OG-01, OG-02 and OG-17 hold `records.jsonl` and no `fixture.json`. `bun run conformance` reports those cases absent. The provenance suite runs the records.

## Checks

Passed independently: provenance suite 4 pass, 197 expects; offline `generate:check`; GitHub `generate` job log for this pull request, which ran Docker `generate:check` on merge commit `81b258ee` of `e629191` into then-`main` `b2ec5a11` and printed `ok: true`. Host `bun test` without Wasm variables was 2131 pass, 11 skip, 0 fail. GitHub `checks` job recorded 2133 pass, 11 skip, 0 fail. Listed Actions jobs on this head reported pass, except CodeRabbit skipping.

Not independently run: local Docker generate, because host free space stayed below the 50 GiB floor; Wasm-enabled `bun test` count 2473 pass, 3 skip, 0 fail; the core reader process; the native CLI writer.

A fresh blind code pass was performed. It withheld prior findings, Repair Menus, attack scripts and bot findings.

## Coverage limits

Local Docker generate was not launched. Generate acceptance rests on the inspected GitHub generate-job log plus the offline digest check.

The Wasm-enabled count 2473/3 was not independently reproduced.

The core reader process and the native CLI writer were not executed.

At issue time GitHub recorded `mergeStateStatus` DIRTY, `mergeable` CONFLICTING, and `reviewDecision` CHANGES_REQUESTED. Live `main` was `8cb135f478d43d732103760c77714a400ac5fa15`. Merge-tree against sealed `current_main` `b2ec5a11` remained clean. Merge-tree against live `main` conflicted in `CHANGELOG.md` and `packages/parley-vous/core/identity.json`. Those GitHub states are not a T7a acceptance failure. A human merge cannot proceed until the live conflict and remaining review state are resolved.

This examination used a delta basis from `7f3c054feef7cf8cac1b6919bb2de47ac9f62cc2` to `e62919104c83f00baa8238bac55e3179c31a4f83` and did not re-examine unchanged T7a files as a full second review except as needed.

Path to READY: none. Remaining obligations are the follow-ups and coverage limits above.

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
