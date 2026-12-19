# Watson first-deposition notes

These notes record what this deposition read. They are not testimony. The frozen testimony is `$TMPDIR/…`.

## Isolation

Read: packet `packets/watson.md`; copied `issue-580.md` and `pr-body.md`; `delta.diff`; worktree `$TMPDIR/…` at `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`. Did not read Round 1 reports, `baker-street/pr-663`, PR comments, sibling packets, `header.json`, or `source-digests.json`. Did not run probes. Did not edit the worktree. Did not write the login home. Did not call `gh`.

## Worktree identity observed

- HEAD: `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`
- Tree: `9ed353bcfca74893138dc18df58e0ad930948090`
- Merge-base with sealed base: `b750163d0d185560352795f8d2fdf2c2d7791e2d`
- `git status --porcelain`: empty
- Delta commits: only `e4a8d05f` after `338debe6`
- Saved `delta.diff` SHA-256 equals `git diff 338debe6..e4a8d05f`: `421c742309dba2cf7da0ff2034760b7e415d34efe31f84f6d6e278330b8bd632` (67498 bytes)

## SHA-256 of material sources

| Path | Bytes | SHA-256 |
| --- | --- | --- |
| `$TMPDIR/…` | 47720 | `d9f1c6d590ea2188f3a4f7686c0af90212ab79066a5e6ca98a25c9526eef0c85` |
| `$TMPDIR/…` | 5585 | `aeba34a15558c9a97a7c20906df726991733d8453ee3a6642ad28bfafa640a5d` |
| `$TMPDIR/…` | 3237 | `64b188217d668c8e5ce6e626ef624b9006809b5dd76b044bbe4ec94b2ca6bdcd` |
| `$TMPDIR/…` | 67498 | `421c742309dba2cf7da0ff2034760b7e415d34efe31f84f6d6e278330b8bd632` |
| `docs/topics/parley-read/host-context.md` | 5681 | `d3d0a7b19afc0cf7ad94ef5ef54764a1624604e4bcb594bbb1ba704b3aed0b78` |
| `docs/topics/parley-read/core-cli.md` | 8416 | `c900d111b71a10cb32add6b69e0498a8a79af4d6936d24d2f3c919eeb65c40b1` |
| `conformance/og/OG-51/host-context/README.md` | 2542 | `7815250c2ad08615fcc53ed684678e86a11f72517276deff7253cd1799863191` |
| `conformance/og/OG-51/host-context/record.md` | 4485 | `cac7dd110ec32e8d9e7b32d409541e477a6189fb472e429064bf526a605c12f9` |
| `conformance/og/OG-51/host-context/cases.json` | 12473 | `41ee9ba4608fa7a95de7e3344ca20f4f4a8d74ecb6c67e0232de600312c5f6ab` |
| `crates/parley-vous/src/host_context/mod.rs` | 10030 | `ff935c069553cfeb135ce56bb6c06314e2203ab4025cc4c0ea4d6b5b45b3f6df` |
| `crates/parley-vous/src/host_context/config.rs` | 8937 | `6d1950c5d1db7a6f4d28a2f9e6461083ce848da72718e49a12f2506ecae76ecc` |
| `crates/parley-vous/src/host_context/unix.rs` | 9774 | `14365b117fb9bcd2f8352fb345b18141d83f4faa3412efe37d2c61827a461d86` |
| `crates/parley-vous/src/host_context/tests.rs` | 17874 | `6549cbf0efbe51faffd91a1567c1d911e4c1372ddcc2d2b2e0cd7f0880aee14f` |
| `crates/parley-vous/src/lib.rs` | 1333 | `6d2a5d0d29c8df388c2a775c73c4d82440ad7a379627e4a4d23d624cef797183` |
| `crates/parley-vous/tests/host_context.rs` | 8374 | `5341cbdc7768ab8bd118a186bb551ff595ac3c91ee5f0d6fc82af76c611c887a` |
| `scripts/check-host-context-production.sh` | 3671 | `cfbba4b6cbf0061290a6a089f1fc8153d84a30a3d7a902ca4f174efa4926efcb` |
| `scripts/og-51-host-context.test.ts` | 3704 | `d4a82470345bf092cd91f2e8311bb721bd61c5e7ea60bf54c31d1804da81baf5` |
| `CHANGELOG.md` | 235109 | `141e36009cdba78c50241e3bef69f6a7e4b58fb114e3c276bb480e39052efb88` |
| `.github/workflows/checks.yml` | 17581 | `d948e77fc35e4c667b4376c5071ade0334907166ddbbc6e41e86b5ee8e474831` |
| `crates/parley-vous/src/bin/parley-vous/main.rs` | 5817 | `2c5357a512a54e602065c67e62e1e0ad06ceb813686c3c787a40ed1931e59259` |
| `conformance/og/index.jsonl` | 14597 | `c82a28dd3d15e5446af7932719838c5f2f4c78ff67be79947d10cb89d6bfa456` |
| `docs/rfc/0001-contracts.md` | 134958 | `0ebb97c23a974f7efc0dc215f75709014a4afe452b76c29e8c4ed31f797dea2b` |
| `docs/rfc/0001-task-plan.md` | 87217 | `c440f11a75c97a98d4d099493d38d2e630bd213faeeb2395a1ddaf7f011e5b82` |
| `crates/parley-vous/Cargo.toml` | 1128 | `a3fd9fc826e2c8685ed40c74838abc8a53453b7c0686861e6e58eca885fac39a` |
| `configs/valid-minimal.json` | 87 | `76bdb88b2f3fdccfc410c16bf78a13671f9072eb16d7f88e734ede6c9b14e36a` |
| `configs/valid-full.json` | 246 | `7012a42165cd8fe922fa00d0a722533e6f6f0adde92b7d97f45a34da75472116` |

Worktree paths above are relative to `$TMPDIR/…` at HEAD `e4a8d05f0db17a4d8232dd8b7e128dc398366fd5`. Digests identify bytes, not truth.

## Files inspected (not exhaustive of the repository)

Issue copy, PR body copy, packet, delta, host-context living page, core-cli.md excerpt, OG-51 host-context README/record/cases/configs, host_context module sources and tests, lib.rs exports, CLI main (no host_context reference), production script, og-51 bun test, CHANGELOG Unreleased host-context bullet, CI checks.yml cargo job, conformance README fixture/runner rules, RFC contracts U2/V1/W1, RFC C4 excerpt, task plan T8b1, docs spine, parley-read README (TypeScript reader page), test-plan.md (no host-context hit), GLOSSARY.md (no host-context hit), ARCHITECTURE.md (no host-context hit).

## Execution

NONE. First deposition forbids probes.
