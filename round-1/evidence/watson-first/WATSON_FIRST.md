# Watson — first deposition

Phase: first deposition. Prior exposure: this reviewer had already opened the pull request, issue, and worktree identity before this pass. Fresh-context blindness was not available. The reading below is a labeled sequential first-read, not a blind study.

Audience: a maintainer deciding whether the core reader now attributes named location-stage receipt failures; a caller of `load_receipts`; an operator reading `core-bundles.md`.

Material available: the pull request title and body, issue 452 as data, the diff against merge-base `0507d440ae680ef42aba9169544f0288f15a2a97`, `docs/topics/parley-read/core-bundles.md`, `CHANGELOG.md`, `crates/parley-vous-core/src/read/load.rs`, and the three new tests.

## Maintainer

I can tell what the change claims to do. The old load copied location problems into `Load::defects` and attributed only a failure found while reading. The new function `attribute_located_receipts` also gives a named `receipt.unreadable` from location to the run. The three fixtures name the three outcomes I would want: another readable source, no readable source, and a list failure that names no run.

I would still ask whether the public `Load::defects` comment was updated. The struct comment still says those defects belong to no bundle.

## Caller

From `core-bundles.md` I can tell that every unreadable receipt is in `Load::defects`, that a named receipt failure also appears in the run's bundle only when a readable source names the run, and that walking the bundles misses the failure when no bundle is built. I can also tell that a location failure with no run stays load-only.

If I read only the rustdoc on `Load::defects`, I would think an unreadable receipt belongs to no bundle. That is no longer what the topic page says.

## Operator

The changelog entry under Unreleased, Fixed in the core, states the same three outcomes and points at `core-bundles.md`. I know this is a reader behavior fix, not a schema move.

## Limits

This deposition did not run tests. It does not judge the Wasm pin.

W-C-1: The topic page and changelog document both a known run receiving a receipt failure and an unresolved location remaining load-only. Assessment deferred to evidence.
W-F-1: `Load::defects` rustdoc still says the defects belong to no bundle.
