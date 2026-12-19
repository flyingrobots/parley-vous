# OG-18 · Multiple output slots (T10b, writer)

Hand-written fixtures for `flyingrobots/parley-vous#571` (RFC 0001 task T10b, gate rows F11 and F14),
derived from RFC 0001 C1 and C5, ruling A3, and `docs/rfc/0001-contracts.md`
(`parley-vous.receipt.outputs`, Table 1b).

`scenarios.jsonl` holds the writer's portion: one run records two output occurrences under two
slots. The writer does not fold them by digest or by path. A mismatch and an ambiguous reference
are T12's observations in this directory and are out of this task.

Validated by `cargo test -p parley-vous-core --test write_outputs`.
