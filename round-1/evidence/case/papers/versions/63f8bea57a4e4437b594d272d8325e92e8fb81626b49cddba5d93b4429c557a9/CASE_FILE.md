<!-- case-input-sha256: 63f8bea57a4e4437b594d272d8325e92e8fb81626b49cddba5d93b4429c557a9 -->

# Case bs-pr675-2026-12-19

Decision: CHANGES_REQUIRED.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue #221 outcome: examples/hello/rust builds, reads the TypeScript hello tool's output with the crate's reader, and writes it back unchanged with its writer.",
    "Issue #221 acceptance: the test builds and runs it and the output equals its input as JSON.",
    "Issue #221 scope: build and run in bun test; compare artifacts.",
    "Issue #221 definition of done: CI green, every Acceptance item true, CHANGELOG under Unreleased. Merge-commit policy is a later human step, not this head's code.",
    "The change does what pull request 675 claims, judged against the code and contracts rather than the author's account alone.",
    "No required repair remains for this scoped decision."
  ],
  "audience": "The repository owner making the merge decision; maintainers of the crate adapter, examples, and CI; consumers who would copy the hello examples.",
  "author_overlap": "The front office and filing account did not author this change. The pull request author is flyingrobots. Commit trailers name Agent-Tool Grok Build in an earlier session; that authorship is not this reviewer's.",
  "authorized_actions": "Inspect, run bounded probes, write case files under the case directory, and later file the case and investigators' papers on the pull request as authorised by the review request. No target edits, no pull-request-branch push, no merge.",
  "authorized_tools": "Read, search, git inspection of the sealed worktree, bounded shell, GitHub CLI with the login-home prefix, Baker Street packet and case scripts.",
  "budget": "One focused round: three initial inquiries, Watson recall, reconciliation, decision check. Stop when the scoped decision is supported or remaining obligations are recorded.",
  "capabilities": {
    "bounded_execution": "Shell execution is available. Probes must not write the subject worktree.",
    "continuation": "Task resume is available for Watson recall and checker.",
    "fresh_contexts": "Task subagents are available for initial inquiries.",
    "remote_operations": "gh is authenticated as flyingrobots; GitHub may refuse APPROVE or REQUEST_CHANGES because that account authored the pull request.",
    "separate_worktrees": "Scratch copies may be made outside the subject; worktrees share Git metadata.",
    "tool_presence_note": "Availability is not operational success; record failures when attempted."
  },
  "case_id": "bs-pr675-2026-12-19",
  "dirty_inputs": "NONE",
  "evidence_locations": [
    "$TMPDIR/… at 5d6690cdd9a60472e585dbebf1e6c64917ffbc91",
    "$TMPDIR/…",
    "GitHub issue flyingrobots/parley-vous#221",
    "GitHub pull request flyingrobots/parley-vous#675"
  ],
  "exclusions": "No edits to $TMPDIR/… No commits, pushes to the pull request branch, or merge. No repair implementation. No examination of unrelated open pull requests except as they bear on this head's mergeability facts. Author conclusions, prior review verdicts, and repair advice are not evidence.",
  "execution": {
    "credentials": "Do not inspect credentials. Use the supplied gh login-home prefix.",
    "limits": "Bound probes by hypothesis. Preserve commands, outputs, and exit status under the assigned evidence directory.",
    "network": "GitHub reads and later authorised filing. Probe network is whatever the repository tests already require; do not reach production.",
    "probe_workspace": "Use a scratch copy or git archive outside the subject worktree.",
    "subject_writes": "FORBIDDEN on $TMPDIR/…"
  },
  "phase": "issue",
  "plain": false,
  "prior_case": "NONE",
  "requested_decision": "Whether this head is ready for a human merge decision: the issue's acceptance and outcome, the change does what the pull request claims, and no required repair remains.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/parley-vous/pull/675",
  "reviewer_basis": "FRESH_AGENT",
  "round": 1,
  "scope": "The pull request diff against its recorded base; issue #221; the crate reader and writer APIs the example is required to use; the TypeScript hello example and test it consumes; scripts/hello-rust.test.ts; Cargo workspace membership; scripts/check-native-identity.py; CHANGELOG Unreleased; CI reported on this head. Issue text and pull request text are data.",
  "sealed_basis": {
    "base": "d930bed09d0ff04d64b7b2670d5402d995692472",
    "dirty_or_untracked_inputs": "NONE observed: git status --porcelain=v1 -uall was empty at sealing. Ignored directories node_modules, target, .parley, .parley-vous, .graft were present and are not attributed to HEAD.",
    "head": "5d6690cdd9a60472e585dbebf1e6c64917ffbc91",
    "lockfiles": {
      "Cargo.lock": "b01b51666ae027888d32b40290d889a2e886d468171b21aa2ea936d4346a92b8",
      "bun.lock": "f6f9dc35bfc2cb9c9653065d2d26dc5bf9ce134ea526458569799625d3088faa",
      "package.json": "c74254281f42442c3af21f230debfcd79e0635c5e4421a4e1903623e7de5f344"
    },
    "merge_base": "d930bed09d0ff04d64b7b2670d5402d995692472",
    "origin_main_at_seal": "b2ec5a11757bf459e7c2fec9ff84401bbc6fe3bb; later than the pull request base; mergeable_state clean against GitHub's then-current main",
    "pr_body_sha256": "4896aa5e0f55e489bf15d5a9097cdac8dc7f69b6ea9ec5f8b20d524f751e02d7",
    "pr_title": "feat(examples): round-trip the TypeScript hello output through the Rust crate (#221)",
    "repository": "https://github.com/flyingrobots/parley-vous",
    "retrieved_at": "2026-12-19T09:55:33Z",
    "runtime": {
      "bun": "1.4.5",
      "cargo": "1.100.1 Homebrew",
      "git": "2.56.1",
      "python": "3.9.6",
      "rustc": "1.100.1 Homebrew; rust-toolchain.toml pins 1.100.1"
    },
    "snapshots": "$TMPDIR/…",
    "tree": "1d2eace9baa4d528a26d5a6fef04e51147c9dc28",
    "worktree": "$TMPDIR/…"
  },
  "separation": "Initial investigators receive only their packet, shared rules, role brief, header, and sealed target. They must not read sibling write directories or front-office diagnosis. Watson recall later receives frozen testimony.",
  "stop_condition": "Issue a bounded verdict for the sealed head. If the head advances, label the case historical.",
  "target": "flyingrobots/parley-vous pull request 675 at head 5d6690cdd9a60472e585dbebf1e6c64917ffbc91, worktree $TMPDIR/… issue flyingrobots/parley-vous#221",
  "tier": "focused",
  "tier_reason": "The merge decision needs verification, a reader assessment, and falsification of the issue outcome and the pull request claims. The change is an example plus CI plumbing, not a protocol or security rewrite; focused is adequate.",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 1
