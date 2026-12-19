# OG-58: Decision-table corpus for coverage and loss

Hand-written conformance corpus for RFC 0001 task T4b (`flyingrobots/parley-vous#565`), derived directly from Tables 3a-i to 3a-v and the "Fixtures (round 3, R1)" specification of [`docs/rfc/0001-contracts.md`](../../../docs/rfc/0001-contracts.md) before either reader is modified.

No expected value in this directory was computed by a script or copied from a reader's output. Every case records the exact contract table and row that fixes its expected values.

## Mapping to contracts Tables 3a-i to 3a-v

| Path | Contracts reference | Count | Contents |
| --- | --- | --- | --- |
| `tables/producer-combinations.json` | Tables 3a-i, 3a-ii, 3a-iii | 30 cases (`P01`–`P30`) | Full enumeration of `(inventory ∈ {established, unknown}) × has_not_examined × has_not_classified × has_examined_coarser × has_inexact_quantity`, excluding the 2 non-existent combinations where `loss.by` is empty and an inexact quantity is present (documented in `excluded_nonexistent_combinations`). Each case specifies the three producer values: `coverage.inventory`, `coverage.examined`, and `loss.bound`. |
| `tables/policy-table-3a-iv.json` | Table 3a-iv | 6 cases (`POL01`–`POL06`) | One fixture for each of the 6 rows of Table 3a-iv ("Policy and the ledger"), including the explicit two-store noninterference pair for row 4 (`POL04`), where a store with an affected unit and a store without one produce the exact same fixed marker (`kind: unknown, unit: run, quantity: unknown`, no `count`). |
| `tables/drilldown-records.json` | Drill-down paragraph after Table 3a-iv | 5 cases (`DD01`–`DD05`) | One fixture for each drill-down outcome under `coverage.scope: "records"`: `opened`, `over_budget`, `sidecar_unavailable`, `run_not_found`, and `seq_not_found`. Confirms `over_budget` maps to `unavailable` (unit `record`), never `budget`, and that no un-opened id yields `whole` or `none_in_scope`. |
| `tables/consumer-table-3a-v.json` | Table 3a-v | 6 cases (`CON01`–`CON06`) | One fixture for each of the 6 consumer fallback rows (`loss.by[].kind`, `loss.by[].quantity`, `loss.by[].unit`, `coverage.scope`, `coverage.basis`, `window.axis`), stating `expected_producer` and `expected_consumer` separately and preserving Table 1d (the consumer reads less without calling the line invalid or rewriting it). |
| `tables/edges.json` | Table 2 (`LossEntry.count`) | 1 case (`EDGE01`) | Confirms an entry with `count: 0` is invalid (`minimum: 1`) and is never written by a producer. |
| `producer-established-clean/fixture.json` | Table 3a (`P01`) | 1 runnable `read.lens` fixture | Clean readable receipt within budget (`established`, `whole`, `none_in_scope`, `loss.by: []`). |
| `producer-established-coarser/fixture.json` | Table 3a (`P02`) | 1 runnable `read.lens` fixture | Readable receipt with 2 records under `budget.records: 1` (`established`, `whole`, `count_only`, `budget` count 1). |
| `producer-established-not-examined/fixture.json` | Table 3a (`P08`) | 1 runnable `read.lens` fixture | 1 readable receipt + 1 `refuses_open` receipt (`established`, `partial`, `count_only`, `unavailable` unit `receipt` count 1). |
| `producer-established-not-examined-and-coarser/fixture.json` | Table 3a (`P10`) | 1 runnable `read.lens` fixture | 1 readable receipt (2 records) + 1 `refuses_open` receipt under `budget.records: 1` (`established`, `partial`, `count_only`, both `unavailable` and `budget` entries). |

## Runner integration and record

`scripts/conformance.ts` currently executes `kind: "read.lens"` fixtures against both `ts-reader` and `rust-reader`. The four runnable `read.lens` fixtures above exercise `OG-58` directly through `bun run conformance` (both readers fail them before T8a1, reporting `OG-58` as `failing` with `problems: 0` in the `development` phase). The remaining combinations (unknown inventory, unclassified kinds, policy rows, drill-down outcomes, and consumer fallbacks) live in `tables/*.json` ready for T8a1 (`#582`) and T17 (`#593`) when the runner gains decision-table and consumer adapters.

See [`record.md`](record.md) and [`observed-5fb06102.jsonl`](observed-5fb06102.jsonl) for the baseline runner output on `origin/main` commit `5fb06102`.
