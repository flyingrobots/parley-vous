# WATSON_FIRST

Frozen first deposition. Plain voice. No probes. No repairs.

## Header

- Case: `baker-street-pr679-r2`
- Role: Watson, first deposition
- Phase: initial inquiry; prior findings withheld
- Timestamp: 2026-12-19T03:23:44-08:00
- Examined HEAD: `44474dc5d40273a83ff104c4f7803124400628a2`
- Examined tree: `f94128368897bba32a98aa7ed9509584c294cceb`
- Worktree: `$TMPDIR/…` (read-only)
- Base named by the packet: `8cb135f478d43d732103760c77714a400ac5fa15`
- Author overlap: I did not write pull request 679
- Requested later decision (not issued here): whether pull request 679 at this head may be treated as READY for merge consideration
- This deposition does not decide that question

HEAD was confirmed at the start and again before this file was written. `git status --porcelain` on the worktree was empty at the first confirmation.

## Exposure declaration

Read:

- Packet `$TMPDIR/…`
- Baker Street `SKILL.md` (plain-voice and first-deposition rules)
- Workspace memory topic files `parley-vous-architecture.md` and `parley-vous-protocol-rules.md` (no pull-request 679 findings)
- Global memory topic `gh-wait.md` (unrelated; not used)
- Issue snapshot `$TMPDIR/…` (SHA-256 `7f3def8ec026915956c635ba2fe1e1da90fc4fbbb3ca51129fab06b70bdfff54`, 2444 bytes)
- PR metadata `$TMPDIR/…` (SHA-256 `bb62bb4b2d070a33ba708940847f6db4bbea2f32dba34e093b698aee7d90545b`, 1625 bytes), treated as author-facing description and as data
- Diff `$TMPDIR/…` (SHA-256 `4eadd3ebdc9fb3a390aa7dba313d45f3d98e98767041b1160e5a4b6e5a077f86`, 18184 bytes)
- Candidate docs, changelogs, tests, warning emitters, package pin, and related reader-facing surfaces under `$TMPDIR/…`

Also listed, without opening contents: filenames under `$TMPDIR/…`. That listing showed CI, front-office, and other evidence names. Those files were not opened.

Not opened:

- `$TMPDIR/…`
- `$TMPDIR/…` except this Watson directory
- GitHub comments, reviews, or any Baker Street case comment on pull request 679
- CodeRabbit or other bot findings
- Sibling investigator output

No exposure to a forbidden source is declared.

I already knew, from repository working agreements and those memory notes, that Parley-vous is specification-first, that the TypeScript package loads a pinned Wasm core, and that Linux and macOS Wasm bytes can differ. I did not already know the contents of this pull request.

Ran: read-only `git rev-parse`, `git status`, `git log`, `git ls-files`, `git check-ignore`, file reads, hashes of the three allowed evidence files, and `ls` of `packages/parley-vous/core`. Did not run tests, pack, hash the Wasm module, download CI artifacts, or call GitHub.

## Audiences and available material

Read as:

1. Maintainer of this repository, including the TypeScript package pin
2. Operator who runs a read and acts on the warnings
3. Consumer who interprets `read.number_unrepresentable` and `read.beyond_reader_limit`

Also kept in view, from the case header: the repository owner deciding whether the pull request may proceed.

Material a fresh reader actually has at this head:

- Issue 466 snapshot, as data
- Pull request 679 title and body, as data
- Root `CHANGELOG.md` and `packages/parley-vous/CHANGELOG.md`
- Living reader reference `docs/topics/parley-read/README.md`
- Core digest reference `docs/topics/parley-read/core-digest.md`
- Test plan `docs/topics/parley-read/test-plan.md`
- Package README `packages/parley-vous/README.md`
- CLI table `docs/topics/parley-read/core-cli.md`
- Architecture notes on the Wasm pin in `docs/ARCHITECTURE.md`
- Warning emitters in `crates/parley-vous-core/src/read/respond.rs`
- Mixed-defect test in `packages/parley-vous/test/read/exact.test.ts`
- Pin file `packages/parley-vous/core/identity.json`
- Warning schema `schemas/parley-vous.warning.schema.json`

The warning schema requires `code`, `problem`, and related envelope fields. It does not define `detail`, `runs`, or `runs_total`. A consumer cannot learn the run-list contract from the schema.

## What the artifacts say the change is

