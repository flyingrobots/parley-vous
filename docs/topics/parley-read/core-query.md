# The core's reader: query and ranking

The Rust core plans a read, records it as a run of its own through the core's writer, and answers it with the window's records ranked by its view. This page is the reference for slice 6 of flyingrobots/parley-vous#223. The rules are spec §9 (informative), §2.1, §1.2a and §6.1, as flyingrobots/parley#46, #49 and #61 decided them.

## The question: `plan_query`

`read::plan_query(&QueryRequest)` accepts a request or refuses it, naming every refusal at once. It has no port: it reads, writes and records nothing. A `QueryRequest` holds every field as optional, and the numeric bounds as JSON values, so that a missing, fractional or mistyped one is refused rather than rejected by a type.

| Code (`RefusalCode::as_str`) | When |
| --- | --- |
| `query.asker_unnamed` | No `asker.tool`, or an empty one: §2.1 forbids inventing an identity |
| `query.view_missing` | No `view`: there is no privileged view to fall back on |
| `query.view_unknown` | A token outside the five (`View::ALL`); the remedy names all five |
| `query.window_missing` | No window, or one bound only |
| `query.window_invalid` | An unsupported or non-string `window.axis` (only `"writer_t"` is supported), or a bound that is not an integer from 0 to 2^53-1, by its exact value (`1.0` is 1) |
| `query.window_inverted` | `to` below `from` |
| `query.budget_invalid` | A stated budget with no `records`, or a bound that is not an integer from 1 to 2^53-1 |
| `query.asker_invalid` | An `asker.cwd` that is not an absolute path (the `parley-vous-absolute-path` format), an empty `asker.task`, or an empty `asker.on_behalf_of` |
| `query.note_empty` | An empty `note` |
| `query.fold_invalid` | A `fold` that is not a boolean |

_Table 1. The refusals._ Each carries §6's fields: `code`, `problem`, `remedy`, and `section`. The one default is `budget.records` of 20 (`DEFAULT_RECORDS`), and `AcceptedQuery::budget_defaulted` says when it applied.

## The read: `query_receipts`

`read::query_receipts(fs, env, clock, randomness, streams, &request, &opts)` refuses a request without touching a port, or makes the read:

