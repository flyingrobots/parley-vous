# Moriarty — falsification

Case `2026-12-19-pr-667-round-1`. Sequential pass after Holmes. Same agent. No sibling Repair Menu. Packet `packets/moriarty.md` and the stateful-code-review reference were read.

## Execution and isolation

Probes ran in case-owned crates under `evidence/moriarty/`, path-depending on the sealed clone's `parley-vous-core`. Memory filesystem, fixed clock, seed 11. No sandbox beyond process isolation. Network unused for the probes. Original checkout and `$TMPDIR/…` were not used.

Failed setup retained: first schema validation used Ajv draft-07 and exited 1 (`evidence/moriarty/validate-schema.exit`). That failure is not a product finding. Rerun used Ajv 2020-12.

## Attempts

### M-A-1 Four completeness statements
Hypothesis: silence writes `unknown` or `null`, or a claim is rewritten.
Oracle: ruling Table 16.
Outcome: NOT_REPRODUCED. All four `complete_*` probes `ok: true` (`evidence/moriarty/probe.stdout`).
Limits: memory host only.

### M-A-2 Schema rejects `complete: null`
Hypothesis: a dumped no-claim record fails the schema, or `null` is accepted.
Oracle: `schemas/parley-vous.receipt.outputs.schema.json` with Ajv2020 and format `parley-vous-sha256`.
Outcome: NOT_REPRODUCED. Dumped omitted and explicit-unknown records validate; `complete: null` is rejected (`evidence/moriarty/validate-schema-rerun.stdout`).
Limits: two dumped lines, not every Table 5a combination.

### M-A-3 Second bind and slot reuse
Hypothesis: a slot can be bound twice, or equal bytes collapse.
Outcome: NOT_REPRODUCED. `second_bind_refused` and `allocate_skips_bound_and_same_bytes_two_slots` ok.
Limits: caller-named `out-1` plus allocator skip is one sequence.

### M-A-4 Handled failure and end flush
Hypothesis: pending outputs are dropped on `end` or `uncaught`, or flushed with a default claim.
Outcome: NOT_REPRODUCED. `end_flushes_without_claim` and `handled_failure_flushes_without_claim` ok.

### M-A-5 `uncaught_with_context` omits the flush
Hypothesis: the public context path reports failure without recording pending outputs.
Oracle: receipt contains `receipt.outputs` after `uncaught_with_context` and before `end`.
Outcome: NOT_REPRODUCED. `before_end_count` 1, `complete` absent (`evidence/moriarty/probe-context.stdout`). SOURCE: `report_failure` calls `flush_outputs`.
Limits: one produce path.

### M-A-6 Abort after a write
Hypothesis: abort writes a completeness claim or an empty outputs record.
Oracle: abort leaves no receipt bundle; fixture OG-05 separately observes no record when the test stops without `end`.
Outcome: NOT_REPRODUCED for abort (`left=[] gone=true`). The probe oracle `left.is_empty() || gone` is weaker than the fixture; the fixture remains the maintained check.
Limits: abort is not a kernel crash.

### M-A-7 Receipt-only routing
Hypothesis: `receipt.outputs` appears on stdout or stderr.
Outcome: NOT_REPRODUCED. `outputs_receipt_only` ok.

### M-A-8 Secret path scrub
Hypothesis: a declared secret in a path is written through.
Outcome: NOT_REPRODUCED. `secret_path_scrubbed` ok.

### M-A-9 Receipt append refuse
Hypothesis: a refused receipt append is treated as a successful footprint record, or as proof of no writes.
Oracle: issue risk: no record is unknown.
Observation: `emitted.receipt=false`, `retry_none=true`, `records_in_receipt=0`. Recorded as observation_only. Not a finding: absence remains unknown.

### M-A-10 Table 5a modify/delete/unknown/withheld
Hypothesis: those effects serialize an illegal combination.
Outcome: NOT_REPRODUCED for the four combinations probed.

### M-A-11 Later record copies `claimed_complete`
Outcome: NOT_REPRODUCED.

### M-A-12 Empty emit writes an empty record
Outcome: NOT_REPRODUCED. `empty_emit_writes_no_record`.

### M-A-13 Rebind after emit
Outcome: NOT_REPRODUCED. `rebind_after_emit_refused`.

### M-A-14 Baseline writer cannot compile the new tests
Hypothesis: origin/main already emits the record.
Outcome: NOT_REPRODUCED as a product pass; baseline compile failed exit 101. Diagnostic RED for missing API.

## Findings

### M-F-1
Same mechanism as H-F-1: living page `docs/topics/parley-emit/README.md` still says no writer emits `receipt.outputs`.
Status: CONFIRMED. Basis: SOURCE.
Severity: LOW. Disposition candidate: FOLLOW_UP.
The prosecution's stronger reading, that this false sentence hides a missing emitter, does not hold: the core writer emits the record.

## Stateful coverage

Polling or retry loops: INAPPLICABLE. This change adds no poll loop.
Saved positive evidence: EXERCISED as slot binding. M-A-3 and M-A-13: a bound slot stays bound after emit; a second bind is refused.
Identity, switch, or readiness: EXERCISED for slot identity within a run. Canonical identity is `(run, slot)`, not digest.
CLI and recovery commands: INAPPLICABLE. No CLI surface in this change.
Repository conventions: EXERCISED. Cargo and Bun gates listed in Holmes H-C-10.

## Limits

No mutation campaign. No process-kill crash. Bridge does not yet export `record_output`; packages not calling the new methods is disclosed in ARCHITECTURE and is T17. Finite probes do not prove every host.

I selected the weakest hinge: silence written as `unknown`. It held.
