# Watson recall — Repair Menu and Probe Triage

Case `bs-pr675-2026-12-19`, recall phase. This paper does not issue the Agency decision. The frozen first deposition `$TMPDIR/…` is unchanged (SHA-256 `c9c5f2cdc2d0bcc12ae3b8ef93e29655faac07d0f524f84a4566d72706a28680`).

## Basis

| Field | Value |
| --- | --- |
| Role | Watson, recall. Same context as the first deposition |
| Timestamp | 2026-12-19T10:12:00Z |
| Target | pull request 675 at `5d6690cdd9a60472e585dbebf1e6c64917ffbc91`; worktree `$TMPDIR/…` |
| HEAD re-verified | `5d6690cdd9a60472e585dbebf1e6c64917ffbc91`; `git status --porcelain=v1 -uall` empty |
| Read | recall packet; frozen first deposition; `holmes/HOLMES.md`; `moriarty/MORIARTY.md`; `FINDINGS_PROVISIONAL_FRONT.md`; named evidence under `$TMPDIR/…`; reopened citations in the sealed tree |
| Not done | no edits to `$TMPDIR/…`; no new probes; no Agency decision |
| Prior exposure | I wrote the first deposition. I then read Holmes, Moriarty, and the provisional adjudication. Those papers are testimony and reconciliation, not independent of this case |

_Table 1. Recall basis. HEAD was rechecked before writing._

Provisional mapping used below: F-1 writer unused; F-2 README how-to; F-3 weak test oracle; F-4 byte identity; F-5 test header; F-6 `AGENTS.md` cargo sentence. I treat those IDs as the front office’s provisional labels, not as an issued decision.

## Audience check

Nothing-to-do is not available. The owner still faces an unmet issue Outcome. Consumers and operators still face a README run path that Holmes and Moriarty executed to exit 127. Maintainers still have a test that passed an echo mutant. The captured TypeScript hello stream did round-trip as JSON and, in the executed samples, as bytes; that Acceptance fact does not retire the Outcome or the how-to.

| Audience | Still needs a change? | Why |
| --- | --- | --- |
| Repository owner | Yes | Issue 221 Outcome requires writing back with the crate writer. `main.rs` does not call `Adapter`. HIGH F-1 remains |
| Maintainer of crate, examples, CI | Yes | README path, test header, and `AGENTS.md` mislead. The identity-check copy itself held |
| Operator | Yes | Documented binary path is missing after the documented build |
| Consumer copying hello examples | Yes | The Rust page cannot be followed as written, and it does not demonstrate crate writer use |

_Table 2. Affected audiences after recall. Each still has a wrong-action or unmet-contract path._

## Investigation separated from defect repair

F-1 is CONFIRMED: the example does not call the crate writer. What is not yet executed is whether any crate write path can emit the original hello envelope lines with the input `run`, `t`, and `seq`. Moriarty’s writer probe started a new run and emitted a new greeting; it did not pass the original envelope lines to `emit`. `EmitRequest.record` is documented as having no `t`, `seq`, or `run`, which the run gives it (`repo:crates/parley-vous-core/src/bridge/generated.rs#L725-L727@5d6690cdd9a60472e585dbebf1e6c64917ffbc91`). `deny_unknown_fields` is on `EmitRequest`, not on the inner `record` map. That remaining trial is investigation. It is not a substitute for calling the writer.

A stdout echo is not the Outcome. Disclosure in the pull request body and example README does not supply the missing writer path. An agent under this repository’s rules does not accept an exception to an unmet Outcome.

## Repair Menu

Ordered by impact and decision necessity, then yield per effort. All proposals are PROPOSED. None has been implemented or validated on a repaired head.

### W-R-1 — Determine whether the crate writer can emit the original hello lines unchanged

