# OG-51 host-context fixtures (T8b1): record of choices and runs

Task **T8b1** (`flyingrobots/parley-vous#580`), gate portion `host-context fixtures` of `OG-51` (`conformance/og/index.jsonl`).

## The two choices decided here (not protocol)

1. **Host configuration format (`parley-vous.host-config/1`):** strict UTF-8 JSON object (`deny_unknown_fields`, unique keys at every object level, deserialized directly from raw JSON text without `serde_json::Value` round-tripping, <= 64 KiB) at `<pw_dir>/.config/parley-vous/host.json`, requiring `format: "parley-vous.host-config/1"` and `local_user.enabled: true`, with optional `uid`, `user`, `sources` (<= 64 normalized absolute paths), `allow_env_vars` (<= 32 POSIX names), and `allow_builtin_discovery` (default `false`). Not a wire protocol message.
2. **Host trust checks:** Unix kernel credential check (`uid == euid`, `gid == egid`), OS `passwd` home lookup (`getpwuid_r`, ignoring `$HOME`/`$XDG_CONFIG_HOME`/`cwd`/request), root-to-leaf ancestor walk with `O_NOFOLLOW`, owner-only `0700` `.config/parley-vous`, and `openat(..., O_NOFOLLOW | O_NONBLOCK)` + `fstat` checks on `host.json` (`S_IFREG`, `st_uid == euid`, `mode & 0o077 == 0`, `nlink == 1`, size <= 64 KiB). Non-Unix / Wasm platforms unconditionally return `unsupported_platform`. Full specification: [`docs/topics/parley-read/host-context.md`](../../../../docs/topics/parley-read/host-context.md).

## Baseline run on `origin/main` (`5fb06102`)

On `origin/main` at commit `5fb0610292e3b1df5b6cf64ea7dcb258432e4891`:

- `crates/parley-vous/src/host_context/` does not exist; `parley-vous` provides no host authority-context check.
- All 21 fixtures (`HC01`–`HC21`) fail on `origin/main` because no check exists to evaluate them (RED state established in commit `f2339660` before implementation).

## Branch runs (`feat/580-host-authority-context`)

### 1. Zero-argument production demonstration (`establish_local_user_context()`)

`parley_vous::host_context::establish_local_user_context()` is the sole public entry point and takes zero arguments.

- **Ephemeral Linux OS users (`scripts/check-host-context-production.sh`, verified locally in an ephemeral `rustc 1.100.1` Linux Docker container):**
  - **Positive (`pv_pos_*`, real `/etc/passwd` home with `0700`/`0600` `host.json`, poisoned `HOME`/`XDG_CONFIG_HOME`/`XDG_STATE_HOME`/`cwd` pointing to a decoy):** `production_positive_establishes_local_user_context_without_supplied_path` **PASSED** — `establish_local_user_context()` returned `HostAuthorityContext::Established(ctx)` matching kernel `euid`, `pw_name`, `sources`, `allow_env_vars`, and `allow_builtin_discovery`.
  - **Negative (`pv_neg_*`, real `/etc/passwd` home with no `host.json`):** `production_negative_launch_only_and_hc04_in_ephemeral_user` **PASSED** — `establish_local_user_context()` returned `HostAuthorityContext::NotEstablished(ConfigAbsent)` both on bare launch and with valid `0700`/`0600` decoy files presented through `HOME`, `XDG_CONFIG_HOME`, `XDG_STATE_HOME`, `cwd`, and request-path channels (`HC04`).
- **Darwin host (`cargo test -p parley-vous --test host_context --all-features --locked`):**
  - `production_launch_only_without_host_config_is_not_established` **PASSED** (`NotEstablished(ConfigAbsent)`).
  - `production_hc04_caller_supplied_path_channels_never_establish_context` **PASSED** (`NotEstablished(ConfigAbsent)` despite valid `0700`/`0600` decoy via `HOME`, `XDG_CONFIG_HOME`, `XDG_STATE_HOME`, `cwd`, and request-path channel).

### 2. Isolated evaluator corpus (`HC01`–`HC21`) and regressions

- `cargo test -p parley-vous --lib --all-features --locked`: **4 passed, 0 failed** — internal unit tests (`crates/parley-vous/src/host_context/tests.rs`) exercise private `unix::evaluate` over isolated temporary filesystem trees for all 21 hand-authored fixtures (`HC01`–`HC21`: 2 positive, 19 negative), plus oversized config, duplicate JSON keys, `serde_json` `arbitrary_precision` `$serde_json::private::Number` rejection, invalid env vars/traversal sources/limits, and `gid`/`home_dir` edges.
- `bun test scripts/og-51-host-context.test.ts scripts/conformance.test.ts`: corpus integrity and `bun run conformance` (`problems: 0`, `passed: true`).

## Borrowed behavior

None. Enforcement of the three typed refusals (`authority.policy_required`, `authority.policy_unsupported`, `authority.policy_not_applicable`) at released entry points under these fixtures is T8b2 (`flyingrobots/parley-vous#581`).
