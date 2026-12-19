# Decision check

Reviewer basis: SEQUENTIAL_SELF_CHECK  
Prior exposure: this checker is the same sequential reviewer who opened the case, read the diff, and wrote the inquiries.  
Author overlap: none.

## Checked items

| ID | Result | Evidence |
| --- | --- | --- |
| Acceptance: fixture verifies both conflicting values and provenance | HOLDS | `PROBE acceptance` named line 2 / `"kept-from-second"` and line 3 / `"later-conflict"`; record line 1. |
| copies.disagree names the standing supplier | HOLDS | Head regression passed; red commit and mutant named line 1. |
| Record keeps the first copy's line | HOLDS | Acceptance probe and second-file probe kept record line 1. |
| Projection fold same defect | HOLDS as examined | M-A-7: no `copies.disagree`; `copies.projected_disagree` does not name a standing copy. |
| C-1 | HOLDS | Source of `fold` plus executed probes. |
| C-2 | HOLDS | `LoadedRecord.line` and probes. |
| C-3 | HOLDS as REFUTED accusation | M-A-7. |
| C-4 | HOLDS | New fixture assertions. |
| F-1 | HOLDS as FOLLOW_UP LOW | RD-6c text. Adverse-consequence rule: not REQUIRED_REPAIR. |
| F-2 | HOLDS as FOLLOW_UP LOW | Older test text. New fixture carries acceptance. |
| Material reassurance: CI green on 364e2403 | HOLDS as REPORTED | Check rollup retrieved this case. Not re-executed here. |
| Material reassurance: changelog and core-bundles describe standing provenance | HOLDS | Source of those files at the sealed head. |
| Required repairs | HOLDS | None. |
| Probe dispositions P-1 to P-4 | HOLDS | P-1 is already a maintained test; others archived. |
| Coverage matrix | HOLDS | Identity row exercised. Wasm and fresh blind pass remain coverage limits, disclosed. |
| Draft decision READY | HOLDS | No open CRITICAL or HIGH; no REQUIRED_REPAIR; follow-ups below HIGH. Path to READY is empty. |

## New claims in repairs

None. Follow-up repairs remain PROPOSED.

## Incomplete checks

Local Wasm rebuild, independent `coreSha256` hash, and a fresh blind code pass were not done. They limit the decision's scope. They do not leave the recorded acceptance unresolved on the examined core reader.

## Recommendation

Issue READY as drafted. Disclose sequential self-check, sequential inquiries, and the unperformed fresh blind pass.
