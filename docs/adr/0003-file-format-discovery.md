# ADR 0003: Should `--schema` list the file formats a tool reads and writes?

Status: **accepted** by the owner on 2026-12-05: build now, option C, before the first unified release; #431 blocks #224. Implementation: flyingrobots/parley-vous#431. This record is research; merging it does not build the capability.

## Contents

- [Recommendation](#recommendation)
- [The question](#the-question)
- [What exists today](#what-exists-today)
- [The options](#the-options)
- [The recommended shape](#the-recommended-shape)
- [Answers to the open questions](#answers-to-the-open-questions)
- [Cost and protocol impact](#cost-and-protocol-impact)
- [Limits of this record](#limits-of-this-record)
- [The decision asked of the owner](#the-decision-asked-of-the-owner)
- [The owner's decision](#the-owners-decision)

## Recommendation

**Build it, small, and before the first release (#224).** Let a command declare the file formats it reads and writes, by exact `(id, version)`, beside the message types it emits; and let `--schema` print each file format's document on a `schema` line marked as a file format. It is cheap now because no `parley-vous.*` schema is released yet, so the change is a draft edit under Unreleased; after the release it becomes a new minor of `parley-vous.command` and a new major of `parley-vous.schema` (see option D).

If the owner would rather not grow the protocol for one known consumer, the fallback is option A (don't build): the formats stay as files in each tool's repository, which is what theme-book does today.

## The question

`--schema` answers "what lines can this tool print?" through each `command` line's `emits`. It cannot answer "what files does this tool read or write?", yet for some tools that is the larger contract. theme-book is adding three hand-edited file formats (a dialect, a token map and a role file; flyingrobots/theme-book#44) that its commands read and write. An agent that wants to write a valid token map has to find the schema in the repository (flyingrobots/parley-vous#238).

## What exists today

Evidence, from the specification and schemas on `main`:

| Fact | Source |
| --- | --- |
| Discovery is a run; it carries two message types, `command` and `schema` | spec §4.1 (`spec/parley-vous-v0.3.md`, "Discovery is a run") |
| `app --schema` MUST emit one `command` line per command and one `schema` line per message schema the program can emit | spec §4.2 |
| A `command` line carries `name`, `intent`, `effects`, `secrets` and `emits`, the last a list of `(id, version)` | `schemas/parley-vous.command.schema.json`; `emits: [EmittedType!]!` in `spec/parley-vous.graphql` |
| `effects.reads` and `effects.writes` are path patterns (`<cwd>/**/*.css`), not formats | spec §4.3, the `command` example |
| A `schema` line carries `id`, `version` and the JSON Schema document, and nothing says what kind of thing the schema describes | `schemas/parley-vous.schema.schema.json` (properties: `id`, `version`, `schema` and the envelope) |
| Nothing is released under the Parley-vous name yet: `schemas/released/` holds no snapshot | `schemas/released/` on `main`; `README.md` status note |

_Table 1. What the protocol says now._

## The options

| Option | What it is | For | Against |
| --- | --- | --- | --- |
| A: don't build | Formats stay in each tool's repository and documentation | No protocol change; nothing to maintain | An agent cannot discover a format from the tool; each tool invents its own convention |
| B: library only | The writer library prints file formats as ordinary `schema` lines | No message change | A `schema` line would then mean "a line this tool may print" or "a file", with nothing to tell them apart: a reader would mistake a file format for a message, which §4.2's promise forbids |
| C: protocol, marked (**recommended**) | `command` gains `reads_formats` and `writes_formats` (each a list of `(id, version)`); `schema` gains an optional `describes` naming what the document is for, `"message"` (the default when absent) or `"file"` | Discoverable from the tool; a reader cannot confuse the two; per command, as `emits` is | Two draft message changes and one §4.2 sentence; the writer library and the core grow the declaration |
| D: protocol, later | As C, but after the first release | Keeps the first release smaller | Two released messages change under §4.5. The schemas are open, so `reads_formats` and `writes_formats` are optional fields a minor may add, but the minor cannot promise to accept every older line, since one may already carry a value under those names. `describes` is not safe to ignore: a reader that ignores `describes: "file"` takes a file format for a message, so adding it is a major of `parley-vous.schema`. Before release both are drafts that change in place |

_Table 2. The options. Option C's member names are proposals, not settled._

## The recommended shape

Illustrative only; no program emits this today:

```jsonl illustrative
{"event":"command","name":"tokens","intent":"Rewrite the token map","effects":{"reads":["<cwd>/tokens.json"],"writes":["<cwd>/tokens.json"],"network":false,"idempotent":true,"bookkeeping":[]},"secrets":[],"emits":[{"id":"theme-book.tokens","version":"1.0.0"}],"reads_formats":[{"id":"theme-book.token-map","version":"1.0.0"}],"writes_formats":[{"id":"theme-book.token-map","version":"1.0.0"}],"_schema":{"id":"parley-vous.command","version":"1.0.0"}}
{"event":"schema","id":"theme-book.token-map","version":"1.0.0","describes":"file","schema":{"type":"object"},"_schema":{"id":"parley-vous.schema","version":"1.0.0"}}
```

The envelope members `t`, `seq` and `run` are omitted for brevity.

- `--schema` prints one `schema` line per distinct file format any command declares, as it does per message type, deduplicated by `(id, version)`.
- `<command> --help` prints the file formats that command declares, as it prints the message types it can emit.
- `effects.reads` and `effects.writes` keep saying *where*; the new lists say *what format*. Neither implies the other.
- The core validates the declaration: a declared format with no document is a declaration error, as a declared message type with no document is today.

## Answers to the open questions

The issue left two questions open:

1. **Spec or library only?** In the spec. A library-only convention cannot stop a reader from mistaking a file format for a message (option B), and discovery is the protocol's promise (§4.2).
2. **Per command or per tool?** Per command, as `emits` is. A format read by several commands (theme-book's role file) is declared by each; `--schema` prints its document once. A per-tool list would lose which command touches which file, which is what an agent acting on one command needs.

## Cost and protocol impact

Estimates, not measurements:

- **Protocol:** `parley-vous.command` and `parley-vous.schema` change in place as drafts under Unreleased (both unreleased, Table 1); §4.1 and §4.2 gain a sentence each. No other message moves.
- **Core:** the tool declaration, discovery's line building and its declaration checks; about one task of four to six hours, with tests for each new refusal.
- **Thin APIs:** pass the declaration through once they run on the core (#243, #218, #242); nothing in the legacy engines.
- **Readers:** the reader's validation already handles a `schema` line by its pair; it must not treat a `describes: "file"` document as a message type it can expect on a stream.

## Limits of this record

- Only theme-book is known to need this. No other tool's formats were surveyed.
- The member names (`reads_formats`, `writes_formats`, `describes`) are proposals and were not checked against the SDL generator's naming rules.
- Whether a declared format's document should be held to the writer's schema subset (spec §4.7 formats, no `pattern`) is not decided here; it follows whatever the owner decides for message documents.

## The decision asked of the owner

Choose one:

- **Build C now**, before #224: a core task (declaration, discovery, checks) and the two draft message changes. Filing it would block on nothing and block #224 only if the owner wants it in the first release.
- **Build C later** (option D): file the same task, not blocking #224.
- **Don't build** (option A): close #238; theme-book keeps its schemas in its repository.

## The owner's decision

Ruled 2026-12-05: **build now, option C, before the first unified release; #431 blocks #224**. The capability is built in flyingrobots/parley-vous#431, under these constraints:

- Accept `reads_formats`, `writes_formats` and `describes`.
- Distinguish file schemas from message schemas in discovery and in any later validation. A format declaration names an exact identity and document; conflicting documents for one identity are refused, never silently deduplicated.
- A file-format declaration is not evidence that the tool read or wrote a particular file, and it does not authorize filesystem access.
- Keep file-format schemas opaque where the core cannot evaluate them: publishing a document for discovery is not a claim that Parley-vous validates every conforming document, and it must not reintroduce regex into the protocol's own validator.
- No general-purpose file-validation engine.
- Declare once through Wesley, generate everything, implement once in the core, expose through the thin APIs.
