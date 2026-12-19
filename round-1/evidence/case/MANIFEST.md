# Evidence manifest

Case: `bs-2026-12-19-parley-vous-pr657-r1`
Repository: `flyingrobots/parley-vous`
Head: `259fd6c2460bef2ac164aa5c63ce3ca8cc6b4276`
Tree: `3f9faa89ad4768e921bf20938380a3742a3de519`
Base / merge-base: `5fb0610292e3b1df5b6cf64ea7dcb258432e4891`
Worktree: `$TMPDIR/…` (porcelain empty at recheck)
Original checkout: `~/git/parley-vous` at `f8fa544c8a8e7eca2f3d21e86fc087c46e3e45d3` (porcelain empty)
PR body sha256: `2d1d6e6c5dc49ff51867f6f2c047c3ab9c09064a6ff692e8961943bed120ded1`
Watson first sha256: `91481e460bd4bae4cce9ddb10e0163d6753e40f68ef7ae4f11eda25ff16cff5a`

## Subject files

| Path | SHA-256 |
| --- | --- |
| spec/parley-vous-v0.3.md | 00c97ab7559d1b63b30b4c83332633ac4c15fd8a3cec707717127cc4be927f62 |
| conformance/identity/README.md | 8ac5f6c71a44e91ac2660f1eb3e59011696e6590dc1738f53344202a086e0692 |
| conformance/identity/receipt-vectors.jsonl | 065f4fa9d6eed59dd780068e1d1778ec0464980b03b25172cf1f5ffe31968cb7 |
| conformance/identity/manifest-vectors.jsonl | e70af08e3ac53d0b7272d580d46c5ae724703e05982b95a1532281dec94ea09c |
| CHANGELOG.md | bcf34fb1daf8d64bf9ee4e043e499b40627c8bd5b7cd9e5cd6cbc2cd9b11f59d |
| conformance/README.md | d7e7488a591576eed61038ff8e4363bcf40bc990873319dfbfdb170a8e9ac884 |
| scripts/identity-vectors.test.ts | 5601a0a053420089d8f54bcfc2fff0032747ad8546892635c8b62aef29544ace |
| conformance/identity/oracles/oracle.sh | 236ab26d08a56bb0cff5ae2d1e1f4a96aac3a38f19165647ce2f6bbe1fa7fb40 |
| conformance/identity/oracles/oracle.ts | 523d41ea5bcd36ac081d59a881451e26475074aa6d1a255ae1d44051410f8cb6 |
| conformance/identity/oracles/oracle.py | a0087d710dfe15900c3de7f0ce0cee6f1de80e46bd3a7762cc345246f25d66cf |

## Executed gates

| Check | Result | Artifact |
| --- | --- | --- |
| bun test scripts/identity-vectors.test.ts | 10 pass, 0 fail, twice | evidence/gates/identity-vectors-test.txt, identity-vectors-test-rerun.txt |
| bun run check | exit 0 | evidence/gates/bun-check.txt |
| bun run typecheck | exit 0 | evidence/gates/bun-typecheck.txt |
| bun test | exit 1; 1044 pass, 11 skip, 1067 fail, 2 errors | evidence/gates/bun-test.txt |
| CI checks bun test | REPORTED 2111 pass, 11 skip, 0 fail | evidence/gates/ci-checks-job.log |

Scratch copies and wasm rebuilds under `scratch/` are investigative workspace, not filed evidence. They contain symlinks and copied trees.

## Withheld from publication

No secrets were collected. Machine paths in filed reports are redacted by `scripts/file_report.py`. Scratch trees are excluded from the evidence branch.
