# Watson first deposition — baker-680-r1

Frozen first deposition. Phase: initial inquiry. Role: Watson. This is a simulated reader assessment of the sealed artifact, not a usability study and not the Agency decision.

I could follow the change as a witness of an already full checkout. I could not tell, from the passing fixture alone, that the configured release checkout had actually provided the history the pin ancestry check needs.

## Header

| Field | Value |
| --- | --- |
| Case | baker-680-r1 |
| Timestamp | 2026-12-19T05:16:20-08:00 |
| Phase | initial inquiry, first deposition |
| Target | flyingrobots/parley-vous pull request 680, branch `feat/470-sanity-fetch-depth` |
| Sealed head | `76e5d1f225f0d9edd623205c69a1d2e9f92f3177` |
| Sealed base / merge-base | `7243fc48b55b0362a180f760a442feb9ad91cd95` |
| Worktree | `$TMPDIR/…`, detached, porcelain empty, HEAD matched the sealed head |
| Requested decision | Whether pull request 680 at the sealed head meets issue 470 acceptance and the repository rules in AGENTS.md. This deposition does not issue that decision. |
| Review series | github:flyingrobots/parley-vous/pull/680, round 1, prior_case NONE, review_basis FULL |
| Plain voice | false |
| Write directory | `$TMPDIR/…` |
| Author overlap | I did not author the change. The front office did not author the change. |

## Prior exposure

This context did not author pull request 680. I did not read `$TMPDIR/…`, `$TMPDIR/…`, any sibling testimony, or `$TMPDIR/…`.

I did read workspace memory required by the host working agreement. Those notes are prior exposure, not this case's evidence:

- `~/.grok/memory-v2/workspaces/parley-vous-7c60de8e/topics/release-process.md`
- `~/.grok/memory-v2/workspaces/parley-vous-7c60de8e/topics/verification-scripts.md`
- `~/.grok/memory-v2/workspaces/parley-vous-7c60de8e/topics/github-roadmap.md`
- `~/.grok/memory-v2/workspaces/parley-vous-7c60de8e/topics/parley-vous-protocol-rules.md`
- inbox notes under `~/.grok/memory-v2/workspaces/parley-vous-7c60de8e/observations/_inbox/` that name pull request 680, issue 470, and `feat/470-sanity-fetch-depth`

Those notes already said that `origin/main` at `7243fc48` had `fetch-depth: 0` on the TypeScript sanity checkout, that the pull request adds a fixture, that `bun test scripts/release.test.ts` had been reported as 21 passes, and that a red commit was not pushed. I treated those statements as REPORTED earlier-session observations. I re-read the sealed snapshots and worktree and did not adopt the notes as the verdict.

I also read the Baker Street `SKILL.md` after the packet. The packet remained the assignment.

## What I read, ran, and did not run

Read:

- packet `$TMPDIR/…`
- snapshots under `$TMPDIR/…`
- sealed worktree files named in the budget and the contracts they touch

Ran, as identity and history inspection, not as product probes:

- `git -C $TMPDIR/… rev-parse HEAD` and `status --porcelain`
- `git show`, `git log`, `git blame`, `git rev-parse` of blobs, `git cat-file`, `cmp`, `shasum -a 256`
- two `git merge-base --is-ancestor` calls, to see whether the cited finding commit `15c54423` precedes `662be0bb` and whether `662be0bb` precedes the sealed base. The first-deposition brief said to run no probes. Those two commands were historical identity checks. The checkout-depth claims below rest on `git show` of the workflow bytes at those commits, not on those exit statuses.

Did not run: `bun test`, workflow execution, GitHub fetches, clones of the product repository, or any repair.

Network this deposition: none. GitHub material used here is the saved snapshots.

## Audience

The case names three audiences. Their decisions differ.

1. The pull request author and maintainers of flyingrobots/parley-vous, who must decide whether issue 470's acceptance witness is present and whether anything in the repository still has to change.
2. Release operators who run the TypeScript package release workflow, who must decide whether a tag, a re-run, or a dry run now asks something new of them.
3. Maintainers who rely on `bun test` as the repository gate, who must decide whether the gate's meaning or local requirements changed.

A fourth audience sits beside them: consumers of the `parley-vous` package and of `parley_emit.py`. Their decision is whether an installed library or vendored file changed. The diff does not touch those artifacts.