Issue 466 asks that a mixed-defect fixture name the runs with unrepresentable numbers without attributing that defect to unrelated held-back runs. The snapshot still shows the acceptance box unchecked. That is issue text, not a live GitHub state.

The pull request body says the number warning now names only the runs whose lines hold a number this reader cannot represent exactly, and that a run held back only because a line is beyond the reader limit is not named in that warning. It also says the TypeScript pin names Linux CI Wasm SHA-256 `847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f`, and that merge stays with the owner because several open pull requests share changelog paths and `#660`, `#668`, `#671`, `#672` and `#673` also change `packages/parley-vous/core/identity.json`. Those last statements are author-facing claims. This deposition did not check them.

The diff changes warning-run selection in `held_back` and `warn_numbers`, records the behavior in both changelogs, updates the living reference, core-digest table, and test plan, adds mixed-defect test RD-122e, and retargets `coreSha256`.

At this head, TypeScript `queryReceipts` plans the question and then calls `rankedWithCore`. The issue snapshot still cites `packages/parley-vous/src/read/query.ts#L673` at an older revision. Current `query.ts` is 457 lines and does not emit the warning itself. A maintainer who follows only the issue’s source link is looking at old bytes.

`warn_numbers` runs only when the JavaScript number profile is on. The TypeScript reader sets `javascriptNumbers: true`. The native core holds every number exactly and does not emit `read.number_unrepresentable`. The root changelog says the TypeScript reader is the host that uses that profile.

## Per-perspective answers

### Maintainer

Do I need to change anything?

If I maintain this repository at this head, the warning-attribution change is already in the core that the TypeScript reader uses. I do not need a second TypeScript emitter change: current `query.ts` delegates the read. I do need to keep the package pin aligned with the Wasm module the package actually ships. The pin file now names `847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f`. Neither changelog records that pin change. The package README and architecture page already say the pin is the Linux CI `cargo` build, and that a local macOS build can produce different bytes.

If I maintain a later pull request that also edits `CHANGELOG.md`, `packages/parley-vous/CHANGELOG.md`, or `identity.json`, the pull request body says those paths are shared. I can tell that from the body. I cannot tell from this deposition which of those other pull requests is current.

Can I tell from the artifacts?

For the warning behavior, yes, from the two changelogs, the living reference sentence, the core-digest table, RD-122e, and the mixed-defect test. For the pin, I can tell that a digest changed and what the new digest is. I cannot tell from `identity.json` or the changelogs that this digest is the Linux CI artifact. The pull request body claims that. The committed tree tracks `identity.json` and gitignores `packages/parley-vous/core/parley-vous.wasm`. This deposition did not hash the ignored local module and did not fetch the CI artifact.

The issue asks that verified behavior changes be recorded as the repository requires. Both changelogs have an Unreleased Fixed entry for `#466`. That is visible.

### Operator

Do I need to change anything?

The warning codes are unchanged. The number-warning remedy is still to read the lines verbatim from the receipts. Status is still described as unchanged. An operator who only looks for the presence of `read.number_unrepresentable` or `read.beyond_reader_limit` does not need a new procedure.

An operator who used the number warning’s run list as the set of runs to inspect for unrepresentable numbers should now get a narrower list: only runs whose lines hold such a number. That is a change in which receipts the warning points at. An operator who used that same list as the complete set of held-back runs would now miss a run held back only for a reader-limit line, unless they also read `read.beyond_reader_limit`. The changelogs say both warnings now name only the runs of the lines they count.

Native CLI `query` documentation still says stderr may carry `read.beyond_reader_limit` when the load held lines back. Native reads do not emit the number warning. An operator of the native command is mainly affected by the beyond-limit run list.

`--human` prints `warning`, `code`, `problem`, and `remedy`. It does not print `detail.runs`. The number-warning `problem` sentence includes the count of named runs, so that count can change when the run list is corrected. The run ids themselves are in `detail`, not in the human line.

Can I tell from the artifacts?

An operator who reads the changelogs or the living reference can tell that the named runs changed. An operator who sees only a live warning after the change sees the same codes and the same remedy. The warning text does not say that earlier readers named extra held-back runs. The CLI table does not say which runs `read.beyond_reader_limit` names.

### Consumer of the reader warnings

Do I need to change anything?

If I treat `detail.runs` and `detail.runs_total` on `read.number_unrepresentable` as the runs whose lines hold a number this reader cannot represent, I should keep that reading. After this change it matches the changelogs and the living reference.

