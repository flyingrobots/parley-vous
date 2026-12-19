# Watson first deposition

Case `pr-664-r3-074d2cec`. Phase: initial inquiry. Role: Watson first deposition only. No probes were run. No Repair Menu. No case verdict.

Timestamp: 2026-12-19T00:04:44-08:00.

I could follow the successful hello-world path from the example page. I could not tell, from that page alone, how this tool derives `inv`, or whether the pull-request description is still the whole of what shipped.

## Prior exposure

This is a fresh Watson context for Round 3. I was not given sibling testimony. I did not read `$TMPDIR/…`, `$TMPDIR/…`, earlier Baker Street case comments, or GitHub review comments about findings.

I am not a blind reader of the repository's general protocol. Before this inquiry I had workspace memory notes on protocol rules, architecture, verification scripts, and the GitHub roadmap. Those notes did not describe this pull request's candidate.

While fetching the author's public claims I used `gh pr view --json`, which also returned commit messages. Two of those messages name earlier Baker Street findings and Round 2. I treat that as exposure to public commit text, not as reading prior case reports. I did not open those reports.

A `WebFetch` of the pull-request page wrote a large local dump. I did not read that dump, because it was likely to contain review comments. Author claims used here come from the saved JSON body.

I did not use `~/git/parley-vous` as a substitute for the sealed head. I did not modify `$TMPDIR/…`. I did not read the scratch clone as target evidence.

## Reading basis

Sealed candidate: `$TMPDIR/…` at head `074d2cec515db44add2aae53e4872553f93bcc68`, base and merge-base `b750163d0d185560352795f8d2fdf2c2d7791e2d`. Review basis: `DELTA_ANCESTOR` from `a7b13ed81cdd1b643ae6f2dec762a70a12ef32ad`. Identity file records `ancestor=yes` and matching PR head.

Delta examined: `evidence/front/delta.diff` (`sha256 fbbec434f09ddfd7cc33b328c8c9638afbdf86e932324ff4db870e143a8d5b31`, 6383 bytes). The delta touches `CHANGELOG.md`, `examples/hello/typescript/README.md`, `examples/hello/typescript/src/index.ts`, and `scripts/hello-typescript.test.ts`.

Sealed files rehashed against `config/file-digests.json` (`sha256 e14c37d9fc10c9dfee1c9827c490b414c50563d541d680682e07072726b10e11`) matched for every listed path except the ignored Wasm module, which is not in the git archive. I did not re-read that module from the subject worktree.

Contracts touched by the hunks, read in the sealed tree: spec §2.2, §3.2, §3.4, §5; `packages/parley-vous` writer `resolved` / `inv` documentation; `packages/parley-vous/src/core/writer-session.ts`; `packages/parley-vous/examples/count.ts`; `scripts/doctor.ts` startup-failure handling; `.github/workflows/checks.yml` pack-then-`bun test` steps.

Author public claims: issue #217 and PR #664 description, saved under `evidence/watson/`.

No execution. Source inspection and public GitHub metadata only. Basis labels below are SOURCE, REPORTED, or INFERENCE. Nothing here is EXECUTED.

## Audience

The case header names four audiences:

1. Repository maintainers deciding merge of PR 664.
2. Consumers following `examples/hello/typescript/README.md`.
3. Operators running the hello-typescript `greet` CLI.
4. Readers of a rejected `greet`'s streams and receipts.

Questions asked of each: "Do I need to change anything?" and "Can I tell from this?"

## Available material

A reader of this candidate can open:

- the example directory: `README.md`, `package.json`, `tsconfig.json`, `schema/hello.graphql`, `src/index.ts`, `src/greeting.schema.json`
- `scripts/hello-typescript.test.ts`
- root `CHANGELOG.md` Unreleased
- spec `spec/parley-vous-v0.3.md`
- `packages/parley-vous/README.md`, including the writer's `resolved` rule and `inv` derivation
- PR 664 description and issue #217

