# Decision recheck — bs-pr668-572-2026-12-19-r2

This is a fresh decision recheck of the revised draft. It does not issue the Agency decision. The first decision check is history of the earlier draft, not a current verdict.

## Reviewer basis

| Field | Value |
| --- | --- |
| Actual reviewer basis | FRESH_AGENT |
| Prior exposure | None to this draft, the first check, or the pull request before this assignment. I did not author the pull request, the draft case, or the first decision check. |
| Author overlap | NONE. I did not author the change. I did not write the revised draft. |
| Voice | Plain |
| Phase | decision-recheck |
| Checked at | 2026-12-19T10:32:13Z through 2026-12-19T10:33:48Z |
| Sealed head | `e62919104c83f00baa8238bac55e3179c31a4f83` |
| Worktree | `$TMPDIR/…`, read only. HEAD remained the sealed commit. Porcelain stayed empty. |

I received revised `case.json` SHA-256 `610b987340df1d33ce314cf072a40e86d3690e13fd3db3070b3c591bc6e9ddb7`. Canonical case-input SHA-256 matched `08b153fcc4f091e407560da665c4d242e6ed809d08c6958b29ce44b7db59310e`. Revised `papers/CASE_FILE.md` SHA-256 matched `e79a4f5ff6dac80dc9876315f492295eeb293b5dcd531b503683081da26d5c2c`. Revised `papers/ERRATA.md` SHA-256 matched `e0ad33fd787a9c6ca8e2bdcd313017abb2ef600f0615d1e99104c754350ec358`. First check `checker/DECISION_CHECK.md` SHA-256 matched `4636515e6f3936c8188e4657decdd2674118026f8296f0ca68306cf2ce4f8527` and was read only as the earlier draft’s check history.

## What I read, ran, and could not inspect

Read: checker-recheck packet; Baker Street checker, records, core, and stateful-review references; revised `case.json`, `CASE_FILE.md`, and `ERRATA.md`; original testimony `holmes/HOLMES.md`, `watson/WATSON_FIRST.md`, `watson/WATSON_REPAIRS.md`, `moriarty/MORIARTY.md`, `blind_pass/BLIND_PASS.md`; issue and pull-request snapshots; saved generate-job and checks-job logs; investigator and front-office probe outputs named below; sealed worktree bytes at the candidate; first-edition papers only to identify what the revision changed.

Testimony hashes matched the front-office record:

- `holmes/HOLMES.md` `2d6939ed2e2c7f6e7e8a792934f91c0e182cfb342783f2af11dfa301360c09e9`
- `watson/WATSON_FIRST.md` `0651e3b4989e983f461835572267796c16146e33e4c8f3603d454d83608bdde2`
- `watson/WATSON_REPAIRS.md` `1f6d5d2acdb5d3f2a3fb9a650f98691656ebba4919536b9339771426c53390b3`
- `moriarty/MORIARTY.md` `9dffa568e94c4dd21045718ea77900b760c564f5c05860e848f20ce37b2db2a9`
- `blind_pass/BLIND_PASS.md` `7afe45ef841aa8b75fdfc90098ea2295d88c801ebdf2f619f9dea11dc1cdb190`

Verified subject identity: repository `flyingrobots/parley-vous`, pull request 668, title `feat(schemas): add provenance and invocation members (#572)`, head `e62919104c83f00baa8238bac55e3179c31a4f83`, base and merge-base `0507d440ae680ef42aba9169544f0288f15a2a97`. Prior-round head `7f3c054feef7cf8cac1b6919bb2de47ac9f62cc2` is an ancestor of the sealed head. Live body file SHA-256 `4781f3af5dba2c5cb2e059d8bb9959c6b0e32168b5bf3ce5e512b84b41a9c126` matched `pr_body_file_sha256`. JSON body SHA-256 `b1835c94f8e893568a1c91cdd16a31ffe590f9574630e671381c05d9604df389` matched `pr_body_sha256`.

Ran, on a `git archive` fair copy of the sealed head under `$TMPDIR/…`, with sealed `node_modules` linked:

