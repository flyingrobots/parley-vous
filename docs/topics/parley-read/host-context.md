# Local-user host authority context (`parley-vous`)

Task **T8b1** (`flyingrobots/parley-vous#580`), implementing RFC 0001 rule C4 and rulings U2, V1, and W1 (`docs/rfc/0001-contracts.md`, `parley-vous.query`).

Launching the `parley-vous` command does not establish that `local-user` applies, and neither does supplying a path, setting the working directory, or inheriting environment variables such as `$HOME`, `$XDG_CONFIG_HOME`, or `$XDG_STATE_HOME`. Operating-system permission to read a receipt file is an upper bound on access and never establishes the authority context.

`local-user` is **not** a multi-tenant authorization mechanism and MUST NOT be used or described as one.

## What the host authority-context check verifies

`parley_vous::host_context::establish_local_user_context()` takes **zero arguments**: it cannot read any field of a read request, CLI flag, working directory, or environment variable. It is the sole public entry point for establishing `local-user` authority (T8b1 defines and verifies it; T8b2 wires the `parley-vous` command's read entry points to consult it before acquisition).

On Unix, the check succeeds (`HostAuthorityContext::Established(LocalUserContext)`) if and only if every step below passes in order; any failure yields `HostAuthorityContext::NotEstablished(NotEstablishedReason)` with no fallback:

1. **Process credential integrity.** Kernel `getuid() == geteuid()` and `getgid() == getegid()`. Setuid or setgid processes fail with `privilege_escalated`.
2. **Authoritative OS home directory.** `getpwuid_r(geteuid())` returns a `passwd` entry whose `pw_dir` is a valid UTF-8, normalized absolute path (not `/`, no `..`, no empty segments). `$HOME` and `$XDG_CONFIG_HOME` are ignored. Missing entries fail with `passwd_unavailable`; malformed paths fail with `invalid_home_directory`.
3. **Root-to-leaf ancestor walk.** Walking from `/` down to `<pw_dir>` with `O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC`:
   - Every ancestor directory above `<pw_dir>` must be owned by `root` (UID `0`) or `euid` (and below a sticky directory, only `euid`), and must not be group- or world-writable (`mode & 0o022 == 0`) unless root-owned and sticky (`uid == 0 && mode & 0o1000 != 0`).
   - System symbolic links strictly above `<pw_dir>` (such as `/var -> private/var` on macOS) are resolved only after verifying their parent and sticky-directory ownership, capped at 32 links.
   - `<pw_dir>` and `<pw_dir>/.config` must be real directories (`O_NOFOLLOW`), owned by `euid`, and not writable by group or others (`mode & 0o022 == 0`).
4. **Private configuration directory.** `<pw_dir>/.config/parley-vous` must be a real directory (`O_NOFOLLOW`), owned by `euid`, and private to the owner (`mode & 0o077 == 0`, e.g., `0700`).
5. **Private configuration file.** `<pw_dir>/.config/parley-vous/host.json` is opened via `openat` on the verified directory descriptor with `O_RDONLY | O_NOFOLLOW | O_CLOEXEC | O_NONBLOCK` and checked via `fstat` on the open descriptor:
   - Regular file (`S_IFREG`), not a directory, FIFO, device, or symlink.
   - Owned by `euid` (`st_uid == euid`).
   - Private to owner (`mode & 0o077 == 0`, e.g., `0600` or `0400`).
   - Single hard link (`st_nlink == 1`).
   - Size at most 65,536 bytes (64 KiB), enforced both via `fstat` and bounded `Read::take`.
6. **Configuration format and opt-in validation.** The UTF-8 JSON object matches `parley-vous.host-config/1` with no unknown fields and `local_user.enabled == true`.

On non-Unix platforms (including WebAssembly), no equivalent OS-verified host check is implemented, so `establish_local_user_context()` unconditionally returns `NotEstablished(UnsupportedPlatform)`.

## Non-protocol host configuration format

This file is host-local configuration and **not** a Parley-vous wire protocol message. It carries no `_schema` and never appears on stdout, stderr, or in receipts.

Fixed path: `<pw_dir>/.config/parley-vous/host.json`.

```json illustrative
{
  "format": "parley-vous.host-config/1",
  "local_user": {
    "enabled": true,
    "uid": 501,
    "user": "alice",
    "sources": ["/var/log/parley-vous/receipts"],
    "allow_env_vars": ["PARLEY_VOUS_RECEIPTS"],
    "allow_builtin_discovery": false
  }
}
```

| Field | Required | Meaning |
| --- | --- | --- |
| `format` | Yes | Must equal `"parley-vous.host-config/1"`; any other value fails with `unsupported_format`. |
| `local_user.enabled` | Yes | Must be `true` to establish context; `false` yields `local_user_disabled`. |
| `local_user.uid` | No | When present, must equal kernel `euid`; mismatch yields `claimed_identity_mismatch`. |
| `local_user.user` | No | When present, must equal `pw_name` from `passwd`; mismatch yields `claimed_identity_mismatch`. |
| `local_user.sources` | No | Default `[]`. Up to 64 normalized absolute source directory paths admitted under V1. |
| `local_user.allow_env_vars` | No | Default `[]`. Up to 32 valid POSIX environment variable names (`[A-Za-z_][A-Za-z0-9_]*`) explicitly opted in under V1. |
| `local_user.allow_builtin_discovery` | No | Default `false`. When `true`, explicitly opts in to built-in source discovery under W1. |

Unknown fields at either object level are rejected (`config_malformed`).

## Current state and enforcement

In T8b1 (`#580`), the check exists in `parley_vous::host_context` and is exercised by the 21 hand-authored fixtures in `conformance/og/OG-51/host-context/`. Reads on `main` do not consult it yet; enforcing the three typed refusals (`authority.policy_required`, `authority.policy_unsupported`, `authority.policy_not_applicable`) before acquisition at every released entry point is **T8b2** (`flyingrobots/parley-vous#581`).
