#!/bin/sh
# Probe: README run path, byte vs JSON equality, defect refusal, writer absence.
set -eu
SCRATCH=${SCRATCH:?}
EV=${EV:?}
OUT=$EV/runs/readme-roundtrip
mkdir -p "$OUT"
cd "$SCRATCH"

RUSTUP_BIN=~/.rustup/toolchains/1.100.1-aarch64-apple-darwin/bin
PATH="$RUSTUP_BIN:$PATH"
export PATH

{
  echo "cwd=$SCRATCH"
  echo "cmd=cargo build --manifest-path examples/hello/rust/Cargo.toml --locked"
} > "$OUT/build.meta.txt"
cargo build --manifest-path examples/hello/rust/Cargo.toml --locked > "$OUT/build.stdout" 2> "$OUT/build.stderr"
echo $? > "$OUT/build.exit"

{
  echo "workspace_binary=$(test -x target/debug/hello-rust && echo present || echo missing)"
  echo "readme_binary=$(test -x examples/hello/rust/target/debug/hello-rust && echo present || echo missing)"
  command ls -la target/debug/hello-rust || true
  command ls -la examples/hello/rust/target/debug/hello-rust || true
} > "$OUT/binary-locations.txt"

# README command as written
{
  echo "cmd=examples/hello/rust/target/debug/hello-rust"
} > "$OUT/readme-run.meta.txt"
set +e
examples/hello/rust/target/debug/hello-rust </dev/null > "$OUT/readme-run.stdout" 2> "$OUT/readme-run.stderr"
echo $? > "$OUT/readme-run.exit"
set -e

# Produce TypeScript hello stdout the same way the test does, writing artifacts under OUT.
PROBE_SCRATCH=$(mktemp -d "${TMPDIR:-/tmp}/hello-rust-probe-XXXXXX")
PROBE_SCRATCH=$(python3 -c 'import os,sys; print(os.path.realpath(sys.argv[1]))' "$PROBE_SCRATCH")
echo "$PROBE_SCRATCH" > "$OUT/probe-scratch-path.txt"
HOME_SAVE=$HOME
export HOME=$PROBE_SCRATCH
export XDG_STATE_HOME=$PROBE_SCRATCH/state
export PARLEY_VOUS_HISTORY=off
export npm_config_cache=$PROBE_SCRATCH/npm-cache
export npm_config_userconfig=$PROBE_SCRATCH/user.npmrc
export npm_config_globalconfig=$PROBE_SCRATCH/global.npmrc

mkdir -p "$PROBE_SCRATCH/tarballs" "$PROBE_SCRATCH/consumer" "$PROBE_SCRATCH/run"
npm pack --ignore-scripts --workspace parley-vous --pack-destination "$PROBE_SCRATCH/tarballs" > "$OUT/npm-pack-parley.stdout" 2> "$OUT/npm-pack-parley.stderr"
npm pack --ignore-scripts --workspace @flyingrobots/secret-shapes --pack-destination "$PROBE_SCRATCH/tarballs" > "$OUT/npm-pack-shapes.stdout" 2> "$OUT/npm-pack-shapes.stderr"
PARLEY_TGZ=$(command ls "$PROBE_SCRATCH/tarballs"/parley-vous-*.tgz)
SHAPES_TGZ=$(command ls "$PROBE_SCRATCH/tarballs"/flyingrobots-secret-shapes-*.tgz)
cp -R examples/hello/typescript/. "$PROBE_SCRATCH/consumer/"
(
  cd "$PROBE_SCRATCH/consumer"
  npm install --ignore-scripts --no-audit --no-fund --prefer-offline "$PARLEY_TGZ" "$SHAPES_TGZ" > "$OUT/npm-install.stdout" 2> "$OUT/npm-install.stderr"
  bun run build > "$OUT/hello-build.stdout" 2> "$OUT/hello-build.stderr"
)
(
  cd "$PROBE_SCRATCH/run"
  bun run "$PROBE_SCRATCH/consumer/dist/hello.js" greet > "$OUT/hello.stdout" 2> "$OUT/hello.stderr"
)
echo $? > "$OUT/hello.exit"

# Round-trip with the workspace binary
set +e
target/debug/hello-rust < "$OUT/hello.stdout" > "$OUT/echo.stdout" 2> "$OUT/echo.stderr"
echo $? > "$OUT/echo.exit"
set -e

python3 - <<PY > "$OUT/compare.txt"
import json
from pathlib import Path
out = Path("$OUT")
hello = out.joinpath("hello.stdout").read_bytes()
echo = out.joinpath("echo.stdout").read_bytes()
print("hello_bytes", len(hello))
print("echo_bytes", len(echo))
print("bytes_equal", hello == echo)
def lines(b):
    return [json.loads(line) for line in b.decode().splitlines() if line]
print("json_equal", lines(hello) == lines(echo))
print("hello_line_count", len(lines(hello)))
print("contains_hello_greeting", b"hello.greeting" in hello)
runs = [json.loads(line).get("run") for line in hello.decode().splitlines() if line]
print("hello_runs", runs)
PY

# Invalid JSON must fail
set +e
printf '%s\n' 'not-json' | target/debug/hello-rust > "$OUT/invalid.stdout" 2> "$OUT/invalid.stderr"
echo $? > "$OUT/invalid.exit"
set -e

# Empty stdin
set +e
target/debug/hello-rust </dev/null > "$OUT/empty.stdout" 2> "$OUT/empty.stderr"
echo $? > "$OUT/empty.exit"
set -e

# Source still has no Adapter/writer call
rg -n "Adapter|emit\(|::write" examples/hello/rust/src/main.rs > "$OUT/writer-grep.txt" || true

export HOME=$HOME_SAVE
echo done
