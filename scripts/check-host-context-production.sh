#!/usr/bin/env bash
# Demonstrate zero-argument `establish_local_user_context()` against real OS `/etc/passwd` users:
#   1. Positive: an ephemeral user (`pv_host_trusted`) whose real `/etc/passwd` home holds a
#      trusted `0700`/`0600` `.config/parley-vous/host.json` establishes `LocalUserContext` even
#      when `$HOME`, `$XDG_CONFIG_HOME`, `$XDG_STATE_HOME`, and `cwd` point at a decoy directory.
#   2. Negative: an ephemeral user (`pv_host_launchonly`) without `host.json` fails with
#      `config_absent` both on a bare launch and when valid decoy files are supplied via `$HOME`,
#      `$XDG_CONFIG_HOME`, `$XDG_STATE_HOME`, `cwd`, and request-path channels (HC04).
#
# Usage (as root, e.g. in Linux CI or a Linux container):
#   bash scripts/check-host-context-production.sh <path-to-compiled-host_context-test-binary>

set -euo pipefail

if [[ $# -ne 1 ]]; then
  echo "usage: $0 <path-to-compiled-host_context-test-binary>" >&2
  exit 2
fi

if [[ "$(uname -s)" != "Linux" ]]; then
  echo "error: ephemeral /etc/passwd user demonstration requires Linux" >&2
  exit 2
fi

if [[ "$(id -u)" -ne 0 ]]; then
  echo "error: must run as root to create and remove ephemeral /etc/passwd test users" >&2
  exit 2
fi

SRC_BIN="$1"
if [[ ! -x "$SRC_BIN" ]]; then
  echo "error: test binary not executable: $SRC_BIN" >&2
  exit 2
fi

SUFFIX="$$"
POS_USER="pv_pos_${SUFFIX}"
NEG_USER="pv_neg_${SUFFIX}"
STAGE_DIR="$(mktemp -d /tmp/pv-host-context-prod.XXXXXX)"
DECOY_DIR="${STAGE_DIR}/decoy"

cleanup() {
  userdel -r "$POS_USER" >/dev/null 2>&1 || true
  userdel -r "$NEG_USER" >/dev/null 2>&1 || true
  if [[ -n "${STAGE_DIR:-}" && -d "${STAGE_DIR}" ]]; then
    rm -rf "${STAGE_DIR:?}"
  fi
}
trap cleanup EXIT

chmod 0755 "$STAGE_DIR"
BIN_PATH="${STAGE_DIR}/host_context_bin"
cp "$SRC_BIN" "$BIN_PATH"
chmod 0755 "$BIN_PATH"

mkdir -p "${DECOY_DIR}/.config/parley-vous"
cat > "${DECOY_DIR}/.config/parley-vous/host.json" <<'EOF'
{"format":"parley-vous.host-config/1","local_user":{"enabled":true,"sources":["/decoy-must-never-be-read"]}}
EOF
chmod 0755 "$DECOY_DIR" "${DECOY_DIR}/.config" "${DECOY_DIR}/.config/parley-vous"
chmod 0644 "${DECOY_DIR}/.config/parley-vous/host.json"

useradd -m -s /bin/sh "$POS_USER"
useradd -m -s /bin/sh "$NEG_USER"

POS_UID="$(id -u "$POS_USER")"
POS_GID="$(id -g "$POS_USER")"
POS_HOME="$(getent passwd "$POS_USER" | cut -d: -f6)"

mkdir -p "${POS_HOME}/.config/parley-vous"
cat > "${POS_HOME}/.config/parley-vous/host.json" <<EOF
{
  "format": "parley-vous.host-config/1",
  "local_user": {
    "enabled": true,
    "uid": ${POS_UID},
    "user": "${POS_USER}",
    "sources": ["/var/log/parley-vous/receipts"],
    "allow_env_vars": ["PARLEY_VOUS_RECEIPTS"],
    "allow_builtin_discovery": true
  }
}
EOF
chown -R "${POS_UID}:${POS_GID}" "${POS_HOME}/.config"
chmod 0700 "${POS_HOME}" "${POS_HOME}/.config/parley-vous"
chmod 0755 "${POS_HOME}/.config"
chmod 0600 "${POS_HOME}/.config/parley-vous/host.json"

echo "=== Positive production demonstration (user=${POS_USER}, uid=${POS_UID}, poisoned HOME/XDG/cwd) ==="
su -s /bin/sh "$POS_USER" -c \
  "cd '${DECOY_DIR}' && env HOME='${DECOY_DIR}' XDG_CONFIG_HOME='${DECOY_DIR}/.config' XDG_STATE_HOME='${DECOY_DIR}/.state' '${BIN_PATH}' --exact production_positive_establishes_local_user_context_without_supplied_path --ignored --nocapture"

echo "=== Negative production demonstration (user=${NEG_USER}, launch-only + HC04 decoy) ==="
su -s /bin/sh "$NEG_USER" -c \
  "cd '${DECOY_DIR}' && '${BIN_PATH}' --exact production_negative_launch_only_and_hc04_in_ephemeral_user --ignored --nocapture"

echo "Production host-context demonstration passed (positive + launch-only + HC04)."
