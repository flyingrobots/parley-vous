# The core's reader: bundles

The Rust core groups the lines of every receipt file it finds into bundles, one per run: it folds copies of one event into one record, prefers a receipt's body over a projection of it on the history stream, restores a record stored in a sidecar beside the receipt, and says which defects count against which run. This page is the reference for slice 3 of flyingrobots/parley-vous#223 (`crates/parley-vous-core/src/read/{bundle,load,number}.rs`), and the ledger of how it matches the TypeScript reader's rows. The rules are spec §1.3, §5, §5.4 and §8; locating is in [core-locate.md](core-locate.md) and lines in [core-lines.md](core-lines.md).

## What a bundle holds

`load_receipts` reads what `read_located` finds and returns a `Load`: the bundles ascending by run, every line that is not a record, and `Load::defects`. Every unreadable receipt is in `Load::defects`. A receipt failure that names a run is also in that run's bundle when a readable source names the run; when no readable source names the run, the load builds no bundle, and a caller that walks the bundles does not see that failure. A location failure that names no run stays in `Load::defects` only. Table 1 lists what one bundle holds.

| Part | What it is |
| --- | --- |
| `records` | One record per `(run, seq)`, ascending by `seq`; the copies folded; for each, how many lines carried it, whether it came from a sidecar or a projection, the integers of any copy that broke a bound, and what the core knows of its pair |
| `sources` | Each file its records were read from, in the order read, with where it was found: a run in both locations names both |
| `sidecars` | Each `sidecar` event and what was found of its file |
| `projections` | One note per history copy that says it is a projection (§8) |
| `defects` | The quarantined and held-back lines that name this run, the unterminated fragment, copies that disagree, sidecars that cannot be used |
| `terminated` | A newline-terminated `end` was read (§5.4) |
| `fold_refusals`, `foldable()` | The lines of the run that are missing from its sequence (below); `foldable()` is false when there is one |

_Table 1. What a bundle holds. A record's validation state is `core-validate.md`'s, and the reuse ruling, `status` and `redacted` are `core-replay.md`'s._

A run has a bundle when at least one record of it was read. A line that names a run with no record anywhere is in `Load::quarantined` and is no bundle's.

## Folding copies

This section is about the copies of one event inside a bundle (§1.3). It has nothing to do with folding *runs* (RD-90: the digest names runs that are the same invocation with the same result once), which is slice 7b's, and for which `foldable()` below says whether a run may take part.

A line is a copy of the event at its `(run, seq)`. The first copy is the record, a later copy adds the fields it alone carries, and a disagreement on a field both carry is a `copies.disagree` defect of the writer, never a second event. The defect never drops the other value: it says what each copy stated (a value longer than 400 bytes is cut, with its length), which copy stands, and which copy was not used. The standing copy is the copy that supplied the retained value: its file and line, which are the first copy's only when that copy carried the field. The record itself keeps the first copy's file and line. Two values agree when they state one value: object members in any order, and numbers by mathematical value (`1`, `1.0` and `1e0` are one number; `9007199254740993` and `9007199254740992` are two; `1e9223372036854775807` and `10e9223372036854775807` are two; `0e99999999999999999999` and `0` are one), of any size and exponent, decided by the exact key of `number::value_key`, with no float and no threshold.

**Which copy is the record** is fixed, not an accident of the order files were read: the receipts first (the repo location, then the state location), then the history segments, each group in ascending path order, and within a file in line order. A history segment the caller names first does not become the record by being named first. `Bundle::sources` is in the same order.

## History copies

A history segment may hold a projection of a run (§8), which says so with a `parley-vous.history.transform` line for that run. The receipt copy is the record: copies from files that say nothing about a transform are folded first and alone, and a projected copy never adds a field to them. A projected body that differs is *superseded* (listed in the note, not a defect); a projected copy that differs on the envelope (`event`, `t`, `seq`, `run`, `_schema`) is a `copies.disagree` defect, because a projection never changes it; a `seq` only a projection carries is taken from it and marked projected. The receipt body still wins, and the integers of every projected copy that break a bound stay on the folded record, including when the receipt copy stands and when two projections are folded together. Two projections of one `(run, seq)` are folded in an order fixed by the transform's name, its digest and the file, never the order read, and a disagreement between them is `copies.projected_disagree`. A `seq` the receipt carries that a projection does not is *withheld* by that transform unless a `sidecar` event of the projection accounts for it.

