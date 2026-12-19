# Watson — first deposition

Role: Watson, first deposition. Phase: initial reader assessment.
Prior exposure: the commission named Round 1 findings F-1 and F-2, the repair commit, and the remaining `WASM=/path/to/parley_vous_wasm.wasm` placeholder. This is not a blind first reading. Fresh investigator contexts were unavailable. No probes were run in this phase.

## Audience

A consumer who copies `examples/hello/typescript` and tries to follow its README. A maintainer deciding whether pull request 664 may merge. A contributor who runs `bun test`.

## Available material

`examples/hello/typescript/README.md` at `a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad`, the example sources, `scripts/hello-typescript.test.ts`, and Round 1's required repair as stated in the commission. Sibling testimony was not used.

## Consumer

Do I need to change anything? The page now tells me the packages are unpublished, that I must pack both tarballs, and that I must stage the pinned WebAssembly module first. Listing 1 still prints `WASM=/path/to/parley_vous_wasm.wasm`. The sentence immediately above says to set `WASM` to the extracted module, and the paragraph before that says to download the `parley-vous-core-wasm` artifact from the checks run for the checkout commit. I can tell that the printed path is a stand-in.

Can I tell from this how to install? Yes. Listing 2 copies the example and names both tarballs. Listing 3 captures stdout, stderr, and the receipt path. Listing 4 runs the doctor from the checkout root. The old page's missing install commands are no longer missing.

What I still cannot tell: where the tool checks its arguments, and whether a rejected call is a startup failure or a command error. The page describes a successful `greet --name world` and the bootstrap line as the source of the receipt path. It does not say that argument errors are checked after that line.

## Maintainer

The README repair addresses the Round 1 consumer-path defect on its face. The first maintained test is unchanged and still looks for substrings. Merge also still depends on the example remaining a conforming tool, which this page does not discuss.

## Cited observations

- W-C-1. The rewritten README names unpublished packages, packing, tarball install, capture, and the doctor. SOURCE: `examples/hello/typescript/README.md`.
- W-C-2. Listing 1's `WASM` value is a placeholder, and the surrounding prose tells the reader to substitute the extracted module. SOURCE.
- W-C-3. The page does not document where arguments are checked. SOURCE.
- W-F-1. Round 1's missing install path is no longer visible on the page. Whether the listings actually run is left to later execution.

## Limits

This deposition does not execute the listings. It does not re-read every unchanged example source line. It does not claim a usability study.
