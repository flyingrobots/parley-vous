# OG-64 · `parley-vous.receipt.retention` draft schema and Table 5d (T11a)

Hand-written fixtures for `flyingrobots/parley-vous#574` (RFC 0001 task T11a, gate row F15),
derived directly from `docs/rfc/0001-contracts.md` (`parley-vous.receipt.retention`, 1.0.0 draft,
Table 5b, Table 5c, and Table 5d).

`records.jsonl` holds three groups:

- **`golden`** (7 records): one valid line for each record Table 5d defines (`intended` naming
  receipts, `intended` naming a segment, `intended` counts-only, `observed` settling a naming
  receipt intent, `observed` settling a naming segment intent, `observed` settling a counts-only
  intent), plus an `intended` record carrying a `persisted` value no reader knows
  (`"future_sync_level"`, reserved-open, OG-64: stays valid and is read as `unknown`).
- **`schema_negative`** (11 records): combinations rejected directly by the generated JSON Schema
  `schemas/parley-vous.receipt.retention.schema.json` (invalid `phase`/`outcome` enums,
  out-of-range counts, empty lists/strings, `RetentionPolicy` missing `parameters`, malformed
  `Commitment.hex`).
- **`table5d_negative`** (41 records): every forbidden member in Table 5d for each of the four
  record forms (`intended` naming, `intended` counts-only, `observed` naming, `observed`
  counts-only), missing required members (`persisted`, `pass`, `policy`, `custody`, `of`,
  `outcomes`, outcome counts), duplicate `slot` in `subjects`, `RetentionSubject` missing
  required fields for its `kind` (reader checks until a lowering avoids `allOf`), and
  `custody`/subject `kind` disagreement (`history` holding `receipt`, `repository-receipts`
  holding `segment`).

The other two portions of OG-64 are owned by T11c (`conformance/og/OG-64/failed-writes`,
flyingrobots/parley-vous#576) and T16 (`conformance/og/OG-64/shipped-wording`,
flyingrobots/parley-vous#595).

Validated by `bun test scripts/receipt-retention.test.ts`.
