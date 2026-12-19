# Holmes — what the evidence establishes

Reading basis: SOURCE inspection of the sealed worktree at `0c7817a861d8028eb97e5d8529291aa1c13cbd62`, plus EXECUTED local cargo tests recorded under `evidence/moriarty/` (this Holmes pass reused those transcripts; it did not re-run them). The Wasm pin was checked from the downloaded Linux CI artifact hashes in `evidence/front/`.

## Claims

### H-C-1 Named location-stage receipt failure reaches the run when another readable source names that run
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: `crates/parley-vous-core/src/read/load.rs` lines 160–162 and 255–272 at the sealed head; locator `locate.rs` lines 237–246 names the run from the file name; test `a_receipt_the_locator_cannot_inspect_is_in_its_run_when_another_source_names_that_run` asserts seqs `[3]`, `foldable() == false`, bundle code `ReceiptUnreadable`, and the same defect in `Load::defects`. Local run: 4 related tests passed.
Limits: the maintained fixture uses one extra file `zz.jsonl`. Extra probes covered a second run and a state-location copy.

### H-C-2 The same named failure stays in `Load::defects` and builds no bundle when no readable source names the run
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: `assemble` builds bundles only from `sources_by_run` of files that were read (`load.rs` 177–249). An uninspectable receipt is not pushed to `located.files` (`locate.rs` 233–248). Test `a_receipt_the_locator_cannot_inspect_and_no_other_source_names_builds_no_bundle` passed.

### H-C-3 A location failure that names no run stays load-only
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: `attribute_located_receipts` requires `DefectCode::ReceiptUnreadable` and `defect.run`. List failure uses `LocationUnreadable` with `run: None` (`locate.rs` 212–224). Test `a_location_that_cannot_be_listed_stays_a_load_defect_and_names_no_run` passed: the other run stays foldable and does not carry `LocationUnreadable`.

### H-C-4 Fixtures confirm the two outcomes named on issue 452, and both outcomes are documented
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: issue acceptance is data: fixtures confirm when a known run receives a receipt failure and when an unresolved location remains a load-only defect; document both outcomes. The first and third new tests match those two outcomes. The second test documents the no-bundle case the originating docs finding required. `docs/topics/parley-read/core-bundles.md` lines 7 and 52 state both outcomes and the no-bundle miss. `CHANGELOG.md` Unreleased / Fixed in the core records the same.

### H-C-5 Docs and changelog agree with the code for the changed outcomes
Assessment: SUPPORTED for `core-bundles.md` and the new changelog entry. Basis: SOURCE.
Limits: `Load::defects` rustdoc at `load.rs` 62–63 still says the defects belong to no bundle. Table 1's `defects` row still omits `receipt.unreadable`. Those texts are incomplete relative to the updated topic page; they are recorded as findings, not as a refutation of H-C-4's named documentation surface.

### H-C-6 The core identity pin matches the Linux CI artifact of the reviewed head
Assessment: SUPPORTED. Basis: EXECUTED hash of the downloaded artifact; REPORTED CI success.
Evidence: cargo job of run 50468356360 on head `0c7817a8`, ubuntu-latest, uploaded `parley-vous-core-wasm`. Downloaded artifact id 17302102300. File `parley_vous_wasm.wasm` SHA-256 `b2c65696b59f31482af884633ca73a5d207718af81a97f2b4dd3cedcc8c7703a`, equal to `packages/parley-vous/core/identity.json` `coreSha256`. The same digest was observed on the earlier pin-source run 50467247640 artifact. No local rebuild was used.
Limits: GitHub `checks` job success is REPORTED, including `pack-core.ts --npm` against that artifact.

### H-C-7 Current origin/main
At issue, `origin/main` is `d930bed09d0ff04d64b7b2670d5402d995692472`. Merge-base with the reviewed head remains `0507d440ae680ef42aba9169544f0288f15a2a97`. GitHub still records the pull request base as that merge-base. `git merge-tree --write-tree origin/main HEAD` exited 0. Main added examples and a changelog section; it did not change `load.rs`.

## Findings

### H-F-1 Stale `Load::defects` rustdoc
Status CONFIRMED. The public comment says defects belong to no bundle. After this change, a named unreadable receipt is also in its bundle when a readable source names the run. Origin PRE_EXISTING for read-stage failures, EXPOSED further by this change. Severity LOW. Disposition FOLLOW_UP: the issue's documentation surface, `core-bundles.md`, now states the overlap.

### H-F-2 Table 1 omits receipt unreadability from bundle defects
Status CONFIRMED. INFORMATIONAL FOLLOW_UP. Later sections and Table 2 now state the overlap.

## Coverage limits
TypeScript reader not re-examined. Bridge file summaries for uninspectable receipts were probed only as locate membership, not as a full bridge encode. Full `bun test` was not re-run locally; CI on the head is REPORTED green.