- Finding IDs: F-1
- Type: investigation, not a product edit. Recorded here because the later CODE repair depends on it
- Concrete edit: none. In a scratch copy, feed the captured TypeScript hello stdout lines to `Adapter::emit` / `Adapter::run`. Record whether `emit` refuses envelope fields, overwrites `run`/`t`/`seq`, or can write the input lines unchanged. Compare JSON and bytes with the input
- Audience: repository owner; maintainer of the crate adapter
- Rationale: Outcome requires both the crate writer and unchanged lines. Those two clauses may conflict on the current write API. M-A-2 showed a new writer run changes identity; it did not try original envelopes
- Effort: under an hour, assuming a scratch crate and the already captured hello stream
- Disposition: INVESTIGATE
- Scope: THIS_CHANGE
- Dependencies: none
- Acceptance check: a recorded emit trial on the original hello lines, with identity and JSON comparison
- Validation: PROPOSED. Basis: SOURCE of `EmitRequest` plus EXECUTED M-A-2, which is a different method. Limits: until this trial runs, unsatisfiability of the conjunction is INFERENCE, not a completed execution on original envelopes

### W-R-2 — Make `examples/hello/rust` write the TypeScript hello output with the crate writer

- Finding IDs: F-1
- Type: CODE
- Concrete edit: replace the `writeln!(stdout, "{}", record.raw)` path in `examples/hello/rust/src/main.rs` with crate writer calls (`Adapter` start/emit/end or `Adapter::run`) that write the TypeScript hello output. Keep the crate reader on the input. Update the source comments and `examples/hello/rust/README.md` so they no longer say the writer is unused. Do not treat a stdout echo as this repair
- Audience: repository owner; consumers of the hello examples
- Rationale: Issue 221 Outcome: “writes it back unchanged with its writer.” Prerequisite 242 names the crate write API as define a tool, run a handler, emit. The sealed program imports only `scan_line` and writes `record.raw`. H-C-6, M-A-1, W-C-2
- Effort: hours if a writer path can meet Acceptance; unbounded for this pull request if W-R-1 shows the conjunction cannot hold without an issue or API change
- Disposition: REQUIRED_REPAIR
- Scope: THIS_CHANGE
- Dependencies: W-R-1. If W-R-1 shows the writer cannot preserve the input lines, this CODE edit alone cannot satisfy both Outcome clauses and Acceptance JSON equality. The owner must then change issue 221 or the write API. Do not merge as closing 221 on the current echo
- Acceptance check: `main.rs` constructs and calls the crate writer; a run on TypeScript hello stdout uses that writer; Acceptance JSON equality still holds if the Outcome conjunction is satisfiable
- Validation: PROPOSED. New factual claim to check on any patch: that writer output equals the input as JSON. M-A-2 already showed a new greeting from a new run is not JSON-equal to the captured hello stream
- Adverse consequence: violates this case’s recorded Outcome acceptance criterion. Reader of a merge that closes 221 would treat the Outcome as delivered

### W-R-3 — Repair the example README how-to so a consumer can produce input and run the binary Cargo actually builds

- Finding IDs: F-2
- Type: DOC
- Concrete edit: in `examples/hello/rust/README.md`, keep the repository-root `cargo build --manifest-path examples/hello/rust/Cargo.toml --locked`. Change the run line from `examples/hello/rust/target/debug/hello-rust` to `target/debug/hello-rust`, unless `CARGO_TARGET_DIR` is set. Replace the unexplained `hello.jsonl` with the TypeScript hello stdout the page already assumes. Point at `examples/hello/typescript/README.md` for packing, staging Wasm, and writing that stdout. Do not claim the documented path works until those commands are run
- Audience: consumer copying the hello examples; operator running the example
- Wrong action: the consumer follows the printed run line and gets exit 127; or looks for `hello.jsonl`, which the Rust page never produces. Holmes H-A-2 and Moriarty M-A-6 executed the documented path to “No such file or directory”. `cargo metadata` `target_directory` is the workspace `target`
- Violated contract: named audience taking a wrong action on the example how-to. F-2
- Rationale: workspace membership puts the debug binary at `target/debug/hello-rust`. The maintained test uses `CARGO_TARGET_DIR` and does not follow the README path
- Effort: under an hour for the page; plus running the printed commands
- Disposition: REQUIRED_REPAIR
- Scope: THIS_CHANGE
- Dependencies: if W-R-2 changes program behaviour, the README’s description of what the program writes must match that head
- Acceptance check: from a clean repository-root build with default target directory, the path printed on the page exists and runs on TypeScript hello stdout produced by the linked TypeScript page
- Validation: PROPOSED. The current failure is VALIDATED by Holmes and Moriarty execution on this head. The replacement wording is not yet written or run