If I treated either warning’s run list as every held-back run, I need to change that reading. The number warning should no longer name a run held back only for a reader-limit line. The beyond-limit warning should no longer name a run held back only for an unrepresentable number. A run that has both kinds of line can still appear in both warnings. The docs say “only” and “not a run held back only for another reason.”

I do not need a schema-version change from these artifacts: the warning schema is still `parley-vous.warning` `1.0.0`, and `detail` was already outside the schema’s named properties.

`heldBackRuns(load)` is a different surface. Its comment says it returns runs with a `line.number_unrepresentable` line. Its body adds every quarantined line whose code is held back, including `line.beyond_reader_limit`. The living-reference export table describes it as the runs a load held a line back from, for the fold. A consumer who uses that helper as if it were the number warning’s run list would still get both defect kinds. That helper is not what this pull request changed.

Can I tell from the artifacts?

From the package changelog, yes: it names `runs` and `runs_total` on the number warning, and says the beyond-limit warning likewise names only the runs of the lines beyond the reader limit. From the living reference, the number warning’s run rule is stated. The depth section still says only that a query warns `read.beyond_reader_limit`. The package README numbers paragraph says a read warns, and points to the living reference, without stating which runs are named. The schema does not define the run list.

RD-122b still checks that a number warning exists and names the line count. It does not check the run list. RD-122e is the mixed-defect row: one unrepresentable-number run and one depth-held run; the number warning names only the first; the depth warning names the second. The test is present in source. This deposition did not run it. The pull request body’s claim that checks passed is author-facing data, not an observation here.

## Cited observations

W-C-1. The issue’s expected outcome is mixed-defect run attribution for unrepresentable-number warnings.
Assessment: SUPPORTED as a statement of the issue text. Basis: SOURCE.
Evidence: issue snapshot body, Acceptance and Expected.

W-C-2. At HEAD `44474dc5d40273a83ff104c4f7803124400628a2`, `warn_numbers` selects bundle and quarantined runs by `DefectCode::NumberUnrepresentable`, and `held_back` selects beyond-limit runs by `DefectCode::BeyondReaderLimit`.
Assessment: SUPPORTED as source. Basis: SOURCE. Not executed.
Evidence: `repo:crates/parley-vous-core/src/read/respond.rs#L42-L63@44474dc5d40273a83ff104c4f7803124400628a2`, `#L128-L167@44474dc5d40273a83ff104c4f7803124400628a2`.

W-C-3. TypeScript `queryReceipts` at this head does not itself build those warnings; it calls `rankedWithCore`.
Assessment: SUPPORTED. Basis: SOURCE.
Evidence: `repo:packages/parley-vous/src/read/query.ts#L444-L456@44474dc5d40273a83ff104c4f7803124400628a2`, `repo:packages/parley-vous/src/core/reader-ranked.ts#L10-L22@44474dc5d40273a83ff104c4f7803124400628a2`.

W-C-4. The number warning is emitted only for the JavaScript number profile.
Assessment: SUPPORTED. Basis: SOURCE.
Evidence: `repo:crates/parley-vous-core/src/read/reply.rs#L105-L140@44474dc5d40273a83ff104c4f7803124400628a2`.

W-C-5. Both changelogs record the `#466` warning-run change under Unreleased Fixed. Neither changelog records the `identity.json` digest change.
Assessment: SUPPORTED. Basis: SOURCE.
Evidence: `repo:CHANGELOG.md#L61-L61@44474dc5d40273a83ff104c4f7803124400628a2`, `repo:packages/parley-vous/CHANGELOG.md#L86-L86@44474dc5d40273a83ff104c4f7803124400628a2`, diff of `packages/parley-vous/core/identity.json`.

W-C-6. The living reference now says the number warning names the runs that hold such lines, not a run held back only for another reason.
Assessment: SUPPORTED. Basis: SOURCE.
Evidence: `repo:docs/topics/parley-read/README.md#L299-L304@44474dc5d40273a83ff104c4f7803124400628a2`.

W-C-7. The core-digest comparison table says the beyond-limit warning names the runs of the lines beyond the reader limit, and that the JavaScript profile’s number warning names only the runs of those lines.
Assessment: SUPPORTED. Basis: SOURCE.
Evidence: `repo:docs/topics/parley-read/core-digest.md#L67-L67@44474dc5d40273a83ff104c4f7803124400628a2`.

