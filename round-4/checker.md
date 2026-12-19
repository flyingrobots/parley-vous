# Decision check

Reviewer basis: SEQUENTIAL_SELF_CHECK.
Prior exposure: this checker is the same reviewer who wrote the sequential Holmes, Watson, and Moriarty papers and who read the prior public cases as data.
Author overlap: NONE.
Voice: plain.

## Checked items

C-1. Issue 217 packed install. HOLDS. Listing 2 installed a real `parley-vous` directory outside the clone. The hello test passed.

C-2. Issue 217 build, run, doctor. HOLDS. Listing 3 exited 0. Listing 5 doctor reported `passed: true`, `violations: 0`, `status: 0`. Hello test passed inside the focused run and inside full `bun test`.

C-3. CHANGELOG Unreleased. HOLDS. Line 12 documents the example.

C-4. F-3 recheck. HOLDS as WITHDRAWN. `greet --nope` exited 3, no receipt, no `inv`. `index.ts` throws in `interpretGreet`.

C-5. F-4 recheck. HOLDS as WITHDRAWN. README line 62 documents the pre-bootstrap check.

C-6. F-5 at commissioned head 074d2cec. HOLDS as historically open. That README has no derivation section.

C-7. F-5 at current head 94338ef. HOLDS as WITHDRAWN. README lines 64-76 document SHA-256, the preimage, scope, and hashes. Default greet receipt `inv` matched `b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b`. Discovery hashes matched.

C-8. F-1, F-6, F-7, F-8 recheck. HOLDS as WITHDRAWN on this head.

C-9. F-2. HOLDS as CONFIRMED FOLLOW_UP LOW. First test still uses substrings. Adverse-consequence rule does not make this REQUIRED_REPAIR.

C-10. F-9. HOLDS as CONFIRMED FOLLOW_UP LOW. Copied relative links do not resolve. Derivation text remains on the copied page.

C-11. F-10. HOLDS as CONFIRMED FOLLOW_UP LOW. `-h` works; the page does not name it.

C-12. No open CRITICAL or HIGH finding. HOLDS.

C-13. Material reassurance that the documented hashes are the runtime identities. HOLDS for the probed greet, help, and schema runs.

C-14. Probe dispositions. HOLDS. P-2 remains proposed. No unvalidated graduation is required for READY.

C-15. Decision READY. HOLDS for the examined local acceptance and contracts, with coverage limits. Fresh blind pass not performed. Full local `bun test` failed on host-capability tests unrelated to the hello example. GitHub checks on this head later completed success; that observation is not proof. Rechecked after that CI observation: the decision remains READY.

C-16. Path to READY. HOLDS. Empty, because no required repair remains.

## Recommendation

Issue READY as drafted, with the coverage limits kept visible. Recheck subject identity and CI observation before posting. If the head moves, this check does not cover the new head.
