# OG-51 host-context fixtures (T8b1): record of choices and runs

Task **T8b1** (`flyingrobots/parley-vous#580`), gate portion `host-context fixtures` of `OG-51` (`conformance/og/index.jsonl`).

## The two choices decided here (not protocol)

1. **Host configuration format (`parley-vous.host-config/1`):** strict UTF-8 JSON object (`deny_unknown_fields`, <= 64 KiB) at `<pw_dir>/.config/parley-vous/host.json`, requiring `format: "parley-vous.host-config/1"` and `local_user.enabled: true`, with optional `uid`, `user`, `sources` (<= 64 normalized absolute paths), `allow_env_vars` (<= 32 POSIX names), and `allow_builtin_discovery` (default `false`). Not a wire protocol message.
2. **Host trust checks:** Unix kernel credential check (`uid == euid`, `gid == egid`), OS `passwd` home lookup (`getpwuid_r`, ignoring `$HOME`/`$XDG_CONFIG_HOME`/`cwd`/request), root-to-leaf ancestor walk with `O_NOFOLLOW`, owner-only `0700` `.config/parley-vous`, and `openat(..., O_NOFOLLOW | O_NONBLOCK)` + `fstat` checks on `host.json` (`S_IFREG`, `st_uid == euid`, `mode & 0o077 == 0`, `nlink == 1`, size <= 64 KiB). Non-Unix / Wasm platforms unconditionally return `unsupported_platform`. Full specification: [`docs/topics/parley-read/host-context.md`](../../../../docs/topics/parley-read/host-context.md).

## Baseline run on `origin/main` (`5fb06102`)

On `origin/main` at commit `5fb0610292e3b1df5b6cf64ea7dcb258432e4891`:

- `crates/parley-vous/src/host_context/` does not exist; `parley-vous` provides no host authority-context check.
- All 21 fixtures (`HC01`–`HC21`) fail on `origin/main` because no check exists to evaluate them (RED state established in commit `f2339660` before implementation).

## Branch run (`feat/580-host-authority-context`)

- `cargo test -p parley-vous --test host_context --all-features --locked`: **5 passed, 0 failed**, exercising all 21 hand-authored fixtures (`HC01`–`HC21`: 2 positive, 19 negative) on real Unix filesystem directories/permissions/symlinks/hard-links, plus oversized config, malformed limits/env-names/traversal paths, `gid`/`home_dir` edges, and a real subprocess test proving `establish_local_user_context()` ignores spoofed `$HOME`, `$XDG_CONFIG_HOME`, `$XDG_STATE_HOME`, and `cwd`.
- `bun test scripts/og-51-host-context.test.ts scripts/conformance.test.ts`: corpus integrity and `bun run conformance` (`problems: 0`, `passed: true`).

## Borrowed behavior

None. Enforcement of the three typed refusals (`authority.policy_required`, `authority.policy_unsupported`, `authority.policy_not_applicable`) at released entry points under these fixtures is T8b2 (`flyingrobots/parley-vous#581`).
