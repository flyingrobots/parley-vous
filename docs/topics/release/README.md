# Releases

What a release of this repository is. The product is the spec, so its releases are the spec's and
its schemas'; the libraries release on their own. How to cut one is in the workflow pages linked
below, and what to do once it has merged is in [`RELEASE.md`](../../../RELEASE.md). Its
[test plan](test-plan.md) is the contract ledger, and its adopted FlyingRobots Engineering Standard
profiles, §4.2 TypeScript channel ruling, and §8 local exceptions are recorded in
[engineering-standard.md](engineering-standard.md).

## Three versions, three tracks

| What | Version lives in | Released by | Published to |
| --- | --- | --- | --- |
| The spec and its message schemas | the spec's status line; each schema's `$id` and `_schema` | a dated heading in the root `CHANGELOG.md`, naming every schema version it releases | this repository: `schemas/released/<id>/<version>.schema.json` |
| `parley-vous`, the writer and the reader | `packages/parley-vous/package.json` | the tag `parley-vous-vX.Y.Z` ([how](../../workflows/release-parley-vous/README.md)) | npm, with provenance after the first, manual publish |
| `parley_emit.py` | `__version__` in the file and its `package.json` | the tag `parley-vous-py-vX.Y.Z` ([how](../../workflows/release-parley-vous-py/README.md)), whose workflow creates a GitHub release carrying its SHA-256 | nowhere: a tool vendors the file and pins its digest |

None of these numbers is another's. A package release publishes no schema version, and a schema
release moves no package version (spec §4.4, §4.5).

## A released schema is immutable

A schema version named by a dated root changelog entry is released (spec §4.5). Its bytes are
snapshotted at `schemas/released/<id>/<version>.schema.json` (§4.6) and frozen byte for byte, and
the top-level file `schemas/<id>.schema.json` may hold a released version only when it states
the snapshot's JSON value (rule (A) of §4.5: member order, whitespace, string escapes and how a
number is written are free; array order and every value are not). The
first change after a release, a description included, moves the top-level file to a new version; that version is a draft, recorded
under `## [Unreleased]`, and may change in place until the next release snapshots it.

The loader every check uses (`scripts/check-examples.ts`, `loadSchemas`) refuses two files that
claim one pair with different JSON values, and `scripts/schemas.test.ts` refuses a top-level version
that is neither snapshotted nor named under `Unreleased`. Those tree-local checks compare only the
candidate tree with itself, so editing the top-level file alone without moving its version fails
`bun test`, while a same-version edit applied to both the top-level file and its snapshot agrees
with itself there. The loader, `scripts/schemas.test.ts` and the release-eligibility checker
compare JSON values through one module, `scripts/json-value.ts`.

The repository's checks read every number in a schema exactly, by the rules in
[`conformance/numbers`](../../../conformance/numbers/README.md), and refuse a member name repeated
within one object, as spec §4.5 does. A schema that holds a number those rules cannot hold (a
decimal no double states, an underflow, an integer of more than 4,096 digits) is refused while it
is a draft, so it never reaches a release. That limit is the repository's, not the spec's.
A second limit is narrower and belongs to the TypeScript package: its bundle,
`packages/parley-vous/src/schemas.ts`, is written through `JSON.parse`, so it holds every number
as a double. An integer that a double does not hold exactly (`9007199254740993`, or anything past a
double's range, such as `1e400`, which it writes as `null`) passes the loader, but the bundle
carries another value, and the release-eligibility checker refuses the package with
`copy.inexact`, naming the number and what the bundle holds; syncing again cannot help. The
Python writer embeds each schema's text and carries such a number exactly. No schema holds one
today.

The first release, `0.2.0` in the root changelog, released all seventeen schemas at once.

Those tree-local checks compare the tree with itself, and they admit a draft. What protects
published snapshot bytes against a coordinated edit is the separate release-eligibility checker
(`scripts/release-check.ts`), which compares released snapshots byte for byte against an
independent baseline (`--base`, defaulting to `merge-base(HEAD, origin/main)`) and refuses a
package that carries a draft. `scripts/release-check.test.ts` runs it in `development` phase as
part of `bun test`, and its **RLC-3** regression edits a released snapshot, its top-level file and
every bundled copy together: the candidate passes when compared with `HEAD` itself, and is refused
with `snapshot.modified` in every phase against the independent baseline.

On the default branch itself, `merge-base(HEAD, origin/main)` is `HEAD`, so a coordinated edit
that has already merged passes `publication` unless `--frozen-since REF` names an earlier ancestor
of `HEAD`. That flag checks every snapshot present at `REF` for identical bytes (reporting
`snapshot.modified` or `snapshot.deleted`) without changing which releases `--base` accepts, as
exercised by **RLC-26** in `scripts/release-check.test.ts`. An older `--base` cannot stand in for
it in `publication`, because `publication` refuses releases made since `--base`.
[The release gate](../../workflows/release-spec/README.md#the-release-gate) supplies the previous
release tag of the package being released as `--frozen-since`. See
[The baseline](../../workflows/release-spec/README.md#the-baseline) and
[The frozen-since reference](../../workflows/release-spec/README.md#the-frozen-since-reference) in
[Releasing the spec and its schemas](../../workflows/release-spec/README.md).

## A package depends on a package here by range

No package here depends on another today: the reader depended on the writer by a caret range
until they became one package, `parley-vous` (flyingrobots/parley-vous#216). A package that comes
to depend on one here names a caret range that admits the version in the repository, so Bun links
the workspace copy inside the repository and an installer outside it resolves the published one. A
`workspace:` range would be published verbatim by npm and resolve nowhere. The dependency is
published first, and the gate's `--consumer` proves the packed package against it as npm serves
it.