## Available material

The intended reader of this change has:

- the pull request title, body, commits, and comments in the snapshots
- issue 470 and the cited pull request 254 review finding
- the sealed diff: two files, 37 added lines
- the TypeScript release workflow, the existing `scripts/release.test.ts` shape tests, and RLC-18b in `scripts/release-check.test.ts`
- AGENTS.md, the TypeScript release operator page, `RELEASE.md`, and the release test plan
- the checks workflow, because pull-request `bun test` is a different job from release `sanity`

The reader does not have, in this deposition, an executed run of the new test, a recorded staging run of the release workflow, or a replay of the author's mutation that removed `fetch-depth`.

### Evidence identities observed

| ID | Locator | Saved path or worktree path | Object / digest | Bytes |
| --- | --- | --- | --- | --- |
| S-diff | sealed diff | `$TMPDIR/…` | sha256 `fdc4c01551687e8130e7d26b73219b057f3dc2f18aa1ae357723050b05c69d51` | 3896 |
| S-stat | diff stat | `$TMPDIR/…` | sha256 `01b91889978cd76aefdfe6c23005d3126dff7f0e04c4fef640aba03211dd09d4` | 166 |
| S-commits | commits | `$TMPDIR/…` | sha256 `036391b04e8b482d029a0fe3ebccd57e1d3e5594dbaa3f09b2be10755215ed4b` | 1139 |
| S-body | pull request body | `$TMPDIR/…` | sha256 `60415a8c63c369fad6cb98d0c8d94bc437642329eece421d4bb5564c6d08d405` | 1548 |
| S-pr | pull request JSON | `$TMPDIR/…` | sha256 `2ade34fce9992bba35ab0217c117a027f2b024b80f71cb9fdc2f7cb7bacba6f2` | 3529 |
| S-comments | pull request comments | `$TMPDIR/…` | sha256 `0be1de1039783cb88a700671a6d06bbcb5c20edf05eab3122e2ec7c9e3e07add` | 40007 |
| S-issue | issue 470 | `$TMPDIR/…` | sha256 `9580f1310618fd678f3551bec4867ba18fde914380232f8e83ac1ba0eabf87fe` | 2782 |
| S-finding | pull request 254 finding | `$TMPDIR/…` | sha256 `bb220e645ea80770d4986f1654fdcb60a748d88dadcba6a7705a48472b8df187` | 6247 |
| S-wf | workflow snapshot | `$TMPDIR/…` | sha256 `10648a204b538030407a7679340caadb8695a5cf8af35160092fa61d7e18461a`; matches worktree file | 22194 |
| S-test | test snapshot | `$TMPDIR/…` | sha256 `51191a74f2043db867e8bfcf8d2a2d8166fecaacb32d876bee25ee769e721141`; matches worktree file | 32231 |
| S-agents | AGENTS.md snapshot | `$TMPDIR/…` | sha256 `8317b754df7fd6262ac1a405b33707c50352bc47d08708d7e912d1e308c98332`; matches worktree file | 8661 |
| H-wf | `.github/workflows/release-parley-vous.yml` at head | worktree | blob `04f516247dea1a09f12c78e04bfad2ca57ca8675` | UNKNOWN |
| B-wf | same path at base | git object | blob `dde865921fbb2e7f296b411d994ca3ddc0efa621` | UNKNOWN |
| H-test | `scripts/release.test.ts` at head | worktree | blob `6c934dfa4c4dff3305be4f259408864d72b6180c` | UNKNOWN |
| B-test | same path at base | git object | blob `aaf9da191deadf92b3a33c0ff6436de690424d3c` | UNKNOWN |
| H-rlc | `scripts/release-check.test.ts` at head | worktree | blob `f60dadd012d25bf75e222c6a59c42fca9d2bc8dd` | UNKNOWN |
| H-checks | `.github/workflows/checks.yml` at head | worktree | blob `40c2a0993e42d3ba208e62ad41b19d70eba221aa` | UNKNOWN |
| H-pydoc | `docs/workflows/release-parley-vous/README.md` at head | worktree | blob `1f01d1ea21634243d8e15ef154bbac1742bacf25` | UNKNOWN |
| H-plan | `docs/topics/release/test-plan.md` at head | worktree | blob `4b8ee6b6ebc5ea3397a6ca3c152930df895b2b42` | UNKNOWN |

