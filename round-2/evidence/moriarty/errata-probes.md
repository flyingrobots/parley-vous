# Probe errata (Moriarty pr-658-r2)

## E-M-1 — Incomplete Ajv format registration (2026-12-19)

**Original assertion:** `node ../probes/counterexamples.mjs` from `scratch/probes` would exercise counterexamples.

**Correction:** First runs used Node from `scratch/probes` without `ajv` on the module path, then Bun with only two custom formats. Both aborted before validation (`ERR_MODULE_NOT_FOUND` or `unknown format "parley-vous-absolute-path"`).

**Reason:** Probes must run with `cwd` = `scratch/tree` (Bun resolves workspace `ajv`) and register the same §4.7 format checkers as `scripts/runner-schemas.test.ts`.

**Evidence:** `counterexamples.stderr.txt` (first failure), successful rerun recorded in `counterexamples.stdout.json`.

**Current ruling:** M-A-3 results in `counterexamples.stdout.json` and `counterexamples-extra.stdout.json` are authoritative; the first blocked attempts are not product evidence.