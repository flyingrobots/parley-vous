# Watson recall — Repair Menu and Probe Triage

Case `pr-664-r3-074d2cec`. Phase: recall. This is not a case verdict.

Timestamp: 2026-12-19T00:08:06-08:00.

This is a continuation of the same Watson context that wrote the first deposition. I have now seen Holmes testimony, Moriarty testimony, and the provisional findings. The frozen first deposition remains unchanged at `investigators/watson/frozen/WATSON_FIRST.md` (`sha256 d345672be74bafbaa44bc4362d18bdc4cab814a98146edee4edc928be904c9cb`). I did not rewrite `investigators/watson/WATSON_FIRST.md`.

A receipt reader still cannot reconstruct `inv` from the example page. That is the repair this merge question still needs. The listings, the rejection path, and the focused test now read as shipped behaviour.

## Basis

Read for this recall:

- Frozen first deposition, hash matched.
- Holmes frozen testimony `sha256 180cf65e70516d5b5ea0dedae5f68be98b51c7640aa8d117e7ec25a03c13bf32`.
- Moriarty frozen testimony `sha256 f883812190d3b078513b83315fda04f271f43f389aaef96465077c9a8a5dc2c9`.
- `FINDINGS_PROVISIONAL.md` `sha256 1a3251c9b0596e9b3663c6bc62f7543cb325246a589e640c4967a97c1072978f`.
- Original Watson packet.
- Sealed example README, test, package `inv` section, and selected probe artifacts under `evidence/holmes`, `evidence/moriarty`, and `evidence/front`.

I ran no new probes. Sibling and front-office executions remain REPORTED here. Source re-reads are SOURCE.

Head `074d2cec515db44add2aae53e4872553f93bcc68`. I did not modify `$TMPDIR/…`.

## Audience check

Before any "nothing to do":

| Audience | Can they tell what to do? | Remaining obligation |
| --- | --- | --- |
| Maintainers deciding merge | The tree, CHANGELOG, and focused test now show the rejection contract. The PR description still does not. | F-5 documentation repair. F-6 and F-7 are follow-ups. |
| Consumers following the example README | Listings 1–4 and the rejection paragraph are followable. Front office REPORTED listing exits 0 and doctor `passed: true`. | F-5: the copied example README is the program page a consumer keeps. |
| Operators running `greet` | Listing 3 and the rejection paragraph name the success path and the two documented bad calls. | No required operator repair. Default `greet` works; the page is thin, not false. |
| Readers of a rejected greet | The page says stderr `startup.failed`, empty stdout, no receipt, exit 3. Executed rejections matched. | No required repair. Do not look for a receipt. |

Nothing-to-do is not available while F-5 stands.

## Answers to the provisional open questions

1. **F-5 / REQUIRED_REPAIR.** The package README documents the writer's derivation. That does not satisfy spec §2.2 for this program. §2.2 binds "a program that supplies `inv`". Successful hello runs supply `inv` (Holmes H-C-8, Moriarty M-A-8). The example page mentions `inv` and does not state derivation or scope, and does not cite the writer section. A consumer copy from Listing 2 includes `examples/hello/typescript/README.md` and does not include `packages/parley-vous/README.md`. An uncited library page, or a repo-relative pointer that breaks in the copied example, leaves that consumer without the program's documentation. F-5 meets REQUIRED_REPAIR: CONFIRMED, and the impact names violation of a recorded contract and the case acceptance criterion.

2. **Minimal F-5 repair.** State derivation and scope on the example page itself. A citation of the writer section may accompany that statement; it cannot replace it, because Listing 2 copies only the example directory.

3. **Probe dispositions.** Below.

4. **F-6 and F-7.** Remain FOLLOW_UP. Neither is a recorded MUST on the closing test sentence or the PR body. The CLI rejection contract is already on the example page and in CHANGELOG.

## Prior findings

- **F-1** remains WITHDRAWN. Front office REPORTED listings 1–4 exit 0 and listing 4 doctor `passed: true` (`evidence/front/readme-listings/listing4.stdout`).
- **F-2** remains CONFIRMED, LOW, FOLLOW_UP. The first maintained test still checks SDL and JSON Schema by substring and property presence (`scripts/hello-typescript.test.ts` L76–L87). The delta did not change that test. No new reader-facing required repair.
- **F-3** WITHDRAWN, agreeing with the provisional proposal. Holmes, Moriarty, and the front office EXECUTED `greet --nope` as exit 3, one `startup.failed` line, empty stdout, no receipt, no `inv`.
- **F-4** WITHDRAWN, agreeing with the provisional proposal. README L62 documents the pre-bootstrap check and exit 3. Execution matched.

