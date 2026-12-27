# OG-55 · `triggered_by` transport and agreement across bootstrap and head (T7b)

Hand-written fixtures for `flyingrobots/parley-vous#573` (RFC 0001 task T7b, gate row F11),
derived from RFC 0001 C7 and `docs/rfc/0001-contracts.md` (Tables 1c and 5, ruling A1; ADR 0010).

`scenarios.jsonl` holds:

- a child run started for an explicit initiating request: the exact same `triggered_by` appears on
  the bootstrap line (`run`, stdout) and the receipt head (`receipt.head`, receipt);
- a three-level process tree (parent → child → grandchild) where the child does not name a new
  request for the grandchild: `PARLEY_VOUS_TRIGGERED_BY` is cleared for the grandchild, and the
  grandchild omits `triggered_by` on both carriers;
- a three-level process tree where the child names a different request for the grandchild:
  `PARLEY_VOUS_TRIGGERED_BY` is replaced with the grandchild's own request, never the parent's;
- a stale `PARLEY_VOUS_TRIGGERED_BY` already present in the environment when a supervisor starts a
  run without naming an initiating request: cleared in the child's environment and omitted from both
  carriers;
- two runs that differ only in `triggered_by`: both carry the same `inv` and `inv_derivation`
  (`triggered_by` sits outside `inv`);
- a `triggered_by` whose `run` carries a declared secret: refused before emission on environment
  encoding, bootstrap, and head;
- a bootstrap line and head that disagree on `triggered_by` (or only one carries it): refused by
  the writer so two carriers never disagree.

The reader's resolution of `triggered_by` by contracts Table 1c is observed by T12
(`flyingrobots/parley-vous#591`).

Validated by `cargo test -p parley-vous-core --test write_triggered_by`.
