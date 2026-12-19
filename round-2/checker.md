# Decision check, round 2

Reviewer basis: SEQUENTIAL_SELF_CHECK.  
Prior exposure: same sequential reviewer who examined the prior head, read the round-1 case, and ran the current-head probes. No fresh checker context was available.  
Author overlap: none. The reviewer did not author the pull-request commits.  
Blind code pass: not performed. The delta is a documentation repair; the remaining code defect is in unchanged `src/index.ts`.

## Mandatory checks

**F-1.** HOLDS as WITHDRAWN on the current head. Reopened current README; listings 1-4 exited 0; doctor passed. The prior followability defect is repaired.

**F-2.** HOLDS as FOLLOW_UP. First test still uses substring and property presence. LOW follow-up does not withhold READY alone.

**F-3.** HOLDS as REQUIRED_REPAIR. Reopened `greet --nope` stdout `inv` and receipt: `resolved.target` is `world`; `inv` equals the successful default greet. Spec §5 requires the resolved interpretation after defaults. Spec §2.2 derives `inv` from that interpretation. Adverse-consequence rule (a) and (c) hold. MODERATE: the error line and argv remain visible; identity of `inv` is still false.

**F-4.** HOLDS as REQUIRED_REPAIR. Spec §3.2: a program MUST document where it checks arguments. Current README is silent. Executed usage errors exit 2 after bootstrap. Adverse-consequence rule (a) holds.

**C-happy-path.** HOLDS. Maintained hello test passed. README listings produced a doctor-passing greet. `bun run check` and `bun run typecheck` passed.

**C-ci.** UNRESOLVED at check time for the current head. Not treated as a product defect. Coverage limit remains until GitHub checks conclude.

**R-2, R-3.** HOLDS as proposed repairs. None is implemented on the current head.

**Probe dispositions.** HOLDS. Listing probe archived. Usage-error probe proposed for later promotion.

**Decision CHANGES_REQUIRED.** HOLDS. Open required repairs F-3 and F-4. No CRITICAL or HIGH finding. Path to READY is those two findings.

**Coverage.** Fresh blind code pass not performed. Sequential exposure disclosed. Wesley lowering not run. Full local `bun test` not rerun on this head.

## Recommendation

Issue CHANGES_REQUIRED as drafted. Do not issue READY while F-3 or F-4 remains open on this head.
