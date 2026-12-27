# OG-60 · `evidence.identity` in its two modes (T8a2)

Hand-written fixtures for `flyingrobots/parley-vous#583` (RFC 0001 task T8a2, gate rows F2 and F3),
derived from `docs/rfc/0001-contracts.md` Table 2, Table 8, Table 9, and the canonical manifest
membership paragraph (ruled 2026-12-09).

This directory provides the pair of stores built once:

- `stores/buildable/run-a.jsonl`: a complete, framed receipt (`receipt-bytes/1`
  `09cc1e5fbf2e171b7ebc1de8eb76437b6e956c7d492f39ac8167d2c6fe83e360`). Its canonical manifest
  builds cleanly with `evidence-set/1` digest
  `98497ab56230dd38f0fda36f20dfc253e0725e4bd2f71dfbf7e54f7306014837` (computed independently by
  Python `hashlib`).
- `stores/unbuildable/run-a.jsonl`: a complete, framed receipt (`receipt-bytes/1`
  `cf433562f6ade22097c911acd7b48051cab0e6e6e86d463da7234781f1ff7a7d`) carrying a `sidecar` record
  with no `path` member. No coordinate can enter the manifest, so no manifest is built: under a
  disclosing policy `evidence.identity` is `unidentified` with no `id`, while the receipt keeps
  its own `receipt-bytes/1` identity.

T8a2 owns the two stores and the expectations under a disclosing policy. T8c2
(`flyingrobots/parley-vous#590`) owns the withholding expectation in `table-3d-row-5/`.

Validated by `cargo test -p parley-vous-core --test read_evidence_manifest`.