- `bun test scripts/provenance-members.test.ts` — exit 0, 4 pass, 197 expects. Stderr SHA-256 `09da2e9a89f64dbfc0a3bb46bc7e618a2e8c7052a23bd30f2a8fc965700fef05`.
- `bun run generate:check -- --offline` — exit 0, `{"event":"generate.result","mode":"check","docker":false,"ok":true,"problems":[]}`. Stdout SHA-256 `c6c96959180f54fe6a338d427579532cf4315404920b8d4c94d22b16c92b121e`.

Also ran: `git` identity and schema-path diffs; `git merge-tree --write-tree` of the sealed head against sealed `current_main` and against live `main`, in a shared throwaway clone so the subject worktree stayed unwritten; live `gh pr view`, `gh pr checks`, reviews, `main`, and pull request 667. Live GitHub snapshots are under `$TMPDIR/…`. At 2026-12-19T10:33:48Z live GitHub still recorded `mergeStateStatus` DIRTY, `mergeable` CONFLICTING, `reviewDecision` CHANGES_REQUESTED, head `e62919104c83f00baa8238bac55e3179c31a4f83`, `main` `8cb135f478d43d732103760c77714a400ac5fa15`.

Did not run: local Docker `generate` or Docker `generate:check`. Host free space at recheck start was 18806849536 bytes, and later 15644282880 bytes, both below the 50 GiB floor in `RESOURCES.md`. Did not run the Rust reader process, the native CLI writer, Wasm-enabled `bun test`, or a local merge of the sealed head into live `main`.

Already knew: this repository’s generate/sync order and that committed JSON Schema is the reader contract. Live bytes and live GitHub decided.

Cross-examination sampling was not assigned. No seed sample was drawn.

Network: `gh` to GitHub. No credentials inspected. Subject worktree not edited.

## Exact draft decision

READY. The revised `decision_statement` is:

> READY. Pull request 668 at e62919104c83f00baa8238bac55e3179c31a4f83 meets the examined issue 572 acceptance, definition of done, test plan and the pull request's own T7a claims, and is ready for a human merge decision on that T7a examination. Merge is not requested. Material coverage limits: local Docker generate was not launched; generate acceptance rests on the inspected GitHub generate-job log plus the offline digest check. The Wasm-enabled bun test count 2473/3 was not independently reproduced. The core reader process and native CLI writer were not executed. At revision time GitHub recorded mergeStateStatus DIRTY, mergeable CONFLICTING against main 8cb135f478d43d732103760c77714a400ac5fa15, and reviewDecision CHANGES_REQUESTED; merge-tree against sealed current_main b2ec5a11 remained clean, and merge-tree against live main conflicted in CHANGELOG.md and packages/parley-vous/core/identity.json. Those GitHub states are not a T7a acceptance failure, but a human merge cannot proceed until they are resolved. Valid only for the recorded artifacts, environment, and examined scope.

Draft `path_to_ready` is empty. Draft claims no required repair.

## Checked IDs

Mandatory checks: every decision obligation, every material reassurance, every required repair, every probe disposition, and the decision. Finding IDs F-1 through F-13. Erratum E-C-1. Rulings RUL-1 through RUL-6. Probe dispositions P-1 through P-8. Coverage-matrix rows. Acceptance criteria in the case header. Changed material conclusions named for this recheck: E-C-1, the corrected GitHub merge-state coverage limit, the decision statement that now names material coverage limits, and the F-11 severity rationale.

## Changed conclusions

