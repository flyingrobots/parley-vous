# OG-28 · Unsupported extension, unknown closed value, and invocation-pair validity (T18)

Hand-written fixtures for `flyingrobots/parley-vous#587` (RFC 0001 task T18, gate row F16),
derived from `docs/rfc/0001-contracts.md` Table 1a (extension table), Table 5 (`inv_derivation`
pair rule), `spec/parley-vous-v0.3.md` §4.5 (Table 4.5), and ADR 0010.

`scenarios.jsonl` holds:

- **Table 1a (5 rows)**:
  - `t1a-unknown-member`: known `(id, version)` with a member the schema does not define → `validated`
  - `t1a-reserved-open-unknown-value`: known pair with an unknown value in a reserved-open member (`InputDescriptor.origin`) → `validated`
  - `t1a-closed-set-unknown-value`: known pair with a value outside a closed set (`inputs_complete`) → `invalid`
  - `t1a-unknown-protocol-version`: protocol id at a version the reader has no schema for → `partial`
  - `t1a-tool-owned-id`: tool-owned id → `unvalidated` (`tool_owned`)
- **Invocation pair negative fixtures (5 carriers × 2 directions = 10 cases)**:
  - `inv-pair-neg-bootstrap-inv-only` / `inv-pair-neg-bootstrap-derivation-only` (reader check)
  - `inv-pair-neg-head-inv-only` / `inv-pair-neg-head-derivation-only` (reader check)
  - `inv-pair-neg-inputs-inv-only` / `inv-pair-neg-inputs-derivation-only` (reader check)
  - `inv-pair-neg-cache-hit-inv-only` / `inv-pair-neg-cache-hit-derivation-only` (schema refusal; no second reader check)
  - `inv-pair-neg-lens-run-inv-only` / `inv-pair-neg-lens-run-derivation-only` (reader check)
- **Invocation pair positive fixtures**: both present or both absent on each carrier → `validated`.

Validated by `cargo test -p parley-vous-core --test read_extension_table`.
