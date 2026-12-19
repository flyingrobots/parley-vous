# Holmes — verification

Case `2026-12-19-pr-667-round-1`. Head `4e052da48823a0f065128d86e7e18b8da7635638`. Base `0507d440ae680ef42aba9169544f0288f15a2a97`.

## Reading and execution basis

This is a sequential Holmes pass by the same agent that wrote the frozen Watson first deposition. Sibling Moriarty testimony was not used. Author overlap: none. Packet `packets/holmes.md` was read. Target evidence: sealed clone `subject/` at the requested head; issue #571; pull request #667 body; RFC contracts and the 2026-12-10 A2 ruling.

EXECUTED in this case: `cargo test -p parley-vous-core --test write_outputs` at head, RED commit, GREEN commit, and baseline with copied tests; cargo fmt, clippy, workspace test, rustdoc, wasm32 clippy and builds; packed `bun test`, `bun run check`, `bun run typecheck`, `bun run conformance`. CI green on the examined head is REPORTED.

The first local `bun test` failed because `packages/parley-vous/core/parley-vous.wasm` was not staged. That run is failed setup, not a product result. The rerun packed the Linux CI artifact whose SHA-256 is `8451bc5b0fcd281d66dc569f01786f4398664193aad4261ec8f6f9492a6c85aa`, matching `identity.json`.

## Claims

### H-C-1
Proposition: On the examined head, `Run::record_output` allocates a new slot per occurrence, `Run::bind_slot` refuses a second bind of the same slot, and producing the same bytes or the same path again allocates a further slot.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: `repo:crates/parley-vous-core/src/write/outputs.rs#L103-L199@4e052da48823a0f065128d86e7e18b8da7635638`; OG-50 fixtures; `write_outputs` head 8 passed (`evidence/holmes/write_outputs-head.stdout`).
Limits: fixtures cover produce/modify of UTF-8 bytes in a memory filesystem.

### H-C-2
Proposition: `complete` is written only as the caller's claim: `claimed_complete`, `known_partial`, `unknown`, or omitted when the caller makes no claim; never defaulted and never `null`.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: `outputs.rs` `emit_outputs` and `flush_outputs` pass `Option<CompletenessClaim>`; generated `ReceiptOutputs.complete` uses `skip_serializing_if = Option::is_none`; four dedicated tests and OG-33 fixtures; ruling Table 16.
Limits: omission is observed on emitted JSON, not by a schema round-trip inside `write_outputs`.

### H-C-3
Proposition: A handled failure after a write, and `end` with pending outputs, record the known write with no `complete` member.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: `run.rs` `uncaught`/`report_failure`/`end` call `flush_outputs`; OG-05 and OG-33 handled-failure fixtures; head tests pass.
Limits: `write_outputs` models handled failure as `uncaught` then `end`. `report_failure` also flushes; that path was SOURCE-checked.

### H-C-4
Proposition: A run that emits no `receipt.outputs` record has stated nothing about its outputs; absence is not written as an empty outputs array.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: OG-05 crash fixture expects count 0 and `stated_no_writes` false; `emit_outputs` returns `Ok(None)` when pending is empty and writes no empty record.
Limits: the crash fixture stops without `end`; it is not a SIGKILL of a process. Reader interpretation of absence is out of scope.

### H-C-5
Proposition: Nothing the writer does treats `claimed_complete` as verified or as a footprint authority.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: OG-33 `verified_present` false; no verification API in `outputs.rs`; module rustdoc.
Limits: reader non-promotion is T8c3.

### H-C-6
Proposition: A later record without `complete` does not copy an earlier claim onto later outputs.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
Evidence: OG-33 later-record fixture; `flush_outputs` always passes `None`.
Limits: writer emission only; reader scope-keeping is out of scope.

