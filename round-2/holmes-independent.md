# Holmes — verification

Role: Holmes. Sequential labeled pass after Watson's first deposition. Prior exposure: Round 1 findings, the repair comment, and Watson's first deposition. Blindness is not claimed.

## Reading and execution basis

Read the sealed worktree at `a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad`, issue 217, the README delta from `928430e2`, spec sections 2.2, 3.2 and 5, `scripts/pack-core.ts`, `packages/parley-vous/core/identity.json`, and the executed exhibits under `evidence/`. Execution was performed in an isolated clone, not in the subject worktree.

## Claims

H-C-1. The pull request head is `a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad`. SUPPORTED. EXECUTED/SOURCE. `git rev-parse HEAD` on the worktree and on the clone.

H-C-2. `928430e2bf1490a1b3cc74cebe9efb98ea5c4c02` is an ancestor of the sealed head, and the only delta commit is the README rewrite. SUPPORTED. SOURCE. `git merge-base --is-ancestor` and `git diff --stat`.

H-C-3. A consumer who follows the rewritten README, substituting the pin-matching module for the `WASM` placeholder, can pack, install, build, run, and doctor the tool. SUPPORTED. EXECUTED. Listings 1-4 each exited 0. Happy-path stdout was `run`, `result`, `end`. Doctor summary: `passed: true`, `violations: 0`, `status: 0`. Exhibit: `evidence/readme-listings/`.

H-C-4. Pasting Listing 1 with the literal path `/path/to/parley_vous_wasm.wasm` fails. SUPPORTED. EXECUTED. Exit 1, `ENOENT`. Exhibit: `evidence/placeholder/`. This does not by itself reopen F-1, because the preceding prose says to set `WASM` to the extracted module.

H-C-5. `npm install` of the copied example without tarballs still 404s, and the README now states that fact. SUPPORTED. EXECUTED. Exhibit: `evidence/npm404/npm-install.stderr.txt`.

H-C-6. Skipping install still fails with `Cannot find module 'parley-vous/write'`. SUPPORTED. EXECUTED. The repaired page no longer instructs that skip.

H-C-7. A local macOS rebuild whose SHA-256 is `55b01056082c650cd1953450e8e48f14f8657ddc16654a6c803a785e054237c9` is refused by `pack-core.ts --npm`. SUPPORTED. EXECUTED. The pin rule in Architecture and the package README says independent compilations can differ; this mismatch is not a product defect.

H-C-8. The module used for the consumer path has SHA-256 `80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4`, matching this head's `identity.json` `coreSha256`. SUPPORTED. EXECUTED.

H-C-9. `bun test scripts/hello-typescript.test.ts` passed 2 tests. `bun run check` and `bun run typecheck` passed. SUPPORTED. EXECUTED.

H-C-10. The first maintained test still checks the SDL and JSON Schema by substring and property presence. SUPPORTED. SOURCE. Current files agree under an independent checklist. Exhibit: the source of `scripts/hello-typescript.test.ts` lines 76-87.

H-C-11. `greet --nope` writes a receipt whose `resolved` is `{"command":"greet","target":"world"}` and whose `inv` equals the successful default greet `inv` `b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b`. SUPPORTED. EXECUTED. Exhibit: `evidence/usage-error/greet-nope.receipt.jsonl` and `greet-default.receipt.jsonl`.

H-C-12. The README does not document where the tool checks its arguments. SUPPORTED. SOURCE.

H-C-13. Being 15 commits behind `origin/main` `0507d440` does not change the consumer-path claim at this head. The README reads `coreSha256` from the checkout. Current `origin/main` pins a different digest, `f71a4cce...`. That difference matters after a merge onto current main; it does not make this head's listings false. SUPPORTED. SOURCE.

## Findings

H-F-1. Round 1 F-1 is not present on this head. The page now prints the pack and install path, and that path ran.

H-F-2. Round 1 F-2 still holds as a LOW follow-up.

H-F-3. `src/index.ts` records the default target when `parseTarget` fails. Spec §5 requires the resolved interpretation after defaults are applied. Spec §2.2 derives `inv` from that normalised interpretation. The rejected call therefore shares identity with a successful greet of `world`. CONFIRMED. MODERATE. REQUIRED_REPAIR. The doctor still passed that failed run, so issue 217's doctor check does not catch this.

H-F-4. Spec §3.2: a program MUST document where it checks its arguments. The example page does not. The executed `greet --nope` run exited 2 after the bootstrap line. CONFIRMED. MODERATE. REQUIRED_REPAIR.

## Coverage limits

Full local `bun test` was not rerun. Wesley lowering of `hello.graphql` was not run. CI `cargo` was still pending at examination. Unchanged example sources were examined only where a current contract or finding required it.

## Next checks

Repair `resolved` so a failed parse does not claim `target: world`. Document the argument-check boundary on the example page.
