# The core's reader: lines and quarantine

The Rust core reads a receipt file through the filesystem port, buffers it to newlines, and decides for each complete line whether it is a record, a quarantined line or a line this reader cannot read. This page is the reference for that first rule area of flyingrobots/parley-vous#223 (`crates/parley-vous-core/src/read`), and the ledger of how it matches the TypeScript reader's rows and where it deliberately does not. The rules are spec §1.4, §1.5 and §5.4; the TypeScript reader is evidence of how they were first read, not their definition.

## What a line becomes

A complete line gets exactly one outcome from `read::scan_line`, decided by the checks in Table 1 in this order. The first check that fires decides; a line that passes all of them is a record. The order matters: a line that is wrong in its text is wrong for every reader, so it is judged before the limits of this one.

| Order | Check | Outcome | Spec |
| --- | --- | --- | --- |
| 1 | Only space, tab or carriage return | `line.blank` | §1.4 |
| 2 | Not valid UTF-8 | `line.quarantined`, bytes kept as written | §1.4 |
| 3 | Not JSON | `line.quarantined` | §1.4 |
| 4 | JSON, but not an object | `line.quarantined` | §1.4 |
| 5 | Repeats a member name at any depth; an integer field not written as digits (`t` and `seq` always, any other field when its pair is shipped); a `seq` outside 0 to 2^53-1 | `line.quarantined`, attributed to the run its text names when it names one | §1.5 |
| 6 | Nests more than 127 levels, holds a lone surrogate escape, or an object with the key `$serde_json::private::Number` or `$serde_json::private::RawValue` | `line.beyond_reader_limit`: kept, named by its `run` and `seq` when its text states them (a run with a lone surrogate as spelt, flagged `run_is_escaped`), never folded | §1.5 |
| 7 | No usable `run` and `seq` | `line.no_envelope`, attributed to the run its text names | §1.3 |
| 8 | Otherwise | a record. An integer outside its bounds, or `null` in an integer field of a shipped pair, is a violation of the record, which is then invalid against its schema, not a defect of the line | §1.5 |

_Table 1. The checks `scan_line` makes, in order. A line beyond the reader's limit is held back, not invalid, because another reader may read it; one that is invalid by its text is invalid however deep it nests._

A record also says what the core could check of its pair (`Record::pair`): only a shipped `parley-vous.*` pair has its integer fields checked, a pair of an unshipped version, a tool's own id, or no `_schema` has only `t` and `seq` checked, and no pair is validated against its schema yet, so an empty `violations` never means valid.

The unterminated fragment after the last newline is never a line: it is reported as `line.unterminated` and is no record (§5.4). Only `\n` ends a line, so a carriage return stays on the line, where it is JSON whitespace, and a `\r\n` line is a record. A file that cannot be read at all is not an empty file: `read_receipt_file` returns `ReadError::Unreadable`, which carries the `receipt.unreadable` (section §5) or `history.unreadable` (§8) defect and the port's own error, message included (redact it before showing it, §5.3). No line of a file that fails partway is returned. A loader reading many files reports the defect and goes on to the next.

A defect is attributed (§1.4, §1.5: "to the run when it can be") to the run its own text names when it names exactly one; a line that names none (not JSON, not an object, a repeated `run`) is attributed to the run the file's name names when the file holds that run, else to the only run the file holds, else it is left unattributed. A held-back line that names no run is never given to the file's run: it counts against every run of its file, whatever the file is called, because it could be any of them (`FileRead::held_back_runs`, `defects_for_run`). `FileRead::defects` holds quarantined lines and held-back lines together; `quarantined()` and `held_back()` tell them apart.

Every path given to a port is normalised first: a relative path is resolved against the stated working directory (`ReadOptions::cwd`) or, without one, the environment's, and `.`, `..` and repeated or trailing `/` are resolved by name before any port call.

The bounds of the integer fields come from a table in `read/bounds.rs`, which `tests/read_bounds.rs` compares with `schemas/`: when a schema gains an integer field or changes a bound, that test fails until the table agrees.

## Where the core is not the TypeScript reader