## Findings used for repairs

Global IDs from the provisional file. Local mapping retained.

### F-5 — supplied `inv` undocumented by the program

Local: W-F-1, H-F-1, M-F-1. CONFIRMED. MODERATE. REQUIRED_REPAIR.

Reader: a consumer or operator following `examples/hello/typescript/README.md`, including the copy Listing 2 places in the consumer directory, who needs to recompute or explain `inv` on a successful greet receipt.

Wrong action: treat `inv` as opaque, or rebuild it from raw argv, so `greet` and `greet --name world` look like different questions even though both resolve to target `world`.

Contract: spec §2.2, "a program that supplies `inv` MUST document its derivation and its scope"; case acceptance criterion "Spec §2.2: a supplied inv is derived from the normalised interpretation and documented."

Runtime identity on probed success paths matched the writer derivation. The defect is the missing program documentation, not a wrong digest.

### F-6 — example page under-describes the focused test

Local: W-F-2, H-F-2. CONFIRMED. LOW. FOLLOW_UP.

README L78 still says the test runs `greet` and `--schema` and doctors both. The test also runs `greet --nope` and does not doctor that rejection. The same page's earlier paragraph already documents the CLI rejection. No recorded contract requires that closing sentence to inventory every assertion.

### F-7 — PR description omits the shipped rejection contract

Local: W-F-3. CONFIRMED. LOW. FOLLOW_UP.

PR 664 body still describes the original packed-install plan. CHANGELOG and the example page disclose exit 3. A maintainer who reads only the PR body is incompletely informed; the diff, CHANGELOG, and README carry the contract.

## Repair Menu

Ordered by impact and decision necessity, then yield per effort. All proposals are PROPOSED. None has been applied or checked on a repaired head.

### W-R-1 — Document `inv` derivation and scope on the example page

- Finding IDs: F-5
- Type: DOC
- Audience: consumers following the example README, including the Listing 2 copy; operators and receipt readers of a successful greet
- Scope: THIS_CHANGE
- Disposition: REQUIRED_REPAIR
- Effort: under an hour; README only, unless CHANGELOG is updated in the same pass
- Dependencies: none. If W-R-2 is taken, do it in the same README edit.
- Concrete edit: in `examples/hello/typescript/README.md`, after the rejection paragraph at L62, add a self-contained statement of derivation and scope. Proposed text, which must be re-checked against a recomputed receipt after editing:

  Successful `greet` runs supply `inv`. It is SHA-256, hex, over the canonical JSON of `{ tool, v, command, resolved, inputs }`, with object keys sorted, no whitespace, and UTF-8 bytes, as the `parley-vous` writer computes it. For this tool, `tool` is `hello-typescript`, `v` is `0.1.0`, `command` is `greet`, `resolved` is `{ "command": "greet", "target": <target> }` after the default `world` is applied, and `inputs` is empty. `inv` therefore identifies that greet question, not the working directory or the run. `greet` and `greet --name world` share one `inv`. A rejected call writes no receipt and supplies no `inv`.

  Optional companion sentence: the writer's full derivation, including redaction and declared inputs, is in `packages/parley-vous/README.md` under "How this package derives `inv`". That pointer is extra. The self-contained paragraph is the repair, because the copied example does not carry the package README.

  Also replace the current L62 "so" clause so it does not imply that applying the default is why a rejected call lacks `inv`. Rejection supplies no `inv` because the call never starts a run.

- Rationale: F-5 is the remaining REQUIRED_REPAIR on a named acceptance criterion. The reader and wrong action are named above.
- Acceptance check: the example page states derivation and this tool's scope without requiring another file; a successful `greet --name world` receipt `inv` recomputes from the documented preimage; `greet` and `greet --name world` still share that `inv`; a rejected greet still has no `inv`.
- Validation: PROPOSED. Not applied. Not executed on a repaired head.
- Limits: discovery `--schema` / `--help` also supply `inv` with a different `resolved`. The proposed paragraph documents greet. If the page later claims discovery identity, that scope must be added. Node writer bytes were not separately recomputed in the sibling inquiries.

### W-R-2 — Align the README test-inventory sentence

