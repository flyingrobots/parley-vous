# OG-45 — Framing grammar, Table 7a, byte-level inputs, and schema-catalog independence

Case `OG-45` is owned by RFC 0001 task `T15a` (`flyingrobots/parley-vous#561`), gate row `F5` under [ADR 0010](../../../docs/adr/0010-observer-geometry-compatibility.md). It exercises every row of contracts Table 7a, repeated grammar-read member names on raw text, byte-level JSON inputs (`200`-deep nesting, `1e400`, escaped unpaired surrogate in `run`, raw byte `0xFF`, and escaped `"A"` / `"\u0041"` `run` equality), a valid `end` longer than retention's 8,192-byte tail read, and schema-catalog independence (`M2`).

## Fixture layout

`vectors.json` holds the hand-written expectations for `OG-45`, referencing the raw byte files and corpus entries in [`conformance/identity/`](../../identity/README.md). The file is named `vectors.json` rather than `fixture.json` because `scripts/conformance.ts` discovers `fixture.json` strictly for the `read.lens` adapter until `T17` (`flyingrobots/parley-vous#593`) extends the runner's applicability matrix.

`scripts/identity-vectors.test.ts` cross-checks every expectation in `vectors.json` against `conformance/identity/receipt-vectors.jsonl` and all three independent oracles.
