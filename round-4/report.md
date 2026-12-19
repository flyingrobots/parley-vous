Round 4 examined current head `94338ef983c479c304643a978d9345187210e247` on a DELTA_ANCESTOR basis from Round 3 head `074d2cec515db44add2aae53e4872553f93bcc68`. The commissioned seal was `074d2cec`. That head is historical: F-5 was still open there. The current decision is **READY** for `94338ef`.

Prior CHANGES_REQUIRED findings were rechecked. F-3 and F-4 remain repaired. F-5 is repaired on this head: the example page documents `inv` derivation and scope, and the documented hashes matched receipts.

## Required repair

None.

## Verified earlier repairs

- **F-3 WITHDRAWN.** `greet --nope` exited 3 with `startup.arguments_invalid`, no receipt, and no `inv`.
- **F-4 WITHDRAWN.** The example page documents the pre-bootstrap check and the discovery exception.
- **F-5 WITHDRAWN.** The page states SHA-256 over the canonical preimage, `hello-typescript` `0.1.0`, and no declared inputs. Successful greet `inv` matched `b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b`.
- **F-1 WITHDRAWN.** Packed listings and the doctor passed again.
- **F-6, F-7, F-8 WITHDRAWN.** The closing test sentence, the pull request description, and the discovery exception now match the observed behaviour. After this examination the description was amended to add CI green and check counts. The amended text still names packed install, `inv`, rejection, and the discovery exception.

## Batched follow-ups

- **F-2** FOLLOW_UP LOW. The first maintained test still uses substring and property-presence checks.
- **F-9** FOLLOW_UP LOW. After Listing 2, the copied page's relative links to the spec, package README, and Architecture do not resolve. The derivation text remains on the copied page.
- **F-10** FOLLOW_UP LOW. The page names `--help` and `--schema` and does not name `-h`.

## Checks

Passed: `bun test scripts/hello-typescript.test.ts` (2 pass); `bun run check`; `bun run typecheck`; README listings 1-3 and 5; packed CLI matrix. Independent SHA-256 of the documented preimages matched the receipts. At `c24f9282` the new documentation assertion failed on the old page.

Full local `bun test` exited 1: 2358 pass, 3 skip, 87 fail. Sampled failures were native-host capability and retention on a host that cannot hold the receipt directory open. The hello tests passed in that run.

## Coverage limits

DELTA_ANCESTOR did not fully re-audit unchanged files outside the delta and its contracts. Fresh blind pass not performed. One macOS host. Scratch isolation is not a sandbox. GitHub checks on this head completed success; that observation is not proof of these findings.

The full case is archived as the Round 4 case paper on the evidence branch.
