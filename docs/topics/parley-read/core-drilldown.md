# The core's reader: the drill-down

The Rust core opens records in full by `(run, seq)`, the identity a `parley-vous.lens` names them by, and records the drill-down as a read of its own. This page is the reference for slice 8 of flyingrobots/parley-vous#223 (flyingrobots/parley-vous#292). The rules are spec §9 (informative), §5, §1.3 and §2.3, as flyingrobots/parley#51 and #78 decided them.

## The question: `plan_open`

`read::plan_open(&OpenRequest)` accepts a drill-down or refuses it, naming every refusal at once. Like `plan_query`, it has no port. An `OpenRequest` holds the asker, the view, the window, the note, the ids (`records`, each a `RecordRequest` of an optional `run` and an optional `seq` as a JSON value) and an optional `budget` of `bytes` and `ms`.

The request is planned as a read whose `budget.records` is the number of ids asked, so every refusal `core-query.md` lists in its Table 1 applies, except `query.fold_invalid`: a drill-down states no `fold`. Two refusals are the drill-down's own.

| Code (`OpenRefusalCode::as_str`) | When |
| --- | --- |
| `open.records_missing` | No `records`, or an empty list |
| `open.records_invalid` | An id with no `run`, an empty one, no `seq`, or a `seq` that is not an integer from 0 to 2^53-1 by its exact value (`1.0` is 1) |

_Table 1. The drill-down's own refusals._ Each carries §6's fields. A malformed `budget.bytes` or `budget.ms` (0, -1, 1.5, a string) is the read's `query.budget_invalid`. The read's refusals come first, in their order, then the drill-down's.

## The drill-down: `open_records`

`read::open_records(fs, env, clock, randomness, streams, &request, &opts)` takes the same `QueryOptions` as `query_receipts`. It refuses a request without touching a port, or makes the drill-down:

1. `asker.cwd`, when the request states none, is the environment's working directory, read once, as for a read.
2. The drill-down is a run of the program `QueryOptions::reader` names, under the command `open`. Its `resolved`, and the `inv` derived from it (§2.2), hold the question: `command`, the ids as `records`, the view, the window, `budget` with `bytes` and `ms` only when stated (the record bound is the ids), and the asker's tool and task. The head's effects and bookkeeping are a read's (`core-query.md`, step 2).
3. Its lines are the bootstrap line (stdout), the head, the `parley-vous.query@1.0.0` record with `records` naming the ids in the order asked (stdout and the receipt), a `receipt.step` saying the drill-down was recorded (its `detail` holds the view, the window, the budget and `asked`), a `receipt.step` stating the outcome counts, the steps of its retention of its reader's own receipts when there is a decision to record ([core-retention.md](core-retention.md)), and `end` with status 0. The view and the window are recorded and select nothing.
4. The load is of the runs the ids name, by `read::load_runs` ("Resolving the runs named", below): their receipts in both receipt locations and every segment of `QueryOptions::history`, with `QueryOptions::sidecars` and `QueryOptions::validate`, or the whole history when a run's receipt does not locate it or another receipt holds its id. So a run present only in a named history segment opens when the segment is named and is `run_not_found` when it is not.
5. `read::open_in_order` resolves each id against the load in the order asked, applying `budget.bytes` as it goes, and an id asked twice is answered twice. A record is copied out of the load only when its outcome is returned, so an id past the bound costs no copy however large its record or however often it is asked for. `read::open_one` resolves a single id with no bound.
6. `budget.ms` is a read's deadline (`core-digest.md`): the monotonic clock is read when the request is accepted (after it is validated, so a refused request touches no port and validation is outside the bound), after the load and after the ids are opened, and the bound is inclusive. Past it at either check, the drill-down declines as a read does: a `receipt.step` and a `parley-vous.error` with code `query.over_budget`, status 2, and `OpenOutcome::Declined` with the `BudgetDecline` (`phase` `load` or `open`), the load and no outcome. After the opening only the answer was left, so the time spent is `sufficient`; after the load it is `at_least`. Opening some ids and not others by the clock would make an id's outcome depend on how busy the machine was.
7. The answer (`OpenAnswer`) carries the run, the receipt, the query's `(run, seq)`, the accepted drill-down (`accepted.query().budget()` is the budget applied and recorded), one `Opened` per id, the counts (`OpenCounts`), the load the ids were resolved against and how its runs were found (`resolution`), the status and `recorded`, which means what `QueryAnswer::recorded` means. `OpenDeclined` carries the load and the resolution too.

