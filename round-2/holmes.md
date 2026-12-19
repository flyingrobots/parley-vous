# Holmes

Reading basis: SOURCE inspection of the sealed worktree at `30293426c3f45ed3b59fa49619c1c5886675fa7f`, plus EXECUTED identity-suite, check, typecheck and oracle comparison recorded under `evidence/`. Prior case papers were read only after this pass began; this is not a blind pass.

## What changed since 259fd6c2

`git diff --quiet 259fd6c2 30293426 -- spec/parley-vous-v0.3.md conformance/identity scripts/identity-vectors.test.ts conformance/og/OG-14 conformance/og/OG-24 conformance/og/OG-25 conformance/og/OG-45 .gitattributes tsconfig.json conformance/README.md` exited 0. Spec blob `43870a15bd6ed252da1a4fb46ad88f2f2e1a7b4a` is the same at both heads. The CHANGELOG identity bullet is byte-identical and still says 39 hand-written receipt/artifact vectors.

The merge brought main then at `9f345ceea1267f71fc5918ce0f306a2a01fb4bb4`. The resolved conflict kept both Unreleased entries. New files include `conformance/og/OG-47/`, `schemas/parley-vous.receipt.outputs.schema.json`, runner schemas, and CLI `--human` code. Those paths are outside the identity corpus.

Current `origin/main` is `0507d440ae680ef42aba9169544f0288f15a2a97`. The range `9f345cee..0507d440` adds only OG-58 fixtures and `scripts/og-58.test.ts`. It does not touch `spec/parley-vous-v0.3.md`, `docs/rfc/0001-contracts.md`, `conformance/identity/`, `scripts/identity-vectors.test.ts`, or `CHANGELOG.md`. `git merge-tree` of HEAD with `0507d440` produced no conflict markers.

## Claims

H-C-1. Spec §2.4 and §2.5 still state the three domains, framing grammar with Table 7a, and canonical manifest without an implementation. SUPPORTED. SOURCE. `repo:spec/parley-vous-v0.3.md#L405-L474@30293426c3f45ed3b59fa49619c1c5886675fa7f`. Identity spec test passed.

H-C-2. The identity corpus still holds 40 receipt vectors and 26 manifest vectors. SUPPORTED. SOURCE. Line counts at the sealed head.

H-C-3. Default oracle catalogs remain the eight known `id@version` pairs and do not load shipped schema files, so adding `parley-vous.receipt.outputs` does not enter framing or M2. SUPPORTED. SOURCE. `repo:conformance/identity/oracles/oracle.ts#L904-L916@30293426c3f45ed3b59fa49619c1c5886675fa7f`. Spec §2.4 says framing reads no schema catalog.

H-C-4. Merging older main, or remaining behind current main, does not change an identity encoding, vector expectation, or documented oracle catalog. SUPPORTED. SOURCE plus EXECUTED identity suite at this head.

H-C-5. Lone-surrogate corpus expectation is unchanged: `bytes-unpaired-surrogate-run` framed, `structural_validity` undecided, `reuse_eligible` false. SUPPORTED. SOURCE. `repo:conformance/identity/receipt-vectors.jsonl#L32@30293426c3f45ed3b59fa49619c1c5886675fa7f`.

H-C-6. Three oracles match the corpus at this head. SUPPORTED. EXECUTED. `evidence/moriarty/oracle-corpus-compare.txt`. Identity suite 10 pass, 0 fail.

H-C-7. Prior LOW follow-ups F-1 through F-8 remain present. SUPPORTED. SOURCE.

## Findings

H-F-1 through H-F-8: the prior F-1 through F-8 mechanisms remain. Severity LOW. Status CONFIRMED. Disposition FOLLOW_UP. They do not change an identity digest if the reader uses the spec, corpus and identity README.

H-F-9 remains WITHDRAWN. The corpus expectation did not change.

## Coverage limits

This pass did not re-review the product behaviour of merged PRs 658, 659 and 661 except for identity-claim interaction. Full local `bun test` was not run. Cargo CI was still pending at the last snapshot. Fresh blind pass was not performed.
