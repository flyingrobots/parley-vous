# Watson first deposition

Role: Watson. Phase: first deposition.
Reviewer basis: sequential labeled pass by the same agent. Not a fresh context. Not blind.
Prior exposure, declared before this deposition: the pull request body, issue 466, author comments on the pull request, the sealed candidate diff, and the living-doc sentences this deposition cites. Implementation of `respond.rs` warning construction was not used as the reader's ground for this deposition.

Plain voice: yes.

## Audience

1. A caller of `queryReceipts` who reads `read.number_unrepresentable` and `read.beyond_reader_limit` to decide which runs to inspect.
2. A maintainer who updates the TypeScript reader, the Rust core, or the living docs.
3. The repository owner deciding whether pull request 679 is ready to merge.

## Available material

- Issue 466, treated as data: a mixed-defect fixture names the runs with unrepresentable numbers without attributing that defect to unrelated held-back runs.
- Pull request 679 body and author comments.
- `docs/topics/parley-read/README.md`, `core-digest.md`, `test-plan.md`.
- Root `CHANGELOG.md` and `packages/parley-vous/CHANGELOG.md`.
- The added TypeScript fixture named `the number warning names only the runs whose lines hold such a number`.
- `packages/parley-vous/core/identity.json`.

## Per-perspective answers

### Caller

Do I need to change anything? The changelogs say the number warning now names only the runs whose lines hold a number this reader cannot represent, and that the depth warning likewise names only the runs of the lines beyond the reader limit. A caller who used `detail.runs` as "every held-back run" would need to stop treating a named run as evidence of the other defect. The package changelog says the warning still counts the number lines, and that `runs` and `runs_total` now name only the runs of those lines.

Can I tell from this? From the package changelog and the quarantine paragraph in `docs/topics/parley-read/README.md`, yes for the number warning. The README now says the warning names how many such lines and which runs hold them, not a run held back only for another reason.

What I cannot tell from the reader docs alone: the README surface table still describes `UNREPRESENTABLE_WARNING` as "the code of the warning a read reports for them", where "them" is "the runs a load held a line back from". That sentence does not say the warning is limited to number lines. The depth section of the same README still says only "A query warns `read.beyond_reader_limit`," without saying which runs that warning names.

### Maintainer

Do I need to change anything? The TypeScript package pin in `identity.json` now names SHA-256 `847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f`. The pull request says that digest is the Linux CI Wasm core, not a local build. A local rebuild that does not match that pin would be a packing problem. `core-digest.md` now says the JavaScript profile still warns `read.number_unrepresentable`, naming only the runs of those lines, and that the core itself has no `number_unrepresentable` because it holds every number exactly.

Can I tell from this? The test-plan row RD-122e states the mixed fixture and the expected warning contents. The changelogs record both warning-run lists. The surface table in the README was not updated in this pull request.

### Owner

Do I need to change anything before merge? The pull request says merge stays with the owner, and that several open pull requests share changelog paths and `packages/parley-vous/core/identity.json`. Footprint, as posted, is input to that later merge decision. This deposition does not decide merge readiness.

## Cited observations

- W-C-1. Issue 466 asks for a mixed-defect fixture that names the runs with unrepresentable numbers without attributing that defect to unrelated held-back runs. Source: issue 466 body. Assessment of the requested outcome as stated: PLANNED until the fixture and the emitted warnings are examined. Basis: SOURCE.

- W-C-2. The package changelog states that `read.number_unrepresentable` now names only the runs of the number lines, and that `read.beyond_reader_limit` names only the runs of the lines beyond the reader limit. Source: `packages/parley-vous/CHANGELOG.md` Unreleased Fixed. Basis: SOURCE.

- W-C-3. The living quarantine paragraph now says the number warning names how many such lines and which runs hold them, not a run held back only for another reason. Source: `docs/topics/parley-read/README.md` around the quarantine section. Basis: SOURCE.

- W-F-1. The README surface table still says `UNREPRESENTABLE_WARNING` is the warning a read reports for the runs a load held a line back from. A maintainer using that table as the contract could keep treating the number warning as naming every held-back run. Status: HYPOTHESIS pending Holmes on whether the table is the canonical living contract and whether callers are directed there. Severity: LOW if the quarantine paragraph is the page a reader actually uses; UNKNOWN until the rest of the docs are checked. Basis: SOURCE. Locator: `docs/topics/parley-read/README.md` Surface table.

- W-F-2. The README depth section does not say which runs `read.beyond_reader_limit` names. After this change, the changelog says that warning's run list also narrowed. A caller of the depth warning cannot tell from that README sentence whether a number-held run is still named. Status: HYPOTHESIS. Severity: LOW. Basis: SOURCE.

- W-C-4. RD-122e names one run with an unrepresentable number and one run whose result nests past the reader depth limit, and expects the number warning to name only the first run and the depth warning to name the second. Source: `docs/topics/parley-read/test-plan.md`. Basis: SOURCE.

- W-C-5. The added test expects `numberWarning.record.detail` to match `{ lines: 1, runs: [numberRun], runs_total: 1 }` and the depth warning to match `{ runs: [depthRun] }`. Source: `packages/parley-vous/test/read/exact.test.ts`. Basis: SOURCE. Limit: this deposition did not run the test.

## Limits

This is a simulated reader assessment, not a usability study. No probes were run. No repairs are prescribed. Implementation correctness, Wasm identity beyond the pin string, CI results, and whether the TypeScript reader actually emits the core warning are left to later phases.
