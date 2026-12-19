# Findings and follow-ups

Decision: READY for sealed head `8e4a58cf14d6510fe1af9a06123cd6b4a3240e25`. Base and merge-base `7243fc48b55b0362a180f760a442feb9ad91cd95`. No finding requires a repair of this head. No CRITICAL or HIGH finding is open. Six FOLLOW_UP findings remain for later work, chiefly the R0-4 ruling on flyingrobots/parley-vous#631.

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.

## Required repairs

None. The adverse-consequence rule did not turn any confirmed finding into REQUIRED_REPAIR. Reader protocol change remains out of scope for flyingrobots/parley-vous#630 unless a Phase 0 decision rules otherwise.

## Follow-ups

> Holmes laid the damaged history beside the lens. *“The defects are named,”* he said. *“A caller who looks only at the bound may still miss what the load already records.”*

**F-1 · MODERATE · CONFIRMED · FOLLOW_UP.** Truncated project history and conflicting `(run, seq)` copies surface `line.unterminated` and `copies.disagree`. Those queries still report `loss.bound` `none` when the budget cuts nothing. Holmes executed the named-segment probes; Moriarty’s isolated dumps and the maintained suites corroborate the same answers. A caller who names such a segment and reads only the bound can miss a quarantined fragment or disagreed copies. Defects, quarantine, and reuse unavailability remain on the load. Issue #630 acceptance bullet 3 names missing history segments and unreadable sources, which do change the bound. The known-failure test plan asks truncated lines and conflicting copies to surface explicit defects or coverage limits; those defects are surfaced. The remaining coverage-bound interpretation is recorded for #631. Optional later work: have R0-4 rule whether RFC 0002 incomplete-coverage reporting should change that bound. No protocol repair is required of this head.

> Watson turned to the reader who still trusted the old doorway. *“They may search the native shelf,”* he said, *“and never find the project receipts that were written elsewhere.”*

**F-2 · MODERATE · CONFIRMED · FOLLOW_UP.** Neither reader entry point takes an explicit project directory. Default discovery does not find receipts under `projects/<project-key>/`. Holmes inspected the locate option types and the passing discovery test. Named-file and named-segment load still read the fixtures. Issue #630 risks asked that this gap be surfaced for R0-4; the tests, README, changelogs, and pull-request body do so. Acceptance does not require a new reader parameter. Optional later work belongs to #631, not to a repair of this head.

> Watson held up the pull-request account. *“The commands are named and the counts are given,”* he said. *“A reader who wants the whole stdout must still run them.”*

**F-3 · LOW · CONFIRMED · FOLLOW_UP.** The sealed pull-request body quotes the two fixture commands and pass counts rather than pasting full stdout. The named commands were independently reproduced: Rust `read_explicit_project` 9 passed, TypeScript `explicit-project.test.ts` 8 pass. The WASM used by TypeScript runs hashed to `308aa39d4db1ce0a11c970f4223a30ae3775d85153dbac60cf147a0578a0e2d9`, matching `identity.json`. The R0-4 gap summary is present. Definition of done is met by those linked command results, reproduced counts, and summary. Full stdout paste is optional packaging.

> Moriarty made the named history unreadable without removing it. *“Absence is not the only way a source may fail,”* he said. *“The suites automate the missing name. The present unread file still has to tell the truth.”*

**F-4 · LOW · CONFIRMED · FOLLOW_UP.** The sealed suites automate a missing named history segment, not a present unreadable source. Moriarty probed chmod 000 and a directory used as a segment on TypeScript; both readers reported `history.unreadable` and did not claim complete coverage. Native present-unreadable chmod was not repeated. Acceptance requires the behaviour; the probed readers met it. Automating the case is a follow-up.

> Moriarty compared the receipt path in the fixture with the TypeScript copy. *“The bytes arrived,”* he said. *“The path written on the last line belongs to another reader’s memory.”*

**F-5 · INFORMATIONAL · CONFIRMED · FOLLOW_UP.** Fixture `end.receipt` names the Rust in-memory path, not the TypeScript temporary copy path. Named-file load still succeeded. No identified adverse product consequence.

> Watson set the issue background beside the RFC rows. *“A ruling author may take this suite for the whole gate,”* he said. *“The acceptance bar is narrower than that reading.”*

**F-6 · LOW · CONFIRMED · FOLLOW_UP.** Issue #630 background can be read as finishing RFC 0002 §8 rows 2 and 3, while this suite tests placement and reader pass-through rather than schema validation after redaction or unsupported views. #630 acceptance is the bar for this decision. The R0-4 author should not close those RFC rows from this pull request alone.

## Checks

Passed, EXECUTED on the sealed head:

- `cargo test -p parley-vous-core --test read_explicit_project --locked --offline` — 9 passed. Front office, Holmes, Moriarty, and the checker each recorded this result.
- `bun test packages/parley-vous/test/read/explicit-project.test.ts` — 8 pass, with WASM SHA-256 `308aa39d4db1ce0a11c970f4223a30ae3775d85153dbac60cf147a0578a0e2d9`.
- Placement, named-file load of the three `parley_runner.*` records, mixed receipts, missing named history, truncated `line.unterminated`, and conflict `copies.disagree`.
- Missing named history query bound other than `none`, with warning `read.source_unreadable` observed on independent dumps.
- TypeScript present-unreadable probes: `history.unreadable`, bound `count-only`.

Passed, REPORTED:

- CI on this head succeeded. The GitHub workflow was not re-executed in this case.

Unexamined or incomplete, recorded as coverage limits:

- Whole-workspace `cargo test`, full `bun test`, `typecheck`, and `check` were not rerun in this case.
- Native present-unreadable chmod was not repeated.
- CodeRabbit and Codex did not complete reviews.
- Phase 0 / #631 has not ruled.
- Copies of the subject tree stay on the reviewed head. Cargo target directories, compiled probe binaries, temporary fixture worlds, two Moriarty probe sources (`probes/src/main.rs` and `isolated.rs`) that contain a dummy home path, and Holmes’s saved live pull-request comments JSON, whose GitHub profile URLs the filer treats as home paths, were left out of the evidence branch. The UTF-8 probe outputs remain. The comments were read as evidence during the review and stay in the local case store.

## Decision check

The checker, a fresh agent, recommended issuing the draft as written. The checked edition is READY. Optional paper clarifications would not change that decision. Merging remains the reviewer or code owner’s act after other repository requirements are met.
