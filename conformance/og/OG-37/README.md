# OG-37 · Equal `inv` under different derivations do not fold

Hand-written fixtures for `flyingrobots/parley-vous#588` (RFC 0001 task T8c3, gate row F13),
derived from RFC 0001 C6 and `docs/rfc/0001-contracts.md` (the paragraphs after Table 5).

`scenarios.jsonl` holds:

- two runs with equal `inv`, equal testimony, and different `inv_derivation` values (`core/1` vs `ts/1`): they do not fold;
- two runs with equal `inv`, equal testimony, and equal `inv_derivation` values (`core/1` vs `core/1`): they fold into one representative;
- two runs with equal `(inv_derivation, inv)` and equal testimony that differ only in `triggered_by`: they fold into one representative.

Validated by `cargo test -p parley-vous-core --test read_inv_derivation_fold`.
