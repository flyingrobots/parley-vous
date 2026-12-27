# OG-30 · Occurrence cycles vs. streaming run-level cycles (T12)

Hand-written fixtures for `flyingrobots/parley-vous#591` (RFC 0001 task T12, gate rows F7 and F11),
derived from RFC 0001 C1 and C7, and `docs/rfc/0001-contracts.md` (Table 1b).

`scenarios.jsonl` holds:

- **`occurrence_self_cycle`**: a run whose `receipt.head` (`seq: 1`) reads `from` naming its own slot
  `s1` bound at `seq: 2`. Event-level cycle `(r1, 1) -> (r1, 2) -> (r1, 1)`: not admitted, `from`
  resolves `invalid`.
- **`occurrence_mutual_cycle`**: two runs where `r1` head (`seq: 1`) reads `(r2, s2)` (bound at
  `r2, seq: 2`) and binds `s1` at `seq: 2`, while `r2` head (`seq: 1`) reads `(r1, s1)` (bound at
  `r1, seq: 2`). Event-level cycle: not admitted, both `from` references resolve `invalid`.
- **`streaming_run_cycle`**: two runs that stream to each other without an occurrence cycle: `r1`
  emits `s1` at `seq: 2`, `r2` head (`seq: 1`) reads `(r1, s1)` and emits `s2` at `seq: 2`, and `r1`
  later (`receipt.inputs` at `seq: 3`) reads `(r2, s2)` and emits `s3` at `seq: 4`. Run-level graph
  cycles (`r1 <-> r2`), event-level graph is a DAG: admitted, both `from` references resolve
  `matched`.

Validated by `cargo test -p parley-vous-core --test read_provenance`.
