## Summary

Implements task **T8b1** (Closes #580): the host authority-context check that establishes the local user's authority context independently of any read request, the two non-protocol choices (host configuration format and filesystem trust checks), and the hand-authored `OG-51` `host-context fixtures` gate portion (`conformance/og/OG-51/host-context/`).

- **Change kind:** New feature (fixtures-first / RED commit pushed first, implementation next).
- **Safe intermediate state:** The check exists in `parley-vous` and nothing consults it yet; reads on `main` behave as before until T8b2 (#581) merges.

## Non-protocol decisions recorded here

1. **Host configuration path and format (`parley-vous.host-config/1`, not protocol):**
   - Fixed location: `<pw_dir>/.config/parley-vous/host.json`, where `<pw_dir>` is resolved strictly from the OS user database (`getpwuid_r(geteuid())`), never from `$HOME`, `$XDG_CONFIG_HOME`, `cwd`, or request arguments.
   - Strict UTF-8 JSON object (`deny_unknown_fields`, unique object keys at every nesting level, deserialized directly from raw text without `serde_json::Value`, max 64 KiB) with required `format: "parley-vous.host-config/1"` and `local_user: { enabled, uid?, user?, sources?, allow_env_vars?, allow_builtin_discovery? }`.
2. **Host trust checks (not protocol):**
   - Reject setuid/setgid processes (`uid != euid || gid != egid`).
   - Root-to-leaf ancestor walk with `O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC` (trusted system symlinks allowed only above `<pw_dir>` when parent and sticky-dir owner checks pass; no untrusted/group-writable/world-writable ancestors).
   - `<pw_dir>` and `<pw_dir>/.config` owned by `euid`, non-symlink, not group/world-writable (`mode & 0o022 == 0`).
   - `<pw_dir>/.config/parley-vous` owned by `euid`, non-symlink, owner-only (`mode & 0o077 == 0`, e.g., `0700`).
   - `<pw_dir>/.config/parley-vous/host.json` opened via `openat(..., O_RDONLY | O_NOFOLLOW | O_CLOEXEC | O_NONBLOCK)` and checked via `fstat`: regular file (`S_IFREG`), owned by `euid`, owner-only (`mode & 0o077 == 0`), `nlink == 1`, size <= 64 KiB.
   - Non-Unix / unsupported platforms report `NotEstablished(UnsupportedPlatform)` unconditionally.

## Test Plan

- [x] First commit (`f2339660`): hand-authored `conformance/og/OG-51/host-context/` corpus (`HC01`–`HC21`, 2 positive + 19 negative cases) before any implementation change.
- [x] Implementation (`crates/parley-vous/src/host_context/`), sole public zero-argument `establish_local_user_context()` production integration tests (`crates/parley-vous/tests/host_context.rs`), ephemeral-OS-user production demonstration (`scripts/check-host-context-production.sh`, verified in an ephemeral `rustc 1.100.1` Linux container), internal 21-case evaluator unit tests (`crates/parley-vous/src/host_context/tests.rs`), docs (`docs/topics/parley-read/host-context.md`), `record.md`, and `CHANGELOG.md`.
- [x] `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `cargo test -p parley-vous --all-features --locked`, ephemeral Linux container `scripts/check-host-context-production.sh` (positive + launch-only + HC04), `bun test`, `bun run check`, `bun run typecheck`.
