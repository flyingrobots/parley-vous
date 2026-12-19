#!/usr/bin/env python3.12
"""Compare hello.graphql constraints with greeting.schema.json, independent of the test oracle."""
import json
from pathlib import Path

root = Path("$TMPDIR/…")
sdl = (root / "schema/hello.graphql").read_text()
schema = json.loads((root / "src/greeting.schema.json").read_text())
checks = []

def check(name, ok, detail):
    checks.append({"name": name, "ok": bool(ok), "detail": detail})

check("sdl_id", '@parley_vous_message(id: "hello.greeting", version: "1.0.0"' in sdl, "SDL declares hello.greeting@1.0.0")
check("sdl_open", "@parley_vous_open" in sdl, "SDL marks the result open")
check("schema_open", schema.get("additionalProperties") is True, "JSON Schema additionalProperties true")
check("schema_closed_ref", schema["properties"]["_schema"].get("additionalProperties") is False, "JSON Schema _schema is closed")
for field in ("event", "t", "seq", "run", "greeting", "target", "_schema"):
    check(f"required_{field}", field in schema.get("required", []), f"{field} required")
    check(f"sdl_{field}", f"{field}:" in sdl, f"{field} present in SDL")
check("event_const", schema["properties"]["event"].get("const") == "result", "event const result")
check("greeting_min", schema["properties"]["greeting"].get("minLength") == 1, "greeting minLength 1")
check("target_min", schema["properties"]["target"].get("minLength") == 1, "target minLength 1")
check("schema_id_const", schema["properties"]["_schema"]["properties"]["id"].get("const") == "hello.greeting", "schema id const")
check("schema_version_const", schema["properties"]["_schema"]["properties"]["version"].get("const") == "1.0.0", "schema version const")
failed = [c for c in checks if not c["ok"]]
print(json.dumps({"passed": not failed, "failed": failed, "checks": checks}, indent=2))
