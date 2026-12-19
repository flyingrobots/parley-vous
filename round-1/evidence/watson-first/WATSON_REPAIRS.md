# Watson recall — baker-680-r1

Same-context recall after the first deposition. I have now seen Holmes testimony, Moriarty testimony, and the provisional adjudication. This paper is a Repair Menu and Probe Triage. It is not the Agency decision. The frozen first deposition remains at `$TMPDIR/…` and was not rewritten.

The change is still a comment and a fixture on a sanity checkout that already requested full history. After the sibling inquiries I can tell more than I could on the first read: the YAML witness distinguishes an omitted or non-zero `fetch-depth`, and independent clones of this head show that a depth-1 tree cannot satisfy RLC-18b while a full tree can. I still cannot treat the fixture itself as having opened that checkout.

## Basis and exposure

| Field | Value |
| --- | --- |
| Case | baker-680-r1 |
| Timestamp | 2026-12-19T05:25:20-08:00, continued through this write |
| Phase | recall |
| Head | `76e5d1f225f0d9edd623205c69a1d2e9f92f3177` |
| Base | `7243fc48b55b0362a180f760a442feb9ad91cd95` |
| Reviewer basis | same context as the first deposition; sibling testimony now read |
| First deposition | `$TMPDIR/…`, SHA-256 `c9578a7cf979135b3110d252c49668008cb0665c98cac69972f06e585f2b4277`, 32046 bytes, left unchanged |
| Author overlap | I did not author the change |

Received and read:

- frozen first deposition
- `$TMPDIR/…` and selected files under `outputs/`
- `$TMPDIR/…` and selected files under `logs/` and `mutants/`
- `$TMPDIR/…`
- `$TMPDIR/…`
- sealed subject files for the fixture, workflow, RLC-18b, release test plan, and pull-request body snapshot

I did not edit `WATSON_FIRST.md`, the subject worktree, `$TMPDIR/…`, or `feat/470-sanity-fetch-depth`. I did not push or comment on GitHub. I ran no new product probes in recall. Executed results cited below are Holmes or Moriarty EXECUTED artifacts, which this paper treats as REPORTED sibling execution unless I inspected the saved output.

Subject HEAD after recall reading: `76e5d1f225f0d9edd623205c69a1d2e9f92f3177`, porcelain empty.

## What the first deposition left open

The first deposition said a maintainer could follow the change as a witness of an already full checkout, and could not tell from the fixture alone that the configured release checkout had provided pin history. It raised:

- W-F-1: fixture name and issue speech can be read as proving more than the fixture observes
- W-F-2: issue 470 still says to fetch history
- W-F-3: the new sanity comment names `bun test` and pin ancestry, not `generate:check`

It prescribed no repairs. Those IDs stay mapped to the provisional findings below.

## What sibling testimony adds

Holmes recorded zero confirmed product findings and left H-C-12, whether issue 470 acceptance is met, UNRESOLVED. Moriarty recorded one confirmed fixture-completeness finding, M-F-1, and no live checkout defect. The provisional adjudication maps those results to C-1 through C-12 and F-1 through F-5, and leaves C-11 UNRESOLVED pending this recall.

Inspected sibling outputs that matter for audience action:

- Holmes `outputs/release-test.exit` is 0; stderr shows the new test passed and `21 pass`.
- Holmes `outputs/mut-omit-pin-test.stderr` and Moriarty `logs/mut-omit-new-test.stderr`: omit sanity `fetch-depth` fails the new test with `Expected: 0`, `Received: undefined`, message `sanity checks out a clone with no pin history`. Three expects ran; the Git half did not.
- Holmes `outputs/mut-depth1-pin-test.stderr`: `fetch-depth: 1` fails with `Received: 1`.
- Holmes `outputs/probe-pin-ancestry.stdout`: depth-1 clone of this head lacks pin `83dd6931…` and ancestry exits 128; full clone has the pin and ancestry exits 0.
- Holmes `outputs/rlc-18b-shallow.stderr` and Moriarty `logs/rlc18b-shallow-clone.stderr`: RLC-18b fails with `pin.commit_missing`. Full-clone RLC-18b exits 0.
- Moriarty `logs/mut-second-checkout-new-test.stderr`: a later default checkout still leaves the new test passing.
- Moriarty `logs/mut-drop-yaml-new-test.exit` and `logs/mut-omit-and-drop-yaml-test.exit` are 0: the Git half does not observe the workflow.
- Moriarty `logs/mut-hide-rlc18b-new-fixture.exit` is 0: the fixture does not execute RLC-18b.
- Moriarty `logs/shallow-release-check-no-nm.stderr`: missing `ajv` is failed setup, later corrected.
- Moriarty mutant `result.json` files: `run_mutant.py` BLOCKED on LICENSE/NOTICE symlinks.
- Holmes `outputs/bun-test.exit` is 1. The case excludes a failure caused only by a missing `packages/parley-vous/core/parley-vous.wasm`.