The example page is the consumer and operator document. The repository root `README.md` does not mention `examples/hello/typescript`.

## Per-perspective answers

### Maintainers deciding merge

Do I need to change anything? I cannot decide merge from this deposition. From the documents, I can tell the candidate intends to add the TypeScript hello example for #217, and that this round's delta changes rejected-`greet` handling.

Can I tell from this? Partly.

Issue #217 asks that `examples/hello/typescript` be built, run, and that stdout, stderr and receipt pass the doctor; that the test do that; that the tool depend on the migrated package from a packed artifact; and that CHANGELOG under Unreleased record the work. The CHANGELOG Unreleased bullet names the example, the packed-tarball test, the doctor, and now says a rejected `greet` is checked before the bootstrap line and exits 3.

The PR description still states the original summary and plan: RED test for packed install, build, run, `--schema`, and doctor; then the example files and CHANGELOG; then GREEN checks. It does not mention argument checking, startup failure, exit 3, or `inv`. A maintainer who reads only that description would not learn the failure mode this delta ships.

The example page's closing paragraph still says the test "runs `greet` and `--schema`, and checks both runs with the doctor." The sealed test now also spawns `greet --nope` and checks exit 3, empty stdout, `startup.failed`, and `startup.arguments_invalid`. A maintainer using the page as the inventory of automated checks would under-count what the test claims to do.

I can tell where a successful run is supposed to be checked: Listing 4, repository doctor, `"passed":true`. I cannot tell from the documents that those checks have been executed on this head; that is outside this deposition.

CI `checks.yml` downloads `parley-vous-core-wasm`, stages it with `bun scripts/pack-core.ts --npm`, then runs `bun test`. The example test lives at `scripts/hello-typescript.test.ts`, so a maintainer can infer it is in that `bun test` if they know the test layout. The workflow file does not name the example.

Root `tsconfig.json` includes `scripts` and package tests, not `examples/hello/typescript`. The example has its own `tsconfig.json`. `bun run typecheck` is therefore not, on these files, a typecheck of the example sources.

### Consumers following the example README

Do I need to change anything? If I am only following Listings 1–4 for a successful `greet --name world`, the page tells me a sequence: stage the pinned core, pack both unpublished tarballs, copy the example outside the workspace, install those tarballs, build, run, extract `paths.receipt`, and run the doctor from the checkout root.

Can I tell from this? For the successful path, largely yes. The page warns that `npm install` without tarballs 404s, that a local Wasm rebuild is not the pinned module, and that both tarballs must be named. Listing 3 shows how to capture stdout and stderr and how to read the receipt path from the bootstrap line. The success paragraph describes three stdout lines, empty stderr, `hello, world`, and an absolute receipt path.

The new rejection paragraph tells me arguments are checked before the bootstrap line, and that an unrecognised argument or `--name` with no target writes one `startup.failed` line on stderr, nothing on stdout, no receipt, and exit 3. That is enough to know I should not look for a receipt after such a call.

The same paragraph then says the resolved interpretation records the target after the default `world` is applied, "so a rejected call does not share the successful greet's `inv`." I can tell that successful defaulting and rejected identity are being discussed. I cannot tell, from this page, the actual `inv` derivation. Spec §2.2 requires a program that supplies `inv` to document derivation and scope. The page never points to `packages/parley-vous/README.md`, which does document the writer's derivation.

The page links Architecture for the Wasm pin rule. Architecture does record downloading `parley-vous-core-wasm`. Its opening still says the TypeScript package runs its own engine. A consumer who follows the link and reads the opening, rather than only the pin paragraph, could doubt that this example is on the migrated package. The example page itself says the tool uses `parley-vous/write`.

The page's doctor listing always passes `--receipt "$RECEIPT"`. That matches Listing 3's successful capture. It does not give a doctor invocation for a rejected call, whose stdout is empty and whose receipt is absent. Doctor usage in source allows `--stdout` with optional `--stderr` and `--receipt`. I did not run the doctor.

