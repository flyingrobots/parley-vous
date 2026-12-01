"""What a suite does when its input is missing (flyingrobots/parley-vous#249; test_required.py).

An unset or empty PARLEY_VOUS_WASM_MODULE skips the suite, unless PARLEY_VOUS_REQUIRE_WASM=1 (the
workflow's cargo job sets it): then importing the suite fails, naming the variable.
"""

from __future__ import annotations

import os
import unittest
from typing import Optional


def module_path() -> Optional[str]:
    """The path PARLEY_VOUS_WASM_MODULE names, or raises SkipTest (RuntimeError when required)."""
    path = os.environ.get("PARLEY_VOUS_WASM_MODULE")
    if path:
        return path
    if os.environ.get("PARLEY_VOUS_REQUIRE_WASM") == "1":
        raise RuntimeError(
            "PARLEY_VOUS_WASM_MODULE is not set (or is empty), so the suite would run nothing; "
            "PARLEY_VOUS_REQUIRE_WASM=1 makes that a failure"
        )
    raise unittest.SkipTest("PARLEY_VOUS_WASM_MODULE does not name the built module")
