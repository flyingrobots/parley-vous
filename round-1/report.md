No repair is required for merge of this head.

The mixed-defect fixture `the number warning names only the runs whose lines hold such a number` passed locally and in CI. On the sealed head, a load with one unrepresentable-number run and one depth-held run emitted `read.number_unrepresentable` naming only the number run, and `read.beyond_reader_limit` naming only the depth run. The same mixed load on the base named both runs in both warnings.

The package pin `847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f` matches the worktree Wasm module and the CI artifact `parley-vous-core-wasm` from run 50478166605.

Open follow-ups, neither blocking READY:

- F-1, LOW: the living surface tables still describe `UNREPRESENTABLE_WARNING` as the warning reported for the runs a load held a line back from. After this change, `heldBackRuns` still includes depth-held runs, while the number warning names only number-held runs. The quarantine paragraph and the changelogs state the corrected contract.
- F-2, LOW: the TypeScript README depth section still says only that a query warns `read.beyond_reader_limit`, without naming the runs. The changelog and `core-digest.md` do.

Checks that passed: local mixed fixture; local `exact.test.ts` 109 pass; cargo `read_budget` depth-warning tests; CI jobs on this head, including the named fixture and `bun test` 2132 pass.

Unexamined: full local `bun test`; Python Wasm suites; native CLI number-warning path, which the exact profile does not emit; 21-run truncation; mixed defects on a history segment.

Fresh blind pass: not performed. Checker: sequential self-check.
