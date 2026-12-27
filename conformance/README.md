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
| `formats` | `formats/cases.jsonl` | Which strings have each of the eight formats of spec §4.7 (below) |
| `locations` | `locations/state-keys.jsonl` | The state key of a canonical repository root (spec §5, "The state key, exactly") |
| `inv` | `inv/key-order.jsonl` | The member order of the `inv` preimage the Parley-vous derivation hashes: RFC 8785 property ordering (spec §2.2, below) |
| `identity` | [`identity/receipt-vectors.jsonl`](identity/README.md) and `identity/manifest-vectors.jsonl` | The `receipt-bytes/1`, `artifact-bytes/1`, and `evidence-set/1` encodings, framing grammar (Table 7a), canonical manifest encoding (Tables 8–9), and three independent test oracles (`oracle.sh`, `oracle.ts`, `oracle.py`) (spec §2.4–§2.5; `scripts/identity-vectors.test.ts`) |
| `og` | [`og/index.jsonl`](og/README.md) and one directory per case | The cases OG-01 to OG-64 of RFC 0001's section 8: a case index naming each case's owner, a runner (`bun run conformance`) that gives one result per case and artifact, and the fixtures each owning task writes. Its own README gives its layout, which differs from the one shape below |
| `ignore` | `ignore/negations.jsonl`, `ignore/contents.jsonl` | Which `.gitignore` lines can re-include `receipts`, and which whole files the writer uses or treats as a user's (spec §5.2); written by `scripts/ignore-vectors.ts` from the TypeScript writer's verdicts, which real git fixed; the Rust core and the TypeScript writer (`scripts/ignore-vectors.test.ts`) run them (legacy Python `parley_emit.py` and its `tests/test_ignore_vectors.py` were retired) |

## `lines/cases.jsonl`: what makes a line invalid

The normative examples of spec §1.5. Each case is a whole line, so a runner builds nothing and
needs no template.

| Field | Meaning |
| --- | --- |
| `name` | The case's name; unique |
| `rule` | `"1"` (integers), `"2"` (repeated member names), `"3"` (`null`) or `"limits"` (what every reader must read: 64 levels of nesting) |
| `line` | The line, exactly, without its newline. It is a JSON string, so the line's own quotes are escaped in the file |
| `valid` | Whether the line is valid under §1.5, given the schema for its pair |
| `field` | Rule 1 only: the top-level member holding the integer under test (`t`, `seq` or `status`) |
| `value` | When `valid` and `field` are present: that member's integer as a decimal string |
| `pair` | `"unknown"` when the line's `_schema` names a version no implementation ships (`parley-vous.end` 9.9.9), so only what holds without the schema applies (§1.5); absent otherwise |

The lines are built from two templates, and a new case should use one so that every other field is
valid. Only the part named below varies.

