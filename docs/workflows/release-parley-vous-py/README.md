# Releasing parley-vous-py

How a version of the Python `parley-vous` wheel (`packages/parley-vous-py`) is released as part of the unified lockstep release workflow. This is a contributor operation; what the Python adapter does is in [its reference](../../topics/parley-emit-py/README.md).

## The order

Follow these steps in order so every released wheel is bound to a verified core build and passes the release gate before a tag is pushed.

1. Record the changes under a heading for the new version in `packages/parley-vous-py/CHANGELOG.md`: `## [X.Y.Z] — unreleased` while pending, and `## [X.Y.Z] — YYYY-MM-DD`, dated with the release day, in the pull request that prepares the release. Note the release in the root `CHANGELOG.md`.
2. Align the lockstep version across `packages/parley-vous-py/pyproject.toml`, `packages/parley-vous/package.json`, `crates/parley-vous-core/Cargo.toml`, `crates/parley-vous/Cargo.toml`, and `crates/wesley-parley-vous/Cargo.toml` (and internal `=X.Y.Z` pins).
3. Merge that pull request to `main` with a green `checks` workflow.
4. Build the staged wheel (`bun scripts/build-py-wheel.ts --out dist`) and run the gate on `main` at the merge commit, with a clean tree:

   ```bash
   bun run release-gate -- parley-vous-py
   ```

   _Listing 1. Run the release gate for `parley-vous-py` before pushing a release tag._

5. Tag the merge commit on `main` as `vX.Y.Z` and push the tag, but only after it exits `0`. A pushed tag cannot be taken back, which is why the gate comes first. Exit `1` means refused: its last line, `gate.result`, names the schema identities that block the release.

> [!NOTE]
> **Two-run candidate-to-release evidence flow:** For a live publication (`dry_run=false`), run a dry-run candidate build (`release-lockstep.yml` with `dry_run=true`) at the tagged commit first to obtain the exact five artifact digests, upload the reviewed evidence report via `.github/workflows/upload-release-evidence.yml` (artifact `release-evidence`, root file `release-evidence.json`), and dispatch `.github/workflows/release-lockstep.yml` at `vX.Y.Z` with `dry_run=false`, `candidate_run_id=<dry-run-id>`, and `evidence_run_id=<upload-run-id>`. The workflow verifies and reuses the exact candidate artifacts and validates `report.commit == github.sha` plus all five artifact SHA-256 digests (`npm`, `pypi`, `crates-core`, `crates-main`, `crates-wesley`) via `bun run release-gate -- check-evidence`. See [RELEASE.md](../../../RELEASE.md) for the full procedure.

The `vX.Y.Z` tag starts `.github/workflows/release-lockstep.yml`, which builds, gates, publishes, and verifies all public surfaces together.

| Job | Does for the Python wheel |
| --- | --- |
| `gate` | Checks lockstep version alignment and runs `bun run generate:check` on full history. |
| `build-core` | Compiles `parley-vous-wasm` once and records its pinned SHA-256 identity. |
| `build-python` | Runs `scripts/build-py-wheel.ts` to stage `parley_vous/core/{parley-vous.wasm,identity.json}` and PEP 561 `.pyi` stubs, builds the wheel, and runs `bun run release-gate -- parley-vous-py` on that wheel. |
| `evidence` | Runs when `dry_run != true` and `publish_pypi_only != true`: collects the five verified artifacts (from the current run or `candidate_run_id`), computes `artifacts.json`, stages `release-evidence.json` from `inputs.evidence_run_id` (uploaded via `upload-release-evidence.yml`) or `inputs.evidence_report_path` / `release-evidence/vX.Y.Z.json` (failing closed if absent or if both inputs are set), and validates it against `github.sha` and all five artifact SHA-256 digests (`npm`, `pypi`, `crates-core`, `crates-main`, `crates-wesley`) via `bun run release-gate -- check-evidence`. |
| `publish` | Runs on `ubuntu-latest` behind the protected `release` environment approval gate and publishes the verified wheel to PyPI via OIDC trusted publishing. |
| `verify` / `github-release` | Confirms PyPI serves the exact recorded digest and attaches the wheel, `artifacts.json`, `receipts/*.json`, and `verdict.json` to the GitHub release. |

_Table 1. Lockstep release workflow jobs that build, gate, and publish the Python wheel._

To dry-run the workflow before cutting a tag, dispatch it with `gh workflow run release-lockstep.yml --ref main -f dry_run=true`, which builds and verifies artifacts without publishing to PyPI or creating a GitHub release.

## What a consumer pins

The wheel bundles `parley_vous/core/parley-vous.wasm` and `parley_vous/core/identity.json`, and `load_writer_bridge` / `load_reader_bridge` verify the SHA-256 digest and schema-set digests on load. The GitHub release attaches `artifacts.json` with the wheel's SHA-256 digest and `verdict.json` recording registry verification.

## What the workflow cannot verify

These limits remain outside the workflow's automated checks.

| Limit | Detail |
| --- | --- |
| Tag protection | Anyone permitted to push a `v*` tag triggers the workflow; repository rulesets controlling who can create or move tags are not verified by the workflow itself. |
| Upstream `checks` history | The gate checks the candidate commit and artifact, not whether every intermediate pull request merged to `main` had a green `checks` workflow. |
| Target consumer Python versions | Release jobs run on GitHub-hosted `ubuntu-latest`; Python 3.9 compatibility is verified by the `checks` workflow on pull requests. |

_Table 2. Boundaries that `.github/workflows/release-lockstep.yml` cannot verify automatically._

Human approval in the protected `release` environment remains required before publication to PyPI.

## After the release: users of older versions

If a release fixes a privacy defect present in an earlier published version, publish the security advisory once the new release is public and link the advisory from the release notes ([telling users of a published version](../release-review/README.md#telling-users-of-a-published-version)).
