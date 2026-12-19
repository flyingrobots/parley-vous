No repair is required for merge consideration of this head.

Round 2 examined the same head `44474dc5d40273a83ff104c4f7803124400628a2` in fresh contexts. The earlier examination of this head recorded a sequential self-check and did not perform a fresh blind pass. This round is that examination.

The mixed-defect fixture `the number warning names only the runs whose lines hold such a number` passed on the sealed head. A load with one unrepresentable-number run and one depth-held run emitted `read.number_unrepresentable` naming only the number run, and `read.beyond_reader_limit` naming only the depth run. The same mixed load on the base Linux core named both runs in both warnings, and the maintained test failed there.

The package pin `847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f` matches the Linux CI artifact `parley-vous-core-wasm` from run 50478166605 at this head.

Open follow-ups, neither blocking READY:

- F-1, LOW: the living surface tables still describe `UNREPRESENTABLE_WARNING` as the warning reported for the runs a load held a line back from. After this change, `heldBackRuns` still includes depth-held runs, while the number warning names only number-held runs. The numbers paragraph and the changelogs state the corrected contract.
- F-2, LOW: the living depth section still says only that a query warns `read.beyond_reader_limit`, without naming which runs. The changelog and `core-digest.md` do.

Checks that passed in this round: the maintained mixed fixture; exact and depth suites; native held-back warning tests; identity match to the Linux CI artifact; CI jobs on this head as reported success.

Unexamined: full local `bun test`, `bun run check`, and the cargo workspace; native CLI query process; packed tarball load; escaped number-warning run spellings, which issue 466 did not require.

Fresh blind pass: performed in a fresh context. Checker: fresh agent.
