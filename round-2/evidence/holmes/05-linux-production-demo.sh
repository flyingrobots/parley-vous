#!/usr/bin/env bash
# Bounded Linux demonstration of zero-argument establish_local_user_context().
# Source mounted read-only. Writes only inside the ephemeral container.
set -euo pipefail
export PATH="/usr/local/cargo/bin:${PATH}"
echo "uname=$(uname -a)"
echo "id=$(id)"
echo "rustc=$(rustc --version)"
echo "cargo=$(cargo --version)"
echo "HEAD=$(git rev-parse HEAD 2>/dev/null || true)"
echo "pwd=$(pwd)"
echo "=== cargo test host_context --no-run ==="
cargo test -p parley-vous --test host_context --all-features --locked --no-run
BIN="$(find "${CARGO_TARGET_DIR}" -type f -name 'host_context-*' -perm -111 ! -name '*.d' | head -n 1)"
echo "BIN=${BIN}"
if [[ -z "${BIN}" || ! -x "${BIN}" ]]; then
  echo "error: could not locate compiled host_context test binary" >&2
  find "${CARGO_TARGET_DIR}" -type f -name 'host_context*' | head
  exit 1
fi
echo "=== default cargo test host_context (ignored skipped) ==="
cargo test -p parley-vous --test host_context --all-features --locked -- --nocapture
echo "=== production demonstration script ==="
bash scripts/check-host-context-production.sh "${BIN}"
echo "LINUX_DEMO_DONE"
