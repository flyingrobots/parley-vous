#!/bin/zsh
# Build examples/hello/typescript from packed artifacts, matching the test's pack path
# (npm pack --ignore-scripts) rather than README listing 1. Bounded, no public install.
set -euo pipefail
CASE=$TMPDIR/…
REPO="$CASE/scratch/repo"
ROOT="$CASE/scratch/moriarty/consumer-root"
OUT="$CASE/evidence/moriarty/setup"
mkdir -p "$OUT" "$ROOT/tarballs" "$ROOT/tool" "$ROOT/run" "$ROOT/artifacts"
export TMPDIR="$CASE/scratch/moriarty/tmp"
export HOME="$ROOT/home"
export XDG_STATE_HOME="$ROOT/state"
export PARLEY_VOUS_HISTORY=off
export npm_config_cache="$ROOT/npm-cache"
export npm_config_userconfig="$ROOT/user.npmrc"
export npm_config_globalconfig="$ROOT/global.npmrc"
mkdir -p "$HOME" "$XDG_STATE_HOME" "$npm_config_cache"
: > "$npm_config_userconfig"
: > "$npm_config_globalconfig"

cd "$REPO"
# Stage is already present; pack with ignore-scripts like the test.
npm pack --ignore-scripts --workspace parley-vous --pack-destination "$ROOT/tarballs" \
  >"$OUT/npm-pack-parley.stdout" 2>"$OUT/npm-pack-parley.stderr"
echo $? > "$OUT/npm-pack-parley.exit"
npm pack --ignore-scripts --workspace @flyingrobots/secret-shapes --pack-destination "$ROOT/tarballs" \
  >"$OUT/npm-pack-secret.stdout" 2>"$OUT/npm-pack-secret.stderr"
echo $? > "$OUT/npm-pack-secret.exit"

PARLEY_TGZ=$(command ls "$ROOT/tarballs"/parley-vous-*.tgz)
SECRET_TGZ=$(command ls "$ROOT/tarballs"/flyingrobots-secret-shapes-*.tgz)
echo "$PARLEY_TGZ" > "$OUT/parley-tarball.path"
echo "$SECRET_TGZ" > "$OUT/secret-tarball.path"
shasum -a 256 "$PARLEY_TGZ" "$SECRET_TGZ" > "$OUT/tarball-sha256.txt"

# Copy example from sealed tree bytes via scratch (same head).
rm -rf "$ROOT/tool"
mkdir -p "$ROOT/tool"
cp -R "$REPO/examples/hello/typescript/." "$ROOT/tool/"
cd "$ROOT/tool"
npm install --ignore-scripts --no-audit --no-fund --prefer-offline "$PARLEY_TGZ" "$SECRET_TGZ" \
  >"$OUT/npm-install.stdout" 2>"$OUT/npm-install.stderr"
echo $? > "$OUT/npm-install.exit"

# Confirm not a workspace link
python3.13 - <<PY
import os, json, hashlib, pathlib
tool = pathlib.Path("$ROOT/tool")
pkg = tool/"node_modules"/"parley-vous"
print("is_symlink", pkg.is_symlink())
print("realpath", pkg.resolve())
print("within_repo", str(pkg.resolve()).startswith("$REPO"))
lock = json.loads((tool/"package-lock.json").read_text())
entry = lock["packages"]["node_modules/parley-vous"]
print("lock_link", entry.get("link"))
print("lock_integrity", entry.get("integrity"))
wasm = (pkg/"core"/"parley-vous.wasm").read_bytes()
ident = json.loads((pkg/"core"/"identity.json").read_text())
print("wasm_sha256", hashlib.sha256(wasm).hexdigest())
print("identity_coreSha256", ident["coreSha256"])
print("wasm_matches_pin", hashlib.sha256(wasm).hexdigest() == ident["coreSha256"])
PY

bun run build >"$OUT/build.stdout" 2>"$OUT/build.stderr"
echo $? > "$OUT/build.exit"
test -f "$ROOT/tool/dist/hello.js"
shasum -a 256 "$ROOT/tool/dist/hello.js" > "$OUT/built-entry.sha256"
echo "setup_ok"
