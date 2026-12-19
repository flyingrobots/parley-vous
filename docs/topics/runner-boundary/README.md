# Wrapper-to-recorder boundary

The command runner splits one invocation into an outer wrapper and an inner recorder ([RFC 0002](../../rfc/0002-instrumented-command-runner.md) §§3–5 and §8, [ADR 0012](../../adr/0012-instrumented-command-runner.md)). The wrapper owns the child's console and the process exit the caller sees. The recorder owns the v0.3 JSON Lines lifecycle on dedicated protocol sinks. This page records what the current core writer does at that boundary, as the fixture suite in `crates/parley-vous-core/tests/wrapper_recorder.rs` observed it, and the one adapter constraint that suite found. Its [test plan](test-plan.md) is the contract ledger.

The runner binary is not shipped yet. The suite simulates the outer wrapper: it never spawns a child process and never opens a PTY. Child stdout and stderr are buffers the harness fills with markers. Recorder bytes go to in-memory protocol sinks.

```mermaid
flowchart LR
    W["Simulated outer wrapper"] --> C["Child stdout and stderr buffers"]
    W --> B["Core bridge and writer"]
    B --> S["Dedicated protocol sinks"]
    B --> R["Receipt"]
    C -.->|"no protocol bytes"| S
```

_Figure 1. The fixture keeps child console buffers apart from the recorder's protocol sinks. The core writer can bind those sinks; the native adapter cannot._

## What the writer expresses today

The core writer can keep recorder output off the simulated child's streams, close a failed child with a protocol status that is not the child's exit, refuse protocol `end` status 3, warn on an invalid tool record, and leave an already written `end` unamended after a later close failure. Those outcomes needed no change to `spec/parley-vous-v0.3.md` or to production code in `crates/parley-vous-core`.

| Case | What the fixture observed |
| --- | --- |
| Healthy simulated child exit 0 | Outer wrapper returns 0. `end.status` is 0. |
| Simulated child exit 3 | `parley_runner.completed` records `termination.kind` `exit_code` and `termination.code` 3. A `parley-vous.error` is written. `end.status` is 2. Outer wrapper returns 3. Protocol `end.status` is never 3. |
| Reserved protocol status | `end(3)` is refused as `write.reserved_status`. Status 3 remains the startup path in spec §3.2 and §3.4. |
| Console isolation | Across start, emit, warning, error and end, child stdout and stderr hold only their markers. Bootstrap, runner records and `end` land on dedicated protocol stdout. Warnings and errors land on dedicated protocol stderr. |
| Discovery | `--schema` is a run: bootstrap, `command`, `schema` and `end` on dedicated sinks. No child is simulated. |
| Declared secret in runner args and metadata | The writer replaces `fixture_declared_secret_value` with `[redacted]` in the receipt. No artifact byte filter runs in this suite. Receipt redaction is the writer's. |
| `end.redacted` | True when the receipt head carries `redacted` or a `redaction` event reached the receipt, matching spec §3.3. A healthy run with neither leaves `end.redacted` false. |
| Invalid `parley_runner.started` | After the three runner schemas are held, removing `request` leaves the record written and produces `output.record_invalid` naming `parley_runner.started`. A warning alone does not change status. |
| Pre-bootstrap receipt failure | Both `/work` and the state location are unwritable. Start returns `startup.receipt_unwritable` and status 3. Stdout is empty. Stderr holds one `startup.failed` line. There is no receipt and no `end`, including no `end` with status 3. |
| Mid-run required sink failure | After bootstrap, dedicated protocol stdout is refused. The run reports an error where a sink still works and closes with status 4. |
| Close failure after `end` | Receipt append is made to fail after the `end` bytes land. The `end` already written keeps status 0. A later emit is refused as `write.after_end`. The recorder status is 4, carried by the exit status alone (spec §3.3). |

_Table 1. Writer-boundary behaviour the fixture suite observed on the host. Each row is asserted by a named test in the [test plan](test-plan.md)._

The three runner schemas stay tool records. Holding them in the declaration lets the writer evaluate `parley_runner.*` after redaction. That check does not move those schemas into the protocol catalog. See [Runner tool-record schemas](../runner-schemas/README.md).

## The native adapter cannot bind dedicated non-stdio sinks

RFC 0002 §3 requires the inner recorder's protocol lines to stay off the child's output. The core writer can do that: `parley_vous_core::bridge::Host` is generic over its `Streams` port, and the fixture binds `MemoryStreams` so protocol stdout and stderr are memory buffers, not the process console. Existing core writer tests already drive the writer that way.

The Unix crate `parley-vous` cannot. `Adapter::new` and `Adapter::with_callbacks` always construct `NativeStreams`. `NativeStreams::write` delivers protocol stdout and stderr to the process's `io::stdout()` and `io::stderr()`. The adapter has no constructor that takes another `Streams` implementation, and `wire()` always returns a host whose streams are `NativeStreams`. A wrapper built on the current adapter would write recorder lines onto the same process streams the child would inherit, unless a later change supplies dedicated sinks.

That gap is recorded for RFC 0002 release work (R0-4). This suite does not add an adapter API, and it does not route protocol output through a test-only hack. Until the adapter can bind dedicated non-stdio sinks, the compatibility proof for isolated recorder streams is the core bridge over memory ports, not the native adapter.

The same reading explains why the suite lives under `crates/parley-vous-core/tests/` rather than under the adapter crate: only the core host currently accepts a `Streams` implementation that is not the process console.

## How to run the suite

The suite is an integration test of `parley-vous-core`. `cargo test` on the host runs it. The focused command is:

```sh
cargo test -p parley-vous-core --test wrapper_recorder --locked --offline
```

_Listing 1. The focused command that runs the wrapper-to-recorder fixture suite. It needs the repository's pinned Rust toolchain and does not spawn a child process._

A passing run reports twelve tests and zero failures. The suite does not establish spawn, pipe forwarding, PTY capture, artifact byte filtering, project placement, or reader behaviour. Those remain later RFC 0002 work.

## What this page does not claim

The fixture proves the core writer can express the RFC 0002 wrapper/recorder split when the caller supplies dedicated sinks. It does not prove that a shipped wrapper exists, that `Adapter` can keep recorder lines off the child console, or that the three runner schemas have left draft. A change to the adapter's stream binding, or a writer that cannot keep recorder bytes off the child's buffers, belongs in a later change and in this page's next revision.
