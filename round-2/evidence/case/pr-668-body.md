## Summary

Closes flyingrobots/parley-vous#572.

The input descriptor, `parley-vous.receipt.inputs`, the bootstrap line, and the receipt head carry the optional provenance and invocation members from the contracts. Writers do not emit them, and readers do not resolve or refuse them, in this pull request.

`from` beside `origin` is invalid under the contract. wesley-parley-vous 0.1.0-alpha.3 refuses a second `@parley_vous_exclusive` on `InputDescriptor`, so the generated schema still admits the pair. The OG-01 and OG-02 fixtures carry `contract_valid: false`, and `scripts/provenance-members.test.ts` evaluates that expectation. `inv_derivation` with no `inv` is the same kind of contract negative.

Head `e6291910` is the green repair of Baker Street review 1. The Wasm pin remains the Linux CI artifact from `7f3c054f`. CI on `e6291910` is not claimed here until the checks finish.

## Test plan

- [x] OG-01, OG-02, and OG-17 fixtures match schema and contract validation (`bun test scripts/provenance-members.test.ts`: 4 pass, 197 expects)
- [x] `from` beside `origin` is `schema_valid: true` and `contract_valid: false`; the suite evaluates that expectation. No reader refuses the pair in this task
- [x] Local `bun test` on the green tree with the pinned Wasm module: 2473 pass, 3 skip, 0 fail
- [x] `bun run typecheck` and `bun run check` passed on the green tree
- [ ] CI on `e6291910`
- [x] Package schema copies synced to generate commit `1a0d9a87`

## Out of scope

Writers do not emit the new members, and readers do not resolve or refuse them, in this pull request.

