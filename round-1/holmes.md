# Holmes testimony

Role: Holmes. Phase: verification.
Reviewer basis: sequential labeled pass by the same agent. Not a fresh context.
Prior exposure: Watson's first deposition was written first in this same context; this pass did not use Holmes as a blind reader of that deposition. Implementation, tests, pin, and CI logs were inspected here.
Plain voice: yes.

## Reading and execution basis

Read at `$TMPDIR/…` at head `44474dc5d40273a83ff104c4f7803124400628a2`, base `8cb135f478d43d732103760c77714a400ac5fa15`. Working tree was clean at seal and after the later test runs recorded by Moriarty. This pass executed no product tests; those executions are Moriarty's. CI logs and author comments are REPORTED.

## Claims

### H-C-1
Proposition: On the sealed head, `queryReceipts` does not construct the number warning in TypeScript; it plans the query and calls the core through `rankedWithCore`, and the recorded read sets `javascriptNumbers: true`.
Assessment: SUPPORTED.
Basis: SOURCE.
Evidence: `repo:packages/parley-vous/src/read/query.ts#L444-L456@44474dc5d40273a83ff104c4f7803124400628a2`; `repo:packages/parley-vous/src/core/reader-session.ts#L33-L41@44474dc5d40273a83ff104c4f7803124400628a2`.
Reasoning: Issue 466's observed citation named `packages/parley-vous/src/read/query.ts` at an older revision. On this head that file no longer emits the warning.
Limits: This does not by itself prove the warning contents.

### H-C-2
Proposition: The core emits `read.number_unrepresentable` only when the JavaScript number profile is on, after `warn_held_back`.
Assessment: SUPPORTED.
Basis: SOURCE.
Evidence: `repo:crates/parley-vous-core/src/read/reply.rs#L136-L140@44474dc5d40273a83ff104c4f7803124400628a2`.
Reasoning: `if javascript { warn_numbers(...) }`. The native exact profile is documented not to hold numbers as unrepresentable.
Limits: Native CLI warning behavior was not executed in this pass.

### H-C-3
Proposition: On the sealed head, `warn_numbers` counts `line.number_unrepresentable` lines and names only runs that have such a line, from bundle defects and from `load.quarantined`.
Assessment: SUPPORTED.
Basis: SOURCE.
Evidence: `repo:crates/parley-vous-core/src/read/respond.rs#L129-L166@44474dc5d40273a83ff104c4f7803124400628a2`; `repo:crates/parley-vous-core/src/read/load.rs#L188-L189@44474dc5d40273a83ff104c4f7803124400628a2`.
Reasoning: The line count filters `DefectCode::NumberUnrepresentable`. The run set filters the same code, instead of every held-back defect. `load.quarantined` is populated from every file defect, including held-back lines, despite the field name.
Limits: Source inspection of the filter, not a proof for every load shape.

### H-C-4
Proposition: On the base commit, `warn_numbers` counted number lines and then named every held-back run, including runs held back only for another held-back code.
Assessment: SUPPORTED.
Basis: SOURCE.
Evidence: `git show 8cb135f478d43d732103760c77714a400ac5fa15:crates/parley-vous-core/src/read/respond.rs`, `warn_numbers` and `held_back`.
Reasoning: Base `warn_numbers` filtered `b.held_back().next().is_some()` and `d.code.is_held_back()`. `is_held_back` is `BeyondReaderLimit | NumberUnrepresentable`.
Limits: Historical source, not this pass's execution. Moriarty later executed the mixed fixture on the base Wasm.

### H-C-5
Proposition: On the sealed head, the depth warning's run set is limited to `BeyondReaderLimit` defects.
Assessment: SUPPORTED.
Basis: SOURCE.
Evidence: `repo:crates/parley-vous-core/src/read/respond.rs#L42-L63@44474dc5d40273a83ff104c4f7803124400628a2`.
Reasoning: `held_back` now filters bundle defects and quarantined lines by `BeyondReaderLimit`. Base `held_back` named every bundle with any held-back line.
Limits: The line count already filtered `BeyondReaderLimit` on the base; the defect was the run list.

