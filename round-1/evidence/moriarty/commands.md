# Moriarty commands

- Ajv probe against `schemas/parley-vous.receipt.head.schema.json` and `schemas/parley-vous.receipt.inputs.schema.json`. Output: `ajv-probe.json`.
- TypeScript `validator()` probe. Output: `reader-validate-probe.json`. First import failure retained in `validate-import.stderr` if present.
- `checkRecord` probe. Output: `checkrecord-probe.json`.
- Second exclusive directive: first `git archive` scratch failed with `generate.released_baseline_unresolved` (`generate-second-exclusive.stdout`). Retry in `git worktree add --detach` succeeded at proving generator refusal (`generate-second-exclusive-worktree.stderr`): `Duplicate non-repeatable directive '@parley_vous_exclusive'`.
