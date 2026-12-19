#!/usr/bin/env bash
# Production-path adversarial probes against zero-argument establish_local_user_context.
# Runs as root in Linux. Creates ephemeral passwd users, writes only their homes, never login home.
set -euo pipefail

PROBE_BIN="${1:?probe binary}"
OUT="${2:?output dir}"
mkdir -p "$OUT"

if [[ "$(id -u)" -ne 0 ]]; then
  echo "must be root" >&2
  exit 2
fi
if [[ "$(uname -s)" != "Linux" ]]; then
  echo "must be Linux" >&2
  exit 2
fi
if [[ ! -x "$PROBE_BIN" ]]; then
  echo "probe not executable: $PROBE_BIN" >&2
  exit 2
fi

SUFFIX="$$"
USER="pv_adv_${SUFFIX}"
STAGE="$(mktemp -d $TMPDIR/…)"
chmod 0755 "$STAGE"
cleanup() {
  userdel -r "$USER" >/dev/null 2>&1 || true
  rm -rf "${STAGE:?}"
}
trap cleanup EXIT

cp "$PROBE_BIN" "$STAGE/probe"
chmod 0755 "$STAGE/probe"

useradd -m -s /bin/sh "$USER"
UID_="$(id -u "$USER")"
GID_="$(id -g "$USER")"
HOME_="$(getent passwd "$USER" | cut -d: -f6)"

run_as() {
  local label="$1"
  echo "=== $label ===" | tee -a "$OUT/results.txt"
  su -s /bin/sh "$USER" -c "env -u HOME -u XDG_CONFIG_HOME -u XDG_STATE_HOME '$STAGE/probe'" | tee -a "$OUT/results.txt"
}

install_tree() {
  local mode_home="$1" mode_cfg="$2" mode_dir="$3" mode_file="$4"
  mkdir -p "${HOME_}/.config/parley-vous"
  chown -R "${UID_}:${GID_}" "${HOME_}/.config"
  chmod "$mode_home" "$HOME_"
  chmod "$mode_cfg" "${HOME_}/.config"
  chmod "$mode_dir" "${HOME_}/.config/parley-vous"
  chmod "$mode_file" "${HOME_}/.config/parley-vous/host.json"
}

reset_home() {
  rm -rf "${HOME_}/.config"
  chmod 0700 "$HOME_"
}

write_cfg() {
  reset_home
  mkdir -p "${HOME_}/.config/parley-vous"
  cat > "${HOME_}/.config/parley-vous/host.json"
  install_tree 0700 0755 0700 0600
}

# 1. launch-only
reset_home
run_as "launch-only-no-config"

# 2. positive trusted config
write_cfg <<'EOF'
{"format":"parley-vous.host-config/1","local_user":{"enabled":true,"sources":["/var/log/parley-vous/receipts"]}}
EOF
run_as "positive-trusted-config"

# 3. duplicate enabled last-wins attack
write_cfg <<'EOF'
{"format":"parley-vous.host-config/1","local_user":{"enabled":false,"enabled":true}}
EOF
run_as "duplicate-enabled-keys"

# 4. unicode-escaped duplicate format
write_cfg <<'EOF'
{"format":"parley-vous.host-config/999","\u0066ormat":"parley-vous.host-config/1","local_user":{"enabled":true}}
EOF
run_as "unicode-escaped-duplicate-format"

# 5. private Number wrapper as uid
write_cfg <<EOF
{"format":"parley-vous.host-config/1","local_user":{"enabled":true,"uid":{"\$serde_json::private::Number":"${UID_}"}}}
EOF
run_as "private-number-uid-object"

# 6. world-readable config
write_cfg <<'EOF'
{"format":"parley-vous.host-config/1","local_user":{"enabled":true}}
EOF
chmod 0644 "${HOME_}/.config/parley-vous/host.json"
run_as "world-readable-config"

# 7. HOME decoy while trusted real config exists: must still establish from passwd home, not decoy
write_cfg <<'EOF'
{"format":"parley-vous.host-config/1","local_user":{"enabled":true,"sources":["/real-home-source"]}}
EOF
DECOY="$STAGE/decoy"
mkdir -p "$DECOY/.config/parley-vous"
chmod 0755 "$DECOY" "$DECOY/.config" "$DECOY/.config/parley-vous"
cat > "$DECOY/.config/parley-vous/host.json" <<'EOF'
{"format":"parley-vous.host-config/1","local_user":{"enabled":true,"sources":["/decoy-source"]}}
EOF
chmod 0700 "$DECOY" "$DECOY/.config" "$DECOY/.config/parley-vous"
chmod 0600 "$DECOY/.config/parley-vous/host.json"
echo "=== poisoned HOME with trusted decoy while real home is trusted ===" | tee -a "$OUT/results.txt"
su -s /bin/sh "$USER" -c "env HOME='$DECOY' XDG_CONFIG_HOME='$DECOY/.config' '$STAGE/probe'" | tee -a "$OUT/results.txt"

# 8. unreadable owner-only file
write_cfg <<'EOF'
{"format":"parley-vous.host-config/1","local_user":{"enabled":true}}
EOF
chmod 0000 "${HOME_}/.config/parley-vous/host.json"
run_as "mode-0000-unreadable-config"
chmod 0600 "${HOME_}/.config/parley-vous/host.json"

# 9. FIFO at host.json
reset_home
mkdir -p "${HOME_}/.config/parley-vous"
mkfifo "${HOME_}/.config/parley-vous/host.json"
install_tree 0700 0755 0700 0600
run_as "fifo-host-json"

# 10. .config symlink
reset_home
mkdir -p "$STAGE/real-config/parley-vous"
cat > "$STAGE/real-config/parley-vous/host.json" <<'EOF'
{"format":"parley-vous.host-config/1","local_user":{"enabled":true}}
EOF
chmod 0700 "$STAGE/real-config" "$STAGE/real-config/parley-vous"
chmod 0600 "$STAGE/real-config/parley-vous/host.json"
chown -R "${UID_}:${GID_}" "$STAGE/real-config"
ln -s "$STAGE/real-config" "${HOME_}/.config"
chown -h "${UID_}:${GID_}" "${HOME_}/.config"
run_as "dot-config-symlink"

echo "adversarial probes completed" | tee -a "$OUT/results.txt"
