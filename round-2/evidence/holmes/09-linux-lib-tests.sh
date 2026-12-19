#!/usr/bin/env bash
set -euo pipefail
export PATH="/usr/local/cargo/bin:${PATH}"
echo "uname=$(uname -a)"
echo "id=$(id)"
echo "rustc=$(rustc --version)"
echo "=== cargo test -p parley-vous --lib --all-features --locked ==="
cargo test -p parley-vous --lib --all-features --locked
echo "LIB_DONE"