REL-8's own test-plan sentence is part of the contract a maintainer already has: a release workflow cannot be run from a pull request, so `scripts/release.test.ts` holds workflow shape. Issue 470 still asks that a fixture or recorded staging run prove the configured checkout provides the history needed for pin ancestry checks, and that the witness distinguish the expected outcome.

## Audience check before "nothing to do"

### Pull request maintainers

Do they need to change the live sanity checkout? No. The sealed head still has one sanity `actions/checkout@v4` with `fetch-depth: 0`, and that setting was already on the base.

Do they need a required repair before this head can be judged? I do not establish one. The original finding asked for full history on that checkout. That configuration is present. The new fixture fails when that configuration is omitted or set to 1. The case's independent clones distinguish the history RLC-18b needs. The remaining question is C-11, whether that combination meets the acceptance sentence. That is adjudication, not a defect I can order repaired from a confirmed wrong-action chain.

A maintainer who reads only the test name can still over-read the fixture. The pull request body is more careful: it says the checkout already fetches full history, that the fixture requires that history, and that the test asserts the toy-clone pair. I do not name a required PR_BODY repair, because I cannot show that a reader of the body would close issue 470 on a false claim that the fixture executed RLC-18b.

### Release operators

Nothing new to run. Tag jobs, dry-run jobs, `RELEASE.md`, and the operator page are unchanged. If `sanity` fails RLC-18b, the operator still reads the job log. The operator page still does not mention checkout depth. That omission predates this change. No operator would take a new wrong release step because of this diff.

### Maintainers who rely on `bun test`

The gate command is unchanged. The new test is in `scripts/release.test.ts`. Local execution of that test does not require the developer's clone to hold the pin; RLC-18b still does. After the sibling runs, a maintainer can tell that the new test passed in the case's full-history scratch clones, and that omitting `fetch-depth` fails it. They still cannot treat that pass as a GitHub Actions checkout of a tag. REL-8 already tells them these tests hold shape.

### Package consumers

Nothing to do. No package, schema, writer, or reader file changed.

## Investigation, kept apart from defect repair

C-11 remains the decision-critical question: whether a shape fixture that holds YAML `fetch-depth: 0`, fails when that key is omitted, and is accompanied in this case by depth-1 versus full RLC-18b observations, meets issue 470's "proves the configured checkout provides the history" sentence.

That question is for the front office. I do not convert it into a required TEST repair. Reasons:

- Issue 470 allows a release-workflow fixture or a recorded staging run.
- REL-8 records that a workflow cannot be run from a pull request, so these tests hold shape.
- The original finding's missing control was omitted `fetch-depth`. The live YAML now requests full history, and the new fixture distinguishes omitted and depth-1 YAML.
- The fixture does not observe resulting Git history. Holmes H-C-11 REFUTED that observation claim. That limit is real. It is not, by itself, a confirmed live failure of the configured checkout.
- No recorded staging run is in the change. None was authorized here.

Optional later investigation, not a repair of this head: execute `actions/checkout` or a recorded staging sanity run; rebuild the Wasm module and re-run full `bun test` if the whole AGENTS.md suite is required; re-read GitHub checks if CI must be more than REPORTED.

## Repair records

No REQUIRED_REPAIR is proposed. Each item below is FOLLOW_UP unless marked as investigation. Validation is PROPOSED. None of these proposals has been implemented or executed.

Ordered by impact and decision necessity, then yield per effort.

