# Current findings and repairs

Round 3 examined head `074d2cec515db44add2aae53e4872553f93bcc68` on a DELTA_ANCESTOR basis from Round 2 head `a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad`. The decision is **CHANGES_REQUIRED**. Path to READY: repair F-5.

Round 2 repairs F-3 and F-4 are verified on this head. A rejected `greet --nope` now exits 3, writes one `startup.failed` line, leaves no receipt, and supplies no `inv`. The example page now says arguments are checked before the bootstrap line. F-1 remains withdrawn: listings 3 and 4 were replayed and the doctor passed.

## Required repair

> *Moriarty set the receipt beside the example page.* “The identity is honest,” *he said.* “The page that travels with the copied tool still will not tell a reader how that identity was made.”

**F-5 — the hello program supplies `inv` without documenting derivation or scope.** CONFIRMED, MODERATE, REQUIRED_REPAIR. Spec §2.2 requires a program that supplies `inv` to document its derivation and its scope. Successful greets supply `inv` `b8dd97071fd0701d263a86ce41a169dfeeaaa11b3f022b5a05e722ad2b1ba15b`, and an independent SHA-256 of the writer preimage matched. The example README mentions `inv` and does not state SHA-256, the preimage, or this tool’s scope. Listing 2 copies only `examples/hello/typescript`, so the copied consumer page does not carry `packages/parley-vous/README.md`. The blind pass agreed the documentation gap is confirmed and dissented on severity and disposition (LOW, FOLLOW_UP). The case keeps REQUIRED_REPAIR because the finding is a confirmed violation of a recorded MUST and of the case acceptance criterion.

**R-1.** On `examples/hello/typescript/README.md`, state the writer derivation and this tool’s greet scope in self-contained text: SHA-256, hex, over canonical JSON of `{ tool, v, command, resolved, inputs }`; `tool` `hello-typescript`; `v` `0.1.0`; `command` `greet`; `resolved` `{ command: greet, target }` after default `world`; empty `inputs`; `greet` and `greet --name world` share one `inv`; a rejected call writes no receipt and supplies no `inv`. Replace the current line 62 “so” clause so rejection is not explained as a consequence of applying the default. A pointer to the package README may accompany that paragraph and cannot replace it. This wording was source-checked against the writer README and recomputed receipts on this head. It has not been applied or re-reviewed on a repaired head.

## Verified earlier repairs

- **F-3 WITHDRAWN.** `interpretGreet` throws on parse failure and is the `resolved` callback. Replayed `greet --nope` exited 3 with `startup.arguments_invalid` and no receipt.
- **F-4 WITHDRAWN.** README line 62 and CHANGELOG Unreleased say a rejected greet is checked before the bootstrap line and exits 3.
- **F-1 WITHDRAWN.** Remains withdrawn. Listing 3 and listing 4 replay exited 0; doctor `passed: true`, `violations: 0`.

## Batched follow-ups

> *Watson turned the last page of the example.* “A reader can still run the tool,” *he said.* “These later sentences are untidy, and they are not the missing identity lesson.”

- **F-2** FOLLOW_UP LOW. The first maintained test still checks SDL and JSON Schema by substring and property presence.
- **F-6** FOLLOW_UP LOW. README line 78 still says the test runs `greet` and `--schema`; the test also runs `greet --nope`.
- **F-7** FOLLOW_UP LOW. The PR description still describes the original packed-install plan and does not mention rejection, exit 3, or `inv`.
- **F-8** FOLLOW_UP LOW. Raised by the blind pass. README line 62 says without qualification that an unrecognised argument exits 3 with no receipt. Replayed `greet --nope --help`, `greet --name --help`, `greet --help`, and `greet --nope --schema` exited 0 as writer discovery and wrote receipts. That discovery is conformant; the hello sentence overstates.

## Checks

Passed on this head, re-run at issue preparation in the scratch clone: `bun test scripts/hello-typescript.test.ts` (2 pass, 0 fail, 58 expects); `bun run check`; `bun run typecheck`. Packed `greet --nope` exited 3. Independent `inv` recompute matched. GitHub checks observed on `074d2cec`: cargo, checks, directory-build, directory-package, generate, installed-directories, oldest-bun, and packed-node-writer passed; CodeRabbit skipped. CI logs were not read line by line.

The decision check was a fresh agent. Recommendation: issue as drafted. No FAILS.

## Coverage limits

DELTA_ANCESTOR did not fully re-audit unchanged PR files outside the delta and its contracts. Full local `bun test` was not rerun. Wesley lowering of `hello.graphql` was not run. `bun run check` and `bun run typecheck` do not walk `examples/`. One macOS host. Scratch isolation is not a sandbox. Round 3 exceeded the default round budget because Rounds 1 and 2 already ran and no CRITICAL or HIGH finding was open.

The full case is archived as the Round 3 case paper on the evidence branch.
