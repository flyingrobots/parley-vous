> Watson set the topic page beside the changelog. *The changelog spoke of a writer that now records its outputs. The older page still waited for that writer, as though the work had not arrived.*

## F-1 — LOW — FOLLOW_UP

`docs/topics/parley-emit/README.md` still says no writer emits `parley-vous.receipt.outputs` and that the contract is pinned ahead of writer emission (T10b). At head `4e052da48823a0f065128d86e7e18b8da7635638` the core writer emits that record. CHANGELOG Unreleased, core rustdoc, and ARCHITECTURE Table 6 already describe the emission, the slots, and that packages do not call it yet. A reader of the topic page could think T10b is still unimplemented. That is a bounded documentation lag, not a missing emitter.

Proposed follow-up: update that paragraph so it names the core writer, keeps package emission as later work, and keeps the 2026-12-10 completeness rule.

## Checks

Passed locally at the examined head, after packing the CI Wasm module: `bun test` (2469 pass, 3 skip, 0 fail), `bun run check`, `bun run typecheck`, `cargo test -p parley-vous-core --test write_outputs` (8 pass). `bun run conformance` exited 0 and still reports OG-05, OG-18, OG-33 and OG-50 absent, as the author disclosed. Cargo fmt, clippy, workspace test, rustdoc, and wasm32 builds passed earlier in this case. CI on the examined head is green (reported). Local `wasm-tools` and Python wasmtime suites were not run.

No required repair. Merge remains with the reviewer or code owner.

## Withheld from the public evidence

Source-tree copies, CI Wasm and native binaries, and cargo `target/` directories are omitted from the evidence branch. Binary SHA-256 values are filed. GitHub API JSON and one `bun test` transcript were filed with scanner-safe rewrites of public user URLs and a fixture home path; the unsanitized copies remain in the private case store. Fresh blind code pass was not performed.
