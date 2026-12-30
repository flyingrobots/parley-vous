# Releasing parley

What to do once a pull request has merged to `main`. footprint reads this file and quotes the list
below back in the **After merge** section of its report, so each step stays a top-level list item
under the heading, and each says when it applies: a merge that moved no version is not a release,
and nothing below applies to it. How a release of the spec and its schemas works is in
[`docs/topics/release`](docs/topics/release/README.md); and the adopted FlyingRobots Engineering
Standard profiles, §4.2 JSR ruling, and local exceptions are in
[`docs/topics/release/engineering-standard.md`](docs/topics/release/engineering-standard.md).

## The rule every release is held to

A stable Parley distribution MUST NOT embed, advertise, or emit a repository-owned protocol schema
identity unless that exact `(id, version)` has been released and resolves to its frozen
definition. Release checks MUST inspect the distributable artifact, and publication MUST be bound
to the checked candidate. The release gate decides it for one package at one commit:
`bun run release-gate -- <package>` builds the package's artifact once, runs the `publication`
phase of the release-eligibility check on that file against the package's previous release tag,
and names the schema identities that block it. **A tag is pushed only after the gate exits `0`**: a
pushed tag cannot be taken back, and `.github/workflows/release-lockstep.yml` runs the same gate
before it publishes anything. The gate, the checker's phases, and how schema versions are released
in two commits and a merge commit, are in
[`docs/workflows/release-spec`](docs/workflows/release-spec/README.md).

## Single lockstep release workflow

`.github/workflows/release-lockstep.yml` is the single release workflow (legacy per-package
workflows `release-parley-vous.yml` and `release-parley-emit-py.yml` have been retired), paired with
`.github/workflows/upload-release-evidence.yml` for uploading independently reviewed release
evidence artifacts. A lockstep release at `vX.Y.Z` on `main` builds each artifact once (or reuses
verified pre-built candidate artifacts via `candidate_run_id`), records SHA-256 digests in
`artifacts.json`, validates the independently reviewed `release-evidence.json` in `evidence` (never
fabricating passing cells or findings), gates publication behind the protected `release` environment
on GitHub-hosted `ubuntu-latest` runners (required because npm excludes self-hosted runners from
trusted publishing), publishes all five surfaces in order (`parley-vous` staged on npm for 2FA
approval, `parley-vous` on PyPI, `parley-vous-core` confirmed live and in the crates.io sparse index
before `parley-vous`, and `wesley-parley-vous` on crates.io), emits per-surface receipts under
`receipts/<id>.json` and a `$GITHUB_STEP_SUMMARY` digest table, and emits `verdict.json`
(`status: "complete"`) only after independently verifying every published surface. Because npm
trusted publishing stages `parley-vous` for manual 2FA approval, Run 1 exits cleanly after staging
npm and publishing PyPI and crates.io (uploading `lockstep-meta` receipts and skipping `verify` /
`github-release`), and Run 2 resumes with `resume_run_id` after 2FA approval to verify all five
surfaces and create the GitHub release.

## After merge

- Before cutting any `vX.Y.Z` release, run the lockstep check and package release gates on `main` at the merge commit, with a clean tree: `bun run release-gate -- check-lockstep --version X.Y.Z --require-publishable`, `bun run release-gate -- parley-vous`, and `bun run release-gate -- parley-vous-py`. Push the tag only after each exits `0`; if any exits `1`, read its blocking output and push nothing.
- If the merged change aligned all five public surfaces (`parley-vous` npm, `parley-vous` PyPI, `parley-vous-core`, `parley-vous`, and `wesley-parley-vous` on crates.io) at `X.Y.Z` and cut a dated heading in the root `CHANGELOG.md`, run `.github/workflows/release-lockstep.yml` with `dry_run: true` at the candidate commit `C` (recording candidate run ID `CAND_ID` and the five artifact SHA-256 digests), upload the independently reviewed `release-evidence.json` via `.github/workflows/upload-release-evidence.yml` (recording evidence run ID `EVID_ID`), tag `C` as `vX.Y.Z` and push the tag, then dispatch `.github/workflows/release-lockstep.yml` at `vX.Y.Z` with `dry_run: false`, `candidate_run_id: CAND_ID`, and `evidence_run_id: EVID_ID` (a bare `vX.Y.Z` tag push fails closed in `evidence` unless `release-evidence/vX.Y.Z.json` is already present in the checkout).
- After dispatching the live `vX.Y.Z` release (Run 1, recording run ID `PUB_RUN_1`), approve the staged `parley-vous` release in npm with 2FA (Run 1 stages `npm-parley-vous`, publishes PyPI and the three crates.io packages, uploads `lockstep-meta` receipts, emits the digest summary, and skips `verify`/`github-release` while npm is staged). Then dispatch `.github/workflows/release-lockstep.yml` again at `vX.Y.Z` with `dry_run: false`, `candidate_run_id: CAND_ID`, `evidence_run_id: EVID_ID`, and `resume_run_id: PUB_RUN_1` so `publish` restores the prior receipts, verifies all five live surfaces (skipping already-published surfaces only when the observed registry digest matches `artifacts.json` and failing closed on any discrepancy), and hands off to `verify` and `github-release`. Confirm `gate`, `build-npm`, `build-python`, `build-crates`, `evidence`, `publish`, `verify`, and `github-release` all succeeded, and inspect the attached `artifacts.json`, `receipts/*.json`, and `verdict.json` (`status: "complete"`). On any partial failure, re-dispatch with `resume_run_id` set to the failed run's ID against the same approved `candidate_run_id` and `evidence_run_id`.
- If the merged change cut a dated heading in the root `CHANGELOG.md`, it released the schemas that entry names: confirm each one's snapshot is under `schemas/released/<id>/<version>.schema.json` on `main`, and tell the consumers that vendor the writers (flyingrobots/taskalisk, flyingrobots/footprint) which versions they can now pin.
