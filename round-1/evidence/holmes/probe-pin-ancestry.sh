#!/bin/sh
# Compare pin ancestry for the sealed head under a full clone and a depth-1 clone.
# Does not mutate the sealed worktree. Writes clones under holmes scratch.

set -eu
HOLMES=$TMPDIR/…
SRC=$TMPDIR/…
PIN=83dd6931ec980e295221e7a9dbbb89fb708fa0bf
HEAD=76e5d1f225f0d9edd623205c69a1d2e9f92f3177
OUT="$HOLMES/outputs"
SCRATCH="$HOLMES/scratch"

mkdir -p "$OUT" "$SCRATCH"

echo "source_head=$(git -C "$SRC" rev-parse HEAD)"
echo "pin=$PIN"

# Depth-1 clone of the sealed head. file:// is required for --depth with a local path.
rm -rf "$SCRATCH/shallow"
git clone -q --depth 1 "file://$SRC" "$SCRATCH/shallow"
echo "shallow_head=$(git -C "$SCRATCH/shallow" rev-parse HEAD)"
echo "shallow_is_shallow=$(git -C "$SCRATCH/shallow" rev-parse --is-shallow-repository)"
echo "shallow_commit_count=$(git -C "$SCRATCH/shallow" rev-list --count HEAD)"

if git -C "$SCRATCH/shallow" cat-file -t "$PIN" >/dev/null 2>"$OUT/shallow-pin-cat-file.stderr"; then
  echo "shallow_pin_object=present"
else
  echo "shallow_pin_object=absent"
  echo "shallow_pin_cat_file_stderr=$(cat "$OUT/shallow-pin-cat-file.stderr")"
fi

set +e
git -C "$SCRATCH/shallow" merge-base --is-ancestor "$PIN" HEAD
shallow_anc=$?
set -e
echo "shallow_is_ancestor_exit=$shallow_anc"

# Full clone already exists at scratch/full from the earlier clone of the worktree.
FULL="$SCRATCH/full"
echo "full_head=$(git -C "$FULL" rev-parse HEAD)"
echo "full_is_shallow=$(git -C "$FULL" rev-parse --is-shallow-repository)"
if git -C "$FULL" cat-file -t "$PIN" >/dev/null 2>"$OUT/full-pin-cat-file.stderr"; then
  echo "full_pin_object=present"
else
  echo "full_pin_object=absent"
fi
set +e
git -C "$FULL" merge-base --is-ancestor "$PIN" HEAD
full_anc=$?
set -e
echo "full_is_ancestor_exit=$full_anc"

# Toy two-commit experiment matching the new fixture, independent of workflow YAML.
TOY="$SCRATCH/toy-ancestry"
rm -rf "$TOY"
mkdir -p "$TOY/full"
git -C "$TOY/full" init -q
git -C "$TOY/full" -c commit.gpgsign=false -c user.name=t -c user.email=t@example.test commit --allow-empty -qm init >/dev/null 2>&1 || true
# Match the fixture: two content commits, parent is first content commit.
rm -rf "$TOY/full"
mkdir -p "$TOY/full"
git -C "$TOY/full" init -q
printf 'one\n' > "$TOY/full/f"
git -C "$TOY/full" add f
git -C "$TOY/full" -c commit.gpgsign=false -c user.name=t -c user.email=t@example.test commit -qm one
parent=$(git -C "$TOY/full" rev-parse HEAD)
printf 'two\n' > "$TOY/full/f"
git -C "$TOY/full" -c commit.gpgsign=false -c user.name=t -c user.email=t@example.test commit -qam two
git clone -q --depth 1 "file://$TOY/full" "$TOY/shallow"
git clone -q "file://$TOY/full" "$TOY/deep"
set +e
git -C "$TOY/shallow" merge-base --is-ancestor "$parent" HEAD
toy_shallow=$?
git -C "$TOY/deep" merge-base --is-ancestor "$parent" HEAD
toy_deep=$?
set -e
echo "toy_parent=$parent"
echo "toy_shallow_is_ancestor_exit=$toy_shallow"
echo "toy_deep_is_ancestor_exit=$toy_deep"

# Expected head identity
if [ "$(git -C "$SCRATCH/shallow" rev-parse HEAD)" != "$HEAD" ]; then
  echo "ERROR: shallow clone is not the sealed head"
  exit 1
fi
if [ "$(git -C "$FULL" rev-parse HEAD)" != "$HEAD" ]; then
  echo "ERROR: full clone is not the sealed head"
  exit 1
fi