- Finding IDs: F-6
- Type: DOC
- Audience: consumers and maintainers who treat README L78 as the inventory of `scripts/hello-typescript.test.ts`
- Scope: FOLLOW_UP
- Disposition: FOLLOW_UP
- Effort: minutes, same file as W-R-1
- Dependencies: none. Best done with W-R-1.
- Concrete edit: change L78 so it says the test also runs a rejected `greet` and requires startup failure, and that the doctor checks named on that page are the successful `greet` and `--schema` runs.
- Rationale: the current sentence is stale. It is not a required repair under the adverse-consequence rule.
- Acceptance check: L78 matches the test's greet, rejected greet, and `--schema` steps.
- Validation: PROPOSED.
- Limits: style-only expansion of flag lists is out of scope.

### W-R-3 — Update the PR 664 description

- Finding IDs: F-7
- Type: PR_BODY
- Audience: maintainers deciding merge from the pull-request description
- Scope: FOLLOW_UP
- Disposition: FOLLOW_UP
- Effort: minutes
- Dependencies: none
- Concrete edit: add that a rejected `greet` is checked before the bootstrap line and exits 3, and that the example supplies `inv` from the defaulted resolved target. Do not claim GREEN CI unless CI has been observed.
- Rationale: incomplete public summary. CHANGELOG and the example page already disclose the rejection contract.
- Acceptance check: the PR body no longer describes only the original plan.
- Validation: PROPOSED. This recall does not edit the pull request.
- Limits: PR-body repair is not a substitute for W-R-1.

### W-R-4 — Extend the focused test for documented rejection and default identity

- Finding IDs: none required. Coverage follow-up from F-3 withdrawal and F-5's runtime half, which already holds.
- Type: TEST
- Audience: maintainers
- Scope: FOLLOW_UP
- Disposition: FOLLOW_UP
- Effort: small addition to the existing packed-artifact test
- Dependencies: packed consumer already built by that test
- Concrete edit: after the existing `greet --nope` block, also run `greet --name` and require exit 3, empty stdout, one `startup.failed` line, and no new receipt. Also run `greet` with no `--name` and require `resolved.target` `world` and the same `inv` as `greet --name world`.
- Rationale: the README already claims `--name` with no target; the maintained test currently checks only `--nope`. Defaulting is the §5 half of F-5's companion runtime claim.
- Acceptance check: the new assertions fail if `--name` with no target bootstraps or records `world`, and fail if default `greet` and `greet --name world` diverge in `inv`.
- Validation: PROPOSED. Not extracted, not mutation-calibrated, not a maintained test yet.
- Limits: one extra argv is not the whole parser surface.

No CHANGELOG repair is required for F-5. Issue #217 asks CHANGELOG to document the example, which Unreleased already does. Adding the `inv` derivation to CHANGELOG would duplicate the program page; the spec obligation sits on the program documentation.

No CODE repair. Sibling executions did not land a runtime §3.2 or §5 defect on this head.

## Path this recall would name, without issuing a decision

If the front office adopts F-5 as REQUIRED_REPAIR, READY would still need W-R-1 completed and checked on the repaired head. W-R-2, W-R-3, and W-R-4 are batched follow-ups. F-2 remains a batched follow-up. Open CRITICAL or HIGH findings: none in the provisional set.

This recall does not issue READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED.

## Probe Triage

Every material probe is assigned one destination. Destinations that name a maintained test remain PROPOSED until the extracted test is written and calibrated. Mutation calibration was not performed in this case.

Checked for each: PROMOTE, MINIMIZE_THEN_PROMOTE, RETAIN_IN_SPECIALIZED_SUITE, ARCHIVE.

### W-P-1 — Focused packed-artifact test replay

- Originating attempt/artifacts: Holmes H-A-1 `evidence/holmes/checks/hello-typescript.test.replay.*`; Moriarty M-A-2; front office `evidence/front/hello-typescript.test.exit` = 0
- Intended contract: issue #217 packed build, run, doctor; delta rejection assertions
- Disposition: PROMOTE
- Rationale: `scripts/hello-typescript.test.ts` is already the maintained test expressing that contract. The case replays are evidence, not a new suite. Four-way check: RETAIN is unnecessary; MINIMIZE is unnecessary; ARCHIVE would hide that the contract already has a maintained home.
- Proposed suite/budget: existing `bun test scripts/hello-typescript.test.ts`, 90s
- Linked repairs: none required
- Validation and remaining work: already maintained. This recall did not mutation-calibrate it. The test still omits `--name` with no target, receipt-directory listing after rejection, and default-versus-explicit `inv`. Those gaps are W-P-2 and W-P-3, not a reason to demote the existing test.

### W-P-2 — `greet --name` with no target

