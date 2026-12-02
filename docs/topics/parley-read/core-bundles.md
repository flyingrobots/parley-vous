# The core's reader: bundles

The Rust core groups the lines of every receipt file it finds into bundles, one per run: it folds copies of one event into one record, prefers a receipt's body over a projection of it on the history stream, restores a record stored in a sidecar beside the receipt, and says which defects count against which run. This page is the reference for slice 3 of flyingrobots/parley-vous#223 (`crates/parley-vous-core/src/read/{bundle,load,number}.rs`), and the ledger of how it matches the TypeScript reader's rows. The rules are spec §1.3, §5, §5.4 and §8; locating is in [core-locate.md](core-locate.md) and lines in [core-lines.md](core-lines.md).

## What a bundle holds

`load_receipts` reads what `read_located` finds and returns a `Load`: the bundles ascending by run, every line that is not a record, and the defects that belong to no bundle (a file that could not be read, a location that could not be worked out). Table 1 lists what one bundle holds.

| Part | What it is |
| --- | --- |
| `records` | One record per `(run, seq)`, ascending by `seq`; the copies folded; for each, how many lines carried it, whether it came from a sidecar or a projection, the integers of any copy that broke a bound, and what the core knows of its pair |
| `sources` | Each file its records were read from, in the order read, with where it was found: a run in both locations names both |
| `sidecars` | Each `sidecar` event and what was found of its file |
| `projections` | One note per history copy that says it is a projection (§8) |
| `defects` | The quarantined and held-back lines that name this run, the unterminated fragment, copies that disagree, sidecars that cannot be used |
| `terminated` | A newline-terminated `end` was read (§5.4) |
| `fold_refusals`, `foldable()` | The lines of the run that are missing from its sequence (below); `foldable()` is false when there is one |

_Table 1. What a bundle holds. The replay ruling, a record's validation state and `status` are not here: they are slices 5 and 4._

A run has a bundle when at least one record of it was read. A line that names a run with no record anywhere is in `Load::quarantined` and is no bundle's.

## Folding copies

A line is a copy of the event at its `(run, seq)` (§1.3). The first copy is the record, a later copy adds the fields it alone carries, and a disagreement on a field both carry is a `copies.disagree` defect of the writer, never a second event; the first copy's value stands. Two values agree when they state one value: object members in any order, and numbers by mathematical value (`1`, `1.0` and `1e0` are one number; `9007199254740993` and `9007199254740992` are two), of any size, with no float in between. Receipts are folded in the order located, then the history segments in the order named.

## History copies

A history segment may hold a projection of a run (§8), which says so with a `parley-vous.history.transform` line for that run. The receipt copy is the record: copies from files that say nothing about a transform are folded first and alone, and a projected copy never adds a field to them. A projected body that differs is *superseded* (listed in the note, not a defect); a projected copy that differs on the envelope (`event`, `t`, `seq`, `run`, `_schema`) is a `copies.disagree` defect, because a projection never changes it; a `seq` only a projection carries is taken from it and marked projected. Two projections of one `(run, seq)` are folded in an order fixed by the transform's name, its digest and the file, never the order read, and a disagreement between them is `copies.projected_disagree`. A `seq` the receipt carries that a projection does not is *withheld* by that transform unless a `sidecar` event of the projection accounts for it.

## Sidecars

A `sidecar` event names a stored record by `source`, `path`, `bytes` and `sha256` (§5). The path is relative to the directory of the file that holds the event and must stay strictly inside it, so an absolute path, `..` out of the directory and `.` are `EscapesBundle` and the port is never asked for them. The file is read whole through the port; the digest is checked before the length, and the stored bytes must be one JSON object with no repeated member name and within the reader's limits (else `Unparseable`: the core never picks one of two values). An intact sidecar's record is folded in at `source` as a copy, marked from a sidecar, beside the `sidecar` event itself, which is a record of its own. With resolution off nothing is read and the state is `Unchecked`, with no defect. A sidecar the port cannot read is `Unreadable`, not `Missing`; the port's message is not in the defect's text.

