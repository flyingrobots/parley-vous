# The Observer Geometry conformance corpus

The cases of RFC 0001's section 8, OG-01 to OG-64 ([RFC](../../docs/rfc/0001-observer-geometry-compatibility-and-evidence-semantics.md#8-conformance-cases-and-release-evidence), under [ADR 0010](../../docs/adr/0010-observer-geometry-compatibility.md)). Task T2 of the [task plan](../../docs/rfc/0001-task-plan.md) (flyingrobots/parley-vous#558) laid out this directory, its index and its runner, and wrote one fixture, OG-06's unreadable receipt. Every other fixture is written by the task that owns its case, as that task's first commit. T17 (flyingrobots/parley-vous#593) holds the corpus whole; T14 (flyingrobots/parley-vous#594) and flyingrobots/parley-vous#226 run it against the installed packages.

A fixture here is a hand-written file. It is never generated from the SDL, and never produced by the implementation it tests.

## Layout

| Path | What it holds |
| --- | --- |
| `index.jsonl` | The index: one row for each case, OG-01 to OG-64, in order |
| `OG-NN/` | One directory for each case. `.keep` holds the directory in git until its owner writes a fixture |
| `OG-NN/<fixture>/fixture.json` | One fixture: what to build, what to run and the expected result, written by hand. The files it names sit beside it |
| A portion's `path` | Where a task other than the case's owner writes the fixtures of its named portion, inside the owner's directory (the index gives each path) |
| `OG-06/unreadable-receipt/` | The one fixture T2 wrote, with `record.md`, the record of its run in both readers, and `observed-e540b321.jsonl`, the runner's raw lines of that run |

## The index

The index is data the runner reads. Each line is one JSON object, so a task changes only its own cases' lines. It holds no state: a case's state is computed by the runner from the fixtures it finds and what it observes, and a row that carries a `state` is refused.

