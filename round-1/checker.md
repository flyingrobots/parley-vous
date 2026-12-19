# Decision check — baker-680-r1

Recommendation: issue as drafted.

The draft decision is READY. After reopening issue 470, REL-8, the fixture source, the cited probe outputs, and a checker re-execution of the distinguishing clones and mutations, that decision holds for the sealed head `76e5d1f225f0d9edd623205c69a1d2e9f92f3177`. Ruling C-11 holds: issue 470’s fixture alternative is met by a release-workflow shape fixture that holds sanity `fetch-depth: 0`, fails when that depth is omitted or set to 1, and is accompanied by this case’s depth-1 versus full RLC-18b observations. The fixture does not itself observe the resulting Git history of `actions/checkout`. That limit stays visible. It does not leave acceptance unresolved.

## Reviewer basis

| Field | Value |
| --- | --- |
| Case | baker-680-r1 |
| Phase | decision check |
| Timestamp | 2026-12-19T05:34:27-08:00 |
| Actual reviewer basis | FRESH_AGENT |
| Author overlap | I did not author pull request 680 or the sealed change. |
| Prior exposure | I did not perform the initial Holmes, Watson, or Moriarty inquiries. I read the checker packet, draft papers, `case.json`, original testimony, snapshots, and the sealed worktree. I also read workspace memory topics `github-roadmap.md` and `release-process.md` as required by the host working agreement; those notes were not used as the verdict. |
| Separation | This is a fresh checker context. The packet’s recorded `reviewer_basis` FRESH_AGENT matches the actual basis. |
| Remediation | N/A. This is not a repaired-head case. |
| Sampling | Not assigned. Cross-examination sampling was not commissioned. |
| Writes | `$TMPDIR/…` only. The subject worktree, `$TMPDIR/…`, the feature branch, and the draft papers were not edited. No GitHub comment or push. |

## What I read, ran, and could not inspect

Read: checker packet; `CASE_FILE.md`, `ERRATA.md`, `FINDINGS_PROVISIONAL.md`; `case.json`; `HOLMES.md`, `WATSON_FIRST.md`, `WATSON_REPAIRS.md`, `MORIARTY.md`; snapshots of issue 470, pull request 680, the original pull request 254 finding, the sealed diff, workflow, and fixture; sealed `scripts/release.test.ts`, `.github/workflows/release-parley-vous.yml`, `scripts/release-check.test.ts`, `scripts/release-check.ts`, `docs/topics/release/test-plan.md`, `docs/workflows/release-parley-vous/README.md`, and `AGENTS.md`; cited Holmes and Moriarty probe outputs.

Executed in this check:

| Probe | Command / method | Result |
| --- | --- | --- |
| Identity | `git rev-parse`, `status --porcelain`, merge-base, blob IDs, snapshot SHA-256 | HEAD `76e5d1f2…`, porcelain empty, merge-base equals recorded base |
| Pin ancestry | `git merge-base --is-ancestor 83dd6931… HEAD` | exit 0; pin object is a commit |
| GitHub identity | `gh pr view 680` | head still `76e5d1f2…`, base `7243fc48…` |
| GitHub checks | `gh pr checks 680` and commit check-runs | 12 jobs `success` on the sealed head; CodeRabbit `neutral` |
| Focused fixture | checker clone of sealed head; `bun test scripts/release.test.ts` | exit 0; 21 pass, including the new fixture |
| Full RLC-18b | checker full clone | exit 0 |
| Depth-1 RLC-18b | `git clone --depth 1 file:///tmp/baker-680-r1/subject` | pin absent; ancestry exit 128; RLC-18b exit 1 with `pin.commit_missing` |
| Omit sanity `fetch-depth` | disposable checker copy | new fixture exit 1; `Expected: 0`, `Received: undefined` |
| Sanity `fetch-depth: 1` | disposable checker copy | new fixture exit 1; `Received: 1` |

Checker artifacts: `$TMPDIR/…`. Digests: `logs/checker-artifact-hashes.json`.

Execution controls: process-level local shell, not a sandbox. Reads: sealed worktree, case evidence, original checkout `node_modules` only as a source to copy from an already installed sealed-head investigator clone. Writes: checker directory. Credentials: not inspected. GitHub: authenticated reads of pull request 680 and check-runs, using the login profile. No tag, release, or package publish. Isolation weakness: a command could write outside scratch; these probes did not. Subject HEAD remained `76e5d1f225f0d9edd623205c69a1d2e9f92f3177` and porcelain stayed empty after the probes.

