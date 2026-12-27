# OG-31 · Same evidence basis under a changed plan (T8a2)

Hand-written fixtures for `flyingrobots/parley-vous#583` (RFC 0001 task T8a2, gate row F2),
derived from `docs/rfc/0001-contracts.md` Table 2, Table 8, Table 9, and ADR 0010.

The canonical manifest binds what was held, not what was asked. Two reads over the same fixed
store under different plans (`budget.records: 100` vs `budget.records: 1`) carry the exact same
`evidence.identity: "identified"` and `evidence.id.hex`, while their plans differ — so equal
`evidence.id` alone never claims the same reproducible observation.

`scenarios.jsonl` records both reads against the independently computed Python oracle digest
(`98497ab56230dd38f0fda36f20dfc253e0725e4bd2f71dfbf7e54f7306014837`).

Validated by `cargo test -p parley-vous-core --test read_evidence_manifest`.
