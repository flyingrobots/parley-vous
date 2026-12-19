No finding requires a repair on this examination.

> Watson turned the ledger to RD-6c and found the old sentence still sitting there, untroubled. *“The living page has moved on,”* he said. *“This row has not.”*

**F-1 · LOW · FOLLOW_UP.** `docs/topics/parley-read/test-plan.md` row RD-6c still says only that a fuller record is returned and a disagreement is reported. It does not name `a_field_first_supplied_by_a_later_copy_keeps_that_copy_as_its_source`. `docs/topics/parley-read/core-bundles.md` and `CHANGELOG.md` do state the standing-copy rule. Proposed later repair: name the new witness in the test plan.

> SHA-lock Holmes compared the older disagreement test with the new one. *“The digits are present,”* he said. *“The values that matter are not, in that older oracle.”*

**F-2 · LOW · FOLLOW_UP · PRE_EXISTING.** `a_disagreement_keeps_every_value_and_says_which_copy_stood` still asserts digits that can also be line numbers. The new fixture uses distinctive values and carries issue 449's acceptance. Proposed later repair: give that older test distinctive values and associate each value with its copy.

## Checks

Passed locally at `364e24035b908bdc21cda093b7b1558bbe3cac06`:

- `cargo test -p parley-vous-core --test read_bundles a_field_first_supplied_by_a_later_copy_keeps_that_copy_as_its_source -- --exact`
- `cargo test -p parley-vous-core --test read_bundles` — 62 passed
- `cargo fmt --all --check`
- `cargo clippy -p parley-vous-core --all-targets --all-features --locked -- -D warnings`
- Scratch probes: first copy that carried the field; later copy in a second file; sidecar supplier; agreeing later copies; three sole projections

Failed as historical RED, not as the sealed head:

- The same regression at `29252ff78ac4b860b4e393b56890823f0e7c4eb5` named line 1 as standing
- Mutant `standing-uses-record-line` named line 1 as standing

Reported, not re-executed: CI on `364e24035b908bdc21cda093b7b1558bbe3cac06` succeeded.

Unexamined locally: Wasm boundary suites; independent hash of `packages/parley-vous/core/identity.json` `coreSha256`; a fresh blind code pass.

Named questions:

- `copies.disagree` names the copy that supplied the standing value: yes, on the examined fixtures.
- The record keeps the first copy's line: yes.
- The projection fold path has the same defect: no. Sole projections emit `copies.projected_disagree`, which does not name a standing copy.
