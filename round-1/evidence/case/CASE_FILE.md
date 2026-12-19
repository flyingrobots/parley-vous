<!-- case-input-sha256: a4ccd02e4f6b668fe972e33d18b76cbddf91056b77b3bb12c43101a7fe0f970b -->

# Case pr674-pending-read-failure-r1

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue flyingrobots/parley-vous#461 acceptance: a fixture injects failure before the reader consumes all record bytes and asserts the expected quarantine or refusal evidence.",
    "Issue definition of done: the finding has a retained disposition and the acceptance witness passes.",
    "Issue risk: a check may pass without observing the reported behavior; require a witness that distinguishes the expected outcome.",
    "The pull request claims a test-only change: one record longer than 64 KiB, a refused second read while that record is still incomplete, and receipt.unreadable with no records returned; the reader is unchanged.",
    "The requested merge-readiness decision additionally requires that no required repair remains on this head."
  ],
  "audience": [
    "human merge reviewer",
    "submitter flyingrobots",
    "maintainers of the core reader tests"
  ],
  "authorized_actions": [
    "inspect the sealed worktree and GitHub issue/PR metadata",
    "run bounded probes in case-owned scratch space",
    "write case files under $TMPDIR/…",
    "post the case and a formal review to pull request 674 with scripts/file_report.py, including the evidence branch baker-street/pr-674"
  ],
  "authorized_tools": [
    "git read of the worktree",
    "gh with login home",
    "python3.13",
    "cargo/rustc 1.100.1",
    "baker-street scripts"
  ],
  "budget": {
    "execution": "Local cargo test of the named suite, fixture-size measurement, a read_at trace of the witness, and named mutants in fair copies. No production systems.",
    "stop": "Stop when the merge-readiness decision is supported by inspection and bounded probes, or when a decision-critical check cannot be made."
  },
  "capabilities": {
    "bakerstreetrc_reader": "AVAILABLE via python3.13; subject has no .bakerstreetrc",
    "bounded_execution": "AVAILABLE: local cargo and python",
    "continuation_of_same_agent": "AVAILABLE",
    "fresh_contexts": "NOT_AVAILABLE: this reviewer is a single subagent forbidden to spawn further subagents; sequential labeled passes are used",
    "remote_operations": "AVAILABLE: gh authenticated; push of evidence branch to be attempted at filing",
    "separate_worktrees": "AVAILABLE: case directory is outside the subject; mutant runner can make fair copies"
  },
  "case_id": "pr674-pending-read-failure-r1",
  "evidence_locations": [
    "$TMPDIR/…",
    "$TMPDIR/… at 2cea068f2a2b596b7f66772272c61f563463b81c",
    "https://github.com/flyingrobots/parley-vous/issues/461",
    "https://github.com/flyingrobots/parley-vous/pull/674"
  ],
  "execution": {
    "credentials": "gh uses the login GitHub config; credentials are not inspected.",
    "forbidden": [
      "edit $TMPDIR/…",
      "commit or push the pull request branch",
      "merge"
    ],
    "isolation": "Probes run from a git-archive or CARGO_TARGET_DIR outside the subject worktree. Scratch is not a sandbox.",
    "network": "GitHub API and git fetch of the evidence branch as required by file_report.py; cargo uses the local registry cache. No other network intended.",
    "write_locations": [
      "$TMPDIR/…"
    ]
  },
  "phase": "checked",
  "plain": false,
  "prior_case": "NONE",
  "requested_decision": "Whether head 2cea068f2a2b596b7f66772272c61f563463b81c is ready for a human merge decision: the acceptance witness holds, the change does what the pull request claims, and no required repair remains.",
  "review_series": "github:flyingrobots/parley-vous/pull/674",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 1,
  "scope": {
    "exclude": [
      "other review findings named out of scope by the issue",
      "original review-thread state on pull request 258",
      "unrelated open pull requests",
      "package release and schema publication",
      "TypeScript and Python reader implementations except as contrast in existing docs"
    ],
    "include": [
      "pull request 674 diff against its merge base",
      "issue 461 acceptance and definition of done",
      "the new test and the existing short-file unreadable test it distinguishes itself from",
      "read_receipt_file, read_lines_chunked, CHUNK_BYTES, MemoryFilesystem inject/read_at",
      "reader contract that a partway read failure returns none of the file's lines",
      "claimed local test command and CI cargo job as reported checks"
    ]
  },
  "sealed_basis": {
    "base": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "dirty_or_untracked": "NONE: git status --porcelain was empty at seal and at continuation recheck",
    "head": "2cea068f2a2b596b7f66772272c61f563463b81c",
    "merge_base": "0507d440ae680ef42aba9169544f0288f15a2a97",
    "pr_body_sha256": "1c668054fd4b65b3e945f8eb2052776438374b6b19f775f68d905ae58eae9b45",
    "pr_title": "test(reader): refuse a receipt read that fails while a record is still pending (#461)",
    "requested_commit": "2cea068f2a2b596b7f66772272c61f563463b81c",
    "review_basis": "FULL",
    "worktree_head": "2cea068f2a2b596b7f66772272c61f563463b81c"
  },
  "separation": {
    "actual": "One sequential reviewer performs front office, Watson first, Holmes, Moriarty, Watson recall, and checker self-check. Sibling blindness is not obtained. Prior PR comments were visible as pull-request data before inquiry; they are not used as review verdicts.",
    "author_overlap": "NONE: this reviewer did not author the change."
  },
  "target": {
    "issue": 461,
    "kind": "github_pull_request",
    "pull_request": 674,
    "repository": "flyingrobots/parley-vous",
    "url": "https://github.com/flyingrobots/parley-vous/pull/674",
    "worktree": "$TMPDIR/…"
  },
  "tier": "focused",
  "timestamp": "2026-12-19T09:50:00Z",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 0
