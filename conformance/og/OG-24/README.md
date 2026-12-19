# OG-24 — Original receipt identity, incomplete artifacts, and copies

Case `OG-24` is owned by RFC 0001 task `T15a` (`flyingrobots/parley-vous#561`), gate rows `F2` and `F5` under [ADR 0010](../../../docs/adr/0010-observer-geometry-compatibility.md). It exercises domain separation across raw SHA-256, `receipt-bytes/1`, and `artifact-bytes/1`, exact byte hashing without line-ending normalisation, rejection of trailing records after `end`, incomplete receipts, and projected copies.

## Fixture layout

`vectors.json` holds the hand-written expectations for `OG-24`, referencing the raw byte files and corpus entries in [`conformance/identity/`](../../identity/README.md). The file is named `vectors.json` rather than `fixture.json` because `scripts/conformance.ts` discovers `fixture.json` strictly for the `read.lens` adapter until `T17` (`flyingrobots/parley-vous#593`) extends the runner's applicability matrix.

`scripts/identity-vectors.test.ts` cross-checks every expectation in `vectors.json` against `conformance/identity/receipt-vectors.jsonl`, `conformance/identity/manifest-vectors.jsonl`, and all three independent oracles.
