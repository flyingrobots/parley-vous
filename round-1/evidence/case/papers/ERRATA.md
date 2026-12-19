<!-- case-input-sha256: 63f8bea57a4e4437b594d272d8325e92e8fb81626b49cddba5d93b4429c557a9 -->

# Errata

## Recorded corrections

```json
[
  {
    "affected_decisions": "none. F-1 still holds from the issue 221 Outcome and main.rs.",
    "correction": "Closed issue 242 states that crate parley-vous gives Rust programs a write API and a read API. Issue 221’s prerequisite line names 242 as writing and reading with the crate’s API. RULING-1’s “consistent with closed prerequisite 242” is the accurate form.",
    "evidence": "live issue 242 body; live issue 221 prerequisite line; RULING-1",
    "id": "E-1",
    "original_assertion": "F-1 mechanism, “Closed prerequisite 242 states the example writes and reads with the crate API.”",
    "reason": "Issue 242 Outcome is the crate adapter, not examples/hello/rust.",
    "timestamp": "2026-12-19T10:16:30Z"
  },
  {
    "affected_decisions": "none for this head’s Outcome and how-to findings.",
    "correction": "At decision check, live origin/main was 1515e7a17a90565cdcb1e3956e7e5fe7d28ccede. Pull request 675 head remains the sealed head. GitHub still reports MERGEABLE and CLEAN.",
    "evidence": "checker live origin/main observation; live gh pr view 675",
    "id": "E-2",
    "original_assertion": "Case coverage limit described origin/main at seal as b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb.",
    "reason": "Mergeability facts can change after seal.",
    "timestamp": "2026-12-19T10:16:30Z"
  }
]
```
