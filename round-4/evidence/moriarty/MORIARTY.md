# Moriarty

Role: Moriarty. Sequential labeled pass. I saw prior findings before these attacks. I did not treat them as proof.
Voice: plain.
Examined head: `94338ef983c479c304643a978d9345187210e247`.
Execution: packed consumer outside the clone; pin-matching Wasm `80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4`; scratch directories; not a sandbox.

## Attempts

M-A-1. Hypothesis: a rejected greet still shares the successful default `inv`.
Method: packed `greet --nope`.
Oracle: exit 3, no receipt, no `inv`.
Outcome: NOT_REPRODUCED. Exit 3, empty stdout, `startup.arguments_invalid`, no receipt.

M-A-2. Hypothesis: `--name` with no target or empty `--name=` still bootstraps.
Outcome: NOT_REPRODUCED. Both exited 3 with no receipt.

M-A-3. Hypothesis: documented greet `inv` does not match the receipt.
Method: recompute SHA-256 of canonical `{tool,v,command,resolved,inputs}` from the receipt head.
Outcome: NOT_REPRODUCED. Default greet and `--name world` both matched `b8dd9707…`. `--name alice` produced a different matching identity `d64cc293…`.

M-A-4. Hypothesis: discovery identities on the page are invented.
Method: run `--help`, `greet --help`, `-h`, `--schema`, `greet --schema`; recompute from receipt `resolved`.
Outcome: NOT_REPRODUCED. Help identities matched `a902fd00…`. Schema identities matched `3a5f4c7d…`.

M-A-5. Hypothesis: the page's discovery exception is false.
Method: `greet --nope --help` and `greet --nope --schema`.
Outcome: NOT_REPRODUCED as a product failure. Both exited 0 and wrote receipts. The current page states that exception.

M-A-6. Hypothesis: `--dry-run` skips the usage check the way discovery does.
Method: `greet --nope --dry-run`.
Outcome: NOT_REPRODUCED. Exit 3, `startup.arguments_invalid`, no stdout.

M-A-7. Hypothesis: Listing 1 accepts the placeholder Wasm path.
Method: `PARLEY_VOUS_WASM_MODULE=/path/to/parley_vous_wasm.wasm bun scripts/pack-core.ts --npm`.
Outcome: NOT_REPRODUCED as a silent success. Exit 1. The page tells the reader to set `WASM` to the extracted module.

M-A-8. Hypothesis: the new README assertion cannot detect the missing derivation.
Method: run the first hello test at `c24f9282`, where the README is unchanged from `074d2cec`.
Outcome: CONFIRMED_FINDING against the old page, not against the current page. The test failed on the missing preimage line.

M-A-9. Hypothesis: the packed install is a workspace link.
Outcome: NOT_REPRODUCED. Installed path was a real directory outside the clone.

## Findings

M-F-1. The first test's README oracle is substring presence. A page could keep those strings and still misstate a hash. Current hashes were checked independently. LOW.

M-F-2. Copied-page relative links do not resolve. The identity text remains readable without those links. LOW.

## Stateful coverage

Polling or retries: INAPPLICABLE. The example has no poll loop.
Saved positive evidence: EXERCISED in part. Successful greet receipts were compared with later rejected calls; rejection wrote no receipt. M-A-1.
Identity: EXERCISED. Receipt `inv` compared with independent hashes. M-A-3, M-A-4.
CLI and recovery: EXERCISED. Parser-to-result wiring for greet, rejection, and discovery. M-A-1 through M-A-6.
Repository conventions: EXERCISED. `bun run check` and `bun run typecheck` exited 0. Hello test exited 0.

## Limits

No mutation of the current README hashes was run as a maintained-suite calibration beyond the `c24f9282` RED. Full `bun test` was unfinished at draft time. One host.
