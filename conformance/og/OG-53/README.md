# OG-53 · Stop points and no-intent state (T11c)

Hand-written fixtures for `flyingrobots/parley-vous#576` (RFC 0001 task T11c, gate row F15),
derived directly from `docs/rfc/0001-contracts.md` (A2 six steps, Table 5c, Table 5e, invariant 1).

- `cases.jsonl`: each stop point of Table 5c plus a custody state with no `intended` record.
- `second-pass.jsonl`: a second pass by one run over one custody using a distinct `pass` token
  (Table 5e), and refusal of reusing an existing `pass` token within the same run.
