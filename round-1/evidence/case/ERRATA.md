<!-- case-input-sha256: 24b547f3338babd327a6731d2387731e6d8c055c47d76698318d0e50acdbe5ca -->

# Errata

## Recorded corrections

```json
[
  {
    "affected_decisions": "NONE",
    "correction": "That run is BLOCKED setup failure, not a product result. The same script later ran from scratch copies of the head and the base.",
    "evidence": "evidence/moriarty/probes/candidate.stderr.txt from the first attempt, superseded by the later successful runs.",
    "id": "E-1",
    "original_assertion": "The first probe-warnings.ts run accused the product after failing to import parley-vous/read from the case directory.",
    "reason": "Failed import is not diagnostic RED.",
    "timestamp": "2026-12-19T11:10:00Z"
  }
]
```
