# Evidence manifest

Case: baker-street-pr679-r1
Retrieved and sealed: 2026-12-19.

## Repository identity

- Repository: flyingrobots/parley-vous
- Pull request: 679
- Candidate worktree: `$TMPDIR/…`
- Head: `44474dc5d40273a83ff104c4f7803124400628a2`
- Base and merge-base: `8cb135f478d43d732103760c77714a400ac5fa15`
- GitHub `origin/main` at seal and at issue: `8cb135f478d43d732103760c77714a400ac5fa15`
- Dirty inputs: none
- Preference file: absent

## Material sources

| ID | Locator | SHA-256 | Bytes | Git blob |
| --- | --- | --- | --- | --- |
| S-1 | crates/parley-vous-core/src/read/respond.rs at head | 098ef08ddd6b5f798d2b532657ae272d568d70cdd2bac57e5c1b1f66aa647630 | 12643 | d7a24fc181b7489feebc673a263ca08204c6b493 |
| S-2 | packages/parley-vous/test/read/exact.test.ts at head | b0810b4bafa3c75e72dbe2920a30b8e37468df160a952fde79a2f497d22649de | 83506 | 933c5d755316e1cf995dc3feec3a632c21924643 |
| S-3 | packages/parley-vous/core/identity.json at head | 5b92d90ed217d24517b9cad55251c4d3f70d4829facc0d789f4c3f97411aa28e | 284 | 9b37a6bc56456a50560a9651c9b9f2d0a2b7dd3c |
| S-4 | packages/parley-vous/core/parley-vous.wasm observed in the worktree | 847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f | 2187344 | untracked |
| S-5 | CI artifact parley-vous-core-wasm from run 50478166605 | 847bf6c25d0bbd8419f74e3a019ec1b6a5c92ad8436ff071652e8c3e2b0ad28f | 2187344 | N/A |
| S-6 | base pin Wasm used for RED, hashed from another worktree | 8451bc5b0fcd281d66dc569f01786f4398664193aad4261ec8f6f9492a6c85aa | N/A | N/A |
| S-7 | docs/topics/parley-read/README.md at head | c93832ba90eba10f9b580c1f02baa8c1eef8e5b0ced9695612b56d9d5974e766 | 89947 | 656af1f95f3dd7d071de1befe867bf305bfa6725 |
| S-8 | pull request 679 body | f0cb4124e648b6438b6e2a3b9fb981911633c6fd302f90f579f970e2d4944974 | 1133 | N/A |

## Runtime

- Darwin arm64
- Bun 1.4.5
- cargo 1.100.1
- Python 3.13.15 for Baker Street scripts
- wasm-tools: not found
- wasmtime: not found

## Execution artifacts

- evidence/moriarty/green/
- evidence/moriarty/probes/
- evidence/moriarty/probe-warnings.ts
- evidence/moriarty/ci-wasm/

Scratch source copies under scratch/ are working trees, not filed evidence.