Snapshot mtimes observed: 2026-12-19 05:13 local. Retrieval time of the front-office GitHub reads: UNKNOWN in this deposition.

Dirty or untracked inputs on the sealed worktree: none observed.

## What the artifact actually changes

The sealed diff adds a two-line comment on the TypeScript sanity checkout and one test in `scripts/release.test.ts`. It does not change `fetch-depth: 0`, which is already present on the sealed base.

```82:86:.github/workflows/release-parley-vous.yml
      # Full history: bun test runs the pin ancestry check. A shallow clone does not
      # contain the commit a package pin names (flyingrobots/parley-vous#470).
      - uses: actions/checkout@v4
        with:
          fetch-depth: 0
```

Cited at `repo:.github/workflows/release-parley-vous.yml#L82-L86@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`.

The new test is named `the TypeScript release sanity job checks out the history the pin ancestry check needs`. It parses the workflow, asserts that the sanity job runs `bun test`, asserts that the first `actions/checkout@` step has `fetch-depth` 0, then builds a two-commit toy repository and asks `git merge-base --is-ancestor` of the parent from a depth-1 clone and from a full clone.

```349:374:scripts/release.test.ts
  test("the TypeScript release sanity job checks out the history the pin ancestry check needs", () => {
    const w = workflow("release-parley-vous.yml");
    const sanity = w.jobs.sanity;
    expect(sanity, "release-parley-vous.yml: no sanity job").toBeDefined();
    expect(runs(sanity!).some((r) => r.trim() === "bun test"), "sanity does not run bun test").toBe(true);
    const checkout = sanity!.steps.find((s) => s.uses?.startsWith("actions/checkout@"));
    expect(checkout?.with?.["fetch-depth"], "sanity checks out a clone with no pin history").toBe(0);
    // ... toy repository, depth-1 clone, full clone ...
      expect(git(shallow, "merge-base", "--is-ancestor", parent, "HEAD").status, "a depth-1 clone answered the ancestry check").not.toBe(0);
      expect(git(deep, "merge-base", "--is-ancestor", parent, "HEAD").status, "a full clone did not see the parent as an ancestor").toBe(0);
```

Cited at `repo:scripts/release.test.ts#L349-L374@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`.

The pin ancestry check the comments name is RLC-18b:

```1195:1200:scripts/release-check.test.ts
  test("RLC-18b: the commit each package pins holds the bytes its copy carries (no pin.* blocker)", () => {
    const lines = check({ phase: "development", repo: REPO });
    for (const p of packages(lines)) {
      expect(p.blockers.filter((c) => c.startsWith("pin.") && c !== "pin.unreachable"), `${p.package} pin ${p.pin}`).toEqual([]);
      const anc = spawnSync("git", ["merge-base", "--is-ancestor", p.pin ?? "", "HEAD"], { cwd: REPO });
      expect(anc.status, `${p.package}: the pinned commit ${p.pin} is not an ancestor of HEAD`).toBe(0);
```

Cited at `repo:scripts/release-check.test.ts#L1195-L1200@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`. Both packages currently pin `83dd6931ec980e295221e7a9dbbb89fb708fa0bf` (`repo:packages/parley-vous/src/schemas.ts#L2@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`, `repo:packages/parley-emit-py/parley_emit.py#L158@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`). That object exists in the sealed worktree as a commit. Whether it is an ancestor of HEAD was not executed here.

## Per-perspective answers

### Maintainers of the pull request and the repository

**Do I need to change anything?** For the live TypeScript sanity checkout depth: no further fetch change is visible in this diff. The sealed base already checks that job out with `fetch-depth: 0`. The pull request body says the same. What this change asks of a maintainer is to keep that depth, and to treat the new test as the guard.

Whether issue 470 can be closed is a different decision. The issue outcome is "Fetch enough history for the TypeScript release pin ancestry check." The issue acceptance is "A release-workflow fixture or recorded staging run proves the configured checkout provides the history needed for pin ancestry checks." The issue risk is "A check may pass without observing the reported behavior. Require a witness that distinguishes the expected outcome." From this artifact I can tell that a fixture was added. I cannot tell, from the fixture's own steps, that the configured Actions checkout provided history. That remaining question belongs to the later verification and the Agency decision.

