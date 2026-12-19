> Watson had the rewritten page open upon the table. “The old page bid me install, then showed me only the building and the running,” he said. “This page names the tarballs. I followed the listings. The doctor passed.”

**F-1 — WITHDRAWN on this head.** Round 1 required a followable README. Commit `a7b13ed8` rewrote `examples/hello/typescript/README.md`. Listings 1-4, followed as printed with the pinned WebAssembly module, exited 0. Happy-path stdout was `run`, `result`, `end`. stderr was empty. The doctor summary reported `passed: true`, `violations: 0`, `status: 0`.

> Moriarty turned the rejected flag and laid the two receipts side by side. “The error is honest,” he said. “The resolved interpretation is not. The `inv` is the successful default greet.”

**F-3 — REQUIRED_REPAIR — MODERATE.** `examples/hello/typescript/src/index.ts` still returns `{ command, target: parsed.ok ? parsed.target : DEFAULT_TARGET }` from `resolved`. On the current head, `greet --nope` exited 2 and wrote `hello.arguments_invalid`. The receipt head recorded `argv` `["hello-typescript","greet","--nope"]` and `resolved` `{"command":"greet","target":"world"}`. The bootstrap `inv` was `b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b`, the same `inv` as a successful default `greet`. Spec §5 requires the resolved interpretation after defaults are applied. Spec §2.2 derives `inv` from that normalised interpretation. A receipt reader would treat the rejected call as the same invocation as greet world.

**Repair R-2.** Do not invent `target: world` when `parseTarget` fails. Refuse before the bootstrap line, as `packages/parley-vous/examples/count.ts` does, or record a resolved value that does not claim the default greet. Acceptance: `greet --nope` does not write `resolved.target = world`, and its `inv` is not the successful default-greet `inv`.

> Holmes laid the specification beside the example page. “The usage error arrived after the bootstrap line,” he said. “The page does not say where the check is made.”

**F-4 — REQUIRED_REPAIR — MODERATE.** Spec §3.2: a program MUST document where it checks its arguments, because a usage error found before the bootstrap line is a startup failure and one found after it is a command error. The current README mentions the bootstrap line only as the source of the receipt path. The executed `greet --nope` run exited 2 after that line. A consumer cannot tell from the page which class of failure this tool uses.

**Repair R-3.** State on the example page that argument errors are checked after the bootstrap line and exit 2, or move the check before that line and document exit 3.

**Checks that passed.** Local `bun test scripts/hello-typescript.test.ts`: 2 pass. README listings 1-4: all exit 0; doctor passed. `bun run check` and `bun run typecheck` passed.

## Batched follow-ups

**F-2 — FOLLOW_UP — LOW.** The first maintained test still checks the SDL and JSON Schema by substring and property presence. Current files agree. A later drift that still accepts the emitted greeting would not fail that first test.

**R-4.** Lock SDL/schema agreement in `scripts/hello-typescript.test.ts`.

## Coverage limits

No fresh investigator contexts were available; the review used labeled sequential passes. A fresh blind code pass was not performed. The delta is a documentation repair; F-3 remains in unchanged source. Wesley lowering of `hello.graphql` was not run. Full local `bun test` was not rerun on this head. The listing probe used the operator default HOME; saved exhibits replace those home paths with `~`. At filing, GitHub `directory-build` and `generate` had passed on `a7b13ed8`; `cargo` and later jobs were still pending. CI logs were not re-read line by line.