- LOW: 3
- INFORMATIONAL: 0
- UNKNOWN: 0

## Why READY is withheld

```json
[]
```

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

## Rulings

```json
[
  {
    "assessment": "SUPPORTED",
    "basis": [
      "SOURCE"
    ],
    "evidence": "evidence/sealed/pr.diff sha256 8bc9a403e3744ff46758b1dca165095f5cce8dafb47a2013810bdcced2f063b1",
    "id": "C-1",
    "proposition": "The pull request changes only crates/parley-vous-core/tests/read_quarantine.rs."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "evidence": "evidence/moriarty/rerun-continuation/trace/stdout.txt sha256 8f3b3263b6f7ef23e4c9d3d1422c86047842b29d37fd1cf0d27587f75c8d665b; suite 46 passed",
    "id": "C-2",
    "proposition": "On this head the new fixture injects a refused second read while the only record is still incomplete, and read_receipt_file returns receipt.unreadable §5 with no FileRead."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "EXECUTED"
    ],
    "evidence": "same trace: old_file_len=322; second read at offset 322 err=Other",
    "id": "C-3",
    "proposition": "The old short-file test still fails its second read only after all 322 bytes have been returned."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "evidence": "C-2; the test requires unwrap_err, ReceiptUnreadable, run/file/§5, and FsErrorKind::Other",
    "id": "C-4",
    "proposition": "Issue 461 acceptance holds on this head: a fixture injects failure before the reader consumes all record bytes and asserts refusal evidence."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "EXECUTED"
    ],
    "evidence": "evidence/moriarty/rerun-continuation/suite/stdout.txt sha256 eba16bf2ce484125ab47e4b270f4871195649046854000b507d7218838e7d784",
    "id": "C-5",
    "proposition": "The pull request's claim that the named suite passed 46 tests on this head is true of the local re-run."
  },
  {
    "assessment": "SUPPORTED",
    "basis": [
      "REPORTED"
    ],
    "evidence": "gh pr view 674 statusCheckRollup, cargo COMPLETED SUCCESS",
    "id": "C-6",
    "proposition": "GitHub cargo check SUCCESS on this head."
  }
]
```

## Path to READY

```json
[]
```

## Batched follow-ups

```json
[
  "F-1",
  "F-2",
  "F-3"
]
```

## Probe triage

```json
[
  {
    "destination": "ARCHIVE",
    "id": "P-1",
    "originating": "M-A-1",
    "rationale": "The maintained suite already exists; the case run is investigative evidence."
  },
  {
    "destination": "ARCHIVE",
    "id": "P-2",
    "originating": "M-A-2",
    "rationale": "The trace is the case observation that unread record bytes remained. Promotion belongs with optional F-3 repair, not with this decision."
  },
  {
    "destination": "ARCHIVE",
    "id": "P-3",
    "originating": "M-A-3",
    "rationale": "Mutation calibration; KILLED by the size assertion."
  },
  {
    "destination": "ARCHIVE",
    "id": "P-4",
    "originating": "M-A-4",
    "rationale": "Mutation calibration; KILLED because the mutated reader returned Ok."
  },
  {
    "destination": "ARCHIVE",
    "id": "P-5",
    "originating": "M-A-5 first trial",
    "rationale": "Faulty probe; shared target directory. See E-1."
  },
  {
    "destination": "ARCHIVE",
    "id": "P-6",
    "originating": "M-A-5 clean re-runs",
    "rationale": "Oracle-limit evidence for F-3; not a product regression."
  },
  {
    "destination": "ARCHIVE",
    "id": "P-7",
    "originating": "M-A-6",
    "rationale": "Shows the unpatched reader still refuses a first-read failure."
  },
  {
    "destination": "ARCHIVE",
    "id": "P-8",
    "originating": "run_mutant.py",
    "rationale": "BLOCKED on archive symlinks; not product evidence."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "The change is a receipt-file test; no polling loop was added or altered.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "M-A-1",
      "M-A-2"
    ],
    "outcome": "NOT_REPRODUCED for a silent success on this head",
    "property": "An unfaulted read returns one record; a later refused read of the same fixture returns receipt.unreadable and no FileRead.",
    "row": "Saved positive evidence",
    "status": "EXERCISED",
    "untested": "Directory-level loading after a partway file failure"
  },
  {
    "reason": "No identity or readiness predicate is changed.",
    "row": "Identity, switch, or readiness decisions",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No CLI or recovery command is changed.",
    "row": "CLI and recovery commands",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "M-A-1"
    ],
    "outcome": "46 passed EXECUTED; GitHub cargo SUCCESS REPORTED",
    "property": "Named cargo suite on this head",
    "row": "Repository conventions",
    "status": "EXERCISED",
    "untested": "bun test of the whole repository was not re-run in this case"
  }
]
```

## Notes

```json
"Issued after sequential self-check of draft edition e89976cce3e0b93638903505a389703c26dc5c203636037dc739d2a663449bf8. Check recommendation: issue as drafted. Verdict READY: on head 2cea068f2a2b596b7f66772272c61f563463b81c the acceptance witness holds, the change is the claimed test-only addition, and no required repair remains. Follow-ups F-1, F-2 and F-3 remain open and do not withhold READY. Path to READY is empty because the decision is READY. Coverage limits: sequential self-check; no fresh investigator contexts; official mutant runner BLOCKED; TypeScript and Python readers unexamined; CI SUCCESS is REPORTED; whole-repository bun test was not re-run. Testimony: papers/WATSON_FIRST.md, papers/HOLMES.md, papers/MORIARTY.md, papers/WATSON_REPAIRS.md, papers/DECISION_CHECK.md. Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
