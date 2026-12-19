# OG-01 · Identical bytes, different origins (T7a)

Hand-written fixtures for `flyingrobots/parley-vous#572` (RFC 0001 task T7a, gate row F11), derived from RFC 0001 C1 and OG-01, and from `docs/rfc/0001-contracts.md` (`OccurrenceRef`, `InputDescriptor`, Table 5). T12 (`flyingrobots/parley-vous#591`) observes the reader's resolution of `from` by Table 1b in this directory; this task writes the vocabulary the case needs and does not resolve references.

`records.jsonl` holds four groups:

- **`golden`**: two input descriptors that share one `sha256` and name different producers in `from`; a third descriptor with the same digest and no `from` or `origin`, so the origin stays unstated; and a head that carries `inv`, `inv_derivation`, `triggered_by` and `inputs_complete`.
- **`schema_negative`**: `from` or `origin` as `null`; a `from` missing `slot`; an `inputs_complete` value outside the closed set.
- **`contract_negative`**: `from` beside `origin`, and `inv_derivation` with no `inv` beside it. The schema admits both lines. Each carries `contract_valid: false`, and the suite evaluates that expectation. No reader refuses either line in this task.
- **`known_failure`**: `complete` on an input descriptor, which C5 places at the footprint-record level only. Open descriptors still validate an unknown member, so the suite pins that `complete` is not a named descriptor property.

Validated by `bun test scripts/provenance-members.test.ts`.