### W-R-4 — Align CHANGELOG and the pull request body with whatever F-1 repair lands

- Finding IDs: F-1, F-4
- Type: CHANGELOG, and PR_BODY if the head changes
- Concrete edit: after W-R-2, rewrite the Unreleased bullet so it states the delivered writer behaviour, not the current reader-echo. If W-R-1 shows the Outcome conjunction cannot hold and the owner changes the issue, the bullet and pull request body must state the new contract. Separately, if F-4 stands, stop saying every accepted line is written back unchanged, or make that claim true
- Audience: owner; later readers of Unreleased
- Wrong action, if the current echo is left and the pull request is taken as closing 221: treating CHANGELOG’s round-trip as the Outcome. The current bullet does not claim crate-writer use. The required CHANGELOG change is therefore mainly after the CODE repair, plus the “unchanged” overclaim in F-4
- Rationale: Definition of Done asks for CHANGELOG under Unreleased, which is present. Accuracy after a behaviour change is still required
- Effort: minutes after the CODE repair
- Disposition: REQUIRED_REPAIR as a dependent of W-R-2; the F-4 wording slice is FOLLOW_UP if F-1 is repaired another way
- Scope: THIS_CHANGE for the post-repair accuracy; FOLLOW_UP for F-4 wording if the hello-stream Acceptance remains the merge bar
- Dependencies: W-R-1, W-R-2
- Acceptance check: Unreleased text matches `main.rs` on the repaired head
- Validation: PROPOSED. Current bullet matches the echo program and does not claim the writer

### W-R-5 — Make the hello-rust test fail a stdin echo that never calls the crate

- Finding IDs: F-3
- Type: TEST
- Concrete edit: in `scripts/hello-rust.test.ts`, keep the Acceptance JSON check. Add an oracle that fails when the program never calls the crate reader. After W-R-2, also fail when the crate writer is unused. Do not treat `toContain("parley_vous")` as that oracle
- Audience: maintainer; owner who might over-read a pass as Outcome proof
- Rationale: Holmes cat-oracle and Moriarty echo mutant both passed, 1 test, 10 expects. Issue Acceptance asks only for build, run, and JSON equality, which held on the sealed program. The Outcome is established or refuted from source, not from this test
- Effort: a few hours, including mutant calibration
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP for this scoped decision. Issue Acceptance does not require the oracle to observe writer calls. F-1 is independently CONFIRMED from source
- Dependencies: W-R-2 if the oracle is to require the writer; otherwise a reader-use check can land without waiting
- Acceptance check: the echo mutant that still echoes hello JSON fails; the sealed or repaired program still passes Acceptance
- Validation: PROPOSED. The current oracle’s failure to kill the mutant is VALIDATED by H-A-3 and M-A-4. A replacement test is not written or calibrated

### W-R-6 — Stop the test header claiming crate writer use

