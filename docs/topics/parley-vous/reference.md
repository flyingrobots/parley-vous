# parley-vous

A writer and a reader for the [Parley-vous output protocol](../../../spec/parley-vous-v0.3.md), in one
package for Bun, with a Node 22 entry for the writer. The writer is what a tool constructs and emits
through. The reader opens the receipts tools have left and answers reads over them.

Spec version `0.3.0`. The package version moves with this code; each message schema moves on its
own (spec §4.4). This package was two: `@flyingrobots/parley-emit`, the writer, and
`@flyingrobots/parley-read`, the reader. They became this one package with their exports unchanged
(flyingrobots/parley-vous#216); [`CHANGELOG.md`](../../../packages/parley-vous/CHANGELOG.md) keeps both histories.

## Install

Bun 1.2.5 or later supports all three exports. Node 22 supports `parley-vous/write` from the
installed npm package. Its JavaScript entry bundles the credential matcher. The reader validates
with `ajv` and `ajv-formats`, which install with the package.

The TypeScript cutover also needs a matching Node-API 6 filesystem binding
on Linux x64 (glibc) and macOS arm64. The package carries the binary under
`native/`. No install script compiles it. A missing or incompatible binary
leaves directory-relative operations unavailable. See
[held directories](../../../docs/adr/0011-held-directories.md) for source builds
and the test matrix.

```bash
bun add parley-vous
```

Version 0.1.0 is not on npm yet: nothing is published until the owner releases and approves it
([docs/workflows/release-parley-vous](../../../docs/workflows/release-parley-vous/README.md)). Inside
this repository it is the workspace package `parley-vous`.

## Three entry points

| Import | What it is |
| --- | --- |
| `parley-vous/write` | The writer: everything `@flyingrobots/parley-emit` exported, under the same names |
| `parley-vous/read` | The reader: everything `@flyingrobots/parley-read` exported, under the same names |
| `parley-vous` | Both |

_Table 1. The package's exports. A program that only writes imports `parley-vous/write`._

```typescript
import { defineTool, main } from "parley-vous/write";
import { loadReceipts } from "parley-vous/read";
```

Five values carry the same name on both subpaths, and each is one value: `SCHEMAS` and
`SCHEMA_SOURCE`, because the writer and the reader ship one schema bundle (`src/schemas.ts`), and
`MAX_EXACT_DIGITS`, `exactJson` and `exactText`, which the reader re-exports from the writer. Two
types also carry the same name on both. `SchemaRef` is declared once by the writer and once by the
reader, both the generated pair made `readonly`; the root exports the writer's, and either is
assignable to the other. `Messages` is the protocol's message types, generated from the SDL
(`src/messages.generated.ts`, never edited by hand): one type per message, such as
`Messages.RunBootstrap` or `Messages.End`, and `Messages.Line`, the union of them all. Every
message-shaped type the package names, such as the writer's `InputDescriptor` or the reader's
`RunSection`, is built from them. They are types only: nothing checks a line against them at run
time, which is what the shipped schemas (`SCHEMAS`) are for.

```typescript
import type { Messages } from "parley-vous";

const end: Messages.End = { event: "end", t: 2, seq: 3, run, status: 0, receipt, redacted: false, _schema: { id: "parley-vous.end", version: "1.0.0" } };
```

The one schema bundle is the reader's: every message's top-level schema and every released
snapshot of another version of the same message, pinned by commit and digest. Before the merge the
writer shipped the top-level schemas alone; today the two sets are the same nineteen schemas,
since no `parley-vous.*` message has a second version yet. `bun run sync-schemas` in this
directory rewrites it.

## Writing: `parley-vous/write`

The writer. A tool conforms by constructing a writer and emitting through it; the writer owns
everything the protocol asks of a program that is not the program's own result: the bootstrap
line, the receipt and where it goes, the single sequence across streams, `inv`, redaction,
sidecars, retention, discovery, the `--human` renderer, the top-level handler and the exit status.

It stamps the nineteen `parley-vous.*` messages at `1.0.0`, drafts until the next spec release
(spec §4.5, flyingrobots/parley-vous#212), and validates against the package's one schema bundle,
copied from `schemas/` at the commit recorded in `src/schemas.ts`: the same JSON value up to a double's precision, pinned by commit and by each file's digest (spec §4.5; see `copy.inexact` in [Releasing the spec and its schemas](../../../docs/workflows/release-spec/README.md)).

Every line on this page quoted as captured was captured before the rename to Parley-vous. Its
`_schema` stamp has been rewritten to the `parley-vous.*` pair at `1.0.0` that this version
writes (flyingrobots/parley-vous#212), and each path in it to the `.parley-vous` directory and the
`parley-vous` state directory this version uses (flyingrobots/parley-vous#214). Nothing else in
the line was changed, so a byte count or digest in one describes the line as it was captured.

### The smallest tool

`examples/count.ts`, abridged:

```ts
import { defineTool, main } from "parley-vous/write";

const tool = defineTool({
  name: "count", version: "0.1.0",
  commands: {
    files: {
      intent: "Count the regular files directly under the working directory",
      effects: { reads: ["<cwd>/*"], writes: [], network: false, idempotent: true },
      secrets: [],
      emits: [{ id: "count.result", version: "1.0.0", schema: COUNT }],
    },
  },
  retention: { count: 50 },
  human: (line) => (line.event === "result" ? `${String(line.files)} file(s)` : null),
});

const status = await main(tool, ["count", ...process.argv.slice(2)], (run) => {
  const names = regularFilesUnder(run.cwd);
  run.step(`counted ${names.length} regular file(s)`, "only regular files count", { names });
  run.result({ event: "result", files: names.length }, { id: "count.result", version: "1.0.0" });
}, { resolved: interpret }); // interpret throws on an argument, before the bootstrap line
process.exit(status);
```

Captured from `bun run examples/count.ts files` in a directory holding exactly two regular
files, with the streams redirected to files outside it, on 2026-11-22. stdout, three lines:

```jsonl
{"event":"run","t":1795352899887,"seq":0,"run":"01M81NYC9E28S33150VJB8ZP7E","tool":"count","v":"0.1.0","inv":"638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16","paths":{"receipt":"/private/tmp/parley-emit-readme.Ra5U/work/.parley-vous/receipts/01M81NYC9E28S33150VJB8ZP7E.jsonl"},"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.run.bootstrap","version":"1.0.0"}}
{"event":"result","t":1795352899890,"seq":3,"run":"01M81NYC9E28S33150VJB8ZP7E","files":2,"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"count.result","version":"1.0.0"}}
{"event":"end","t":1795352899890,"seq":4,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/private/tmp/parley-emit-readme.Ra5U/work/.parley-vous/receipts/01M81NYC9E28S33150VJB8ZP7E.jsonl","redacted":false,"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}
```

The receipt the bootstrap line names:

```jsonl
{"event":"receipt.head","t":1795352899887,"seq":1,"run":"01M81NYC9E28S33150VJB8ZP7E","tool":"count","v":"0.1.0","inv":"638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16","argv":["count","files"],"resolved":{"command":"files","args":[]},"inputs":[],"effects":{"reads":["<cwd>/*"],"writes":[],"network":false,"idempotent":true,"bookkeeping":[{"op":"create","scope":"/private/tmp/parley-emit-readme.Ra5U/work/.parley-vous/receipts/"},{"op":"create","scope":"/private/tmp/parley-emit-readme.Ra5U/work/.parley-vous/.gitignore"},{"op":"delete","scope":"/private/tmp/parley-emit-readme.Ra5U/work/.parley-vous/receipts/"},{"op":"create","scope":"/tmp/parley-emit-readme.Ra5U/state/parley-vous/4b10e884505764fd/receipts/"},{"op":"delete","scope":"/tmp/parley-emit-readme.Ra5U/state/parley-vous/4b10e884505764fd/receipts/"}]},"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}
{"event":"receipt.step","t":1795352899890,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","decision":"counted 2 regular file(s)","because":"directories and special files are not files; only regular files count","detail":{"names":["b.txt","a.txt"]},"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}
{"event":"result","t":1795352899890,"seq":3,"run":"01M81NYC9E28S33150VJB8ZP7E","files":2,"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"count.result","version":"1.0.0"}}
{"event":"end","t":1795352899890,"seq":4,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/private/tmp/parley-emit-readme.Ra5U/work/.parley-vous/receipts/01M81NYC9E28S33150VJB8ZP7E.jsonl","redacted":false,"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}
```

stderr was empty. The exit status was 0. The repository doctor reports the three streams
conforming (`bun run doctor --stdout ... --stderr ... --receipt ...`).

### What the writer does for you

| Spec | Behaviour |
| --- | --- |
| §3.1 | Creates the receipt before announcing it; the bootstrap line is the first line on any stream, `seq: 0`, stdout only, before the handler runs |
| §5, §5.2 | `.parley-vous/receipts/<run>.jsonl` under the initial working directory, after `.parley-vous/.gitignore` holds a line `*` (created if absent, linked into place whole, never overwritten). The receipt goes to `$XDG_STATE_HOME/parley-vous/<repo-hash>/receipts/` instead, with a `receipt.relocated` warning, when the ignore file is a user's (without `*`, or with a negation that can re-include `receipts/`, such as `!receipts/` or `!*/`; a negation the writer cannot evaluate exactly counts as one: an inner `/`, a backslash, any character outside printable ASCII, a bracket expression that is unterminated or holds `[:`, `[=` or `[.` (so `![[:alpha:]]eceipts`), and any line holding a NUL byte; both writers apply the same rule) or when the working-directory path would carry a declared secret value; an unwritable working directory falls back the same way, silently (the bootstrap line says where). No writable location is `startup.receipt_unwritable`; a state path that would also carry the secret is `startup.secret_in_path`; both exit 3 |
| §1.3 | One counter for the run; copies of one event share `seq`, `t` and `event`; a receipt copy may carry more (`receiptExtra`). A `receiptExtra` field the record also carries must hold an equal JSON value, or the call throws `TypeError` before either copy is written and before a `seq` is taken; an equal shared field is written from the record (flyingrobots/parley#130) |
| §2.2 | `inv` over tool, version, command, the redacted resolved interpretation and the bytes of every declared input (see below); on the bootstrap line and head when no inputs are declared, else in `receipt.inputs` before `end`; omitted when any input is unreadable. With no declared inputs it identifies the question only, not the state of the world |
| §5.3 | Scrub widely, resolve narrowly (flyingrobots/parley#93): only the running command's credential sources are resolved and listed in `redacted.sources`, and another command's never are, while the declared flags and variables of every command, whichever command runs, are scrubbed and those present are named in `redacted.env`. Their values are replaced with `[redacted]` in `argv`, `resolved`, `inputs` and the payload of every later record, `end` included, before any copy leaves the process. Replacement is within strings, longest secret first; a number, boolean or bigint whose decimal form is a secret becomes `[redacted]` (a PIN parsed to a number is still the PIN), and a bigint beside it is written exactly ([below](#integers-beyond-the-safe-range)); an object key carrying a secret is renamed. The head's `redacted` records where; a later surfacing is recorded by a `redaction` event; `end.redacted` aggregates. The envelope, the writer's digests and the public identity a writer-built record carries (the tool's name and version, a command's name, a schema's id and version, discovery lines included, and the `code` of a diagnostic the writer itself raises, whose corruption would put an invalid line on the stream; a tool's own diagnostic is not writer-built and its `code` is scrubbed like anything else) are never scrubbed, and a writer-built scalar (`status`, `dry_run`, `network`) is never a secret. Nor are the protocol's own words in a writer-built record: its field names (`paths`, `status`, `op`), a bookkeeping entry's `op` (`create`, `append`, `delete`) and an input's `error` token (`input.unreadable`, `input.unread`). A declared secret that happens to equal one, such as `--token create`, coincides with a public word; replacing the word would publish a line its released schema rejects. Every other string in a writer-built record is scrubbed, an input's `path` and `role`, a command's `intent` and a bookkeeping `scope` included. The records the writer raises on its own account are writer-built as well (flyingrobots/parley#161): `uncaught.exception` and `uncaught.writer_failure`, the retention and history-retention steps, the projection step and the captured-console step. A declared secret equal to `code`, `problem`, `decision`, `because` or `detail` therefore neither renames a field of theirs nor has one withheld, and the text they carry from the tool (an exception's name, message and stack, a captured line, a file name) is scrubbed. A step, warning or error the tool emits is the tool's record: scrubbed in full, keys included, and checked. The schema document a `schema` line publishes is the tool's static declaration and is published as declared (flyingrobots/parley#111); every other discovery field is scrubbed: a run id or receipt path that would carry a secret is never chosen; a session that carries one is `startup.secret_in_identity`, exit 3; the tool's own name and version are public and printed as they are. A record of the tool's that redaction made invalid under its declared schema is not published: one `redaction.schema_conflict` error replaces it and the run ends with status 4 ([below](#a-record-redaction-made-invalid), flyingrobots/parley#131) |
| §5 | A receipt record over 65,536 bytes becomes a sidecar `<run>/<seq>.json` with a `sidecar` event in its place; if the sidecar cannot be written the record is kept inline, so the bundle stays complete, and the failure is a `sink.sidecar_failed` error with status 4 |
| §5.1 | Retention by count of this tool's own receipts per location (another tool's are never counted), oldest completed bundles first (a receipt whose last line is `end`, or one without an `end` older than a day, judged at the decision; a receipt that moved before the unlink is spared; no lock, so a run silent for over a day that then appends while retention deletes its receipt loses it, flyingrobots/parley#112), recorded as a `receipt.step`; never a receipt still in flight; never on `--dry-run` |
| §4.1, §4.2 | `--schema` and `<command> --help` are runs that emit `command` and `schema` lines. A command's error types default to `parley-vous.error` and `parley-vous.startup.failed`, since every command can produce a startup failure (flyingrobots/parley#92); a command that declares `errors` replaces the default and names both itself |
| §4.3 | `--dry-run` marks the bootstrap line and head and performs no retention deletion; the handler reads `run.dryRun` |
| §6, §3.2 | An uncaught throw in the handler, or while discovery is being emitted, becomes an `error` with code `uncaught.exception` whose stack goes to the receipt copy only; a reported error closes the run with status 2, and `end(0)` after one is refused. A record redaction made invalid, or one the writer could not show valid, is the exception: the writer has already reported it, so the `ParleyRedactionConflict` or `ParleyRedactionUnchecked` it throws adds no `uncaught.exception`, and the run closes with status 4 ([below](#a-record-redaction-made-invalid)). `main` never rejects once the receipt is reserved, and a run that reached the bootstrap line always ends with `end` (§3.3, flyingrobots/parley#161): a failure of the writer's own after that point is an `error` with code `uncaught.writer_failure` and status 2, and when the report of a failure cannot itself be built or written (a thrown value that throws when it is described), the run ends with status 4, since an error that could not be written is protocol output that could not be written (§3.4). A throw from `resolved` or `inputs` before the bootstrap line is `startup.arguments_invalid`, exit 3, with the reserved receipt removed; a source resolver that throws means the source is not present; a throwing `human` renderer is reported once as a `human.renderer_failed` warning and the default rendering is used |
| §5.4, §3.3 | The default stdout and stderr sinks deliver whole lines: a partial write continues and a full pipe (EAGAIN on a descriptor the runtime left non-blocking) waits and retries, as a blocking write would. A sink failure before `end` is an `error` on the sinks still working and status 4; a failed bootstrap write is reported after the head, so the head stays the receipt's first line; after `end` nothing is written and the status alone carries a failure; emitting after `end` throws `ParleyClosed`. A record or `receiptExtra` carrying `t`, `seq`, `run` or `_schema` is a `TypeError` |
| §1.2 | Every function on `console`, called from the moment `main` starts until it returns, is captured into the run's receipt as a step; text captured before the receipt exists is held and written after the head. This contains libraries that log through `console`; it does not contain a library that writes to a file descriptor directly, or a timer that fires after `end` (see the exceptions below) |
| §1.1 | `--human` (alias `--humanize`) renders stdout and stderr through the tool's `human` function, falling back to one line per event; the bootstrap line and a successful `end` render as nothing, so `tool --human \| gh pr comment --body-file -` posts only the tool's prose, and a failed `end` names the receipt path; with `humanVerbatim: true` a string the renderer returns is written exactly as it is, on stdout and stderr alike, with no newline added, and `""` writes nothing, so a tool moving to the writer can reproduce its old prose byte for byte, provided its renderer returns the old text for every line it is handed (the writer's own warnings and errors and the failed `end` included) and never throws; a startup failure (exit status 3) is written by the writer itself and never reaches the renderer; the writer puts no line break between a returned string and the next line, so a string without a final newline runs into whatever follows on that stream; a tool that returns `""` for a failed `end` to drop the note takes on telling the human that the run failed and where its receipt is (the `end` line carries `status`, `receipt` and `redacted`); without it, a string gains a final newline; `null` is the default rendering either way (flyingrobots/parley-vous#235); the receipt is unchanged |
| §8 (informative) | An opt-in second sink: with `PARLEY_VOUS_HISTORY` set or `$XDG_STATE_HOME/parley-vous/history` present, every line of the receipt is also appended to a dated daily segment shared by every tool, repository and agent on the machine, named in `paths.history` and declared in `effects.bookkeeping`. Same bytes, so the same redaction; one whole line per write under `O_APPEND`; retention by whole segment; a stream that cannot be written is a warning and never an error, a sink failure or a different exit status. With a `history.transform` configured the stream copy is a projection of those bytes instead, opening with a `parley-vous.history.transform` line that names it, with the envelope reattached and the body re-validated around the transform. With nothing configured, none of this happens (see below) |

### Interactive terminal applications

Call `mainInteractive(spec, argv, handler, { logDirectory, onCapturePaths })` from a
foreground terminal session on macOS or Linux. The interactive entry point supports Bun 1.2.5
and later and Node 22. It uses `/dev/tty` for display and key input and requires `/bin/stty`
to read and restore terminal settings and query the window size.

The writer routes stdout and stderr independently before bootstrap. A redirected stream keeps
its inherited destination. A terminal-bound stream receives a new 0600 capture file under
`logDirectory`, resolved against the writer's `cwd`. The writer creates missing directories,
rejects symbolic links and unsafe parent directories, and opens each capture exclusively.

The optional synchronous `onCapturePaths(paths)` callback receives the frozen paths once
routing and terminal setup succeed. Each path is absolute, or `null` for an inherited
destination. The callback runs before bootstrap, including for `--help`, `--schema`, and
startup failures after routing. Capture files remain after the session. If the callback
throws, the writer reports `startup.interactive_capture_callback` on routed stderr and
returns 3. The regular receipt and redaction rules apply.

The handler receives `(run, args, terminal)` with the same paths in `terminal.paths`.
`terminal.input` is a readable stream of key bytes with `setRawMode(boolean)` and `isRaw`.
`isRaw` tracks whether the session requested raw mode. `terminal.output.write(data)`
accepts a string or `Uint8Array` and writes it synchronously. If the terminal cannot accept
the whole write immediately, the call may throw after writing a prefix. Read `columns` and
`rows` for the last known dimensions, which may be undefined. Subscribe to the display's
`resize` event for changes.

The application decides when to enter raw mode and how to cancel its work. Register and remove
signal listeners in the handler, cancel outstanding waits on interruption, and let the handler
return or throw. In raw mode, handle the Ctrl-C key byte explicitly if it should cancel the
application. Run one session at a time on the controlling terminal. The writer restores the
saved terminal settings after raw mode and closes its descriptors before returning. Await
the returned status before assigning `process.exitCode`. Forced process termination can
bypass cleanup.

If opening the capture files or initializing the terminal fails, inherited stderr receives
the startup diagnostic and the writer returns 3 before creating a receipt or running the
handler. Default output is a `startup.failed` record at sequence zero. `--human` uses the
ordinary prose rendering. Use `main` for non-interactive invocations.

From the repository root, run the pseudo-terminal fixture. It sends a key, changes the terminal size, and checks the display, capture files, and receipt.

```bash
bun test packages/parley-vous/test/write/interactive.test.ts --test-name-pattern "both streams on the terminal"
```

### Arguments and flags

`main` takes `argv` as `[tool.name, ...process.argv.slice(2)]`: the first element names the tool
and is echoed in the head's `argv`.

The writer's own flags, `--human`, `--humanize`, `--dry-run`, `--schema`, `--help` and `-h`, are
recognised anywhere before the first `--` and set aside. **`--` ends the writer's flags**
(flyingrobots/parley#103): that first `--` is removed, and every argument after it reaches
`resolved`, `inputs` and the handler untouched, one with a writer flag's text or a second `--`
included. So a tool flag whose value is a writer flag's text goes after the `--`: `edit --note -h`
is `--help` for `edit`, while `edit -- --note -h` runs `edit` with `["--note", "-h"]`, `edit --`
gives the tool `[]`, and `edit -- a -- b` gives it `["a", "--", "b"]`. The writer cannot know which
of the tool's flags take a value, so it states this rule rather than guess. The Python writer
follows the same rule.

**The first argument that remains before any `--` is the command**, and only that one argument is
removed; nothing after `--` is ever the command, so `-- edit` in a tool with more than one command
is `startup.unknown_command`, exit 3. Every other argument reaches `resolved`, `inputs` and the handler in
order, a later one with a command's text included, so `edit --reason edit` gives the tool
`["--reason", "edit"]`. In a tool with more than one command, a first argument that names none is
`startup.unknown_command`, exit 3, even when a later argument names one: the writer cannot know
which of the tool's flags take a value, so it never looks past the first position. A tool with
one command may omit its name, and then nothing is removed. The Python writer follows the
same rule (flyingrobots/parley#101); the spec does not say how a command is selected.

`PARLEY_VOUS_SESSION` in the environment, or the `session` option, is carried as `session` on the bootstrap line and head; the writer never invents one.

The bootstrap line is the boundary for a usage error (spec §3.2, flyingrobots/parley#91), and a
tool documents which side of it it checks on. A `resolved` or `inputs` callback runs before it:
one that throws makes a bad argument `startup.arguments_invalid`, exit 3, with no receipt, which
is the side the spec prefers and the one `examples/count.ts` takes. A handler that reports a bad
argument with `run.error` makes it a command error, exit 2, with a complete failed receipt.

### How this package derives `inv`

`inv` is SHA-256, hex, over the canonical JSON (keys sorted, no whitespace, UTF-8) of:

```text
{ tool, v, command, resolved, inputs: [{ path, role?, sha256 }] }
```

`resolved` is the interpretation after defaults, already redacted, so the fact that a declared
secret was supplied enters by name and its value never does (spec §2.2); the input descriptors in
the preimage are the redacted ones for the same reason, so a secret in an input path never enters
either. Each input's `sha256` is over its bytes; a `tree` input digests every regular file under
it in sorted path order as `path NUL digest LF`, skipping `.parley-vous` directories and the paths in
its `exclude` list, so the relative names inside a tree are part of its identity and must not
carry a secret. The run id, receipt path, session and clock are not in the preimage.

What the tool supplies as `resolved` is in the preimage, so it must be order-normalised (sort
flags, resolve defaults) and free of volatile values: the working directory, the time, a process
id. The spec's own head example carries `cwd` in `resolved`; a tool that copies that will have an
`inv` that moves with the directory. With no declared inputs, `inv` covers the tool, version,
command and `resolved` only: it identifies the question, not the state of the world, and two runs
over different files will share it. A tool whose answer depends on content it does not declare as
an input should carry that content's address in `resolved`, as footprint carries the commit ids
of the range it compares. Two invocations differing only in a declared secret share an `inv`,
which is why a redacted receipt is never replayed (spec §2.3).

A `bigint` in `resolved` is canonical as its exact digits, so two questions that differ in an
integer beyond the safe range have two identities, and `5n` has the canonical form `5` has. A
`resolved` of plain JSON data has the canonical form and the `inv` it had before 0.5.0: a test
reproduces 24 identities pinned from the 0.4.0 source (`test/write/fixtures/inv-pinned.jsonl`). One
that holds a `Date` or another hooked value, a boxed primitive or a function moves, and a number
that is not finite has no identity; the changelog lists what breaks.

### Declared inputs

`main`'s `inputs` option maps the command's arguments to declared inputs,
`{ path, role?, exclude? }`; it may be async. A relative path is resolved against the initial
working directory; an absolute path stands, and enters the `inv` preimage as given, so prefer
relative paths and never a temporary one. Roles: a file (default), `tree` for a directory,
`stdin` for bytes the handler supplies with `run.input("-", bytes)`.

#### Read a declared file with `run.readInput`

`run.readInput(path)` reads a declared file, returns its bytes as a `Buffer`, and records the
digest of exactly those bytes. Reading and recording are one step, so the receipt's digest for
that input is of what the tool consumed, whatever happens to the file afterwards. **This is the
way to read a declared file input.** `path` is the declared path, resolved as the declaration is:
against the run's `cwd` when relative.

A tool that edits a file in place, declared as its input:

```ts
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { defineTool, main } from "parley-vous/write";

const tool = defineTool({
  name: "upcase", version: "0.1.0",
  commands: {
    file: {
      intent: "Rewrite a file in upper case, in place",
      effects: { reads: ["<file>"], writes: ["<file>"], network: false, idempotent: true },
      secrets: [],
      emits: [],
    },
  },
  retention: { count: 50 },
});

const status = await main(tool, ["upcase", ...process.argv.slice(2)], (run, args) => {
  const path = args[0]!;
  const before = run.readInput(path).toString("utf8"); // read and recorded in one step
  writeFileSync(join(run.cwd, path), before.toUpperCase()); // the file no longer holds what was read
  run.step(`rewrote ${path} in upper case`, "the receipt records the bytes read, not the bytes written", { bytes: before.length });
}, {
  resolved: (args, command) => ({ command, file: args[0] }),
  inputs: (args) => [{ path: args[0]! }],
});
process.exit(status);
```

Captured from that program run as `upcase file input.txt` on 2026-11-24, in a directory whose
`input.txt` held the six bytes `before`. Afterwards the file held `BEFORE`, the exit status was 0,
and the receipt's `receipt.inputs` line was:

```jsonl
{"event":"receipt.inputs","t":1795528119743,"seq":3,"run":"01M86X1NDVF3YERXCQC6RS4TZZ","inputs":[{"path":"input.txt","sha256":"6db7d803e74f1ffa7d8f5adc0bf95b3e15bf4c8373fffadf546227cc6c6742cb"}],"inv":"14084fa18df646f47e9511399468cb1d043d792a4f943c46b2a37f233d8fed4e","producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.receipt.inputs","version":"1.0.0"}}
```

`6db7d803…` is the SHA-256 of `before`, the bytes read. The SHA-256 of `BEFORE`, the bytes left on
disk, is `c341c7fe…`, and it appears nowhere in the receipt.

**An input not read through the writer is digested when the handler finishes, with a warning.** A declared file
the tool opens itself, with `readFileSync` or anything else, is read again by the writer at
finalisation (`run.finaliseInputs()`, or `end`), and the digest recorded is of the file as it is
at that moment. By default the writer emits an `input.digested_at_end` warning to stderr and the
receipt so a caller knows the bytes were digested after the handler ran; opt out with
`digestAtEnd: true` on the `InputDecl` (no warning) or `run.digestAtEnd(path)` (warning in the
receipt only). If the tool rewrote the file, or anything else changed it during the run, the
receipt and `inv` describe bytes the tool did not read, and the run still exits 0. A tool that
already holds the bytes of a declared file can record them with `run.input(path, bytes)` instead;
`readInput` is that, with the read included.

When the file cannot be read, `readInput` records the input with `error: input.unreadable`, as
`run.inputUnreadable` does, and throws the file system's error to the caller. It throws
`TypeError` for a path that is not a declared input, for a `stdin` input (supply it with
`run.input`) or a `tree` input (the writer digests a tree itself, at finalisation), and after the
inputs are settled. The last of `readInput`, `input` and `inputUnreadable` for a path is the
record.

#### Unreadable inputs

An input the writer cannot read is recorded with `error: input.unreadable`; a stdin input never
supplied is `input.unread`. Either omits `inv`. When the handler itself fails to read a declared
input by its own means, it calls `run.inputUnreadable(path)` (optionally with its own code; a
code is never scrubbed, so one that carries a declared secret value is recorded as
`input.unreadable`), so
the writer records the input as unread instead of reading the path at finalisation and digesting
bytes the program never saw (spec §2.2, flyingrobots/parley#110). It throws for a path that is
not a declared input, and after the inputs are settled.

#### Trees

A `tree` must not contain a credential source (spec §2.2: its bytes must not reach `inv` through
a directory digest). Name such files in `exclude`, as relative paths under the tree; if you cannot
name them, do not declare the tree. The writer's own `.parley-vous` directory is always skipped, so the
working directory can be a tree without the receipts moving `inv` on every run.

### Retention

A tool states its policy as `retention: { count }` and the writer enforces it: when a location
holds more than `count` of **this tool's** receipts, the oldest bundles beyond it are deleted,
receipt and sidecar directory together, and the deletion is recorded. A receipt is this tool's
when its first line is a `receipt.head` naming it. Another tool's receipts, a reader's among
them, are never counted and never deleted, and a file with no readable head is left alone.

### A record redaction made invalid

Redaction can break a record's own schema: an integer field that equals a declared secret becomes
the string `[redacted]`, and a string with a `pattern`, an `enum`, a `format` or a length bound
may no longer meet it. The writer does not publish such a record (spec §5.3,
flyingrobots/parley#131).

| Rule | What the writer does |
| --- | --- |
| What is checked | A record the tool emits (`result`, `page`, `step`, `warning`, `error`) in which the scrub replaced something. It is validated against the schema document for its declared pair: one the package ships, or the `schema` the tool declared on the emitted or error type |
| When | Before stdout, stderr or the receipt gets any byte of it, and before a `seq` is taken. With `receiptExtra`, the stream copy and the receipt copy are both checked first |
| On a conflict | Nothing of the record is written anywhere. One `error` with the code `redaction.schema_conflict` goes to stderr and the receipt, and the call throws `ParleyRedactionConflict` |
| What the error says | Each field by JSON Pointer and the schema's `id` and `version`, in `detail` (`schema`, `at`, `redacted`). Never the value, the checker's message or any part of the schema |
| Exit status | 4, whatever the handler passes to `end`: a record the writer would not write is output it could not write (spec §3.4). `run.redactionRefused` is then true |
| A schema the writer cannot evaluate | An unchanged record whose declared schema uses a construct outside the core checker's subset emits a one-time `output.record_unchecked` warning per schema pair. A record the scrub changed under such a schema is withheld in the same way (flyingrobots/parley#144): the writer cannot show the redacted record is valid. The code is `redaction.schema_unchecked`, `detail` is `{schema, redacted}`, and the call throws `ParleyRedactionUnchecked` |
| What is not checked | A record the scrub did not change (though an unevaluable declared schema still warns `output.record_unchecked` once per schema pair); a record redaction left valid; one that was already invalid in the same way before redaction; a type with no schema document, which spec §5.3 exempts; every writer-built record, which stays valid because its scrub leaves the protocol's own words alone (the §5.3 row [above](#what-the-writer-does-for-you)) |

`main` does not report the thrown `ParleyRedactionConflict` again as `uncaught.exception`. A
handler may catch it and carry on: later records are written, and the status stays 4. Its
`schema` and `pointers` are safe to log, as is its message: they carry the published line's
`detail.at` and `problem`, scrubbed as the line is, so a pointer that names a property the scrub
renamed reads `/[redacted]` in both. `ParleyRedactionUnchecked` is a
`ParleyRedactionConflict` with no `pointers`, the replaced `redacted` pointers, and `construct`:
a safe classification of why the core could not evaluate the schema, or `null` when naming the
keyword would disclose caller-supplied schema text. The construct is in the exception and its
message only. It is part of the schema, so it is never on the error line.

Captured from a tool that declares `secrets: ["--token"]` and an integer `value`, run with
`--token 42` and emitting `{ event: "result", value: 42 }`. stdout carried the bootstrap line and
`end` with status 4, stderr this one line, and the process exited 4:

```json
{"event":"error","t":1795548544442,"seq":2,"run":"01M87GGZDKRYAZM8SN8SR2BXB1","code":"redaction.schema_conflict","problem":"the result record was not published: replacing a declared secret at /value left it invalid under t.count@1.0.0 at /value","remedy":"keep a declared secret out of any field whose schema the literal [redacted] cannot satisfy: leave the field out, or declare it as an unconstrained string; the run will close with status 4","detail":{"schema":{"id":"t.count","version":"1.0.0"},"at":["/value"],"redacted":["/value"]},"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.error","version":"1.0.0"}}
```

To avoid it, keep a declared secret out of typed fields: leave the field out, or declare it as a
string with no `pattern`, `enum`, `format` or length bound.

The same tool with a second property declared as `{ type: "string", format: "date-time" }`,
which the checker does not evaluate. Captured from a run with `--token 42`; stdout carried the
bootstrap line and `end` with status 4, stderr this one line, and the process exited 4:

```json
{"event":"error","t":1795557571231,"seq":2,"run":"01M87S4EMT1EWW5E0TFAQ39MB2","code":"redaction.schema_unchecked","problem":"the result record was not published because it could not be checked: a declared secret was replaced at /value, and this writer cannot evaluate the schema document it holds for t.count@1.0.0, so the redacted record was not validated against it","remedy":"keep the type's declared schema within the keywords this writer's checker evaluates (its README lists them), or keep declared secrets out of records of this type; the record was not shown to be invalid, and the value was replaced, not exposed; the run will close with status 4","detail":{"schema":{"id":"t.count","version":"1.0.0"},"redacted":["/value"]},"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.error","version":"1.0.0"}}
```

`redaction.schema_unchecked` means **not checked**. It does not mean the record was invalid, and
it does not mean a secret was exposed: the value was replaced before the refusal, and the line
carries neither it nor any part of the schema.

**The trigger, exactly:** any redaction in a record whose declared schema document uses a keyword
outside the list below is withheld, even when the redacted record would still have been valid, for
example a token inside an unconstrained string. Before this rule such a record was published with
status 0, unchecked, which is how `"value":"[redacted]"` went out under a schema requiring an
integer.

The keywords the core checker evaluates during a run: `type`, `const`, `enum`, `required`, `properties`, `additionalProperties`, `items` (one schema, not a tuple), `minItems`, `maxItems`, `uniqueItems`, `minLength`, `maxLength`, `minimum`, `maximum`, `exclusiveMinimum`, `exclusiveMaximum`, `minProperties`, `maxProperties`, `format` with `json-pointer` or any of the six `parley-vous-*` protocol formats (spec §4.7), `not`, `anyOf`, `allOf`, `oneOf`, `if`, `then`, `else`, and the annotations `$schema`, `$id`, `$anchor`, `$comment`, `title`, `description`, `examples`, `default`, `deprecated`, `readOnly`, `writeOnly`. Anything else — including `pattern` (ADR 0002) and an empty `$defs` — makes the whole document one the core writer cannot evaluate: an unchanged record emits `output.record_unchecked` once per schema pair, and a redacted record is withheld with `redaction.schema_unchecked` and status 4. So does a keyword whose value has the wrong shape (`enum` that is not a list, `required` that is not a list of strings, `properties` that is not an object, a `type` that is not a type name or a list of them, a length or size bound that is not a non-negative integer, a range bound that is not a number, `uniqueItems` that is not a boolean, `anyOf`, `allOf` or `oneOf` that is not a list, a subschema that is neither an object nor a boolean). No engine message and no part of the schema is on the line.

The standalone TypeScript `checkRecord` and `schemaSubsetGap` helpers retain ECMAScript `pattern` support (and do not decide the `parley-vous-*` formats), so a caller validating outside a core run sees that subset. Within a core-backed run, every writer backed by the shared Rust core gives the same verdict on the same schema.

There are two remedies:

- keep the declared schema within those keywords; or
- keep declared secrets out of the records the tool emits.

Deleting the `schema` document from the declaration is not a fix. It removes the refusal and the
check together, because spec §5.3 exempts a program that holds no schema document for the pair:
the record is then published with `[redacted]` in it and nothing has established that it is valid.

### Integers beyond the safe range

A JSON number is a decimal of any size, and JavaScript's number is a double: it holds every
integer from -9007199254740991 to 9007199254740991 and not every integer beyond. A 64-bit id does
not fit. Pass such an integer as a `bigint`, and the writer writes it as the JSON number it is:
exact unquoted digits, never a string and never with an `n`.

```ts
run.result({ event: "row", id: 9007199254740993n, amount: 0.1 }, { id: "ledger.row", version: "1.0.0" });
```

Captured from that call, the stdout line; the receipt's line is the same bytes:

```jsonl
{"event":"row","t":1795576112342,"seq":2,"run":"01M88AT96EYT1522W75SDBMSPX","id":9007199254740993,"amount":0.1,"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"ledger.row","version":"1.0.0"}}
```

Before 0.5.0 the call threw `TypeError: JSON.stringify cannot serialize BigInt.` and the run ended
with `uncaught.exception` and status 2, unless the process had installed a `toJSON` on
`BigInt.prototype`, in which case the `bigint` was written as what that hook returned (a quoted
string, with the common polyfill). From 0.5.0 that hook is never asked: a `bigint` is written as
its digits whatever the process has installed.

| Where | What happens to a `bigint` |
| --- | --- |
| stdout, stderr, the receipt | The same exact digits on each: one serialiser writes every copy |
| A sidecar | The stored bytes hold the digits, and the `sidecar` event's `bytes` and `sha256` describe those bytes |
| The shared history stream | The receipt's bytes. With a transform, the receipt line is parsed exactly first, so the transform is handed a `bigint` and what it returns is written exactly |
| `resolved`, `inv`, `canonical` | Exact digits in the head and in the canonical form |
| Redaction | A `bigint` whose digits are a declared secret becomes `[redacted]`; one beside another redacted field is untouched |
| The post-redaction check | A JSON number and an integer, decided by exact comparison ([below](#a-bigint-under-a-schema)) |
| `--human` | The default rendering holds the digits; a tool's renderer is handed the `bigint` |
| `seq`, `t`, `status` | Always numbers. `run.end(1n)` throws `TypeError` |

A `bigint` inside the safe range is the same JSON number a number is: `5n` is written `5`.

#### Reading the text back: `parseExact` and `exactJson`

`JSON.parse` rounds on the way in, so a consumer that parses a line with it has
`9007199254740992` where the line says `9007199254740993`. The writer exports the pair that does
not, and uses it wherever it reads its own text:

```ts
import { exactJson, parseExact } from "parley-vous/write";

const parsed = parseExact(line);
if (parsed.ok) exactJson(parsed.value);   // the same JSON value, every integer exact; a spelling may change (1e21 is written as 22 digits, 5.0 as 5)
else parsed.tokens;                       // the numbers that could not be held, as written
```

`parseExact` decides each number from its text:

| The number | Held as | Examples |
| --- | --- | --- |
| An integer from -9007199254740991 to 9007199254740991, however spelt | `number` | `5`, `5.0`, `5e0`, `1e3`, `120e-1` |
| An integer outside that range, however spelt | `bigint`, always, even where a double could hold it | `9007199254740992`, `9007199254740993.0`, `9.007199254740993e15`, `1e21`, `1e400` |
| Not an integer, and its decimal value equals that of the number's standard JSON serialisation (what `JSON.stringify` writes) | `number` | `0.1`, `0.10`, `1e-1`, `0.30000000000000004` |
| Anything else | not held: `ok: false`, and the number is in `tokens` | `0.10000000000000001`, `0.1000000000000000055`, `1e-400`, an integer of more than 4,096 digits |

The third row is the owner's ruling on flyingrobots/parley#173: `0.1` and `0.10000000000000001`
round to one double and are two decimals, so the second is not accepted as the first. Accepting
`0.1` does not claim it has an exact binary form; it means reading it and writing it back
preserves the decimal the text states. This makes integers exact. It does nothing for a decimal
with more digits than a double returns: carry such a value as a string.

`MAX_EXACT_DIGITS` is 4,096, an implementation limit and not a property of JSON. A longer token,
or one with an enormous exponent (`1e1000000000`), is classified from its length without being
built. `parseExact` throws exactly when `JSON.parse` throws; for a text with no such number it
returns `JSON.parse`'s own value. When it returns `ok: false`, `partial` is the value with the
symbol `UNREPRESENTABLE` where each such number was, for reading the fields beside it.
`holdsExact(value)` says whether a value holds a `bigint` at any depth.

The same rules are pinned as data in the repository's
[numeric corpus](../../../conformance/numbers/README.md), which this package's suite runs through a
real run, case by case.

#### A bigint under a schema

`checkRecord`, which the writer uses after a redaction and after a history transform, treats a
`bigint` as a JSON number and an integer and never converts it to check it. `type`, `const`,
`enum`, `minimum`, `maximum`, `exclusiveMinimum` and `exclusiveMaximum` are decided by exact
comparison: `9007199254740993n` is above a `maximum` of 9007199254740991, and `5n` satisfies
`const: 5`.

One case it cannot decide. A schema document in memory holds its numbers as doubles, and one
beyond the safe range may be a rounded reading of the schema's text: `maximum:
18446744073709551615` loads as 18446744073709551616. An integer beyond the safe range beside
such a number would be judged against a bound the schema never stated, so the checker answers
`unsupported`. For a record redaction changed that is `redaction.schema_unchecked`: not checked,
which is not the same as invalid. A `bigint` inside the safe range is decided against any bound.

#### What the writer refuses

- **A `bigint` of more than 4,096 digits.** The emitting call emits `output.record_withheld`, marks
  the run to close with status 4 (even if the handler catches the error), and throws `TypeError`
  without publishing the record; `resolved` holding one is `startup.arguments_invalid`, exit 3;
  a transform's body holding one is withheld as `history.transform_invalid`. The writer does not
  write a number its own parser could not read back.
- **A `bigint` exit status.** `run.end(1n)` throws `TypeError`; through `main` that is an
  `uncaught.exception` line and status 2.
- **Receipt text it cannot hold exactly, in front of a transform.** No emission writes such text.
  If it ever met some, the writer would neither hand the transform a rounded record nor append
  the line past the transform: it withholds the line from the stream and warns with
  `history.number_unrepresentable`. The receipt is unaffected.

#### Five decisions the owner may overrule

- **The oversized `bigint` is refused, not written.** Writing it would be exact too, and the
  reader would then hold the line back. Refusing keeps the writer inside what its parser reads.
- **A number the tool passed beyond the safe range reaches a transform as a `bigint`.** `2 ** 53`
  is written `9007199254740992`, and the transform is handed `9007199254740992n`, because the
  rule is decided from the text. A transform written for numbers sees a type change for such
  values, and the stream copy of `1e21` is spelt as 22 digits.
- **The undecidable bound is "unchecked" only for an integer beyond the safe range.** A stricter
  rule would refuse to compare any `bigint` with a schema number beyond the safe range.
- **`inv` is the identity of `resolved` as the head writes it**, from 0.5.0: a `Date` is its
  string. Before, a value with a `toJSON` hook was identified by its own keys, so two dates
  shared an `inv`. The `inv` of a `resolved` holding such a value moves; plain JSON data keeps
  its `inv`.
- **`NaN`, `Infinity` and `-Infinity` are refused**, from 0.5.0 (flyingrobots/parley#177).
  Before, they were written as `null`. An emitting call that holds one, at any depth, throws
  `TypeError` before a `seq` is taken; `resolved` holding one is `startup.arguments_invalid`; a
  transform's body holding one is withheld. Leave the field out, write `null` yourself, or carry
  the value as a string.

### What a receipt can contain

Everything the handler passes to `result`, `step`, `warning` and `error`, the raw and resolved
arguments, input paths and digests, captured console text, and copies of every result. Declared
secrets are replaced before writing; an undeclared secret is not, so declare it.

What is replaced is a declared value where it occurs inside one string, where it equals the
decimal form of a number, a boolean or a `bigint`, or where it occurs inside an object key. No
other form of the value is recognised: the value split across two fields, parsed into parts (a
JSON credential emitted as an object), re-encoded (base64, URL-encoded, escaped inside another
string), hashed or truncated. Keeping those out of a record is the tool's. One re-encoding is recognised:
the spelling a secret takes inside JSON text (a quote as `\"`, a newline as `\n`), because the
writer itself encodes captured console output of an object that way.

The event name is envelope and is never redacted. A result whose event name carries a declared
value is withheld with `output.record_withheld` (closing the run with status 4 even if the handler
catches the exception) and throws a `TypeError`; a page record that carries an `event` of its own
throws a `TypeError` before delivery.

### The shared history stream

Spec §8, which is **informative**: a layer that consumes the format. The dependency runs one way.
Nobody needs this to use a conforming tool, and with no stream configured the writer behaves
exactly as it did before the stream existed — no extra path on the bootstrap line, no extra
bookkeeping, no file, no warning, no change to the exit status.

Turn it on in one of two ways:

| | |
| --- | --- |
| `PARLEY_VOUS_HISTORY=/abs/dir` | That directory, created if absent, owner-only |
| `$XDG_STATE_HOME/parley-vous/history` exists | Used when `PARLEY_VOUS_HISTORY` is unset, so you opt in once with `mkdir -p` and never by surprise |
| `PARLEY_VOUS_HISTORY=off` | Off, even when the state directory exists (`0`, `false`, `no`, `none` and empty do the same) |
| `PARLEY_VOUS_HISTORY_DAYS=N` | How many daily segments to keep, today's included; the default is 14 |

What reaches it is configured in code, not by the environment: `MainOptions.history` takes a sink,
`null`, or `{ sink?, transform?, name? }`, and the transform is the subject of
[its own section below](#a-transform-on-the-stream-copy).

What the stream receives is **the bytes of the local receipt**, each line appended as the receipt
takes it: the head, every reasoning step, every `redaction` and `sidecar` event, every copy of a
result, error and warning, and `end`. The bootstrap line names the segment it is writing to
alongside the receipt, under the `paths.history` this package documents (§3.1 defines `receipt`
and lets a program add paths of its own), and the head declares the stream in
`effects.bookkeeping` as `create`, `append` and `delete` scopes.

Two tools, two repositories, two agents, one segment. Captured from `count` 0.1.0 in one
repository under `PARLEY_VOUS_SESSION=ses_agent_one` and `greet` 0.3.1 in another under
`ses_agent_two`, sharing one `PARLEY_VOUS_HISTORY`, on 2026-11-22. The repository doctor reports both
runs conforming. Their two `receipt.head` lines, as the segment holds them:

```jsonl
{"event":"receipt.head","t":1795386946090,"seq":1,"run":"01M82PDCH4QHRWVEWYJK07T512","tool":"count","v":"0.1.0","inv":"638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16","session":"ses_agent_one","argv":["count","files"],"resolved":{"command":"files","args":[]},"inputs":[],"effects":{"reads":["<cwd>/*"],"writes":[],"network":false,"idempotent":true,"bookkeeping":[{"op":"create","scope":"/private/tmp/parley-history.SLUQ/repo-a/.parley-vous/receipts/"},{"op":"create","scope":"/private/tmp/parley-history.SLUQ/repo-a/.parley-vous/.gitignore"},{"op":"delete","scope":"/private/tmp/parley-history.SLUQ/repo-a/.parley-vous/receipts/"},{"op":"create","scope":"/tmp/parley-history.SLUQ/state/parley-vous/8a2e93acd522d682/receipts/"},{"op":"delete","scope":"/tmp/parley-history.SLUQ/state/parley-vous/8a2e93acd522d682/receipts/"},{"op":"create","scope":"/tmp/parley-history.SLUQ/history/"},{"op":"append","scope":"/tmp/parley-history.SLUQ/history/2026-11-22.jsonl"},{"op":"delete","scope":"/tmp/parley-history.SLUQ/history/"}]},"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}
{"event":"receipt.head","t":1795386946127,"seq":1,"run":"01M82PDCJ8A47H44PWS0XHGA6Q","tool":"greet","v":"0.3.1","inv":"af313858639aa04f3d587b63ac15db6066c7377a70e4539650a45ae4b8e12337","session":"ses_agent_two","argv":["greet","hello"],"resolved":{"command":"hello","args":[]},"inputs":[],"effects":{"reads":[],"writes":[],"network":false,"idempotent":true,"bookkeeping":[{"op":"create","scope":"/private/tmp/parley-history.SLUQ/repo-b/.parley-vous/receipts/"},{"op":"create","scope":"/private/tmp/parley-history.SLUQ/repo-b/.parley-vous/.gitignore"},{"op":"delete","scope":"/private/tmp/parley-history.SLUQ/repo-b/.parley-vous/receipts/"},{"op":"create","scope":"/tmp/parley-history.SLUQ/state/parley-vous/71a5d393d36afaa2/receipts/"},{"op":"delete","scope":"/tmp/parley-history.SLUQ/state/parley-vous/71a5d393d36afaa2/receipts/"},{"op":"create","scope":"/tmp/parley-history.SLUQ/history/"},{"op":"append","scope":"/tmp/parley-history.SLUQ/history/2026-11-22.jsonl"},{"op":"delete","scope":"/tmp/parley-history.SLUQ/history/"}]},"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}
```

The whole segment, eight lines, sorted by `t` and `seq` and abridged to the fields a timeline
reads:

```text
2026-11-22T22:35:46.090Z  01M82PDCH4…  receipt.head  count  ses_agent_one
2026-11-22T22:35:46.090Z  01M82PDCH4…  receipt.step         counted 2 regular file(s)
2026-11-22T22:35:46.090Z  01M82PDCH4…  result
2026-11-22T22:35:46.090Z  01M82PDCH4…  end
2026-11-22T22:35:46.127Z  01M82PDCJ8…  receipt.head  greet  ses_agent_two
2026-11-22T22:35:46.127Z  01M82PDCJ8…  receipt.step         greeted the caller
2026-11-22T22:35:46.127Z  01M82PDCJ8…  result
2026-11-22T22:35:46.128Z  01M82PDCJ8…  end
```

Every line carries its own `run` (§1.3), so a line read out of the shared segment is attributable
without state, and `(run, seq)` finds the rest of its run.

#### Appending under concurrent writers

The segment is opened `O_APPEND` and **one whole line goes out in one write**, which is what
orders this writer's line against every other writer's and keeps either from splitting the other.
A write that reports fewer bytes than the line is **abandoned rather than continued**: continuing
would let another process's append land inside this line, which is the failure mode worth
designing out. The stream is then dropped for the rest of the run and the failure is reported
once.

Two honest limits. The single-write guarantee is a property of local filesystems, not of POSIX:
put the stream on a local disk, not on NFS. And if a line is ever torn anyway, by a signal or a
full disk mid-write, it is one unparseable line in an otherwise fine file — a reader quarantines
it and reports it (§1.4) rather than losing the segment.

#### Retention, by whole segments

The stream is one file per UTC day, `2026-11-22.jsonl`, and retention **deletes whole segments**:
it keeps `PARLEY_VOUS_HISTORY_DAYS` of them, today's included, and unlinks the rest, recording the
deletion as a `receipt.step`. An append-only file with concurrent writers cannot be expired by
rewriting it, which is the whole reason the segments are dated; with `days` at least 1, today's
segment is never a candidate and the newest deletable one is already `days` days old, so no run
is holding it open. A dry run deletes nothing and says what it would have deleted.

`PARLEY_VOUS_HISTORY_DAYS` is an integer from 1 to 36,500; anything else, including a window so wide
that its own start date stops being a date, falls back to 14, because a retention window is not
worth failing a run over. A run that crosses midnight keeps writing to the segment it opened.

#### What the stream can contain, and why credentials cannot

**The stream is the receipt's bytes, so a credential cannot reach it unless it reached the receipt
first.** Every declared secret is replaced with `[redacted]` before any copy of a record leaves
the process (§5.3), and the sink is handed the same string the receipt was handed — not a
re-serialisation, not a second pass with its own idea of what a secret looks like. That is the
guarantee by construction, and the only one worth making: a stream whose bytes differed from the
receipt's would no longer be evidence of the same run.

What is left to protect is reach rather than content, because the same bytes now live longer and
in one place:

- The directory is created `0700` and segments `0600`, so another user on the machine cannot read
  the timeline.
- A record stored as a sidecar reaches the stream as its `sidecar` event, never as its stored
  bytes: the large payloads stay in the repository they came from.
- Nothing is sent anywhere. The stream is a local file; cross-machine sync is not part of it.

The stream's own path gets the rule the receipt's path gets: one that carries a declared secret
value is never chosen, because the bootstrap line prints it. The receipt has nowhere else to go
and fails startup; the stream is optional, so it yields — one `history.unavailable` warning and
the run carries on with no stream. The field name `history` is checked the same way, since a
secret that is a substring of it would rename the key the line prints.

The limit to be clear about: an **undeclared** secret is exactly as exposed in the stream as in
the receipt, for longer and across repositories. Declaring it is the fix, as it always was —
[`refuseSuspectedSecrets`](#refusing-a-line-that-looks-like-it-carries-a-credential) is the net
under it, and refuses a line that looks like it carries one rather than claiming to clean it.

#### A broken stream never breaks a run

A path that cannot be opened is one `history.unavailable` warning; an append that fails is one
`history.write_failed` warning and the stream is dropped. Neither is an error, neither is a sink
failure, and neither changes the exit status: §8 is informative and opt-in, so the extra sink
cannot be the thing that fails the program. The receipt is the record; the stream is a
convenience.

#### A transform on the stream copy

A sink is an observer with its own aperture. The receipt sink has the identity projection; the
shared timeline may need a narrower one, because a path, a hostname or a repository name that is
fine in a local receipt can be wrong on a stream other people and tools read. The transform is
that aperture, and it is configured **in code**:

```ts
const dropNames: HistoryTransform = (rec) => {
  if (rec.event !== "receipt.step") return rec;
  const { detail: _detail, ...rest } = rec;
  return rest;
};

const status = await main(tool, ["count", ...process.argv.slice(2)], handler, {
  history: { transform: dropNames, name: "drop-step-detail" },
});
```

It is handed the parsed record the receipt already holds — redacted, as §5.3 left it — and returns
a record to put on the stream or **nothing** to withhold the line. There is no environment
variable naming a module to execute, deliberately: a program that reads its own output policy out
of the environment can be made to run code by whoever sets it.

**The writer enforces the contract around it.** Nothing the transform does can put an invalid line
or a changed envelope on the shared timeline:

| Rule | Behaviour |
| --- | --- |
| The envelope is not the transform's | `event`, `t`, `seq`, `run` and `_schema` are taken off whatever it returns and the receipt line's are put back, so the two copies of one event agree on all five (§1.3). It may read them; it cannot change them |
| The body is re-validated | Against the schema for its **exact** advertised pair (§4.5): the schemas this package ships, plus the schema the tool declared on the emitted or error type (§4.2) |
| An unverifiable line is withheld | A pair this writer holds no schema document for, or one whose schema uses a construct the checker does not implement, is `history.transform_uncheckable`. An unchecked projection is never passed off as a checked one |
| No declared secret comes back | Each member of the returned body is compared with the receipt line's member at the same place: object members by name, array elements by index. A leaf with the same JSON text as the line's leaf there, and a member name the line's object there also has, is the line's own. The whole JSON text of the line as it would be written, envelope included, is searched for every declared value, in every spelling the writer recognises (JSON-escaped included), structure included, and an occurrence is excused only when it lies wholly inside one such leaf or name. So a field name or writer scalar equal to a secret, or a `[redacted]`, left where it was never withholds the line, and a place that held a declared value may hold only that value afterwards. Anything else withholds it: a declared value in a changed or added leaf, member or element, across several of them, across a changed piece and the text beside it, or at a joint that a dropped member or a new order made. An array element shifted to another index by an earlier one dropped counts as changed (flyingrobots/parley#205) |
| Everything that goes wrong is a warning | A throw is `history.transform_failed`; a body that no longer validates is `history.transform_invalid`; a body that carries a declared secret value outside the leaves and member names the transform left as the receipt line had them is `history.transform_unredacted`. Each names the withheld `seq`, goes to stderr and the receipt, and leaves the exit status exactly where it was (§6.1) |

**The stream copy says it is a projection.** Its first line for the run is a
`parley-vous.history.transform` naming the transform and the SHA-256 of its source text as the runtime
renders it. Captured from the `count` example above with `dropNames` configured, on 2026-11-22:

```jsonl
{"event":"history.transform","t":1795390370293,"seq":1,"run":"01M82SNWFCYTA4NZ7K43TESPAT","name":"drop-step-detail","sha256":"3d6f8595191136c54884fe832e0fb0242116bf967441074e7c0cf577108319f3","losses":{"known":"unknown"},"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.history.transform","version":"1.0.0"}}
```

The digest is honestly what it says: a digest of **source text as the runtime renders it**, not of
a build. Two transforms with different source differ; one function closing over different values
has the same source and the same digest, so name the configuration when that distinction matters.

That line reaches the stream and no other sink, so it takes a `seq` the receipt has no line at. The
receipt accounts for the gap rather than leaving it unexplained — the same run's receipt, whose
step at `seq 4` still carries the names the stream copy dropped:

```jsonl
{"event":"receipt.step","t":1795390370294,"seq":3,"run":"01M82SNWFCYTA4NZ7K43TESPAT","decision":"the shared stream's copy of this run is a projection by drop-step-detail","because":"a history transform is configured, so the stream copy is narrowed and says so: seq 1 is its parley-vous.history.transform line, which reaches the stream alone and is why this receipt has no line at that seq. The transform's source digests to 3d6f8595191136c54884fe832e0fb0242116bf967441074e7c0cf577108319f3. The receipt is never projected (§8, informative)","producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}
{"event":"receipt.step","t":1795390370294,"seq":4,"run":"01M82SNWFCYTA4NZ7K43TESPAT","decision":"counted 2 regular file(s)","because":"directories and special files are not files; only regular files count","detail":{"names":["b.txt","a.txt"]},"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}
```

Withholding leaves a `seq` gap on the stream and nowhere else. `bun run doctor --history
SEGMENT.jsonl` reads a segment and reports both, here for a `what-ran` transform that withholds
every `receipt.step`:

```text
PROJECTION  01M82SPNTW39HDZABES1HFYRAC  what-ran  5dde666fc322…  (history:1)
GAP         01M82SPNTW39HDZABES1HFYRAC  seq 3 is not in this copy
GAP         01M82SPNTW39HDZABES1HFYRAC  seq 4 is not in this copy
SEGMENT     4 line(s); 1 run(s), 1 projected, 2 gap(s), 0 without end, 0 unparseable
```

**With no transform configured none of this happens**: no opening line, no step, no projection and
no difference in any byte. A transform configured with no stream is equally inert.

##### Re-validating inside the core and standalone

During a run, the bundled WebAssembly core re-validates projected lines and redacted records
against its bounded JSON Schema subset (`type`, `const`, `enum`, `required`, `properties`,
`additionalProperties`, `items`, `uniqueItems`, the length, size and range bounds, `format` for `json-pointer`
and the six `parley-vous-*` names, `not`, `anyOf`, `allOf`, `oneOf` and `if`/`then`/`else`), and
**reports** a keyword it does not implement (including `pattern`, ADR 0002) rather than ignoring
it, which is the difference between a bounded checker and a quiet one. The subset check walks the
whole schema document before any record is checked, because a keyword nested under a property that
record happens not to carry would otherwise go unnoticed and "we checked the parts we understood"
is the one claim this must not make. A test asserts every schema this package ships is inside the
subset, so a future draft reaching for `$ref` fails there rather than silently going unchecked. A
tool whose own type needs a construct outside the subset will see its projected lines withheld as
`history.transform_uncheckable`, an unchanged record warn `output.record_unchecked` once per
schema pair, and a record of that type in which a declared secret was replaced withheld as
`redaction.schema_unchecked` ([above](#a-record-redaction-made-invalid)), which is the fail-closed
direction: better a gap you can see than a line nobody checked. The standalone `checkRecord` and
`schemaSubsetGap` helpers in `src/write/check.ts` remain available for offline checking and keep
ECMAScript `pattern` support.

#### A built-in: declaredProjection

The common reason to project the stream is a list the caller already knows: a username in a
path, a hostname, a private repository name — fine in a local receipt, wrong on a shared
timeline. Writing that scrub by hand risks getting longest-first replacement or key renaming
subtly wrong, so this package ships it (flyingrobots/parley#59):

```ts
import { declaredProjection } from "parley-vous/write";

await main(tool, argv, handler, {
  history: { transform: declaredProjection(["db-prod-7"]) },
});
```

It applies the **same scrubber** the receipt's own redaction uses (§5.3) to the stream copy's
body alone: longest value first, so a value that contains another is replaced whole and leaves no
tail, and a key that carries a declared value is renamed. The envelope — `event`, `t`, `seq`,
`run`, `_schema` — is read off the record and put back untouched; it is never the scrub's to touch,
even when a declared value happens to equal one of those fields' own value (the literal event name
`"result"`, say).

**The writer's own identity scalars are exempt too, at any depth.** A record the receipt holds may
itself be writer-built (`receipt.head`, `end`), and fields like `tool`, `v`, `inv`, `sha256`,
`name`, `id`, `version` and `code` carry no pattern a validator would reject a corrupted value by
— they are plain strings. Without this, a declared value that happened to coincide with, say, the
tool's own name would silently rename `tool` on the stream's head, with nothing to catch it. This
is the same `DIGEST_KEYS` the receipt's own redaction of a writer-built record already exempts
(`src/write/run.ts`); `argv` is not one of them, so the same declared value legitimately still scrubs
there, since it is the tool's own caller-chosen data.

**An empty declared set configures no transform at all.** `declaredProjection([])` returns
`undefined` rather than an inert identity function, so `MainOptions.history.transform` is itself
`undefined`: the writer's own check never builds a projection for it, and the stream copy carries
no `parley-vous.history.transform` opening line — the run that existed before the built-in did.

**The opening line never discloses what was declared.** The returned function is declared with a
literal name rather than built by string assembly, so its name on the stream is always the literal
`declaredProjection`, whatever was declared; and the SHA-256 digest the line also carries is of the
function's *source text*, which only ever closes over the declared values and never embeds them —
two different declared sets digest identically.

Captured from `count` 0.1.0 with `declaredProjection(["db-prod-7"])` configured, against a working
directory holding `readme.txt` and `db-prod-7-backup.txt`, on 2026-11-22. The receipt's step names
both files; the stream copy's does not, and the value is absent from the stream end to end:

```jsonl
{"event":"receipt.step","t":1795391463645,"seq":4,"run":"01M82TQ85WMZ7X3AA0R2DW3M7G","decision":"counted 2 regular file(s)","because":"a declared hostname in one of the names is fine in the receipt and wrong on the shared timeline","detail":{"names":["db-prod-7-backup.txt","readme.txt"]},"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}
```

```jsonl
{"event":"receipt.step","t":1795391463645,"seq":4,"run":"01M82TQ85WMZ7X3AA0R2DW3M7G","decision":"counted 2 regular file(s)","because":"a declared hostname in one of the names is fine in the receipt and wrong on the shared timeline","detail":{"names":["[redacted]-backup.txt","readme.txt"]},"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}
```

#### Refusing a line that looks like it carries a credential

Declared redaction (§5.3) replaces what the program declared. It cannot catch a secret nobody
declared, and the stream is where that gap costs most: a receipt lives one run's lifetime, while a
segment lives for the retention window and is read by more observers than the run that wrote it.

`refuseSuspectedSecrets()` is a built-in transform that **withholds** any line whose body matches
one of a documented list of token shapes, and says so under its own code:

```ts
import { refuseSuspectedSecrets } from "parley-vous/write";

await main(tool, argv, handler, { history: { transform: refuseSuspectedSecrets() } });
```

**It refuses; it never rewrites.** A heuristic must not claim the certainty that rewriting implies,
and replacing the matched span would put a record on the stream that looks checked and differs from
the receipt's copy of the same event in a way nothing records. So a false positive costs **one
withheld stream line** and never a changed value in the receipt.

The shapes ship as data in `src/write/transforms/secret-patterns.ts` — a name, a regex source and one
line of rationale each — so reviewing what is refused is reading a table rather than reading code:

| Pattern | Regex source |
| --- | --- |
| `aws.access_key_id` | `\bAKIA[0-9A-Z]{16}\b` |
| `github.token` | `\bgh[opsur]_[A-Za-z0-9]{36}\b` |
| `github.fine_grained_pat` | `\bgithub_pat_[A-Za-z0-9]{22}_[A-Za-z0-9]{59}\b` |
| `slack.token` | `\bxox[abpr]-[0-9A-Za-z]{8,}(?:-[0-9A-Za-z]{8,}){0,3}\b` |
| `google.api_key` | `\bAIza[0-9A-Za-z_-]{35}(?![0-9A-Za-z_-])` |
| `pem.private_key` | `-----BEGIN (?:[A-Z0-9]+ )*PRIVATE KEY-----` |
| `jwt` | `\beyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}(?![A-Za-z0-9_-])` |
| `http.bearer_token` | `\bBearer\s+[A-Za-z0-9._~+/=-]{20,}` |
| `npm.token` | `\bnpm_[A-Za-z0-9]{36}\b` |
| `stripe.live_key` | `\b(?:sk\|rk)_live_[0-9A-Za-z]{10,}\b` |

Every one is anchored and length-bounded, and every one is a prefix a vendor assigns and documents,
so a match is evidence about the string's provenance rather than about its entropy. There is
deliberately no "forty hex characters" entry: it would refuse every SHA-1. Each has a positive and
a negative sample in the suite, and the walk is over the shipped list, so a new entry without
samples fails a test. `SECRET_PATTERNS` is exported: pass
`refuseSuspectedSecrets([...SECRET_PATTERNS, ...mine])` to add to the list, a list of your own to
replace it, and `[]` for the identity.

**Captured from a real run** on 2026-11-22: a `release notes` tool that reads a token and forgot to
declare it, with the built-in configured and a planted GitHub-shaped token (`ghp_` and
`0123456789abcdefghij0123456789abcdef`, which is the right length and clearly nobody's). The
receipt carries the line, value and all, because the receipt is the record and nothing was
declared:

```jsonl
{"event":"receipt.step","t":1795392220912,"seq":4,"run":"01M82VEBQ5BGHTP5KTFMPKN8MQ","decision":"read the release token from the environment","because":"the token is not in the command's secrets list, which is the hole this refuses to widen","detail":{"token":"ghp_0123456789abcdefghij0123456789abcdef","repo":"flyingrobots/parley"},"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}
```

The stream does not. stderr and the receipt carry one warning instead, naming the withheld `seq`,
the shape and the JSON Pointer — and never the matched text, which would put the suspect on stderr
and back on the stream through the warning's own copy:

```jsonl
{"event":"warning","t":1795392220912,"seq":5,"run":"01M82VEBQ5BGHTP5KTFMPKN8MQ","code":"history.suspected_secret","problem":"the body of seq 4 matches the github.token shape at /detail/token, so that line is not on the shared stream; the receipt is unaffected and still carries the value","remedy":"declare the value as a secret in the command's secrets list (spec §5.3) so it is replaced in the receipt too, or keep it out of the record; an unlisted shape passes, and a legitimate value that matches costs this one stream line","producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.warning","version":"1.0.0"}}
```

The run's exit status is 0: a withheld line is a warning and warnings never change it (§6.1). The
doctor reads the gap off the segment, from the same run:

```text
PROJECTION  01M82VEBQ5BGHTP5KTFMPKN8MQ  refuseSuspectedSecrets  262e75ca7d76…  (history:1)
GAP         01M82VEBQ5BGHTP5KTFMPKN8MQ  seq 4 is not in this copy
SEGMENT     6 line(s); 1 run(s), 1 projected, 1 gap(s), 0 without end, 0 unparseable
```

**The limits, stated rather than implied.** This refuses what it recognises, and recognition is a
floor:

- **An unlisted shape passes.** A vendor's new prefix, an internal token format, a password: none
  of them are here, and none of them are refused.
- **A token split across two string values passes.** The scan is per value and claims nothing about
  what concatenating two of them would spell.
- **A token used as an object key passes.** Keys name fields; a value is what a program carries.
- **A legitimate value that matches is withheld.** A commit message quoting a key id, a fixture, a
  test key with a live prefix: each costs one stream line. The receipt still has it.
- **The envelope is never scanned**, because `event`, `t`, `seq`, `run` and `_schema` are the
  writer's and one unlucky run id would otherwise withhold every line of a run.
- **The head is not exempt, and it is the likeliest line to match.** It echoes `argv` and
  `resolved` (§5), so an undeclared token on the command line withholds the whole head and the
  stream copy of that run then has no head at all: no `tool`, no `v`, no `effects` for a reader of
  the segment. The gap is reported like any other, the receipt is complete, and the status does not
  move — but the honest reading of that copy is "a run happened and the stream cannot say what it
  was".

The warning names a JSON Pointer, which is built from the record's own keys, and a key can be a
token too. When the pointer itself matches a shape the warning names the shape and not the
pointer: a line withheld for one suspected secret must not put a different one on the stream
through the warning that explains it.

Declaring the value as a secret (§5.3) is the real protection, and the warning's `remedy` says so.
This is the net under it.

**With `declaredProjection`.** The package ships no composition helper; composing two transforms
is the caller's function, and it is four lines — pass a refusal on untouched, hand a record to the
next:

```ts
const declared = declaredProjection(["db-prod-7"])!;
const suspect = refuseSuspectedSecrets();
const both: HistoryTransform = (rec) => {
  const out = declared(rec);
  return out && !isHistoryRefusal(out) ? suspect(out) : out;
};
```

**The writer's identity keys are scanned too.** `declaredProjection` skips `tool`, `v`, `inv`,
`sha256`, `name`, `id`, `version` and `code` (`DIGEST_KEYS`) because it *rewrites*, and rewriting
one of those would corrupt an identity nothing re-checks. This built-in never rewrites, so the
reason does not apply, and skipping them would only be a hole: a token in a tool's `name` would
pass. A hex digest matches no shape here, because every shape is a vendor prefix. The cost is a
withheld line if a tool names itself like a token, which is the right outcome.

##### A transform may refuse, not only withhold

flyingrobots/parley#57 gave a transform two answers: a record to project, or nothing to withhold
the line. Nothing is a gap with no reason attached, which is right for "the shared timeline does not
carry step detail" and wrong when the reason is the point. So there is a third:

```ts
import { refuse } from "parley-vous/write";

const offTimeline: HistoryTransform = (rec) =>
  rec.event === "receipt.step" ? refuse("policy.off_timeline", `seq ${rec.seq} is not for the shared timeline`) : rec;
```

The writer withholds the line and raises one `warning` carrying that `code`, `problem` and
`remedy`, on stderr and in the receipt, leaving the exit status alone — the same treatment the four
`history.transform_*` codes get, under a code the transform chose. A refusal is a value rather than
a throw because a throw already means something in #57's contract (`history.transform_failed`: the
transform is broken), and because a value composes: a wrapping transform can read a refusal and
pass it on without an exception handler.

The code is the transform's; the namespace is still the writer's. A refusal whose `code` is not
spec §6's shape, or whose `problem` is empty, is `history.transform_failed` — the transform being
broken, like any other way of being broken. A refusal whose `code` carries a declared secret value
is `history.transform_unredacted`, because a diagnostic's `code` is the one string §5.3 does not
scrub, so a refusal cannot become the way a secret leaves. `refuse()` checks the first two at the
point the refusal is written.

##### Five decisions the owner may overrule

flyingrobots/parley#60 asked for a built-in and a pattern list; these are judgement calls rather
than consequences of the issue:

1. **A refusal is a return value, not a throw.** The issue allowed either. A value keeps "it threw"
   meaning "it is broken" and composes without exception handlers. Overrule by mapping a typed
   error in `Run`'s `projectOne` instead of `isHistoryRefusal`.
2. **The refusal's `problem` names the `seq`, and the writer does not append it.** The transform is
   handed the record, so it has the `seq`; the writer never edits a sentence it did not write. The
   cost is that a hand-written refusal can omit it. Overrule in `Run`'s `refused` in `src/write/run.ts`.
3. **Object keys are not scanned, only values.** A key names a field. The writer's own §5.3
   scrubber does rename keys, because there the value was declared and the certainty is earned.
   Overrule in `findSuspectedSecret`'s walk in `src/write/transforms/secrets.ts`.
4. **A caller's pattern list replaces the default rather than extending it**, so whoever passes one
   is reviewing exactly what they refuse on. `[...SECRET_PATTERNS, ...mine]` is the extension, and
   it is one line.
5. **The first match wins and the scan stops.** A refusal needs one reason, not an inventory, and
   the line is withheld either way. Overrule by collecting every hit before refusing.

The list itself is the sixth: ten shapes, chosen for published prefixes and bounded lengths. Adding
one is a row and two samples; removing one is a row and two samples.

#### Three more decisions the owner may overrule

flyingrobots/parley#57 left the shape of the enforcement to the implementation. These three are
judgement calls rather than consequences of the issue:

1. **A line the writer cannot re-validate is withheld, not passed through.** A tool-owned type
   with no declared schema (spec §4.2 asks for one, and discovery refuses a missing tool-owned
   output schema with `startup.declaration_invalid` and status 3) therefore does not reach a
   projected stream. The alternative is to pass it through unchecked, which would make "nothing a
   projection does puts an invalid line on the shared timeline" false.
2. **The receipt records the `seq` the opening line took, as a `receipt.step`.** The transform line
   is stream-only, so without this the receipt has an unexplained gap at that `seq`. The cost is
   one extra line and one extra `seq` in every projected run's receipt. Overrule by deleting
   `noteProjection`'s `step` call.
3. **A transform may withhold `end`.** Nothing exempts the terminal event, so a copy on the stream
   can end without one, and a reader sees incomplete lifecycle evidence for a run that in fact
   completed — which is what §3.3 says that evidence means. The doctor's segment mode counts such
   copies (`0 without end` above). Overrule by exempting `end` in `project`.

A fourth thing worth stating rather than deciding: the number of warnings is not the number of
withheld lines. A warning is itself a record, so it goes through the transform too, and a
transform that fails on a warning line withholds it **without warning again** — otherwise one
failure would generate another for ever. The stream's gaps, not the warning count, are the ground
truth for what a copy is missing.

#### Two decisions the owner may overrule

flyingrobots/parley#3 left scope, expiry and redaction open and asked for a recommendation.
These are the recommendations, implemented:

1. **Scope and expiry: one stream per user per machine, as dated daily segments, keeping
   `PARLEY_VOUS_HISTORY_DAYS` of them (default 14).** Scope is the machine and the user because that is
   what makes the timeline worth reading — every tool, repository, agent and session on the
   machine in one place. Expiry is by age in whole files because an append-only file with
   concurrent writers can be expired by unlinking and not by rewriting. Overrule by changing
   `HISTORY_DEFAULT_DAYS` in `src/write/history.ts`, or `resolveHistory`'s state path for a different
   scope; nothing else depends on either.
2. **Redaction: none of the stream's own, with owner-only permissions, no sidecar bodies and no
   network instead.** The reasoning is the section above. Overrule by filtering in `Run`'s mirror
   in `src/write/run.ts`, the single place the receipt's bytes are handed to the sink.

### Exceptions the protocol names

These are the places the writer's promises do not reach, named as spec §6 asks:

- A hard crash inside a native dependency or a signal kill ends the process without `end`; a
  reader sees incomplete lifecycle evidence, which is what spec §3.3 says it is.
- A library that writes to file descriptor 1 or 2 directly, rather than through `console`, puts
  its bytes on the stream. Spec §1.4 tells readers to quarantine such lines; the writer cannot
  intercept them.
- A timer or callback that logs after `end` has nothing to be captured into; its text reaches the
  stream, and the process should exit promptly after `main` returns.
- A source resolver runs before the bootstrap line and may have side effects of its own.
- A configured history transform is the tool's own code in the tool's own process. The writer
  refuses what it returns when it is invalid, uncheckable or carries a declared secret, but it
  cannot stop that code from writing elsewhere itself; the enforcement is over what reaches the
  stream through the writer.

The writer uses synchronous writes so that on every other path the receipt is complete.

## Reading: `parley-vous/read`

The reader. It opens the receipt bundles a repository has accumulated and hands back every run's
records, each labelled by how well it is established: validated against the schema for its exact
pair, partially checked, or passed through unvalidated because its type is not ours to validate.

A read is recorded under the package's identity, `parley-vous` at the package's version, where
`@flyingrobots/parley-read` recorded `parley-read` (flyingrobots/parley-vous#216).

A read over those records states who it is for, what shape of answer it wants and how big an
answer it will accept, is refused when it cannot, and is itself recorded as a run with a receipt
(§9) — so the next read can see what was asked. The shape it asks for **orders** the answer: §9's
purpose is the ranking function, and it never removes a record. The size it will accept **bounds**
the answer, and the read answers with a digest that says what the bound left out, so a later
reader cannot mistake a digest for the whole. A drill-down opens the records a digest names, by
`(run, seq)`, in full — a sidecar's contents included — with one outcome per id, and it is recorded
as a read too.

The rules it keeps are the ones the specification binds a *reader* to — §1.4 buffering and
quarantine, §5.4's unterminated tail, §1.3's `(run, seq)`, §4.5 and §4.6 on exact-pair resolution,
and §5 on sidecars — because the cases §6 calls unconstrainable will happen, and a reader that
aborts on the first stray byte is broken by exactly the case the spec admits.

The schemas it resolves against are the package's one bundle: the repository's top-level files
and every released snapshot of another version of the same message, copied from `schemas/` at the
commit recorded in `src/schemas.ts`: the same JSON value up to a double's precision, pinned by commit and by each file's digest (spec §4.5; see `copy.inexact` in [Releasing the spec and its schemas](../../../docs/workflows/release-spec/README.md)). Today that is the nineteen `parley-vous.*`
messages at `1.0.0`, drafts until the next spec release. A schema released under a `parley.*` id is
not a version of any of them (spec v0.3, History), so a line a pre-rename writer stamped
`parley.*` is a tool's line to this reader, passed through `unvalidated` (flyingrobots/parley-vous#212).

Every line on this page quoted as captured was captured before the rename to Parley-vous. Its
`_schema` stamp has been rewritten to the `parley-vous.*` pair at `1.0.0` that this version
writes (flyingrobots/parley-vous#212), and each path in it to the `.parley-vous` directory and the
`parley-vous` state directory this version uses (flyingrobots/parley-vous#214). Nothing else in
the line was changed, so a byte count or digest in one describes the line as it was captured.

### Loading a directory's receipts

```ts
import { loadReceipts } from "parley-vous/read";

const load = loadReceipts({ cwd: "/work/site" });

for (const bundle of load.bundles) {
  console.log(bundle.run, bundle.status, bundle.records.length);
  for (const defect of bundle.defects) console.log(defect.code, defect.section, defect.problem);
}
```

`loadReceipts` looks in both places the writer could have put a receipt for that working
directory (§5): `.parley-vous/receipts/` under it, and `$XDG_STATE_HOME/parley-vous/<repo-hash>/receipts/`.
It creates nothing and reports each location present or absent. A single file is read with
`readReceiptFile(path)`.

A receipt file the loader cannot open at all is reported as a `receipt.unreadable` defect in
`load.defects` rather than losing the rest of the directory; `readReceiptFile`, given one path by
name, throws instead. Passing `sidecars: false` skips sidecar resolution and reports each sidecar
`unchecked` — never `intact`, since nothing about its stored bytes was established.

A segment of the shared history stream (§8) is read beside the receipts when a caller names one,
and never looked for otherwise, because the stream is opt-in and the format never requires it:

```ts
const load = loadReceipts({ cwd: "/work/site", history: ["/var/lib/parley/history/2026-11-22.jsonl"] });
```

A copy of a run on that stream may be a **projection** of the receipt copy, so where two copies of
one `(run, seq)` differ the loader returns the one from the source that carries no
`parley-vous.history.transform` line for that run and records the other as a projection — by name, by
the digest of the transform's source text, and by which `seq` values it superseded or withheld.
`readHistorySegment(path)` reads one segment on its own. The rule, and the two edges it has, are
[the living reference](../../../docs/topics/parley-read/README.md#the-least-projected-copy).

### A captured load

Two runs of the writer's own `count` example in one directory, then one `loadReceipts` over it, on
2026-11-22. The first run's receipt, five lines:

```jsonl
{"event":"receipt.head","t":1795387199029,"seq":1,"run":"01M82PN3HG54ZAZJSXV18T9Y8G","tool":"count","v":"0.1.0","argv":["count","files"],"resolved":{"command":"files","args":[]},"inputs":[{"path":"a.txt"}],"effects":{"reads":["<cwd>/*"],"writes":[],"network":false,"idempotent":true,"bookkeeping":[{"op":"create","scope":"/private/tmp/parley-read-readme.nJpgGP/work/.parley-vous/receipts/"},{"op":"create","scope":"/private/tmp/parley-read-readme.nJpgGP/work/.parley-vous/.gitignore"},{"op":"delete","scope":"/private/tmp/parley-read-readme.nJpgGP/work/.parley-vous/receipts/"},{"op":"create","scope":"/private/tmp/parley-read-readme.nJpgGP/state/parley-vous/07576214773c1613/receipts/"},{"op":"delete","scope":"/private/tmp/parley-read-readme.nJpgGP/state/parley-vous/07576214773c1613/receipts/"}]},"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}
{"event":"receipt.step","t":1795387199030,"seq":2,"run":"01M82PN3HG54ZAZJSXV18T9Y8G","decision":"counted 2 regular file(s)","because":"only regular files count","detail":{"n":1},"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}
{"event":"result","t":1795387199030,"seq":3,"run":"01M82PN3HG54ZAZJSXV18T9Y8G","files":2,"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"count.result","version":"1.0.0"}}
{"event":"receipt.inputs","t":1795387199030,"seq":4,"run":"01M82PN3HG54ZAZJSXV18T9Y8G","inputs":[{"path":"a.txt","sha256":"2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"}],"inv":"e6b8b0500dd5cf505567fdb26762bfad915e9dd5ac097d5c994814a6ebff4301","producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.receipt.inputs","version":"1.0.0"}}
{"event":"end","t":1795387199030,"seq":5,"run":"01M82PN3HG54ZAZJSXV18T9Y8G","status":0,"receipt":"/private/tmp/parley-read-readme.nJpgGP/work/.parley-vous/receipts/01M82PN3HG54ZAZJSXV18T9Y8G.jsonl","redacted":false,"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}
```

What the load returned. These blocks are fragments of a JavaScript value, not protocol messages,
so they carry no `_schema`; `load.locations` first — the state directory was never needed, so it
does not exist, and that is reported rather than treated as an error:

```json illustrative
[
  { "where": "repo", "dir": "/private/tmp/parley-read-readme.nJpgGP/work/.parley-vous/receipts", "present": true },
  { "where": "state", "dir": "/private/tmp/parley-read-readme.nJpgGP/state/parley-vous/07576214773c1613/receipts", "present": false }
]
```

Then `load.bundles[0]`, with each record projected to its `seq`, `event` and validation state; a
real record also carries the file and line it was read from, how many copies carried it, whether
it came from a sidecar, and the record itself:

```json illustrative
{
  "run": "01M82PN3HG54ZAZJSXV18T9Y8G",
  "sources": [{ "where": "repo", "receipt": "/private/tmp/parley-read-readme.nJpgGP/work/.parley-vous/receipts/01M82PN3HG54ZAZJSXV18T9Y8G.jsonl" }],
  "records": [
    { "seq": 1, "event": "receipt.head", "validation": "validated" },
    { "seq": 2, "event": "receipt.step", "validation": "validated" },
    { "seq": 3, "event": "result", "validation": "unvalidated" },
    { "seq": 4, "event": "receipt.inputs", "validation": "validated" },
    { "seq": 5, "event": "end", "validation": "validated" }
  ],
  "terminated": true,
  "status": 0,
  "redacted": false,
  "reuse": { "unavailable": false, "reasons": [] }
}
```

And `load.counts` over both runs:

```json illustrative
{ "bundles": 2, "records": 10, "validated": 8, "invalid": 0, "partial": 0, "unvalidated": 2, "quarantined": 0, "duplicates": 0 }
```

The `result` at `seq: 3` is `count.result`, a type this reader ships no schema for and must not
validate against another (§4.6), so it is returned and reported as unvalidated — two of them
across the two runs, which is where `counts.unvalidated` comes from. The four `parley-vous.*` lines in
each receipt were validated against the schema for their exact advertised pair.

### A captured projection

The same `count` example once more, on 2026-11-22, with a transform on its history sink that
drops a step's `detail` and withholds the `result` altogether: the stream copy carries what ran,
not what the run looked at. The segment it appended to is named for the UTC day, so the file is
`2026-11-23.jsonl`. The receipt is untouched, and the stream copy opens by saying what it is:

```jsonl
{"event":"history.transform","t":1795392112424,"seq":1,"run":"01M82VB1S1W9PX56H9N0XZ4RTC","name":"what-ran","sha256":"1e40e80ba99445be0f933b8628c34eeef8883a28037a9998161af8b91dfcc00a","losses":{"known":"unknown"},"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.history.transform","version":"1.0.0"}}
```

That line's `seq: 1` is the stream's alone, which is why this run's receipt starts at `seq: 2`. The
step at `seq: 4` is where the two copies part — the receipt's first, then the stream's:

```jsonl
{"event":"receipt.step","t":1795392112425,"seq":4,"run":"01M82VB1S1W9PX56H9N0XZ4RTC","decision":"counted 2 regular file(s)","because":"only regular files count","detail":{"names":["a.txt","b.txt"]},"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}
{"event":"receipt.step","t":1795392112425,"seq":4,"run":"01M82VB1S1W9PX56H9N0XZ4RTC","decision":"counted 2 regular file(s)","because":"only regular files count","producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}
```

One `loadReceipts` over the working directory, handed that segment, returns the receipt's bodies
and one note. A `Projection` is a fragment of a JavaScript value and not a protocol message, so it
carries no `_schema`:

```json illustrative
{
  "file": "/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-projection-3mcGOu/history/2026-11-23.jsonl",
  "where": "history",
  "name": "what-ran",
  "sha256": "1e40e80ba99445be0f933b8628c34eeef8883a28037a9998161af8b91dfcc00a",
  "seq": 1,
  "superseded": [4],
  "withheld": [5],
  "sole": false
}
```

The six records it came back with, projected to what this page is about:

| `seq` | `event` | `copies` | `projected` | |
| --- | --- | --- | --- | --- |
| 1 | `history.transform` | 1 | yes | the stream's opening line, a record of its own, validated against `parley-vous.history.transform` 1.0.0 |
| 2 | `receipt.head` | 2 | no | identical in both copies |
| 3 | `receipt.step` | 2 | no | the writer's own note that the stream copy is a projection, and which `seq` its opening line took |
| 4 | `receipt.step` | 2 | no | **the receipt's body, with its `detail`.** The stream's narrowed copy is superseded |
| 5 | `result` | 1 | no | withheld from the stream, so the receipt's copy is the only one there was |
| 6 | `end` | 2 | no | identical in both copies |

No defects. `superseded: [4]` and `withheld: [5]` say exactly what the projection did, and nothing
in the answer is a narrowed body.

### Making a read

A read states an `asker`, a `view` and a `window`. The first two are never inferred — §2.1 forbids
inventing an identity and there is no privileged view — so a read that cannot state them is
refused rather than answered under a guess. The shapes and the vocabulary are
[the reader representation](../../../docs/topics/reader/README.md).

```ts
import { queryReceipts } from "parley-vous/read";

const now = Date.now();
const outcome = await queryReceipts({
  asker: { tool: "claude-code", cwd: "/work/site", task: "flyingrobots/parley#48" },
  view: "what-ran",
  window: { from: now - 86_400_000, to: now },
  note: "what has run in this directory today",
}, { cwd: "/work/site" });

if (outcome.refused) for (const r of outcome.refusals) console.error(r.code, r.problem, r.remedy);
else console.log(outcome.records.length, "of", outcome.counts.inWindow, "—", outcome.digest.loss);
```

`asker.cwd` is inferred from the directory the read was made against when the caller states none,
and `asker.task` comes from the request; everything else is refused rather than guessed. A `cwd`
that is not absolute, an empty `task` and an empty `note` are refused too, rather than emitted as
a line that fails its own schema.

An accepted read is a run: it emits `parley-vous.query` through
[`parley-vous/write`](#writing-parley-vouswrite) into a receipt beside the ones it read, so
the loader finds the question on the next read and a result can name the query it answers by
`(run, seq)`. A **refused** read is not a run and records nothing — no receipt, no `.parley-vous`
directory, nothing written — because §9 records a question that was asked, and a question nobody
could state has no asker to attribute it to. Its refusals carry §6's fields, so a caller that is
itself a parley tool can hand one straight to `run.error`:

```json illustrative
{
  "code": "query.view_missing",
  "field": "view",
  "problem": "the read states no view, and there is no privileged view to fall back on",
  "remedy": "state one of: what-ran, what-failed, what-changed, how-it-decided, everything; a guessed view is a different answer to a different question, and the caller cannot see it",
  "section": "§9"
}
```

#### What a read records, and what it applies

| Field | Recorded | Applied |
| --- | --- | --- |
| `asker` | Verbatim, `tool` required | Nothing branches on it: two askers asking the same thing get the same answer |
| `view` | Verbatim, one of five tokens | **The order.** It ranks the answer and filters none of it (below) |
| `budget` | Verbatim, defaulted to `{"records": 20}` and the answer says it defaulted | **The bound.** `records` bounds how many records the answer names; `bytes` bounds the digest's line; `ms` is a deadline for the whole read (below) |
| `window` | Verbatim, two timestamps inclusive at both ends | Yes: the answer is the records inside it, ordered by the view, with `(t, run, seq)` ascending as the last part of the key |
| `note` | Verbatim | Never parsed |
| `fold` | Only when stated, a boolean; anything else is refused `query.fold_invalid` | `false` turns [the fold](../../../docs/topics/parley-read/README.md#runs-of-one-invocation-are-named-once) off, and the lens echoes it. Absent or `true`, runs of one invocation with one result are named once |

#### The digest, and what it left out

The first response is a **`parley-vous.lens` 1.0.0 record** — the message decided in
[flyingrobots/parley#46](https://github.com/flyingrobots/parley/issues/46), not a new one. It goes
through the writer onto the read's stream and into the read's receipt, so the digest is evidence
and the loader reads it back `validated` against that exact pair. It names the query it answers by
`(run, seq)`, the asker, the view, the window, the budget **actually applied**, the records it
holds by `(run, seq)` — the way back a drill-down needs — and the loss:

| Budget field | What it bounds |
| --- | --- |
| `records` (required) | **The count.** At most this many records are named, and `answer.records` holds exactly those |
| `bytes` (optional) | **The line.** The lens line as written, serialised JSON plus its newline in UTF-8, is at most this many bytes; records are dropped from the tail of the ranking until it fits |
| `ms` (optional) | **The whole read, as a deadline**, measured on `opts.clock` from the call and checked after the load, after the ranking and before the digest is written (flyingrobots/parley#71) |

`loss.excluded` is always there, zero included — an absent count and a count of zero are different
claims — and `loss.bound` is `none` only beside a count of 0, which the schema refuses to pair any
other way. So a digest that left something out says so structurally rather than in prose. A read
whose load could not read a receipt or a history segment (`load.defects`) never says `none`, because
that source's records may be in the window, and it warns `read.source_unreadable` on its own run
(flyingrobots/parley-vous#532). What it
excluded is not returned by another route and is named by no id, so it is reached by reading again
under a wider budget, not by a drill-down. `counts.inWindow` and
the ranking's tier census still describe the whole window the digest was drawn from, so the caller
can see it is not the whole without being handed what it cut.

#### A budget the read cannot meet

A read whose deadline passes at a check, or whose `budget.bytes` cannot hold even a digest naming
no records, **declines** (flyingrobots/parley#71). It is still a recorded run — its `parley-vous.query`
is in its receipt — but it writes no lens: it never answers from a partial load, and never writes
a line over a stated bound. It reports one `parley-vous.error`, code `query.over_budget`, whose
`detail` states the `bound` that declined, the `phase` it stopped at, the budget `given`, what was
`measured`, a budget that would have been `sufficient` where that is known (exactly, for bytes:
the size of the smallest digest) and the elapsed time as `at_least` when phases were still to run.
The run ends with status 2, and `queryReceipts` returns `{refused: false, declined: true, decline,
…}` rather than throwing:

```ts
const out = await queryReceipts(
  { asker: { tool: "my-agent" }, view: "what-failed", window: { from: 0, to: Date.now() }, budget: { records: 20, ms: 50 } },
  { cwd: process.cwd() },
);
if (!out.refused && out.declined) console.error(out.decline.problem, out.decline.sufficient, out.decline.atLeast);
```

The deadline is measured on `opts.clock`, monotonic by default and replaceable so a test can script
it. The full rules, and a captured decline, are in
[the reader page](../../../docs/topics/parley-read/README.md#when-a-read-declines).

#### The view orders the answer, and filters none of it

Spec §9: the purpose shapes the result, and it is the **ranking function** rather than a filter
applied afterwards. One total order on a key per record, compared left to right:

1. **the failure surface of the runs that failed**, when the view is an answer about a change — a
   read made in order to change something is a read made in order not to repeat a failure. A
   `warning` from a run that went on is not a failure (§6.1) and is placed by the view's own
   surface instead;
2. **the view's own surface** — the records the view is about, above the records it is not;
3. **`(t, run, seq)` ascending** — so a view whose surface no record touches leaves the answer
   exactly as it was.

Under a view that implies a change, a failed run's records also rank above an `undetermined` run's,
and those above a run known to have succeeded — within a tier, never across one.

`rankRecords(query, records)` is that order on its own: a pure function from an accepted query and
records to the same records, reordered. It reads nothing, writes nothing and records nothing, and
it **returns every record it was given** — over-filtering is the failure mode §9 warns about, so
nothing is dropped at any tier. The digest's bound is applied one step later, above the full
order, which is the only place a cut can state its own loss honestly. `answer.ranking` carries
each named record's `rank`, `tier`, `outcome` and the `why` behind them, and its per-run outcomes
and tier counts are over the whole window the digest was drawn from.

Which token implies a change is derived from the vocabulary rather than read from a field —
`parley-vous.query` has none — and the surface each token names, the outcome rules and the whole
statement of the order are in
[the living reference](../../../docs/topics/parley-read/README.md#how-the-purpose-orders-the-answer).

### A captured read

This capture and the ranking after it were made on 2026-11-22 with the library as it then was,
which stamped `parley-vous.query` 1.0.0; 0.2.0 stamps 1.0.0 and reads these lines as they are, against the
released 1.0.0 schema it still ships. The digest further down was captured again at 0.2.0.

Two runs of the writer's own `count` example in one directory, then one `queryReceipts` over it
asking what ran in the last day, on 2026-11-22. The read's own receipt holds five lines; this is
the `query` event it recorded at `seq: 2`, as the receipt holds it:

```jsonl
{"event":"query","t":1795388936981,"seq":2,"run":"01M82RA4RCSBF4F4P9NHM8650K","asker":{"tool":"claude-code","cwd":"/tmp/parley-query-readme.4xkfaK/work","task":"flyingrobots/parley#48"},"authority":{"source":"named","policy":{"id":"local-user","version":"1.0.0"}},"view":"what-ran","budget":{"records":20},"window":{"axis":"writer_t","from":1795302536970,"to":1795388936970},"note":"what has run in this directory today","producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.query","version":"1.0.0"}}
```

What the read returned, whole. It is a fragment of a JavaScript value and not a protocol message,
so it carries no `_schema`, and each record is projected to the five fields a timeline reads; a
real record also carries the file and line it came from, how many copies carried it, whether it
came from a sidecar, and the record itself:

```json illustrative
{
  "run": "01M82RA4RCSBF4F4P9NHM8650K",
  "query": { "run": "01M82RA4RCSBF4F4P9NHM8650K", "seq": 2 },
  "view": "what-ran",
  "budget": { "records": 20 },
  "budgetDefaulted": true,
  "window": { "from": 1795302536970, "to": 1795388936970 },
  "counts": { "scanned": 11, "inWindow": 8, "undated": 0, "own": 3 },
  "records": [
    { "run": "01M82RA4PNDJDYZ51K4GFGK06D", "seq": 1, "event": "receipt.head", "t": 1795388936929, "validation": "validated" },
    { "run": "01M82RA4PNDJDYZ51K4GFGK06D", "seq": 2, "event": "receipt.step", "t": 1795388936929, "validation": "validated" },
    { "run": "01M82RA4PNDJDYZ51K4GFGK06D", "seq": 3, "event": "result", "t": 1795388936929, "validation": "unvalidated" },
    { "run": "01M82RA4PNDJDYZ51K4GFGK06D", "seq": 4, "event": "end", "t": 1795388936929, "validation": "validated" },
    { "run": "01M82RA4QYCB94DVW87TMBDBQE", "seq": 1, "event": "receipt.head", "t": 1795388936967, "validation": "validated" },
    { "run": "01M82RA4QYCB94DVW87TMBDBQE", "seq": 2, "event": "receipt.step", "t": 1795388936968, "validation": "validated" },
    { "run": "01M82RA4QYCB94DVW87TMBDBQE", "seq": 3, "event": "result", "t": 1795388936968, "validation": "unvalidated" },
    { "run": "01M82RA4QYCB94DVW87TMBDBQE", "seq": 4, "event": "end", "t": 1795388936968, "validation": "validated" }
  ]
}
```

Eight records in the window, from the two `count` runs, ascending by `t`. The two `result` lines
are `count.result`, a type this reader ships no schema for and must not validate against another
(§4.6), so they come back unvalidated — the same rule the loader follows.

`counts.own` is 3: the read's own head, its query and its first step, as they stood when it
loaded. They are not in the answer, because **a read does not answer itself**. The record of it is
there for the next read, which loads it as validated against the exact pair:

```json illustrative
{ "run": "01M82RA4RCSBF4F4P9NHM8650K", "seq": 2, "event": "query", "validation": { "state": "validated", "schema": { "id": "parley-vous.query", "version": "1.0.0" } } }
```

### A captured ranking

Three runs of the same `count` example in one directory, on 2026-11-22: one that counted a file,
one that fell over a dangling symlink, and one that counted again after it was removed. Then one
read with `view: "what-changed"` — a purpose that implies a change — over the day's window. The
`query` event the read recorded, as its receipt holds it:

```jsonl
{"event":"query","t":1795390386268,"seq":2,"run":"01M82SPC2NKT5APEFXTY9TM1TN","asker":{"tool":"claude-code","cwd":"/tmp/parley-rank-readme.mHfg3V/work","task":"flyingrobots/parley#49"},"authority":{"source":"named","policy":{"id":"local-user","version":"1.0.0"}},"view":"what-changed","budget":{"records":20},"window":{"axis":"writer_t","from":1795303986259,"to":1795390386259},"note":"about to change the counter; what has it done here","producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.query","version":"1.0.0"}}
```

What came back, projected to the key each record was placed by. The ranks, runs, events,
timestamps, tiers and outcomes are that read's real values; the `why` of each record is abridged to
its first reason, and a real `ranked` entry carries the whole record beside them:

```json illustrative
{
  "view": "what-changed",
  "impliesChange": true,
  "counts": { "scanned": 14, "inWindow": 11, "undated": 0, "own": 3 },
  "tiers": { "failure": 2, "surface": 2, "other": 7, "failedRuns": 1, "undeterminedRuns": 0, "succeededRuns": 2 },
  "ranked": [
    { "rank":  1, "run": "01M82SPC1B061PYZ3XQ32S7EGB", "seq": 2, "event": "error",        "t": 1795390386227, "tier": "failure", "outcome": "failed",    "why": "on the failure surface, and what-changed is an answer about a change" },
    { "rank":  2, "run": "01M82SPC1B061PYZ3XQ32S7EGB", "seq": 3, "event": "end",          "t": 1795390386228, "tier": "failure", "outcome": "failed",    "why": "on the failure surface, and what-changed is an answer about a change" },
    { "rank":  3, "run": "01M82SPC0C4E17JV4WMAPKR38Y", "seq": 3, "event": "result",       "t": 1795390386196, "tier": "surface", "outcome": "succeeded", "why": "touches the what-changed surface" },
    { "rank":  4, "run": "01M82SPC2AP8XYAV1ZD8Y3GPSS", "seq": 3, "event": "result",       "t": 1795390386258, "tier": "surface", "outcome": "succeeded", "why": "touches the what-changed surface" },
    { "rank":  5, "run": "01M82SPC1B061PYZ3XQ32S7EGB", "seq": 1, "event": "receipt.head", "t": 1795390386227, "tier": "other",   "outcome": "failed",    "why": "off the what-changed surface" },
    { "rank":  6, "run": "01M82SPC0C4E17JV4WMAPKR38Y", "seq": 1, "event": "receipt.head", "t": 1795390386196, "tier": "other",   "outcome": "succeeded", "why": "off the what-changed surface" },
    { "rank":  7, "run": "01M82SPC0C4E17JV4WMAPKR38Y", "seq": 2, "event": "receipt.step", "t": 1795390386196, "tier": "other",   "outcome": "succeeded", "why": "off the what-changed surface" },
    { "rank":  8, "run": "01M82SPC0C4E17JV4WMAPKR38Y", "seq": 4, "event": "end",          "t": 1795390386197, "tier": "other",   "outcome": "succeeded", "why": "off the what-changed surface" },
    { "rank":  9, "run": "01M82SPC2AP8XYAV1ZD8Y3GPSS", "seq": 1, "event": "receipt.head", "t": 1795390386257, "tier": "other",   "outcome": "succeeded", "why": "off the what-changed surface" },
    { "rank": 10, "run": "01M82SPC2AP8XYAV1ZD8Y3GPSS", "seq": 2, "event": "receipt.step", "t": 1795390386258, "tier": "other",   "outcome": "succeeded", "why": "off the what-changed surface" },
    { "rank": 11, "run": "01M82SPC2AP8XYAV1ZD8Y3GPSS", "seq": 4, "event": "end",          "t": 1795390386258, "tier": "other",   "outcome": "succeeded", "why": "off the what-changed surface" }
  ]
}
```

Four things in that order are the whole feature:

- **What failed is first.** The failing run's `error` and its status-2 `end` are ranks 1 and 2,
  although two later runs succeeded after it. In time order they would have been buried.
- **What the view is about is next.** The two `count.result` records are the subject matter this
  tool exists to produce (§7), so they rank above every head, step and `end` — including the heads
  of their own runs.
- **Within a tier, a failed run still comes first.** Rank 5 is the failing run's head, at
  `t: …386227`, above rank 6 at `t: …386196`, which is 31 ms earlier. Inside a tier the outcome key
  outranks the clock — and only under a view that implies a change.
- **Nothing is hidden by the order.** Eleven records in the window, eleven ranked. Under
  `view: "everything"` the same eleven come back in `(t, run, seq)` order: the view changed the
  order and nothing else. What a *budget* cuts from that order is the digest's, below, and it says
  so.

### A captured digest

Three runs of the same kind, made afresh, then one read with `budget: {"records": 4}` over the day's
window on 2026-11-24, with the library at 0.2.0. The first and third runs are the same invocation
with the same result, so the digest names the third for both. Eleven records are in the window and
the digest names four of them, so it says `excluded: 7`, and `folded: 4` of those are the first
run's. These are the two lines that read's own receipt holds, captured byte for byte; `bun run check`
validates both against the shipped schemas:

```jsonl
{"event":"query","t":1795528464056,"seq":2,"run":"01M86XC5NMR9X2V680WDVN2SMY","asker":{"tool":"claude-code","cwd":"/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-digest-readme.u7t50l/work","task":"flyingrobots/parley#133"},"authority":{"source":"named","policy":{"id":"local-user","version":"1.0.0"}},"view":"what-changed","budget":{"records":4},"window":{"axis":"writer_t","from":1795442064050,"to":1795528464050},"note":"about to change the counter; what has it done here","producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.query","version":"1.0.0"}}
{"event":"lens","t":1795528464084,"seq":6,"run":"01M86XC5NMR9X2V680WDVN2SMY","query":{"run":"01M86XC5NMR9X2V680WDVN2SMY","seq":2},"asker":{"tool":"claude-code","cwd":"/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-digest-readme.u7t50l/work","task":"flyingrobots/parley#133"},"authority":{"policy":{"id":"local-user","version":"1.0.0"},"disclosure":"authorized_scope","narrowing":"none"},"evidence":{"identity":"unidentified","stable":"unknown","sources":[]},"coverage":{"scope":"window","basis":"listing","inventory":"established","examined":"whole"},"validation":{"unvalidated":0},"view":"what-changed","budget":{"records":4},"window":{"axis":"writer_t","from":1795442064050,"to":1795528464050},"loss":{"bound":"count_only","by":[],"excluded":7,"folded":4},"runs":[{"run":"01M86XC5JPS28JG7Z8KSMDD3YM","tool":"count","v":"0.1.0","argv":["count","files"],"resolved":{"command":"files","args":[]},"inv":"638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16","reported":{"terminal":"end"},"assessment":{"status":"failed"}},{"run":"01M86XC5NDPD38JFMHZNVEA30A","tool":"count","v":"0.1.0","argv":["count","files"],"resolved":{"command":"files","args":[]},"inv":"638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16","reported":{"terminal":"end"},"assessment":{"status":"succeeded"},"folded":{"others":1,"records":4,"stands_for":["01M86XC5FZQZY4F1EW9HNJKD7M"]}}],"records":[{"run":"01M86XC5JPS28JG7Z8KSMDD3YM","seq":2,"event":"error","t":1795528463963,"code":"uncaught.exception"},{"run":"01M86XC5JPS28JG7Z8KSMDD3YM","seq":3,"event":"end","t":1795528463963},{"run":"01M86XC5NDPD38JFMHZNVEA30A","seq":3,"event":"result","t":1795528464049},{"run":"01M86XC5JPS28JG7Z8KSMDD3YM","seq":1,"event":"receipt.head","t":1795528463962}],"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.lens","version":"2.0.0"}}
```

That line is 1,449 bytes. Eight things in it are the whole feature:

- **It names the four best-ranked records of what it may name**, and nothing else: the failing
  run's `error` and status-2 `end` first, then the successful run's `count.result`, then the
  failing run's head. The bound cut the tail of the order flyingrobots/parley#49 produced, not a
  selection made some other way.
- **It says what that cost**, as a count: `excluded: 7`. The count is present at zero too, because
  an absent count and a count of zero are different claims.
- **It cannot read as complete.** `loss.bound` is `count-only`; `none` is only valid beside a
  count of 0, and the schema refuses the other pairing.
- **It is the way back.** Each named record is a `(run, seq)` pair, so a drill-down fetches records
  rather than re-deriving them from a result — see [opening what a digest names](#opening-what-a-digest-names).
- **Each name says what it is.** Beside its `(run, seq)`, every entry carries the record's
  `event` and its `t`, and an `error` its `code`, so a reader sees an `uncaught.exception`
  error, an `end`, a `result` and a head without opening any of them (flyingrobots/parley#77). The
  summary is read off the loaded record.
- **Each run is said once.** `runs` holds one section per run the entries name: the head's
  `tool`, `v`, `argv`, `resolved` and `inv`, and the run's `outcome` over the whole window, so the first
  section reads as `count files` that `failed` and the second as the same invocation that
  `succeeded` (flyingrobots/parley#83). `resolved` is the head's interpretation, whole:
  `{"command":"files","args":[]}` here, and for a tool that resolves `HEAD~1..HEAD` the two
  commits it compared (flyingrobots/parley#90). Like the summary, it counts against `budget.bytes`.
- **A repeat is said once too.** The two runs that `succeeded` share an `inv` and a result, so the
  second section stands for both: `folded: {"others": 1, "records": 4, …}`, this run and one other
  like it whose 4 records are not named (flyingrobots/parley#100), and `loss.folded` says 4 of
  the 7 excluded were left out by that fold rather than by the budget (flyingrobots/parley#79). The
  failed run shares the `inv` and not the result, so it is not folded into them. Nor would two
  runs that both succeeded with different `count.result` records be: every result record is part
  of what must be equal (flyingrobots/parley#133). All of this is judged on the records the
  window holds. A run only partly inside the window is compared by that part, so two runs can
  fold under one window and differ under a wider one; `fold: false`, or a window that holds the
  runs whole, shows them apart. See
  [runs of one invocation](../../../docs/topics/parley-read/README.md#runs-of-one-invocation-are-named-once).
- **A fold names what it stands for.** `stands_for` holds the first run's id,
  `01M86XC5FZQZY4F1EW9HNJKD7M`, so its records open by `(run, seq)` like any the digest names.

The same read made a moment later with `fold: false`, captured the same way. The query records the
field and the lens echoes it; `loss.folded` is 0, all three runs have a section and none says
`folded`, and the four records the budget allows now include both successful runs' results:

```jsonl
{"event":"query","t":1795528464085,"seq":2,"run":"01M86XC5PN3Y97HR6XMT944C41","asker":{"tool":"claude-code","cwd":"/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-digest-readme.u7t50l/work","task":"flyingrobots/parley#133"},"authority":{"source":"named","policy":{"id":"local-user","version":"1.0.0"}},"view":"what-changed","budget":{"records":4},"window":{"axis":"writer_t","from":1795442064050,"to":1795528464050},"note":"the same read with the fold off","fold":false,"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.query","version":"1.0.0"}}
{"event":"lens","t":1795528464104,"seq":6,"run":"01M86XC5PN3Y97HR6XMT944C41","query":{"run":"01M86XC5PN3Y97HR6XMT944C41","seq":2},"asker":{"tool":"claude-code","cwd":"/var/folders/wt/s8clst9955x1l0qblsl4925w0000gn/T/parley-digest-readme.u7t50l/work","task":"flyingrobots/parley#133"},"authority":{"policy":{"id":"local-user","version":"1.0.0"},"disclosure":"authorized_scope","narrowing":"none"},"evidence":{"identity":"unidentified","stable":"unknown","sources":[]},"coverage":{"scope":"window","basis":"listing","inventory":"established","examined":"whole"},"validation":{"unvalidated":0},"view":"what-changed","budget":{"records":4},"window":{"axis":"writer_t","from":1795442064050,"to":1795528464050},"fold":false,"loss":{"bound":"count_only","by":[],"excluded":7,"folded":0},"runs":[{"run":"01M86XC5JPS28JG7Z8KSMDD3YM","tool":"count","v":"0.1.0","argv":["count","files"],"resolved":{"command":"files","args":[]},"inv":"638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16","reported":{"terminal":"end"},"assessment":{"status":"failed"}},{"run":"01M86XC5FZQZY4F1EW9HNJKD7M","tool":"count","v":"0.1.0","argv":["count","files"],"resolved":{"command":"files","args":[]},"inv":"638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16","reported":{"terminal":"end"},"assessment":{"status":"succeeded"}},{"run":"01M86XC5NDPD38JFMHZNVEA30A","tool":"count","v":"0.1.0","argv":["count","files"],"resolved":{"command":"files","args":[]},"inv":"638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16","reported":{"terminal":"end"},"assessment":{"status":"succeeded"}}],"records":[{"run":"01M86XC5JPS28JG7Z8KSMDD3YM","seq":2,"event":"error","t":1795528463963,"code":"uncaught.exception"},{"run":"01M86XC5JPS28JG7Z8KSMDD3YM","seq":3,"event":"end","t":1795528463963},{"run":"01M86XC5FZQZY4F1EW9HNJKD7M","seq":3,"event":"result","t":1795528463876},{"run":"01M86XC5NDPD38JFMHZNVEA30A","seq":3,"event":"result","t":1795528464049}],"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.lens","version":"2.0.0"}}
```

### Opening what a digest names

`openRecords` takes the `(run, seq)` pairs a lens carries and answers with one outcome per id, in
the order asked:

```ts
const read = await queryReceipts({ asker: { tool: "claude-code" }, view: "what-failed", window }, { cwd });
if (read.refused) throw new Error(read.refusals.map((r) => r.code).join(", "));
const opened = await openRecords(
  { asker: { tool: "claude-code" }, view: read.view, window: read.window, records: read.digest.records },
  { cwd },
);
if (opened.refused) throw new Error(opened.refusals.map((r) => r.code).join(", "));
for (const o of opened.opened) console.log(o.outcome, o.record?.record, o.bundle?.reuse);
```

| Outcome | Means |
| --- | --- |
| `opened` | The record, in full. A record stored in a sidecar comes back with its contents, checked against the declared `sha256`; opening the `sidecar` event itself brings the record it holds as `held` |
| `over_budget` | Only under `budget.bytes`: the record would pass the bound, so its size is named in `bytes` and no part of it is returned |
| `sidecar_unavailable` | The sidecar's stored bytes are missing, mismatched, unreadable or unchecked: the pointer is returned and the contents are not claimed |
| `run_not_found`, `seq_not_found` | Which half of the id did not resolve, with a remedy |

Every id whose run resolved carries the loader's reuse ruling, so the `error` of a failed run opens and says its bundle is unavailable for reuse. A drill-down is recorded as a `parley-vous.query` carrying `records`, so the next reader can see what was opened; it is refused without an asker, a view, a window and at least one id, and then writes nothing.

A drill-down may state `budget: { bytes }`. Records open whole, in the order asked, while their
summed size (UTF-8 bytes of each record's JSON as returned, sidecar contents included) stays within
the bound; each later id is judged against what remains, so a small record after an over-budget one
may still open. Every id past the bound is `over_budget` with its size and no contents, never a
truncated record. Not-found and `sidecar_unavailable` outcomes cost nothing. The recorded
`parley-vous.query` carries the bound applied. The full rules are in
[the reader page](../../../docs/topics/parley-read/README.md#a-byte-bound).

It may also state `budget: { ms }`, the same deadline a read has, checked after the load and after
the ids are opened; a drill-down past it declines as a read does and opens nothing
([the reader page](../../../docs/topics/parley-read/README.md#a-deadline)).

### Surface

| Export | Job |
| --- | --- |
| `loadReceipts(opts)` | Every run in both receipt locations for a working directory, as bundles |
| `queryReceipts(request, opts)` | A read: refused without an asker, a view and a window, else recorded as a `parley-vous.query` event and answered with a `parley-vous.lens` digest — the window's records ordered by the view, cut at the budget, and the count the cut left out — or declined with `query.over_budget` when the budget cannot be met |
| `openRecords(request, opts)`, `planOpen(request)`, `openOne(id, bundles)` | The drill-down: records by `(run, seq)`, one outcome per id, recorded as a `parley-vous.query` carrying `records`; its refusal rules as a pure function; one id resolved against loaded bundles |
| `planQuery(request)`, `queryRecord(query)` | The refusal rules and the recorded payload, without any reading or writing |
| `rankRecords(query, records)` | The view's order over records, pure: the same records reordered, never a subset |
| `digestFor(query, answers, ranked, envelope, outcomes?, heldBack?, unread?)` | The bound over that order, pure: the digest's payload, the records it names, the count it excluded and how many of those it `folded`, the bytes its line takes and whether it `fits` a stated byte bound at all; with `unread` (the load could not read a source) the loss is never `none` |
| `foldRuns(ranked, outcomes?, view?, heldBack?)` | The fold `digestFor` applies first unless the read states `fold: false`, pure: runs of one invocation with one result named by the most recent of them, which lists the others in `stands_for`; a run whose records carry `runHeldBack`, or one named in `heldBack`, never folds |
| `sufficientBytes(query, answers, total, envelope, folded?, unread?)` | The smallest `budget.bytes` that holds a digest naming no records, which a byte decline names |
| `Deadline`, `MONOTONIC`, `OVER_BUDGET`, `declineOnRun(run, budget, phase, last, over)` | The deadline `budget.ms` is checked against, the default clock, the decline code, and the step and error a decline reports on its run |
| `digestLine`, `digestBytes` | The line the writer will write for a digest, and its length in UTF-8 bytes |
| `runOutcomes`, `onViewSurface`, `onFailureSurface`, `impliesChange`, `TIERS`, `OUTCOMES`, `CHANGE_VIEWS` | The parts of that order, each answerable on its own |
| `VIEWS`, `DEFAULT_BUDGET`, `QUERY_SCHEMA`, `LENS_SCHEMA`, `NO_RETENTION` | The five view tokens, the one documented budget default, the two pairs a read emits, and the retention policy a read states |
| `readReceiptFile(path, opts)` | One receipt file; a file holding more than one run yields one bundle per run |
| `readHistorySegment(path, opts)` | One segment of the shared stream (§8), the same way; a copy in it may be a projection of the receipt copy |
| `receiptLocations(opts)`, `repoReceiptDir`, `stateReceiptDir` | Where receipts are, present or absent; creates nothing |
| `LineBuffer`, `splitLines`, `readFileLines` | Newline buffering: bytes in, complete lines out, the unterminated tail kept apart (§1.4, §5.4) |
| `validator(schemas?)`, `schemaRef`, `envelopeGaps` | Exact-pair validation and the version-independent core (§4.5, §4.6) |
| `SCHEMAS`, `SCHEMA_SOURCE` | The nineteen schemas this reader ships: each of the nineteen messages at its current released version, with the commit and digest of each |
| `QUARANTINE_CODES` | Which defect codes are a kept line rather than a judgement about a record |
| `exactText(value)` | The writer's, re-exported: the JSON text of a record the reader returned, with no `toJSON` hook asked, which is what the reader itself compares and measures with |
| `exactJson(value)`, `MAX_EXACT_DIGITS`, `ExactValue` | The writer's, re-exported. `JSON.stringify` for a record that may hold a `bigint`, which it writes as the JSON number it is; the most digits an integer may have and still be held exactly (4096); the type of a value a record can hold |
| `heldBackRuns(load)`, `NUMBER_UNREPRESENTABLE`, `UNREPRESENTABLE_WARNING` | The runs a load held a line back from, which never fold; that line's defect code; and the code of the warning a read reports for them |

### What a load says, rule by rule

| It reports | Because |
| --- | --- |
| Both locations, present or absent | §5: the writer falls back to the state directory, so a reader that looks in one place sees half the history |
| Records in `seq` order, one per `(run, seq)` | §1.3: a run holds one counter, and copies of one event are one event |
| A copy's extra fields folded in, a disagreement as a defect | §1.3: a copy may carry fields another omits, but copies must agree on every field they share |
| The copy from the source with no transform line for the run, and the other as a `Projection` | §8: the receipt copy is the record and a projection is a view of it, so a reader prefers the least-projected copy it can see — and says what the other one was, and which `seq` it withheld |
| A stray line quarantined, kept, attributed to the run | §1.4: kept and reported, and evidence of nothing but the fact that something wrote it |
| Each integer with the value its text states: a `bigint` outside the safe-integer range, a number inside it | §1.1: a line is JSON, and a JSON number is a decimal of any size. A record never states an integer its receipt does not hold |
| A line holding a number it cannot represent at all, held back whole as `line.number_unrepresentable` | The same: a non-integral decimal a double does not give back is not returned rounded. The bytes are kept, the run never folds, and a read warns |
| An unterminated final line ignored, including a parseable `end` | §5.4: it is not a line, so it cannot establish termination |
| `validated`, `invalid`, `partial`, `unvalidated` per record | §4.5: full validation is against the exact pair, and "the part I recognise passed" is never "the contract passed" |
| A sidecar's bytes checked against `bytes` and `sha256`, and the record restored | §5: a sidecar stands in a record's place, and its path must not leave the bundle |
| `reuse.unavailable` with its reasons | §5, §5.3, §5.4: a broken sidecar, a line or sidecar holding a number the reader cannot hold, no terminated `end`, a non-zero status or a redacted receipt each rule reuse out |

`reuse.unavailable: false` means only that nothing in the bundle rules reuse out. Eligibility under §2.3 and §5.3 for the invocation at hand — whether that invocation supplied a declared secret, whether its `inv` matches — is the caller's to decide, and this reader does not know it.

### Integers beyond the safe range are `bigint`

A record comes back with the integers its receipt states (flyingrobots/parley#159). The boundary
is JavaScript's safe-integer range, decided from the number as written:

| In the receipt | In the returned record |
| --- | --- |
| `9007199254740991`, `5.0`, `1e3`: integer-valued, inside −9007199254740991 to 9007199254740991 | `number` |
| `9007199254740992`, `9007199254740993`, `9007199254740993.0`, `9.007199254740993e15`, `1e400`: integer-valued, outside it | `bigint`, exact to the digit, **always**, even where a double could hold it |
| `1.5`, `0.1`, `0.10`, `1e-1`: not an integer, and a double gives the decimal back | `number` |
| `0.10000000000000001`, `1e-400`: not an integer, and a double does not give it back | not returned: the line is held back (below) |
| `"9007199254740993"` | the string it is |

So a caller receives a `bigint` exactly when a receipt line, or a sidecar's contents, holds an
integer-valued number outside that range, at any depth. `ExactValue` is the type of a value a
record can hold. This fixes integer precision only: a non-integral number is still a double, or its line is held back.

**`JSON.stringify` throws on such a record.** Use the exported serialiser, which writes the
integer as the JSON number it is, exact unquoted digits, and is otherwise `JSON.stringify` byte
for byte. Illustrative, not captured:

```ts
import { exactJson, loadReceipts } from "parley-vous/read";

const record = loadReceipts({ cwd }).bundles[0].records[1].record;
// Before 0.3.0: JSON.stringify(record) wrote {"value":9007199254740992} for a receipt holding ...993.
// From 0.3.0:   JSON.stringify(record) throws a TypeError when the record holds a bigint.
const text = exactJson(record);            // {"value":9007199254740993}
if (typeof record.value === "bigint") { /* arithmetic on it is bigint arithmetic */ }
```

A consumer that parses that text with an ordinary `JSON.parse` loses the precision again.

A read's own `parley-vous.lens` line carries such an integer exactly when a head's `resolved` holds
one: the section is measured by the text written, and `dropped` still means left out for size and
nothing else.

A record of a `parley-vous.*` schema that holds a `bigint` is validated with the integer's exact
value: `invalid` on one conclusive failure (an `end.status` of `9007199254740993` is over the
schema's maximum), `validated` when every constraint that applies was decided, and `partial` with
`why: "number_undecided"` when one could not be. Never on a rounded value. A `seq` beyond the
range is rejected; a `t` beyond it leaves the record undated; an `end.status` beyond it is a
failed run.

A non-integral number is a `number` only when writing it back states the decimal it stated: `0.1`, `0.10` and `1e-1` are one value. A number the reader cannot hold at all is a non-integral decimal a double does not give back, such as `0.10000000000000001` or `0.1000000000000000055`, or an integer of more than 4096 digits, such as `1e1000000000` (an implementation limit). Its line is not returned as a record. It is kept verbatim as a `line.number_unrepresentable` defect, `counts.unrepresentable` counts it, its run never folds and is unavailable for reuse, and the read reports a `read.number_unrepresentable` warning on its own run. The whole contract, and the measured cost of the scan, are in the [living reference](../../../docs/topics/parley-read/README.md#numbers).

### What it does not do

- Project. The records a digest names come back whole; no view reduces one to fewer fields
  (flyingrobots/parley#59).
- Hand back what the bound excluded. The digest states the count and names only what it kept, so
  the drill-down opens those; the excluded tail is a wider read.
- Interrupt a phase. `budget.ms` is checked between the load, the ranking and the digest, so a
  slow load is discovered when it finishes and the read then declines; it never answers from part
  of the history (flyingrobots/parley#71).
- Apply a transform at read time. It prefers the least-projected copy it can see and names the
  projection it passed over; re-projecting a record for an asker is
  flyingrobots/parley#59's.
- Recompute `inv` or any semantic digest (§7.1). It checks a sidecar's stored bytes against the
  digest the receipt declared, and nothing else.
- Judge conformance. The doctor under `scripts/` names violated rules; this is a loader, and a
  defect it reports is what it could not read or could not validate.
- Make a non-integral decimal exact, or hold one a double does not give back, such as
  `0.10000000000000001`, or an integer of more than 4096 digits. It keeps the line's bytes and
  says so rather than return the number rounded. Versions up to 0.2.0 parsed every number into a
  double, so there an integer outside −(2^53)+1 to (2^53)−1 might not be returned exactly, and two
  results that differed only in such integers could compare equal and fold
  (flyingrobots/parley#159).
- Decide every schema keyword for an integer beyond the safe range: one it cannot decide leaves
  the record `partial` (the living reference lists which).
- Write, create or repair anything. Locating a location does not create it.
- Windows paths. v0.2 of the spec is POSIX-only.

### Checks

From the repository root, stage the identity-checked WebAssembly core before running tests.
`packages/parley-vous/core/identity.json` pins the SHA-256 of the Linux CI `cargo` build of
`parley_vous_wasm.wasm`; a local macOS build can produce different Wasm bytes, so use the CI
artifact with `--npm` to verify against the committed pin, or pass the locally built `.wasm` path
to `scripts/pack-core.ts` while iterating locally. To build the optional Node-API native directory
binding locally, run `node scripts/build-native-filesystem.mjs`.

```bash
bun scripts/pack-core.ts --npm
bun test                 # root: this package's suite runs with the repository's
bun run typecheck        # strict TypeScript over src, scripts and test
bun run check            # every JSON example, this README included
```

The contract ledger is [docs/topics/parley-read/test-plan.md](../../../docs/topics/parley-read/test-plan.md);
the living reference is [docs/topics/parley-read](../../../docs/topics/parley-read/README.md).

## License

Apache-2.0. See [`LICENSE`](../../../packages/parley-vous/LICENSE) and [`NOTICE`](../../../packages/parley-vous/NOTICE).
