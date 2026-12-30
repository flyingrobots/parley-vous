# Changelog

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). This file is versioned on
its own (`__version__` in `parley_emit.py`); the spec and each message schema move separately
(spec §4.4).

This file is released as a vendorable copy and is not published to a package registry: a tool
copies `parley_emit.py` into its own tree and pins it by the SHA-256 `--vendor-info` prints. Each
release's digest is recorded on its GitHub release (tag `parley-emit-py-vX.Y.Z`).

## [Unreleased]

## [0.5.0] — 2026-12-30

### Changed

- Lockstep `0.5.0` release shipping updated `parley-vous-core` `0.5.0`, generated `2.0.0` `TypedDict` bindings (`parley_vous_messages.py` and `parley_vous_bridge.py`), and multi-version `1.0.0` / `2.0.0` schema validation.

## [0.4.0] — 2026-12-26

### Added

- Package metadata (`pyproject.toml`, `MANIFEST.in`, and PEP 561 `parley_vous/py.typed`) so the `parley-vous-py` distribution cleanly includes the generated `parley_vous_messages.py` and `parley_vous_bridge.py` `TypedDict` modules alongside `parley_vous` (flyingrobots/parley-vous#121).

### Changed

- The embedded schemas are re-synced from the repository drafts: the file now ships nineteen, adding `parley-vous.doctor.violation` 1.0.0 and `parley-vous.doctor.summary` 1.0.0 (flyingrobots/parley-vous#436). Both are drafts under Unreleased.

- **The generated bridge type `OpenedReplay` is `OpenedReuseEligibility`** (flyingrobots/parley-vous#568, RFC 0001 C6), regenerated from the bridge SDL in `parley_vous_bridge.py`, and `OpenedBundle`'s member `replay` is `reuse`. The reader's eligibility ruling is named for reuse, not replay; the bridge payload is not protocol, and its shape is otherwise unchanged.

- The schemas now carry named `format`s in place of `pattern`s (spec §4.7). The writer decides none of the six `parley-vous-*` names and accepts any string under them; the Rust core decides them.

### Fixed

- **Every fallback to the state directory says why, in all its causes** (spec §5 "Say why", draft under Unreleased; flyingrobots/parley-vous#222). The writer explained only two causes of a `receipt.relocated` fallback (a user's ignore file and a declared secret in the path) and fell back without a word for the rest. It now writes the warning, with the core's causes and words and a `remedy_target`, for each: a secret in the name of any file it would create, a user's ignore file (no line `*`, a negation that can match `receipts`, a NUL), an ignore file that is a symbolic link, that cannot be read or cannot be made (the temporary file taken, no permission, no hard links), `.parley-vous` not a directory or unusable, `receipts` unusable, the receipt not creatable. The temporary ignore file is removed only when this run made it. Tests plant each cause (`relocation.test.ts` / `tests/test_relocation.py`), with a fixed run id so a file can be put at the receipt's own name.
- **A startup line names a placeholder run id when no id is free of a declared secret** (spec §3.2, draft under Unreleased; flyingrobots/parley-vous#222, owner's ruling of 2026-12-02). When every run id the writer tried carried a declared secret, the one `startup.failed` line named the last candidate in `run`, and the envelope is never redacted, so the secret was printed on stderr. It now names the public placeholder `00000000000000000000000000`, used even when a declared secret (`0`) occurs in it; every other startup failure keeps the run's own id. Tests: all candidates carry the secret (the clock is pinned and the secret is a piece of the id's time part) and the secret is on no stream; the secret `0`; the other startup failures.
- **The state key follows spec §5 step 3** (flyingrobots/parley-vous#223). The root was canonicalised with `os.path.realpath`, which never fails on a missing path (so a missing directory under a symbolic link such as `/tmp` was keyed by its resolved prefix) and keeps the typed case on a case-insensitive volume. It now asks the host's `realpath(3)` through `ctypes`, and keeps the root's text when the host cannot canonicalise it, so it keys as the TypeScript writer and reader and the Rust core do. Without `ctypes`, on Windows, or where libc cannot be loaded or called, it falls back to `os.path.realpath` for a path that exists and to the text for one that does not, and never raises; the fallback keeps the typed case on a case-insensitive volume (see the README). A path holding a NUL is kept whole as text, as a failed canonicalisation, rather than passed to libc, which would read it only up to the NUL and key a shorter path.
- **A float is no integer on a line, and a repeated member name is never written** (spec §1.5,
  flyingrobots/parley-vous#256). `validate_line`, and the writer's own check of a tool's records,
  refuse `1.0`, `-0.0` and `100.0` in an integer field, as Python would write them with a
  fraction; `check_record` on its own keeps JSON Schema's reading, in which `2.0` is an integer.
  `_dumps` refuses a document in which two keys are written alike (`1` and `"1"`), where it
  wrote the name twice. It does not refuse a document for how deeply it nests (that is no rule of
  a line, spec §1.5); its own limit is the interpreter's recursion limit, about a thousand levels, and
  a deeper document is a `ValueError` naming it, not a `RecursionError`. Both run the same `conformance/lines/cases.jsonl` as the other consumers.

### Added

- **`define_tool(human_verbatim=True)`: `--human` can write exactly what a tool's renderer
  returns** (flyingrobots/parley-vous#235), the same rule as `parley-vous/write`'s
  `ToolSpec.humanVerbatim`. A string the `human` renderer returns is written as it is: no newline
  is added, and `""` writes nothing, so a renderer that returns `""` for a failed `end` drops the
  receipt note, and takes on telling the human that the run failed and where its receipt is: the `end` line it is handed carries `status`, `receipt` and `redacted`. Nothing separates a returned string from the next line on that stream, stdout or stderr, so a string without a final newline runs into it. `None` is still the default rendering. The option defaults to `False`, and no
  existing tool's output changes.

### Changed

- **BREAKING: every line is stamped with a `parley-vous.*` id at `1.0.0`** (flyingrobots/parley-vous#212).
  `SPEC_VERSION`, and so `--vendor-info`'s `spec`, is `0.3.0`. The embedded schemas are the
  seventeen renamed ones, and `SCHEMA_IDS` stamps `parley-vous.<name>` 1.0.0 where it stamped
  `parley.*`. The definitions are unchanged. The schemas are drafts, so this file cannot be
  released as stable until the next spec release freezes them. The file name is unchanged
  (flyingrobots/parley-vous#216).
- **BREAKING: receipts, the state directory, the session variable and the tooling id are
  Parley-vous's** (flyingrobots/parley-vous#214, spec `0.3.0` §5, §5.2). The writer puts a receipt
  under `.parley-vous/receipts/`, guarded by `.parley-vous/.gitignore`, and falls back to
  `$XDG_STATE_HOME/parley-vous/<repo-hash>/receipts/`, where it used `.parley/` and
  `$XDG_STATE_HOME/parley/`. The session comes from `PARLEY_VOUS_SESSION`; `PARLEY_SESSION` is
  not read. A tree input's digest skips `.parley-vous` directories, so a `.parley` directory is
  now content. `--vendor-info` stamps `parley-vous.tooling.vendor_info` 1.0.0 where it stamped
  `parley.tooling.vendor_info`, and `vendor-info.schema.json` has the new id. Receipts an earlier
  version wrote stay where they are: move them, or read them with an earlier reader.

## [0.3.0] — 2026-11-24

The writer no longer publishes a record that redaction made invalid under its declared schema
(flyingrobots/parley#131, spec §5.3), by the same rule as `@flyingrobots/parley-emit` 0.4.0. **A
run that used to end with status 0 and an invalid line now ends with status 4 and a structured
error.** **BREAKING for a tool whose declared schema uses a keyword outside the
writer's checker:** any redaction in a record of that type now withholds the record, with status
4, even when the redacted record would still have been valid (flyingrobots/parley#144). The file's digest moves with the file, so a
tool that vendors it copies the new file and pins the new digest.

The schemas it ships are released: `parley.query` and `parley.lens` are the 1.1.0 that spec
`0.2.1` released (the root `CHANGELOG.md`), in place of 1.0.0, pinned to the commit of that release.
The writer stamps neither message, so no emitted line changes. `--vendor-info` reports spec `0.2.1`.

### Fixed

- **A record redaction made invalid is never published.** An integer field equal to a declared
  secret became the string `[redacted]` under the original schema, in a run that ended with
  status 0; a string with a `pattern`, an `enum`, a `format` or a length bound broke the same
  way, as did a tool's own `error` whose `code` or typed field the secret landed in. A tool's
  record in which the scrub replaced something is now validated, as stdout or stderr and the
  receipt would each receive it (`receipt_extra` included), against the schema document for its
  declared pair, before any copy is written and before a `seq` is taken. When the redaction made
  it invalid, nothing of the record is written and the counter has no gap. The writer emits one
  `error` with the code `redaction.schema_conflict`, whose `problem` and `detail` (`{schema: {id,
  version}, at, redacted}`) name each field by JSON Pointer and the schema pair, with no value,
  no text from the checker and no part of the schema. The call raises
  `ParleyRedactionConflict`, which `main` does not report a second time, and the run ends with
  status 4 whatever the handler passes to `end`, as after a sink failure.
- **BREAKING for a tool whose declared schema uses a keyword outside the writer's checker: any
  redaction in a record of that type now withholds the record** (spec §5.3, decided on
  flyingrobots/parley#144). By the same rule as the TypeScript writer. The trigger, exactly: the scrub replaced
  something in a record the tool emitted, and the schema document declared for its pair uses any
  keyword the checker does not evaluate (`format: "date-time"`, `multipleOf`, `uniqueItems`, a
  `$ref`, even an empty `$defs`). The record is withheld even when the redacted record would
  still have been valid, for example a token inside an unconstrained string. Before, the writer
  skipped the check and published such a record with status 0, which is how
  `"value":"[redacted]"` went out under a schema requiring an integer. Now nothing of it is
  written, no `seq` is taken, one `error` with the code `redaction.schema_unchecked` and `detail`
  `{schema: {id, version}, redacted}` is reported, the call raises `ParleyRedactionUnchecked` and
  the run ends with status 4. The code means **not checked**: it does not say the record was
  invalid, and no secret was exposed, since the value was replaced first. The construct the
  checker could not evaluate is part of the schema, so it is on the exception (`construct`) and
  never on the line.
- The two remedies: keep the declared schema within the keywords the checker evaluates, which
  [the README lists](README.md#a-record-redaction-made-invalid), or keep declared secrets out of emitted records. Deleting
  the `schema` document from the declaration removes the refusal **and** the check together (the
  spec's exemption for a program that holds no schema document), so it is not a fix.
- Scope, stated: only a record the scrub changed is checked. A record already invalid in the
  same way and a record of a type declared with no `schema` document, which spec §5.3 exempts,
  are written as before. Writer-built records (the head, `end`,
  `redaction`, `sidecar`, `receipt.inputs`, discovery lines, the writer's own warnings and its
  redaction errors) are never checked. They stay valid because their scrub is narrower, and this
  is exactly what it leaves alone: the envelope; field names; numbers and booleans; the strings
  under `sha256`, `inv`, `tool`, `v`, `name`, `id`, `version`, `code`, `op` and `error`; the
  head's `redacted` object, written as built; and a `schema` line's document. Every other string
  in a writer-built record is scrubbed (the next entry).
- `run.error` marks the run as having reported an error once the line is out, not before.
- **A schema the checker cannot evaluate is `redaction.schema_unchecked`, whatever makes it
  unevaluable** (spec §5.3). The rule above held for a keyword outside the subset. A `pattern`
  Python's `re` could not compile, such as `^\p{Lu}`, or a keyword whose value had the wrong
  shape (`enum: 5`), raised out of `check_record` instead: the run ended with
  `uncaught.exception` and status 2, and the error line carried the engine's message, which
  quotes the pattern. Now each is the checker's `unsupported` result, a redacted record under
  such a schema is withheld with status 4, a record the scrub did not change is written as
  before, and no engine message is reported anywhere. `check_record`, `schema_subset_gap` and
  `validate_line` no longer raise for any schema document.
- **A `pattern` is translated for `re`, not handed to it.** Patterns were copied across with two
  adjustments, so a pattern both languages accept and read differently was answered with
  Python's reading: `\s` (ECMAScript's set includes U+00A0 and U+FEFF and Python's ASCII set does
  not), `(?i)…` (not ECMAScript at all, and accepted), `a{,3}`. The checker now translates each
  construct on purpose and reports the rest as unsupported: `\p{…}`, named groups,
  back-references, a lookbehind `re` rejects, inline flags, `\S` inside a class, `[]` and `[^]`,
  a surrogate, and anything ECMAScript rejects with the `u` flag. The README lists both sets. An
  integer-valued bound written as `3.0` is now applied; it used to be ignored.
- The two writers can differ on which schemas they can evaluate, and each refuses what it cannot.
  The TypeScript writer evaluates `\p{Lu}`, a named group, a back-reference and a lookbehind of
  any width with its runtime's engine. Where both evaluate a schema they give the same verdict; a
  test compares them over 96 patterns and 51 malformed or well-formed keywords.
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
- `run.input_unreadable(path, code)` records `input.unreadable` in place of a `code` that carries a
  declared secret value, since a code is never scrubbed. The `schema.unavailable` warning of
  discovery is writer-built, as the writer's other warnings are.
- Not changed, and stated: an input's `role` is the tool's declaration and is scrubbed, so the
  secret `stdin` gives a `role` of `[redacted]`, which its schema accepts.
- **A record the writer raises on its own account is writer-built, and `main` always ends the
  run** (flyingrobots/parley#161, spec §3.3, §5.3). `uncaught.exception`, `uncaught.exit`,
  `uncaught.writer_failure`, the retention steps and the captured-output step travelled as a
  tool's records do, so a declared secret equal to one of their field names renamed the field
  and the redaction check refused the record. With `--token decision` or `because` a run that
  triggered retention or captured a line lost the step and ended with status 4; with `remedy`
  or `detail` the error line was published with that key renamed to `[redacted]`. With
  `--token code` or `problem` and a handler that raised, the report raised
  `ParleyRedactionConflict`, the top-level handler's own report raised it again, and `main`
  returned 4 having written two `redaction.schema_conflict` errors and no `end`: the last line
  on stdout was the bootstrap line. Now those records are emitted through `writer_error` and
  `writer_step`: their field names and the writer's own `code` stay, and every string in them
  is still scrubbed, the exception's name and message, the traceback, a captured line and a
  file name included. A step or error the tool emits is unchanged: it is the tool's record,
  scrubbed in full and checked, so `run.step` under `--token decision` is still withheld with
  status 4.
- **`main` always writes `end` once the bootstrap line is out.** When the report of a failure
  cannot itself be built or written (an exception whose `__str__` raises), the run ends with
  status 4: the run failed and the error that says why could not be written, which spec §3.4
  gives to 4, not to the 2 of a failure that was reported. Such an exception used to end the
  run with `uncaught.writer_failure` and status 2. A failure of the writer's own that is
  reported is still `uncaught.writer_failure` and status 2.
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
  expression holding a POSIX class, such as `![[:alpha:]]eceipts`, as a different pattern, and compared a line holding a NUL byte whole where git
  stops at the NUL. With `*` and `!*.jsonl` beside any of those, the receipt stayed under
  `.parley/receipts/` and `git add` staged it. The rule now, the same in the TypeScript and the
  Python writer: a line holding a NUL byte, and a negation holding an inner `/`, a backslash, any
  character outside printable ASCII, or a bracket expression that is unterminated or holds `[:`,
  `[=` or `[.`, is not evaluated and sends the receipt to the state directory with the
  `receipt.relocated` warning. Everything else is matched as git's wildmatch reads one path
  component, ignoring case. This relocates for a few lines git would not match (`!receipts`
  followed by a tab, `!receiptſ`), which is the direction the spec asks for. The cases run real
  git as the oracle.

### Added

- `ParleyRedactionConflict` (with `schema` and `pointers`), `REDACTION_CONFLICT_CODE` and
  `run.redaction_refused`.
- `ParleyRedactionUnchecked`, a `ParleyRedactionConflict` with empty `pointers`, `redacted` and
  `construct`, and `REDACTION_UNCHECKED_CODE`.
- `CheckResult.pointers`: the JSON Pointer of each error, in the same order as `errors`, and for a
  missing or disallowed property, that property. A key containing `/` or `~` is now escaped in
  the path an error names (RFC 6901).

### Changed

- The embedded schemas hold `parley.query` 1.1.0 and `parley.lens` 1.1.0
  (flyingrobots/parley#133), as released with spec `0.2.1`, in place of 1.0.0. The writer stamps
  neither message, so no emitted line changes; the file's digest moves.

## [0.2.0] — 2026-11-24

A declared file input can be read through the run, so the receipt records the bytes the tool read
(flyingrobots/parley#132), and a `receipt_extra` field can no longer contradict the record
(flyingrobots/parley#130). The schemas it embeds and the `--vendor-info` line's shape are
unchanged. **The file's digest moves with the file, so a tool that vendors it copies the new file
and re-pins the copy by the SHA-256 that `--vendor-info` prints.**

Released: tagged `parley-emit-py-v0.2.0`, with a GitHub release that carries the file.

### Added

- **`run.read_input(path)`**. It reads a declared file input, returns its `bytes`, and records
  those bytes for the input. `receipt.inputs` and `inv` then describe what the tool consumed,
  whatever the file holds when the run ends. The path is resolved as the declaration is, against
  the run's `cwd` when relative. A file that cannot be read is recorded as `run.input_unreadable`
  records it, and the `OSError` is raised. It raises `ValueError` for a path that is not a
  declared input, for a `stdin` or `tree` input, and after the inputs are settled.

### Changed

- The README and the living reference present `run.read_input` as the way to read a declared file
  input, with a captured run of a tool that edits its input in place.

### Fixed

- A tool that reads a declared file and then rewrites it had no single step that recorded the
  bytes it read: the writer digested the file when the handler finished, so the receipt and `inv`
  described the rewritten file. `run.read_input` is that step. **The default path is unchanged**:
  a declared file the tool does not read through the writer, and does not supply with `run.input`,
  is still digested when the inputs are finalised, and can describe bytes the tool did not read.
  The documentation now says so. A tool gets the fix by calling `run.read_input`.
- **A `receipt_extra` field can no longer contradict the record** (flyingrobots/parley#130).
  `run.result({"value": 1}, schema, {"value": 2})` used to put `1` on stdout and `2` in the
  receipt under one `seq`, against spec §1.3. The call now raises `ValueError` before either copy
  is written. Equal shared values are accepted and written from the record; receipt-only fields
  are unchanged. **BREAKING for a tool that relied on the overwrite**, which was already
  non-conforming.

## [0.1.2] — 2026-11-22

Retention's rule for a receipt that may still be being written is now the spec's (spec section
5.1, flyingrobots/parley#112). The behaviour, the schemas it embeds and the `--vendor-info` line's
shape are unchanged; its digest moves with the file.

### Changed

- **No lock protocol: an incomplete receipt is exempt from retention until it has gone unmodified
  for 24 hours.** This is the decision on flyingrobots/parley#112. A receipt whose last line is not
  `end` is kept, and a complete receipt is deleted in its place. Past 24 hours with no write, its
  run is treated as crashed. A complete receipt cannot be appended to (spec section 3.3), so
  deleting it races no writer. The window that remains is accepted: a run silent for over a day
  that appends while retention deletes its receipt loses it. New injected-clock tests pin each case
  (PY-13h to PY-13j).

## [0.1.1] — 2026-11-22

Fixes for the findings raised on the vendored copy in flyingrobots/taskalisk#71 (copied at parley
`e158c51`). The schemas it embeds are unchanged, and so is the `--vendor-info` line's shape; its
digest moves with the file.

### Added

- **`run.input_unreadable(path, code="input.unreadable")`** (flyingrobots/parley#110). It records
  that the program could not read a declared input, with an `error` and no digest, so `inv` is
  omitted as spec §2.2 requires. Before this, the writer opened the path itself at finalisation,
  so a file that appeared after the program failed to read it got a digest and an `inv` for bytes
  the program never saw. It raises `ValueError` for a path that is not a declared input and after
  the inputs are settled; `run.input` after it supplies bytes again.

### Fixed

- **A `.parley/.gitignore` negation that can re-include `receipts/` sends the receipt to the state
  directory** (flyingrobots/parley#109, spec §5.2). A file of `*`, `!receipts/` and `!receipts/**`
  used to be accepted, and its receipts were left where `git add` stages them. The
  `receipt.relocated` warning names the negation. A pattern the check cannot evaluate is taken to
  match, and `!keep` still stores in the repository.
- **`--schema` and `--help` publish schema documents as declared** (flyingrobots/parley#111, spec
  §5.3). A declared secret whose value occurred in a document, such as `object`, used to rewrite it
  under the original `id` and `version`.
- **Retention re-reads a receipt's age at the decision** (flyingrobots/parley#112), and skips the
  unlink when the receipt's size or mtime moved since. This narrows the window; the issue stays
  open for a lock.
- **Retention deletes a bundle together or not at all** (flyingrobots/parley#113). A receipt that
  could not be unlinked used to lose its sidecars anyway, leaving a receipt that names missing
  records. Now the sidecars go only once the receipt is gone, and a bundle whose receipt survives
  is not reported as deleted.

## [0.1.0] — 2026-11-22

The first released, vendorable version. The schemas it embeds are the released versions of the
repository's first schema release, spec `0.2.0` in the root `CHANGELOG.md`, byte for byte.

### Added

- **`parley_emit.py`, a conforming writer in one vendorable Python file** (flyingrobots/parley#84).
  Standard library only, Python 3.9 or later. `define_tool`, `main` and `Run` mirror the
  TypeScript writer: the bootstrap line before work and the receipt created before it, one `seq`
  across stdout, stderr and the receipt, `inv` derived exactly as the TypeScript writer derives it,
  declared-secret redaction with the head's `redacted` and `redaction` events, sidecars over 65,536
  bytes, `.parley/.gitignore` create-if-absent with the state-directory fallback, `--help` and
  `--schema` as runs, `--human` through a renderer, `--dry-run`, a top-level handler that turns
  every exception into a schema'd line with the right exit status, whole-line descriptor writes
  that wait on `EAGAIN` and report `EPIPE` as status 4, and capture of `sys.stdout` and
  `sys.stderr` into the receipt while the writer runs.
- **Retention per tool from the start**: only bundles whose head names this tool are counted and
  deleted, as decided on flyingrobots/parley#75.
- **The seventeen draft schemas embedded byte for byte**, pinned by commit and digest by
  `scripts/sync_schemas.py` (`bun run sync-schemas`); a stale copy fails the suite. A bounded
  checker, `validate_line` and `check_record`, lets a tool validate its own output line by line
  without a dependency, and reports a keyword it does not implement.
- **`python3 parley_emit.py --vendor-info`**: one `parley.tooling.vendor_info` 1.0.0 line with the
  file's SHA-256, for pinning a vendored copy (`vendor-info.schema.json`).
- `examples/count.py`, the Python twin of the TypeScript example, which checks its arguments in its
  `resolved` callback, before the bootstrap line, so a usage error is `startup.arguments_invalid`,
  exit 3, with no receipt (flyingrobots/parley#91); a `unittest` suite and a Bun
  test that runs it with the TypeScript oracles, so `bun test` covers this writer.

### Fixed

- **`--` ends the writer's flags** (flyingrobots/parley#103). `main` used to remove every argument
  equal to one of its own flags wherever it stood, so a tool flag whose value was `-h`, `--help`,
  `--schema`, `--dry-run`, `--human` or `--humanize` lost it and switched the writer's behaviour.
  Now those flags are recognised only before the first `--`; that `--` is removed and every
  argument after it reaches `resolved`, `inputs` and the handler untouched (`edit -- --note -h`
  gives the tool `["--note", "-h"]`; `edit -- a -- b` gives `["a", "--", "b"]`), and nothing after
  it is ever the command. The TypeScript writer follows the same rule. A vendored copy carries the
  defect until it is re-vendored; `--vendor-info` names the new digest.
- **The command is chosen by position, and only that one argument is removed**
  (flyingrobots/parley#101). `main` used to remove every argument equal to the command's name and
  take the first argument anywhere that named a command, so a flag value equal to a command name
  was lost (`edit --reason edit` gave the tool `["--reason"]`, and its parser then failed) or chosen
  as the command (`--reason plan edit` ran `plan`). Now, once the writer's flags are set aside, the
  first remaining argument is the command; in a tool with more than one, a first argument that
  names none is `startup.unknown_command`, exit 3. The TypeScript writer follows the same rule.
  A vendored copy carries the defect until it is re-vendored; `--vendor-info` names the new digest.
