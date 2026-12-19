# Moriarty — falsification, round 2

Role: Moriarty. Head examined: `a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad`.  
Prior exposure: sequential pass. The README delta and the prior findings were known.  
Execution: local Bun, npm pack/install, staged Wasm matching pin `80884d750c2663329a7d0f0a78f69e7cb8114418040f7eea564f2402b2466db4`. Scratch directories, not a sandbox.

## Attempts

**M-A-1.** Hypothesis: the rewritten README listings still cannot produce a doctor-passing greet.  
Method: follow listings 1-4, substituting the pinned Wasm module for the placeholder.  
Outcome: NOT_REPRODUCED. All four listings exited 0. Doctor passed.

**M-A-2.** Hypothesis: the maintained issue-217 test fails on the current head.  
Method: `bun test scripts/hello-typescript.test.ts` with staged Wasm present.  
Outcome: NOT_REPRODUCED. 2 pass.

**M-A-3.** Hypothesis: unknown `--nope` is handled with a truthful receipt.  
Method: run the listing-built tool with `greet --nope` and with default `greet`; compare receipt `resolved` and bootstrap `inv`.  
Outcome: CONFIRMED_FINDING for receipt fidelity. `--nope` exits 2, emits `hello.arguments_invalid`, records `resolved.target = world`, and reuses the default-greet `inv`.

**M-A-4.** Hypothesis: the rewritten README now documents argument-check location.  
Method: read the current page.  
Outcome: CONFIRMED_FINDING. The page is silent.

## Findings

**M-F-1.** README listings now work. The prior followability finding does not hold on this head.

**M-F-2.** Usage-error receipts still invent `target: world` and share `inv` with a successful default greet. CONFIRMED. EXECUTED.

**M-F-3.** Argument-check location is still undocumented. CONFIRMED. SOURCE plus M-A-3, which observed exit 2 after the bootstrap line.

## Limits

The listing probe used the operator default HOME, so bootstrap lines named a history path under the login home. Those paths were replaced with `~` in the saved exhibits. The fidelity oracle does not depend on that path.
