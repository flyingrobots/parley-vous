# Decision check — bs-pr668-572-2026-12-19-r2

This is a fresh decision check. It does not issue the Agency decision.

## Reviewer basis

| Field | Value |
| --- | --- |
| Actual reviewer basis | FRESH_AGENT |
| Prior exposure | None to this draft before this assignment |
| Author overlap | NONE. I did not author the change. I did not write the draft case. |
| Voice | Plain |
| Phase | decision-check |
| Checked at | 2026-12-19T10:26:17Z |
| Sealed head | `e62919104c83f00baa8238bac55e3179c31a4f83` |
| Worktree | `$TMPDIR/…`, read only. HEAD remained the sealed commit. Porcelain stayed empty. |

I received draft `case.json` SHA-256 `101e498e489ba11f355a0aca5d0666258da55ebb7842a4e2777b1a05daf8fb52` and draft papers `CASE_FILE.md` SHA-256 `fa53c0f147d5be3ffb30b3f38ea558106bdbedb8c407e484de55a7fe15eb0e66`. Both hashes matched.

## What I read, ran, and could not inspect

Read: checker packet; Baker Street checker, records, and core references; draft `case.json` and `CASE_FILE.md`; original testimony `holmes/HOLMES.md`, `watson/WATSON_FIRST.md`, `watson/WATSON_REPAIRS.md`, `moriarty/MORIARTY.md`, `blind_pass/BLIND_PASS.md`; issue and pull-request snapshots; saved generate-job and checks-job logs; investigator and front-office probe outputs named below; sealed worktree bytes at the candidate; prior round case papers only as identity of the earlier findings, not as current verdicts.

Testimony hashes matched the front-office record:

- `holmes/HOLMES.md` `2d6939ed2e2c7f6e7e8a792934f91c0e182cfb342783f2af11dfa301360c09e9`
- `watson/WATSON_FIRST.md` `0651e3b4989e983f461835572267796c16146e33e4c8f3603d454d83608bdde2`
- `watson/WATSON_REPAIRS.md` `1f6d5d2acdb5d3f2a3fb9a650f98691656ebba4919536b9339771426c53390b3`
- `moriarty/MORIARTY.md` `9dffa568e94c4dd21045718ea77900b760c564f5c05860e848f20ce37b2db2a9`
- `blind_pass/BLIND_PASS.md` `7afe45ef841aa8b75fdfc90098ea2295d88c801ebdf2f619f9dea11dc1cdb190`

Ran, on a `git archive` fair copy of the sealed head under `$TMPDIR/…`, with sealed `node_modules` linked read-only:

- `bun test scripts/provenance-members.test.ts` — exit 0, 4 pass, 197 expects. Stderr SHA-256 `8ef2aa9c58a0e507dc1474322947e83250b844d04ec59dbe5fe485e11fc2b77b`.
- `bun run generate:check -- --offline` — exit 0, `{"event":"generate.result","mode":"check","docker":false,"ok":true,"problems":[]}`. Stdout SHA-256 `c6c96959180f54fe6a338d427579532cf4315404920b8d4c94d22b16c92b121e`.

Also ran: `git` identity and schema-path diffs in the sealed worktree; `gh` live pull-request and `main` metadata; host free-space measurement. Live GitHub snapshots are under `$TMPDIR/…`.

Did not run: local Docker `generate` or Docker `generate:check`. Host free space at check time was 19178160128 bytes, below the 50 GiB floor in `RESOURCES.md`. Did not run the Rust reader process, the native CLI writer, Wasm-enabled `bun test`, or a local merge of the sealed head into live `main`.

Already knew: this repository’s generate/sync order and that committed JSON Schema is the reader contract. Live bytes decided.

Cross-examination sampling was not assigned. No seed sample was drawn.

## Exact draft decision

READY. The draft `decision_statement` is:

> READY. Pull request 668 at e62919104c83f00baa8238bac55e3179c31a4f83 meets the examined issue 572 acceptance, definition of done, test plan and the pull request's own T7a claims, and is ready for a human merge decision. Merge is not requested. Valid only for the recorded artifacts, environment, and examined scope.

Draft `path_to_ready` is empty. Draft claims no required repair.

## Checked IDs

Mandatory checks: every decision obligation, every material reassurance, every required repair, every probe disposition, and the decision. Finding IDs F-1 through F-13. Rulings RUL-1 through RUL-6. Probe dispositions P-1 through P-8. Coverage-matrix rows. Acceptance criteria in the case header.