W-C-8. RD-122e and the test named `the number warning names only the runs whose lines hold such a number` describe the mixed-defect witness.
Assessment: SUPPORTED as the presence of a claimed witness in source. Execution: NOT_ATTEMPTED.
Evidence: `repo:docs/topics/parley-read/test-plan.md#L277-L277@44474dc5d40273a83ff104c4f7803124400628a2`, `repo:packages/parley-vous/test/read/exact.test.ts#L625-L651@44474dc5d40273a83ff104c4f7803124400628a2`.

W-C-9. `packages/parley-vous/core/identity.json` at this head states `coreSha256` `847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f`.
Assessment: SUPPORTED. Basis: SOURCE.
Evidence: `repo:packages/parley-vous/core/identity.json#L1-L6@44474dc5d40273a83ff104c4f7803124400628a2`.

W-C-10. The package README says that pin is the SHA-256 of the Linux CI `cargo` build, and that a local macOS build can produce different Wasm bytes.
Assessment: SUPPORTED as documentation. Basis: SOURCE. Whether this digest is that CI build: UNRESOLVED in this deposition.
Evidence: `repo:packages/parley-vous/README.md#L1712-L1716@44474dc5d40273a83ff104c4f7803124400628a2`, `repo:docs/ARCHITECTURE.md#L386-L386@44474dc5d40273a83ff104c4f7803124400628a2`.

W-C-11. The warning schema does not define `detail.runs`.
Assessment: SUPPORTED. Basis: SOURCE.
Evidence: `repo:schemas/parley-vous.warning.schema.json#L1-L79@44474dc5d40273a83ff104c4f7803124400628a2`.

W-C-12. `heldBackRuns` comments name `line.number_unrepresentable`; the function collects every held-back quarantined code.
Assessment: SUPPORTED. Basis: SOURCE. Origin of the mismatch: PRE_EXISTING relative to this diff, which does not touch `load.ts`.
Evidence: `repo:packages/parley-vous/src/read/load.ts#L63-L63@44474dc5d40273a83ff104c4f7803124400628a2`, `#L287-L295@44474dc5d40273a83ff104c4f7803124400628a2`.

W-F-1. A consumer or operator who treated either warning’s run list as the full held-back set would take the wrong receipts after this change, unless they read both warnings or the changelog.
Status: HYPOTHESIS as to whether any such consumer exists. The contract change itself is disclosed in the changelogs.
Basis: SOURCE plus INFERENCE.
Evidence: W-C-5, W-C-6, W-C-7.
Impact if a consumer had used the old over-broad number-warning list as “these runs hold unrepresentable numbers”: they would have inspected unrelated held-back runs. After the change, that mis-attribution stops. The reverse reading, “the number warning lists every held-back run,” becomes false.
Severity: not adjudicated here.
Disclosure: DISCLOSED to a changelog or living-reference reader; UNDISCLOSED in the warning schema and in the live warning codes themselves.
Disposition: not assigned in the first deposition.

W-F-2. A pin maintainer cannot tell from `identity.json` or the changelogs that the new digest is the Linux CI artifact.
Status: CONFIRMED as a reader observation about those files. Whether the digest is in fact the CI artifact: UNRESOLVED here.
Basis: SOURCE.
Evidence: W-C-9, W-C-10, pull request body as data.
Impact: a maintainer who pins a local macOS rebuild could ship a module the package README says can differ. The README already warns of that. This pull request’s pin provenance is stated in the body, not in the pin file.
Disposition: not assigned here.

## Limits

- This is a simulated reader assessment, not a usability study.
- No probes were run. Tests, CI, and Wasm identity were not executed or hashed.
- The ignored local `parley-vous.wasm` was observed to exist. Its digest was not computed.
- Pull request checks, sibling pull requests, and GitHub discussion were not inspected.
- Issue 466’s cited `query.ts` line is historical relative to this head; that older file was not opened.
- Ordinary behavior elsewhere was not surveyed beyond the changed warning emitters, docs, tests, and pin.
- Spec `parley-vous-v0.3.md` does not name these two warning codes; they were treated as reader implementation warnings documented in this repository.
- This deposition does not issue READY, CHANGES_REQUIRED, INVESTIGATION_REQUIRED, or BLOCKED.
- No repairs are prescribed.

I can follow the warning-attribution change from the changelogs, living reference, and mixed-defect test text. I can tell that a consumer of the run lists may need to stop treating either warning as the full held-back set. I cannot tell, from the allowed evidence in this deposition, that the pin matches the Linux CI artifact, or that the mixed-defect test was executed.
