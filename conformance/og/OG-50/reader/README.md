# OG-50 · Slot uniqueness (T12, reader's half)

Hand-written fixtures for `flyingrobots/parley-vous#591` (RFC 0001 task T12, gate row F11),
derived from RFC 0001 C1, ruling A3 and `docs/rfc/0001-contracts.md` (a binding, Table 1b).

`scenarios.jsonl` holds the reader's half:

- **`seq_mismatch`**: a `from` reference whose `seq` disagrees with the `receipt.outputs` record
  that binds its slot resolves `invalid`.
- **`unbound_slot`**: a `from` reference naming a slot no held record binds resolves `unresolved`.
- **`restatement`**: a later `receipt.outputs` record restating the exact same JSON entry is a
  restatement, not a second binding, and resolves `matched`.
- **`conflicting_bindings`**: two held `receipt.outputs` records binding the same slot with
  different JSON entries resolve `conflicting`.

Validated by `cargo test -p parley-vous-core --test read_provenance`.
