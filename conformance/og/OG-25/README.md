# OG-25 — Canonical manifest encoding, membership, and sidecar rules

Case `OG-25` is owned by RFC 0001 task `T15a` (`flyingrobots/parley-vous#561`), gate row `F2` under [ADR 0010](../../../docs/adr/0010-observer-geometry-compatibility.md). It exercises canonical JSON subset encoding, UTF-8 byte sorting (including astral Unicode `U+FF5E` versus `U+10000`), control-character and quote escaping, unpaired surrogates, `established` versus `unknown` inventory, source-keyed membership, duplicate and conflicting entries, unopened inventory units, non-UTF-8 unit names, and failed or unusable sidecar records.

## Fixture layout

`vectors.json` holds the hand-written expectations for `OG-25`, referencing the corpus entries in [`conformance/identity/manifest-vectors.jsonl`](../../identity/manifest-vectors.jsonl). The file is named `vectors.json` rather than `fixture.json` because `scripts/conformance.ts` discovers `fixture.json` strictly for the `read.lens` adapter until `T17` (`flyingrobots/parley-vous#593`) extends the runner's applicability matrix.

`scripts/identity-vectors.test.ts` cross-checks every expectation in `vectors.json` against `conformance/identity/manifest-vectors.jsonl`, `conformance/identity/receipt-vectors.jsonl`, and all three independent oracles.
