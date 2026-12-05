# The core's reader: folding runs

The Rust core folds the runs of a window that are one invocation with one result: `fold_runs` names each group once, by its most recent run, which says how many other runs it stands for, how many of their records the fold left out, and which runs they are. This page is the reference for slice 7b of flyingrobots/parley-vous#223. The rules are spec §2.3 (a divergence is not a repeat) and §9, and flyingrobots/parley#79, #90, #100, #133 and #146.

`fold_bundles(bundles, ranked, outcomes, view)` folds the runs whose bundles are foldable and calls `fold_runs(ranked, outcomes, view, held_back)`, which is pure. `ranked` is the window's records in rank order, `outcomes` is the ranking's verdict per run (without it nothing folds), `view` is the view the answer is for, and `held_back` names runs that never fold, beside the runs the loader marked (`LoadedRecord::run_held_back`). It returns `Folding`: the ranked records without the folded-away runs' records, in the ranking's order; each representative's `RunFold { others, records, stands_for }`; and how many records the fold left out.

## What two runs must share to fold

| Part | Compared as |
| --- | --- |
| `inv` | The first protocol `receipt.head`'s, as text; when there is no such head, or its `inv` is missing, empty or not a string, the first protocol `receipt.inputs` with a non-empty string `inv` supplies it; with neither, the run does not fold |
| The outcome and, for an undetermined run, its reason | `failed`, `undetermined`, `succeeded`; `no_end_in_window` (no `end` in the window) or `end_status_unusable` |
| The `end` statuses | In `seq` order, each by its exact value |
| The codes of every `error`, `warning` and `startup.failed` | In `seq` order |
| The head's `resolved` | Whole, by exact value and member, so one `inv` with two interpretations never states one run's for another (RD-100g) |
| Every result record | A tool's own record, each `page`, each protocol `sidecar` by the record it restores, and by its `bytes` and `sha256` alone when that record is not in the window (see "A result stored in a sidecar"; a tool's own `t.sidecar` is compared whole), an event token the protocol does not define under a `parley-vous.*` id, and a read's own `lens`, in `seq` order, without the envelope's `t`, `seq` and `run`; a read's own `lens` also without `session` and `query` |
| Every decision record, under a view that holds it | `receipt.step` under `how-it-decided` and `everything`; `cache.hit` under those and `what-ran` |

_Table 1. What the fold compares._ Which of these a record is read for is decided by its role, below. A number is compared by its exact value (`1`, `1.0` and `1e0` are one number; `9007199254740993` and `…992` are two), an object by its members whatever their order, and a string as text. The text of the key is built from `number::value_key`, so no number is rounded or thrown on (RD-123).

A tool's own event named `sidecar` (`t.sidecar`) is an ordinary record. One predicate, `identity::is_protocol_record` (for the event `sidecar`: with a string `_schema.id`, it is the protocol's only when the id is exactly `parley-vous.sidecar`, and any other string, even `parley-vous.sidecar.v2` or one with no version, makes it an ordinary record; with an absent or non-string `_schema.id` it is taken for the protocol's and goes through the ordinary resolution, so a reference whose path, size, digest, run and `seq` checks pass is marked intact and its stored record is folded in), decides it everywhere in the reader: the loader resolves only a protocol sidecar (slice 3's code, fixed here because the fold depends on it) so a tool's has no file to find and no defect; a protocol sidecar may store a tool's own `t.sidecar` record (§5), which is accepted by what it is and not by the name of its event, while a stored protocol sidecar is refused; the fold compares a protocol sidecar by its `bytes` and `sha256` and a tool's whole; and the replay ruling reads the same predicate.

