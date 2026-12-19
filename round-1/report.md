No finding requires a repair before this head can be judged. The sealed TypeScript sanity checkout already requests full history, and the new fixture fails when that depth is omitted or set to 1. Issue 470 allows a release-workflow fixture. The checks that decide this scoped READY passed. Follow-ups remain batched below.

> *Holmes set the YAML beside the toy clone.* “The fixture holds the configured depth,” *he said.* “It does not open the runner’s tree. Those are different observations, and the second was never claimed by the repository’s shape tests.”

## F-1 — the fixture name over-reads what the test observes

The new test is named `the TypeScript release sanity job checks out the history the pin ancestry check needs`. It asserts that sanity’s first checkout has `fetch-depth: 0`, then separately shows that a depth-1 clone of a two-commit toy repository cannot answer `git merge-base --is-ancestor` for the parent. It does not execute `actions/checkout`, RLC-18b, or inspect this repository’s pin objects.

Evidence: `scripts/release.test.ts` at the sealed head; omitting sanity `fetch-depth` fails the fixture with `Expected: 0` and `Received: undefined`. Case probes also showed that a depth-1 clone of this head fails RLC-18b with `pin.commit_missing`, while a full clone passes.

Proposed follow-up: rename the test, or extend its comment, so the YAML assertion and the toy-clone demonstration are named as separate observations.

## F-2 — the fixture inspects only the first sanity checkout

> *Moriarty added a second checkout in a scratch copy and watched the witness remain green.* “The sealed job has one checkout,” *he said.* “A later default checkout would be another matter.”

The fixture uses `steps.find` for the first `actions/checkout@` step. A scratch mutant that added a later default checkout left the new test passing. At this head the trigger is absent.

Proposed follow-up: require every sanity checkout step to set `fetch-depth: 0`.

## F-3 — issue 470 still speaks of fetching history

Issue 470’s title and outcome still ask to fetch history. This pull request does not fetch more history than the sealed base, which already set sanity `fetch-depth: 0`. The pull request body discloses that fact.

Proposed follow-up: if the issue is later edited, the outcome can say the remaining work was the witness.

## F-4 — the new sanity comment omits `generate:check`

The added comment names `bun test` and pin ancestry. The same job also runs `generate:check`, which already required full history. The older generate-history fixture still fails if that depth is dropped.

Proposed follow-up: mention `generate:check` in the comment.

## F-5 — the release test plan does not name the new test

`docs/topics/release/test-plan.md` does not list the new fixture. The older generate-history test is also absent from that table.

Proposed follow-up: add the row if the plan is being kept current.

## Checks

Passed in this case: `bun test scripts/release.test.ts` (21 tests, including the new fixture); omit-depth and depth-1 YAML mutations of that fixture; RLC-18b on a full clone of the sealed head; `bun run check`; `bun run typecheck`; GitHub checks on `76e5d1f225f0d9edd623205c69a1d2e9f92f3177`.

Failed, and excluded as a defect of this change: full local `bun test` in a fresh clone without `packages/parley-vous/core/parley-vous.wasm`.

Unexamined: live `actions/checkout@v4`; a tag-triggered sanity job; full local `bun test` after building the Wasm module; `generate:check` in Docker; merge cleanliness with later `origin/main` `d5349b9d5e1d354f8a35958bc67d0f75b7cc28ae`.

## Batched follow-ups

F-1, F-2, F-3, F-4, and F-5. None is CRITICAL or HIGH. None withholds READY.

Full case, testimony, and probe logs are on the evidence branch `baker-street/pr-680`. Two GitHub API snapshots, `pr-680-comments.json` and `pr-254-finding.json`, were withheld from that branch because the filer refused their `api.github.com/users/` URLs as home paths. The same comments remain on the pull request.
