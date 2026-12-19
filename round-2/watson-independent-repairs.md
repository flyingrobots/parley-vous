# Watson — recall, repairs, and probe triage

Role: Watson, recall. Same reviewer as the first deposition. Prior exposure now includes Holmes and Moriarty testimony and the executed exhibits. The first deposition remains unchanged.

## Repair menu

R-1. Finding F-1. No remaining repair. The rewritten README, followed with the pin-matching module, completed pack, install, run, and doctor. The `WASM` placeholder is identified as a stand-in by the prose that precedes Listing 1. Validation: EXECUTED listings 1-4.

R-2. Finding F-3. CODE. In `examples/hello/typescript/src/index.ts`, do not invent `target: world` when `parseTarget` fails. Either refuse before the bootstrap line, as `packages/parley-vous/examples/count.ts` does, or record a resolved value that does not claim the default greet. Audience: a receipt reader. Wrong action: treating the rejected call as the same invocation as greet world. Contract: spec §5 and §2.2. Scope: THIS_CHANGE. Acceptance: `greet --nope` does not write `resolved.target = world`, and its `inv` is not the successful default-greet `inv`. Validation: PROPOSED.

R-3. Finding F-4. DOC. State on `examples/hello/typescript/README.md` where arguments are checked. If the check stays after the bootstrap line, say that a usage error is a command error and exits 2. If the check moves before that line, say that it is a startup failure and exits 3. Audience: a consumer debugging a rejected call. Wrong action: looking for the wrong failure class. Contract: spec §3.2. Scope: THIS_CHANGE. Acceptance: the page names the check boundary that the code actually uses. Validation: PROPOSED. If R-2 moves the check, R-3 must describe the repaired boundary.

R-4. Finding F-2. TEST. Lock SDL and JSON Schema agreement in `scripts/hello-typescript.test.ts`. Scope: FOLLOW_UP. Not required for this decision.

## Probe triage

P-1. README listings 1-4. ARCHIVE as investigative evidence. The maintained test already covers pack, install, run, and doctor after the core is staged. The README path is a documentation check, not a second maintained suite.

P-2. Literal `WASM` placeholder. ARCHIVE. It shows that an unsubstituted paste fails. It does not establish that a reader who follows the prose is stuck.

P-3. Local rebuild mismatch. ARCHIVE. It confirms the pin rule. It is not a product regression.

P-4. `greet --nope` receipt comparison. MINIMIZE_THEN_PROMOTE, PROPOSED. A maintained test should run a rejected call and assert that `resolved` and `inv` do not claim the default greet. The oracle follows from spec §5 and §2.2, not from the current implementation. Not validated in this case.

P-5. First-test substring oracle. RETAIN_IN_SPECIALIZED_SUITE is unnecessary. The follow-up is to strengthen the existing unit test. PROPOSED, not validated.

## Affected audiences

A consumer can now follow the packed install path. A receipt reader still cannot trust `inv` on a rejected call. A maintainer cannot treat doctor success as proof of invocation identity.