| Area | Result | Evidence and reasoning |
| --- | --- | --- |
| E-C-1 | HOLDS | The first draft asserted `mergeStateStatus` BLOCKED. First-check snapshots `evidence/checker/gh-pr-view.json`, `gh-main.json`, and `gh-pr-667.json` record DIRTY, CONFLICTING, CHANGES_REQUESTED, head `e6291910`, `main` `8cb135f4`, pull request 667 merged at 2026-12-19T10:20:06Z. Revision snapshots `evidence/front/gh-pr-view-revision.json` and `gh-main-revision.json` record the same live states at revision time. I independently observed those same live states at 2026-12-19T10:32:13Z and again at 2026-12-19T10:33:48Z. Independent merge-tree of the sealed head against sealed `current_main` `b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb` exited 0 and wrote tree `feefae001df734a5eea87bc1d7f9249184c01940`. Independent merge-tree against live `main` exited 1 with content conflicts in `CHANGELOG.md` and `packages/parley-vous/core/identity.json`. The original assertion, correction, reason, evidence list, and affected-decision field match those facts. |
| Corrected GitHub merge-state coverage limit | HOLDS | Revised notes name DIRTY, CONFLICTING, CHANGES_REQUESTED, live `main` `8cb135f4`, clean merge-tree against sealed `current_main`, conflicted merge-tree against live `main` in the two named files, and CodeRabbit review 6422792357 on `ce3aba8eea17fdb4ea9ceb14f807e3b88f30930b`. Live reviews show that review as CHANGES_REQUESTED, plus a later COMMENTED review by flyingrobots on the sealed head. The limit states that those GitHub states are not a T7a acceptance failure and that a human merge cannot proceed until they are resolved. That matches the live evidence. |
| Decision statement naming material coverage limits | HOLDS | The revised statement names local Docker generate not launched, generate acceptance resting on the inspected GitHub generate-job log plus the offline digest check, unreproduced Wasm-enabled count 2473/3, unexecuted core reader and native CLI writer, and the live dirty merge state with the two conflicted files. Records require material missing coverage to stay visible in the decision statement. The statement now does that. Capability and filing notes remain in `coverage_limits` and are not omitted from the case papers. |
| F-11 severity rationale | HOLDS | Mechanism confirmed from schema bytes and executed probes: generated schema and TypeScript reader admit `from` beside `origin`; contracts and the test plan call the pair invalid; suite records `contract_valid: false`; no reader refuses it. Blind pass graded MODERATE and cited current non-emission in the severity line. Records judge severity by impact if triggered, not by present likelihood. The revised rationale states that writer non-emission is prevalence and is not the severity basis. Remaining basis: issue acceptance asks that exclusions be stated; the test-plan edge is met as a contract negative; spec section 4.4 makes schema admission the T7a reader contract; safe intermediate requires that no reader refuse the members. Impact if triggered, for this scoped decision, is the claimed intermediate acceptance of a disclosed generator gap. LOW is the recorded minor-impairment grade for that scoped impact. FOLLOW_UP remains correct. Even a MODERATE grade would not withhold READY under severity precedence. |

## Per-ID results

### Decision obligations

