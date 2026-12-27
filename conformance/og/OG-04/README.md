# OG-04 · An input the writer is told is unbound, or a secret that cannot be committed (T8d)

Hand-written fixtures for `flyingrobots/parley-vous#586` (RFC 0001 task T8d, gate rows F9 and F13),
derived from RFC 0001 C5 and C6 and `docs/rfc/0001-contracts.md` (Table 5 and the
`InputDescriptor` and `parley-vous.receipt.inputs` sections; ADR 0010).

`scenarios.jsonl` holds:

- a run with every input bound: `inv` and `inv_derivation: "core/1"` appear on the bootstrap line,
  the head, and `receipt.inputs`, and the three carriers agree;
- an input the writer is told is unbound: no `inv` and no `inv_derivation` are emitted;
- a secret that cannot be committed: no `inv` and no `inv_derivation` are emitted;
- input-footprint completeness testimony: `claimed_complete`, `known_partial`, `unknown`, and
  absent (omitted, never `null`, treated as `unknown` by readers), stated as `inputs_complete` on
  the head and as `complete` on `receipt.inputs`, never on an input descriptor;
- no default claim: when the caller makes no claim, neither `inputs_complete` nor `complete` is
  emitted (the writer never writes `claimed_complete` on its own account).

Validated by `cargo test -p parley-vous-core --test write_inv_derivation`.