| Member | Meaning |
| --- | --- |
| `case` | `OG-01` to `OG-64` |
| `set` | `gate`: the case gates the freeze (a row of the task plan's Table 3 without the **(c)** mark). `capability`: it waits for a capability or policy the first release does not ship. OG-54 is in no row of Table 3, since it gates adopting a generated encoder after the release (A5), not the freeze, so it is outside the gate set too |
| `rows` | The rows of Table 3 that list the case (`F1` to `F16`); empty for OG-54 |
| `owner` | The one task that owns the case's directory and its row, by Table 2c, or for a case Table 2c does not name, by the one task whose evidence line names it. A capability case, and OG-54, has the owner `unassigned (deferred)` (ruled 2026-12-09). A gate case always has a task |
| `issue` | The owning task's issue; absent for a deferred owner |
| `deferral` | For a deferred owner only: `reason`, why the case waits, and `activation`, when it must be written, both from Table 2c |
| `path` | `conformance/og/OG-NN`, the case's directory |
| `observers` | Where a second task takes part without owning (T12 in OG-01, OG-02, OG-18 and OG-55): its `task`, `issue`, and what it `observes` in that directory |
| `portions` | Named parts a task other than the owner writes, and the deferred halves: each with `name`, `owner`, `issue`, `set`, `path`, and `deferral` when deferred. A portion has its own state |
| `note` | Anything else the row needs to say: for OG-06, which fixtures T2 wrote and which are T8a1's |

Seeded from the task plan's Table 3, whose rows name the tasks that take part in a case and not its owner, and from Table 2c, which names the owner of each case that no task's evidence line settles alone. Where the plan names a second or third task for part of a case, the index lists it as a portion: the reader's portion of OG-33 (T8c3), the Table 3d pairs (T8c2: rows 1 to 4, 6 and 7 in the reduced OG-38's directory, row 5 in OG-60's), the reader's half of OG-50 (T12), the history-segment half of OG-56 (T11e), the failed writes (T11c) and the inventory of shipped wording (T16) of OG-64, T8b1's host-context fixtures in OG-51, T18's Table 1d observation in OG-59, and OG-43's first-release portion, shown in OG-23. The deferred halves of OG-15, OG-20, OG-38 and OG-48 are portions owned by `unassigned (deferred)`.

**OG-43's first-release portion lives in `OG-23/`.** Its path is another case's directory, which T8b2 also owns. A fixture for it goes under `OG-23/` and must name `"case": "OG-43"` and `"portion": "first-release portion"`; the runner then counts it for OG-43's portion and not for OG-23. A fixture under `OG-23/` that names `"case": "OG-23"` counts for OG-23.

Only T2 and T17 change the index's form and the runner (task plan, Table 2a). An owning task adds fixtures under its own directory; a task that owns a portion writes under that portion's path and does not change the row.

## A fixture

| Member | Meaning |
| --- | --- |
| `case` | The case the fixture belongs to; the fixture lies under that case's `path` |
| `portion` | The portion it belongs to, when it is one; it then lies under the portion's `path`. A fixture under a portion's path that names no portion is refused |
| `name` | The fixture's name; its directory's name |
| `kind` | Which adapter runs it. Known: `read.lens`, a read whose lens is compared with the expected members |
| `artifacts` | The implementations it is run in. Known: `ts-reader`, `rust-reader`. T17's applicability matrix adds the others |
| `about`, `author` | What it tests, and who wrote it from what, by hand |
| `store`, `read` | For `read.lens`: the receipts to place under `.parley-vous/receipts` (each `readable` or `refuses_open`, made unreadable by its file mode) and the read to ask (`view`, `window`, `budget`). Each fixture receipt needs a regular source file, an unlinked path under the fixture directory and a distinct basename |
| `expected.lens` | The expected result, member by member: `member` (a dotted path into the lens line), `equals`, `order: "any"` for a list compared as a multiset, and `because`, the rule of the contracts that gives the value |

## The runner

`bun run conformance` runs `scripts/conformance.ts`. It reads the index, finds every `fixture.json` under this directory, gives each fixture to each artifact it names, and prints JSON Lines on stdout, each stamped `parley-vous.tooling.conformance` 1.0.0 (`scripts/conformance.schema.json`). It is the repository's tooling, not a conforming implementation. `--human` prints the cases as a table. `bun test` runs it in `scripts/conformance.test.ts`.

| Line | One for |
| --- | --- |
| `index.problem` | Each problem with the index or with discovering, placing or validating a fixture |
| `observed` | Each fixture and artifact that ran: the lens line it wrote and the codes of the warnings on the read's own run, with the store's temporary path written `<store>` |
| `member` | Each expected member: `match`, `differ` or `absent`, with the expected and the observed value |
| `fixture` | Each fixture and artifact: `passing`, `failing`, or `unavailable` with the reason it could not run |
| `result` | Each case, and each portion, and each artifact: `absent` (no fixture), `passing`, `failing`, `unavailable`, or `not_applicable` (its fixtures do not name the artifact) |
| `case` | Each case and each portion: its set, owner, issue, path and state |
| `summary` | The run: its phase, the counts, and whether it passed |

A case's state, and a portion's, is `absent` when it has no fixture, `passing` when every fixture passed in every artifact it names, and `failing` otherwise, a reader that could not run included. A fixture that names no artifact, an unknown artifact or kind, or no expected result is an `index.problem`, which fails the run in either phase, and it keeps its case or portion `failing`: a fixture that gives no verdict never leaves another fixture's verdict to speak for the case. A malformed index line is an `index.problem` too, with its line number. The runner checks the corpus path and its default index for links before opening the index. Fixture discovery reports symbolic links and unreadable directories as problems and continues where it can.

The TypeScript reader runs in process. The Rust reader runs as the built `parley-vous` command, named by `PARLEY_VOUS_CLI` (`cargo build -p parley-vous --bin parley-vous`); without it, its results are `unavailable`. A fixture whose store needs a file the operating system refuses to open is `unavailable` where file modes are not enforced (a privileged user). A reader is `unavailable` only when it cannot be started. One that starts and does not answer cleanly makes the fixture `failing`, and nothing it printed is scored: for the Rust command, a status other than 0 or death by a signal (a read the fixture expects to answer exits 0; [core-cli.md](../../docs/topics/parley-read/core-cli.md), Table 3); for the TypeScript reader, a refused or declined read. Each read's store and state directories are temporary and are removed after it.

**Phases.** The `development` phase, the only one before T17, fails only on an `index.problem`: an absent or failing fixture does not fail it, so `bun test` and CI are not held by the cases no task has written yet. From T17 on, the `integration` phase (`--phase integration`) also fails on an absent or failing fixture of a gate case or a gate portion. An absent fixture of a deferred capability case, or of a deferred half, never fails it, at T17 or after.

## The rule every owning task follows

T17 checks it for every gate case and gate portion.

1. **First commit.** The task's first commit adds its fixtures, before any change to the implementation they test.
2. **By hand.** Each fixture carries its expected observable result, written by hand from the contracts, with the rule that gives each value. It is never copied from a reader's output, and a fixture is never produced by the implementation it tests.
3. **Two runs.** Each fixture is run against a named `origin/main` commit as well as at the fixture's own commit, and the task records both runs in the fixture's directory or its pull request.
4. **Fails first, or says why not.** It fails on that `origin/main` commit, or it carries a note that it already passes there, with the run that shows it.
5. **Borrowed behavior is named.** A fixture that passes on the task's branch only because a prerequisite task implemented the behavior says so, and names that task.

OG-06's unreadable-receipt fixture is the exception the owner ruled for item 4 (2026-12-09, row 2 of Table T1-1 in `docs/rfc/0001-t1-live-issue-reconciliation.md`): flyingrobots/parley-vous#534 had already changed the behavior, so the fixture's result on `origin/main` was recorded as observed, member by member, with no result required in advance. Its record is `OG-06/unreadable-receipt/record.md`.