## Per-ID results

### Decision obligations

| ID | Result | Evidence and reasoning |
| --- | --- | --- |
| AC-members | HOLDS | SDL `InputDescriptor` names optional `from` and `origin` (`repo:spec/parley-vous.graphql#L108-L117@e62919104c83f00baa8238bac55e3179c31a4f83`). Bootstrap and head name `inv_derivation` and `triggered_by`; head names `inputs_complete`; `receipt.inputs` names `inv_derivation` and `complete` (`#L163-L166`, `#L217-L230`, `#L397-L401`). Generated schemas carry those members. Exclusions are stated in contracts, SDL comments, changelog, fixtures, and the suite. |
| AC-inv_derivation | HOLDS for T7a vocabulary | `inv_derivation` is optional `minLength` 1 on bootstrap, head, and `receipt.inputs`. Table 5 also names form `<name>/<version>` and “required when `inv` is present”. The schema does not encode those two rules. Table 5 itself calls the presence rule a reader check. Safe intermediate keeps members optional. T8d and T18 are out of scope. F-12 records the form gap as FOLLOW_UP. |
| AC-footprint | HOLDS | Head `inputs_complete` and `receipt.inputs` `complete` are optional and closed to `claimed_complete`, `known_partial`, `unknown`. Descriptor properties do not name `complete`. Open descriptors still admit an unknown `complete`; the known-failure fixture records that. |
| AC-generate | HOLDS with a coverage limit | See RUL-3. |
| AC-fixtures-runs-diff | HOLDS | OG-01, OG-02, and OG-17 hold hand-written `records.jsonl` with `because` lines. Checker reconfirm of the provenance suite passed. Generate commit `1a0d9a87` added the generated schemas and bindings. Definition of done also asks for a later merge commit; merge is out of this review’s scope. |
| AC-golden | HOLDS | OG-01 golden head carries `from`, `inv`, `inv_derivation`, `triggered_by`, and `inputs_complete`. Suite and independent probes recorded those lines schema-valid. |
| AC-edges | HOLDS as contract invalidity, not schema refusal | `from` beside `origin` is recorded `schema_valid: true`, `contract_valid: false`. Suite recomputes that. OG-01 identical bytes, OG-02 missing producer and external root, OG-17 `from` without `seq`, and unlisted `origin` each have golden records. Reader resolution remains T12. |
| AC-known-failure-modes | HOLDS | Generated `origin` is string `minLength` 1, not a `const`. `complete` is not a named descriptor property. |
| AC-safe-intermediate | HOLDS for examined writers and the TypeScript reader | Members optional; drafts remain 1.0.0 under Unreleased. Core head construction sets `inv_derivation`, `triggered_by`, and `inputs_complete` to `None`; descriptor `from` and `origin` to `None`. Blind-pass writer scans found no new-member keys. TypeScript reader returned `validated` for contract-negative lines. Rust reader and native CLI were not executed; that limit is recorded. |
| AC-changelog | HOLDS | `repo:CHANGELOG.md#L20@e62919104c83f00baa8238bac55e3179c31a4f83` names the three draft messages. |
| PR-claims | HOLDS for the repaired T7a claims | Body states writer non-emission, reader non-resolution and non-refusal, and the two contract negatives. Suite evaluates those expectations. Body does not claim CI green. Header paraphrase that CI is claimed green is not the body text. |
| Repo-4.4 | HOLDS | Spec §4.4: committed JSON Schema is what a reader validates against (`repo:spec/parley-vous-v0.3.md#L625-L629@e62919104c83f00baa8238bac55e3179c31a4f83`). |
| Repo-drafts | HOLDS | Changed messages remain 1.0.0 drafts under Unreleased. |
| Disqualifier | HOLDS as none demonstrated | No established BLOCKED defect. Schema admission of a disclosed contract-invalid pair is the claimed T7a reader act, not a demonstrated loss of essential intended use. |
| Required repairs | HOLDS as none | See below. |
| Unresolved material questions | HOLDS for sealed T7a acceptance, with named coverage limits | Local Docker generate was not launched. Wasm-enabled count 2473/3 was not independently reproduced. Core reader and native CLI were not executed. Those limits are material and must stay visible. They do not, on this evidence, leave a T7a acceptance item unresolved once RUL-3’s REPORTED generate:check is accepted with its limit. |

### Material reassurances