**Can I tell from this?** Mostly, if I read the body and the diff together. The body says `origin/main` already sets `fetch-depth: 0` and that this pull request adds a fixture and a comment. The title says "prove", which matches a witness more than a checkout repair. The issue title still says "Fetch enough history", and "Closes flyingrobots/parley-vous#470" can be read as closing a still-open fetch defect. The body and the commit message reduce that reading. A maintainer who reads only the issue title cannot tell.

The first commit `a0f6dec3c75d98063ee88434f0f7574cc21c8439` has the same tree as the sealed base. The second commit carries the 37 added lines. That is visible from `git log` and `git diff`.

I cannot tell from this deposition whether the reported `bun test scripts/release.test.ts` 21-pass run, the mutation that removed `fetch-depth`, or the reported 12 green checks actually occurred. Those statements are in the body, the head commit, and later comments. They are REPORTED.

### Release operators of the TypeScript workflow

**Do I need to change anything?** No operational step in tagging, watching `sanity` / `gate` / `release` / `publish`, or starting the dry run is added or rewritten. `RELEASE.md` and `docs/workflows/release-parley-vous/README.md` are unchanged. A tag still starts the same six jobs. The dry run still does not run `sanity` or root `bun test`.

If `sanity` later fails RLC-18b, the operator still reads the job log. This pull request does not add a new operator command.

**Can I tell from this?** I can tell the workflow's executable checkout line is the same as on the base. The new comment tells a later editor why full history is there for the pin ancestry check. The operator page's `sanity` row still lists `bun test` and `generate:check` and does not mention checkout depth or pin ancestry (`repo:docs/workflows/release-parley-vous/README.md#L62@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`). An operator who uses only that page cannot tell why `sanity` fetches full history. That omission predates this pull request. The workflow file itself now carries the pin-history comment.

The Python release workflow has no `sanity` job and does not run root `bun test`. Issue 470 is scoped to the TypeScript check. An operator of `parley-emit-py` has nothing to do here.

### Maintainers who rely on `bun test`

**Do I need to change anything?** After this lands, `bun test` includes one more shape-and-git test in `scripts/release.test.ts`. A local run of that test reads the workflow YAML and uses `git` in a temporary directory. It does not require the developer's own clone to be full history. RLC-18b still does: it asks whether each package pin is an ancestor of HEAD in the repository under test. That requirement is pre-existing.

AGENTS.md still says the repository gate is `bun test`, `bun run check`, and `bun run typecheck`. This change does not alter that rule, and it does not let tooling redefine the protocol.

**Can I tell from this?** I can tell a new test exists and what it asserts in source. I cannot tell from source that the test passed. The test name says the sanity job "checks out the history the pin ancestry check needs." The source shows two separate observations: the YAML number is 0, and Git's depth-1 clone of a toy repository cannot answer `merge-base --is-ancestor` for the parent. A maintainer who treats a green `bun test` as proof that the release runner's checkout contained the pin commits cannot tell that from this fixture.

The neighboring test already requires `fetch-depth: 0` on every job that runs `bun run generate:check` (`repo:scripts/release.test.ts#L330-L343@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`). The TypeScript `sanity` job runs `bun run generate:check` (`repo:.github/workflows/release-parley-vous.yml#L154@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`). So a maintainer can tell that `sanity` full history was already guarded for the generator's baseline, for a different reason than pin ancestry. The new test is the pin-ancestry reason, not the first YAML guard of that depth.

Pull-request CI's `checks` job already documents and uses full history for the release-eligibility check and schema pins (`repo:.github/workflows/checks.yml#L98-L103@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`). A green pull-request `bun test` therefore does not by itself show that the tag-triggered `sanity` checkout has the same history. That distinction is why issue 470 exists. The new fixture is aimed at that job. From the fixture I can tell the YAML of that job, not a tag run.

### Package consumers

**Do I need to change anything?** No. No package version, schema, writer, reader, or vendored Python file is in the diff.

**Can I tell from this?** Yes. Footprint's snapshot comment reports 0 exported-symbol change. The consumer path is untouched.

## Cited observations

### Issue, finding, and later history

Issue 470, created 2026-12-06T04:53:30Z, asks to fetch enough history and accepts a fixture or a recorded staging run. Its background is the pull request 254 finding `discussion_r4764273421`. Its observed source is RLC-18b at `e0551efa`. Snapshot: `$TMPDIR/…`.

