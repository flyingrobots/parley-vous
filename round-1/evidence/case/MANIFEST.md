# Evidence manifest

Case `2026-12-19-pr-667-round-1`.

| ID | Locator | Saved path | Identity |
| --- | --- | --- | --- |
| E-repo | github.com/flyingrobots/parley-vous | `subject/` | head `4e052da48823a0f065128d86e7e18b8da7635638`, base `0507d440ae680ef42aba9169544f0288f15a2a97` |
| E-pr-body | PR 667 body | `evidence/github/pr-body.exact.md` | SHA-256 `798e39620dd6ccb116e8a89d7717617ef3a74185af4f7d5d9a2a373e9c063ab4` |
| E-issue | issue 571 | `evidence/github/issue-571.json` | retrieved during sealing |
| E-wasm-ci | cargo job artifact `parley-vous-core-wasm` run 50463554757 | `evidence/gates/ci-artifacts/parley-vous-core-wasm/parley_vous_wasm.wasm` | SHA-256 `8451bc5b0fcd281d66dc569f01786f4398664193aad4261ec8f6f9492a6c85aa` |
| E-bun-test | packed `bun test` | `evidence/gates/bun-test-rerun.stderr` | SHA-256 `1dbfab692cb60b9687ac015d45a64331aeb27396254581e0ab50f057830c75fd`, exit 0 |
| E-conformance | `bun run conformance` | `evidence/gates/bun-conformance.stdout` | SHA-256 `65b947f90011a6c96f68739f9dceb8249e0cd29984cd154277dcab7b144b17a6` |
| E-probe | writer probes | `evidence/moriarty/probe.stdout` | SHA-256 `0a8e84f1824d2424fe2e0c808eff7d2702f97eed2bbacdb5ae787e79cfe90b3c` |
| E-schema | Ajv2020 validation | `evidence/moriarty/validate-schema-rerun.stdout` | SHA-256 `a28c3e0898cdb7b95b62b2dd98ab2f1e94775990c14dc459f3ccac3f0fbf96f5` |
| E-watson-first | frozen first deposition | `WATSON_FIRST.md` | SHA-256 `58aabd4cbd998d9614cc129a93d8ebaff43c37774c65101948ed09507f687a16` |
| E-case | prepared edition | `edition/CASE_FILE.md` | input SHA-256 `2dbf870a2a3dd1763cd5bee487a3afd3d5ae72666263c2f9829ef342813fa747` |

Changed-file digests: `evidence/changed-files.json`. First `bun test` without packed Wasm: `evidence/gates/bun-test.exit` = 1, failed setup.

Original checkout `~/git/parley-vous` remained at `f8fa544c8a8e7eca2f3d21e86fc087c46e3e45d3`. `$TMPDIR/…` was not used.
