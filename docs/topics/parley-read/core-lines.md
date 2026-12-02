# The core's reader: lines and quarantine

The Rust core reads a receipt file through the filesystem port, buffers it to newlines, and decides for each complete line whether it is a record, a quarantined line or a line this reader cannot read. This page is the reference for that first rule area of flyingrobots/parley-vous#223 (`crates/parley-vous-core/src/read`), and the ledger of how it matches the TypeScript reader's rows and where it deliberately does not. The rules are spec §1.4, §1.5 and §5.4; the TypeScript reader is evidence of how they were first read, not their definition.

## What a line becomes

A complete line gets exactly one outcome from `read::scan_line`, decided by the checks in Table 1 in this order. The first check that fires decides; a line that passes all of them is a record.

| Order | Check | Outcome | Spec |
| --- | --- | --- | --- |
| 1 | Only space, tab or carriage return | `line.blank` | §1.4 |
| 2 | Not valid UTF-8 | `line.quarantined`, bytes kept as written | §1.4 |
| 3 | Not JSON | `line.quarantined` | §1.4 |
| 4 | JSON, but not an object | `line.quarantined` | §1.4 |
| 5 | Nests more than 127 levels, holds a lone surrogate escape, or an object with the key `$serde_json::private::Number` | `line.beyond_reader_limit`: kept, named by its `run` and `seq` when its text states them, never folded | §1.5 |
| 6 | Repeats a member name at any depth; an integer field not written as digits (`t` and `seq` always, any other field when its pair is shipped); a `seq` outside 0 to 2^53-1 | `line.quarantined` | §1.5 |
| 7 | No usable `run` and `seq` | `line.no_envelope` | §1.3 |
| 8 | Otherwise | a record; an integer outside its bounds is a violation of the record, which is then invalid against its schema, not a defect of the line | §1.5 |

_Table 1. The checks `scan_line` makes, in order. A line beyond the reader's limit is held back, not invalid, because another reader may read it._

The unterminated fragment after the last newline is never a line: it is reported as `line.unterminated` and is no record (§5.4). Only `\n` ends a line, so a carriage return stays on the line, where it is JSON whitespace, and a `\r\n` line is a record. A file that cannot be read at all is one `receipt.unreadable` (or `history.unreadable`) defect and holds no record, so one bad file does not lose the others.

A quarantined line is attributed (§1.4) to the run the file's name names when the file holds that run, else to the only run the file holds, else it is left unattributed. A held-back line that names no run counts against every run of its file, because it could be any of them (`FileRead::held_back_runs`).

Every path given to a port is normalised first: a relative path is resolved against the stated working directory (`ReadOptions::cwd`) or, without one, the environment's, and `.`, `..` and repeated or trailing `/` are resolved by name before any port call.

The bounds of the integer fields come from a table in `read/bounds.rs`, which `tests/read_bounds.rs` compares with `schemas/`: when a schema gains an integer field or changes a bound, that test fails until the table agrees.

## Where the core is not the TypeScript reader

The core gives the same result as the TypeScript reader for every row below except in the cases of Table 2, each of which is a recorded reason.

| Case | TypeScript reader | Core | Reason |
| --- | --- | --- | --- |
| A line with bytes that are not UTF-8 | Decodes with U+FFFD and reads the result as a record when it is JSON | Quarantines it, bytes kept | Spec §1.5: a reader never rewrites a line, and replacing a byte is rewriting it |
| A line of only a no-break space or a form feed | `line.blank` (JavaScript `trim`) | `line.quarantined` | Blank is only JSON whitespace; both are quarantined either way |
| A `seq` above 2^53-1 | `line.number_unrepresentable`, held back | `line.quarantined` (§1.5) | §1.3 and §1.5 make it invalid for any reader; "unrepresentable" names a limit of the TypeScript number type |
| A number a double cannot hold (RD-120 to RD-126) | Held back as `line.number_unrepresentable` | A record whose number keeps its digits | The core holds numbers as text. Comparing them is the folding slice's, not this one's |
| A lone surrogate escape | Read | `line.beyond_reader_limit` | No Rust string holds one; the limit is the core's, so the line is held back, never called invalid |
| A bound broken by an integer | Record, validation state `invalid` | Record with `violations` | Same result; schema validation proper is the next slice's |

_Table 2. Where the core differs from the TypeScript reader. Each row is a defect or a limit of the TypeScript reader, or a rule the spec states that it did not apply._

## Test plan rows and the core's tests

Table 3 maps each row of this rule area to the core test that gives it its result. The tests are in `crates/parley-vous-core/tests`, and read through `MemoryFilesystem`, with failure injection where a row is about a failing read.

| Rows | Core test |
| --- | --- |
| RD-3a, RD-3b, RD-3c | `read_lines.rs`: `rd_3a_…`, `rd_3b_…`, `rd_3c_…`, and a file read in every chunk size from 1 byte |
| RD-4a to RD-4d | `read_quarantine.rs`: `rd_4a_…` to `rd_4d_…` |
| RD-5a, RD-5b, RD-11a | `read_quarantine.rs`: `rd_5a_…`, `rd_5b_…`, `rd_11a_…` |
| RD-2e | `read_quarantine.rs`: `rd_2e_…`, and a read that fails after its first chunk |
| RD-6a | `read_quarantine.rs`: `rd_6a_…` (the runs of one file; deduplication is the folding slice's) |
| RD-127a, RD-127b, RD-127c | `line_vectors.rs` (every case of `conformance/lines/cases.jsonl`), `rd_127b_…`, `rd_127c_…` |
| RD-128 | `read_quarantine.rs`: `rd_128_…`, and 5,000, 50,000 and 500,000 levels |
| flyingrobots/parley-vous#198, #201, #202 | `read_quarantine.rs`: the three tests named for them |
| `read/lines.ts:66`, `read/load.ts:811`, `readFileLines` and path normalisation (#246 review) | `read_paths.rs` |

_Table 3. The rows this slice covers and the core tests behind them. Rows not listed are in a later slice of #223._

The two cases of the line vectors that the core still reads although they are invalid, `null-in-an-optional-string` and `null-in-an-optional-boolean`, are pinned by name in `line_vectors.rs`: the generated types read a `null` in an optional field as absent until wesley-parley-vous#19 is released and the core's pin of the generator moves, and schema validation, a later slice, refuses it then.
