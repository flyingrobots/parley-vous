# OG-10 · Forgotten or missing receipt (T11c)

Hand-written fixtures for `flyingrobots/parley-vous#576` (RFC 0001 task T11c, gate row F15),
derived directly from `docs/rfc/0001-contracts.md` (C8, Table 1b, Table 5b, Table 5b-i).

`cases.jsonl` records the expected classification when a referenced receipt is missing from custody:

- A missing receipt with **no** held `observed` retention record giving its `receipt` part as
  `observed_absent` in the named custody resolves as missing/unresolved, never `not_retained`.
- An `intended` retention record with no settlement does not establish `not_retained`.
- An `observed` retention record whose `receipt` part is `observed_present` or `unknown` does not
  establish `not_retained`.
- Only a held `observed` retention record giving the `receipt` part as `observed_absent` in the
  named custody qualifies for `not_retained` (even if sidecars are reported separately).
