#!/usr/bin/env bash
# Runs inside the ephemeral Linux container. Worktree is mounted read-only at $TMPDIR/…
set -euo pipefail
export PATH="/usr/local/cargo/bin:$PATH"
export CARGO_HOME=/case/cargo-home-moriarty
export CARGO_TARGET_DIR=/case/cargo-target-moriarty-linux
export CARGO_INCREMENTAL=0
export RUSTUP_TOOLCHAIN=1.100.1-aarch64-unknown-linux-gnu
export RUSTUP_HOME=/usr/local/rustup
EV=/case/evidence/moriarty
SRC=$TMPDIR/…
mkdir -p "$EV/M-A-3" "$EV/M-A-4" "$EV/M-A-6" /case/cargo-target-moriarty-linux

{
  echo "uname=$(uname -a)"
  echo "rustc=$(rustc --version)"
  echo "cargo=$(cargo --version)"
  echo "id=$(id)"
  echo "head=$(git -C "$SRC" rev-parse HEAD 2>/dev/null || echo git-unavailable)"
} | tee "$EV/M-A-3/container-identity.txt"

cd "$SRC"

# Compile and run the crate's host_context tests in Linux.
set +e
cargo test -p parley-vous --all-features --locked --offline --lib host_context -- --nocapture \
  > "$EV/M-A-3/lib-stdout.txt" 2> "$EV/M-A-3/lib-stderr.txt"
echo $? > "$EV/M-A-3/lib-exit.txt"
cargo test -p parley-vous --all-features --locked --offline --test host_context -- --nocapture \
  > "$EV/M-A-3/int-stdout.txt" 2> "$EV/M-A-3/int-stderr.txt"
echo $? > "$EV/M-A-3/int-exit.txt"
set -e

# Locate the compiled host_context integration test binary.
BIN="$(find "$CARGO_TARGET_DIR" -type f -name 'host_context-*' -perm -111 | head -n 1)"
echo "BIN=$BIN" | tee "$EV/M-A-3/bin-path.txt"
if [[ -z "$BIN" || ! -x "$BIN" ]]; then
  echo "failed to locate host_context test binary" | tee "$EV/M-A-3/bin-path.txt"
  exit 1
fi

# Production demonstration script, previously inspected.
set +e
bash "$SRC/scripts/check-host-context-production.sh" "$BIN" \
  > "$EV/M-A-3/prod-stdout.txt" 2> "$EV/M-A-3/prod-stderr.txt"
echo $? > "$EV/M-A-3/prod-exit.txt"
set -e

# Compile public API probe against the read-only worktree.
cd /case/evidence/moriarty/probes/api-escape
export CARGO_TARGET_DIR=/case/cargo-target-moriarty-linux/api-escape
set +e
cargo build --offline > "$EV/M-A-4/probe-build-stdout.txt" 2> "$EV/M-A-4/probe-build-stderr.txt"
echo $? > "$EV/M-A-4/probe-build-exit.txt"
set -e
PROBE=/case/cargo-target-moriarty-linux/api-escape/debug/moriarty-api-escape

# Known-bad control: run production positive test as root without ephemeral user/config.
set +e
"$BIN" --exact production_positive_establishes_local_user_context_without_supplied_path --ignored --nocapture \
  > "$EV/M-A-6/known-bad-root-stdout.txt" 2> "$EV/M-A-6/known-bad-root-stderr.txt"
echo $? > "$EV/M-A-6/known-bad-root-exit.txt"
set -e

# Adversarial production-path probes.
if [[ -x "$PROBE" ]]; then
  bash /case/evidence/moriarty/probes/linux-adversarial.sh "$PROBE" "$EV/M-A-4"
  echo $? > "$EV/M-A-4/exit.txt"
else
  echo "probe binary missing" > "$EV/M-A-4/exit.txt"
fi

echo linux-run-complete