## Sidecars

A `sidecar` event names a stored record by `source`, `path`, `bytes` and `sha256` (§5). The bytes are beside the receipt: the path is relative to the directory of the receipt file that holds the event, and a sidecar event only a history file carries is not resolved: in a plain history file it is `Unchecked`, and in a projection (a file with a `history.transform` line for the run) it is a projected copy and has no entry in `sidecars` at all (the segment's directory is not the receipt's, and the segment never carries the stored bytes). The path must stay strictly inside the directory, so an absolute path, `..` out of it and `.` are `EscapesBundle` and the port is never asked for them; then it is resolved through the port's `canonicalize`, and the canonical file must lie strictly under the canonical directory, so a symbolic link that resolves outside the receipts directory at check time is refused as `EscapesBundle` before any byte of its target is read and nothing of it (length, digest) is shown. Links that resolve inside the receipts directory are allowed. This assumes a stable filesystem between check and read: `read_inside` calls `canonicalize`, `metadata`, and `read` as separate `Filesystem` port calls by path, so it does not cover a path component replaced after the check and before the read; a stronger guarantee against concurrent replacement would require binding containment and reading to the same opened handle. The file is read whole through the port; the digest is checked before the length. The stored bytes must be one JSON object with no repeated member name and within the reader's limits, and a line the receipt reader would accept as a record, including an integer field written as digits; otherwise `Unparseable` (the core never picks one of two values, and it does not restore a line the receipt reader quarantines). A stored object that has no usable `run` and `seq` is still judged as the record the event expects. The stored object must be that record: the run's own `run`, a `seq` equal to `source`, and an `event` that is a string and not `sidecar`; else `WrongRecord` and nothing is restored. A restored record keeps the integer violations of its stored bytes, the same evidence the receipt reader reports for that line. A `source` equal to the event's own `seq` is `WrongRecord` too. An intact sidecar's record is folded in at `source` as a copy before any projection is, so it is the receipt's record and a projection of it never beats it, marked from a sidecar, beside the `sidecar` event itself, which is a record of its own. Once every copy is folded, `SidecarResolution::matches_record` says whether the record at `source` is the stored record, member for member by §1.3's equality (so `1` and `1.0` agree), with no other member: false when an earlier copy disagreed and stood (a `copies.disagree` defect) or another copy added a field, and always false for a sidecar that is not intact. It is decided as each sidecar is folded and settled once every copy is, and no stored record is kept for it: a later copy can only add a member. `SidecarResolution::disagrees` says whether this sidecar's stored record disagreed, on a member it shares, with a copy that stood; a sidecar that only lacks members another copy carries does not disagree. A `copies.disagree` defect names the `seq` of the event whose copies disagree. With resolution off (`LoadOptions::sidecars` false) nothing is read and the state is `Unchecked`, with no defect and no fold refusal: it is the caller's choice. A sidecar the port cannot read is `Unreadable`, not `Missing`; the port's message is not in the defect's text.

## What counts against a run

