# Moriarty — falsification

**Role.** Moriarty.  
**Head examined.** `928430e2bf1490a1b3cc74cebe9efb98ea5c4c02`.  
**Prior exposure.** Sequential pass. I did not receive Holmes or Watson papers.  
**Execution.** Packed tarball install outside the workspace, using the current-head export, staged Wasm matching the identity pin, isolated HOME/XDG/npm cache. No native directory addon was present. Network was used for the registry-install attack against npm.  
**Isolation limits.** Scratch directories, not a sandbox. The subject worktree was not mutated. The first packed-run attempt used a relative entry path from the wrong working directory; that probe is archived as faulty.

The strongest assurance is that the test installs a packed artifact and the doctor passes. That assurance held under the maintained test and a repeated packed run. The consumer page's own commands did not.

## Attempts

**M-A-1.** Hypothesis: a consumer following `examples/hello/typescript/README.md` can build and run.  
Method: in the example directory of the current-head export, with no example `node_modules`, run `bun run build` then `bun run dist/hello.js greet --name world`.  
Oracle: a conforming greeting run.  
Outcome: CONFIRMED_FINDING. Build exited 0 and wrote `dist/hello.js`. Run exited 1: `Cannot find module 'parley-vous/write'`.  
Finding: M-F-1.

**M-A-2.** Hypothesis: the example's declared dependency `parley-vous@0.1.0` can be installed from the registry.  
Method: copy the example to a scratch directory; `npm install --ignore-scripts --no-audit --no-fund`.  
Oracle: installed `parley-vous`.  
Outcome: CONFIRMED_FINDING. Exit 1, npm 404 for `parley-vous@0.1.0`.  
Finding: M-F-1. The package README already says 0.1.0 is unpublished; the example README does not say a packed tarball is required in the printed commands.

**M-A-3.** Hypothesis: the packed consumer path fails to emit a conforming greeting or discovery run.  
Method: pack `parley-vous` and `@flyingrobots/secret-shapes`, install into a copied example, build, run `greet`, `greet --name world`, and `--schema`, doctor each capture.  
Oracle: status 0, result `hello, world` / target `world` / `hello.greeting@1.0.0`, doctor passed.  
Outcome: NOT_REPRODUCED for the failure hypothesis. Default and named greets exited 0; `--schema` advertised `hello.greeting@1.0.0` with a schema document equal to the file; doctor passed. Partial unvalidated tool-owned lines on greet runs: 2, which is the doctor's documented treatment of tool-owned ids.  
Untested boundary: native directory addon; CI runner.

**M-A-4.** Hypothesis: empty `--name` or an unknown flag produces a nonconforming run.  
Method: packed consumer, `greet --name ""` and `greet --nope`.  
Outcome: NOT_REPRODUCED as a conformance failure. Both emitted `hello.arguments_invalid` on stderr, status 2, doctor passed. The maintained test does not cover these paths.

**M-A-5.** Hypothesis: the maintained test detects a greeting schema that no longer matches the SDL.  
Method: set `greeting.minLength` to 99 in a disposable copy and run `bun test scripts/hello-typescript.test.ts`.  
Outcome: the first test still passed. The second failed because stderr contained `output.record_invalid` at `/greeting`. The test detects a schema the emitted record violates. It does not detect SDL/schema drift that still accepts `hello, world`.  
Finding: M-F-2. Current files were independently compared and matched.

**M-A-6.** Faulty probe. First packed-consumer run used `bun run dist/hello.js` with cwd set to the run directory. All cases failed with `Module not found "dist/hello.js"`. Retracted. Corrected probe uses the absolute entry path, matching the maintained test.

## Findings

**M-F-1.** The documented consumer path does not install the unpublished package, and the printed run command fails.  
Status: CONFIRMED. Basis: EXECUTED. Impact: consumer follows README → cannot run the example. Severity: MODERATE.

**M-F-2.** The maintained test's SDL/schema oracle is substring and property presence.  
Status: CONFIRMED coverage gap. Severity: LOW. Current schema and SDL agree under a separate checklist.

## Stateful coverage

Polling/retry: INAPPLICABLE. The example has no retry loop.  
Saved positive evidence: INAPPLICABLE.  
Identity/readiness: EXERCISED in part. Packed install identity, Wasm pin, and non-symlink checks ran in the maintained test.  
CLI: EXERCISED. `greet`, `--schema`, empty name, unknown flag.  
Repository conventions: EXERCISED. Focused test, `bun run check`, `bun run typecheck`. Full suite and CI pending in this paper.

## Limits

CI completion, full `bun test`, and Wesley lowering of the example SDL were not completed here. A missing native addon limits directory-capability claims, not the Wasm writer path the example uses.
