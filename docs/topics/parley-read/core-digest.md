# The core's reader: the digest, the budget and the decline

The Rust core answers a read with a digest: one `parley-vous.lens` record naming the head of the window in rank order, bounded by the read's budget, with what that bound cost. A read that cannot answer within its budget declines instead, and is still a recorded run. This page is the reference for slice 7a of flyingrobots/parley-vous#223. The rules are spec §9 (informative), §6 and §3.4, as flyingrobots/parley#46, #50, #71, #77, #83, #90 and #100 decided them. The question and the ranking are [`core-query.md`](core-query.md); the fold the digest applies is [`core-fold.md`](core-fold.md).

## The digest: `digest_for`

`read::digest_for(&DigestSpec, ranked, outcomes, held_back)` is pure. `DigestSpec` holds the accepted query, the recorded query it answers by `(run, seq)`, the session the read's lines carry, the `LineEnvelope` (`run`, `seq`, `t`) its line will take, and `unread`: whether the load could not read a source (`Load::defects` is not empty). It returns `Digested`: the `Lens`, the records it names, `excluded`, `folded`, the line's `bytes` and whether it `fits`.

1. Unless the query states `fold: false`, the runs of one invocation with one result are folded first (`fold_runs`, under the query's view, with the ranking's `outcomes`; a run in `held_back` never folds).
2. The digest names the prefix of what the fold leaves, in the ranking's order: at most `budget.records`, and, when `budget.bytes` is stated, the largest prefix whose line is at most that many bytes, its newline included. The search is a binary search over the prefix length.
3. `loss.excluded` is every record of the window it does not name, the fold's included; `loss.folded` is the fold's share, written at 0 too; `loss.bound` is `none` exactly when `excluded` is 0 and `unread` is false, and `count-only` otherwise. A source the load could not read (a receipt, a history segment, a receipt location, or the state base) has no readable `t`, so nothing shows its records fall outside the window, and `none` would claim the window was answered whole (flyingrobots/parley-vous#532). `excluded` still counts only the records the reader saw.
4. `fits` is false only when a stated `bytes` cannot hold a digest naming no records. A line the writer would refuse (an envelope `seq` or `t` out of range) is refused in measuring too: `lens_line` holds its text to the writer's final check. `read::sufficient_bytes(&DigestSpec, total, folded)` names the smallest `bytes` that holds one: the least fixed point of the empty digest's size with that size stated as its own bound. It is exact: under it the digest fits and names nothing, and one byte less does not fit.

`read::lens_line(&Lens)` is the line the writer writes for a lens, byte for byte, its newline included: the record (`write::Record::from_message`) rendered by the writer's own renderer at the lens's `t`, `seq` and `run`. A read declares no secret, so the writer's scrub changes nothing, and the size the bound is measured on is the size written.

| Part | What it carries |
| --- | --- |
| Entry (`read::lens_entry`) | `run`, `seq`; `event` as the loader read it, a tool's own token verbatim; `t` when the record has a usable one; `code` on the protocol's own `error` or `warning` (`LoadedRecord::is_protocol`) when it is the `parley-vous-code` format. Each is absent rather than filled in |
| Section (`read::run_section`) | One per run the entries name, in the order they first name it, read off the window's records for the run: the first protocol `receipt.head` by `seq` gives `tool`, `v`, `argv` (strings only), `resolved` (an object only) and `inv`, or the first protocol `receipt.inputs` that carries an `inv` gives it; the window's `outcome`; for an `undetermined` run, `reason` `end_status_unusable` when the window holds a protocol `end` for it, else `no_end_in_window`; `head: "not_in_window"` when it holds no head; `folded: {others, records, stands_for}` on a representative |
| Section bound (`RUN_SECTION_BYTES`, 512) | Measured on the section's text without `stands_for`: the writer's rendering, or the JSON tokens where the writer cannot render it. Whole optional fields are dropped in the order `resolved`, `argv`, `inv`, `v`, `tool` and named in `dropped`, which is about size alone; a string or object is never cut. Mandatory fields (`run`, `outcome`, `reason`, `head`, `folded`) are never dropped: when they alone exceed 512 bytes (for example a 600-byte `run` id with `head: "not_in_window"` serialises to 633 bytes), the section stays whole above 512 bytes, and `folded.stands_for` stays outside the 512-byte measure. The overall lens line still obeys or refuses `budget.bytes` separately against the full serialised line. A section the writer cannot write once bounded (nested past the writer's depth three levels down, or holding a number the loader keeps exactly but the writer cannot write, such as `0.1000000000000000055`) is refused: `run_section` returns the writer's refusal, and `digest_for` returns it when the prefix it selects names the run (a candidate holding it is measured by its JSON text), so a run past the bound or a digest too small for any record does not fail for it |

_Table 1. What a lens says of each record and each run._

## The read: `query_receipts`

`read::query_receipts` (slice 6) now answers with the digest. Its outcome is `QueryOutcome::Answered`, `Declined` or `Refused`.

1. Once the query is accepted, the read takes one monotonic reading (`Clock::monotonic`), which `budget.ms` runs from. A refused read touches no port, the clock included.
2. As before: the run starts, the `query` record and the step that says it was recorded are written, and the receipts are loaded.
3. **Check after the load.**
4. When the load held lines back as beyond this reader's limits (`line.beyond_reader_limit`: nesting, a surrogate escape with no partner, or the key `serde_json` reserves), a `warning`, code `read.beyond_reader_limit` (`read::BEYOND_LIMIT_WARNING`), names those limits, says how many lines, and names the runs they hold back: every bundle with such a line and every run such a line names (flyingrobots/parley-vous#198). A run is its name and whether it is kept as an escaped spelling (`Defect::run_is_escaped`), so an escaped run and a run whose id is that spelling's text are two: `runs` names the first 20 of the one kind by id, `runs_escaped` (present only when there are any) the first 20 of the other, and `runs_total` counts both. When the load could not read a source (`Load::defects` is not empty), a `warning`, code `read.source_unreadable` (`read::SOURCE_UNREADABLE_WARNING`), says the answer may be missing evidence and that the lens says `count-only`. Its `detail` gives `sources` (how many), `codes` (their defect codes, sorted), `runs` (the first 20 run ids their files are named for) and `runs_total` (flyingrobots/parley-vous#532). The status is unchanged.
5. The window is ranked and the ranking step is written. **Check after the ranking.**
6. The run's waiting lines are written (`write::Run::settle`, crate-internal), so the writer's next `seq` is the digest's; the wall clock is read once; the digest is built at that envelope, every run whose bundle is not foldable held back from the fold.
7. **Check before the digest is written**: the deadline, and whether the digest `fits`.
8. The `lens` goes to stdout and the receipt, written through a clock whose wall reading is held at the one the line was measured with; then a step says what it named and what it excluded (`named`, `excluded`, `folded`, `loss_bound`, `digest_bytes`, `records_bound`, and `bytes_bound` when stated); then `end`, with status 0, or 4 when a sink failed (§5.4).

`QueryAnswer` gains `digest` (the `Lens` as written), `digest_line` (the line's exact text, without its newline) and `digest_bytes` (the length of the line rendered for stdout, its newline included: the line the bound was measured on, not a count of bytes delivered, which a failed sink makes smaller), and `AnswerCounts` gains `answered`, `excluded` and `folded`. `QueryAnswer::ranking` stops where the digest does: `ranked` holds only the records the digest names, with their places in the whole window's order, while `outcomes` and `counts` stay the window's, so a run whose `end` the bound cut is still `succeeded`.

### The deadline and the decline

The deadline is inclusive: elapsed time equal to `ms` is within it. Elapsed time is reported in whole milliseconds rounded up, at least 1. With no `ms` nothing passes. A read past the deadline at a check, or whose digest does not fit at the last, declines (`QueryOutcome::Declined`, `QueryDeclined`): a `receipt.step` and one `parley-vous.error`, code `query.over_budget`, then `end` with status 2 (4 when a sink failed). No `lens` is written.

| `BudgetDecline` | `detail` | Value |
| --- | --- | --- |
| `bound` | `bound` | `ms` when the deadline passed, else `bytes` |
| `phase` | `phase` | `load`, `rank` or `digest` |
| `given` | `given` | the budget as recorded |
| `measured` | `measured` | `ms`: the elapsed time; `bytes`: the smallest digest's size under the stated budget, when the stated `bytes` cannot hold it |
| `sufficient` | `sufficient` | `ms` when the failed check was the last (only writing was left); `bytes` as below, exact |
| `at_least` | `at_least` | `ms` when phases were still to run |
| `problem`, `remedy` | | every bound that could not be met, joined by "; and " |

`measured.bytes` is the length of the empty digest's line as rendered under the budget the read stated (`Digested::bytes` of the digest that did not fit). `sufficient.bytes` is the smallest bound that holds that line when the line states the bound itself, which can need more digits than the `bytes` that could not (or be equal to `measured.bytes` when the digits do not change: a 400-byte line under `bytes: 399` needs 400); it is measured with `sufficient.ms` stated in the line, so a retry with both meets both even when `ms` gains digits. It is present whenever the stated `bytes` cannot hold an empty digest, and also on a decline for the deadline alone when a `bytes` is stated and the `ms` named would put the empty digest over it; the remedy then names that `bytes` too.

_Table 2. A decline._ The error's `measured` and `limit` are those of `bound`; it is `retryable`.

## Where the core is not the TypeScript reader

| Case | TypeScript reader | Core | Why |
| --- | --- | --- | --- |
| The `seq` and `t` the byte bound is measured at | `seq` ten times the expected one, a digit of headroom, and `t` from a clock reading of its own | Exactly the line's: waiting lines written first, one wall reading held for the line | The measured line is the written line (RD-20c), so `sufficient.bytes` is exact against what is written, not one byte generous |
| The step that says what the digest named | Before the `lens` | After it, before `end` | The `lens` takes the next `seq` with no line in between; on stdout the `lens` is still the last line before `end` |
| A member's place in the line | The payload's own order | The writer's: the envelope, the body sorted by name, `_schema` | The core's writer renders every line so. The size is the same either way |
| `code` on an entry; a section's head, inputs and `end` | By event token | The protocol's own record only (`is_protocol`) | One predicate decides evidence everywhere in the core (core-query.md, Table 4, row 1) |
| The runs the digest never folds | `heldBack`: runs a line was held back from | Every run whose bundle is not foldable (`Bundle::foldable`: a line quarantined, torn, held back or unreadable, or a sidecar that cannot be used) and every run with no bundle | The read applies `fold_bundles`' rule: a run with a line missing from its sequence is not shown to be the same as another |
| The sources that rule out `loss.bound` `none`, and are warned of as `read.source_unreadable` | `load.defects`: `receipt.unreadable`, `history.unreadable` | `Load::defects`: those two, `receipt.location_unreadable` and `receipt.state_base_unavailable` | Each is a place records may be that the load did not read (#532). The TypeScript loader reports no location defects |
| The warnings for lines a read could not hold | `read.beyond_reader_limit` naming the defects' runs, and `read.number_unrepresentable` | `read.beyond_reader_limit` naming the runs of the lines beyond the reader limit (#198, #466) | The core holds every number exactly, so it has no `number_unrepresentable`. The JavaScript profile still warns `read.number_unrepresentable`, naming only the runs of those lines (#466) |
| `measured.bytes` of a decline | The smallest sufficient size, as `sufficient.bytes` | The length of the empty digest's line under the budget the read stated | `measured` is what was measured; the smallest bound that holds the line states its own size, which can need more digits than a `bytes` that could not, so `sufficient` can be larger (Codex round 3 of #367) |
| When `budget.ms` starts | Before the question is planned | Once it is accepted | A refused read touches no port, the clock included |
| A section the writer cannot write (a number the loader keeps exactly but the writer cannot write, such as `0.1000000000000000055`, or a value nested past the writer's depth in the line) | No such case: its writer writes what its loader holds, and nests without a limit | Nothing is dropped for it. When the prefix the bound selects names the run, the digest is refused and the read fails with `QueryError::Write` (wrapped in `QueryError::Unfinished`); a run past the bound, or a digest too small for any record, does not fail for it | `dropped` is about size alone, and the core does not write a line it cannot write |
| `digest_for` | Cannot fail | Returns the writer's refusal when the line cannot be written | The line is rendered by the writer's rules |

_Table 3. Differences from the TypeScript reader._

The test plan's numbers come from the TypeScript reader's fixtures. The core's tests use the core's writer (`writer_run`, four records a run: head, step, result or error, `end`), so where a row counts records the core's figures differ and are recorded below.

## Rows

| Row | Test |
| --- | --- |
| RD-20a to RD-20d | `read_digest.rs`, `rd_20a_…` to `rd_20d_…`. RD-20c compares the stream's `lens` line with `lens_line` of the answer's digest, byte for byte |
| RD-21a to RD-21e | `read_digest.rs`, `rd_21a_…` to `rd_21e_…` |
| RD-22a, RD-22b | `read_digest.rs`, `rd_22a_…`, `rd_22b_…`. RD-22b over 3, 30 and 300 runs of three records under `{records: 20, bytes: 2048}`: 9, 90 and 900 records in the window, lines of 1483, 1856 and 1857 bytes naming 9, 12 and 12 records with 0, 78 and 888 excluded (the TypeScript reader's 1526, 1916 and 1917 differ by the identities each writes). Every line is within the bound and is the line the receipt holds |
| RD-22c | `read_digest.rs`, `rd_22c_…`: three core-writer runs, 12 records; two named, ten excluded, four of them the first run's, folded into the third |
| RD-50a to RD-50e | `read_digest.rs`, `rd_50a_…` to `rd_50e_…`. RD-50a names 8 of 12 |
| RD-70a to RD-70d | `read_budget.rs`, `rd_70a_…` to `rd_70d_…`, on a scripted monotonic clock (`Scripted`): the call, then the three checks |
| RD-71a, RD-71b | `read_budget.rs`, `rd_71a_…`, `rd_71b_…` |
| RD-72a to RD-72c | `read_budget.rs`, `rd_72a_…` to `rd_72c_…` |
| RD-73a, RD-73b | `read_budget.rs`, `rd_73a_…`, `rd_73b_…`. RD-73b runs on the process's clocks (`RealClock`) |
| RD-80a to RD-80g | `read_sections.rs`, `rd_80a_…` to `rd_80g_…`. RD-80e's heads carry no `resolved`, so `argv` is the first field dropped, as the row states; RD-80g checks, at every bound where one more record first fits and the bound's digits did not change, that the line is exactly the bound |
| RD-80h | `read_sections.rs`, `rd_80h_…`: 10,000 sections over 30,000 records, each its own run's. Sections are read off one index over the window. The wall-clock bound is not asserted, as for RD-19c and RD-90g: a release build ran the whole test, building the records included, in 0.16 to 0.19 s on the development host |
| RD-90e (the loss and the refusals), RD-90f, RD-90j | `read_digest_fold.rs`, `rd_90e_…`, `rd_90f_…`, `rd_90j_…`: deferred by slice 7b (core-fold.md, Table 4). RD-90j's window is five runs alone, a group of three and a group of ten |
| RD-100a, RD-100c to RD-100f | `read_digest_fold.rs`, `rd_100a_…`, `rd_100c_…` to `rd_100f_…`. RD-100d declares a secret to the core's writer, which redacts it in the head's `resolved` |
| RD-100b | `read_sections.rs`, `rd_80b_…`, which compares every section's `resolved` with its loaded head's |
| RD-110d and RD-110h (the lens), RD-110g, RD-110j | `read_digest_fold.rs`, `rd_110d_…`, `rd_110g_…`, `rd_110h_…`, `rd_110j_…`. RD-110g's fold of forty names 39 others; RD-110j's 40 folded runs of four records make `loss.folded` 160 |
| RD-40a, RD-19b (the digest's share) | `read_rank.rs`: RD-40a's digest names 20 results and excludes 80; RD-19b names 8 of 12 with 4 folded |
| The held-back warning (#198) | `read_budget.rs`, `a_read_warns_of_lines_beyond_its_limit_…`, `the_held_back_warning_keeps_an_escaped_run_apart_…`, `the_held_back_warning_names_the_limits_…` |
| Codex round 3 of #367 | `read_budget.rs`, `a_bytes_decline_measures_the_line_its_stated_budget_renders` and the `measured.bytes` of `a_decline_over_both_bounds_…`, `rd_72a_…`, `rd_72b_…`; `bridge_api.rs`, `a_read_records_its_query_and_ends_its_run` (the bridge's `answer` is the lens) and `a_read_over_its_byte_budget_declines_through_the_bridge` |
| Codex round 2 of #367 | `read_sections.rs`, `an_unwritable_section_refuses_only_a_digest_that_names_its_run`; `read_budget.rs`, `a_decline_over_both_bounds_names_a_pair_…` (`measured.bytes`) and `a_deadline_decline_names_the_bytes_its_recommended_ms_needs` |
| Codex round 1 of #367 | `read_budget.rs`, `a_decline_over_both_bounds_names_a_pair_a_retry_meets_…`; `read_sections.rs`, `a_resolved_the_writer_cannot_write_is_refused_…`; `read_digest.rs`, `a_digest_measured_at_an_envelope_the_writer_refuses_…` and `rd_20c_the_line_is_written_at_the_wall_reading_…` (a ticking wall clock crossing a digit between the measure and the write, under an exact cap; it fails without the held wall reading) |
| Long run ID section bound (#512) | `read_sections.rs`, `a_long_run_id_exceeds_the_section_bound_whole_and_the_lens_budget_still_applies` (600-byte `run` id keeps 633 bytes with `head: "not_in_window"`, drops optional fields in order `resolved`, `argv`, `inv`, `v`, `tool` when present, and obeys or refuses `budget.bytes` on the full lens line) |

_Table 4. Evidence, row by row._

## What is not in this slice

The drill-down is `open_records` ([`core-drilldown.md`](core-drilldown.md)); it applies the same deadline and decline. The Rust crate's `Adapter::query` calls `query_receipts` directly, and the bridge's `read` reaches it; no package over the WebAssembly module calls it yet.
