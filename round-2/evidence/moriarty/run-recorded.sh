#!/bin/zsh
# Record a command's cwd, argv, exit, stdout and stderr.
set -u
if [[ $# -lt 3 ]]; then
  echo "usage: run-recorded.sh OUTDIR CWD -- command..." >&2
  exit 2
fi
OUTDIR=$1
CWD=$2
shift 2
if [[ ${1:-} != -- ]]; then
  echo "expected -- before command" >&2
  exit 2
fi
shift
mkdir -p "$OUTDIR"
{
  echo "cwd: $CWD"
  echo -n "command:"
  for a in "$@"; do
    printf ' %q' "$a"
  done
  echo
  echo "started: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
} > "$OUTDIR/command.txt"
(
  cd "$CWD" || exit 127
  "$@"
) > "$OUTDIR/stdout.txt" 2> "$OUTDIR/stderr.txt"
EC=$?
echo "$EC" > "$OUTDIR/exit.txt"
echo "finished: $(date -u +%Y-%m-%dT%H:%M:%SZ)" >> "$OUTDIR/command.txt"
echo "exit: $EC" >> "$OUTDIR/command.txt"
exit 0