| Reassurance | Result | Evidence |
| --- | --- | --- |
| Prior F-1, F-2, F-3 withdrawn at the candidate | HOLDS | See F-1, F-2, F-3. |
| Suite now evaluates the two contract negatives | HOLDS | `repo:scripts/provenance-members.test.ts#L73-L93@e62919104c83f00baa8238bac55e3179c31a4f83` and `#L198-L200`. Checker reconfirm passed. Blind-pass mutant flipping OG-01 `contract_valid` to true failed with `contract=false`. Moriarty skip-exclusivity mutant failed with `contract=true` on `neg-contract-from-beside-origin`. Skip-derivation mutant failed on `neg-contract-inv-derivation-without-inv`. |
| Living README discloses schema admission | HOLDS | `repo:docs/topics/parley-emit/README.md#L307@e62919104c83f00baa8238bac55e3179c31a4f83` states mutual exclusion, schema admission, generator cause, `contract_valid: false`, and suite evaluation. |
| Writers do not emit the members; readers do not refuse them | HOLDS for inspected constructors, two example writers, and the TypeScript validator | Source and executed probes as above. Not a universal proof over every writer entry. |
| Generate acceptance without local Docker | HOLDS as RUL-3, REPORTED | Saved generate-job log, not a local regeneration. |
| Remaining LOW and INFORMATIONAL follow-ups do not withhold READY | HOLDS under records precedence | No open CRITICAL or HIGH finding. No REQUIRED_REPAIR. |
| Coverage limits in the draft are honest | FAILS in one material particular | See coverage-limit check. Other listed limits matched the evidence I reopened. |

### Findings

| ID | Result | Evidence and reasoning |
| --- | --- | --- |
| F-1 WITHDRAWN HIGH | HOLDS | Prior mechanism: suite claimed refusal while only inspecting fixture keys. At the candidate the suite recomputes `contract_valid` from the record. Schema and TypeScript reader still admit the pair; that remaining admission is F-11, disclosed, and not required to be refused in the safe intermediate state. Checker suite reconfirm and the saved mutants support withdrawal of the missing-oracle allegation. WITHDRAWN findings keep no active obligation. Severity remains HIGH on the withdrawn record; it is not open. |
| F-2 WITHDRAWN MODERATE | HOLDS | Candidate README paragraph at line 307 states schema admission. The prior omission is not present. |
| F-3 WITHDRAWN MODERATE | HOLDS | OG-01 line 13 records `inv_derivation` without `inv` as schema-valid and `contract_valid: false`, and states that no reader refuses it. Suite evaluates that expectation. Reader refusal remains out of T7a scope. |
| F-4 CONFIRMED LOW FOLLOW_UP | HOLDS | Spec §2.2 and the §5 head example still describe descriptors without the new optional members (`repo:spec/parley-vous-v0.3.md#L336-L347@e62919104c83f00baa8238bac55e3179c31a4f83`, `#L878-L884`). Issue 572 did not require a spec prose update. Optional members may be absent. Does not meet REQUIRED_REPAIR for this decision. |
| F-5 CONFIRMED LOW FOLLOW_UP | HOLDS | Schema descriptions say `from` and `origin` are mutually exclusive, and that `inv_derivation` is required when `inv` is present, while the descriptor `not` encodes only `sha256` and `error` (`repo:schemas/parley-vous.receipt.head.schema.json#L55-L58`, `#L143-L164`). Independent probe and TypeScript reader admitted the pair. Spec §4.4 makes that admission the documented reader act for T7a. First-deposition MODERATE is not required for this scoped decision. |
| F-6 CONFIRMED LOW FOLLOW_UP | HOLDS | OG-01 line 14 carries `contract_valid: true` under the suite’s narrowed definition (`repo:scripts/provenance-members.test.ts#L11-L16`). README records the known failure. |
| F-7 CONFIRMED LOW FOLLOW_UP | HOLDS | Writer page says no writer emits the members, then shows an unlabeled jsonl block that carries them (`#L5-L7`, `#L307-L312`). Adjacent paragraph is explicit. Not an established acceptance violation. |
| F-8 CONFIRMED LOW FOLLOW_UP | HOLDS | Snapshot body leaves the CI box unchecked and withholds the CI claim. Live listed Actions jobs later reported pass. Not a product defect. |
| F-9 CONFIRMED LOW FOLLOW_UP | HOLDS | Reader and Python living pages, and both package changelogs, do not mention the vocabulary. Root changelog does. Issue named `CHANGELOG.md`. |
| F-10 CONFIRMED LOW FOLLOW_UP | HOLDS | Contracts still say exclusivity is by `@parley_vous_exclusive` (`repo:docs/rfc/0001-contracts.md#L508`). SDL comment states the generator cannot encode that second pair (`repo:spec/parley-vous.graphql#L104-L107`). Exclusion is stated. |
| F-11 CONFIRMED LOW FOLLOW_UP; regrade from blind-pass MODERATE | HOLDS as LOW for this scoped decision | Blind pass B-F-1 graded MODERATE. The mechanism is confirmed: schema and TypeScript reader admit `from` beside `origin`; contracts and the test plan call the pair invalid; suite records `contract_valid: false`; no reader refuses it. Severity is judged by impact if triggered, not by present likelihood. “Current writers emit neither member” is prevalence and cannot by itself lower the grade. The remaining rationale can: issue acceptance asks that exclusions be stated; the test-plan edge is met as a contract negative; spec §4.4 makes schema admission the T7a reader contract; safe intermediate requires that no reader refuse the members. Impact if triggered is the claimed intermediate acceptance of a disclosed generator gap, which is minor for this decision. FOLLOW_UP is the correct disposition. Even if the grade stayed MODERATE, READY would not be withheld by severity precedence. |
| F-12 CONFIRMED LOW FOLLOW_UP | HOLDS | Table 5 form `<name>/<version>`; schema `inv_derivation` is string `minLength` 1. Independent line `inv_derivation: "core"` was schema-valid and suite-contract-valid. No current writer emits the member. |
| F-13 CONFIRMED INFORMATIONAL FOLLOW_UP | HOLDS | OG-01, OG-02, and OG-17 have `records.jsonl` and no `fixture.json`. Conformance human output reports those cases `absent`. Provenance suite ran the records. INFORMATIONAL cannot be REQUIRED_REPAIR. |

