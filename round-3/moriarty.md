# Moriarty falsification

Role: Moriarty. Case `bs-2026-12-19-parley-vous-pr657-r3-9c1ff385`. Plain voice.
Head examined: `9c1ff385a451cad3fdc4f8fa4aca2f8c01b4b7c6`.
Execution: local macOS, unsandboxed, subject worktree read-only, scratch under the case directory. Network unused for probes. Prior exposure: coordinator named the fallback before this pass.

## Attempts

**M-A-1.** Hypothesis: two file-backed receipts, one missing sidecar and one resolved sidecar, keep the missing defect on all three oracles. Contract: spec §2.5 scoped to the named receipt. Control for the fallback. Outcome: NOT_REPRODUCED for a two-file-backed hide. All three built a manifest containing `receipt_unit` `missing.jsonl` and omitting the resolved sidecar. Artifacts: `probes/sidecar-fallback/summary.json`.

**M-A-2.** Hypothesis: a sidecar defect whose `(source, receipt_unit)` was not file-observed is dropped when another sidecar resolved. Contract: spec §2.5 failed-sidecar membership. Oracle: Bash keeps the defect; spec requires the defect. Outcome: CONFIRMED_FINDING for TypeScript and Python. Both built a manifest with no `r1.jsonl` defect. Bash kept it. Control `control-unobserved-defect-no-resolved` kept the defect on all three, so the hide depends on the other resolved sidecar.

**M-A-3.** Hypothesis: an unusable missing path on an unobserved receipt is skipped when another sidecar resolved. Contract: spec §2.5 unusable sidecar paths. Outcome: CONFIRMED_FINDING for TypeScript, which built a manifest. NOT_REPRODUCED for Python and Bash, which refused `sidecar_path_missing`.

**M-A-4.** Hypothesis: a limit-bound reader reports `not_framed` after a nested undecided line and a later blank line. Outcome: NOT_REPRODUCED. Bash, TypeScript `--max-depth 127`, and Python `--max-depth 127` all reported `undecided`.

**M-A-5.** Hypothesis: an empty `event` is accepted. Outcome: NOT_REPRODUCED. All three reported `structural_validity: invalid`.

**M-A-6.** Hypothesis: the maintained identity suite is red at this head. Outcome: NOT_REPRODUCED. 23 pass, 0 fail, 3136 expects. Transcript: `evidence/identity-vectors-test.err`.

## Findings

**M-F-1.** The TypeScript and Python fallback hides a sidecar defect the review required to stay visible. HIGH.

**M-F-2.** The TypeScript fallback also hides an unusable-path refusal. Same finding.

## Untested

Non-string `event`. Full repository `bun test`. Production readers. T15c.