### H-C-7
Proposition: The pull request holds fixture observation on named `origin/main` `0507d440` and at head `4e052da4`.
Assessment: SUPPORTED. Basis: EXECUTED.
Evidence: baseline with copied tests/fixtures fails compile, exit 101 (`evidence/holmes/write_outputs-baseline.exit`); RED `f89fe9e3` 8 fail; GREEN `521db060` 8 pass; head 8 pass, including rerun after packing.
Limits: author comments of the same runs are REPORTED corroboration only.

### H-C-8
Proposition: `bun run conformance` reporting OG-05, OG-18, OG-33 and OG-50 absent is not a writer verdict.
Assessment: SUPPORTED. Basis: EXECUTED, SOURCE.
Evidence: `evidence/gates/bun-conformance.stdout` states those cases `absent`; development summary `passed: true`, `absent: 76`, `failing: 2`; fixtures are `scenarios.jsonl`; PR body discloses this.
Limits: T17 owns a writer adapter for the corpus runner.

### H-C-9
Proposition: Issue 571 docs and changelog: Unreleased notes and writer documentation of slots and of what `complete` does and does not claim are present.
Assessment: SUPPORTED. Basis: SOURCE.
Evidence: `CHANGELOG.md` Unreleased core entry; `write/mod.rs` rustdoc section "Outputs and `complete`"; `docs/ARCHITECTURE.md` Table 6 row for output slots.
Limits: `docs/topics/parley-emit/README.md` still says no writer emits the record; see H-F-1.

### H-C-10
Proposition: Repository gates `bun test`, `bun run check`, `bun run typecheck`, and the cargo checks named for this core change, pass on the examined head when the CI Wasm module is packed.
Assessment: SUPPORTED. Basis: EXECUTED.
Evidence: packed `bun test` 2469 pass, 3 skip, 0 fail, exit 0; check exit 0; typecheck exit 0; cargo fmt/clippy/test/doc/wasm builds exit 0.
Limits: local `wasm-tools` checks and Python wasmtime suites were not run; CI cargo job success is REPORTED. `PARLEY_VOUS_WIT_JSON` was unset, so one bun test skipped. Local macOS Wasm build SHA-256 `e14f1e5fde001c1912581b9c68b52be13f2b4bde6efddae4da3859a0ec1f5ae8` does not match the Linux pin; packing used the CI artifact.

### H-C-11
Proposition: No message schema changed in this pull request.
Assessment: SUPPORTED. Basis: SOURCE.
Evidence: `git diff --name-only` lists 18 files; none under `schemas/` or the SDL.

## Findings

### H-F-1
Related: H-C-9, issue 571 docs line, living documentation.
Status: CONFIRMED. Basis: SOURCE.
Evidence: `docs/topics/parley-emit/README.md` lines 236-238: "No writer emits it yet; the schema and hand-written OG-47 fixtures ... pin the contract ahead of writer emission (T10b)".
Impact: a reader of that living page → treats core writer emission as unimplemented → may look for T10b as future work or distrust the changelog.
Severity: LOW. The named writer documentation in rustdoc, ARCHITECTURE and CHANGELOG is current. The false sentence is bounded to one topic page.
Prevalence: the sentence is present at the examined head.
Origin: EXPOSED. The page was already waiting on T10b; this change made the wait statement false.
Intentionality: UNKNOWN.
Disclosure: UNDISCLOSED to readers of that page; the pull request did not mention it.
Disposition: FOLLOW_UP. Adverse-consequence rule: the living page is now false, but merge acceptance named CHANGELOG and writer documentation of slots/`complete`, which exist. Not a contract violation of emission behaviour.
Decision relevance: does not prevent READY.

## Coverage limits

Reader resolution, schema change, TypeScript/Python emission, and actual-footprint verification were not examined as delivered behaviour. Local wasm-tools and wasmtime suites were not executed. The original checkout `~/git/parley-vous` was not modified.

The count of passing writer tests is correct. The inference that `bun run conformance` therefore observed those writers would take a liberty the runner does not support.