No finding is open at CRITICAL or HIGH. Counts in `CASE_FILE.md` include withdrawn findings by recorded severity; that is structural counting, not an open HIGH.

### Required repairs

| Check | Result | Evidence |
| --- | --- | --- |
| Draft claims none | HOLDS | `path_to_ready` is empty. Watson recall proposed no required repair. I confirmed from the candidate bytes and probe outputs, not from testimony alone. |
| Adverse-consequence rule | HOLDS | Each CONFIRMED finding is FOLLOW_UP. None is shown to violate a recorded T7a acceptance item that this head must still close, or to make a named audience take a wrong T7a action that the repaired papers do not already correct for a careful reader. Cosmetic or one-paper reading hazards stay FOLLOW_UP. |
| New factual claims in required-repair wording | N/A | No required repair wording exists. Follow-up repairs in Watson recall remain PROPOSED and were not adopted as required. |

### Probe dispositions

| ID | Result | Evidence and reasoning |
| --- | --- | --- |
| P-1 PROMOTE | HOLDS | `scripts/provenance-members.test.ts` already expresses the T7a schema and contract expectations. Checker reconfirm passed. Mutation calibration exists separately. Oracle follows the stated T7a contract, not the implementation’s silence. |
| P-2 ARCHIVE | HOLDS | Investigative schema and TypeScript reader probes. Optional later reader assertion is not required for this decision. |
| P-3 ARCHIVE | HOLDS | Mutation calibration of the existing suite, not a standing test and not a remaining defect. |
| P-4 ARCHIVE | HOLDS | Local Docker generate NOT_ATTEMPTED or BLOCKED by the disk floor. Nothing executed to promote. |
| P-5 ARCHIVE | HOLDS | Writer count-tool scans. T8d owns emission tests. |
| P-6 ARCHIVE | HOLDS | Host `bun test` without Wasm is already the repository gate. First blind-pass `bun test` is a retracted setup fault. |
| P-7 ARCHIVE | HOLDS | Corpus-runner observation. F-13 remains FOLLOW_UP. |
| P-8 ARCHIVE | HOLDS | REPORTED CI generate log. The generate job already exists. |

All four destinations were considered in Watson recall. The draft’s condensed triage matches those destinations. No maintained-test destination is left unvalidated in a way that this decision depends on, except that Docker generate itself was not re-executed here.

### Rulings