The core gives the same result as the TypeScript reader for every row of Table 4, except in the cases of Table 2, each a recorded reason. A difference that is a defect of the TypeScript reader says so; one that is a limit of the core says so.

| Case | TypeScript reader | Core | Whose defect or limit |
| --- | --- | --- | --- |
| Bytes that are not UTF-8 | Decodes with U+FFFD and may read the result as a record | Quarantines the line, bytes kept | The TypeScript reader's: spec §1.5, a reader never rewrites a line |
| A line nested past 127 levels that is also invalid by its text (a repeated name, `1.0`, `-0`) | `line.quarantined` | `line.quarantined` | Both judge that text before the depth. A repeated name nested past the limit is `line.quarantined` on `readReceiptFile`. An otherwise valid line past the limit stays `line.beyond_reader_limit` |
| A line nested past 127 levels whose `seq` is above 2^53-1 or below 0 | `line.beyond_reader_limit` | `line.quarantined` | The TypeScript reader's. `readReceiptFile` uses the JavaScript number profile, which leaves the `seq` range to a later check. That check runs after the depth limit, so the nested line is held back as unreadable. A shallow line with the same `seq` is one of the two rows below. Spec §1.5 makes both spellings invalid for every reader |
| A `seq` above 2^53-1 | `line.number_unrepresentable`, held back, its run not folded | `line.quarantined` (§1.5), not held back | The TypeScript reader's: invalid for every reader, "unrepresentable" names a limit of its number type. What it means for folding and replay is slices 3 and 5's (open decision) |
| A negative `seq` | `line.no_envelope` (§1.3) | `line.quarantined` (§1.5) | A vocabulary choice: §1.5 rule 1 makes it invalid; both refuse the line. A negative `t` is a violation of a record, since `seq` places the line and `t` does not |
| A line of only whitespace other than space, tab and carriage return (a vertical tab, form feed, no-break space, byte-order mark, U+2028) | `line.blank` (JavaScript `trim` strips all of them) | `line.quarantined`, as not JSON | Spec reading: JSON whitespace is those four characters with line feed (RFC 8259), and §1.4 makes a complete line that is not a JSON object a quarantine, so the core's. The code differs, not the outcome: both quarantine |
| An object with the key `$serde_json::private::Number` or `$serde_json::private::RawValue` | A record when it has a usable `run` and `seq`, else `line.no_envelope` | `line.beyond_reader_limit` (kept, naming its run) unless invalid by its text | The core's limit: its parser would read the first object as a number, and, when a build turns on `serde_json`'s `raw_value` (Cargo unifies features), the second as the JSON its string holds, so it holds the line back whatever features are on |
| A lone surrogate escape | Read as a record | `line.beyond_reader_limit` (unless the line is invalid by its text, then `line.quarantined`) | The core's limit: no Rust string holds one |
| A number a double cannot hold | `line.number_unrepresentable`, held back | A record that keeps the digits | A difference of design: the core holds numbers as text. Table 3 says what it changes |
| A quarantined line that names a run | Attributed to the file's run | Attributed to the run its text names | Owner's question, below |
| A held-back line that names no run, in a file named for a run that holds another | Held back only that run (#202) | Holds back every run of the file | The TypeScript reader's, repaired in the same pull request |
| An unreadable file | An exception caught into a defect | `Err(ReadError::Unreadable)` with the port's error | Shape only |

_Table 2. Where the core differs from the TypeScript reader, each with whose defect or limit it is._

Table 3 says what the numbers row changes for the TypeScript reader's rows RD-120 to RD-126, which expect a number a double cannot hold to be held back. In the core the line is a record and nothing is lost until two such numbers are compared, so the held-back result becomes a comparison result, slice 4's and slice 7's.

| Rows | TypeScript expectation | Core expectation |
| --- | --- | --- |
| RD-120, RD-121, RD-123 (integers beyond 2^53, validated and compared exactly) | The exact value, never rounded | The same; the digits are kept in the record from slice 1 |
| RD-122, RD-126 (a number the reader cannot hold) | The whole line held back as `line.number_unrepresentable`; its run is never folded | A record; a comparison that cannot decide two such numbers says they differ, so the runs do not fold. The run is not marked held back |
| RD-124 (the numeric corpus) | Each `exact` case loads, each `unrepresentable` case is held back | Each case's text survives a line as written (slice 1); the verdict is slice 4's |

_Table 3. What the numbers difference changes in the TypeScript reader's rows. The core's rule is that a number it cannot compare is never called the same as another._

### The rule on a non-integral number

Owner's ruling of 2026-11-24, in the core (flyingrobots/parley-vous#173). A non-integral number is **a double's own value** only when its decimal value (sign, significant digits, power of ten) is the decimal value of that double's standard JSON serialisation, the shortest digits that read back as the same double, laid out as `JSON.stringify` lays them out (ECMAScript's `Number::toString`: the fewest digits for which some decimal reads back as the double; of those, the one closest to the double's exact value, and the even one when two are equally close. `1000000000000000.2` is a double's own and `.3` is not; at a power of two, where the double below is closer, the closest decimal that reads back can differ from the correctly rounded one (as it does for 2^-44): `5.684341886080802e-14` is 2^-44's own, and `5.684341886080801e-14` is the double below's). `0.1`, `0.10`, `1e-1`, `1.0e-1`, `-2.50` and `25e-1` are doubles' own and one value each. Any other is a **decimal no double states**: `0.10000000000000001` and `0.1000000000000000055` round to the double of `0.1` and are other decimals, `0.30000000000000004441` is a double written past its shortest form, `4.9e-324` is not the digits of the smallest double (`5e-324` is), `1e-400` underflows to zero, and `9007199254740993.5` is a decimal one digit past a double's precision. Two decimals that one double rounds to are not thereby the same evidence, and the reader cannot infer from the digits where a longer spelling came from. The wider rule, a longer spelling accepted as its double, is rejected.

