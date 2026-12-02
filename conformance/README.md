# Conformance data

Language-agnostic cases that every implementation of the specification runs. A topic is a
directory, and a case file holds data only: no code and no language-specific field. A runner is a
thin program in each package that reads the file, gives each case to that package's own code and
compares the verdict; the file is the single source of what is right. flyingrobots/parley-vous#226
adds a Bats suite that runs the same files from the shell. Until then the Rust, TypeScript and
Python tests below read the files directly.

**One shape.** A case file is JSON Lines: one JSON object per line, UTF-8, `.jsonl`. A topic
chooses the object's fields, and its section below defines them. Every value is a string or a
boolean, so reading the file with an ordinary JSON parser loses nothing.

| Topic | File | What it holds |
| --- | --- | --- |
| `numbers` | [`numbers/cases.jsonl`](numbers/README.md) | How a JSON number is held, and the text an exact writer emits for it (the number readers and writers) |
| `lines` | `lines/cases.jsonl` | Which whole lines are valid under spec §1.5: integers, repeated member names and `null` (below) |

## `lines/cases.jsonl`: what makes a line invalid

The normative examples of spec §1.5. Each case is a whole line, so a runner builds nothing and
needs no template.

| Field | Meaning |
| --- | --- |
| `name` | The case's name; unique |
| `rule` | `"1"` (integers), `"2"` (repeated member names), `"3"` (`null`) or `"4"` (nesting of at most 127 levels) |
| `line` | The line, exactly, without its newline. It is a JSON string, so the line's own quotes are escaped in the file |
| `valid` | Whether the line is valid under §1.5, given the schema for its pair |
| `field` | Rule 1 only: the top-level member holding the integer under test (`t`, `seq` or `status`) |
| `value` | When `valid` and `field` are present: that member's integer as a decimal string |
| `pair` | `"unknown"` when the line's `_schema` names a version no implementation ships (`parley-vous.end` 9.9.9), so only what holds without the schema applies (§1.5); absent otherwise |

The lines are built from two templates, and a new case should use one so that every other field is
valid. Only the part named below varies.

```text
{"event":"end","t":T,"seq":Q,"run":"01M81NYC9E28S33150VJB00001","status":S,"receipt":"/p","redacted":false,<extra>"_schema":{"id":"parley-vous.end","version":"1.0.0"}}
{"event":"error","t":1,"seq":3,"run":"01M81NYC9E28S33150VJB00001","code":"x.y","problem":"p"<extra>,"_schema":{"id":"parley-vous.error","version":"1.0.0"}}
```

`T`, `Q` and `S` are the text under test or the defaults `1`, `4` and `0`; `<extra>` is
`,"name":value` members. A runner that wants to add a case uses the text of one of these.

**What "read" means.** A runner hands the `line` to its implementation's reader or checker for the
line's `event` (`end` is the `parley-vous.end` message, `error` the `parley-vous.error` message)
and obtains one of two answers: the line was **accepted** (the implementation returned a record,
possibly partial for a pair it ships no schema for) or **refused** (it returned no record, or
reported the record invalid). A case passes when accepted equals `valid`, and, when `value` is
present, the accepted record's `field` states exactly that integer.

**A runner's output and exit contract**, for the Bats suite of #226 and for any runner that is not
a test of its own language: for each case it prints one line `<name><TAB>accepted` or
`<name><TAB>refused`, in file order, and nothing else on stdout; it exits 0 when it ran every case,
whatever the verdicts, and 2 when it could not (a case it cannot read, a crash). The suite
compares the verdicts with `valid` and prints each difference. A runner reads the file from the
path it is given.

**Gaps are named, not hidden.** An implementation that gives a case another verdict than `valid`
names the case in its own test, with the reason; the reader and the writer pin none. Today the
Rust core pins 14 cases it reads although they are invalid, because its types check no bound
(flyingrobots/parley-vous#223) and read a `null` in an optional field as absent
(flyingrobots/wesley-parley-vous#19). A case that an implementation refuses although it is valid
is never pinned.

| Consumer | Where | What it runs |
| --- | --- | --- |
| The Rust core | `crates/parley-vous-core/tests/line_vectors.rs` | every case, through `messages::from_line` as `End` or `Error`; the pinned cases above |
| The TypeScript reader | `packages/parley-vous/test/read/line-vectors.test.ts` | every case, written to a receipt file and read with `readReceiptFile`; no pins |
| Python | `packages/parley-emit-py/tests/test_line_vectors.py` | the writer reads no line, so each line is loaded with `json.loads` (hooks refuse a repeated name, `-0` and `NaN`, which the loader would otherwise take) and given to `validate_line`; the cases of rule 2 and of a pair it ships no schema for are `n/a` to it, and only those (`scripts/line-vectors.test.ts` holds the one list, and fails on any other `n/a`); a case of rule 4 is also given to `_dumps`, which refuses a line nested too deep; and a separate test shows it cannot write a repeated name; no pins |

`scripts/line-vectors.test.ts` checks the file against the spec's rule independently, then runs
each consumer with `PARLEY_VECTORS_REPORT` set to a file; each consumer appends
`<consumer><TAB><name><TAB><verdict><TAB><pinned>` for every case it ran, and the test requires
every case exactly once per consumer, with the file's verdict unless the consumer pinned it. A
consumer that stops running a case, or stops asserting, fails there.
