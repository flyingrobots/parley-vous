Scratch mutants for baker-666-r1 Moriarty. These are investigative copies, not suite inputs.

- `golden-drops-completed`: golden receipt with the `parley_runner.completed` line removed. Used to show the named-load oracle fails when a required tool record is absent.
- `truncated-restores-newline`: truncated history with a trailing newline restored. Used to show the truncated oracle fails when the last fragment is newline-terminated (`line.quarantined` rather than `line.unterminated`).
- `conflict-agreeing-copies`: conflict history with the second `(run, seq)` 2 copy made identical to the first. Used to show the conflict oracle fails when copies agree.

`scripts/run_mutant.py` was not present under the case directory. Calibrations ran the oracle scripts directly against these scratch files.
