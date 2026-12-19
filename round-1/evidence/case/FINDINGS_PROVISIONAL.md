<!-- case-input-sha256: a4ccd02e4f6b668fe972e33d18b76cbddf91056b77b3bb12c43101a7fe0f970b -->

# Provisional findings

## Findings

```json
[
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Does not prevent this scoped decision. The issue asked for docs only for verified behaviour changes; the pull request claims the reader is unchanged.",
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "impact": "A later reader of Table 4 looking for the pending-bytes witness → that reader → may miss the new test. No present false statement of reader behaviour.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "W-F-1",
      "H-F-2",
      "M-F-3"
    ],
    "mechanism": "Table 4 of docs/topics/parley-read/core-lines.md still maps RD-2e to rd_2e_… and a read that fails after its first chunk, and does not name a_read_that_fails_before_a_record_is_complete_gives_none_of_its_bytes.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:docs/topics/parley-read/core-lines.md#L87@2cea068f2a2b596b7f66772272c61f563463b81c",
      "papers/WATSON_FIRST.md W-F-1",
      "papers/MORIARTY.md M-F-3"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Does not prevent this scoped decision. The present mismatch is absent.",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "impact": "A later increase of CHUNK_BYTES above the fixture length → maintainer of the test → a green test could again fail only an end-of-file probe. Present head: CHUNK_BYTES is 65536 and the trace shows a 65536-byte first window.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "W-F-2",
      "H-F-1",
      "M-F-2"
    ],
    "mechanism": "The new test's size assertion hard-codes 64 * 1024 rather than CHUNK_BYTES. On this head the literal equals CHUNK_BYTES.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:crates/parley-vous-core/tests/read_quarantine.rs#L251-L254@2cea068f2a2b596b7f66772272c61f563463b81c",
      "repo:crates/parley-vous-core/src/read/lines.rs#L15@2cea068f2a2b596b7f66772272c61f563463b81c",
      "evidence/moriarty/rerun-continuation/trace/stdout.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "Does not prevent this scoped decision. Issue 461's acceptance witness holds on this head because the executed fixture injects the failure while record bytes remain and asserts refusal evidence. The issue risk is met for this head by the size assertion, skip 1, current CHUNK_BYTES, and the executed trace, which together distinguish the old end-of-file probe.",
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "impact": "A later edit that refuses the first read_at → maintainer treating a green test as proof that unread record bytes remained → the retained CI witness can pass without observing the pending-bytes condition. On this head the trace shows skip 1 refuses the second read at offset 65536 while 4634 bytes remain, and the call returns receipt.unreadable §5.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "M-F-1"
    ],
    "mechanism": "The retained test's assertions do not observe that a record byte was consumed before the refused read. Mutant pending-read-refuse-first-read, which changes skip 1 to skip 0, still passes.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "evidence/moriarty/rerun-continuation/pending-read-refuse-first-read/stdout.txt",
      "evidence/moriarty/rerun-continuation/trace/stdout.txt",
      "repo:crates/parley-vous-core/tests/read_quarantine.rs#L238-L283@2cea068f2a2b596b7f66772272c61f563463b81c"
    ],
    "status": "CONFIRMED"
  }
]
```
