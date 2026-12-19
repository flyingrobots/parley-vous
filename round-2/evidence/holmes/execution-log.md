# Holmes execution log

Worktree `$TMPDIR/…` remained read-only. Writes went only to `$TMPDIR/…` and `$TMPDIR/…`. Scratch copies lived under `$TMPDIR/…`. `TMPDIR` for Bun runs was a directory under that scratch tree.

Network: `gh` to GitHub for PR 668 check status. Docker generate was not launched: host free space measured 25824960512 bytes, below the 50 GiB floor in `RESOURCES.md`.

## Commands

1. `git -C $TMPDIR/… rev-parse HEAD` → `e62919104c83f00baa8238bac55e3179c31a4f83`; `git status --porcelain` empty; ancestor check of `7f3c054` succeeded; live delta SHA-256 `22f12d885f1c77f6aa2bd02b1d2b8fafa19c14eeb45135b25e4fbaa6f17b8e85`.
2. `bun test scripts/provenance-members.test.ts` in `$TMPDIR/…`, exit 0, 4 pass, 197 expects. Outputs: `provenance-suite.stdout.txt`, `provenance-suite.stderr.txt`.
3. `bun run typecheck` in `$TMPDIR/…`, exit 0. Outputs: `typecheck.stdout.txt`, `typecheck.stderr.txt`.
4. `bun run generate:check -- --offline` in `$TMPDIR/…`, exit 0, `ok: true`. Outputs: `generate-offline.stdout.txt`, `generate-offline.stderr.txt`.
5. `bun $TMPDIR/…` with cwd `$TMPDIR/…`, exit 0. Output: `schema-reader-probe.stdout.txt`.
6. Scratch archive of candidate and prior heads; prior suite on candidate fixtures exit 0 with 153 expects; mutation flipping `neg-contract-from-beside-origin` `contract_valid` to true exit 1; mutation flipping `neg-contract-inv-derivation-without-inv` `contract_valid` to true exit 1; restored candidate suite exit 0.
7. `bun run check` in `$TMPDIR/…`, exit 0.
8. Embedded TypeScript schema equality probe, exit 0: head, inputs, and bootstrap copies JSON-equal to root schemas; pin commit `1a0d9a874ced70651d1a247411bb42c92ccdba77`.
9. `gh pr view 668` / `gh pr checks 668` as flyingrobots: head `e62919104c83f00baa8238bac55e3179c31a4f83`; generate and checks jobs SUCCESS. REPORTED, not executed here.

Sealed worktree `git status --porcelain` was empty after these runs.