- Finding IDs: F-5
- Type: TEST
- Concrete edit: rewrite the first comment of `scripts/hello-rust.test.ts` so it states what the test checks: build, run, JSON equality. Do not recite “with its writer” unless W-R-2 has landed and the test observes that writer
- Audience: maintainer reading the test file
- Wrong action: taking the comment as the program’s behaviour and believing the crate writer is used
- Rationale: the header recites the issue Outcome. `main.rs` does not call the writer. The pull request body discloses the omission; the comment does not
- Effort: minutes
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP. LOW. Runtime behaviour is visible in `main.rs`. F-1 remains the Outcome failure
- Dependencies: W-R-2 if the header is later to claim writer use
- Acceptance check: the header does not claim writer use on a head whose `main.rs` does not call the writer
- Validation: PROPOSED

### W-R-7 — Narrow or honour the “unchanged” claim for CRLF, blank lines, and unterminated tails

- Finding IDs: F-4
- Type: DOC and CHANGELOG, or CODE if byte identity is required
- Concrete edit: either preserve CR, blank lines, and an unterminated last line, or change README and CHANGELOG so “unchanged” means the accepted LF-terminated records of the TypeScript hello stream. Issue Acceptance is JSON equality of that tool’s output, which held
- Audience: consumer comparing bytes; reader of README and CHANGELOG
- Rationale: M-A-8. `stdin.lock().lines()` strips `\n` and a preceding `\r`; empty lines are skipped; `writeln!` appends `\n`. The captured hello stream was byte-equal in H-C-8 and M-A-3
- Effort: minutes for wording; more if byte preservation is required
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: W-R-2 may change line handling
- Acceptance check: the published “unchanged” sentence matches observed output on the line shapes the sentence covers
- Validation: PROPOSED. M-A-8 is EXECUTED on this head. Replacement wording is not written

### W-R-8 — Say that root `bun test` now invokes `cargo` for the hello-rust test

- Finding IDs: F-6
- Type: DOC
- Concrete edit: in `AGENTS.md`, keep the statement that `bun test` does not run the Rust workspace suite, and add that `scripts/hello-rust.test.ts` shells out to `cargo build` and fails if `cargo` is missing
- Audience: maintainer running local `bun test`
- Rationale: W-C-10. CI green shows cargo was available on the checks runner. Local maintainers of this workspace ordinarily have cargo. The sentence is imprecise, not a merge-blocking contract break for this example task
- Effort: minutes
- Disposition: FOLLOW_UP
- Scope: FOLLOW_UP
- Dependencies: none
- Acceptance check: `AGENTS.md` no longer leaves a maintainer believing root `bun test` never needs cargo
- Validation: PROPOSED

## Required versus follow-up

Path items that this recall treats as necessary before a responsible READY, without issuing that decision:

| ID | Finding | Disposition | Why necessary |
| --- | --- | --- | --- |
| W-R-1 | F-1 | INVESTIGATE | Writer-plus-unchanged may be unsatisfiable; CODE repair depends on the trial |
| W-R-2 | F-1 | REQUIRED_REPAIR | Outcome unmet; HIGH |
| W-R-3 | F-2 | REQUIRED_REPAIR | Consumer how-to fails; named audience wrong action |
| W-R-4 | F-1, F-4 | REQUIRED_REPAIR after W-R-2 | Unreleased text must match a changed program |

FOLLOW_UP: W-R-5 (F-3), W-R-6 (F-5), W-R-7 (F-4), W-R-8 (F-6).

No required DOC repair is proposed for the current pull request body: it already states that the writer is not called. That disclosure is not a repair of F-1.

## Probe Triage

Every material probe from Holmes and Moriarty is assigned a destination. A proposed maintained-test destination is not a maintained or validated test. For each maintained-test destination I checked PROMOTE, MINIMIZE_THEN_PROMOTE, RETAIN_IN_SPECIALIZED_SUITE, and ARCHIVE.

### W-P-1 — Holmes H-A-1 / Moriarty M-A-3: maintained hello-rust test pass