| ID | Result | Evidence and reasoning |
| --- | --- | --- |
| RUL-1 | HOLDS | F-1, F-2, and F-3 are withdrawn at the candidate for the reasons above. |
| RUL-2 | HOLDS | Issue 572 asks that exclusions be stated. Test-plan “invalid” is recorded as contract-invalid. Spec §4.4 makes the committed JSON Schema the reader contract. Safe intermediate requires that no reader refuse the members. |
| RUL-3 | HOLDS with the stated coverage limit | Local Docker generate was not launched. Checker free space 19178160128 bytes remains below 50 GiB. Offline `generate:check` passed with `docker: false`. Saved `evidence/front/generate-job.log` SHA-256 `3289abed6db15dd66dd3cbd861f3df2be50f37bd9cb89ca6223d09ed8e761e35` shows checkout of merge commit `81b258eebef1b06a61b822ba737d859ddd8a89c2`, message “Merge e62919104c83f00baa8238bac55e3179c31a4f83 into b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb”, then `bun run generate:check`. Result line: `{"event":"generate.result","mode":"check","docker":true,"ok":true,"problems":[]}`. Job completed after `generate:versions-cases`. `git diff --quiet 1a0d9a87 e629191 -- schemas generated spec/parley-vous.graphql` exited 0. Schema blob of `receipt.head` at sealed `current_main` `b2ec5a11` equals merge-base `0507d440` and differs from the candidate, so that merge did not replace the candidate schema bytes from `main`. The merge commit is not in the sealed worktree; identity rests on the saved log. The CI log is REPORTED execution, not a local regeneration. The repository generate job runs `generate:check`, which regenerates in the hermetic image and compares. That is sufficient for the generate acceptance item when the coverage limit stays visible. Issue wording also names `bun run generate`; write-mode generate was not a separate CI step. |
| RUL-4 | HOLDS | Issue asks for fixtures and runs. Directories hold hand-written records. Suite executed them. Corpus `fixture.json` reader fixtures remain T12 work. F-13 records runner visibility. |
| RUL-5 | HOLDS | Snapshot body withholds the CI claim. Header paraphrase is not the body text. |
| RUL-6 | HOLDS | No open CRITICAL or HIGH finding. No REQUIRED_REPAIR. Optional follow-ups do not prevent scoped READY. |

### Coverage matrix

| Row | Result | Notes |
| --- | --- | --- |
| Polling or retry loops INAPPLICABLE | HOLDS | T7a vocabulary and fixture change has no poll or retry loop. |
| Saved positive evidence INAPPLICABLE | HOLDS | No saved-receipt invalidation path was changed. |
| Identity, switch, or readiness EXERCISED | HOLDS | TypeScript reader validated schema-valid contract-negative lines. Draft names that the Rust reader process was not executed. |
| CLI and recovery commands NOT_EXERCISED | HOLDS as a visible limit | No CLI or recovery-command change in T7a scope. Native CLI writer was not run. Writer non-emission also rests on core constructor source and two example writers. |
| Repository conventions EXERCISED | HOLDS | Provenance suite, offline generate check, and saved GitHub generate and checks logs. Local Docker generate blocked by disk floor. Checker reconfirmed suite and offline check. |

Stateful matrix is present in `CASE_FILE.md`. Material untested rows and executions are named in notes `coverage_limits`, except for the GitHub merge-state error below.

### Coverage limits visible in the decision

| Limit | Result |
| --- | --- |
| Local Docker generate not launched; acceptance rests on inspected GitHub generate-job log plus offline digest check | HOLDS |
| Wasm-enabled `bun test` count 2473/3 not independently reproduced; host 2131/11/0; GitHub checks job 2133/11/0 | HOLDS. Checks log lines 2899-2901 record `2133 pass`, `11 skip`, `0 fail`. Blind-pass rerun recorded 2131/11/0. |
| Core reader process and native CLI writer not executed | HOLDS |
| GitHub `mergeStateStatus` is BLOCKED and `reviewDecision` is CHANGES_REQUESTED | FAILS as a current statement. At check time live `gh pr view` recorded `mergeStateStatus: DIRTY`, `mergeable: CONFLICTING`, `reviewDecision: CHANGES_REQUESTED`, head still `e62919104c83f00baa8238bac55e3179c31a4f83`. Live `main` is `8cb135f478d43d732103760c77714a400ac5fa15`, merge of pull request 667 at 2026-12-19T10:20:06Z. Draft timestamp is 2026-12-19T10:22:00Z. `git merge-tree --write-tree` of the sealed head against sealed `current_main` `b2ec5a11` still wrote tree `feefae001df734a5eea87bc1d7f9249184c01940` with exit 0. Merge is out of T7a product scope, but the coverage limit as written is not honest for a human merge reviewer. Snapshot: `evidence/checker/gh-pr-view.json`, `gh-main.json`, `gh-pr-667.json`. |
| Formal APPROVE from the author filing account may be refused | HOLDS as a capability note |
| Scratch source copies excluded from filing | HOLDS as a filing note |
| Unchanged T7a files not re-examined as a full second review except as needed | HOLDS as a delta-scope limit |

