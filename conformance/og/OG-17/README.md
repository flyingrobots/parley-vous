# OG-17 · Occurrence reference before the producer's `end` (T7a)

Hand-written fixtures for `flyingrobots/parley-vous#572` (RFC 0001 task T7a, gate row F11), derived from RFC 0001 C1, C7 and OG-17, ruling A3, and `docs/rfc/0001-contracts.md` (`OccurrenceRef`). A consumer that reads an output before the producer has written the binding record cannot know that record's `seq`, so `seq` on `from` is optional.

`records.jsonl` holds:

- **`golden`**: `from` with `run` and `slot` and no `seq`; the same reference with a corroborating `seq`; a producer `receipt.outputs` line and a consumer head that names the slot while the producer receipt has no `end`.
- **`schema_negative`**: `from` missing `run` or `slot`; `seq` below 1; empty `run` or `slot`.

Validated by `bun test scripts/provenance-members.test.ts`. Later resolution of the unresolved reference is T12's.