```text
{"event":"end","t":T,"seq":Q,"run":"01M81NYC9E28S33150VJB00001","status":S,"receipt":"/p","redacted":false,"producer":{"tool":"t","v":"0.1.0","hostname":"localhost"}<extra>,"_schema":{"id":"parley-vous.end","version":"1.0.0"}}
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

**A runner's output and exit contract**, for the Bats suite of #226 (`conformance/lines/lines.bats`) and for any runner that is not
a test of its own language: for each case it prints one line `<name><TAB>accepted` or
`<name><TAB>refused`, in file order, and nothing else on stdout; it exits 0 when it ran every case,
whatever the verdicts, and 2 when it could not (a case it cannot read, a crash). The suite
compares the verdicts with `valid` and prints each difference. A runner reads the file from the
path it is given.

The three package runners are:

| Package | Runner | How it runs |
| --- | --- | --- |
| TypeScript (`parley-vous`) | `conformance/runners/ts-lines.ts` | `bun conformance/runners/ts-lines.ts <cases.jsonl>` |
| Rust (`parley-vous`) | `crates/parley-vous/examples/conformance_lines.rs` | `cargo run --quiet -p parley-vous --example conformance_lines -- <cases.jsonl>` |
| Python (`parley_vous`) | `conformance/runners/py_lines.py` | `python3 conformance/runners/py_lines.py <cases.jsonl>` (needs `wasmtime` and `PARLEY_VOUS_WASM_MODULE` or bundled core) |

`bats conformance/lines/lines.bats` runs all three against `conformance/lines/cases.jsonl`, verifies a deliberately flipped `valid` expectation fails every runner, and verifies each runner exits 2 on a missing input file.

**Limits are not cases.** A reader's limit (how deeply a line nests) is no rule of the line, so the
corpus holds only what every reader must read: the two `limits` cases, each 64 levels with the line's
own object counted, which every consumer accepts. A line beyond one reader's limit is neither valid
nor invalid but **unreadable by that reader**, an outcome the shape above (`valid`, a boolean)
cannot say without a field per reader, so those lines are not in the corpus: each reader tests its
own limit and what it reports, in its own tests. The TypeScript reader reads 127 levels and holds a
deeper line back as `line.beyond_reader_limit` (`packages/parley-vous/test/read/depth.test.ts`, also
5,000, 50,000 and 500,000 levels, which must never crash it); the Rust core reads 127 and reports a
JSON error beyond it (`crates/parley-vous-core/tests/messages_limits.rs`). Legacy Python
`parley_emit.py` and its `tests/test_line_vectors.py` were retired in favor of the thin
`parley_vous` adapter over the Rust core.

**Gaps are named, not hidden.** An implementation that gives a case another verdict than `valid`
names the case in its own test, with the reason; the reader and the writer pin none. Today the
Rust core pins none: its reader alone, through its scan and its validation against the shipped schemas, gives every case the file's verdict, and its generated types (wesley-parley-vous 0.1.0-alpha.2) refuse a `null` where the schema forbids it as well. A case that an implementation refuses although it is valid
is never pinned.

| Consumer | Where | What it runs |
| --- | --- | --- |
| The Rust core | `crates/parley-vous-core/tests/line_vectors.rs` | every case, through `read::scan_line` and then `messages::from_line` as `End` or `Error`; the pinned cases above |
| The Rust core's writer | `crates/parley-vous-core/tests/write_lines.rs` | every case, through `write::check_line`, the gate every line the writer writes passes; no pins |
| The TypeScript reader | `packages/parley-vous/test/read/line-vectors.test.ts` | every case, written to a receipt file and read with `readReceiptFile`; no pins |

`scripts/line-vectors.test.ts` checks the file against the spec's rule independently, then runs
each consumer with `PARLEY_VECTORS_REPORT` set to a file; each consumer appends
`<consumer><TAB><name><TAB><verdict><TAB><pinned>` for every case it ran, and the test requires
every case exactly once per consumer, with the file's verdict unless the consumer pinned it. A
consumer that stops running a case, or stops asserting, fails there.

## `locations/state-keys.jsonl`: the state key

One JSON object per line with three string fields: `name` (unique), `root` (a canonical repository root) and `key` (the 16 lowercase hex digits of the SHA-256 of `root` encoded as UTF-8, spec §5 step 4). The roots do not exist on any host, so each is its own canonical path and a writer or reader that is given it as its working directory derives that key. A runner gives each `root` to its implementation's state-directory function with `XDG_STATE_HOME` set to `/state` and expects `/state/parley-vous/<key>/receipts`.

| Consumer | Where |
| --- | --- |
| The Rust core | `crates/parley-vous-core/tests/location_vectors.rs` |
| The TypeScript writer and reader | `packages/parley-vous/test/read/locate.test.ts` (the writer through `bookkeepingFor`, the reader through `stateReceiptDir`) |

The vectors pin step 4 only. Legacy Python `parley_emit.py` and its `tests/test_state_keys.py` were retired in favor of the Rust core adapter. Steps 1 to 3 (the worktree root, canonicalisation, a failed probe) need a filesystem, and the core's tests for them are in `read_locate.rs`.

## `formats/cases.jsonl`: the eight string formats

The normative examples of spec §4.7. Each case is one string and one name, so a runner builds
nothing. No case uses a regular expression, and neither may an implementation.

| Field | Meaning |
| --- | --- |
| `name` | The case's name; unique; it begins with the format's name |
| `format` | One of `parley-vous-sha256`, `parley-vous-hex`, `parley-vous-code`, `parley-vous-startup-code`, `parley-vous-semver`, `parley-vous-absolute-path`, `parley-vous-relative-path`, `json-pointer` |
| `value` | The string under test, exactly. It is a JSON string, so a control character is escaped in the file |
| `valid` | Whether `value` has the format (a boolean) |

A format decides the string alone: `valid` says nothing of a field's `minLength` or of whether a
path exists. Every format has cases of both verdicts, and the edge cases the rules name: the empty
string, 63 and 65 characters, uppercase hex, a leading zero, an empty segment, a `.` and a `..`
segment, `//`, a trailing `/`, a control character and non-ASCII text. A name that is not one of the
seven has no verdict. The Rust core's `format` module runs every case
(`crates/parley-vous-core/tests/format_vectors.rs`); the legacy TypeScript and Python packages and the repository's tools check none of the six `parley-vous-*` formats (they accept any string under those names) and run none of these cases, until they become thin over the core (#243, #218). `json-pointer` is still checked by the writers and the TypeScript reader.

## `inv/key-order.jsonl`: the member order of the `inv` preimage

The Parley-vous `inv` derivation orders the members of every object in its preimage by their names
as sequences of unsigned UTF-16 code units, the property ordering of RFC 8785 §3.2.3, and writes the
preimage as UTF-8 (flyingrobots/parley-vous#339, the core's `inv` reference in
`crates/parley-vous-core/src/write/inv.rs`). Each case is a question with no inputs, so a runner
builds the preimage from four fields and needs no file.

| Field | Meaning |
| --- | --- |
| `name` | The case's name; unique. `the-fixed-vector` is the vector of #339 |
| `tool`, `v`, `command` | The question's tool, version and command |
| `resolved` | The `resolved` object as JSON text, its members in the order a tool might insert them |
| `preimage` | The preimage, exactly, without a newline: written by hand from the rule, not by any implementation |
| `inv` | The SHA-256 of `preimage`'s UTF-8 bytes, as 64 lowercase hex digits |

The cases hold only the integers 1 to 7, which every implementation spells alike, so they pin the
member order and nothing else: the core and the TypeScript writer still spell some other numbers
differently (#293), and these cases claim no more than that the two order members alike.

| Consumer | Where |
| --- | --- |
| The Rust core | `crates/parley-vous-core/tests/write_inv_order.rs` (`Question::inv`) |
| The TypeScript writer | `packages/parley-vous/test/write/inv-order.test.ts` (`canonical` for the bytes, `computeInv` for the digest) |

The legacy Python writer (`parley-emit-py`) orders by code point and runs none of these cases; that
is recorded against #218, its move to the core.