`CASE_FILE.md` prints coverage limits in Notes. The one-line `Decision: READY` and the `decision_statement` do not themselves repeat those limits. The papers still make the limits visible beside the decision. After revision, the issued statement should keep the material limits visible, including the live dirty merge state.

### Decision

| Check | Result |
| --- | --- |
| Recorded acceptance criteria against sealed evidence | HOLDS for T7a acceptance at the sealed head, with the generate coverage limit |
| Precedence | HOLDS. No open CRITICAL or HIGH. No REQUIRED_REPAIR. |
| Path to READY | HOLDS as empty if READY is the decision. Remaining obligations are follow-ups and coverage limits, not a repair path. |
| Remaining obligations | FOLLOW_UP F-4 through F-13. Coverage limits named above. Human merge still requires resolving the live conflict with current `main` and the existing CodeRabbit `CHANGES_REQUESTED` review. Those GitHub states are not a T7a acceptance failure. |
| Draft READY | Product READY for the sealed T7a examination can stand after the coverage-limit correction. The draft cannot be issued as written because one material coverage limit is false. |

## Incomplete checks and decision relevance

| Gap | Decision relevance |
| --- | --- |
| Local Docker generate not executed in this case | Material coverage limit. RUL-3 rests on REPORTED CI `generate:check`. Not a product disqualifier. |
| Wasm-enabled count 2473/3 not reproduced | Material coverage limit. Public checks job passed with a different count. Not shown false. |
| Rust reader and native CLI not executed | Material coverage limit for universal reader and writer claims. TypeScript reader and constructor source were examined. |
| Live merge conflict with current `main` | Out of T7a product scope. Material to a human merge decision. Must be stated accurately. |
| Merge commit `81b258ee` not present in the sealed worktree | Generate-job identity rests on the saved log. Acceptable as REPORTED evidence. |

## New claims in repairs

None. No required repair is proposed. Follow-up wording in Watson recall remains PROPOSED and was not adopted as required.

## Proposed errata

Do not edit original testimony. Front office may append:

**E-C-1.** Draft coverage limit: “GitHub mergeStateStatus is BLOCKED and reviewDecision is CHANGES_REQUESTED from an earlier CodeRabbit review.” Correction: at decision-check time, live GitHub recorded `mergeStateStatus` DIRTY, `mergeable` CONFLICTING, `reviewDecision` CHANGES_REQUESTED, head `e62919104c83f00baa8238bac55e3179c31a4f83`. `main` had moved to `8cb135f478d43d732103760c77714a400ac5fa15` at 2026-12-19T10:20:06Z, before the draft timestamp 2026-12-19T10:22:00Z. Merge-tree against sealed `current_main` `b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb` remained clean. Reason: the draft restated an earlier GitHub observation after `main` moved. Evidence: `evidence/checker/gh-pr-view.json`, `evidence/checker/gh-main.json`, `evidence/checker/gh-pr-667.json`. Affected decision: the READY statement may remain for sealed T7a acceptance; the issued coverage limit must name the live dirty merge state.

No other testimony correction is required for the checked IDs.

## Recommendation

Revise and recheck.

The sealed-head T7a evidence supports the draft’s product conclusion: prior F-1, F-2, and F-3 are withdrawn; no required repair remains; RUL-3 holds with its generate coverage limit; F-11’s LOW regrade holds for this scoped decision. Do not issue the draft as written. Correct the GitHub merge-state coverage limit, keep the other material coverage limits visible in the issued decision, and recheck that revision. I do not issue READY or any other Agency decision as final.

## Limits

This check is of the draft case against sealed evidence and the live GitHub facts named above. Finite probes do not establish universal writer non-emission or reader behaviour. REPORTED CI is not local Docker regeneration. Testimony was not treated as a substitute for reopening citations.
