# Holmes — verification

**Role.** Holmes.  
**Head examined.** `928430e2bf1490a1b3cc74cebe9efb98ea5c4c02`, after the pull-request head moved from the originally sealed `fdfa3911fb0c7f0e0cce8a8022cafe3c8a47009a`. Example sources and `scripts/hello-typescript.test.ts` are identical at both commits.  
**Prior exposure.** Sequential pass after Watson's first deposition. I did not receive Moriarty testimony.  
**Reading basis.** Sealed export of the current head, issue 217, pull request 664, package writer sources, doctor, and CI workflow.  
**Execution basis.** `bun test scripts/hello-typescript.test.ts`, `bun run check`, `bun run typecheck`, example `tsc`, README build/run, packed consumer probe, and registry install, all against the current-head export with the cached Wasm module whose SHA-256 matches `packages/parley-vous/core/identity.json`.

The count of passing focused checks is correct. The example README's run commands are not.

## Claims

**H-C-1.** `examples/hello/typescript` declares one result message `hello.greeting@1.0.0` in `schema/hello.graphql`.  
Assessment: SUPPORTED. Basis: SOURCE. Evidence: `repo:examples/hello/typescript/schema/hello.graphql@928430e2bf1490a1b3cc74cebe9efb98ea5c4c02`.  
Limits: declaration only; the tool does not read the SDL at runtime.

**H-C-2.** The tool imports `parley-vous/write` and uses generated `Messages.EmittedType`.  
Assessment: SUPPORTED. Basis: SOURCE. Evidence: `repo:examples/hello/typescript/src/index.ts#L4-L10@928430e2bf1490a1b3cc74cebe9efb98ea5c4c02`; `repo:packages/parley-vous/src/write/index.ts#L2@928430e2bf1490a1b3cc74cebe9efb98ea5c4c02`.  
Limits: this is a protocol emitted-type annotation, not a generated `HelloGreeting` type. No such type exists in `messages.generated.ts`.

**H-C-3.** `src/greeting.schema.json` matches the SDL constraints examined: open object, required envelope and payload fields, `event` const `result`, minLength 1 on `greeting` and `target`, closed `_schema` with the hello pair.  
Assessment: SUPPORTED. Basis: SOURCE. Evidence: independent comparison in `evidence/moriarty/schema-sdl-compare.json`.  
Limits: the comparison is a field checklist, not a Wesley lowering of the SDL.

**H-C-4.** `--schema` advertises the JSON Schema document equal to `src/greeting.schema.json`.  
Assessment: SUPPORTED. Basis: EXECUTED. Evidence: packed consumer probe, nested `schema` field equals the file. The first probe oracle compared the whole schema line to the file and is corrected in Moriarty's paper.

**H-C-5.** The maintained test installs `parley-vous` from a packed tarball outside the workspace, rejects a workspace link, checks lockfile integrity and the bundled Wasm pin, builds, runs `greet --name world` and `--schema`, and the doctor reports `passed: true`, `violations: 0`.  
Assessment: SUPPORTED. Basis: EXECUTED. Evidence: `bun test scripts/hello-typescript.test.ts` → 2 pass, 49 expects, exit 0.

**H-C-6.** Default `greet` with no `--name` emits `hello, world` and the doctor passes.  
Assessment: SUPPORTED. Basis: EXECUTED. Evidence: packed consumer probe case `default`.

**H-C-7.** Issue 217's packed-artifact dependency is met by the test, not by the example README.  
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED. The test packs and installs tarballs. Following the README commands in the example directory, `bun run build` exits 0 and `bun run dist/hello.js greet --name world` fails with `Cannot find module 'parley-vous/write'`. `npm install` of a copied example exits 1 with npm 404 for `parley-vous@0.1.0`. `packages/parley-vous/README.md` states that 0.1.0 is not on npm yet.

**H-C-8.** Root `CHANGELOG.md` records the example under Unreleased.  
Assessment: SUPPORTED. Basis: SOURCE at the current head.

**H-C-9.** `bun run check` and `bun run typecheck` pass on the current-head export. The example `tsc` with repository `bun-types` exits 0. Root typecheck does not include `examples/`.  
Assessment: SUPPORTED. Basis: EXECUTED.

**H-C-10.** The example is built, run, and doctored in CI.  
Assessment: UNRESOLVED at the time of this paper. Basis: NONE for a completed CI run. The `checks` job runs `bun test` after staging the core. Local focused test passed. CI was still in progress.

**H-C-11.** Invalid `--name` and unknown arguments emit `hello.arguments_invalid`, exit 2, and the doctor still reports conforming.  
Assessment: SUPPORTED. Basis: EXECUTED. Limits: the maintained test does not cover these paths.

## Findings

**H-F-1.** The example README tells a consumer to install the packed artifact, then prints only `bun run build` and `bun run dist/hello.js greet --name world`. Those commands do not install `parley-vous`. Build succeeds because packages are external; run fails because the module is absent. A registry install of the example's declared `parley-vous@0.1.0` returns 404.  
Status: CONFIRMED. Severity: MODERATE. A consumer following the example page cannot run the tool. Origin: INTRODUCED. Disposition candidate: required documentation repair. Audience: consumers of the example.

**H-F-2.** The same README's doctor command uses repository-root paths and placeholders, and does not say how to capture stdout, stderr, or the receipt path printed on the bootstrap line.  
Status: CONFIRMED. Severity: LOW to MODERATE. A consumer cannot complete the examination the page itself names.

**H-F-3.** The first maintained test checks SDL and schema by substring and property presence. A mutant that set `greeting.minLength` to 99 still passed that first test; the second test failed only because the writer warned on stderr. SDL/schema drift that still accepts the emitted greeting would not be caught. Current files agree under independent comparison.  
Status: CONFIRMED as a coverage gap. Severity: LOW. Current artifact is not shown to be mismatched.

## Coverage limits

Full `bun test` and completed CI were not yet in this paper. Native `darwin-arm64.node` was absent; `directories.mjs` treats that binding as optional in development. Wesley generation of `hello.graphql` was not run. I did not examine origin/main commits except as they appear in the merge that produced the current head.