Not inspected or not executed: live `actions/checkout@v4`; a tag-triggered sanity job; full `bun test` after building `packages/parley-vous/core/parley-vous.wasm`; `generate:check` in Docker; merge cleanliness against later `origin/main` `d5349b9d`. Sibling SOURCE inspection of transcripts is not treated as checker EXECUTED verification; the checker re-ran the decision-critical clones and mutations.

## Checked IDs

Findings F-1 through F-5. Rulings C-1 through C-13. Probe dispositions P-1 through P-18. Coverage-matrix rows. Decision obligations: demonstrated disqualifiers, required repairs, unresolved material questions, material reassurances, recorded acceptance criteria, precedence, path to READY, and remaining obligations. Draft decision READY.

## Decision obligations

No demonstrated disqualifier is present. The live TypeScript sanity checkout at the sealed head still requests `fetch-depth: 0`, and a full clone of that head contains pin `83dd6931ec980e295221e7a9dbbb89fb708fa0bf` and passes RLC-18b.

No REQUIRED_REPAIR is established. The draft records none. Each FOLLOW_UP finding was rechecked against the adverse-consequence rule.

No decision-critical question remains unresolved after C-11. Holmes left H-C-12 UNRESOLVED and Watson recall left C-11 for adjudication. That question is now decidable from the reopened issue text, REL-8, the fixture, and the clone observations.

Severity precedence: no open CRITICAL or HIGH finding. Optional FOLLOW_UP items below HIGH do not withhold READY.

Path to READY in the draft is empty because the draft decision is READY. That is consistent if READY holds.

## Material reassurances

The pull request body says the sanity checkout on the sealed base already sets `fetch-depth: 0`, that this change adds a fixture and a comment, and that omitting `fetch-depth` fails the new fixture. Those statements match the sealed diff, the base workflow blob `dde865921fbb2e7f296b411d994ca3ddc0efa621`, and the omit-depth mutations.

The body does not claim that the new fixture executed `actions/checkout` or RLC-18b. It says the fixture requires the history and asserts the toy-clone pair. That narrower account matches the source.

Watson recall’s reassurance that operators and package consumers have nothing new to do matches the two-file diff: no operator page, changelog, package, schema, or writer file changed.

The draft notes that coverage limits stay visible: `actions/checkout` was not executed; no staging tag was run; full `bun test` with the Wasm module present was not repeated; merge cleanliness with later `origin/main` was not re-executed in the inquiries. Those limits are accurate.

C-12’s draft evidence cites a front-office `gh pr checks` read that is not saved under `evidence/front` or `evidence/snapshots`. This check re-read GitHub and found the sealed head’s jobs successful. The proposition holds. Proposed errata E-C-1 records the missing saved transcript.

## Required repairs and FOLLOW_UP dispositions

There is no REQUIRED_REPAIR in the draft. Confirmed from the evidence:

| ID | Severity | Disposition | REQUIRED_REPAIR? | Check |
| --- | --- | --- | --- | --- |
| F-1 | LOW | FOLLOW_UP | No | HOLDS |
| F-2 | INFORMATIONAL | FOLLOW_UP | No | HOLDS |
| F-3 | LOW | FOLLOW_UP | No | HOLDS |
| F-4 | LOW | FOLLOW_UP | No | HOLDS |
| F-5 | INFORMATIONAL | FOLLOW_UP | No | HOLDS |

F-1 is CONFIRMED: the test name `the TypeScript release sanity job checks out the history the pin ancestry check needs` can be read as proof that the runner checkout contained the pin objects, while the fixture inspects YAML `fetch-depth` and a separate toy clone. Source: `repo:scripts/release.test.ts#L346-L378@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`. The YAML assertion still distinguishes omitted or non-zero depth. The pull request body discloses that the checkout already fetches full history. No live checkout defect is shown. The naming over-read does not meet REQUIRED_REPAIR: it is not a remaining violation of issue 470 once C-11 holds, and it is not a loss of essential intended use.

