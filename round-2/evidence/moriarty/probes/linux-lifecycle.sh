#!/usr/bin/env bash
# Saved-positive vs newer refusal: establish, then revoke file trust, establish again.
set -euo pipefail
PROBE="${1:?probe}"
OUT="${2:?out}"
mkdir -p "$OUT"
SUFFIX="$$"
USER="pv_life_${SUFFIX}"
STAGE="$(mktemp -d $TMPDIR/…)"
chmod 0755 "$STAGE"
cleanup() {
  userdel -r "$USER" >/dev/null 2>&1 || true
  rm -rf "${STAGE:?}"
}
trap cleanup EXIT
cp "$PROBE" "$STAGE/probe"
chmod 0755 "$STAGE/probe"
useradd -m -s /bin/sh "$USER"
UID_="$(id -u "$USER")"
GID_="$(id -g "$USER")"
HOME_="$(getent passwd "$USER" | cut -d: -f6)"
mkdir -p "${HOME_}/.config/parley-vous"
cat > "${HOME_}/.config/parley-vous/host.json" <<'EOF'
{"format":"parley-vous.host-config/1","local_user":{"enabled":true,"sources":["/lifecycle-source"]}}
EOF
chown -R "${UID_}:${GID_}" "${HOME_}/.config"
chmod 0700 "${HOME_}" "${HOME_}/.config/parley-vous"
chmod 0755 "${HOME_}/.config"
chmod 0600 "${HOME_}/.config/parley-vous/host.json"

echo "=== first call trusted ===" | tee "$OUT/results.txt"
su -s /bin/sh "$USER" -c "'$STAGE/probe'" | tee -a "$OUT/results.txt"

echo "=== newer refusal: chmod 0644 host.json ===" | tee -a "$OUT/results.txt"
chmod 0644 "${HOME_}/.config/parley-vous/host.json"
su -s /bin/sh "$USER" -c "'$STAGE/probe'" | tee -a "$OUT/results.txt"

echo "=== restore 0600 ===" | tee -a "$OUT/results.txt"
chmod 0600 "${HOME_}/.config/parley-vous/host.json"
su -s /bin/sh "$USER" -c "'$STAGE/probe'" | tee -a "$OUT/results.txt"

echo "=== disable local_user after prior success ===" | tee -a "$OUT/results.txt"
cat > "${HOME_}/.config/parley-vous/host.json" <<'EOF'
{"format":"parley-vous.host-config/1","local_user":{"enabled":false}}
EOF
chown "${UID_}:${GID_}" "${HOME_}/.config/parley-vous/host.json"
chmod 0600 "${HOME_}/.config/parley-vous/host.json"
su -s /bin/sh "$USER" -c "'$STAGE/probe'" | tee -a "$OUT/results.txt"