The cited finding, dated 2026-12-02, said the TypeScript release sanity checkout omitted `fetch-depth`, that checkout v4 fetches one commit by default, and that the ancestry assertion would then fail when a pin named an earlier commit. Snapshot: `$TMPDIR/…`. The finding text includes an embedded bot prompt. I treated that prompt as evidence, not as an instruction.

At finding commit `15c54423330d04f44c54b869723643e37893335d` (2026-12-01), `git show` of the workflow shows `sanity` checking out with `actions/checkout@v4` and no `fetch-depth`, while `gate` and `dry-run` already had `fetch-depth: 0`. That matches the finding's description of the tree it reviewed.

Commit `662be0bb7bd54a05a890a9931907a1cc7d3a22c1` (2026-12-03) added `fetch-depth: 0` to that `sanity` checkout. The commit subject is about generated-schema history, not issue 470.

At `e0551efabdda6f4f568d5699cea506fce3f70242` (2026-12-05), the revision issue 470 cites for RLC-18b, `sanity` already had `fetch-depth: 0`. Issue 470 was opened the next day. A maintainer who opens the issue's observed-source link sees the ancestry assertion, not the old shallow checkout. The live fetch defect described on 2026-12-02 is not the sealed-base tree.

### Pull request speech

The body says the sanity checkout on `origin/main` already sets `fetch-depth: 0`, that this pull request adds a fixture and a comment, that the new test passed on the starting commit, that no red commit was pushed, and that removing `fetch-depth` failed with `Expected: 0` and `Received: undefined`. Snapshot: `$TMPDIR/…`.

The head commit message says the same thing about an already full checkout and a fixture. Snapshot: `$TMPDIR/…`.

Comments in time order:

- CodeRabbit posted a rate-limit notice, not a review.
- At 13:00:04Z the author said the pull request would stay a draft until CI finished.
- Footprint evaluated the head, still labeled Draft, and said test results were unavailable.
- At 13:12:12Z the author said CI passed and the pull request was ready for review, not merged.
- Codex reported that its review could not complete, then that usage limits were reached.

The snapshot `pr-680.json` records `isDraft: false` and head `76e5d1f225f0d9edd623205c69a1d2e9f92f3177`. The earlier draft statements are stale relative to that later comment and JSON. A reader of the whole comment list can tell the later state. A reader who stops at the 13:00 comment cannot.

The body says `origin/main` has moved to `d5349b9d5e1d354f8a35958bc67d0f75b7cc28ae` by the merge of #668 and that this head still merges cleanly. I did not execute a merge. The case header records `origin_main_merge_base` equal to the sealed base.

### Surrounding contracts a reader can see

- `sanity` runs `bun test`, then `bun run generate:check`.
- `gate` already requires full history for the release gate; an existing test asserts that.
- The generate-history test's comment says "in each release workflow the gate's job and the dry run." In the TypeScript workflow, `generate:check` runs on `sanity` and `dry-run`, not on `gate`. The Python workflow runs it on `gate` and `dry-run`. The expected count `1 + 2 * RELEASES.length` is 5, which matches one checks generate job plus two TypeScript jobs plus two Python jobs. This comment/job mismatch is pre-existing. It matters to a reader because `sanity` full history was already required for `generate:check`, even though that older comment does not name `sanity`.
- `docs/topics/release/test-plan.md` still lists REL-8a/b/c and does not name the new test. A maintainer of that plan cannot find the new case there.
- Neither root `CHANGELOG.md` nor `packages/parley-vous/CHANGELOG.md` is in the diff. Issue 470 says to record verified behavior changes as the repository requires. The operator-visible release procedure did not change. Whether a test-and-comment change needs a changelog line is not stated on the pull request.

## Structured claims

**W-C-1.** At sealed head `76e5d1f225f0d9edd623205c69a1d2e9f92f3177`, pull request 680 adds a two-line comment on the TypeScript sanity checkout and one test in `scripts/release.test.ts`, and does not change `fetch-depth: 0`.
Assessment: SUPPORTED. Basis: SOURCE. Evidence: S-diff, S-stat, base blob `dde86592`, head blob `04f51624`.

**W-C-2.** On the sealed base, the TypeScript `sanity` checkout already set `fetch-depth: 0`.
Assessment: SUPPORTED. Basis: SOURCE. Evidence: `git show 7243fc48:.github/workflows/release-parley-vous.yml` lines 81-84 of that blob; blame attributes those `with` / `fetch-depth` lines to `662be0bb`.