- Originating attempt: H-A-1, M-A-3
- Intended contract: issue Acceptance JSON equality
- Disposition: ARCHIVE
- Rationale: the maintained test already exists and passed. The investigative runs confirm that test; they are not a new suite. ARCHIVE the logs. Do not PROMOTE a second copy
- Proposed suite/budget: none
- Linked repairs: none required for Acceptance
- Validation: the existing test is already maintained. Oracle follows Acceptance as written, not the Outcome. Remaining: F-3
- Other destinations: PROMOTE inapplicable as a new test; MINIMIZE unnecessary; specialized suite unnecessary

### W-P-2 — Holmes H-A-2 / Moriarty M-A-6: README binary path

- Originating attempt: H-A-2, M-A-6
- Intended contract: example README how-to
- Disposition: MINIMIZE_THEN_PROMOTE
- Rationale: after W-R-3, a small check that the documented build produces the documented path would catch a recurrence. `check-examples` walks JSON fences, not this `sh` block. Maintenance cost is one path assertion beside the existing cargo build
- Proposed suite/budget: one assertion in `scripts/hello-rust.test.ts` or a README command check; not validated
- Linked repairs: W-R-3
- Validation: PROPOSED. Current failure is EXECUTED. The extracted check is not written
- Other destinations: PROMOTE rejected because no maintained test currently asserts the README path. RETAIN_IN_SPECIALIZED_SUITE rejected: this is the ordinary how-to. ARCHIVE rejected for the product failure; keep the logs as evidence

### W-P-3 — Holmes H-A-3 / Moriarty M-A-4: echo mutant that never calls the crate

- Originating attempt: H-A-3, M-A-4
- Intended contract: test observes reader or writer use
- Disposition: MINIMIZE_THEN_PROMOTE
- Rationale: the mutant is the calibration F-3 needs. After W-R-5, the maintained test should fail this mutant. The current test does not
- Proposed suite/budget: keep a minimized echo `main.rs` as a negative fixture for `hello-rust.test.ts`
- Linked repairs: W-R-5
- Validation: PROPOSED. Mutation calibration of the current oracle is EXECUTED and PASSED, which is the defect. The stronger test is not written
- Other destinations: PROMOTE rejected: no maintained test currently fails this mutant. Specialized suite unnecessary. ARCHIVE would hide a calibration the follow-up test needs

### W-P-4 — Moriarty M-A-5 corrected no-substring control

- Originating attempt: M-A-5 corrected run
- Intended contract: last assertion is a source substring check
- Disposition: ARCHIVE
- Rationale: characterizes the current oracle. Not a product regression. Do not promote a test whose only job is `toContain("parley_vous")`
- Linked repairs: W-R-5, W-R-6
- Other destinations: not a maintained contract test

### W-P-5 — Moriarty faulty no-substring control

- Originating attempt: first `echo-without-substring.rs` that still contained `parley_vous`
- Disposition: ARCHIVE
- Rationale: faulty probe. Exit 0 does not show the substring check is absent. Correction retained in `echo-no-substring-faulty-probe.txt`
- Other destinations: cannot PROMOTE a faulty probe

### W-P-6 — Moriarty bun-install wrapper fault

- Originating attempt: first scratch `bun install` wrapper using zsh `status`
- Disposition: ARCHIVE
- Rationale: setup fault. Install itself completed. Not a product finding

### W-P-7 — Holmes H-A-4 / Moriarty M-A-7: identity check

- Originating attempt: H-A-4, M-A-7
- Intended contract: copied workspace loads; mixed-build refusal still fires
- Disposition: ARCHIVE
- Rationale: `scripts/check-native-identity.py` is already maintained and passed locally and in the cargo job log. Confirmatory runs stay evidence
- Other destinations: already maintained; no new test

### W-P-8 — Holmes H-A-5: non-JSON line refused

