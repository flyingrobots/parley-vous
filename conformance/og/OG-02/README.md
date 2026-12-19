# OG-02 · Missing producer or declared external root (T7a)

Hand-written fixtures for `flyingrobots/parley-vous#572` (RFC 0001 task T7a, gate row F11), derived from RFC 0001 C1, C4, C7 and OG-02, and from `docs/rfc/0001-contracts.md` (`InputDescriptor` `from` and `origin`). T12 (`flyingrobots/parley-vous#591`) observes the reader's distinction of unresolved versus external by Table 1b; this task writes the vocabulary.

`records.jsonl` holds:

- **`golden`**: a `from` that names a producer the schema does not require to be held; `origin: "external"`; an `origin` value the schema does not list, which validates because `origin` is reserved-open and not a `const`.
- **`schema_negative`**: empty `origin`; `origin` as `null`.
- **`contract_negative`**: `from` beside `origin: "external"`. The schema admits the pair. The fixture carries `contract_valid: false`, and the suite evaluates that expectation. No reader refuses the pair in this task.

Validated by `bun test scripts/provenance-members.test.ts`.
