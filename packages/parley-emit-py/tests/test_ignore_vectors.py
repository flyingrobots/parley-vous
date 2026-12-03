"""The ignore-file vectors, conformance/ignore/*.jsonl (spec section 5.2), against this writer.

`negations.jsonl`: whether a `.gitignore` line can match the directory `receipts` or cannot be
evaluated, so counts as one that does. `contents.jsonl`: whether a whole file is this writer's to
use or a user's, which sends the receipt to the state directory.

Run from the package directory with `python3 -m unittest discover -s tests`.
"""
import json
import os
import sys
import tempfile
import unittest

PACKAGE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ROOT = os.path.dirname(os.path.dirname(PACKAGE))
sys.path.insert(0, PACKAGE)

import parley_emit as pe  # noqa: E402


def rows(name):
    with open(os.path.join(ROOT, "conformance", "ignore", name + ".jsonl"), encoding="utf-8") as f:
        return [json.loads(line) for line in f if line.strip()]


class IgnoreVectors(unittest.TestCase):
    def test_every_line_is_judged_as_the_file_says(self):
        cases = rows("negations")
        self.assertGreater(len(cases), 150)
        for case in cases:
            with self.subTest(case["name"]):
                self.assertEqual(pe._negation_reaches_receipts(case["line"]), case["matches"], repr(case["line"]))

    def test_every_file_is_used_or_relocated_as_the_file_says(self):
        cases = rows("contents")
        self.assertGreaterEqual(len(cases), 40)
        for case in cases:
            with self.subTest(case["name"]):
                with tempfile.TemporaryDirectory() as d:
                    parley = os.path.join(d, ".parley-vous")
                    os.mkdir(parley)
                    with open(os.path.join(parley, ".gitignore"), "w", encoding="utf-8", newline="") as f:
                        f.write(case["content"])
                    why = None
                    try:
                        pe._hygiene(parley, "01M81NYC9E28S33150VJB00001")
                    except pe._Relocation as e:
                        why = e.warning["problem"]
                    self.assertEqual("use" if why is None else "relocate", case["verdict"], why)
                    if case["verdict"] == "relocate":
                        self.assertEqual("no-star" if "exists without a line" in why else "negation", case["reason"])


if __name__ == "__main__":
    unittest.main()