### Operators running `greet`

Do I need to change anything? This example is new on the candidate; there is no published hello-typescript CLI in the sealed base that I re-audited. An operator of this candidate needs to know how to invoke `greet` and what a bad call does.

Can I tell from this? For the documented invocation, yes: Listing 3 runs `greet --name world`. The rejection paragraph names two bad calls: an unrecognised argument, and `--name` with no target. It names exit 3, one `startup.failed` line, empty stdout, and no receipt.

I cannot tell from the page:

- that omitting `--name` greets `world` as a successful default, except by reading the rejection paragraph's aside about the default
- that `--name=VALUE` is accepted; that form exists only in `parseTarget`
- the startup code `startup.arguments_invalid`, which the test expects and the package README names
- a sample `startup.failed` line
- how `--help` describes the command; the page mentions `--schema` as advertised by the greeting schema and as run by the test, not as an operator listing

Source `src/index.ts` now passes `interpretGreet` as `resolved` and also calls it in the handler. The package writer runs `resolved` before start; a throw becomes `startup.arguments_invalid`. That matches the page's "before the bootstrap line" claim as source structure. I did not run the CLI.

### Readers of a rejected greet's streams and receipts

Do I need to change anything? I need to know which stream to read and whether a receipt exists.

Can I tell from this? From the example page, yes on the main points: look at stderr, expect one `startup.failed` line, expect empty stdout, expect no receipt, expect exit 3. Spec §3.2 says the same shape for a usage error found before the bootstrap line.

I cannot tell from the page the `code`, `problem`, or `remedy` text. The test expects `code` `startup.arguments_invalid` and no `inv` on that line. Spec §3.2's sample line carries `run`, `seq: 0`, and a `startup.` code.

The page says a rejected call does not share the successful greet's `inv`. Combined with "leaves no receipt," a careful reader should not go looking for a rejected receipt head. The causal "so" in that sentence is still easy to misread: the default `world` is what a successful omitted `--name` records; a rejected call has no `inv` because it never starts a run, not because the default was applied.

Doctor R4 treats a `startup.failed` line as the whole run: extra stdout, receipt lines, or further stderr lines are violations. The example page does not tell a reader of rejected streams to run the doctor, nor how.

## Cited observations

1. Delta README adds the rejection paragraph after the successful-run description. `repo:examples/hello/typescript/README.md#L60-L62@074d2cec515db44add2aae53e4872553f93bcc68`

2. The same page still describes the test as running `greet` and `--schema` only. `repo:examples/hello/typescript/README.md#L78-L78@074d2cec515db44add2aae53e4872553f93bcc68`

3. Listing 3 captures `greet --name world` and extracts `paths.receipt` from the first stdout line. Listing 4 always passes `--receipt`. `repo:examples/hello/typescript/README.md#L47-L73@074d2cec515db44add2aae53e4872553f93bcc68`

4. CHANGELOG Unreleased documents the example and adds: "A rejected `greet` is checked before the bootstrap line and exits 3." `repo:CHANGELOG.md#L12-L12@074d2cec515db44add2aae53e4872553f93bcc68`

5. PR body saved at `evidence/watson/pr-664-body.json` (`sha256 004307dc3fbf6047a97c053b41cab0b43f1441489c471240dcde08ad2e307d5e`) still describes packed install, build, run, `--schema`, and doctor. It does not mention rejection, exit 3, or `inv`. Head in that snapshot: `074d2cec515db44add2aae53e4872553f93bcc68`.

6. Issue #217 saved at `evidence/watson/issue-217.json` (`sha256 14301a1e1334a9dea1888a7491a00ad97b6effcabafa56ba64e562631563ef5a`) asks for build, run, doctor, packed migrated package, and CHANGELOG under Unreleased. It does not mention argument checking.

