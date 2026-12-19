> *Watson laid the topic page beside the rustdoc and read both aloud.* “The page now tells me when the run receives the failure, and when the location stays with the load. The struct comment still says those defects belong to no bundle.”

## Open findings

No finding requires a repair of this change.

### F-1 · LOW · FOLLOW_UP · stale `Load::defects` rustdoc

`Load::defects` is still documented as “Defects that belong to no bundle.” After this change, and already for a receipt that failed while being read, a named `receipt.unreadable` is also in the run’s bundle when a readable source names that run. `docs/topics/parley-read/core-bundles.md` now states that overlap. A caller who reads only the rustdoc can still take the lists as disjoint.

Proposed repair: rewrite the rustdoc to match the topic page. Scope FOLLOW_UP.

### F-2 · INFORMATIONAL · FOLLOW_UP · Table 1 omits receipt unreadability

Table 1’s `defects` row still lists quarantined lines, fragments, disagreements and sidecars. Later sections record that an unreadable receipt refuses the fold. Scope FOLLOW_UP.

## Checks

- Named location-stage `receipt.unreadable` reaches the run when another readable source names it: SUPPORTED, executed.
- The same failure stays in `Load::defects` and builds no bundle when no readable source names the run: SUPPORTED, executed.
- A location that cannot be listed names no run and stays load-only: SUPPORTED, executed.
- Removing the new attribution call makes the first fixture fail with `foldable() == true`: executed scratch mutant.
- `core-bundles.md` and the Unreleased changelog entry state both outcomes: SUPPORTED, source.
- `packages/parley-vous/core/identity.json` `coreSha256` equals SHA-256 of the Linux CI `parley-vous-core-wasm` artifact from run 50468356360 on this head: `b2c65696b59f31482af884633ca73a5d207718af81a97f2b4dd3cedcc8c7703a`.
- Current `origin/main` is `d930bed09d0ff04d64b7b2670d5402d995692472`. Merge-base remains `0507d440ae680ef42aba9169544f0288f15a2a97`. `git merge-tree` with current main exited 0.

Coverage limits: sequential self-check; TypeScript reader not re-run; full local `bun test` not re-run; CI green is reported.

## Batched follow-ups

- F-1 rustdoc
- F-2 Table 1
