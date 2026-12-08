# Draft issue: release-check fixtures fail when Git signs tags by default

Status: **filed as [#537](https://github.com/flyingrobots/parley-vous/issues/537)** on 2026-12-08, with the three amendments of the owner's round 3 ruling R2 (the expected behaviour narrowed to `tag.gpgsign`; the lightweight-tag assertion; isolated configuration, the full gate and read call paths in the Definition of Done). It is independent of RFC 0001 and belongs to no Observer Geometry milestone; it was found while running the gate on this branch. The text below the line is the issue as filed, with `.id` shown as it was before GitHub assigned the number.

The text below the line is the issue, from the repository's Bug template. Labels: `lane:inbox`, `type:bug`.

---

**Title:** Release-check and release-gate fixtures fail when the user's Git config signs tags

```yaml
.dag: issue-dag/2
.id: flyingrobots/parley-vous#NEW
.kind: task
.type: bug
.blocked_by: []
.size_hours: 1
```

# Bug

```text
You are the engineer for this issue. Read all sections of this issue.
Do not start a fix before section 2f (Diagnosis) is complete.
Reproduce the symptom in section 2c. Record the cause in section 2f.
Write a regression test. Make sure that it fails before the fix.
Fix the cause. Make sure that the test passes after the fix.
Do not change items that section 4 puts out of scope.
Run bun test for all checks. Do not use --no-verify.
Read AGENTS.md and the project's code conventions before you change code.
Open a draft pull request. Link this issue. Write progress comments on the pull request.
Make the pull request ready only when all items in the Definition of Done are true and CI passes.
```

## 1. Background Context

`scripts/release-check.test.ts` and `scripts/release-gate.test.ts` build throwaway Git repositories in a temporary directory and tag commits in them, through the `git` helper in `scripts/release-fixtures.ts`. The helper passes `-c commit.gpgsign=false` so that a developer's signing configuration does not reach the fixtures. It passes nothing for tags.

## 2. Observed

On a machine whose global Git config has `tag.gpgsign true`, `bun test` fails five tests in those two files. Each failure is the helper's own error:

```text
git -c user.name=fixture -c user.email=fixture@example.invalid -c commit.gpgsign=false -c core.hooksPath=/dev/null tag spec-v0.2.0 <sha> … exited 128: fatal: no tag message?
```

With `tag.gpgsign` on, `git tag <name>` makes a signed, annotated tag, which needs a message, and none is given.

## 2b. Expected

Synthetic fixture tag creation is independent of the contributor's `tag.gpgsign` setting and produces the intended lightweight tags.

## 2c. Reproduction

At `origin/main` `e0551efa`, on 2026-12-07:

```sh
git config --global --get tag.gpgsign   # true
bun test ./scripts/release-check.test.ts ./scripts/release-gate.test.ts
#  57 pass, 5 fail

GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=tag.gpgsign GIT_CONFIG_VALUE_0=false \
  bun test ./scripts/release-check.test.ts ./scripts/release-gate.test.ts
#  78 pass, 0 fail
```

The first run counts 62 tests and the second 78: one failure is in a setup step (`template-drafts`), so the tests that depend on it do not run.

The failing tests: RLC-26, RLC-29, RLC-30 and RLC-31 in `release-check.test.ts`, and the setup of `release-gate.test.ts`.

## 2d. Blast radius

Any contributor whose Git config sets `tag.gpgsign true`: observed on one machine. CI is not affected, since its runners have no such setting. Since the fixtures first tagged a commit. Downstream: `bun test` is the repository's gate and the pre-push hook, so such a contributor cannot push without overriding their configuration for the run.

## 2e. Hypothesis

The helper overrides commit signing and not tag signing. The observation that would kill it: the five tests still failing with `tag.gpgsign` forced off. They pass (section 2c).

## 2f. Diagnosis

Empty at filing, as the template requires. The reproduction in section 2c is consistent with the hypothesis and is offered as evidence, not as the diagnosis.

## 3. Prerequisites

- [ ] None.

## 4. Scope

In:

- The `git` helper in `scripts/release-fixtures.ts`: add `-c tag.gpgsign=false` beside the existing `-c commit.gpgsign=false`. The helper is used only to build the synthetic repositories these tests create in a temporary directory.
- A regression test that runs a fixture tag with `tag.gpgsign` forced **on** through the environment of the test process alone (`GIT_CONFIG_COUNT`), fails before the change and passes after it. Passing the command is not enough: the test also asserts that the tag is lightweight. For a fixture tag on a commit, `git cat-file -t "refs/tags/$tag"` prints `commit`; an annotated tag would print `tag`.

Out:

- Any signing of real release tags. No release workflow, `scripts/release-check.ts` or `scripts/release-gate.ts` code path that reads or creates a tag in the real repository changes.
- The contributor's global or repository Git configuration. Nothing is written to either.
- Any other Git setting that might reach the fixtures (for example `gpg.format`, `tag.forceSignAnnotated`); a separate issue if one is found to matter.

## 5. Why now

The gate fails on a clean checkout for a contributor with a common, security-minded setting, and the failure reads like a release-eligibility defect.

## 6. Risks

Low. The override applies only to commands the helper runs inside directories the tests create. The risk to guard against is the override spreading to code that touches real tags; the scope above forbids it, and a reviewer should check that the helper has no caller outside the two test files and their fixtures.

## 7. Definition of Done

- A regression test that fails before the fix and passes after it, and asserts that each fixture tag it makes is lightweight (`git cat-file -t` on the tag's ref prints `commit`).
- The signing settings are set in the test process's own environment. Nothing is read from or written to the contributor's global or repository Git configuration.
- `bun test ./scripts/release-check.test.ts ./scripts/release-gate.test.ts` passes with `tag.gpgsign` forced on and with it forced off.
- The full repository gate passes: `bun test`, `bun run check` and `bun run typecheck`.
- The helper's callers and call paths are read and listed in the pull request, showing that `release-fixtures.ts`'s `git` helper runs only inside directories the tests create. A `grep` result alone is not the evidence.
- No release workflow and no code path that reads or creates a real tag changes.

## 8. Stakeholders

The owner; any contributor who signs tags.

## 9. Related Issues

None known.
