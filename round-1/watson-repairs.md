# Watson — recall

Case `2026-12-19-pr-667-round-1`. New-context recall is not available; the same sequential agent recalled. Frozen first deposition: `WATSON_FIRST.md`. Holmes and Moriarty testimony were read. Blindness is not claimed.

## Repair menu

### W-R-1
Finding: F-1 (H-F-1 / M-F-1).
Type: DOC.
Edit: in `docs/topics/parley-emit/README.md`, replace “No writer emits it yet … ahead of writer emission (T10b)” with a statement that the core writer now emits `parley-vous.receipt.outputs`, that packages do not call it yet, and that `complete` is the caller's claim and is omitted when there is no claim.
Audience: a reader of the parley-emit topic page.
Rationale: the current sentence is false at this head.
Effort: under an hour.
Disposition: FOLLOW_UP.
Scope: FOLLOW_UP.
Dependencies: none.
Acceptance: the page no longer says no writer emits the record, and it does not claim TypeScript or Python emission.
Validation: PROPOSED.

No REQUIRED_REPAIR is proposed. CHANGELOG, rustdoc and ARCHITECTURE already tell a maintainer what shipped.

## Probe triage

### W-P-1
Origin: M-A-1 through M-A-13, probe crate.
Contract: issue 571 writer emission and slots.
Disposition: ARCHIVE.
Rationale: maintained `write_outputs` tests already express the acceptance fixtures. The probes are investigative, including the weak abort oracle.

### W-P-2
Origin: M-A-2 schema rerun.
Disposition: ARCHIVE.
Rationale: OG-47 and `scripts/receipt-outputs.test.ts` already hold the schema contract. The dump validated two writer lines.

### W-P-3
Origin: first `bun test` without packed Wasm.
Disposition: ARCHIVE.
Rationale: failed setup.

### W-P-4
Origin: `write_outputs` at head, RED, GREEN, baseline.
Disposition: PROMOTE.
Rationale: already a maintained test. RED at `f89fe9e3` is diagnostic: 8 failed. Baseline with copied tests is compile RED, exit 101, which is setup-plus-missing-API rather than assertion RED.

Nothing to do for merge beyond ordinary review. The stale topic sentence can wait.