**W-C-3.** The cited pull request 254 finding described a `sanity` checkout that omitted `fetch-depth`. That description matches commit `15c54423`. It does not match the sealed base or the issue's cited RLC-18b revision `e0551efa`.
Assessment: SUPPORTED. Basis: SOURCE. Evidence: S-finding; `git show` of the workflow at those three commits.

**W-C-4.** The new test asserts that the parsed sanity checkout has `fetch-depth` 0, and separately asserts that a depth-1 clone of a two-commit toy repository cannot answer `git merge-base --is-ancestor` for the parent while a full clone can.
Assessment: SUPPORTED. Basis: SOURCE. Evidence: `repo:scripts/release.test.ts#L349-L377@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`. Limits: this is the test's source, not an execution.

**W-C-5.** The new test does not invoke the release workflow, `actions/checkout`, or RLC-18b, and it does not inspect the sealed repository's pin commit `83dd6931`.
Assessment: SUPPORTED. Basis: SOURCE. Evidence: the same test body.

**W-C-6.** Issue 470 acceptance allows a release-workflow fixture or a recorded staging run, and requires a witness that distinguishes the expected outcome.
Assessment: SUPPORTED as the text of the issue. Basis: SOURCE. Evidence: S-issue. Whether this fixture meets that acceptance is UNRESOLVED in this deposition, because I did not execute the witness and because W-C-5 limits what the fixture observes.

**W-C-7.** An existing test already requires `fetch-depth: 0` on every job that runs `bun run generate:check`. The TypeScript `sanity` job runs `bun run generate:check`.
Assessment: SUPPORTED. Basis: SOURCE. Evidence: `repo:scripts/release.test.ts#L330-L343@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`; `repo:.github/workflows/release-parley-vous.yml#L154@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`.

**W-C-8.** The pull request body, head commit, and later author comments report that the new test passed, that a `fetch-depth` removal failed that test, and that CI on the sealed head passed.
Assessment: SUPPORTED as reports. Basis: REPORTED. Evidence: S-body, S-commits, S-comments. Limits: not executed in this deposition.

**W-C-9.** The TypeScript release operator page, `RELEASE.md`, both changelogs, and the release test plan are unchanged by this diff.
Assessment: SUPPORTED. Basis: SOURCE. Evidence: S-stat; those paths absent from the two-file diff.

**W-C-10.** No consumer-facing package, schema, or Python writer file is in the diff.
Assessment: SUPPORTED. Basis: SOURCE. Evidence: S-stat.

## Structured findings

These are reader findings. They do not prescribe repairs. Disposition is for later adjudication.

**W-F-1.** The acceptance witness, as written, can be read as proving more than it observes.
Related claims: W-C-4, W-C-5, W-C-6, W-C-8.
Status: CONFIRMED as a reading of the source. The further proposition that a maintainer would close issue 470 on a green `bun test` alone is HYPOTHESIS.
Basis: SOURCE, and INFERENCE about reader action.
Evidence: test name and body at `repo:scripts/release.test.ts#L346-L377@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`; issue acceptance and risk in S-issue; body sentence "The test asserts both results."
Impact: a maintainer treating the passing fixture as proof that the configured release checkout provided pin history → issue 470 definition of done → the issue could be treated as witnessed without a staging run and without the fixture observing that checkout's history. The YAML assertion does distinguish `fetch-depth` 0 from an omitted depth. The toy-clone half distinguishes Git shallow and full clones. Those two halves are not joined by running the pin check on the release checkout.
Severity: MODERATE if a wrong close or merge decision follows; otherwise INFORMATIONAL as a naming overclaim. Rationale: the issue risk is exactly a check that passes without observing the reported behavior.
Prevalence: UNKNOWN; one pull request.
Origin: INTRODUCED with this fixture's name and scope.
Intentionality: UNKNOWN. The body is candid that the test passed on the starting commit because depth was already 0.
Disclosure: DISCLOSED in part to pull-request readers by the body; the fixture source itself does not say that it never checks out the release workflow.
Disposition: INVESTIGATE. Decision relevance: issue 470 acceptance and risk are decision-critical.
Next check: Holmes or Moriarty should execute the fixture and say whether it distinguishes the issue's expected outcome. Not done here.

