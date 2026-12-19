# OG-47 · `parley-vous.receipt.outputs` legal and excluded combinations (T10a)

Hand-written fixtures for `flyingrobots/parley-vous#570` (RFC 0001 task T10a, gate row F14),
derived directly from `docs/rfc/0001-contracts.md` (`parley-vous.receipt.outputs`, 1.0.0 draft,
and Table 5a).

`records.jsonl` holds three groups:

- **`golden`** (7 records): every row of Table 5a (`produce`/`modify` with `sha256` with and
  without `bytes`; `produce` with `state: "withheld"` beside `modify` with `state: "unknown"` and
  absent `complete`; `delete` with absent `state` and `state: "unknown"`; an unknown `op`
  validating as reserved-open; and open-world extension fields).
- **`schema_negative`** (8 records): combinations rejected directly by the generated JSON Schema
  `schemas/parley-vous.receipt.outputs.schema.json` (`complete: null`, invalid `complete`/`state`
  enum values, bad `sha256`, negative `bytes`, empty `slot`/`op`, extra `_schema` member).
- **`table5a_negative`** (8 records): combinations admitted by the pinned generator's SDL
  directives alone (`wesley-parley-vous 0.1.0-alpha.3` cannot emit `@parley_vous_exclusive` on an
  enum field or encode Table 5a's conditional/uniqueness rules) but excluded by Table 5a's semantic
  rules (`sha256` beside `state`; `delete` with `sha256`, `bytes`, or `state: "withheld"`;
  `produce`/`modify` with `bytes` and `state`; `produce`/`modify` with neither `sha256` nor
  `state`; duplicate `slot` in one record). These bind T10b (writer) and T12 (reader).

Validated by `bun test scripts/receipt-outputs.test.ts`.
