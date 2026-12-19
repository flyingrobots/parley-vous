> Watson set the topic page beside the changelog. *The changelog still spoke of a writer that records its outputs. The older page still waited for that writer, as though the work had not arrived.*

## F-1 — LOW — FOLLOW_UP

`docs/topics/parley-emit/README.md` still says no writer emits `parley-vous.receipt.outputs` and that the contract is pinned ahead of writer emission (T10b). At head `5c5d9b10c9a85e0046e33c4b07905bc0155989da` the core writer emits that record. This finding remains from review 1. CHANGELOG Unreleased, core rustdoc, and ARCHITECTURE Table 6 already describe the emission. A reader of the topic page could think T10b is still unimplemented. That is a bounded documentation lag, not a missing emitter.

Proposed follow-up: update that paragraph so it names the core writer, keeps package emission as later work, and keeps the 2026-12-10 completeness rule.

> Watson read the pull-request body after the merge. *The papers still named the earlier head, though the branch had moved.*

## F-2 — LOW — FOLLOW_UP

The pull-request body still names `4e052da48823a0f065128d86e7e18b8da7635638` as “this head”. The examined head is `5c5d9b10c9a85e0046e33c4b07905bc0155989da`, the merge of `main` `b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb`. GitHub’s head field and later comments name the new commit. A reader of the body alone could re-run the quoted fixture commands against a SHA that is no longer head.

Proposed follow-up: update the body to name the current head and the merge, and say which SHA the quoted runs used.

## Checks

Passed locally at the examined head, in a scratch archive: `cargo test -p parley-vous-core --test write_outputs --locked --offline` (8 pass); `cargo test -p parley-vous-core --test wrapper_recorder --locked --offline` (12 pass). Writer sources, fixtures, and `packages/parley-vous/core/identity.json` are unchanged since `4e052da4`. CHANGELOG Unreleased keeps both the wrapper-to-recorder entry and the run-unique output-slot entry. CI on the examined head is green (reported). Local `bun test`, `bun run check`, `bun run typecheck`, Wasm rebuilds, and Docker were not run in this round.

No required repair. Merge remains with the reviewer or code owner.

## Earlier repairs

Review 1’s F-1 remains open and unrepaired. No earlier required repair existed.

## Withheld from the public evidence

Source-tree copies and cargo `target/` directories are omitted. Fresh blind code pass was not performed. Local Bun and Wasm suites were not re-run.
