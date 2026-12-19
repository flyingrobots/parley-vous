# Withheld from the evidence branch

These files stay in the private case store. The evidence branch is public with the repository.

- Source-tree copies: `subject/`, `baseline/`, `red/`, `green/`, and `evidence/source/`. They are the repository at the reviewed commits.
- CI binaries: `parley_vous_wasm.wasm`, `darwin-arm64.node`, `linux-x64.node`. SHA-256 values are in `gates/ci-artifacts-hashes/`.
- Cargo `target/` directories under the probe crates.
- Unsanitized GitHub API JSON: the filer treats public GitHub user URLs as home paths. Filing copies rewrite those URLs. Material identities (title, body, head, comments) remain.
- Unsanitized `bun-test-rerun.stderr`: a passing environment test prints a fixture home path that the filer treats as private. The filing copy rewrites that fixture string. Test outcome text is otherwise unchanged.

Original checkout, credentials, and private papers were not copied.
