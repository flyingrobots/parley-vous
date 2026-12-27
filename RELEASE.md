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
workflows `release-parley-vous.yml` and `release-parley-emit-py.yml` have been retired). A single
tag `vX.Y.Z` on `main` builds each artifact once, records SHA-256 digests in `artifacts.json`,
gates publication behind the protected `release` environment on GitHub-hosted `ubuntu-latest`
runners (required because npm excludes self-hosted runners from trusted publishing), publishes all
four surfaces in order (`parley-vous`, `parley-vous-py`, `parley-vous-core`, then `parley-vous`
after verifying `parley-vous-core`), emits per-surface receipts under `receipts/<id>.json`, and
emits `verdict.json` (`status: "complete"`) only after independently verifying every published
surface.

## After merge

- Before pushing any `vX.Y.Z` tag, run the lockstep check and package release gates on `main` at the merge commit, with a clean tree: `bun run release-gate -- check-lockstep --version X.Y.Z --require-publishable`, `bun run release-gate -- parley-vous`, and `bun run release-gate -- parley-vous-py`. Push the tag only after each exits `0`; if any exits `1`, read its blocking output and push nothing.
- If the merged change aligned all four public surfaces at `X.Y.Z` and cut a dated heading in the root `CHANGELOG.md`, tag the merge commit on `main` as `vX.Y.Z` and push the tag; `.github/workflows/release-lockstep.yml` builds, gates, publishes, verifies, and creates the GitHub release.
- After pushing a `vX.Y.Z` tag, confirm the workflow's `gate`, `build-core`, `build-directories`, `build-npm`, `build-python`, `build-crates`, `publish`, `verify`, and `github-release` jobs all succeeded, and inspect the attached `artifacts.json`, `receipts/*.json`, and `verdict.json` (`status: "complete"`). On a partial failure, re-run failed jobs against the same approved artifacts; `scripts/lockstep-publish.ts` skips already-published surfaces only when the observed registry digest matches `artifacts.json` and fails closed on any discrepancy.
- If the merged change cut a dated heading in the root `CHANGELOG.md`, it released the schemas that entry names: confirm each one's snapshot is under `schemas/released/<id>/<version>.schema.json` on `main`, and tell the consumers that vendor the writers (flyingrobots/taskalisk, flyingrobots/footprint) which versions they can now pin.
