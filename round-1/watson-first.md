# Watson — first deposition

Case `2026-12-19-pr-667-round-1`. Frozen before Holmes and Moriarty testimony.

## Exposure

The same agent later performs sequential Holmes and Moriarty passes. Before this deposition the agent had already seen truncated pull-request comments, the Codex rate-limit notice, and source files copied while sealing the clone. Blindness is not claimed. The agent did not author the change.

## Audience and material

Audiences: a maintainer deciding merge of flyingrobots/parley-vous#667; a caller of the core writer; a later reader implementer of `receipt.outputs`.

Available material for this first reading: the pull-request title and body, issue flyingrobots/parley-vous#571, the 2026-12-10 A2 ruling in `docs/rfc/0001-decisions.md`, `docs/rfc/0001-contracts.md` on `parley-vous.receipt.outputs`, fixture READMEs and `scenarios.jsonl` files, `CHANGELOG.md`, `docs/ARCHITECTURE.md`, `crates/parley-vous-core/src/write/mod.rs` rustdoc, and `docs/topics/parley-emit/README.md`. No probes were run in this phase.

## Maintainer

Do I need to change anything? I cannot yet tell from reading alone whether the writer meets every acceptance line. I can tell what the author claims.

Can I tell from this? Mostly. The pull request states that `complete` is omitted when the caller makes no claim, and that the issue test-plan line equating silence with `unknown` does not apply. That matches the 2026-12-10 ruling. The pull request also says `bun run conformance` still reports these cases absent, and names `cargo test -p parley-vous-core --test write_outputs` as the observer. The corpus README still describes fixtures as `fixture.json` files. A maintainer who only runs `bun run conformance` cannot see a writer verdict.

The issue Definition of Done asks the pull request to hold fixture runs on named `origin/main` and at its own head. The body and later comments record those runs. I have not re-executed them here.

The issue Docs and changelog line asks for Unreleased notes and writer documentation of slots and of what `complete` does and does not claim. `CHANGELOG.md` and the core rustdoc speak to that. `docs/topics/parley-emit/README.md` still says “No writer emits it yet”. That sentence is now false for the core writer, even though the TypeScript package is out of this task. A maintainer reading that page could conclude emission is still unimplemented.

Issue flyingrobots/parley-vous#571 remains open, as it should until merge. Its test-plan sentence that silence writes `complete: "unknown"` remains on the issue. The commission treats that line as superseded. A reader of the issue alone could still follow the old sentence.

## Core writer caller

Do I need to change anything? Only if I call the new methods. The rustdoc says `record_output` allocates a slot, `bind_slot` refuses a second binding, `emit_outputs` writes the caller's claim or omits `complete` on `None`, and `end` and `uncaught` record pending outputs with no `complete`.

Can I tell from this? The rustdoc distinguishes explicit `unknown` from absence, and says `claimed_complete` is not verification. It does not say whether `receipt.outputs` also appears on stdout. Spec §1.2 puts results on stdout and the record in the receipt; `receipt.inputs` is receipt-only. I would not know, from the rustdoc alone, whether a streaming consumer sees the outputs record.

## Later reader implementer

Do I need to change anything? Not in this pull request. Reader resolution is T12.

Can I tell from this? The fixtures say an absent record is not “no writes”, and a later record without `complete` neither withdraws nor extends an earlier claim. Those are writer observations, not reader behaviour.

## Observations

W-O-1. The pull-request body and fixture READMEs follow the 2026-12-10 ruling: no claim omits `complete`; `unknown` is explicit. Cited: PR body; `conformance/og/OG-33/README.md`; OG-33 `caller-makes-no-claim`.

W-O-2. `docs/topics/parley-emit/README.md` still says no writer emits `receipt.outputs`. Cited: that page, section “Draft output footprint record”.

W-O-3. The corpus runner is documented as discovering `fixture.json`. These cases are `scenarios.jsonl`. The pull request discloses that. A maintainer cannot treat `bun run conformance` absence as a pass or a fail.

W-O-4. Issue #571’s test plan still contains the superseded silence-as-`unknown` sentence. Acceptance on the same issue already states the 2026-12-10 ruling.

W-O-5. ARCHITECTURE Table 6 says packages do not call the new methods yet. That limits who must act now.

## Limits

This deposition did not execute tests, inspect implementation beyond public rustdoc, or re-run CI. Implementation correctness remains for Holmes and Moriarty.
