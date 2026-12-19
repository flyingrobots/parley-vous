# Moriarty — under what conditions it fails

Case: `2026-12-19-pr-671-round-1`  
Execution: local cargo on cloned scratch trees and the sealed worktree, with `CARGO_TARGET_DIR` outside the subject. Isolation is a separate output directory, not a sandbox. Network was unused during cargo.  
Prior exposure: sequential pass after the sealed diff was known.

## Attempts

### M-A-1
Hypothesis: the acceptance fixture still names the first copy as standing.  
Contract: issue 449; `copies.disagree` provenance.  
Method: run the committed regression at the sealed head.  
Oracle: diagnostic names line 2 and `"kept-from-second"`, line 3 and `"later-conflict"`, record line 1.  
Outcome: NOT_REPRODUCED  
Evidence: head regression exit 0; `PROBE acceptance` printed `the copy at line 2 of /work/.parley-vous/receipts/01M81NYC9E28S33150VJB00001.jsonl stands and states "kept-from-second"`.  
Untested boundary: packaged Wasm reader.

### M-A-2
Hypothesis: the regression would pass on the unfixed fold.  
Method: same test at red commit `29252ff78ac4b860b4e393b56890823f0e7c4eb5`.  
Outcome: CONFIRMED_FINDING against the red commit, not the sealed head.  
Evidence: panic text named line 1 as standing while stating `"kept-from-second"`.  
This is historical RED, not a defect of `364e2403`.

### M-A-3
Hypothesis: the new test would still pass if standing lookup used the record line.  
Method: mutant `standing-uses-record-line`, patch sha256 `68d94ff0928316e63181cd01031a0502c34c8434abb5535d48fe044d7cd633ea`.  
Outcome: NOT_REPRODUCED as a weak oracle. The mutant failed with the same line-1 diagnostic.  
Calibration: the committed regression detects restoration of the old standing line.

### M-A-4
Hypothesis: a first copy that actually carried the field would now be mis-named.  
Method: line 1 states `"from-first"`, line 2 omits body, line 3 conflicts.  
Outcome: NOT_REPRODUCED. Diagnostic named line 1 as standing.

### M-A-5
Hypothesis: a later copy in a second file would still be attributed to the receipt's line.  
Method: receipt line 1 omits body; history file supplies then conflicts.  
Outcome: NOT_REPRODUCED. Record file remained the receipt at line 1. Diagnostic named `/work/h/01M81NYC9E28S33150VJB00001.jsonl` line 1 as standing.

### M-A-6
Hypothesis: a sidecar that supplies a field a later sidecar contradicts would still name the first record line.  
Method: receipt seq 1 omits body; sidecar events at lines 2 and 3 restore conflicting bodies.  
Outcome: NOT_REPRODUCED. Diagnostic named line 2 as standing and `"kept-from-sidecar"`. Record line remained 1.

### M-A-7
Hypothesis: the projection fold has the same `copies.disagree` defect.  
Method: three sole projections; first omits body, second supplies `"kept-from-second"`, third states `"later-conflict"`.  
Outcome: NOT_REPRODUCED as the same defect. Record retained `"kept-from-second"` at `/work/h/a.jsonl` line 2, the first projected copy. No `copies.disagree` was emitted. Five `copies.projected_disagree` defects appeared, including body, none naming a standing copy or the conflicting values. That is the §8 contract, not the §1.3 standing-copy sentence.  
`field_at` is written on this path and not read by the projected-disagree message.

### M-A-8
Hypothesis: agreeing later copies would emit `copies.disagree`.  
Outcome: NOT_REPRODUCED. No such defect; record line 1; body retained.

## Findings

No confirmed defect of the sealed head's `copies.disagree` standing provenance. M-A-7 is evidence against the same-defect accusation for the projection path.

## Limits

No Wasm rebuild. No live filesystem receipts. Probe compile first failed on an unused import and a missing `mut`; that failed setup is archived in `probes-head.stderr` from the earlier attempt and is not a product result.