- Originating attempt/artifacts: Holmes H-A-3 `reject-name-missing`; Moriarty M-A-7 `cli/greet-name-missing/`; front office `evidence/front/cli-probes/greet-name-missing/exit` = 3
- Intended contract: spec §3.2 and README L62, `--name` with no target is a startup failure
- Disposition: MINIMIZE_THEN_PROMOTE
- Rationale: the maintained test currently uses only `greet --nope`. The README names this second case. A one-argv addition is the minimal regression. PROMOTE of the raw multi-argv probe would keep investigative breadth. RETAIN is heavier than needed. ARCHIVE would leave the documented case untested.
- Proposed suite/budget: add to `scripts/hello-typescript.test.ts` inside the existing packed consumer, same 90s budget if the extra spawn stays cheap
- Linked repairs: W-R-4
- Validation and remaining work: oracle is exit 3, empty stdout, one `startup.failed`, no new receipt, from §3.2 and the README, not from `parseTarget`. Setup failure must stay distinct from that diagnostic. Not validated. Not mutation-calibrated.
- Oracle independence: the contract is startup failure before bootstrap, not a particular problem string.

### W-P-3 — Default greet shares resolved target and `inv` with `greet --name world`

- Originating attempt/artifacts: Holmes H-A-2 / E-H-13 / E-H-14 `recompute-inv.results.json`; Moriarty M-A-6 and M-A-8 `cli/summary.json`, `cli/inv-recompute.json`
- Intended contract: spec §5 resolved after defaults; spec §2.2 `inv` from the normalised interpretation
- Disposition: MINIMIZE_THEN_PROMOTE
- Rationale: the maintained test checks `resolved.target` `world` only for `greet --name world`. It does not run default `greet`, and it does not compare the two `inv` values. The minimal regression is two successful greets and equality of `resolved` and `inv`. `--name=world`, omitted command, and Ada are useful siblings; they need not all enter the hello test. Package `inv` tests already cover the writer derivation, so a specialized suite is not required for this example. ARCHIVE would drop a contract the acceptance criteria name.
- Proposed suite/budget: same focused test
- Linked repairs: W-R-1 acceptance check; W-R-4
- Validation and remaining work: oracle is equal resolved question ⇒ equal `inv`, from §2.2, not from a pinned digest copied out of this probe. Recompute with `computeInv` is optional strengthening. Not validated. Not mutation-calibrated.
- Limits: Holmes and Moriarty recomputed with the candidate writer; that is producer agreement, not an independent SHA-256 reimplementation.

### W-P-4 — Doctor on rejected streams

- Originating attempt/artifacts: Moriarty M-A-7 `cli/greet-nope/doctor.stdout` `passed: true`, receipt lines 0; Holmes H-A-3 listed receipts and did not doctor every rejection
- Intended contract: spec §3.2 startup-failure shape, as the doctor judges it
- Disposition: ARCHIVE
- Rationale: issue #217's doctor acceptance is the successful run's stdout, stderr, and receipt, already in the maintained test. Doctoring a receipt-less startup failure is a useful investigative check and passed here. Promoting it would widen the hello test beyond the issue's named doctor path. RETAIN_IN_SPECIALIZED_SUITE is unnecessary: doctor tests already exist for startup fixtures. MINIMIZE_THEN_PROMOTE would be justified only if a later finding showed the doctor rejecting a conforming hello startup failure; that was not observed.
- Linked repairs: none
- Validation: N/A, archived as investigative evidence
- Remaining work: none for this decision

### W-P-5 — README listings 1–4 consumer journey

- Originating attempt/artifacts: front office `evidence/front/readme-listings/`; listing1–4 exit 0; listing4 doctor passed. Holmes and Moriarty used the test pack path, not listing 1 `prepack`. Front office listing 1 is the listing path. A failed-setup-1 directory is preserved beside the successful listings.
- Intended contract: a consumer can follow the example page
- Disposition: ARCHIVE
- Rationale: this is a one-shot consumer replay for F-1 withdrawal, not a maintained listing harness. PROMOTE would invent a new suite. The focused test already covers packed install, build, run, and doctor by a different pack command. Keep the listing artifacts as case evidence.
- Linked repairs: none
- Validation: N/A
- Remaining work: if listings change with W-R-1, re-read the page; re-running listings is a later check, not a new suite.

### W-P-6 — `bun run check` and `bun run typecheck`

- Originating attempt/artifacts: Holmes H-A-5; Moriarty M-A-3, M-A-4; front office `bun-check.exit` and `bun-typecheck.exit`
- Intended contract: repository local gate named in the case budget
- Disposition: ARCHIVE
- Rationale: these are repository commands, already maintained. The case runs are investigative evidence. Note the coverage limit: neither command walks or typechecks `examples/hello/typescript`.
- Linked repairs: none
- Validation: N/A