1. `asker.cwd`, when the request states none, is the environment's working directory (§9's inference). The working directory is read once: placement, the load and the head all use that reading, so a host whose directory moves mid-read still puts the receipt where the query says the read was made. `asker.task` is never inferred: no environment variable supplies it (flyingrobots/parley#61).
2. The read is a run of the program `QueryOptions::reader` names, command `read`. By default that is the core itself, `tool` and `v` from its own manifest (`ReaderIdentity::core`); a package that embeds the core names itself. Its `resolved`, and the `inv` derived from it (§2.2), hold the question: the view, the window, the budget, the asker's tool and task, and `fold` when stated. The directory is left out, since it moves with the process. Its head's `effects.reads` names both receipt directories with everything beneath them (`<dir>/**`, so the sidecars under each run's directory are covered) and every history segment named, each resolved as the loader resolves it; `writes` is empty; and `effects.bookkeeping` (§4.3) declares the evidence it writes: `create` and `append` in the receipt directory placement chose (its sidecars are under it), and `create` of `.parley-vous/.gitignore` (§5.2) exactly when placement made it (`write::Place::ignore_created`). Placement makes the ignore file before it tries the repository's receipt, so a read whose receipt fell back to the state directory can have made it too, and declares it; one that found the file there declares no create. The head is built once placement is known, so it names the directory in use and what placement did. Under `QueryOptions::retention`'s default, `ReaderRetention::KeepLast(100)`, it also declares `delete` in the receipt directory: once its answer is written, the read keeps the newest 100 receipts of its reader's own reads and deletes the oldest of the rest, never a tool's receipt, and never while another read is in flight ([core-retention.md](core-retention.md)). Under `ReaderRetention::KeepAll` it declares no deletion and deletes nothing.
3. The run's lines: the bootstrap line (stdout), the head, the `parley-vous.query@1.0.0` record (stdout and the receipt, carrying `QueryOptions::session` when one is supplied, §2.1), a `receipt.step` saying the read was recorded (with `budget_defaulted`), a `receipt.step` saying how the window ranked (the counts and the tiers), and `end` with status 0.
4. The load reads the working directory's two receipt locations and the named history segments (`QueryOptions::history`), the read's own receipt included.
5. The read's own records are left out (`AnswerCounts::own`): a read does not answer itself, and the next read finds its query. A record of another run with no usable `t` is in no window (`AnswerCounts::undated`). The window is inclusive at both ends and echoed as stated.
6. The answer (`QueryAnswer`) carries the run, the receipt, the query's `(run, seq)`, the accepted query, the ranking of every record in the window, the counts and the whole load.
7. `QueryAnswer::recorded` says whether the receipt confirmed the append of the query record, by the writer's own outcome for the receipt's copy (`write::Emitted::receipt`): appended whole, inline or as the `sidecar` reference to its stored copy (§5). It is never decided by re-reading, so a load with sidecar restoration off, or a receipt the load cannot read, does not make a stored query look unrecorded. A receipt that does not confirm it is a failed sink (§5.4): the run goes on, reports `sink.receipt_failed`, and ends with status 4, and the answer is still given, since the load is complete, with `recorded: false`. `false` means the append was not confirmed, not that the record is absent: an append that fails after its bytes landed (a close or flush error) can leave a record a later read restores. Neither value promises what a later read finds. This is the TypeScript reader's outcome (an answer with status 4) with the failure named.

A read that cannot be located after its run started reports `read.receipts_unlocatable` as its `error` and ends with status 2 (`QueryError::Load`). A line the writer refuses ends the run with status 4 where the writer allows it, and leaves it without an `end` otherwise, which says truthfully that it did not finish (`QueryError::Write`). A head that cannot be built or written takes the run back with `write::Run::abort` and returns `QueryError::Abandoned` with the refusal and every part of the bundle that remains or may remain (empty only when cleanup established that nothing does: a listed path may or may not still exist, an unlisted one is known gone), so a caller learns of a receipt that could not be shown removed. The bootstrap line was attempted on stdout before the head; stdout may hold nothing if that write failed. A run that cannot end (a clock that reads no time a line can hold refuses `end` too) is let go with `write::Run::release`: its receipt stays as written and the directory held open since placement is released, so a long-lived host leaks no handle.

## The order: `rank_records`

`read::rank_records(view, records)` is pure and returns every record it was given, reordered. The key, compared left to right:

| Part | Order |
| --- | --- |
| Tier | `failure`, then `surface`, then `other` |
| Outcome, under a view that implies a change | `failed`, then `undetermined`, then `succeeded` |
| `t` | Ascending, a record with no usable `t` last |
| `run` | By its bytes |
| `seq` | Ascending |

_Table 2. The rank key._ Each record carries its tier, its run's outcome and the reasons (`Ranked::why`), in the order the key was compared.

A record is in the `failure` tier when the view implies a change (`View::implies_change`: `what-changed` alone), it is on the failure surface (`on_failure_surface`: an `error`, a `startup.failed`, a `warning`, or an `end` whose status is a number other than zero), and its run failed. So a `warning` of a run the records do not establish as failed is placed by the view's own surface rule (§6.1, RD-40). Otherwise it is in `surface` when it is on the view's surface (`on_view_surface`) and in `other` when it is not.

| View | Its surface |
| --- | --- |
| `everything` | Every record |
| `what-ran` | The bootstrap line, `receipt.head`, `cache.hit`, `end`, `startup.failed` |
| `what-failed` | The failure surface |
| `how-it-decided` | `receipt.step`, `cache.hit` |
| `what-changed` | A tool's own record (`tool_owned`), a `sidecar`, `receipt.inputs`, and a `receipt.head` or `command` whose `effects.writes` is not empty |

_Table 3. The surfaces._ A run's outcome (`run_outcomes`) is what the ranked records establish: `failed` on an `error`, a `startup.failed` or an `end` whose status is not zero; `succeeded` on an `end` of exactly zero with nothing against it; otherwise `undetermined`. So a run with no `end` in the window is undetermined only when the window holds no failure evidence for it: a protocol `error` or `startup.failed` makes it failed without an `end` (§1.2a: no `end` is not success, and an error is not to be ignored). A status is decided by its exact value (`number::value_key`), so `0.0` is zero and an integer past 2^53-1 is not.

## At scale

The core reader was measured on synthetic histories much larger than the fifty-receipt default retention (flyingrobots/parley-vous#140). Each phase reads the whole history first: there is no index, so a read and a drill-down by a known id cost a full load.

**There is no default time budget.** A read that states no `budget.ms` has no deadline (test `rd_73a_a_read_that_states_no_ms_has_no_deadline`), so no history size exceeds a default; a caller that needs a bound states `budget.ms`, and the reader declines when the deadline passes (`core-digest.md`). The table shows how long each phase took here, as one observation to start from, not a bound.

Captured 2026-12-05 at commit `ffa42063` (which contains `crates/parley-vous-core/tests/read_scale.rs`) on a Mac17,3 (Apple M5, 10 CPUs, 16 GiB), macOS 26.6, rustc 1.100.1, with:

```sh
cargo test --release -p parley-vous-core --test read_scale -- --ignored --nocapture
```

| Shape | Records | Load ms | Query ms | Drill-down ms (20 ids) | Allocated MiB (each phase) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Receipts of five records | 1,000 | 39 | 43 | 41 | 4 |
| Receipts of five records | 10,000 | 344 | 366 | 387 | 40 |
| Receipts of five records | 100,000 | 6,354 | 3,894 | 6,165 | 405 |
| One receipt | 10,000 | 70 | 95 | 96 | 39 |
| One receipt | 100,000 | 728 | 873 | 761 | 383 |
| One record per receipt | 10,000 | 670 | 634 | 647 | 61 to 62 |
| One record per receipt | 100,000 | 8,872 | 8,743 | 10,546 | 601 |

_Table 3. The core reader on synthetic histories, release build, in the in-memory filesystem (no disk I/O)._

How to read it:

- **The times are observations, not bounds.** Other builds ran on the machine at the same time (one-minute load average 39 before the run and 23 after it), and a later run, loaded or not, can be faster or slower. Choose `budget.ms` with a margin and expect a decline when it is passed.
- **The memory is what each phase allocated above what was live when it started**, counted by the test's allocator and rounded down to whole MiB. It excludes the history already held in the in-memory filesystem, so it is not the process's total. It grows with the history, about 4 KiB per record for receipts of five, since the whole history is loaded.
- **Each history holds exactly the records shown** (the harness asserts the loaded count), written as protocol lines by the query tests' builders (head, step, a warning, a result or an error, end), not through the writer. Each drill-down opens twenty ids that exist, all opened (asserted).
- **A load's allocations are linear in the number of receipts.** Counted, not timed: the allocator calls a load makes per receipt stay the same from 1,000 to 10,000 receipts (about 3,385 for a receipt of five records, about 1,370 for a receipt of one), in `read_scale`'s `a_loads_allocations_per_receipt_do_not_grow_with_the_number_of_receipts`, which runs in every `cargo test` and fails if the ratio reaches 1.25. The counter does not see work that allocates nothing: the load groups records by run in `BTreeMap`s (`src/read/load.rs`), whose comparisons grow as n log n by design, and a reading of `load_receipts` finds no step that rescans the receipts per receipt. So the 11 to 18 times growth the table shows for many receipts from 10,000 to 100,000 records has no counted cause beyond that n log n; the loaded machine and the memory hierarchy are the likely rest, not established (flyingrobots/parley-vous#409).
- `read_scale`'s `measures_one_thousand_records` runs the smallest size in every `cargo test`, as a smoke test; its times are not asserted.

What the numbers justify is filed as its own work: whether a drill-down by a known `(run, seq)` reads only the receipts it names instead of the whole history (flyingrobots/parley-vous#410, a decision; it took 6 to 10 seconds at 100,000 records across many receipts; since flyingrobots/parley-vous#432 it does, and `core-drilldown.md`, Table 6, measures it beside the full load, so this table's drill-down column is the full load's), and whether loading many receipts grows faster than linear (flyingrobots/parley-vous#409: no counted cause beyond the n log n grouping, as above).

## Where the core is not the TypeScript reader

| Case | TypeScript reader | Core | Why |
| --- | --- | --- | --- |
| A tool's own record named `end`, `error`, `warning`, `receipt.step` (under `t.end` and the like) | Taken by its event token: an `end` makes its run succeeded or failed and is on `what-ran`'s surface, an `error` makes its run failed | Evidence of nothing: it is the tool's result, on `what-changed`'s surface and on no protocol surface | The core takes a record for evidence only by its exact schema id, everywhere in the reader (flyingrobots/parley-vous#295, `identity::is_protocol_record`) |
| Two runs at one `t` | `run` by `localeCompare` | `run` by its bytes | A total order that no locale moves; run ids are ASCII, so the two agree on every id a writer makes |
| A window bound or budget past 2^53-1 | Accepted, then a `query` line that fails its own schema | `query.window_invalid`, `query.budget_invalid` | A value `parley-vous.query` could not carry is refused, not written |
| An `asker.cwd` | Absolute when it starts with `/` and has two characters | The `parley-vous-absolute-path` format too | The recorded query validates against its schema |
| The working directory | `QueryOptions.cwd`, else the process's | The environment's, the directory the writer places the read's receipt in | The read's own receipt must be where the next read looks |
| The identity a read records | `parley-vous` at the npm package's version | `parley-vous-core` at the crate's version, unless the caller names itself | Each from its own manifest (RD-15g); the thin package will name itself |
| The ranking step's `tiers` | The ranking's counts in camel case (`failedRuns`) | Snake case (`failed_runs`) | The step's `detail` is the writer's prose and no schema names it |
| A receipt that refused the query record | An answer with status 4 | The same, with `recorded: false` | `query` would otherwise name a record the next read cannot find |
| `effects.bookkeeping` on the read's head | None on the head; every command line declares `bookkeepingFor` (both locations, the ignore file, and `delete`) | On the head: `create` and `append` in the directory in use, `delete` there unless the read keeps all its receipts, and the ignore file's `create` when placement made it, whatever location the receipt took | The head says what this run writes and may delete |
| Retention of the read's own receipts | `NO_RETENTION`: no read deletes anything | `ReaderRetention::KeepLast(100)` by default: the newest 100 receipts of this reader's reads are kept ([core-retention.md](core-retention.md)) | Observing the history no longer grows it without bound (flyingrobots/parley-vous#435) |
| `effects.reads` on the read's head | The two receipt directories | Those and every history segment named | The head declares everything the read reads |

_Table 4. Differences from the TypeScript reader._ The digest's, the budget's and the warning's are in [`core-digest.md`](core-digest.md), Table 3.

## What is not in this slice

The digest (`parley-vous.lens`), the budget's cut and its loss, `budget.bytes` and `budget.ms`, the decline (`query.over_budget`), and the fold the digest applies are slice 7a (flyingrobots/parley-vous#290), whose reference is [`core-digest.md`](core-digest.md): since it, a read answers with the digest, and `QueryAnswer::ranking` holds only the records the digest names. The drill-down is `open_records` ([`core-drilldown.md`](core-drilldown.md)). The Rust crate's `Adapter::query` calls `query_receipts` directly, and the bridge's `read` reaches it; no package over the WebAssembly module calls it yet.

## Rows

| Row | Test |
| --- | --- |
| RD-14a to RD-14h | `read_query.rs`, `rd_14a_…` to `rd_14h_…`. RD-14g: `plan_query` has no port, so it can neither read nor write |
| RD-15a to RD-15h | `read_query.rs`, `rd_15a_…` to `rd_15h_…`. RD-15g reads `crates/parley-vous-core/Cargo.toml` for the name and version |
| RD-16a to RD-16f | `read_query.rs`, `rd_16a_…` to `rd_16f_…` |
| RD-23k (the query half) | `read_query.rs`, `rd_23k_…`: the answer holds the receipt's bodies, the opening line is marked projected, and the answer's load carries the projection note |
| RD-17a to RD-17h | `read_rank.rs`, `rd_17a_…` to `rd_17h_…`. RD-17f ranks the loaded records reversed, so the run and seq parts of the key alone restore the order: dropping either fails it |
| RD-18a to RD-18e | `read_rank.rs`, `rd_18a_…` to `rd_18e_…` |
| RD-40a to RD-40d | `read_rank.rs`, `rd_40a_…` to `rd_40d_…`. RD-40a: the digest of 20 names 20 results and no warning, and `loss.excluded` is 80 (slice 7a) |
| RD-19a | `read_rank.rs`, `rd_19a_…` |
| RD-19b | `read_rank.rs`, `rd_19b_…`, on receipts the core's writer wrote: two runs that succeed and one that fails with `count.unreadable` and status 2. The fold's share of it (RD-90) is the digest's |
| RD-19c | `read_rank.rs`, `rd_19c_…`: 6000 records, every one returned once in rank order. The order is one sort after one pass for the outcomes; the wall-clock bound is not asserted (as RD-90g) |
| The head's bookkeeping; no handle held after a failed read | `read_query_run.rs` (review threads and Codex round 5 on #357): the repository and state placements, an ignore file made before a fall back to state, one already there, and a clock that fails after each of 0 to 39 readings |
| `QueryError::Abandoned`; the working directory read once | `read_query_run.rs` (CodeRabbit review of #357): a head refused by the clock, with and without a receipt that cannot be removed; an environment whose directory moves after the first reading |
| `recorded`, the session on the query, the segments in `effects.reads` | `read_query_record.rs` (Codex rounds 1 and 2 of #357): a failed query append gives `false` and status 4; a query stored beside the receipt, read with restoration off, gives `true` and status 0 |
| Table 4, rows 1 and 2 | `read_rank.rs`, `a_tools_own_end_or_error_is_…` and `runs_stamped_the_same_millisecond_…` |

_Table 5. Evidence, row by row._
