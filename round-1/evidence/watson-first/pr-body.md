## Summary

Closes flyingrobots/parley-vous#571.

The core writer records outputs under run-unique slots and emits `parley-vous.receipt.outputs` on success and on handled failure. `complete` is the caller's statement: `claimed_complete`, `known_partial`, `unknown`, or absent when the caller makes no claim. A missing claim does not stop a known output from being recorded.

CI on `4e052da48823a0f065128d86e7e18b8da7635638` is green. The pull request is ready for review.

## Fixture runs

The hand-written scenarios are `conformance/og/OG-05/scenarios.jsonl`, `OG-18`, `OG-33` and `OG-50`. The corpus runner has no writer adapter in the development phase, and only T2 and T17 change that runner. These cases are observed by `cargo test -p parley-vous-core --test write_outputs`.

On `origin/main` `0507d440ae680ef42aba9169544f0288f15a2a97`, the same test and scenarios do not compile. `parley_vous_core::write` has no `CompletenessClaim`, `ObservedOutput` or `OutputEffect`, and `Run` has no `record_output` or `emit_outputs`. Exit 101, 12 errors.

On this head, `4e052da48823a0f065128d86e7e18b8da7635638`:

```
cargo test -p parley-vous-core --test write_outputs --locked --offline
8 passed; 0 failed
```

The eight cases are the OG-05, OG-18, OG-33 writer-portion and OG-50 writer-half fixtures, plus the four completeness statements, including omission when the caller makes no claim.

`bun run conformance` still reports these cases absent, because it discovers `fixture.json` and the development runner has no writer adapter. That absence is not a writer verdict.

## Test plan

- [x] OG-05, OG-18, the writer's portion of OG-33, and the writer's half of OG-50, on `0507d440` and at `4e052da4`
- [x] A slot cannot be bound twice; the same bytes produced twice get two slots
- [x] `complete` is the caller's statement: `claimed_complete`, `known_partial`, `unknown`, or absent when the caller makes no claim
- [x] A handled failure after a write records that write with no `complete` member

## Out of scope

No schema change. Reader resolution of slots is not this pull request.