### W-R-1 — adjudicate C-11; do not treat it as a silent fixture success

- Finding IDs: F-1, W-F-1, C-11, H-C-11, H-C-12
- Type: N/A as a product edit. This is an investigation obligation for the front office.
- Concrete edit: none in the subject. The decision statement should say whether the shape fixture, the omit-depth distinction, and the case's shallow versus full RLC-18b observations together meet issue 470 acceptance.
- Audience: pull request maintainers; front office
- Rationale: the first deposition could not tell whether the fixture proved provided history. Sibling execution confirmed the fixture still does not open the checkout, and also confirmed the YAML distinction and the real pin-history split on this head.
- Effort: decision work already in the case; no code change
- Disposition: INVESTIGATE
- Scope: THIS_CHANGE for the decision; not a product patch
- Dependencies: Holmes and Moriarty artifacts already in the case
- Acceptance: the issued decision names C-11 as SUPPORTED or REFUTED with evidence, and does not claim the fixture executed `actions/checkout` or RLC-18b
- Validation: PROPOSED
- Limits: recall does not issue that decision

### W-R-2 — hold every sanity checkout, not only the first

- Finding IDs: F-2, M-F-1
- Type: TEST
- Concrete edit: in `scripts/release.test.ts`, change the new fixture, or the older generate-history fixture, so every `actions/checkout@` step in the TypeScript `sanity` job must set `fetch-depth: 0`. Keep the current sealed workflow passing.
- Audience: maintainers who rely on `bun test`; later editors of the sanity job
- Rationale: Moriarty M-A-10 added a later default checkout and the new test still passed. At this head the trigger is absent. The hole is completeness under a later edit.
- Effort: small, under an hour, assuming the same YAML parser
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance: a scratch workflow with a second sanity checkout that omits `fetch-depth` fails the maintained test; the sealed head still passes
- Validation: PROPOSED. The M-A-10 mutant is calibration of the current hole, not a validated replacement test.
- Limits: INFORMATIONAL at this head. Not REQUIRED_REPAIR: no current adverse consequence, and no named audience takes a wrong action on the sealed one-checkout job.

### W-R-3 — name the fixture as a YAML witness

- Finding IDs: F-1, W-F-1
- Type: TEST
- Concrete edit: rename the test, or extend its comment, so it says it requires sanity `fetch-depth: 0` and separately demonstrates toy-clone ancestry. Do not say the test checks out the release history.
- Audience: maintainers reading `bun test` output
- Wrong action if this were required: a maintainer would treat a green test as proof that the runner checkout contained the pin objects. I do not mark this REQUIRED_REPAIR. The pull request body already says the fixture requires the history and that the test asserts the toy-clone pair. Issue 470's risk is about a check that passes without observing the reported behavior; the YAML assertion does observe the configured depth, which is the control REL-8 can hold from a pull request.
- Rationale: the current name over-reads the steps. Style and naming alone do not meet the adverse-consequence rule.
- Effort: minutes
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance: the test title or comment states the YAML assertion and the toy-clone demonstration as separate observations
- Validation: PROPOSED
- Limits: a rename does not make the fixture observe `actions/checkout`

### W-R-4 — mention `generate:check` in the sanity history comment

- Finding IDs: F-4, W-F-3
- Type: DOC
- Concrete edit: extend the two-line sanity comment so it also says `generate:check` needs the baseline history, which the older fixture already requires.
- Audience: later editors of `.github/workflows/release-parley-vous.yml`
- Wrong action if this were required: an editor might drop `fetch-depth: 0` after moving `bun test` out of sanity, while `generate:check` still needed full history. The older generate-history test would still fail that edit. I do not mark this REQUIRED_REPAIR.
- Rationale: the new comment is incomplete, not false. Pin ancestry is a true reason for the depth.
- Effort: minutes
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance: the comment names both `bun test` pin ancestry and `generate:check` history
- Validation: PROPOSED
- Limits: comment-only

### W-R-5 — align issue 470 speech with the already-fetched checkout

