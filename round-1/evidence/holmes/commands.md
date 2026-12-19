# Holmes commands

Working directory unless noted: `$TMPDIR/…` at `7f3c054feef7cf8cac1b6919bb2de47ac9f62cc2`.

- `bun test scripts/provenance-members.test.ts` → `evidence/holmes/provenance-members-test.stdout` and `.stderr`; exit 0; 4 pass.
- `bun run generate:check` → `evidence/holmes/generate-check.stdout` and `.stderr`; Docker; `ok: true`.
- `bun run generate:check --offline` or equivalent offline check → `evidence/holmes/generate-offline.stdout`; `ok: true`.
- `bun run check` → `evidence/holmes/check-examples.stdout`; 188 examples, invalid 0.
- `bun run typecheck` → `evidence/holmes/typecheck.stdout` and `.stderr`; exit 0.
- RED replay in scratch worktree of `92f9a4602cca82b62302bc1ba4c47d95e6dc1c09`: `bun test scripts/provenance-members.test.ts` → 1 pass, 3 fail. `from` missing; `inv_derivation` missing; `neg-schema-from-beside-origin` Ajv true expected false.
- Unstaged `bun test` → 1064 pass, 1067 fail, because leftover local Wasm SHA-256 `139bc8d0e58894ba779ecefbf3fa0f5a39ef667dfd4f35ab017e184b25d1b527` did not match pin `c6bdf721d71361cd435d45e8f99649cedc1c3ccc3ba656adf877ac08679b779c`. Environment, not product.
- Staged CI Wasm then `bun test` → `evidence/holmes/bun-test-staged.stderr`; 2131 pass, 11 skip, 0 fail. Wasm restored afterwards. Worktree HEAD unchanged.