F-2 is CONFIRMED and INFORMATIONAL. The fixture uses `sanity!.steps.find(...)`. Moriarty M-A-10 showed a later default checkout left the new test green (`logs/mut-second-checkout-new-test.stderr` exit recorded as pass). At the sealed head sanity has one checkout. An INFORMATIONAL finding cannot be REQUIRED_REPAIR.

F-3 is CONFIRMED: issue 470’s title and outcome still say to fetch history, while this diff does not fetch more history than the sealed base. The body discloses the actual change. A reader of the pull request is not left with a live shallow checkout.

F-4 is CONFIRMED: the new comment names `bun test` and pin ancestry and does not name `generate:check`. The comment is incomplete, not false. The older generate-history fixture still fails if sanity `fetch-depth` is omitted, as Holmes `outputs/mut-omit-generate-history.stderr` shows.

F-5 is CONFIRMED: `docs/topics/release/test-plan.md` does not name the new test. No examined issue or AGENTS.md contract required that row for this change.

No new factual claim appears in required-repair wording, because the draft proposes no required repair. Watson’s FOLLOW_UP proposals W-R-2 through W-R-6 are not in the draft as required repairs. Their source claims match the reopened files: first-checkout `find`; fixture name; comment text; issue title; missing test-plan row.

## Ruling C-11

Draft proposition: “Issue 470 acceptance is met at this head by a release-workflow fixture that proves the configured checkout provides the history needed for pin ancestry checks.” Draft assessment: SUPPORTED.

Reopened text:

Issue 470 acceptance and expected outcome: “A release-workflow fixture or recorded staging run proves the configured checkout provides the history needed for pin ancestry checks.” Definition of done: “The finding has a retained disposition and the acceptance witness passes.” Risk: “A check may pass without observing the reported behavior. Require a witness that distinguishes the expected outcome.” Snapshot SHA-256 `9580f1310618fd678f3551bec4867ba18fde914380232f8e83ac1ba0eabf87fe`.

The cited original finding asked to add `fetch-depth: 0` to the TypeScript sanity checkout because checkout v4 fetches one commit by default and RLC-18b’s ancestry check would then fail when a pin names an earlier commit. Snapshot `pr-254-finding.json`. That live omission is not the sealed tree: commit `662be0bb` added `fetch-depth: 0` on 2026-12-03, and the sealed base already has it.

REL-8: `repo:scripts/release.test.ts#L223-L225@76e5d1f225f0d9edd623205c69a1d2e9f92f3177` says a workflow cannot be run from a pull request, so what can be held here is its shape. `docs/topics/release/test-plan.md` repeats that a release workflow cannot be run from a pull request, that `release.test.ts` holds the workflows’ shape, and that the workflows’ own sanity jobs remain the golden check of a tag.

Fixture source, reopened: the new test asserts that sanity exists, that it runs exact `bun test`, and that the first `actions/checkout@` step has `fetch-depth` 0. It then builds a two-commit toy repository and asserts that a `file://` depth-1 clone cannot answer `git merge-base --is-ancestor` for the parent, while a full clone can. It does not run `actions/checkout`, RLC-18b, or inspect this repository’s pins. Holmes H-C-11 and Moriarty M-A-11 / M-A-12 establish that limit. Checker SOURCE inspection agrees.

A stricter reading would require the fixture itself to observe the resulting checkout history. That reading is rejected for this acceptance sentence. Issue 470 names a fixture as an alternative to a recorded staging run. In this repository, pull-request release-workflow tests hold shape because the workflow cannot be run from a pull request. The original missing control was omitted `fetch-depth`. The fixture holds that control and fails when it is omitted or set to 1. This case’s clones distinguish the expected outcome the risk clause requires: a depth-1 clone of this head lacks the pin and fails RLC-18b with `pin.commit_missing`; a full clone contains the pin and passes RLC-18b. Checker re-execution matched Holmes and Moriarty.

Those case observations are not themselves the acceptance fixture, and they are not a recorded staging run. They confirm that the history the configured `fetch-depth: 0` requests is the history RLC-18b needs on this head. Local `git clone --depth 1` and `git fetch --depth 1` remain analogues of `actions/checkout`, not a GitHub Actions run. No recorded staging run is in the change. Those limits stay in the decision. They do not make C-11 UNRESOLVED, because the issue allowed a fixture and the repository’s release-workflow tests hold shape.

