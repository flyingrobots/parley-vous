# Watson recall notes

These notes record what this recall read. They are not testimony. The recall paper is `$TMPDIR/…`. The frozen first deposition remains `$TMPDIR/…`.

## Isolation and continuation

This is continuation of the same Watson context that wrote the first deposition. Recall read: frozen `watson-first.md`; `holmes.md`; `moriarty.md`; `provisional-findings.md`; packet `packets/watson.md`; copied issue and PR body; worktree `$TMPDIR/…` at `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`; case evidence under `evidence/holmes/`, `evidence/moriarty/`, and `evidence/front-office/`. Did not edit the worktree. Did not write the login home. Did not run probes. Did not issue the case verdict. Round 1 reports and PR comments were not opened.

## Identities observed at recall

- Frozen first deposition SHA-256: `f14375085936ec71b09741cc87ff8c2c7c2bfe81bddd7226d8949f3470029ce0` (29991 bytes)
- Worktree HEAD: `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`
- Worktree tree: `9ed353bcfca74893138dc18df58e0ad930948090`
- `git status --porcelain`: empty
- Login `~/.config/parley-vous/host.json`: absent

## SHA-256 of recall inputs

| Path | SHA-256 |
| --- | --- |
| `$TMPDIR/…` | `f14375085936ec71b09741cc87ff8c2c7c2bfe81bddd7226d8949f3470029ce0` |
| `$TMPDIR/…` | `29d9da8bdd10bc7f285bfbb485ec857a44afd85efef22a2aad59c870d30dc1bf` |
| `$TMPDIR/…` | `c445072f1cb943e0fa3c31daa13248da6a35ff4662e6117406a45d20982f42ef` |
| `$TMPDIR/…` | `52a82bb1a3f6b1fe4900abd7ce5bb7bd120b928c1014f2a06346949314188a61` |
| `evidence/holmes/05-linux-production-demo.stdout.txt` | `86208e86cd122108eaa72f887ef0547a2b1f04ad78eb2857c8e4f113da2c6ed5` |
| `evidence/moriarty/M-A-3/prod-stdout.txt` | `66534ec6416773b433609a0c8ad31438ebe07b9fdd33cfff1f4fa47735fe1f48` |
| `evidence/front-office/linux-production.txt` | `5b8f34c54d56465419e5f79cf4fb9bb4cd6b7fa1b16296e35a36f5cb3442e8ec` |
| `evidence/front-office/darwin-production-call.txt` | `c1f28a9b3257c8706e2f113b0875bd567ac17136c4b34e2124b19fb7b101ce05` |
| `evidence/front-office/bun-retry/bun-test.txt` | `19c4c57dd57f594d7826d807c462870c5763eb38d6e39a28dc3f34020319f5da` |
| `evidence/moriarty/M-A-4/retry/results.txt` | `3e36f2c0f15e2e93ce06943b83f3543fa204549247e8c62dd6421c2529d74fd4` |
| `evidence/moriarty/M-A-7/results.txt` | `04c55ac673454afab7555f246756310aabb356811086516a977ef35a5913d058` |

Digests identify bytes. SOURCE inspection of a transcript is not EXECUTED verification of its commands. Others' runs remain REPORTED to this recall.
