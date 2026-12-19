#!/usr/bin/env bash
# Capture a probe as M-A-n artifacts. Usage: run-capture.sh OUTDIR -- command...
set -u
OUT="$1"
shift
if [[ "${1:-}" == "--" ]]; then shift; fi
mkdir -p "$OUT"
{
  echo "cwd=$(pwd)"
  echo "date=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "command=$(printf '%q ' "$@")"
  echo "HOME=${HOME-}"
  echo "CARGO_HOME=${CARGO_HOME-}"
  echo "CARGO_TARGET_DIR=${CARGO_TARGET_DIR-}"
  echo "CARGO_INCREMENTAL=${CARGO_INCREMENTAL-}"
} > "$OUT/meta.txt"
"$@" > "$OUT/stdout.txt" 2> "$OUT/stderr.txt"
ec=$?
echo "$ec" > "$OUT/exit.txt"
echo "exit=$ec" >> "$OUT/meta.txt"
exit "$ec"