Evidence that supplies something comes only from a protocol record (`identity::is_protocol_record`: the event's name and a `_schema.id` of exactly `parley-vous.<event>`, or none): the `inv` from the first protocol `receipt.head` or a protocol `receipt.inputs`, the `end` statuses and the proof of no redaction from a protocol `end` or head. A tool's own `receipt.head` or `end` supplies none of them, and a record that only resembles the lens (`parley-vous.future-result`) keeps its `session` and `query`. A claim of redaction blocks by event token on every head and every end of the window, so a second head carrying `redacted` blocks the fold.

## A result stored in a sidecar

A record over 65,536 bytes **may** be stored in a file beside the receipt, with a protocol `sidecar` event in the receipt holding the file's `bytes` and `sha256` (spec §5); a writer that keeps every record inline has none. The stored line carries the record's own `run`, `t` and `seq`, so two runs whose results are equal have sidecar files that differ in those and therefore in `sha256` (and possibly in `bytes`). **Decision (#162): the result is the record's body without the envelope** (spec §1.3), wherever the record is kept. A record the loader restored from a file whose length and digest were the declared ones carries the `seq` of the `sidecar` event that restored it (`LoadedRecord::restored_by`). A record that is in the window that way is compared as the result it is, and the event that restored it contributes nothing to the key, since where a record is kept is not what the run did. So two runs with an equal stored result fold, and so does a run that stores it with a run that keeps its twin in the receipt. A stored record that differs only in a nested value is a different result.

Every other `sidecar` event is compared by its `bytes` and `sha256`. That covers two different cases, which are not the same:

- **The restored record is not in the window** (the window was cut, or the record is outside the ranked records): the sidecar was verified, and the bundle stays eligible for the fold (`fold_bundles`). `fold_runs` has only the event to go on and compares it by its declared `bytes` and `sha256`, exactly as it does for an unusable one, so **equal declarations can fold**: two runs whose events declare the same length and digest are taken to have stored the same bytes. (The digest covers the record's own run, `t` and `seq`, so in practice two runs' declarations are not equal, and such runs stand apart.)
- **The file cannot be used** (missing, edited, unreadable, not the record the event names): the loader restores nothing and records a defect, so a line is missing from the run's sequence and the bundle is not foldable (`fold_bundles`). `fold_runs` without bundles compares the event by its declared `bytes` and `sha256` too.

So `fold_runs` compares **the records the window holds and every sidecar declaration that no restored record accounts for**, all in `seq` order, and nothing more: a declaration contributes its `bytes` and `sha256` at its own place among the results in the key, so the same declaration before a result and after it are two keys, and two runs fold only when the same results and declarations come in the same order. It does not track which result came from a file, nor whether the file of a remaining event is usable. Two runs that contribute the same results and the same remaining declarations fold: for example, run A restores a record from a verified sidecar and also has an event whose file is missing, and run B keeps that record inline with a missing-file event of the same declared `bytes` and `sha256`; to `fold_runs` each is the record followed by that declaration. A caller that wants a run with a sidecar that cannot be used kept apart from every other run uses `fold_bundles`, which refuses to fold a bundle that is not foldable (pinned by `fold_runs_compares_records_and_remaining_declarations_…`).

An event is skipped only by its own restoration: if two events name one `source` and only one resolved, the other is compared by its own `bytes` and `sha256`.

## Each record has exactly one role

The fold classifies a run's records once (`fold.rs`, `Role`), and every comparison reads only the records of its own role, so no record is in two comparisons and none is in one it does not belong to. A record is in a protocol role only when it is the protocol's own record of that event (`identity::is_protocol_record`).

| Role | Which records | Compared as (the row of Table 1) |
| --- | --- | --- |
| Head | the protocol's `receipt.head` | `inv`; the head's `resolved` |
| Inputs | the protocol's `receipt.inputs` | `inv`, when the head does not supply it |
| End | the protocol's `end` | The `end` statuses; the outcome and its reason; the proof of no redaction |
| Code | the protocol's `error`, `warning`, `startup.failed` | The codes |
| Decision | the protocol's `receipt.step`, `cache.hit` | Every decision record, only under a view that holds the event |
| Result | a tool's own record; a `page`, a `sidecar` and a `lens`; a known event under any `_schema.id` other than the one the repository ships for it (`parley-vous.<event>`, or the table's row: the bootstrap line, `run`, ships as `parley-vous.run.bootstrap`), even another `parley-vous.*` id; a record with no event token; one whose token the protocol does not define | Every result record, by that row's rules (every result first drops the envelope's `t`, `seq` and `run`; then a protocol `lens` is compared without `session` and `query`, a protocol `sidecar` by `bytes` and `sha256`, and any other record by all its remaining fields) |
| Outside | the protocol's own `run` (the bootstrap line, under `parley-vous.run.bootstrap`), `command`, `schema`, `redaction`, `query` | None (a claim of redaction is read by token, apart from the comparisons) |

_Table 2. The roles._ A protocol record of a role whose comparison does not apply is still that role: a `receipt.step` under a view that does not hold it contributes to nothing, and is not a result.

## What never folds

A run with no `inv` (a discovery run); a redacted run (a head that carries `redacted`, an `end` that says `redacted: true`, or a `redaction` event); a run the window cannot show to be unredacted, because it holds neither its head nor an `end` saying `redacted: false` (§1.2a); a run whose bundle is not foldable (`Bundle::foldable`: a line quarantined, torn, held back or unreadable, or a sidecar that cannot be used, so a line is missing from its sequence) and a run `fold_bundles` was given no bundle for (it is not known to be foldable); a run named in `held_back` or marked `LoadedRecord::run_held_back`; and every run when no outcomes are stated. A read that states `fold: false` folds nothing: the query records `fold` (slice 6, `AcceptedQuery::fold`) and the digest decides from it (slice 7a, `digest_for`).

## The representative and the order

The representative is the run whose latest dated record in the window is latest, ties to the greater run id, a run with no dated record last. `stands_for` lists the other runs in that order. A fold names runs, not records: a folded run's result can sit at another `seq`.

## The window decides (RD-112)

