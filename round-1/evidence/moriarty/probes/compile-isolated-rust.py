#!/usr/bin/env python3
"""Compile the isolated native probe against pipelined rlibs from the sealed cargo test.

Direct rustc needs --extern crate=path for every dependency. Search paths alone did not resolve
the hashed pipelined rlibs in earlier attempts.
"""
import os
import subprocess
import sys

ROOT = "$TMPDIR/…"
RLIB_ROOT = os.path.join(ROOT, "cargo-target/debug/build")
SRC = os.path.join(ROOT, "probes/src/isolated.rs")
OUT = os.path.join(ROOT, "probes/bin/moriarty-isolated-probe")
os.makedirs(os.path.dirname(OUT), exist_ok=True)

rlibs = []
for dirpath, _, files in os.walk(RLIB_ROOT):
    for name in files:
        if name.endswith(".rlib"):
            rlibs.append(os.path.join(dirpath, name))

def crate_name(path):
    base = os.path.basename(path)
    stem = base[3:-5]
    return stem.rsplit("-", 1)[0]

cmd = ["rustc", SRC, "--edition", "2021", "-o", OUT]
seen_l = set()
for path in sorted(rlibs):
    libdir = os.path.dirname(path)
    if libdir not in seen_l:
        cmd.extend(["-L", f"dependency={libdir}"])
        seen_l.add(libdir)
    cmd.extend(["--extern", f"{crate_name(path)}={path}"])

print("COMMAND", " ".join(cmd), file=sys.stderr)
result = subprocess.run(cmd, cwd=os.path.join(ROOT, "probes"))
sys.exit(result.returncode)
