#!/bin/sh
set -eu
echo "worktree_head=$(git -C $TMPDIR/… rev-parse HEAD)"
echo "scratch_head=$(git -C $TMPDIR/… rev-parse HEAD)"
echo "pin=$(python3 -c 'import json; print(json.load(open("$TMPDIR/…"))["coreSha256"])')"
echo "artifact=$(shasum -a 256 $TMPDIR/… | awk '{print $1}')"
echo "pin_copy=$(shasum -a 256 $TMPDIR/… | awk '{print $1}')"
echo "worktree_wasm=$(shasum -a 256 $TMPDIR/… | awk '{print $1}')"
echo "bytes_artifact=$(wc -c < $TMPDIR/… | tr -d ' ')"
echo "bytes_worktree=$(wc -c < $TMPDIR/… | tr -d ' ')"
cmp -s $TMPDIR/… $TMPDIR/… && echo wasm_bytes_equal=yes || echo wasm_bytes_equal=no
