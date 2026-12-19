> Watson had the example page open upon the table. “They bid me install the packed article,” he said, “and then they show me only the building and the running. I built. The tool would not start.”

**F-1 — REQUIRED_REPAIR — MODERATE.** `examples/hello/typescript/README.md` tells a consumer to install the packed `parley-vous` artifact outside the workspace, then prints only `bun run build` and `bun run dist/hello.js greet --name world`. Those commands do not install the package. On the examined head, build exited 0 and the run failed with `Cannot find module 'parley-vous/write'`. Copying the example and running `npm install` failed with npm 404 for `parley-vous@0.1.0`, which the library README already says is unpublished. The same page’s doctor command uses repository-root paths and placeholders, and does not say how to capture stdout, stderr, or the receipt path printed on the bootstrap line.

**Repair R-1.** Rewrite the example README so a consumer can pack `parley-vous` and `@flyingrobots/secret-shapes`, install those tarballs in a consumer directory, build, run, capture the three artifacts, and run `scripts/doctor.ts` from the repository root. State that `parley-vous@0.1.0` is not on npm yet.

> Holmes laid the test output beside the passing continuous-integration sheet. “The packed run is sound,” he said. “The page that should teach it is not.”

**Checks that passed.** Local `bun test scripts/hello-typescript.test.ts`: 2 pass. Worktree `bun test` with the matching Wasm module and native addon staged: 2103 pass, 0 fail. `bun run check` and `bun run typecheck` passed. GitHub checks at `928430e2` passed, including the `checks` job. Packed `greet`, default `greet`, and `--schema` runs passed the doctor.

> Moriarty turned the schema a single notch and waited. “The first test did not look up,” he said. “The second test heard the writer complain. The present files, I grant, still agree.”

**F-2 — FOLLOW_UP — LOW.** The first maintained test checks the SDL and JSON Schema by substring and property presence. Current files agree under an independent checklist. A later drift that still accepts the emitted greeting would not fail that first test.

## Batched follow-ups

- **R-2.** Lock SDL/schema agreement in `scripts/hello-typescript.test.ts`.

## Coverage limits

No fresh investigator contexts were available; the review used labeled sequential passes. A fresh blind code pass was not performed. Wesley lowering of `hello.graphql` was not run. CI logs were not re-read line by line; GitHub check conclusions were observed.