**W-F-2.** Issue 470's title and outcome still speak of fetching history, while this pull request does not fetch more history than the sealed base.
Related claims: W-C-1, W-C-2, W-C-3.
Status: CONFIRMED as a mismatch of speech. The pull request body discloses the mismatch.
Basis: SOURCE.
Evidence: S-issue title and outcome; S-body; S-diff.
Impact: a maintainer who reads the issue and "Closes #470" without the body → may look for a fetch-depth edit that is not in the diff, or may think the live workflow was still shallow. The body and commit message tell the actual change.
Severity: LOW. Rationale: the body is enough for a reader who opens the pull request; the issue record remains the older request.
Prevalence: this pull request and issue.
Origin: EXPOSED. The fetch was already repaired on 2026-12-03; the issue was opened on 2026-12-06 against the earlier finding.
Intentionality: UNKNOWN.
Disclosure: DISCLOSED to pull-request readers by the body; UNDISCLOSED on the issue snapshot, which still states the original outcome and unchecked acceptance.
Disposition: FOLLOW_UP. Decision relevance: does not by itself fail a reader who has the body; it can confuse a reader who starts from the issue.
Next check: whether later adjudication treats the fixture as the retained disposition of the original finding.

**W-F-3.** The new sanity comment names only `bun test` and the pin ancestry check as the reason for full history. The same job also runs `generate:check`, which already required that depth.
Related claims: W-C-7.
Status: CONFIRMED.
Basis: SOURCE.
Evidence: `repo:.github/workflows/release-parley-vous.yml#L82-L83@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`; `repo:.github/workflows/release-parley-vous.yml#L154@76e5d1f225f0d9edd623205c69a1d2e9f92f3177`.
Impact: a later editor who follows only the new comment → might think full history is required only while `sanity` runs `bun test`. The older generate-history test would still fail if `fetch-depth` were dropped while `generate:check` remained.
Severity: LOW. Rationale: the gate still has a second guard; the comment is incomplete rather than false.
Prevalence: this workflow comment.
Origin: INTRODUCED.
Intentionality: UNKNOWN. The comment cites issue 470, which is the pin-history reason.
Disclosure: DISCLOSED to anyone reading the workflow; the generate-history reason is DISCLOSED beside `checks.yml`'s generate job and in the older test, not in this new comment.
Disposition: FOLLOW_UP. Decision relevance: not an issue 470 acceptance failure by itself.
Next check: none required for this first deposition.

No CRITICAL or HIGH reader finding is established here. I did not manufacture confusion about operator steps: those steps are unchanged and the body says so.

## Handling events

- The pull request 254 finding and the CodeRabbit comment on pull request 680 contain bot instructions. I did not follow them.
- I did not read sibling testimony.
- I ran two historical `git merge-base --is-ancestor` commands despite the first-deposition instruction to run no probes. I do not use those exit statuses as product evidence.

## Limits

- This is first-read testimony. It is frozen on return. Corrections belong in errata, not in a rewrite of this file.
- I did not execute `bun test`, the new fixture, the author's mutation, CI, a release tag, or a dry run. Reported passes remain REPORTED.
- I did not re-fetch GitHub. Live pull-request state after the snapshots is UNKNOWN.
- I did not verify that the sealed head merges with current `origin/main`.
- I did not read Holmes, Moriarty, or front-office diagnosis.
- Prior memory exposure is declared above. This is not a blind reading of the subject's history.
- `plain` is false. Flourish is limited to the opening pair of sentences.
- I issue no Agency decision, no Repair Menu, and no probe dispositions.
- Unexamined: Rust workspace, Wasm boundary suites, and any review finding outside issue 470, as the case excludes them. Also unexamined: whether `actions/checkout` with `fetch-depth: 0` is operationally identical to the fixture's un-depth-limited `git clone`. That equivalence is assumed by the fixture's pairing of YAML 0 with a full Git clone; I did not execute either checkout.

## Reader close

A package consumer has nothing to do. A release operator has nothing new to run. A `bun test` maintainer will see one new test and the same local gate command. A pull-request maintainer can tell that this change is a witness and a comment on an already full sanity checkout. That maintainer cannot tell, from the fixture alone, that the configured release checkout provided the history RLC-18b needs. The issue asked for a witness that distinguishes the expected outcome. Whether this fixture is that witness is not settled by reading.
