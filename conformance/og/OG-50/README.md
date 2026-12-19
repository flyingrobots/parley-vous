# OG-50 · Slot uniqueness (T10b, writer half)

Hand-written fixtures for `flyingrobots/parley-vous#571` (RFC 0001 task T10b), derived from RFC 0001
C1, ruling A3 and `docs/rfc/0001-contracts.md` (a binding).

The writer's half lives in this directory. The reader's half is T12's, under `OG-50/reader/`: a
reference whose `seq` disagrees with the binding record, and a reference to a slot no held record
binds.

`scenarios.jsonl` holds:

- binding one slot twice is refused;
- producing the same bytes again allocates a new slot;
- producing the same path again allocates a new slot.

Validated by `cargo test -p parley-vous-core --test write_outputs`.