- Originating attempt: H-A-5
- Intended contract: reader use on the sealed binary
- Disposition: MINIMIZE_THEN_PROMOTE
- Rationale: a one-line `not-json` input distinguishes the sealed reader path from a raw copy. Useful beside W-R-5. Not required for Acceptance JSON of a valid hello stream
- Proposed suite/budget: one negative case in the hello-rust test
- Linked repairs: W-R-5
- Validation: PROPOSED. One defect class executed
- Other destinations: PROMOTE rejected: not currently maintained. Specialized suite unnecessary

### W-P-9 — Moriarty M-A-1: `nm` of hello-rust

- Originating attempt: M-A-1
- Intended contract: crate writer not linked as the write path
- Disposition: ARCHIVE
- Rationale: investigative corroboration of source. `scan_line` is present. `Adapter` matches in `nm` are `std::fmt` / iterator adapters, not `parley_vous::Adapter`. Not a maintained test
- Linked repairs: W-R-2

### W-P-10 — Moriarty M-A-2: writer probe restamps identity

- Originating attempt: M-A-2
- Intended contract: crate writer emits unchanged hello lines
- Disposition: RETAIN_IN_SPECIALIZED_SUITE
- Rationale: identity restamp is a writer-API property. After W-R-1/W-R-2, a minimized comparison of input `run`/`t`/`seq` belongs with writer checks, not only the hello JSON test. Until then it is investigation evidence for W-R-1
- Proposed suite/budget: specialized writer identity check; PROPOSED
- Linked repairs: W-R-1, W-R-2
- Validation: PROPOSED. Current probe emitted a new greeting, not original envelopes
- Other destinations: PROMOTE rejected: hello-rust test does not express writer identity. MINIMIZE later if W-R-2 lands. ARCHIVE would drop a still-open API question

### W-P-11 — Moriarty M-A-8: CRLF, blanks, unterminated tail, spaced JSON, defects

- Originating attempt: M-A-8
- Intended contract: README/CHANGELOG “unchanged”
- Disposition: RETAIN_IN_SPECIALIZED_SUITE
- Rationale: line-shape compatibility is broader than issue Acceptance. Keep as a specialized round-trip corpus if F-4 is pursued. Not required to graduate into the hello-rust Acceptance test
- Linked repairs: W-R-7
- Other destinations: PROMOTE rejected for the Acceptance suite. MINIMIZE only if a single representative shape is chosen later. ARCHIVE would lose the executed shapes

### W-P-12 — Holmes H-A-6: local Wasm rebuild pin mismatch

- Originating attempt: H-A-6
- Disposition: ARCHIVE
- Rationale: host setup. TypeScript hello README already says a local rebuild is not the pinned module. Not a hello-rust product defect

### W-P-13 — Moriarty M-A-9 / Holmes H-C-12, H-C-15: CHANGELOG and CI

- Originating attempt: M-A-9; Holmes CI and CHANGELOG reads
- Disposition: ARCHIVE
- Rationale: inspection and GitHub reports, not a new test. CHANGELOG entry is present. CI green is REPORTED

### W-P-14 — Holmes extra greet byte comparison

- Originating attempt: H-C-8 extra sample; M-A-3 `roundtrip.inspect.txt`
- Intended contract: hello stream byte equality
- Disposition: ARCHIVE
- Rationale: one or two samples. The maintained oracle is JSON equality. Byte equality on those samples is evidence, not a new maintained assertion unless F-4 is taken up

## Limits

I did not re-run probes. Holmes and Moriarty executions remain their EXECUTED records; I reopened artifacts and source. Scratch runs were not sandboxes. Local hello-rust tests used a pin-matching ignored Wasm artifact, not a byte of HEAD. Writer-plus-unchanged on original envelope lines remains unexecuted. Full local `bun test` and `cargo test --workspace` were not re-run in this recall. Merge-commit policy remains a later human step. This paper does not issue CHANGES_REQUIRED or any other Agency decision.

The hello stream can round-trip. The Outcome’s writer clause, and the README path a consumer is told to run, still need work.