## What counts against a run

A line that is not a record is attributed to the run its text names (the owner's ruling); a line that names none is attributed to the run of the file's name or the file's only run, and a held-back line that names none counts against every run of its file (#197).

**A run with a line missing is not folded** (owner's ruling of 2026-12-02). A line quarantined for its text (including a `seq` above 2^53-1, a repeated name, text that is not JSON), the unterminated fragment, and a line held back as beyond this reader's limit are each a line missing from the run's sequence, so nothing says the run is the same as another. The bundle records each in `fold_refusals`, and `foldable()` is false. A blank line is not one: it holds no event, so none is missing. The run's other records stay readable and are returned as they are, and the run is never held back whole on account of a quarantined line; `run_held_back` marks only a line beyond the reader's limit (§1.5). **The fold itself (slice 7b) must honour this**: it must not fold a bundle whose `foldable()` is false, into another or another into it. This slice records the reason and does not fold. A sidecar that cannot be used is a defect of the bundle but not a fold refusal here; the replay ruling (slice 5) rules it out.

## Where the core is not the TypeScript reader

Table 2 lists every difference, with whose it is.

| Case | TypeScript reader | Core | Whose |
| --- | --- | --- | --- |
| A line with a `seq` above 2^53-1 | Held back (`line.number_unrepresentable`): its run is never folded and replay is unavailable | Quarantined (§1.5) and a defect of its run, so a fold refuses the run (`fold_refusals`); the run is not held back whole and its records stay readable | The owner's ruling of 2026-12-02: the line is invalid for every reader, and a line is missing from the run's sequence |
| Copies of a number a double cannot hold | The line is held back | Compared by value, of any size | The core's design: it holds numbers as text |
| A sidecar holding a repeated member name | The last value is kept | `sidecar.unparseable` | The TypeScript reader's: §1.5, a reader never picks a value |
| A sidecar that is not an object | `sidecar.number_unrepresentable` when it also holds a number it cannot hold (#203) | `sidecar.unparseable` whatever it holds | The TypeScript reader's |
| A sidecar holding a number a double cannot hold | `sidecar.number_unrepresentable`, no record restored | Intact, the record restored with its digits | The core's design |
| A sidecar the port cannot read | `sidecar.unreadable` with the system's message | `sidecar.unreadable`, the message not in the text | Redaction (§5.3) |
| `status`, `redacted` and `replay` on a bundle | Present | Not in this slice | Slices 5 and 4 |

_Table 2. Where the core differs from the TypeScript reader's bundles._

## Test plan rows and the core's tests

Table 3 maps each row of this rule area to its test, in `crates/parley-vous-core/tests/read_bundles.rs`.

| Rows | Core test |
| --- | --- |
| RD-2b | `rd_2b_…` |
| RD-5a, RD-5b, RD-11a (bundle halves) | `rd_5a_…`, `rd_5b_…`, `rd_11a_…`: terminated or not, and the quarantined `end` is a defect of the bundle. The replay ruling is slice 5's |
| RD-6a, RD-6b, RD-6c, RD-6d | `rd_6a_…` to `rd_6d_…`, and `copies_agree_when_they_state_one_value_however_it_is_written` |
| RD-8a, RD-31 (resolution) | `rd_8a_…`, `rd_31c_…`, `rd_31d_…`, `rd_31e_…` and the escape, unreadable and unparseable tests; opening a record by id is slice 8's |
| RD-13a | `rd_13a_…`: a thousand receipts, 6,000 records |
| RD-23a to RD-23g, RD-23i, RD-23j | `rd_23a_…` to `rd_23j_…`. RD-23h (a real writer run) and RD-23k (a query) are the writer's and slice 6's |
| RD-30d (part, finished by 8) | `rd_30d_…`: a run only in a named segment has a bundle. The drill-down is slice 8's |
| #197, #198, #188, #203 | the tests named for them |
| RD-2e, RD-23i | `a_receipt_that_cannot_be_read_is_a_loose_defect_…`, `rd_23i_…` |

_Table 3. The rows this slice covers and the core tests behind them._
