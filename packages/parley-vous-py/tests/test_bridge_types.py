"""The generated bridge payload types, parley_vous_bridge.py (flyingrobots/parley-vous#330).

An embedded protocol message is a JSON object the payload carries as it is (owner decision of
2026-12-04, ADR 0001 Decision 2): its type is a plain mapping of names to values, so a TypedDict
built around a message holds the very object the caller gave it, whatever its numbers are (an
`int` of any size, a `decimal.Decimal`), with a `None` member kept and an absent one absent. The
module is types only: it parses, converts and validates nothing, and it gives a payload no
`_schema` identity.

Run from the package directory with `python3 -m unittest discover -s tests`.
"""
import decimal
import os
import sys
import typing
import unittest

PACKAGE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, PACKAGE)

import parley_vous_bridge as bridge  # noqa: E402

# Oracle: the bridge SDL, spec/parley-vous-bridge.graphql: each field typed ProtocolMessage.
EMBEDDED = {
    "StartOutcome": ["line"],
    "EmitRequest": ["record"],
    "EmitOutcome": ["line", "sidecar"],
    "EndOutcome": ["line"],
    "ReadRequest": ["query"],
    "ReadAnswer": ["answer"],
}
PAYLOADS = [
    "AbortOutcome",
    "CloseOutcome",
    "EmitOutcome",
    "EmitRequest",
    "EndOutcome",
    "Identity",
    "ReadAnswer",
    "ReadRequest",
    "StartConfiguration",
    "StartOutcome",
    "ToolDeclaration",
]


class EmbeddedMessages(unittest.TestCase):
    def test_every_embedded_message_is_typed_as_a_plain_mapping_of_names_to_values(self):
        seen = 0
        for payload, fields in EMBEDDED.items():
            hints = typing.get_type_hints(getattr(bridge, payload))
            for field in fields:
                self.assertEqual(hints[field], typing.Dict[str, typing.Any], f"{payload}.{field}")
                seen += 1
        self.assertEqual(seen, 7)

    def test_a_payload_holds_the_callers_message_object_unconverted(self):
        record = {
            "event": "result",
            "count": 2**80,
            "price": decimal.Decimal("1.10"),
            "note": None,
            "_schema": {"id": "count.result", "version": "1.0.0"},
        }
        request = bridge.EmitRequest(record=record, route="stdout")
        self.assertIs(request["record"], record)
        self.assertEqual(request["record"]["count"], 2**80)
        self.assertEqual(str(request["record"]["price"]), "1.10")
        self.assertIn("note", request["record"])
        self.assertIsNone(request["record"]["note"])
        self.assertNotIn("remedy", request["record"])


class TypesOnly(unittest.TestCase):
    def test_the_module_declares_the_eleven_payloads_and_no_schema_identity_or_line(self):
        for name in PAYLOADS:
            self.assertTrue(hasattr(bridge, name), name)
        for name in ["Line", "SCHEMA_ID", "SCHEMA_VERSION"]:
            self.assertFalse(hasattr(bridge, name), name)
        for name in PAYLOADS:
            self.assertNotIn("_schema", typing.get_type_hints(getattr(bridge, name)), name)


if __name__ == "__main__":
    unittest.main()