- Finding IDs: F-3, W-F-2
- Type: PR_BODY is already adequate. Any issue-text change is outside this pull request's diff.
- Concrete edit: none required on the pull request. The body already says `origin/main` already sets `fetch-depth: 0`. If the owner later edits issue 470, the outcome can say the remaining work was the witness, not a new fetch.
- Audience: maintainers who start from the issue title "Fetch enough history..."
- Wrong action if this were required: such a reader might look for a `fetch-depth` edit that is not in the diff, or think the live workflow is still shallow. The body and head commit disclose the actual change. I do not mark a PR_BODY repair required.
- Rationale: speech mismatch, disclosed on the pull request
- Effort: issue edit is the owner's
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance: a reader of the pull request can tell no further fetch change is in this diff
- Validation: PROPOSED as optional issue hygiene
- Limits: this recall does not edit the issue

### W-R-6 — add the new test to the release test plan

- Finding IDs: F-5
- Type: DOC
- Concrete edit: add a REL-8 row for `the TypeScript release sanity job checks out the history the pin ancestry check needs`, stating that it holds sanity `fetch-depth: 0` because `bun test` runs RLC-18b. The older generate:check history test is also absent from that table; adding both is cleaner than adding only the new one.
- Audience: maintainers of `docs/topics/release/test-plan.md`
- Rationale: the plan says evidence lives in `scripts/release.test.ts` and that those tests hold workflow shape. The new case is missing from the table. I found no documentation contract that required the row for issue 470 acceptance.
- Effort: small
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance: the table names the new test and its oracle
- Validation: PROPOSED
- Limits: INFORMATIONAL unless a later documentation rule requires the row

No CHANGELOG repair is proposed. The operator-visible release procedure did not change. Issue 470's "record verified behavior changes as the repository requires" does not, on this evidence, force a changelog line for a comment and a shape fixture.

## Probe dispositions

Every material probe from Holmes and Moriarty is assigned. A destination of PROMOTE refers only to a test that already exists and already expresses the contract. Proposed new tests stay PROPOSED under the repair records. Faulty probes are ARCHIVED with their corrections.

Check of the four destinations: maintained-test promotion is used only where the suite already holds the contract; specialized suites are unnecessary for these Git and YAML checks; ARCHIVE is the default for case experiments; no probe is left without a destination.

### W-P-1 — omit sanity `fetch-depth`

- Originating attempt: Holmes H-A-6; Moriarty M-A-7; mutant `sanity-omits-fetch-depth`
- Intended contract: the new fixture fails if sanity `fetch-depth` is omitted
- Disposition: ARCHIVE
- Rationale: the maintained test `the TypeScript release sanity job checks out the history the pin ancestry check needs` already failed this mutation in both inquiries. The probe is case evidence of that distinction.
- Proposed suite/budget: none new
- Linked repairs: none required
- Validation: EXECUTED by siblings; remaining work none for this mutation
- Remaining work: none

### W-P-2 — sanity `fetch-depth: 1`

- Originating attempt: Holmes H-A-7; Moriarty M-A-8; mutant `sanity-fetch-depth-one`
- Intended contract: the fixture requires the number 0, not merely a present key
- Disposition: ARCHIVE
- Rationale: the same maintained fixture already failed with `Received: 1`
- Linked repairs: none
- Validation: EXECUTED by siblings
- Remaining work: none

### W-P-3 — omit `fetch-depth` against the generate:check history fixture

- Originating attempt: Holmes H-C-9; Moriarty M-A-9
- Intended contract: sanity full history was already required because sanity runs `generate:check`
- Disposition: ARCHIVE
- Rationale: the older maintained test already failed this mutation. It remains the generate-history witness. It is not a pin-ancestry witness by name.
- Linked repairs: W-R-4
- Validation: EXECUTED by siblings
- Remaining work: none for the mutation

### W-P-4 — depth-1 versus full RLC-18b on this repository

- Originating attempt: Holmes H-A-3; Moriarty M-A-5 and M-A-6
- Intended contract: RLC-18b needs the pin commit present and ancestral
- Disposition: ARCHIVE
- Rationale: RLC-18b is already the maintained pin check. The case clones show depth-1 fails with `pin.commit_missing` and full history passes. Promoting a second maintained shallow-clone RLC-18b run would add CI cost without a new oracle. A specialized shallow-clone suite is not justified for this repository gate.
- Linked repairs: W-R-1
- Validation: EXECUTED by siblings on local clones, not Actions
- Remaining work: live `actions/checkout` remains unexecuted

