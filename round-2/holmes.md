# Holmes — verification, round 2

Role: Holmes. Head examined: `a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad`.  
Review basis: `DELTA_ANCESTOR` from `928430e2bf1490a1b3cc74cebe9efb98ea5c4c02`.  
Prior exposure: sequential pass after Watson's first deposition; earlier examination of the prior head; round-1 case known.  
The only file changed since the prior head is `examples/hello/typescript/README.md`.

## Claims

**H-C-1.** The current README listings can be followed to a doctor-passing greet.  
SUPPORTED. EXECUTED. Listings 1-4 exited 0. Happy-path stdout was `run`, `result`, `end`. stderr was empty. Doctor summary `passed: true`, `violations: 0`, `status: 0`. Evidence: `evidence/readme-listings/`.

**H-C-2.** The maintained hello test still installs the packed artifact and the doctor reports conforming.  
SUPPORTED. EXECUTED. `bun test scripts/hello-typescript.test.ts`: 2 pass, 49 expects.

**H-C-3.** `bun run check` and `bun run typecheck` pass on the current head.  
SUPPORTED. EXECUTED. Both exited 0. Check summary `passed: true`.

**H-C-4.** Round-1 F-1, that the example README could not be followed, still holds on the current head.  
REFUTED. EXECUTED. The rewritten page names pack, install, capture, and doctor commands, and those commands succeeded.

**H-C-5.** The current README documents where the program checks its arguments, as spec §3.2 requires.  
REFUTED. SOURCE. The page mentions the bootstrap line only as the source of the receipt path. It does not say whether a usage error is a startup failure or a command error.

**H-C-6.** A usage error records a resolved interpretation that matches the rejected call.  
REFUTED. EXECUTED. `greet --nope` wrote receipt `resolved: {"command":"greet","target":"world"}` and bootstrap `inv` `b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b`, the same `inv` as a successful default `greet`. Exit 2. Error code `hello.arguments_invalid`.

**H-C-7.** GitHub checks at the current head have all passed.  
UNRESOLVED at the time of this deposition. `directory-build` jobs had passed; `cargo`, `generate`, and later jobs were still pending.

## Findings

**H-F-1.** Round-1 README followability defect is repaired on the current head. The prior finding is withdrawn for this head.

**H-F-2.** Spec §3.2 documentation of argument-check location is still missing. CONFIRMED. MODERATE. REQUIRED_REPAIR.

**H-F-3.** Failed usage still writes `resolved.target = world` and reuses the successful default-greet `inv`. CONFIRMED. MODERATE. REQUIRED_REPAIR.

**H-F-4.** First maintained test still does not lock SDL/schema agreement. CONFIRMED coverage gap. LOW. FOLLOW_UP.

## Coverage limits

Wesley lowering of `hello.graphql` was not run. Full local `bun test` was not rerun on this head. CI logs were not re-read line by line. The listing-3 probe used the operator default HOME; saved exhibits replace those home paths with `~`.