C-11 HOLDS as SUPPORTED, with the draft limits kept. The fixture proves the configured checkout is set to provide the history the pin check needs. It does not observe that checkout’s resulting tree.

## Per-ID results

### Findings

| ID | Result | Evidence |
| --- | --- | --- |
| F-1 | HOLDS | Fixture source lines 346-378; test name; YAML mutation fails before the Git half. FOLLOW_UP is the correct disposition. |
| F-2 | HOLDS | Fixture `find` of the first checkout; Moriarty second-checkout mutant still passed. INFORMATIONAL at this head. |
| F-3 | HOLDS | Issue 470 title/outcome; sealed diff of two files; pull request body. |
| F-4 | HOLDS | Workflow lines 82-83 and 154; older generate-history test lines 330-343. |
| F-5 | HOLDS | Test-plan table has no pin-ancestry or generate-history row. |

### Rulings

| ID | Result | Evidence |
| --- | --- | --- |
| C-1 | HOLDS | Sealed workflow lines 84-86 and 149; Holmes YAML parse; Moriarty M-A-2; checker SOURCE inspection. |
| C-2 | HOLDS | Base workflow blob `dde86592` sanity checkout already has `fetch-depth: 0`; diff adds only the comment. |
| C-3 | HOLDS | `scripts/release-check.test.ts` RLC-18b; sanity runs `bun test`; checker full-clone RLC-18b passed. |
| C-4 | HOLDS | Both packages pin `83dd6931ec980e295221e7a9dbbb89fb708fa0bf`; checker `merge-base --is-ancestor` exit 0. |
| C-5 | HOLDS | Checker depth-1 clone: pin absent, ancestry exit 128, RLC-18b `pin.commit_missing`. Full clone: pin present, RLC-18b exit 0. Holmes and Moriarty outputs agree. |
| C-6 | HOLDS | Fixture source; checker named fixture passed with 11 expects. |
| C-7 | HOLDS | Checker `bun test scripts/release.test.ts` exit 0, 21 pass. Holmes and Moriarty agree. |
| C-8 | HOLDS | Checker omit-depth mutant: `Expected: 0`, `Received: undefined`, 3 expects, Git half did not run. |
| C-9 | HOLDS | Older generate-history test; Holmes omit-depth mutant failed that test with `sanity runs generate:check on a clone with no merge base`. |
| C-10 | HOLDS | Fixture source; Moriarty drop-YAML and hide-RLC-18b mutants left the Git half or fixture green. |
| C-11 | HOLDS | See ruling C-11 above. |
| C-12 | HOLDS | Checker focused release tests passed. Holmes and Moriarty `bun run check` and `bun run typecheck` exited 0. Full `bun test` exited 1 with missing Wasm failures, which the case excludes. Checker GitHub re-read: 12 jobs success on `76e5d1f2`. |
| C-13 | HOLDS | Diff is two files, 37 insertions: workflow comment and fixture. No spec, schema, library, or generated message type changed. |

### Probe dispositions

All eighteen draft dispositions are ARCHIVE. Each HOLDS.

| ID | Result | Why ARCHIVE holds |
| --- | --- | --- |
| P-1 | HOLDS | Maintained fixture already failed omit-depth. Case evidence. |
| P-2 | HOLDS | Maintained fixture already failed `fetch-depth: 1`. |
| P-3 | HOLDS | Older generate-history fixture already holds that YAML key. |
| P-4 | HOLDS | RLC-18b is already maintained. A second shallow-clone suite is not justified. |
| P-5 | HOLDS | The new fixture already contains the toy-clone demonstration. |
| P-6 | HOLDS | Mutant showed a later-checkout hole. Replacement test is FOLLOW_UP and PROPOSED, not validated. Mutant stays archived. |
| P-7 | HOLDS | Test mutation records a limit. Not a product regression. |
| P-8 | HOLDS | Maintained fixture already asserts exact `bun test`. RLC-18b non-execution is a recorded limit. |
| P-9 | HOLDS | `scripts/release.test.ts` is already the maintained suite. |
| P-10 | HOLDS | Source inspection and the maintained fixture already hold sanity shape. |
| P-11 | HOLDS | `typecheck` and `check` are already maintained gates. |
| P-12 | HOLDS | Full `bun test` failed for the excluded missing Wasm module. Not a graduation. |
| P-13 | HOLDS | Current pins are not HEAD. Limit recorded. |
| P-14 | HOLDS | Staging run NOT_ATTEMPTED; tag push forbidden. Issue 470 allows a fixture instead. |
| P-15 | HOLDS | Case setup evidence. |
| P-16 | HOLDS | Missing `ajv` is BLOCKED setup, not diagnostic RED. |
| P-17 | HOLDS | Typecheck before `bun install` is failed setup. |
| P-18 | HOLDS | `run_mutant.py` BLOCKED on LICENSE/NOTICE symlinks. Scratch `git apply` was the corrected method. |