| ID | Result | Evidence and reasoning |
| --- | --- | --- |
| AC-members | HOLDS | SDL `InputDescriptor` names optional `from` and `origin` (`repo:spec/parley-vous.graphql#L108-L117@e62919104c83f00baa8238bac55e3179c31a4f83`). Bootstrap and head name `inv_derivation` and `triggered_by`; head names `inputs_complete`; `receipt.inputs` names `inv_derivation` and `complete` (`#L163-L166`, `#L217-L230`, `#L397-L401`). Generated schemas carry those members. Exclusions are stated in contracts, SDL comments, changelog, fixtures, and the suite. |
| AC-inv_derivation | HOLDS for T7a vocabulary | `inv_derivation` is optional `minLength` 1 on bootstrap, head, and `receipt.inputs`. Table 5 also names form `<name>/<version>` and “required when `inv` is present”. The schema does not encode those two rules. Table 5 itself calls the presence rule a reader check. Safe intermediate keeps members optional. T8d and T18 are out of scope. F-12 records the form gap as FOLLOW_UP. |
| AC-footprint | HOLDS | Head `inputs_complete` and `receipt.inputs` `complete` are optional and closed to `claimed_complete`, `known_partial`, `unknown`. Descriptor properties do not name `complete`. Open descriptors still admit an unknown `complete`; the known-failure fixture records that. |
| AC-generate | HOLDS with a coverage limit | See RUL-3. |
| AC-fixtures-runs-diff | HOLDS | OG-01, OG-02, and OG-17 hold hand-written `records.jsonl` with `because` lines and no `fixture.json`. Recheck of the provenance suite passed. Generate commit `1a0d9a87` added the generated schemas and bindings; `git diff --quiet 1a0d9a87 e629191 -- schemas generated spec/parley-vous.graphql` exited 0. Definition of done also asks for a later merge commit; merge is out of this review’s scope. |
| AC-golden | HOLDS | OG-01 golden head carries `from`, `inv`, `inv_derivation`, `triggered_by`, and `inputs_complete`. Suite reconfirm passed. |
| AC-edges | HOLDS as contract invalidity, not schema refusal | `from` beside `origin` is recorded `schema_valid: true`, `contract_valid: false`. Suite recomputes that. OG-01 identical bytes, OG-02 missing producer and external root, OG-17 `from` without `seq`, and unlisted `origin` each have golden records. Reader resolution remains T12. |
| AC-known-failure-modes | HOLDS | Generated `origin` is string `minLength` 1, not a `const`. `complete` is not a named descriptor property. |
| AC-safe-intermediate | HOLDS for examined writers and the TypeScript reader | Members optional; drafts remain 1.0.0 under Unreleased. Core head construction sets `inv_derivation`, `triggered_by`, and `inputs_complete` to `None`; descriptor `from` and `origin` to `None`. Saved TypeScript and Python writer receipts contain none of the new-member keys. TypeScript reader returned `validated` for contract-negative lines. Rust reader and native CLI were not executed; that limit is recorded. |
| AC-changelog | HOLDS | `repo:CHANGELOG.md#L20@e62919104c83f00baa8238bac55e3179c31a4f83` names the three draft messages. |
| PR-claims | HOLDS for the repaired T7a claims | Body states writer non-emission, reader non-resolution and non-refusal, and the two contract negatives. Suite evaluates those expectations. Body does not claim CI green. |
| Repo-4.4 | HOLDS | Spec section 4.4: committed JSON Schema is what a reader validates against (`repo:spec/parley-vous-v0.3.md#L625-L629@e62919104c83f00baa8238bac55e3179c31a4f83`). |
| Repo-drafts | HOLDS | Changed messages remain 1.0.0 drafts under Unreleased. Both package copies pin generate commit `1a0d9a874ced70651d1a247411bb42c92ccdba77`. |
| Disqualifier | HOLDS as none demonstrated | No established BLOCKED defect. Schema admission of a disclosed contract-invalid pair is the claimed T7a reader act, not a demonstrated loss of essential intended use. |
| Required repairs | HOLDS as none | See below. |
| Unresolved material questions | HOLDS for sealed T7a acceptance, with named coverage limits | Local Docker generate was not launched. Wasm-enabled count 2473/3 was not independently reproduced. Core reader and native CLI were not executed. Live GitHub merge state is dirty. Those limits are material and are now named in the decision statement. They do not leave a T7a acceptance item unresolved once RUL-3’s REPORTED generate:check is accepted with its limit. |

### Material reassurances

| Reassurance | Result | Evidence |
| --- | --- | --- |
| Prior F-1, F-2, F-3 withdrawn at the candidate | HOLDS | See F-1, F-2, F-3. |
| Suite now evaluates the two contract negatives | HOLDS | `repo:scripts/provenance-members.test.ts#L73-L93@e62919104c83f00baa8238bac55e3179c31a4f83` and `#L198-L200`. Recheck suite passed. Saved skip-exclusivity mutant failed with `contract=true` on `neg-contract-from-beside-origin`. Saved skip-derivation mutant failed on `neg-contract-inv-derivation-without-inv`. Saved flip of OG-01 `contract_valid` to true failed with `contract=false`. |
| Living README discloses schema admission | HOLDS | `repo:docs/topics/parley-emit/README.md#L307@e62919104c83f00baa8238bac55e3179c31a4f83` states mutual exclusion, schema admission, generator cause, `contract_valid: false`, and suite evaluation. |
| Writers do not emit the members; readers do not refuse them | HOLDS for inspected constructors, saved example-writer receipts, and the TypeScript validator | Source and reopened probes as above. Not a universal proof over every writer entry. |
| Generate acceptance without local Docker | HOLDS as RUL-3, REPORTED | Saved generate-job log, not a local regeneration. |
| Remaining LOW and INFORMATIONAL follow-ups do not withhold READY | HOLDS under records precedence | No open CRITICAL or HIGH finding. No REQUIRED_REPAIR. |
| Coverage limits in the revised draft are honest | HOLDS | Live GitHub merge state, generate, Wasm count, and unexecuted reader/CLI limits match the evidence I reopened. E-C-1 corrects the earlier BLOCKED statement. |

