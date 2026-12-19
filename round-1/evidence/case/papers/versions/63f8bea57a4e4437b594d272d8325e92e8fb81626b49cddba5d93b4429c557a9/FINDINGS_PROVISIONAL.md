<!-- case-input-sha256: 63f8bea57a4e4437b594d272d8325e92e8fb81626b49cddba5d93b4429c557a9 -->

# Provisional findings

## Findings

```json
[
  {
    "basis": [
      "SOURCE",
      "EXECUTED",
      "INFERENCE"
    ],
    "decision_relevance": "The requested decision includes whether the issue Outcome holds. HIGH prevents READY.",
    "disclosure": "DISCLOSED in the pull request body, example README, and source comments; UNDISCLOSED as a completed Outcome.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "impact": "A merge that treats issue 221 as done leads the owner and later readers to treat the Outcome as delivered while the crate writer is unused.",
    "intentionality": "YES",
    "local_ids": [
      "H-F-1",
      "M-F-1",
      "W-F-1"
    ],
    "mechanism": "examples/hello/rust reads with parley_vous::read::scan_line and writes record.raw with writeln!. It never constructs Adapter or calls start, emit, or run. Issue 221 Outcome requires writing the TypeScript hello output back unchanged with the crate writer. Issue 221 names closed prerequisite 242 as writing and reading with the crate API; issue 242 itself is the crate adapter that gives Rust programs a write API and a read API. EmitRequest.record is documented as having no t, seq, or run, which the run gives it. A writer probe that emitted a new greeting produced a different run id from the captured hello stream.",
    "origin": "INTRODUCED",
    "severity": "HIGH",
    "sources": [
      "repo:examples/hello/rust/src/main.rs#L1-L34@5d6690cdd9a60472e585dbebf1e6c64917ffbc91",
      "issue flyingrobots/parley-vous#221 Outcome",
      "issue flyingrobots/parley-vous#242 prerequisite text",
      "repo:crates/parley-vous-core/src/bridge/generated.rs#L725-L727@5d6690cdd9a60472e585dbebf1e6c64917ffbc91",
      "evidence/moriarty/probes/writer-vs-hello.inspect.txt",
      "evidence/moriarty/probes/hello-rust.nm"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Named audience would take a wrong action on the shipped how-to.",
    "disclosure": "UNDISCLOSED on the example page.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-2",
    "impact": "A consumer or operator who follows the page takes the documented command and cannot run the example.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "H-F-2",
      "M-F-3",
      "W-F-2"
    ],
    "mechanism": "The example README tells the reader to build with the member manifest and then run examples/hello/rust/target/debug/hello-rust < hello.jsonl. hello-rust is a workspace member; cargo metadata target_directory is the workspace target. After the documented build the README path was absent and the documented run exited 127. The page does not say how to produce the TypeScript lines or hello.jsonl.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:examples/hello/rust/README.md#L7-L13@5d6690cdd9a60472e585dbebf1e6c64917ffbc91",
      "repo:Cargo.toml#L4-L6@5d6690cdd9a60472e585dbebf1e6c64917ffbc91",
      "evidence/moriarty/probes/readme-binary-paths.txt",
      "evidence/moriarty/probes/cargo-metadata.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Does not replace F-1. Acceptance as written is JSON equality.",
    "disclosure": "The test header claims writer use. The assertion list does not check it.",
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "impact": "A pass can be over-read as proof of the Outcome. The sealed program does call scan_line. F-1 is independently established from source.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "H-F-3",
      "M-F-2",
      "W-F-3"
    ],
    "mechanism": "scripts/hello-rust.test.ts asserts JSON equality, hello.greeting in TypeScript stdout, and the substring parley_vous in main.rs. An echo mutant that never called the crate still passed. Issue Acceptance asks only that the test build and run the example and that output equal input as JSON, which held on the sealed program.",
    "origin": "INTRODUCED",
    "severity": "MODERATE",
    "sources": [
      "repo:scripts/hello-rust.test.ts#L1-L3@5d6690cdd9a60472e585dbebf1e6c64917ffbc91",
      "repo:scripts/hello-rust.test.ts#L146-L149@5d6690cdd9a60472e585dbebf1e6c64917ffbc91",
      "evidence/holmes/runs/cat-oracle/test.stderr",
      "evidence/moriarty/probes/echo-mutant-test.stderr"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "Does not falsify the JSON Acceptance item.",
    "disclosure": "README and CHANGELOG say accepted lines are written unchanged without naming those line shapes.",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "impact": "A producer using CRLF, blank lines, or an unterminated tail would not get byte-identical output. Issue Acceptance is JSON equality of the TypeScript hello output.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "M-F-4"
    ],
    "mechanism": "stdin.lock().lines() strips newline and a preceding carriage return; empty lines are skipped; writeln! appends newline. CRLF, blank lines, and an unterminated last line are not written back unchanged. The captured TypeScript hello stream was byte-equal.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:examples/hello/rust/src/main.rs#L16-L27@5d6690cdd9a60472e585dbebf1e6c64917ffbc91",
      "evidence/moriarty/probes/crlf.out",
      "evidence/moriarty/probes/blank-middle.out",
      "evidence/moriarty/probes/unterminated.out",
      "evidence/moriarty/probes/roundtrip.inspect.txt"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "LOW; runtime behaviour is visible in main.rs. F-1 remains the Outcome failure.",
    "disclosure": "The pull request body contradicts the comment.",
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "impact": "A reader of only the test header can believe the crate writer is used.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "H-F-4"
    ],
    "mechanism": "The first comment of scripts/hello-rust.test.ts recites the issue Outcome, including with its writer. The program does not call that writer. The pull request body discloses the omission.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:scripts/hello-rust.test.ts#L1-L3@5d6690cdd9a60472e585dbebf1e6c64917ffbc91",
      "repo:examples/hello/rust/src/main.rs#L1-L34@5d6690cdd9a60472e585dbebf1e6c64917ffbc91"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "LOW documentation imprecision; not the Outcome failure.",
    "disclosure": "UNDISCLOSED in AGENTS.md.",
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "impact": "A maintainer reading AGENTS.md can believe root bun test never needs cargo. CI green shows cargo was available on the checks runner.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "W-C-10"
    ],
    "mechanism": "scripts/hello-rust.test.ts runs cargo build and does not skip if cargo is missing. AGENTS.md still says bun test does not run the Rust workspace. scripts/line-vectors.test.ts already invoked cargo with a skip; that earlier invocation is pre-existing. The new test makes a missing cargo a hard failure of root bun test.",
    "origin": "INTRODUCED",
    "severity": "LOW",
    "sources": [
      "repo:scripts/hello-rust.test.ts#L132-L136@5d6690cdd9a60472e585dbebf1e6c64917ffbc91",
      "repo:AGENTS.md#L30-L34@5d6690cdd9a60472e585dbebf1e6c64917ffbc91",
      "repo:scripts/line-vectors.test.ts#L64-L72@5d6690cdd9a60472e585dbebf1e6c64917ffbc91"
    ],
    "status": "CONFIRMED"
  }
]
```