A failure once the run has started is a read's: the same `QueryError`, the run ended with status 4 when a line was refused and the writer allows it, and the directory let go of when the run cannot end.

## One outcome per id

| Outcome (`OpenOutcomeKind::as_str`) | When | What it carries |
| --- | --- | --- |
| `opened` | The bundle holds the record | `record`, in full; `sidecar`, a sidecar that restored the record and whose payload it is (`matches_record`) when there is one, and none when another copy stood or added to it, or the event itself when the id is an intact `sidecar` event; `held`, the record that sidecar stores, when the id is an intact `sidecar` event and the bundle's record at its source is exactly that record (`SidecarResolution::matches_record`); `bundle`. When it is not, `held` is absent and `problem` and `remedy` say why (this sidecar disagreed on a member it stores with a copy that stood, `SidecarResolution::disagrees`, and the remedy points to the `copies.disagree` defect; or another copy carries members the sidecar does not store) and where the verified bytes are |
| `sidecar_unavailable` | The id is a `sidecar` event, or the record one stores, and the sidecar is not `intact`: missing, mismatched, unreadable, unparseable, the wrong record, escaping the bundle, or `unchecked` because resolution was off; or the `sidecar` event is only in a projected history copy (§8), so the loader resolved no file for it, opened by its own `seq`, or by the source it names. A projected pointer stands in for its source only when the bundle has no record at all at that `seq`; when there is one, the source is answered from that record and any sidecar in the receipt that names it, never from the projected pointer. Either way its resolution is `unchecked`, built from what the event declares (`source` and `bytes` read as the loader reads them, so one past 2^53-1 is absent), with nothing resolved or read, and the remedy says to open it from the run's receipt | `record` is the `sidecar` event and nothing more, so no contents are claimed; `sidecar`, the loader's `SidecarResolution` with the declared and actual digests; `bundle`; `problem`, `remedy` |
| `run_not_found` | No bundle of that run, and no held-back line names it; or the id names the drill-down's own run | `problem`, `remedy`; no `bundle`. When a reader-retention step in the load records deleting the run's receipt, the problem says it expired and names the read that expired it; when such steps record deleting reads up to a later run, it says the run may have expired ([core-retention.md](core-retention.md), Table 3) |
| `seq_not_found` | The run has no record at that `seq`, including one whose only line there this reader held back (`line.beyond_reader_limit`) | `bundle` (for a run known only by a held-back line, a ruling whose reuse is unavailable, from `Load::reuse_of`); `problem` naming the held-back line's file and line when there is one; `remedy` |
| `over_budget` | The outcome was `opened` and its cost does not fit in what remains of `budget.bytes` | `bytes`, the cost; `bundle`; `problem`, `remedy`; no `record`, `held` or `sidecar` |

_Table 2. The outcomes._ An id that is a `sidecar` event has that event's own outcome, whatever other events name its source. A record restored from a sidecar opens with the sidecar that restored it (`LoadedRecord::restored_by`), even when another event naming the same source is missing. A record no sidecar restored is `sidecar_unavailable` when a sidecar that was to hold it is not intact, even when the bundle holds a copy of it from elsewhere. A sidecar's bytes are checked by the loader (`core-bundles.md`); the drill-down reads nothing a second time. `bundle` is the bundle's `Ruling` (`core-replay.md`), so a record whose bundle is unavailable for reuse still opens and says why.

## The byte bound

`budget.bytes` is spent in the order asked. An outcome's cost (`Opened::cost`) is, for `opened`, `read::record_bytes` of its `record` plus that of its `held` record, and 0 for every other outcome. `record_bytes` is the length in UTF-8 bytes of the record's JSON as the core renders it, compact. A number is rendered from its value, not copied from the line, so `1E2` costs as `1e+2`, one byte more than it was written; a digest's size is its rendered line too. So a record restored from a sidecar is sized by its contents, and opening the `sidecar` event costs the event and the record it holds: the pointer is no way past the bound. An id fits when what has been spent plus its cost is at most the bound (the bound is inclusive). An id that does not fit is `over_budget` and spends nothing, so a later id that fits still opens. A record is whole or absent: no outcome carries part of one.

