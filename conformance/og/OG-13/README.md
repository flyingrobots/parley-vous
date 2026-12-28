# OG-13 · Missing or conflicting derivation fails closed in fold and reuse ruling

Hand-written fixtures for `flyingrobots/parley-vous#588` (RFC 0001 task T8c3, gate row F13),
derived from RFC 0001 C6 and `docs/rfc/0001-contracts.md` (the paragraphs after Table 5).

`scenarios.jsonl` holds:

- two runs sharing `inv` where `inv_derivation` is omitted (pre-T8d carrier): `inv` is not established, the runs do not fold, and the reuse ruling reports `inv.unestablished`;
- two runs sharing `inv` and `inv_derivation` where one run's `receipt.head` and `receipt.inputs` disagree on `inv_derivation`: `inv` is not established, the runs do not fold, and the reuse ruling reports `inv.conflict`;
- two runs sharing `inv` and `inv_derivation` where one run's `receipt.head` and `receipt.inputs` disagree on `inv`: `inv` is not established, the runs do not fold, and the reuse ruling reports `inv.conflict`;
- a run whose bootstrap line carries `inv_derivation` without `inv`: `inv` is not established, the run does not fold, and the reuse ruling reports `inv.unestablished`.

Validated by `cargo test -p parley-vous-core --test read_inv_derivation_fold`.
