# Moriarty testimony

Role: Moriarty. Manner: plain.
Execution basis: probes ran locally against the sealed worktree. The worktree was not edited. Scratch writes stayed under the case directory except ignored `target/` from `cargo test`. No network except Docker for `generate:check`. Isolation is a fair local process, not a sandbox.

I did not read sibling testimony.

## Attempts

### M-A-1 Schema admits legal Table 5a rows and rejects `complete: null`
Hypothesis: the generated schema admits the legal rows and refuses null `complete`.
Contract: issue 570; contracts ReceiptOutputs.
Method: Ajv 2020 strict compile of the committed schema; constructed records.
Oracle: expected schema validity from issue 570 and Table 5a legal rows.
Outcome: NOT_REPRODUCED as a defect. Legal rows validated; `complete: null` failed enum.
Artifacts: `evidence/moriarty/schema-probe.ts`, `schema-probe.stdout`.
Limits: constructed records, not a receipt file.

### M-A-2 Schema and checkRecord admit Table 5a exclusions
Hypothesis: records the contracts call invalid still pass schema validation.
Contract: Table 5a "every other combination is invalid".
Method: Ajv and `checkRecord` on `sha256` beside `state`, delete with digest, duplicate slot, withheld with bytes.
Oracle: contracts Table 5a.
Outcome: CONFIRMED_FINDING that schema and `checkRecord` admit those records. The OG-47 test expects that schema admission and rejects them only in the test-local Table 5a function.
Finding: M-F-1.
Limits: this is the disclosed generator gap. Issue 570 allows fixture enforcement.

### M-A-3 Reserved-open `op`
Hypothesis: `op` is a closed enum.
Method: schema property inspection and a `chmod` record.
Outcome: NOT_REPRODUCED. `op` is a minLength string; `chmod` validates.

### M-A-4 Path and bytes bounds
Hypothesis: empty `path` or oversized `bytes` validate.
Outcome: NOT_REPRODUCED. Both rejected.

### M-A-5 generate:check byte identity
Hypothesis: committed generated files differ from the SDL regeneration.
Method: `bun run generate:check`.
Outcome: NOT_REPRODUCED. Exit 0, `ok: true`, `problems: []`. `parley-vous.receipt.outputs 1.0.0: New`.

### M-A-6 OG-47 corpus runner
Hypothesis: the conformance runner executes the OG-47 records.
Method: `bun run conformance`.
Outcome: INCONCLUSIVE as a product defect. OG-47 state is `absent` because no `fixture.json` exists. The records are exercised by `scripts/receipt-outputs.test.ts`. RFC OG-47 resolution is T12 and out of this issue's scope.
Finding: none required for T10a schema evidence. Coverage limit remains.

### M-A-7 Named gates
Hypothesis: `bun test`, `bun run check`, or `bun run typecheck` fail on this head.
Outcome: NOT_REPRODUCED. All three exited 0.

## Findings

### M-F-1
Status: CONFIRMED. Basis: EXECUTED, SOURCE.
Mechanism: generated schema and shipped `checkRecord` do not encode Table 5a exclusivity, delete exclusions, withheld/unknown byte exclusion, produce/modify digest-or-state requirement, or slot uniqueness.
Impact: a validator that uses only the schema → accepts a Table 5a-invalid record → a later consumer can treat an illegal entry as schema-valid.
Severity: MODERATE as a remaining contract gap; not HIGH for this merge because issue 570 requires fixtures where the generator cannot state the rule, the fixtures exist, T10b/T12 are later, and nothing in this change emits the record.
Disposition: FOLLOW_UP.

## Untried vectors

Writer emission, reader resolution of `from`, completeness across successive records, and full WASM boundary suites were not attacked. Those are outside T10a or outside local `bun test` without WASM env.

## Coverage matrix

| Row | Status | Notes |
| --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | schema change |
| Saved positive evidence | INAPPLICABLE | no saved receipt evidence path changed except schema registry |
| Identity, switch, or readiness | EXERCISED | shipped schema set, pins, identity digest |
| CLI and recovery commands | INAPPLICABLE | no CLI command change |
| Repository conventions | EXERCISED | gates, generate:check, fixture-first commit order |