### W-P-5 — toy shallow versus full ancestry

- Originating attempt: Holmes H-C-10; Moriarty M-A-4
- Intended contract: a depth-1 `file://` clone cannot answer ancestry for a missing parent; a full clone can
- Disposition: ARCHIVE
- Rationale: the new fixture already contains this demonstration. Moriarty's local-path control showed `--depth` is ignored without `file://`, so the fixture's `file://` URL is load-bearing. That control belongs in the archive, not as a new product test.
- Linked repairs: W-R-3
- Validation: EXECUTED by siblings
- Remaining work: none

### W-P-6 — second default checkout after `fetch-depth: 0`

- Originating attempt: Moriarty M-A-10; mutant `sanity-second-shallow-checkout`; M-F-1
- Intended contract: the witness should observe the checkout that actually supplies the tree `bun test` runs on
- Disposition: ARCHIVE
- Rationale: the mutant showed a real hole in `find`, and the sealed job has one checkout. A maintained-test destination is proposed as W-R-2, FOLLOW_UP, PROPOSED, not validated. The mutant itself stays archived.
- Linked repairs: W-R-2
- Validation: mutant EXECUTED in Moriarty scratch; replacement test not written
- Remaining work: W-R-2 if the owner wants the hole closed

### W-P-7 — drop the YAML assertion, with and without omit-depth

- Originating attempt: Moriarty M-A-11; mutant `fixture-drops-yaml-depth-assert`
- Intended contract: issue 470 risk that a check may pass without observing the reported behavior
- Disposition: ARCHIVE
- Rationale: this mutates the test to show the Git half is uncoupled from the workflow. The intact fixture still fails omit-depth because the YAML assertion runs first. Not a product regression test.
- Linked repairs: W-R-1, W-R-3
- Validation: EXECUTED by Moriarty
- Remaining work: none

### W-P-8 — hide or rename RLC-18b, and alter the `bun test` step

- Originating attempt: Moriarty M-A-12
- Intended contract: whether the fixture executes or requires RLC-18b, and whether it requires the exact `bun test` step
- Disposition: ARCHIVE
- Rationale: renaming RLC-18b left the fixture green; changing or deleting `bun test` failed it. The maintained fixture already asserts exact `bun test`. The RLC-18b non-execution is a recorded limit, not a new suite.
- Linked repairs: W-R-3
- Validation: EXECUTED by Moriarty
- Remaining work: none

### W-P-9 — focused `scripts/release.test.ts` on a full clone

- Originating attempt: Holmes focused release tests; Moriarty M-A-3
- Intended contract: the new fixture and the rest of that file pass on the sealed head
- Disposition: ARCHIVE
- Rationale: `scripts/release.test.ts` is already the maintained suite. The case runs corroborate the author's 21-pass claim for that file.
- Linked repairs: none
- Validation: EXECUTED by siblings
- Remaining work: none

### W-P-10 — YAML parse of sanity checkout

- Originating attempt: Holmes YAML parse; Moriarty M-A-2
- Intended contract: sanity has one checkout, numeric `fetch-depth` 0, exact `bun test`
- Disposition: ARCHIVE
- Rationale: source inspection plus the maintained fixture already hold this shape
- Linked repairs: W-P-6 / W-R-2 for later checkouts
- Validation: EXECUTED by siblings
- Remaining work: none at this head

### W-P-11 — typecheck and example check

- Originating attempt: Holmes H-A-5; Moriarty M-A-13
- Intended contract: AGENTS.md `bun run typecheck` and `bun run check`
- Disposition: ARCHIVE
- Rationale: both exited 0 after a correct install. These commands are already maintained gates.
- Linked repairs: none
- Validation: EXECUTED by siblings
- Remaining work: none

### W-P-12 — full `bun test` without the Wasm module

