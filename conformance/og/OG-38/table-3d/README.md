# OG-38 · Table 3d noninterference pairs (T8c2)

Hand-written fixture specifications for `flyingrobots/parley-vous#590` (RFC 0001 task T8c2, gate
rows F3 and F2), covering contracts Table 3d rows 1 to 4, 6, and 7.

Each pair runs two histories that differ only in a withheld run (`run-secret`) through the real
reader implementation under the `#[cfg(test)]` withholding policy injected at
`AdmittedSources::for_test_with_withheld_runs`. After normalizing only the read's own `run`, `query`,
`seq`, and `t`, the two lenses must be byte-identical, and every lens must carry the Table 3a-iv
row 4 / Table 3d row 6 marker (`kind: "unknown"`, `unit: "run"`, `quantity: "unknown"`, no count),
so `coverage.examined` is never `whole` and `loss.bound` is never `none_in_scope`.

Row 5 lives in `conformance/og/OG-60/table-3d-row-5/` over OG-60's existing pair of stores.

Validated by `cargo test -p parley-vous-core --lib noninterference_tests` and
`cargo test -p parley-vous-core --test read_noninterference`.