### Findings

| ID | Result | Evidence and reasoning |
| --- | --- | --- |
| F-1 WITHDRAWN HIGH | HOLDS | At the candidate the suite recomputes `contract_valid` from the record. Schema and TypeScript reader still admit the pair; that remaining admission is F-11. Recheck suite and saved mutants support withdrawal of the missing-oracle allegation. WITHDRAWN findings keep no active obligation. Severity remains HIGH on the withdrawn record; it is not open. |
| F-2 WITHDRAWN MODERATE | HOLDS | Candidate README paragraph at line 307 states schema admission. The prior omission is not present. |
| F-3 WITHDRAWN MODERATE | HOLDS | OG-01 line 13 records `inv_derivation` without `inv` as schema-valid and `contract_valid: false`, and states that no reader refuses it. Suite evaluates that expectation. |
| F-4 CONFIRMED LOW FOLLOW_UP | HOLDS | Spec section 2.2 and the section 5 head example still describe descriptors without the new optional members. Issue 572 did not require a spec prose update. Does not meet REQUIRED_REPAIR for this decision. |
| F-5 CONFIRMED LOW FOLLOW_UP | HOLDS | Schema descriptions say `from` and `origin` are mutually exclusive, and that `inv_derivation` is required when `inv` is present, while the descriptor `not` encodes only `sha256` and `error`. Independent probe and TypeScript reader admitted the pair. Spec section 4.4 makes that admission the documented reader act for T7a. |
| F-6 CONFIRMED LOW FOLLOW_UP | HOLDS | OG-01 line 14 carries `contract_valid: true` under the suite’s narrowed definition. README records the known failure. |
| F-7 CONFIRMED LOW FOLLOW_UP | HOLDS | Writer page says no writer emits the members, then shows an unlabeled jsonl block that carries them. Adjacent paragraph is explicit. Not an established acceptance violation. |
| F-8 CONFIRMED LOW FOLLOW_UP | HOLDS | Snapshot body leaves the CI box unchecked and withholds the CI claim. Live listed Actions jobs later reported pass, except CodeRabbit skipping. Not a product defect. |
| F-9 CONFIRMED LOW FOLLOW_UP | HOLDS | Reader and Python living pages, and both package changelogs, do not mention the vocabulary. Root changelog does. Issue named `CHANGELOG.md`. |
| F-10 CONFIRMED LOW FOLLOW_UP | HOLDS | Contracts still say exclusivity is by `@parley_vous_exclusive`. SDL comment states the generator cannot encode that second pair. Exclusion is stated. |
| F-11 CONFIRMED LOW FOLLOW_UP; regrade from blind-pass MODERATE | HOLDS | See changed-conclusions row. |
| F-12 CONFIRMED LOW FOLLOW_UP | HOLDS | Table 5 form `<name>/<version>`; schema `inv_derivation` is string `minLength` 1. Independent probe case `inv-derivation-not-name-slash-version` used `inv_derivation: "core"` and recorded schema-valid and suite-contract-valid. |
| F-13 CONFIRMED INFORMATIONAL FOLLOW_UP | HOLDS | OG-01, OG-02, and OG-17 have `records.jsonl` and no `fixture.json`. Conformance human output reports those cases `absent`. Provenance suite ran the records. INFORMATIONAL cannot be REQUIRED_REPAIR. |

No finding is open at CRITICAL or HIGH. Counts in `CASE_FILE.md` include withdrawn findings by recorded severity; that is structural counting, not an open HIGH.

### Required repairs

