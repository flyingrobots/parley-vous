# Evidence manifest

Case: pr-661-1419dd95
Retrieved: 2026-12-19T07:02Z unless a later probe timestamp is named.

## Repository identity

- Repository: flyingrobots/parley-vous
- Pull request: 661
- Head: 1419dd95ef9f1c9d20886e6a0282d1019a2c640a
- Base: 5fb0610292e3b1df5b6cf64ea7dcb258432e4891
- Merge-base: 5fb0610292e3b1df5b6cf64ea7dcb258432e4891
- Worktree: $TMPDIR/… clean at seal and at issue recheck
- Review basis: FULL, round 1
- Dirty inputs: NONE

## Sealed snapshots

See snapshots/MANIFEST.json for SHA-256 and byte sizes of sealed files.

Material locators:

- snapshots/pr-661.json, pr-body.txt sha256 1cf34c871e7bb86ce1c7172c67c75b06edf9c911bd68ecf7d438401edcc164ff
- snapshots/issue-138.json
- snapshots/pr-661.diff sha256 39143fd2b53d6b3b6444bb7f92055a92cbd5254d567a1f6c8449cadf11a0fddf
- snapshots/human.rs sha256 bb56bbff2bc5d2cf958e23e2122b9990edfd57781df960ffe25097e585d8d7a6
- Worktree files at the sealed head, cited as repo:path@1419dd95ef9f1c9d20886e6a0282d1019a2c640a

## Runtime

- rustc 1.100.1, cargo 1.100.1, matching rust-toolchain.toml channel 1.100.1
- python3.13 for Baker Street scripts
- Scratch target: scratch/target
- Binary: scratch/target/debug/parley-vous built from the archive of the sealed head

## Executed probes

- evidence/tests/cli.stdout and cli_human.stdout
- evidence/checks/fmt and clippy
- evidence/moriarty/probe_cli.py and runs/probe_cli.json
- evidence/moriarty/runs/tty.json

## Configuration

.bakerstreetrc absent at the subject worktree root. prepare_header ran with python3.13. Explicit header set plain true and tier standard.

## Withheld from publication

Scratch source archive and cargo target directory. Main checkout path. Private credentials were not inspected.
