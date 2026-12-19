# OG-51 Host-Context Fixtures (T8b1)

This directory holds the `host-context fixtures` gate portion of `OG-51` (`conformance/og/index.jsonl`), owned by task **T8b1** (`flyingrobots/parley-vous#580`) under RFC 0001 C4, rulings U2, V1, and W1 (`docs/rfc/0001-contracts.md`, `parley-vous.query`), and ADR 0010.

## Scope

These fixtures specify and test the check that the shipped `parley-vous` command, as its own host, makes to establish the local user's authority context independently of any read request:

- **Positive cases (`HC01`–`HC02`):** the host verifies kernel process credentials (`uid == euid`, `gid == egid`), resolves the user's authoritative OS home directory from `passwd` (`getpwuid_r`, never `$HOME`, `$XDG_CONFIG_HOME`, `cwd`, or request arguments), walks root-to-leaf ancestor directories with `O_NOFOLLOW`, verifies owner-only permissions on `<pw_dir>/.config/parley-vous` (`0700`) and `<pw_dir>/.config/parley-vous/host.json` (`0600`/`0400`, regular file, `nlink == 1`, owned by `euid`), and parses a valid `parley-vous.host-config/1` configuration with `local_user.enabled: true`.
- **Negative cases (`HC03`–`HC21`):** launching the command with no trusted host config (`HC03`), an untrusted caller supplying a valid config path via request/cwd/`$HOME`/`$XDG_CONFIG_HOME` (`HC04`), untrusted file or directory permissions (`HC05`–`HC08`), symlinks (`HC09`–`HC10`), hard links (`HC11`), non-regular files (`HC12`), disabled config (`HC13`), claimed identity mismatches (`HC14`–`HC15`), malformed/unknown-field/relative-source configs (`HC16`, `HC20`), unsupported config format (`HC17`), privilege-escalated setuid/setgid processes (`HC18`), unavailable OS passwd entries (`HC19`), and owner mismatches (`HC21`).

Enforcement of the three typed refusals (`authority.policy_required`, `authority.policy_unsupported`, `authority.policy_not_applicable`) at every released entry point belongs to **T8b2** (`flyingrobots/parley-vous#581`), which owns the parent `OG-51` directory.

## Layout

| File | Purpose |
| --- | --- |
| `cases.json` | Hand-authored positive and negative host-context fixtures (`HC01`–`HC21`) |
| `configs/*.json` | Hand-authored host configuration payloads referenced by `cases.json` |
| `record.md` | Record of the two non-protocol choices and the baseline (`origin/main`) vs. branch runs |

These fixtures are not `read.lens` fixtures, so they are intentionally not named `fixture.json` (which `scripts/conformance.ts` reserves for `read.lens` until T17 adds additional adapter kinds).