## Where the core is not the TypeScript reader

| Case | TypeScript reader | Core | Why |
| --- | --- | --- | --- |
| A record's size against `budget.bytes` | The UTF-8 bytes of the JSON of its `LoadedRecord`, the loader's wrapper (`file`, `line`, `validation` and the rest) around the record | The UTF-8 bytes of the record's own JSON text | The wrapper is the TypeScript package's in-memory shape; the record's text is what every reader of the receipt agrees on |
| A `seq` past 2^53-1 | Accepted, then a `query` line that fails its own schema | `open.records_invalid` | A value `parley-vous.query` could not carry is refused, not written |
| An id naming the drill-down's own run | `run_not_found`: no receipt holds the run | `run_not_found`, with a problem saying it is the drill-down's own run | The run is there; a read does not answer with itself |
| A run known only by a line this reader held back | `run_not_found` | `seq_not_found`, naming the held-back line, with a ruling whose reuse is unavailable | `Load::lookup`'s answer: the line is found by its place (`core-replay.md`) |
| A number the reader cannot represent | `seq_not_found` naming `read.number_unrepresentable`, and a sidecar state `number_unrepresentable` | Neither | The core holds every number exactly |
| The first step's `detail` | The view, the window and `asked` | Those and the budget | As the core's read records its budget in its first step |
| The counts | On the answer in camel case (`overBudget`); `reuse_unavailable` only in the step | `OpenCounts` in snake case, with `reuse_unavailable` | The step and the answer state the same counts |

_Table 3. Differences from the TypeScript reader._

## Rows

| Row | Test |
| --- | --- |
| RD-30a, RD-30c, RD-30d | `read_open.rs`, `rd_30a_…`, `rd_30c_…`, `rd_30d_…` |
| RD-31a to RD-31e | `read_open.rs`, `rd_31a_…` to `rd_31e_…` |
| RD-32a, RD-32b | `read_open.rs`, `rd_32a_…`, `rd_32b_…` |
| RD-33a to RD-33c | `read_open.rs`, `rd_33a_…` to `rd_33c_…`. RD-33a also refuses a missing `run` or `seq`, a string `seq` and a `seq` of 2^53 |
| RD-60a to RD-60h | `read_open.rs`, `rd_60a_…` to `rd_60h_…`. RD-60g also checks `resolved.budget` on the head |
| Table 3, rows 4 and 5 | `read_open.rs`, `an_id_naming_the_drill_downs_own_run_…` and `a_seq_this_reader_held_back_…` |
| A large record is held a bounded number of times | `read_open_memory.rs`, by a counting allocator, the peak below 32 times the record: one 512 KiB record named 400 times under a 1-byte bound (copying per id would hold it 400 times), and one behind 100 `sidecar` events (keeping it per event would hold it 100 times) |
| The restorer named, numbers spelt otherwise, a copy that only adds, one sidecar that agrees beside one that disagrees | `read_open.rs`, `a_source_opens_with_the_sidecar_whose_payload_it_is_…`, `a_sidecar_whose_numbers_are_spelt_otherwise_…`, `a_copy_that_adds_a_field_…`, `a_sidecar_that_agrees_on_every_member_…`; the loader's half, `read_bundles.rs`, `a_sidecar_whose_record_a_later_sidecar_added_to_…` |
| A missing and an intact pointer for one source, in both orders | `read_open.rs`, `a_source_restored_by_an_intact_pointer_…` |
| An intact pointer whose source another copy overrode | `read_open.rs`, `an_intact_pointer_whose_source_another_copy_overrode_…`; the loader's half, `read_bundles.rs`, `an_intact_sidecar_says_whether_…` |
| The cost of an exponent at the exact boundary | `read_open.rs`, `a_records_cost_is_its_rendered_json_…` |
| A `sidecar` event only a projected history copy holds, opened by its own `seq` and by its source | `read_open.rs`, `a_sidecar_event_only_a_projected_history_copy_holds_…`, `a_record_the_receipt_holds_opens_though_…`, `a_record_only_a_projection_holds_opens_as_itself_…`, `a_projected_sidecar_events_declared_numbers_past_…`; the index of such events is built once per run per drill-down and looked up, not scanned: the `open.rs` unit test `a_drill_down_indexes_a_runs_unresolved_sidecar_events_once_…` counts both the builds and the comparisons of `seq`s through `open_in_order` |
| The direct path answers as the full load, and parses only what it names | `read_open_direct.rs`, every test (Table 5); the measurement `read_scale.rs`, `measures_the_direct_drill_down` (Table 6) |
| RD-30b, RD-34a, RD-74a | `read_open_digest.rs`, `rd_30b_…`, `rd_34a_…`, `rd_74a_…`. RD-34a runs three runs the core's writer wrote (one failing) in place of the TypeScript row's real processes, and reads the lens back from the read's receipt. RD-74a also declines at the `open` phase |