No probe is left without a destination. No maintained-test promotion is proposed for an unvalidated new test. P-6 correctly leaves any later-checkout repair PROPOSED.

### Coverage matrix

| Row | Draft status | Check |
| --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | HOLDS. The change adds no poll, retry, clock, or collector loop. |
| Saved positive evidence | INAPPLICABLE | HOLDS. No saved receipt, revocation, or generation invalidation. |
| Identity, switch, or readiness decisions | EXERCISED | HOLDS. RLC-18b on full versus depth-1 clones of this head. Untested: GitHub Actions checkout of a real tag; a future pin equal to HEAD. Those limits stay visible and do not withhold READY, because the identity invariant was executed, not only inspected. |
| CLI and recovery commands | INAPPLICABLE | HOLDS. No CLI or recovery-command change. |
| Repository conventions | EXERCISED | HOLDS. Focused release tests, `check`, and `typecheck` passed. Full `bun test` with the Wasm module present, and `generate:check` in Docker, remain untested locally. CI on the sealed head passed. |

### Decision

| Item | Result |
| --- | --- |
| Exact draft decision | READY |
| Check of READY | HOLDS |
| Acceptance criteria | Issue 470 fixture alternative met under C-11. Definition of done: retained fixture disposition and passing witness. Risk: omit-depth and depth-1 YAML mutations distinguish the configured control; case clones distinguish RLC-18b on this head. AGENTS.md: this change does not redefine the protocol; focused gates passed; excluded Wasm failure is not a defect of this change. |
| Precedence | No open CRITICAL or HIGH finding. |
| Remaining obligations | Batched FOLLOW_UP F-1 through F-5. Coverage limits named above. None of these withhold scoped READY. |

## Unresolved items

No decision-critical item is unresolved.

Still unexamined or unexecuted, and not decision-critical for this scoped READY:

- Live `actions/checkout@v4` and a tag-triggered sanity job.
- Full local `bun test` after building the Wasm module.
- Merge cleanliness with later `origin/main`.
- Whether a future pin equal to HEAD would still fail RLC-18b in a depth-1 clone.

## New repair claims

None in the draft. No REQUIRED_REPAIR wording was proposed. FOLLOW_UP repairs remain optional and unvalidated.

## Proposed errata

Do not edit original testimony.

**E-C-1.** Draft C-12 cites “front-office gh pr checks on 76e5d1f2”. No saved transcript of that read is in `evidence/front` or `evidence/snapshots`. Correction: the checker re-read GitHub on 2026-12-19; `gh pr checks 680` exited 0; commit check-runs on `76e5d1f225f0d9edd623205c69a1d2e9f92f3177` show 12 jobs `success` and CodeRabbit `neutral`. Affected decision: none. C-12 still holds.

**E-C-2.** Draft C-11 limits already say the fixture does not observe resulting Git history. If the issued decision text restates C-11, keep that limit beside the acceptance ruling so “proves” is not read as an observation of `actions/checkout`. Affected decision: none, if the issued READY keeps the recorded limits.

## Exact draft decision

READY.

Draft notes: valid only for the recorded artifacts, environment, and examined scope. Coverage limits: `actions/checkout` was not executed; no staging tag was run; full `bun test` with Wasm present was not repeated; `origin/main` later moved to `d5349b9d` and merge cleanliness with that later main was not re-executed in the inquiries. Follow-ups F-1 through F-5 are batched and do not withhold READY. No CRITICAL or HIGH finding is open. Path to READY is empty because the draft decision is READY.

## Recommendation

Issue as drafted.

The draft decision, C-11, the FOLLOW_UP dispositions, the probe archives, the coverage matrix, and the empty path to READY all hold against the reopened evidence. No revision of the decision value is required. Keep the recorded coverage limits in the issued statement.
