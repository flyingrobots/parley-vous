# OG-14 — Tampered receipt, terminal record, or required sidecar

Case `OG-14` is owned by RFC 0001 task `T15a` (`flyingrobots/parley-vous#561`), gate row `F5` under [ADR 0010](../../../docs/adr/0010-observer-geometry-compatibility.md). It exercises tampering with an interior step, the terminal `end` record, and a required sidecar against expected `receipt-bytes/1` commitments and manifest defect rules.

## Fixture layout

`vectors.json` holds the hand-written expectations for `OG-14`, referencing the raw byte files and corpus entries in [`conformance/identity/`](../../identity/README.md). The file is named `vectors.json` rather than `fixture.json` because `scripts/conformance.ts` discovers `fixture.json` strictly for the `read.lens` adapter until `T17` (`flyingrobots/parley-vous#593`) extends the runner's applicability matrix.

`scripts/identity-vectors.test.ts` cross-checks every expectation in `vectors.json` against `conformance/identity/receipt-vectors.jsonl`, `conformance/identity/manifest-vectors.jsonl`, and all three independent oracles.
