# Watson — recall, Repair Menu and Probe Triage

Case `bs-pr668-572-2026-12-19`. New-context recall is not claimed: this is the same sequential agent, after freezing the first deposition. I received the frozen first deposition, Holmes, Moriarty, and the underlying evidence.

> The first page still stands. A reader who trusted the fixture would believe a refusal had already been made. That reader would be wrong.

## Repair Menu

**W-R-1.** Finding W-F-1 / H-F-1 / M-F-1. Type: TEST. Scope: THIS_CHANGE. Audience: maintainer and later T12 implementer. Edit: give each `contract_negative` fixture an explicit contract expectation, and make `scripts/provenance-members.test.ts` evaluate the from/origin rule and the inv_derivation-without-inv rule against the record, as OG-47 evaluates `satisfiesTable5a`. Do not claim that a product reader already refuses the pair unless that reader check is shipped. Correct the fixture `because` text, the suite comment, and the pull-request sentence that says the fixtures pin the refusal. Effort: small. Acceptance: a mutant that drops the suite’s contract assertion, or a fixture whose keys no longer match the claimed rule, fails; the from-beside-origin record remains schema-valid if the generator limitation stands; the suite fails if the contract expectation is inverted. Validation: PROPOSED.

**W-R-2.** Finding H-F-2. Type: DOC. Scope: THIS_CHANGE if the README remains the living pin; otherwise FOLLOW_UP. Audience: writer or reader implementer reading `docs/topics/parley-emit/README.md`. Wrong action: omit a later check because the README says the members are mutually exclusive and that the schema pins the vocabulary. Edit: say that the generated schema admits `from` beside `origin` because the pinned generator cannot encode a second exclusive pair, and that refusal is a later contract or reader check. Effort: small. Validation: PROPOSED.

**W-R-3.** Optional CODE repair, not required for T7a if W-R-1 is done: a reader check that refuses `from` beside `origin`. Issue 572 safe intermediate state says no reader resolves the members. OG-47 bound later writer and reader tasks after pinning the semantic oracle. Scope: FOLLOW_UP unless the owner requires the refusal in this vocabulary task. Validation: PROPOSED.

**W-R-4.** CHANGELOG / PR_BODY. Type: CHANGELOG, PR_BODY. Scope: THIS_CHANGE with W-R-1. The changelog already names the generator limitation. Add that the schema admits the pair and that T7a’s fixtures pin the vocabulary and the contract-negative cases, not a shipped reader refusal. Effort: small. Validation: PROPOSED.

Nothing-to-do does not hold. The maintainer, schema consumer and implementer can each take a wrong action from the current papers.

## Probe Triage

**W-P-1.** M-A-1 Ajv admission of from-beside-origin. Destination: MINIMIZE_THEN_PROMOTE. The maintained suite should keep the schema-valid expectation and add a contract expectation. Validation: PROPOSED.

**W-P-2.** M-A-2 reader validation. Destination: RETAIN_IN_SPECIALIZED_SUITE until T12 owns reader resolution; T7a should not silently treat reader admission as a T7a product failure if safe intermediate state holds. The current overclaim still needs W-R-1.

**W-P-3.** M-A-3 green suite. Destination: ARCHIVE as investigative evidence that the current oracle does not detect the missing refusal.

**W-P-4.** M-A-4 generator refusal of a second exclusive directive. Destination: ARCHIVE. It corroborates the disclosed limitation. A maintained generator test would be FOLLOW_UP.

**W-P-5.** M-A-5 inv_derivation without inv. Destination: MINIMIZE_THEN_PROMOTE into the same contract oracle as W-R-1, because the fixture already records the case. Shipping the reader check remains T12/T8d unless the owner widens T7a.

**W-P-6.** Failed archive generate and unstaged Wasm mismatch. Destination: ARCHIVE. Faulty or environmental probes.

## Limits

Proposed repairs are not implemented. No `--heal` authority was given.
