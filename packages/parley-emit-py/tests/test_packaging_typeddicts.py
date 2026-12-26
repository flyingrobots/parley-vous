"""Packaging and importability checks for the generated TypedDict modules (#121)."""

import sys
import typing
import unittest
from pathlib import Path

PACKAGE_DIR = Path(__file__).resolve().parent.parent
if str(PACKAGE_DIR) not in sys.path:
    sys.path.insert(0, str(PACKAGE_DIR))

import parley_vous_bridge  # noqa: E402
import parley_vous_messages  # noqa: E402

EXPECTED_MESSAGE_TYPEDDICTS = (
    "CacheHit",
    "Command",
    "DoctorSummary",
    "DoctorViolation",
    "End",
    "Error",
    "HistoryTransform",
    "Lens",
    "MessageSchema",
    "Page",
    "ReadQuery",
    "ReceiptHead",
    "ReceiptInputs",
    "ReceiptOutputs",
    "ReceiptStep",
    "Redaction",
    "RunBootstrap",
    "Sidecar",
    "StartupFailed",
    "Warning",
)

EXPECTED_BRIDGE_TYPEDDICTS = (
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
)


class PackagingTypedDictsTests(unittest.TestCase):
    def test_py_typed_marker_present(self) -> None:
        marker = PACKAGE_DIR / "parley_vous" / "py.typed"
        self.assertTrue(marker.is_file(), f"missing PEP 561 marker: {marker}")

    def test_generated_message_typeddicts_importable(self) -> None:
        self.assertTrue(hasattr(parley_vous_messages, "Line"))
        union_args = set(typing.get_args(parley_vous_messages.Line))
        for name in EXPECTED_MESSAGE_TYPEDDICTS:
            with self.subTest(message=name):
                cls = getattr(parley_vous_messages, name)
                self.assertIn(cls, union_args)
                hints = typing.get_type_hints(cls)
                self.assertIn("event", hints)
                self.assertIn("_schema", hints)

    def test_generated_bridge_typeddicts_importable(self) -> None:
        for name in EXPECTED_BRIDGE_TYPEDDICTS:
            with self.subTest(payload=name):
                cls = getattr(parley_vous_bridge, name)
                hints = typing.get_type_hints(cls)
                self.assertIsInstance(hints, dict)

    def test_pyproject_declares_generated_modules_and_py_typed(self) -> None:
        pyproject_path = PACKAGE_DIR / "pyproject.toml"
        self.assertTrue(pyproject_path.is_file(), "missing pyproject.toml")
        content = pyproject_path.read_text(encoding="utf-8")
        if sys.version_info >= (3, 11):
            import tomllib

            data = tomllib.loads(content)
            self.assertEqual(data["project"]["name"], "parley-vous-py")
            setuptools_cfg = data["tool"]["setuptools"]
            self.assertIn("parley_vous", setuptools_cfg["packages"])
            self.assertIn("parley_vous_messages", setuptools_cfg["py-modules"])
            self.assertIn("parley_vous_bridge", setuptools_cfg["py-modules"])
            self.assertIn("py.typed", setuptools_cfg["package-data"]["parley_vous"])
        else:
            self.assertIn('name = "parley-vous-py"', content)
            self.assertIn('"parley_vous_messages"', content)
            self.assertIn('"parley_vous_bridge"', content)
            self.assertIn('"py.typed"', content)

    def test_manifest_includes_generated_modules_and_py_typed(self) -> None:
        manifest_path = PACKAGE_DIR / "MANIFEST.in"
        self.assertTrue(manifest_path.is_file(), "missing MANIFEST.in")
        lines = {
            line.strip()
            for line in manifest_path.read_text(encoding="utf-8").splitlines()
            if line.strip() and not line.strip().startswith("#")
        }
        self.assertIn("include parley_vous_messages.py", lines)
        self.assertIn("include parley_vous_bridge.py", lines)
        self.assertIn("include parley_vous/py.typed", lines)


if __name__ == "__main__":
    unittest.main()