| Check | Result | Evidence |
| --- | --- | --- |
| Draft claims none | HOLDS | `path_to_ready` is empty. I confirmed from the candidate bytes and probe outputs, not from testimony alone. |
| Adverse-consequence rule | HOLDS | Each CONFIRMED finding is FOLLOW_UP. None is shown to violate a recorded T7a acceptance item that this head must still close, or to make a named audience take a wrong T7a action that the repaired papers do not already correct for a careful reader. |
| New factual claims in required-repair wording | N/A | No required repair wording exists. |

### Probe dispositions

| ID | Result | Evidence and reasoning |
| --- | --- | --- |
| P-1 PROMOTE | HOLDS | `scripts/provenance-members.test.ts` already expresses the T7a schema and contract expectations. Recheck passed. Oracle follows the stated T7a contract, not the implementation’s silence. |
| P-2 ARCHIVE | HOLDS | Investigative schema and TypeScript reader probes. Optional later reader assertion is not required for this decision. |
| P-3 ARCHIVE | HOLDS | Mutation calibration of the existing suite, not a standing test and not a remaining defect. |
| P-4 ARCHIVE | HOLDS | Local Docker generate NOT_ATTEMPTED or BLOCKED by the disk floor. Nothing executed to promote. |
| P-5 ARCHIVE | HOLDS | Writer count-tool scans. T8d owns emission tests. |
| P-6 ARCHIVE | HOLDS | Host `bun test` without Wasm is already the repository gate. First blind-pass `bun test` is a retracted setup fault. |
| P-7 ARCHIVE | HOLDS | Corpus-runner observation. F-13 remains FOLLOW_UP. |
| P-8 ARCHIVE | HOLDS | REPORTED CI generate log. The generate job already exists. |

No maintained-test destination is left unvalidated in a way that this decision depends on, except that Docker generate itself was not re-executed here.

### Rulings

| ID | Result | Evidence and reasoning |
| --- | --- | --- |
| RUL-1 | HOLDS | F-1, F-2, and F-3 are withdrawn at the candidate for the reasons above. |
| RUL-2 | HOLDS | Issue 572 asks that exclusions be stated. Test-plan “invalid” is recorded as contract-invalid. Spec section 4.4 makes the committed JSON Schema the reader contract. Safe intermediate requires that no reader refuse the members. |
| RUL-3 | HOLDS with the stated coverage limit | Local Docker generate was not launched. Recheck free space remained below 50 GiB. Offline `generate:check` passed with `docker: false`. Saved `evidence/front/generate-job.log` SHA-256 `3289abed6db15dd66dd3cbd861f3df2be50f37bd9cb89ca6223d09ed8e761e35` shows checkout of merge commit `81b258eebef1b06a61b822ba737d859ddd8a89c2`, message “Merge e62919104c83f00baa8238bac55e3179c31a4f83 into b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb”, then `bun run generate:check`. Result line: `{"event":"generate.result","mode":"check","docker":true,"ok":true,"problems":[]}`. Schema bytes are unchanged since `1a0d9a87`. The CI log is REPORTED execution, not a local regeneration. The generate job ran against the earlier merge into sealed `current_main`, not against live `main`. That is covered by the named generate limit and by the live conflict limit. |
| RUL-4 | HOLDS | Issue asks for fixtures and runs. Directories hold hand-written records. Suite executed them. Corpus `fixture.json` reader fixtures remain T12 work. |
| RUL-5 | HOLDS | Snapshot body withholds the CI claim. Live `gh pr checks` at recheck time listed the same jobs as pass, except CodeRabbit skipping. |
| RUL-6 | HOLDS | No open CRITICAL or HIGH finding. No REQUIRED_REPAIR. Optional follow-ups do not prevent scoped READY. |

### Coverage matrix

| Row | Result | Notes |
| --- | --- | --- |
| Polling or retry loops INAPPLICABLE | HOLDS | T7a vocabulary and fixture change has no poll or retry loop. |
| Saved positive evidence INAPPLICABLE | HOLDS | No saved-receipt invalidation path was changed. |
| Identity, switch, or readiness EXERCISED | HOLDS | TypeScript reader validated schema-valid contract-negative lines. Draft names that the Rust reader process was not executed. |
| CLI and recovery commands NOT_EXERCISED | HOLDS as a visible limit | No CLI or recovery-command change in T7a scope. Native CLI writer was not run. |
| Repository conventions EXERCISED | HOLDS | Provenance suite, offline generate check, and saved GitHub generate and checks logs. Local Docker generate blocked by disk floor. Recheck reconfirmed suite and offline check. |

