# OG-62 · Per-part lookup (T11c)

Hand-written fixtures for `flyingrobots/parley-vous#576` (RFC 0001 task T11c, gate row F15),
derived directly from `docs/rfc/0001-contracts.md` Table 5b and Table 5b-i.

`cases.jsonl` covers each lookup rule using a single directory listing per look:

- Receipt gone, sidecars directory still present -> `receipt: observed_absent`,
  `sidecars: observed_present`, derived subject outcome `observed_present`.
- Segment under quarantine name `.history-<token>-<segment>.held` -> `segment: observed_present`.
- Receipt under own name or quarantine name whose bytes differ from the recorded commitment ->
  `receipt: unknown` (one differing copy decides, whatever other copies are).
- Recorded commitment with unknown `alg` or `over` -> `unknown` whether or not anything is found.
- Directory listing failure or read failure -> `unknown`.
- All parts absent -> subject outcome `observed_absent`.
