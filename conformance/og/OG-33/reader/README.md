# OG-33 · Reader portion: completeness claims are testimony, never verified or reuse authority

Hand-written fixtures for `flyingrobots/parley-vous#588` (RFC 0001 task T8c3, gate rows F13 and F14),
authored independently of T10b's writer (`conformance/og/OG-33/`).

`scenarios.jsonl` holds:

- a receipt whose `receipt.outputs` states `complete: "claimed_complete"` beside an `end` with nonzero status: reuse remains unavailable (`end.status_nonzero`);
- a receipt whose `receipt.outputs` states `complete: "claimed_complete"` beside an unverified `end`: reuse remains unavailable (`end.unverified`);
- a receipt whose `receipt.outputs` states `complete: "unknown"` vs one that omits `complete`: both are preserved verbatim without equating absence to `unknown` or promoting either to verified;
- two `receipt.outputs` records in one run where the first states `complete: "claimed_complete"` and the second omits `complete`: the reader keeps the first record's claim at its own scope and does not extend it to the second record's outputs.

Validated by `cargo test -p parley-vous-core --test read_inv_derivation_fold`.