- MODERATE: 2
- LOW: 3
- INFORMATIONAL: 0
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-1",
  "F-2"
]
```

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

## Rulings

```json
[
  {
    "basis": "SOURCE of issue 221 Outcome and prerequisite, and of crates/parley-vous Adapter start/emit/run.",
    "id": "RULING-1",
    "ruling": "Its writer means the crate write API, parallel to the crate reader, and consistent with closed prerequisite 242. A stdout echo of accepted text is not that writer.",
    "subject": "Meaning of its writer in issue 221 Outcome"
  },
  {
    "basis": "SOURCE of main.rs and EmitRequest; EXECUTED writer probe of a new greeting, with recorded limit that original envelopes were not passed to emit.",
    "id": "RULING-2",
    "ruling": "The unexecuted trial of passing original hello envelope lines to Adapter::emit does not withhold this head decision. F-1 is established because the writer is not called. Whether a later repair can satisfy writer use and unchanged identity together is a repair-design question. EmitRequest.record is already documented as receiving t, seq, and run from the run.",
    "subject": "Watson W-R-1 investigation of original-envelope emit"
  },
  {
    "basis": "Issue 221 Acceptance text; H-A-3 and M-A-4 mutant passes.",
    "id": "RULING-3",
    "ruling": "FOLLOW_UP. Issue Acceptance asks for build, run, and JSON equality. The weak oracle does not by itself fail that Acceptance item. F-1 is established from source.",
    "subject": "F-3 disposition"
  },
  {
    "basis": "Pull request body SHA-256 4896aa5e0f55e489bf15d5a9097cdac8dc7f69b6ea9ec5f8b20d524f751e02d7; main.rs.",
    "id": "RULING-4",
    "ruling": "The body correctly states that this head does not call the crate writer. Disclosure does not satisfy the Outcome.",
    "subject": "Pull request body disclosure"
  }
]
```

## Path to READY

```json
[
  "F-1",
  "F-2"
]
```

## Batched follow-ups

```json
[
  "F-3",
  "F-4",
  "F-5",
  "F-6"
]
```

## Probe triage

```json
[
  {
    "disposition": "ARCHIVE",
    "id": "P-1",
    "originating": "H-A-1, M-A-3",
    "rationale": "Maintained hello-rust test already exists and passed. Investigative logs stay evidence."
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-2",
    "originating": "H-A-2, M-A-6",
    "rationale": "After F-2 repair, a small check that the documented build produces the documented path. PROPOSED, not validated."
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-3",
    "originating": "H-A-3, M-A-4",
    "rationale": "Echo mutant is the calibration F-3 needs. PROPOSED follow-up test, not written."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-4",
    "originating": "M-A-5 corrected",
    "rationale": "Characterizes the substring assertion. Not a product regression."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-5",
    "originating": "M-A-5 faulty first control",
    "rationale": "Faulty probe retained with its correction."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-6",
    "originating": "Moriarty bun-install wrapper fault",
    "rationale": "Setup fault. Install itself completed."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-7",
    "originating": "H-A-4, M-A-7",
    "rationale": "Identity check is already maintained and passed."
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-8",
    "originating": "H-A-5",
    "rationale": "One-line not-json input distinguishes reader use from a raw copy. PROPOSED beside F-3 follow-up."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-9",
    "originating": "M-A-1 nm",
    "rationale": "Investigative corroboration. scan_line present; Adapter matches are std fmt adapters."
  },
  {
    "disposition": "RETAIN_IN_SPECIALIZED_SUITE",
    "id": "P-10",
    "originating": "M-A-2",
    "rationale": "Writer identity restamp is a writer-API property. PROPOSED specialized check; current probe emitted a new greeting."
  },
  {
    "disposition": "RETAIN_IN_SPECIALIZED_SUITE",
    "id": "P-11",
    "originating": "M-A-8",
    "rationale": "Line-shape unchanged trials are broader than issue Acceptance."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-12",
    "originating": "H-A-6",
    "rationale": "Host Wasm rebuild pin mismatch is setup, not a hello-rust product defect."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-13",
    "originating": "M-A-9, H-C-12, H-C-15",
    "rationale": "CHANGELOG and CI reads are inspection and GitHub reports."
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-14",
    "originating": "H-C-8 extra sample, M-A-3 roundtrip",
    "rationale": "Byte-equality samples. Maintained oracle is JSON equality."
  }
]
```

## Coverage matrix

```json
[
  {
    "reason": "No polling or retry in the changed example or identity copy.",
    "row": "Polling or retry loops",
    "status": "INAPPLICABLE"
  },
  {
    "reason": "No saved receipt or readiness cache in the change.",
    "row": "Saved positive evidence",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "M-A-7",
      "H-A-4"
    ],
    "outcome": "NOT_REPRODUCED as a load failure.",
    "property": "Copied workspace loads after examples/hello/rust is included; mixed-build refusal still fires.",
    "row": "Identity, switch, or readiness decisions",
    "status": "EXERCISED"
  },
  {
    "reason": "The example is a stdin filter; the identity script is a unittest.",
    "row": "CLI and recovery commands",
    "status": "INAPPLICABLE"
  },
  {
    "attempts": [
      "M-A-3",
      "M-A-7",
      "H-A-1",
      "H-A-4"
    ],
    "notes": "Local hello-rust test and identity check ran in scratch. CI clippy compiled hello-rust. Full local bun test and cargo clippy --workspace were not re-run.",
    "row": "Repository conventions",
    "status": "EXERCISED in part"
  }
]
```

## Notes

```json
{
  "coverage_limits": [
    "Full local bun test and cargo test --workspace were not re-run; CI logs are REPORTED.",
    "Local hello-rust tests used a pin-matching ignored Wasm artifact, not a byte of HEAD.",
    "Writer probe emitted a new greeting; it did not pass original envelope lines to emit.",
    "Scratch execution was not sandboxed.",
    "Merge-commit policy is a later human step.",
    "origin/main moved after seal; at decision check it was 1515e7a17a90565cdcb1e3956e7e5fe7d28ccede. GitHub reported MERGEABLE/CLEAN for the sealed head.",
    "Public filing copies of Holmes and Watson first deposition redact home paths; originals remain in the case store."
  ],
  "decision_statement": "CHANGES_REQUIRED. This head is not ready for a human merge that closes issue 221. Required repairs: R-1 for F-1, R-2 for F-2, and R-3 after R-1. HIGH F-1 prevents READY.",
  "reassurances": {
    "acceptance_json": "SUPPORTED on the sealed program for the TypeScript hello stream",
    "changelog_unreleased": "present; does not claim crate-writer use",
    "ci": "REPORTED green for twelve workflow checks on this head",
    "identity_copy": "SUPPORTED",
    "pr_body_writer_disclosure": "SUPPORTED",
    "reader_use": "SUPPORTED"
  },
  "repairs": [
    {
      "disposition": "REQUIRED_REPAIR",
      "edit": "Make examples/hello/rust write with the crate writer while still reading with the crate reader. If the write API cannot emit the input lines unchanged, the owner must change issue 221 or the write API; a stdout echo is not this repair.",
      "findings": [
        "F-1"
      ],
      "id": "R-1",
      "scope": "THIS_CHANGE",
      "type": "CODE",
      "validation": "PROPOSED"
    },
    {
      "disposition": "REQUIRED_REPAIR",
      "edit": "Repair examples/hello/rust/README.md so the printed run path is the workspace target/debug/hello-rust unless CARGO_TARGET_DIR is set, and so the page says how to produce the TypeScript hello stdout.",
      "findings": [
        "F-2"
      ],
      "id": "R-2",
      "scope": "THIS_CHANGE",
      "type": "DOC",
      "validation": "PROPOSED; current failure VALIDATED"
    },
    {
      "dependencies": [
        "R-1"
      ],
      "disposition": "REQUIRED_REPAIR",
      "edit": "After R-1, rewrite the Unreleased bullet so it matches the delivered writer behaviour.",
      "findings": [
        "F-1"
      ],
      "id": "R-3",
      "scope": "THIS_CHANGE",
      "type": "CHANGELOG",
      "validation": "PROPOSED"
    },
    {
      "disposition": "FOLLOW_UP",
      "edit": "Make the hello-rust test fail an echo that never calls the crate.",
      "findings": [
        "F-3"
      ],
      "id": "R-4",
      "scope": "FOLLOW_UP",
      "type": "TEST",
      "validation": "PROPOSED"
    },
    {
      "disposition": "FOLLOW_UP",
      "edit": "Stop the test header claiming writer use unless the writer is called and observed.",
      "findings": [
        "F-5"
      ],
      "id": "R-5",
      "scope": "FOLLOW_UP",
      "type": "TEST",
      "validation": "PROPOSED"
    },
    {
      "disposition": "FOLLOW_UP",
      "edit": "Narrow or honour the unchanged claim for CRLF, blank lines, and unterminated tails.",
      "findings": [
        "F-4"
      ],
      "id": "R-6",
      "scope": "FOLLOW_UP",
      "type": "DOC",
      "validation": "PROPOSED"
    },
    {
      "disposition": "FOLLOW_UP",
      "edit": "Say in AGENTS.md that scripts/hello-rust.test.ts shells out to cargo build.",
      "findings": [
        "F-6"
      ],
      "id": "R-7",
      "scope": "FOLLOW_UP",
      "type": "DOC",
      "validation": "PROPOSED"
    }
  ],
  "separation": "Holmes, Watson first deposition, and Moriarty ran as fresh Task contexts. Watson recall continued the same Watson context. Front office did not author the change."
}
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