The core never rounds either kind. A [`Record`](../../../crates/parley-vous-core/src/read/file.rs) keeps every number's exact source text in `Record::raw` (while `Record::value` preserves numeric precision but may respell a number, such as `1E+2` as `1e+2`), `values_agree` and the fold compare by exact decimal value (so `0.1` and `0.10000000000000001` are two values and their runs do not fold, and `0.1` and `1e-1` are one), and the line is a record, never held back: that is the design difference of Table 2. What the core adds is the report, `Record::unrepresentable_numbers`: each number of the line no double states and no integer the core builds holds, as written, in document order, at any depth and never from inside a string. It is the one classification the writer renders by (`write::number::render`; the numeric corpus, `conformance/numbers`, pins both sides and needed no new case), so the writer and the reader cannot disagree about which decimals a double states. Integers are not this rule's: they are exact at any size up to the 4096-digit cap, and an integer beyond the cap is listed.

Tested with literal text on both sides, in `crates/parley-vous-core/tests/read_numbers.rs`: the golden pair, the doubles' own spellings, each held decimal (a 34-digit expansion of a double, a subnormal, a decimal one digit past a double's precision, a 200-digit fraction, 400 nines before `.5`), the integers, depth and strings, 20,000 generated numbers of at most 15 digits (never listed), and generated decimals of 15, 16 and 17 digits against a normaliser the test writes itself (the 15-digit ones are never listed; the 16- and 17-digit ones are listed exactly when the token is not its double's shortest decimal).

**How a thin API hands a value over** (flyingrobots/parley-vous#243 for TypeScript, flyingrobots/parley-vous#220 for Python): a number the core does not list is handed as the language's float (a `number`, a `float`); a safe-range integer as the language's integer; an integer beyond the safe range as a `bigint` or an arbitrary-precision `int`; a number the core lists is **never** handed as a rounded float: it is handed as its source text (a decimal string wrapper or `Decimal`), or the call fails, as the API's own issue decides. This paragraph is the core's requirement of the APIs; the choice between source text and a decimal type is theirs. The follow-up the owner marked "should" (keep a decimal's exact identity beside the approximate number) is the same choice made once for all APIs.

The question for the owner: spec §1.4 says a quarantined line is "attributed to the run" and §1.5 "when it can be", and also that it is evidence of nothing beyond the fact that something wrote it. The core attributes a line to the run its own text names when it names exactly one, which the TypeScript reader does not do for a quarantined line. If a line's own text must not be trusted to say whose it is, the core follows the file instead.

## Limits of this reader

Spec §1.5 asks each implementation to document its limits. The depth limit is in Table 1. Two more, so a caller knows what to expect: a `..` in a path is resolved by name and a symbolic link in it is not followed, because following links is the port's `canonicalize` (see `docs/ARCHITECTURE.md`), so a caller who needs the link followed canonicalizes first; and the reader holds a whole file in memory, and each line a second time while it scans it, with no cap on the size of a file or a line, so a caller should expect memory of about twice the file and refuse or split files it cannot afford (the scan itself takes no more than linear time and does not crash on any line).

## Test plan rows and the core's tests

Table 4 maps each row of this rule area to the core test that gives it its result. The tests are in `crates/parley-vous-core/tests`, and read through `MemoryFilesystem`, with failure injection where a row is about a failing read.

| Rows | Core test |
| --- | --- |
| RD-3a, RD-3b, RD-3c | `read_lines.rs`: `rd_3a_…`, `rd_3b_…`, `rd_3c_…`, and a file read in every chunk size from 1 byte |
| RD-4a to RD-4d | `read_quarantine.rs`: `rd_4a_…` to `rd_4d_…` |
| RD-5a, RD-5b, RD-11a | `read_quarantine.rs`: `rd_5a_…`, `rd_5b_…`, `rd_11a_…` |
| RD-2e | `read_quarantine.rs`: `rd_2e_…` (an `Err` that keeps the port's error), and a read that fails after its first chunk |
| RD-6a | `read_quarantine.rs`: `rd_6a_…` (the runs of one file; deduplication is the folding slice's) |
| RD-127a, RD-127b, RD-127c | `line_vectors.rs` (every case of `conformance/lines/cases.jsonl`), `rd_127b_…`, `rd_127c_…` |
| RD-128 | `read_quarantine.rs`: `rd_128_…`, and 5,000, 50,000 and 500,000 levels |
| RD-128b | `scan.rs`: `custom_inspection_keeps_a_bounded_set_of_paths_once_a_line_nests_past_the_reader_limit` and `a_fraction_at_the_reader_limit_is_still_a_custom_inspection_hit`; `file.rs`: `a_custom_integer_fraction_at_the_reader_limit_is_quarantined`, `a_custom_integer_fraction_past_the_reader_limit_is_quarantined_not_held_back` and `a_custom_read_does_not_hand_every_deep_path_to_integer_places`, `a_shallow_custom_read_still_batches_integer_places` and `a_batched_custom_read_keeps_at_most_three_diagnostic_pointers`; `scan.rs`: `a_deep_prefix_tree_does_not_rescan_earlier_siblings`; the live callback is `strict-bound.test.ts`: `a validate read does not hand every deep custom path to the callback` and `a validate read of an 8,000-level fraction nest does not throw` |
| flyingrobots/parley-vous#198, #201, #202 | `read_quarantine.rs`: the tests named for them, #202 with a file named for one run that holds two; `depth.test.ts` for the TypeScript reader's repair |
| `read/lines.ts:66`, `read/load.ts:811`, `readFileLines` and path normalisation (#246 review) | `read_paths.rs` |

_Table 4. The rows this slice covers and the core tests behind them. For RD-5a, RD-5b, RD-11a, RD-2e and RD-6a this is the reader-level half (a fragment is no line, a file that fails is an error, the runs of one file); the bundle half (terminated, unavailable for reuse, one bundle per run) is slice 3's and slice 5's. Rows not listed are in a later slice of #223._

The line vectors are run through the reader alone (the scan and the validation against the shipped schemas, `core-validate.md`) and through the generated types. Every case is given the file's verdict by the reader alone, with no pin: the four `null` cases are refused by the schema validation, and by the generated types.
