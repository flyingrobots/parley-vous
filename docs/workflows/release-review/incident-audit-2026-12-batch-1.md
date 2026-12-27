# Incident audit dispositions: batch 1 (PRs #247, #252, #254, #257)

Source-linked dispositions for the 18 post-merge CodeRabbit review findings tracked in
[flyingrobots/parley-vous#676](https://github.com/flyingrobots/parley-vous/issues/676)
(continuing [taskalisk/taskalisk#350](https://github.com/taskalisk/taskalisk/issues/350)
from the November 29 to December 5, 2026 incident audit,
[flyingrobots/taskalisk#161](https://github.com/flyingrobots/taskalisk/pull/161)).

## Pinned references

| Reference | SHA | Notes |
| --- | --- | --- |
| `main` | `b294cff198c0d57369a7b20397c89bd01ca82b5e` | Repository `main` at audit time |
| Train I base (`HEAD` at branch creation) | `59516458bc085dba44a1250365b41e7d8cacfc9c` | Branch `docs/676-review-dispositions-1` off `train/frontier-wave-9-2026-12-27` |

Timing is recorded separately from technical disposition: all 18 findings were submitted by
`coderabbitai[bot]` after their pull requests had already merged.

## Pull request summary

| PR | Merged at (UTC) | Merge SHA | Reviewed SHA | Review submitted (UTC) | Delay after merge | Findings |
| --- | --- | --- | --- | --- | --- | --- |
| [#247](https://github.com/flyingrobots/parley-vous/pull/247) | `2026-12-01T01:19:21Z` | `3c699569` | `96518e96` | `2026-12-01T01:30:30Z` | ~11 min | 2 |
| [#252](https://github.com/flyingrobots/parley-vous/pull/252) | `2026-12-01T21:29:31Z` | `9376c4e2` | `f4146f7a` | `2026-12-01T21:41:36Z` | ~12 min | 4 |
| [#254](https://github.com/flyingrobots/parley-vous/pull/254) | `2026-12-02T03:10:05Z` | `e5813c23` | `15c54423` | `2026-12-02T03:19:41Z` | ~9 min | 4 |
| [#257](https://github.com/flyingrobots/parley-vous/pull/257) | `2026-12-02T18:31:56Z` | `d482a36d` | `b3360e93` | `2026-12-02T18:58:17Z` | ~26 min | 8 |

## Dispositions

All 18 findings are closed on the inspected branch: **15 verified fixes** and **3 superseded**
by the retirement of the standalone Python writer `packages/parley-emit-py/parley_emit.py`.
No new Taskalisk follow-up issues are required for this batch.

| # | PR & comment | Severity | Original location | Submitted (UTC) | Reviewed SHA | Disposition | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | [PR #247 r4747980767](https://github.com/flyingrobots/parley-vous/pull/247#discussion_r4747980767) | Minor | `scripts/release-check.ts:307` | `2026-12-01T01:30:29Z` | `96518e96` | Verified fix | Fixed in `c6f14208` (`fix/491-inexact-pin-refusals`). `scripts/release-check.ts:844-849` runs `inexactInBundle(b.schema)` on every TS bundled definition (`b.text === null`) whether or not it matches the snapshot, refusing with `copy.inexact`. |
| 2 | [PR #247 r4747980780](https://github.com/flyingrobots/parley-vous/pull/247#discussion_r4747980780) | Minor | `scripts/release-check.ts:543` | `2026-12-01T01:30:29Z` | `96518e96` | Verified fix | Fixed in `c6f14208`. `scripts/release-check.ts:808-811,851-857` tracks `reportedInexact` and suppresses `pin.bundle_differs` only when the tree copy check actually reported `copy.inexact`. |
| 3 | [PR #252 r4761404795](https://github.com/flyingrobots/parley-vous/pull/252#discussion_r4761404795) | Minor | `crates/parley-vous-wasm/test/layout.test.ts:49` | `2026-12-01T21:41:34Z` | `f4146f7a` | Verified fix | Fixed in `9c99f431` (#471). `crates/parley-vous-wasm/test/layout.test.ts:45-78` fills memory with `SENTINEL = 0xa5` and masks `xx` padding wildcards in `expectImage`. |
| 4 | [PR #252 r4761404851](https://github.com/flyingrobots/parley-vous/pull/252#discussion_r4761404851) | Minor | `crates/parley-vous-wasm/test/required.test.ts:23` | `2026-12-01T21:41:34Z` | `f4146f7a` | Verified fix | Fixed in `38f5b6b9` (#472). `crates/parley-vous-wasm/test/required.test.ts:35` resolves suite paths with `fileURLToPath(new URL(file, baseUrl))` and adds a URL-escaped path regression test. |
| 5 | [PR #252 r4761404868](https://github.com/flyingrobots/parley-vous/pull/252#discussion_r4761404868) | Minor | `crates/parley-vous-wasm/test/stub_host.py:239,265,277,279` | `2026-12-01T21:41:34Z` | `f4146f7a` | Verified fix | Fixed in `bb253199` (#473). `crates/parley-vous-wasm/test/stub_host.py:309-322,347-360` bounds-checks enum and variant codes with `_case()` (rejecting negative ints and bools) across all call sites. |
| 6 | [PR #252 r4761404885](https://github.com/flyingrobots/parley-vous/pull/252#discussion_r4761404885) | Minor | `crates/parley-vous-wasm/test/test_layout.py:23` | `2026-12-01T21:41:34Z` | `f4146f7a` | Verified fix | Fixed in `9c99f431` (#471). `crates/parley-vous-wasm/test/test_layout.py:18-27` initializes `FakeMemory.data` with `SENTINEL = b"\xa5"` and uses `xx` wildcards for padding. |
| 7 | [PR #254 r4764273376](https://github.com/flyingrobots/parley-vous/pull/254#discussion_r4764273376) | Minor | `docs/topics/message-sdl/test-plan.md:29` | `2026-12-02T03:19:40Z` | `15c54423` | Verified fix | Fixed in `7cbf3d9d` (#487). Row `SDL-2c` states the exact-number rules (safe integers as `number`, larger integers up to 4,096 digits as `bigint`, past 4,096 rejected, non-integral decimals checked against `String(Number(token))`). |
| 8 | [PR #254 r4764273379](https://github.com/flyingrobots/parley-vous/pull/254#discussion_r4764273379) | Minor | `scripts/generate.test.ts:108` | `2026-12-02T03:19:40Z` | `15c54423` | Verified fix | Fixed in `6c849e12` (#488). `scripts/generate.test.ts:553-581` filters `messageSchemaFiles()` to top-level `schemas/` entries and verifies that an unrelated released snapshot does not change the count. |
| 9 | [PR #254 r4764273409](https://github.com/flyingrobots/parley-vous/pull/254#discussion_r4764273409) | Minor | `scripts/generate.ts:167` | `2026-12-02T03:19:40Z` | `15c54423` | Verified fix | Fixed in `78b73eb8` (#490). `scripts/generate.ts:173-225,852-904` reads inputs once via `readGeneratorInputs`, stages an immutable snapshot via `stageGeneratorInputs`, and verifies no post-build drift via `checkInputDrift`. |
| 10 | [PR #254 r4764273421](https://github.com/flyingrobots/parley-vous/pull/254#discussion_r4764273421) | Major | `scripts/release-check.test.ts:748` / `.github/workflows/release-parley-vous.yml:49` | `2026-12-02T03:19:41Z` | `15c54423` | Verified fix | Verified and witnessed in `76e5d1f2` (#470). The legacy workflow was later retired in `e75fb6c8` (#224); in `.github/workflows/release-lockstep.yml`, `gate`, `build-npm`, and `build-python` checkouts (`:72-74`, `:163-165`, `:216-218`) all specify `fetch-depth: 0`. |
| 11 | [PR #257 r4774401970](https://github.com/flyingrobots/parley-vous/pull/257#discussion_r4774401970) | Minor | `conformance/README.md:38` | `2026-12-02T18:58:16Z` | `b3360e93` | Verified fix | Fixed in `54ca4bc3` (#469). `conformance/README.md:44` places `<extra>` immediately before `,"_schema"`, valid with and without extra fields. |
| 12 | [PR #257 r4774401982](https://github.com/flyingrobots/parley-vous/pull/257#discussion_r4774401982) | Minor | `packages/parley-emit-py/parley_emit.py:278` | `2026-12-02T18:58:16Z` | `b3360e93` | Superseded | `packages/parley-emit-py/parley_emit.py` was retired and removed in `4ff0f930`. Python callers now use `packages/parley-vous-py`, backed by the Rust/Wasm core. |
| 13 | [PR #257 r4774402032](https://github.com/flyingrobots/parley-vous/pull/257#discussion_r4774402032) | Minor | `packages/parley-emit-py/parley_emit.py:293` | `2026-12-02T18:58:16Z` | `b3360e93` | Superseded | `packages/parley-emit-py/parley_emit.py` was retired and removed in `4ff0f930`. Python callers now use `packages/parley-vous-py`, backed by the Rust/Wasm core. |
| 14 | [PR #257 r4774402046](https://github.com/flyingrobots/parley-vous/pull/257#discussion_r4774402046) | Minor | `packages/parley-emit-py/parley_emit.py:967` | `2026-12-02T18:58:16Z` | `b3360e93` | Superseded | `packages/parley-emit-py/parley_emit.py` was retired and removed in `4ff0f930`. Python callers now use `packages/parley-vous-py`, backed by the Rust/Wasm core. |
| 15 | [PR #257 r4774402058](https://github.com/flyingrobots/parley-vous/pull/257#discussion_r4774402058) | Minor | `packages/parley-vous/src/read/load.ts:337` | `2026-12-02T18:58:16Z` | `b3360e93` | Verified fix | Reader moved to Rust core (`6d8647cb`). `crates/parley-vous-core/src/read/file.rs:519-534` preserves `d.seq = stated_seq(&ins.hits)` on `BeyondReaderLimit` defects; `crates/parley-vous-core/src/read/open.rs:736-743` emits a depth-specific problem and remedy. |
| 16 | [PR #257 r4774402069](https://github.com/flyingrobots/parley-vous/pull/257#discussion_r4774402069) | Minor | `packages/parley-vous/src/read/load.ts:345` | `2026-12-02T18:58:16Z` | `b3360e93` | Verified fix | Reader moved to Rust core (`53afc5da`). `crates/parley-vous-core/src/read/file.rs:555-558` excludes top-level `t` and `seq` in O(1) via `!is_top_level(hit, "t") && !is_top_level(hit, "seq")`. |
| 17 | [PR #257 r4774402078](https://github.com/flyingrobots/parley-vous/pull/257#discussion_r4774402078) | Minor | `packages/parley-vous/src/read/query.ts:678` | `2026-12-02T18:58:16Z` | `b3360e93` | Verified fix | Fixed in `7075da23` (#466). `crates/parley-vous-core/src/read/respond.rs:141-156` builds the `read.number_unrepresentable` warning's run list exclusively from `DefectCode::NumberUnrepresentable` defects. |
| 18 | [PR #257 r4774402092](https://github.com/flyingrobots/parley-vous/pull/257#discussion_r4774402092) | Major | `packages/parley-vous/src/read/strict.ts:84` | `2026-12-02T18:58:16Z` | `b3360e93` | Verified fix | Fixed in `f72fa874` (#462). `packages/parley-vous/src/read/strict.ts:60,93` stops retaining duplicate pointers and loose-number paths once `path.length` exceeds `MAX_DEPTH`. |
