# OG-05 · Failure after mutation; abrupt crash (T10b, writer)

Hand-written fixtures for `flyingrobots/parley-vous#571` (RFC 0001 task T10b, gate row F14),
derived from `docs/rfc/0001-contracts.md` (`parley-vous.receipt.outputs`) and RFC 0001 C5.

`scenarios.jsonl` holds the writer's observations:

- **`handled-failure-after-write`**: a run that writes, then takes a handled failure, records the write. The completeness member is left out, because the caller made no claim.
- **`abrupt-crash-emits-no-record`**: a run that writes and then stops with no `end` and no `receipt.outputs` has stated nothing about its outputs. The fixture records that absence. It is not a claim of no writes.

The conformance runner has no writer adapter in the development phase. `cargo test -p parley-vous-core --test write_outputs` runs these scenarios against the core writer. Reader interpretation of an absent record is T12's and is out of this task.

Validated by `cargo test -p parley-vous-core --test write_outputs`.
