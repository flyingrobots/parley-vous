# Watson — first deposition, round 2

Prior exposure: I already examined head `928430e2bf1490a1b3cc74cebe9efb98ea5c4c02` and read the round-1 case. This is a labeled sequential first-read of the README delta, not a fresh-context blind assessment. I had not yet executed the new listings when this deposition was written.

Audience: a contributor opening `examples/hello/typescript` to learn how a TypeScript tool uses the migrated `parley-vous` package; a maintainer deciding whether issue 217 is met.

Available material: the current README at `a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad`, the unchanged `src/index.ts`, the maintained test, and the prior finding that the old page could not be followed.

## Consumer of the example

The page now names the unpublished packages, tells me to stage the pinned WebAssembly core, packs both tarballs, copies the example outside the workspace, installs those tarballs, builds, captures stdout and stderr, reads the receipt path from the bootstrap line, and runs the repository doctor. `WASM=/path/to/parley_vous_wasm.wasm` remains a placeholder; the prose tells me to set `WASM` to the extracted module.

I can follow a path that the previous page did not print. I have not yet run the listings.

The page still does not say where the program checks its arguments. Spec §3.2 requires that documentation. A usage error found before the bootstrap line exits 3; one found after it exits 2. I cannot tell from the page which class this tool uses.

`src/index.ts` is unchanged. The `resolved` callback still returns `target: world` when `parseTarget` fails. I cannot tell from the README whether a rejected call records that default.

## Maintainer

The maintained test still checks the SDL and JSON Schema by substring and property presence. It does not run the README listings. It does not run a usage-error path.

## Limits

This deposition is source reading of the delta and the unchanged tool source. I have not yet executed the new listings, the test, or a usage-error call.