_Table 4. Evidence, row by row._ The Rust crate's `Adapter::open` calls `open_records` directly, and the bridge's `read` reaches it for a query that names `records`; no package over the WebAssembly module calls it yet.

## Resolving the runs named

A drill-down names its records by identity, so it does not parse the whole history to find them (flyingrobots/parley-vous#432, the owner's ruling on #410). `read::load_runs(fs, env, &LoadOptions, &runs)` loads the runs the ids name, the drill-down's own excluded, and says how it found them (`RunsLoad::resolution`). Nothing is kept between calls: there is no index.

1. **The name locates.** A writer names a receipt for its run (§5), so each receipt location is listed once and only the entries named exactly `<run>.jsonl` for a run named are inspected and read: both locations, so a receipt relocated to the state directory is found there, and a copy in each is read and folded as the full load folds them. The names are matched against the listing, never joined into a path, so a run id holding `/` names no file.
2. **The contents prove.** A run is located when a receipt named for it holds a record of it. A receipt named for it whose records are another run's, or one that cannot be read, locates nothing.
3. **A run not located is looked for everywhere.** When any run named is not located, the whole history is loaded as `load_receipts` loads it, and `Resolution::Scanned` names each such run, why (`UnlocatedWhy`: `NoReceipt`, `Unreadable`, `NotItsContents`, or `HeldElsewhere` by rule 6) and the receipts named for it. A renamed receipt, a missing one, a run only on the history stream and a run known only by a held-back line are each answered as before.
4. **Segments are scanned.** A history segment holds many runs and has no locator, so when every run is located each segment named is still read whole.
5. **The bundle is the full load's.** A located run's bundle is built by the same code (`load::assemble`) from every file read that holds a line of it: copies folded and disagreements kept, sidecars resolved beside the receipt that names them, records validated, replay ruled on, held-back lines attributed.
6. **A run another receipt names is looked for everywhere.** A receipt named for *another* run can hold a copy of a located run's lines, and the full load folds that copy in: its record gains a `copy`, a disagreement becomes `copies.disagree`, and a seq only the copy holds opens. So before it answers `Direct`, `load_runs` lists every receipt in both locations and searches each one not named for the run for the run's id, as bytes, with no bundle built. When a line holds the id (as a JSON string spells it, or a `\u` escape that could spell one of its characters), its top-level `run` member is checked with `lenient_top_level_string`. A line whose own unique top-level `run` is another run's is skipped; a line whose top-level `run` is the run's, or cannot be read as another run's (for example a repeated `run` member, invalid UTF-8, or a line torn before `run`), sends the whole history to the full load, and `Resolution::Scanned` names the run with `UnlocatedWhy::HeldElsewhere`. A receipt that cannot be read holds nothing the full load could read either.

The drill-down's own receipt is not searched. It names the ids before they are loaded, and its lines are its own run's, so `open_records` passes its own run to `load_runs`, and the search skips the receipt named for it. A finished drill-down's receipt is searched like any other, but its lines carry the first drill-down's own top-level `run`, not the runs it opened, so a second drill-down of the same runs in the same receipt location still resolves `Direct` and answers as the full load does (`a_second_drill_down_of_the_same_runs_resolves_directly`).

The full load stays the oracle: `read_open_direct.rs` answers the same ids from `load_receipts` and from `load_runs` over the same history. It asserts identical outcomes and identical bundles for every run named, and then checks the resolution, the files parsed into the load and the files whose bytes were read. Table 5 lists its cases. Where the resolution is `Direct`, the files read are those parsed, the sidecars, and every other receipt in both locations, searched for the ids.

| Case | Resolution | Parsed |
| --- | --- | --- |
| Twenty runs of forty, every seq from 0 to 6 | `Direct` | The twenty receipts only |
| A receipt relocated to the state directory | `Direct` | That copy and the other run's receipt |
| Two copies, repo and state, that disagree, one with a seq the other lacks | `Direct`, the `copies.disagree` defect kept | Both copies |
| `R.jsonl` holding S's lines, S with no receipt of its name | `Scanned`: R `NotItsContents`, S `NoReceipt` | Everything |
| A renamed receipt (`renamed.jsonl`) | `Scanned`: `NoReceipt` | Everything |
| A run no file holds | `Scanned`, `run_not_found` | Everything |
| A run id that would name another run's receipt if joined to the directory (`../receipts/<run>`) | `Scanned`, `run_not_found` | Everything |
| A run only in a history segment | `Scanned`: `NoReceipt` | Everything |
| A receipt beside a projection of it in a segment that holds another run too | `Direct`, the projection noted | The receipt and the segment |
| Held-back lines, one naming the run and one naming none | `Direct`, `seq_not_found` naming the line | The receipt |
| A run known only by a held-back line in another run's receipt | `Scanned`: `NoReceipt` | Everything |
| An intact sidecar, a missing one, one whose bytes changed, and another run's sidecar | `Direct` | The three receipts; the two sidecar files that exist are read, the other run's is not |
| A copy that cannot be read beside one that can | `Direct`, the `receipt.unreadable` defect in the bundle | Both attempted |
| Every copy unreadable | `Scanned`: `Unreadable`, naming both | Everything |
| `budget.bytes` of 4,000 over twenty runs | `Direct`, some ids `over_budget` | The twenty receipts |
| `open_records` itself, twenty ids | `Direct` on the answer, outcomes equal to the full load's | |
| A second `open_records` of the same three runs | `Direct`, answering as the full load | |
| Another run's line mentioning R in its body or nested object, and a `\u` escape in another run's body | `Direct` | R's receipt |
| A malformed line mentioning R without a unique top-level `run` | `Scanned`: R `HeldElsewhere` | Everything |
| R's receipt, and X's holding a copy of R's step 2 that disagrees | `Scanned`: R `HeldElsewhere`, the `copies.disagree` defect kept | Everything |
| X's receipt holding an R seq that R's own lacks | `Scanned`: R `HeldElsewhere`, the seq `opened` | Everything |
| R asked with and without X named, X holding a disagreeing step and an extra seq | `Scanned` both times, R's outcomes the same, reuse unavailable | Everything |
| X's copy spelling a character of R's id as a `\u` escape | `Scanned`: R `HeldElsewhere` | Everything |
| X's copy with R's id across the boundary of two 64 KiB reads | `Scanned`: R `HeldElsewhere` | Everything |
| X's receipt that never names R | `Direct` | R's receipt |

_Table 5. The differential test's cases. In each, the outcomes for the ids asked, and the bundle of every run named, are the full load's._

So a drill-down parses the receipts its ids name and the segments named, searches the bytes of every other receipt for the ids, and falls back to the whole history, saying so, whenever a name does not locate its run or another receipt holds its id.

## What resolving directly costs

Resolving directly turns a drill-down across many receipts from a parse of every receipt into a parse of the twenty it names, plus a byte search of the others for their ids (rule 6). The search still reads every receipt, so the files and bytes read are the full load's. What it saves is the parsing, the folding and the bundles. At 100,000 records in receipts of five it took about a third of the full load's time and about 1% of its memory. Where the run named is the whole history, it costs what the full load costs.

Captured 2026-12-07 on a Mac17,3 (Apple M5, 10 CPUs, 16 GiB), macOS 26.6, rustc 1.100.1, with the code of the commit that added rule 6 (flyingrobots/parley-vous#529). The one-minute load average was 5.4 before the run and 8.7 after it, so the times are noisier than the earlier capture's. The command:

```sh
cargo test --release -p parley-vous-core --test read_scale measures_the_direct_drill_down -- --ignored --nocapture
```

_Listing 1. The measurement's command. It prints Table 6's rows; `--ignored` because the larger sizes take seconds._

| Shape | Records | Full load ms | Full load peak KiB | Full load files / KiB read | Direct µs | Direct peak KiB | Direct files parsed | Direct files / KiB read | Drill-down µs | Drill-down peak KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Receipts of five records | 1,000 | 22 | 4,456 | 200 / 196 | 9,857 | 758 | 20 | 200 / 215 | 10,869 | 767 |
| Receipts of five records | 10,000 | 226 | 41,422 | 2,000 / 1,961 | 67,599 | 949 | 20 | 2,000 / 1,981 | 73,561 | 767 |
| Receipts of five records | 100,000 | 1,946 | 417,176 | 20,000 / 19,617 | 576,080 | 5,467 | 20 | 20,000 / 19,636 | 574,543 | 4,134 |
| One receipt | 10,000 | 44 | 40,510 | 1 / 1,346 | 41,786 | 40,510 | 1 | 1 / 1,346 | 42,935 | 40,539 |
| One receipt | 100,000 | 448 | 392,530 | 1 / 13,563 | 454,144 | 392,530 | 1 | 1 / 13,563 | 1,413,053 | 392,559 |
| One record per receipt | 10,000 | 1,580 | 64,468 | 10,000 / 2,128 | 250,184 | 2,691 | 20 | 10,000 / 2,133 | 342,015 | 2,040 |
| One record per receipt | 100,000 | 9,578 | 626,161 | 100,000 / 21,289 | 1,118,679 | 25,343 | 20 | 100,000 / 21,293 | 1,055,213 | 17,803 |

_Table 6. The full load beside the direct path for the twenty ids of each shape (twenty runs, or twenty seqs of one run), release build, in-memory filesystem; full load times in milliseconds, the others in microseconds. The direct path parses the twenty receipts named and reads the bytes of all of them._

How to read it:

- **The times are observations on a loaded machine**, one run each, not bounds. The one-receipt drill-down at 100,000 records took three times the direct load it contains, and the full load of 10,000 one-record receipts took 4.6 times as long as in the earlier capture: both are the machine's load, not the code. The files and bytes read are counts, by a filesystem that counts every `read` and `read_at` (`tests/read_direct_common`), and do not depend on the machine.
- **Across many receipts the direct path parses the twenty receipts named and searches the rest.** It reads every receipt's bytes, as the full load does. A few more KiB are read than the full load reads, because each named receipt is read twice: once to parse it, and once to search it for the other runs named. Its memory stays a small fraction of the full load's: the searched receipts are held one 64 KiB chunk at a time, and no bundle is built for them. Its time grows with the history, at roughly a half to a ninth of the full load's here.
- **One receipt of 100,000 records costs what the full load costs**, because the run named is the whole history: the direct path reads the same file, and there is no other receipt to search.
- **The drill-down column is `open_records` end to end**, the recorded read's own receipt included; each id opened (asserted), and the answer said `Direct` (asserted). Its own receipt is not searched (rule 6).
- **Memory** is what each phase allocated above what was live when it started, counted by the test's allocator, rounded down to whole KiB; it excludes the history held in the in-memory filesystem.
- `measures_one_thousand_records` runs the smallest row in every `cargo test`, asserting one receipt parsed per run named and every receipt's bytes read; its times are not asserted.

The direct path earns its place where a history is many receipts, which is how a writer leaves it: it parses only the receipts named. Since flyingrobots/parley-vous#529 it still reads every receipt's bytes because, without a persistent index (ruled out for now by flyingrobots/parley-vous#432), only reading those bytes can prove no other receipt holds a stray copy of a run's lines. Its time across many receipts therefore grows with the total bytes of all receipts, though far more slowly than a full load. Its answers equal the full load's, and no persistent index is kept.