Only the records handed in are compared. A run partly inside the window is compared by that part: two runs of one `inv` whose records in the window agree fold even when their receipts differ outside it, and a wider window shows them apart. A redaction that is outside the window does not make a run redacted to a window that does not hold it.

## What a window holds of a run (#165)

`coverage(run, window)` says whether the window holds the whole run, its head and its `end`, by which of the run's records the window holds (their `seq`), never by their order in time. A run whose clock steps back (a `seq` with an earlier `t` than the one before it) can be partly outside a window cut by time; a window holding a run's first and last record and not the middle is not the whole run, and a reader that looked at the edges alone would have called it whole.

## Where the core is not the TypeScript reader

| Case | TypeScript reader | Core | Why |
| --- | --- | --- | --- |
| The order of several `end` statuses of a run | The order the records were ranked in | `seq` order | The key is the run's, not the ranking's |
| `1.0` against `1` in a result | One key, by JavaScript's number | One key, by exact value | The same, and no rounding for a larger integer |
| A run too deep to compare | `RangeError` caught, the run stands alone | Not applicable: the core's records are at most 127 levels deep | core-lines.md |

_Table 3. Differences from the TypeScript reader._

## What is not in this slice

The digest (its sections, `loss`, the byte budget and its search, `RUN_SECTION_BYTES`, `dropped`, `fold: false` on the query and the lens, the schemas' refusals) and the ranking that states each run's outcome belong to the digest and to the query (slices 6 and 7a); the fold takes the outcomes as an argument, as the TypeScript reader's does.

## Rows

| Row | Test (`crates/parley-vous-core/tests/read_fold.rs`) |
| --- | --- |
| RD-90a | `rd_90a_…`: five identical runs, the most recent named, 4 others, 16 records, the ids most recent first |
| RD-90b | `rd_90b_…`: a different outcome, status or error code never folds; the same code does |
| RD-90c, RD-90d | `rd_90c_…` (no `inv`; two undetermined runs, one with no end and one with an unusable status, do not fold, and two of one reason do), `rd_90d_…` (a redacted head, a redacted end, a `redaction`, and runs with neither head nor end) |
| RD-90e | `rd_90e_…`: the records the fold left out. The budget's loss and the schema's refusals: `read_digest_fold.rs`, `rd_90e_…` |
| RD-90f | `read_digest_fold.rs`, `rd_90f_…` (slice 7a, [`core-digest.md`](core-digest.md)) |
| RD-90g | `rd_90g_…`: a thousand identical runs of four records fold into one with 999 ids and 3996 records. The grouping is one pass with an ordered map; the 500 ms bound is a wall clock and is not asserted |
| RD-90h | Real processes of the writer's `count` example: the writer's rows, once a run is started in the core |
| RD-90i, RD-90j, RD-90k | `rd_90i_…` (sections plus `others` is the window's 50) and `rd_90k_…`; RD-90j, a representative cut by the budget, is `read_digest_fold.rs`, `rd_90j_…` |
| RD-100a to RD-100f | The digest's section (slice 7a): `read_digest_fold.rs`, `rd_100a_…` and `rd_100c_…` to `rd_100f_…`, and `read_sections.rs`, `rd_80b_…` for RD-100b. `resolved` as a comparison part is RD-100g |
| RD-100g | `rd_100g_…` |
| RD-110a, RD-110b | `rd_110a_…`, `rd_110b_…` (key order, nested values, one result against two, pages, sidecars, the same number written twice) |
| RD-110c | `rd_110c_…`: steps and cache hits under each of the five views |
| RD-110d, RD-110e, RD-110h | `fold: false`, `query.fold_invalid` and the shipped schemas: the query's, and the digest's in `read_digest_fold.rs`, `rd_110d_…` and `rd_110h_…` |
| RD-110f, RD-110i | `rd_110f_and_i_…`: the ids, most recent first, ties to the greater id, an undated run last. The drill-down opening them is slice 8 |
| RD-110g, RD-110j | The ids against the section's and the budget's bounds: `read_digest_fold.rs`, `rd_110g_…`, `rd_110j_…` (slice 7a) |
| RD-110k | `rd_110k_…`: the second run's result and end sit at other `seq`s (asserted) and the runs fold |
| RD-110l | `rd_110l_…`: `session` on a tool's own record is content; on a read's own `lens` it and `query` are identity; a tool's own record named `lens` is compared whole |
| RD-112a to RD-112d | `rd_112a_…` to `rd_112d_…`: the window decides, the closing edge, the opening edge, a redaction past the edge. The section's `head: "not_in_window"` and `no_end_in_window` are the section's: `coverage` is what they are decided from |
| RD-123 (the fold's comparison) | `rd_123b_…`; the byte bounds are the digest's |
| #165 | `flyingrobots_parley_vous_165_…`: coverage by membership, not by time |

_Table 4. Evidence, row by row._
