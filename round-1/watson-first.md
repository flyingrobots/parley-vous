# Watson — first deposition

**Role.** Watson, first deposition.  
**Phase.** Blind reader assessment, labeled sequential pass.  
**Prior exposure.** I cannot claim blindness. Before this deposition the front office had already opened the pull-request metadata, issue 217, and several changed files while sealing the case. This pass still reads the sealed artifacts as an intended reader and withholds sibling testimony.  
**Execution.** None. Watson runs no probes in the first deposition.  
**Sealed head.** `fdfa3911fb0c7f0e0cce8a8022cafe3c8a47009a`.

A new reader can see what the change is for. They cannot follow the example's own build-and-run page to a working command, because the page names an install it never shows.

## Audience and available material

I read as four people: a maintainer deciding whether issue 217 is done, a CI operator, a consumer trying `examples/hello/typescript`, and a later tool author copying the example.

Material available to that reader at the sealed head:

- Pull request 664 title, body, and two author verification comments.
- Issue 217 outcome and acceptance.
- `examples/hello/typescript/` (`README.md`, `package.json`, `src/index.ts`, `schema/hello.graphql`, `src/greeting.schema.json`, `tsconfig.json`).
- `scripts/hello-typescript.test.ts`.
- Root `CHANGELOG.md` Unreleased entry.
- `packages/parley-vous/README.md`, which still says version 0.1.0 is not on npm and points to `examples/count.ts` as the smallest tool.

I did not use investigator reports.

## Maintainer

Do I need to change anything? I can tell the intended outcome: add a TypeScript hello tool, test it from a packed `parley-vous` tarball, and have the doctor pass. The pull-request body names the files and the checks.

Can I tell from this? Only in part. The issue's Definition of Done requires CI green. The pull request does not itself show a completed CI run in the material a maintainer has at first reading; that is a later check, not a documentation defect by itself. The issue still shows both Acceptance boxes unchecked.

The changelog entry is present under Unreleased, Added to examples. That much a maintainer can find.

## CI operator

The repository gate is `bun test`. The new test lives at `scripts/hello-typescript.test.ts`, so a full `bun test` after the core is staged should pick it up. The test itself fails closed if `packages/parley-vous/core/parley-vous.wasm` is missing, and tells the operator to run `bun scripts/pack-core.ts --npm`. A CI operator who already stages the core for writer tests can see the prerequisite. I cannot tell, from the example README, that a local `bun test scripts/hello-typescript.test.ts` needs that staging; the test error message would tell them after the fact.

## Consumer of the example

Do I need to change anything? Yes, if I try to run the example from its README.

The README says: "Install the packed `parley-vous` artifact outside the repository workspace, then build and run." The commands that follow are only:

```sh
bun run build
bun run dist/hello.js greet --name world
```

Those commands assume `parley-vous` is already installed in `examples/hello/typescript/node_modules`. The page never shows `npm pack`, never shows copying the example out of the workspace, and never shows installing the tarball. A reader who starts in the example directory and follows the printed commands cannot complete the install the same paragraph requires.

`package.json` depends on `"parley-vous": "0.1.0"`. The package README, which this example is built on, says: "Version 0.1.0 is not on npm yet." A consumer who runs `npm install` or `bun install` inside the example, without a packed tarball, is not told that the registry cannot supply that dependency.

The doctor command on the example README is:

```sh
bun run scripts/doctor.ts --stdout stdout.jsonl --stderr stderr.jsonl --receipt <receipt-path>
```

That path is relative to the repository root, not to `examples/hello/typescript`. The page does not say where to run it, how to capture stdout and stderr, or how to learn the receipt path. The bootstrap line on a real run prints `paths.receipt`; the example page never mentions that.

The files list says `src/greeting.schema.json` is the JSON Schema "matching `schema/hello.graphql`". The runtime imports the JSON file. Nothing on the page tells a consumer how that match is checked, or that the SDL file is not read by the tool.

## Later tool author

`src/index.ts` is short enough to copy. It imports `defineTool`, `main`, and `type Messages` from `parley-vous/write`, declares `hello.greeting@1.0.0`, and emits `hello, ${target}`.

A copier would reasonably believe the example is the documented way to start. The package README still presents `examples/count.ts` as "The smallest tool" and does not mention `examples/hello/typescript`. That is a different page, and this pull request did not have to rewrite the package README for the example to exist. A copier of the new example would still need a working install path, which the example README does not give.

The source uses `Messages.EmittedType` for `{ id, version }`. That is a generated protocol type, not a generated type for `hello.greeting`. The comments and changelog say the tool uses generated `Messages` types. A reader can see the import. They cannot see a generated `HelloGreeting` type, because none is produced.

## Observations

**W-F-1.** The example README requires a packed-artifact install and then prints build and run commands that omit that install, the copy out of the workspace, and the working directory. A consumer following the page would run `bun run build` where `parley-vous` is not installed, or would `npm install` a package the library README says is unpublished.

**W-F-2.** The example README's doctor command does not name the repository root, the capture of stdout and stderr, or the receipt path printed by the run. A consumer cannot tell from the page how to examine the artifacts the issue requires the doctor to pass.

**W-C-1.** Issue 217's observable outcome is that the example is built, run, and its stdout, stderr and receipt pass the doctor. The pull request claims a local test does that. I did not execute it in this deposition.

**W-C-2.** The changelog records the example under Unreleased.

I can follow the pull request's purpose. I cannot tell, from the example's own instructions, how to perform the install, build, run, and doctor steps it describes.

## Limits

This is a simulated reader assessment, not a usability study. I ran nothing. I do not prescribe repairs here. Whether the test actually packs, runs, and satisfies the doctor is left to later phases.