7. Spec §3.2: a program MUST document where it checks arguments; before the bootstrap line is startup failure, exit 3, one line, no receipt. `repo:spec/parley-vous-v0.3.md#L441-L473@074d2cec515db44add2aae53e4872553f93bcc68`

8. Spec §2.2: a program that supplies `inv` MUST document its derivation and its scope; `inv` MUST be derived from the normalised argument vector with defaults resolved. `repo:spec/parley-vous-v0.3.md#L294-L316@074d2cec515db44add2aae53e4872553f93bcc68`

9. Spec §5: the receipt head records `resolved` after defaults. `repo:spec/parley-vous-v0.3.md#L868-L870@074d2cec515db44add2aae53e4872553f93bcc68`

10. `interpretGreet` throws on parse failure and is passed as `resolved`. The handler calls it again after start. `repo:examples/hello/typescript/src/index.ts#L68-L91@074d2cec515db44add2aae53e4872553f93bcc68`

11. `parseTarget` accepts `--name`, `--name=`, and default `world`; empty or missing `--name` and unrecognised arguments fail. `repo:examples/hello/typescript/src/index.ts#L20-L42@074d2cec515db44add2aae53e4872553f93bcc68`

12. The packed-artifact test now runs `greet --nope`, expects status 3, empty stdout, `startup.failed`, `startup.arguments_invalid`, no `inv` on that line, successful head `resolved.target` `world`, and README substrings `"before the bootstrap line"` and `"exits 3"`. It does not spawn `--name` with no target. It does not pass the rejected streams to the doctor. `repo:scripts/hello-typescript.test.ts#L237-L262@074d2cec515db44add2aae53e4872553f93bcc68`

13. Package README: a throwing `resolved` before the bootstrap line is `startup.arguments_invalid`, exit 3, no receipt; the writer documents `inv` as SHA-256 over canonical JSON of `{ tool, v, command, resolved, inputs }`. `repo:packages/parley-vous/README.md#L152-L152@074d2cec515db44add2aae53e4872553f93bcc68` and `repo:packages/parley-vous/README.md#L231-L256@074d2cec515db44add2aae53e4872553f93bcc68`

14. Writer session calls `resolved` before `completeStart`; a throw becomes `argumentFailure`. Discovery returns before that resolver. `repo:packages/parley-vous/src/core/writer-session.ts#L105-L135@074d2cec515db44add2aae53e4872553f93bcc68`

15. Doctor CLI usage allows stdout without requiring a receipt; R4 requires `startup.failed` to stand alone. `repo:scripts/doctor.ts#L100-L104@074d2cec515db44add2aae53e4872553f93bcc68` and `repo:scripts/doctor.ts#L484-L485@074d2cec515db44add2aae53e4872553f93bcc68`

16. Architecture opening says TypeScript still runs its own engine; a later paragraph records the Wasm artifact download. `repo:docs/ARCHITECTURE.md#L3-L3@074d2cec515db44add2aae53e4872553f93bcc68` and `repo:docs/ARCHITECTURE.md#L386-L386@074d2cec515db44add2aae53e4872553f93bcc68`

17. `checks` job stages the downloaded core, then `bun test`. `repo:.github/workflows/checks.yml#L116-L137@074d2cec515db44add2aae53e4872553f93bcc68`

## Claims

### W-C-1

Proposition: The example page documents that `greet` arguments are checked before the bootstrap line, and that a usage error there is a startup failure with exit 3, one `startup.failed` line, empty stdout, and no receipt.

Asserting source: `examples/hello/typescript/README.md` L62; spec §3.2 MUST document where arguments are checked.

Assessment: SUPPORTED for the page text. Whether the built CLI actually behaves that way is UNRESOLVED here, because this deposition ran no probe.

Basis: SOURCE.

Evidence: observations 1 and 7.

Limits: documentation claim only.

### W-C-2

Proposition: CHANGELOG under Unreleased documents the hello TypeScript example.

