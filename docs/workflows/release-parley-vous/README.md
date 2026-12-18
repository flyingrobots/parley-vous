# Releasing parley-vous

How a version of `parley-vous` reaches npm. This is a contributor operation; what the package does
is in [its README](../../../packages/parley-vous/README.md) and the references of
[its writer](../../topics/parley-emit/README.md) and [its reader](../../topics/parley-read/README.md).
`parley-vous` is the writer and the reader that were released as `@flyingrobots/parley-emit` and
`@flyingrobots/parley-read` (flyingrobots/parley-vous#216); their releases are under
[The former packages](#the-former-packages).

## The order

1. Record the changes under a heading for the new version in `packages/parley-vous/CHANGELOG.md`, above
   "The former packages": `## [X.Y.Z] — unreleased` while the version is pending (a pull request that moves the version before anyone has chosen the day uses it), and `## [X.Y.Z] — YYYY-MM-DD`, dated with the release day, in the pull request that prepares the release. The changelog test accepts either form for the manifest's version and no pending heading for any other; a tag is refused while the heading is pending (the `sanity` job and the gate both check it). Note the release in the root `CHANGELOG.md`. A package release
   publishes no schema version (spec §4.5); the shipped schemas are the top-level files in
   `schemas/`, and the released snapshots of any other version, at the commit pinned in
   `src/schemas.ts`, so run `bun run sync-schemas` there first if they moved.
2. Set `version` in `packages/parley-vous/package.json` to the same number. The first release is
   `0.1.0`, the version the package starts at.
3. Merge that through a pull request; the checks workflow must be green.
4. Run the gate on `main` at the merge commit: `bun run release-gate -- parley-vous`
   ([below](#before-the-tag-the-gate)).
5. Only once it exits `0`, tag the merge commit on `main` as `parley-vous-vX.Y.Z` and push the tag.

## Before the tag: the gate

A pushed tag cannot be taken back, and the workflow starts from one. So the same gate the workflow
runs is run first by the person tagging, on `main` at the merge commit, with a clean tree:

```bash
bun run release-gate -- parley-vous
```

**Push the tag only after it exits `0`.** Exit `1` means refused: its last line, `gate.result`,
names the schema identities that block the release, and each `release.refusal` and `gate.refusal`
line says why. What it checks is in
[Releasing the spec and its schemas](../release-spec/README.md#the-release-gate).

The gate invokes the Bun bundler directly to build the Node writer before packing and stages the
pinned WebAssembly core (`core/parley-vous.wasm`, verified against `core/identity.json`). Because
`core/identity.json` pins the Linux CI build's SHA-256 (macOS and Linux compilations produce
different bytes), supply the matching Linux `parley_vous_wasm.wasm` from the `cargo` CI job in
`PARLEY_VOUS_WASM_MODULE` when running the gate from a non-Linux machine, and build or download the
platform native directory bindings (`native/darwin-arm64.node*`, `native/linux-x64.node*`) before
packing a distributable tarball. For a local smoke artifact, run
`PARLEY_VOUS_WASM_MODULE=/path/to/parley_vous_wasm.wasm bun run build:package` in the package
directory and then `npm pack --ignore-scripts --workspace parley-vous` from the repository root.
The packed Node 22 CI job follows these steps and runs the installed writer export in a clean
consumer.

To see the workflow itself work on a runner before the tag exists, start it by hand as a
[dry run](../release-spec/README.md#the-dry-run-of-a-release-workflow):
`gh workflow run release-parley-vous.yml --ref main`. It makes nothing public.

## What the tag starts

The tag starts `.github/workflows/release-parley-vous.yml`, which:

| Job | Does |
| --- | --- |
| `core-build` | On `ubuntu-latest`, installs the pinned Rust toolchain and compiles `parley_vous_wasm.wasm` with `--locked --profile wasm`, uploading it for `sanity` and `gate` |
| `directory-build` | On `ubuntu-latest` and `macos-latest`, compiles the Node-API directory binding (`native/linux-x64.node*` and `native/darwin-arm64.node*`) with `node scripts/build-native-filesystem.mjs`, uploading both targets for `sanity` and `gate` |
| `sanity` | Downloads the built Wasm core and native bindings, stages `core/parley-vous.wasm` against `core/identity.json`, refuses a tag whose version differs from `package.json` or whose changelog heading is missing or still pending (`— unreleased`: a dated heading is what says the version was cut); checks the manifest fields; runs `bun test`, `bun run check`, `bun run typecheck`, and `bun run generate:check`, which needs Docker and builds the hermetic image of `spec/generate/Dockerfile` again and fails if the committed schemas or bundle differ from what it writes; refuses a stale `src/schemas.ts`; dry-runs the pack; fails if `npm publish --dry-run` reports that it would rewrite or remove anything in the manifest |
| `gate` | Downloads the built Wasm core and both native bindings, packs the tarball **once**, and runs the [release gate](../release-spec/README.md#the-release-gate) on that file: `bun run release-gate -- parley-vous --tag <the tag> --out <dir>`. That is the `publication` phase of the release-eligibility check on the tarball, with the frozen-since reference set to the previous `parley-vous-v` tag; the tag, the dated changelog heading, the commit being on `main` and the tree being clean; the manifest inside the tarball being the repository's, with no `workspace:` range; and the bundled Wasm core verified against `core/identity.json` and `generated/manifest.json`. It writes the release report, prints it in the job summary, and only then uploads the tarball, `SHA256SUMS` and the report as a workflow artifact |
| `release` | Downloads that artifact, compares the tarball's SHA-256 with the gate job's output, and creates the GitHub release named after the tag, with the changelog section as notes and the tarball, `SHA256SUMS` and `release-report.json` attached. It packs nothing |
| `publish` | In the `npm` environment, with no checkout: downloads the same artifact, compares the digest again, and stages **that file** with `npm stage publish <tarball> --access public --provenance` through npm's trusted publishing; no token lives in the repository. Nothing is installable yet |

Each job needs the one before it, so when the gate refuses, no GitHub release is created and
nothing is staged. `scripts/release.test.ts` holds that shape on every pull request, and
`scripts/release-gate.test.ts` runs the gate job's own steps on a fixture that bundles a draft
schema: the gate step fails, the report is printed, and the upload does not run.

## What the owner approves

**A release ends with the owner's approval.** The trusted publisher is allowed to stage and nothing
else, so a workflow cannot put code in front of users on its own. What is approved is an identified
file, not a version number:

1. Open the GitHub release for the tag and read `release-report.json` (the `gate` job's summary
   prints the same document). It names the package and version, the source commit and tree, the
   spec release, every bundled schema with the digest of its released snapshot, the gate's result,
   and the tarball's digests: `artifact.sha256`, `artifact.sha1` (what npm prints as
   `shasum`) and `artifact.integrity`. The `publish` job's summary repeats those three and shows
   what npm printed when it staged.
2. Find the staged version and download what npm holds:

   ```bash
   npm stage list parley-vous
   npm stage download <stage-id>
   shasum -a 256 <the downloaded tarball>
   ```

   The digest must be the report's `artifact.sha256`, which is also the digest in `SHA256SUMS` and
   of the tarball on the GitHub release. If it is not, reject the stage (`npm stage reject
   <stage-id>`) and do not approve.
3. Approve with a one-time password, or on the package's **Staged Packages** tab on npmjs.com:

   ```bash
   npm stage approve <stage-id>
   ```

These commands need an interactive login and cannot be run from CI.

**Step 2 is the owner's because the workflow cannot do it.** `npm stage publish` accepts a tarball
path and sends that file's bytes: with npm 12.2.3, `npm stage publish <tarball> --dry-run` from an
empty directory reported the `shasum` and `integrity` of the file it was given, so the job stages
the checked tarball and repacks nothing. But the token the job gets by OIDC can run
`npm stage publish` and no other `stage` subcommand (`npm help stage`: "Shortlived tokens cannot
run npm stage subcommands"), so the job cannot list, view or download what it staged, and cannot
record the stage id in the report. The comparison after staging is made by a person with a login.
What `npm stage download` and `npm stage view` print was not exercised when this was written:
they need a staged package and a login. If `npm stage view <stage-id>` shows a `shasum` or an
`integrity`, those are the report's `artifact.sha1` and `artifact.integrity`.

## After the approval: users of older versions

If this version fixes a privacy defect that a published version has, publish the security
advisory and deprecate the affected versions once this one is on npm
([telling users of a published version](../release-review/README.md#telling-users-of-a-published-version)).

## What the workflow cannot verify

These protections are real only if the settings behind them are what this page says. The workflow
has no way to read them, so they are limits, not guarantees:

- **The `npm` environment's required reviewers.** The `publish` job runs in the GitHub environment
  `npm`. Whether that environment requires a reviewer, and who, is a repository setting. If it
  requires none, `publish` runs as soon as `release` succeeds.
- **Tag protection.** Anyone who can push a tag matching `parley-vous-v*` starts this workflow. The gate
  refuses a commit that is not on `main` and a tag that is not the version's, but whether tags can
  be created, moved or deleted, and by whom, is a repository ruleset the workflow cannot verify.
  A tag moved after a release would not change the released artifact; it would make the tag lie.
- **What the trusted publisher allows.** This page says the publisher on npmjs.com allows
  `npm stage publish` only. If **Allow `npm publish`** were checked there, a workflow change could
  publish without approval. The setting is on npmjs.com and the workflow cannot verify it; the
  workflow's own text never runs `npm publish`, and `scripts/release.test.ts` holds that.
- **The checks on `main`.** The gate compares released snapshots with the previous release tag and
  with the baseline. It does not know whether the `checks` workflow was required and green for
  every pull request merged since.
- **The approval itself.** Nothing verifies that the owner made the comparison in step 2 before
  approving.

## Re-running

A job that failed is re-run with **Re-run failed jobs**, which keeps the `gate` job's artifact, so
`release` and `publish` use the tarball that was judged. **Re-run all jobs** packs again; if the
GitHub release already exists, `release` then compares the new tarball with the one the release
carries, byte for byte, and fails on a difference rather than replacing it.

## One-time setup: the first publish is manual

npm attaches a trusted publisher to a package that already exists, so **the first version of a new
package is published by hand by the owner, with a one-time password**, as
`@flyingrobots/parley-emit` 0.1.0 and `@flyingrobots/parley-read` 0.1.0 were. `parley-vous` does
not exist on npm yet, so until the owner does this the `publish` job of its first tag fails with a
404 from the registry, and that failure is expected: the GitHub release exists and carries the
tarball. Publishing is flyingrobots/parley-vous#224.

Download the gate-verified tarball and `SHA256SUMS` from the GitHub release (which carries both
the Linux-pinned Wasm core and the `darwin-arm64` and `linux-x64` native directory bindings),
verify its digest, and publish that exact file:

```bash
gh release download parley-vous-v0.1.0 --pattern 'parley-vous-0.1.0.tgz' --pattern 'SHA256SUMS'
shasum -a 256 -c SHA256SUMS
npm publish ./parley-vous-0.1.0.tgz --access public --otp <code from the authenticator>
```

Then, on npmjs.com, in the settings of `parley-vous`, add a trusted publisher with:

| Field | Value |
| --- | --- |
| Publisher | GitHub Actions |
| Owner | `flyingrobots` |
| Repository | `parley-vous` |
| Workflow | `release-parley-vous.yml` |
| Environment | `npm` |
| Allow `npm publish` | unchecked |
| Allow `npm dist-tag` | unchecked |

_Table 1. The trusted publisher for `parley-vous`. Both boxes unchecked: it may run `npm stage
publish` and nothing else._

The repository has a GitHub environment named `npm`. A workflow that runs `npm publish` against
the publisher is refused with `OIDC permission denied for this action`. Neither setting can be read
by the workflow ([what the workflow cannot verify](#what-the-workflow-cannot-verify)). Every later
tag is staged by the workflow with provenance and approved by the owner. A manual publish carries
no provenance statement; that is the one version without it.

## The former packages

`@flyingrobots/parley-emit` was released by tags `parley-emit-vX.Y.Z` through
`release-parley-emit.yml`, and `@flyingrobots/parley-read` by tags `parley-read-vX.Y.Z` through
`release-parley-read.yml`, which also proved the packed reader against the writer from npm
(`--consumer`, `scripts/clean-consumer.ts`). Both workflows are gone; their tags and GitHub releases
stay. The last releases were `@flyingrobots/parley-emit` 0.4.0 and `@flyingrobots/parley-read`
0.2.0. Their 0.5.0 and 0.3.0, recorded in
[the changelog](../../../packages/parley-vous/CHANGELOG.md#the-former-packages), were never tagged
or published; their changes are in `parley-vous`. Deprecating them on npm is
flyingrobots/parley-vous#225.

`@flyingrobots/parley-emit` 0.1.0 (2026-11-22) was published by hand before its workflow existed.
0.2.0, 0.2.1 and 0.2.2 were tagged and released on GitHub but never reached npm: their workflow
ran `npm publish`, which the trusted publisher refuses. 0.2.3 stopped at `sanity`, which lacked the
pinned Wesley. 0.2.4 was the first version staged. 0.3.0 was staged and npm does not list it;
0.4.0 supersedes it.
