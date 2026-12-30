# Changelog

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). This package is versioned
on its own; the spec and each message schema move separately (spec §4.4).

This package was two, `@flyingrobots/parley-emit` (the writer) and `@flyingrobots/parley-read`
(the reader), until flyingrobots/parley-vous#216. Their histories are kept below, under
[The former packages](#the-former-packages), one level down so that no release of either reads as
a release of `parley-vous`. `parley-vous` itself has not been released.

## [Unreleased]

## [0.5.0] — 2026-12-30

### Changed

- Lockstep `0.5.0` release shipping the frozen `2.0.0` schemas (`parley-vous.cache.hit`, `parley-vous.doctor.summary`, `parley-vous.end`, `parley-vous.history.transform`, `parley-vous.lens`, `parley-vous.query`, `parley-vous.redaction`) alongside all 21 frozen `1.0.0` snapshots for exact `(id, version)` multi-version validation (spec §4.5), updated `parley-vous-core` `0.5.0`, and version-scoped `2.0.0` lens validation rules.

## [0.4.0] — 2026-12-26

### Added

- Declared `"sideEffects": false` in `packages/parley-vous/package.json` and added clean-consumer packed-tarball verification (`scripts/check-installed-exports.mjs`) installing with `--omit=dev` from `npm pack --json` across `.` (Bun), `./write` (Bun and Node 22), `./read` (Bun), and external strict `tsc --noEmit`, with negative controls for missing `core/parley-vous.wasm` and missing `src/messages.generated.ts` (flyingrobots/parley-vous#685).

- Reader tests load runner receipts placed in an explicit project directory, including `parley_runner.*` records, and report missing history, truncated history lines and conflicting `(run, seq)` copies without changing native `.parley-vous/` placement. A truncated line and conflicting copies still leave `loss.bound` at `none` when the budget cuts nothing; that coverage claim is recorded for the Phase 0 ruling (flyingrobots/parley-vous#630).

- Added a Node-API binding for the Rust adapter’s held-directory filesystem operations (`darwin-arm64` and `linux-x64` prebuilt binaries) and installation checks for Node and Bun (flyingrobots/parley-vous#619). On other platforms, or when the binary is absent or fails its pinned SHA-256 check, the host falls back to path-based trust checks (`createsAnchored: false`).

- The internal npm adapter can start a prepared invocation with its bundled WebAssembly core, run a JavaScript handler, capture console calls and exceptions, and settle late inputs. The public writer uses the same core session for ordinary and interactive invocations. The Node and Bun hosts use the native directory binding for all held-directory operations (receipt placement, retention, and shared history) when available (flyingrobots/parley-vous#243).

- `mainInteractive` routes terminal-bound protocol streams to private files while an application uses its controlling terminal for display, keys, and resize. The packed `parley-vous/write` export includes a Node 22 JavaScript entry (flyingrobots/parley-vous#360).

- **The generated message types, as `Messages`** (flyingrobots/parley-vous#120). `parley-vous`, `parley-vous/write` and `parley-vous/read` export `Messages`, the protocol's message types generated from the SDL (`src/messages.generated.ts`): one type per message and `Messages.Line`, their union. Leaving out a required field, naming the wrong `event` or `_schema`, or putting `null` where a schema forbids it is a compile error (`test/messages.types.test.ts`, run by `bun run typecheck`). Types only: nothing is checked at run time that was not before.

- **`ToolSpec.humanVerbatim`: `--human` can write exactly what a tool's renderer returns**
  (flyingrobots/parley-vous#235). With `humanVerbatim: true`, a string the `human` renderer returns
  is written as it is: no newline is added, and `""` writes nothing. A renderer that returns `""`
  for a failed `end` drops the `end: status N; receipt at …` note, and takes on telling the human that the run failed and where its receipt is: the `end` line it is handed carries `status`, `receipt` and `redacted`. Nothing separates a returned string from the next line on that stream, stdout or stderr, so a string without a final newline runs into it. `null` is still the default
  rendering. The option defaults to `false`, and no existing tool's output changes.

### Changed

- `validator(schemas)` now checks the caller-supplied `schemas` for a record's exact `(id, version)` pair before falling back to `unvalidated` with `why: "tool_owned"`, so tool-owned records are validated with the same format and big-integer handling as protocol records when their schema is supplied (flyingrobots/parley-vous#624). Tool records without a supplied schema for that exact pair still return `unvalidated` with `why: "tool_owned"`.

- `packages/parley-vous/src/` now type-checks under `exactOptionalPropertyTypes` and `noPropertyAccessFromIndexSignature` without changing runtime behavior. Added `packages/parley-vous/tsconfig.src.json` and a strict consumer fixture (`packages/parley-vous/test/consumer-strict/`) checked by `bun run typecheck` in CI (flyingrobots/parley-vous#625).
- `src/schemas.ts` is re-synced from the repository drafts: the package now ships nineteen, adding `parley-vous.doctor.violation` 1.0.0 and `parley-vous.doctor.summary` 1.0.0 (flyingrobots/parley-vous#436). Both are drafts under Unreleased.

- The minimum supported Bun version (`engines.bun`) is now `>=1.2.5`. Earlier 1.2.x releases hit upstream runtime regressions when running the package: Linux x64 JSC WebAssembly out-of-bounds traps in 1.2.0–1.2.2 (`oven-sh/bun#17146`), a `Buffer.prototype.indexOf(number, byteOffset)` regression in 1.2.3 (`oven-sh/bun#17555`), and a JSC RegExp alternation regression in 1.2.4 (`oven-sh/bun#17766`) (flyingrobots/parley-vous#243).

- **The reader's eligibility ruling is named for reuse, not replay** (flyingrobots/parley-vous#568, RFC 0001 C6). The type `Replay` is `ReuseEligibility`; `Bundle.replay` and `BundleRuling.replay` are `reuse`; the drill-down step's detail member `replay_unavailable` is `reuse_unavailable`; the generated bridge type `OpenedReplay` is `OpenedReuseEligibility`, with its `OpenedBundle` member `reuse`. The ruling, its reasons and the reason codes are unchanged. Two user-visible messages change: the `sidecar.missing` and `sidecar.digest_mismatch` defect messages now end "the bundle is unavailable for reuse" where they said "for replay". Breaking for a caller of this unreleased package; no alias is kept.

- Directly constructed writers and handlers now share the Rust writer. Standalone ranking and folding use the same event identities as recorded reads. Tree digests refuse symbolic links, and history cleanup preserves recent and active segments. Writer refusal `TypeError`s now report the core bridge refusal code and JSON Pointer (with the structured refusal attached on `.outcome`) (flyingrobots/parley-vous#243).

- A declared file left to settlement without `readInput`, `input` or `inputUnreadable` now emits the `input.digested_at_end` warning to the receipt and stderr unless opted out via `InputDecl.digestAtEnd` (no warning) or `run.digestAtEnd(path)` (receipt-only warning) (flyingrobots/parley-vous#333, flyingrobots/parley-vous#243).

- `loadReceipts`, `readReceiptFile` and `readHistorySegment` now use the shared core. If a receipt contains malformed JSON followed by a valid zero-status `end`, the run reports termination and `reuse.unavailable` is true with the reason `line.quarantined`. Earlier package versions reported reuse available in this case.

- Receipt heads and command discovery declare the repository and state-fallback bookkeeping scopes, plus an explicit `append` for the selected receipt directory. Both outputs use the same scopes when a run relocates.

- A tool that catches a refusal for an event name containing a declared secret can continue writing other records. The public writer reports `output.record_withheld` and ends with status 4. Earlier versions could return 0. If a resolved field would expose a secret in the receipt head's redaction pointer, the writer abandons the run after bootstrap with status 4, before the head reaches the receipt or history.

- History projections preserve the returned order of body members and scan the actual stream bytes for declared secrets. The shared writer always places `event`, `t`, `seq` and `run` before the body, including integer-like member names. Earlier npm versions could write these names ahead of `event` under JavaScript property ordering.
- When a history transform throws, `history.transform_failed` names the sequence and transform. The exception message is private to the callback. A transform can explicitly return a structured refusal to supply a diagnostic.

- An integer exceeding the 4096-digit limit in an emitted record or its receipt-only fields now follows the shared writer’s delivery rule. The writer reports `output.record_withheld` and ends with status 4 even if the handler catches the exception. Previously a caught TypeError allowed status 0, and an uncaught one ended with status 2. A nonfinite JavaScript number is refused at serialization, before delivery.

- History retention preserves an expired daily segment when its filesystem modification time is within 24 hours of the live segment. This lets a run continue writing after midnight. Earlier npm versions removed these files by their date alone.

- The public writer prints integer-valued payload numbers as plain decimal digits under the shared numeric corpus. For example, a JavaScript `Number.MAX_VALUE` previously appeared as `1.7976931348623157e+308` and now appears as `17976931348623157` followed by 292 zeros. Both spellings carry the same JSON decimal value. Noninteger values such as `5e-324` retain their exact shortest representation. The public `canonical` and `computeInv` helpers follow the same rule as the receipt. A historical `inv` computed with an integer in exponential notation differs from the current digest for that question, and existing receipts retain their original digest.

- Schema refusal pointers are available in the error line's `detail.at` or `detail.redacted` and the matching public exception. Earlier versions repeated pointers in the `problem` string. The writer now scrubs each pointer once and keeps it in those fields. For an unchecked record, the exception's `construct` carries a safe classification or `null` when the keyword would disclose caller-supplied schema text.

- Ordinary and interactive writers now report `output.record_unchecked` once per schema pair when they publish an unchanged record whose schema the core cannot evaluate. Redaction under such a schema withholds the record with `redaction.schema_unchecked`. This includes `pattern` schemas, even when JavaScript can evaluate the expression. The standalone `checkRecord` helper retains its ECMAScript pattern support (ADR 0002, flyingrobots/parley-vous#328).

- Discovery now refuses an undocumented tool-owned output with `startup.declaration_invalid` and status 3 (spec §4.2, flyingrobots/parley-vous#305). Previously, `edit --note -h` could emit a command description, warn that its success schema was unavailable, and exit 0. Supply the document on that emitted type. To pass a literal `-h` to the handler, use `edit -- --note -h`.

- **The package's message-shaped types are built from the generated ones** (flyingrobots/parley-vous#120). `InputDescriptor`, `SchemaRef` (both), the writer's `Effects` and `EmittedType`, the bookkeeping entry, and the reader's `Asker`, `Budget`, `QueryWindow`, `View`, `Outcome`, `UndeterminedReason`, `Droppable`, `LossBound`, `RecordRef`, `LensEntry`, `Loss`, `RunFold`, `RunSection` and `Digest` are now aliases of, or derived from, the generated types instead of declared by hand. The names and shapes are unchanged, with the reader's `readonly` kept; where the package's type is deliberately narrower than the message (a digest's `loss.folded`, `runs` and a fold's `stands_for` are always present), it says so. No behaviour changes.

- Source the reviewed credential shapes and matching from the shared detector package. Existing writer exports and refusal behavior are preserved (flyingrobots/parley-vous#253).

- The shipped schemas carry named `format`s in place of `pattern`s (spec §4.7). Default core-backed reads (`loadReceipts`, `readReceiptFile`, `readHistorySegment`, `queryReceipts`, `openRecords`) and core-backed runs validate all six `parley-vous-*` formats in the Rust core. The standalone TypeScript `validator()` and `checkRecord()` helpers (and reads given a custom `{ validate: validator() }`) do not decide those six names and accept any string under them.

- **BREAKING: the writer and the reader are one package, `parley-vous`**
  (flyingrobots/parley-vous#216). `@flyingrobots/parley-emit` is `parley-vous/write` and
  `@flyingrobots/parley-read` is `parley-vous/read`, each exporting what its former package
  exported, under the same names; the root, `parley-vous`, exports both. A consumer changes its
  dependency and its import specifiers, and nothing else. The names both subpaths carry are one
  value each: `SCHEMAS`, `SCHEMA_SOURCE`, `MAX_EXACT_DIGITS`, `exactJson` and `exactText`. The type
  `SchemaRef`, declared by each with the same shape, is the writer's at the root. The package is
  unscoped, Apache-2.0, starts at version 0.1.0 and depends on no other package here: the reader
  imports the writer from inside the package, where it depended on `@flyingrobots/parley-emit`
  `^0.5.0`.
- **One schema bundle, `src/schemas.ts`, written by one `scripts/sync-schemas.ts`**: the reader's
  rule, every message's top-level schema and every released snapshot of another version of the
  same message, pinned by commit and digest. The writer bundled the top-level schemas alone; the
  two sets are the same seventeen schemas today.
- **A read records under the package's identity**: the reader's own runs are `tool: "parley-vous"`
  at the package's version, where they were `parley-read` 0.3.0, and its missing-schema error and
  the writer's uncaught-failure remedy name `parley-vous`.

### Fixed

- **Strict inspection no longer keeps a path past this reader's depth limit** (flyingrobots/parley-vous#462). `inspect` copied the path of every loose number and built a pointer for every repeated name, including on a line nested far past the 127 levels this reader reads. Those copies grow with the square of the depth, before any depth check. It still walks the whole line and still reports the depth. It keeps a path or a pointer only while that path is within the limit. The live reader walks the line in the core. When a caller supplies a validator, that walk kept every non-integer spelling and copied the path to it, with the same square growth. It now copies a path only within the limit. A deeper custom spelling stays in a prefix tree. The reader asks the callback about those deeper places in batches, and rebuilds one deep path only for the call that asks about it. A call is handed at most `127 * 127` path segments, unless one path is itself longer, in which case that path is asked alone. A custom integer fraction nested past the limit is still quarantined. On a local build of this repair, a 2,000-level nest with a fraction at every level handed the widest live `integerPlaces` call 16,123 path segments, and a path of 2,001 segments still reached the callback. An 8,000-level validate read of the same shape returned `line.quarantined` and did not throw. A line at the limit is still one record, and a repeated name nested past the limit is still quarantined. A shallow line with no deep candidate uses the same batch limit. One line keeps the first three diagnostic pointers the validator names, and later batches are still asked so a deep path still reaches the callback. Once the validator has failed, the reader stops preparing later batches; the file read still returns that failure. The prefix tree finds a child by its segment rather than by scanning earlier siblings.

- **The number warning names only the runs whose lines hold a number this reader cannot represent** (flyingrobots/parley-vous#466). It counted those lines and then named every run the load held back, so a run held back only because a line was beyond the reader limit was named as if it held the number. The warning still counts the number lines, and `runs` and `runs_total` now name only the runs of those lines. The `read.beyond_reader_limit` warning likewise names only the runs of the lines beyond the reader limit.

- **A read whose load could not read a source no longer says nothing was lost** (flyingrobots/parley-vous#532). With an unreadable receipt or history segment in `load.defects`, a query wrote `loss: {"bound": "none", "excluded": 0}`, gave no warning and exited 0, because the loss was counted only from the records that loaded. Such a source has no readable `t`, so its records may be in any window. The lens now says `count-only` whenever `load.defects` is not empty, and `excluded` still counts only the records the reader saw. The read writes one `warning` on its own run, code `read.source_unreadable`, with `detail` `{sources, codes, runs, runs_total}`. The status stays 0. `digestFor` and `sufficientBytes` take a trailing `unread` argument, false by default. No schema moves: the spec defines no value for "evidence may be missing", and `count-only` is the closest existing value that does not claim completeness.

- **Every fallback to the state directory says why, in all its causes** (spec §5 "Say why", draft under Unreleased; flyingrobots/parley-vous#222). The writer explained only two causes of a `receipt.relocated` fallback (a user's ignore file and a declared secret in the path) and fell back without a word for the rest. It now writes the warning, with the core's causes and words and a `remedy_target`, for each: a secret in the name of any file it would create, a user's ignore file (no line `*`, a negation that can match `receipts`, a NUL), an ignore file that is a symbolic link, that cannot be read or cannot be made (the temporary file taken, no permission, no hard links), `.parley-vous` not a directory or unusable, `receipts` unusable, the receipt not creatable. The temporary ignore file is removed only when this run made it. Tests plant each cause (`relocation.test.ts` / `tests/test_relocation.py`), with a fixed run id so a file can be put at the receipt's own name.
- **A startup line names a placeholder run id when no id is free of a declared secret** (spec §3.2, draft under Unreleased; flyingrobots/parley-vous#222, owner's ruling of 2026-12-02). When every run id the writer tried carried a declared secret, the one `startup.failed` line named the last candidate in `run`, and the envelope is never redacted, so the secret was printed on stderr. It now names the public placeholder `00000000000000000000000000`, used even when a declared secret (`0`) occurs in it; every other startup failure keeps the run's own id. Tests: all candidates carry the secret (the clock is pinned and the secret is a piece of the id's time part) and the secret is on no stream; the secret `0`; the other startup failures.
- **`parley-vous/read` refuses a line that spec §1.5 calls invalid** (flyingrobots/parley-vous#256).
  It had taken the last value of a repeated member name (`"status":3,"status":0` read as a
  validated 0) and read `1.0` as `1` and `-0` as `0`. Now a line that repeats a member name at any
  depth, or writes `t`, `seq` or any integer field its shipped schema names with a fraction, an
  exponent or `-0`, is a `line.quarantined` defect (section `§1.5`), kept verbatim and never a
  record. A `t` or `seq` above 2^53-1 is `invalid` whatever the line's pair, including a pair this
  package ships no schema for and a tool's own. It runs every case of
  `conformance/lines/cases.jsonl` with no gap pinned.
- **A line nested without end no longer throws out of `readReceiptFile`** (flyingrobots/parley-vous#256).
  A clean line some 50,000 levels deep made it throw a stack overflow, at the base commit too. Depth
  is a limit of this reader and no rule of the line (spec §1.5): it reads 127 levels, above the 64
  the spec asks of every reader, and a deeper line is held back whole as `line.beyond_reader_limit`
  (section `§1.5`, not invalid, its run named so it is never folded), with a `read.beyond_reader_limit`
  warning from a query. A line of 128 to 20,000 levels was read before and is held back now.

#### Since `@flyingrobots/parley-emit` 0.5.0

##### Changed

- **BREAKING: every line is stamped with a `parley-vous.*` id at `1.0.0`** (flyingrobots/parley-vous#212,
  spec `0.3.0`). The writer stamps `parley-vous.run.bootstrap`, `parley-vous.receipt.head`,
  `parley-vous.error` and every other message it writes at 1.0.0 where it stamped `parley.*`, and
  the bundled `src/schemas.ts` holds the seventeen renamed schemas. A reader that matches on the
  old ids or versions no longer recognises the lines. The definitions are unchanged. The schemas
  are drafts, so this version cannot be released as stable until the next spec release freezes
  them. The writer is now `parley-vous/write` (flyingrobots/parley-vous#216).
- **BREAKING: receipts, the state directory and the environment variables are Parley-vous's**
  (flyingrobots/parley-vous#214, spec `0.3.0` §5, §5.2, §8). The writer puts a receipt under
  `.parley-vous/receipts/`, guarded by `.parley-vous/.gitignore`, and falls back to
  `$XDG_STATE_HOME/parley-vous/<repo-hash>/receipts/`, where it used `.parley/` and
  `$XDG_STATE_HOME/parley/`. The shared history stream's known directory is
  `$XDG_STATE_HOME/parley-vous/history`. The session comes from `PARLEY_VOUS_SESSION`, and the
  stream is configured by `PARLEY_VOUS_HISTORY` and `PARLEY_VOUS_HISTORY_DAYS`; the old
  `PARLEY_SESSION`, `PARLEY_HISTORY` and `PARLEY_HISTORY_DAYS` are not read. A tree input's
  digest skips `.parley-vous` directories, so a `.parley` directory is now content and a tree
  holding one has a different `inv`. Receipts an earlier version wrote stay where they are: move
  them, or read them with an earlier reader. The writer no longer appends to
  `$XDG_STATE_HOME/parley/history` or to a directory `PARLEY_HISTORY` names, and says nothing about
  either: a run with only the old configuration writes no stream. To keep one timeline, set
  `PARLEY_VOUS_HISTORY_DAYS` first if `PARLEY_HISTORY_DAYS` was set, since retention otherwise falls
  back to 14 daily segments and the next run deletes older ones; then set `PARLEY_VOUS_HISTORY` to
  the old directory, or move its segments to `$XDG_STATE_HOME/parley-vous/history`.

#### Since `@flyingrobots/parley-read` 0.3.0

##### Changed

- **BREAKING: the reader validates `parley-vous.*` lines, and a `parley.*` line is a tool's**
  (flyingrobots/parley-vous#212, spec `0.3.0`). The protocol prefix, `PROTOCOL_PREFIX`, is
  `parley-vous.`. A read records `parley-vous.query` 1.0.0 and answers with `parley-vous.lens`
  1.0.0. The bundled `src/schemas.ts` holds the seventeen renamed schemas and no longer the old
  `parley.query` and `parley.lens` 1.0.0 snapshots: a schema released under a `parley.*` id is not
  a version of any `parley-vous.*` message, so `scripts/sync-schemas.ts` copies a released
  snapshot only under a current message's id. A line a pre-rename writer stamped loads
  `unvalidated`. The schemas are drafts, so this version cannot be released as stable until the
  next spec release freezes them. The reader is now `parley-vous/read` (flyingrobots/parley-vous#216).
- **BREAKING: the reader looks for receipts where a Parley-vous writer puts them**
  (flyingrobots/parley-vous#214, spec `0.3.0` §5). The two locations are
  `.parley-vous/receipts/` under the working directory and
  `$XDG_STATE_HOME/parley-vous/<repo-hash>/receipts/`, where they were `.parley/receipts/` and
  `$XDG_STATE_HOME/parley/<repo-hash>/receipts/`. Receipts an earlier writer left in the old
  directories are not found.

### Fixed

- `scripts/sync-schemas.ts` runs on a repository with no `schemas/released/`, which is every
  checkout once the `parley.*` snapshots are deleted and until the first Parley-vous release
  (flyingrobots/parley-vous#213). It copies the top-level schemas; the bundled copy is unchanged.

### Known consequences of the rename

- A receipt written before the rename stamps `parley.*` ids, which are no longer the protocol's
  prefix, so the reader treats those records as a tool's: they load `unvalidated`, appear among a
  window's changes in `what-changed`, and a fold compares them as results. Receipts under the old
  `.parley/` directory are not found at all, since the reader looks under `.parley-vous/`. Nothing
  migrates them (Baker Street case 2026-11-28-parley-vous-pr228, F-6).

## The former packages

### `@flyingrobots/parley-emit`

#### [0.5.0] — 2026-11-24

This version is in the repository only: it is not tagged and not published. The heading is dated
because the repository's checks require a dated heading for the manifest's version.

The writer accepts a `bigint` in a payload and writes it as a JSON number of exact unquoted
digits, everywhere a record travels (flyingrobots/parley#171). Before, a record holding one threw
`TypeError: JSON.stringify cannot serialize BigInt.` and the run ended with `uncaught.exception`
and status 2, so a TypeScript tool had no exact numeric form for an integer beyond the safe range
(a 64-bit id) and had to round it or write a string. (In a process that had installed a `toJSON`
on `BigInt.prototype` it did not throw: the `bigint` was written as whatever that hook returned.
See the second breaking change below.)

**What does not change.** A record of plain JSON data (objects, arrays, strings, booleans, `null`
and finite numbers) is written with the bytes it had, and a `resolved` of plain JSON data keeps
its `inv`. `test/fixtures/inv-pinned.jsonl` holds 25 identities printed from the 0.4.0 source,
and a test requires this source to reproduce 24 of them. The twenty-fifth is withdrawn: a number
that is not finite, which is now refused.

**What breaks.** Seven things, each described under Changed or Fixed below:

1. **`NaN`, `Infinity` and `-Infinity` are refused** (flyingrobots/parley#177). A tool that emits
   one today gets a `TypeError` where it got a `null`.
2. **A `toJSON` on `BigInt.prototype` is never asked.** A process with the common polyfill
   (`BigInt.prototype.toJSON = function () { return this.toString(); }`) had its `bigint`s
   written as quoted strings by 0.4.0, with status 0. They are now written as numbers:
   `"id":"9007199254740993"` becomes `"id":9007199254740993`. Pass `String(id)` to keep a string.
3. **The `inv` moves for a `resolved` that is not plain data**: one holding a `Date` or another
   value with a `toJSON` hook, a boxed primitive, or a function or symbol as a member's value.
4. **A history transform is handed a `bigint`** for any integer the receipt writes beyond the
   safe range, including one the tool passed as a `number` (`2 ** 53`, `1e21`). A transform that
   does number arithmetic on such a field throws, and its line is withheld from the stream as
   `history.transform_failed`; the exit status does not change.
5. **A result whose event name carries a declared secret, and a page record that carries an
   `event`, are refused** with a `TypeError`.
6. **A `--human` renderer receives a copy**: one that relied on changing the record it was handed
   to change the receipt no longer does.
7. **A record with a secret present is written as the same record without one.** 0.4.0 wrote a
   `Date` or a boxed primitive as `{}` beside any secret, and dropped a member named `__proto__`.

##### Added

- **A `bigint` is written exactly**, on stdout, on stderr, in the receipt, in a sidecar and on the
  shared history stream: `9007199254740993n` is `9007199254740993`, never a quoted string and
  never with an `n`. Every sink's copy comes from one serialiser, and stdout and the receipt hold
  the same digits. A `bigint` inside the safe range is the same JSON number a number is: `5n` is
  `5`. It is accepted anywhere a record carries a value: a result, a page, a step's `detail`, a
  diagnostic's `detail`, `receiptExtra`, and `resolved`.
- **`exactText`**: the JSON text of plain data (what `parseExact` returned, or `plain` data built
  by hand), written with no `toJSON` hook asked, so nothing a process has installed on
  `Object.prototype` or `Array.prototype` changes it. `exactJson` takes a value as
  `JSON.stringify` would, hooks applied, and writes that.
- **`parseExact`, `exactJson`, `holdsExact`, `MAX_EXACT_DIGITS`, `UNREPRESENTABLE`** and the types
  `ExactParse` and `ExactValue` are exported. `exactJson(value)` is `JSON.stringify` with a
  `bigint` written as its digits. `parseExact(text)` reads JSON text with every number's value
  kept: an integer-valued number from -9007199254740991 to 9007199254740991 is a `number` however
  it is spelt (`5`, `5.0`, `5e0`, `1e3`), and outside that range it is a `bigint`, decided from
  the text (`9007199254740993.0`, `9.007199254740993e15`, `1e400`). A number that is not an
  integer is a `number` only when its decimal value equals that of the number's standard JSON
  serialisation (flyingrobots/parley#173): `0.1`, `0.10` and `1e-1` are accepted,
  `0.10000000000000001` is not. For a text holding a number it cannot hold, `parseExact` returns
  `ok: false` with the numbers as written, and never a rounded value. An integer of more than
  4,096 digits (`MAX_EXACT_DIGITS`, an implementation limit) is one of those. The reader
  imports these and has no copy of its own.
- **`inv` and `canonical`** write a `bigint` as its digits, so two questions that differ by one
  beyond the safe range have two identities. `resolved` may hold a `bigint`.
- **Redaction.** A `bigint` whose digits are a declared secret is replaced with `[redacted]`, as
  a number already was; one beside another redacted field is written exactly.
- **The post-redaction check and `checkRecord`.** A `bigint` is a JSON number and an integer.
  `type`, `const`, `enum`, `minimum`, `maximum`, `exclusiveMinimum` and `exclusiveMaximum` are
  decided for it by exact comparison, never on a converted double. One case cannot be decided: an
  integer beyond the safe range against a schema number that is itself beyond the safe range,
  which may be a rounded reading of the schema's text (`maximum: 18446744073709551615` loads as
  18446744073709551616). There `checkRecord` answers `unsupported`, and a record redaction
  changed is withheld as `redaction.schema_unchecked`, which means not checked and does not say
  the record was invalid.
- A shared numeric corpus, `conformance/numbers/` at the repository root: 50 JSON texts with the
  exact value and the emitted text of each. This package's suite runs every case through a real
  run, and the Python writer's suite runs the same file.

##### Changed

- **BREAKING: a number that is not finite is refused, never written as `null`**
  (flyingrobots/parley#177). Before, `NaN`, `Infinity` and `-Infinity` were written as `null` on
  stdout, in the receipt and in the canonical form `inv` is computed over, with no warning and
  status 0: `JSON.stringify`'s behaviour, inherited since 0.1.0. A receipt then stated a `null`
  the tool never handed over, and two questions whose `resolved` differed only in `NaN` against
  `null` shared one `inv`. Now, at any depth, behind a `toJSON` hook or boxed:
  - an emitting call throws `TypeError` before a `seq` is taken, so nothing is written and no
    gap is left; uncaught in the handler it is `uncaught.exception` and status 2, as in
    `parley_emit.py`, which has always refused these;
  - `resolved` holding one is `startup.arguments_invalid`, status 3;
  - a history transform's body holding one is withheld as `history.transform_invalid`;
  - `canonical` and `computeInv` throw `TypeError`.

  The refusal is of what the serialiser would write and nothing else: a hook is called with its
  key, a field a hook leaves out is not read, and properties hung on a boxed primitive or a
  function are not read. A value whose own `toJSON` returns `null`, such as an invalid `Date`,
  is still `null`: that is what the value says of itself. A boxed primitive is recognised by
  what it holds, so one made in another realm (a `vm` context) is its primitive too, here and in
  redaction; before, redaction with a secret present wrote such a box as `{}`. This holds on Bun
  1.2.0 as well, where `node:util`'s `types.isBigIntObject` does not recognise a boxed `bigint`
  from another realm and the writer asks the value directly. To migrate, decide what the tool means: leave the field out,
  write `null` yourself, or carry the value as a string.
- **BREAKING for an `inv`: `resolved` is identified as it is written** (review of
  flyingrobots/parley#181). `resolved` is taken once as the serialiser would write it (`toJSON`
  applied, a boxed primitive as its primitive, no member for a function), and the head, the scrub
  and `inv` all use that one form; `canonical` does the same for any value. Before, `inv` was
  computed over the object's own keys while the head wrote the hook's result, so a `Date` in
  `resolved` was `{}` to `inv`: two questions with different dates shared one identity, and a
  reader could not recompute the `inv` from the head. The `inv` moves for a `resolved` that holds
  a value with a `toJSON` hook, a boxed primitive, or a function or symbol as a member's value.
  It does not move for plain JSON data: the 24 pinned identities are unchanged. A `resolved` that
  is not an object once written (a resolver that returns a `Date`) is `startup.arguments_invalid`;
  the head's schema never allowed it.
- A startup refusal over `resolved` closes the history stream the run had opened; before, the
  descriptor stayed open for the life of the process.
- **A history transform is handed exact values.** The receipt line is parsed with `parseExact`
  before the transform runs, and its result is written with `exactJson`. A transform therefore
  receives a `bigint` for any integer the receipt writes beyond the safe range, including one the
  tool passed as a number: `2 ** 53` and `1e21` arrive as `9007199254740992n` and `10n ** 21n`,
  where 0.4.0 handed over numbers. A transform that does arithmetic on such a field with a number
  now throws, and the line is withheld as `history.transform_failed`. The stream copy of `1e21`
  after a transform is `1000000000000000000000`, the same value as the receipt's `1e+21`. A
  transform may return a `bigint`; 0.4.0 withheld such a line as `history.transform_failed`.
- **A `bigint` of more than 4,096 digits is refused**: the emitting call throws `TypeError`
  before a `seq` is taken and nothing is written, `resolved` holding one is
  `startup.arguments_invalid` (exit 3), and a transform's body holding one is withheld as
  `history.transform_invalid`. The writer does not write a number its own parser could not read
  back. Carry such a value as a string.
- `run.end` refuses a `bigint` status with a `TypeError` that says so. `seq`, `t` and `status`
  stay numbers.
- Captured console output of an object holding a `bigint` keeps its JSON form with exact digits,
  where it was `[object Object]`.
- A new warning code, `history.number_unrepresentable`: receipt text holding a number the writer
  cannot hold exactly is not handed to a transform and not appended past it. No emission writes
  such text; the code exists so that a rounded value cannot reach a transform by a path nobody
  has found.

##### Fixed

- **A declared secret that only a `toJSON` hook returns is now replaced** (flyingrobots/parley#178).
  PRIVACY. With a secret present, the scrub copied each object from its own keys. An object's own
  `toJSON` was copied across with them and called by the serialiser after the scrub, and an
  inherited one was lost, so the secret a hook returned was never looked at: `{ url: new URL(...) }`
  with the secret in the URL, or `{ token: { toJSON: () => secret } }`, was written to stdout and
  the receipt with status 0. Measured on the published 0.4.0 from npm, and present by inspection
  in every earlier version. What is scrubbed is now what is written: a hooked value is scrubbed
  as what its hook returns, once, and a boxed primitive as its primitive.
- **A `Date`, or another value whose JSON form is inherited, is no longer written as `{}` when a
  secret is present** (flyingrobots/parley#178). The same copy dropped an inherited `toJSON` and
  unboxed nothing, so with any secret supplied `new Date(0)` was written as `{}` and
  `new Number(5)` as `{}`, where a run with no secret wrote `"1970-01-01T00:00:00.000Z"` and `5`.
  A record now says the same thing with a secret present as without.
- **PRIVACY: a history transform could put a declared secret on the shared stream when the
  secret holds a character JSON escapes** (review case 2026-11-25): a quote, a backslash, a
  newline or another control character, so a PEM key or a password with `"` in it. The guard
  behind `history.transform_unredacted` searched the body's JSON text for the secret, and there
  those characters are escaped, so it was never found; the line was appended with no warning and
  status 0. Present in 0.4.0 and earlier. The guard now looks where the scrub looks, in the
  body's values and keys, and in the text as well. The receipt, stdout and stderr were not
  affected. The text search is wider than the scrub for numbers: a number the transform changed
  or added whose digits contain a declared secret is withheld here, though in a record the scrub
  replaces a number only when its whole decimal form is the secret. Since flyingrobots/parley#186
  (below) an occurrence inside a leaf or member name the transform left as the receipt line had
  it, at the same place, is the line's own and does not withhold the line; everything else in the
  body's text is still searched.
- **PRIVACY: a history transform could put a declared secret on the shared stream when the
  secret runs from the body into the envelope beside it** (Baker Street case
  2026-11-27-parley-pr199-r2; flyingrobots/parley#199). The guard behind
  `history.transform_unredacted` searched the body's text, never the line as written, which
  also holds the envelope. A declared value holding JSON punctuation, such as `x","_schema` or
  `x","event`, could be completed by a member the transform added beside `_schema` or ahead of
  `event`; the line was appended with no warning and status 0. Present in 0.2.0, 0.2.1, 0.2.2,
  0.2.3, 0.2.4, 0.3.0 and 0.4.0, each confirmed by running both cases against that tag's source;
  0.1.0 has no history transform and is not affected. The guard now searches the whole line as
  it would be written, envelope included. The receipt, stdout and stderr were not affected.
- **A payload is read once** (review case 2026-11-25). The writer takes one snapshot of a payload
  as it would be written (`plain`: hooks applied, boxes opened, functions gone) before it is
  refused, scrubbed, checked or given a `seq`, and every sink is written from that snapshot by a
  serialiser that asks no hook. Before, the guard, the scrub and two serialisers each read the
  payload by their own rules, and with no secret present each sink read it again. So a `NaN`
  behind some hook shapes was written as `null` when a `bigint` sat beside it, a hook that
  answered differently the second time defeated the refusal, and a serialiser's throw came after
  a `seq` was taken and left a gap. Now a `toJSON` hook or a getter is called once per emission
  whatever the sinks, the same bytes are written with a `bigint` or a secret beside a value as
  without, and a record that contains itself is a `TypeError` before a `seq` is taken.
- **A `toJSON` on `BigInt.prototype` is never asked**, by the serialiser, the scrub or `inv`
  (review case 2026-11-25). A `bigint` is its exact digits whatever the process has installed.
  This removes the limit recorded on 2026-11-25 as flyingrobots/parley#180, where a `bigint` a
  payload hook returned was written through that prototype hook after the scrub. A boxed
  `bigint` is asked only for a `toJSON` of its own.
- **PRIVACY: three more ways a declared secret could be written, each present in 0.4.0 and
  earlier** (fresh review pass, case 2026-11-25):
  - *A secret that JSON escapes, in text the writer itself encodes.* Captured console output of
    an object (`console.log({ key })`) and a transform's refusal quoted in a warning are encoded
    as JSON text by the writer and then scrubbed as text, where a quote, a backslash or a newline
    in the secret is escaped and the secret was not found. The escaped spelling of each declared
    value is now a declared value too.
  - *A result's event name.* The event name is envelope and is never scrubbed, so
    `run.result({ event: secret })` wrote it. A tool's record whose event name carries a declared
    value is now refused with a `TypeError` before a `seq` is taken, as a session id is refused.
    `run.page` refuses a record that carries an `event` of its own; before, that `event`, of any
    type, replaced `page` on a line stamped `parley.page`.
  - *A history transform's name, and a thrown error's `stack` that is not text.* The name was
    written unscrubbed on the stream's opening line; it is scrubbed like any other text of the
    tool's. An error whose `stack` is an object was recorded under `detail.stack`, where
    members named `name`, `code` or `id` are not scrubbed; a `stack` is now recorded only when
    it is a string.
- **`inv` is the identity of `resolved` as the head writes it when a secret is a piece of the
  text `[redacted]`.** The head scrubbed `resolved` a second time, which rewrote the marker
  itself (`x-[[redacted]acted]-y`), so the head stated a `resolved` that was not the preimage of
  its `inv`. Present in 0.4.0. `resolved` is scrubbed once.
- **A `--human` renderer is handed a copy of the record.** It was handed the object the receipt
  and the stream were then written from, so a renderer that sorted an array in place, or
  assigned to its argument, changed what they held after every check, and one that set `status`
  on the `end` line changed the recorded status. Present in 0.4.0.
- A diagnostic passed to `warning` or `error` is read once, so the `code` that is checked is the
  `code` that is written; its getters were read twice.
- A `bigint` is its digits whatever the process has put on `BigInt.prototype`: `toString` and
  `valueOf` there are not asked either. (A `valueOf` installed before this package is loaded
  still opens a boxed `bigint`; a primitive is unaffected.)
- An injected clock (`MainOptions.now`) is believed only when it answers with a time a run id can
  hold: an integer number of milliseconds from 0 to 2^48-1 (in the year 10889). Any other answer,
  and a throw, is not believed and the system clock's reading is used, at startup and after
  (flyingrobots/parley#189). Each reading is judged on its own and replaced without notice, so a
  clock that is a time only sometimes gives a run whose run id and `t` values come from both
  clocks. The rule decides the run id, every `t`, the history stream's day file and both
  retentions, and `Run` holds a clock handed to it directly to the same rule. `main` now returns
  a status for each case below. Where it rejected after it had begun capturing the console, the
  console stayed captured for the rest of the process and an empty receipt file was left behind.
  Before, in 0.4.0, `main` and `Run` used each reading as given:
  - a clock returning `NaN` or `Infinity` put `"t":null` on every line and `undefined` ten times in
    the run id and the receipt's file name; with the history stream on, `main` rejected with
    `RangeError`;
  - a negative or fractional reading was written as every line's `t`, against its schema, and set
    the run id's time (`-1` as 0, `1.5` as 1); a string was written as every `t` as a string, and
    with the history stream on `main` rejected with `RangeError`; a `bigint` made `main` reject
    with `TypeError`;
  - a reading of 2^48 or later gave a run id that is not a ULID (from 2^50 its time wraps to the
    start), and above 8.64e15 with the history stream on `main` rejected with `RangeError`;
  - a clock that throws made `main` reject with the clock's error and write no `startup.failed`,
    unless the run had already started, when it ended with status 4.
- Stream retention never deletes the segment the run itself holds open. The day file is chosen
  from one reading of the clock and retention decides from a later one, so a clock whose readings
  changed between the two (believed, then refused, or the reverse) could make the open segment
  look expired and delete it, losing the rest of the run's stream lines. `retainHistory` takes the
  segment to keep as a new optional last argument. The run's own receipt was already spared.
- Captured console output of a number that is not finite is its name (`NaN`, `Infinity`), as the
  console prints it; it was `null`. Inside a logged object it is still `null`: that text is the
  object's JSON form.
- **A history transform's line is no longer withheld as unredacted for a declared value the
  receipt line holds where the transform left it** (flyingrobots/parley#186, flyingrobots/parley#164). The
  guard withheld any line whose body matched a declared value, including one the writer's own line
  holds: with a secret equal to `false`, or to a field name such as `network`, an identity
  transform lost the head from the stream, and the warning said the writer "had already
  replaced" a value it had not. The guard now compares each member of the body with the receipt
  line's member at the same place: object members by name, array elements by index. A leaf with
  the same JSON text as the line's leaf at that place, and a member name the line's object there
  also has, is unchanged: the line's own. The whole JSON text of the line as it would be written is searched for every declared value in every spelling the writer recognises (JSON-escaped
  included), structure included, and now the envelope too (the PRIVACY entry above). An occurrence is excused only when it lies wholly inside the
  text of one unchanged leaf or member name. So a place that held a declared value may hold only
  that value afterwards, and no occurrence elsewhere in the line covers a new one. Any other
  occurrence withholds the line: in a changed or added leaf, member or element; across several of
  them and the structure between them; across a changed piece and the unchanged text beside it;
  or at a joint between unchanged members that a dropped member or a new order brought together.
  Changed strings, added member names and added subtrees are also searched as the scrub looks, by
  their raw values and keys. A declared value holding JSON punctuation (`","`) that spans
  structure in the receipt line itself is not inside one leaf or name, so that line is withheld
  even by an identity transform: as before for a span within the body, and now also for one
  that runs from the body into the envelope. A value moved to another place is withheld. An array element that
  an earlier element's removal shifted to another index counts as changed, so it is withheld when
  it carries a declared value, the line's own included (flyingrobots/parley#205). The warning says
  the body carries a declared value outside the leaves and member names the transform left as the
  receipt line had them.
- **A member named `__proto__` is no longer dropped when a secret is present.** The scrub's copy
  assigned it, which set the copy's prototype instead of a member; so a record relayed from
  parsed JSON lost it beside any secret, and two `resolved` values differing only there shared
  an `inv`. Present in 0.4.0 and earlier.
- A function in a payload is scrubbed as the serialiser would write it: one with a `toJSON` hook
  as what the hook returns, and one without, or one a hook returned, as nothing. Nothing callable
  is left in the scrubbed copy for the serialiser to call afterwards.

##### Not changed, and stated

- `retain`'s reads of another receipt's first and last line use `JSON.parse`: they read `event`
  and `tool`, which are strings, and no number.
- A schema document that itself holds a `bigint` bound is outside the checker's subset
  (`maximum that is not a number`), so a redacted record under it is `redaction.schema_unchecked`.

#### [0.4.0] — 2026-11-24

The writer no longer publishes a record that redaction made invalid under its declared schema
(flyingrobots/parley#131, spec §5.3). **A run that used to end with status 0 and an invalid line
now ends with status 4 and a structured error**, which is the point of the change. **BREAKING for a tool whose declared schema uses a keyword outside the writer's checker:** any
redaction in a record of that type now withholds the record, with status 4, even when the
redacted record would still have been valid (flyingrobots/parley#144; the second entry under
Fixed).

An upgrade from 0.2.4, the last version npm serves, also takes the 0.3.0 changes, one of which is
marked BREAKING there.

The schemas it ships are released: `parley.query` and `parley.lens` are the 1.1.0 that spec
`0.2.1` released (the root `CHANGELOG.md`), in place of 1.0.0, pinned to the commit of that release.
The writer stamps neither message, so no emitted line changes.

##### Fixed

- **A record redaction made invalid is never published.** When a result's integer field equalled
  a declared secret, the writer replaced it with the string `[redacted]`, published the record
  under its original schema and ended with status 0; a string field with a `pattern`, an `enum`,
  a `format` or a length bound broke the same way, and so did a tool's own `error` whose `code` or
  typed field the secret landed in. A tool's record in which the scrub replaced something is now
  validated, as stdout or stderr and the receipt would each receive it (`receiptExtra` included),
  against the schema document for its declared pair, before any copy is written and before a
  `seq` is taken. When the redaction made it invalid, nothing of the record is written anywhere
  and the counter has no gap. The writer emits one `error` with the code
  `redaction.schema_conflict`, whose `problem` and `detail` (`{schema: {id, version}, at,
  redacted}`) name each field by JSON Pointer and the schema pair. It carries no value, no text
  from the checker and no part of the schema. The call throws `ParleyRedactionConflict`, which
  `main` does not report a second time, and the run ends with status 4 whatever the handler
  passes to `end`, by the mechanism a sink failure uses.
- **BREAKING for a tool whose declared schema uses a keyword outside the writer's checker: any
  redaction in a record of that type now withholds the record** (spec §5.3, decided on
  flyingrobots/parley#144). The trigger, exactly: the scrub replaced
  something in a record the tool emitted, and the schema document declared for its pair uses any
  keyword the checker does not evaluate (`format: "date-time"`, `multipleOf`, `uniqueItems`, a
  `$ref`, even an empty `$defs`). The record is withheld even when the redacted record would
  still have been valid, for example a token inside an unconstrained string. Before, the writer
  skipped the check and published such a record with status 0, which is how
  `"value":"[redacted]"` went out under a schema requiring an integer. Now nothing of it is
  written, no `seq` is taken, one `error` with the code `redaction.schema_unchecked` and `detail`
  `{schema: {id, version}, redacted}` is reported, the call throws `ParleyRedactionUnchecked` and
  the run ends with status 4. The code means **not checked**: it does not say the record was
  invalid, and no secret was exposed, since the value was replaced first. The construct the
  checker could not evaluate is part of the schema, so it is on the exception (`construct`) and
  never on the line.
- The two remedies: keep the declared schema within the keywords the checker evaluates, which
  [the README lists](README.md#a-record-redaction-made-invalid), or keep declared secrets out of emitted records. Deleting
  the `schema` document from the declaration removes the refusal **and** the check together (the
  spec's exemption for a program that holds no schema document), so it is not a fix.
- Scope, stated: only a record the scrub changed is checked. A record that was already
  invalid in the same way and a record of a type declared with no `schema` document, which spec
  §5.3 exempts, are written as before. Writer-built records (the head, `end`,
  `redaction`, `sidecar`, `receipt.inputs`, discovery lines, the writer's own warnings and its
  redaction errors) are never checked. They stay valid because their scrub is narrower, and this
  is exactly what it leaves alone: the envelope; field names; numbers and booleans; the strings
  under `sha256`, `inv`, `tool`, `v`, `name`, `id`, `version`, `code`, `op` and `error`; the
  head's `redacted` object, written as built; and a `schema` line's document. Every other string
  in a writer-built record is scrubbed (the next entry).
- `run.error` marks the run as having reported an error once the line is out, not before, so an
  error the writer refused does not count as reported.
- **A schema the checker cannot evaluate is `redaction.schema_unchecked`, whatever makes it
  unevaluable** (spec §5.3). The rule above held for a keyword outside the subset. A `pattern`
  the engine could not compile, or a keyword whose value had the wrong shape (`enum: 5`), threw
  out of `checkRecord` instead, and the run ended with `uncaught.exception` and status 2. Now
  each is the checker's `unsupported` result: a keyword whose value has the wrong shape; a
  `pattern` the runtime rejects as ECMAScript with the `u` flag; and a `pattern` with an
  inline-flag group (`(?i)`, `(?i:…)`), which engines differ on. A redacted record under such a
  schema is withheld with status 4, a record the scrub did not change is written as before, and
  a history projection under one is `history.transform_uncheckable`. `checkRecord` no longer
  throws for any schema document. **Changed with it:** a pattern is compiled with the `u` flag
  only, as JSON Schema reads it; one that compiled only without it, such as `\-` outside a
  class, used to be evaluated and is now unevaluable.
- The two writers can differ on which schemas they can evaluate, and each refuses what it cannot.
  This writer evaluates `\p{Lu}`, a named group, a back-reference and a lookbehind of any width,
  which the Python writer reports as `redaction.schema_unchecked`. Where both evaluate a schema
  they give the same verdict; a test compares them over 96 patterns and 51 malformed or
  well-formed keywords.
- **The protocol's own words in a writer-built record are never scrubbed** (spec §5.3). With
  a declared secret whose value was `create` or `delete`, `--help` and `--schema` published a
  `parley.command` line whose `effects.bookkeeping[].op` had become `[redacted]`, which the
  released schema rejects, with exit status 0. The same coincidence reached further: a secret
  equal to a field name (`paths`, `tool`, `status`, `op`, `inputs`) renamed that field in the
  bootstrap line, the head, `end` or a discovery line; `input` or `unreadable` broke the `error`
  token of `receipt.inputs`; and a secret equal to a recorded JSON Pointer broke the head's
  `redacted.resolved`. Now a writer-built record keeps its field names, a bookkeeping `op`, an
  input's `error` token and the head's `redacted` pointers whatever the secret is. They are
  public words of the protocol, so nothing a tool supplied is exposed; a secret's value is
  still replaced wherever it is the tool's data, in those same records. Every line of every run
  under 46 such secrets, with `--help`, `--schema` and an ordinary command, validates against
  its released snapshot.
- `run.inputUnreadable(path, code)` records `input.unreadable` in place of a `code` that carries a
  declared secret value, since a code is never scrubbed. The `schema.unavailable` warning of
  discovery is writer-built, as the writer's other warnings are.
- Not changed, and stated: an input's `role` is the tool's declaration and is scrubbed, so the
  secret `stdin` gives a `role` of `[redacted]`, which its schema accepts.
- **A record the writer raises on its own account is writer-built, and `main` always ends the
  run** (flyingrobots/parley#161, spec §3.3, §5.3). `uncaught.exception`, the retention and
  history-retention steps, the projection step and the captured-console step travelled as a
  tool's records do, so a declared secret equal to one of their field names renamed the field
  and the redaction check refused the record. With `--token decision` or `because` a run that
  captured a console line lost the step and ended with status 4, and a run that triggered
  retention rejected with no `end`, since that call was outside any handler; with `remedy`,
  `detail` or `stack` the record was published with that key renamed to `[redacted]`. With
  `--token code`, `problem` or `uncaught.exception` and a handler that threw, the report threw
  `ParleyRedactionConflict` from inside `main`'s own catch block: `main` rejected, and the last
  line on stdout was the bootstrap line. Now those records are emitted through `writerError`
  and `writerStep`: their field names and the writer's own `code` stay, and every string in
  them is still scrubbed, the exception's name, message and stack, a captured line and a file
  name included. A step or error the tool emits is unchanged: it is the tool's record, scrubbed
  in full and checked, so `run.step` under `--token decision` is still withheld with status 4.
- **`main` never rejects once the receipt is reserved.** Everything after that point runs
  under one handler. A failure of the writer's own is a new `error`, code
  `uncaught.writer_failure`, with status 2, as the Python writer already reports it; before, it
  was a rejected promise and no `end`. When the report of a failure cannot itself be built or
  written (a thrown value that throws when it is described), the run still ends, with status 4:
  the run failed and the error that says why could not be written, which spec §3.4 gives to 4,
  not to the 2 of a failure that was reported.
- **The redaction exceptions carry what the published line carries, never the secret.** When a
  declared secret was the name of a required property, the scrub renamed the key, the checker
  reported the property it then missed by its JSON Pointer, and `ParleyRedactionConflict` carried
  that pointer, which is the secret, in `pointers` and in its message, while the error line
  showed `/[redacted]`. The READMEs called both safe to log. With a secret holding `/` or `~`
  the line itself carried the pointer's escaped form of it (`a~1b` for `a/b`). Now each pointer
  is scrubbed token by token, as the key it stands for, before it goes anywhere, and the
  exception's message and `pointers` (and `ParleyRedactionUnchecked`'s `redacted`) are the
  line's `problem` and `detail`, scrubbed as the line is. The receipt records the replacement in
  the error line with `redaction` events, as before.
- **A `.parley/.gitignore` negation the writer cannot evaluate exactly counts as one that
  matches** (spec §5.2). The check for a negation that can re-include `receipts/` read a bracket
  expression holding a POSIX class, such as `![[:alpha:]]eceipts`, as a different pattern, read
  `![^]]eceipts` as one that cannot match, and compared a line holding a NUL byte whole where git
  stops at the NUL. With `*` and `!*.jsonl` beside any of those, the receipt stayed under
  `.parley/receipts/` and `git add` staged it. The rule now, the same in the TypeScript and the
  Python writer: a line holding a NUL byte, and a negation holding an inner `/`, a backslash, any
  character outside printable ASCII, or a bracket expression that is unterminated or holds `[:`,
  `[=` or `[.`, is not evaluated and sends the receipt to the state directory with the
  `receipt.relocated` warning. Everything else is matched as git's wildmatch reads one path
  component, ignoring case. This relocates for a few lines git would not match (`!receipts`
  followed by a tab, `!receiptſ`), which is the direction the spec asks for. The cases run real
  git as the oracle.

##### Added

- `ParleyRedactionConflict` (with `schema` and `pointers`), `REDACTION_CONFLICT_CODE` and
  `run.redactionRefused`.
- `ParleyRedactionUnchecked`, a `ParleyRedactionConflict` with empty `pointers`, `redacted` and
  `construct`, and `REDACTION_UNCHECKED_CODE`.
- `checkRecord` returns `pointers` beside `errors` when a record fails: the JSON Pointer of each
  error, in the same order, and for a missing or disallowed property, that property. A key
  containing `/` or `~` is now escaped in the path an error names (RFC 6901).

##### Changed

- `src/schemas.ts` holds `parley.query` 1.1.0 and `parley.lens` 1.1.0 (flyingrobots/parley#133),
  as released with spec `0.2.1`, in place of 1.0.0. The writer stamps neither message, so no
  emitted line changes.

#### [0.3.0] — 2026-11-24

A declared file input can be read through the run, so the receipt records the bytes the tool read
(flyingrobots/parley#132), and a `receiptExtra` field can no longer contradict the record
(flyingrobots/parley#130). No change to the spec or to the schemas the package ships.

This version was tagged (`parley-emit-v0.3.0`) and has a GitHub release carrying its tarball. Its
npm version was staged by the release workflow; npm does not list it. 0.4.0 supersedes it.

##### Added

- **`run.readInput(path)`**. It reads a declared file input, returns the bytes as a `Buffer`, and
  records the SHA-256 of exactly those bytes, taken at the read. `receipt.inputs` and `inv` then
  describe what the tool consumed, whatever the file holds when the run ends. The path is resolved
  as the declaration is, against the run's `cwd` when relative. A file that cannot be read is
  recorded as `run.inputUnreadable` records it, and the file system's error is thrown. It throws
  `TypeError` for a path that is not a declared input, for a `stdin` or `tree` input, and after
  the inputs are settled.

##### Changed

- The README and the living reference present `run.readInput` as the way to read a declared file
  input, with a captured run of a tool that edits its input in place.

##### Fixed

- A tool that reads a declared file and then rewrites it had no single step that recorded the
  bytes it read: the writer digested the file when the handler finished, so the receipt and `inv`
  described the rewritten file. `run.readInput` is that step. **The default path is unchanged**: a
  declared file the tool does not read through the writer, and does not supply with `run.input`,
  is still digested when the inputs are finalised, and can describe bytes the tool did not read.
  The documentation now says so. A tool gets the fix by calling `run.readInput`.
- **A `receiptExtra` field can no longer contradict the record** (flyingrobots/parley#130).
  `run.result({ value: 1 }, schema, { value: 2 })` used to put `1` on stdout and `2` in the
  receipt under one `seq`, against spec §1.3 (copies agree on every field they share). The call now
  throws `TypeError` before either copy is written. Equal shared values are accepted and written
  from the record; receipt-only fields are unchanged. **BREAKING for a tool that relied on the
  overwrite**, which was already non-conforming.

#### [0.2.4] — 2026-11-23

No change to the library or the schemas it ships.

##### Fixed

- The release workflow's `sanity` job installs the pinned Wesley, as the checks workflow does. The
  suite fails under CI without it (flyingrobots/parley#118), so the `parley-emit-v0.2.3` tag
  stopped at `sanity` and nothing was released or staged. This is the first version staged on npm.

#### [0.2.3] — 2026-11-23

No change to the library or the schemas it ships. This version exists so that a tag carries the
new release workflow.

##### Changed

- **Releases are staged, then approved by the owner** (flyingrobots/parley#85). The release
  workflow runs `npm stage publish` in place of `npm publish`: the npm trusted publisher is allowed
  to stage and nothing else, and a version becomes installable only when the owner approves it with
  two-factor authentication. 0.2.0, 0.2.1 and 0.2.2 never reached npm for that reason.

#### [0.2.2] — 2026-11-22

Retention's rule for a receipt that may still be being written is now the spec's (§5.1,
flyingrobots/parley#112). The behaviour and the schemas it ships are unchanged.

##### Changed

- **No lock protocol: an incomplete receipt is exempt from retention until it has gone unmodified
  for 24 hours.** This is the decision on flyingrobots/parley#112. A receipt whose last line is not
  `end` is kept, and a complete receipt is deleted in its place. Past 24 hours with no write, its
  run is treated as crashed. A complete receipt cannot be appended to (§3.3), so deleting it races
  no writer. The window that remains is accepted: a run silent for over a day that appends while
  retention deletes its receipt loses it. New injected-clock tests pin each case (PE-16d to PE-16f).

#### [0.2.1] — 2026-11-22

Fixes for findings raised on the vendored Python writer in flyingrobots/taskalisk#71 that hold for
this writer too. The schemas it ships are unchanged.

##### Added

- **`run.inputUnreadable(path, code?)`** (flyingrobots/parley#110). It records that the program
  could not read a declared input, as `{"path", "error": "input.unreadable"}` with no digest, so
  `inv` is omitted as spec §2.2 requires. Before this, the writer read the path itself at
  finalisation, so a file that appeared after the program failed to read it got a digest and an
  `inv` for bytes the program never saw. It throws for a path that is not a declared input and
  after the inputs are settled; `run.input` after it supplies bytes again.

##### Fixed

- **A `.parley/.gitignore` negation that can re-include `receipts/` sends the receipt to the state
  directory** (flyingrobots/parley#109, spec §5.2). A file of `*`, `!receipts/` and `!receipts/**`
  used to be accepted, and its receipts were left where `git add` stages them. The
  `receipt.relocated` warning names the negation. A pattern the check cannot evaluate (an inner
  `/`, a backslash) is taken to match, and a negation that cannot match, such as `!keep`, still
  stores in the repository.
- **`--schema` and `--help` publish schema documents as declared** (flyingrobots/parley#111, spec
  §5.3). A declared secret whose value occurred in a document, such as `object`, used to rewrite it
  (`"type": "[redacted]"`) under the original `id` and `version`. Every other discovery field is
  still scrubbed.
- **Retention re-reads a receipt's age at the decision** (flyingrobots/parley#112). It used the
  mtime from the directory scan, so a receipt silent for over a day whose run appended after the
  scan could be deleted. The writer now skips the unlink when the receipt's size or mtime moved
  since the decision. This narrows the window without closing it; the issue stays open for a lock.

#### [0.2.0] — 2026-11-22

The schemas this version ships are the released versions of the repository's first schema release,
spec `0.2.0` in the root `CHANGELOG.md`, byte for byte (`src/schemas.ts` records the commit and
each digest); no schema version is released by this package release (spec §4.5).

**Upgrading from 0.1.0**, the three changes marked BREAKING below, in brief: the command is now
the first argument once the writer's flags are set aside, so a flag before the command is
`startup.unknown_command`; `--` now ends the writer's flags and is removed; and `<command> --help`
now lists `parley.startup.failed@1.0.0` beside `parley.error@2.0.0`.

##### Changed

- **BREAKING for a caller that puts a writer flag after `--`: `--` now ends the writer's flags**
  (flyingrobots/parley#103). The writer used to remove every argument equal to one of its own
  flags (`--human`, `--humanize`, `--dry-run`, `--schema`, `--help`, `-h`) wherever it stood, so a
  tool flag whose value had one of those texts lost it and switched the writer's behaviour
  (`edit --note -h` became `--help` discovery and the tool never saw `-h`). Now the writer's flags
  are recognised only before the first `--`; that `--` is removed and every argument after it
  reaches `resolved`, `inputs` and the handler untouched, so `edit -- --note -h` gives the tool
  `["--note", "-h"]`. Before a `--` nothing changes: `edit --note -h` is still discovery, by a
  stated rule. A `--` used to reach the tool; the first one no longer does, and `edit -- --dry-run`
  is no longer a dry run. Nothing after `--` is ever the command. The Python writer follows the
  same rule.
- **BREAKING for a caller that names a flag before the command: the command is now the first
  argument once the writer's flags are set aside, and only that one argument is removed**
  (flyingrobots/parley#101). The writer used to take the first argument anywhere that named a
  command and remove every argument with the command's text, so a flag value equal to a command
  name was lost (`edit --reason edit` gave the tool `["--reason"]`) or chosen as the command
  (`--reason plan edit` ran `plan`). Now `edit --reason edit` gives `["--reason", "edit"]`, and in
  a tool with more than one command a first argument that names none is
  `startup.unknown_command`, exit 3, so `--verbose edit` must be written `edit --verbose`. The
  writer's own flags are still recognised anywhere before the first `--` (flyingrobots/parley#103).
  A tool with one command may still omit its name. The Python writer follows the same rule.
- **BREAKING for a consumer that pins its discovery output: `<command> --help` now lists
  `parley.startup.failed@1.0.0` beside `parley.error@2.0.0`** (flyingrobots/parley#92, spec §4.2).
  A command that declares no `errors` now has the default `[parley.error, parley.startup.failed]`,
  so its `command` line's `emits` and its `schema` lines gain one entry each, after
  `parley.error`. Every command can produce a startup failure, and §4.2 asks `--help` for every
  error type a call can produce. The Python writer already did this. Under `--schema`, the
  schema-line inventory already carried `parley.startup.failed@1.0.0` and is unchanged, but each
  `command` record's `emits` list gains `parley.startup.failed@1.0.0` when the command omits
  `errors`. A command that declares `errors` still replaces the default, so name both types in that
  list. No line shape and no schema version moved, but a test that pins the exact list of `--help`
  schemas, as `flyingrobots/footprint`'s OUT-10b does, or pins `--schema` `command` records fails
  on upgrade until its expectation gains the new entry.
- `examples/count.ts` checks its arguments in `resolved`, before the bootstrap line, so an argument
  it does not take is `startup.arguments_invalid`, exit 3, with no receipt. This is the spec's
  preferred side of the boundary decided on flyingrobots/parley#91 (§3.2), and it is what
  `count.py` does. A call with no arguments resolves exactly as before, so its `inv` is unchanged.
- `src/schemas.ts` re-synced for a change to the draft `parley.lens` 1.0.0: an optional `runs`
  section, and `code` in place of `outcome` on each named record (flyingrobots/parley#83). The
  writer's behaviour is unchanged and no version moved; discovery serves the updated draft.
- `src/schemas.ts` re-synced for a change to the draft `parley.lens` 1.0.0: optional `event`, `t`
  and `outcome` on each named record (flyingrobots/parley#77). The writer's behaviour is unchanged
  and no version moved; discovery serves the updated draft.
- `src/schemas.ts` re-synced for a change to the draft `parley.query` 1.0.0: an optional `records`
  field for a drill-down (flyingrobots/parley#51). The writer's behaviour is unchanged and no
  version moved; discovery serves the updated draft.

- The `code` of a diagnostic **the writer itself raises** is no longer scrubbed. It is the
  writer's own stable identifier, like a schema id or a command's name, and replacing part of it
  put a line on the stream that no longer validated against `parley.warning` or `parley.error` —
  which is the one thing redaction must not do. `receipt.relocated`, `human.renderer_failed`,
  `sink.write_failed`, `sink.sidecar_failed` and the two `history.*` warnings are affected; a
  tool's own `run.warning` and `run.error` are not writer-built and their `code` is scrubbed
  exactly as before. `startup.failed` already behaved this way, scrubbing only its `problem`.
  Found by review of flyingrobots/parley#3, where a secret that is a substring of `history`
  reached it. (flyingrobots/parley#3)

- `src/schemas.ts` re-synced from the repository drafts: the package now ships sixteen, adding
  `parley.query` 1.0.0 and `parley.lens` 1.0.0 for the reader's query record and result lens
  (flyingrobots/parley#46). `--schema` serves the drafts at the newly pinned commit; this moves no
  schema version and no package version of its own (spec §4.5).

##### Fixed

- Retention counts and expires only this tool's receipts (flyingrobots/parley#75): a bundle is
  this tool's when its first line is a `receipt.head` naming it. Other tools' receipts, a
  reader's included, are never counted or deleted, and an unreadable or headless file is left
  alone. Behaviour change for a directory shared with a reader: the tool now keeps `count` of its
  own receipts rather than `count` in all. The decision's text says "of this tool's receipts".

##### Added

- **A built-in that refuses a suspected secret** (flyingrobots/parley#60). `refuseSuspectedSecrets(patterns?)`
  is a history transform that withholds any line whose body matches one of ten documented token
  shapes, and raises one `history.suspected_secret` warning naming the withheld `seq`, the shape
  and a JSON Pointer — never the matched text.

  ```ts
  await main(tool, argv, handler, { history: { transform: refuseSuspectedSecrets() } });
  ```

  It refuses; it never rewrites. A false positive costs one withheld stream line and never a
  changed value in the receipt. The shapes ship as data in `src/transforms/secret-patterns.ts`,
  each with a name, a regex source and one line of rationale: AWS access key ids, GitHub tokens of
  six prefixes, GitHub fine-grained PATs, Slack tokens, Google API keys, PEM private-key headers,
  JWTs, `Bearer` values, npm tokens and Stripe live keys. Every one is anchored and length-bounded,
  every one has a positive and a negative sample, and the test walks the shipped list, so a new
  entry without samples fails. String values are scanned recursively; the five envelope fields are
  not, and neither are object keys. The limits are stated in the README: an unlisted shape passes,
  a token split across two values passes, a token used as a key passes, and a legitimate value that
  matches is withheld. The head is not exempt and is the likeliest line to match, because it echoes
  `argv` and `resolved` (§5): an undeclared token on the command line withholds the whole head, so
  that stream copy has no head and the gap is reported like any other. The warning names a JSON
  Pointer only when the pointer does not itself match a shape, since a pointer is built from the
  record's keys and a key can be a token too. The exit status never moves (§6.1).

  New exports: `refuseSuspectedSecrets`, `findSuspectedSecret`, `SUSPECTED_SECRET_CODE`,
  `SECRET_PATTERNS`, the types `SecretPattern` and `SuspectedSecret`.

- **A transform may refuse, not only withhold** (flyingrobots/parley#60). `refuse(code, problem, remedy?)`
  returns a typed refusal: the writer withholds the line and raises one warning carrying that
  `code`, `problem` and `remedy`, on stderr and in the receipt, leaving the exit status alone. The
  four enforcement rules of flyingrobots/parley#57 are unchanged, and the writer still owns the
  namespace: a `code` that is not spec §6's shape, or an empty `problem`, is
  `history.transform_failed`, and a `code` carrying a declared secret value is
  `history.transform_unredacted`, because a diagnostic's `code` is the one string §5.3 does not
  scrub. `HistoryTransform` widens to allow a `HistoryRefusal` return; returning a record or
  nothing behaves exactly as before. New exports: `refuse`, `isHistoryRefusal` and the type
  `HistoryRefusal`.

- **A user-defined transform on the history sink** (flyingrobots/parley#57). The stream copy of a
  run can be a projection of the receipt copy rather than the whole of it. Configure it in code:

  ```ts
  await main(tool, argv, handler, { history: { transform, name: "drop-step-detail" } });
  ```

  `MainOptions.history` now takes a sink, `null`, or `{ sink?, transform?, name? }`; the two older
  forms behave exactly as before. The transform is handed the parsed record the receipt already
  holds — redacted, as §5.3 left it — and returns a record to put on the stream or nothing to
  withhold the line. There is no environment variable naming a module to execute, deliberately.

  The writer enforces the contract around it, so nothing the transform does can put an invalid
  line or a changed envelope on the shared timeline: `event`, `t`, `seq`, `run` and `_schema` are
  taken off whatever it returns and the receipt line's are put back (§1.3); the returned body is
  re-validated against the schema for its exact advertised pair (§4.5), this package's drafts plus
  the schema the tool declared on the emitted or error type (§4.2); and four conditions withhold
  the line and raise one warning naming the withheld `seq`, on stderr and in the receipt, without
  touching the exit status (§6.1): `history.transform_failed` (it threw),
  `history.transform_invalid` (the body no longer validates), `history.transform_unredacted` (the
  body carries a declared secret value the writer had already replaced) and
  `history.transform_uncheckable` (no schema document for the exact pair, or one outside the
  subset the checker implements).

  The stream copy of a projected run opens with a **`parley.history.transform` 1.0.0** line naming
  the transform and the SHA-256 of its source text as the runtime renders it. It reaches the
  stream alone, so it takes a `seq` the receipt has no line at, and the receipt accounts for that
  gap as a `receipt.step`. A run with no transform configured has no opening line, no step and no
  difference in any byte; a transform with no stream configured is equally inert.

  New: `src/check.ts` with `checkRecord` and `schemaSubsetGap`, a bounded JSON Schema checker — this package has no
  runtime dependencies, so re-validation is implemented here for the constructs the protocol's own
  schemas use, and it reports a keyword it does not implement instead of ignoring it. The subset
  check walks the whole schema document before any record is checked, so a construct nested under
  a property that record happens not to carry cannot slip past; a test asserts every shipped draft
  is inside the subset. New exports from `src/history.ts`:
  `historyProjection`, `transformDigest`, `transformName`, `isHistorySink`, and the types
  `HistoryTransform`, `HistoryConfig`, `HistoryProjection`. `Run` grows `declareProjection`,
  `noteProjection` and `withheldFromHistory`.

  Three decisions the README states under its own heading so the owner can overrule each: a line
  the writer cannot re-validate is withheld rather than passed through; the receipt records the
  `seq` the opening line took; and a transform may withhold `end`, so a copy on the stream can
  end without one.

- `src/schemas.ts` re-synced from the repository drafts: the package now ships seventeen, adding
  `parley.history.transform` 1.0.0, so `--schema` serves it like any other writer-owned type.

- **`declaredProjection(values)`, a built-in history transform** (flyingrobots/parley#59): the
  same §5.3 scrubber the receipt's own redaction uses, applied to the stream copy's body with a
  second declared set — longest value first, keys renamed, the envelope never touched, nor the
  writer's own identity scalars (`DIGEST_KEYS`, now exported from `src/run.ts`) on a writer-built
  record it might also be handed — found in self-review: without it, a declared value that
  coincided with the tool's own name would silently rename `tool` on the stream's head, since that
  field carries no pattern a validator would reject a corrupted value by. An empty declared set
  returns `undefined` rather than an identity function, so no `parley.history.transform` line is
  ever written for it; the transform's name on the stream is always the literal
  `declaredProjection` and its digest never discloses what was declared, since the digest is of
  the function's source text and the values only ever reach it as a closed-over variable. New
  export from `src/transforms/declared.ts`, re-exported from `src/index.ts`.

- The shared history stream (spec §8, informative): an opt-in second sink that receives the bytes
  of the local receipt, so one timeline spans tools, repositories, agents and people. Opt in with
  `PARLEY_HISTORY` naming a directory, or by creating `$XDG_STATE_HOME/parley/history` once;
  `PARLEY_HISTORY=off` switches it off even then. A run with no stream configured is unchanged in
  every byte: no `paths.history` on the bootstrap line, no history bookkeeping on the head, no
  file, no warning, no difference in exit status. New exports in `src/history.ts`:
  `resolveHistory`, `openHistory`, `isHistoryFailure`, `writeWholeLine`, `retainHistory`,
  `historyBookkeeping`, `segmentName`, `historyDays`, `HISTORY_ENV`, `HISTORY_DAYS_ENV`,
  `HISTORY_DEFAULT_DAYS`; `MainOptions.history` takes a sink or `null` beside `stdout` and
  `stderr`. No message schema moves and no message type is added: `paths` is already open and
  documents that a program may add paths of its own, and segment retention is recorded with
  `parley.receipt.step`. (flyingrobots/parley#3)

  The two decisions flyingrobots/parley#3 left open, implemented behind a recommendation the
  package README states under its own heading so the owner can overrule either:

  - **Scope and expiry.** One stream per user per machine, written as dated daily segments
    (`2026-11-22.jsonl`, UTC), keeping `PARLEY_HISTORY_DAYS` of them, today's included, default
    14. Expiry unlinks whole segments and never rewrites, because an append-only file with
    concurrent writers cannot be rewritten safely; with `days` at least 1 today's segment is
    never a candidate. Recorded as a `receipt.step`, skipped on `--dry-run`.
  - **Redaction.** None of the stream's own. The sink is handed the same string the receipt was
    handed, after §5.3 has replaced every declared secret, so a credential cannot reach the
    stream unless it reached the receipt first. Reach is protected instead of content: the
    directory is `0700`, segments are `0600`, a record stored as a sidecar reaches the stream as
    its `sidecar` event and never as its stored bytes, and nothing is sent anywhere. An
    undeclared secret is as exposed in the stream as in the receipt, for longer, which the README
    says plainly.

  Appending is `O_APPEND` with one whole line per write, so concurrent writers cannot split each
  other's lines; a write that reports fewer bytes is abandoned rather than continued, since
  continuing would interleave. A stream that cannot be opened is one `history.unavailable`
  warning and a failed append is one `history.write_failed` warning: never an error, never a sink
  failure, never a different exit status, because the dependency runs one way.

  The stream's own path gets the rule the receipt's path already had: one carrying a declared
  secret value is never chosen, since the bootstrap line prints it. The receipt has nowhere else
  to go and fails startup; the stream yields with one `history.unavailable` warning and the run
  carries on without it. The literal field name `history` is checked the same way, because a
  secret that is a substring of it would rename the key the line prints.

  `PARLEY_HISTORY_DAYS` is an integer from 1 to `HISTORY_MAX_DAYS` (36,500); anything else falls
  back to 14. A window wide enough that its own start date is not a date would have thrown out of
  `main` after the head was written, where nothing could catch it, and a retention window is not
  worth failing a run over.

#### [0.1.0] — 2026-11-22

The schemas this version ships are the repository drafts at the commit recorded in
`src/schemas.ts`; no schema version is released by this package release (spec §4.5).

##### Added

- `defineTool` and `main`: a tool declares its commands, effects, secrets, emitted types and
  retention; `main` turns argv and a handler into a conforming run and returns the exit status.
- `Run`: `result`, `page`, `step`, `warning`, `error`, `input`, `finaliseInputs`, `end`; one
  sequence across stdout, stderr and the receipt; sidecars over 65,536 bytes; redaction of declared
  secrets with `redaction` events; `ParleyClosed` after `end`.
- Receipt location with repository hygiene and the state-directory fallback; retention by count;
  `--dry-run`; `--schema` and `--help` as runs; `--human`; console capture; the top-level handler.
- `inv` as documented in the README; `ulid` run ids.
- The fourteen draft schemas at the pinned commit, with a test that they match the repository.

##### Changed

- After the review of the first candidate: declared secrets of every command count on every path,
  the `end` record is scrubbed, the envelope and digests never are, and a run id or receipt path
  that would carry a secret is never chosen; the `inv` preimage takes redacted input descriptors;
  a throw before the bootstrap line is `startup.arguments_invalid`; the head is never a sidecar
  and a bootstrap sink failure is reported after it; a sidecar failure keeps the receipt usable;
  envelope keys from the tool are refused; `end(0)` after an error is refused; retention deletes
  only completed bundles; every `console` function is captured; tree inputs skip `.parley` and
  honour `exclude`; absolute input paths resolve; the ignore file is linked into place whole; the
  state directory's retention is declared; console capture starts before the tool's resolvers run;
  a failing renderer is one warning; a throw during discovery is an error line; an uncaught
  throw's stack stays in the receipt; a failed `end` in `--human` mode names the receipt. From the
  blind pass over the repaired head: the default descriptor sinks retry a full pipe and continue a
  partial write; numbers, booleans and object keys are redacted; the longest secret is replaced
  first, and the writer's own scalars and the public identity in writer-built records (tool, command and schema names and versions, discovery lines included) are never scrubbed; a secret in the
  session is `startup.secret_in_identity`; a sidecar that cannot be written is kept inline.

### `@flyingrobots/parley-read`

#### [0.3.0] — 2026-11-24

A breaking change to what a load returns: an integer beyond JavaScript's safe-integer range is a
`bigint` (flyingrobots/parley#159). It emits and reads the same schema versions as 0.2.0. The
date is the day the change was written, as the repository's checks require a dated heading for
the version `package.json` names; the version is not tagged or published by this change.

##### Changed

- **BREAKING: a value in a returned record can be a `bigint`** (flyingrobots/parley#159). A
  caller receives one exactly when a receipt line, or a sidecar's contents, holds an
  integer-valued JSON number outside JavaScript's safe-integer range, −9007199254740991 to
  9007199254740991, at any depth and however it is spelt: `9007199254740992`,
  `9007199254740993.0`, `9.007199254740993e15`, `1e400`. That is always a `bigint`, even where a
  double could hold it, so neighbouring large ids never alternate types. An integer-valued number
  inside the range (`9007199254740991`, `5.0`, `1e3`) and every non-integral number the reader
  can hold are `number`s, and a string of digits stays a string. `ExactValue` is the type.

  **A non-integral number the reader cannot hold is no longer returned at all**, which is
  breaking too: its line is held back, its run does not fold and cannot be replayed from the
  bundle (under Fixed below). `0.10000000000000001`, as C's `%.17g` prints 0.1, is one.

  **`JSON.stringify` throws on a record that holds one.** Migrating a caller that serialises
  records (illustrative):

  ```ts
  // 0.2.0
  const text = JSON.stringify(loaded.record);
  // 0.3.0
  import { exactJson } from "@flyingrobots/parley-read";
  const text = exactJson(loaded.record); // {"value":9007199254740993}: exact, unquoted digits
  ```

  `exactJson` is `JSON.stringify` byte for byte for a value that holds no `bigint`. A consumer
  downstream that parses its text with an ordinary `JSON.parse` loses the precision again.
  Arithmetic and comparison on such a value are `bigint` arithmetic: `typeof value === "bigint"`
  is the test. `LoadedRecord.t` and `Bundle.status` stay `number | null` and are null for a value
  beyond the range; the record itself holds it exactly.
- **BREAKING: a record of a shipped schema that holds such an integer is validated with its
  exact value**, never as the nearest double, which is what 0.2.0 validated. The parts of the
  record that hold no `bigint` go to the schema validator unchanged; the path to the integer is
  evaluated by the reader. One conclusive failure is `invalid`: an `end.status` of
  `9007199254740993` is over the schema's `maximum`, and an unrelated `bigint` hides no ordinary
  failure beside it. Every applicable constraint decided is `validated`. A constraint that could
  not be decided (a `$ref`, a numeric `format`, a keyword the reader does not implement, a schema
  constant itself beyond the safe range) leaves the record `partial` with
  `why: "number_undecided"` and a `record.number_undecided` defect. The living reference lists
  both sides exactly (RD-121, flyingrobots/parley#172).
- **BREAKING: a line whose `seq` is beyond 9007199254740991 is rejected**, held back as below. In
  0.2.0 it was placed at the nearest double's `seq`. A `t` beyond the range leaves the record
  undated; an `end.status` beyond it is a status other than zero.
- The dependency on `@flyingrobots/parley-emit` is `^0.5.0`. It was widened to
  `^0.4.0 || ^0.5.0` on the way (flyingrobots/parley#171); the reader now takes its exact parser
  and serialiser from the writer and writes a `bigint` through it, so it requires the writer that
  has them.
- A run section whose head's `resolved` holds such an integer **carries it**, whole and exact, on
  the `parley.lens` line that is written. The section's size, the line and the byte budget are
  measured on the text written (`exactJson`). `dropped` is unchanged in meaning: a `resolved` too
  large for the section is left out and named, and nothing else is. In 0.2.0 the section stated
  the nearest double. No schema's shape or version moves (RD-123).
- `answer.lines` on a read and a drill-down are parsed exactly, so a `bigint` the read wrote
  comes back as one.
- A read whose load held a line back writes one more line, the `warning` below, before its
  ranking step. A read over receipts that hold no such number writes exactly the lines it did.
- `recordBytes` measures a record by `exactJson`'s text.
- A load makes one more pass over each line's text. Two receipts of 200,002 lines were measured,
  on one machine, and the figures are not a claim about receipts in general: the median of seven
  loads was 24 to 31 ms higher on one whose results hold an exponent-form number and 7 to 93 ms
  higher on one of integers and short decimals only, against medians of 216 to 295 ms before. The
  workloads, the method and every figure are in the living reference.

- **Erratum to the 0.2.0 entry below.** Under "Two runs whose results differ no longer fold" it
  said results that differ only in an integer beyond 2^53 "still compare equal" and that such an
  integer "is not returned exactly". That was broader than the behaviour: they compared equal
  only when both parsed to one double, and an integer a double holds was returned exactly. The
  sentence now says "can still compare equal" and "may not be returned exactly", and names the
  range. A correction to the documentation of 0.2.0, not a change to what 0.2.0 does.

##### Fixed

- **A returned record holds the integers its receipt holds** (flyingrobots/parley#159). Receipt
  lines and sidecar contents were parsed by `JSON.parse`, which holds every number as a double, so
  in 0.2.0 an integer outside −(2^53)+1 to (2^53)−1 might not be returned exactly
  (`9007199254740993` came back as `9007199254740992`, `1e400` as `Infinity`), and two runs whose
  results differed only in such integers could compare equal and fold, which they did whenever
  both parsed to one double. The number was altered before validation, copy comparison, ranking
  and folding saw it. Copies of one `(run, seq)`, the least-projected-copy rule and the fold now
  compare by the exact value, so two different integers never compare equal and an integer equals
  itself written another way (RD-120). This fixes integer precision; a non-integral number is
  still a double.
- **A number the reader cannot hold is never returned rounded.** A non-integral number is a
  `number` only when its decimal value is the decimal value of that number's own JSON
  serialisation, so `0.1`, `0.10` and `1e-1` are one value (flyingrobots/parley#173). A line
  holding a non-integral decimal a double does not give back (`0.10000000000000001`,
  `0.1000000000000000055`, `1e-400`), or an integer of more
  than 4096 digits (`1e1000000000`, which is classified and never built; the cap is an
  implementation limit), or a `seq` beyond the
  range, is held back whole: kept verbatim as a `line.number_unrepresentable` quarantine naming
  its run, its `seq` and its line, and not a record. Its run never folds, the answer counts such
  lines, and the read reports one `read.number_unrepresentable` warning. A sidecar whose contents
  hold such a number is `number_unrepresentable`, is not restored, and makes the bundle
  unavailable for replay (RD-122). In 0.2.0 such a number was returned as the nearest double.
  The cost: a writer that prints doubles with seventeen significant digits, as C's `%.17g` does,
  has the spellings that fail the rule held back (`0.1` written `0.10000000000000001`), not every
  line it writes (`0.5` and `0.30000000000000004` load).

- **A run with a held-back line could still fold, and could still be offered for replay**
  (review case 2026-11-25, before any release):
  - `digestFor` and `foldRuns` refused to fold such a run only when the caller passed the new
    last argument. Called with 0.2.0's arguments, two runs whose held-back results stated
    different numbers folded into one. The loader now marks the run's records and the fold
    reads the mark.
  - `Bundle.replay` now says `unavailable: true` with the reason `line.number_unrepresentable`
    for such a run, as it already did for a sidecar holding such a number. In 0.2.0 the bundle
    was open to replay, with the number rounded. A writer that prints seventeen significant
    digits therefore costs its bundles replay as well as folding.
- **A `toJSON` on `BigInt.prototype` in the reading process changes nothing a read states.**
  With the common polyfill installed, the candidate's serialiser wrote a `bigint` as what that
  hook returned, so the fold's key and the lens text held a quoted or rounded integer and two
  runs differing beyond 2^53 folded again. `exactJson`, from `@flyingrobots/parley-emit` 0.5.0,
  never asks that hook (review case 2026-11-25).
- **Two more ways a run with an unreadable line was still treated as whole** (fresh review pass,
  case 2026-11-25, before any release):
  - A held-back line in one source did not hold its run back when that source held no other
    line of the run: a history segment whose only line of a run was one the reader could not
    read. The run's bundle, built from its other sources, had no defect, was open to replay, and
    its records carried no mark. A kept line now reaches the bundle of the run it names
    wherever it was read.
  - A line nested deeper than the exact parser can follow (tens of thousands of levels) that
    also held a number off the fast path was filed as `line.quarantined`, "JSON, but not an
    object", which was false, and its run folded and was open to replay. It is now held back as
    `line.number_unrepresentable`. Its run is read from the line's text, the top-level `run`
    member, by a scan that builds no value, so it is named correctly in a history segment that
    holds several runs. A line the reader could not read that names no run at all holds back
    every run of its file, since it could belong to any of them (flyingrobots/parley#187).
- **A read's comparisons ask no `toJSON` hook.** The reader serialises the records it parsed with
  `exactText`, from `@flyingrobots/parley-emit` 0.5.0, which asks nothing of `Array.prototype`,
  `Object.prototype` or `BigInt.prototype`. With `exactJson`, a `toJSON` a process had put on
  `Array.prototype` or `Object.prototype` was applied to parsed records, and one that mapped
  different values to one text made different results fold. `exactText` is re-exported.
- A record nested very deep no longer fails a read. The fold's key was built by a recursive walk
  that overflowed the stack, and the read ended with status 2; 0.2.0 used `JSON.stringify`, which
  does not. A run whose records are too deep to compare stands alone.
- The `line.number_unrepresentable` defect quotes at most forty characters of each number and
  says how long it is. It quoted the whole token, so a line holding a two-million-digit number
  made a two-million-character message beside the line kept in `raw`.

##### Added

- `exactJson(value)`, `ExactValue` and `MAX_EXACT_DIGITS`, re-exported from
  `@flyingrobots/parley-emit`, whose exact parser and serialiser the reader uses and holds no copy
  of; `heldBackRuns(load)`, `NUMBER_UNREPRESENTABLE` and `UNREPRESENTABLE_WARNING` (RD-123).
- The reader runs every case of the shared numeric corpus, `conformance/numbers` (RD-124), and a
  real tool's integers through real processes to its own emitted lines (RD-125).
- `DefectCode` gains `line.number_unrepresentable` (a quarantine code), `record.number_undecided`
  and `sidecar.number_unrepresentable`; `SidecarState` gains `number_unrepresentable`; `Defect`
  gains an optional `seq`; a `partial` validation gains an optional `why`; `QueryAnswer.counts`
  gains `unrepresentable`; `digestFor` and `foldRuns` take an optional last argument naming runs
  that never fold.
- `LoadedRecord` gains an optional `runHeldBack`, present and true on every record of a run the
  loader held a line back from. `foldRuns` and `digestFor` fold no run whose records carry it,
  so a caller composing them with 0.2.0's arguments needs to change nothing to be safe. The
  optional last argument remains, for a run none of whose records were handed over. A
  `LoadedRecord` built by hand has no mark.

#### [0.2.0] — 2026-11-24

A fold could hide a run whose result differed, and said only how many runs it stood for
(flyingrobots/parley#133). This version changes what folds, lets a read turn the fold off, and
names the folded runs. It emits `parley.query` and `parley.lens` at **1.1.0**, released with spec
`0.2.1` (the root `CHANGELOG.md`); it still reads 1.0.0 lines. The copies it ships are pinned to the
commit of that release, and carry the wording the pre-freeze review settled
(flyingrobots/parley#146): a 1.1.0 lens whose `stands_for` holds an empty string loads `invalid`
(RD-110h), and three tests hold sentences the descriptions state (RD-110i to RD-110k).

##### Fixed

- **Two runs whose results differ no longer fold**, with one known exception: results that differ
  only in integers outside −(2^53)+1 to (2^53)−1 can still compare equal, because a record is
  parsed into doubles, and such an integer may not be returned exactly (flyingrobots/parley#159;
  fixed in 0.3.0 above). The fold compared `inv`, the outcome, the
  `end` statuses, the diagnostic codes and `resolved`, and no result, so two successful runs of
  one invocation that answered 1 and 2 came back as one run with `folded: {others: 1}` under every
  view and every budget. Runs now fold only when every result record is equal too: the tool's own
  records, each `page`, each `sidecar`'s `bytes` and `sha256` and a read's own `lens`, in `seq`
  order, as canonical JSON without the envelope's `t`, `seq` and `run`, and a read's own `lens`
  also without its `session` and the `query` it names (RD-110a, RD-110b). The comparison is of
  the records the window holds, as every part of the fold is: a run only partly inside the window
  is compared by that part, so two runs whose records in the window agree fold even when their
  receipts differ outside it, and a wider window or `fold: false` shows them apart. That is
  unchanged behaviour, now pinned at both edges of a window, for two failed runs and for a run redacted after the
  window closes (RD-112),
  and `parley.lens` 1.1.0's `runs[].folded` description says it: as first written for this
  release it said two runs whose results differ "never stand for one another", which a window
  edge makes false. A section marks a run the window did not hold whole with `head:
  "not_in_window"` or `outcome: "undetermined"` and `reason: "no_end_in_window"`; a run the
  window shows to have failed carries neither when only its `end` is outside.
- **A tool's own `session` field is part of what the fold compares.** As first written for
  this version the comparison left out a top-level `session` from every record. `session` is
  identity only on the protocol lines whose schemas define it (spec §2.1), of which the fold
  compares one, a read's own `lens`; the writers do not refuse it in a tool's payload, so two runs of one invocation
  whose results were `{"session":"alice-login-1","value":1}` and
  `{"session":"bob-login-2","value":1}` came back as one section with `folded.others: 1`. A
  top-level `session` is now left out of a read's own `lens` alone, so two reads made in
  different sessions still fold, and it is compared on a tool's own record, a `page` and a
  decision record. A tool's own record that carries the event name `lens` is compared whole. A
  review of this release found it before anything was published; the sentence in `parley.lens`
  1.1.0's `runs[].folded` description that said so is corrected with it (RD-110l,
  flyingrobots/parley#146).
- **Runs that decided differently no longer fold under a view that states decisions.** When the
  view's surface holds them, the decision records must be equal as well: `receipt.step` under
  `how-it-decided` and `everything`, `cache.hit` under those and `what-ran` (RD-110c). The fold
  therefore depends on the view, and `loss.folded` can differ between two views of one window.
- The comments in `fold.ts` and `digest.ts` said the key held the run's "whole result". They now
  state the criterion, and what it leaves out: a diagnostic's text and the head's `argv`.

##### Added

- **`fold: false` on a read** turns the fold off: every run keeps its own records and the budget
  alone decides what the digest names. The `parley.query` records `fold` and the `parley.lens`
  echoes it, each only when the caller states it; it is part of the read's own `resolved` and so
  of its `inv`. A value that is not a boolean is refused with the new code `query.fold_invalid`,
  field `fold` (RD-110d, RD-110e). `QueryRequest`, `AcceptedQuery` and `Digest` gain `fold`.
- **A folded section names the runs it stands for**: `folded.stands_for`, the other runs' ids,
  most recent first, as many as `others`, so `openRecords` reaches their records (RD-110f).
  `RunFold` gains `stands_for`. The ids are never dropped and do not count against
  `RUN_SECTION_BYTES`; they are part of the line `budget.bytes` bounds, at 29 bytes a run
  (RD-110g).
- `foldRuns` takes the view as an optional third argument; without it only results are compared.
  `toolOwned` and `PROTOCOL_EVENTS` are exported from `rank.ts` for it, and `shipped(ref)` from
  `query.ts`.

##### Changed

- **A digest over the same history can name more runs than 0.1.x did**, because fewer runs fold,
  and a folded section is longer by its ids, so a `budget.bytes` that held a line may hold fewer
  records.
- **`RunFold.stands_for` is required.** A caller that builds a `RunFold` by hand to pass to
  `runSection` must supply it; `foldRuns` always does. `foldRuns`'s new third argument is optional,
  so existing calls compile and behave as a read with no view stated.
- `QUERY_SCHEMA` and `LENS_SCHEMA` are `1.1.0`. A consumer that validates this reader's lines
  against the exact pair needs those schemas.
- **The package ships nineteen schemas, not seventeen.** `bun run sync-schemas` copies the
  top-level file of each message and every released snapshot of another version, so
  `parley.query` and `parley.lens` 1.0.0 are shipped beside 1.1.0 and a read recorded by 0.1.x
  still loads `validated` rather than `partial` (RD-110h). The keys of `SCHEMA_SOURCE.files` for
  those two are `released/<id>/1.0.0.schema.json`.
- A read declares the schema documents of the types it emits itself, instead of leaving the
  writer to find them in its own copy: `@flyingrobots/parley-emit` 0.3.0 ships 1.0.0 of
  both messages and no 1.1.0.
- A read's own receipt records `v` `0.2.0`.
- The dependency on `@flyingrobots/parley-emit` is `^0.4.0`, up from `^0.3.0`, so the range admits
  the version in the repository (flyingrobots/parley#131). A read emits no record redaction can
  make invalid that it did not before; a record it would have published invalid is now refused by
  the writer, and the read ends with status 4. The writer's refusal of a record it cannot check
  (`redaction.schema_unchecked`, flyingrobots/parley#144) cannot reach a read's own `query` or
  `lens`: both are validated against schemas the writer ships, and a test holds every one of
  those inside its checker's subset.

#### [0.1.2] — 2026-11-24

No change to behaviour or to the schemas it ships. A read's own receipt records `v` `0.1.2`.
This version was never tagged or published: it has no tag, no GitHub release and no npm version,
and 0.2.0 carries its change.

##### Changed

- The dependency on `@flyingrobots/parley-emit` is `^0.3.0`, up from `^0.2.4`, so the range admits
  the version in the repository (flyingrobots/parley#132).

#### [0.1.1] — 2026-11-24

No change to behaviour or to the schemas it ships. A read's own receipt records `v` `0.1.1`.

##### Changed

- The dependency on `@flyingrobots/parley-emit` is `^0.2.4`, up from `^0.2.0`. 0.2.4 is the first
  0.2 version on npm; 0.2.0 to 0.2.3 exist as tags only, so the old range named versions no
  installer could resolve. An install of 0.1.0 already resolved to 0.2.4.
- First version released through the workflow: staged on npm by `release-parley-read.yml` and
  approved by the owner (flyingrobots/parley#85). 0.1.0 was published by hand.

#### [0.1.0] — 2026-11-22

The first public version. Its manifest declared a dependency on `@flyingrobots/parley-emit`
`^0.2.0`, though `0.2.0` was tagged and released on GitHub (`parley-emit-v0.2.0`) and never
reached npm; `parley-read` 0.1.0 was published on npm at `2026-11-24T01:01:49.941Z`, after
`@flyingrobots/parley-emit` 0.2.4 (`2026-11-24T00:41:22.671Z`), which is what the range resolved
to (see `0.1.1` above). The schemas it ships are the released versions of the repository's first
schema release, spec `0.2.0` in the root `CHANGELOG.md`, byte for byte (`src/schemas.ts` records the
commit and each digest); no schema version is released by this package release (spec §4.5).

##### Added

- **A run section carries the head's `resolved`** (flyingrobots/parley#90): the run's
  interpretation after defaults and environment, copied whole when it is an object, so a reader
  can tell which commits `HEAD~1..HEAD` was without opening the head. It is the first field
  dropped to fit `RUN_SECTION_BYTES` and is named in `dropped`. `RunSection` gains `resolved`.
  Runs whose heads' `resolved` differ no longer fold, even with one `inv` (RD-100g).

- **Runs of one invocation with one result are named once** (flyingrobots/parley#79). Before the
  bound is applied, `digestFor` folds the window's runs whose `inv`, outcome, `reason`, `end`
  status and error, warning and startup-failure codes are all equal into the most recent of
  them. That run's section carries `folded: {others, records}`, both counting the other runs only, so
  the section reads as "this run, plus `others` like it" (flyingrobots/parley#100; `RunFold.others`
  replaced `RunFold.runs`, which included the representative), and the lens's `loss` carries
  `folded`, how many of `excluded` the fold left out. A run with no `inv`, or a redacted run,
  never folds, and nothing folds when `digestFor` is given no outcomes. New exports: `foldRuns`
  and the types `Folding` and `RunFold`. `Digested` and `QueryAnswer.counts` gain `folded`,
  `runSection` takes the run's fold as a fourth argument, and `sufficientBytes` takes the fold's
  count as a fifth, default 0. On footprint's own 50 receipts a digest of 20 under `what-ran` now
  names 11 distinct invocations where it named 6 (`docs/topics/reader/cold-resume.md`).

- **A decline on budget grounds** (flyingrobots/parley#71). `budget.ms` is a deadline for the
  whole read, read on `opts.clock` (default `MONOTONIC`, `performance.now`) once at the call and
  once at each check: after the load, after the ranking and before the digest is written, and for
  `openRecords` after the load and after the ids are opened. The deadline is inclusive. A read past
  it, or whose `budget.bytes` cannot hold a digest naming no records, writes no lens, reports a
  `receipt.step` and one `parley.error` `query.over_budget` (`measured`, `limit`, `remedy`,
  `retryable: true`, and `detail` with `bound`, `phase`, `given`, `measured`, `sufficient` and
  `at_least`), ends with status 2, and returns a new `QueryDeclined` / `OpenDeclined` outcome.
  New exports: `Deadline`, `MONOTONIC`, `OVER_BUDGET`, `declineOnRun`, `sufficientBytes` and the
  types `BudgetDecline`, `BudgetPhase`, `QueryDeclined`, `OpenDeclined`; `digestFor` reports
  `fits`. `openRecords` accepts `budget.ms` and records it in its `parley.query`.

- **Each run a digest names, stated once** (flyingrobots/parley#83). A `parley.lens` now carries
  `runs`, one section per run its entries name, in the order they first name it: the head's
  `tool`, `v`, `argv` and `inv` (or `receipt.inputs`'s `inv`), the run's `outcome` over the whole
  window, and a `reason` (`no_end_in_window`, `end_status_unusable`) when that outcome is
  `undetermined`. A run whose head is outside the window says `head: "not_in_window"`. A section is
  bounded by `RUN_SECTION_BYTES` (512): whole fields are dropped, `argv`, then `inv`, then `v`,
  then `tool`, and named in `dropped`; no string is cut. An `error` or `warning` entry also carries
  its `code`. `runSection`, `RUN_SECTION_BYTES`, `DROPPABLE` and `UNDETERMINED_REASONS` are
  exported. Under `{records: 20, bytes: 2048}` over three-record runs a digest now names 13 records
  (RD-22b).

- **A summary beside each record a digest names** (flyingrobots/parley#77). Each `parley.lens`
  entry now carries the record's `event` and `t` as the loader read them, each absent when the
  record does not carry it. `lensEntry(record)` builds one; `digestFor` takes the ranking's
  `outcomes` as a fifth argument and `queryReceipts` passes them. The run's outcome, which this
  entry first put on every entry, is stated once per run in `runs` since flyingrobots/parley#83,
  and `lensEntry` no longer takes `outcomes`. The summary counts against `budget.bytes` (RD-22b).
- **A byte budget for the drill-down** (flyingrobots/parley#78): `openRecords` accepts
  `budget: { bytes }`. Records open whole, in the order asked, while their summed size (UTF-8 bytes
  of each record's JSON as returned, sidecar contents included) stays within the bound; every id
  past it is a new `over_budget` outcome carrying `bytes` and no contents, never a truncated
  record. Each id is judged against what remains, so a small record after an over-budget one may
  still open; not-found and `sidecar_unavailable` outcomes cost nothing. The recorded
  `parley.query` and the answer's `budget` carry the bound applied; `counts.overBudget` is new.
  `recordBytes`, `openedBytes` and `applyBudget` are exported. A malformed bound is refused
  `query.budget_invalid`.
- **The drill-down**, `openRecords(request, opts)` (flyingrobots/parley#51): records by the
  `(run, seq)` pairs a `parley.lens` names, each in full, in the order asked, with exactly one
  outcome per id — `opened`, `sidecar_unavailable`, `run_not_found` or `seq_not_found` — and never
  a throw for one bad id. A record stored in a sidecar opens with its contents, checked by the
  loader against the declared `bytes` and `sha256`; opening the `sidecar` event itself brings the
  stored record as `held`; a sidecar missing, mismatched or unchecked is that id's outcome and
  claims no contents. Every id whose run resolved carries its bundle's reuse ruling, so a failed
  run's `error` opens and says its bundle is unavailable for reuse.
- A drill-down is **a recorded read**: refused without an asker, a view, a window and at least one
  well-formed id (`open.records_missing`, `open.records_invalid` beside the query's own codes),
  writing nothing; accepted, it is a run of its own whose `parley.query` record carries the new
  optional `records` field, followed by a `receipt.step` stating the outcome counts. It emits no
  `parley.lens`. `planOpen` and `openOne` are its refusal rules and its per-id resolution as pure
  functions. `src/schemas.ts` is re-synced for the `parley.query` draft change; no version moved.
- **The least-projected copy of a record** (flyingrobots/parley#58, spec §8). The loader folds the
  copies from the sources that carry no `parley.history.transform` line for a run first and alone,
  so the receipt copy is the record and a projected copy never contributes a field to it. A
  projected copy whose body differs is recorded as a `Projection` on the bundle — the source, the
  transform's `name` and `sha256`, the `seq` its opening line took, the `seq` values it
  `superseded` and the ones it `withheld`, and whether it is the `sole` copy read — rather than
  reported as a `copies.disagree` defect, which it never was. A record whose only copy is a
  projection's is returned with `projected: true` and `projectedBy` naming the transforms.
  Identical copies dedupe exactly as before.
- §8 lets a projection narrow the body and never the envelope, so a projected copy that disagrees
  with the record on `event`, `t` or `_schema` is still §1.3's `copies.disagree` defect, reported
  whichever copy the preference returned.
- Two projected copies of one event, by different transforms, are the edge the rule cannot settle:
  neither is the less projected one, so they are folded as §1.3 copies in an order stated by the
  transform's name, its digest and the file — never the order the files were read in — and a
  disagreement between them is the new `copies.projected_disagree` defect.
- `loadReceipts({ history: [path] })` and `readHistorySegment(path)`: a segment of the shared
  stream, by name. The stream is opt-in and this reader never looks for it; a segment named but
  unopenable is a `history.unreadable` defect rather than a throw. `Where` gains `history`.
  `queryReceipts` passes the same option to its load, so a read and its digest see the copies a
  load would. Its options type already accepted `history`, and until now it dropped it.

- `src/schemas.ts` re-synced from the repository drafts: the reader now ships seventeen, adding
  `parley.history.transform` 1.0.0 (flyingrobots/parley#57), so a projected copy's opening line on
  the shared stream validates against its exact pair rather than being reported as partial. No
  reader behaviour changed and no schema moved; preferring the least-projected copy of a record is
  flyingrobots/parley#58.

- A read over the loaded records, `queryReceipts`, taking the representation decided in
  flyingrobots/parley#46: a read states an `asker`, a `view` and a `window`, and is **refused**
  without them. `asker.tool` is never invented (§2.1) and there is no privileged view to fall back
  on, so each is refused rather than guessed; a window is refused missing, half-stated, malformed
  or inverted; `budget` is the one field with a default, `{"records": 20}`, and the answer says
  when it defaulted. Every refusal that applies is returned, each carrying §6's `code`, `problem`
  and `remedy` with the field it is about, so a caller that is itself a parley tool can hand one
  to `run.error`.
- The inference the decision asks for, and no more: `asker.cwd` is the directory the read was made
  against when the caller states none, recorded so it is visible. `asker.task` is "from the
  environment" in flyingrobots/parley#46 without a variable named, so it comes from the request and
  is omitted when absent rather than read out of a variable this library would be inventing (§2.1).
  A value `parley.query` could not carry — a relative `asker.cwd`, an empty `task`, an empty
  `note` — is refused rather than emitted as a line that fails its own schema.
- A refused read is **not a run**: no receipt, no `.parley` directory, nothing written anywhere.
  §9 records a question that was asked, and a question nobody could state has no asker to
  attribute it to. `planQuery` is the same rules as a pure function, for a caller that wants the
  verdict without making the read.
- An accepted read is **recorded**: the `parley.query` 1.0.0 event is emitted through
  `@flyingrobots/parley-emit`, so a read is a run with a receipt beside the ones it read, its two
  decisions are in that receipt, and the loader reads the query back as `validated` against the
  exact pair. The answer names the record by `(run, seq)`. The read's own run identity is
  `parley-read` at the package version, or whatever a host program embedding the reader names
  itself; that is not the asker.
- **The view orders the answer, and filters none of it** (flyingrobots/parley#49). Spec §9 says the
  purpose shapes the result and is the ranking function rather than a filter applied afterwards, so
  `rankRecords(query, records)` is that order on its own: a pure function from an accepted query
  and records to the same records, reordered, reading nothing and writing nothing. One total order
  on a key per record, compared left to right — the **failure surface** when the view is an answer
  about a change, then the **view's own surface**, then **`(t, run, seq)` ascending** — so a view
  whose surface no record touches leaves the answer exactly as it was, and `everything` ranks
  nothing. Under a view that implies a change, a failed run's records also rank above an
  `undetermined` run's and those above a succeeded run's, within a tier and never across one.
  `queryReceipts` answers through it and carries the whole key back in `answer.ranking`: each
  record's `rank`, `tier`, `outcome` and the `why` behind them, the per-run outcomes and the tier
  counts.
- Each view's surface is read off the vocabulary's own definition of its token
  (flyingrobots/parley#46), and **which token implies a change is derived the same way rather than
  from a new field**: `parley.query` 1.0.0 carries none, and of the five tokens exactly one is an
  answer about a change, `what-changed`. `what-failed` is deliberately not in that set, because
  failure is already its whole surface. No schema moved and `spec/` is untouched.
- A run's outcome is established from **the records being ranked**, not from the whole history: an
  `error`, a `startup.failed` or a non-zero `end` is `failed`, an `end` of zero is `succeeded`, and
  anything else — including a run whose `end` the window does not hold — is `undetermined` rather
  than counted as a success (§1.2a). A `warning` is on the failure surface and does not make its
  run a failed one (§6.1).
- **Ranking never drops a record.** Over-filtering is the failure mode §9 warns about, so every
  record in the window is in the answer whatever the view, pinned by a case over all five views and
  by a golden case on receipts a real tool wrote. Six thousand records rank in about 5 ms here,
  against a stated bound in the suite.
- The answer is the window's records, ordered by the view and cut at the budget, with the
  window echoed verbatim and the read's own records excluded — a read does not answer itself, and
  `counts` says how many were scanned, in the window, answered, excluded, undated and the read's
  own. A record whose `t` is not a number cannot be placed in a window and is counted rather than
  dropped silently.
- **The first response is a bounded digest that states its lens and what it excluded**
  (flyingrobots/parley#50). Spec §9 asks a result to carry its own lens so a later reader "cannot
  mistake a digest for the whole", and to report what it excluded at least as a count. The digest
  is a **`parley.lens` 1.0.0 record** — the message decided in flyingrobots/parley#46, not a new
  one — emitted through the writer onto the read's stream and into its receipt, so the loader reads
  it back `validated` against the exact pair. It names the query it answers by `(run, seq)`, the
  asker, the view, the window, the budget actually applied, the records it holds by `(run, seq)`
  and the loss. `digestFor`, `digestLine` and `digestBytes` are the bound as pure functions, and
  `answer.digest` and `answer.digestBytes` are what the read wrote.
- **The bound, exactly.** `budget.records` bounds the count of records a digest names.
  `budget.bytes`, when stated, bounds the lens line as written — serialised JSON plus its newline,
  in UTF-8 — and records are dropped from the tail of the ranking until it fits, by binary search
  over the prefix length; a bytes budget too small even for a digest naming no records left it
  naming none, because the envelope and the lens's own fields are not negotiable (it now declines:
  flyingrobots/parley#71, under Changed). `budget.ms` bounded nothing until the same issue made it
  a deadline. The bound is
  applied **before** the line is written, by reconstructing the line the writer will write, which a
  case pins against the line the writer really wrote.
- **A digest cannot read as complete.** `loss.excluded` is always present, zero included, because
  an absent count and a count of zero are different claims; `loss.bound` is `none` only beside a
  count of 0 and the schema refuses the other pairing, so the claim is structural rather than
  prose. The answer's `records` and the ranking it carries stop at the bound, while
  `counts.inWindow` and the ranking's per-run outcomes and tier census still describe the whole
  window the digest was drawn from — a caller can see the digest is not the whole without being
  handed what it cut, and a run's outcome stays established from the window rather than from a
  prefix of it (§1.2a). Measured over a history grown from 3 to 300 receipts under one budget, the
  digest's line went 823 → 1325 → 1326 bytes: a hundredfold more history costs one byte.
- Deliberately **not** done, the safe intermediate state flyingrobots/parley#51 names: what a
  digest excluded is not fetchable. The count is all a caller gets, and the digest stores the way
  back by `(run, seq)` for the call that will.
- A read states a retention policy that deletes nothing (`NO_RETENTION`): §5.1 asks every tool for
  one, and expiring the receipts a read was asked to read would destroy the history in order to
  answer a question about it. (Since flyingrobots/parley#75 retention is per tool, so a read's
  receipts no longer cost another tool its history; a read still deletes nothing, because it
  would expire only its own receipts, and nothing asked it to.)
- The loader: `loadReceipts` returns every run in both receipt locations for a working directory
  as bundles, and `readReceiptFile` reads one receipt file, yielding one bundle per run it holds.
  A bundle carries its records in `seq` order, its resolved sidecars, its quarantined lines, every
  defect found, whether it terminated, its status, whether it is redacted, and whether anything
  rules replay out.
- `receiptLocations`, `repoReceiptDir` and `stateReceiptDir`: both places spec §5 lets a writer put
  a receipt, each reported present or absent, creating nothing. The repository-root digest and the
  state base come from `@flyingrobots/parley-emit` so the key cannot drift from the writer's.
- `LineBuffer`, `splitLines` and `readFileLines`: newline buffering over bytes, so a line — or a
  multi-byte character — split across two reads is one line (§1.4), and the unterminated fragment
  at EOF is kept apart and is never a record (§5.4).
- Quarantine under §1.4 and §1.3: a complete line that is not a JSON object, a blank line, an
  object with no usable `(run, seq)`, and the unterminated tail are each kept verbatim, reported as
  a defect attributed to the run where the file name allows it, and never returned as a record.
- `(run, seq)` folding under §1.3: copies are one record, a copy contributes the fields it alone
  carries, a disagreement on a shared field is a `copies.disagree` defect, two runs interleaved on
  one stream come back as two bundles, and a bundle copied into both locations comes back as one.
- `validator`: validation against the schema for a line's exact advertised `(id, version)` pair
  (§4.5, §4.6). A `parley.*` pair the package does not ship is reported `partial` with the §1.3
  gaps, never as validated; a tool-owned id is passed through `unvalidated`; a line with no
  `_schema` is `unvalidated` too. Compilation is lazy and cached.
- Sidecar resolution under §5: the stored bytes are checked against the declared `sha256` and
  `bytes`, the record is restored at the `seq` the event names, and a path that is absolute or
  would leave the receipt's directory is refused before anything is read.
- `replay`: a missing, mismatched, escaping, unparseable or unreadable sidecar, no
  newline-terminated `end`, a non-zero status, or a redacted receipt each rule a bundle out, with a
  reason per rule (§5, §5.3, §5.4). Nothing ruling it out is reported as exactly that, since
  §2.3 and §5.3 eligibility for a given invocation is the caller's to decide.
- Robustness, from the review of the first candidate: a receipt file that cannot be opened is a
  `receipt.unreadable` defect in `load.defects`, not a throw that loses the rest of the directory;
  and with `sidecars: false` a sidecar is reported `unchecked` rather than `intact`, since nothing
  about its stored bytes was established (§1.2a), which also rules replay out.
- The sixteen draft schemas at the pinned commit, with a test that they match the repository.

##### Changed

- **`DROPPABLE` is `resolved`, `argv`, `inv`, `v`, `tool`** (flyingrobots/parley#90), one longer and
  with `resolved` first. Under `{records: 20, bytes: 2048}` over three-record runs a digest names
  12 records where it named 13 (RD-22b: 1526, 1916 and 1917 bytes).

- **A digest no longer names every repeat of a run** (flyingrobots/parley#79). Where two runs are
  one invocation with one result, the answer's `records` and the ranking it carries now hold only
  the most recent one's records, and `loss.excluded` counts the other's. Three runs of the
  writer's `count` example, two of which succeed, now come back as 7 named records of 11. Every
  lens line carries `"folded":0` or more in its `loss`, 11 bytes more than before when nothing
  folds (RD-22b: 1433, 1981 and 1982 bytes).

- **A `budget.bytes` too small for an empty digest declines** (flyingrobots/parley#71). It used to
  answer with a digest naming no records whose line was still over the stated bound; it now
  declines with `query.over_budget` and names the smallest sufficient `bytes`. `QueryAnswer` and
  `OpenAnswer` carry `declined: false`, and `QueryOutcome` and `OpenOutcome` gain the declined
  variant, so a caller that narrowed on `refused` alone narrows on `declined` too.

##### Fixed

- **Under `what-changed`, a warning no longer outranks every result** (flyingrobots/parley#76).
  The change-view promotion put the whole failure surface in the `failure` tier, warnings included,
  so a history of runs that warned and went on filled a digest with warnings and named none of the
  view's own surface: on 50 real footprint receipts, every one of the 20 records a default
  `what-changed` read named was an error, a non-zero `end` or a warning, and no result was among
  them. The tier now holds **the failure surface of the runs that failed**. A `warning` from a run
  the ranked records do not establish as failed, whether it succeeded or its outcome is
  `undetermined`, is placed by the view's own surface rule (§6.1, §1.2a), and its `why` says so.
  Errors, startup failures and non-zero ends still rank first, a failed run's warning ranks with
  them, and `what-failed` keeps every warning on its surface. `onFailureSurface` is unchanged. No
  schema moved and `spec/` is untouched. RD-18e's oracle changed with the rule; RD-40a to RD-40d
  are new.
