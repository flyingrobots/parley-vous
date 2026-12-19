#!/usr/bin/env python3
"""Independent comparison of hello.graphql and greeting.schema.json."""
from __future__ import annotations

import json
import re
from pathlib import Path

ROOT = Path("$TMPDIR/…")
sdl = (ROOT / "schema/hello.graphql").read_text()
schema = json.loads((ROOT / "src/greeting.schema.json").read_text())

msg = re.search(
    r'type HelloGreeting @parley_vous_message\(id: "([^"]+)", version: "([^"]+)", title: "([^"]+)"\) (@parley_vous_open|@parley_vous_closed) \{([^}]+)\}',
    sdl,
    re.S,
)
fields = []
for line in msg.group(5).splitlines():
    line = line.strip()
    if not line:
        continue
    m = re.match(r"(\w+):\s+(\w+)(!)?(.*)", line)
    fields.append(
        {
            "name": m.group(1),
            "type": m.group(2),
            "required": m.group(3) == "!",
            "directives": m.group(4).strip(),
        }
    )

sdl_required = [f["name"] for f in fields if f["required"]]
schema_required = schema.get("required", [])
schema_props = schema.get("properties", {})

report = {
    "sdl_id": msg.group(1),
    "sdl_version": msg.group(2),
    "sdl_title": msg.group(3),
    "sdl_open": msg.group(4),
    "sdl_fields": fields,
    "schema_title": schema.get("title"),
    "schema_required": schema_required,
    "schema_properties": sorted(schema_props),
    "schema_additionalProperties": schema.get("additionalProperties"),
    "required_equal": sdl_required == schema_required,
    "property_names_equal": sorted(sdl_required) == sorted(schema_props),
    "open_matches_additionalProperties": (msg.group(4) == "@parley_vous_open") == (schema.get("additionalProperties") is True),
    "schema_id_const": schema_props.get("_schema", {}).get("properties", {}).get("id", {}).get("const"),
    "schema_version_const": schema_props.get("_schema", {}).get("properties", {}).get("version", {}).get("const"),
    "greeting_minLength": schema_props.get("greeting", {}).get("minLength"),
    "target_minLength": schema_props.get("target", {}).get("minLength"),
    "event_const": schema_props.get("event", {}).get("const"),
}
print(json.dumps(report, indent=2))
Path("$TMPDIR/…").write_text(
    json.dumps(report, indent=2) + "\n"
)