### H-C-6
Proposition: The added TypeScript fixture writes one run with `0.1000000000000000055` and one run with a 127-level nested array result, then asserts the number warning names only the first run and the depth warning names the second.
Assessment: SUPPORTED.
Basis: SOURCE.
Evidence: `repo:packages/parley-vous/test/read/exact.test.ts#L625-L651@44474dc5d40273a83ff104c4f7803124400628a2`; RD-122e in `docs/topics/parley-read/test-plan.md`.
Reasoning: The fixture matches issue 466's mixed-defect requirement. `toMatchObject({ runs: [depthRun] })` is an exact array match under Bun, as Moriarty later probed.
Limits: This claim is about the fixture text, not a pass result.

### H-C-7
Proposition: The living quarantine paragraph now says the number warning names the runs that hold such lines, not a run held back only for another reason.
Assessment: SUPPORTED.
Basis: SOURCE.
Evidence: `repo:docs/topics/parley-read/README.md#L299-L305@44474dc5d40273a83ff104c4f7803124400628a2`.

### H-C-8
Proposition: The sealed package pin `coreSha256` is `847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f`, and the worktree module `packages/parley-vous/core/parley-vous.wasm` has that digest.
Assessment: SUPPORTED.
Basis: SOURCE.
Evidence: `packages/parley-vous/core/identity.json`; `shasum -a 256` of the worktree module and of the downloaded CI artifact `parley-vous-core-wasm` from run 50478166605.
Limits: The Wasm file is untracked; identity is the pin plus the observed bytes.

### H-C-9
Proposition: CI on the sealed head passed, including the named mixed fixture and `bun test` 2132 pass, 0 fail.
Assessment: SUPPORTED as a reported CI observation, and the named fixture was later executed locally by Moriarty.
Basis: REPORTED, with later EXECUTED corroboration belonging to Moriarty.
Evidence: checks job 155756865035 log lines for the fixture and the 2132 pass summary; `gh pr checks 679`.
Limits: CodeRabbit was still pending when checks were first read. It is not one of the workflow jobs that reported pass.

### H-C-10
Proposition: `heldBackRuns` still returns every run with a held-back line, number or depth, for the fold.
Assessment: SUPPORTED.
Basis: SOURCE.
Evidence: `repo:packages/parley-vous/src/read/load.ts#L62-L63@44474dc5d40273a83ff104c4f7803124400628a2` and `#L292-L295`.
Reasoning: Fold hold-back remains broader than the number warning's run list. That split is the intended repair, and it makes the older surface-table grouping inaccurate.

## Findings

### H-F-1
Related claims: H-C-7, H-C-10.
Status: CONFIRMED.
Basis: SOURCE.
Evidence: `docs/topics/parley-read/README.md` Surface table row for `heldBackRuns`, `NUMBER_UNREPRESENTABLE`, `UNREPRESENTABLE_WARNING`; `packages/parley-vous/README.md` equivalent row.
Impact: A maintainer reading the surface table as the warning contract → treats `read.number_unrepresentable` as the warning for every held-back run → can restore or document the pre-fix run list.
Severity: LOW. The same living page's quarantine paragraph states the corrected contract, and the changelogs do too. The table groups a fold helper with the warning code.
Prevalence: The two README tables, both unchanged by this pull request.
Origin: EXPOSED. The table wording predates this change; the change made `heldBackRuns` and the number warning name different run sets.
Intentionality: UNKNOWN.
Disclosure: UNDISCLOSED on those table rows; DISCLOSED in the quarantine paragraph and changelogs.
Disposition: FOLLOW_UP.
Decision relevance: Does not violate issue 466's mixed-fixture acceptance. Not a required repair for this merge decision.

### H-F-2
Related claims: H-C-5, H-C-7.
Status: CONFIRMED.
Basis: SOURCE.
Evidence: `docs/topics/parley-read/README.md` depth section still says only "A query warns `read.beyond_reader_limit`."
Impact: A caller of the depth warning reading only that section cannot tell which runs it names after the run list narrowed.
Severity: LOW.
Prevalence: That README section; `core-digest.md` step 4 and the changelogs do name the depth warning's runs.
Origin: PRE_EXISTING incompleteness, made more relevant by this change.
Intentionality: UNKNOWN.
Disclosure: DISCLOSED in changelog and `core-digest.md` table; not in the TypeScript README depth section.
Disposition: FOLLOW_UP.
Decision relevance: Not the issue 466 acceptance bar.

## Coverage limits

Did not execute tests in this pass. Did not inspect every history-segment load. Did not review unrelated open pull requests except as merge-conflict context in author comments. Stateful polling and recovery commands are inapplicable to this warning construction. Identity of the Wasm pin was checked as bytes and CI artifact identity, not by rebuilding the module.
