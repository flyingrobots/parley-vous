# OG-56 (portion: `history-segment half`) · History-segment retention and cross-custody invariants (T11e)

Hand-written fixtures for the history-segment half of OG-56 owned by
`flyingrobots/parley-vous#578` (RFC 0001 task T11e, gate row F15), derived directly from
`docs/rfc/0001-contracts.md` (Tables 5b, 5b-i, 5c, 5d, 5e; invariants 2, 7, and 10).

- `cases.jsonl`: golden history-segment pass (`custody: "history"`, `kind: "segment"`) and
  every interruption point of the history pass (stops before anchor complete, after anchor before
  intended, after intended before transition, after transition before look, after look before
  observed, after observed before anchor removal, and failed anchor removal at step 6).
- `cross-custody.jsonl`: the two situations of invariant 7 and the two cross-custody obstructions
  of invariant 2, plus the invariant-10 access bound (no receipt opened unless named by a present
  anchor, no history scan).
