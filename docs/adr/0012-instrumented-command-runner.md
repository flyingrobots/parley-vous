# ADR 0012 · Adopt the Parley-vous command runner

**Accepted · December 18, 2026**  
Decision owner James Ross  
Accepts [RFC 0002 · Give an ordinary command a history, Editor’s Edition](../rfc/0002-instrumented-command-runner.md)  
Accepted RFC SHA-256 · `f2c8d289a64dd359a5a957e3b8ac90fa95c422afc4978bf72b1297f0e75f2503`

## Decision

Parley-vous will own a reusable Rust command runner. Expose it through `parley-vous run -- <executable> [args...]` and an embedded API. Keep the executable unmodified and the protocol core independent of process execution. Wesley is the first integration consumer. Its hook should select a command without maintaining its own recording system.

This record accepts the architecture and the six rulings below. Implementation, changes to the specification, schema promotion, release and changes to Wesley remain separate work. This decision does not close or merge [Wesley #1118](https://github.com/flyingrobots/wesley/pull/1118).

## Why this belongs here

[Wesley #1111](https://github.com/flyingrobots/wesley/pull/1111#issuecomment-7573432999) lost the evidence of a failure that 36 reruns could not reproduce. A hook-specific log would leave manual and CI invocations with the same problem. Requiring a native SDK would exclude the unmodified programs we most need to observe. A shared runner gives every consumer the same behavior and a common way to recover the evidence.

## Rulings

| Draft question | Decision | Consequence |
| --- | --- | --- |
| 1 · Binary ownership | A · Move the binary to `parley-vous-cli` and the reusable execution policy to `parley-vous-runner` | Preserve the binary name and test the installation path. SDK consumers do not inherit process or PTY dependencies |
| 2 · Receipt failure | A · Warn and continue by default. Offer `--strict-receipt` | Strict setup failure prevents launch. A later strict failure returns 125 even if effects occurred. Never retry automatically |
| 3 · Default storage | A · Use project state keyed by the canonical Git common directory, with a canonical cwd fallback outside Git | Linked worktrees share local history. Existing native placement remains available. Separate clones do not automatically share evidence |
| 4 · Secret screening | A · Apply declared-secret handling and default heuristic screening before persistence | Operator opt-out covers heuristics only. Repository settings cannot weaken protections. Original live output can still expose sensitive data |
| 5 · Playback | A · Inspect recorded streams through `inspect --stream` | No v1 replay command. Inspection cannot re-execute the subject or blindly render terminal controls |
| 6 · Interactive support | A · Ship pipes and inherited descriptors first, then PTY support | Basic signal handling and bounded cleanup are required from the first release. Automatic PTY selection needs independent platform tests |

## Contract boundary

The wrapper reports the child’s result to its caller under normal recording policy. The recorder reports its own protocol lifecycle to dedicated sinks. A child may exit 3. The recorder records that code as an observation, emits a structured error and, with healthy sinks, closes with status 2. The outer process returns 3. No protocol end may carry 3.

The outer wrapper cannot claim the ordinary JSON Lines console contract. Before shipping, demonstrate the boundary against the writer, command discovery, placement and reader contracts. Bring back any required specification change separately. Keep the 17 draft protocol schemas unchanged under this decision.

Preserve [ADR 0010](0010-observer-geometry-compatibility.md) on evidence limits, [ADR 0006](0006-causal-invocation-links.md) on attribution and [ADR 0008](0008-independent-receipt-attestation.md) on independent checks. A successful exit does not establish domain correctness. A parent token cannot prove causation. An unavailable artifact does not invalidate the historical observation that a file was retained.

## Costs and acceptance

The runner adds storage, signal handling and privacy obligations. Pipes can change child behavior. Bounded capture can omit the only useful line. Default recording can fail while the child succeeds. Readers must make each limitation visible when evidence permits.

Require the [RFC’s acceptance scenarios](../rfc/0002-instrumented-command-runner.md#9-proof-before-rollout) before claiming the associated capabilities. The decisive test is whether a new investigator can recover the first failure from a different worktree after 36 passes, and can say when the surviving evidence is insufficient.

Revisit this decision if the recorder cannot preserve protocol semantics behind the wrapper, if supported platforms cannot bound execution cleanup, or if independent consumers demonstrate a need for protocol-level fields. No test result is asserted by this ADR.
