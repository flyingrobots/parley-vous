# OG-59 · Table 1d observation (T18 portion)

Hand-written observation fixtures for `flyingrobots/parley-vous#587` (RFC 0001 task T18, portion
`Table 1d observation` in T8c1's `OG-59` directory), derived from `docs/rfc/0001-contracts.md`
Table 1d ("Known, not interpreted, and absent").

Both the Rust core reader and the TypeScript reader (which delegates default validation to the
core) keep the three positions apart without rewriting a source value to `unknown` or a fallback:

- **Known value** (`origin: "external"`): validated, value preserved unchanged.
- **Unknown reserved-open value** (`origin: "future_source"`): validated, value carried unchanged
  in the loaded record value (not rewritten to `unknown` or omitted).
- **Absent** (no `origin` member): validated, member stays absent (never fabricated as `unknown`).

Validated by `cargo test -p parley-vous-core --test read_extension_table`.
