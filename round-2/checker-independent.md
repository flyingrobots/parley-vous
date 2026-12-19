# Decision check

Reviewer basis: SEQUENTIAL_SELF_CHECK. Prior exposure: this reviewer performed the sequential inquiries and received Round 1 findings in the commission. Author overlap: NONE. Fresh checker context was unavailable.

Draft decision: CHANGES_REQUIRED.

## Mandatory checks

1. Decision obligations.
   - F-1 WITHDRAWN: HOLDS. README listings 1-4 exited 0 with the pin-matching module. Doctor passed. Evidence: `evidence/readme-listings/`.
   - F-3 REQUIRED_REPAIR: HOLDS. Receipt of `greet --nope` records `resolved.target` `world` and the successful default `inv`. Spec §5 and §2.2. Evidence: `evidence/usage-error/greet-nope.receipt.jsonl`.
   - F-4 REQUIRED_REPAIR: HOLDS. Spec §3.2 MUST document where arguments are checked. README does not. Executed run exited 2 after bootstrap.
   - F-2 FOLLOW_UP LOW: HOLDS. First test still uses substring checks. Does not prevent READY by itself.

2. Material reassurances.
   - "F-1 is closed": HOLDS for a reader who sets `WASM` as the prose requires. Literal paste of the placeholder fails; that limit is recorded.
   - "Local rebuild mismatch is not a product defect": HOLDS. pack-core refused the mismatched module.
   - "Being behind main does not change the consumer-path claim at this head": HOLDS. README is checkout-relative. Current main pins a different digest.

3. Required repairs.
   - R-2 for F-3 meets the adverse-consequence rule: confirmed violation of spec §5 and §2.2; a receipt reader would treat the rejected call as the default greet.
   - R-3 for F-4 meets the adverse-consequence rule: confirmed violation of spec §3.2 MUST.
   - Proposed wording does not invent a guarantee.

4. Probe dispositions: HOLDS. Archive of documentation and pin-control probes is appropriate. P-4 remains PROPOSED and does not block this non-READY decision.

5. Decision: HOLDS. CHANGES_REQUIRED is the correct precedence: no BLOCKED disqualifier, no decision-critical missing evidence, two confirmed required repairs. Path to READY is F-3 and F-4. F-2 may remain.

6. Remediation: N/A. This is not a repaired-head decision after an Agency repair.

## Incomplete checks

Full `bun test` was not rerun. CI `cargo` was still pending. Fresh blind code pass was not performed. These limits stay visible. They do not convert the confirmed required repairs into READY.

## Recommendation

Issue CHANGES_REQUIRED as drafted.
