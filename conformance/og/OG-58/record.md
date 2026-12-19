# OG-58, the decision-table corpus: record of the baseline run

The hand-written OG-58 decision-table corpus (`tables/*.json` and the four runnable `read.lens` fixtures under `conformance/og/OG-58/`) was authored directly from Tables 3a-i to 3a-v and "Fixtures (round 3, R1)" of `docs/rfc/0001-contracts.md` and committed before either reader was run against it (commit `26c1442e`). This record captures the runner's result on `origin/main` before T4a (`#564`) and T8a1 (`#582`).

## The run

- **Reader code:** `origin/main` at `5fb06102` (the branch of `flyingrobots/parley-vous#565` touches no file under `packages/` or `crates/`). Running the conformance runner at the fixture commit (`26c1442e` and subsequent corpus updates) with the same pinned Wasm module and `origin/main` CLI reproduces all 48 committed member verdicts identically.
- **Command:** `PARLEY_VOUS_CLI=<built origin/main parley-vous> bun run conformance` (with `packages/parley-vous/core/parley-vous.wasm` at `origin/main`'s pinned SHA-256 `80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4`).
- **TypeScript reader:** `queryReceipts` in `packages/parley-vous/src/read/index.ts`, in process.
- **Rust reader:** `parley-vous query` built from `crates/parley-vous`.
- **Raw output:** [`observed-5fb06102.jsonl`](observed-5fb06102.jsonl) holds all 67 runner lines emitted for `OG-58` (8 `observed` lenses: 4 runnable `read.lens` fixtures × 2 readers).
- **Runner summary:** `phase: "development"`, `cases: 64`, `units: 78`, `absent: 76`, `failing: 2` (`OG-06` and `OG-58`), `passing: 0`, `problems: 0`, `passed: true`.

## Member by member across the four runnable `read.lens` fixtures

| Fixture (`tables/producer-combinations.json` id) | `coverage.*` (`scope`, `basis`, `inventory`, `examined`) | `loss.by` | `loss.bound` (expected vs observed) | Both readers |
| --- | --- | --- | --- | --- |
| `producer-established-clean` (`P01`) | absent (expected `window`, `listing`, `established`, `whole`) | absent (expected `[]`) | expected `none_in_scope`, observed `none` | failing |
| `producer-established-coarser` (`P02`) | absent (expected `window`, `listing`, `established`, `whole`) | absent (expected `budget` count 1) | expected `count_only`, observed `count-only` | failing |
| `producer-established-not-examined` (`P08`) | absent (expected `window`, `listing`, `established`, `partial`) | absent (expected `unavailable` unit `receipt` count 1) | expected `count_only`, observed `count-only` | failing |
| `producer-established-not-examined-and-coarser` (`P10`) | absent (expected `window`, `listing`, `established`, `partial`) | absent (expected `unavailable` + `budget`) | expected `count_only`, observed `count-only` | failing |

All four runnable fixtures fail in both `ts-reader` and `rust-reader`, and `OG-58` is computed as `failing` with zero `index.problem` lines. Making both readers conform to this corpus is the scope of T8a1 (`flyingrobots/parley-vous#582`) after T4a (`flyingrobots/parley-vous#564`).
