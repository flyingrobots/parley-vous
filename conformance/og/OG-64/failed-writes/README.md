# OG-64 (portion: `failed-writes`) · Write-failure handling (T11c)

Hand-written fixtures for the write-failure portion of OG-64 owned by `flyingrobots/parley-vous#576`
(RFC 0001 task T11c, gate row F15), derived from `docs/rfc/0001-contracts.md` Table 5c and the
paragraph beside it.

`cases.jsonl` covers:

- Failed, partial, or uncertain anchor write at step 1 -> stops before steps 2 and 3, no change,
  exit status `4`.
- Failed, partial, or uncertain `intended` append at step 2 with no complete line -> stops before
  step 3, anchor left in place, no change, exit status `4`.
- Uncertain `intended` append at step 2 where a complete framed line landed -> line counts per
  Table 5c.
- Failed or uncertain `observed` append at step 5 -> anchor left in place, exit status `4`;
  settlement depends on whether a complete `observed` line is held.
- Anchor removal failure at step 6 -> anchor left in place and reported via `lock_left`.