- Originating attempt: Holmes H-C-15; Moriarty M-A-14
- Intended contract: AGENTS.md `bun test` as the TypeScript and Python gate
- Disposition: ARCHIVE
- Rationale: both runs exited 1. Sampled failures match the missing Wasm module, which the case excludes as a defect of this change. Moriarty marked the whole-suite result INCONCLUSIVE because not every failure was classified. This is not a maintained-test graduation.
- Linked repairs: none
- Validation: EXECUTED, with the exclusion and incomplete classification recorded
- Remaining work: optional rebuild and re-run if the decision needs the whole suite

### W-P-13 — pin-equals-HEAD ancestry in a shallow clone

- Originating attempt: Moriarty M-A-15
- Intended contract: missing history is observable for the current pins
- Disposition: ARCHIVE
- Rationale: current pins are not HEAD. The limit is real for a future sync and is not a current-head escape.
- Linked repairs: none
- Validation: EXECUTED on a toy clone
- Remaining work: none for this head

### W-P-14 — GitHub Actions sanity job or recorded staging run

- Originating attempt: Moriarty M-A-17; Holmes coverage limits
- Intended contract: issue 470's staging-run alternative
- Disposition: ARCHIVE as NOT_ATTEMPTED
- Rationale: tag push and release were forbidden. Local clones are analogues only.
- Linked repairs: W-R-1
- Validation: NOT_ATTEMPTED
- Remaining work: only if the front office requires the staging alternative

### W-P-15 — identity, snapshot hashes, and merge-base

- Originating attempt: Moriarty M-A-1; Holmes identity reads
- Intended contract: sealed basis
- Disposition: ARCHIVE
- Rationale: case setup evidence, not a product test
- Linked repairs: none
- Validation: EXECUTED by siblings
- Remaining work: live GitHub head was not re-fetched in those inquiries

### Faulty probes, archived with corrections

**W-P-16.** Moriarty `logs/shallow-release-check-no-nm.*`: RLC-18b without `node_modules` failed to import `ajv`. BLOCKED setup, not diagnostic RED. Correction: copy `node_modules` and re-run, recorded as M-A-6. Destination: ARCHIVE. The failed setup cannot establish a product regression.

**W-P-17.** Moriarty `logs/typecheck-full-clone.*`: typecheck after copying `node_modules` but before `bun install` failed to resolve `@flyingrobots/secret-shapes`. Correction: `bun install --frozen-lockfile`, then typecheck exit 0. Destination: ARCHIVE.

**W-P-18.** Moriarty `mutants/runs/*` and `run_mutant.py`: each trial BLOCKED because the archive contains LICENSE/NOTICE symlinks. Those BLOCKED results are not product RED or GREEN. Correction: scratch clones and `git apply`, recorded in M-A-7 through M-A-12. Destination: ARCHIVE. The runner limit is instrumental, not a finding against this pull request.

Holmes full `bun test` failure from the missing Wasm module is W-P-12, not a faulty probe: the command ran, and the case exclusion applies to the cause.

## Mapping of local IDs

| First deposition / sibling | Provisional |
| --- | --- |
| W-F-1, H-C-11 | F-1, C-10, C-11 |
| M-F-1 | F-2 |
| W-F-2 | F-3 |
| W-F-3 | F-4 |
| test-plan omission noted in first deposition and Holmes limits | F-5 |
| W-C-1 through W-C-10 | consistent with C-1, C-2, C-6, C-7, C-8, C-9 as later executed |

## Limits

- Recall used sibling testimony and inspected selected output files. It did not re-execute the probes.
- Two agents reading the same outputs are not independent executions. Holmes and Moriarty did run distinct scratch trials; I cite both where they agree.
- `actions/checkout@v4` and a tag-triggered sanity job remain unexecuted.
- CI on the sealed head remains REPORTED.
- Merge cleanliness with later `origin/main` remains REPORTED.
- Full `bun test` with the Wasm module present remains undone.
- This paper does not issue READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED.
- `WATSON_FIRST.md` was not modified.

## Recall close

Operators and package consumers still have nothing to do. Maintainers of this pull request have no required repair established on this head. The fixture holds the YAML depth the original finding named, and the case has distinguishing shallow versus full observations of RLC-18b. The fixture still does not open the configured checkout. Whether that meets issue 470 is the remaining decision question, not a repair I can order from these findings.
