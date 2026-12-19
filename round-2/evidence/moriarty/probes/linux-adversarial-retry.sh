#!/usr/bin/env bash
set -euo pipefail
export PATH="/usr/local/cargo/bin:$PATH"
export CARGO_HOME=/case/cargo-home-moriarty
export CARGO_TARGET_DIR=/case/cargo-target-moriarty-linux/api-escape
export CARGO_INCREMENTAL=0
export RUSTUP_TOOLCHAIN=1.100.1-aarch64-unknown-linux-gnu
export RUSTUP_HOME=/usr/local/rustup
EV=/case/evidence/moriarty/M-A-4
mkdir -p "$EV/retry"
cd /case/evidence/moriarty/probes/api-escape
cargo build --offline > "$EV/retry/probe-build-stdout.txt" 2> "$EV/retry/probe-build-stderr.txt"
PROBE=/case/cargo-target-moriarty-linux/api-escape/debug/moriarty-api-escape
bash /case/evidence/moriarty/probes/linux-adversarial.sh "$PROBE" "$EV/retry"
echo $? > "$EV/retry/exit.txt"