A line that is not a record is attributed to the run its text names (the owner's ruling); a line that names none is attributed to the run of the file's name or the file's only run, and a held-back line that names none counts against every run of its file (#197).

**A run with something missing is not folded** (owner's rulings of 2026-12-02). A line quarantined for its text (including a `seq` above 2^53-1, a repeated name, text that is not JSON), the unterminated fragment, and a line held back as beyond this reader's limit are each a line missing from the run's sequence, so nothing says the run is the same as another. So is a receipt named for the run that could not be read, and a sidecar that cannot be used (`Missing`, `Unreadable`, `DigestMismatch`, `BytesMismatch`, `EscapesBundle`, `Unparseable`, `WrongRecord`): its record is not there. The bundle records each in `fold_refusals` and `foldable()` is false. A line that names no run (not JSON with no `run` to be read, no envelope, text that is wrong) refuses the fold of every run of its file, as a held-back line does; a torn line or a fragment is read for the run it names before it is called unattributable (`{"run":"R",…` cut short names R). A blank line is not a refusal: it holds no event. A sidecar left `Unchecked` is not one either. A history segment that cannot be read, or a directory that cannot be listed, names no run and refuses none: which runs it held is not known. The run's other records stay readable and are returned as they are, and the run is never held back whole on account of a quarantined line; `run_held_back` marks only a line beyond the reader's limit (§1.5). **The fold of runs (slice 7b) must honour this**: it must not fold a bundle whose `foldable()` is false, into another or another into it. This slice records the reason and does not fold.

## Fields a caller reads

| Field | Meaning |
| --- | --- |
| `LoadOptions::sidecars` | Resolve and check sidecars; on by default. Off reads nothing and leaves each sidecar `Unchecked` |
| `Load::located` | What was located: the working directory used, the two locations and their presence, the files, and the problems (core-locate.md) |
| `Load::files` | One summary per file read: path, where found, the run its name names, how many complete lines, the runs it holds |
| `Load::quarantined`, `Load::defects` | Every line that is not a record, attributed. `Load::defects` holds every unreadable receipt and every location that could not be worked out. A receipt failure that names a run is also in that run's bundle only when a readable source names the run; the two lists then overlap. When no readable source names the run, no bundle is built, and walking the bundles misses that failure. A location failure that names no run stays in `Load::defects` only |
| `Bundle::duplicates` | How many lines (and restored records) were folded into a record that already existed: the lines read plus the records restored, less the records returned |
| `Bundle::terminated` | A record with `event` `end` exists after folding: a newline-terminated `end` line (the fragment is no line), or one restored from a sidecar, or one only a history projection carries. Slice 5 decides what termination means for replay; the field does not say which copy carried the `end` |
| `LoadedRecord::from_sidecar` | True when any copy was restored from a sidecar; `projected` is true when every copy came from a projection |
| `Bundle::quarantined()`, `held_back()`, `foldable()` | The defects by kind, and whether a fold may take the run |

_Table 2. The fields of a load and a bundle that are not obvious from their names._

## Where the core is not the TypeScript reader

Table 3 lists every difference found, with whose it is, and, where it is a defect of the TypeScript reader, whether it is repaired in this pull request. Five are not, and the reason is the same: the npm package is not published on its TypeScript rules and will run on the core (flyingrobots/parley-vous#243), so a change to the TypeScript reader that the core already makes right is left to that replacement, and the row says so.

| Case | TypeScript reader | Core | Whose |
| --- | --- | --- | --- |
| A line with a `seq` above 2^53-1 | Held back (`line.number_unrepresentable`): its run is never folded and reuse is unavailable | Quarantined (§1.5) and a defect of its run, so a fold refuses the run; the run is not held back whole and its records stay readable | The owner's ruling of 2026-12-02 |
| Copies of a number a double cannot hold | The line is held back | Compared by exact value, of any size and exponent | The core's design: it holds numbers as text |
| Copies whose nested object members are in another order | `copies.disagree` (`fold` compared text) | Agree | The TypeScript reader's (§1.3, §4.5 rule (A)). Repaired here |
| A sidecar holding a repeated member name | The last value is kept | `sidecar.unparseable` | The TypeScript reader's: §1.5, a reader never picks a value. Not repaired: its sidecar is read by `parseExact`, which has no repeated-name check, and the core replaces it |
| A sidecar that is not an object | `sidecar.number_unrepresentable` when it also holds a number it cannot hold (#203) | `sidecar.unparseable` whatever it holds | The TypeScript reader's. Not repaired: the name of its code is part of its published vocabulary, and #203 is carried to the core |
| A sidecar with bytes that are not UTF-8 | Intact, decoded with a replacement character and the record restored rewritten | `sidecar.unparseable` | The TypeScript reader's: a reader never rewrites a value. Not repaired, as above |
| A sidecar with a lone surrogate escape, or nested past the reader's limit, or holding a key `serde_json` reserves (for a number or for raw JSON) | Intact | `sidecar.unparseable` (a line beyond the limit is held back, but a sidecar is not a line, so it is not) | The core's limit |
| A sidecar whose integer field is not written as digits, such as `t` written `1.0` | Restored as a record | `sidecar.unparseable`, nothing restored: the receipt reader quarantines that line | The receipt reader's line rule, applied to the stored bytes |
| A sidecar whose `source` is negative | Restores the record at an impossible `seq` | `sidecar.unreadable` | The TypeScript reader's. Not repaired, as above |
| A NUL in a sidecar path | `sidecar.unreadable` | `sidecar.escapes_bundle`, the port never asked | Either is defensible; the core's is the safer |
| A sidecar holding a number a double cannot hold | `sidecar.number_unrepresentable`, no record restored | Intact, the record restored with its digits | The core's design |
| A sidecar whose stored record is another run's or seq's, or a sidecar event | Restored under the event's `(run, seq)` | `sidecar.wrong_record`, not restored | The TypeScript reader's (§1.3). Repaired here |
| A sidecar path through a symbolic link out of the receipts directory | Followed and read | `sidecar.escapes_bundle`, never read | The TypeScript reader's (§5: the path MUST NOT leave the directory). Repaired here |
| A sidecar event that only a history file carries | Resolved beside the segment | A plain history file: an entry in `sidecars` that is `Unchecked`, no defect (§5: beside the receipt). A projection (the file has a `history.transform` line for the run): **no entry at all**, because the event is a projected copy of the receipt's and the run's sidecars are those of its receipt; the seq it accounts for is not listed as withheld | The TypeScript reader's. Not repaired, as above |
| A sidecar the port cannot read | `sidecar.unreadable` with the system's message | `sidecar.unreadable`, the message not in the text | Redaction (§5.3) |
| A restored record and a history projection of it | The projection becomes the record and the restored fields disagree | The restored record is the receipt's and wins; the projection is superseded | The core's order: sidecars before projections |
| A receipt-location file that carries a `history.transform` line | Treated as a projection | Not: only a history file can be a projection | The core's reading of §8 (the stream) |
| Which copy is the record | The order files were read and named | Receipts then history, each in path order | The core's: not an accident of reading |
| A receipt that could not be read, or a sidecar that cannot be used | Reuse unavailable | The run is also not foldable, and the defect is in the run's bundle | Owner's ruling C applied |
| `status`, `redacted` and `reuse` on a bundle | Present | Not in this slice | Slices 5 and 4 |

_Table 3. Where the core differs from the TypeScript reader's bundles._

## Test plan rows and the core's tests

Table 4 maps each row of this rule area to its test, in `crates/parley-vous-core/tests/read_bundles.rs`.

| Rows | Core test |
| --- | --- |
| RD-2b | `rd_2b_…` |
| RD-5a, RD-5b, RD-11a (bundle halves) | `rd_5a_…`, `rd_5b_…`, `rd_11a_…`: terminated or not, and the quarantined `end` is a defect of the bundle. The reuse ruling is slice 5's |
| RD-6a, RD-6b, RD-6c, RD-6d | `rd_6a_…` to `rd_6d_…`, and `copies_agree_when_they_state_one_value_however_it_is_written` |
| RD-8a, RD-31c, d, e (resolution) | `rd_8a_…`, `rd_31c_…`, `rd_31d_…`, `rd_31e_…` and the escape, containment, wrong-record, unreadable and unparseable tests. RD-31a and RD-31b are opening a record by `seq` (the record, and the `sidecar` event as a pointer): the data is here (`rd_8a_…` shows both records), and the drill-down's tests are in `read_open.rs` (`core-drilldown.md`) |
| RD-13a | `rd_13a_…`: a thousand receipts, 6,000 records |
| RD-23a to RD-23g, RD-23i, RD-23j | `rd_23a_…`, `rd_23b_…`, `rd_23d_…` to `rd_23g_…`, `rd_23i_…`, `rd_23j_…`. RD-23c has no separate `rd_23c_…` function: `rd_23a_the_receipts_bodies_win_over_a_projected_copy_and_the_note_lists_superseded_and_withheld` asserts the withheld `seq` in the projection note (`p.withheld == vec![2]`). RD-23h (a real writer run with a transform) is the writer's own slice's test, once it writes one; RD-23k (a query that names the segment) is slice 6's: `core-query.md` |
| RD-30d (the load's half) | `rd_30d_…`: a run only in a named segment has a bundle. The drill-down's half is `read_open.rs`, `rd_30d_…` (`core-drilldown.md`) |
| #197, #198, #188, #203 | the tests named for them |
| RD-2e, RD-23i | `a_receipt_that_cannot_be_read_is_a_loose_defect_…`, `rd_23i_…` |

_Table 4. The rows this slice covers and the core tests behind them._
