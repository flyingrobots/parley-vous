#!/bin/sh
# Mutate only the TypeScript sanity checkout in disposable copies of the Holmes scratch clone.
# Each copy starts from the green scratch tree, including node_modules.

set -eu
HOLMES=$TMPDIR/…
SRC="$HOLMES/scratch/full"
OUT="$HOLMES/outputs"
WF=".github/workflows/release-parley-vous.yml"

mutate_sanity_fetch() {
  dest=$1
  mode=$2
  rm -rf "$dest"
  mkdir -p "$dest"
  # Copy tracked tree plus installed deps; do not copy the source .git writable state into the sealed worktree.
  git -C "$SRC" clone --no-hardlinks "$SRC" "$dest" >/dev/null
  # Reuse installed modules from the green scratch clone.
  cp -R "$SRC/node_modules" "$dest/node_modules"
  python3 - "$dest/$WF" "$mode" <<'PY'
import pathlib, sys
path = pathlib.Path(sys.argv[1])
mode = sys.argv[2]
text = path.read_text()
marker = "  sanity:\n"
idx = text.find(marker)
if idx < 0:
    raise SystemExit("sanity job not found")
head, tail = text[:idx], text[idx:]
old = "      - uses: actions/checkout@v4\n        with:\n          fetch-depth: 0\n"
if old not in tail:
    raise SystemExit("sanity checkout fetch-depth block not found")
if mode == "omit":
    new = "      - uses: actions/checkout@v4\n"
elif mode == "depth1":
    new = "      - uses: actions/checkout@v4\n        with:\n          fetch-depth: 1\n"
else:
    raise SystemExit(f"unknown mode {mode}")
tail = tail.replace(old, new, 1)
path.write_text(head + tail)
print(f"mutated {path} mode={mode}")
PY
}

run_named() {
  dest=$1
  label=$2
  pattern=$3
  stdout="$OUT/${label}.stdout"
  stderr="$OUT/${label}.stderr"
  set +e
  (cd "$dest" && bun test scripts/release.test.ts --test-name-pattern "$pattern") >"$stdout" 2>"$stderr"
  status=$?
  set -e
  echo "$status" > "$OUT/${label}.exit"
  echo "${label}_exit=$status"
}

mutate_sanity_fetch "$HOLMES/scratch/mut-omit" omit
mutate_sanity_fetch "$HOLMES/scratch/mut-depth1" depth1

echo "=== omit fetch-depth: new pin-history test ==="
run_named "$HOLMES/scratch/mut-omit" mut-omit-pin-test "the TypeScript release sanity job checks out the history the pin ancestry check needs"

echo "=== omit fetch-depth: existing generate:check history test ==="
run_named "$HOLMES/scratch/mut-omit" mut-omit-generate-history "every job that runs generate:check checks out the full history"

echo "=== depth 1: new pin-history test ==="
run_named "$HOLMES/scratch/mut-depth1" mut-depth1-pin-test "the TypeScript release sanity job checks out the history the pin ancestry check needs"

echo "=== omit copy still has gate fetch-depth 0? ==="
python3 - "$HOLMES/scratch/mut-omit/$WF" <<'PY'
import pathlib, sys
text = pathlib.Path(sys.argv[1]).read_text().splitlines()
# print checkout lines with nearby job context by scanning
job = None
for i, line in enumerate(text, 1):
    if line.endswith(":") and not line.startswith(" ") and not line.startswith("#"):
        pass
    if line.startswith("  ") and line.endswith(":") and not line.startswith("    "):
        job = line.strip()[:-1]
    if "fetch-depth" in line or "actions/checkout@v4" in line:
        print(f"{i}:{job}:{line}")
PY
