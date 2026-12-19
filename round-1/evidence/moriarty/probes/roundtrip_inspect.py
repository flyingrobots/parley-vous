#!/usr/bin/env python3
"""Compare hello-rust output with its input as bytes and as JSON."""
import json
import sys
from pathlib import Path

inp = Path(sys.argv[1]).read_bytes()
out = Path(sys.argv[2]).read_bytes()
print("input_bytes", len(inp))
print("output_bytes", len(out))
print("bytes_equal", inp == out)
print("input_has_cr", b"\r" in inp)
print("output_has_cr", b"\r" in out)

def json_lines(data: bytes):
    text = data.decode("utf-8")
    return [json.loads(line) for line in text.split("\n") if line]

print("json_equal", json_lines(inp) == json_lines(out))
print("input_line_count", len(json_lines(inp)))
print("output_line_count", len(json_lines(out)))
if json_lines(inp):
    first = json_lines(inp)[0]
    print("input_first_event", first.get("event"))
    print("input_first_run", first.get("run"))
    print("input_first_seq", first.get("seq"))
if json_lines(out):
    first = json_lines(out)[0]
    print("output_first_event", first.get("event"))
    print("output_first_run", first.get("run"))
    print("output_first_seq", first.get("seq"))
