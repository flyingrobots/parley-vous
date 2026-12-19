# Evidence manifest — pr-658-b241259a

Sealed head `b241259a2dcdb696a19b5408030efa4694fc69d8`. Base and merge-base `5fb0610292e3b1df5b6cf64ea7dcb258432e4891`. Worktree clean. No `.bakerstreetrc` at the worktree root.

## Testimony

| File | SHA-256 | Bytes |
| --- | --- | --- |
| evidence/watson/WATSON_FIRST.md | 184cafbf5625f25fa1a36f23aa0235070585028365caef8bb7644ccb49c8580c | 15394 |
| evidence/holmes/HOLMES.md | 6f55e73e99c0a814f39e9aa19a2f33676edb486bdd8d276b3de9dac923aaf03c | 12356 |
| evidence/moriarty/MORIARTY.md | acea69e69aa25c114f16266602e6367460a6824eefb594a6bd189fabf9e8fc89 | 14996 |
| evidence/watson/WATSON_REPAIRS.md | ffe2bf505723d66afe9d0573e6d15e19d6afa68ac86455f7537e26a4aa972995 | 14710 |
| evidence/checker/DECISION_CHECK.md | fc87e33e59a5157224265fda1b198cce484617011857e876b51749d19895264c | 19895 |
| papers/CASE_FILE.md | issued from case.json edition b100053a4445d08fb5ed55bf20bf9cd2e8c3f0c3998590b742eb35635658a433 | — |

## Subject files at the sealed head

| Path | SHA-256 | Bytes |
| --- | --- | --- |
| runner/schemas/parley_runner.started.schema.json | c393069528118e57cb11ad2481379c67ce6847713572e76b4773b572192e612b | 9550 |
| runner/schemas/parley_runner.artifact.schema.json | 87b6860caac811bda77aea5d425ce70a59501d083349faa4afe3244c2a1edaa0 | 6996 |
| runner/schemas/parley_runner.completed.schema.json | def8a5ca4b6b95e779e69b221168394c37e7259ec3d259567bf6d0bdbd8f4d78 | 5291 |
| scripts/runner-schemas.test.ts | c01f10785c6fdb95aa67fcb9413917f4cdfb4ab152efdbb52bdd953b93dec9b4 | 15137 |
| docs/topics/runner-schemas/README.md | d22bece11f00dea88d0806e3b53e7e719137ee601a916f24727ab70b37e93431 | 7124 |
| docs/rfc/0002-instrumented-command-runner.md | f2c8d289a64dd359a5a957e3b8ac90fa95c422afc4978bf72b1297f0e75f2503 | 26862 |
| docs/adr/0012-instrumented-command-runner.md | f93131ee6716a03b27fca1ccdcf296dcaf4b5ada9d7f2b0a87af15dd5c660197 | 4887 |

Pull-request body SHA-256 `ae58c4aef88d05a6099b6a6ba2f0423dabf62bb9091bf325bdf86c769d5d76ec`.

## Coverage limits named in the case

Local full `bun test` is not a green executed witness. GitHub Actions run 50454683572 at the sealed head is the reported `bun test` witness. Phase 1 runner runtime was not examined.
