# OG-33 · Producer asserts complete footprint, no verifier (T10b, writer portion)

Hand-written fixtures for `flyingrobots/parley-vous#571` (RFC 0001 task T10b, gate rows F13 and F14),
derived from RFC 0001 C5 and `docs/rfc/0001-contracts.md` (`parley-vous.receipt.outputs`; ruled
2026-12-10).

The writer's portion lives in this directory. The reader's portion is T8c3's, under
`OG-33/reader/`, over receipts authored independently of this writer. This task does not wait for
it.

`scenarios.jsonl` holds:

- the four caller statements: `claimed_complete`, `known_partial`, `unknown`, and no claim (member omitted, never `null`);
- an explicit `unknown` beside an absent member, which are distinct;
- a handled failure that records a known output with no `complete`;
- two records in one run: the first carries `claimed_complete`, the second carries no `complete`. The later record neither withdraws nor extends the earlier claim;
- the writer does not treat `claimed_complete` as verified or as a footprint authority: it writes the caller's testimony and adds no verification member.

Validated by `cargo test -p parley-vous-core --test write_outputs`.