### W-P-7 — Discovery `--schema` / `--help`

- Originating attempt/artifacts: Holmes H-A-4; Moriarty M-A-12, M-A-14; focused test already runs `--schema` and doctors it
- Intended contract: spec §§4.1–4.2 discovery still works after the argument-check move
- Disposition: PROMOTE
- Rationale: the maintained test already expresses `--schema` discovery and doctor. Extra `--help` probes stay archived beside that. No new test. `--help` omitting `--name` was not raised as a finding; spec §4.2 does not require a flag manual.
- Linked repairs: none
- Validation: existing test, not re-calibrated here

### W-P-8 — Flag-like `--name --nope`

- Originating attempt/artifacts: Holmes H-A-3 observation; Moriarty M-A-13
- Intended contract: none claimed by the README
- Disposition: ARCHIVE
- Rationale: ordinary next-token parsing. Not a defect. Not a regression to promote.
- Linked repairs: none

### W-P-9 — Identity and digest pins

- Originating attempt/artifacts: Moriarty M-A-1; Holmes digest check; Watson first-deposition rehash
- Intended contract: sealed basis
- Disposition: ARCHIVE
- Rationale: case setup, not a product test. Faulty first identity shell in Moriarty's inquiry is archived with that correction.
- Linked repairs: none

### W-P-10 — Faulty example `tsc` probes

- Originating attempt/artifacts: Moriarty M-A-15 `example-tsc.exit` = 1; consumer `bun-types` failure
- Intended contract: example TypeScript compiles
- Disposition: ARCHIVE
- Rationale: faulty setup. Workspace example dir lacked installed `parley-vous`. Packed consumer lacked `bun-types`. Neither is diagnostic RED. Correction retained in Moriarty testimony.
- Linked repairs: none. Root typecheck still does not include the example; that remains a coverage limit, not a promoted test from these faulty runs.
- Validation: faulty probes cannot establish a product regression

### W-P-11 — Holmes first focused-test wrapper

- Originating attempt/artifacts: `evidence/holmes/checks/hello-typescript.test.first-run-note.md`
- Intended contract: focused test exit capture
- Disposition: ARCHIVE
- Rationale: zsh `status` wrapper failure after Bun already showed 2 pass. Replay exited 0. Faulty setup, not a product failure.
- Linked repairs: none

### W-P-12 — From-head defaulting comparison

- Originating attempt/artifacts: Moriarty M-A-18; from-head source showing `resolved` substituted `world` on parse failure
- Intended contract: current head must not record the successful default on a rejected call
- Disposition: ARCHIVE
- Rationale: origin evidence for the withdrawn F-3. Current-head rejection probes are the live contract. Rebuilding the from-head binary was not done and is not required to keep F-3 withdrawn on this head.
- Linked repairs: none

### W-P-13 — Identity interrupt

- Originating attempt: Moriarty M-A-17 NOT_ATTEMPTED
- Disposition: ARCHIVE
- Rationale: no probe artifact. Untested interrupt remains a coverage limit, not a test destination.

### W-P-14 — Extra rejection argv (`--name=`, extra positional, omitted-command unknown)

- Originating attempt/artifacts: Holmes H-A-3; Moriarty M-A-7
- Intended contract: spec §3.2 startup failure for usage errors before bootstrap
- Disposition: ARCHIVE
- Rationale: same contract as W-P-2 and the existing `--nope` assertion. After W-P-2, further argv belong in investigative evidence unless a later defect appears. RETAIN_IN_SPECIALIZED_SUITE would overbuild a hello example. MINIMIZE is already W-P-2 for the README's second named case.
- Linked repairs: none

## Batched follow-ups

- W-R-2 / F-6
- W-R-3 / F-7
- W-R-4 / W-P-2 / W-P-3
- F-2 substring schema checks

These do not replace W-R-1.

## Limits

- No new execution in recall. Runtime statements about this head are REPORTED from Holmes, Moriarty, and front-office artifacts I sampled.
- DELTA_ANCESTOR coverage limits from the first deposition still stand.
- Proposed repairs are PROPOSED. Wording of W-R-1 must be checked against a repaired page and a recomputed `inv`.
- I did not mutation-calibrate any test.
- Full `bun test` and CI were not used as oracles.
- This report does not issue the case decision.
- The frozen first deposition was not altered.

The success path can be followed. The identity it prints still needs a sentence a copied example can keep.