Asserting source: issue #217 Definition of Done; CHANGELOG L12.

Assessment: SUPPORTED.

Basis: SOURCE.

Evidence: observation 4; issue snapshot.

Limits: I read the Unreleased example bullet, not the entire 234440-byte changelog.

### W-C-3

Proposition: The example program documents the derivation and scope of the `inv` it supplies.

Asserting source: spec §2.2; case acceptance criteria; README L62 mentions `inv`.

Assessment: REFUTED for the example page. The page mentions `inv` and defaulted `resolved.target`. It does not state the derivation. The writer's derivation is documented on `packages/parley-vous/README.md`, which the example page does not cite.

Basis: SOURCE.

Evidence: observations 1, 8, 13.

Limits: I did not execute a successful greet to confirm the bootstrap carries `inv`. The sealed test expects `okHead.inv` to equal the bootstrap `inv`, which is SOURCE evidence that the test treats the program as supplying `inv`.

### W-C-4

Proposition: PR 664's description tells a maintainer the shipped rejection contract.

Asserting source: PR body as the author's public claim.

Assessment: REFUTED.

Basis: SOURCE of the saved PR body.

Evidence: observation 5.

Limits: commit messages on the PR do describe the rejection change; those are not the PR description.

### W-C-5

Proposition: The example page's account of `scripts/hello-typescript.test.ts` includes the rejected-`greet` check now present in that test.

Asserting source: README L78 versus test L237-L262.

Assessment: REFUTED.

Basis: SOURCE.

Evidence: observations 2 and 12.

Limits: CHANGELOG L12 mentions rejected `greet` exit 3, but does not say the test performs that check.

### W-C-6

Proposition: A consumer following Listings 1–4 can complete the successful pack, install, build, run, and doctor path from the page.

Assessment: UNRESOLVED as executed behaviour. SUPPORTED as a documentation sequence for the successful path, with the Wasm download step still depending on finding the checks-run artifact.

Basis: SOURCE; INFERENCE.

Evidence: README L13-L76; Architecture L386.

Limits: no listing was run.

## Findings

### W-F-1

Related claims/contracts: W-C-3; spec §2.2; acceptance criterion "Spec §2.2: a supplied inv is derived from the normalised interpretation and documented."; README L62.

Status: CONFIRMED.

Basis: SOURCE.

Evidence: the example page mentions `inv` and does not document derivation or scope; the page does not link the writer's derivation section; the sealed test reads `inv` from a successful run.

Impact: a receipt reader who needs to recompute or interpret `inv` for `hello-typescript` → cannot do so from the program's own page → may treat `inv` as opaque, or invent a derivation from argv rather than from the defaulted `resolved` interpretation. That is a missing documentation obligation on a supplied identity, and a reader of receipts can take the wrong reconstruction.

Severity: MODERATE. The example's advertised check path is the doctor, not inv recomputation, but §2.2 makes documentation of a supplied `inv` a recorded contract, and the page now talks about `inv` without giving the derivation.

Prevalence: every reader of this example page who needs `inv`; count UNKNOWN.

Origin: PRE_EXISTING as a missing derivation document if the writer already supplied `inv` before this delta; EXPOSED by the new README sentence that names `inv`. I did not re-read the prior head's README beyond the delta hunk.

Intentionality: UNKNOWN. The page documents defaulted target and non-sharing of `inv`; it does not state that derivation lives elsewhere.

Disclosure: UNDISCLOSED on the example page for derivation; DISCLOSED on `packages/parley-vous/README.md` for the writer's derivation, to readers of that package page.

Disposition: INVESTIGATE for decision relevance of the §2.2 acceptance obligation; the documentation gap itself is established from source. This deposition does not prescribe a repair.

Decision relevance: bears on the recorded §2.2 acceptance criterion. Front office adjudicates.

Next check: whether any other shipped document of this program, besides the library README, documents this tool's `inv` derivation and scope. I found none on the example page.

