"""The boundary suites must not pass by skipping when CI has run them (flyingrobots/parley-vous#249).

Without PARLEY_VOUS_WASM_MODULE the Python suites skip, so that a checkout without the built
module still passes. The workflow's cargo job builds the module and sets PARLEY_VOUS_REQUIRE_WASM=1
beside it: then a missing or empty variable is a failure, so a renamed variable or an unset
expression cannot turn the job green with nothing run. Each case runs one suite in a child
interpreter with the variable removed.
"""

from __future__ import annotations

import os
import subprocess
import sys
import unittest
from pathlib import Path
from typing import Dict, Tuple

HERE = Path(__file__).resolve().parent
SUITES = ("test_boundary", "test_conformance", "test_posix_host", "test_bridge")


def run_without(suite: str, extra: Dict[str, str]) -> Tuple[int, str]:
    env = {name: value for name, value in os.environ.items() if not name.startswith("PARLEY_VOUS_")}
    env.update(extra)
    child = subprocess.run(
        [sys.executable, "-m", "unittest", "discover", "-s", str(HERE), "-p", f"{suite}.py"], cwd=HERE, env=env, capture_output=True, text=True
    )
    return child.returncode, child.stdout + child.stderr


class RequiredTest(unittest.TestCase):
    def test_a_suite_skips_when_nothing_requires_it(self) -> None:
        for suite in SUITES:
            with self.subTest(suite):
                code, out = run_without(suite, {})
                self.assertEqual(code, 0, out)
                self.assertIn("skipped", out)

    def test_a_suite_fails_under_require_when_the_module_variable_is_unset(self) -> None:
        for suite in SUITES:
            with self.subTest(suite):
                code, out = run_without(suite, {"PARLEY_VOUS_REQUIRE_WASM": "1"})
                self.assertNotEqual(code, 0, out)
                self.assertIn("PARLEY_VOUS_WASM_MODULE", out)

    def test_a_suite_fails_under_require_when_the_module_variable_is_empty(self) -> None:
        for suite in SUITES:
            with self.subTest(suite):
                code, out = run_without(suite, {"PARLEY_VOUS_REQUIRE_WASM": "1", "PARLEY_VOUS_WASM_MODULE": ""})
                self.assertNotEqual(code, 0, out)
                self.assertIn("PARLEY_VOUS_WASM_MODULE", out)


if __name__ == "__main__":
    unittest.main()
