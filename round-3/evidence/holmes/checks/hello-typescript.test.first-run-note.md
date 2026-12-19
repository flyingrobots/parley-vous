# First focused-test wrapper

The first `bun test scripts/hello-typescript.test.ts` run wrote stdout and stderr under `checks/hello-typescript.test.{stdout,stderr}`. The wrapper then failed because zsh treats `status` as a read-only variable, so the wrapper exit was 1 and the meta file has no `EXIT` line. The captured Bun output already showed 2 pass, 0 fail. A replay with a lawful exit capture is in `hello-typescript.test.replay.*` and exited 0. The first run is preserved; it is not a product failure.