Stateful matrix is present in `CASE_FILE.md`. Material untested rows and executions are named in notes `coverage_limits` and in the revised decision statement.

### Coverage limits visible in the decision

| Limit | Result |
| --- | --- |
| Local Docker generate not launched; acceptance rests on inspected GitHub generate-job log plus offline digest check | HOLDS |
| Wasm-enabled `bun test` count 2473/3 not independently reproduced; host 2131/11/0; GitHub checks job 2133/11/0 | HOLDS. Checks log lines 2899-2901 record `2133 pass`, `11 skip`, `0 fail`. Blind-pass rerun recorded 2131/11/0. |
| Core reader process and native CLI writer not executed | HOLDS |
| GitHub `mergeStateStatus` DIRTY, `mergeable` CONFLICTING, `reviewDecision` CHANGES_REQUESTED; merge-tree conflict with live `main` in `CHANGELOG.md` and `packages/parley-vous/core/identity.json` | HOLDS as a current statement. Live recheck matched. |
| Formal APPROVE from the author filing account may be refused | HOLDS as a capability note |
| Scratch source copies excluded from filing | HOLDS as a filing note |
| Unchanged T7a files not re-examined as a full second review except as needed | HOLDS as a delta-scope limit |

### Decision

| Check | Result |
| --- | --- |
| Recorded acceptance criteria against sealed evidence | HOLDS for T7a acceptance at the sealed head, with the generate coverage limit |
| Precedence | HOLDS. No open CRITICAL or HIGH. No REQUIRED_REPAIR. |
| Path to READY | HOLDS as empty. Remaining obligations are follow-ups and coverage limits, not a repair path. |
| Remaining obligations | FOLLOW_UP F-4 through F-13. Coverage limits named above. Human merge still requires resolving the live conflict with current `main` and the existing CodeRabbit `CHANGES_REQUESTED` review. Those GitHub states are not a T7a acceptance failure. |
| Draft READY | HOLDS. The revised draft can be issued. Material coverage limits, including the live dirty merge state, are now named in the decision statement. |

## Incomplete checks and decision relevance

| Gap | Decision relevance |
| --- | --- |
| Local Docker generate not executed in this case | Material coverage limit. RUL-3 rests on REPORTED CI `generate:check`. Not a product disqualifier. |
| Wasm-enabled count 2473/3 not reproduced | Material coverage limit. Public checks job passed with a different count. Not shown false. |
| Rust reader and native CLI not executed | Material coverage limit for universal reader and writer claims. TypeScript reader and constructor source were examined. |
| Live merge conflict with current `main` | Out of T7a product scope. Material to a human merge decision. Now stated accurately. |
| Merge commit `81b258ee` not present in the sealed worktree | Generate-job identity rests on the saved log. Acceptable as REPORTED evidence. |
| Generate job ran against merge into sealed `current_main`, not live `main` | Material to a later merge after rebase or conflict resolution. Does not reopen sealed-head T7a generate bytes. |

## New claims in repairs

None. No required repair is proposed.

## Proposed errata

None. E-C-1 already records the GitHub merge-state correction. No further testimony correction is required for the checked IDs.

## Recommendation

Issue as drafted.

The revised draft corrects the false GitHub coverage limit, names material coverage limits in the decision statement, and restates F-11 severity without using writer non-emission as the severity basis. Sealed-head T7a evidence supports READY for the examined acceptance, with those limits remaining visible. I do not issue READY or any other Agency decision as final.

## Limits

This recheck is of the revised draft case against sealed evidence and the live GitHub facts named above. Finite probes do not establish universal writer non-emission or reader behaviour. REPORTED CI is not local Docker regeneration. Testimony was not treated as a substitute for reopening citations. The first checker’s recommendation was not treated as current.
