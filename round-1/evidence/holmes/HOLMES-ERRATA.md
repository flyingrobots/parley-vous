# Holmes errata

**H-E-1.** After the Holmes paper was frozen, `bun test` was rerun in the git worktree of head `928430e2bf1490a1b3cc74cebe9efb98ea5c4c02` with the matching Wasm module and a digest-checked `darwin-arm64.node` staged, then those staged files were removed. Result: 2103 pass, 11 skip, 0 fail. `scripts/hello-typescript.test.ts` passed. The earlier full run on a git-less export is setup failure, not a product result.

**H-E-2.** GitHub checks for pull request 664 at the same head completed successfully, including job `checks`, which runs `bun test`, `bun run check`, and `bun run typecheck`. H-C-10 is now SUPPORTED by REPORTED CI success plus local execution of the hello test. CI logs were not re-read line by line in this case; the check conclusion is the observed GitHub result.
