# OG-60 · Table 3d row 5 withholding expectation (T8c2)

Withholding-policy expectation for `flyingrobots/parley-vous#590` (RFC 0001 task T8c2) over the
pair of stores owned by T8a2 in `../stores/`:

- `../stores/buildable/run-a.jsonl`
- `../stores/unbuildable/run-a.jsonl`

Under a policy that withholds any run's entry (contracts Table 3d row 5, Table 2), both stores
must produce `evidence.identity: "withheld"` with no `id`, whether or not a canonical manifest
could be built.

No store is duplicated here. Validated by
`cargo test -p parley-vous-core --lib noninterference_tests::table_3d_row_5_og60_both_stores_withheld`.
