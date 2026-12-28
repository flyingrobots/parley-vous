# parley-vous

Spec version `0.3.0`.

A writer and a reader for the [Parley-vous output protocol](https://github.com/flyingrobots/parley-vous/blob/main/spec/parley-vous-v0.3.md) (spec `0.3.0`) in one package for Bun, with a Node 22 entry for the writer.

This package combines the former `@flyingrobots/parley-emit` writer and `@flyingrobots/parley-read` reader with their exports unchanged; [CHANGELOG.md](https://github.com/flyingrobots/parley-vous/blob/main/packages/parley-vous/CHANGELOG.md) preserves both histories.

## Purpose and when to choose something else

Use `parley-vous` when a CLI or tool must emit protocol-conforming JSON Lines with receipts, sequencing, redaction, and exit statuses, or when a program must load and query receipts left by those tools.

| Situation | Recommended choice | Reason |
| --- | --- | --- |
| TypeScript or JavaScript tool running on Bun 1.2.5+ | `parley-vous/write` | Full writer API with bootstrap, receipts, redaction, and `--human` rendering. |
| TypeScript or JavaScript tool running on Node 22 | `parley-vous/write` | Node ESM bundle (`dist/write.js`) with bundled credential matcher. |
| Program loading, validating, or querying existing receipts | `parley-vous/read` | Implements receipt loading, folding, ranking, and budgeted reads over Bun. |
| Python CLI or tool emitting Parley-vous JSON Lines | `parley-emit-py` | Native Python writer in the same repository. |
| One-off script or plain log output with no agent consumer | Standard `console` or plain JSON | Avoids receipt files, schemas, and protocol bookkeeping. |

_Table 1. When to use `parley-vous` and when another package or plain output fits better._

The package version (`0.1.0`) moves with this code, the spec version (`0.3.0`) moves when the protocol changes, and each message schema moves independently.

## Prerequisites

Make sure your runtime matches the entry point you import before installing.

| Requirement | Needed for | Notes |
| --- | --- | --- |
| Bun `>=1.2.5` | `.`, `./write`, `./read` | Supports all three exports and matches `engines.bun` in `package.json`. |
| Node `22` | `./write` | Uses the bundled ESM entry at `dist/write.js`; `./read` is not targeted at Node. |
| POSIX filesystem | Receipts and `mainInteractive` | Spec `0.3.0` paths and `/dev/tty` interactive sessions target macOS and Linux. |
| Node-API 6 binding (optional) | Directory-relative operations | Prebuilt under `native/` for Linux x64 (glibc) and macOS arm64; no install script compiles it. |

_Table 2. Runtime and platform prerequisites for `parley-vous`._

The package installs `ajv`, `ajv-formats`, and `@flyingrobots/secret-shapes` automatically as dependencies.

## Installation

Install `parley-vous` with Bun (or npm when consuming `parley-vous/write` from Node 22).

```bash
bun add parley-vous
```

_Listing 1. Install `parley-vous` into a Bun project._

Version `0.1.0` is not published on npm yet; inside this repository, it is the workspace package `parley-vous`. See the [release workflow](https://github.com/flyingrobots/parley-vous/blob/main/docs/workflows/release-parley-vous/README.md) for publication status.

## First result

Save the following complete tool as `count.ts` and run it with `bun run count.ts files` in a directory containing two regular files (`a.txt` and `b.txt`).

```ts
import { readdirSync } from "node:fs";
import { defineTool, main } from "parley-vous/write";

const COUNT = {
  $schema: "https://json-schema.org/draft/2020-12/schema",
  $id: "https://flyingrobots.dev/parley-emit/schemas/count.result/1.0.0",
  type: "object",
  required: ["event", "t", "seq", "run", "files", "_schema"],
  properties: {
    event: { const: "result" },
    files: { type: "integer", minimum: 0 },
    _schema: {
      type: "object",
      required: ["id", "version"],
      additionalProperties: false,
      properties: { id: { const: "count.result" }, version: { const: "1.0.0" } },
    },
  },
};

const tool = defineTool({
  name: "count",
  version: "0.1.0",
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

function interpret(args: string[], command: string): Record<string, unknown> {
  if (args.length) throw new Error(`${command} takes no arguments, and was given ${args.length}`);
  return { command, args: [] };
}

const status = await main(tool, ["count", ...process.argv.slice(2)], (run) => {
  const names = readdirSync(run.cwd, { withFileTypes: true }).filter((entry) => entry.isFile()).map((entry) => entry.name);
  run.step(`counted ${names.length} regular file(s)`, "directories and special files are not files; only regular files count", { names });
  run.result({ event: "result", files: names.length }, { id: "count.result", version: "1.0.0" });
}, { resolved: interpret });
process.exit(status);
```

_Listing 2. Complete `count.ts` tool using `parley-vous/write` (source: `packages/parley-vous/examples/count.ts`)._

Running this example performs the following side effects:

| Side effect | Path or stream | Purpose |
| --- | --- | --- |
| Read directory | `<cwd>/*` | Lists direct regular files to count them. |
| Create file | `.parley-vous/.gitignore` | Created with `*` if absent so receipts are never committed by accident. |
| Create file | `.parley-vous/receipts/<run>.jsonl` | Stores the run's full receipt (falls back to `$XDG_STATE_HOME/parley-vous/<repo-hash>/receipts/` if needed). |
| Write stream | `stdout` | Emits `run`, `result`, and `end` JSON Lines (or human prose under `--human`). |
| Write stream | `stderr` | Empty on success; carries warnings or errors otherwise. |

_Table 3. Side effects produced by running Listing 2 with `files`._

Observed `stdout` captured from `bun run examples/count.ts files` in a directory holding two regular files (timestamps, run IDs, and paths vary per run):

```jsonl
{"event":"run","t":1795352899887,"seq":0,"run":"01M81NYC9E28S33150VJB8ZP7E","tool":"count","v":"0.1.0","inv":"638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16","paths":{"receipt":"/private/tmp/parley-emit-readme.Ra5U/work/.parley-vous/receipts/01M81NYC9E28S33150VJB8ZP7E.jsonl"},"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.run.bootstrap","version":"1.0.0"}}
{"event":"result","t":1795352899890,"seq":3,"run":"01M81NYC9E28S33150VJB8ZP7E","files":2,"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"count.result","version":"1.0.0"}}
{"event":"end","t":1795352899890,"seq":4,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/private/tmp/parley-emit-readme.Ra5U/work/.parley-vous/receipts/01M81NYC9E28S33150VJB8ZP7E.jsonl","redacted":false,"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}
```

_Listing 3. Captured `stdout` lines from a conforming run with exit status `0`._

The receipt file named in `paths.receipt` records the full sequence (`seq` `1` through `4`), including the `receipt.head` and `receipt.step` entries omitted from `stdout`:

```jsonl
{"event":"receipt.head","t":1795352899887,"seq":1,"run":"01M81NYC9E28S33150VJB8ZP7E","tool":"count","v":"0.1.0","inv":"638c446f866624d00aed41b516d92549f87b0197871ae5db312b7edaa8051a16","argv":["count","files"],"resolved":{"command":"files","args":[]},"inputs":[],"effects":{"reads":["<cwd>/*"],"writes":[],"network":false,"idempotent":true,"bookkeeping":[{"op":"create","scope":"/private/tmp/parley-emit-readme.Ra5U/work/.parley-vous/receipts/"},{"op":"create","scope":"/private/tmp/parley-emit-readme.Ra5U/work/.parley-vous/.gitignore"},{"op":"delete","scope":"/private/tmp/parley-emit-readme.Ra5U/work/.parley-vous/receipts/"},{"op":"create","scope":"/tmp/parley-emit-readme.Ra5U/state/parley-vous/4b10e884505764fd/receipts/"},{"op":"delete","scope":"/tmp/parley-emit-readme.Ra5U/state/parley-vous/4b10e884505764fd/receipts/"}]},"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.receipt.head","version":"1.0.0"}}
{"event":"receipt.step","t":1795352899890,"seq":2,"run":"01M81NYC9E28S33150VJB8ZP7E","decision":"counted 2 regular file(s)","because":"directories and special files are not files; only regular files count","detail":{"names":["b.txt","a.txt"]},"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.receipt.step","version":"1.0.0"}}
{"event":"result","t":1795352899890,"seq":3,"run":"01M81NYC9E28S33150VJB8ZP7E","files":2,"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"count.result","version":"1.0.0"}}
{"event":"end","t":1795352899890,"seq":4,"run":"01M81NYC9E28S33150VJB8ZP7E","status":0,"receipt":"/private/tmp/parley-emit-readme.Ra5U/work/.parley-vous/receipts/01M81NYC9E28S33150VJB8ZP7E.jsonl","redacted":false,"producer":{"tool":"example","v":"0.1.0","hostname":"localhost"},"_schema":{"id":"parley-vous.end","version":"1.0.0"}}
```

_Listing 4. Captured receipt file referenced by Listing 3._

The repository doctor validates all three streams (`stdout`, `stderr`, and the receipt) against the `parley-vous.*` schemas at version `1.0.0`.

## Everyday use and failure recovery

Import the narrowest subpath your program needs so writers do not pull in reader-only modules.

| Import | Exported surface | Typical use |
| --- | --- | --- |
| `parley-vous/write` | `defineTool`, `main`, `mainInteractive`, `Run`, `SCHEMAS`, `exactJson`, `exactText`, `parseExact` | Tools emitting protocol JSON Lines and receipts. |
| `parley-vous/read` | `loadReceipts`, `queryReceipts`, `rankRecords`, `foldRuns`, `openRecords`, `validator` | Consumers inspecting receipts left by tools. |
| `parley-vous` | Both subpaths plus generated `Messages` types and `SchemaRef` | Programs that both write and read receipts. |

_Table 4. The three package entry points exported by `parley-vous`._

For day-to-day commands, the writer handles `--help`, `--schema`, `--dry-run`, and `--human` (alias `--humanize`) automatically. When a run fails, use the exit status and diagnostic code to choose the recovery action.

| Exit status | Typical code | Meaning | Recovery |
| --- | --- | --- | --- |
| `0` | — | Run succeeded and `end` was written. | Read the `result` line or receipt path. |
| `2` | `uncaught.exception` or tool error | Handler threw or reported an error after bootstrap. | Inspect the receipt `error` record (stack traces stay in the receipt copy only). |
| `3` | `startup.arguments_invalid` | Argument parsing or `resolved` threw before bootstrap. | Fix the invocation arguments; no receipt was kept. |
| `3` | `startup.receipt_unwritable` / `startup.secret_in_path` | Neither the working directory nor `$XDG_STATE_HOME` could hold a safe receipt. | Run from a writable directory whose path contains no declared secret value. |
| `4` | `redaction.schema_conflict` / `sink.sidecar_failed` | Redaction invalidated a record under its schema, or output/sidecar writing failed. | Adjust the record schema or resolve the failing output sink and re-run. |

_Table 5. Common exit statuses, diagnostic codes, and recovery actions._

The writer guarantees that a run reaching bootstrap always closes with an `end` line, even when an internal error occurs.

## Where to go next

Read the full reference and repository contracts using the canonical links below (all resolve on npmjs.com and GitHub).

| Resource | What it covers |
| --- | --- |
| [Full `parley-vous` reference](https://github.com/flyingrobots/parley-vous/blob/main/docs/topics/parley-vous/reference.md) | Detailed writer and reader guide, interactive terminals, declared inputs, redaction, exact integers, history streams, and captured query examples. |
| [Parley-vous spec v0.3](https://github.com/flyingrobots/parley-vous/blob/main/spec/parley-vous-v0.3.md) | Normative protocol specification. |
| [Writer topic reference](https://github.com/flyingrobots/parley-vous/blob/main/docs/topics/parley-emit/README.md) | Writer invariants and design notes. |
| [Reader topic reference](https://github.com/flyingrobots/parley-vous/blob/main/docs/topics/parley-read/README.md) | Receipt loading, folding, ranking, digest budgets, and number limits. |
| [Reader test plan](https://github.com/flyingrobots/parley-vous/blob/main/docs/topics/parley-read/test-plan.md) | Contract ledger and evidence mapping for reader rules. |
| [ADR 0011: Held directories](https://github.com/flyingrobots/parley-vous/blob/main/docs/adr/0011-held-directories.md) | Source builds and test matrix for the optional Node-API 6 filesystem binding. |
| [Release workflow](https://github.com/flyingrobots/parley-vous/blob/main/docs/workflows/release-parley-vous/README.md) | Release gating and npm publication steps. |
| [Releasing the spec and schemas](https://github.com/flyingrobots/parley-vous/blob/main/docs/workflows/release-spec/README.md) | Schema versioning and snapshot pin policy. |
| [CHANGELOG.md](https://github.com/flyingrobots/parley-vous/blob/main/packages/parley-vous/CHANGELOG.md) | Combined history of `@flyingrobots/parley-emit`, `@flyingrobots/parley-read`, and `parley-vous`. |

_Table 6. Canonical documentation links for `parley-vous`._

## License

Apache-2.0. See [LICENSE](https://github.com/flyingrobots/parley-vous/blob/main/packages/parley-vous/LICENSE) and [NOTICE](https://github.com/flyingrobots/parley-vous/blob/main/packages/parley-vous/NOTICE).
