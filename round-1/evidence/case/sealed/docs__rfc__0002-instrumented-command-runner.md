# RFC 0002 · Give an ordinary command a history

**Editor’s Edition · Accepted design · December 18, 2026**  
Decision owner James Ross · [ADR 0012](../adr/0012-instrumented-command-runner.md) · [Draft baseline at 7007ee0f](https://github.com/flyingrobots/parley-vous/tree/7007ee0f)

A Wesley pre-push check failed. By the time someone investigated, the terminal output was gone. The investigator could name the test binary, but couldn’t name the test. [Thirty-six reruns passed](https://github.com/flyingrobots/wesley/pull/1111#issuecomment-7573432999). None could tell us what the first run printed.

The next investigator should be able to open another worktree, find that first failure and read the surviving diagnostic. The command should need no changes.

```sh
parley-vous run -- cargo xtask preflight
parley-vous history --project --failed --human
parley-vous inspect "$run_id" --stream stderr --human
```

This is the accepted interface for development. The examples describe behavior to build and test. They make no claim about an installed release.

## 1. What one run can establish

**Each attempt gets its own receipt when recording is available.** A retry can change the latest outcome. It cannot change what an earlier attempt reported. Successful attempts keep their receipts even when their output is discarded.

The runner can say which command it requested, what it observed on the pipes, how long it waited and how the child terminated. If the child reported a failing test, a reader can quote that diagnostic and identify its source. A successful exit alone says nothing about which tests ran.

| Evidence | Example | Limit |
| --- | --- | --- |
| Observed by the runner | The child exited 101 and wrote these bytes to stderr | The bytes may contain a false claim |
| Declared by a producer | A test harness names a failing case | Preserve the producer and record reference |
| Derived by a reader | One failure among 37 recorded attempts | State the search window, omissions and grouping rule |
| Independently checked | The available artifact matches its recorded digest | Identify the check, subject and time in a separate record |

These are distinctions in meaning. They do not introduce a universal protocol enum. A digest check today cannot establish what existed yesterday. An observation of a declaration does not verify it.

For an arbitrary executable, omit `inv` and leave `inputs_complete` absent. A reader interprets absence as unknown and never attributes that judgment to the producer. A run ID identifies an attempt. Equal argument lists, a clean checkout and matching revisions do not prove equal inputs. A native producer may establish its own invocation identity under the existing rules.

## 2. One runner for every repository

```mermaid
flowchart TD
    C["parley-vous run"] --> R["Rust command runner"]
    X["Embedded caller such as Wesley xtask"] --> R
    R --> P["Child process"]
    P --> T["Live output and optional bounded capture"]
    T --> A["Local diagnostic artifacts"]
    R --> W["Native adapter and protocol writer"]
    W --> D["Per-attempt receipt"]
    W --> H["Project history"]
```

| Owner | Responsibility |
| --- | --- |
| `parley-vous-cli` | Ship the existing binary name, parse options, dispatch queries and return the wrapper result |
| `parley-vous-runner` | Execute processes, supervise streams, select project storage, manage artifacts and expose the same behavior through Rust |
| `parley-vous` | Supply native host ports and the adapter without a mandatory runner dependency |
| `parley-vous-core` | Own protocol rules, validation, writer, reader, declared-secret handling and history mechanics under the existing no-std boundary |
| Consumer | Choose the commands and supply any domain declarations it can support |

The CLI and embedded callers use one implementation. The Rust API returns the launch result, child termination if known, recording outcome and available evidence references separately. Only the outer CLI maps them into one process exit. Keep process creation, Git discovery, PTY support and configuration parsing outside the core.

A [Wesley-only log file](https://github.com/flyingrobots/wesley/pull/1118) would help one hook. The same failure can occur during manual preflight, a CI job or an agent session. Wrapping the common command covers those entry points wherever the wrapper is used. Instrumenting the steps inside it adds detail. No shell integration, daemon, network service or change to the child is required.

## 3. The console belongs to the child

```text
parley-vous run [options] -- <executable> [args...]
parley-vous history [--project] [--failed] [--since TIME] [--limit N] [--human]
parley-vous inspect RUN [--tree] [--stream stdout|stderr|pty] [--human]
```

The separator ends wrapper parsing. Pass the remaining arguments directly to the executable, without shell interpolation. Preserve native argument values at launch even when their recorded representation must be withheld. Never read stdin for evidence.

**Execution and recording have different contracts.** The outer `run` command is a process wrapper. Its console and exit code do not implement the v0.3 JSON Lines command contract. An inner recorder uses the protocol lifecycle and dedicated sinks. Its bootstrap, messages and terminal records must never enter the child’s output. Reserve stderr for child diagnostics except for clearly prefixed wrapper failures or warnings, excluded from child capture.

Keep `query` and `open` available. They and the new reader commands use the ordinary protocol console by default. For stream inspection, encode bounded binary chunks as base64 in versioned records with offsets and gaps. Human rendering escapes control sequences and marks omissions. Never send arbitrary captured terminal instructions back to a terminal. Inspection never executes a command. There is no v1 `replay` operation.

### How output moves

| Mode | Behavior | What a reader may infer |
| --- | --- | --- |
| Pipes, initial capture mode | Inherit stdin, drain stdout and stderr concurrently and forward each to its original destination as data arrives | Each stream has its own order. Cross-stream arrival order is only an observation |
| Inherit, selected by `--no-capture` | Pass all three descriptors through and record capture as disabled | No stream bytes were observed by this mechanism |
| PTY, later phase | Use a pseudoterminal for an interactive session and record one merged stream | The transcript cannot recover separate stdout and stderr |

Pipes may change buffering, color, prompts and terminal detection. Preserve byte order within each successfully forwarded pipe. Never promise exact flush timing. Bound queues and apply backpressure. A slow artifact sink must degrade capture explicitly if it cannot keep up. Keep draining the child. A broken downstream pipe is a forwarding failure and must follow documented platform pipe behavior, never silently become a successful copy.

Initially use pipes unless the operator selects inheritance. Defer automatic PTY selection until resize, job control, terminal restoration and redirected streams pass platform tests. Never merge a redirected stream automatically. Reject unsupported explicit modes before launch.

## 4. One child, two outcomes

The two numbers below answer different questions. A script needs the child’s result. A reader needs to know whether the recorder completed its work. For example, a child exit of `3` yields shell status `3`, a recorded child code of `3` and, with healthy recording, a protocol end status of `2`.

| Event | Outer wrapper, normal policy | Recorder, when writable |
| --- | --- | --- |
| Child exits 0 | 0 | Completion with code 0 and end 0 |
| Child exits nonzero, including 2, 3, 4, 125, 126 or 127 | Preserve that code | Actual code, structured child error and end 2 |
| Child dies by signal S | On Unix restore default disposition and re-raise S after cleanup where possible, otherwise use documented 128 + S fallback | Signal identity, structured child error and end 2 |
| Invalid wrapper options or runner setup prevents launch | 125 | Before bootstrap use the startup failure path if available. After bootstrap report a structured failure and close with 2 if possible |
| Executable cannot run or cannot be found | 126 or 127 respectively | Record launch failure if possible. No child completion |
| Required recorder sink fails | Warn and preserve the child outcome | Recorder status 4 takes precedence. Write end 4 only if still possible and no end has begun |

The outer codes are conventions. A numeric code alone cannot distinguish a child exit of 127 from a missing executable. Preserve the stage and kind of failure. A recorder failure before bootstrap follows §3.2, where status 3 is reserved. It never produces an end with 3. A failed optional history append alone follows §8 and does not invalidate a durable receipt.

**Default policy.** If recording cannot start, warn and still run the requested command when execution is otherwise safe. If recording breaks later, continue forwarding and waiting. Never retry the command to repair missing evidence. When the outcome cannot be learned, report a supervision failure with outer status 125 and leave the child outcome unknown.

**Strict policy.** With `--strict-receipt`, failure to establish the required receipt before launch prevents launch and returns 125. After launch, return 125 for required receipt failure even when the child succeeded. Preserve the actual termination in the API and wherever writable, and warn that effects may already have occurred. Strictness concerns receipt durability. It cannot roll back the child or guarantee optional history and artifacts.

Once end begins, never amend or append to it. A later close failure may leave a valid-looking end and a failed recorder result. Expose that difference through the API and wrapper diagnostic. Neither the receipt nor the wrapper’s exit alone can always communicate both outcomes.

### Interruptions

Reserve the receipt and write the head before launch when available. Emit the started record only after successful spawn. If interrupted between spawn and that record, a missing start cannot prove the child never ran.

Handle INT, TERM and HUP on supported Unix hosts from the first pipe release. Avoid duplicate forwarding when the terminal has already signaled the foreground group. Signal only a group the runner owns. Bound the grace period and post-exit pipe drain, including when a descendant holds an open descriptor. Document escalation and test for stranded children. Distinguish a forwarded interrupt from the termination actually observed. A child can catch an interrupt and exit normally.

A killed recorder cannot finalize its own receipt. Preserve safely staged fragments where possible. A missing end in the examined window leaves completion unresolved. Readers must not invent a signal, an exit or a successful flush.

## 5. Keep the failure within a budget

By default retain diagnostics on nonzero exit or signal and discard successful output after recording the disposition. Keep incomplete attempts distinguishable from failures. Staging is private, bounded and subject to the same privacy rules as retained data.

1. Forward original bytes live. Apply declared-secret matching and default heuristic screening to the separate persistence path before any staging, hashing or truncation.
2. Keep boundary state across reads. A secret split across chunks or spanning a retention cut must never be written in pieces. If safe processing cannot continue, withhold the affected capture and record the loss.
3. For each stream, keep up to 16 MiB of sanitized bytes. Above that limit retain the first 4 MiB and last 12 MiB using bounded staging. Store the gap in metadata. Render a marker only at inspection time.
4. Finalize the file before publishing its reference. Hash exactly the retained sanitized bytes with SHA-256. Record the two ranges so a reader cannot mistake the join for original output.

For 20 MiB of sanitized output the retained ranges are [0, 4 MiB) and [8 MiB, 20 MiB). The gap is 4 MiB. Even a one-byte excess creates a gap. A truncation marker consumes no artifact bytes.

| Counter | Meaning |
| --- | --- |
| `observed_bytes` | Raw bytes read from this stream |
| `sanitized_bytes` | Bytes produced by the persistence filter |
| `retained_bytes` | Bytes in the finalized artifact |
| `omitted_bytes` | Sanitized bytes excluded from that artifact, with reason |

For a fully processed stream, `sanitized_bytes = retained_bytes + omitted_bytes`. Replacement can change length. Never subtract a sanitized count from a raw count to infer truncation. Record policy discard, truncation, unavailable capture and incomplete reads separately. Unknown counts stay unknown. An unread suffix has no invented size.

### Privacy and custody

Do not dump the environment or record stdin. Accept repeated `--redact-env NAME` declarations and API equivalents. Sanitize arguments, paths, errors, receipt metadata and history as well as artifacts. Withhold values that cannot be represented safely. Run the core’s receipt redaction and validation rules independently of the byte filter. An artifact replacement count does not set the protocol’s `end.redacted` flag by fiat.

Heuristics cover recognizable token and key forms. Record the effective policy and replacement counts. Operators may disable heuristics explicitly. Repository configuration cannot weaken operator protections, expand capture authority or redirect writes. Redaction is fallible. Live output remains visible to the original destination, including any upstream logger. Use inheritance and omit sensitive argument values when persistence would be inappropriate.

Use private files and held directories for creation, inspection and cleanup. Resolve artifact references inside their run directory. Refuse absolute paths, traversal, symlink escapes and directory substitution. An unavailable artifact leaves its receipt intact. Distinguish deliberate eviction backed by a custody record from a missing file of unknown cause.

## 6. One local history across worktrees

A project is one local Git repository, including its linked worktrees. A second clone, a remote CI runner and a colleague’s laptop have separate histories. Sharing a remote URL conveys no authority to combine them.

Discover the canonical Git common directory, resolving relative Git directory pointers and `commondir` against their proper bases. Outside Git use the canonical working directory. If discovery fails, report the reduced scope and never silently attach to an unrelated project. Derive a stable local key from the canonical path with a documented platform encoding and SHA-256. Validate the stored identity before reuse. Moving a repository may create a new history scope.

Use the platform state directory, normally `$XDG_STATE_HOME/parley-vous/projects/<project-key>/`. Keep the project identity in `project.json`, the writer’s bundles in `receipts/`, diagnostic files under `artifacts/<run-id>/` and daily UTC segments under `history/`. Preserve the original worktree and observed revision on each attempt. Report the probe method and omit unavailable Git facts. A displayed project name is never the storage key.

The runner selects this destination explicitly. Native tools keep their existing placement rules. Respect an operator’s explicit history selection and report the effective scope. Project queries must find project receipts even if the history stream is disabled, reduced or unavailable. Include discoverable legacy worktree receipts without relocating them. Deduplicate identical records by run and sequence, expose conflicts and report coverage gaps. Never infer that an absent history entry means no execution occurred.

Reuse the writer’s segmented history and independent receipt creation. Exercise concurrent appends on supported filesystems. Detect malformed or partial entries and surface incomplete coverage. A shared timeline supplies discovery, never a total causal order.

A repository may provide defaults once configuration support lands. No file is required for the ordinary case.

```toml
[project]
name = "wesley"

[history]
scope = "project"

[capture]
stdout = "on-failure"
stderr = "on-failure"
max_bytes = 16777216

[retention]
successful_receipts_days = 30
failed_receipts_days = 90
max_artifact_bytes = 536870912
```

Apply built-in defaults, repository preferences, operator environment and explicit CLI options in that order, subject throughout to operator limits. Never let a checkout turn on broader collection or extend an operator’s retention ceiling.

Reserve artifact space under a project-wide 512 MiB budget, including active staging. Serialize quota changes across writers. Evict eligible completed success artifacts first, then failed artifacts, oldest first within each group. Protect active runs and use a 24-hour safety margin for uncertain activity. If no space can be reclaimed safely, reduce or refuse capture and report it. Do not wait indefinitely or exceed the budget. Record eviction separately without rewriting the receipt.

Target 30 days for successful receipts and 90 for failed or unresolved receipts after inactivity is established. Age policy requires additional work beyond count-based retention. Until it lands, expose the actual bounded policy. Never promise that an artifact will survive as long as its receipt.

## 7. Link attempts without inventing a process tree

```mermaid
flowchart TD
    A["A · wrapped git push"] --> B["Uninstrumented hook"]
    B --> C["B · wrapped preflight"]
    C --> D["C · instrumented cargo test"]
    C -. "observed inherited token" .-> A
    D -. "caller declares trigger" .-> C
```

The solid lines describe the fixture’s execution. The dotted lines show claims available to the reader. An ordinary unwrapped push has no A receipt.

- An explicit Rust caller can declare `triggered_by` with a parent run and, when known, the source sequence. Preserve who made the declaration.
- Observe `PARLEY_VOUS_RUNNER_PARENT` as an inherited token. Label the hint `inherited_env_ancestor`. It may be stale or fabricated. It cannot prove even that the named run exists.
- Set the current run ID for instrumented descendants and bound the optional `PARLEY_VOUS_RUNNER_ANCESTORS` list. Reject malformed links, stop cycles, cap traversal and report omissions. Never manufacture a session or change a supplied `PARLEY_VOUS_SESSION`.
- Keep a native child’s receipt separate. Use `correlated_with` only with a stated basis. Neither timing nor session membership proves direct causation.

An investigator can follow links through `inspect --tree`. Show relation, source, missing targets and traversal limits. A wrapper around a single opaque process cannot enumerate its internal tests.

### Tool-owned records

Publish versioned schemas through discovery before shipping the writer. The names below belong to the runner. Their initial field contracts remain subject to fixture validation. Keep protocol envelopes and reserved IDs unchanged.

| Record | Emission point | Evidence |
| --- | --- | --- |
| `parley_runner.started` | After spawn | Safely represented request, observed resolution if available, cwd, project and worktree, Git probes, capture policy and sourced links |
| `parley_runner.artifact` | Per stream at disposition, including disabled or discarded capture when known | Stream, mode, filter policy, byte counts, ranges, loss reasons and relative reference with digest only when retained |
| `parley_runner.completed` | Once termination is observed | Monotonic duration, tagged code or signal, interruption observations and sourced correlations |

A launch failure uses the structured error path. It cannot produce a fictional child exit. Record command termination independently from artifact availability. A missing completion may reflect interrupted recording. Keep raw bytes out of protocol sidecars, which hold JSON objects.

## 8. Compatibility is a release gate

The [v0.3 specification](https://github.com/flyingrobots/parley-vous/blob/7007ee0f/spec/parley-vous-v0.3.md) governs protocol commands and the recorder. [RFC 0001](0001-observer-geometry-compatibility-and-evidence-semantics.md) and [ADR 0010](../adr/0010-observer-geometry-compatibility.md) govern the limits of every claim. [ADR 0006](../adr/0006-causal-invocation-links.md) governs link semantics. [ADR 0008](../adr/0008-independent-receipt-attestation.md) owns independent attestation.

| Existing capability | Required proof before shipping |
| --- | --- |
| §1 console rules and §§3–4 lifecycle and discovery | Document and approve the outer wrapper boundary. Test discovery, isolated recorder streams, immutable end and distinct exits against the actual writer |
| §5 placement, validation and sidecars | Demonstrate explicit project placement without changing native defaults. Validate all three tool records after redaction and reject invalid instances |
| §§8–9 history and reading | Test discovery, missing segments, conflicts and unknown tool records across supported readers. Report unsupported views honestly |
| Native binary and workspace | Preserve the binary name, document package installation changes and test existing commands, dependency isolation, workspace lints and the core Wasm build |

No change to the 17 draft protocol schemas is authorized. That alone cannot establish compatibility. If the writer or specification cannot express the separation, bring the smallest required change back for a separate ruling before release. Do not make [the coordinated schema release](https://github.com/flyingrobots/parley-vous/issues/603) depend on this work.

### What earlier tools contribute

| Design precedent | Choice here |
| --- | --- |
| Wesley #1118 | Retain the first failure while forwarding output during execution |
| `script` and asciinema | Treat a terminal transcript as a distinct recording mode |
| `chronic` | Use failure to decide what survives, while showing progress immediately |
| Atuin and shell histories | Make past attempts easy to find from another session |
| OpenTelemetry spans and build event protocols | Carry explicit context and preserve domain events from producers that know their meaning |

## 9. Proof before rollout

These are acceptance tests to run. The historical incident motivates the tests. It supplies no missing test name, signal, precise exit code or recovered transcript.

### A. The child exits 3

In an unrelated repository without a Parley-vous dependency, wrap an ordinary script. Have it emit a header, more than 20 MiB on stdout, a synthetic declared token split across writes, a final stdout marker and a distinct stderr marker. Make it wait for an acknowledgment after the header before continuing. Exit 3.

```sh
DEMO_API_TOKEN=fixture_only parley-vous run --redact-env DEMO_API_TOKEN -- ./check.sh
```

The harness must receive the header before acknowledging it. Assert shell status 3, observed child code 3, structured error and end 2. Validate the receipt with the core. Check redaction events and the aggregate flag against the actual receipt rules. Search persisted metadata, staging and artifacts for the fixture token. Force read boundaries in filter tests because separate writes may coalesce. Verify the 16 MiB limit, both retained stdout ranges, independent stderr, exact sanitized counts and digest. Repeat with non-UTF-8 bytes, exact-limit output and a one-byte excess.

### B. The investigator arrives after the worktree is gone

Use two linked worktrees of a disposable Wesley checkout. In A, instrument preflight and its test step. Make a known fixture fail once with a named panic and exit 101. Keep its diagnostic inside the retained range. Record the real revision. Run 36 successful instrumented retries of that same step. Remove A and close the terminal.

In B, give a fresh investigator only the repository and local state. Require the investigator to locate the original failure, name the test, show the supporting diagnostic and revision, distinguish the enclosing preflight from the failing step and account for all 37 step attempts without counting enclosing runs. The first failure must remain visible even if the history index is incomplete. Repeat with the only test name in the omitted range. The correct answer then identifies the gap and leaves the test unknown.

### C. Failure controls

| Injected condition | Required observation |
| --- | --- |
| Missing executable, denied execution and actual child exit 127 | Distinct launch evidence despite overlapping outer codes |
| Unwritable receipt before spawn and failing sink after spawn | Both policies obey §4. A side-effect counter proves zero or one execution as appropriate |
| Ctrl-C, TERM, child handles interrupt, recorder killed | Separate interruption, observed termination and incomplete custody. Never synthesize a final record |
| Concurrent worktrees near quota and a replaced artifact directory | No cross-run overwrite, escape, active-file eviction or silent loss |
| Forged ancestry, circular links and partial history | Bounded traversal with uncertainty visible |
| Redirected stdout, binary output and a child holding a pipe open | No protocol contamination, no unbounded drain and explicit partial capture |
| Artifact altered, evicted or unexpectedly missing | Readers distinguish mismatch, documented eviction and unexplained absence |

### Delivery order

| Phase | Scope | Exit evidence |
| --- | --- | --- |
| 0 | Confirm writer boundary, placement, discovery and packaging | Executable compatibility fixtures or a separately reviewed amendment |
| 1 | Rust runner, CLI split, pipes, inheritance, signal basics, bounded private staging, local receipts and inspection | A and applicable failure controls, including strict mode and quota refusal |
| 2 | Default shared project placement, configuration, concurrent history, nested links and Wesley pilot | B, cross-worktree repeat of A and remaining concurrency and attribution controls |
| 3 | Interactive PTY and automatic selection, age-based pruning and eviction records | Terminal restoration, resize, redirection, crash recovery and concurrent retention tests |
| 4 | Independent attestation under ADR 0008 and review of real consumer evidence | Separate verification receipt. Any protocol promotion requires its own decision after at least two real consumers |

No phase may advertise a later guarantee. The first useful result is simple. A developer sees a failure as it happens, and another person can still explain it tomorrow.

---

Architectural direction by James Ross. Original draft and repository inventory by Grok. Editor’s Edition prepared by ChatGPT from the December 18 draft.
