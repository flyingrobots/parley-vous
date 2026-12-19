#!/bin/sh
# Produce TypeScript hello stdout the same way scripts/hello-rust.test.ts does.
set -eu
SCRATCH=${SCRATCH:?}
OUT=${OUT:?}
REPO=$SCRATCH
TYPESCRIPT=$REPO/examples/hello/typescript
WORKDIR=$(mktemp -d "${TMPDIR:-/tmp}/moriarty-hello-ts.XXXXXX")
HOME_DIR=$WORKDIR/home
mkdir -p "$HOME_DIR" "$WORKDIR/tarballs" "$WORKDIR/consumer" "$WORKDIR/run" "$WORKDIR/state"
ENV_HOME=$HOME_DIR
export HOME=$HOME_DIR
export XDG_STATE_HOME=$WORKDIR/state
export PARLEY_VOUS_HISTORY=off
export npm_config_cache=$WORKDIR/npm-cache
export npm_config_userconfig=$WORKDIR/user.npmrc
export npm_config_globalconfig=$WORKDIR/global.npmrc
cd "$REPO"
parley=$(npm pack --ignore-scripts --workspace parley-vous --pack-destination "$WORKDIR/tarballs" | tail -n 1)
secret=$(npm pack --ignore-scripts --workspace @flyingrobots/secret-shapes --pack-destination "$WORKDIR/tarballs" | tail -n 1)
cp -R "$TYPESCRIPT/." "$WORKDIR/consumer/"
cd "$WORKDIR/consumer"
npm install --ignore-scripts --no-audit --no-fund --prefer-offline \
  "$WORKDIR/tarballs/$parley" "$WORKDIR/tarballs/$secret"
bun run build
mkdir -p "$(dirname "$OUT")"
bun run "$WORKDIR/consumer/dist/hello.js" greet > "$OUT"
printf '%s\n' "$WORKDIR" > "$OUT.workdir"