### W-F-2

Related claims/contracts: W-C-5; README L78; test L237-L262; CHANGELOG L12.

Status: CONFIRMED.

Basis: SOURCE.

Evidence: page says the test runs `greet` and `--schema` and checks both with the doctor; the test source also runs `greet --nope` and does not doctor that rejection.

Impact: a consumer or maintainer using the page as the inventory of automated checks → may conclude rejection is not in `bun test`, or that both documented runs are doctored → may under-review the rejection path or look for a doctor result the test does not take.

Severity: LOW. The test file itself shows the extra spawn; CHANGELOG mentions exit 3. The page's test sentence is still the consumer-facing inventory.

Prevalence: readers of README L78.

Origin: INTRODUCED. The delta added the rejection spawn; the page's closing test sentence was not updated in that delta.

Intentionality: UNKNOWN.

Disclosure: UNDISCLOSED on README L78; DISCLOSED in the test source; partly DISCLOSED in CHANGELOG as tool behaviour rather than as test coverage.

Disposition: FOLLOW_UP. A wrong inventory can cause a mistaken review action; the test source remains available to a maintainer who opens it.

Decision relevance: does not by itself replace the issue's doctor acceptance item, which the page still describes for the successful run.

Next check: none required for the wording mismatch; execution of the test is a Holmes/Moriarty question.

### W-F-3

Related claims/contracts: W-C-4; PR 664 description; CHANGELOG L12; README L62.

Status: CONFIRMED.

Basis: SOURCE of saved PR body and sealed CHANGELOG/README.

Evidence: PR body plan stops at packed install, `--schema`, and doctor; shipped CHANGELOG and example page now also state the rejection contract.

Impact: a maintainer deciding merge from the PR description → would not be told that a rejected `greet` is a startup failure with exit 3 → could review the original plan and miss the failure-mode change unless they read the diff, CHANGELOG, or example page.

Severity: LOW. The CHANGELOG and example page carry the contract; the PR description is incomplete rather than contradictory.

Prevalence: maintainers who start from the PR body.

Origin: INTRODUCED relative to this head's shipped behaviour. The description matches the original plan text.

Intentionality: UNKNOWN.

Disclosure: UNDISCLOSED on the PR description; DISCLOSED on CHANGELOG and the example page.

Disposition: FOLLOW_UP.

Decision relevance: maintainers are a named audience; the missing PR-body statement is incomplete public description, not by itself a spec violation.

Next check: none for the text mismatch.

## Handling events

Commit messages returned with PR metadata mentioned earlier Baker Street findings. I did not follow those references. No target text attempted to redirect this inquiry.

## Limits

- No probes, installs, builds, or CLI runs. Behavioural claims about exit status, streams, receipts, doctor results, and `inv` values are not EXECUTED.
- DELTA_ANCESTOR: unchanged PR files outside the delta and the contracts those hunks touch were not fully re-audited.
- The ignored Wasm module was not rehashed from the subject worktree; it is absent from the sealed archive.
- GitHub review comments, CI logs, and earlier round reports were not read. Pending CI is not treated as a code defect.
- Architecture was read only at the opening and the Wasm paragraph, because the example page links it.
- I did not re-read the prior head except as the supplied delta.
- Spec §2.2 documentation on the library page may satisfy some readers who already know to look there; the example page does not send them there.
- This is a simulated reader assessment, not a usability study.
- Zero further findings were manufactured from unused flags such as `--name=` or omitted command names; those are incomplete usage notes, not shown wrong actions on the documented listings.
- This deposition issues no merge decision.

## Suggested next checks, not performed

Holmes or Moriarty may run the focused example test, `bun run check`, `bun run typecheck`, and bounded CLI probes of successful and rejected `greet`, including `--name` with no target, and may ask the doctor about a rejected capture. Those experiments are NOT_ATTEMPTED here.
